//! A tag duel among up to four people (#97, the Backlog's "tag duels between players"): two teams of two, an empty seat
//! played by the computer. One rules engine and one table as in a duel between two players ([`crate::table`]), but each
//! person's client has its own view: its partner's hand, Deck and Extra Deck are hidden from it like an opponent's
//! ([`Translator::tag_player`]), and a prompt goes only to the duelist of the asked team whose cards are in play.
//!
//! Seats: 0 and 1 are one team (its leader, its partner), 2 and 3 the other. The leaders play the janken; the leader of
//! the team going first plays turn 1, the other leader turn 2, then the partners (as against the computer, `duel.rs`).
//! A team may be one duelist, who then plays every turn of it with twice the LP (the owner's rule, 2026-12-24).
//! A person who leaves is replaced by the computer until the end; a team with nobody left loses. No spectators, matches,
//! Destiny Draw or replays yet.
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value as Json;
use yo3_proto::Message;

use crate::clock::Clocks;
use crate::duel::{CLIENT, CPU, ClientRequest, FIRST, SECOND, command, piles, setup, shuffle};
use crate::engine::{Answer, Engine};
use crate::front::{Deck, DuelEntry, Hub, Outbox, World};
use crate::lock::Locked;
use crate::ocg::message::Ask;
use crate::ocg::msg;
use crate::table::{DISCONNECTED, JANKEN_TIME, MAX_ANSWERS, NO_SHOW, TIME_OUT};
use crate::translate::{Prompt, Repeats, Translator};
use crate::wire::{cmd, result};

/// Who sits where: a player, or the computer as one of the game's characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TagSeat {
    Player { id: u32, name: String },
    Computer { npc: u32, name: String },
    /// Nobody: the other of the team plays alone, every turn of it, with twice the LP.
    Nobody,
}

impl TagSeat {
    pub fn player(&self) -> Option<u32> {
        match self { TagSeat::Player { id, .. } => Some(*id), _ => None }
    }

    pub fn name(&self) -> &str {
        match self { TagSeat::Player { name, .. } | TagSeat::Computer { name, .. } => name, TagSeat::Nobody => "" }
    }
}

/// The four seats of a tag duel: 0 and 1 a team, 2 and 3 the other, each team's leader first. A leader's seat always has
/// a duelist; a partner's may be [`TagSeat::Nobody`]'s.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagPlan {
    pub seats: [TagSeat; 4],
}

impl TagPlan {
    pub fn seat_of(&self, player: u32) -> Option<usize> {
        self.seats.iter().position(|s| s.player() == Some(player))
    }

    pub fn players(&self) -> Vec<u32> {
        self.seats.iter().filter_map(TagSeat::player).collect()
    }

    /// Whether a team is one duelist against two.
    pub fn alone(&self, team: usize) -> bool {
        self.seats[team * 2 + 1] == TagSeat::Nobody && self.seats[(1 - team) * 2 + 1] != TagSeat::Nobody
    }

    /// A team's LP at the start when each duel starts with `lp`: twice for one against two.
    pub fn lp(&self, team: usize, lp: u32) -> u32 {
        if self.alone(team) && i64::from(lp) < crate::wire::INFINITY_FROM { lp * 2 } else { lp }
    }

    /// A player's partner, when a person.
    pub fn partner(&self, player: u32) -> Option<u32> {
        self.seats[self.seat_of(player)? ^ 1].player()
    }

    /// The people on the other team.
    pub fn opponents(&self, player: u32) -> Vec<u32> {
        let Some(seat) = self.seat_of(player) else { return vec![] };
        let other = (1 - seat / 2) * 2;
        self.seats[other..other + 2].iter().filter_map(TagSeat::player).collect()
    }
}

/// The face number of a person (`tools/mod/tag-duel.h`): the game's plain avatar picture, as no client can draw another
/// player's avatar but the opponent's it was matched with. A character's is `0x10000 | tag::face`.
pub const PLAYER_FACE: u32 = 0x1_0FFE;

/// Whether a seat's person is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Who {
    /// A person whose duel connection hasn't come yet.
    Awaited,
    Here,
    /// The computer, from the start or for someone who left.
    Computer,
    /// The empty seat beside a duelist who plays alone.
    Nobody,
}

struct Seat {
    who: Who,
    deck: Deck,
    entry: DuelEntry,
    outbox: Option<Outbox>,
    /// How this seat plays when the computer does: a character's own style, the plain bot for someone who left.
    brain: Box<dyn crate::mind::Brain>,
    /// They surrendered, which waits for a partner still here to do the same.
    gives_up: bool,
    /// This person's view of the duel, once it opened, and the duel check's model of their client (`--duel-check`).
    view: Option<Translator>,
    check: Option<crate::duelcheck::ClientModel>,
}

/// What each seat is sent, by seat.
pub type Out = [Vec<Message>; 4];

pub struct TagTable {
    world: Arc<World>,
    hub: Arc<Mutex<Hub>>,
    duel_id: u32,
    plan: TagPlan,
    seats: [Seat; 4],
    /// Who picks each team's hand and turn order: its first person, none for a team of computers or once they left.
    speakers: [Option<usize>; 2],
    /// The janken's round by team, and its winning team, who picks the turn order.
    hands: [Option<u32>; 2],
    picker: Option<usize>,
    /// Team 0's decisive janken {result, team 1's hand, team 0's hand}, which the partners' screens play.
    janken: [u32; 3],
    began: bool,
    ordered: bool,
    janken_by: Option<Instant>,
    order_by: Option<Instant>,
    engine: Option<Engine>,
    /// The team of the engine's first player, and each team's role in play now (0 its leader, 1 its partner).
    first: usize,
    in_play: [usize; 2],
    clocks: Option<Clocks>,
    /// The prompt the engine waits on, and the seat it asks.
    waiting_on: Option<(usize, Json)>,
    over: bool,
    rng: u64,
    opened: Instant,
    /// What the duel check found wrong (tests).
    pub problems: Vec<String>,
}

/// How long a person who signed out before their duel connection came is waited for (a game that starts again may be back).
const SIGNED_OUT: Duration = Duration::from_secs(10);

/// A character's way to play without its hidden powers (Pegasus' sight, the heroes' skills), which are for duels against
/// it alone.
fn plain_style(style: Option<&Json>) -> Json {
    let mut style = style.cloned().unwrap_or(Json::Null);
    if let Some(s) = style.as_object_mut() {
        s.remove("sees");
        s.remove("skills");
    }
    style
}

/// How long after a countdown's 0 the server decides, as at a table for two.
const DECIDE_GRACE: Duration = Duration::from_secs(3);

fn team(seat: usize) -> usize {
    seat / 2
}

impl TagTable {
    pub fn new(world: Arc<World>, hub: Arc<Mutex<Hub>>, duel_id: u32, plan: TagPlan, seed: u64) -> TagTable {
        let seats = std::array::from_fn(|i| {
            let (who, deck) = match &plan.seats[i] {
                TagSeat::Player { .. } => (Who::Awaited, Deck::default()),
                TagSeat::Computer { npc, .. } => (Who::Computer, world.npc_deck(*npc).map(|d| world.place_deck(&d)).unwrap_or_default()),
                TagSeat::Nobody => (Who::Nobody, Deck::default()),
            };
            let style = match &plan.seats[i] {
                TagSeat::Computer { npc, .. } => plain_style(world.npc_styles.get(npc)),
                _ => Json::Null,
            };
            Seat { who, deck, entry: DuelEntry::default(), outbox: None, brain: crate::mind::brain(&style), gives_up: false, view: None, check: None }
        });
        let mut table = TagTable {
            world,
            hub,
            duel_id,
            plan,
            seats,
            speakers: [None; 2],
            hands: [None; 2],
            picker: None,
            janken: [0; 3],
            began: false,
            ordered: false,
            janken_by: None,
            order_by: None,
            engine: None,
            first: 0,
            in_play: [0; 2],
            clocks: None,
            waiting_on: None,
            over: false,
            rng: seed | 1,
            opened: Instant::now(),
            problems: vec![],
        };
        // The seat of someone who left before the table was made, or a character without a deck now.
        for s in 0..4 {
            if table.seats[s].who == Who::Computer && table.seats[s].deck.main.is_empty() { table.seats[s].deck = table.any_deck().unwrap_or_default(); }
        }
        table
    }

    fn here(&self, seat: usize) -> bool {
        self.seats[seat].who == Who::Here
    }

    fn speaker(&self, team: usize) -> Option<usize> {
        self.speakers[team]
    }

    /// Seats a player whose duel connection came (None when they have no seat here or sit already); once nobody is
    /// awaited, the janken begins.
    pub fn sit(&mut self, player_id: u32, entry: DuelEntry, outbox: Outbox) -> Option<(usize, Out)> {
        if self.called_off() { return None }
        let seat = self.plan.seat_of(player_id).filter(|&s| self.seats[s].who == Who::Awaited)?;
        let s = &mut self.seats[seat];
        s.who = Who::Here;
        s.deck = entry.deck.clone();
        s.entry = entry;
        s.outbox = Some(outbox);
        Some((seat, self.begin()))
    }

    /// The janken, once everyone who is coming has: each team's speaker picks a hand, a team of computers at random.
    fn begin(&mut self) -> Out {
        let mut out = Out::default();
        if self.began || self.over || self.seats.iter().any(|s| s.who == Who::Awaited) {
            return out;
        }
        self.began = true;
        self.speakers = [0, 1].map(|t| [t * 2, t * 2 + 1].into_iter().find(|&s| self.here(s)));
        for s in self.speakers.into_iter().flatten() { out[s].push(command(cmd::JANKEN_BEGIN, [0; 4])); }
        self.ask_hands(&mut out);
        out
    }

    /// A round of the janken: the first after `JANKEN_BEGIN`; after a draw each screen asks again by itself.
    fn ask_hands(&mut self, out: &mut Out) {
        self.janken_by = Some(Instant::now() + JANKEN_TIME + DECIDE_GRACE);
        for t in 0..2 {
            match self.speaker(t) {
                Some(s) => out[s].push(crate::clock::countdown(JANKEN_TIME.as_secs() as u32)),
                None => self.hands[t] = Some(self.any_hand()),
            }
        }
    }

    fn any_hand(&mut self) -> u32 {
        (crate::duel::next(&mut self.rng) % 3) as u32
    }

    /// A speaker's janken hand; with both in, the result to both, and the winner's turn-order choice (the computer goes
    /// first).
    pub fn hand(&mut self, seat: usize, hand: u32) -> Out {
        let t = team(seat);
        if self.speaker(t) != Some(seat) { return Out::default() }
        self.throw(t, hand)
    }

    fn throw(&mut self, t: usize, hand: u32) -> Out {
        let mut out = Out::default();
        if !self.began || self.picker.is_some() || self.over {
            return out;
        }
        self.hands[t] = Some(hand);
        // A draw between two teams the computer throws for is thrown again at once: nobody else would.
        while let [Some(h0), Some(h1)] = self.hands {
            if self.judge(h0, h1, &mut out) { break }
        }
        out
    }

    /// Both hands of a round are in: the result to both, and whether it ended the janken (the winner picks the order).
    fn judge(&mut self, h0: u32, h1: u32, out: &mut Out) -> bool {
        self.hands = [None; 2];
        self.janken_by = None;
        let judge = |mine: u32, theirs: u32| if theirs == mine { 0 } else if theirs == (mine + 1) % 3 { 1 } else { 2 };
        let result = judge(h0, h1);
        self.janken = [result, h1, h0];
        for (t, (mine, theirs)) in [(h0, h1), (h1, h0)].into_iter().enumerate() {
            let result = judge(mine, theirs);
            if let Some(s) = self.speaker(t) {
                out[s].push(command(cmd::JANKEN_RESOLVE, [result, theirs, mine, 0]));
                if result != 0 {
                    out[s].push(command(cmd::FIRST_BEGIN, [(result == 1) as u32, 0, 0, 0]));
                }
            }
            if result == 1 { self.picker = Some(t) }
        }
        let Some(winner) = self.picker else {
            self.ask_hands(out);
            return false;
        };
        match self.speaker(winner) {
            Some(_) => {
                self.order_by = Some(Instant::now() + JANKEN_TIME + DECIDE_GRACE);
                for s in (0..2).filter_map(|t| self.speaker(t)) {
                    out[s].push(crate::clock::countdown(JANKEN_TIME.as_secs() as u32));
                }
            }
            None => add(out, self.order(winner, FIRST)),
        }
        true
    }

    /// The janken winner's choice (1 first, 2 second).
    pub fn choose(&mut self, seat: usize, choice: u32) -> Out {
        let t = team(seat);
        if self.picker != Some(t) || self.speaker(t) != Some(seat) { return Out::default() }
        self.order(t, choice)
    }

    fn order(&mut self, t: usize, choice: u32) -> Out {
        let mut out = Out::default();
        if self.ordered || self.over {
            return out;
        }
        self.ordered = true;
        self.order_by = None;
        let first = if choice == SECOND { 1 - t } else { t };
        let [result, theirs, mine] = self.janken;
        for s in (0..4).filter(|&s| self.here(s)) {
            // A partner's screen, which waited, plays the leaders' janken as a spectator's does (`Table::spectator_opening`).
            if self.speaker(team(s)) != Some(s) {
                let seen = if team(s) == 0 { [result, theirs, mine] } else { [[0, 2, 1][result as usize % 3], mine, theirs] };
                out[s].push(command(cmd::JANKEN_BEGIN, [0; 4]));
                out[s].push(command(cmd::JANKEN_RESOLVE, [seen[0], seen[1], seen[2], 0]));
                out[s].push(command(cmd::FIRST_BEGIN, [0; 4]));
            }
            out[s].push(command(cmd::FIRST_RESOLVE, [if team(s) == first { FIRST } else { SECOND }, 0, 0, 0]));
        }
        add(&mut out, self.open(first));
        out
    }

    /// The engine's duel: its team 0 is the team going first. EDOPro swaps its team 1 at that team's first turn, so the
    /// team going second starts with its partner's cards in play and its leader plays turn 2. A duelist alone has no
    /// partner's cards, so the engine never swaps their team.
    fn open(&mut self, first: usize) -> Out {
        let Some(dir) = self.world.engine_dir.clone() else {
            tracing::warn!("tag duel {}: no rules engine, so the duel ends as a draw", self.duel_id);
            return self.abandon();
        };
        self.first = first;
        self.in_play = [0, 1].map(|t| usize::from(t != first && self.seats[t * 2 + 1].who != Who::Nobody));
        let settings = self.world.settings.now();
        let house = crate::engine::House::of(&settings);
        let mut engine = match Engine::start_house(&dir, settings.cards.anime_data(), house) {
            Ok(engine) => engine,
            Err(e) => {
                tracing::warn!("tag duel {}: rules engine not started: {e}", self.duel_id);
                return self.abandon();
            }
        };
        if self.world.duel_check { engine.record(); }
        let cards = &self.world.cards;
        let cids = |rows: &[u16]| rows.iter().filter_map(|r| cards.get(r).map(|c| c.cid)).collect::<Vec<u16>>();
        let dealt = |rng: &mut u64, seat: usize| {
            let deck = &self.seats[seat].deck;
            let (mut main, extra) = (cids(&deck.main), cids(&deck.extra));
            shuffle(rng, &mut main);
            (main, extra)
        };
        let starts = self.in_play;
        let playing = [first, 1 - first].map(|t| dealt(&mut self.rng, t * 2 + starts[t]));
        let waiting = [first, 1 - first].map(|t| dealt(&mut self.rng, t * 2 + 1 - starts[t]));
        engine.tag_partners(waiting);
        // Both leaders, then both partners, each pair in the engine's team order.
        let names = { let hub = self.hub.locked(); [first * 2, (1 - first) * 2, first * 2 + 1, (1 - first) * 2 + 1].map(|s| match &self.plan.seats[s] {
            TagSeat::Player { id, .. } => hub.recording_seat(*id),
            seat => crate::recordings::Seat { player_id: None, name: seat.name().to_string() },
        }) };
        self.world.record_duel(&mut engine, "tag", &names, [0, 1]);
        let lp = self.world.test_lp.unwrap_or(settings.start_lp);
        let [a, b] = &playing;
        let lps = [first, 1 - first].map(|t| self.plan.lp(t, lp));
        // Destiny Draw (`destiny-draw`, #71): each person with Destiny cards in their Deck draws one of their own once, at one
        // of their own turns. The True Name's echo comes with it, as in the other duels.
        let mut skills: Vec<(u32, String)> = vec![];
        let mut destiny: [Option<&'static str>; 4] = [None; 4];
        if settings.destiny_draw {
            for s in (0..4).filter(|&s| self.here(s)) {
                let Some(id) = self.plan.seats[s].player() else { continue };
                let engine_team = u32::from(team(s) != first);
                let tags = self.hub.locked().card_tags.of(id).unwrap_or_default();
                let cards = crate::card_tags::destiny_cids(&tags, &self.seats[s].deck.main, |row| self.world.cards.get(&row).map(|c| c.cid));
                destiny[s] = Some(crate::duel::destiny_note(&cards));
                let waits = self.in_play[team(s)] != s % 2;
                if let Some(skill) = crate::duel::destiny_skill(&cards, waits) { skills.push((engine_team, skill)); }
            }
            skills.extend([0, 1].map(|t| (t, crate::duel::TRUE_NAME_ECHO.to_string())));
        }
        let answer = engine.new_duel_each(crate::duel::next(&mut self.rng), lps, [(&a.0, &a.1), (&b.0, &b.1)], &self.world.card_names, &skills);
        self.engine = Some(engine);
        // The turn clock is each turn's; a team's total is twice a duelist's, whose turns come half as often. No clock for
        // one person against computers, as in their duels at Kaiba Corporation: nobody waits.
        let (turn, total) = if self.plan.seats.iter().filter(|s| s.player().is_some()).count() < 2 { (0, 0) }
            else { self.world.test_times.unwrap_or((settings.turn_seconds, settings.total_seconds)) };
        self.clocks = Clocks::new(turn, total * 2);
        let mut out = Out::default();
        for (s, part) in out.iter_mut().enumerate() {
            if self.here(s) { *part = self.open_view(s, lp) }
            if let (Some(note), Some(view)) = (destiny[s], self.seats[s].view.as_mut()) { view.note(note) }
        }
        add(&mut out, self.advance(answer));
        out
    }

    /// Seat `s`'s view of the duel from its opening: the setup, the card tables, LP and the four names and faces.
    fn open_view(&mut self, s: usize, lp: u32) -> Vec<Message> {
        let view = self.world.card_view();
        let (mine, theirs) = (team(s), 1 - team(s));
        let order = if mine == self.first { CLIENT } else { CPU };
        let playing = |t: usize| t * 2 + self.in_play[t];
        let deck = |seat: usize| &self.seats[seat].deck;
        let (d0, d1, w0, w1) = (deck(playing(mine)), deck(playing(theirs)), deck(playing(mine) ^ 1), deck(playing(theirs) ^ 1));
        let bench: [(&[u16], &[u16]); 2] = [(&w0.main, &w0.extra), (&w1.main, &w1.extra)];
        let check = self.world.duel_check.then(|| {
            // The hidden cards' rows, from a translator that hides nothing (the same uids in the same order).
            let mut model = crate::duelcheck::ClientModel::new(order, view.cards.clone());
            model.expect_profile(view.expectations());
            let (mut full, mut known) = Translator::new(order, [&d0.main, &d1.main], view.cards.clone());
            known.extend(full.extra_decks([&d0.extra, &d1.extra]));
            full.partners(bench);
            for m in &known {
                let int = |k: &str| m.get(k).and_then(yo3_proto::Value::as_u32).unwrap_or(0);
                model.know(int("param1") & 0xFF_FFFF, int("param2") as u16);
            }
            for (uid, row) in full.partner_rows() { model.know(uid, row); }
            model
        });
        let (mut t, mut table) = Translator::tag_player(order, [&d0.main, &d1.main], view.cards.clone(), playing(mine) != s);
        t.tokens(self.world.token_rows.clone());
        t.field_pictures = self.world.field_pictures.clone();
        t.card_names = Arc::new(self.world.card_names.clone());
        if let Some(id) = self.plan.seats[s].player() { t.lang = self.hub.locked().lang_of(id).unwrap_or(1); }
        t.set_hints(self.seats[s].entry.hints);
        t.tuners(view.tuners.clone());
        t.auto_place(!self.seats[s].entry.manual_place);
        t.card_kinds(view.card_kinds.clone());
        table.extend(t.extra_decks([&d0.extra, &d1.extra]));
        t.partners(bench);
        if self.in_play[theirs] == 1 { t.partner_first(CPU as usize); }
        let name = |seat: usize| self.plan.seats[seat].name().to_string();
        let face = |seat: usize| match self.plan.seats[seat] {
            // Also the seat of someone who left before the duel.
            TagSeat::Player { .. } | TagSeat::Computer { npc: 0, .. } | TagSeat::Nobody => PLAYER_FACE,
            TagSeat::Computer { npc, .. } => 0x10000 | crate::tag::face(npc),
        };
        t.tag_faces([(name(s), name(s ^ 1), face(s ^ 1)), (name(theirs * 2), name(theirs * 2 + 1), face(theirs * 2 + 1))]);
        for (side, seat) in [(CLIENT, s ^ 1), (CPU, theirs * 2 + 1)] {
            if self.seats[seat].who == Who::Nobody { t.plays_alone(side as usize); }
        }
        let mut out = vec![setup(order, d0, d1)];
        out.extend(table);
        out.extend(t.opening_each([mine, theirs].map(|t| self.plan.lp(t, lp))));
        out.extend(piles());
        out.extend(t.tag_opening());
        self.seats[s].view = Some(t);
        self.seats[s].check = check;
        out
    }

    /// The seat asked by an engine message: the duelist of its team whose cards are in play. None when it asks nobody.
    fn asked(&self, m: &Json) -> Option<usize> {
        let Ok(Some(ask)) = Ask::lenient(m) else { return None };
        let t = self.team_of(ask.player());
        Some(t * 2 + self.in_play[t])
    }

    /// The table's team of an engine team.
    fn team_of(&self, engine_team: u64) -> usize {
        if engine_team == 0 { self.first } else { 1 - self.first }
    }

    /// Runs the engine from `answer`: its events go to every view, each prompt to the duelist it asks, or to the bot for
    /// a computer's seat, until a person must choose or the duel ends.
    fn advance(&mut self, mut answer: std::io::Result<Answer>) -> Out {
        let mut out = Out::default();
        let now = Instant::now();
        let mut waiting = None;
        let mut failed = false;
        let (mut repeats, mut answered) = (Repeats::default(), 0);
        self.waiting_on = None;
        let Some(mut engine) = self.engine.take() else { return out };
        for _ in 0..10_000 {
            let a = match answer {
                Ok(a) => a,
                Err(e) => {
                    tracing::warn!("rules engine: {e}");
                    failed = true;
                    break;
                }
            };
            for e in &a.errors {
                tracing::warn!("rules engine: {e}");
            }
            for (part, s) in out.iter_mut().zip(self.seats.iter_mut()) {
                s.brain.observe(&a.messages);
                if let Some(model) = s.check.as_mut() { model.observe_engine(&a.messages); }
                if let Some(t) = s.view.as_mut() { part.extend(t.events(&a.messages)); }
            }
            for m in &a.messages {
                let player = m["player"].as_u64().unwrap_or(0);
                match m["type"].as_u64() {
                    Some(msg::TAG_SWAP) => {
                        let t = self.team_of(player);
                        self.in_play[t] ^= 1;
                    }
                    Some(msg::NEW_TURN) => {
                        let t = self.team_of(player);
                        if let Some(c) = self.clocks.as_mut() { c.new_turn(t, now); }
                    }
                    _ => {}
                }
            }
            let last = a.messages.last();
            let (true, Some(last)) = (a.status == "await", last) else { break };
            let Some(s) = self.asked(last) else { break };
            if self.seats[s].view.is_none() {
                answered += 1;
                match self.seats[s].brain.decide(&mut engine, last) {
                    Ok(response) if answered < MAX_ANSWERS && !repeats.stuck(last) => answer = engine.respond(response),
                    other => {
                        tracing::warn!("tag duel {}: the computer has no answer to {last} ({:?})", self.duel_id, other.err());
                        failed = true;
                        break;
                    }
                }
                continue;
            }
            match self.seats[s].view.as_mut().map(|t| t.prompt(last)) {
                Some(Prompt::Answer(response)) => {
                    answered += 1;
                    if repeats.stuck(last) || answered >= MAX_ANSWERS {
                        tracing::warn!("rules engine: the same prompt again and again ({last}); giving the duel up");
                        failed = true;
                        break;
                    }
                    answer = engine.respond(response)
                }
                Some(Prompt::Client(messages)) => {
                    out[s].extend(messages);
                    waiting = Some(s);
                    self.waiting_on = Some((s, last.clone()));
                    break;
                }
                None => break,
            }
        }
        self.engine = Some(engine);
        for part in out.iter_mut() {
            crate::translate::settle_positions(part);
        }
        if failed {
            add(&mut out, self.abandon());
            return out;
        }
        let results: [Option<u32>; 4] = std::array::from_fn(|s| self.seats[s].view.as_ref().and_then(Translator::result));
        let ended = (0..4).any(|s| results[s].is_some());
        if ended {
            // Nobody is asked any more: the last one's clock stops on every screen (the client counts on by itself).
            if let Some(c) = self.clocks.as_mut() { c.wait_on(None, now); }
            self.show_clocks(&mut out, now);
            self.clocks = None;
        }
        if let Some(c) = self.clocks.as_mut() {
            let held = waiting.map_or(Duration::ZERO, |s| crate::clock::allowance(&out[s]));
            c.wait_after(waiting.map(team), now, held);
            if let Some((_, seq)) = c.awaiting() && let Some(s) = waiting {
                crate::clock::mark_settle(&mut out[s], seq);
            }
        }
        self.show_clocks(&mut out, now);
        self.notes();
        if ended {
            let won = (0..4).find_map(|s| match results[s] {
                Some(result::WON) => Some(Some(team(s))),
                Some(result::LOST) => Some(Some(1 - team(s))),
                Some(_) => Some(None),
                None => None,
            }).flatten();
            self.report(won);
        }
        out
    }

    fn show_clocks(&self, out: &mut Out, now: Instant) {
        let Some(c) = &self.clocks else { return };
        for s in (0..4).filter(|&s| self.here(s)) {
            out[s].push(c.message(team(s), now));
        }
    }

    /// The engine failed: the duel ends as a draw for everyone.
    fn abandon(&mut self) -> Out {
        let out = std::array::from_fn(|s| if self.here(s) { vec![command(cmd::DUEL_END, [result::DRAW, 0, 0, 0])] } else { vec![] });
        self.clocks = None;
        self.report(None);
        self.engine = None;
        out
    }

    /// The table broke or the server stops: a draw, sent to every seat.
    pub fn abort(&mut self) {
        let out = self.abandon();
        self.send(out);
    }

    /// Sends each seat its part. Always under the table's lock, the asking seat's part too: what the four connections
    /// make the table do reaches every game in the one order it happened.
    pub fn send(&mut self, mut out: Out) {
        self.check_out(&mut out);
        for (seat, part) in self.seats.iter().zip(out) {
            let Some(outbox) = &seat.outbox else { continue };
            for m in part { let _ = outbox.send(m); }
        }
    }

    /// The duel is over, won by team `won` (none: a draw): each person still here gets their result screen and BP.
    fn report(&mut self, won: Option<usize>) {
        if self.over { return }
        self.over = true;
        let mut hub = self.hub.locked();
        for s in 0..4 {
            let (true, Some(id)) = (self.seats[s].who == Who::Here, self.plan.seats[s].player()) else { continue };
            let result = match won { Some(t) if t == team(s) => result::WON, Some(_) => result::LOST, None => result::DRAW };
            hub.finish_tag_duel(&self.plan, id, result, true);
        }
        hub.end_match(self.duel_id, None);
    }

    /// `seat`'s client has played the batch with settle marker `seq`: the clocks count from now.
    pub fn settled(&mut self, seat: usize, seq: u32, now: Instant) -> Out {
        let mut out = Out::default();
        let asked = self.waiting_on.as_ref().is_some_and(|(s, _)| *s == seat);
        if self.over || !asked || !self.clocks.as_mut().is_some_and(|c| c.settled(team(seat), seq, now)) {
            return out;
        }
        self.show_clocks(&mut out, now);
        out
    }

    /// Once a second: people who never came are replaced, the janken's countdowns, the duel's clocks.
    pub fn tick(&mut self, now: Instant) {
        if self.over || self.called_off() { return }
        if !self.began {
            let waited = now.saturating_duration_since(self.opened);
            for s in 0..4 {
                if self.over || self.seats[s].who != Who::Awaited { continue }
                let signed_out = || self.plan.seats[s].player().is_none_or(|id| !self.hub.locked().is_online(id));
                if waited >= NO_SHOW || waited >= SIGNED_OUT && signed_out() {
                    tracing::info!("tag duel {}: seat {s} never connected", self.duel_id);
                    self.gone(s);
                }
            }
            return;
        }
        let late = |by: Option<Instant>| by.is_some_and(|by| now >= by);
        if late(self.janken_by) {
            self.janken_by = None;
            // Who was late in this round: a draw starts another, with its own time.
            let late = [0, 1].map(|t| self.hands[t].is_none());
            for t in (0..2).filter(|&t| late[t]) {
                let hand = self.any_hand();
                let out = self.throw(t, hand);
                self.send(out);
            }
            return;
        }
        if late(self.order_by) && let Some(t) = self.picker {
            let out = self.order(t, FIRST);
            self.send(out);
            return;
        }
        if self.clocks.as_mut().is_some_and(|c| c.starting(now)) {
            let mut out = Out::default();
            self.show_clocks(&mut out, now);
            self.send(out);
        }
        if let Some(t) = self.clocks.as_ref().and_then(|c| c.expired(now)) {
            self.lose(t, TIME_OUT);
        }
    }

    /// Team `t` loses for a reason of the client's (out of time, everyone left).
    fn lose(&mut self, t: usize, reason: u32) {
        if self.over { return }
        self.clocks = None;
        let out = std::array::from_fn(|s| match self.here(s) {
            true => vec![command(cmd::DUEL_END, [if team(s) == t { result::LOST } else { result::WON }, reason, 0, 0])],
            false => vec![],
        });
        self.send(out);
        self.report(Some(1 - t));
        self.engine = None;
    }

    /// A client's answer to its prompt: the engine onwards, or more for that client.
    pub fn request(&mut self, seat: usize, request: ClientRequest) -> Out {
        // Only the duelist asked now may answer: the partner's client has no window open, whatever it sends.
        if self.over || self.waiting_on.as_ref().is_none_or(|(s, _)| *s != seat) { return Out::default() }
        let prompt = self.seats[seat].view.as_mut().and_then(|t| t.request(request));
        let mut out = match prompt {
            Some(Prompt::Answer(response)) => self.respond(response),
            Some(Prompt::Client(messages)) => {
                self.notes();
                let mut out = Out::default();
                out[seat] = messages;
                out
            }
            None => Out::default(),
        };
        if !self.over && self.seats[seat].view.as_ref().is_some_and(Translator::conceded) {
            add(&mut out, self.surrender(seat));
        }
        out
    }

    /// The hub ended this duel before it began (someone's deck was refused, and everyone was sent back to the map):
    /// nothing is left to do for whoever is still connected.
    fn called_off(&mut self) -> bool {
        if !self.over && !self.ordered && self.hub.locked().ended(self.duel_id) { self.over = true }
        self.over
    }

    fn respond(&mut self, response: Json) -> Out {
        let Some(engine) = self.engine.as_mut() else { return Out::default() };
        let answer = engine.respond(response);
        self.advance(answer)
    }

    /// Someone surrendered: their team loses, once a partner who is here surrenders too.
    fn surrender(&mut self, seat: usize) -> Out {
        let mut out = Out::default();
        self.seats[seat].gives_up = true;
        if self.here(seat ^ 1) && !self.seats[seat ^ 1].gives_up {
            let name = self.plan.seats[seat].name().to_string();
            self.tell(seat, "Your partner has to surrender too: the duel goes on until they do.");
            self.tell(seat ^ 1, &format!("{name} wants to surrender. To agree, surrender too on your turn (click your Deck)."));
            if let Some((_, prompt)) = &self.waiting_on && let Some(view) = self.seats[seat].view.as_mut() { out[seat] = view.play_on(prompt); }
            return out;
        }
        self.clocks = None;
        for (s, part) in out.iter_mut().enumerate() {
            if let Some(t) = self.seats[s].view.as_mut() { part.extend(t.surrender_end(team(s) == team(seat))); }
        }
        self.report(Some(1 - team(seat)));
        out
    }

    pub fn auto_place(&mut self, seat: usize, on: bool) {
        self.seats[seat].entry.manual_place = !on;
        if let Some(t) = self.seats[seat].view.as_mut() { t.auto_place(on); }
    }

    /// The seat whose choice the engine waits on (tests).
    pub fn waiting(&self) -> Option<usize> {
        self.waiting_on.as_ref().map(|(s, _)| *s)
    }

    pub fn is_over(&self) -> bool {
        self.over
    }

    /// Every seat the computer plays, plays in `style` from now on (tests: a quick one).
    pub fn play_style(&mut self, style: &Json) {
        for s in &mut self.seats { s.brain = crate::mind::brain(style) }
    }

    /// The bot answers for the person asked now, whose view stays (the duel check's self-play).
    pub fn play_for_them(&mut self) {
        let Some((s, prompt)) = self.waiting_on.take() else { return };
        let brain = &mut self.seats[s].brain;
        let Some(response) = self.engine.as_mut().and_then(|e| brain.decide(e, &prompt).ok()) else { return };
        let out = self.respond(response);
        self.send(out);
    }

    /// The duel check's model of a seat's client (tests).
    pub fn model(&self, seat: usize) -> Option<&crate::duelcheck::ClientModel> {
        self.seats[seat].check.as_ref()
    }

    /// Whether a seat's own cards are in play now, rather than its partner's.
    pub fn plays(&self, seat: usize) -> bool {
        self.in_play[team(seat)] == seat % 2
    }

    /// What the duel windows can't say, to each person's chat window now.
    fn notes(&mut self) {
        for s in 0..4 {
            let notes = self.seats[s].view.as_mut().map(Translator::take_notes).unwrap_or_default();
            for note in notes { self.tell(s, &note) }
        }
    }

    fn tell(&self, seat: usize, text: &str) {
        let Some(id) = self.plan.seats[seat].player().filter(|_| self.here(seat)) else { return };
        if let Some((_, outbox)) = self.hub.locked().front_of(id) {
            let _ = outbox.send(crate::front::chat_note("Server", text));
        }
    }

    /// A person's duel connection closed.
    pub fn leave(&mut self, seat: usize) {
        if self.called_off() || !self.here(seat) { return }
        let left = self.plan.seats[seat].player();
        self.gone(seat);
        // Leaving a duel under way is a loss without BP, whatever becomes of the duel.
        if self.ordered && let Some(id) = left {
            self.hub.locked().finish_tag_duel(&self.plan, id, result::LOST, false);
        }
        // They are in no duel now, whatever becomes of this one.
        if let Some(id) = left { self.hub.locked().left_tag_duel(self.duel_id, id); }
    }

    /// Nobody plays `seat` any more: the computer does, unless its team has nobody left, which then loses.
    fn gone(&mut self, seat: usize) {
        let t = team(seat);
        let name = self.plan.seats[seat].name().to_string();
        let came = self.seats[seat].who == Who::Here;
        let speaking = self.speaker(t) == Some(seat);
        let s = &mut self.seats[seat];
        (s.who, s.outbox, s.view, s.check) = (Who::Computer, None, None, None);
        if speaking { self.speakers[t] = None }
        if [t * 2, t * 2 + 1].iter().all(|&s| matches!(self.seats[s].who, Who::Computer | Who::Nobody)) {
            if self.ordered {
                self.lose(t, DISCONNECTED);
            } else {
                // Before the duel nothing is counted: everyone still here goes back to the map.
                self.over = true;
                let mut hub = self.hub.locked();
                for id in (0..4).filter(|&s| !matches!(self.seats[s].who, Who::Computer | Who::Nobody)).filter_map(|s| self.plan.seats[s].player()) {
                    if self.began { hub.left_at_janken(id, id) } else { hub.cancel_for(id) }
                }
                hub.end_match(self.duel_id, None);
            }
            return;
        }
        // Someone who never came may still have picked a deck; else the computer brings one of its own.
        if !came {
            let entry = self.plan.seats[seat].player().and_then(|id| self.hub.locked().duel_entry(id)).filter(|e| e.duel_id == Some(self.duel_id));
            self.seats[seat].deck = entry.map(|e| e.deck).filter(|d| !d.main.is_empty()).or_else(|| self.any_deck()).unwrap_or_default();
            // Their game may still be on its way here: it goes back to the map.
            if let Some(id) = self.plan.seats[seat].player() {
                let mut hub = self.hub.locked();
                hub.cancel_for(id);
                hub.push(id, &crate::front::chat_note("Server", "The tag duel began without you: the computer plays your deck."));
                hub.left_tag_duel(self.duel_id, id);
            }
        }
        for s in 0..4 { self.tell(s, &format!("{name} left the duel: the computer plays for them.")); }
        let out = if !self.began {
            self.begin()
        } else if !self.ordered && speaking {
            // The partner's screen never opened the janken: the computer finishes it for the team.
            match self.picker {
                Some(p) if p == t => self.order(t, FIRST),
                None if self.hands[t].is_none() => { let hand = self.any_hand(); self.throw(t, hand) }
                _ => Out::default(),
            }
        } else if self.waiting() == Some(seat) {
            let Some((_, prompt)) = self.waiting_on.take() else { return };
            let brain = &mut self.seats[seat].brain;
            match self.engine.as_mut().map(|e| brain.decide(e, &prompt)) {
                Some(Ok(response)) => self.respond(response),
                _ => self.abandon(),
            }
        } else {
            Out::default()
        };
        self.send(out);
    }

    fn any_deck(&mut self) -> Option<Deck> {
        let npcs: Vec<u32> = self.world.npcs.iter().copied().filter(|id| self.world.npc_deck(*id).is_some()).collect();
        let at = crate::duel::next(&mut self.rng) as usize % npcs.len().max(1);
        npcs.get(at).and_then(|id| self.world.npc_deck(*id)).map(|d| self.world.place_deck(&d))
    }

    /// With the duel check on, each view follows its part and is compared with the engine.
    fn check_out(&mut self, out: &mut Out) {
        let Some(engine) = self.engine.as_mut() else { return };
        if self.seats.iter().any(|s| s.check.is_some()) {
            for (s, part) in self.seats.iter_mut().zip(out.iter_mut()) {
                if let Some(model) = s.check.as_mut() {
                    model.apply_all(part.iter());
                    model.checkpoint_into(part);
                }
            }
            match engine.state() {
                Ok(state) => {
                    for (i, s) in self.seats.iter_mut().enumerate() {
                        let problems = s.check.as_mut().map(|c| c.check(&state)).unwrap_or_default();
                        if !problems.is_empty() {
                            tracing::error!("duel check (tag duel {}, seat {i}): {}", self.duel_id, problems.join(" | "));
                            self.problems.push(format!("seat {i}: {}", problems.join(" | ")));
                            s.check = None;
                        }
                    }
                }
                Err(e) => tracing::error!("duel check: no engine state: {e}"),
            }
        }
        if self.over { self.engine = None; }
    }
}

fn add(out: &mut Out, more: Out) {
    for (part, more) in out.iter_mut().zip(more) { part.extend(more) }
}
