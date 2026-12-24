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
use yo3_server::duelcheck::selfplay;
use yo3_server::front::{Deck, DuelEntry, Hub, World};
use yo3_server::tag_table::{TagPlan, TagSeat, TagTable};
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
    table: TagTable,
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

    /// Sends everyone's part; what `seat` has got since it was last read.
    fn give(&mut self, seat: usize, out: [Vec<Message>; 4]) -> Vec<Message> {
        self.table.send(out);
        self.sent(seat)
    }
}

fn people(n: usize) -> TagPlan {
    TagPlan { seats: std::array::from_fn(|s| if s < n || s == 2 {
        TagSeat::Player { id: 1001 + s as u32, name: format!("Duelist {s}") }
    } else {
        TagSeat::Computer { npc: 120, name: "CPU".into() }
    }) }
}

/// The table with everyone's deck, all seated.
fn seated(world: World, decks: [Deck; 4], seed: u64) -> Four {
    let mut four = empty(world, people(4), seed);
    for (s, deck) in decks.into_iter().enumerate() { sit(&mut four, s, deck); }
    four
}

fn empty(world: World, plan: TagPlan, seed: u64) -> Four {
    let quick = !world.npc_decks.is_empty();
    let hub = Arc::new(Mutex::new(Hub::default()));
    let mut table = TagTable::new(Arc::new(world), hub.clone(), DUEL, plan, seed);
    // The line-up tests are about the table, not the bot: its rules alone, without the look-ahead.
    if quick { table.play_style(&serde_json::json!({ "brain": "rules" })) }
    Four { table, hub, inbox: (0..4).map(|_| unbounded_channel().1).collect(), log: Default::default() }
}

fn sit(four: &mut Four, seat: usize, deck: Deck) {
    let (tx, rx) = unbounded_channel();
    four.inbox[seat] = rx;
    let entry = DuelEntry { deck, duel_id: Some(DUEL), ..DuelEntry::default() };
    let (s, out) = four.table.sit(1001 + seat as u32, entry, tx).expect("a seat");
    assert_eq!(s, seat);
    four.table.send(out);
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
    let out = four.table.hand(0, 0);
    let mine = four.give(0, out);
    assert!(commands(&mine).iter().all(|(id, _)| *id != 1501), "one hand decides nothing");
    let out = four.table.hand(2, 1);
    four.give(2, out);
    let out = four.table.choose(0, order);
    four.give(0, out);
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
    for (s, asked) in [(0, true), (1, false), (2, true), (3, false)] {
        assert_eq!(commands(&four.sent(s)) == [(1500, [0; 4])], asked, "seat {s}");
    }
    // A partner's hand is no hand.
    let out = four.table.hand(1, 0);
    assert!(out.iter().all(Vec::is_empty));
    let out = four.table.hand(0, 0);
    four.give(0, out);
    let out = four.table.hand(2, 1);
    let theirs = four.give(2, out);
    assert_eq!(commands(&theirs), [(1501, [2, 0, 1, 0]), (1502, [0; 4])]);
    assert_eq!(commands(&four.sent(0)), [(1501, [1, 1, 0, 0]), (1502, [1, 0, 0, 0])]);
    assert!(four.table.choose(1, 1).iter().all(Vec::is_empty), "only the winner picks the order");
}

#[test]
fn the_partners_screens_play_the_leaders_janken_once_the_order_is_known() {
    let Some(world) = plain_world(true) else { return };
    let mut four = seated(world, plain_decks(), 5);
    janken(&mut four, 1);
    for (s, seen) in [(1, [1, 1, 0, 0]), (3, [2, 0, 1, 0])] {
        let sent = commands(&four.sent(s));
        assert_eq!(sent[..3], [(1500, [0; 4]), (1501, seen), (1502, [0; 4])], "seat {s}");
        assert_eq!(sent[3], (1503, [if s == 1 { 1 } else { 2 }, 0, 0, 0]));
    }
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
        let out = four.table.hand(2, hand);
        four.give(2, out);
        let out = four.table.choose(2, 1);
        four.give(2, out);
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
    }) }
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
            let out = four.table.hand(s, (if s < 2 { seed } else { round } % 3) as u32);
            four.table.send(out);
            let out = four.table.choose(s, 1 + (seed % 2) as u32);
            four.table.send(out);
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
        let out = four.table.hand(2, 0);
        four.give(2, out);
        four.table.tick(Instant::now() + Duration::from_secs(60));
        let rounds = commands(&four.sent(0)).iter().filter(|(id, _)| *id == 1501).count();
        assert_eq!(rounds, 1, "seed {seed}");
        // A draw: seat 0 throwing first in the new round decides nothing yet.
        if four.table.choose(0, 1).iter().chain(&four.table.choose(2, 1)).all(Vec::is_empty) {
            let out = four.table.hand(0, 1);
            assert!(out.iter().all(Vec::is_empty), "seed {seed}: seat 2 was thrown for again");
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
                let out = match next(3) { 0 => four.table.hand(s, next(3) as u32), 1 => four.table.choose(s, 1 + next(2) as u32), _ => four.table.settled(s, next(50) as u32, now) };
                four.give(s, out);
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
    use yo3_server::duel::ClientRequest;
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
                    let out = four.table.request(s, click);
                    let asked = commands(&four.give(s, out));
                    let ok = |k: u32| asked.iter().any(|(id, p)| *id == DIALOG && p[0] == k);
                    if ok(YES_NO) {
                        let out = four.table.request(s, ClientRequest::DialogResult(1));
                        return four.give(s, out);
                    }
                    if ok(OK) { let out = four.table.request(s, ClientRequest::DialogResult(1)); four.give(s, out); }
                }
                four.table.play_for_them();
            }
            panic!("line-up {mask:04b}: seat {s} is never offered Surrender");
        };
        let after = surrender(&mut four, 0);
        assert_eq!(four.table.is_over(), !agree, "line-up {mask:04b}");
        if agree {
            assert!(!after.is_empty() && four.table.waiting() == Some(0), "the turn goes on");
            surrender(&mut four, 1);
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
    assert!((1..4).all(|s| four.table.settled(s, seq, now).iter().all(Vec::is_empty)), "a partner can't start or restart them");
    let out = four.table.settled(0, seq, now);
    for (s, part) in out.iter().enumerate() { assert_eq!(timers(part)[0][..2], [s as u32 / 2, 1], "seat {s}'s clocks run"); }
    four.table.send(out);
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
        if let Some(seq) = seq { let out = four.table.settled(seat, seq, now); four.table.send(out); }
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
        let out = four.table.settled(seat, seq, Instant::now() - Duration::from_secs(55));
        four.table.send(out);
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
