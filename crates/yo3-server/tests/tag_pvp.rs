//! Tag duels among people (#97): four duel connections at one table, each with its own view of one rules-engine duel. The
//! duel check compares every view with the engine after each step. Skipped unless engine/fetch.sh has run.
//! `YO3_CHECK_DUELS=n` plays n duels per self-play test instead of 2; `YO3_CHECK_SEED=s` replays seed s alone.
mod common;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use yo3_proto::{Message, Value};
use yo3_server::duel::ClientRequest;
use yo3_server::duelcheck::selfplay;
use yo3_server::front::{Deck, DuelEntry, Hub, World};
use yo3_server::table::{Table, TagPlan, TagSeat};
use yo3_server::translate::CardStats;

use yo3_server::wire::{cmd::DIALOG, dialog::{OK, YES_NO}};

const DUEL: u32 = 7;

fn engine_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    if !dir.join("vendor/cardinfo.json").is_file() {
        eprintln!("engine not fetched; skipping");
        return None;
    }
    Some(dir)
}

struct Four {
    table: Table,
    hub: Arc<Mutex<Hub>>,
    inbox: Vec<UnboundedReceiver<Message>>,
    /// What the tests read already, by seat.
    log: [Vec<Message>; 4],
}

impl Four {
    fn sent(&mut self, seat: usize) -> Vec<Message> {
        let got: Vec<Message> = std::iter::from_fn(|| self.inbox[seat].try_recv().ok()).collect();
        self.log[seat].extend(got.iter().cloned());
        got
    }

    /// `seat`'s game says something; what it has got since it was last read.
    fn says(&mut self, seat: usize, request: ClientRequest) -> Vec<Message> {
        self.table.handle(seat, request);
        self.sent(seat)
    }

    fn hand(&mut self, seat: usize, hand: u32) -> Vec<Message> {
        self.says(seat, ClientRequest::Hand(hand))
    }

    fn choose(&mut self, seat: usize, order: u32) -> Vec<Message> {
        self.says(seat, ClientRequest::Order(order))
    }

    /// Nobody was sent anything since each was last read.
    fn silent(&mut self) -> bool {
        (0..4).map(|s| self.sent(s)).filter(|sent| !sent.is_empty()).count() == 0
    }
}

fn people(n: usize) -> TagPlan {
    TagPlan { seats: std::array::from_fn(|s| if s < n || s == 2 {
        TagSeat::Player { id: 1001 + s as u32, name: format!("Duelist {s}") }
    } else {
        TagSeat::Computer { npc: 120, name: "CPU".into() }
    }), partner_cards: false }
}

/// The table with everyone's deck, all seated.
fn seated(world: World, decks: [Deck; 4], seed: u64) -> Four {
    let mut four = empty(world, people(4), seed);
    for (s, deck) in decks.into_iter().enumerate() { sit(&mut four, s, deck); }
    four
}

fn empty(world: World, plan: TagPlan, seed: u64) -> Four {
    on(Arc::new(world), Arc::new(Mutex::new(Hub::default())), plan, seed)
}

/// The table of a server whose people are signed in.
fn on(world: Arc<World>, hub: Arc<Mutex<Hub>>, plan: TagPlan, seed: u64) -> Four {
    let quick = !world.npc_decks.is_empty();
    let mut table = Table::tag(world, hub.clone(), DUEL, plan, seed);
    // The line-up tests are about the table, not the bot: its rules alone, without the look-ahead.
    if quick { table.play_style(&serde_json::json!({ "brain": "rules" })) }
    Four { table, hub, inbox: (0..4).map(|_| unbounded_channel().1).collect(), log: Default::default() }
}

fn sit(four: &mut Four, seat: usize, deck: Deck) {
    let (tx, rx) = unbounded_channel();
    four.inbox[seat] = rx;
    let entry = DuelEntry { deck, duel_id: Some(DUEL), ..DuelEntry::default() };
    assert_eq!(four.table.sit(1001 + seat as u32, entry, tx), Some(seat));
}

/// The engine commands: (id, [param1..param4]).
fn commands(replies: &[Message]) -> Vec<(u32, [u32; 4])> {
    replies.iter().filter(|m| m.get("duelRequestName") == Some(&Value::U32(0x11))).map(|m| {
        let int = |k| m.get(k).and_then(Value::as_u32).unwrap();
        (int("id"), [int("param1"), int("param2"), int("param3"), int("param4")])
    }).collect()
}

/// The leaders' janken: team 0 wins and picks `order`.
fn janken(four: &mut Four, order: u32) {
    let mine = four.hand(0, 0);
    assert!(commands(&mine).iter().all(|(id, _)| *id != 1501), "one hand decides nothing");
    four.hand(2, 1);
    four.choose(0, order);
}

/// Rows 1 (Gene-Warped Warwolf) and 2 (Vorse Raider): level 4 Normal Monsters.
fn plain_world(engine: bool) -> Option<World> {
    let stats = |cid, atk| CardStats { cid, atk, def: 0, level: 4, attribute: 1, race: 1 };
    let cards: HashMap<u16, CardStats> = [(1, stats(6960, 2000)), (2, stats(5004, 1900))].into_iter().collect();
    let engine_dir = if engine { Some(engine_dir()?) } else { None };
    Some(World { cards, engine_dir, duel_check: true, ..World::new((1..=20).collect()) })
}

fn plain_decks() -> [Deck; 4] {
    [1, 2, 1, 2].map(|row| Deck { main: vec![row; 40], ..Deck::default() })
}

/// The cards the client is told of in its own side's hand, Deck or Extra Deck, by row.
fn own_pile_rows(messages: &[Message]) -> Vec<u32> {
    use yo3_server::wire::zone::{DECK, EXTRA, HAND};
    commands(messages).iter().filter(|(id, [_, row, _, place])| {
        *id == 1000 && *row != 0 && place & 1 == 0 && [HAND, DECK, EXTRA].contains(&(place >> 8 & 0xFF))
    }).map(|(_, p)| p[1]).collect()
}

#[test]
fn the_janken_waits_for_all_four_and_is_the_leaders() {
    let Some(world) = plain_world(false) else { return };
    let mut four = empty(world, people(4), 5);
    for (s, deck) in plain_decks().into_iter().enumerate().take(3) { sit(&mut four, s, deck); }
    assert!((0..3).all(|s| commands(&four.sent(s)).is_empty()), "one is missing");
    sit(&mut four, 3, plain_decks()[3].clone());
    // 1500's first parameter, which the game doesn't read (0x518D80), tells a partner's screen that it only watches.
    for (s, watches) in [(0, 0), (1, 1), (2, 0), (3, 1)] {
        assert_eq!(commands(&four.sent(s)), [(1500, [watches, 0, 0, 0])], "seat {s}");
    }
    // A partner's hand is no hand.
    four.hand(1, 0);
    assert!(four.silent());
    four.hand(0, 0);
    let theirs = four.hand(2, 1);
    assert_eq!(commands(&theirs), [(1501, [2, 0, 1, 0]), (1502, [0; 4])]);
    assert_eq!(commands(&four.sent(0)), [(1501, [1, 1, 0, 0]), (1502, [1, 0, 0, 0])]);
    assert_eq!(commands(&four.sent(1)), [(1501, [1, 1, 0, 0]), (1502, [0; 4])]);
    assert_eq!(commands(&four.sent(3)), [(1501, [2, 0, 1, 0]), (1502, [0; 4])]);
    four.choose(1, 1);
    assert!(four.silent(), "only the winner picks the order");
}

#[test]
fn the_partners_watch_every_throw_of_the_leaders_janken_as_it_happens() {
    let Some(world) = plain_world(true) else { return };
    let mut four = seated(world, plain_decks(), 5);
    for s in 0..4 { four.sent(s); }
    // A hand alone says nothing, to anyone.
    four.table.handle(0, ClientRequest::Hand(2));
    assert!(four.silent());
    // A draw, from each team's side; each scene asks again by itself (0x518F50).
    four.table.handle(2, ClientRequest::Hand(2));
    for s in 0..4 { assert_eq!(commands(&four.sent(s)), [(1501, [0, 2, 2, 0])], "seat {s}"); }
    // A decisive throw: only the winner's own screen chooses the order.
    four.table.handle(0, ClientRequest::Hand(0));
    four.table.handle(2, ClientRequest::Hand(1));
    for (s, seen, chooses) in [(0, [1, 1, 0, 0], 1), (1, [1, 1, 0, 0], 0), (2, [2, 0, 1, 0], 0), (3, [2, 0, 1, 0], 0)] {
        assert_eq!(commands(&four.sent(s)), [(1501, seen), (1502, [chooses, 0, 0, 0])], "seat {s}");
    }
    // A watching screen's hand or choice counts for nothing.
    four.table.handle(1, ClientRequest::Order(2));
    four.table.handle(3, ClientRequest::Hand(0));
    assert!(four.silent());
    four.table.handle(0, ClientRequest::Order(1));
    for (s, order) in [(0, 1), (1, 1), (2, 2), (3, 2)] {
        let sent = commands(&four.sent(s));
        assert_eq!(sent[0], (1503, [order, 0, 0, 0]), "seat {s}");
        assert!(sent[1..].iter().all(|(id, _)| !(1500..=1503).contains(id)), "the janken once: seat {s}");
    }
}

#[test]
fn a_partner_keeps_watching_when_its_leader_leaves_at_the_janken() {
    let Some(world) = plain_world(true) else { return };
    let mut four = seated(world, plain_decks(), 13);
    for s in 0..4 { four.sent(s); }
    four.table.leave(0);
    for hand in [0, 1, 2, 0, 1, 2, 0, 1, 2] {
        if four.table.waiting().is_some() { break }
        four.table.handle(2, ClientRequest::Hand(hand));
        four.table.handle(2, ClientRequest::Order(1));
    }
    let count = |sent: &[(u32, [u32; 4])], id| sent.iter().filter(|(i, _)| *i == id).count();
    let (mine, theirs) = (commands(&four.sent(1)), commands(&four.sent(2)));
    assert_eq!(count(&mine, 1501), count(&theirs, 1501), "every round");
    assert_eq!([1500, 1502, 1503].map(|id| count(&mine, id)), [0, 1, 1]);
}

#[test]
fn only_the_duelist_whose_turn_it_is_plays_and_their_partner_never_sees_their_cards() {
    let Some(world) = plain_world(true) else { return };
    let mut four = seated(world, plain_decks(), 9);
    janken(&mut four, 2);
    // Team 1 goes first: seats 2, 0, 3, 1 play turns 1 to 4, and so on.
    let mut turns = vec![];
    let mut told = [0; 4];
    for step in 0..400 {
        if four.table.is_over() { break }
        let Some(seat) = four.table.waiting() else { break };
        assert!(four.table.plays(seat), "seat {seat} is asked while its partner plays");
        if turns.last() != Some(&seat) { turns.push(seat) }
        for (s, n) in told.iter_mut().enumerate() {
            let rows = own_pile_rows(&four.sent(s));
            // Each seat's deck is one card, the partner's another.
            let mine = if s % 2 == 0 { 1 } else { 2 };
            assert!(rows.iter().all(|&r| r == mine), "seat {s} is told its partner's cards at step {step}: {rows:?}");
            *n += rows.len();
        }
        four.table.play_for_them();
    }
    assert!(told.iter().all(|&n| n >= 40), "everyone is told their own cards: {told:?}");
    assert!(four.table.problems.is_empty(), "{:?}", four.table.problems);
    assert!(turns.starts_with(&[2, 0, 3, 1]), "{turns:?}");
}

/// A duel of four whose leaders have row 1 (in the Extra Deck 3) and partners row 2 (4), partners' cards open or not.
fn with_extras(partner_cards: bool, seed: u64) -> Option<Four> {
    let mut world = plain_world(true)?;
    for (row, name) in [(3, "Gaia Knight, the Force of Earth"), (4, "Goyo Guardian")] {
        let cid = yo3_server::duelcheck::scenario::card(name);
        world.cards.insert(row, CardStats { cid, atk: 2600, def: 800, level: 6, attribute: 1, race: 1 });
    }
    let mut four = empty(world, TagPlan { partner_cards, ..people(4) }, seed);
    for (s, deck) in plain_decks().into_iter().enumerate() {
        let extra = vec![deck.main[0] + 2; 3];
        sit(&mut four, s, Deck { extra, ..deck });
    }
    janken(&mut four, 2);
    Some(four)
}

#[test]
fn partners_see_each_others_hand_and_extra_deck_and_opponents_never_do() {
    // The player's call (2026-12-28), the lobby's `cards`: the partner's cards by their rows as they come into play, the
    // hand open (the DLL's 0x5F2 without 0x20000, 0x5F4's third 0), and nothing of the opponents'.
    let Some(mut four) = with_extras(true, 9) else { return };
    let mut partners = [0; 4];
    for _ in 0..400 {
        if four.table.is_over() || four.table.waiting().is_none() { break }
        for (s, n) in partners.iter_mut().enumerate() {
            let sent = four.sent(s);
            *n += own_pile_rows(&sent).iter().filter(|&&r| r % 2 == if s % 2 == 0 { 0 } else { 1 }).count();
            for (id, p) in commands(&sent) {
                use yo3_server::wire::zone::{DECK, EXTRA, HAND};
                let theirs = id == 1000 && p[3] & 1 == 1 && [HAND, DECK, EXTRA].contains(&(p[3] >> 8 & 0xFF));
                assert!(!theirs || p[1] == 0, "seat {s} is told an opponent's card: {p:?}");
                assert!(id != 0x5F2 || p[1] & 0x20000 == 0, "a closed hand: {p:?}");
                assert!(id != 0x5F4 || p[2] == 0, "a hand opened or closed: {p:?}");
            }
        }
        four.table.play_for_them();
    }
    assert!(partners.iter().all(|&n| n >= 40), "everyone is told their partner's cards: {partners:?}");
    assert!(four.table.problems.is_empty(), "{:?}", four.table.problems);
}

#[test]
fn everyone_sees_the_swords_of_who_can_attack() {
    // The player's call (2026-12-28): while a duelist chooses in the Battle Phase (command 4 mode 3), every other client
    // is told the monsters that can attack (0x5FB {zones, held}), once per question: the partner's on their own side
    // (bits 0-4), the opponents' across (bits 16-20). Their own client draws them itself.
    let Some(mut four) = with_extras(false, 9) else { return };
    let mut most = 0;
    for _ in 0..400 {
        let (false, Some(asked)) = (four.table.is_over(), four.table.waiting()) else { break };
        let sent: Vec<_> = (0..4).map(|s| commands(&four.sent(s))).collect();
        let battle = sent[asked].iter().any(|(id, p)| *id == 4 && p[0] == 3);
        let mut seen = None;
        for (s, commands) in sent.iter().enumerate() {
            let told: Vec<_> = commands.iter().filter(|(id, _)| *id == 0x5FB).map(|(_, p)| (p[0], p[1])).collect();
            assert_eq!(told.len(), usize::from(battle && s != asked), "seat {s}, {asked} asked in battle: {battle}");
            for (zones, held) in told {
                assert_eq!(held, 0, "a person takes their own time");
                let own = if s == asked ^ 1 { 0x1F } else { 0x1F << 16 };
                assert_eq!(zones & !own, 0, "seat {s} sees them on the attackers' side");
                assert_eq!(zones.count_ones(), *seen.get_or_insert(zones.count_ones()), "the same monsters for everyone");
                most = most.max(zones.count_ones());
            }
        }
        four.table.play_for_them();
    }
    assert!(most >= 2, "several can attack at some time: {most}");
    assert!(four.table.problems.is_empty(), "{:?}", four.table.problems);
}

#[test]
fn someone_who_leaves_is_played_by_the_computer_and_a_team_that_leaves_loses() {
    let Some(world) = plain_world(true) else { return };
    let mut four = seated(world, plain_decks(), 11);
    janken(&mut four, 1);
    assert_eq!(four.table.waiting(), Some(0));
    four.table.leave(0);
    assert!(!four.table.is_over());
    assert!(four.table.waiting().is_some_and(|s| s != 0), "the computer played seat 0's turn");
    for s in 1..4 { four.sent(s); }
    four.table.leave(1);
    assert!(four.table.is_over());
    for s in [2, 3] {
        assert!(commands(&four.sent(s)).iter().any(|(id, p)| *id == 2 && p[..2] == [1, 14]), "seat {s} won by disconnection");
    }
    assert!(four.table.problems.is_empty(), "{:?}", four.table.problems);
}

#[test]
fn a_leader_who_leaves_at_the_janken_leaves_it_to_the_computer() {
    let Some(world) = plain_world(true) else { return };
    let mut four = seated(world, plain_decks(), 13);
    four.table.leave(0);
    // The computer threw for team 0; seat 2 answers until somebody won, and picks the order if it did.
    for hand in [0, 1, 2, 0, 1, 2, 0, 1, 2] {
        if four.table.waiting().is_some() { break }
        four.hand(2, hand);
        four.choose(2, 1);
        // After a draw the computer throws again by itself.
    }
    assert!(four.table.waiting().is_some(), "the duel began");
    assert!(commands(&four.sent(1)).iter().any(|(id, _)| *id == 1503), "the partner's screen went on");
}

#[test]
fn people_who_never_come_are_replaced_and_two_people_play_two_computers() {
    let Some(world) = plain_world(true) else { return };
    let mut four = empty(world, people(4), 15);
    for s in [0, 2, 3] { sit(&mut four, s, plain_decks()[s].clone()); }
    four.table.tick(Instant::now());
    assert!(commands(&four.sent(0)).is_empty());
    four.table.tick(Instant::now() + Duration::from_secs(91));
    assert_eq!(commands(&four.sent(0)), [(1500, [0; 4])], "the janken without the one who never came");
}

/// The seats of `mask`'s bits are people, the others the computer's.
fn line_up(mask: u8) -> TagPlan {
    TagPlan { seats: std::array::from_fn(|s| if mask >> s & 1 == 1 {
        TagSeat::Player { id: 1001 + s as u32, name: format!("Duelist {s}") }
    } else {
        TagSeat::Computer { npc: 120 + 3 * s as u32, name: format!("CPU {s}") }
    }), partner_cards: false }
}

/// The plain world whose four characters each have a deck.
fn world_with_computers() -> Option<World> {
    let mut world = plain_world(true)?;
    world.npcs = (0..4).map(|s| 120 + 3 * s).collect();
    // Short duels: a few attacks end them.
    world.test_lp = Some(4000);
    world.npc_decks = world.npcs.iter().copied().zip(plain_decks()).collect();
    Some(world)
}

fn people_of(mask: u8) -> impl Iterator<Item = usize> {
    (0..4).filter(move |s| mask >> s & 1 == 1)
}

/// The end each person's game was told (1 won, 2 lost, 3 a draw).
fn ends(messages: &[Message]) -> Vec<u32> {
    commands(messages).iter().filter(|(id, _)| *id == 2).map(|(_, p)| p[0]).collect()
}

/// Throws and picks for whoever is asked until the duel is open (a dozen rounds: draws happen).
fn open_duel(four: &mut Four, mask: u8, seed: u64) {
    for round in 0..40 {
        if four.table.waiting().is_some() || four.table.is_over() { return }
        for s in people_of(mask) {
            four.hand(s, (if s < 2 { seed } else { round } % 3) as u32);
            four.choose(s, 1 + (seed % 2) as u32);
        }
    }
}

impl Four {
    /// Everything seat `s`'s game got so far.
    fn all(&mut self, s: usize) -> &[Message] {
        self.sent(s);
        &self.log[s]
    }
}

#[test]
fn every_line_up_of_people_and_computers_plays_to_its_end() {
    let only = std::env::var("YO3_LINE_UP").ok().and_then(|m| u8::from_str_radix(&m, 2).ok());
    for mask in (1..16u8).filter(|m| only.is_none_or(|o| o == *m)) {
        let began = Instant::now();
        let Some(world) = world_with_computers() else { return };
        let mut four = empty(world, line_up(mask), 100 + u64::from(mask));
        for s in people_of(mask) { sit(&mut four, s, plain_decks()[s].clone()); }
        open_duel(&mut four, mask, u64::from(mask));
        let mut asked = [false; 4];
        for step in 0..2000 {
            if four.table.is_over() { break }
            let seat = four.table.waiting().unwrap_or_else(|| panic!("line-up {mask:04b}: nobody is asked at step {step}"));
            assert!(mask >> seat & 1 == 1, "line-up {mask:04b}: a computer's seat {seat} is waited for");
            asked[seat] = true;
            four.table.play_for_them();
        }
        eprintln!("line-up {mask:04b}: {:?}, asked {asked:?}", began.elapsed());
        assert!(four.table.is_over(), "line-up {mask:04b} never ends");
        assert!(four.table.problems.is_empty(), "line-up {mask:04b}: {:?}", four.table.problems);
        assert!(people_of(mask).all(|s| asked[s]), "line-up {mask:04b}: {asked:?}");
        let ended: Vec<(usize, Vec<u32>)> = people_of(mask).map(|s| (s, ends(four.all(s)))).collect();
        assert!(ended.iter().all(|(_, e)| e.len() == 1), "line-up {mask:04b}: one end each: {ended:?}");
        for (a, ea) in &ended { for (b, eb) in &ended {
            let same = if a / 2 == b / 2 { ea == eb } else { matches!((ea[0], eb[0]), (1, 2) | (2, 1) | (3, 3)) };
            assert!(same, "line-up {mask:04b}: {ended:?}");
        } }
    }
}

/// The duel of `mask`'s people against each other and the computers, played to its end by itself.
fn play_out(four: &mut Four, mask: u8, seed: u64) {
    open_duel(four, mask, seed);
    for _ in 0..2000 {
        if four.table.is_over() { return }
        four.table.play_for_them();
    }
    panic!("line-up {mask:04b} never ends");
}

#[test]
fn people_watch_a_tag_duel_from_its_start_or_later_and_see_no_hidden_card() {
    use yo3_server::translate::{ATTACKERS, TAG_FACE, TAG_SLIDE};
    use yo3_server::wire::zone::{DECK, EXTRA, HAND};
    // Four people; two people whose team the computer's faces; and a team that the computer leads, seen from the other.
    for (mask, seat) in [(0b1111u8, 0usize), (0b0011, 0), (0b1110, 2)] {
        let Some(world) = world_with_computers() else { return };
        let mut four = empty(world, line_up(mask), 40 + u64::from(mask));
        for s in people_of(mask) { sit(&mut four, s, plain_decks()[s].clone()); }
        let watch = |four: &mut Four| { let (tx, rx) = unbounded_channel(); four.table.watch(tx); rx };
        let mut early = watch(&mut four);
        open_duel(&mut four, mask, u64::from(mask));
        // Whoever comes in the third turn is shown the duel so far.
        for _ in 0..12 { if !four.table.is_over() { four.table.play_for_them(); } }
        let mut late = watch(&mut four);
        for _ in 0..2000 { if four.table.is_over() { break } four.table.play_for_them(); }
        let seen = |rx: &mut UnboundedReceiver<Message>| commands(&std::iter::from_fn(|| rx.try_recv().ok()).collect::<Vec<_>>());
        let (mut early, mut late) = (seen(&mut early), seen(&mut late));
        // Who can attack is told as it is asked, not again to whoever comes later; a computer's is held on screen.
        let mut told: Vec<_> = early.extract_if(.., |(id, _)| *id == ATTACKERS).map(|(_, p)| p).collect();
        late.retain(|(id, _)| *id != ATTACKERS);
        told.retain(|p| p[0] != 0);
        assert!(told.iter().any(|p| p[0] & 0x1F != 0) && told.iter().any(|p| p[0] >> 16 != 0), "line-up {mask:04b}: both teams' {told:x?}");
        assert_eq!(told.iter().any(|p| p[1] == 1), mask != 0b1111, "line-up {mask:04b}: {told:x?}");
        assert_eq!(early, late, "line-up {mask:04b}: both watched the same duel");
        assert_eq!(ends_of(&early), ends(four.all(seat)), "line-up {mask:04b}: seen from seat {seat}'s side");
        let hidden = |place: u32| [HAND, DECK, EXTRA].contains(&(place >> 8 & 0xFF));
        assert!(early.iter().all(|(id, [_, row, _, place])| *id != 1000 || *row == 0 || !hidden(*place)), "line-up {mask:04b}: a hidden card is told");
        assert!(early.iter().any(|(id, _)| *id == TAG_FACE), "line-up {mask:04b}: who plays now");
        let slides: Vec<_> = early.iter().filter(|(id, _)| *id == TAG_SLIDE).collect();
        assert!(!slides.is_empty() && slides.iter().all(|(_, p)| p[2] == 0), "line-up {mask:04b}: partners' cards slide face down: {slides:?}");
    }
}

fn ends_of(commands: &[(u32, [u32; 4])]) -> Vec<u32> {
    commands.iter().filter(|(id, _)| *id == 2).map(|(_, p)| p[0]).collect()
}

/// A kept duel log: its list's names, each side's (player id, name, record, country) and the commands.
type Kept = ([String; 2], [(u32, String, [u32; 3], Vec<u8>); 2], Vec<(u32, [u32; 4])>);

fn read_log(bytes: &[u8]) -> Kept {
    let int = |b: &[u8], at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap());
    let text = |b: &[u8]| String::from_utf8(b.iter().copied().take_while(|c| *c != 0).collect()).unwrap();
    let body: Vec<u8> = bytes[360..].chunks(2).flat_map(|p| std::iter::repeat_n(p[0], p[1] as usize)).collect();
    // The header's names end where its comment begins; its length is the body's.
    let names = [36, 68].map(|at| text(&bytes[at..at + 32]));
    let sides = [80, 80 + 0x21D0].map(|at| {
        let b = &body[at..];
        (int(b, 0), text(&b[44..76]), [32, 36, 40].map(|k| int(b, k)), b[204..208].to_vec())
    });
    let commands = body[80 + 2 * 0x21D0 + 4..].chunks(24).map(|c| (int(c, 0), [8, 12, 16, 20].map(|k| int(c, k)))).collect();
    (names, sides, commands)
}

#[test]
fn everyone_who_plays_a_tag_duel_to_its_end_keeps_its_replay() {
    use yo3_server::translate::{TAG_FACE, TAG_NAME};
    for (n, (mask, alone)) in [(0b1111u8, false), (0b0011, false), (0b0101, false), (0b1101, true)].into_iter().enumerate() {
        let Some(mut world) = world_with_computers() else { return };
        world.token_rows.clear();
        let dir = std::env::temp_dir().join(format!("yo3-tag-replay-{}-{n}", std::process::id()));
        let mut plan = line_up(mask);
        if alone { plan.seats[1] = TagSeat::Nobody; }
        let mut four = empty(world, plan.clone(), 60 + n as u64);
        four.hub.lock().unwrap().keep_duel_logs(&dir, 8080);
        for s in people_of(mask) { sit(&mut four, s, plain_decks()[s].clone()); }
        play_out(&mut four, mask, n as u64);
        let logs = yo3_server::store::duel_log_names(&dir).unwrap();
        for s in people_of(mask) {
            let file = logs.iter().find(|l| l.ends_with(&format!("-{}.dlog", 1001 + s))).unwrap_or_else(|| panic!("line-up {mask:04b}: no log of seat {s}: {logs:?}"));
            let (names, sides, commands) = read_log(&yo3_server::store::duel_log(&dir, file).unwrap().unwrap());
            // Whoever went first is first; 1503 {1} says so to the client's own side.
            let first = if sides[0].1 == plan.seats[0].name() { 0 } else { 1 };
            for (i, t) in [first, 1 - first].into_iter().enumerate() {
                let (leader, partner) = (&plan.seats[t * 2], &plan.seats[t * 2 + 1]);
                // Both names where the list's column has the room ("CPU 2 & CPU 3"), else the leader's.
                let both = format!("{} & {}", leader.name(), partner.name());
                let fits = *partner != TagSeat::Nobody && both.len() <= 17;
                assert_eq!(names[i], if fits { both } else { leader.name().to_string() }, "line-up {mask:04b}");
                assert_eq!(sides[i].1, leader.name());
                let computer = |s: &TagSeat| if let TagSeat::Computer { npc, .. } = s { *npc } else { 0 };
                assert_eq!(sides[i].3.starts_with(b"\x01N"), computer(leader) != 0, "line-up {mask:04b}: a character's side is marked");
                if computer(leader) != 0 {
                    assert_eq!(sides[i].2, [computer(&plan.seats[(1 - t) * 2 + 1]), computer(partner), 0], "line-up {mask:04b}: the partners' models");
                }
                // The partner's name comes with the replay's own commands.
                let told: Vec<u8> = commands.iter().filter(|(id, p)| *id == TAG_NAME && p[0] & 0xFF == i as u32).flat_map(|(_, p)| p[1..].iter().flat_map(|w| w.to_le_bytes())).collect();
                assert_eq!(String::from_utf8(told.into_iter().take_while(|b| *b != 0).collect()).unwrap(), partner.name(), "line-up {mask:04b}");
                assert_eq!(commands.iter().any(|(id, p)| *id == TAG_FACE && p[0] & 1 == i as u32), *partner != TagSeat::Nobody);
            }
            assert_eq!(ends_of(&commands).len(), 1, "line-up {mask:04b}: the duel's end");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// The avatar each side's partner has by a client's commands, whole (`translate::TAG_AVATAR`), before anyone is shown.
fn looks_told(commands: &[(u32, [u32; 4])]) -> [Vec<u8>; 2] {
    use yo3_server::translate::{TAG_AVATAR, TAG_FACE};
    let opening = commands.iter().take_while(|(id, _)| *id != TAG_FACE);
    let mut told: [Vec<u8>; 2] = Default::default();
    for (_, [head, words @ ..]) in opening.filter(|(id, _)| *id == TAG_AVATAR) {
        let (avatar, len) = (&mut told[(head & 0xFF) as usize], (head >> 16) as usize);
        assert_eq!(avatar.len(), (head >> 8 & 0xFF) as usize * 12, "the parts come in turn");
        avatar.extend(words.iter().flat_map(|w| w.to_le_bytes()));
        avatar.truncate(len);
    }
    assert!(commands.iter().filter(|(id, _)| *id == TAG_AVATAR).count() == told.iter().map(|a| a.len().div_ceil(12)).sum::<usize>(), "once, at the opening");
    told
}

#[test]
fn everyone_is_told_what_the_partners_who_are_people_look_like() {
    // Three people and a computer (Duelist 0 with 1, Duelist 2 with the computer), a watcher, and each replay.
    let Some(world) = world_with_computers() else { return };
    let server = common::Server::with_world(world);
    let dir = std::env::temp_dir().join(format!("yo3-tag-looks-{}", std::process::id()));
    server.hub.lock().unwrap().keep_duel_logs(&dir, 8080);
    let mut fronts: Vec<_> = [0, 1, 2].map(|s| server.join(1001 + s, &format!("Duelist {s}"))).into();
    // Each has their own looks: the default avatar with another first part, by Avatar Settings.
    let looks: Vec<Vec<u8>> = fronts.iter_mut().zip(1001..).map(|(front, id)| {
        let of = || server.hub.lock().unwrap().avatar_of(id).expect("an avatar");
        let mut look = of();
        look[1] ^= id as u8;
        front.send(common::req_with(0x2CEF, &[("avatar1", Value::Bin(look.clone()))]));
        assert_eq!(of(), look);
        look
    }).collect();
    let mut four = on(server.world.clone(), server.hub.clone(), line_up(0b0111), 5);
    let (tx, mut watcher) = unbounded_channel();
    four.table.watch(tx);
    for s in 0..3 { sit(&mut four, s, plain_decks()[s].clone()); }
    play_out(&mut four, 0b0111, 1);
    let none = Vec::new();
    // By seat: the other of one's own team, then the partner of the other team's leader.
    for (seat, want) in [[&looks[1], &none], [&looks[0], &none], [&none, &looks[1]]].into_iter().enumerate() {
        four.sent(seat);
        let told = looks_told(&commands(&four.log[seat]));
        assert_eq!([&told[0], &told[1]], want, "seat {seat}");
    }
    let seen = commands(&std::iter::from_fn(|| watcher.try_recv().ok()).collect::<Vec<_>>());
    assert_eq!(looks_told(&seen), [looks[1].clone(), vec![]], "the watcher");
    let logs = yo3_server::store::duel_log_names(&dir).unwrap();
    assert_eq!(logs.len(), 3);
    for file in &logs {
        let (_, sides, commands) = read_log(&yo3_server::store::duel_log(&dir, file).unwrap().unwrap());
        let mut want = [looks[1].clone(), vec![]];
        if sides[0].1 != "Duelist 0" { want.reverse(); }
        assert_eq!(looks_told(&commands), want, "the replay");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn someone_who_left_keeps_no_replay_and_the_others_still_see_their_name() {
    let Some(world) = world_with_computers() else { return };
    let dir = std::env::temp_dir().join(format!("yo3-tag-left-{}", std::process::id()));
    let mut four = empty(world, line_up(0b1111), 77);
    four.hub.lock().unwrap().keep_duel_logs(&dir, 8080);
    for s in 0..4 { sit(&mut four, s, plain_decks()[s].clone()); }
    open_duel(&mut four, 0b1111, 3);
    four.table.leave(0);
    for _ in 0..2000 { if four.table.is_over() { break } four.table.play_for_them(); }
    let logs = yo3_server::store::duel_log_names(&dir).unwrap();
    assert_eq!(logs.len(), 3, "{logs:?}");
    let (_, sides, _) = read_log(&yo3_server::store::duel_log(&dir, &logs[0]).unwrap().unwrap());
    assert!(sides.iter().any(|s| s.1 == "Duelist 0" && s.0 == 1001), "{sides:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_computers_characters_speak_to_everyone_across_and_say_goodbye_to_their_partner() {
    let Some(mut world) = world_with_computers() else { return };
    world.test_lp = Some(1000);
    let server = common::Server::with_world(world);
    let dir = std::env::temp_dir().join(format!("yo3-tag-said-{}", std::process::id()));
    server.hub.lock().unwrap().keep_duel_logs(&dir, 8080);
    let mut fronts: Vec<_> = [0, 1, 2].map(|s| server.join(1001 + s, &format!("Duelist {s}"))).into();
    // Duelists 0 and 1 against Duelist 2 and Joey, who has lines; a computer without a character's lines says nothing.
    let mut plan = line_up(0b0111);
    plan.seats[3] = TagSeat::Computer { npc: 123, name: "Joey Wheeler".into() };
    let mut four = on(server.world.clone(), server.hub.clone(), plan, 21);
    for s in 0..3 { sit(&mut four, s, plain_decks()[s].clone()); }
    play_out(&mut four, 0b0111, 0);
    let mut said = [vec![], vec![], vec![]];
    let mut replays = 0;
    // Each line goes when the games would be showing its moment; the last word is the last of a duel played at once.
    for _ in 0..90 {
        std::thread::sleep(Duration::from_secs(1));
        // The partner is told last: whoever has the last word, the others have it.
        for (front, said) in fronts.iter_mut().zip(&mut said).rev() {
            let pushed = front.pushed();
            replays += pushed.iter().filter(|m| m.request() == Some(0x2009) && format!("{m:?}").contains("dlogURL")).count();
            said.extend(pushed.iter().filter(|m| m.request() == Some(0x2455)).flat_map(|m| m.items.clone()).filter_map(|l| {
                let text = |k: &str| l.get(k).and_then(Value::as_str).map(|t| t.to_string());
                Some((l.get("chat_type")?.as_u32()?, text("pname")?, text("chat_str")?))
            }).filter(|(_, who, _)| who == "Joey Wheeler"));
        }
        if !said[2].is_empty() { break }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(replays, 3, "each result screen has its replay to download");
    let [a, b, own] = said;
    assert!(!a.is_empty() && a.iter().all(|(tab, ..)| *tab == 4), "the Opponent tab: {a:?}");
    assert_eq!(a, b, "both across from Joey read the same words");
    assert_eq!(own.iter().map(|(tab, ..)| *tab).collect::<Vec<_>>(), [5], "one last word to Joey's own partner: {own:?}");
    assert_eq!(own[0].2, a.last().unwrap().2);
}

#[test]
fn a_janken_player_who_leaves_never_stops_the_duel() {
    // Two people against two computers, and four people whose janken players both leave: draws are thrown again.
    for (mask, leavers) in [(0b0011u8, vec![0usize]), (0b1111, vec![0, 2]), (0b1111, vec![2, 0]), (0b0111, vec![0])] {
        for seed in 0..12 {
            let Some(world) = world_with_computers() else { return };
            let mut four = empty(world, line_up(mask), seed * 7 + 1);
            for s in people_of(mask) { sit(&mut four, s, plain_decks()[s].clone()); }
            for &s in &leavers { four.table.leave(s); }
            let mut now = Instant::now();
            for _ in 0..40 {
                if four.table.waiting().is_some() { break }
                now += Duration::from_secs(60);
                four.table.tick(now);
            }
            assert!(four.table.waiting().is_some(), "line-up {mask:04b}, {leavers:?} gone, seed {seed}: the duel never opens");
        }
    }
}

#[test]
fn a_draw_gives_everyone_their_time_to_throw_again() {
    // Seat 2 threw, seat 0 ran out of time: the server throws for seat 0 alone, and a draw starts a new round for both.
    for seed in 0..12 {
        let Some(world) = plain_world(false) else { return };
        let mut four = seated(world, plain_decks(), seed * 5 + 1);
        four.hand(2, 0);
        four.table.tick(Instant::now() + Duration::from_secs(60));
        let rounds = commands(&four.sent(0)).iter().filter(|(id, _)| *id == 1501).count();
        assert_eq!(rounds, 1, "seed {seed}");
        // A draw: seat 0 throwing first in the new round decides nothing yet.
        four.silent();
        if [0, 2].into_iter().all(|s| four.choose(s, 1).is_empty()) && four.silent() {
            four.hand(0, 1);
            assert!(four.silent(), "seed {seed}: seat 2 was thrown for again");
        }
    }
}

#[test]
fn people_leaving_at_any_moment_never_break_or_stop_the_duel() {
    let duels: u64 = std::env::var("YO3_CHECK_DUELS").ok().and_then(|n| n.parse().ok()).unwrap_or(24);
    for seed in 0..duels {
        let Some(world) = world_with_computers() else { return };
        let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = |n: u64| { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; rng % n };
        let mask = (1 + next(15)) as u8;
        let mut four = empty(world, line_up(mask), seed + 1);
        let mut here: Vec<usize> = people_of(mask).collect();
        for s in here.clone() {
            // Some never come, some go before the others came.
            if next(8) == 0 { continue }
            if four.table.is_over() { break }
            sit(&mut four, s, plain_decks()[s].clone());
            if next(8) == 0 { four.table.leave(s); }
        }
        let mut now = Instant::now() + Duration::from_secs(91);
        four.table.tick(now);
        for step in 0..3000 {
            if four.table.is_over() { break }
            now += Duration::from_millis(500);
            // Whatever anyone sends, only the one asked is heard.
            if let Some(&s) = here.get(next(4) as usize) {
                match next(3) {
                    0 => { four.hand(s, next(3) as u32); }
                    1 => { four.choose(s, 1 + next(2) as u32); }
                    _ => four.table.settled(s, next(50) as u32, now),
                }
            }
            if next(40) == 0 && !here.is_empty() {
                let s = here.remove(next(here.len() as u64) as usize);
                four.table.leave(s);
                continue;
            }
            match four.table.waiting() {
                Some(_) => four.table.play_for_them(),
                None => { now += Duration::from_secs(30); four.table.tick(now) }
            }
            assert!(four.table.problems.is_empty(), "seed {seed}, line-up {mask:04b}, step {step}: {:?}", four.table.problems);
        }
        assert!(four.table.is_over(), "seed {seed}, line-up {mask:04b}: the duel hangs");
        for s in here {
            let ended = ends(four.all(s));
            assert!(ended.len() <= 1, "seed {seed}: seat {s} ends once: {ended:?}");
        }
    }
}

fn duel_request(name: u32, fields: &[(&str, u32)]) -> Message {
    fields.iter().fold(Message::reply(0x200C).with("duelRequestName", Value::U32(name)), |m, (k, v)| m.with(k, Value::U32(*v)))
}

#[test]
fn a_team_surrenders_together_and_someone_with_a_computer_alone() {
    for (mask, agree) in [(0b1111u8, true), (0b1101, false)] {
        let Some(mut world) = world_with_computers() else { return };
        world.test_lp = Some(60_000);
        let mut four = empty(world, line_up(mask), 21);
        for s in people_of(mask) { sit(&mut four, s, plain_decks()[s].clone()); }
        open_duel(&mut four, mask, 0);
        // Seat `s` surrenders as soon as its Deck's menu asks "Do you surrender?" (Yes/No, not the early OK dialog).
        let surrender = |four: &mut Four, s: usize| {
            for _ in 0..400 {
                if four.table.waiting() == Some(s) {
                    four.sent(s);
                    let click = ClientRequest::of(&duel_request(2, &[("CommandID", 10), ("player", 0), ("position", 0xD), ("index", 0)])).unwrap();
                    let asked = commands(&four.says(s, click));
                    let ok = |k: u32| asked.iter().any(|(id, p)| *id == DIALOG && p[0] == k);
                    if ok(YES_NO) {
                        return four.says(s, ClientRequest::DialogResult(1));
                    }
                    if ok(OK) { four.says(s, ClientRequest::DialogResult(1)); }
                }
                four.table.play_for_them();
            }
            panic!("line-up {mask:04b}: seat {s} is never offered Surrender");
        };
        let after = surrender(&mut four, 0);
        assert_eq!(four.table.is_over(), !agree, "line-up {mask:04b}");
        if agree {
            assert!(!after.is_empty() && four.table.waiting() == Some(0), "the turn goes on");
            // Their partner is asked in a window (a chat line was missed: a player's report, 2026-12-27), once however
            // often they are told.
            let asked = |four: &mut Four| commands(&four.sent(1)).iter().filter(|(id, p)| *id == DIALOG && p[0] == YES_NO).count();
            assert_eq!(asked(&mut four), 1);
            surrender(&mut four, 0);
            assert_eq!(asked(&mut four), 0, "their window is still open");
            // No: the duel goes on, and they may be asked again.
            four.says(1, ClientRequest::DialogResult(0));
            assert!(!four.table.is_over());
            surrender(&mut four, 0);
            assert_eq!(asked(&mut four), 1);
            four.says(1, ClientRequest::DialogResult(1));
        }
        assert!(four.table.is_over());
        for s in people_of(mask) { assert_eq!(ends(four.all(s)), [if s < 2 { 2 } else { 1 }], "line-up {mask:04b}, seat {s}"); }
    }
}

/// Four seeded decks of effect cards, everyone's choices the duel bot's, every view checked after each step.
fn self_play(part: u64) { self_play_of(part, None) }

/// [`self_play`] with nobody in seat `empty`: one duelist against two.
fn self_play_of(part: u64, empty_seat: Option<usize>) {
    let Some(dir) = engine_dir() else { return };
    let per: u64 = std::env::var("YO3_CHECK_DUELS").ok().and_then(|n| n.parse().ok()).unwrap_or(2);
    let seeds = match std::env::var("YO3_CHECK_SEED").ok().and_then(|n| n.parse::<u64>().ok()) {
        Some(seed) if part == 0 => seed..seed + 1,
        Some(_) => return,
        None => part * per..(part + 1) * per,
    };
    let (mut failures, mut turns) = (vec![], 0);
    for seed in seeds {
        let decks = [0, 1, 2, 3].map(|k| selfplay::deck(seed * 4 + k + 11_000));
        let of = |k: usize| (&decks[k].0[..], &decks[k].1[..]);
        let (mut cards, tokens) = selfplay::plain_cards(&dir, &[of(0), of(1)]);
        cards.extend(selfplay::plain_cards(&dir, &[of(2), of(3)]).0);
        let world = World { cards, token_rows: tokens, engine_dir: Some(dir.clone()), duel_check: true, ..World::new((1..=20).collect()) };
        let decks = decks.map(|(main, extra)| Deck { main, extra, ..Deck::default() });
        let mut plan = people(4);
        if let Some(s) = empty_seat { plan.seats[s] = TagSeat::Nobody }
        // Every other duel with Destiny Draw, some of everyone's cards tagged and little LP.
        let destiny = seed % 2 == 0;
        let world = if destiny { World { test_lp: Some(2000), ..world } } else { world };
        if destiny { world.settings.set("destiny-draw", "on").unwrap(); }
        let mut four = empty(world, plan, seed * 2 + 1);
        for (s, deck) in decks.iter().enumerate().filter(|_| destiny) {
            let tags = deck.main.iter().step_by(4).map(|&row| (row, 16)).collect();
            four.hub.lock().unwrap().card_tags.write(1001 + s as u32, &tags).unwrap();
        }
        for (s, deck) in decks.into_iter().enumerate().filter(|(s, _)| Some(*s) != empty_seat) { sit(&mut four, s, deck); }
        janken(&mut four, 1 + (seed % 2) as u32);
        let mut seen = [0; 4];
        for step in 0..1500 {
            if four.table.is_over() || !four.table.problems.is_empty() { break }
            let Some(seat) = four.table.waiting() else {
                failures.push(format!("seed {seed}: nobody is asked at step {step}"));
                break;
            };
            seen[seat] += 1;
            // Every third duel, one leaves in the middle and the computer goes on.
            if seed % 3 == 2 && step == 60 { four.table.leave(if empty_seat == Some(3) { 1 } else { 3 }); continue }
            four.table.play_for_them();
        }
        turns += seen.iter().filter(|&&n| n > 0).count();
        failures.extend(four.table.problems.iter().map(|p| format!("seed {seed}: {p}")));
    }
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n\n"));
    assert!(turns > 0);
}

#[test]
fn self_played_tag_duels_part_0() { self_play(0) }
#[test]
fn self_played_tag_duels_part_1() { self_play(1) }
#[test]
fn self_played_tag_duels_part_2() { self_play(2) }

/// The timers messages (duelRequestName 0x14): whose pair runs (0 the client's own side), whether it runs, and that
/// side's and the other's turn and total clocks.
fn timers(messages: &[Message]) -> Vec<[u32; 6]> {
    messages.iter().filter(|m| m.get("duelRequestName") == Some(&Value::U32(0x14)) && m.get("timerKind") != Some(&Value::U32(4)))
        .map(|m| ["timerKind", "start", "count1", "total1", "count2", "total2"].map(|k| m.get(k).and_then(Value::as_u32).unwrap())).collect()
}

#[test]
fn the_clocks_are_the_teams_and_running_out_loses_for_both_partners() {
    let Some(world) = plain_world(true) else { return };
    let mut four = seated(World { test_times: Some((60, 100)), ..world }, plain_decks(), 21);
    janken(&mut four, 1);
    assert_eq!(four.table.waiting(), Some(0));
    for s in 1..4 { four.sent(s); }
    // Held while the asked client plays its batch: each screen has its own side first, the total twice a duelist's.
    for s in 0..4 {
        let last = *timers(four.all(s)).last().expect("clocks");
        assert_eq!(last, [s as u32 / 2, 0, 60, 200, 60, 200], "seat {s}");
    }
    let marker = |m: &[Message]| commands(m).iter().rfind(|(id, _)| *id == 0x5F1).map(|(_, p)| p[0]);
    let seq = marker(four.all(0)).expect("the asked client says when it has played its batch");
    assert!((1..4).all(|s| marker(four.all(s)).is_none()), "and nobody else is asked");
    let now = Instant::now();
    four.silent();
    for s in 1..4 { four.table.settled(s, seq, now); }
    assert!(four.silent(), "a partner can't start or restart them");
    four.table.settled(0, seq, now);
    for s in 0..4 { assert_eq!(timers(&four.sent(s))[0][..2], [s as u32 / 2, 1], "seat {s}'s clocks run"); }
    // Turns go round: each starts with a full turn clock for its team.
    for seat in [2, 1, 3, 0] {
        while four.table.waiting() != Some(seat) { four.table.play_for_them(); }
        for s in 0..4 { four.sent(s); }
        let [kind, _, turn, ..] = *timers(four.all(seat)).last().unwrap();
        assert_eq!((kind, turn), (0, 60), "seat {seat}");
    }
    // Seat 0 thinks too long: both of team 0 lose by time (reason 11), both of team 1 win.
    four.table.tick(Instant::now() + Duration::from_secs(50));
    assert!(!four.table.is_over());
    four.table.tick(Instant::now() + Duration::from_secs(90));
    assert!(four.table.is_over());
    for s in 0..4 {
        let end = commands(&four.sent(s)).into_iter().rfind(|(id, _)| *id == 2).expect("the duel's end");
        assert_eq!(end.1[..2], [if s < 2 { 2 } else { 1 }, 11], "seat {s}");
    }
    assert!(four.table.problems.is_empty(), "{:?}", four.table.problems);
}

/// The duel ending on a batch where nobody is asked any more: the clock of whoever was asked last stops on every screen
/// (it counted on, with "Now Thinking", through a computer's winning turn: live, 2026-12-24).
#[test]
fn the_clocks_stop_when_the_duel_ends_issue_97() {
    let Some(world) = plain_world(true) else { return };
    let mut four = seated(World { test_times: Some((60, 100)), test_lp: Some(1000), ..world }, plain_decks(), 25);
    four.table.play_style(&serde_json::json!({ "brain": "rules" }));
    janken(&mut four, 1);
    let mut last = [[9; 6]; 4];
    for _ in 0..1000 {
        if four.table.is_over() { break }
        let seat = four.table.waiting().expect("someone is asked");
        let now = Instant::now();
        for s in 0..4 { four.sent(s); }
        let seq = commands(four.all(seat)).iter().rfind(|(id, _)| *id == 0x5F1).map(|(_, p)| p[0]);
        if let Some(seq) = seq { four.table.settled(seat, seq, now); }
        four.table.play_for_them();
        for (s, last) in last.iter_mut().enumerate() { if let Some(t) = timers(&four.sent(s)).last() { *last = *t; } }
    }
    assert!(four.table.is_over());
    for (s, t) in last.iter().enumerate() { assert_eq!(t[1], 0, "seat {s}'s clocks stand: {t:?}"); }
    assert!(four.table.problems.is_empty(), "{:?}", four.table.problems);
}

#[test]
fn a_team_that_ends_its_turn_with_under_half_a_turn_left_gets_half_for_the_other_teams_turn() {
    let Some(world) = plain_world(true) else { return };
    let mut four = seated(World { test_times: Some((60, 1000)), ..world }, plain_decks(), 25);
    four.table.play_style(&serde_json::json!({ "brain": "rules" }));
    janken(&mut four, 1);
    let mut last = [[0; 6]; 4];
    for _ in 0..100 {
        let seat = four.table.waiting().expect("someone is asked");
        if seat >= 2 { break }
        // Each of this turn's answers takes them all but its last seconds.
        let seq = commands(four.all(seat)).iter().rfind(|(id, _)| *id == 0x5F1).map(|(_, p)| p[0]).expect("a batch's end");
        four.table.settled(seat, seq, Instant::now() - Duration::from_secs(55));
        for s in 0..4 { four.sent(s); }
        four.table.play_for_them();
        for (s, last) in last.iter_mut().enumerate() { if let Some(t) = timers(&four.sent(s)).last() { *last = *t; } }
    }
    assert!(four.table.waiting().is_some_and(|s| s >= 2), "the other team's turn");
    // [2] is the side of whoever looks, [4] the other's.
    for (s, t) in last.iter().enumerate() { assert_eq!([t[2], t[4]], if s < 2 { [30, 60] } else { [60, 30] }, "seat {s}: {t:?}"); }
}

#[test]
fn a_computers_turn_costs_no_time_and_one_who_leaves_out_of_time_does_not_end_it() {
    let Some(world) = plain_world(true) else { return };
    let mut four = seated(World { test_times: Some((60, 100)), ..world }, plain_decks(), 23);
    janken(&mut four, 1);
    // Whoever is asked leaves just before their time is out: the computer plays on, and the clocks go with the next one.
    four.table.tick(Instant::now() + Duration::from_secs(60));
    four.table.leave(0);
    assert!(!four.table.is_over());
    assert_eq!(four.table.waiting(), Some(2));
    for s in 1..4 { four.sent(s); }
    assert_eq!(timers(four.all(2)).last().unwrap()[0], 0, "seat 2's own clocks");
    assert_eq!(timers(four.all(1)).last().unwrap()[0], 1, "the other side's for seat 1");
    assert!(four.table.problems.is_empty(), "{:?}", four.table.problems);
}

#[test]
fn one_person_against_computers_has_no_clock() {
    for (mask, clocked) in [(0b0001u8, false), (0b0101, true)] {
        let Some(world) = world_with_computers() else { return };
        let mut plan = line_up(mask);
        plan.seats[1] = TagSeat::Nobody;
        let mut four = empty(World { test_times: Some((60, 100)), ..world }, plan, 12);
        for s in people_of(mask) { sit(&mut four, s, plain_decks()[s].clone()); }
        open_duel(&mut four, mask, 2);
        let limits = timers(four.all(0)).iter().any(|t| t[2..].iter().any(|&n| n > 0));
        assert_eq!(limits, clocked, "line-up {mask:04b}: {:?}", timers(four.all(0)));
    }
}

#[test]
fn self_played_duels_of_one_against_two() {
    self_play_of(3, Some(3));
    self_play_of(4, Some(1));
}

/// Every line-up of one against two (`empty_seat` nobody's), people where `mask` says.
#[test]
fn one_against_two_plays_every_turn_of_its_team_with_twice_the_lp() {
    for empty_seat in [1, 3] {
        for mask in (1..16u8).filter(|m| m >> empty_seat & 1 == 0) {
            for order in [0, 1] {
                let Some(world) = world_with_computers() else { return };
                let mut plan = line_up(mask);
                plan.seats[empty_seat] = TagSeat::Nobody;
                let mut four = empty(world, plan, 300 + u64::from(mask) + order * 50);
                let what = format!("line-up {mask:04b} with nobody in {empty_seat}, {order}");
                for s in people_of(mask) { sit(&mut four, s, plain_decks()[s].clone()); }
                open_duel(&mut four, mask, u64::from(mask) * 2 + order);
                for _ in 0..2000 {
                    if four.table.is_over() { break }
                    let seat = four.table.waiting().unwrap_or_else(|| panic!("{what}: nobody is asked"));
                    assert!(mask >> seat & 1 == 1, "{what}: seat {seat} is waited for");
                    four.table.play_for_them();
                }
                assert!(four.table.is_over(), "{what} never ends");
                assert!(four.table.problems.is_empty(), "{what}: {:?}", four.table.problems);
                for s in people_of(mask) {
                    let seen = commands(four.all(s));
                    // SET_LP {side, lp} at the start: side 0 the player's own.
                    let lp: Vec<u32> = seen.iter().filter(|(id, _)| *id == yo3_server::wire::cmd::SET_LP).take(2).map(|(_, p)| p[1]).collect();
                    let alone = s / 2 == empty_seat / 2;
                    assert_eq!(lp, if alone { [8000, 4000] } else { [4000, 8000] }, "{what}, seat {s}");
                    // The team of one never swaps (the DLL's slide marker names the side) and shows no partner.
                    let side = u32::from(!alone);
                    assert!(!seen.iter().any(|(id, p)| [0x5F2, 0x5F4].contains(id) && p[0] == side), "{what}, seat {s}");
                    assert!(seen.iter().any(|(id, p)| *id == 0x5F2 && p[0] == 1 - side), "{what}, seat {s}: the pair's partner is shown");
                    assert_eq!(ends(four.all(s)).len(), 1, "{what}, seat {s}");
                }
            }
        }
    }
}

#[test]
fn the_duelist_alone_who_leaves_loses_at_once() {
    let Some(world) = world_with_computers() else { return };
    let mut plan = line_up(0b0111);
    plan.seats[3] = TagSeat::Nobody;
    let mut four = empty(world, plan, 9);
    for s in 0..3 { sit(&mut four, s, plain_decks()[s].clone()); }
    open_duel(&mut four, 0b0111, 4);
    assert!(!four.table.is_over());
    four.table.leave(2);
    assert!(four.table.is_over());
    assert_eq!((ends(four.all(0)), ends(four.all(1))), (vec![1], vec![1]));
}

/// Destiny Draw's marker for the connection DLL (`translate::DESTINY`): (the seat's side, the card's row, 0 hidden).
fn destiny_draws(messages: &[Message]) -> Vec<(u32, u32)> {
    commands(messages).iter().filter(|(id, _)| *id == yo3_server::translate::DESTINY).map(|(_, p)| (p[0], p[1])).collect()
}

/// What a seat saw of Destiny Draw: how often it was asked, and the draws shown to it ([`destiny_draws`]).
type Seen = (usize, Vec<(u32, u32)>);

/// A duel of four at 1000 LP (in danger from the start) with weak monsters, seat `s`'s Deck being row `decks[s]` 40
/// times over, `tagged` the seats who gave it the Destiny tag. Returns what each seat saw: its own Destiny Draw question
/// (how often) and the draws shown to it.
fn destiny(decks: [u16; 4], tagged: &[usize], order: u32, on: bool) -> Option<[Seen; 4]> {
    let weak = |name| CardStats { cid: yo3_server::duelcheck::scenario::card(name), atk: 300, def: 200, level: 1, attribute: 1, race: 1 };
    let cards: HashMap<u16, CardStats> = [(1, weak("Skull Servant")), (2, weak("Petit Angel")), (3, weak("Dancing Elf")), (4, weak("Key Mace"))].into_iter().collect();
    let world = World { cards, engine_dir: Some(engine_dir()?), duel_check: true, test_lp: Some(1000), ..World::new((1..=20).collect()) };
    if on { world.settings.set("destiny-draw", "on").unwrap(); }
    let mut four = empty(world, people(4), 41);
    four.table.play_style(&serde_json::json!({ "brain": "rules" }));
    for &s in tagged {
        four.hub.lock().unwrap().card_tags.write(1001 + s as u32, &std::collections::BTreeMap::from([(decks[s], 16)])).unwrap();
    }
    for (s, row) in decks.into_iter().enumerate() { sit(&mut four, s, Deck { main: vec![row; 40], ..Deck::default() }); }
    janken(&mut four, order);
    // Twelve turns: three of each duelist's.
    let mut turns = vec![];
    while !four.table.is_over() && turns.len() <= 12 {
        let playing = four.table.waiting().expect("somebody is asked");
        if turns.last() != Some(&playing) { turns.push(playing) }
        four.table.play_for_them();
    }
    assert!(four.table.problems.is_empty(), "{:?}", four.table.problems);
    Some(std::array::from_fn(|s| {
        let seen = four.all(s);
        let asked = seen.iter().filter(|m| m.get("duelRequestName") == Some(&Value::U32(0x7A12)))
            .filter_map(|m| m.get("text")?.as_str()).filter(|t| t.starts_with("Destiny Draw:")).count();
        (asked, destiny_draws(seen))
    }))
}

#[test]
fn each_duelist_of_a_tag_duel_has_a_destiny_draw_of_their_own_issue_71() {
    for order in [1, 2] {
        let Some(seen) = destiny([1, 2, 3, 4], &[0, 1, 2, 3], order, true) else { return };
        for (s, (asked, draws)) in seen.iter().enumerate() {
            assert_eq!(*asked, 1, "order {order}: seat {s} is asked once, and nobody else's question reaches it: {seen:?}");
            // Its own card, face up; the three others' draws as card backs, its partner's on its own side.
            let mut draws = draws.clone();
            draws.sort_unstable();
            assert_eq!(draws, [(0, 0), (0, s as u32 + 1), (1, 0), (1, 0)], "order {order}, seat {s}");
        }
    }
}

#[test]
fn a_partners_deck_never_gives_someone_elses_destiny_draw_issue_71() {
    // Both of a team play the same card, and only one of them gave it the Destiny tag.
    for order in [1, 2] {
        for one in 0..4 {
            let Some(seen) = destiny([1; 4], &[one], order, true) else { return };
            let asked: Vec<usize> = seen.iter().map(|(n, _)| *n).collect();
            assert_eq!(asked, std::array::from_fn::<usize, 4, _>(|s| usize::from(s == one)), "order {order}: only seat {one} is asked");
        }
    }
}

#[test]
fn a_tag_duel_has_no_destiny_draw_with_the_setting_off() {
    let Some(seen) = destiny([1; 4], &[0, 1, 2, 3], 1, false) else { return };
    assert!(seen.iter().all(|(asked, draws)| *asked == 0 && draws.is_empty()), "{seen:?}");
}
