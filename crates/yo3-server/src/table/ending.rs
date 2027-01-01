//! How a duel ends: won or drawn in the engine, surrendered, out of time, somebody gone, or the engine failed. Then the
//! match goes on with Card Swap and another janken, or it is over: the results, the records and the replay.
use std::time::Instant;

use super::{DISCONNECTED, NO_SHOW, SIGNED_OUT, SWAP_GRACE, SWAP_TIME, TagSeat, Table, Who, team};
use crate::duel::{command, janken_of, tag_replay_commands};
use crate::duellog::{Replay, Side};
use crate::front::{Ended, Hub, MATCH_MODE, SINGLE_MODE, chat_note};
use crate::lock::Locked;
use crate::wire::{cmd, result};

/// The team that won, when team `t` got `result`; none for a draw.
pub(super) fn winner(t: usize, result: u32) -> Option<usize> {
    match result { result::WON => Some(t), result::LOST => Some(1 - t), _ => None }
}

/// What team `t` got when `won` did.
fn result_of(won: Option<usize>, t: usize) -> u32 {
    match won { Some(w) if w == t => result::WON, Some(_) => result::LOST, None => result::DRAW }
}

/// The letters a name's column in the client's list of duel logs shows (live 2026-12-26: the 18th runs under "V.S.").
const LIST_NAME: usize = 17;

impl Table {
    /// A duel's end: the match's once a side has won the majority of `best_of` (the result screens), else the next duel's
    /// janken (1500; DuelResult 0x512070 sees it at the head of the queue and the match goes on), or Card Swap (1504,
    /// which DuelResult lets through the same way) for a player with a side deck. A drawn duel counts for neither.
    pub(super) fn duel_over(&mut self, won: Option<usize>) {
        self.clocks = None;
        self.waiting_on = None;
        self.played += 1;
        if let Some(t) = won { self.wins[t] += 1 }
        let needed = self.best_of / 2 + 1;
        if self.best_of <= 1 { return self.report(won) }
        if let Some(t) = self.wins.iter().position(|&w| w >= needed) { return self.report(Some(t)) }
        // A match's earlier duels count for titles too.
        for (earlier, s) in self.earlier.iter_mut().zip(&mut self.seats) {
            if let Some(t) = s.view.take() { earlier.merge(t.stats()); }
        }
        (self.hands, self.picker, self.ordered) = ([None; 2], None, false);
        for s in (0..4).filter(|&s| self.here(s)).collect::<Vec<_>>() {
            self.swapping[s] = !self.seats[s].deck.side.is_empty();
            self.out[s].push(command(if self.swapping[s] { cmd::SWAP_BETWEEN_DUELS } else { cmd::JANKEN_BEGIN }, [0; 4]));
            if self.swapping[s] { self.out[s].push(crate::clock::countdown(SWAP_TIME.as_secs() as u32)); }
        }
        // The janken's countdown starts once both seats are at the janken.
        if self.swapping.contains(&true) { self.swap_by = Some(Instant::now() + SWAP_TIME + SWAP_GRACE) } else { self.ask_hands() }
    }

    /// A seat's Card Swap is done (0xE, after the front kept the swapped deck as its match entry, 0x1F4F update_type 2):
    /// the next duel uses that deck when it holds the same cards (a swap only moves cards between the side deck and the
    /// others), and the seat's janken begins (1500).
    pub(super) fn swapped(&mut self, seat: usize) {
        if !std::mem::take(&mut self.swapping[seat]) || self.over { return }
        let entry = self.plan.seats[seat].player().and_then(|id| self.hub.locked().duel_entry(id));
        let sorted = |d: &crate::front::Deck| {
            let mut cards: Vec<u16> = d.cards().collect();
            cards.sort_unstable();
            cards
        };
        match entry.filter(|e| e.duel_id == Some(self.duel_id)) {
            Some(e) if sorted(&e.deck) == sorted(&self.seats[seat].deck) => self.seats[seat].deck = e.deck,
            _ => tracing::warn!("duel {}: seat {seat}'s swapped deck isn't its deck; kept the one it had", self.duel_id),
        }
        self.out[seat].push(command(cmd::JANKEN_BEGIN, [0; 4]));
        if !self.swapping.contains(&true) {
            self.swap_by = None;
            self.ask_hands();
        }
    }

    /// Someone surrendered (the deck menu's Surrender, confirmed): their team loses as Konami's server sent it (their LP to
    /// 0, command 2 {result, 12}), once a partner who is here surrenders too. The engine is left where it was.
    pub(super) fn surrender(&mut self, seat: usize) {
        self.seats[seat].gives_up = true;
        let partner = seat ^ 1;
        if self.here(partner) && !self.seats[partner].gives_up {
            let name = self.plan.seats[seat].name();
            self.tell(seat, &chat_note("Server", "Your partner is asked to surrender too: the duel goes on until they agree."));
            // Asked in a window of their own, once: they have none open, as the engine waits on `seat`.
            if !std::mem::replace(&mut self.seats[partner].asked_to_surrender, true) && let Some(view) = self.seats[partner].view.as_mut() {
                self.out[partner].extend(view.partner_surrenders(name));
            }
            if let (Some((_, prompt)), Some(view)) = (&self.waiting_on, self.seats[seat].view.as_mut()) { self.out[seat].extend(view.play_on(prompt)); }
            return;
        }
        let loses = team(seat);
        for (s, out) in self.out.iter_mut().enumerate() {
            if let Some(t) = self.seats[s].view.as_mut() { out.extend(t.surrender_end(team(s) == loses)); }
        }
        for m in crate::translate::surrender_commands(loses == self.watched()) { self.tell_spectators(&m); }
        self.duel_over(Some(1 - loses));
    }

    /// The answer to "your partner wants to surrender": Yes ends the duel, No is told to the partner, who may ask again.
    pub(super) fn surrender_too(&mut self, seat: usize, yes: bool) {
        if yes { return self.surrender(seat) }
        self.seats[seat ^ 1].gives_up = false;
        let line = format!("{} wants to play on.", self.plan.seats[seat].name());
        self.tell(seat ^ 1, &chat_note("Server", &line));
    }

    /// Everyone's screen ends the duel, won by team `won` for a `reason` of the client's.
    fn end_screens(&mut self, won: Option<usize>, reason: u32) {
        for s in (0..4).filter(|&s| self.seats[s].who == Who::Here) {
            self.out[s].push(command(cmd::DUEL_END, [result_of(won, team(s)), reason, 0, 0]));
        }
        self.tell_spectators(&command(cmd::DUEL_END, [result_of(won, self.watched()), reason, 0, 0]));
    }

    /// Team `t` loses the duel for a reason of the client's: out of time.
    pub(super) fn lose(&mut self, t: usize, reason: u32) {
        if self.over { return }
        self.end_screens(Some(1 - t), reason);
        self.duel_over(Some(1 - t));
    }

    /// The engine failed (it died, hung or could not start): nobody could be asked anything again, so the duel and the
    /// match end as a draw (a no-result end the client shows), counted once.
    pub(super) fn abandon(&mut self) {
        if self.over { return }
        self.engine = None;
        self.clocks = None;
        self.end_screens(None, 0);
        self.report(None);
    }

    /// The table broke (a panic) or the server stops: a draw.
    pub fn abort(&mut self) {
        self.abandon();
        self.flush();
    }

    /// The match is over, won by team `won` (none: a draw): each person's result screen on their front connection, what
    /// counts of it, and the hub's match.
    fn report(&mut self, won: Option<usize>) {
        if self.over { return }
        self.over = true;
        if let Some(v) = &self.voices { v.end(); }
        {
            let mut hub = self.hub.locked();
            if self.rules.tag_result { self.report_tag(&mut hub, won) } else { self.report_duelists(&mut hub, won) }
            if self.rules.matched { hub.end_match(self.duel_id, won.filter(|_| !self.rules.tag_result).and_then(|t| self.plan.seats[t * 2].player())); }
        }
        // After the duel's end they were sent.
        self.tell_spectators(&command(cmd::MATCH_END, [result_of(won, self.watched()), 0, 0, 0]));
    }

    fn report_tag(&self, hub: &mut Hub, won: Option<usize>) {
        let replay = self.replay();
        for s in (0..4).filter(|&s| self.here(s)) {
            if let Some(id) = self.plan.seats[s].player() { hub.finish_tag_duel(&self.plan, id, result_of(won, team(s)), Some((self.duel_id, replay.as_ref()))); }
        }
    }

    /// The two duelists across from each other, counted against each other.
    fn report_duelists(&self, hub: &mut Hub, won: Option<usize>) {
        // A debug duel whose commands were used counts for nothing unless the host says it does (#104).
        let debug = self.dev.iter().any(crate::devduel::Runner::used) && !self.world.settings.now().debug_duels_count;
        let replay = self.replay();
        for s in [0, 2] {
            let Some(player_id) = self.plan.seats[s].player() else { continue };
            let (opponent, npc) = match self.plan.seats[2 - s] {
                TagSeat::Player { id, .. } => (id, false),
                TagSeat::Computer { npc, .. } => (npc, true),
                TagSeat::Nobody => (0, false),
            };
            let mut stats = self.earlier[s].clone();
            if let Some(t) = &self.seats[s].view { stats.merge(t.stats()); }
            let ended = Ended {
                player_id,
                opponent,
                npc,
                duel_id: self.duel_id,
                match_type: if self.best_of > 1 { MATCH_MODE } else { SINGLE_MODE },
                result: result_of(won, team(s)),
                replay: replay.clone(),
                stats: Some(stats),
                start_lp: self.lp,
            };
            hub.finish_duel_unless(&ended, debug.then_some(crate::front::DEBUG_DUEL));
        }
    }

    /// The two duelists across from each other as a replay shows them (`duellog::Side`), by team, taken as the duel opens:
    /// at its end one may have left. A pair's deck is the one in play then.
    pub(super) fn duelists(&self) -> [Side; 2] {
        let hub = self.hub.locked();
        [0, 1].map(|t| {
            let deck = &self.seats[t * 2 + self.in_play_at_start(t)].dealt;
            // Against a character the player's record is always the first kind.
            let kind = if self.rules.character { t } else { usize::from(t != self.first) };
            let (npc, name) = match &self.plan.seats[t * 2] {
                TagSeat::Player { id, name } => {
                    let side = hub.side(*id, deck, kind as u32);
                    // Someone who isn't here any more is known by their seat's name.
                    return if side.name.is_empty() { Side { name: name.clone(), ..side } } else { side };
                }
                TagSeat::Computer { npc, name } => (*npc, name.clone()),
                TagSeat::Nobody => (0, String::new()),
            };
            // A tag duel's partners, when they are characters: the other side's and this one's, in the NPC's record (its wins
            // and losses, 0 otherwise). The DLL makes their cut-in models with the duel's, as in the duel itself (a model
            // made later never finishes a motion).
            let id = |s: usize| match self.plan.seats[s] { TagSeat::Computer { npc, .. } => npc, _ => 0 };
            Side {
                player_id: npc, name, main: deck.main.len() as u32, extra: deck.extra.len() as u32, player_type: kind as u32,
                record: [id((1 - t) * 2 + 1), id(t * 2 + 1), 0],
                // A character plays with the default card backs. Its flag is the NPC mark (duellog::NPC_MARK): the client's
                // replay never says which side is an NPC, and the connection DLL makes this one an NPC by it (its faces and
                // cut-ins).
                country: crate::duellog::NPC_MARK.into(),
                ..Side::default()
            }
        })
    }

    /// The last duel as a replay (`duellog::Replay`, #12): from the side of whoever went first, with that side first and
    /// every card shown. None for a duel the engine didn't play. The client fetches it through the connection DLL, which
    /// lets DuelResult (0x512070) take its dlogURL step for a duel against a character too (`tools/mod/npc-duel-log.h`).
    fn replay(&self) -> Option<Replay> {
        if self.history.is_empty() || !self.ordered { return None }
        let teams = [self.first, 1 - self.first];
        let (playing, tag) = self.sides(teams.map(|t| t * 2));
        let decks = playing.map(|p| &self.seats[p].dealt);
        let janken = janken_of(self.janken, self.first == 0);
        let commands = tag_replay_commands(&self.world, decks, tag.as_ref(), janken, self.lps(teams), &self.history);
        let sides = teams.map(|t| self.kept[t].clone());
        // The list of logs names both of a team of people's duel where its column has the room, else the leader.
        let names = teams.map(|t| {
            let both = format!("{} & {}", self.plan.seats[t * 2].name(), self.plan.seats[t * 2 + 1].name());
            let pair = self.rules.tag_result && self.plan.seats[t * 2 + 1] != TagSeat::Nobody && both.chars().count() <= LIST_NAME;
            if pair { both } else { self.kept[t].name.clone() }
        });
        Some(Replay { sides, names, commands })
    }

    /// The hub ended this duel before it began (someone's deck was refused, and everyone was sent back to the map):
    /// nothing is left to do for whoever is still connected.
    pub(super) fn called_off(&mut self) -> bool {
        if self.rules.matched && !self.over && !self.ordered && self.played == 0 && self.hub.locked().ended(self.duel_id) { self.over = true }
        self.over
    }

    /// People whose duel connection never came: the computer sits down for them, or the one waiting is sent back and the
    /// match ends (an event's round goes on with the one who came).
    pub(super) fn no_shows(&mut self, now: Instant) {
        let waited = now.saturating_duration_since(self.opened);
        for s in 0..4 {
            if self.over || self.seats[s].who != Who::Awaited { continue }
            let signed_out = || self.plan.seats[s].player().is_none_or(|id| !self.hub.locked().is_online(id));
            if waited < NO_SHOW && !(self.rules.stand_ins && waited >= SIGNED_OUT && signed_out()) { continue }
            tracing::info!("duel {}: seat {s} never connected", self.duel_id);
            self.gone(s);
        }
    }

    /// A person's duel connection closed.
    pub fn leave(&mut self, seat: usize) {
        if self.called_off() || !self.here(seat) { return }
        let left = self.plan.seats[seat].player();
        self.gone(seat);
        self.flush();
        let Some(id) = left.filter(|_| self.rules.stand_ins) else { return };
        // Leaving a duel under way is a loss without BP, whatever becomes of the duel; and they are in no duel now.
        let mut hub = self.hub.locked();
        if self.ordered { hub.finish_tag_duel(&self.plan, id, result::LOST, None); }
        hub.left_tag_duel(self.duel_id, id);
    }

    /// Nobody plays `seat` any more: the computer does, where it does that and the team still has somebody; else the team
    /// has lost.
    fn gone(&mut self, seat: usize) {
        let t = team(seat);
        let came = self.seats[seat].who == Who::Here;
        let speaking = self.speakers[t] == Some(seat);
        let s = &mut self.seats[seat];
        (s.who, s.outbox) = (if self.rules.stand_ins { Who::Computer } else { Who::Gone }, None);
        if speaking { self.speakers[t] = None }
        if let Some(v) = self.voices.as_mut() { v.leaves(seat); }
        if ![t * 2, t * 2 + 1].iter().any(|&s| matches!(self.seats[s].who, Who::Here | Who::Awaited)) { return self.team_gone(t) }
        (self.seats[seat].view, self.seats[seat].check) = (None, None);
        self.stand_in(seat, came, speaking);
    }

    /// A team has nobody left, wherever the match stood: in the janken, the turn order choice, Card Swap, a duel. Only a
    /// duel that began is counted; before that everyone still here goes back to the map, with the records unchanged.
    fn team_gone(&mut self, t: usize) {
        if self.ordered || self.played > 0 {
            self.end_screens(Some(1 - t), DISCONNECTED);
            if self.rules.matched { self.report(Some(1 - t)); }
        } else if self.rules.matched {
            if self.began && !self.rules.stand_ins { self.end_screens(Some(1 - t), DISCONNECTED); }
            let mut hub = self.hub.locked();
            let leaver = self.plan.seats[t * 2].player().unwrap_or(0);
            let stayed: Vec<u32> = (0..4).filter(|&s| matches!(self.seats[s].who, Who::Here | Who::Awaited)).filter_map(|s| self.plan.seats[s].player()).collect();
            for &id in &stayed {
                if self.began { hub.left_at_janken(id, if self.rules.tag_result { id } else { leaver }) } else { hub.cancel_for(id) }
            }
            // Who goes on in an event's round: the one who stayed, if they came.
            let goes_on = self.plan.seats[(1 - t) * 2].player().filter(|_| !self.rules.tag_result && self.here((1 - t) * 2));
            hub.end_match(self.duel_id, goes_on);
        }
        self.over = true;
        if let Some(v) = &self.voices { v.end(); }
    }

    /// The computer takes over from a person, whatever the duel waits on them for.
    fn stand_in(&mut self, seat: usize, came: bool, speaking: bool) {
        let t = team(seat);
        let name = self.plan.seats[seat].name().to_string();
        // Someone who never came may still have picked a deck; else the computer brings one of its own.
        if !came {
            let entry = self.plan.seats[seat].player().and_then(|id| self.hub.locked().duel_entry(id)).filter(|e| e.duel_id == Some(self.duel_id));
            self.seats[seat].deck = entry.map(|e| e.deck).filter(|d| !d.main.is_empty()).or_else(|| self.any_deck()).unwrap_or_default();
            // Their game may still be on its way here: it goes back to the map.
            if let Some(id) = self.plan.seats[seat].player() {
                let mut hub = self.hub.locked();
                hub.cancel_for(id);
                hub.push(id, &chat_note("Server", "The tag duel began without you: the computer plays your deck."));
                hub.left_tag_duel(self.duel_id, id);
            }
        }
        for s in 0..4 { self.tell(s, &chat_note("Server", &format!("{name} left the duel: the computer plays for them."))); }
        if !self.began {
            self.begin();
        } else if !self.ordered && speaking {
            // The partner's screen only watches the janken: the computer finishes it for the team.
            match self.picker {
                Some(p) if p == t => self.order(t, crate::duel::FIRST),
                None if self.hands[t].is_none() => { let hand = self.any_hand(); self.throw(t, hand) }
                _ => {}
            }
        } else if self.waiting() == Some(seat) && let Some((_, prompt)) = self.waiting_on.take() {
            let answer = self.decide(seat, &prompt);
            self.respond(answer);
        }
    }
}
