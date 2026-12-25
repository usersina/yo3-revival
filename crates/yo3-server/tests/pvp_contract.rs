//! A duel between two players on the duel connection: both matched players connect (0x200A), play the janken against
//! each other, and the rules engine runs one duel for both, each client seeing itself as player 0 (setup PlayerNum).
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use yo3_proto::{Message, Packet, Value};
use yo3_server::duel::{DuelSession, SERVER_DUEL};
use yo3_server::front::{Deck, DuelEntry, Hub, World};
use yo3_server::translate::CardStats;

const DUEL: u32 = 7;

/// Rows 1 (Gene-Warped Warwolf, 6960) and 2 (Vorse Raider, 5004): level 4 Normal Monsters the engine knows.
fn world(engine: bool) -> World {
    let stats = |cid, atk| CardStats { cid, atk, def: 0, level: 4, attribute: 1, race: 1 };
    let cards: HashMap<u16, CardStats> = [(1, stats(6960, 2000)), (2, stats(5004, 1900))].into_iter().collect();
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    let engine_dir = (engine && dir.join("vendor/cardinfo.json").is_file()).then_some(dir);
    World { cards, engine_dir, ..World::new((1..=20).collect()) }
}

/// A seat: the session and what it was pushed.
struct Seat {
    session: DuelSession,
    inbox: UnboundedReceiver<Message>,
    world: Arc<World>,
}

impl Seat {
    fn send(&mut self, name: u32, fields: &[(&str, u32)]) -> Vec<Message> {
        let m = Message::reply(0x200C).with("duelRequestName", Value::U32(name));
        self.session.handle(&Packet::Message(fields.iter().fold(m, |m, (k, v)| m.with(k, Value::U32(*v)))))
    }

    fn pushed(&mut self) -> Vec<Message> {
        std::iter::from_fn(|| self.inbox.try_recv().ok()).collect()
    }
}

/// Players 1001 (rows 1) and 1002 (rows 2) matched into duel 7; both seats, not entered yet.
fn table(engine: bool) -> Option<(Seat, Seat, Arc<Mutex<Hub>>)> {
    table_of(engine, 1, 8000)
}

/// The same, as a match of `best_of` duels starting with `lp` each.
fn table_of(engine: bool, best_of: u32, lp: u32) -> Option<(Seat, Seat, Arc<Mutex<Hub>>)> {
    let deck = |row| Deck { main: vec![row; 40], ..Deck::default() };
    table_with(engine, best_of, lp, [deck(1), deck(2)])
}

/// The same with these decks for 1001 and 1002.
fn table_with(engine: bool, best_of: u32, lp: u32, decks: [Deck; 2]) -> Option<(Seat, Seat, Arc<Mutex<Hub>>)> {
    let world = Arc::new(world(engine));
    world.settings.set("start-lp", &lp.to_string()).unwrap();
    if engine && world.engine_dir.is_none() {
        eprintln!("engine not fetched; skipping");
        return None;
    }
    let hub = Arc::new(Mutex::new(Hub::default()));
    for ((me, them), deck) in [(1001, 1002), (1002, 1001)].into_iter().zip(decks) {
        let entry = DuelEntry { deck, duel_id: Some(DUEL), opponent: Some(them), best_of, ..DuelEntry::default() };
        hub.lock().unwrap().enter_duel(me, entry);
    }
    let seat = |seed| {
        let (tx, inbox) = unbounded_channel();
        Seat { session: DuelSession::new(world.clone(), hub.clone(), seed).with_outbox(tx), inbox, world: world.clone() }
    };
    Some((seat(3), seat(5), hub))
}

fn enter(seat: &mut Seat, player_id: u32) -> Vec<Message> {
    let m = Message::reply(0x200A).with("player_id", Value::U32(player_id)).with("autoSet", Value::U32(1));
    seat.session.handle(&Packet::Message(m))
}

/// The engine commands among `replies`: (id, [param1..param4]).
fn commands(replies: &[Message]) -> Vec<(u32, [u32; 4])> {
    replies
        .iter()
        .filter(|m| m.request() == Some(SERVER_DUEL) && m.get("duelRequestName") == Some(&Value::U32(0x11)))
        .map(|m| {
            let int = |k| m.get(k).and_then(Value::as_u32).unwrap();
            (int("id"), [int("param1"), int("param2"), int("param3"), int("param4")])
        })
        .collect()
}

/// Both seated and the janken won by 1001 (rock against scissors).
fn after_janken(engine: bool) -> Option<(Seat, Seat, Arc<Mutex<Hub>>)> {
    let (mut a, mut b, hub) = table(engine)?;
    enter(&mut a, 1001);
    enter(&mut b, 1002);
    a.pushed();
    a.send(0xC, &[("selectHand", 0)]);
    b.send(0xC, &[("selectHand", 1)]);
    a.pushed();
    Some((a, b, hub))
}

#[test]
fn a_duel_starts_with_the_lp_and_clocks_the_settings_have_then() {
    // Live settings (#24) apply at the next duel: what they are when the turn order is chosen is this duel's, and a
    // later change waits for the next one.
    let Some((mut a, mut b, _)) = after_janken(true) else { return };
    a.world.settings.set("start-lp", "4000").unwrap();
    a.world.settings.set("turn-seconds", "90").unwrap();
    let to_a = a.send(0xD, &[("choice", 2)]);
    a.world.settings.set("start-lp", "2000").unwrap();
    a.world.settings.set("turn-seconds", "30").unwrap();
    let to_b = b.pushed();
    for out in [&to_a, &to_b] {
        // SetLp, command 0xF {player, lp}.
        let lps: Vec<u32> = commands(out).iter().filter(|(id, _)| *id == 0xF).map(|(_, p)| p[1]).collect();
        assert_eq!(lps, [4000, 4000], "both players' LP");
        let timers = out.iter().find(|m| m.get("duelRequestName") == Some(&Value::U32(0x14))).expect("the clocks");
        assert_eq!(timers.get("count1_max"), Some(&Value::U32(90)));
    }
}

#[test]
fn the_janken_starts_once_both_players_are_in() {
    let (mut a, mut b, _) = table(false).unwrap();
    assert!(enter(&mut a, 1001).is_empty());
    assert_eq!(commands(&enter(&mut b, 1002)), [(1500, [0; 4])]);
    assert_eq!(commands(&a.pushed()), [(1500, [0; 4])]);
}

#[test]
fn the_janken_is_played_between_the_two_hands() {
    // 1501 {result for this client: 0 draw, 1 won, 2 lost; the opponent's hand; this client's hand} (0 rock, 1
    // scissors, 2 paper), then 1502 {1 = this client picks the turn order} for the winner, {0} for the other.
    let (mut a, mut b, _) = table(false).unwrap();
    enter(&mut a, 1001);
    enter(&mut b, 1002);
    a.pushed();
    assert!(a.send(0xC, &[("selectHand", 0)]).is_empty());
    assert_eq!(commands(&b.send(0xC, &[("selectHand", 1)])), [(1501, [2, 0, 1, 0]), (1502, [0; 4])]);
    assert_eq!(commands(&a.pushed()), [(1501, [1, 1, 0, 0]), (1502, [1, 0, 0, 0])]);
}

#[test]
fn a_drawn_janken_is_played_again() {
    // On a draw the scene asks for another hand by itself (0x518ED0).
    let (mut a, mut b, _) = table(false).unwrap();
    enter(&mut a, 1001);
    enter(&mut b, 1002);
    a.pushed();
    a.send(0xC, &[("selectHand", 2)]);
    assert_eq!(commands(&b.send(0xC, &[("selectHand", 2)])), [(1501, [0, 2, 2, 0])]);
    assert_eq!(commands(&a.pushed()), [(1501, [0, 2, 2, 0])]);
    b.send(0xC, &[("selectHand", 2)]);
    assert_eq!(commands(&a.send(0xC, &[("selectHand", 1)])), [(1501, [1, 2, 1, 0]), (1502, [1, 0, 0, 0])]);
}

#[test]
fn the_winner_picks_the_turn_order_for_both() {
    // 1503 {1 first, 2 second}, from each client's side; only the janken's winner may choose.
    let (mut a, mut b, _) = after_janken(false).unwrap();
    assert!(b.send(0xD, &[("choice", 1)]).is_empty());
    assert_eq!(commands(&a.send(0xD, &[("choice", 2)]))[0], (1503, [2, 0, 0, 0]));
    assert_eq!(commands(&b.pushed())[0], (1503, [1, 0, 0, 0]));
}

#[test]
fn without_the_rules_engine_the_duel_ends_as_a_draw_after_the_turn_order() {
    // The startup error says duels end at once as draws when the engine can't run, as an NPC duel's does
    // (`duel_stream_contract.rs`). With no engine folder the table sent the turn order (1503) and nothing after it, and
    // both clients waited on the duel field for good.
    let (mut a, mut b, _) = after_janken(false).unwrap();
    let mine = commands(&a.send(0xD, &[("choice", 1)]));
    let theirs = commands(&b.pushed());
    assert_eq!(mine.first(), Some(&(1503, [1, 0, 0, 0])));
    assert_eq!(theirs.first(), Some(&(1503, [2, 0, 0, 0])));
    assert!(mine.contains(&(2, [3, 0, 0, 0])), "a draw for the chooser: {mine:?}");
    assert!(theirs.contains(&(2, [3, 0, 0, 0])), "a draw for the other: {theirs:?}");
}

#[test]
fn each_client_sees_its_own_side_and_the_first_player_gets_the_prompt() {
    // Setup 0x15: PlayerNum 0 and the client's own deck first; FirstPlayer from the client's side. Each card table
    // lists the client's deck as player 0. The first player's client gets the input wait (command 4), the other none.
    let Some((mut a, mut b, _)) = after_janken(true) else { return };
    let to_a = a.send(0xD, &[("choice", 2)]);
    let to_b = b.pushed();
    let setup = |out: &[Message]| out.iter().find(|m| m.get("duelRequestName") == Some(&Value::U32(0x15))).cloned().expect("setup");
    let int = |m: &Message, k| m.get(k).and_then(Value::as_u32).unwrap();
    assert_eq!((int(&setup(&to_a), "FirstPlayer"), int(&setup(&to_b), "FirstPlayer")), (1, 0));
    assert_eq!((int(&setup(&to_a), "PlayerNum"), int(&setup(&to_b), "PlayerNum")), (0, 0));
    let own_rows = |out: &[Message], row| commands(out).iter().filter(|(id, p)| *id == 1000 && p[3] & 0xFF == 0 && p[1] == row).count();
    assert!(own_rows(&to_a, 1) >= 35, "1001's own cards as player 0");
    assert!(own_rows(&to_b, 2) >= 35, "1002's own cards as player 0");
    let waits = |out: &[Message]| commands(out).iter().filter(|(id, p)| *id == 4 && p[1] == 0).count();
    assert_eq!((waits(&to_a), waits(&to_b)), (0, 1), "1002 goes first");
    let piles = |out: &[Message]| commands(out).into_iter().filter(|(id, _)| *id == 0x16).collect::<Vec<_>>();
    assert_eq!(piles(&to_a), [(0x16, [0, 0xD, 0, 0]), (0x16, [1, 0xD, 0, 0]), (0x16, [0, 0xC, 0, 0]), (0x16, [1, 0xC, 0, 0])]);
}

#[test]
fn the_opponents_hidden_cards_carry_no_row() {
    // A client may not learn the opponent's deck or hand from the card table (1000 {uid, row, 0, place}): the
    // opponent's deck and hand go in with row 0 (**guess**: Online 2 used placeholders too).
    let Some((mut a, mut b, _)) = after_janken(true) else { return };
    let to_a = a.send(0xD, &[("choice", 1)]);
    let to_b = b.pushed();
    for (out, theirs) in [(&to_a, 2), (&to_b, 1)] {
        let opponent: Vec<_> = commands(out).into_iter().filter(|(id, p)| *id == 1000 && p[3] & 0xFF == 1).collect();
        assert!(!opponent.is_empty());
        assert!(opponent.iter().all(|(_, p)| p[1] == 0), "{opponent:?}");
        assert!(!commands(out).iter().any(|(id, p)| *id == 1000 && p[3] & 0xFF == 1 && p[1] == theirs));
    }
}

#[test]
fn a_card_command_answers_its_seat_and_both_clients_see_the_summon() {
    // The first player Normal Summons the first monster of its hand: both clients get the move; the next prompt goes
    // to whoever the engine asks.
    let Some((mut a, mut b, _)) = after_janken(true) else { return };
    let to_a = a.send(0xD, &[("choice", 1)]);
    b.pushed();
    assert!(commands(&to_a).iter().any(|(id, _)| *id == 4), "1001 goes first");
    // Summon (bit 4) on hand card 0: {CommandID, player, position: zone, index}.
    let out = a.send(2, &[("CommandID", 4), ("player", 0), ("position", 0xB), ("index", 0)]);
    let to_b = b.pushed();
    let summoned = |out: &[Message], player| commands(out).iter().any(|(id, p)| *id == 0x1A && p[2] & 1 == player && (p[2] >> 1) & 0x1F < 5);
    assert!(summoned(&out, 0), "1001 sees its own summon");
    assert!(summoned(&to_b, 1), "1002 sees the opponent's summon");
}

#[test]
fn a_player_leaving_loses_the_duel() {
    // A player leaving the duel loses it: the other client gets the duel end (command 2 {1 won, 14 disconnected}).
    let Some((mut a, mut b, _)) = after_janken(true) else { return };
    a.send(0xD, &[("choice", 1)]);
    b.pushed();
    drop(a);
    assert_eq!(commands(&b.pushed()).last(), Some(&(2, [1, 14, 0, 0])));
}

/// One duel of a match from its janken: `first` wins the janken and goes first, ends its turn; `second` summons and
/// attacks directly for the win (the LP are lower than the monster's ATK), saying Yes to the question. What each client got.
fn second_wins(first: &mut Seat, second: &mut Seat) -> (Vec<Message>, Vec<Message>) {
    let (mut to_first, mut to_second) = (vec![], vec![]);
    first.send(0xC, &[("selectHand", 0)]);
    to_second.extend(second.send(0xC, &[("selectHand", 1)]));
    to_first.extend(first.pushed());
    to_first.extend(first.send(0xD, &[("choice", 1)]));
    to_first.extend(first.send(3, &[("phase", 5)]));
    to_second.extend(second.pushed());
    to_second.extend(second.send(2, &[("CommandID", 4), ("player", 0), ("position", 0xB), ("index", 0)]));
    to_second.extend(second.send(3, &[("phase", 3)]));
    // The monster stands in zone 2, the first zone Konami's server filled (centre out).
    to_second.extend(second.send(2, &[("CommandID", 0), ("player", 0), ("position", 2), ("index", 0)]));
    // "Attack your opponent directly?" Yes.
    let (end, seen) = (second.send(4, &[("DLGResult", 1)]), first.pushed());
    // Nobody is asked after the last hit: the clocks stop on both screens (each client counts on by itself).
    for out in [&end, &seen] {
        let clocks = |m: &&Message| m.get("duelRequestName") == Some(&Value::U32(0x14)) && m.get("timerKind") == Some(&Value::U32(0));
        assert_eq!(out.iter().rfind(clocks).and_then(|m| m.get("start")), Some(&Value::U32(0)), "the clocks stand at the duel's end");
    }
    to_second.extend(end);
    to_first.extend(seen);
    (to_first, to_second)
}

#[test]
fn a_match_goes_on_to_its_next_duel_until_someone_wins_two() {
    // In a match, DuelResult's first step (0x512070) finds 1500 (or 1504, Card Swap) at the head of the queue after the
    // duel's end and resets the match result: the match goes on. DuelManager (0x50FC00) then opens the next janken
    // (0x50F690), on the same duel connection when it is still open (state 0 skips the 0x22C4 wait). Once someone has
    // won two duels, no 1500 follows: the front push 0x2009 ends the match.
    let Some((mut a, mut b, _)) = table_of(true, 3, 100) else { return };
    enter(&mut a, 1001);
    enter(&mut b, 1002);
    a.pushed();
    let ends = |out: &[Message]| commands(out).into_iter().filter(|(id, _)| matches!(id, 2 | 1500)).collect::<Vec<_>>();
    let (to_a, to_b) = second_wins(&mut a, &mut b);
    assert_eq!(ends(&to_a), [(2, [2, 1, 0, 0]), (1500, [0; 4])], "duel 1: 1001 lost, the match goes on");
    assert_eq!(ends(&to_b), [(2, [1, 1, 0, 0]), (1500, [0; 4])]);
    let (to_a, to_b) = second_wins(&mut a, &mut b);
    assert_eq!(ends(&to_a), [(2, [2, 1, 0, 0])], "duel 2: 1002 has won two");
    assert_eq!(ends(&to_b), [(2, [1, 1, 0, 0])]);
}

/// The rows of the client's own deck in a duel's opening card table (commands 1000 before the duel start, command 1):
/// player 0's deck places, row 0 for the opponent's hidden cards.
fn own_deck(out: &[Message]) -> Vec<u32> {
    let opening = commands(out).into_iter().skip_while(|(id, _)| *id != 1000).take_while(|(id, _)| *id == 1000);
    opening.map(|(_, p)| p[1]).filter(|&row| row != 0).collect()
}

/// 1001 with a side deck (rows 1, side five of row 2) and 1002 without one, in a match of three at 100 LP.
fn side_decked_match() -> Option<(Seat, Seat, Arc<Mutex<Hub>>)> {
    let decks = [Deck { main: vec![1; 40], side: vec![2; 5], ..Deck::default() }, Deck { main: vec![2; 40], ..Deck::default() }];
    let (mut a, mut b, hub) = table_with(true, 3, 100, decks)?;
    enter(&mut a, 1001);
    enter(&mut b, 1002);
    a.pushed();
    Some((a, b, hub))
}

/// 1001's deck for the match changes, as the front's 0x1F4F does (Card Swap's update_type 2 keeps the match's entry).
fn swap(hub: &Arc<Mutex<Hub>>, main: Vec<u16>, side: Vec<u16>) {
    let entry = hub.lock().unwrap().duel_entry(1001).expect("1001's entry");
    hub.lock().unwrap().enter_duel(1001, DuelEntry { deck: Deck { main, side, ..entry.deck.clone() }, ..entry });
}

#[test]
fn a_player_with_a_side_deck_swaps_cards_between_a_matchs_duels() {
    // Between a match's duels DuelResult (0x512070) lets 1504 at the head of the queue through like 1500, and
    // DuelManager (0x50FC00) takes it to Card Swap (0x50FDF0: DeckReplace, cardchange.swf), which sends the swapped
    // deck to the front (0x1F4F update_type 2) and then a bare 0xE on the duel connection before the next janken
    // (0x50F690). So 1001, who has a side deck, gets 1504 and 1002 gets 1500; 1001's 0xE is answered with 1500, and
    // the next duel is played with the swapped deck.
    let Some((mut a, mut b, hub)) = side_decked_match() else { return };
    let ends = |out: &[Message]| commands(out).into_iter().filter(|(id, _)| matches!(id, 2 | 1500 | 1504)).collect::<Vec<_>>();
    let (to_a, to_b) = second_wins(&mut a, &mut b);
    assert_eq!(ends(&to_a), [(2, [2, 1, 0, 0]), (1504, [0; 4])], "1001 goes to Card Swap");
    assert_eq!(ends(&to_b), [(2, [1, 1, 0, 0]), (1500, [0; 4])], "1002 has no side deck: straight to the janken");
    assert!(own_deck(&to_a).iter().all(|&row| row == 1));
    swap(&hub, [vec![1; 35], vec![2; 5]].concat(), vec![1; 5]);
    assert_eq!(commands(&a.send(0xE, &[])), [(1500, [0; 4])]);
    let (to_a, _) = second_wins(&mut a, &mut b);
    assert_eq!(own_deck(&to_a).iter().filter(|&&row| row == 2).count(), 5, "the five swapped in");
}

#[test]
fn a_swap_that_changes_the_cards_keeps_the_deck_as_it_was() {
    // Card Swap only moves cards between the main (or extra) deck and the side deck: a deck with other cards is
    // refused and the player duels with the deck they had.
    let Some((mut a, mut b, hub)) = side_decked_match() else { return };
    second_wins(&mut a, &mut b);
    swap(&hub, vec![2; 40], vec![]);
    assert_eq!(commands(&a.send(0xE, &[])), [(1500, [0; 4])]);
    let (to_a, _) = second_wins(&mut a, &mut b);
    assert!(own_deck(&to_a).iter().all(|&row| row == 1), "still 1001's own deck");
}

#[test]
fn a_player_who_runs_out_of_time_loses() {
    // The first player is waited on: both clients get the clocks (0x14), the first player's running (timerKind 0 for
    // its client, 1 for the opponent's). Once its time is out (the server's clock check), it loses with reason 11
    // ("has ran out of time"), the other wins, and the hub counts it.
    let Some((mut a, mut b, hub)) = after_janken(true) else { return };
    let to_a = a.send(0xD, &[("choice", 1)]);
    let to_b = b.pushed();
    let timers = |out: &[Message]| -> Vec<(u32, u32)> {
        out.iter()
            .filter(|m| m.get("duelRequestName") == Some(&Value::U32(0x14)))
            .map(|m| (m.get("timerKind").and_then(Value::as_u32).unwrap(), m.get("start").and_then(Value::as_u32).unwrap()))
            .collect()
    };
    // Stopped while 1001's client plays the batch it was sent (the animations' allowance), then running.
    assert_eq!(timers(&to_a).last(), Some(&(0, 0)), "held on 1001's client during the animations");
    assert_eq!(timers(&to_b).last(), Some(&(1, 0)), "and on 1002's");
    yo3_server::duel::tick_tables(&hub, std::time::Instant::now() + std::time::Duration::from_secs(16));
    assert_eq!(timers(&a.pushed()).last(), Some(&(0, 1)), "1001's clocks run on its own client");
    assert_eq!(timers(&b.pushed()).last(), Some(&(1, 1)), "and as the opponent's on 1002's");
    yo3_server::duel::tick_tables(&hub, std::time::Instant::now() + std::time::Duration::from_secs(1000));
    assert_eq!(commands(&a.pushed()).last(), Some(&(2, [2, 11, 0, 0])));
    assert_eq!(commands(&b.pushed()).last(), Some(&(2, [1, 11, 0, 0])));
    assert_eq!(hub.lock().unwrap().record_result(1002, 1001, 0), [1, 0, 0], "1002's win is counted");
}

#[test]
fn the_waited_on_client_starts_its_clocks_when_it_has_played_the_batch() {
    // Issue #11: the waited-on client's batch ends with the settle marker (engine command 0x5F1 {seq}); the connection
    // DLL answers duelRequestName 0x7A13 {seq} once the scene has settled, and both clients get the clocks running from
    // there, without waiting for the allowance. The other client gets no marker, and an answer from it does nothing.
    let Some((mut a, mut b, _)) = after_janken(true) else { return };
    let to_a = a.send(0xD, &[("choice", 1)]);
    let to_b = b.pushed();
    let markers = |out: &[Message]| -> Vec<u32> { commands(out).iter().filter(|(id, _)| *id == 0x5F1).map(|(_, p)| p[0]).collect() };
    let [seq] = markers(&to_a)[..] else { panic!("one marker for 1001's batch: {:?}", markers(&to_a)) };
    assert!(markers(&to_b).is_empty(), "1002 isn't waited on");
    let timers = |out: &[Message]| -> Vec<(u32, u32)> {
        out.iter()
            .filter(|m| m.get("duelRequestName") == Some(&Value::U32(0x14)))
            .map(|m| (m.get("timerKind").and_then(Value::as_u32).unwrap(), m.get("start").and_then(Value::as_u32).unwrap()))
            .collect()
    };
    assert!(b.send(0x7A13, &[("seq", seq)]).is_empty() && a.pushed().is_empty(), "not 1002's batch");
    let to_a = a.send(0x7A13, &[("seq", seq)]);
    assert_eq!(timers(&to_a), [(0, 1)], "1001's clocks run on its own client");
    assert_eq!(timers(&b.pushed()), [(1, 1)], "and as the opponent's on 1002's");
    assert!(a.send(0x7A13, &[("seq", seq)]).is_empty(), "once");
}

/// A spectator's duel connection on `hub`: it opens with 0x1838 {duel_id} (DuelManager's watching state 0x50F320)
/// instead of 0x200A.
fn spectator(hub: &Arc<Mutex<Hub>>) -> (Seat, Vec<Message>) {
    let (tx, inbox) = unbounded_channel();
    let world = Arc::new(world(true));
    let mut s = Seat { session: DuelSession::new(world.clone(), hub.clone(), 9).with_outbox(tx), inbox, world };
    let watch = Message::reply(0x1838).with("duel_id", Value::U32(DUEL));
    let caught_up = s.session.handle(&Packet::Message(watch));
    (s, caught_up)
}

#[test]
fn a_spectator_catches_up_and_then_sees_the_duel_with_both_hands_hidden() {
    // The spectator gets seat 0's view (1001's): the setup (0x15, PlayerNum 0), both decks in the card table with
    // every hidden card at row 0 (both hands and decks), the duel so far replayed (the opening draws), the clocks;
    // then each event as it happens, and never a prompt (no input wait 4, no command data 0x12).
    let Some((mut a, mut b, hub)) = after_janken(true) else { return };
    a.send(0xD, &[("choice", 1)]);
    b.pushed();
    let (mut s, caught_up) = spectator(&hub);
    // The pre-duel screen first plays seat 0's janken: its result with both hands (1001 rock, 1002 scissors), the turn
    // order without a choice of its own (1502 {0}), then 1001 going first (1503 {1}).
    let janken: Vec<_> = commands(&caught_up).into_iter().filter(|(id, _)| (1500..=1503).contains(id)).collect();
    assert_eq!(janken, [(1500, [0; 4]), (1501, [1, 1, 0, 0]), (1502, [0; 4]), (1503, [1, 0, 0, 0])]);
    let kind = |m: &Message| m.get("duelRequestName").and_then(Value::as_u32);
    let setup = caught_up.iter().find(|m| kind(m) == Some(0x15)).expect("the setup");
    assert_eq!(setup.get("PlayerNum").and_then(Value::as_u32), Some(0));
    let table: Vec<_> = commands(&caught_up).into_iter().filter(|(id, _)| *id == 1000).collect();
    assert!(table.len() >= 80, "both decks: {}", table.len());
    assert!(table.iter().all(|(_, p)| p[1] == 0), "no hidden card shows its row");
    let draws = commands(&caught_up).iter().filter(|(id, p)| *id == 0x1A && (p[2] >> 1) & 0x1F == 0xB).count();
    assert!(draws >= 10, "both opening hands replayed: {draws}");
    assert!(caught_up.iter().any(|m| kind(m) == Some(0x14)), "the clocks");
    assert!(!caught_up.iter().any(|m| kind(m) == Some(0x12)) && !commands(&caught_up).iter().any(|(id, _)| *id == 4));
    // 1001 summons: the spectator sees it, face up with its row, and gets no prompt.
    a.send(2, &[("CommandID", 4), ("player", 0), ("position", 0xB), ("index", 0)]);
    let seen = s.pushed();
    let summoned = commands(&seen).into_iter().find(|(id, p)| *id == 0x1A && (p[2] >> 1) & 0x1F < 5).expect("the summon");
    assert_eq!(summoned.1[2] & 1, 0, "on seat 0's side");
    assert!(commands(&seen).iter().any(|(id, p)| *id == 1000 && p[1] == 1), "the summoned card shows its row");
    assert!(!seen.iter().any(|m| kind(m) == Some(0x12)));
}

#[test]
fn the_front_sends_a_spectator_to_the_duel_server() {
    // 0x1838 {duel_id} (agent mode 4, 0x4A3340) -> 0x1839 {host, port, card_protector_1, card_protector_2} with the
    // items avatar_1 and avatar_2 (the players' records, by seat) and duelData {event_type, official, duel_id}
    // (0x4A3650); 0x183A when no such duel is being played.
    use yo3_server::front::{Account, FrontSession, Player};
    let Some((mut a, mut b, hub)) = after_janken(true) else { return };
    a.send(0xD, &[("choice", 1)]);
    b.pushed();
    let world = Arc::new(world(true));
    let front = |id: u32, name: &str| {
        let (tx, inbox) = unbounded_channel();
        let account = Account { players: vec![Player::new(id, name)], ..Account::test() };
        let mut f = FrontSession::new(account, world.clone(), hub.clone(), tx);
        f.handle(&Packet::Version("2010.03.23 skelton".into()));
        f.handle(&Packet::Message(Message::reply(0x1F4C).with("player_id", Value::U32(id))));
        (f, inbox)
    };
    let ((_yugi, _), (_kaiba, _), (mut watcher, _)) = (front(1001, "Yugi"), front(1002, "Kaiba"), front(1003, "Joey"));
    let watch = |duel_id| Packet::Message(Message::reply(0x1838).with("duel_id", Value::U32(duel_id)));
    let r = watcher.handle(&watch(DUEL)).remove(0);
    assert_eq!(r.request(), Some(0x1839));
    assert!(r.get("host").and_then(Value::as_str).is_some() && r.get("port").and_then(Value::as_u32).is_some());
    assert_eq!((r.get("card_protector_1"), r.get("card_protector_2")), (Some(&Value::U32(0)), Some(&Value::U32(0))));
    let item = |name: &str| r.items.iter().find(|i| i.get("name").and_then(Value::as_str).as_deref() == Some(name)).expect(name).clone();
    assert_eq!(item("avatar_1").get("player_id"), Some(&Value::U32(1001)));
    assert_eq!(item("avatar_2").get("player_id"), Some(&Value::U32(1002)));
    assert!(matches!(item("avatar_1").get("avatar1"), Some(Value::Bin(_))), "a full player record");
    let data = item("duelData");
    let int = |k| data.get(k).and_then(Value::as_u32);
    assert_eq!(["duel_id", "event_type", "official"].map(int), [Some(DUEL), Some(0), Some(0)]);
    assert_eq!(watcher.handle(&watch(99)).remove(0).request(), Some(0x183A));
}

#[test]
fn a_spectator_learns_the_matchs_result_once_the_match_is_over() {
    // A watching client's DuelResult (0x512070) takes the match result from command 1505 {result} at the head of its
    // queue (MainGamen +0x820; the other's by 0x504D00); without it the match goes on and the client waits on the
    // pre-duel screen. So a spectator gets seat 0's duel ends (1001's), and after the last one 1505 {1001's match
    // result}; between a match's duels, no 1505.
    let Some((mut a, mut b, hub)) = table_of(true, 3, 100) else { return };
    enter(&mut a, 1001);
    enter(&mut b, 1002);
    a.pushed();
    let (mut s, _) = spectator(&hub);
    let ends = |out: &[Message]| commands(out).into_iter().filter(|(id, _)| matches!(id, 2 | 1505)).collect::<Vec<_>>();
    second_wins(&mut a, &mut b);
    assert_eq!(ends(&s.pushed()), [(2, [2, 1, 0, 0])], "duel 1: 1001 lost, the match goes on");
    second_wins(&mut a, &mut b);
    assert_eq!(ends(&s.pushed()), [(2, [2, 1, 0, 0]), (1505, [2, 0, 0, 0])], "duel 2: 1002 won the match");
}

#[test]
fn a_spectator_learns_who_won_when_a_player_leaves() {
    let Some((mut a, b, hub)) = after_janken(true) else { return };
    a.send(0xD, &[("choice", 1)]);
    let (mut s, _) = spectator(&hub);
    drop(b);
    let ends: Vec<_> = commands(&s.pushed()).into_iter().filter(|(id, _)| matches!(id, 2 | 1505)).collect();
    assert_eq!(ends, [(2, [1, 14, 0, 0]), (1505, [1, 0, 0, 0])], "1001 won, by disconnection");
}

#[test]
fn a_duel_between_players_leaves_a_replay_in_the_log() {
    // The duel log file the client replays (duellog.rs, 0x5384F0/0x524330): after the header, the body holds the
    // players' two blocks and the commands of what a spectator of the player who went first sees. Here 1001 goes
    // first, so its block comes first.
    let Some((mut a, mut b, hub)) = table_of(true, 1, 100) else { return };
    let dir = std::env::temp_dir().join(format!("yo3-replay-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    hub.lock().unwrap().keep_duel_logs(&dir, 8080);
    enter(&mut a, 1001);
    enter(&mut b, 1002);
    second_wins(&mut a, &mut b);
    let name = yo3_server::store::duel_log_names(&dir).unwrap().into_iter().find(|n| n.contains("-1001")).expect("1001's log");
    let bytes = yo3_server::store::duel_log(&dir, &name).unwrap().unwrap();
    assert_eq!(u32::from_le_bytes(bytes[12..16].try_into().unwrap()), 1001, "player_1 is the first player");
    assert_eq!(u32::from_le_bytes(bytes[16..20].try_into().unwrap()), 1002);
    // The body, unpacked from the (value, count) pairs.
    let body: Vec<u8> = bytes[360..].chunks(2).flat_map(|p| std::iter::repeat_n(p[0], p[1] as usize)).collect();
    let body_len = u32::from_le_bytes(bytes[356..360].try_into().unwrap()) as usize;
    assert_eq!(body.len(), body_len);
    // The body's first u32s, as in all 227 of Konami's own logs: the file offsets (as if the body weren't coded) of the
    // duel's data, the two blocks and the commands, then duel_id, the end time, match_type, and 5 (4 in a few, meaning
    // unknown).
    let int = |at: usize| u32::from_le_bytes(body[at * 4..at * 4 + 4].try_into().unwrap());
    assert_eq!([int(0), int(1), int(2), int(3)], [376, 440, 9096, 17752]);
    assert_eq!(int(7), 5);
    let count = u32::from_le_bytes(body[80 + 2 * 0x21D0..][..4].try_into().unwrap()) as usize;
    assert!(count > 100, "the card table, the opening and the duel: {count} commands");
    assert_eq!(body.len(), 80 + 2 * 0x21D0 + 4 + 24 * count);
    // The last commands are the duel's end and the match's (1505), won by the player who went first.
    let id = |from_end: usize| u32::from_le_bytes(body[body.len() - 24 * from_end..][..4].try_into().unwrap());
    assert_eq!((id(2), id(1)), (2, 1505), "command 2 ends the duel, 1505 the match");
    assert_eq!(u32::from_le_bytes(body[body.len() - 16..][..4].try_into().unwrap()), 2);
}

#[test]
fn a_duel_its_host_closed_to_watchers_cannot_be_watched_from_the_duel_connection_either() {
    // Review (2026-11-15): the front refused 0x1838 for such a duel, but the same request sent straight to the duel
    // connection subscribed. Both now ask the hub (Hub::watchable_table).
    let Some((mut a, mut b, hub)) = after_janken(true) else { return };
    a.send(0xD, &[("choice", 1)]);
    b.pushed();
    hub.lock().unwrap().set_watchable(DUEL, [1001, 1002], false);
    let (mut s, caught_up) = spectator(&hub);
    assert!(caught_up.is_empty(), "no catch-up for a closed duel: {} messages", caught_up.len());
    a.send(2, &[("CommandID", 4), ("player", 0), ("position", 0xB), ("index", 0)]);
    assert!(s.pushed().is_empty(), "and no events after");
    hub.lock().unwrap().set_watchable(DUEL, [1001, 1002], true);
    let (_, open) = spectator(&hub);
    assert!(!open.is_empty(), "an open duel can be watched");
}

#[test]
fn a_second_enter_from_one_connection_does_not_take_the_other_seat() {
    // Review (2026-11-15): ENTER sent twice on one connection sat that player in both seats and began the janken
    // without the opponent. The real client sends it once per duel connection (0x50F690).
    let (mut a, mut b, _) = table(false).unwrap();
    assert!(enter(&mut a, 1001).is_empty());
    assert!(commands(&enter(&mut a, 1001)).is_empty(), "no janken from one player twice");
    assert!(commands(&a.pushed()).is_empty());
    assert_eq!(commands(&enter(&mut b, 1002)), [(1500, [0; 4])], "the opponent still gets the second seat");
    assert_eq!(commands(&a.pushed()), [(1500, [0; 4])]);
}

/// Both seats play `rounds` turns each: the seat the engine waits on Normal Summons its first card (the hand stays
/// under the limit, which asks for a discard at the End Phase) and presses EP; the other's presses are nothing.
fn end_turns(a: &mut Seat, b: &mut Seat, rounds: u32) {
    for _ in 0..rounds {
        for seat in [&mut *a, &mut *b] {
            seat.send(2, &[("CommandID", 4), ("player", 0), ("position", 0xB), ("index", 0)]);
            seat.send(3, &[("phase", 5)]);
        }
    }
    a.pushed();
    b.pushed();
}

/// The deck menu's Surrender click, from a seat: {CommandID 10, player 0, position 0xD (the Deck), index 0}.
fn surrender_click(seat: &mut Seat) -> Vec<Message> {
    seat.send(2, &[("CommandID", 10), ("player", 0), ("position", 0xD), ("index", 0)])
}

#[test]
fn surrender_opens_from_the_fifth_turn_and_ends_the_duel_for_both() {
    // The Deck's menu offers Surrender (bit 10); a click asks "Do you surrender?" (text 6) from the fifth turn on, and
    // before it says when it opens (text 82). Yes ends the duel as Konami's server did (its logs: the player's LP set to
    // 0, command 2 {result, 12}), the other client wins, and the hub counts it.
    let Some((mut a, mut b, hub)) = after_janken(true) else { return };
    let to_a = a.send(0xD, &[("choice", 1)]);
    b.pushed();
    let map = |out: &[Message]| -> Vec<u8> {
        out.iter().find_map(|m| m.get("COMIDDATA").and_then(Value::as_bytes).map(<[u8]>::to_vec)).unwrap_or_default()
    };
    assert!(map(&to_a).windows(8).any(|w| w == [0, 0, 0x0D, 0, 0, 0, 0x04, 0]), "the Deck offers Surrender");
    // Turn 1: only the message.
    let early = commands(&surrender_click(&mut a));
    assert_eq!(early.first(), Some(&(0x3EC, [1, 0, 0, 0])));
    assert!(early.contains(&(0x36, [0, 1, 0, 0])) && early.iter().all(|(id, _)| *id != 2), "{early:?}");
    assert!(commands(&a.send(4, &[("DLGResult", 1)])).iter().all(|(id, _)| *id != 2), "an OK closes the message");
    // Turn 5 (1001's third turn): the question; No keeps the duel.
    end_turns(&mut a, &mut b, 2);
    let ask = commands(&surrender_click(&mut a));
    assert!(ask.contains(&(0x36, [2, 1, 0, 0])), "{ask:?}");
    assert!(commands(&a.send(4, &[("DLGResult", 0)])).iter().all(|(id, _)| *id != 2));
    assert!(b.pushed().is_empty() || commands(&b.pushed()).iter().all(|(id, _)| *id != 2));
    // Yes.
    surrender_click(&mut a);
    let to_a = commands(&a.send(4, &[("DLGResult", 1)]));
    assert_eq!(to_a.iter().filter(|(id, _)| matches!(id, 0xF | 2)).copied().collect::<Vec<_>>(), [(0xF, [0, 0, 0, 0]), (2, [2, 12, 0, 0])]);
    let to_b = commands(&b.pushed());
    assert_eq!(to_b.iter().filter(|(id, _)| matches!(id, 0xF | 2)).copied().collect::<Vec<_>>(), [(0xF, [1, 0, 0, 0]), (2, [1, 12, 0, 0])]);
    assert_eq!(hub.lock().unwrap().record_result(1002, 1001, 0), [1, 0, 0], "1002's win is counted");
    assert!(a.send(3, &[("phase", 5)]).is_empty(), "nothing more once it ended");
}

#[test]
fn a_duel_whose_host_turned_surrender_off_has_no_surrender_entry() {
    let Some((mut a, mut b, hub)) = table(true) else { return };
    for id in [1001, 1002] {
        let mut hub = hub.lock().unwrap();
        let entry = hub.duel_entry(id).unwrap();
        hub.enter_duel(id, DuelEntry { no_surrender: true, ..entry });
    }
    enter(&mut a, 1001);
    enter(&mut b, 1002);
    a.pushed();
    a.send(0xC, &[("selectHand", 0)]);
    b.send(0xC, &[("selectHand", 1)]);
    a.pushed();
    let to_a = a.send(0xD, &[("choice", 1)]);
    let map: Vec<u8> = to_a.iter().find_map(|m| m.get("COMIDDATA").and_then(Value::as_bytes).map(<[u8]>::to_vec)).expect("a command map");
    assert!(!map.windows(4).any(|w| w == [0, 0, 0x0D, 0]), "no Deck entry: {map:?}");
    assert!(commands(&surrender_click(&mut a)).is_empty(), "a click that names it anyway does nothing");
}

#[test]
fn a_match_goes_on_after_a_surrender_like_after_any_lost_duel() {
    // Match Mode: a surrendered duel counts for the other player, who needs two wins; the janken follows (1500).
    let Some((mut a, mut b, _)) = table_of(true, 3, 8000) else { return };
    enter(&mut a, 1001);
    enter(&mut b, 1002);
    a.pushed();
    a.send(0xC, &[("selectHand", 0)]);
    b.send(0xC, &[("selectHand", 1)]);
    a.pushed();
    a.send(0xD, &[("choice", 1)]);
    b.pushed();
    end_turns(&mut a, &mut b, 2);
    surrender_click(&mut a);
    let to_a = commands(&a.send(4, &[("DLGResult", 1)]));
    assert!(to_a.contains(&(2, [2, 12, 0, 0])) && to_a.contains(&(1500, [0; 4])), "{to_a:?}");
    assert!(commands(&b.pushed()).contains(&(1500, [0; 4])));
}

#[test]
fn a_player_can_surrender_an_npc_duel_too() {
    // The NPC duel (DuelSession alone): the same menu and dialogs; Yes ends it as a loss for the player (the NPC's win
    // counted against the player) with the same two commands.
    let mut world = world(true);
    if world.engine_dir.is_none() {
        eprintln!("engine not fetched; skipping");
        return;
    }
    world.npc_decks.insert(124, Deck { main: vec![2; 40], ..Deck::default() });
    let mut hub = Hub::default();
    hub.enter_duel(1001, DuelEntry { deck: Deck { main: vec![1; 40], ..Deck::default() }, npc_id: Some(124), ..DuelEntry::default() });
    let hub = Arc::new(Mutex::new(hub));
    let mut s = DuelSession::new(Arc::new(world), hub.clone(), 9);
    // The client answers each pause marker 0x5F3 {seq} (the NPC's turn waits at the player's empty chances) with 0x7A18
    // {seq} once it has played the batch, as the connection DLL does (tools/mod/duel-observer.h).
    let send = |s: &mut DuelSession, name: u32, fields: &[(&str, u32)]| {
        let m = Message::reply(0x200C).with("duelRequestName", Value::U32(name));
        let mut out = s.handle(&Packet::Message(fields.iter().fold(m, |m, (k, v)| m.with(k, Value::U32(*v)))));
        while let Some(seq) = commands(&out).iter().find(|(id, _)| *id == 0x5F3).map(|(_, p)| p[0]) {
            let caught_up = Message::reply(0x200C).with("duelRequestName", Value::U32(0x7A18)).with("seq", Value::U32(seq));
            out = s.handle(&Packet::Message(caught_up));
        }
        out
    };
    s.handle(&Packet::Message(Message::reply(0x200A).with("player_id", Value::U32(1001)).with("autoSet", Value::U32(1))));
    send(&mut s, 0xD, &[("choice", 1)]);
    for _ in 0..2 {
        send(&mut s, 2, &[("CommandID", 4), ("player", 0), ("position", 0xB), ("index", 0)]);
        send(&mut s, 3, &[("phase", 5)]);
    }
    let click = |s: &mut DuelSession| send(s, 2, &[("CommandID", 10), ("player", 0), ("position", 0xD), ("index", 0)]);
    assert!(commands(&click(&mut s)).contains(&(0x36, [2, 1, 0, 0])), "turn 5: the question");
    let end = commands(&send(&mut s, 4, &[("DLGResult", 1)]));
    assert_eq!(end.iter().filter(|(id, _)| matches!(id, 0xF | 2)).copied().collect::<Vec<_>>(), [(0xF, [0, 0, 0, 0]), (2, [2, 12, 0, 0])]);
    assert_eq!(hub.lock().unwrap().record_result(1001, 124, 0), [0, 1, 0], "the loss is counted");
}

#[test]
fn a_duel_between_players_opens_the_same_with_the_anime_versions_on() {
    // The `anime-cards` setting (#60) changes which scripts the engine plays, not what the client is sent to open the
    // duel: the same setup, card table and piles as with it off.
    let opening = |anime: bool| {
        let (mut a, mut b, _) = table(true)?;
        a.world.settings.set("anime-cards", if anime { "on" } else { "off" }).unwrap();
        enter(&mut a, 1001);
        enter(&mut b, 1002);
        a.pushed();
        a.send(0xC, &[("selectHand", 0)]);
        b.send(0xC, &[("selectHand", 1)]);
        a.pushed();
        let to_a = a.send(0xD, &[("choice", 2)]);
        Some(commands(&to_a))
    };
    let (Some(on), Some(off)) = (opening(true), opening(false)) else { return };
    assert!(!off.is_empty());
    assert_eq!(on.len(), off.len(), "Normal Monsters are the same cards with the setting on");
}

/// Every duel is recorded (`recordings.rs`): the header names both players in the engine's order, each engine call
/// follows, and both players have the duel as their latest for `bug`.
#[test]
fn a_duel_between_players_is_recorded_for_replay() {
    let mut world = world(true);
    if world.engine_dir.is_none() { eprintln!("engine not fetched; skipping"); return }
    let dir = std::env::temp_dir().join(format!("yo3-pvp-recording-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let recordings = Arc::new(yo3_server::recordings::Recordings::at(&dir));
    world.recordings = Some(recordings.clone());
    let world = Arc::new(world);
    let hub = Arc::new(Mutex::new(Hub::default()));
    let deck = |row| Deck { main: vec![row; 40], ..Deck::default() };
    for ((me, them), deck) in [(1001, 1002), (1002, 1001)].into_iter().zip([deck(1), deck(2)]) {
        hub.lock().unwrap().enter_duel(me, DuelEntry { deck, duel_id: Some(DUEL), opponent: Some(them), best_of: 1, ..DuelEntry::default() });
    }
    let seat = |seed| {
        let (tx, inbox) = unbounded_channel();
        Seat { session: DuelSession::new(world.clone(), hub.clone(), seed).with_outbox(tx), inbox, world: world.clone() }
    };
    let (mut a, mut b) = (seat(3), seat(5));
    enter(&mut a, 1001);
    enter(&mut b, 1002);
    a.send(0xC, &[("selectHand", 0)]);
    b.send(0xC, &[("selectHand", 1)]);
    a.send(0xD, &[("choice", 2)]);
    let latest = recordings.latest(1001).expect("1001's duel");
    assert_eq!(latest.opponent.player_id, Some(1002));
    assert_eq!(recordings.latest(1002).expect("1002's duel").id, latest.id);
    let path = recordings.find(&latest.id).expect("its file");
    // The duel doesn't wait for the engine's identity: it is in the file once known, at the latest after the duel.
    let started = yo3_server::recordings::read(&path).unwrap();
    assert_eq!(started[1]["request"]["op"], "new");
    drop((a, b));
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let lines = loop {
        let lines = yo3_server::recordings::read(&path).unwrap();
        if !lines[0]["identity"].is_null() || std::time::Instant::now() > until { break lines }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    assert_eq!((lines[0]["format"].as_str(), lines[0]["kind"].as_str()), (Some("yo3-duel-recording"), Some("pvp")));
    let ids: Vec<u64> = lines[0]["players"].as_array().unwrap().iter().filter_map(|p| p["player_id"].as_u64()).collect();
    assert_eq!(ids, [1002, 1001], "1002 went first: engine team 0");
    assert!(lines[0]["identity"]["core"].as_str().is_some_and(|c| c.len() == 64), "the engine's dependency identity: {}", lines[0]);
    assert_eq!(lines[1]["request"]["op"], "new");
    assert_eq!(lines[1]["call"], 1);
    assert!(lines[1]["answer"]["messages"].is_array());
}

#[test]
fn an_admins_debug_command_runs_in_a_duel_between_players_and_both_see_it() {
    // #104 between players: with debug-duels on, both players hold the hidden power; a player's `!dev` command runs at
    // their Main Phase choice, both clients see its effect (here 1001's LP set to 1234: 0xF {player, 1234}), and the
    // other player's commands wait for their own choice. The duel then counts for nothing.
    use yo3_server::devduel::Command;
    let Some((mut a, mut b, hub)) = table(true) else { return };
    a.world.settings.set("debug-duels", "on").unwrap();
    enter(&mut a, 1001);
    enter(&mut b, 1002);
    a.pushed();
    a.send(0xC, &[("selectHand", 0)]);
    b.send(0xC, &[("selectHand", 1)]);
    a.pushed();
    let to_a = a.send(0xD, &[("choice", 1)]);
    b.pushed();
    assert!(commands(&to_a).iter().any(|(id, _)| *id == 4), "1001 goes first, at its Main Phase choice");
    assert_eq!(b.session.dev(vec![Command::Lp { opp: true, value: 100 }]), "Queued (1 waiting): they run at your next Main or Battle Phase choice.");
    assert_eq!(a.session.dev(vec![Command::Lp { opp: false, value: 1234 }]), "Done.");
    let (to_a, to_b) = (a.pushed(), b.pushed());
    let lp_change = |out: &[Message], player| commands(out).iter().any(|(id, p)| *id == 0xF && p[0] == player && p[1] == 1234);
    assert!(lp_change(&to_a, 0), "1001 sees its own LP change: {:?}", commands(&to_a));
    assert!(lp_change(&to_b, 1), "1002 sees the opponent's: {:?}", commands(&to_b));
    assert!(commands(&to_a).iter().any(|(id, _)| *id == 4), "1001 is asked again");
    let (lines, whole) = a.session.dev_field_whole();
    assert!(lines[0].starts_with("LP 1234 (you) / 8000 (opponent)"), "{lines:?}");
    assert!(whole.contains("0:deck:6960") && whole.contains("1:deck:5004"), "{whole}");
    // 1001 leaves: the duel ends, uncounted (debug-duels-count is off).
    drop(a);
    let _ = b.pushed();
    assert_eq!(hub.lock().unwrap().record_result(1001, 1002, 0), [0, 0, 0], "a debug duel counts no record (result 0 adds none)");
}

/// Clock slot 4 in `out`'s timers messages (0x14): (timerKind, start, other, other_max).
fn slot4(out: &[Message]) -> Vec<(u32, u32, u32, u32)> {
    let int = |m: &Message, k| m.get(k).and_then(Value::as_u32).unwrap_or(0);
    out.iter()
        .filter(|m| m.get("duelRequestName") == Some(&Value::U32(0x14)) && int(m, "timerKind") == 4)
        .map(|m| (int(m, "timerKind"), int(m, "start"), int(m, "other"), int(m, "other_max")))
        .collect()
}

fn tick_after(hub: &Arc<Mutex<Hub>>, secs: u64) {
    yo3_server::duel::tick_tables(hub, std::time::Instant::now() + std::time::Duration::from_secs(secs));
}

#[test]
fn an_opponent_who_never_picks_a_hand_gets_one_picked_when_the_janken_clock_runs_out() {
    // The janken screen shows a countdown (JankenScene 0x518446: the engine's clock slot 4, the timers message's
    // `other`) which at 0 only stops its hands taking clicks: it picks nothing. Without a clock an opponent who never
    // picked (away, or a game frozen on a crash dialog with its connection open) held the other on the janken screen
    // for good, a screen with no way back (and leaving an event's janken loses). Now both screens count down
    // `JANKEN_TIME`, and once it has run out (with a grace) the server picks a random hand for whoever hasn't.
    let (mut a, mut b, hub) = table(false).unwrap();
    enter(&mut a, 1001);
    let to_b = enter(&mut b, 1002);
    let to_a = a.pushed();
    let secs = yo3_server::table::JANKEN_TIME.as_secs() as u32;
    for out in [&to_a, &to_b] {
        assert_eq!(commands(out), [(1500, [0; 4])]);
        assert_eq!(slot4(out), [(4, 1, secs, secs)], "the janken's countdown runs");
    }
    a.send(0xC, &[("selectHand", 0)]);
    tick_after(&hub, secs as u64 - 1);
    assert!(commands(&b.pushed()).is_empty(), "not before the clock runs out");
    tick_after(&hub, secs as u64 + 10);
    let (to_a, to_b) = (commands(&a.pushed()), commands(&b.pushed()));
    let (Some(&(1501, [ra, their_a, mine_a, _])), Some(&(1501, [rb, their_b, mine_b, _]))) = (to_a.first(), to_b.first()) else {
        panic!("both resolved: {to_a:?} {to_b:?}")
    };
    assert_eq!((mine_a, their_b), (0, 0), "1001's own rock");
    assert_eq!(their_a, mine_b, "1002's hand, picked for it, as each sees it");
    assert!(mine_b < 3);
    match ra {
        0 => assert_eq!(rb, 0),
        1 => assert_eq!(rb, 2),
        _ => assert_eq!((ra, rb), (2, 1)),
    }
}

#[test]
fn a_drawn_janken_restarts_its_clock_and_a_winner_who_never_chooses_goes_first() {
    let (mut a, mut b, hub) = table(false).unwrap();
    enter(&mut a, 1001);
    enter(&mut b, 1002);
    a.pushed();
    let secs = yo3_server::table::JANKEN_TIME.as_secs() as u32;
    a.send(0xC, &[("selectHand", 0)]);
    let drawn = b.send(0xC, &[("selectHand", 0)]);
    assert_eq!(commands(&drawn), [(1501, [0, 0, 0, 0])]);
    assert_eq!(slot4(&drawn), [(4, 1, secs, secs)], "the screens ask again, with a new countdown");
    assert_eq!(slot4(&a.pushed()), [(4, 1, secs, secs)]);
    a.send(0xC, &[("selectHand", 0)]);
    let won = b.send(0xC, &[("selectHand", 1)]);
    assert_eq!(commands(&won), [(1501, [2, 0, 1, 0]), (1502, [0; 4])]);
    assert_eq!(slot4(&won), [(4, 1, secs, secs)], "the turn order's countdown, on the loser's screen too");
    let to_a = a.pushed();
    assert_eq!(commands(&to_a), [(1501, [1, 1, 0, 0]), (1502, [1, 0, 0, 0])]);
    assert_eq!(slot4(&to_a), [(4, 1, secs, secs)]);
    tick_after(&hub, secs as u64 + 10);
    assert_eq!(commands(&a.pushed()).first(), Some(&(1503, [1, 0, 0, 0])), "the winner goes first");
    assert_eq!(commands(&b.pushed()).first(), Some(&(1503, [2, 0, 0, 0])));
    tick_after(&hub, 3 * secs as u64);
    assert!(a.pushed().is_empty() && b.pushed().is_empty(), "decided once");
}

#[test]
fn card_swap_counts_down_and_a_seat_that_never_finishes_goes_on_to_the_janken() {
    // Card Swap's countdown reads the same slot 4 (0x4496C0), and at 0 the client ends the swap by itself (0x1F4F,
    // then 0xE). A client that never does (frozen) is moved on by the server after `SWAP_TIME` and a grace, with the
    // deck it had; the janken's clock starts once both seats are at the janken.
    let Some((mut a, mut b, hub)) = side_decked_match() else { return };
    let (to_a, to_b) = second_wins(&mut a, &mut b);
    // What came after the duel's end (command 2): the janken's own clocks came before it.
    let after_end = |out: &[Message]| -> Vec<Message> {
        let end = out.iter().rposition(|m| m.get("id") == Some(&Value::U32(2))).expect("the duel's end");
        out[end..].to_vec()
    };
    let (to_a, to_b) = (after_end(&to_a), after_end(&to_b));
    let swap_secs = yo3_server::table::SWAP_TIME.as_secs() as u32;
    assert_eq!(commands(&to_a).last(), Some(&(1504, [0; 4])), "1001 swaps");
    assert_eq!(slot4(&to_a), [(4, 1, swap_secs, swap_secs)], "with Card Swap's countdown");
    assert_eq!(commands(&to_b).last(), Some(&(1500, [0; 4])), "1002 goes to the janken");
    assert!(slot4(&to_b).is_empty(), "whose clock waits for 1001");
    tick_after(&hub, swap_secs as u64 - 1);
    assert!(a.pushed().is_empty());
    tick_after(&hub, swap_secs as u64 + 30);
    let secs = yo3_server::table::JANKEN_TIME.as_secs() as u32;
    let to_a = a.pushed();
    assert_eq!(commands(&to_a), [(1500, [0; 4])], "1001 is moved on to the janken");
    assert_eq!(slot4(&to_a), [(4, 1, secs, secs)]);
    assert_eq!(slot4(&b.pushed()), [(4, 1, secs, secs)], "both janken clocks start together");
}

/// The server's own texts among `out` (the connection DLL shows them in the duel's dialogs).
fn server_texts(out: &[Message]) -> Vec<String> {
    out.iter().filter(|m| m.get("duelRequestName") == Some(&Value::U32(0x7A12))).filter_map(|m| m.get("text")?.as_str()).collect()
}

#[test]
fn destiny_draw_between_players_is_for_a_player_with_destiny_cards_in_the_deck() {
    // `destiny-draw` on, at 1000 LP: 1002 tagged its deck's card Destiny (row 2), 1001 tagged nothing. 1001 goes
    // first (no draw); at 1002's first draw the engine asks it Destiny Draw's question, in the server's text.
    let Some((mut a, mut b, hub)) = table_of(true, 1, 1000) else { return };
    a.world.settings.set("destiny-draw", "on").unwrap();
    hub.lock().unwrap().card_tags.write(1002, &std::collections::BTreeMap::from([(2, 16)])).unwrap();
    enter(&mut a, 1001);
    enter(&mut b, 1002);
    a.pushed();
    a.send(0xC, &[("selectHand", 0)]);
    b.send(0xC, &[("selectHand", 1)]);
    a.pushed();
    a.send(0xD, &[("choice", 1)]);
    b.pushed();
    let to_a = a.send(3, &[("phase", 5)]);
    let to_b = b.pushed();
    assert!(server_texts(&to_b).iter().any(|t| t.contains("Destiny Draw")), "1002 is asked: {:?}", server_texts(&to_b));
    assert!(!server_texts(&to_a).iter().any(|t| t.contains("Destiny Draw")), "1001 has no Destiny card");
}

#[test]
fn destiny_draw_between_players_is_off_by_default() {
    let Some((mut a, mut b, hub)) = table_of(true, 1, 1000) else { return };
    hub.lock().unwrap().card_tags.write(1002, &std::collections::BTreeMap::from([(2, 16)])).unwrap();
    enter(&mut a, 1001);
    enter(&mut b, 1002);
    a.pushed();
    a.send(0xC, &[("selectHand", 0)]);
    b.send(0xC, &[("selectHand", 1)]);
    a.pushed();
    a.send(0xD, &[("choice", 1)]);
    b.pushed();
    a.send(3, &[("phase", 5)]);
    assert!(!server_texts(&b.pushed()).iter().any(|t| t.contains("Destiny Draw")));
}

#[test]
fn destiny_draw_in_a_tag_duel_against_computers_is_from_the_players_own_deck_issue_71() {
    // One person with three computers: the player's own Destiny cards at the player's own turns, whoever goes first. The
    // team that goes second starts with its partner's cards in play, whose Deck the skill read instead.
    for (choice, turns) in [(1, 2), (2, 0)] {
        let mut world = world(true);
        if world.engine_dir.is_none() { return }
        world.npc_decks.insert(124, Deck { main: vec![2; 40], ..Deck::default() });
        world.test_tag = Some(vec![2]);
        world.test_lp = Some(1000);
        world.settings.set("destiny-draw", "on").unwrap();
        let mut hub = Hub::default();
        hub.enter_duel(1001, DuelEntry { deck: Deck { main: vec![1; 40], ..Deck::default() }, npc_id: Some(124), ..DuelEntry::default() });
        hub.card_tags.write(1001, &std::collections::BTreeMap::from([(1, 16)])).unwrap();
        let mut s = DuelSession::new(Arc::new(world), Arc::new(Mutex::new(hub)), 9);
        let mut asked = false;
        let mut send = |s: &mut DuelSession, name: u32, fields: &[(&str, u32)]| {
            let m = Message::reply(0x200C).with("duelRequestName", Value::U32(name));
            let mut out = s.handle(&Packet::Message(fields.iter().fold(m, |m, (k, v)| m.with(k, Value::U32(*v)))));
            loop {
                asked |= server_texts(&out).iter().any(|t| t.starts_with("Destiny Draw:"));
                let Some(seq) = commands(&out).iter().find(|(id, _)| *id == 0x5F3).map(|(_, p)| p[0]) else { break };
                let caught_up = Message::reply(0x200C).with("duelRequestName", Value::U32(0x7A18)).with("seq", Value::U32(seq));
                out = s.handle(&Packet::Message(caught_up));
            }
        };
        s.handle(&Packet::Message(Message::reply(0x200A).with("player_id", Value::U32(1001)).with("autoSet", Value::U32(1))));
        send(&mut s, 0xD, &[("choice", choice)]);
        // Going first, the player's next draw is on turn 5, after its partner's turn.
        for _ in 0..turns {
            send(&mut s, 2, &[("CommandID", 4), ("player", 0), ("position", 0xB), ("index", 0)]);
            send(&mut s, 3, &[("phase", 5)]);
        }
        assert!(asked, "choice {choice}: the player is asked at their own draw");
    }
}
