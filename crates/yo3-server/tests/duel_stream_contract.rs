//! The duel connection (DuelServerConnection), opened after the 0x22C4 push. Both directions are
//! key/value messages with a duelRequestName. The client sends request 0x200C (built by 0x49F990)
//! with duelRequestName 1-0xF, and 0x200A once on connecting. The server's messages go through
//! the pump 0x5233A0, which switches on duelRequestName 0x10-0x15 (0x5201A0); 0x11 is an engine
//! command {id, param1..param4}, queued as {id, request, param1..param4} (0x523541) and popped by
//! the scenes (0x522A50). A negative request id counts as a lost connection (0x4F1860). A scene
//! pops the next command only once its queued states (animations) are done (0x4D3220, 0x517B90),
//! so several commands can be sent at once.
mod common;

use std::sync::{Arc, Mutex};

use yo3_proto::{Message, Packet, Value};
use yo3_server::duel::{DuelSession, SERVER_DUEL};
use yo3_server::front::{Deck, DuelEntry, Hub, World};

/// A deck whose main cards are rows `first..first + main`.
fn deck(first: u16, main: u16, extra: usize) -> Deck {
    Deck { id: 1, name: "Deck".into(), main: (first..first + main).collect(), extra: vec![2; extra], side: vec![], protector: 0 }
}

/// Player 1002 brings a 40-card deck against NPC 124, whose deck has 41 cards and 2 extra.
fn session() -> DuelSession {
    let mut world = World::new((1..=20).collect());
    world.npc_decks.insert(124, deck(1000, 41, 2));
    let mut hub = Hub::default();
    hub.enter_duel(1002, DuelEntry { deck: deck(100, 40, 0), npc_id: Some(124), ..DuelEntry::default() });
    DuelSession::new(Arc::new(world), Arc::new(Mutex::new(hub)), 7)
}

fn duel_msg(name: u32, fields: &[(&str, u32)]) -> Packet {
    let m = Message::reply(0x200C).with("duelRequestName", Value::U32(name));
    Packet::Message(fields.iter().fold(m, |m, (k, v)| m.with(k, Value::U32(*v))))
}

fn enter(s: &mut DuelSession) -> Vec<Message> {
    let m = Message::reply(0x200A).with("player_id", Value::U32(1002)).with("autoSet", Value::U32(1));
    s.handle(&Packet::Message(m))
}

/// The engine commands among `replies`: (id, [param1..param4]).
fn commands(replies: &[Message]) -> Vec<(u32, [u32; 4])> {
    replies
        .iter()
        .filter(|m| m.get("duelRequestName") != Some(&Value::U32(0x15)))
        .map(|m| {
            assert_eq!(m.request(), Some(SERVER_DUEL), "{m:?}");
            assert_eq!(m.get("duelRequestName"), Some(&Value::U32(0x11)), "{m:?}");
            let int = |k| m.get(k).and_then(Value::as_u32).unwrap_or_else(|| panic!("{k} in {m:?}"));
            (int("id"), [int("param1"), int("param2"), int("param3"), int("param4")])
        })
        .collect()
}

#[test]
fn entering_the_duel_starts_the_janken() {
    // JankenScene (0x518400) pops commands while the duel connection is up; 1500 (0x5DC) shows the
    // three hands (beginJanken, 0x518D80).
    let mut s = session();
    assert_eq!(commands(&enter(&mut s)), [(1500, [0; 4])]);
}

#[test]
fn a_hand_is_answered_with_both_hands_and_the_result() {
    // applyMyHand (0x518C00) sends duelRequestName 0xC {selectHand: 0 rock, 1 scissors, 2 paper}
    // (0x4F1330). 1501 (0x5DD) calls resolveJanken(myHand = param3, yourHand = param2, result =
    // param1: 0 draw, 1 win, 2 lose; tables 0x7F529C, 0x7F52A8).
    for hand in 0..3 {
        let mut s = session();
        enter(&mut s);
        let replies = s.handle(&duel_msg(0xC, &[("selectHand", hand)]));
        let cmds = commands(&replies);
        let (id, [result, theirs, mine, _]) = cmds[0];
        assert_eq!((id, mine), (1501, hand));
        assert!(theirs < 3);
        // Rock beats scissors, scissors beat paper, paper beats rock: hand + 1 loses to hand.
        let expected = if theirs == hand { 0 } else if theirs == (hand + 1) % 3 { 1 } else { 2 };
        assert_eq!(result, expected, "{cmds:?}");
        match result {
            // A draw: after the reveal the scene goes back to choosing by itself (0x518F50 ->
            // selectJanken 0x518ED0), so nothing follows.
            0 => assert!(cmds[1..].is_empty(), "{cmds:?}"),
            // Won: 1502 with param1 != 0 lets this player choose (selectFirst, 0x5191A0).
            1 => assert_eq!(cmds[1..], [(1502, [1, 0, 0, 0])]),
            // Lost: the CPU goes first. 1502 with 0 (beginFirst: wait), 1503 resolveFirst(isFirst =
            // param1 == 1, 0x519230), whose step plays Janken.resolveFirst and leaves the scene by
            // itself (0x519370). No 1505: in JankenScene it is the match's end (0x5185A3: the match
            // result at MainGamen+0x820, then a DuelResult and the exit; traced, it never ran here).
            _ => {
                assert_eq!(cmds[1..3], [(1502, [0; 4]), (1503, [2, 0, 0, 0])]);
                assert!(!cmds.iter().any(|(id, _)| *id == 1505), "{cmds:?}");
            }
        }
    }
}

#[test]
fn after_a_draw_the_chat_window_says_to_pick_again_issue_83() {
    // After a draw the scene shows both hands for a moment and goes back to choosing (selectJanken 0x518ED0) with no
    // word, and the Ultimate Match's computer match shows its clock at 0: a player read it as a hang (#83). The
    // player's chat window says it was a draw; nothing after a win or a loss.
    let mut world = World::new((1..=20).collect());
    world.npc_decks.insert(124, deck(1000, 41, 2));
    let server = common::Server::with_world(world);
    let mut front = server.join(1002, "Kaiba");
    let (mut draws, mut others) = (0, 0);
    for seed in 0..12 {
        server.hub.lock().unwrap().enter_duel(1002, DuelEntry { deck: deck(100, 40, 0), npc_id: Some(124), ..DuelEntry::default() });
        let mut s = DuelSession::new(server.world.clone(), server.hub.clone(), seed);
        enter(&mut s);
        front.pushed();
        let cmds = commands(&s.handle(&duel_msg(0xC, &[("selectHand", 0)])));
        std::thread::sleep(std::time::Duration::from_millis(50));
        let said: Vec<String> = front.pushed().iter().filter(|m| m.request() == Some(0x2455))
            .filter_map(|m| m.items[0].get("chat_str").and_then(Value::as_str)).collect();
        if cmds[0].1[0] == 0 {
            draws += 1;
            assert_eq!(said, ["A draw: pick rock, paper or scissors again."]);
        } else {
            others += 1;
            assert!(!said.iter().any(|l| l.contains("draw")), "{said:?}");
        }
    }
    assert!(draws > 0 && others > 0, "both cases came up: {draws} draws, {others} others");
}

#[test]
fn the_winner_picks_first_or_second() {
    // applySelectFirst (0x518C60) sends duelRequestName 0xD {choice: 1 first, 2 second} (0x4F1430).
    for choice in [1, 2] {
        let mut s = session();
        enter(&mut s);
        let replies = s.handle(&duel_msg(0xD, &[("choice", choice)]));
        assert_eq!(commands(&replies)[0], (1503, [choice, 0, 0, 0]));
        assert!(!commands(&replies).iter().any(|(id, _)| *id == 1505));
    }
}

#[test]
fn the_duel_opens_after_the_janken() {
    // Pump case 0x15 stores FirstPlayer (engine+0x1AC), PlayerNum (+0x1B0, this client's player; the
    // scenes compare players with it), and per player PlayerType, MainDeckNum and ExtraDeckNum
    // (+0x1C4.., +0x1DC.., which command 0x1A keeps counting). Then the commands: 1 starts the duel
    // (DuelScene 0x514290), 0xF sets a player's LP {player, LP} (DuelCockpit 0x502EB0), 5 a phase
    // {player, phase: 0 draw} (DuelScene, DuelCockpit). Live: LP 8000 on both sides, DP lit. The
    // first turn needs no 6 (turn change), which would count it as turn 2.
    for (choice, first) in [(1, 0), (2, 1)] {
        let mut s = session();
        enter(&mut s);
        let replies = s.handle(&duel_msg(0xD, &[("choice", choice)]));
        let setup = replies.iter().find(|m| m.get("duelRequestName") == Some(&Value::U32(0x15))).expect("setup");
        assert_eq!(setup.request(), Some(SERVER_DUEL));
        let expected = [("FirstPlayer", first), ("PlayerNum", 0), ("MainDeckNum001", 40), ("MainDeckNum002", 41)]
            .into_iter()
            .chain([("ExtraDeckNum001", 0), ("ExtraDeckNum002", 2)]);
        for (k, v) in expected {
            assert_eq!(setup.get(k), Some(&Value::U32(v)), "{k}");
        }
        assert!(setup.get("PlayerType001").is_some() && setup.get("PlayerType002").is_some());
        let others: Vec<_> = commands(&replies)[1..].iter().filter(|(id, _)| ![1000, 0x1A].contains(id)).copied().collect();
        // DeckReset 0x16 {player, pile zone} (DuelCardManager 0x4FF3A5) sets each deck (0xD) and extra deck (0xC) pile
        // from the setup's counts and shows it; the piles count themselves from there (0x4FBF30, 0x5000E0).
        let piles = [(0x16, [0, 0xD, 0, 0]), (0x16, [1, 0xD, 0, 0]), (0x16, [0, 0xC, 0, 0]), (0x16, [1, 0xC, 0, 0])];
        // Without the rules engine (as here) the duel then ends at once as a draw: command 2 {3}, see below.
        let end = [(5, [first, 0, 0, 0]), (2, [3, 0, 0, 0])];
        let opening = [(1, [0; 4]), (0xF, [0, 8000, 0, 0]), (0xF, [1, 8000, 0, 0])].into_iter().chain(piles).chain(end);
        assert_eq!(others, opening.collect::<Vec<_>>());
    }
}

/// Where each uid is in the card table after `cmds` (command 1000), and its row.
fn table(cmds: &[(u32, [u32; 4])]) -> std::collections::HashMap<u32, (u32, u32)> {
    cmds.iter().filter(|(id, _)| *id == 1000).map(|(_, [uid, row, _, place])| (*uid, (*row, *place))).collect()
}

#[test]
fn both_decks_go_into_the_card_table_shuffled() {
    // Command 1000 (0x521DF0) sets a card in the engine's card table {uid, CARD_Prop row, 0, player |
    // zone << 8 | index << 16}, adding it if new; the scenes find cards there (0x523DF0 by place,
    // 0x523D40 by uid) and the card objects show the row's image (0x4FB090: data/card/<cid>_<n>.png).
    let mut s = session();
    enter(&mut s);
    let cmds = commands(&s.handle(&duel_msg(0xD, &[("choice", 1)])));
    let first: Vec<_> = cmds.iter().take_while(|(id, _)| *id != 1).filter(|(id, _)| *id == 1000).collect();
    assert_eq!(first.len(), 81, "every main deck card, before the duel starts");
    let mut uids: Vec<_> = first.iter().map(|(_, p)| p[0]).collect();
    uids.sort();
    uids.dedup();
    assert_eq!(uids.len(), 81);
    for (player, rows) in [(0, 100..140), (1, 1000..1041)] {
        let mut deck: Vec<_> = first.iter().filter(|(_, p)| p[3] & 0xFF == player).map(|(_, p)| (p[3] >> 16, p[1])).collect();
        assert!(first.iter().filter(|(_, p)| p[3] & 0xFF == player).all(|(_, p)| p[3] >> 8 & 0xFF == 0xD));
        deck.sort();
        assert_eq!(deck.iter().map(|(i, _)| *i).collect::<Vec<_>>(), (0..rows.len() as u32).collect::<Vec<_>>());
        let mut got: Vec<_> = deck.iter().map(|(_, r)| *r).collect();
        assert_ne!(got, rows.clone().collect::<Vec<_>>(), "shuffled");
        got.sort();
        assert_eq!(got, rows.collect::<Vec<_>>());
    }
}

#[test]
fn each_player_draws_five_before_the_first_draw_phase() {
    // A draw: the card moves to the hand in the card table (1000, zone 0xB), then command 0x1A moves
    // it on screen {uid | row << 16, from, to} with places as player | zone << 1 | index << 6
    // (DuelCardManager 0x4FF6A2; deck to hand plays the draw sound and counts it). Live: five cards
    // in the player's hand, five face down in the CPU's.
    for (choice, first) in [(1, 0), (2, 1)] {
        let mut s = session();
        enter(&mut s);
        let cmds = commands(&s.handle(&duel_msg(0xD, &[("choice", choice)])));
        let start = cmds.iter().position(|(id, _)| *id == 1).unwrap();
        let decks = table(&cmds[..start]);
        let moves: Vec<_> = cmds.iter().filter(|(id, _)| *id == 0x1A).collect();
        assert_eq!(moves.len(), 10);
        for (n, (_, [card, from, to, _])) in moves.iter().enumerate() {
            let player = if n < 5 { first } else { 1 - first };
            let (uid, row) = (card & 0xFFFF, card >> 16);
            let (deck_row, deck_place) = decks[&uid];
            assert_eq!((row, deck_place & 0xFF, deck_place >> 8 & 0xFF), (deck_row, player, 0xD));
            assert_eq!((*from & 1, *from >> 1 & 0x1F), (player, 0xD));
            assert_eq!((*to & 1, *to >> 1 & 0x1F, *to >> 6), (player, 0xB, n as u32 % 5));
        }
        let hands = table(&cmds[start..]);
        assert_eq!(hands.len(), 10);
        assert!(hands.values().all(|(_, place)| place >> 8 & 0xFF == 0xB));
        assert_eq!(cmds[cmds.len() - 2].0, 5, "the Draw Phase comes last, before the engine-less draw");
    }
}

#[test]
fn without_the_rules_engine_an_npc_duel_ends_at_once_as_a_draw() {
    // Issue #2: with no engine (not fetched, or its program missing) the scripted opening stopped at the first Draw Phase
    // and the duel hung there. Now it ends as a draw (command 2 {3}, the same end as a failed engine) and the front
    // hears of it, as the server's startup error promises.
    for choice in [1, 2] {
        let mut s = session();
        enter(&mut s);
        let cmds = commands(&s.handle(&duel_msg(0xD, &[("choice", choice)])));
        assert_eq!(cmds.last(), Some(&(2, [3, 0, 0, 0])), "{cmds:?}");
    }
}

#[test]
fn a_duel_with_nothing_to_open_is_cancelled_before_the_janken() {
    // Without a duel entry, or against an NPC the server has no deck for (a server without the game's data: Select Deck
    // refuses an unknown NPC otherwise), the janken and turn order were played and then nothing came: the client sat on
    // the duel field for good. Now the duel connection is cancelled as one that comes after its match ended: command 2
    // {1, 14}, and the front's 0x2009 (duel_end 3), which the pre-janken screen answers. Later requests get nothing.
    let mut s = DuelSession::new(Arc::new(World::new(vec![])), Arc::new(Mutex::new(Hub::default())), 7);
    assert_eq!(commands(&enter(&mut s)), [(2, [1, 14, 0, 0])], "no duel entry");
    assert!(s.handle(&duel_msg(0xC, &[("selectHand", 0)])).is_empty());
    let mut hub = Hub::default();
    hub.enter_duel(1002, DuelEntry { deck: deck(100, 40, 0), npc_id: Some(999), ..DuelEntry::default() });
    let mut s = DuelSession::new(Arc::new(World::new((1..=20).collect())), Arc::new(Mutex::new(hub)), 7);
    assert_eq!(commands(&enter(&mut s)), [(2, [1, 14, 0, 0])], "an NPC with no deck");
    assert!(s.handle(&duel_msg(0xD, &[("choice", 1)])).is_empty());
}

#[test]
fn other_duel_messages_get_no_answer_yet() {
    let mut s = session();
    enter(&mut s);
    // A card list's picks (6 SetIndex, 7 {index, data}) and its close (4 DLGResult) with no choice pending.
    assert!(s.handle(&duel_msg(6, &[("SetIndex", 0)])).is_empty());
    assert!(s.handle(&duel_msg(7, &[("index", 0), ("data", 1)])).is_empty());
    assert!(s.handle(&duel_msg(4, &[("DLGResult", 1)])).is_empty());
    assert!(s.handle(&Packet::Message(Message::reply(0x2724))).is_empty());
}

#[test]
fn command_data_gives_each_card_its_command_bits() {
    // Pump case 0x12 (0x5237CE): comIDsize pairs of u32 BE (card place, command bits) fill the command
    // map (0x520330), which the field queries by place `player | zone << 8 | index << 16` (0x5204E0;
    // DuelFieldManager highlights cards whose bits, less 0x2000, are set); then helpIDsize u32 pairs
    // and otherFlagSize byte pairs. Live: a hand card with bits 0-13 opens a 14-entry menu.
    let m = yo3_server::duel::command_data(&[(0x0001_0B00, 1 << 4 | 1 << 6), (0x0000_0B00, 1 << 1)], &[]);
    assert_eq!(m.request(), Some(SERVER_DUEL));
    assert_eq!(m.get("duelRequestName"), Some(&Value::U32(0x12)));
    assert_eq!(m.get("comIDsize"), Some(&Value::U32(2)));
    assert_eq!(m.get("helpIDsize"), Some(&Value::U32(0)));
    assert_eq!(m.get("otherFlagSize"), Some(&Value::U32(0)));
    let data = [0x00, 0x01, 0x0B, 0x00, 0, 0, 0, 0x50, 0x00, 0x00, 0x0B, 0x00, 0, 0, 0, 0x02];
    assert_eq!(m.get("COMIDDATA"), Some(&Value::Bin(data.to_vec())));
}

#[test]
fn a_card_command_names_the_command_and_the_card() {
    // Client duelRequestName 2 (0x520FD0), sent when a menu entry is chosen ("decide"): CommandID is
    // the bit number (0 Attack, 1 See Details, 2 Special Summon, 3 Activate Effect, 4 Summon, 5 Flip
    // Summon, 6/7 Set, 8 to Attack, 9 to Defence Position, 10 Surrender, 11 Confirm, 12 Draw, 13
    // Shuffle: the menu 0x4F9320 and duel_cardcmd.swf), position the zone and index the card in it.
    // Live: Summon on hand card 1 sent {CommandID 4, player 0, position 11, index 1}.
    let fields = [("CommandID", 4), ("player", 0), ("position", 11), ("index", 1)];
    let Packet::Message(m) = duel_msg(2, &fields) else { unreachable!() };
    let cmd = yo3_server::duel::CardCommand::from_message(&m).expect("a card command");
    assert_eq!((cmd.command, cmd.player, cmd.zone, cmd.index), (4, 0, 0xB, 1));
    let Packet::Message(other) = duel_msg(4, &[("DLGResult", 1)]) else { unreachable!() };
    assert!(yo3_server::duel::CardCommand::from_message(&other).is_none());
}

#[test]
fn a_test_deck_replaces_the_players_main_deck() {
    // Testing aids (--duel-deck, --duel-extra): the player's main deck becomes the given rows repeated to 40 cards, so
    // a live check can count on a card being drawn, and the extra deck the given rows.
    let mut world = World::new((1..=20).collect());
    world.npc_decks.insert(124, deck(1000, 41, 2));
    world.test_deck = Some(vec![7, 8]);
    world.test_extra = Some(vec![9, 9, 9]);
    let mut hub = Hub::default();
    hub.enter_duel(1002, DuelEntry { deck: deck(100, 40, 0), npc_id: Some(124), ..DuelEntry::default() });
    let mut s = DuelSession::new(Arc::new(world), Arc::new(Mutex::new(hub)), 7);
    enter(&mut s);
    let replies = s.handle(&duel_msg(0xD, &[("choice", 1)]));
    let setup = replies.iter().find(|m| m.get("duelRequestName") == Some(&Value::U32(0x15))).expect("setup");
    assert_eq!(setup.get("ExtraDeckNum001"), Some(&Value::U32(3)));
    let cmds = commands(&replies);
    let table = cmds.iter().take_while(|(id, _)| *id != 1);
    let mut rows: Vec<_> = table.filter(|(id, p)| *id == 1000 && p[3] & 0xFF == 0).map(|(_, p)| p[1]).collect();
    rows.sort();
    assert_eq!(rows, [vec![7; 20], vec![8; 20]].concat());
}

#[test]
fn an_npc_duel_hides_the_npcs_cards_like_a_player_opponents() {
    // The client draws a card from the row its card table entry (1000) or move (0x1A uid | row << 16) gives, and the
    // attack-target window and card panel show it, face-down or not: live (v0.0.10), Pegasus' face-down Toon Masked
    // Sorcerer showed with its name, art and ATK/DEF. Against an NPC, as against a player, its deck, hand, extra deck and
    // face-down cards come with row 0; a card turned face-up comes with its row.
    use serde_json::json;
    use yo3_server::translate::CardStats;
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cards = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<std::collections::HashMap<_, _>>();
    let (client, npc): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, table) = yo3_server::duel::npc_translator(0, [&client, &npc], cards);
    // The table entries (the opening starts with the usable zones, 1006).
    let cmds: Vec<_> = commands(&table).into_iter().filter(|(id, _)| *id == 1000).collect();
    assert_eq!(cmds[0], (1000, [2, 100, 4100, 0xD << 8]), "the player's own deck shows (uid 2: the player's cards are even, #99)");
    assert!(cmds[10..].iter().all(|(id, p)| *id == 1000 && p[1] == 0 && p[2] == 0), "the NPC's deck: {cmds:?}");
    let int = |m: &Message, k: &str| m.get(k).and_then(Value::as_u32).unwrap_or(0);
    let events = |t: &mut yo3_server::translate::Translator, m: serde_json::Value| -> Vec<(u32, [u32; 4])> {
        t.events(&[m]).iter().map(|m| (int(m, "id"), [int(m, "param1"), int(m, "param2"), int(m, "param3"), int(m, "param4")])).collect()
    };
    let drawn = events(&mut t, json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }] }));
    assert!(drawn.iter().all(|(id, p)| *id != 1000 || p[1] == 0), "its hand: {drawn:?}");
    let place = |location, sequence, position| json!({ "controller": 1, "location": location, "sequence": sequence, "position": position });
    let set = events(&mut t, json!({ "type": 50, "cid": 4200, "from": place(2, 0, 10), "to": place(4, 2, 8) }));
    assert!(set.iter().all(|(id, p)| *id != 1000 || p[1] == 0) && !set.iter().any(|(id, _)| *id == 0x3EB), "its Set monster: {set:?}");
    let flipped = events(&mut t, json!({ "type": 53, "code": 4200, "cid": 4200, "controller": 1, "location": 4, "sequence": 2,
        "prev_position": 8, "position": 1 }));
    assert!(flipped.iter().any(|(id, p)| *id == 1000 && p[1] == 200), "turned face-up, it shows: {flipped:?}");
}

/// A session for `seed` with an outbox (what is pushed before a reply), and a slow brain when `slow`.
fn seated_npc(dir: &std::path::Path, seed: u64, slow: bool) -> (DuelSession, tokio::sync::mpsc::UnboundedReceiver<Message>) {
    use yo3_server::duelcheck::scenario::card;
    use yo3_server::translate::CardStats;
    let mut world = World::new((1..=20).collect());
    world.npc_decks.insert(124, deck(1000, 41, 0));
    world.engine_dir = Some(dir.to_path_buf());
    // The engine needs the cards the rows stand for: a few plain monsters (and spells) spread over both decks.
    let pool = ["Giant Orc", "Marauding Captain", "Mystical Elf", "Dark Hole", "Axe Raider"].map(card);
    for row in (100..140).chain(1000..1041) {
        let cid = pool[row as usize % pool.len()];
        world.cards.insert(row, CardStats { cid, atk: 1000, def: 1000, level: 4, attribute: 1, race: 1 });
    }
    let mut hub = Hub::default();
    hub.enter_duel(1002, DuelEntry { deck: deck(100, 40, 0), npc_id: Some(124), ..DuelEntry::default() });
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let mut s = DuelSession::new(Arc::new(world), Arc::new(Mutex::new(hub)), seed).with_outbox(tx);
    if slow {
        s = s.with_slow_decisions(std::time::Duration::ZERO);
    }
    (s, rx)
}

/// What the client gets for `packet`: the pieces pushed while the request was handled, then its reply (the connection
/// sends the reply through the same outbox once the handler returns).
fn sent_for(s: &mut DuelSession, rx: &mut tokio::sync::mpsc::UnboundedReceiver<Message>, packet: &Packet) -> (Vec<(u32, [u32; 4])>, usize) {
    let reply = s.handle(packet);
    let mut all: Vec<Message> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
    let pushed = all.len();
    all.extend(reply);
    (commands(&all), pushed)
}

#[test]
fn an_npc_turn_sent_in_pieces_is_the_batch_sent_whole_issue_122() {
    // A brain that calls its decisions slow gets the steps decided so far sent before each one (#122): the pieces and
    // the reply, put together, are what one batch holds for the duel bot. The NPC goes first: after the janken's
    // result, or the player choosing second.
    let Some(dir) = yo3_server::duelcheck::scenario::engine_dir() else { return };
    let mut pieces_seen = 0;
    for seed in 1..=6 {
        let runs = [false, true].map(|slow| {
            let (mut s, mut rx) = seated_npc(&dir, seed, slow);
            enter(&mut s);
            let (mut got, mut pushed) = sent_for(&mut s, &mut rx, &duel_msg(0xC, &[("selectHand", 0)]));
            if got.iter().any(|(id, p)| *id == 1502 && p[0] == 1) {
                let (more, n) = sent_for(&mut s, &mut rx, &duel_msg(0xD, &[("choice", 2)]));
                got.extend(more);
                pushed += n;
            }
            (got, pushed)
        });
        let (whole, whole_pushed) = runs[0].clone();
        let (pieces, pieces_pushed) = runs[1].clone();
        assert_eq!(whole_pushed, 0, "the duel bot's turn goes out whole");
        // The thinking markers (below) are the pieces' own.
        let pieces: Vec<_> = pieces.into_iter().filter(|(id, _)| *id != yo3_server::translate::THINKING).collect();
        assert_eq!(pieces, whole, "seed {seed}: the pieces put together are the whole batch");
        pieces_seen += pieces_pushed;
    }
    assert!(pieces_seen > 0, "a slow brain's turn was sent in pieces at least once");
}

#[test]
fn an_npc_deciding_slowly_shows_now_thinking_on_its_side_and_stops_after_issue_122() {
    // While a slow brain (the language model's) decides, the client shows the NPC thinking: our marker 0x5F5 {side, 1}
    // ends the piece sent before the decision and {side, 0} follows it (`tools/mod/duel-thinking.h`: the cockpit's
    // "Now Thinking" and the portrait's glow on that side, 0x503300 and 0x503220). The duel bot, which answers at once,
    // never sends it.
    let Some(dir) = yo3_server::duelcheck::scenario::engine_dir() else { return };
    let think = yo3_server::translate::THINKING;
    let mut shown = 0;
    for seed in 1..=6 {
        for slow in [false, true] {
            let (mut s, mut rx) = seated_npc(&dir, seed, slow);
            enter(&mut s);
            let (mut got, _) = sent_for(&mut s, &mut rx, &duel_msg(0xC, &[("selectHand", 0)]));
            if got.iter().any(|(id, p)| *id == 1502 && p[0] == 1) {
                let (more, _) = sent_for(&mut s, &mut rx, &duel_msg(0xD, &[("choice", 2)]));
                got.extend(more);
            }
            let marks: Vec<_> = got.iter().filter(|(id, _)| *id == think).map(|(_, p)| *p).collect();
            if !slow {
                assert!(marks.is_empty(), "seed {seed}: the duel bot shows no thinking: {marks:?}");
                continue;
            }
            assert!(marks.chunks(2).all(|c| c.len() == 2 && c[0] == [1, 1, 0, 0] && c[1] == [1, 0, 0, 0]),
                "seed {seed}: each slow decision shows the NPC (side 1) thinking, then stops: {marks:?}");
            shown += marks.len() / 2;
        }
    }
    assert!(shown > 0, "a slow brain showed its thinking at least once");
}
