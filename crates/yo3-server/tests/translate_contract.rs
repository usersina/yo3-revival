//! The translator: ocgcore messages (as the engine sidecar reports them) to the client's duel stream, and the
//! client's card commands back to ocgcore responses.
use std::collections::HashMap;

use serde_json::json;
use yo3_proto::{Message, Value};
use yo3_server::duel::CardCommand;
use yo3_server::translate::{CardStats, ENGINE_MESSAGES, Handling, Prompt, Translator};

/// Rows 100.. (cid 4000 + row, ATK 10 × row, DEF 1000, level 4, attribute 2, race 12) for the client, 200.. for
/// the CPU; the client goes first.
fn translator() -> (Translator, Vec<Message>) {
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let client: Vec<u16> = (100..110).collect();
    let cpu: Vec<u16> = (200..210).collect();
    Translator::new_in_order(0, [&client, &cpu], cids)
}

fn cmd(m: &Message) -> (u32, [u32; 4]) {
    let int = |k| m.get(k).and_then(Value::as_u32).unwrap();
    (int("id"), [int("param1"), int("param2"), int("param3"), int("param4")])
}

/// [`cmd`] for every command but the card info panel's hand levels and Graveyard stats (1018-1020), which
/// `the_info_panel_has_a_monsters_level_in_the_hand_and_its_stats_in_the_graveyard` covers.
fn cmds(out: &[Message]) -> Vec<(u32, [u32; 4])> {
    out.iter().map(cmd).filter(|(id, _)| !(1018..=1020).contains(id)).collect()
}

#[test]
fn both_decks_go_into_the_card_table() {
    let (_, table) = translator();
    // First every zone usable (1006 0x3FF03FF, as Konami's openings), then a table entry per deck card.
    assert_eq!(table.len(), 21);
    assert_eq!(cmd(&table[0]), (1006, [0x3FF_03FF, 0, 0, 0]));
    // param3 is the card's Konami id (4000 + row here), as in all 53,586 entries of Konami's 227 original duel logs.
    assert_eq!(cmd(&table[1]), (1000, [1, 100, 4100, 0xD << 8]));
    assert_eq!(cmd(&table[11]), (1000, [11, 200, 4200, 1 | 0xD << 8]));
}

#[test]
fn a_draw_moves_the_card_with_that_id_to_the_hand() {
    // MSG_DRAW (90) {player: team, drawn: [{code, cid}]}: team 0 is the first player (here the client).
    let (mut t, _) = translator();
    let out = cmds(&t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "code": 1, "cid": 4103 }] })]));
    // uid 4 holds row 103; it goes to hand index 0.
    // The move's param1 is the uid with the move's kind in the high half: 0, a plain move (a draw).
    assert_eq!(out, [(1000, [4, 103, 4103, 0xB << 8]), (0x1A, [4, 0xD << 1, 0xB << 1, 0])]);
    let out = t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "code": 2, "cid": 4205 }] })]);
    assert_eq!(cmd(&out[0]), (1000, [16, 205, 4205, 1 | 0xB << 8]));
}

#[test]
fn turns_and_phases_follow_the_engine() {
    // MSG_NEW_TURN (40) {player}: the client starts on turn 1, so only later turns send 6. MSG_NEW_PHASE (41):
    // ocgcore phases 1, 2, 4, 8..0x80, 0x100, 0x200 are the panel's 0-5.
    let (mut t, _) = translator();
    let out = t.events(&[
        json!({ "type": 40, "player": 0 }),
        json!({ "type": 41, "phase": 1 }),
        json!({ "type": 41, "phase": 4 }),
        json!({ "type": 40, "player": 1 }),
        json!({ "type": 41, "phase": 0x200 }),
    ]);
    let out: Vec<_> = out.iter().map(cmd).collect();
    // Konami's speech cut-ins (DuelCutin 0x505A70) ride along: the turn player's draw line (0x43 {player, 1, 0}) as the
    // Draw Phase starts, the turn's end (0x4C {player}) before the turn change.
    assert_eq!(out, [(5, [0, 0, 0, 0]), (0x43, [0, 1, 0, 0]), (5, [0, 2, 0, 0]), (0x4C, [0, 0, 0, 0]), (6, [1, 0, 0, 0]), (5, [1, 5, 0, 0])]);
}

#[test]
fn the_clients_idle_prompt_becomes_a_command_map_and_an_input_wait() {
    // MSG_SELECT_IDLECMD (11): each listed card gets its menu bit (summons 4, monster_sets 6, spell_sets 7,
    // activates 3...) at its card-table place.
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }] })]);
    let hand = |seq| json!({ "controller": 0, "location": 2, "sequence": seq });
    let idle = json!({ "type": 11, "player": 0, "summons": [hand(0)], "special_summons": [], "pos_changes": [],
        "monster_sets": [hand(0)], "spell_sets": [hand(1)], "activates": [hand(1)], "to_bp": true, "to_ep": true });
    let Prompt::Client(out) = t.prompt(&idle) else { panic!("the client chooses") };
    // Then the other flags: phase buttons 3 (BP) and 5 (EP) enabled, as the engine allows (0x501C00 reads them).
    let data = [0x00, 0x00, 0x0B, 0x00, 0, 0, 0, 0x50, 0x00, 0x01, 0x0B, 0x00, 0, 0, 0, 0x88, 0, 0, 0x0D, 0, 0, 0, 0x04, 0, 3, 1, 5, 1];
    assert_eq!(out[0].get("COMIDDATA"), Some(&Value::Bin(data.to_vec())));
    assert_eq!(out[0].get("otherFlagSize"), Some(&Value::U32(2)));
    // Command 4 {mode, player}: mode 2 or 3 turns the phase panel on (0x504890).
    assert_eq!(cmd(&out[1]), (4, [2, 0, 0, 0]));
    // Summon on hand card 0 is summons[0]; Set (bit 7) on hand card 1 is spell_sets[0].
    let summon = CardCommand { command: 4, player: 0, zone: 0xB, index: 0 };
    assert_eq!(t.answer(summon), Some(json!({ "type": 1, "action": 0, "index": 0 })));
    t.prompt(&idle);
    let set = CardCommand { command: 7, player: 0, zone: 0xB, index: 1 };
    assert_eq!(t.answer(set), Some(json!({ "type": 1, "action": 4, "index": 0 })));
    // A command the prompt doesn't list is not an answer.
    t.prompt(&idle);
    assert_eq!(t.answer(CardCommand { command: 0, player: 0, zone: 0xB, index: 0 }), None);
}

#[test]
fn a_position_change_offers_only_the_other_position() {
    // pos_changes lists a monster whose position can change, not which one it is in. The menu shows the entry that
    // fits it: bit 9 "to Defence Position" in attack, bit 8 "to Attack Position" in face-up defense, bit 5 "Flip
    // Summon" face down (live: an attack position monster offered "to Attack Position" too). Each answers action 2.
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }, { "cid": 4102 }] })]);
    for (seq, position) in [(0, 1), (1, 4), (2, 8)] {
        t.events(&[json!({ "type": 50, "cid": 4100 + seq, "from": loc(0, 2, 0, 10), "to": loc(0, 4, seq, position) })]);
    }
    let monster = |seq| json!({ "controller": 0, "location": 4, "sequence": seq });
    let idle = json!({ "type": 11, "player": 0, "summons": [], "special_summons": [],
        "pos_changes": [monster(0), monster(1), monster(2)], "monster_sets": [], "spell_sets": [], "activates": [],
        "to_bp": false, "to_ep": true });
    let Prompt::Client(out) = t.prompt(&idle) else { panic!("the client chooses") };
    // Places are big-endian player | zone << 8 | slot << 16, in list order: Flip Summon, to Attack, to Defence.
    let data = [0, 2, 0, 0, 0, 0, 0, 0x20, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0x0D, 0, 0, 0, 0x04, 0, 5, 1];
    assert_eq!(out[0].get("COMIDDATA"), Some(&Value::Bin(data.to_vec())));
    let to_defense = CardCommand { command: 9, player: 0, zone: 0, index: 0 };
    assert_eq!(t.answer(to_defense), Some(json!({ "type": 1, "action": 2, "index": 0 })));
    // After it turns (MSG_POS_CHANGE to face-up defense), the menu offers attack.
    t.events(&[json!({ "type": 53, "cid": 4100, "controller": 0, "location": 4, "sequence": 0, "prev_position": 1,
        "position": 4 })]);
    let Prompt::Client(out) = t.prompt(&idle) else { panic!("the client chooses") };
    assert_eq!(out[0].get("COMIDDATA").and_then(Value::as_bytes).map(|b| b[8..24].to_vec()), Some(vec![0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 1, 0]));
}

#[test]
fn a_direct_attack_asks_first() {
    // The original asked "Attack your opponent directly?" (dialog text 225) before a direct attack; EDOPro attacks an
    // empty field straight away (live: no question). So the attack command of an attacker that can_direct, with no
    // monster on the other side, opens the Yes/No dialog: Yes (DLGResult 1) attacks, No sends the battle commands again.
    let (mut t, _) = translator();
    let attacker = json!({ "controller": 0, "location": 4, "sequence": 0, "can_direct": true });
    let battle = json!({ "type": 10, "player": 0, "attacks": [attacker], "chains": [], "to_m2": true, "to_ep": true });
    t.prompt(&battle);
    let attack = CardCommand { command: 0, player: 0, zone: 0, index: 0 };
    let Some(Prompt::Client(out)) = t.command(attack) else { panic!("the client is asked") };
    let out: Vec<_> = out.iter().map(cmd).collect();
    assert_eq!(out, [(0x3EC, [1, 0, 0, 0]), (0x3ED, [1 << 28 | 225, 0, 0, 0]), (0x36, [2, 1, 0, 0])]);
    let Some(Prompt::Client(out)) = t.dialog_result(0) else { panic!("No: the battle commands again") };
    assert_eq!(out.last().map(cmd), Some((4, [3, 0, 0, 0])));
    t.command(attack);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 0, "action": 1, "index": 0 }))));
    // With a monster on the other side the engine itself asks when it should (string 31): no question here.
    let mut t = with_cards();
    t.prompt(&battle);
    assert_eq!(t.command(attack), Some(Prompt::Answer(json!({ "type": 0, "action": 1, "index": 0 }))));
}

#[test]
fn the_deck_menu_offers_surrender_and_it_asks_before_it_ends_the_duel() {
    // The card menu's bit 10 is "Surrender" (0x4F9320, duel_cardcmd.swf) and the menu comes from the command map's bits
    // at the pointed place, so the player's Deck (zone 0xD, index 0) gets 1 << 10 in every idle and battle map. The
    // pick sends {CommandID 10, player 0, position 0xD, index 0}; the dialog texts are the original's (DLG_Text 6 "Do
    // you surrender?", 82 "You may surrender starting from the 5th turn."). Konami's logs end every surrender with
    // 0x35 {player, 12} (no handler in the client), LifeSet {player, 0} and DuelEnd {result, 12}.
    let (mut t, _) = translator();
    let idle = json!({ "type": 11, "player": 0, "summons": [], "special_summons": [], "pos_changes": [],
        "monster_sets": [], "spell_sets": [], "activates": [], "to_bp": false, "to_ep": true });
    let Prompt::Client(out) = t.prompt(&idle) else { panic!("the client chooses") };
    let deck = 0xD << 8;
    assert!(command_bits(&out).contains(&(deck, 1 << 10)), "{:?}", command_bits(&out));
    let surrender = CardCommand { command: 10, player: 0, zone: 0xD, index: 0 };
    // Before the fifth turn: the OK dialog that says when, and the prompt again once it closes.
    let Some(Prompt::Client(out)) = t.command(surrender) else { panic!("the client is told") };
    assert_eq!(out.iter().map(cmd).collect::<Vec<_>>(), [(0x3EC, [1, 0, 0, 0]), (0x3ED, [1 << 28 | 82, 0, 0, 0]), (0x36, [0, 1, 0, 0])]);
    let Some(Prompt::Client(again)) = t.dialog_result(0) else { panic!("the commands again") };
    assert_eq!(again.last().map(cmd), Some((4, [2, 0, 0, 0])));
    assert!(!t.conceded());
    // From the fifth turn: Yes/No.
    for player in [0, 1, 0, 1, 0] {
        t.events(&[json!({ "type": 40, "player": player })]);
    }
    t.prompt(&idle);
    let Some(Prompt::Client(out)) = t.command(surrender) else { panic!("the client is asked") };
    assert_eq!(out.iter().map(cmd).collect::<Vec<_>>(), [(0x3EC, [1, 0, 0, 0]), (0x3ED, [1 << 28 | 6, 0, 0, 0]), (0x36, [2, 1, 0, 0])]);
    // No: the commands again, and nothing ended.
    assert!(matches!(t.dialog_result(0), Some(Prompt::Client(_))));
    assert!(!t.conceded() && t.result().is_none());
    // Yes: the player conceded; the end is the two commands of Konami's logs, and a win for the other side's view.
    t.command(surrender);
    assert_eq!(t.dialog_result(1), Some(Prompt::Client(vec![])));
    assert!(t.conceded());
    assert_eq!(t.surrender_end(true).iter().map(cmd).collect::<Vec<_>>(), [(0xF, [0, 0, 0, 0]), (2, [2, 12, 0, 0])]);
    assert_eq!(t.result(), Some(2));
    let (mut other, _) = translator();
    assert_eq!(other.surrender_end(false).iter().map(cmd).collect::<Vec<_>>(), [(0xF, [1, 0, 0, 0]), (2, [1, 12, 0, 0])]);
    assert_eq!(other.result(), Some(1));
}

#[test]
fn a_duel_that_turned_surrender_off_does_not_offer_it() {
    // The host's `surrender` setting (Duel Conditions): off, the Deck has no entry, and a click that names it anyway
    // is no card command.
    let (mut t, _) = translator();
    t.allow_surrender(false);
    let idle = json!({ "type": 11, "player": 0, "summons": [], "special_summons": [], "pos_changes": [],
        "monster_sets": [], "spell_sets": [], "activates": [], "to_bp": false, "to_ep": true });
    let Prompt::Client(out) = t.prompt(&idle) else { panic!("the client chooses") };
    assert!(command_bits(&out).iter().all(|&(place, _)| place != 0xD << 8));
    assert_eq!(t.command(CardCommand { command: 10, player: 0, zone: 0xD, index: 0 }), None);
    assert!(!t.conceded());
}

/// The command map's (place, bits) pairs.
fn command_bits(out: &[Message]) -> Vec<(u32, u32)> {
    let data = out[0].get("COMIDDATA").and_then(Value::as_bytes).expect("a command map");
    let n = out[0].get("comIDsize").and_then(Value::as_u32).expect("its size") as usize;
    (0..n).map(|i| {
        let word = |at: usize| u32::from_be_bytes(data[at..at + 4].try_into().unwrap());
        (word(8 * i), word(8 * i + 4))
    }).collect()
}

/// The command map's other flags {key, value}.
fn command_flags(out: &[Message]) -> Vec<(u8, u8)> {
    let data = out[0].get("COMIDDATA").and_then(Value::as_bytes).expect("a command map");
    let n = out[0].get("comIDsize").and_then(Value::as_u32).expect("its size") as usize;
    data[8 * n..].chunks(2).map(|f| (f[0], f[1])).collect()
}

#[test]
fn the_piles_can_be_looked_through() {
    // The field highlights a pile of either player (zones 0xC-0xF at index 0) whose bits have Activate Effect or
    // Confirm (0x808, 0x50A690), and the menu's bit 11 reads "Confirm". The duel prompts hold the original's pile
    // titles: 582 "Your Extra Deck", 586/587 "Your/Opponent's Graveyard", 588/589 "Your/Opponent's Removed Cards".
    // So every non-empty Graveyard and banished pile, and the player's own extra deck, carry See Details (bit 1) in the
    // idle and battle command maps: the game shows no menu for Confirm alone (0x50AC20: the bits 0x800 hide it), so a pile
    // opened on a click with nothing to say so (a player's report, 2026-12-29). Either opens a list of the pile with no picks (max 0: the list script ignores card
    // clicks and a right-click closes it), and closing it sends the prompt again without answering the engine.
    let mut t = with_cards();
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 0, 1) })]);
    t.events(&[json!({ "type": 50, "cid": 4200, "from": loc(1, 4, 1, 1), "to": loc(1, 16, 0, 1) })]);
    let idle = json!({ "type": 11, "player": 0, "summons": [], "special_summons": [], "pos_changes": [],
        "monster_sets": [], "spell_sets": [], "activates": [], "to_bp": false, "to_ep": true });
    let Prompt::Client(out) = t.prompt(&idle) else { panic!("the client chooses") };
    let bits = command_bits(&out);
    assert!(bits.contains(&(0xE << 8, 1 << 1)) && bits.contains(&(1 | 0xE << 8, 1 << 1)), "{bits:?}");
    assert!(!bits.iter().any(|(p, _)| p >> 8 & 0xFF == 0xF), "an empty pile has nothing to show: {bits:?}");
    // See Details on the opponent's Graveyard: its cards, marked the opponent's, under its title; no pick.
    let details = CardCommand { command: 1, player: 1, zone: 0xE, index: 0 };
    let Some(Prompt::Client(out)) = t.command(details) else { panic!("the list") };
    assert_eq!(
        out.iter().map(cmd).collect::<Vec<_>>(),
        [
            (0x3EF, [1, 0, 0, 0]),
            (0x3F2, [200, 0, 0, 0]),
            (0x3F3, [0x8000, 0, 0, 0]),
            (0x3EC, [1, 0, 0, 0]),
            (0x3ED, [1 << 28 | 587, 0, 0, 0]),
            (0x37, [0, 1, 1, 0]),
        ]
    );
    // Closed: the same prompt again; the engine was not answered.
    let Some(Prompt::Client(again)) = t.dialog_result(0) else { panic!("the prompt again") };
    assert_eq!(command_bits(&again), bits);
    assert_eq!(again.last().map(cmd), Some((4, [2, 0, 0, 0])));
    // In battle too, and the player's own Graveyard reads as theirs.
    let battle = json!({ "type": 10, "player": 0, "attacks": [], "chains": [], "to_m2": true, "to_ep": true });
    let Prompt::Client(out) = t.prompt(&battle) else { panic!("the client chooses") };
    assert!(command_bits(&out).contains(&(0xE << 8, 1 << 1)));
    let Some(Prompt::Client(out)) = t.command(CardCommand { command: 11, player: 0, zone: 0xE, index: 0 }) else { panic!("the list") };
    assert!(out.iter().map(cmd).any(|c| c == (0x3ED, [1 << 28 | 586, 0, 0, 0])), "{out:?}");
    assert!(matches!(t.dialog_result(0), Some(Prompt::Client(_))));
}

/// The client's three cards sent to its Graveyard in order (4100 first), and the moves' commands.
fn three_in_the_graveyard() -> (Translator, Vec<(u32, [u32; 4])>) {
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }, { "cid": 4102 }, { "cid": 4103 }] })]);
    let mut moves = vec![];
    for (i, cid) in [4100, 4101, 4102].into_iter().enumerate() {
        let out = t.events(&[json!({ "type": 50, "cid": cid, "from": loc(0, 2, 0, 10), "to": loc(0, 16, i as u32, 1) })]);
        moves.extend(cmds(&out).into_iter().filter(|c| c.0 == 0x1A));
    }
    (t, moves)
}

#[test]
fn a_graveyard_lists_newest_first() {
    // The player asked (2026-12-05): a Graveyard reads left to right from its newest card (the pile's top) to its oldest,
    // in its Confirm view and in a card choice (Premature Burial's), where the engine lists it oldest first.
    let (mut t, _) = three_in_the_graveyard();
    let idle = json!({ "type": 11, "player": 0, "summons": [], "special_summons": [], "pos_changes": [],
        "monster_sets": [], "spell_sets": [], "activates": [], "to_bp": false, "to_ep": true });
    assert!(matches!(t.prompt(&idle), Prompt::Client(_)));
    let Some(Prompt::Client(out)) = t.command(CardCommand { command: 11, player: 0, zone: 0xE, index: 0 }) else { panic!("the list") };
    assert_eq!(cmds(&out).iter().find(|c| c.0 == 0x3F2).map(|c| c.1), Some([102, 101, 100, 0]), "{:?}", cmds(&out));
    assert!(matches!(t.dialog_result(0), Some(Prompt::Client(_))));
    let engine = [card_at(0, 16, 0, 4100), card_at(0, 16, 1, 4101), card_at(0, 16, 2, 4102), card_at(0, 2, 0, 4103)];
    let select = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1, "selects": engine });
    // The hand and the Graveyard are clicked since 2026-12-12; the list, where clicks can't pick, keeps its order.
    t.prompt(&select);
    let out = client_commands(t.list_instead().expect("the list"));
    let rows: Vec<u32> = out.iter().filter(|(id, _)| *id == 0x3F2).flat_map(|(_, p)| *p).take(engine.len()).collect();
    assert_eq!(rows, [103, 102, 101, 100], "the hand, then the Graveyard from its top: {out:?}");
    t.pick(1);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 5, "indicies": [2] }))), "the newest is the engine's third");
}

#[test]
fn a_banished_pile_lists_newest_first_too() {
    // The player asked for banished piles too (2026-12-05): newest first in the Confirm view, and in a card choice after
    // the Graveyards. Banished face up here (location 32, position 1).
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }, { "cid": 4102 }, { "cid": 4103 }] })]);
    for (i, cid) in [4100, 4101].into_iter().enumerate() {
        t.events(&[json!({ "type": 50, "cid": cid, "from": loc(0, 2, 0, 10), "to": loc(0, 32, i as u32, 1) })]);
    }
    t.events(&[json!({ "type": 50, "cid": 4102, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 0, 1) })]);
    let idle = json!({ "type": 11, "player": 0, "summons": [], "special_summons": [], "pos_changes": [],
        "monster_sets": [], "spell_sets": [], "activates": [], "to_bp": false, "to_ep": true });
    assert!(matches!(t.prompt(&idle), Prompt::Client(_)));
    let Some(Prompt::Client(out)) = t.command(CardCommand { command: 11, player: 0, zone: 0xF, index: 0 }) else { panic!("the list") };
    assert_eq!(cmds(&out).iter().find(|c| c.0 == 0x3F2).map(|c| c.1), Some([101, 100, 0, 0]), "{:?}", cmds(&out));
    assert!(matches!(t.dialog_result(0), Some(Prompt::Client(_))));
    let engine = [card_at(0, 32, 0, 4100), card_at(0, 32, 1, 4101), card_at(0, 16, 0, 4102)];
    let select = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1, "selects": engine });
    let out = client_commands(t.prompt(&select));
    let rows: Vec<u32> = out.iter().filter(|(id, _)| *id == 0x3F2).flat_map(|(_, p)| *p).take(engine.len()).collect();
    assert_eq!(rows, [102, 101, 100], "the Graveyard, then the banished pile from its top: {out:?}");
    t.pick(1);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 5, "indicies": [1] }))), "the newest banished is the engine's second");
}

#[test]
fn a_lock_on_on_a_graveyard_card_under_the_top_puts_it_on_the_pile_first() {
    // A lock-on finds a card by its object (0x4FF000 case 0x19, 0x500470) and in a Graveyard only the top card has one, so
    // Premature Burial's and Pot of Avarice's fingers pointed at the pile's top whatever they took (live, 2026-12-05).
    // Konami's logs: GraveTop 0x18 {player, 0xE, uid} (the card's own face-up object on the pile, case 0x18) right before
    // the lock-on on a Graveyard card (14 of their 23); the top card needs none.
    let (mut t, moves) = three_in_the_graveyard();
    let uid_of_oldest = moves[0].1[0];
    let at = |c, l, s| json!({ "controller": c, "location": l, "sequence": s, "position": 1 });
    t.events(&[json!({ "type": 50, "cid": 4103, "reason": 0x10, "from": loc(0, 2, 0, 10), "to": at(0, 8, 0) })]);
    let out = cmds(&t.events(&[
        json!({ "type": 70, "controller": 0, "location": 8, "sequence": 0, "position": 1, "cid": 4103, "chain_size": 1, "description": 0 }),
        json!({ "type": 83, "cards": [at(0, 16, 0)] }),
    ]));
    let lock = out.iter().position(|c| *c == (0x19, [0, 0xE, 0, 0])).expect("the lock-on on the oldest");
    assert_eq!(out[lock - 1], (0x18, [0, 0xE, uid_of_oldest, 0]), "{out:?}");
    // The pile as it lies again right after (it stayed on top until the pile next changed: the player's report, 2026-12-28).
    assert_eq!(out[lock + 1], (0x18, [0, 0xE, moves[2].1[0], 0]), "{out:?}");
}

#[test]
fn lock_ons_that_name_no_single_buried_card_leave_the_graveyard_as_it_lies() {
    // The top card has its object, and several targets in one pile (Pot of Avarice) would each jump to its top in turn.
    let at = |c, l, s| json!({ "controller": c, "location": l, "sequence": s, "position": 1 });
    for targets in [vec![2], vec![0, 1], vec![0, 1, 2]] {
        let (mut t, _) = three_in_the_graveyard();
        let cards: Vec<_> = targets.iter().map(|&i| at(0, 16, i)).collect();
        let out = cmds(&t.events(&[json!({ "type": 83, "cards": cards })]));
        assert_eq!(out.iter().filter(|c| c.0 == 0x19).count(), targets.len(), "{out:?}");
        assert!(!out.iter().any(|c| c.0 == 0x18), "{out:?}");
    }
}

#[test]
fn a_card_sent_to_the_graveyard_lies_face_up() {
    // The Graveyard pile shows its top card's face (GraveTop 0x18 draws it at 0x401C: zone 0xE, face up bit 14;
    // 0x4FF000). Moved there face down, it showed a card back on both clients (live). So does a face-up banished card.
    let mut t = with_cards();
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 0, 1) })]);
    let out: Vec<_> = t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 4, 0, 1), "to": loc(0, 16, 0, 1) })])
        .iter().map(cmd).collect();
    let moved = out.iter().position(|(id, _)| *id == 0x1A).expect("the move");
    assert_eq!(out[moved].1[2], 0xE << 1 | 1 << 14, "{out:?}");
    let out: Vec<_> = t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 32, 0, 5) })])
        .iter().map(cmd).collect();
    assert_eq!(out.last().map(|(id, p)| (*id, p[2])), Some((0x1A, 0xF << 1 | 1 << 14)), "{out:?}");
}

#[test]
fn the_piles_can_be_looked_through_while_a_question_is_up() {
    // "Activate the effect of X?" (and a chain chance) is a dialog only, and the field takes clicks only in a command wait:
    // the Graveyard could be hovered, not opened, with the question up (#16, from #15: a player deciding on a Trap wants
    // to see the Graveyard). So the question's commands are led by the piles' See Details map and the input wait, as an idle
    // prompt's are; a pile's click opens its view over the question, and closing it brings the question back.
    // Live 2026-11-19 (headless client, Junk Synchron's question with Fortress Warrior in the Graveyard): "Your
    // Graveyard" opened, a right-click closed it, the question was there again, and Yes carried on.
    let mut t = with_cards();
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 0, 1) })]);
    let question = json!({ "type": 16, "player": 0, "forced": false, "hint_timing": 0, "hint_timing_other": 0, "spe_count": 1,
        "selects": [{ "cid": 4100, "code": 4100, "controller": 0, "location": 16, "sequence": 0, "description": 0 }] });
    let Prompt::Client(out) = t.prompt(&question) else { panic!("the client chooses") };
    let bits = command_bits(&out);
    assert_eq!(bits, [(0xE << 8, 1 << 1)], "{bits:?}");
    let cmds = client_commands(Prompt::Client(out));
    assert!(cmds.contains(&(4, [2, 0, 0, 0])), "the input wait (4, main) is sent: {cmds:?}");
    assert_eq!(cmds.last().map(|c| c.0), Some(0x36), "the dialog comes last: {cmds:?}");
    // The Graveyard's click opens its list; closing it asks the question again.
    let Some(Prompt::Client(list)) = t.command(CardCommand { command: 11, player: 0, zone: 0xE, index: 0 }) else { panic!("the list") };
    assert!(list.iter().map(cmd).any(|c| c == (0x3ED, [1 << 28 | 586, 0, 0, 0])), "{list:?}");
    let Some(Prompt::Client(again)) = t.dialog_result(0) else { panic!("the question again") };
    assert_eq!(again.last().map(cmd).map(|c| c.0), Some(0x36));
    assert_eq!(command_bits(&again), bits);
}

#[test]
fn the_graveyards_top_card_shows_on_its_pile() {
    // A pile whose count changes (0x4FE4D0) draws its top card's face when that card's table entry has the flag that
    // command 1000's uid top byte sets (0x521DF0 keeps `top byte != 0`; 0x523DA0 reads it), else a card back; the
    // pointer over it previews that card the same way (0x50B9C0). Without the flag both Graveyards showed backs (live).
    // So Graveyard and banished cards go into the table flagged, and when a card leaves from under the top, the cards
    // behind it are renumbered before the move, so the count change finds the right top.
    let mut t = with_cards();
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 0, 1) })]);
    let out: Vec<_> = t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 4, 0, 1), "to": loc(0, 16, 0, 1) })])
        .iter().map(cmd).collect();
    let moved = out.iter().position(|(id, _)| *id == 0x1A).expect("the move");
    let uid = out[moved].1[0] & 0xFFFF;
    assert!(out[..moved].contains(&(1000, [uid | 1 << 24, 100, 4100, 0xE << 8])), "{out:?}");
    // A second card on top, then the first leaves from under it: the top is renumbered to index 0 before the move.
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 1, 1) })]);
    let out: Vec<_> = t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 16, 0, 1), "to": loc(0, 2, 0, 1) })])
        .iter().map(cmd).collect();
    let moved = out.iter().position(|(id, _)| *id == 0x1A).expect("the move");
    assert!(out[..moved].iter().any(|(id, p)| *id == 1000 && p[1] == 101 && p[0] >> 24 == 1 && p[3] == 0xE << 8), "{out:?}");
    assert!(!out[moved..].iter().any(|(id, _)| *id == 1000), "{out:?}");
    // The hand isn't flagged.
    assert!(out.iter().any(|(id, p)| *id == 1000 && p[1] == 100 && p[0] >> 24 == 0), "{out:?}");
}

#[test]
fn the_info_panel_has_a_monsters_level_in_the_hand_and_its_stats_in_the_graveyard() {
    // The card info panel (0x453740) reads a hand monster's level from a uid map that 1018 {uid, level} fills, and a
    // Graveyard monster's attribute, Type and level from a Konami id map that 1019 {id, id, attribute, Type} and 1020
    // {id, level} fill; a missing entry is -1: no stars in the hand, and in the Graveyard no icons or stars and the
    // prompt text before the Types ("Send ... from your Deck.") as its Type (live; Stardust Dragon, Fortress Warrior).
    // Konami's logs send them right before the card's move, and clear the hand's (0xFFFF) right before it leaves.
    let (mut t, _) = translator();
    let draw: Vec<_> = t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }] })]).iter().map(cmd).collect();
    let moved = draw.iter().position(|(id, _)| *id == 0x1A).expect("the draw's move");
    let uid = draw[moved].1[0] & 0xFFFF;
    assert!(draw[..moved].contains(&(1018, [uid, 4, 0, 0])), "the hand level before the move: {draw:?}");
    // The CPU's hand gets none: against a player its cards are hidden.
    let theirs: Vec<_> = t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }] })]).iter().map(cmd).collect();
    assert!(!theirs.iter().any(|(id, _)| *id == 1018), "{theirs:?}");
    // Summoned: the hand's entry goes before the move.
    let summon: Vec<_> = t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 0, 1) })])
        .iter().map(cmd).collect();
    let moved = summon.iter().position(|(id, _)| *id == 0x1A).expect("the summon's move");
    assert!(summon[..moved].contains(&(1018, [uid, 0xFFFF, 0, 0])), "the hand level cleared: {summon:?}");
    // Destroyed: its stats for the Graveyard, keyed by Konami id, before its table entry there.
    let grave: Vec<_> = t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 4, 0, 1), "to": loc(0, 16, 0, 1) })])
        .iter().map(cmd).collect();
    let entry = grave.iter().position(|(id, p)| *id == 1000 && p[3] == 0xE << 8).expect("the Graveyard's table entry");
    let staged = grave.iter().position(|c| *c == (1019, [4100, 4100, 2, 12])).expect("1019 {id, id, attribute, Type}");
    assert_eq!(grave.get(staged + 1), Some(&(1020, [4100, 4, 0, 0])), "1020 {{id, level}} right after: {grave:?}");
    assert!(staged < entry, "{grave:?}");
}

#[test]
fn tokens_show_as_the_clients_own_token_cards() {
    // EDOPro's tokens have passcodes with no Konami id; the sidecar names them (cards.cdb), and the client has its own
    // token cards (CARD_Prop ids 3900-3999, e.g. four "Sheep Token"). A token comes from nowhere (MSG_MOVE from
    // location 0): it gets a card table entry, its field record and a move onto its own slot, which makes the card
    // object (0x1A, 0x5003A0). Live, Scapegoat's tokens never showed. It leaves to nowhere (or a pile): CardVanish.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let mut cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    cids.insert(300, CardStats { cid: 3902, atk: 0, def: 0, level: 1, attribute: 5, race: 11 });
    cids.insert(301, CardStats { cid: 3903, atk: 0, def: 0, level: 1, attribute: 5, race: 11 });
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    t.tokens(HashMap::from([("Sheep Token".to_string(), vec![300, 301])]));
    let nowhere = json!({ "controller": 0, "location": 0, "sequence": 0, "position": 0 });
    let token = |seq| json!({ "type": 50, "code": 73915052, "cid": 0, "name": "Sheep Token", "from": nowhere.clone(),
        "to": loc(0, 4, seq, 4) });
    let out: Vec<_> = t.events(&[token(2)]).iter().map(cmd).collect();
    let (id, entry) = out[0];
    assert_eq!((id, entry[1], entry[3]), (1000, 300, 2 << 8), "{out:?}");
    let uid = entry[0];
    assert!(uid > 20, "a uid of its own: {out:?}");
    assert!(out.iter().any(|(id, _)| *id == 0x3EB), "its record: {out:?}");
    let place = 2 << 1 | 1 << 14 | 1 << 15;
    // A token is Special Summoned: move kind 3.
    assert_eq!(out.last(), Some(&(0x1A, [uid | 3 << 16, place, place, 0])), "{out:?}");
    // The next one takes the next Sheep Token card; the opponent sees it too (face up).
    let out: Vec<_> = t.events(&[token(3)]).iter().map(cmd).collect();
    assert_eq!(out[0].1[1], 301, "{out:?}");
    // A list shows it as its token card (it has no Konami id to find it by), not as a hidden card.
    let target = json!({ "type": 15, "player": 0, "can_cancel": true, "min": 1, "max": 1,
        "selects": [{ "code": 73915052, "cid": 0, "controller": 0, "location": 4, "sequence": 2, "position": 4 }] });
    let out = listed(&mut t, &target);
    assert!(out.contains(&(0x3F2, [300, 0, 0, 0])) && out.last().is_some_and(|c| c.1[1] == 1), "{out:?}");
    t.dialog_result(0);
    // Destroyed: it goes to nowhere, or the core sends it to the Graveyard first; either way it vanishes.
    let gone = json!({ "type": 50, "code": 73915052, "cid": 0, "name": "Sheep Token", "from": loc(0, 4, 2, 4),
        "to": { "controller": 0, "location": 0, "sequence": 0, "position": 0 } });
    assert_eq!(t.events(&[gone]).iter().map(cmd).collect::<Vec<_>>(), [(0x1F, [0, 2, 0, 0])]);
    let to_grave = json!({ "type": 50, "code": 73915052, "cid": 0, "name": "Sheep Token", "from": loc(0, 4, 3, 4),
        "to": loc(0, 16, 0, 1) });
    assert_eq!(t.events(&[to_grave]).iter().map(cmd).collect::<Vec<_>>(), [(0x1F, [0, 3, 0, 0])]);
}

#[test]
fn a_command_on_a_field_card_comes_with_its_slot() {
    // The client looks a field card's commands up at (zone 0, index slot), or (zone 5, index slot) for a Spell/Trap
    // (0x50A690), but the card command it sends names the card by its own place: {CommandID, player, position: the
    // slot's zone (monsters 0-4, Spell/Trap 5-9), index 0}. Live: an attack from the second monster slot came as
    // position 1, index 0; the server didn't match it and the duel stalled.
    let (mut t, _) = translator();
    let monster = |seq| json!({ "controller": 0, "location": 4, "sequence": seq });
    let battle = json!({ "type": 10, "player": 0, "attacks": [monster(1)], "chains": [], "to_m2": true, "to_ep": true });
    let Prompt::Client(out) = t.prompt(&battle) else { panic!("the client chooses") };
    // The attack's slot, then the Deck's Surrender (zone 0xD, bit 10: 0x400).
    assert_eq!(out[0].get("COMIDDATA"), Some(&Value::Bin(vec![0x00, 0x01, 0x00, 0x00, 0, 0, 0, 0x01, 0, 0, 0x0D, 0, 0, 0, 0x04, 0, 4, 1, 5, 1])));
    let attack = CardCommand { command: 0, player: 0, zone: 1, index: 0 };
    assert_eq!(t.answer(attack), Some(json!({ "type": 0, "action": 1, "index": 0 })));
    // A set Spell/Trap in the third slot (zone 7), activated.
    let spell = json!({ "controller": 0, "location": 8, "sequence": 2 });
    let idle = json!({ "type": 11, "player": 0, "summons": [], "special_summons": [], "pos_changes": [],
        "monster_sets": [], "spell_sets": [], "activates": [spell], "to_bp": false, "to_ep": true });
    t.prompt(&idle);
    let activate = CardCommand { command: 3, player: 0, zone: 7, index: 0 };
    assert_eq!(t.answer(activate), Some(json!({ "type": 1, "action": 5, "index": 0 })));
}

#[test]
fn the_cpu_ends_its_turn_and_never_chains() {
    let (mut t, _) = translator();
    let idle = json!({ "type": 11, "player": 1, "summons": [], "to_bp": false, "to_ep": true });
    assert_eq!(t.prompt(&idle), Prompt::Answer(json!({ "type": 1, "action": 7, "index": null })));
    let chain = json!({ "type": 16, "player": 1, "forced": false, "selects": [] });
    assert_eq!(t.prompt(&chain), Prompt::Answer(json!({ "type": 8, "index": null })));
}

#[test]
fn a_summon_moves_the_card_from_the_hand_to_its_zone() {
    // MSG_MOVE (50) {card, cid, from, to: {controller, location, sequence, position}}. Hand 2 → monster zone 4
    // (sequence = slot), face-up attack (position 1). Move places: player | zone << 1 | index << 6, face up bit
    // 14, defense bit 15 (0x5000E0); field slots are zones 0-10 with index 0. The card left behind in the hand
    // moves up and gets its table entry again.
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }] })]);
    // REASON_SUMMON (0x10): a Normal Summon, move kind 2 (Konami's logs).
    let out = t.events(&[json!({ "type": 50, "cid": 4100, "reason": 0x10,
        "from": { "controller": 0, "location": 2, "sequence": 0, "position": 10 },
        "to": { "controller": 0, "location": 4, "sequence": 2, "position": 1 } })]);
    let out = cmds(&out);
    // The monster's record (shown id, race, attribute, level, ATK/DEF, base ATK/DEF) comes before the move.
    // Before it, the card leaving the hand for the field (0x48 {player, id, face up, to a Spell/Trap zone}).
    assert_eq!(
        out,
        [
            (0x48, [0, 4100, 1, 0]),
            (1000, [1, 100, 4100, 2 << 8]),
            (0x3E9, [0, 4100, 12, 2]),
            (0x3EA, [0, 4, 1000, 1000]),
            (0x3EB, [2 << 8, 1000, 1000, 4100]),
            (0x1A, [1 | 2 << 16, 0xB << 1, 2 << 1 | 1 << 14, 0]),
            (1000, [2, 101, 4101, 0xB << 8])
        ]
    );
    // A Set to the Spell/Trap zone 1 (zone 6): face down, but upright. ocgcore gives a set Spell/Trap a face-down
    // defense position, and with the defense bit the client drew it sideways like a set monster (live).
    let out = t.events(&[json!({ "type": 50, "cid": 4101,
        "from": { "controller": 0, "location": 2, "sequence": 0, "position": 10 },
        "to": { "controller": 0, "location": 8, "sequence": 1, "position": 8 } })]);
    // A Set: announced (its own card: with its id), move kind 5, then the Set effect (0x1E {player, zone, monster}).
    let out = cmds(&out);
    assert_eq!(out[0], (0x48, [0, 4101, 0, 1]));
    assert_eq!(out[2], (0x1A, [2 | 5 << 16, 0xB << 1, 6 << 1, 0]));
    assert_eq!(out.last(), Some(&(0x1E, [0, 6, 0, 0])));
}

#[test]
fn place_and_position_prompts_are_answered_for_the_player() {
    // MSG_SELECT_PLACE (18), where a summoned, Set or activated card goes: Konami's server chose it, centre out (all 129
    // placements in its logs: zones 2, 3, 1, 4, 0, Spell/Traps the same), so the client's game never asks (field_mask
    // bits set = unavailable: monster zones 0-4, Spell/Trap 8-12). MSG_SELECT_POSITION (19) without an attack position
    // (the position dialog's first button is always attack): the only allowed one, here face-up defense, with no question.
    let (mut t, _) = translator();
    let place = json!({ "type": 18, "player": 0, "count": 1, "field_mask": 0xFFFF_E0FFu32 });
    let spell = json!({ "type": 10, "places": [{ "player": 0, "location": 8, "sequence": 2 }] });
    assert_eq!(t.prompt(&place), Prompt::Answer(spell));
    // Zone 2 taken: 3, then 1.
    let place = json!({ "type": 18, "player": 0, "count": 1, "field_mask": 0xFFFF_FFE4u32 });
    let monster = json!({ "type": 10, "places": [{ "player": 0, "location": 4, "sequence": 3 }] });
    assert_eq!(t.prompt(&place), Prompt::Answer(monster));
    let place = json!({ "type": 18, "player": 0, "count": 1, "field_mask": 0xFFFF_FFECu32 });
    let monster = json!({ "type": 10, "places": [{ "player": 0, "location": 4, "sequence": 1 }] });
    assert_eq!(t.prompt(&place), Prompt::Answer(monster));
    let position = json!({ "type": 19, "player": 0, "code": 1, "positions": 4 });
    assert_eq!(t.prompt(&position), Prompt::Answer(json!({ "type": 11, "position": 4 })));
    // The CPU takes face-up attack when allowed.
    let position = json!({ "type": 19, "player": 1, "code": 1, "positions": 5 });
    assert_eq!(t.prompt(&position), Prompt::Answer(json!({ "type": 11, "position": 1 })));
}

#[test]
fn the_phase_buttons_end_the_main_phase() {
    // A phase button sends duelRequestName 3 {phase: the button, 0 DP .. 5 EP} (0x521180). In Main Phase, BP
    // answers TO_BP (6) and EP TO_EP (7), if the prompt allows them.
    let (mut t, _) = translator();
    let idle = json!({ "type": 11, "player": 0, "summons": [], "special_summons": [], "pos_changes": [],
        "monster_sets": [], "spell_sets": [], "activates": [], "to_bp": false, "to_ep": true });
    t.prompt(&idle);
    assert_eq!(t.phase(3), None, "no Battle Phase on this prompt");
    assert_eq!(t.phase(5), Some(json!({ "type": 1, "action": 7, "index": null })));
}

#[test]
fn the_battle_prompt_offers_the_attackers_and_m2_or_ep() {
    // MSG_SELECT_BATTLECMD (10): attackers get bit 0 (Attack), chainable cards bit 3; buttons M2 (4) and EP (5) as
    // allowed; command 4 waits with mode 3. A monster in slot s is at place (zone 0, index s) in the command map
    // (DuelFieldManager 0x50A690 queries it so).
    let (mut t, _) = translator();
    let attacker = json!({ "controller": 0, "location": 4, "sequence": 1, "can_direct": true });
    let battle = json!({ "type": 10, "player": 0, "chains": [], "attacks": [attacker], "to_m2": true, "to_ep": true });
    let Prompt::Client(out) = t.prompt(&battle) else { panic!("the client chooses") };
    let data = [0x00, 0x01, 0x00, 0x00, 0, 0, 0, 0x01, 0, 0, 0x0D, 0, 0, 0, 0x04, 0, 4, 1, 5, 1];
    assert_eq!(out[0].get("COMIDDATA"), Some(&Value::Bin(data.to_vec())));
    assert_eq!(cmd(&out[1]), (4, [3, 0, 0, 0]));
    // Attack: SELECT_BATTLE (action 1) with the attacker's index.
    let attack = CardCommand { command: 0, player: 0, zone: 0, index: 1 };
    assert_eq!(t.answer(attack), Some(json!({ "type": 0, "action": 1, "index": 0 })));
    t.prompt(&battle);
    assert_eq!(t.phase(4), Some(json!({ "type": 0, "action": 2, "index": null })));
    t.prompt(&battle);
    assert_eq!(t.phase(5), Some(json!({ "type": 0, "action": 3, "index": null })));
}

#[test]
fn the_other_clients_get_the_swords_of_the_battle_prompt() {
    // 0x5FB {zones, held}, a bit per monster zone (the other side's from 16), for the connection DLL's swords
    // (attack-swords.h): the Battle Phase's prompts alone, empty when nothing can attack, so the ones before it go. A
    // computer's are held a moment, as its answer follows at once.
    let (t, _) = translator();
    let attacker = |side: u32, zone: u32| json!({ "controller": side, "location": 4, "sequence": zone, "can_direct": true });
    let battle = |player: u32, attacks: serde_json::Value| json!({ "type": 10, "player": player, "chains": [], "attacks": attacks, "to_m2": true, "to_ep": true });
    let zones = |m| t.attackers(&m, false).as_ref().map(cmd);
    assert_eq!(zones(battle(0, json!([attacker(0, 1), attacker(0, 4)]))), Some((0x5FB, [0b10010, 0, 0, 0])));
    assert_eq!(zones(battle(1, json!([attacker(1, 0), attacker(1, 4)]))), Some((0x5FB, [0b10001 << 16, 0, 0, 0])), "the opponents'");
    assert_eq!(t.attackers(&battle(1, json!([attacker(1, 2)])), true).as_ref().map(cmd), Some((0x5FB, [1 << 18, 1, 0, 0])));
    assert_eq!(t.attackers(&battle(1, json!([])), true).as_ref().map(cmd), Some((0x5FB, [0; 4])), "nothing to hold");
    assert_eq!(zones(battle(0, json!([]))), Some((0x5FB, [0; 4])));
    assert_eq!(zones(json!({ "type": 11, "player": 0, "summons": [], "special_summons": [], "pos_changes": [], "monster_sets": [],
        "spell_sets": [], "activates": [], "to_bp": true, "to_ep": true, "shuffle": false })), None, "a Main Phase");
}

#[test]
fn damage_and_lp_changes_reach_the_lp_display() {
    // Command 0x10 {player, change} adds a signed change to the LP shown (DuelCockpit 0x502EB0, clamped to
    // 0..99999); 0xF sets it. MSG_DAMAGE (91) and MSG_PAY_LPCOST (100) lower it, MSG_RECOVER (92) raises it,
    // MSG_LPUPDATE (94) sets it. Team 1 is the CPU here.
    let (mut t, _) = translator();
    let out = t.events(&[
        json!({ "type": 91, "player": 1, "amount": 2300 }),
        json!({ "type": 92, "player": 0, "amount": 500 }),
        json!({ "type": 100, "player": 0, "amount": 1000 }),
        json!({ "type": 94, "player": 1, "lp": 5700 }),
    ]);
    let out: Vec<_> = out.iter().map(cmd).collect();
    assert_eq!(
        out,
        [
            // Each change as Konami's server sent it (DuelCockpit 0x502EB0): shown (param3 kind << 8 | 1: the number
            // and the kind's sound), the damage line (0x4D, DuelCutin), then applied (kind << 8). Kinds: 0 effect
            // damage, 1 battle, 2 a cost, 4 a gain.
            (0x10, [1, (-2300i32) as u32, 1, 0]),
            (0x4D, [1, (-2300i32) as u32, 0, 0]),
            (0x10, [1, (-2300i32) as u32, 0, 0]),
            (0x10, [0, 500, 4 << 8 | 1, 0]),
            (0x4D, [0, 500, 4, 0]),
            (0x10, [0, 500, 4 << 8, 0]),
            (0x10, [0, (-1000i32) as u32, 2 << 8 | 1, 0]),
            (0x4D, [0, (-1000i32) as u32, 2, 0]),
            (0x10, [0, (-1000i32) as u32, 2 << 8, 0]),
            (0xF, [1, 5700, 0, 0])
        ]
    );
}

#[test]
fn an_lp_change_beyond_99999_reaches_the_client_as_99999() {
    // The client counts its LP display through every change it is shown (DuelCockpit 0x502EB0), about 7,500 LP a
    // second, and the duel waits for it: Mystik Wok on an infinite ATK (+9,999,999) froze a live duel for about 20
    // minutes, Soul Energy Max at 8000 LP (-800,000) for nearly 2. Its LP stays within 0..99999 anyway, so a finite
    // change is shown as at most 99,999 either way, and an ∞ one as 100,000. The change applied is what the LP moves:
    // counting 99,999 down from 8000 still held the duel's end for about 35 s (live, 2026-12-06), 8000 is counted.
    let (mut t, _) = translator();
    t.opening(8000);
    let out: Vec<_> = t.events(&[
        json!({ "type": 92, "player": 0, "amount": 9_999_999 }),
        json!({ "type": 91, "player": 1, "amount": 800_000 }),
    ]).iter().map(cmd).collect();
    assert_eq!(
        out,
        [
            // An ∞ amount shows as 100,000 (the connection DLL's "∞" in the pop-up); the counter counts up 7500 beside
            // it (the pop-up stays while the counter moves), then is set to 100,000, the DLL's "∞".
            (0x10, [0, 100_000, 4 << 8 | 1, 0]),
            (0x4D, [0, 100_000, 4, 0]),
            (0x10, [0, 7500, 4 << 8, 0]),
            (0xF, [0, 100_000, 0, 0]),
            // A finite change beyond five digits: the big number marker's real size first, for the DLL's "-800k".
            (0x5F7, [1, 1, 800_000, 0]),
            (0x10, [1, (-99_999i32) as u32, 1, 0]),
            (0x4D, [1, (-99_999i32) as u32, 0, 0]),
            (0x10, [1, (-8000i32) as u32, 0, 0]),
        ]
    );
}

#[test]
fn a_finite_lp_beyond_five_digits_is_told_to_the_dll_by_the_big_number_marker() {
    // The LP counter's five digits stop at 99,999 (DuelCockpit 0x502EB0): a finite LP above it is shown by the connection
    // DLL as "150k" (tools/mod/duel-numbers.h) from the big number marker 0x5F7 {side, 0, LP} sent after the commands that
    // set it, 0 once it is back within five digits; a change beyond them is told before its pop-up {side, 1, size}.
    let (mut t, _) = translator();
    let opening: Vec<_> = t.opening(150_000).iter().map(cmd).collect();
    assert_eq!(opening, [(1, [0; 4]), (0xF, [0, 99_999, 0, 0]), (0xF, [1, 99_999, 0, 0]), (0x5F7, [0, 0, 150_000, 0]), (0x5F7, [1, 0, 150_000, 0])]);
    let out: Vec<_> = t.events(&[
        json!({ "type": 91, "player": 0, "amount": 100_000 }),
        json!({ "type": 91, "player": 1, "amount": 1000 }),
        json!({ "type": 94, "player": 1, "lp": 8000 }),
    ]).iter().map(cmd).collect();
    assert_eq!(
        out,
        [
            (0x5F7, [0, 1, 100_000, 0]),
            (0x10, [0, (-99_999i32) as u32, 1, 0]),
            (0x4D, [0, (-99_999i32) as u32, 0, 0]),
            (0x10, [0, (-49_999i32) as u32, 0, 0]),
            (0x5F7, [0, 0, 0, 0]),
            (0x10, [1, (-1000i32) as u32, 1, 0]),
            (0x4D, [1, (-1000i32) as u32, 0, 0]),
            (0x10, [1, 0, 0, 0]),
            (0x5F7, [1, 0, 149_000, 0]),
            (0xF, [1, 8000, 0, 0]),
            (0x5F7, [1, 0, 0, 0]),
        ]
    );
}

#[test]
fn infinite_damage_to_a_finite_lp_counts_only_what_the_lp_loses() {
    // Obelisk's Soul Energy Max (∞ ATK) or the anime Geh attacking at 8000 LP: the pop-up shows "-∞" (−100,000, the
    // connection DLL's), the counter counts the 8000 the LP loses. Counting 99,999 held the duel's end for about 35 s
    // (live, 2026-12-06).
    let (mut t, _) = translator();
    t.opening(8000);
    let out: Vec<_> = t.events(&[json!({ "type": 91, "player": 1, "amount": 19_999_998 })]).iter().map(cmd).collect();
    assert_eq!(
        out,
        [
            (0x10, [1, (-100_000i32) as u32, 1, 0]),
            (0x4D, [1, (-100_000i32) as u32, 0, 0]),
            (0x10, [1, (-8000i32) as u32, 0, 0]),
        ]
    );
}

#[test]
fn lp_beyond_99999_stays_infinite_until_it_falls_below() {
    // ∞ LP (the engine's one ∞ value, 19,999,998: guards.lua) shows "∞" (set LP 100,000). The engine leaves it alone for
    // a finite amount; an amount that is itself ∞ and leaves ∞ (Solemn Judgment's half of ∞) shows nothing, as a hit by
    // a monster with 0 ATK. One that takes it below (Ra's "pay all but 1") or brings ∞ back (De-Fusion on that Ra) is
    // an ∞ amount, shown as ∓100,000 (the DLL's "-∞" or "∞" pop-up): the counter counts 7500 beside it, down to the new
    // LP from just above it, or up and then to ∞. A finite LP above 99,999 shows 99,999: its
    // changes show their number, and the counter moves by what it shows.
    let (mut t, opening) = { let (mut t, _) = translator(); let o = t.opening(8000); (t, o) };
    assert_eq!(opening.iter().map(cmd).collect::<Vec<_>>(), [(1, [0; 4]), (0xF, [0, 8000, 0, 0]), (0xF, [1, 8000, 0, 0])]);
    let out: Vec<_> = t.events(&[
        json!({ "type": 94, "player": 0, "lp": 19_999_998 }),
        json!({ "type": 100, "player": 0, "amount": 9_999_999 }),
        json!({ "type": 94, "player": 0, "lp": 19_999_998 }),
        json!({ "type": 100, "player": 0, "amount": 19_999_997 }),
        json!({ "type": 92, "player": 0, "amount": 19_999_998 }),
        json!({ "type": 94, "player": 0, "lp": 100_500 }),
        json!({ "type": 91, "player": 0, "amount": 300 }),
        json!({ "type": 91, "player": 0, "amount": 5000 }),
        json!({ "type": 91, "player": 0, "amount": 1000 }),
    ]).iter().map(cmd).collect();
    assert_eq!(
        out,
        [
            (0xF, [0, 100_000, 0, 0]),
            (0xF, [0, 100_000, 0, 0]),
            (0x10, [0, (-100_000i32) as u32, 2 << 8 | 1, 0]),
            (0x4D, [0, (-100_000i32) as u32, 2, 0]),
            (0xF, [0, 7501, 0, 0]),
            (0x10, [0, (-7500i32) as u32, 2 << 8, 0]),
            (0x10, [0, 100_000, 4 << 8 | 1, 0]),
            (0x4D, [0, 100_000, 4, 0]),
            (0x10, [0, 7500, 4 << 8, 0]),
            (0xF, [0, 100_000, 0, 0]),
            (0xF, [0, 99_999, 0, 0]),
            // The finite LP above 99,999 told to the DLL ("100k"), and again at each change, 0 once within five digits.
            (0x5F7, [0, 0, 100_500, 0]),
            (0x10, [0, (-300i32) as u32, 1, 0]),
            (0x4D, [0, (-300i32) as u32, 0, 0]),
            (0x10, [0, 0, 0, 0]),
            (0x5F7, [0, 0, 100_200, 0]),
            (0x10, [0, (-5000i32) as u32, 1, 0]),
            (0x4D, [0, (-5000i32) as u32, 0, 0]),
            (0x10, [0, (-4799i32) as u32, 0, 0]),
            (0x5F7, [0, 0, 0, 0]),
            (0x10, [0, (-1000i32) as u32, 1, 0]),
            (0x4D, [0, (-1000i32) as u32, 0, 0]),
            (0x10, [0, (-1000i32) as u32, 0, 0]),
        ]
    );
}

#[test]
fn the_lowest_lp_for_a_comeback_is_the_real_lp() {
    // A comeback title counts the client's lowest LP (titles.rs COMEBACK_LP): the LP itself, not the sum of the changes
    // shown. An effect that sets LP (the anime Rasca: 1) counts, and so does ∞: Mystik Wok on an ∞ ATK, the engine
    // settling it at ∞, then Ra's "pay all but 1" leaves 1, where the sum of the changes said 8001. Team 0 is the client.
    let (mut t, _) = translator();
    t.opening(8000);
    t.events(&[json!({ "type": 94, "player": 0, "lp": 1 }), json!({ "type": 94, "player": 0, "lp": 8000 })]);
    assert_eq!(t.stats().lowest_change, 1 - 8000, "set to 1");
    let (mut t, _) = translator();
    t.opening(8000);
    t.events(&[
        json!({ "type": 92, "player": 0, "amount": 19_999_998 }),
        json!({ "type": 94, "player": 0, "lp": 19_999_998 }),
        json!({ "type": 100, "player": 0, "amount": 19_999_997 }),
        json!({ "type": 91, "player": 1, "amount": 7999 }),
    ]);
    assert_eq!(t.stats().lowest_change, 1 - 8000, "∞, then all but 1");
}

#[test]
fn the_cpu_summons_then_attacks_with_everything_then_ends_its_turn() {
    // A placeholder AI: Normal Summon (or Set) the first monster it may, go to battle, attack with each attacker,
    // end the turn.
    let (mut t, _) = translator();
    let card = json!({ "controller": 1, "location": 2, "sequence": 0 });
    let idle = |summons: &serde_json::Value, bp| json!({ "type": 11, "player": 1, "summons": summons, "special_summons": [],
        "pos_changes": [], "monster_sets": [], "spell_sets": [], "activates": [], "to_bp": bp, "to_ep": true });
    assert_eq!(t.prompt(&idle(&json!([card]), true)), Prompt::Answer(json!({ "type": 1, "action": 0, "index": 0 })));
    assert_eq!(t.prompt(&idle(&json!([]), true)), Prompt::Answer(json!({ "type": 1, "action": 6, "index": null })));
    assert_eq!(t.prompt(&idle(&json!([]), false)), Prompt::Answer(json!({ "type": 1, "action": 7, "index": null })));
    let battle = |attacks: serde_json::Value| json!({ "type": 10, "player": 1, "chains": [], "attacks": attacks, "to_m2": true, "to_ep": true });
    let attacker = json!({ "controller": 1, "location": 4, "sequence": 0, "can_direct": false });
    assert_eq!(t.prompt(&battle(json!([attacker]))), Prompt::Answer(json!({ "type": 0, "action": 1, "index": 0 })));
    assert_eq!(t.prompt(&battle(json!([]))), Prompt::Answer(json!({ "type": 0, "action": 3, "index": null })));
}

#[test]
fn other_prompts_get_simple_answers() {
    // Card selections (15 SELECT_CARD, 20 SELECT_TRIBUTE) take the first `min` cards (at least one), yes/no
    // questions (12, 13) are answered yes, options (14) the first.
    let (mut t, _) = translator();
    let select = json!({ "type": 15, "player": 1, "can_cancel": false, "min": 2, "max": 3,
        "selects": [card_at(1, 2, 0, 4200), card_at(1, 2, 1, 4201), card_at(1, 2, 2, 4202)] });
    assert_eq!(t.prompt(&select), Prompt::Answer(json!({ "type": 5, "indicies": [0, 1] })));
    let tribute = json!({ "type": 20, "player": 1, "can_cancel": false, "min": 1, "max": 1,
        "selects": [card_at(1, 4, 0, 4200), card_at(1, 4, 1, 4201)] });
    assert_eq!(t.prompt(&tribute), Prompt::Answer(json!({ "type": 12, "indicies": [0] })));
    assert_eq!(t.prompt(&json!({ "type": 13, "player": 1 })), Prompt::Answer(json!({ "type": 3, "yes": true })));
    assert_eq!(t.prompt(&json!({ "type": 12, "player": 1 })), Prompt::Answer(json!({ "type": 2, "yes": true })));
    assert_eq!(t.prompt(&json!({ "type": 14, "player": 1, "options": [5, 6] })), Prompt::Answer(json!({ "type": 4, "index": 0 })));
}

#[test]
fn the_engines_win_ends_the_duel_on_the_client() {
    // MSG_WIN (5) {player: the winning team, reason} → command 2 {result, reason}: DuelScene 0x514290 keeps the
    // result at MainGamen+0x81C and its swap (1 ↔ 2, 0x504D00) as the opponent's, so 1 = this client won, 2 = lost;
    // DuelEndEffect (0x5083A0) plays data/gfx/duel_win / duel_lose / duel_draw.swf for 1 / 2 / 3 and shows text
    // 1999 + reason (0x508650): 1 LP 0, 2 deck out, 5 surrender... EDOPro's reasons: 0 surrender, 1 LP 0, 2 deck.
    let (mut t, _) = translator();
    assert_eq!(cmd(&t.events(&[json!({ "type": 5, "player": 0, "reason": 1 })])[0]), (2, [1, 1, 0, 0]));
    assert_eq!(cmd(&t.events(&[json!({ "type": 5, "player": 1, "reason": 2 })])[0]), (2, [2, 2, 0, 0]));
    // A surrender is the client's reason 12 (both 5 and 12 read "surrendered"; Konami's logs end on 12, never 5).
    assert_eq!(cmd(&t.events(&[json!({ "type": 5, "player": 1, "reason": 0 })])[0]), (2, [2, 12, 0, 0]));
}

#[test]
fn the_translator_remembers_the_result_for_the_front_server() {
    // The result screen follows the front push 0x2009 (see duel_contract), not another duel command: 1504 would
    // open Card Swap for the next duel of a match (DuelManager 0x50FC00 → 0x50FDF0).
    let (mut t, _) = translator();
    assert_eq!(t.result(), None);
    let out: Vec<_> = t.events(&[json!({ "type": 5, "player": 1, "reason": 1 })]).iter().map(cmd).collect();
    assert_eq!(out, [(2, [2, 1, 0, 0])]);
    assert_eq!(t.result(), Some(2));
}

#[test]
fn a_draw_ends_the_duel_as_a_draw() {
    // EDOPro's WIN names player 2 for a draw; the client plays duel_draw.swf for result 3 (0x5084D0) and shows no
    // reason text for it (0x508650).
    let (mut t, _) = translator();
    assert_eq!(cmd(&t.events(&[json!({ "type": 5, "player": 2, "reason": 1 })])[0]), (2, [3, 1, 0, 0]));
    assert_eq!(t.result(), Some(3));
}

/// The client's hand holds rows 100 and 101; the CPU's monster zone 1 holds row 200.
fn with_cards() -> Translator {
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }] })]);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4200,
        "from": { "controller": 1, "location": 2, "sequence": 0, "position": 10 },
        "to": { "controller": 1, "location": 4, "sequence": 1, "position": 1 } })]);
    t
}

fn card_at(controller: u32, location: u32, sequence: u32, cid: u32) -> serde_json::Value {
    json!({ "code": cid, "cid": cid, "controller": controller, "location": location, "sequence": sequence, "position": 1 })
}

/// The first server text id (`translate::TEXT_IDS`, 0x3F00): a dialog text the connection DLL answers with the words.
const SERVER_TEXT: u32 = 0x3F00;

/// [`client_commands`] with a message's server text id (0x3F00 + its slot, which turns) read as SERVER_TEXT, for tests
/// that check the words with `server_texts` instead.
fn commands_any_text(p: Prompt) -> Vec<(u32, [u32; 4])> {
    client_commands(p).into_iter().map(|(id, mut p)| {
        if id == 0x3ED && (SERVER_TEXT..SERVER_TEXT + 0x100).contains(&(p[0] & 0xFFFF)) {
            p[0] = p[0] & !0xFFFF | SERVER_TEXT;
        }
        (id, p)
    }).collect()
}

/// A prompt's engine commands, leaving out the server's dialog texts (see `server_texts`).
fn client_commands(p: Prompt) -> Vec<(u32, [u32; 4])> {
    match p {
        Prompt::Client(out) => out.iter().filter(|m| m.get("duelRequestName") == Some(&Value::U32(0x11))).map(cmd).collect(),
        other => panic!("expected a client prompt, got {other:?}"),
    }
}

/// A choice picked by clicks (Tributes, a sum: `field_picks`) opened in its card list (`list_instead`, as the player
/// gets it where clicks can't pick; the field's right-click opened it before 2026-12-11):
/// the list's commands, without the Reset that clears the picks' marks and the Ritual banner's count.
fn listed(t: &mut Translator, m: &serde_json::Value) -> Vec<(u32, [u32; 4])> {
    assert!(matches!(t.prompt(m), Prompt::Client(_)), "picked by clicks first");
    let out = client_commands(t.list_instead().expect("the right-click's card list"));
    out.into_iter().filter(|(id, _)| *id != 0x2B && *id != 1014).collect()
}

/// The server's own dialog texts a prompt sends ahead of its dialog: duelRequestName 0x7A12 {slot, text}, as the
/// duel prompt id 0x3F00 + slot, which the connection DLL answers (tools/mod/dialog-text.h).
fn server_texts(p: &Prompt) -> Vec<(u32, String)> {
    let Prompt::Client(out) = p else { return vec![] };
    out.iter()
        .filter(|m| m.get("duelRequestName") == Some(&Value::U32(0x7A12)))
        .map(|m| (0x3F00 + m.get("slot").and_then(Value::as_u32).unwrap(), m.get("text").and_then(Value::as_str).unwrap()))
        .collect()
}

#[test]
fn the_clients_card_choice_opens_the_card_list() {
    // MSG_SELECT_CARD (15) {min, max, selects} becomes the card list dialog: DuelScene command 0x37 {player, kind,
    // message} (0x514CCB, DuelCardListDialog 0x4C72D0), after data commands the pop keeps (0x522A50): 0x3EF {count,
    // max} (0x9B8 = max picks, 0 = view only), 0x3F2 the CARD_Prop rows four at a time (getCardInfo 0x4C78A0 reads
    // +0x9BC), 0x3F3 a mark per card four at a time (+0xE6C; 0x8000 = the opponent's, dlg_cardlist.swf). The kind sets
    // how many picks OK needs (0x4C72D0): 0x27 one. A message comes from 0x3EC {entries} and 0x3ED {kind << 28 |
    // text}: kind 1 is a text of the duel prompt table (0x519870); EDOPro's preceding hint (MSG_HINT 2, HINT_SELECTMSG
    // 3) picks it, here 551 HINTMSG_TARGET → 94 "Select the card(s) to target."
    let mut t = with_cards();
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 551 })]);
    let select = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1,
        "selects": [card_at(0, 2, 1, 4101), card_at(1, 4, 1, 4200)] });
    assert_eq!(
        listed(&mut t, &select),
        [
            (0x3EF, [2, 1, 0, 0]),
            // Where each is (`wire::list`): the hand 0xB, the field 0, the opponent's with 0x80, each with 0x40 (to label).
            (0x3F1, [0x4B, 0xC0, 0, 0]),
            // The hand's card first, then the field's (the opponent's monster).
            (0x3F2, [101, 200, 0, 0]),
            (0x3F3, [0, 0x8000, 0, 0]),
            (0x3EC, [1, 0, 0, 0]),
            (0x3ED, [1 << 28 | 94, 0, 0, 0]),
            (0x37, [0, 0x27, 1, 0]),
        ]
    );
}

#[test]
fn selection_hints_read_as_the_clients_own_prompts() {
    // EDOPro's HINTMSG_* before a card choice, worded with the duel prompt table (DLG_Text_E) where a text says the
    // same: 502 destroy (Mystical Space Typhoon) → 281 "Select card to destroy.", 514 face-up (Spellbinding Circle's
    // target) → 94 "Select the card(s) to target.", 518 equip (an Equip Spell's monster) → 101 "Select a monster to
    // equip.", and the others listed in hint_text. Live, these lists opened with no message.
    // 515 face-down → 273, 550 an effect → 276.
    let pairs = [(501, 347), (502, 281), (505, 348), (507, 78), (508, 39), (510, 46), (514, 94), (515, 273),
        (518, 101), (520, 119), (526, 341), (528, 357), (550, 276)];
    let mut t = with_cards();
    for (hint, text) in pairs {
        t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": hint })]);
        let select = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1,
            "selects": [card_at(0, 2, 1, 4101), card_at(1, 4, 1, 4200)] });
        let out = listed(&mut t, &select);
        assert!(out.contains(&(0x3ED, [1 << 28 | text, 0, 0, 0])), "hint {hint}: {out:?}");
    }
}

#[test]
fn hints_the_client_has_no_text_for_are_worded_by_the_server() {
    // A hint with no text in the duel prompt table (513 Xyz Material here) and a card's own string as the hint
    // (code << 20 | n: the engine adds what it says as `hint_text`) go to the card list as the server's text: one
    // message entry naming duel prompt id 0x3F00 + slot, which the connection DLL answers (0x40BB20 past the table's end).
    let mut t = with_cards();
    let select = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1,
        "selects": [card_at(0, 2, 1, 4101), card_at(1, 4, 1, 4200)] });
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 513 })]);
    t.prompt(&select);
    let prompt = t.list_instead().expect("the list");
    assert_eq!(server_texts(&prompt), [(0x3F00, "Select the @3monsters@0 to use as @3Xyz Material@0.".into())]);
    assert!(client_commands(prompt).contains(&(0x3ED, [1 << 28 | 0x3F00, 0, 0, 0])));
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 4100u64 << 20 | 2, "hint_text": "Select a card to banish" })]);
    t.prompt(&select);
    let prompt = t.list_instead().expect("the list");
    assert_eq!(server_texts(&prompt), [(0x3F01, "Select a card to banish".into())]);
    // Taken once: a later list with no hint has no message.
    let out = listed(&mut t, &select);
    assert!(!out.iter().any(|(id, _)| *id == 0x3ED), "{out:?}");
    // A list that needs several picks keeps the count line after the server's text.
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 513 })]);
    let two = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 2, "max": 2,
        "selects": [card_at(0, 4, 0, 4100), card_at(0, 4, 1, 4101)] });
    let out = listed(&mut t, &two);
    assert!(out.contains(&(0x3ED, [1 << 28 | 0x3F02, 2 << 28, 1 << 28 | 592, 8 << 28 | 2])), "{out:?}");
}

#[test]
fn a_cards_own_question_is_shown_under_the_clients_line() {
    // MSG_SELECT_YESNO with a card's string as its description (`description_text` from the engine): the client's
    // 'Use the effect of "%s"?' with the card's name, a line break, then the card's own question as the server's text.
    let mut t = with_cards();
    let ask = json!({ "type": 13, "player": 0, "description": 4100u64 << 20 | 1, "description_cid": 4100,
        "description_text": "Special Summon 1 monster from your hand?" });
    let prompt = t.prompt(&ask);
    assert_eq!(server_texts(&prompt), [(0x3F00, "Special Summon 1 monster from your hand?".into())]);
    assert_eq!(
        client_commands(prompt),
        [(0x3EC, [4, 0, 0, 0]), (0x3ED, [1 << 28 | 226, 5 << 28 | 4100, 2 << 28, 1 << 28 | 0x3F00]), (0x36, [2, 1, 0, 0])]
    );
}

#[test]
fn the_picks_answer_the_engine_when_the_list_closes() {
    // Closing the list (decide, 0x4C74F0) sends duelRequestName 6 {SetIndex: the first pick}, then 7 {index: list
    // position, data: pick order} per pick (0x521CC0), then 4 {DLGResult: the number of picks} (0x521A70).
    let mut t = with_cards();
    let select = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1,
        "selects": [card_at(0, 2, 1, 4101), card_at(1, 4, 1, 4200)] });
    t.prompt(&select);
    t.list_instead();
    // The hand's card comes first, the field's (the engine's second) after it.
    t.pick(0);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 5, "indicies": [0] }))));
    // Nothing is pending any more.
    assert_eq!(t.dialog_result(1), None);
}

#[test]
fn a_card_list_shows_the_fields_cards_as_they_lie() {
    // Mystical Space Typhoon's list put the player's own Set card first and the opponent's two after it, by zone
    // number, while the opponent's zones are mirrored on the player's screen (their zone 0 on the right): two card
    // backs couldn't be told apart (live). The list now reads like the field from the player's seat: the opponent's
    // Spell & Trap row, their monsters, the player's monsters, the player's Spell & Trap row, each left to right, after
    // the hand's cards. A pick answers with the engine's index.
    let mut t = with_cards();
    let engine = [card_at(0, 8, 3, 4101), card_at(0, 8, 1, 4100), card_at(1, 8, 0, 4200), card_at(1, 8, 2, 4201),
        card_at(0, 2, 0, 4102), card_at(1, 4, 4, 4202), card_at(0, 4, 0, 4103)];
    let select = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1, "selects": engine });
    let out = listed(&mut t, &select);
    let rows: Vec<u32> = out.iter().filter(|(id, _)| *id == 0x3F2).flat_map(|(_, p)| *p).take(engine.len()).collect();
    // Their zone 2 (left of their zone 0), their monster, my monster, my zone 1 then 3, after my hand's card.
    assert_eq!(rows, [102, 201, 200, 202, 103, 100, 101], "{out:?}");
    // The list's second card is the engine's fourth (their Spell & Trap zone 2).
    t.pick(1);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 5, "indicies": [3] }))));
}

#[test]
fn tributes_use_the_card_list_too() {
    // MSG_SELECT_TRIBUTE (20): the same list with "Select the monster(s) as Tribute." (18). min = max: kind 6, which
    // needs every pick (accept = max).
    let mut t = with_cards();
    let tribute = json!({ "type": 20, "player": 0, "can_cancel": false, "min": 2, "max": 2,
        "selects": [card_at(0, 2, 0, 4100), card_at(0, 2, 1, 4101)] });
    let out = listed(&mut t, &tribute);
    assert_eq!(out[0], (0x3EF, [2, 2, 0, 0]));
    // A list that needs two picks names the count (text 592 "Select %d card(s)." and the number entry 8).
    assert_eq!(out[5], (0x3ED, [1 << 28 | 18, 2 << 28, 1 << 28 | 592, 8 << 28 | 2]));
    assert_eq!(out[6], (0x37, [0, 6, 1, 0]));
    t.pick(1);
    t.pick(0);
    assert_eq!(t.dialog_result(2), Some(Prompt::Answer(json!({ "type": 12, "indicies": [1, 0] }))));
}

#[test]
fn a_card_that_counts_as_two_tributes_is_one_pick() {
    // MSG_SELECT_TRIBUTE (20) counts in Tributes: each select has a `release_param` (2 for Double Coston and Lord of D.-like
    // cards), and `min`/`max` are sums of them. The list asked for `min` cards, so a Level 7 over one Double Coston asked
    // for 2 picks from 1 card and the duel stopped (found by the preset-deck coverage: Double Coston, Kaiba's Blue-Eyes
    // deck). Now the list needs as few cards as the biggest Tributes make `min`, and an answer counts by `release_param`.
    let mut t = with_cards();
    let double = |at: u32, cid: u32| {
        let mut card = card_at(0, 2, at, cid);
        card["release_param"] = json!(2);
        card
    };
    let one = json!({ "type": 20, "player": 0, "can_cancel": true, "min": 2, "max": 2, "selects": [double(0, 4100)] });
    let out = listed(&mut t, &one);
    assert_eq!(out[0], (0x3EF, [1, 1, 0, 0]), "one card, at most one pick: {out:x?}");
    assert!(!out.iter().any(|c| c.1[3] == 8 << 28 | 2), "no \"Select 2 cards\" line: {out:x?}");
    t.pick(0);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 12, "indicies": [0] }))));
    // Among ordinary cards (not cancelable): the double one alone, or two ordinary ones; one ordinary card is not enough.
    let mixed = json!({ "type": 20, "player": 0, "can_cancel": false, "min": 2, "max": 2,
        "selects": [card_at(0, 2, 0, 4100), double(1, 4101), card_at(0, 2, 2, 4100)] });
    let out = listed(&mut t, &mixed);
    assert_eq!(out[0], (0x3EF, [3, 2, 0, 0]), "{out:x?}");
    t.pick(1);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 12, "indicies": [1] }))));
    listed(&mut t, &mixed);
    t.pick(0);
    t.pick(2);
    assert_eq!(t.dialog_result(2), Some(Prompt::Answer(json!({ "type": 12, "indicies": [0, 2] }))));
    // The CPU takes the card that counts most.
    let cpu = json!({ "type": 20, "player": 1, "can_cancel": false, "min": 2, "max": 2,
        "selects": [card_at(1, 4, 0, 4200), { "controller": 1, "location": 4, "sequence": 1, "code": 4201, "cid": 4201, "release_param": 2 }] });
    assert_eq!(t.prompt(&cpu), Prompt::Answer(json!({ "type": 12, "indicies": [1] })));
}

#[test]
fn a_cancelled_or_optional_choice() {
    // Without a known hint the list has no message (param3 0). min 0: kind 1, OK with no pick. A cancelable choice
    // closed with no pick cancels (indicies null).
    let mut t = with_cards();
    let optional = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 0, "max": 1,
        "selects": [card_at(0, 2, 0, 4100)] });
    let out = listed(&mut t, &optional);
    assert_eq!(out.last(), Some(&(0x37, [0, 1, 0, 0])));
    assert!(!out.iter().any(|(id, _)| *id == 0x3ED));
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 5, "indicies": [] }))));
    let cancelable = json!({ "type": 15, "player": 0, "can_cancel": true, "min": 1, "max": 1,
        "selects": [card_at(0, 2, 0, 4100)] });
    // A cancelable choice (an attack's target, a card's target while it activates) opens as kind 1 too, so OK with no
    // pick can cancel: the list's right-click cancel reaches no code in this client (its "canceled" hook is empty,
    // 0x4C20C0 → vtable +0x48, 0x4741F0), and kind 0x27 decides on the first pick (live: no way back from an attack).
    let out = listed(&mut t, &cancelable);
    assert_eq!(out.last(), Some(&(0x37, [0, 1, 0, 0])));
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 5, "indicies": null }))));
    // Picked and OK'd, it is a choice as before.
    t.prompt(&cancelable);
    t.list_instead();
    t.pick(0);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 5, "indicies": [0] }))));
}

#[test]
fn a_chain_list_can_be_left_without_chaining() {
    // After Yes to a chain chance with several cards, the list opens with OK (kind 1): OK with no pick chains nothing.
    let mut t = with_cards();
    let chain = select_chain(1, false, json!([card_at(0, 8, 0, 4100), card_at(0, 8, 1, 4101)]));
    t.prompt(&chain);
    let Some(Prompt::Client(out)) = t.dialog_result(1) else { panic!("the list") };
    assert_eq!(cmd(out.last().unwrap()), (0x37, [0, 1, 1, 0]));
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 8, "index": null }))));
}

#[test]
fn the_servers_own_prompt_texts_are_in_the_games_language() {
    // #92: a Japanese game read "Select the monster(s) to use as Synchro Material." in English. The front session's
    // login language (0x1F48 lang: 0 Japanese, 1 English, 2 German...) picks the server's words; any other is English.
    let synchro = |lang: u32| {
        let mut t = with_cards();
        t.lang = lang;
        t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 512 })]);
        let ask = json!({ "type": 26, "player": 0, "can_finish": false, "can_cancel": false, "min": 1, "max": 2,
            "select_cards": [card_at(0, 4, 0, 4100), card_at(0, 4, 1, 4101)], "unselect_cards": [] });
        t.prompt(&ask);
        server_texts(&t.list_instead().expect("the list"))[0].1.clone()
    };
    assert_eq!(synchro(0), "@3シンクロ素材@0にする@3モンスター@0を選択してください。");
    assert_eq!(synchro(2), "Wähle die @3Monster@0, die als @3Synchro-Material@0 verwendet werden.");
    assert_eq!(synchro(6), "@3싱크로 소재@0로 할 @3몬스터@0를 선택해 주세요");
    assert_eq!(synchro(1), "Select the @3monster(s)@0 to use as @3Synchro Material@0.");
    assert_eq!(synchro(7), synchro(1), "Chinese: the English");
}

#[test]
fn materials_are_clicked_one_at_a_time_on_the_field() {
    // MSG_SELECT_UNSELECT_CARD whose cards are all on the field or in the hand (a Synchro's materials, Soul Energy Max's
    // Tributes): each lit in the pick mode, and a click answers that card at once; the engine asks again with it among
    // `unselect_cards`, which keep their Tribute marks; the marks are cleared before what the answer brings.
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 0, 1) })]);
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 1, 1) })]);
    let first = json!({ "type": 26, "player": 0, "can_finish": false, "can_cancel": false, "min": 2, "max": 2,
        "select_cards": [card_at(0, 4, 0, 4100), card_at(0, 4, 1, 4101)], "unselect_cards": [] });
    let Prompt::Client(raw) = t.prompt(&first) else { panic!("the field") };
    assert_eq!(client_commands(Prompt::Client(raw.clone())), [(4, [4, 0, 0, 0])]);
    assert_eq!(map_bits(&raw), [(0, 1 << 11), (1 << 16, 1 << 11)]);
    assert_eq!(t.unreachable_answers(), Vec::<String>::new());
    let click = CardCommand { command: 11, player: 0, zone: 1, index: 0 };
    assert_eq!(t.command(click), Some(Prompt::Answer(json!({ "type": 7, "index": 1 }))));
    // Nothing was marked yet, so nothing is cleared.
    assert!(cmds(&t.events(&[])).is_empty());
    let next = json!({ "type": 26, "player": 0, "can_finish": false, "can_cancel": false, "min": 2, "max": 2,
        "select_cards": [card_at(0, 4, 0, 4100)], "unselect_cards": [card_at(0, 4, 1, 4101)] });
    let out = client_commands(t.prompt(&next));
    assert!(matches!(out[..], [(0x2A, [0, 1, uid, 0]), (4, [4, 0, 0, 0])] if uid != 0), "the first pick keeps its mark: {out:?}");
    let click = CardCommand { command: 11, player: 0, zone: 0, index: 0 };
    assert_eq!(t.command(click), Some(Prompt::Answer(json!({ "type": 7, "index": 0 }))));
    assert_eq!(cmds(&t.events(&[])), [(0x2B, [0; 4])], "the mark cleared");
}

#[test]
fn materials_are_picked_one_at_a_time_in_the_card_list() {
    // MSG_SELECT_UNSELECT_CARD (26) {can_finish, can_cancel, select_cards, unselect_cards}, EDOPro's Synchro and
    // Fusion material choice, asked again after each pick: the card list of `select_cards` with one pick (kind 0x27),
    // or kind 1 (OK with no pick) when the engine lets the player finish or cancel. A pick answers its index; no pick
    // finishes (index null). HINTMSG_FMATERIAL (511) → "Select monsters to use as Fusion Material." (92); the client
    // has no Synchro material text, so HINTMSG_SMATERIAL (512) is the server's own, through the connection DLL.
    let mut t = with_cards();
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 512 })]);
    let first = json!({ "type": 26, "player": 0, "can_finish": false, "can_cancel": false, "min": 1, "max": 2,
        "select_cards": [card_at(0, 4, 0, 4100), card_at(0, 4, 1, 4101)], "unselect_cards": [] });
    // Clicked on the field first (`materials_are_clicked_one_at_a_time_on_the_field`); the right-click gives the list.
    t.prompt(&first);
    let prompt = t.list_instead().expect("the list");
    let texts = server_texts(&prompt);
    assert_eq!(texts.len(), 1);
    assert_eq!(texts[0].1, "Select the @3monster(s)@0 to use as @3Synchro Material@0.");
    let out: Vec<_> = client_commands(prompt).into_iter().filter(|(id, _)| *id != 0x2B).collect();
    assert_eq!(out[0], (0x3EF, [2, 1, 0, 0]));
    assert_eq!(out[out.len() - 2..], [(0x3ED, [1 << 28 | texts[0].0, 0, 0, 0]), (0x37, [0, 0x27, 1, 0])]);
    t.pick(1);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 7, "index": 1 }))));
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 511 })]);
    let next = json!({ "type": 26, "player": 0, "can_finish": true, "can_cancel": false, "min": 1, "max": 2,
        "select_cards": [card_at(0, 4, 0, 4100)], "unselect_cards": [card_at(0, 4, 1, 4101)] });
    let out = listed(&mut t, &next);
    assert_eq!(out[0], (0x3EF, [1, 1, 0, 0]));
    assert_eq!(out[out.len() - 2..], [(0x3ED, [1 << 28 | 92, 0, 0, 0]), (0x37, [0, 1, 1, 0])]);
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 7, "index": null }))));
    // Nothing left to pick: finished without asking.
    let done = json!({ "type": 26, "player": 0, "can_finish": true, "can_cancel": false, "min": 1, "max": 2,
        "select_cards": [], "unselect_cards": [card_at(0, 4, 0, 4100), card_at(0, 4, 1, 4101)] });
    assert_eq!(t.prompt(&done), Prompt::Answer(json!({ "type": 7, "index": null })));
}

#[test]
fn an_attack_target_is_a_card_choice_with_its_message() {
    // ocgcore asks for an attack target as MSG_SELECT_CARD after hint 549 (HINTMSG_ATTACKTARGET): "Select an attack
    // target @3monster@0." (222), cancelable, so with OK (kind 1): OK with no pick takes the attack back. Live:
    // Goblin Elite's attack listed the CPU's monster; picking it dealt 1200. Since #51 only a target prompt with no
    // attack of the client's before it gets the list (see `a_client_attacks_target_is_picked_on_the_field`).
    let mut t = with_cards();
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 549 })]);
    let select = json!({ "type": 15, "player": 0, "can_cancel": true, "min": 1, "max": 1, "selects": [card_at(1, 4, 1, 4200)] });
    let out = client_commands(t.prompt(&select));
    assert_eq!(out[4..], [(0x3EC, [1, 0, 0, 0]), (0x3ED, [1 << 28 | 222, 0, 0, 0]), (0x37, [0, 1, 1, 0])]);
}

#[test]
fn a_client_attacks_target_is_picked_on_the_field() {
    // #51. Konami's server sent 0xC {attacker, -1}, 0xB BattleSelect, then 0xC with the target (all 718 uses in its
    // logs). 0xB puts DuelBattle in its aiming state (0x4F8B95): while a field card whose menu has bit 11 (Confirm) is
    // hovered, it draws the aiming arc 0xCB to it from the attacker (0x4F8CD9: DuelCardCommand +0x44 & 0x800). So the
    // target of the client's own attack is the battle's start, the attack with no target, 0xB, Confirm on each target
    // and the battle input wait; a click on a target answers, and the field's right-click (other-flag 6, duelRequestName
    // 5, 0x50B700) takes the attack back. Live: hovering Giant Germ drew the arc from Chiron the Mage, the click
    // attacked it.
    let mut t = with_cards();
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 2, 1) })]);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4201 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4201, "from": loc(1, 2, 0, 10), "to": loc(1, 4, 3, 1) })]);
    let attacker = json!({ "controller": 0, "location": 4, "sequence": 2, "can_direct": false });
    let battle = json!({ "type": 10, "player": 0, "attacks": [attacker], "chains": [], "to_m2": true, "to_ep": true });
    t.prompt(&battle);
    let attack = CardCommand { command: 0, player: 0, zone: 2, index: 0 };
    assert_eq!(t.command(attack), Some(Prompt::Answer(json!({ "type": 0, "action": 1, "index": 0 }))));
    let select = json!({ "type": 15, "player": 0, "can_cancel": true, "min": 1, "max": 1,
        "selects": [card_at(1, 4, 1, 4200), card_at(1, 4, 3, 4201)] });
    let target_prompt = |t: &mut Translator| {
        t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 549 })]);
        let Prompt::Client(out) = t.prompt(&select) else { panic!("the client picks") };
        out
    };
    let out = target_prompt(&mut t);
    assert_eq!(cmds(&out[..3]), [(0xA, [0; 4]), (0xC, [2 << 8, 1, u32::MAX, 0]), (0xB, [0; 4])]);
    assert_eq!(command_bits(&out[3..]), [(1 | 1 << 16, 1 << 11), (1 | 3 << 16, 1 << 11)]);
    let data = out[3].get("COMIDDATA").and_then(Value::as_bytes).unwrap();
    assert_eq!((out[3].get("otherFlagSize"), &data[data.len() - 2..]), (Some(&Value::U32(1)), &[6, 1][..]));
    assert_eq!(cmd(&out[4]), (4, [3, 0, 0, 0]));
    // A click on anything else waits on; a target answers with its place in the engine's list.
    assert_eq!(t.command(CardCommand { command: 11, player: 0, zone: 2, index: 0 }), None);
    let click = CardCommand { command: 11, player: 1, zone: 3, index: 0 };
    assert_eq!(t.command(click), Some(Prompt::Answer(json!({ "type": 5, "indicies": [1] }))));
    // Asked again (a replay), the attacker is the same; the right-click takes the attack back.
    let out = target_prompt(&mut t);
    assert_eq!(cmds(&out[1..2]), [(0xC, [2 << 8, 1, u32::MAX, 0])]);
    assert_eq!(t.finish(), Some(Prompt::Answer(json!({ "type": 5, "indicies": null }))));
    // The client still marks the attacker (pulsing crossed swords, live) until a BattleEnd: the battle commands that
    // follow start with one, and draw the attacker's sword again.
    let Prompt::Client(out) = t.prompt(&battle) else { panic!("the battle commands") };
    assert_eq!(cmd(&out[0]), (0xE, [0; 4]));
    assert_eq!(cmd(out.last().unwrap()), (4, [3, 0, 0, 0]));
    // An attack target prompt with no attack of the client's before it (an effect's): the card list.
    let mut t = with_cards();
    let out = client_commands(Prompt::Client(target_prompt(&mut t)));
    assert_eq!(out.last(), Some(&(0x37, [0, 1, 1, 0])));
    assert_eq!(t.finish(), None);
}

#[test]
fn an_effect_question_opens_the_yes_no_dialog() {
    // MSG_SELECT_EFFECTYN (12) {code, cid, ...}: dialog command 0x36 {kind 2 Yes/No, 1 = message from the list}
    // (factory 0x4C8CD0, DuelYesNoDialog 0x4C4FB0: buttons 0 "No", 1 "Yes"). Message entries: kind 1 a duel prompt
    // text, kind 5 a card name by Konami id (0x5374B0) put into its %s: 250 'Activate the effect of "%s"?'. The
    // dialog answers duelRequestName 4 {DLGResult: the button} (0x4C50F0).
    let mut t = with_cards();
    let effect = json!({ "type": 12, "player": 0, "code": 4100, "cid": 4100, "controller": 0, "location": 4,
        "sequence": 0, "position": 1, "description": 0 });
    assert_eq!(
        client_commands(t.prompt(&effect)),
        [(0x3EC, [2, 0, 0, 0]), (0x3ED, [1 << 28 | 250, 5 << 28 | 4100, 0, 0]), (0x36, [2, 1, 0, 0])]
    );
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 2, "yes": true }))));
    t.prompt(&effect);
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 2, "yes": false }))));
}

#[test]
fn a_yes_no_question_names_its_card() {
    // MSG_SELECT_YESNO (13) {description}: the question is a card script string (code << 20 | n), which the client
    // doesn't have; the sidecar adds the card's Konami id (description_cid), so it reads 226 'Use the effect of
    // "%s"?', else 270 "Use the effect now?".
    let mut t = with_cards();
    let named = json!({ "type": 13, "player": 0, "description": 4101u64 << 20 | 1, "description_cid": 4101 });
    assert_eq!(client_commands(t.prompt(&named))[1], (0x3ED, [1 << 28 | 226, 5 << 28 | 4101, 0, 0]));
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 3, "yes": true }))));
    let plain = json!({ "type": 13, "player": 0, "description": 32 });
    assert_eq!(client_commands(t.prompt(&plain))[..2], [(0x3EC, [1, 0, 0, 0]), (0x3ED, [1 << 28 | 270, 0, 0, 0])]);
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 3, "yes": false }))));
}

#[test]
fn the_battles_questions_read_as_the_clients_own() {
    // EDOPro's core asks the attacking player two battle questions by system string (processor.cpp): 31 when the
    // attacker could attack directly or a monster (yes: directly), 30 when a replay happens (yes: attack again). The
    // client's dialog texts have both: 225 "Attack your opponent directly?" and 223 "Replay happens. Continue to
    // attack?" (the target itself is the card list's, hint 549 → 222 "Select an attack target monster.").
    let mut t = with_cards();
    for (description, text) in [(31, 225), (30, 223)] {
        let question = json!({ "type": 13, "player": 0, "description": description });
        assert_eq!(client_commands(t.prompt(&question))[1], (0x3ED, [1 << 28 | text, 0, 0, 0]), "{description}");
        assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 3, "yes": true }))));
    }
}

#[test]
fn a_position_choice_opens_the_position_dialog() {
    // MSG_SELECT_POSITION (19) {code, positions: 1 face-up attack, 2 face-down attack, 4 face-up defense, 8 face-down
    // defense}: dialog command 0x36 {kind 8, message, uid | face-up defense << 16} (factory 0x4C8CD0 →
    // DuelSelectStandDialog 0x4C5E50: the uid's CARD_Prop row from the card table shows on both buttons;
    // dlg_selstand.swf: button 0 "head_atk", button 1 "head_def" with the flag, else "tail_def"). Message: 327 'Select
    // position for "%s".'. DLGResult = the button (0x4C29D0, 0x4C6410).
    let mut t = with_cards();
    let position = json!({ "type": 19, "player": 0, "code": 4101, "cid": 4101, "positions": 5 });
    assert_eq!(
        client_commands(t.prompt(&position)),
        [(0x3EC, [2, 0, 0, 0]), (0x3ED, [1 << 28 | 327, 5 << 28 | 4101, 0, 0]), (0x36, [8, 1, 2 | 1 << 16, 0])]
    );
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 11, "position": 4 }))));
    t.prompt(&position);
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 11, "position": 1 }))));
    // Face-up attack or face-down defense: the defense button shows the card's back.
    let set = json!({ "type": 19, "player": 0, "code": 4101, "cid": 4101, "positions": 9 });
    assert_eq!(client_commands(t.prompt(&set))[2], (0x36, [8, 1, 2, 0]));
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 11, "position": 8 }))));
}

/// The Select dialog's labels of a prompt (the server's texts, in the order of the 0x3F0 values).
fn select_labels(p: &Prompt) -> Vec<String> {
    let texts = server_texts(p);
    let Prompt::Client(out) = p else { panic!("expected a client prompt") };
    let mut ids = vec![];
    for m in out.iter().filter(|m| m.get("duelRequestName") == Some(&Value::U32(0x11))) {
        let (id, params) = cmd(m);
        if id == 0x3F0 {
            ids.extend(params.iter().filter(|&&v| v != 0).map(|v| v & 0x7FFF));
        }
    }
    ids.iter().map(|id| texts.iter().rev().find(|(t, _)| t == id).map(|(_, text)| text.clone()).unwrap_or_default()).collect()
}

#[test]
fn three_or_four_positions_are_asked_in_steps() {
    // The position dialog has two buttons: attack, and defense (face-up with the flag, else face-down). A prompt that
    // allows more (EDOPro's POS_FACEUP | POS_FACEDOWN_DEFENSE, or all four), or two positions of one side, is asked in
    // two steps with dialogs the client has: the position dialog's side (attack or defense), then, when that side has
    // both its face-up and face-down positions, the Select dialog (0x4C5750) with the server's two labels under the same
    // message ('Select position for "%s".', 327, and the card). A prompt with only one side's two positions skips the
    // first step. DLGResult is the button, then the label's index.
    let mut t = with_cards();
    let three = json!({ "type": 19, "player": 0, "code": 4101, "cid": 4101, "positions": 13 });
    let first = [(0x3EC, [2, 0, 0, 0]), (0x3ED, [1 << 28 | 327, 5 << 28 | 4101, 0, 0]), (0x36, [8, 1, 2 | 1 << 16, 0])];
    assert_eq!(client_commands(t.prompt(&three)), first);
    assert!(t.unreachable_answers().is_empty(), "every position of the prompt can be given: {:?}", t.unreachable_answers());
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 11, "position": 1 }))), "attack is the only attack position");
    // Defense: face-up or face-down, asked next.
    assert_eq!(client_commands(t.prompt(&three)), first);
    let Some(second) = t.dialog_result(1) else { panic!("the second question") };
    assert_eq!(select_labels(&second), ["Face-up Defense Position", "Face-down Defense Position"]);
    assert_eq!(server_texts(&second)[0], (0x3F00, "Face-up Defense Position".into()));
    assert_eq!(
        client_commands(second),
        [
            (0x3EF, [2, 0, 0, 0]),
            (0x3F0, [0x8000 | 0x3F00, 0x8000 | 0x3F01, 0, 0]),
            (0x3EC, [2, 0, 0, 0]),
            (0x3ED, [1 << 28 | 327, 5 << 28 | 4101, 0, 0]),
            (0x36, [4, 1, 0, 0]),
        ]
    );
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 11, "position": 8 }))), "face-down defense");
    t.prompt(&three);
    t.dialog_result(1);
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 11, "position": 4 }))), "face-up defense");
    // All four: either side asks its two.
    let all = json!({ "type": 19, "player": 0, "code": 4101, "cid": 4101, "positions": 15 });
    t.prompt(&all);
    assert!(t.unreachable_answers().is_empty(), "{:?}", t.unreachable_answers());
    let Some(attack) = t.dialog_result(0) else { panic!("attack's two") };
    assert_eq!(select_labels(&attack), ["Face-up Attack Position", "Face-down Attack Position"]);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 11, "position": 2 }))), "face-down attack");
    // Two attack positions only, or two defense positions only: the Select dialog at once.
    let attacks = json!({ "type": 19, "player": 0, "code": 4101, "cid": 4101, "positions": 3 });
    let Prompt::Client(_) = t.prompt(&attacks) else { panic!("asks") };
    assert!(t.unreachable_answers().is_empty(), "{:?}", t.unreachable_answers());
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 11, "position": 2 }))));
    let defenses = json!({ "type": 19, "player": 0, "code": 4101, "cid": 4101, "positions": 12 });
    let prompt = t.prompt(&defenses);
    assert_eq!(select_labels(&prompt), ["Face-up Defense Position", "Face-down Defense Position"]);
    assert!(t.unreachable_answers().is_empty(), "{:?}", t.unreachable_answers());
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 11, "position": 4 }))));
    // A button past the labels (a stale click) asks again rather than answering for the player.
    t.prompt(&defenses);
    assert!(matches!(t.dialog_result(3), Some(Prompt::Client(_))));
    // The CPU's choice stays the placeholder AI's.
    let cpu = json!({ "type": 19, "player": 1, "code": 1, "positions": 15 });
    assert_eq!(t.prompt(&cpu), Prompt::Answer(json!({ "type": 11, "position": 1 })));
}

#[test]
fn several_types_are_declared_one_dialog_each() {
    // MSG_ANNOUNCE_RACE {count, available} with count above 1: the type dialog (kind 5) takes one type, so each type
    // is its own dialog, without the types already declared, under the server's "Select Type n of m." The answer is
    // all of them, EDOPro's RACE_ bits in the order declared. Dragon is the client's number 1, Zombie 2, Warrior 15.
    let mut t = with_cards();
    let race = json!({ "type": 140, "player": 0, "count": 2, "available": 0x2000 | 0x10 | 0x1 });
    let prompt = t.prompt(&race);
    assert_eq!(server_texts(&prompt), [(0x3F00, "Select @3Type 1 of 2@0.".into())]);
    assert_eq!(client_commands(prompt), [(0x3EC, [1, 0, 0, 0]), (0x3ED, [1 << 28 | 0x3F00, 0, 0, 0]), (0x36, [5, 1, 1 << 1 | 1 << 2 | 1 << 15, 0])]);
    assert!(t.unreachable_answers().is_empty(), "{:?}", t.unreachable_answers());
    let Some(next) = t.dialog_result(15) else { panic!("the second type") };
    assert_eq!(server_texts(&next), [(0x3F01, "Select @3Type 2 of 2@0.".into())]);
    assert_eq!(client_commands(next).last(), Some(&(0x36, [5, 1, 1 << 1 | 1 << 2, 0])), "Warrior is not offered twice");
    // Warrior again (a stale click) is asked again; Dragon completes the declaration.
    assert!(matches!(t.dialog_result(15), Some(Prompt::Client(_))));
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 16, "races": [0x1, 0x2000] }))), "Warrior and Dragon");
    // Fewer types than the effect declares: nothing could be asked, the CPU's choice.
    let few = json!({ "type": 140, "player": 0, "count": 3, "available": 0x2000 | 0x10 });
    assert!(matches!(t.prompt(&few), Prompt::Answer(_)));
    // One type is the type dialog alone, as before.
    let one = json!({ "type": 140, "player": 0, "count": 1, "available": 0x2001 });
    assert_eq!(client_commands(t.prompt(&one)).last(), Some(&(0x36, [5, 1, 1 << 1 | 1 << 15, 0])));
}

#[test]
fn the_types_the_game_never_had_are_declared_as_25_to_27() {
    // The connection DLL (tools/mod/new-types.h) adds Illusion, Creator God and Wyrm to the type dialog (dlg_seltype.swf)
    // as its elements 25, 26 and 27, after the Spells' and Traps' unused 23 and 24: the mask carries them as bits 25-27
    // and the answer is the element, EDOPro's RACE_ILLUSION (0x2000000), RACE_CREATORGOD (0x400000), RACE_WYRM (0x800000).
    let mut t = with_cards();
    let race = json!({ "type": 140, "player": 0, "count": 1, "available": 0x2000 | 0x2000000 | 0x400000 | 0x800000 });
    let out = client_commands(t.prompt(&race));
    assert_eq!(out.last(), Some(&(0x36, [5, 1, 1 << 1 | 1 << 25 | 1 << 26 | 1 << 27, 0])), "Dragon, Illusion, Creator God, Wyrm");
    assert!(t.unreachable_answers().is_empty(), "{:?}", t.unreachable_answers());
    assert_eq!(t.dialog_result(27), Some(Prompt::Answer(json!({ "type": 16, "races": [0x800000] }))), "Wyrm");
    // Several: each its own dialog, without the one declared.
    let two = json!({ "type": 140, "player": 0, "count": 2, "available": 0x2000000 | 0x400000 | 0x800000 });
    assert_eq!(client_commands(t.prompt(&two)).last(), Some(&(0x36, [5, 1, 1 << 25 | 1 << 26 | 1 << 27, 0])));
    let Some(next) = t.dialog_result(25) else { panic!("the second type") };
    assert_eq!(client_commands(next).last(), Some(&(0x36, [5, 1, 1 << 26 | 1 << 27, 0])), "Illusion is not offered twice");
    assert_eq!(t.dialog_result(26), Some(Prompt::Answer(json!({ "type": 16, "races": [0x2000000, 0x400000] }))));
    // 23 and 24 (the Spells' and Traps' places) are never an answer: a stray one gets the CPU's choice, never race 0.
    assert!(matches!(t.prompt(&race), Prompt::Client(_)));
    let Some(Prompt::Answer(cpu)) = t.dialog_result(23) else { panic!("the CPU's choice") };
    assert!(cpu["races"].as_array().is_some_and(|r| !r.is_empty() && !r.contains(&json!(0))), "{cpu}");
}

/// Plays the stepped number question for `target`: at each step the label whose range holds it. The answer, the
/// number of steps and the labels the first step showed.
fn declare_number(t: &mut Translator, ask: &serde_json::Value, target: u64) -> (serde_json::Value, usize, Vec<String>) {
    let mut prompt = t.prompt(ask);
    let first = select_labels(&prompt);
    for step in 1.. {
        let labels = select_labels(&prompt);
        assert!(!labels.is_empty() && labels.len() <= 4, "step {step}: {labels:?}");
        let holds = |label: &String| {
            let (lo, hi) = label.split_once('-').map_or((label.as_str(), label.as_str()), |(lo, hi)| (lo, hi));
            (lo.parse::<u64>().unwrap()..=hi.parse::<u64>().unwrap()).contains(&target)
        };
        let at = labels.iter().position(holds).unwrap_or_else(|| panic!("step {step}: {target} is in none of {labels:?}"));
        match t.dialog_result(at as u32) {
            Some(Prompt::Answer(a)) => return (a, step, first),
            Some(next @ Prompt::Client(_)) => prompt = next,
            None => panic!("no result"),
        }
    }
    unreachable!()
}

#[test]
fn numbers_beyond_the_number_dialog_are_narrowed_in_steps() {
    // The number dialog (kind 11) holds a maximum of 255 units and a minimum and step of 15. MSG_ANNOUNCE_NUMBER
    // {options} that don't fit is asked as Select dialogs (four labels each) of ranges of the options by value, each
    // pick narrowing the range until the number itself is a label; the answer is the option's index in the engine's
    // order, as for the number dialog. The title is the card's hint, else the server's "Declare a number.".
    let mut t = with_cards();
    // Wall of Revealing Light under a 300,000 LP duel: 1000 to 300000 in thousands (the dialog stops at 255).
    let lp: Vec<u64> = (1..=300).map(|i| i * 1000).collect();
    let ask = json!({ "type": 143, "player": 0, "options": lp });
    let prompt = t.prompt(&ask);
    assert_eq!(server_texts(&prompt)[0], (0x3F00, "Declare a number.".into()));
    assert_eq!(select_labels(&prompt), ["1000-75000", "76000-150000", "151000-225000", "226000-300000"]);
    assert!(t.unreachable_answers().is_empty(), "{:?}", t.unreachable_answers());
    for target in [1000, 75000, 76000, 123000, 254000, 300000] {
        let (answer, steps, _) = declare_number(&mut t, &ask, target);
        assert_eq!(answer, json!({ "type": 19, "value": target / 1000 - 1 }), "{target}");
        assert!(steps <= 6, "{target} took {steps} steps");
    }
    // A minimum above 15 units: 1800 to 2000 LP in hundreds, three labels of their own; engine order is kept in the answer.
    let small = json!({ "type": 143, "player": 0, "options": [2000, 1900, 1800] });
    let prompt = t.prompt(&small);
    assert_eq!(select_labels(&prompt), ["1800", "1900", "2000"]);
    assert!(t.unreachable_answers().is_empty(), "{:?}", t.unreachable_answers());
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 19, "value": 2 }))), "1800 is the third option");
    // A Level hint titles it "Declare monster level." (280).
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 567 })]);
    let levels = json!({ "type": 143, "player": 0, "options": (1..=300).collect::<Vec<u32>>() });
    let out = client_commands(t.prompt(&levels));
    assert!(out.contains(&(0x3ED, [1 << 28 | 280, 0, 0, 0])));
    // The CPU's choice stays the first option.
    let cpu = json!({ "type": 143, "player": 1, "options": (1..=300).collect::<Vec<u32>>() });
    assert_eq!(t.prompt(&cpu), Prompt::Answer(json!({ "type": 19, "value": 0 })));
}

/// A translator with two token cards: row 300 the Emissary of Darkness Token (Konami id 3922), row 301 a token the
/// engine knows by name only (Metal Fiend Token, the client's 3914).
fn with_token_cards() -> Translator {
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let mut cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    cids.insert(300, CardStats { cid: 3922, atk: 0, def: 0, level: 7, attribute: 16, race: 3 });
    cids.insert(301, CardStats { cid: 3914, atk: 0, def: 0, level: 1, attribute: 32, race: 8 });
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::new_in_order(0, [&client, &cpu], cids);
    t.tokens(HashMap::from([("Metal Fiend Token".to_string(), vec![301])]));
    t
}

#[test]
fn a_tokens_position_dialog_shows_the_token_it_will_be() {
    // A token is asked its position before it exists: MSG_SELECT_PLACE, MSG_SELECT_POSITION, then its MSG_MOVE from
    // nowhere. The dialog (DuelSelectStandDialog 0x4C5E50) draws its buttons from the uid's row in the card table, so
    // with no card by its id anywhere it sent uid 0: live, Gorz the Emissary of Darkness's token got a dialog with
    // nothing to click and the duel stopped. The token gets its uid and card now (1000, at a free monster zone), the
    // dialog shows it, and the token appears as that card with that uid.
    let mut t = with_token_cards();
    let ask = json!({ "type": 19, "player": 0, "code": 44330099, "cid": 3922, "positions": 5 });
    let out = client_commands(t.prompt(&ask));
    let (id, [uid, row, _, place]) = out[0];
    assert_eq!((id, row, place), (1000, 300, 0), "{out:?}");
    assert!(uid >= 0x4000, "a token's uid: {out:?}");
    assert_eq!(out[1..], [(0x3EC, [2, 0, 0, 0]), (0x3ED, [1 << 28 | 327, 5 << 28 | 3922, 0, 0]), (0x36, [8, 1, uid | 1 << 16, 0])]);
    // Opened again (after a look at a pile): the same card, no second one.
    assert_eq!(client_commands(t.prompt(&ask))[0], (1000, [uid, 300, 3922, 0]));
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 11, "position": 1 }))));
    // It appears in zone 3, the one the engine chose: its table entry moves there, and it lands with the same uid.
    let nowhere = loc(0, 0, 0, 0);
    let out: Vec<_> = t.events(&[json!({ "type": 50, "code": 44330099, "cid": 3922, "from": nowhere, "to": loc(0, 4, 3, 1) })])
        .iter().map(cmd).collect();
    assert_eq!(out[0], (1000, [uid, 300, 3922, 3 << 8]), "{out:?}");
    let to = 3 << 1 | 1 << 14;
    assert_eq!(out.last(), Some(&(0x1A, [uid | 3 << 16, to, to, 0])), "{out:?}");
    // The next one's dialog shows the first, which has its id (as for any card); it appears as a new card.
    assert_eq!(client_commands(t.prompt(&ask)).last(), Some(&(0x36, [8, 1, uid | 1 << 16, 0])));
    t.dialog_result(0);
    let out: Vec<_> = t.events(&[json!({ "type": 50, "code": 44330099, "cid": 3922, "from": nowhere, "to": loc(0, 4, 4, 1) })])
        .iter().map(cmd).collect();
    assert!(out[0].0 == 1000 && out[0].1[0] > uid && out[0].1[3] == 4 << 8, "{out:?}");
}

#[test]
fn a_token_without_a_konami_id_is_named_by_its_client_card() {
    // A token the engine knows by name only (no Konami id: cid 0) is found among the client's token cards by that
    // name; its dialog names the client card's id, as the client's "%s" takes a Konami id (0x5374B0).
    let mut t = with_token_cards();
    // The client's monster zone 0 is taken: the token's table entry goes to the next free one.
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 1, 0, 10), "to": loc(0, 4, 0, 1) })]);
    let ask = json!({ "type": 19, "player": 0, "code": 24874631, "cid": 0, "name": "Metal Fiend Token", "positions": 5 });
    let out = client_commands(t.prompt(&ask));
    let (id, [uid, row, _, place]) = out[0];
    assert_eq!((id, row, place), (1000, 301, 1 << 8), "{out:?}");
    assert_eq!(out[1..], [(0x3EC, [2, 0, 0, 0]), (0x3ED, [1 << 28 | 327, 5 << 28 | 3914, 0, 0]), (0x36, [8, 1, uid | 1 << 16, 0])]);
}

#[test]
fn an_option_the_client_has_labels_for_opens_the_select_dialog() {
    // MSG_SELECT_OPTION (14) {options: descriptions}: dialog command 0x36 {kind 4} (DuelSelectDialog 0x4C5750,
    // dlg_select.swf) lists the 0x3F0 values (four per command, 0x522A50) up to 0x3EF's count (0x4C5880): a text of the
    // duel prompt table in the low 14 bits, listed when bit 15 is set, at most four. DLGResult = the chosen value's
    // index (0x4C5B20). EDOPro's SELECT_HEADS/TAILS (60/61) are the client's "Heads"/"Tails" (400/401), titled "Coin
    // Toss Selection:" (56).
    let mut t = with_cards();
    let coin = json!({ "type": 14, "player": 0, "options": [60, 61] });
    assert_eq!(
        client_commands(t.prompt(&coin)),
        [
            (0x3EF, [2, 0, 0, 0]),
            (0x3F0, [0x8000 | 400, 0x8000 | 401, 0, 0]),
            (0x3EC, [1, 0, 0, 0]),
            (0x3ED, [1 << 28 | 56, 0, 0, 0]),
            (0x36, [4, 1, 0, 0]),
        ]
    );
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 4, "index": 1 }))));
    // DECLTYPE_MONSTER/SPELL/TRAP (70-72): "Monster Cards", "Spell Cards", "Trap Cards" (440-442), "Select card type."
    // (260).
    let types = json!({ "type": 14, "player": 0, "options": [70, 71, 72] });
    let out = client_commands(t.prompt(&types));
    assert_eq!(out[1], (0x3F0, [0x8000 | 440, 0x8000 | 441, 0x8000 | 442, 0]));
    assert_eq!(out[3], (0x3ED, [1 << 28 | 260, 0, 0, 0]));
    assert_eq!(t.dialog_result(2), Some(Prompt::Answer(json!({ "type": 4, "index": 2 }))));
    // A card's own strings (aux.Stringid: code << 20 | n) take the original server's per-card labels (the prompt table's 400-495, and
    // 369/370 for a side of the field) where one says the same thing, under "Select effect to @3activate@0." (276):
    // Penalty Game! (967928) "Your opponent cannot draw during their next Draw Phase" / "... activate a Spell or Trap
    // Card during this turn" (465/466).
    let penalty = json!({ "type": 14, "player": 0, "options": [967928u64 << 20, 967928u64 << 20 | 1] });
    let out = client_commands(t.prompt(&penalty));
    assert_eq!(out[1], (0x3F0, [0x8000 | 465, 0x8000 | 466, 0, 0]));
    assert_eq!(out[3], (0x3ED, [1 << 28 | 276, 0, 0, 0]));
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 4, "index": 1 }))));
    // Strings without a label: the card list, the option's card (the sidecar's `option_cids`) once per option in the
    // engine's order under 276, so the player still chooses (the first option was taken for them before the duel
    // check's round trip, which now fails a duel on a choice the client can't make).
    let card = json!({ "type": 14, "player": 0, "options": [4100u64 << 20, 4100u64 << 20 | 1], "option_cids": [4100, 4100] });
    let out = client_commands(t.prompt(&card));
    let row = out.iter().find(|(id, _)| *id == 0x3F2).map(|(_, p)| p[0]).expect("the list's rows");
    assert_ne!(row, 0);
    assert_eq!(
        out,
        [
            (0x3EF, [2, 1, 0, 0]),
            (0x3F1, [0, 0, 0, 0]),
            (0x3F2, [row, row, 0, 0]),
            (0x3F3, [0, 0, 0, 0]),
            (0x3EC, [1, 0, 0, 0]),
            (0x3ED, [1 << 28 | 276, 0, 0, 0]),
            (0x37, [0, 0x27, 1, 0]),
        ]
    );
    t.pick(1);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 4, "index": 1 }))));
}

/// A chain chance for the client: `selects` its cards that may chain (each with its effect's description, 0 unless
/// given, as the engine sends it).
fn select_chain(spe_count: u32, forced: bool, mut selects: serde_json::Value) -> serde_json::Value {
    for s in selects.as_array_mut().into_iter().flatten() {
        s.as_object_mut().unwrap().entry("description").or_insert(json!(0));
    }
    json!({ "type": 16, "player": 0, "spe_count": spe_count, "forced": forced, "hint_timing": 0, "hint_timing_other": 0,
        "selects": selects })
}

#[test]
fn a_timely_chain_chance_asks_with_the_cards_that_may_chain() {
    // MSG_SELECT_CHAIN (16) {spe_count, forced, hint_timing, selects}: the question is dialog command 0x36 {kind 3, message,
    // level} (DuelEffectDialog 0x4C5120): Yes/No (buttons 0 "No", 1 "Yes"), as dlg_yesno_card.swf with the 0x3F2 rows
    // (five at most) when 0x3EF's param3 is 0xFF (0x4C51A0). In a chain the message names the last link (MSG_CHAINING
    // 70): 7 'The effect of "%s" is activated. Chain another card or effect?', or 8 '"%s" is activated. ...' for a
    // Spell/Trap Card; else 269 "Activate the effect of a card?". No cards: no chain, nothing asked.
    let mut t = with_cards();
    let trap = card_at(0, 8, 0, 4101);
    assert_eq!(t.prompt(&select_chain(0, false, json!([]))), Prompt::Answer(json!({ "type": 8, "index": null })));
    t.events(&[json!({ "type": 70, "code": 4200, "cid": 4200, "controller": 1, "location": 4, "sequence": 1,
        "position": 1, "triggering_controller": 1, "triggering_location": 4, "triggering_sequence": 1,
        "description": 0, "chain_size": 1 })]);
    assert_eq!(
        client_commands(t.prompt(&select_chain(1, false, json!([trap])))),
        [
            (0x3EF, [1, 0, 0xFF, 0]),
            (0x3F2, [101, 0, 0, 0]),
            (0x3EC, [2, 0, 0, 0]),
            (0x3ED, [1 << 28 | 7, 5 << 28 | 4200, 0, 0]),
            (0x36, [3, 1, 3, 1]),
        ]
    );
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 8, "index": null }))));
    // One card: Yes chains it.
    t.prompt(&select_chain(1, false, json!([trap])));
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 8, "index": 0 }))));
    // A Spell/Trap Card's activation, then the chain's end.
    t.events(&[json!({ "type": 70, "code": 4101, "cid": 4101, "controller": 0, "location": 8, "sequence": 0,
        "position": 1, "description": 0, "chain_size": 2 })]);
    assert_eq!(client_commands(t.prompt(&select_chain(1, false, json!([trap]))))[3], (0x3ED, [1 << 28 | 8, 5 << 28 | 4101, 0, 0]));
    t.events(&[json!({ "type": 74 })]);
    assert_eq!(client_commands(t.prompt(&select_chain(1, false, json!([trap]))))[3], (0x3ED, [1 << 28 | 269, 0, 0, 0]));
}

#[test]
fn with_several_cards_yes_opens_the_card_list() {
    // After Yes, which card: the card list with "Select effect to activate." (276), with OK (kind 1) so no pick leaves
    // without chaining; a forced chain of one card needs no choice. A client whose connection DLL knows the field's way
    // (`a_chain_chance_is_answered_on_the_field`) never comes here.
    let mut t = with_cards();
    let cards = json!([card_at(0, 8, 0, 4101), card_at(0, 2, 0, 4100)]);
    t.prompt(&select_chain(1, false, cards.clone()));
    let Some(list) = t.dialog_result(1) else { panic!("no card list") };
    assert_eq!(
        client_commands(list),
        [
            (0x3EF, [2, 1, 0, 0]),
            (0x3F1, [0x4B, 0x40, 0, 0]),
            (0x3F2, [100, 101, 0, 0]),
            (0x3F3, [0, 0, 0, 0]),
            (0x3EC, [1, 0, 0, 0]),
            (0x3ED, [1 << 28 | 276, 0, 0, 0]),
            (0x37, [0, 1, 1, 0]),
        ]
    );
    t.pick(0);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 8, "index": 1 }))));
    // No pick: no chain.
    t.prompt(&select_chain(1, false, cards.clone()));
    t.dialog_result(1);
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 8, "index": null }))));
    // Forced, of one card: no choice (of several: `a_forced_chain_of_several_is_clicked_on_the_field`).
    let one = json!([card_at(0, 2, 0, 4100)]);
    assert_eq!(t.prompt(&select_chain(0, true, one)), Prompt::Answer(json!({ "type": 8, "index": 0 })));
}

/// The command map among a prompt's messages: each place's bits, and the other flags.
#[allow(clippy::type_complexity, reason = "the map and the flags, as the client takes them")]
fn lit(p: &Prompt) -> (Vec<(u32, u32)>, Vec<(u8, u8)>) {
    let Prompt::Client(out) = p else { panic!("a client prompt, not {p:?}") };
    let at = out.iter().rposition(|m| m.get("COMIDDATA").is_some()).expect("a command map");
    (command_bits(&out[at..]), command_flags(&out[at..]))
}

const CONFIRM: u32 = 1 << 11;

/// The client's answer to a chain question its Activation Message option shows, from the connection DLL
/// (`tools/mod/chain-field.h`): DLGResult 2, asking for the field.
fn on_field(t: &mut Translator, m: &serde_json::Value) -> Prompt {
    let asked = client_commands(t.prompt(m));
    assert_eq!(asked.last().map(|(id, p)| (*id, p[0], p[3])), Some((0x36, 3, 1)), "the question, marked for the field");
    t.dialog_result(2).expect("the field")
}

#[test]
fn a_chain_chance_is_answered_on_the_field() {
    // The player's call (2026-12-16): no Yes/No and no card list to chain. The Effect dialog's fourth parameter (the game
    // reads three, 0x514C0C) marks a question that fits the field; where the player's Activation Message option shows it
    // (0x4C5560), the connection DLL answers 2. Then each usable card is lit (Confirm, command 4 mode 4), the Ritual
    // banner (kind 14) with no stars names the chain's last link and says how to pass (its count one past its stars, so
    // it never closes itself, 0x4C6D00), and the right-click (other-flag 6) passes.
    let mut t = with_cards();
    t.events(&[json!({ "type": 70, "code": 4200, "cid": 4200, "controller": 1, "location": 4, "sequence": 1,
        "position": 1, "triggering_controller": 1, "triggering_location": 4, "triggering_sequence": 1,
        "description": 0, "chain_size": 1 })]);
    let chain = select_chain(1, false, json!([card_at(0, 8, 2, 4101), card_at(0, 2, 0, 4100)]));
    let out = on_field(&mut t, &chain);
    let (map, flags) = lit(&out);
    assert_eq!(map, [(5 << 8 | 2 << 16, CONFIRM), (0xB << 8, CONFIRM)], "the Set card and the hand's card");
    assert_eq!(flags, [(6, 1)]);
    // One line each: the banner shows two, and the game's own question (text 7) takes both (seen live, 2026-12-17).
    let texts: Vec<_> = server_texts(&out).into_iter().map(|(_, w)| w).collect();
    assert_eq!(texts, ["Chain to \"%s\"?", "Click a lit card to activate it, or right-click to pass."]);
    let commands = commands_any_text(out);
    assert_eq!(
        commands,
        [
            (1014, [1, 0, 0, 0]),
            (0x3EC, [4, 0, 0, 0]),
            (0x3ED, [1 << 28 | SERVER_TEXT, 5 << 28 | 4200, 2 << 28, 1 << 28 | (SERVER_TEXT + 1)]),
            (0x36, [14, 1, 0, 1]),
            (4, [4, 0, 0, 0]),
        ]
    );
    // A click on a card that isn't lit waits on; the Set card comes from its own slot (zone 7, index 0).
    let click = |zone, index| CardCommand { command: 11, player: 0, zone, index };
    assert_eq!(t.command(click(6, 0)), None);
    assert_eq!(t.command(click(7, 0)), Some(Prompt::Answer(json!({ "type": 8, "index": 0 }))));
    // What follows starts with the banner closed and its count cleared.
    let after: Vec<_> = t.events(&[]).iter().map(cmd).collect();
    assert_eq!(after, [(0x2B, [0, 0, 0, 0]), (1014, [0, 0, 0, 0])]);
    // The hand's card, and passing.
    on_field(&mut t, &chain);
    assert_eq!(t.command(click(0xB, 0)), Some(Prompt::Answer(json!({ "type": 8, "index": 1 }))));
    on_field(&mut t, &chain);
    assert_eq!(t.finish(), Some(Prompt::Answer(json!({ "type": 8, "index": null }))));
}

/// A player's report (2026-12-27): a click on the lit Shooting Star Dragon used its "Negate attack", which nothing had
/// said. Each lit card's effect is named under the banner's two lines, before the click.
#[test]
fn the_banner_names_what_each_lit_card_would_do() {
    let mut t = with_cards();
    t.card_names = std::sync::Arc::new([(4100, "Shooting Star Dragon".to_string()), (4101, "Mirror Force".to_string())].into());
    let named = |mut card: serde_json::Value, text: &str, n: u32| { card["description_text"] = json!(text); card["description"] = json!(n); card };
    let words = |out: &Prompt| server_texts(out).last().unwrap().1.clone();
    let star = || named(card_at(0, 2, 0, 4100), "Negate attack", 1);
    // A card whose effect has no text is only lit; the same effect twice is said once.
    let out = on_field(&mut t, &select_chain(1, false, json!([card_at(0, 8, 2, 4101), star(), star()])));
    assert_eq!(words(&out), "Click a lit card to activate it, or right-click to pass.\nShooting Star Dragon: Negate attack");
    // Several, each with its own; at most four lines.
    let many: Vec<_> = (1..=6).map(|n| named(card_at(0, 2, 0, 4100), &format!("Effect {n}"), n)).collect();
    let out = on_field(&mut t, &select_chain(1, false, json!(many)));
    let lines: Vec<String> = words(&out).lines().map(str::to_string).collect();
    assert_eq!(lines[1..], ["Shooting Star Dragon: Effect 1", "Shooting Star Dragon: Effect 2", "Shooting Star Dragon: Effect 3", "… (+3)"]);
}

#[test]
fn a_forced_chain_of_several_is_clicked_on_the_field() {
    // No question to show or hide, so it goes there at once; there is no passing it.
    let mut t = with_cards();
    let out = t.prompt(&select_chain(0, true, json!([card_at(0, 8, 0, 4101), card_at(0, 2, 0, 4100)])));
    assert_eq!(lit(&out).1, []);
    assert_eq!(server_texts(&out)[0].1, "Click the lit card whose effect activates first.");
    assert_eq!(t.finish(), None);
    assert_eq!(t.command(CardCommand { command: 11, player: 0, zone: 0xB, index: 0 }), Some(Prompt::Answer(json!({ "type": 8, "index": 1 }))));
}

#[test]
fn a_graveyard_effect_is_activated_from_its_lit_piles_list() {
    // The player's call (2026-12-28): the usable card jumped to the pile's top at each question and one click activated it
    // unread. The pile stays as it lies, and its click lists the usable cards, even one: hovering it shows its text, the
    // pick activates it. The opponent's Graveyard, with nothing to activate, can still be looked through (See Details, bit
    // 1: no light, 0x50A690).
    let mut t = with_cards();
    let to_grave = |p: u32, from: u32, seq: u32, at: u32, cid: u32| json!({ "type": 50, "cid": cid, "from": loc(p, from, seq, 10), "to": loc(p, 0x10, at, 1) });
    t.events(&[to_grave(0, 2, 0, 0, 4100)]);
    t.events(&[to_grave(0, 2, 0, 1, 4101)]);
    t.events(&[json!({ "type": 50, "cid": 4200, "from": loc(1, 4, 1, 1), "to": loc(1, 0x10, 0, 1) })]);
    let grave = CardCommand { command: 11, player: 0, zone: 0xE, index: 0 };
    let buried = select_chain(1, false, json!([card_at(0, 0x10, 0, 4100)]));
    let out = on_field(&mut t, &buried);
    assert_eq!(lit(&out).0, [(0xE << 8, CONFIRM), (1 | 0xE << 8, 1 << 1)]);
    let shown = client_commands(out);
    assert!(!shown.iter().any(|c| c.0 == 0x18), "the pile as it lies: {shown:?}");
    let list = client_commands(t.command(grave).expect("the list"));
    assert!(list.contains(&(0x3F2, [100, 0, 0, 0])) && list.contains(&(0x3F1, [0x4E, 0, 0, 0])), "{list:?}");
    // Closed with no pick: the field again. Picked: activated, and nothing to put back.
    assert_eq!(lit(&t.dialog_result(0).expect("the field again")).0[0], (0xE << 8, CONFIRM));
    t.command(grave);
    t.pick(0);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 8, "index": 0 }))));
    let after: Vec<_> = t.events(&[]).iter().map(cmd).collect();
    assert!(!after.iter().any(|c| c.0 == 0x18), "{after:?}");
    // Looking through the opponent's Graveyard goes back to the lit cards.
    on_field(&mut t, &buried);
    let Some(view) = t.command(CardCommand { command: 1, player: 1, zone: 0xE, index: 0 }) else { panic!("the view") };
    assert_eq!(client_commands(view).last(), Some(&(0x37, [0, 1, 1, 0])));
    assert_eq!(lit(&t.dialog_result(0).expect("the field again")).0[0], (0xE << 8, CONFIRM));
    // Two usable cards: both listed, newest first.
    on_field(&mut t, &select_chain(1, false, json!([card_at(0, 0x10, 0, 4100), card_at(0, 0x10, 1, 4101)])));
    let list = client_commands(t.command(grave).expect("the list"));
    assert!(list.contains(&(0x3F2, [101, 100, 0, 0])) && list.contains(&(0x3F1, [0x4E, 0x4E, 0, 0])), "{list:?}");
    t.pick(1);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 8, "index": 0 }))));
}

#[test]
fn in_the_main_phase_a_piles_usable_card_stays_in_place_and_is_listed_first() {
    // The connection DLL lights the pile from the command map's bits (2 Special Summon, 3 Activate; usable-lights.h). The
    // card it is for stays where it lies, and Activate Effect or Special Summon lists it, even alone, so its text can be
    // read before anything happens (the player's call, 2026-12-28).
    let mut t = with_cards();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4102 }] })]);
    let to = |at: u32, cid: u32, pile: u32| json!({ "type": 50, "cid": cid, "from": loc(0, 2, 0, 10), "to": loc(0, pile, at, 1) });
    for (at, cid, pile) in [(0, 4100, 0x10), (1, 4101, 0x10), (0, 4102, 0x20)] { t.events(&[to(at, cid, pile)]); }
    let idle = |activates: serde_json::Value, summons: serde_json::Value| json!({ "type": 11, "player": 0, "summons": [], "special_summons": summons,
        "pos_changes": [], "monster_sets": [], "spell_sets": [], "activates": activates, "to_bp": true, "to_ep": true, "shuffle": false });
    let (grave, banished) = (card_at(0, 0x10, 0, 4100), card_at(0, 0x20, 0, 4102));
    for (m, command, zone, row, action) in [
        (idle(json!([grave]), json!([])), 3, 0xE, 100, 5),
        (idle(json!([]), json!([grave])), 2, 0xE, 100, 1),
        (idle(json!([banished]), json!([])), 3, 0xF, 102, 5),
    ] {
        let out = client_commands(t.prompt(&m));
        assert!(!out.iter().any(|c| c.0 == 0x18), "the pile as it lies: {out:?}");
        let click = CardCommand { command, player: 0, zone, index: 0 };
        let Some(list) = t.command(click).map(client_commands) else { panic!("no list for command {command} on zone {zone}: {out:?}") };
        assert!(list.contains(&(0x3F2, [row, 0, 0, 0])), "{list:?}");
        assert!(matches!(t.dialog_result(0), Some(Prompt::Client(_))), "closed: the same question");
        t.command(click);
        t.pick(0);
        assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 1, "action": action, "index": 0 }))));
        assert!(t.events(&[]).is_empty(), "nothing to put back");
    }
}

#[test]
fn a_deck_card_is_listed_before_it_is_activated() {
    // A card nobody sees (an effect that activates from the Deck) lights the Deck; the click shows it, the pick activates.
    let mut t = with_cards();
    on_field(&mut t, &select_chain(1, false, json!([card_at(0, 1, 3, 4105)])));
    let list = client_commands(t.command(CardCommand { command: 11, player: 0, zone: 0xD, index: 0 }).expect("the list"));
    assert!(list.contains(&(0x3F2, [105, 0, 0, 0])) && list.contains(&(0x3F1, [0x4D, 0, 0, 0])), "{list:?}");
    t.pick(0);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 8, "index": 0 }))));
}

#[test]
fn a_card_with_two_effects_to_chain_asks_which() {
    let mut t = with_cards();
    let effect = |text: &str| { let mut c = card_at(0, 4, 2, 4100); c["description"] = json!(1); c["description_text"] = json!(text); c };
    on_field(&mut t, &select_chain(1, false, json!([effect("Draw 1 card"), effect("Destroy 1 card")])));
    let asked = t.command(CardCommand { command: 11, player: 0, zone: 2, index: 0 }).expect("which effect");
    assert_eq!(server_texts(&asked).iter().map(|t| t.1.as_str()).collect::<Vec<_>>(), ["Draw 1 card", "Destroy 1 card"]);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 8, "index": 1 }))));
}

#[test]
fn a_choice_from_the_hand_and_the_deck_never_mixes_them() {
    // Red-Eyes Fusion's materials (a player's screenshot, 2026-12-16): the engine's order put the hand's and the Deck's
    // copies side by side with nothing to tell them apart. The list goes place by place, the hand first, and 0x3F1 says
    // where each card is (Konami's logs: 0xB the hand, 0xD the Deck; 0x40 is ours), which the connection DLL writes over it.
    let mut t = with_cards();
    let select = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1,
        "selects": [card_at(0, 1, 0, 4105), card_at(0, 2, 0, 4100), card_at(0, 1, 1, 4106), card_at(0, 0x10, 0, 4107), card_at(0, 2, 1, 4101)] });
    let out = client_commands(t.prompt(&select));
    let four = |id: u32| out.iter().filter(|c| c.0 == id).flat_map(|c| c.1).take(5).collect::<Vec<_>>();
    assert_eq!(four(0x3F2), [100, 101, 107, 105, 106]);
    assert_eq!(four(0x3F1), [0x4B, 0x4B, 0x4E, 0x4D, 0x4D]);
}

#[test]
fn against_a_player_the_opponents_hidden_cards_carry_no_row() {
    // Against another player the card table (1000) and the moves (0x1A uid | row << 16) give row 0 for the opponent's
    // deck, hand and face-down cards, and a face-down monster gets no field record; a face-up card shows its row.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, table) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    // After the usable zones (1006), the table entries.
    assert_eq!(cmd(&table[0]).0, 1006);
    assert_eq!(cmd(&table[11]), (1000, [11, 0, 0, 1 | 0xD << 8]));
    assert_eq!(cmd(&table[1]), (1000, [1, 100, 4100, 0xD << 8]));
    let drawn: Vec<_> = t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }, { "cid": 4201 }] })]).iter().map(cmd).collect();
    assert!(drawn.iter().all(|(id, p)| *id != 1000 || p[1] == 0), "{drawn:?}");
    assert!(drawn.iter().all(|(id, p)| *id != 0x1A || p[0] >> 16 == 0), "{drawn:?}");
    let summon = |position| json!({ "type": 50, "cid": 4200,
        "from": { "controller": 1, "location": 2, "sequence": 0, "position": 10 },
        "to": { "controller": 1, "location": 4, "sequence": 1, "position": position } });
    let face_up: Vec<_> = t.events(&[summon(1)]).iter().map(cmd).collect();
    assert_eq!(face_up[0], (1000, [11, 200, 4200, 1 | 1 << 8]));
    assert!(face_up.iter().any(|(id, _)| *id == 0x3EB), "the field record");
    let set = json!({ "type": 50, "cid": 4201,
        "from": { "controller": 1, "location": 2, "sequence": 0, "position": 10 },
        "to": { "controller": 1, "location": 4, "sequence": 2, "position": 8 } });
    let face_down: Vec<_> = t.events(&[set]).iter().map(cmd).collect();
    // The Set's announcement carries no id for a card the client doesn't see; the Set effect follows the move.
    assert_eq!(face_down[0], (0x48, [1, 0, 0, 0]));
    assert_eq!(face_down[1], (1000, [12, 0, 0, 1 | 2 << 8]));
    assert_eq!(face_down.last(), Some(&(0x1E, [1, 2, 1, 0])));
    assert!(!face_down.iter().any(|(id, _)| *id == 0x3EB), "no field record");
}

#[test]
fn a_list_with_the_opponents_hidden_card_shows_card_backs() {
    // The list draws a card's image from its row's id ("%4d_%d", getCardInfo 0x4C78A0), so a hidden card's row 0 drew
    // nothing and couldn't be clicked (live: Mystical Space Typhoon couldn't target a Set card). Kind 4 (0x4C7A13)
    // draws data/mini/0000.png, the card back, where the card table's flag is clear at the banished place of the same
    // index on the side `client != the list's player`, so the list's player is the CPU (1) and the table gets an entry
    // per card there, the flag (command 1000's uid top byte) set for the cards shown. It needs no pick, so a forced
    // choice closed with nothing picked asks again.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }, { "cid": 4201 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4200, "from": loc(1, 2, 0, 10), "to": loc(1, 8, 0, 10) })]);
    t.events(&[json!({ "type": 50, "cid": 4201, "from": loc(1, 2, 0, 10), "to": loc(1, 8, 1, 5) })]);
    let target = |cancel: bool| json!({ "type": 15, "player": 0, "can_cancel": cancel, "min": 1, "max": 1,
        "selects": [json!({ "code": 4200, "cid": 4200, "controller": 1, "location": 8, "sequence": 0, "position": 10 }),
            card_at(1, 8, 1, 4201)] });
    // One target on the field is picked there (#91); the right-click gives the list.
    t.prompt(&target(false));
    let out = client_commands(t.list_instead().expect("the list"));
    // The list follows the field: the opponent's zone 1 is left of their zone 0 on the player's screen, so the face-up
    // card comes first. The entries at the opponent's banished places 0 and 1 (place 1 | 0xF << 8 | index << 16): the
    // face-up card's with the flag and its row, the Set card's clear.
    assert_eq!(out[0], (1000, [0xF0_0000 | 1 << 24, 201, 4201, 1 | 0xF << 8]), "{out:?}");
    assert_eq!(out[1], (1000, [0xF0_0001, 0, 0, 1 | 0xF << 8 | 1 << 16]), "{out:?}");
    assert!(out.contains(&(0x3F2, [201, 0, 0, 0])), "{out:?}");
    assert_eq!(out.last(), Some(&(0x37, [1, 4, 0, 0])), "{out:?}");
    // Even a choice the player could back out of: the card is reachable only this way.
    t.prompt(&target(true));
    assert_eq!(client_commands(t.list_instead().expect("the list")).last().map(|&(id, p)| (id, p[1])), Some((0x37, 4)));
    // Closed with nothing picked (a right-click), a forced choice is asked again; picking answers it.
    t.prompt(&target(false));
    t.list_instead();
    // Closed with nothing picked, the choice is asked again, on the field first; the right-click gives the list again.
    let again = client_commands(t.dialog_result(0).expect("asked again"));
    assert_eq!(again.last(), Some(&(4, [4, 0, 0, 0])));
    let again = client_commands(t.list_instead().expect("the list"));
    assert_eq!(again.last().map(|&(id, p)| (id, p[1])), Some((0x37, 4)));
    // The list's second card, the Set one, is the engine's first.
    t.pick(1);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 5, "indicies": [0] }))));
    // The banished entries the list borrowed go back before anything else (none are banished here, so none).
    assert!(t.events(&[]).is_empty());
    // All cards shown: the usual kind, and no entries.
    let face_up = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1, "selects": [card_at(1, 8, 1, 4201)] });
    let out = listed(&mut t, &face_up);
    assert_eq!(out.last(), Some(&(0x37, [0, 0x27, 0, 0])));
    assert!(!out.iter().any(|(id, _)| *id == 1000));
}

#[test]
fn a_choice_of_several_cards_with_a_set_one_shows_card_backs_too() {
    // Brionac, Dragon of the Ice Barrier (#90): "return 2 cards" listed the opponent's Set cards with row 0 in the
    // must-pick-all kind (6), so they were blank and couldn't be clicked. A hidden card opens the card-back kind (4)
    // whatever the count, its max the picks needed; closed with fewer than those, a forced choice is asked again.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }, { "cid": 4201 }, { "cid": 4202 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4200, "from": loc(1, 2, 0, 10), "to": loc(1, 8, 0, 10) })]);
    t.events(&[json!({ "type": 50, "cid": 4201, "from": loc(1, 2, 0, 10), "to": loc(1, 8, 1, 5) })]);
    t.events(&[json!({ "type": 50, "cid": 4202, "from": loc(1, 2, 0, 10), "to": loc(1, 8, 2, 10) })]);
    let target = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 2, "max": 2,
        "selects": [json!({ "code": 4200, "cid": 4200, "controller": 1, "location": 8, "sequence": 0, "position": 10 }),
            card_at(1, 8, 1, 4201),
            json!({ "code": 4202, "cid": 4202, "controller": 1, "location": 8, "sequence": 2, "position": 10 })] });
    let out = listed(&mut t, &target);
    assert_eq!(out.last(), Some(&(0x37, [1, 4, 1, 0])), "the card-back kind with the count's message: {out:?}");
    let begin = out.iter().find(|(id, _)| *id == 0x3EF).expect("the list");
    assert_eq!(begin.1[..2], [3, 2], "three cards, two picks: {out:?}");
    // One pick of two: asked again (on the field, the right-click giving the list), not answered by the CPU's default.
    t.pick(0);
    let again = client_commands(t.dialog_result(1).expect("asked again"));
    assert_eq!(again.last(), Some(&(4, [4, 0, 0, 0])));
    let again = client_commands(t.list_instead().expect("the list"));
    assert_eq!(again.last().map(|&(id, p)| (id, p[1])), Some((0x37, 4)));
    // Two picks answer it: the list's first (the opponent's zone 2, mirrored) and second (zone 1, the Set card).
    t.pick(0);
    t.pick(1);
    assert_eq!(t.dialog_result(2), Some(Prompt::Answer(json!({ "type": 5, "indicies": [2, 1] }))));
}

#[test]
fn an_effects_one_target_is_picked_on_the_field() {
    // #91: Mystical Space Typhoon's list showed two of the opponent's Set cards as two backs, hard to tell apart. One
    // target among cards on the field is picked there, as the original's attack targets were (#51): Confirm (bit 11)
    // on each candidate in the command map (Spells/Traps keyed at zone 5, their slot), the field's right-click (other
    // flag 6), command 4 in the main mode, and a chat line saying what to pick. A click on a candidate answers with its
    // index, at the place the client sends it (zone 5 + slot, index 0); any other click waits on.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    t.set_hints(true);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }, { "cid": 4201 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4200, "from": loc(1, 2, 0, 10), "to": loc(1, 8, 0, 10) })]);
    t.events(&[json!({ "type": 50, "cid": 4201, "from": loc(1, 2, 0, 10), "to": loc(1, 8, 3, 10) })]);
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 502 })]);
    let target = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1,
        "selects": [card_at(1, 8, 0, 4200), card_at(1, 8, 3, 4201)] });
    let Prompt::Client(raw) = t.prompt(&target) else { panic!("the field") };
    let out = client_commands(Prompt::Client(raw.clone()));
    assert_eq!(out.last(), Some(&(4, [4, 0, 0, 0])), "{out:?}");
    let bits = command_bits(&raw);
    assert_eq!(bits, [(1 | 5 << 8, 1 << 11), (1 | 5 << 8 | 3 << 16, 1 << 11)], "{bits:?}");
    assert_eq!(t.take_notes(), ["Click the card on the field."]);
    let other = CardCommand { command: 2, player: 1, zone: 8, index: 0 };
    assert_eq!(t.command(other), None, "not Confirm: waits");
    let click = CardCommand { command: 11, player: 1, zone: 8, index: 0 };
    assert_eq!(t.command(click), Some(Prompt::Answer(json!({ "type": 5, "indicies": [1] }))));
    // Several picks: each clicked (it glows), the last one answers.
    let two = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 2, "max": 2,
        "selects": [card_at(1, 8, 0, 4200), card_at(1, 8, 3, 4201)] });
    assert_eq!(client_commands(t.prompt(&two)).last(), Some(&(4, [4, 0, 0, 0])));
    assert_eq!(t.take_notes().last().map(String::as_str), Some("Click 2 of the lit cards (click one again to take it back)."));
    let first = t.command(CardCommand { command: 11, player: 1, zone: 5, index: 0 });
    assert!(matches!(first, Some(Prompt::Client(_))), "waits for the second: {first:?}");
    let first = client_commands(first.unwrap());
    assert!(matches!(first[0], (0x2A, [1, 5, uid, 0]) if uid != 0), "the pick glows: {first:?}");
    assert_eq!(t.command(click), Some(Prompt::Answer(json!({ "type": 5, "indicies": [0, 1] }))));
}

#[test]
fn the_right_click_finishes_or_cancels_a_pick_on_the_field_and_opens_no_list() {
    // 2026-12-11 (the player's call): the right-click opened the card list, which only undid the clicks. It now finishes
    // a choice of "up to" with the picks so far, backs out of a cancellable one with nothing picked, and is left out of
    // the command map (other flag 6) where it would do neither.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    t.set_hints(true);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }, { "cid": 4201 }, { "cid": 4202 }] })]);
    for (cid, seq) in [(4200, 0), (4201, 3), (4202, 4)] {
        t.events(&[json!({ "type": 50, "cid": cid, "from": loc(1, 2, 0, 10), "to": loc(1, 8, seq, 10) })]);
    }
    let selects = json!([card_at(1, 8, 0, 4200), card_at(1, 8, 3, 4201), card_at(1, 8, 4, 4202)]);
    let flags = |out: &[Message]| command_flags(out).contains(&(6, 1));
    // One target, cancellable: the right-click backs out.
    let one = json!({ "type": 15, "player": 0, "can_cancel": true, "min": 1, "max": 1, "selects": selects });
    let Prompt::Client(out) = t.prompt(&one) else { panic!("the field") };
    assert!(flags(&out), "the right-click is on");
    assert_eq!(t.take_notes(), ["Click the card on the field (right-click to cancel)."]);
    assert_eq!(t.finish(), Some(Prompt::Answer(json!({ "type": 5, "indicies": null }))));
    // One target, forced: no right-click, and a stray one does nothing.
    let forced = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1, "selects": selects });
    let Prompt::Client(out) = t.prompt(&forced) else { panic!("the field") };
    assert!(!flags(&out), "no right-click");
    assert_eq!(t.finish(), None);
    // Up to 3: one picked, the right-click finishes with it; with none, it cancels.
    let up_to = json!({ "type": 15, "player": 0, "can_cancel": true, "min": 1, "max": 3, "selects": selects });
    let Prompt::Client(out) = t.prompt(&up_to) else { panic!("the field") };
    assert!(flags(&out));
    assert_eq!(t.take_notes().last().map(String::as_str),
        Some("Click up to 3 of the lit cards (click one again to take it back; right-click to finish, or with none picked to cancel)."));
    assert_eq!(t.unreachable_answers(), Vec::<String>::new());
    assert!(matches!(t.command(CardCommand { command: 11, player: 1, zone: 8, index: 0 }), Some(Prompt::Client(_))));
    assert_eq!(t.finish(), Some(Prompt::Answer(json!({ "type": 5, "indicies": [1] }))));
    t.prompt(&up_to);
    assert_eq!(t.finish(), Some(Prompt::Answer(json!({ "type": 5, "indicies": null }))));
    // Exactly 2, forced: no right-click.
    let two = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 2, "max": 2, "selects": selects });
    let Prompt::Client(out) = t.prompt(&two) else { panic!("the field") };
    assert!(!flags(&out));
    assert_eq!(t.finish(), None);
}

#[test]
fn a_mixed_list_gives_the_opponents_banished_entries_back() {
    // The list borrows the opponent's banished places 0.. for its flags; once it closes the real entries (uid, row,
    // the open flag) are sent before anything else.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }, { "cid": 4201 }, { "cid": 4202 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4200, "from": loc(1, 2, 0, 10), "to": loc(1, 32, 0, 1) })]);
    t.events(&[json!({ "type": 50, "cid": 4201, "from": loc(1, 2, 0, 10), "to": loc(1, 8, 0, 10) })]);
    let target = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1,
        "selects": [json!({ "code": 4201, "cid": 4201, "controller": 1, "location": 8, "sequence": 0, "position": 10 }),
            card_at(1, 8, 1, 4202)] });
    t.prompt(&target);
    t.list_instead();
    t.pick(0);
    assert!(matches!(t.dialog_result(1), Some(Prompt::Answer(_))));
    let back: Vec<_> = t.events(&[]).iter().map(cmd).collect();
    // Uid 11 is the CPU's first deck card (cid 4200), row 200, banished face up at index 0.
    assert_eq!(back, [(1000, [11 | 1 << 24, 200, 4200, 1 | 0xF << 8])]);
}

/// A chain chance's level: the Effect dialog's param3.
fn chain_level(t: &mut Translator, m: serde_json::Value) -> u32 {
    client_commands(t.prompt(&m)).last().map(|&(_, p)| p[2]).expect("the question")
}

#[test]
fn a_chain_chance_says_how_much_it_matters() {
    // The Effect dialog decides by its level and the player's Activation Message option (duelOption invoke_conf,
    // 0x4C5560; the DUEL OPTIONS screen): level 4+ always shows; Manual (0) shows all unless the right mouse button is
    // held; Semi Auto Cancel (1, the default) answers No by itself below level 2 ("low priority"); Auto Cancel (2) only
    // shows while the left button is held. Unshown, it answers DLGResult 0 at once (0x4C5120). The levels sent, as
    // EDOPro's own client stops (duelclient.cpp, MSG_SELECT_CHAIN: a card counted in spe_count): 3 when a card could
    // respond (a summon, an attack, damage, a chain in progress, a phase's triggers...), 1 only in a free-chain window
    // (the Main Phase's end, the Battle Step and its end), 0 when no card fits the timing (spe_count 0).
    let mut t = with_cards();
    let trap = json!([card_at(0, 8, 0, 4101)]);
    let at = |spe: u32, timing: u32, other: u32| {
        json!({ "type": 16, "player": 0, "spe_count": spe, "forced": false, "hint_timing": timing, "hint_timing_other": other,
            "selects": trap.clone() })
    };
    assert_eq!(chain_level(&mut t, at(0, 0x20, 0)), 0, "nothing fits: Manual only");
    t.dialog_result(0);
    t.events(&[json!({ "type": 2, "hint_type": 1, "player": 0, "hint": 23 })]);
    assert_eq!(chain_level(&mut t, at(1, 0x4, 0)), 1, "the Main Phase's end: Semi answers No");
    t.dialog_result(0);
    assert_eq!(chain_level(&mut t, at(1, 0, 0x1000)), 3, "the opponent's attack");
    t.dialog_result(0);
    assert_eq!(chain_level(&mut t, at(1, 0x40, 0)), 3, "a summon");
    t.dialog_result(0);
    t.events(&[json!({ "type": 70, "code": 4200, "cid": 4200, "controller": 1, "location": 4, "sequence": 1, "position": 1,
        "description": 0, "chain_size": 1 })]);
    assert_eq!(chain_level(&mut t, at(1, 0, 0)), 3, "a chain in progress");
}

#[test]
fn a_phase_window_that_may_hold_an_optional_trigger_shows_by_default() {
    // #53: Stardust Dragon negated in the opponent's turn may come back "during the End Phase" (an optional trigger in
    // the Graveyard). With a Set card that could also be activated, the core asks with MSG_SELECT_CHAIN after MSG_HINT
    // HINT_EVENT 26 (its PhaseEvent window), counting the trigger in spe_count. At level 1 the default Semi Auto Cancel
    // answered No for the player, and Stardust stayed in the Graveyard (the reporter's packets: Effect dialog level 1,
    // DLGResult 0 a second later). A phase's own window now shows, to both players; only the free-chain windows keep
    // level 1.
    let mut t = with_cards();
    let cards = json!([card_at(0, 16, 0, 4101), card_at(0, 8, 0, 4102)]);
    let end_phase = json!({ "type": 16, "player": 0, "spe_count": 1, "forced": false, "hint_timing": 0, "hint_timing_other": 0x20,
        "selects": cards });
    let window = |hint: u32, player: u32| json!({ "type": 2, "hint_type": 1, "player": player, "hint": hint });
    t.events(&[window(26, 0)]);
    assert_eq!(chain_level(&mut t, end_phase.clone()), 3, "the End Phase's own window shows");
    t.dialog_result(0);
    t.events(&[window(23, 0)]);
    assert_eq!(chain_level(&mut t, end_phase.clone()), 1, "Main Phase end (23) has no phase triggers");
    t.dialog_result(0);
    t.events(&[window(26, 1)]);
    assert_eq!(chain_level(&mut t, end_phase), 3, "the core marks a phase's window for one player and asks both");
}

#[test]
fn the_window_after_a_chain_resolves_shows_what_it_made_possible() {
    // A player's report (2026-11-22): Junk Synchron brought Glow-Up Bulb back from the Graveyard, and Doppelwarrior's
    // "When a monster(s) is Special Summoned from your GY: You can Special Summon this card from your hand" was never
    // offered. The core offers it right after the chain resolves (MSG_CHAIN_END, then MSG_SELECT_CHAIN at the quiet
    // TIMING_CHAIN_END, 0x8000, the effect counted in spe_count): at level 1 the default Activation Message answered No for
    // the player. A chance right after a chain now shows; one with nothing counted, or at another quiet moment, doesn't.
    let mut t = with_cards();
    let doppel = json!([card_at(0, 2, 0, 4101)]);
    let after_chain = |spe: u32| json!({ "type": 16, "player": 0, "spe_count": spe, "forced": false, "hint_timing": 0x8000,
        "hint_timing_other": 0x8000, "selects": doppel });
    t.events(&[json!({ "type": 74 })]);
    assert_eq!(chain_level(&mut t, after_chain(1)), 3, "the chance right after the chain shows");
    t.dialog_result(0);
    t.events(&[json!({ "type": 2, "hint_type": 1, "player": 0, "hint": 24 })]);
    assert_eq!(chain_level(&mut t, after_chain(1)), 1, "a later chance in a free-chain window (the Battle Step)");
    t.dialog_result(0);
    t.events(&[json!({ "type": 74 })]);
    assert_eq!(chain_level(&mut t, after_chain(0)), 0, "nothing counted: nothing worth asking");
}

#[test]
fn only_a_free_chain_window_is_left_to_the_default_option() {
    // The class #105 belongs to: a chance the core sends with no timing and no chain (the window to negate a summon, a
    // monster destroyed by battle at the Damage Step's end for Time Machine or Rope of Life, the turn's start) went at
    // level 1, which the default Semi Auto Cancel answers No to. EDOPro's own client stops at every chance with something
    // counted in spe_count; the game's phase level is kept for the windows that hold only free-chain cards timed to
    // them: the Main Phase's end (23), the Battle Step (24) and its end (29).
    let mut t = with_cards();
    let trap = json!([card_at(0, 8, 0, 4101)]);
    let quiet = |spe: u32| json!({ "type": 16, "player": 0, "spe_count": spe, "forced": false, "hint_timing": 0,
        "hint_timing_other": 0, "selects": trap.clone() });
    let window = |hint: u32, player: u32| json!({ "type": 2, "hint_type": 1, "player": player, "hint": hint });
    for (hint, level) in [(44, 3), (40, 3), (27, 3), (41, 3), (23, 1), (24, 1), (29, 1)] {
        t.events(&[window(hint, 0)]);
        assert_eq!(chain_level(&mut t, quiet(1)), level, "window {hint}");
        t.dialog_result(0);
    }
    assert_eq!(chain_level(&mut t, quiet(1)), 3, "a quiet chance the core marked no window for");
    t.dialog_result(0);
    t.events(&[window(24, 0)]);
    assert_eq!(chain_level(&mut t, quiet(0)), 0, "nothing counted: nothing worth asking");
    t.dialog_result(0);
    // The Battle Step's mark is for both players, and the turn player is asked first: the opponent's prompt in between
    // doesn't use up the client's.
    t.events(&[window(24, 0), window(24, 1)]);
    let opponents = json!({ "type": 16, "player": 1, "spe_count": 0, "forced": false, "hint_timing": 0,
        "hint_timing_other": 0, "selects": [] });
    t.prompt(&opponents);
    assert_eq!(chain_level(&mut t, quiet(1)), 1, "the client's own chance in the Battle Step");
}

#[test]
fn in_an_npc_duel_the_npcs_own_prompts_leave_the_players_chance_alone() {
    // An NPC duel reads every prompt through the player's translator, the NPC's too (duel.rs). After a chain resolves on
    // the NPC's turn, the core asks the turn player first (processor.cpp, QuickEffect): the NPC's chance (or its trigger)
    // came before the player's and used up the mark, so Doppelwarrior's offer went at the phase level, which the
    // default Activation Message answers No to. A mark is for the player's own next prompt.
    let mut t = with_cards();
    let doppel = json!([card_at(0, 2, 0, 4101)]);
    let quiet = json!({ "type": 16, "player": 0, "spe_count": 1, "forced": false, "hint_timing": 0x8000,
        "hint_timing_other": 0x8000, "selects": doppel });
    let npcs = json!({ "type": 16, "player": 1, "spe_count": 0, "forced": false, "hint_timing": 0x8000,
        "hint_timing_other": 0x8000, "selects": [card_at(1, 4, 1, 4200)] });
    // The Main Phase's end marks the window a free-chain one; the chain after it marks the next chance as its aftermath.
    t.events(&[json!({ "type": 2, "hint_type": 1, "player": 0, "hint": 23 }), json!({ "type": 74 })]);
    assert!(matches!(t.prompt(&npcs), Prompt::Answer(_)), "the NPC's chance is the NPC's");
    assert_eq!(chain_level(&mut t, quiet.clone()), 3, "the player's chance right after the chain shows");
    t.dialog_result(0);
    t.events(&[json!({ "type": 2, "hint_type": 1, "player": 0, "hint": 23 })]);
    assert!(matches!(t.prompt(&npcs), Prompt::Answer(_)));
    assert_eq!(chain_level(&mut t, quiet), 1, "the free-chain mark too waits for the player's prompt");
}

#[test]
fn a_player_who_asks_to_stop_gets_the_next_chance_even_with_nothing_to_activate() {
    // EDOPro's "always chain" (duelclient.cpp, MSG_SELECT_CHAIN: system strings 201 "No card or effect can be activated
    // right now." and 202 "Check the field?"), on request only: the connection DLL sends duelRequestName 0x7A17 when the
    // player holds the left button or clicks repeatedly while the duel plays (tools/mod/chain-stop.h). The next chance
    // asks always: an empty one as a Yes/No (which no Activation Message option hides) with the piles clickable under
    // it, No going on; one with cards at level 4. Never sent without the request. Yes is EDOPro's look at the field: the
    // question closes and the duel stays paused with only the piles clickable and the field's right-click (the command
    // map's other flag 6, duelRequestName 5), which asks the question again, so only No goes on.
    use yo3_server::duel::ClientRequest;
    let mut t = with_cards();
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4201 }] }),
        json!({ "type": 50, "cid": 4201, "from": { "controller": 1, "location": 2, "sequence": 0, "position": 10 },
            "to": { "controller": 0, "location": 16, "sequence": 0, "position": 1 } })]);
    let empty = json!({ "type": 16, "player": 0, "spe_count": 0, "forced": false, "hint_timing": 0, "hint_timing_other": 0,
        "selects": [] });
    let passed = match t.prompt(&empty) { Prompt::Answer(a) => a, other => panic!("an empty chance is answered: {other:?}") };
    let stop = Message::reply(0x200C).with("duelRequestName", Value::U32(0x7A17));
    let Some(request) = ClientRequest::of(&stop) else { panic!("0x7A17 is the stop request") };
    assert!(t.request(request).is_none(), "the request itself sends nothing");
    let asked = t.prompt(&empty);
    let texts: Vec<String> = server_texts(&asked).into_iter().map(|(_, text)| text).collect();
    assert_eq!(texts, ["No card or effect can be activated right now.", "Check the field?"]);
    let commands = client_commands(asked);
    assert_eq!(commands.last().map(|&(id, p)| (id, p[0])), Some((0x36, 2)), "a Yes/No question: {commands:?}");
    assert_eq!(commands.first().map(|&(id, p)| (id, p[0])), Some((4, 2)), "the piles can be clicked under it (the input wait after their command map): {commands:?}");
    assert_eq!(server_texts(&t.prompt(&empty)).len(), 2, "a pile's view closing asks again: the question again");
    let Some(Prompt::Client(look)) = t.dialog_result(1) else { panic!("Yes: a look at the field") };
    assert!(server_texts(&Prompt::Client(look.clone())).iter().all(|(_, text)| !text.contains("Check the field")), "no question");
    let commands = client_commands(Prompt::Client(look.clone()));
    assert!(!commands.iter().any(|&(id, _)| id == 0x36), "no dialog while looking: {commands:?}");
    assert_eq!(commands.last().map(|&(id, p)| (id, p[0])), Some((4, 2)), "the duel waits on the player: {commands:?}");
    assert!(command_bits(&look).contains(&(0xE << 8, 1 << 1)), "the player's Graveyard can be looked through");
    assert_eq!(command_flags(&look), [(6, 1)], "the field's right-click is on");
    // A pile's view opened while looking closes back to the look, not the question.
    let Some(Prompt::Client(_)) = t.command(CardCommand { command: 11, player: 0, zone: 0xE, index: 0 }) else { panic!("the pile's view") };
    let Some(Prompt::Client(back)) = t.dialog_result(0) else { panic!("closed: the look again") };
    assert!(!client_commands(Prompt::Client(back)).iter().any(|&(id, _)| id == 0x36), "still looking, no question");
    // The right-click: the question again; No goes on.
    let Some(again) = t.request(ClientRequest::RightClick) else { panic!("the right-click asks again") };
    assert_eq!(server_texts(&again).len(), 2, "the question again: {again:?}");
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(passed.clone())), "No goes on");
    assert_eq!(t.request(ClientRequest::RightClick), None, "a right-click with no look does nothing");
    assert_eq!(t.prompt(&empty), Prompt::Answer(passed), "one stop per request");
    // A stop that comes while a question is up waits for the next chance: that question was asked before it.
    let card = json!({ "type": 16, "player": 0, "spe_count": 1, "forced": false, "hint_timing": 0x40, "hint_timing_other": 0,
        "selects": [card_at(0, 8, 0, 4101)] });
    assert_eq!(chain_level(&mut t, card), 3);
    t.request(ClientRequest::of(&stop).unwrap());
    t.dialog_result(0);
    let unfit = json!({ "type": 16, "player": 0, "spe_count": 0, "forced": false, "hint_timing": 0, "hint_timing_other": 0,
        "selects": [card_at(0, 8, 0, 4101)] });
    assert_eq!(chain_level(&mut t, unfit.clone()), 4, "a chance with a card, at the level that always shows");
    assert_eq!(chain_level(&mut t, unfit.clone()), 4, "asked again (a pile's view closed): still");
    t.dialog_result(0);
    assert_eq!(chain_level(&mut t, unfit), 0, "answered: the stop is used up");
}

#[test]
fn in_an_npc_duel_the_opponents_turn_waits_for_the_screen_at_an_empty_chance() {
    // An NPC duel's server plays the whole NPC turn ahead of the client's animations, answering the player's empty chances
    // itself: three clicks during the NPC's turn (the stop, 0x7A17) reached it after the turn was played, and stopped only
    // after the player's own next move. Paced (`pacing`), the player's empty chance in the opponent's turn ends the batch
    // with a pause marker, engine command 0x5F3 {seq}, which the connection DLL answers with duelRequestName 0x7A18 {seq}
    // once the screen has caught up (tools/mod/duel-observer.h); then the chance passes. A stop that comes meanwhile turns
    // that very chance into the question. In the player's own turn, and unpaced (a table, the duel check), nothing changes.
    use yo3_server::duel::ClientRequest;
    let mut t = with_cards();
    let empty = json!({ "type": 16, "player": 0, "spe_count": 0, "forced": false, "hint_timing": 0, "hint_timing_other": 0,
        "selects": [] });
    let passed = match t.prompt(&empty) { Prompt::Answer(a) => a, other => panic!("unpaced: answered: {other:?}") };
    t.pacing(true);
    assert_eq!(t.prompt(&empty), Prompt::Answer(passed.clone()), "the player's own turn: no pause");
    t.events(&[json!({ "type": 40, "player": 1 })]);
    let pause = |p: Prompt| -> u32 {
        let commands = client_commands(p);
        assert_eq!(commands.len(), 1, "the pause marker alone: {commands:?}");
        assert_eq!(commands[0].0, 0x5F3, "{commands:?}");
        commands[0].1[0]
    };
    let request = |name: u32, seq: Option<u32>| {
        let m = Message::reply(0x200C).with("duelRequestName", Value::U32(name));
        let m = match seq { Some(seq) => m.with("seq", Value::U32(seq)), None => m };
        ClientRequest::of(&m).expect("a request the server reads")
    };
    let first = pause(t.prompt(&empty));
    let answer = ClientRequest::of(&Message::reply(0x200C).with("duelRequestName", Value::U32(4)).with("DLGResult", Value::U32(1))).unwrap();
    assert!(t.request(answer).is_none(), "a dialog's answer during a pause (no dialog is open) is ignored");
    assert!(t.request(request(0x7A18, Some(first + 1))).is_none(), "another pause's answer: still waiting");
    assert_eq!(t.request(request(0x7A18, Some(first))), Some(Prompt::Answer(passed.clone())), "caught up: the chance passes");
    let second = pause(t.prompt(&empty));
    assert_ne!(second, first, "each pause its own number");
    let asked = t.request(request(0x7A17, None)).expect("the stop during the pause asks at once");
    assert_eq!(server_texts(&asked).len(), 2, "the question, at this very chance");
    assert!(t.request(request(0x7A18, Some(second))).is_none(), "the pause's late answer changes nothing");
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(passed.clone())), "No goes on");
    let third = pause(t.prompt(&empty));
    assert_eq!(t.resume(third), Some(Prompt::Answer(passed)), "the server's own timeout resumes it too");
    assert_eq!(t.resume(third), None, "once");
}

#[test]
fn the_cores_chain_windows_are_all_classified() {
    // A census of the core's own source, like ENGINE_MESSAGES for its message types: every window it marks with MSG_HINT
    // HINT_EVENT (processor.cpp) has a row in CHAIN_WINDOWS, and the Phase rows are exactly the values its PhaseEvent
    // sends, the windows whose chain question holds optional triggers (#53). A new or moved window in an engine update
    // fails here until it is classified. Skipped unless engine/fetch.sh has run.
    use yo3_server::translate::{CHAIN_WINDOWS, ChainWindow};
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/vendor/ygopro-core/processor.cpp");
    let Ok(source) = std::fs::read_to_string(&path) else { return };
    let lines: Vec<&str> = source.lines().collect();
    let value = |line: &str| line.trim().strip_prefix("message->write<uint64_t>(")?.strip_suffix(");")?.parse::<u64>().ok();
    let (mut sent, mut phase) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    let mut in_phase_event = false;
    for (i, line) in lines.iter().enumerate() {
        if line.starts_with("bool field::process(") {
            in_phase_event = line.contains("Processors::PhaseEvent&");
        }
        if !line.contains("write<uint8_t>(HINT_EVENT)") {
            continue;
        }
        // The value follows the player; PhaseEvent picks it in an if/else by phase.
        for next in lines.iter().skip(i + 1).take(12).take_while(|l| !l.contains("HINT_EVENT")) {
            if let Some(v) = value(next) {
                sent.insert(v);
                if in_phase_event {
                    phase.insert(v);
                }
            }
        }
    }
    assert!(!phase.is_empty(), "no PhaseEvent window found in {}", path.display());
    let known: std::collections::BTreeSet<u64> = CHAIN_WINDOWS.iter().map(|(h, _, _)| *h).collect();
    let classified_phase: std::collections::BTreeSet<u64> =
        CHAIN_WINDOWS.iter().filter(|(_, _, w)| *w == ChainWindow::Phase).map(|(h, _, _)| *h).collect();
    assert_eq!(sent, known, "the core's HINT_EVENT windows and CHAIN_WINDOWS differ");
    assert_eq!(phase, classified_phase, "the PhaseEvent windows and CHAIN_WINDOWS' Phase rows differ");
}

/// The cards' place words of the 0x1C commands among `out`.
fn flips(out: &[Message]) -> Vec<u32> {
    out.iter().map(cmd).filter(|(id, _)| *id == 0x1C).map(|(_, p)| p[0]).collect()
}

#[test]
fn a_position_change_turns_the_card_in_place() {
    // MSG_POS_CHANGE (53) {controller, location, sequence, position}: command 0x1C (CardFlipTurn, DuelCardManager
    // 0x4FF000; the 28th view type in Konami's engine vocabulary) {the place as moves give it, with face up bit 14 and
    // defense bit 15}, which sets the field card's state (+0x82) and redraws it. Here the CPU's monster in zone 1
    // goes to face-up defense (position 4).
    let mut t = with_cards();
    let change = json!({ "type": 53, "code": 4200, "cid": 4200, "controller": 1, "location": 4, "sequence": 1,
        "prev_position": 1, "position": 4 });
    assert_eq!(flips(&t.events(&[change])), [1 | 1 << 1 | 1 << 14 | 1 << 15]);
}

#[test]
fn a_flipped_card_of_the_opponent_shows_its_row_first() {
    // Against a player, the opponent's face-down card has row 0 on the client; flipping it face-up in place sends its
    // table entry (1000) with the real row and its field record before the flip. A flip summon (64) is the same.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4200,
        "from": { "controller": 1, "location": 2, "sequence": 0, "position": 10 },
        "to": { "controller": 1, "location": 4, "sequence": 2, "position": 8 } })]);
    let flip = json!({ "type": 64, "code": 4200, "cid": 4200, "controller": 1, "location": 4, "sequence": 2, "position": 1 });
    let out: Vec<_> = t.events(&[flip]).iter().map(cmd).collect();
    assert_eq!(out.first(), Some(&(1000, [11, 200, 4200, 1 | 2 << 8])), "{out:?}");
    assert!(out.iter().any(|(id, _)| *id == 0x3EB), "its field record");
    // A Flip Summon as Konami's logs show it (7 of them): the summon line with kind 4, the flip, then RunSummon with 1
    // (DuelScene 0x514290 reads only the place and the uid: the summon effect at the card).
    let at = |c: u32| out.iter().position(|(id, _)| *id == c).unwrap_or_else(|| panic!("{c:#x} in {out:?}"));
    assert_eq!(out[at(0x44)], (0x44, [1, 0x8000 | 11, 4, 0]));
    assert_eq!(out[at(0x1C)], (0x1C, [1 | 2 << 1 | 1 << 14, 0, 0, 0]));
    assert!(at(0x44) < at(0x1C) && at(0x1C) < at(0x38));
    assert_eq!(out.last(), Some(&(0x38, [1 | 2 << 1 | 1 << 14, 11, 1, 0])));
}

#[test]
fn the_opponents_activated_set_card_shows_its_face() {
    // The field card object takes its face from a move (CardMove's uid | row << 16); a flip only turns the object over
    // (+0x82), and a Spell/Trap has no field record to carry its id. So the opponent's Set card, row 0 on the client,
    // turned up blank white when activated (live, on the Windows VM). It moves onto its own slot with its row, face up.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 0, def: 0, level: 0, attribute: 0, race: 0 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4200,
        "from": { "controller": 1, "location": 2, "sequence": 0, "position": 10 },
        "to": { "controller": 1, "location": 8, "sequence": 1, "position": 8 } })]);
    let up = json!({ "type": 53, "code": 4200, "cid": 4200, "controller": 1, "location": 8, "sequence": 1,
        "prev_position": 8, "position": 5 });
    let out: Vec<_> = t.events(&[up]).iter().map(cmd).collect();
    // The avatar's reveal line (0x46), then the card's face.
    assert_eq!(out[0], (0x46, [1, 1, 4200, 0]), "{out:?}");
    assert_eq!(out[1], (1000, [11, 200, 4200, 1 | 6 << 8]), "{out:?}");
    assert_eq!(out.last(), Some(&(0x1A, [11, 1 | 6 << 1, 1 | 6 << 1 | 1 << 14, 0])), "{out:?}");
    assert!(!out.iter().any(|(id, _)| *id == 0x1C), "no flip: the move turns it");
}

#[test]
fn an_activated_set_card_turns_face_up() {
    // A Set Spell/Trap turns face-up as it is activated: the engine sends MSG_POS_CHANGE to POS_FACEUP (5). A
    // Spell/Trap has no battle position, so no defense bit. Live: Trap Hole flipped (0x1C 0x400A) as the CPU summoned.
    let mut t = with_cards();
    t.events(&[json!({ "type": 50, "cid": 4101,
        "from": { "controller": 0, "location": 2, "sequence": 1, "position": 10 },
        "to": { "controller": 0, "location": 8, "sequence": 0, "position": 10 } })]);
    let flip = json!({ "type": 53, "code": 4101, "cid": 4101, "controller": 0, "location": 8, "sequence": 0,
        "prev_position": 10, "position": 5 });
    assert_eq!(flips(&t.events(&[flip])), [5 << 1 | 1 << 14]);
}

/// The battle and summon commands among `out` (0xA-0xE, 0x38, 0x39).
fn shows(out: &[Message]) -> Vec<(u32, [u32; 4])> {
    out.iter().map(cmd).filter(|(id, _)| matches!(id, 0xA..=0xE | 0x38 | 0x39)).collect()
}

fn loc(controller: u32, location: u32, sequence: u32, position: u32) -> serde_json::Value {
    json!({ "controller": controller, "location": location, "sequence": sequence, "position": position })
}

#[test]
fn an_attack_plays_on_the_field() {
    // DuelBattle (0x4F8A90; the call at 0x4F840E passes param1 in ECX, param3 in EDX, param2 on the stack):
    // BattleInit 0xA, BattleAttack 0xC {attacker's player | its zone << 8, the target's player, the target's zone or
    // 16 for a direct attack}, BattleRun 0xD {per player: the damage figure on the client's card, on the
    // opponent's}, which shows the figures at the cards (0x4F8920; states 5 and 6 pair values by player), and
    // BattleEnd 0xE once the damage step ends or the attack is stopped. Destroy flags stay clear: MSG_BATTLE
    // precedes limited protection, so only a confirmed destruction move may hide the card. Direct attacks show no figures.
    // Live: with the values by attacker and target instead, the CPU's attack hid the client's card.
    let mut t = with_cards();
    t.events(&[json!({ "type": 50, "cid": 4101,
        "from": { "controller": 0, "location": 2, "sequence": 1, "position": 10 },
        "to": { "controller": 0, "location": 4, "sequence": 0, "position": 1 } })]);
    let attack = json!({ "type": 110, "card": loc(0, 4, 0, 1), "target": loc(1, 4, 1, 1) });
    assert_eq!(shows(&t.events(&[attack])), [(0xA, [0; 4]), (0xC, [0, 1, 1, 0])]);
    let battle = json!({ "type": 111,
        "card": { "controller": 0, "location": 4, "sequence": 0, "position": 1, "attack": 1700, "defense": 1000, "destroyed": false },
        "target": { "controller": 1, "location": 4, "sequence": 1, "position": 1, "attack": 1400, "defense": 1200, "destroyed": true } });
    assert_eq!(shows(&t.events(&[battle])), [(0xD, [0, 300, 0, 0])]);
    assert_eq!(shows(&t.events(&[json!({ "type": 114 })])), [(0xE, [0; 4])]);
    // The CPU's direct attack from its zone 1: at the defending player, zone 16 (the field's centre, as ChainSet's). The
    // client plays an attack at any target zone of 5 and above as a direct one (0x4F8430 state 3: the direct cut-in,
    // "finishing" when the LP don't cover the ATK, then the strike effect 0xCB), but none at all for 0xFFFFFFFF
    // (0x4F8A90 case 0xC), so a direct attack showed nothing (live, the VM round).
    let direct = json!({ "type": 110, "card": loc(1, 4, 1, 1), "target": null });
    assert_eq!(shows(&t.events(&[direct]))[1], (0xC, [1 | 1 << 8, 0, 16, 0]));
    let battle = json!({ "type": 111,
        "card": { "controller": 1, "location": 4, "sequence": 1, "position": 1, "attack": 1400, "defense": 1200, "destroyed": false },
        "target": { "controller": 0, "location": 0, "sequence": 0, "position": 0, "attack": 0, "defense": 0, "destroyed": false } });
    assert_eq!(shows(&t.events(&[battle])), [(0xD, [0; 4])]);
    // A stopped attack ends its battle too.
    assert_eq!(shows(&t.events(&[json!({ "type": 112 })])), [(0xE, [0; 4])]);
    // A defending monster: damage only when its DEF is higher.
    t.events(&[json!({ "type": 110, "card": loc(0, 4, 0, 1), "target": loc(1, 4, 1, 4) })]);
    let battle = json!({ "type": 111,
        "card": { "controller": 0, "location": 4, "sequence": 0, "position": 1, "attack": 1000, "defense": 1000, "destroyed": false },
        "target": { "controller": 1, "location": 4, "sequence": 1, "position": 4, "attack": 0, "defense": 1500, "destroyed": false } });
    assert_eq!(shows(&t.events(&[battle])), [(0xD, [500, 0, 0, 0])]);
    // The CPU's 1400 attacks the client's 1700: the CPU's card is destroyed and the CPU takes 300.
    t.events(&[json!({ "type": 114 }), json!({ "type": 110, "card": loc(1, 4, 1, 1), "target": loc(0, 4, 0, 1) })]);
    let battle = json!({ "type": 111,
        "card": { "controller": 1, "location": 4, "sequence": 1, "position": 1, "attack": 1400, "defense": 1200, "destroyed": true },
        "target": { "controller": 0, "location": 4, "sequence": 0, "position": 1, "attack": 1700, "defense": 1000, "destroyed": false } });
    assert_eq!(shows(&t.events(&[battle])), [(0xD, [0, 300, 0, 0])]);
}

#[test]
fn battle_damage_to_an_infinite_lp_shows_as_against_0_atk() {
    // A player with ∞ LP takes no finite battle damage (the engine leaves ∞ LP alone): no damage figure (BattleRun 0xD),
    // as against a monster with 0 ATK. A finite LP above 99,999 gets its figure, and so does ∞ LP against an ∞ ATK,
    // which takes it all.
    let mut t = with_cards();
    t.opening(19_999_998);
    t.events(&[json!({ "type": 50, "cid": 4101,
        "from": { "controller": 0, "location": 2, "sequence": 1, "position": 10 },
        "to": { "controller": 0, "location": 4, "sequence": 0, "position": 1 } })]);
    t.events(&[json!({ "type": 110, "card": loc(0, 4, 0, 1), "target": loc(1, 4, 1, 1) })]);
    let battle = |atk: u64, target_atk: u64| json!({ "type": 111,
        "card": { "controller": 0, "location": 4, "sequence": 0, "position": 1, "attack": atk, "defense": 1000, "destroyed": false },
        "target": { "controller": 1, "location": 4, "sequence": 1, "position": 1, "attack": target_atk, "defense": 1200, "destroyed": true } });
    assert_eq!(shows(&t.events(&[battle(1700, 1400)])), [(0xD, [0, 0, 0, 0])]);
    assert_eq!(shows(&t.events(&[battle(1000, 1400)])), [(0xD, [0, 0, 0, 0])]);
    assert_eq!(shows(&t.events(&[battle(19_999_998, 1400)])), [(0xD, [0, 19_998_598, 0, 0])]);
    t.events(&[json!({ "type": 94, "player": 1, "lp": 100_400 })]);
    assert_eq!(shows(&t.events(&[battle(1700, 1400)])), [(0xD, [0, 300, 0, 0])]);
}

#[test]
fn a_summon_plays_its_effect() {
    // DuelScene (0x514290) RunSummon 0x38 {the card's place: player | zone << 1, the summoned card's uid} plays the
    // summon effect (0x23, or 0x21 when it is the duelist's "ace_monster": 0x514E5C) at that zone (0x514E5A: bits 1-5 the zone,
    // bit 0 the side); RunSpSummon 0x39 the same with the Special Summon effect (0x19, 0x514F09). Sending only the
    // player played every summon's effect at the leftmost zone (live, the VM round). The engine reports MSG_SUMMONING
    // (60) / MSG_SPSUMMONING (62) once the card is in its zone.
    let mut t = with_cards();
    t.events(&[json!({ "type": 50, "cid": 4101,
        "from": { "controller": 0, "location": 2, "sequence": 1, "position": 10 },
        "to": { "controller": 0, "location": 4, "sequence": 2, "position": 1 } })]);
    let summoning = json!({ "type": 60, "code": 4101, "cid": 4101, "controller": 0, "location": 4, "sequence": 2, "position": 1 });
    // The summoned card's place as moves give it, with its face and position bits (Konami's logs: 0x4000 | place).
    assert_eq!(shows(&t.events(&[summoning])), [(0x38, [2 << 1 | 1 << 14, 2, 0, 0])]);
    let special = json!({ "type": 62, "code": 4200, "cid": 4200, "controller": 1, "location": 4, "sequence": 1, "position": 1 });
    assert_eq!(shows(&t.events(&[special])), [(0x39, [1 | 1 << 1 | 1 << 14, 11, 0, 0])]);
}

#[test]
fn a_revealed_card_shows_its_face_when_it_is_in_the_hand() {
    // MSG_CONFIRM_CARDS (31) {player: who sees them, cards}: HandShow 0x13 {player, index} (DuelCardManager 0x4FF15C)
    // turns a hand card face up for a moment (live: the opponent's new hand card flipped to its face, the card info
    // took it) and back. It reads the card's row from the table entry, which the opponent's hand card doesn't have
    // against a player, so the entry goes first. The client sees what is shown to it and its own cards as the other
    // side sees them, not what is shown to the opponent of a card the opponent owns.
    let (mut t, _) = Translator::against_player_in_order(0, [&(100..110).collect::<Vec<u16>>(), &(200..210).collect::<Vec<u16>>()], {
        let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
        (100..110).chain(200..210).map(|r| (r, stats(r))).collect()
    });
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }, { "cid": 4201 }] })]);
    // The CPU's hand card 1 shown to the client: its entry (uid 12, row 201), then the show.
    let seen = json!({ "type": 31, "player": 0, "cards": [card_at(1, 2, 1, 4201)] });
    let out: Vec<_> = t.events(&[seen]).iter().map(cmd).collect();
    assert_eq!(out, [(1000, [12, 201, 4201, 1 | 0xB << 8 | 1 << 16]), (0x13, [1, 1, 0, 0])]);
    // The client's own hand card shown to the opponent: shown to the client as well.
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }] })]);
    let shown = json!({ "type": 31, "player": 1, "cards": [card_at(0, 2, 0, 4100)] });
    let out: Vec<_> = t.events(&[shown]).iter().map(cmd).collect();
    assert_eq!(out.last(), Some(&(0x13, [0, 0, 0, 0])));
    // The opponent's card shown to the opponent only (its own look at its hand): nothing for the client.
    let own = json!({ "type": 31, "player": 1, "cards": [card_at(1, 2, 0, 4200)] });
    assert!(t.events(&[own]).is_empty());
}

#[test]
fn a_searched_card_shows_when_it_reaches_the_hand() {
    // A card revealed from the Deck (Witch of the Black Forest's search) is in the hand only after its move: the
    // show waits for it and comes after the move, at the card's hand index.
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }] })]);
    let deck_card = json!({ "code": 4105, "cid": 4105, "controller": 0, "location": 1, "sequence": 3, "position": 10 });
    let seen = json!({ "type": 31, "player": 1, "cards": [deck_card] });
    assert!(t.events(&[seen]).is_empty());
    let out: Vec<_> = t.events(&[json!({ "type": 50, "cid": 4105, "from": loc(0, 1, 3, 10), "to": loc(0, 2, 1, 10) })]).iter().map(cmd).collect();
    assert_eq!(out.last(), Some(&(0x13, [0, 1, 0, 0])), "{out:?}");
    // Once only: a later card of that id doesn't show.
    let again: Vec<_> = t.events(&[json!({ "type": 50, "cid": 4105, "from": loc(0, 2, 1, 10), "to": loc(0, 1, 0, 10) }), json!({ "type": 50, "cid": 4105, "from": loc(0, 1, 0, 10), "to": loc(0, 2, 1, 10) })]).iter().map(cmd).collect();
    assert!(!again.iter().any(|(id, _)| *id == 0x13), "{again:?}");
}

#[test]
fn a_whole_deck_shown_is_a_chat_line_not_a_card_by_card_reveal() {
    // Nobleman of Crossout (#94) shows each player the other's Deck (Duel.ConfirmCards on it): turned over one card at a
    // time like Ancient Telescope's five it took minutes. More than five Deck cards: the chat window lists them by
    // name, nothing is turned over, and the client's own Deck shown to the opponent leaves no card waiting to be shown
    // when it is drawn.
    let (mut t, _) = translator();
    t.card_names = std::sync::Arc::new([(4200, "Giant Orc".to_string()), (4201, "Witch".to_string())].into_iter().collect());
    let deck = |player: u64, cids: &[u32]| json!({ "type": 31, "player": 1 - player, "cards": cids.iter().enumerate()
        .map(|(i, cid)| json!({ "code": cid, "cid": cid, "controller": player, "location": 1, "sequence": i, "position": 10 }))
        .collect::<Vec<_>>() });
    assert!(t.events(&[deck(1, &[4200, 4201, 4200, 4200, 4201, 4209])]).is_empty());
    assert_eq!(t.take_notes(), ["Your opponent's Deck (6 cards): 3 Giant Orc, 2 Witch, card 4209"]);
    // The client's Deck shown to the opponent: no line, and drawing one of its cards shows nothing.
    assert!(t.events(&[deck(0, &[4100, 4101, 4102, 4103, 4104, 4105])]).is_empty());
    assert!(t.take_notes().is_empty());
    let drawn: Vec<_> = t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }] })]).iter().map(cmd).collect();
    assert!(!drawn.iter().any(|(id, _)| *id == 0x13), "{drawn:?}");
}

/// The chain commands among `out` (0x33, 0x34).
fn links(out: &[Message]) -> Vec<(u32, [u32; 4])> {
    out.iter().map(cmd).filter(|(id, _)| matches!(id, 0x33 | 0x34)).collect()
}

fn chaining(controller: u32, location: u32, sequence: u32, link: u32) -> serde_json::Value {
    json!({ "type": 70, "code": 4200, "cid": 4200, "controller": controller, "location": location, "sequence": sequence,
        "position": 5, "triggering_controller": controller, "triggering_location": location,
        "triggering_sequence": sequence, "description": 0, "chain_size": link })
}

#[test]
fn a_chain_shows_its_links_and_resolves_them_last_first() {
    // DuelChain (0x501560): ChainSet 0x33 {player, zone, link number} adds a link over the card's zone (0x4E7990's
    // place table 0x81AE38: zones as moves number them, 16 the field's centre); link 1 starts a new list, and the new
    // link is read at index link - 1, so every link needs its ChainSet. ChainRun 0x34 {_, _, link number} resolves the
    // list's last link (states 5-6 pop the end), so the engine's MSG_CHAIN_SOLVING (72) comes last link first. Both
    // read the link from param3; live, ChainRun's link in param1 made the client look up link -1 and stop (0xC0000417
    // from the bounds check 0x501620, called by state 5 at 0x5014B2).
    let mut t = with_cards();
    // The CPU's monster effect in its zone 1, the client's Set card in Spell/Trap zone 0, a hand effect, an Xyz
    // material's (location MZONE | OVERLAY, its monster's zone 2), and a location the client has no place for.
    let out = t.events(&[
        chaining(1, 4, 1, 1),
        chaining(0, 8, 0, 2),
        chaining(0, 2, 3, 3),
        chaining(1, 0x84, 2, 4),
        chaining(0, 0x400, 0, 5),
    ]);
    assert_eq!(
        links(&out),
        [(0x33, [1, 1, 1, 0]), (0x33, [0, 5, 2, 0]), (0x33, [0, 0xB, 3, 0]), (0x33, [1, 2, 4, 0]), (0x33, [0, 16, 5, 0])]
    );
    let solving = |link: u32| json!({ "type": 72, "chain_size": link });
    let solved = |link: u32| json!({ "type": 73, "chain_size": link });
    let out = t.events(&[solving(5), solved(5), solving(4), solved(4), solving(3)]);
    // Each ChainRun carries its link's ChainSet {player, zone} too, as Konami's server sent it (the client reads only
    // the link).
    assert_eq!(links(&out), [(0x34, [0, 16, 5, 0]), (0x34, [1, 2, 4, 0]), (0x34, [0, 0xB, 3, 0])]);
}

/// The CardVanish commands among `out` (0x1F).
fn vanishes(out: &[Message]) -> Vec<(u32, [u32; 4])> {
    out.iter().map(cmd).filter(|(id, _)| *id == 0x1F).collect()
}

fn destroyed(from: serde_json::Value, reason: u32) -> serde_json::Value {
    json!({ "type": 50, "card": 0, "cid": 4101, "from": from, "to": loc(0, 16, 0, 5), "reason": reason })
}

#[test]
fn a_destroyed_card_shatters_only_when_its_actual_move_confirms_it() {
    // DuelCardManager (0x4FF000) CardVanish 0x1F {player, zone | index << 8} (zone at most 0xB) hides the card's label,
    // plays effect 0x33 at its place (the shatter) and hides the card (state 0x4FC520); the move then flies it on.
    // It must come before the card table entry (1000) moves the card away. Only for MSG_MOVE's reason DESTROY (1)
    // including BATTLE (0x20): BattleRun's tentative outcome cannot establish destruction after protection.
    let mut t = with_cards();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4101 }, { "cid": 4101 }, { "cid": 4101 }, { "cid": 4101 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4101,
        "from": { "controller": 0, "location": 2, "sequence": 1, "position": 10 },
        "to": { "controller": 0, "location": 4, "sequence": 2, "position": 1 } })]);
    // REASON_DESTROY | REASON_EFFECT: the shatter, then the card table entry and the move.
    let out = t.events(&[destroyed(loc(0, 4, 2, 1), 0x41)]);
    let ids: Vec<u32> = out.iter().map(cmd).map(|(id, _)| id).collect();
    assert_eq!(vanishes(&out), [(0x1F, [0, 2, 0, 0])]);
    assert_eq!(ids.iter().position(|&id| id == 0x1F), Some(1), "{ids:?}");
    // Before it CardLose 0x23 {player, zone, uid} (DuelScene 0x514290: the card by uid, its cut-in, and the avatar's
    // surprise when it is the ace or trump card, 0x514A15), as Konami's logs send it before CardVanish.
    let (id, [player, zone, uid, _]) = cmd(&out[0]);
    assert_eq!((id, player, zone), (0x23, 0, 2), "{ids:?}");
    assert!(uid != 0);
    assert!(out.iter().map(cmd).any(|(id, p)| id == 1000 && p[0] & 0xFF_FFFF == uid), "the uid is the destroyed card's");
    // A Spell/Trap Card in Spell/Trap zone 1, and a card in the hand at index 2.
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 8, 1, 10) })]);
    assert_eq!(vanishes(&t.events(&[destroyed(loc(0, 8, 1, 10), 0x41)])), [(0x1F, [0, 6, 0, 0])]);
    assert_eq!(vanishes(&t.events(&[destroyed(loc(0, 2, 2, 10), 0x41)])), [(0x1F, [0, 0xB | 2 << 8, 0, 0])]);
    // A real battle destruction shatters here too. MSG_BATTLE's tentative flag may precede protection.
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 3, 1) })]);
    assert_eq!(vanishes(&t.events(&[destroyed(loc(0, 4, 3, 1), 0x21)])), [(0x1F, [0, 3, 0, 0])]);
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 8, 2, 5) })]);
    let not_destroyed = t.events(&[destroyed(loc(0, 8, 2, 5), 0x400)]);
    assert_eq!(vanishes(&not_destroyed), []);
    assert!(!not_destroyed.iter().map(cmd).any(|(id, _)| id == 0x23), "no CardLose without a destruction");
}

/// The monster record commands among `out` (0x3E9-0x3EB).
fn records(out: &[Message]) -> Vec<(u32, [u32; 4])> {
    out.iter().map(cmd).filter(|(id, _)| matches!(id, 0x3E9..=0x3EB)).collect()
}

fn monster(controller: u32, sequence: u32, position: u32, level: u32, attack: u32) -> serde_json::Value {
    json!({ "controller": controller, "sequence": sequence, "position": position, "level": level, "attack": attack,
        "defense": 1000, "base_attack": 2000, "base_defense": 1000 })
}

#[test]
fn a_monsters_changed_stats_go_to_the_client_as_its_record() {
    // DuelCardManager re-reads the monster-zone records after every command (0x4FFF14) and redraws the label of a
    // face-up monster whose record changed. The sidecar's {"type": "field"} report after an engine step gives the
    // engine's stats; a face-up monster whose level, ATK, DEF, base ATK or base DEF differ from those last sent gets
    // its record again: 0x3E9 {_, cid, race, attribute}, 0x3EA {_, level, ATK, DEF}, 0x3EB {player | zone << 8,
    // base ATK, base DEF, cid}.
    let mut t = with_cards();
    let field = |monsters: Vec<serde_json::Value>| json!({ "type": "field", "monsters": monsters });
    // The CPU's monster (row 200: 2000/1000, level 4) as it entered: nothing to send.
    assert_eq!(records(&t.events(&[field(vec![monster(1, 1, 1, 4, 2000)])])), []);
    // An effect raised its ATK by 500.
    assert_eq!(
        records(&t.events(&[field(vec![monster(1, 1, 1, 4, 2500)])])),
        [(0x3E9, [0, 4200, 12, 2]), (0x3EA, [0, 4, 2500, 1000]), (0x3EB, [1 | 1 << 8, 2000, 1000, 4200])]
    );
    // The same again, or a level of 0 (an Xyz monster's: CARD_Prop's level stays): nothing new.
    assert_eq!(records(&t.events(&[field(vec![monster(1, 1, 1, 4, 2500)])])), []);
    assert_eq!(records(&t.events(&[field(vec![monster(1, 1, 1, 0, 2500)])])), []);
    // The client's face-down monster: no record (its label isn't shown).
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 0, 8) })]);
    assert_eq!(records(&t.events(&[field(vec![monster(0, 0, 8, 4, 3000), monster(1, 1, 1, 4, 2500)])])), []);
    // Its zone emptied and filled again: the new monster's record comes with its move, and a report of the same
    // values sends nothing more.
    t.events(&[json!({ "type": 50, "cid": 4200, "from": loc(1, 4, 1, 1), "to": loc(1, 16, 0, 5) })]);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4201 }] })]);
    let entered = t.events(&[json!({ "type": 50, "cid": 4201, "from": loc(1, 2, 0, 10), "to": loc(1, 4, 1, 1) })]);
    assert_eq!(records(&entered)[1], (0x3EA, [0, 4, 2010, 1000]));
    let same = json!({ "controller": 1, "sequence": 1, "position": 1, "level": 4, "attack": 2010, "defense": 1000,
        "base_attack": 2010, "base_defense": 1000 });
    assert_eq!(records(&t.events(&[field(vec![same])])), []);
}

#[test]
fn a_monsters_changed_type_or_attribute_goes_to_the_client_as_its_record() {
    // The monster info panel reads race and attribute from the place's record (0x453740 → 0x523F00: 0x3E9's v2 race,
    // v3 attribute), not from CARD_Prop, so a Type or Attribute an effect changed (DNA Surgery, Scroll of Bewitchment,
    // Zombie World) shows once the record is sent again. The report gives EDOPro's bits; the client's numbers are
    // their place in its type and attribute lists, plus one (CARD_Prop: Dark Magician DARK 2 / Spellcaster 18).
    let mut t = with_cards();
    let field = |monsters: Vec<serde_json::Value>| json!({ "type": "field", "monsters": monsters });
    let changed = |race: u64, attribute: u64| {
        let mut m = monster(1, 1, 1, 4, 2000);
        m["race"] = json!(race);
        m["attribute"] = json!(attribute);
        m
    };
    // Row 200 (race 12, attribute 2) reported as it is, Dinosaur 0x8000 and DARK 0x20: nothing to send.
    assert_eq!(records(&t.events(&[field(vec![changed(0x8000, 0x20)])])), []);
    // Zombie World: a Zombie (0x10, the client's 2), DARK as before.
    assert_eq!(
        records(&t.events(&[field(vec![changed(0x10, 0x20)])])),
        [(0x3E9, [0, 4200, 2, 2]), (0x3EA, [0, 4, 2000, 1000]), (0x3EB, [1 | 1 << 8, 2000, 1000, 4200])]
    );
    // Scroll of Bewitchment: LIGHT (0x10, the client's 1).
    assert_eq!(records(&t.events(&[field(vec![changed(0x10, 0x10)])]))[0], (0x3E9, [0, 4200, 2, 1]));
}

/// MSG_ADD_COUNTER (101) / MSG_REMOVE_COUNTER (102) {counter_type, controller, location, sequence, count}.
fn counter(add: bool, counter_type: u32, location: u32, sequence: u32, count: u32) -> serde_json::Value {
    json!({ "type": if add { 101 } else { 102 }, "counter_type": counter_type, "controller": 0, "location": location,
        "sequence": sequence, "count": count })
}

fn counters(out: &[Message]) -> Vec<(u32, [u32; 4])> {
    out.iter().map(cmd).filter(|(id, _)| *id == 0x27).collect()
}

/// A translator with a monster in monster zone 2 and a Spell/Trap in Spell/Trap zone 1 (client zone 6).
fn with_field() -> Translator {
    let mut t = with_cards();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4101 }, { "cid": 4101 }, { "cid": 4101 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 2, 1) })]);
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 8, 1, 1) })]);
    t
}

#[test]
fn counters_show_on_the_card_as_the_clients_own_kinds() {
    // DuelCardManager's 0x27 {player | zone << 8, change, kind} (0x4FFD8E) adds the change to the card's count of that
    // kind (a map at +0x130; 0 erases it) and shows it on the card's field label with the kind's icon (table 0x789020,
    // setCounter); the card info lists it as UI text 200 + kind ("Spell Counters" 0, "Wedge Counter" 42, "Counter"
    // 38, 0x4551DB). EDOPro's counter ids (strings.conf) map by name; one the client has no name for is "Counter".
    let mut t = with_field();
    assert_eq!(counters(&t.events(&[counter(true, 0x1, 4, 2, 1)])), [(0x27, [2 << 8, 1, 0, 0])], "Spell Counter");
    assert_eq!(counters(&t.events(&[counter(true, 0x1002, 8, 1, 2)])), [(0x27, [6 << 8, 2, 42, 0])], "Wedge Counter");
    assert_eq!(counters(&t.events(&[counter(true, 0x7, 4, 2, 1)])), [(0x27, [2 << 8, 1, 38, 0])], "an unnamed one");
    // Removing takes the change away; never below what the client holds (it keeps a negative count's entry as it was).
    assert_eq!(counters(&t.events(&[counter(false, 0x1002, 8, 1, 1)])), [(0x27, [6 << 8, -1i32 as u32, 42, 0])]);
    assert_eq!(counters(&t.events(&[counter(false, 0x1002, 8, 1, 5)])), [(0x27, [6 << 8, -1i32 as u32, 42, 0])]);
    assert_eq!(counters(&t.events(&[counter(false, 0x1002, 8, 1, 1)])), []);
}

#[test]
fn a_card_leaving_the_field_drops_its_counters_first() {
    // EDOPro clears a card's counters without a message when it leaves the field (card::reset), but the client keeps
    // them on the card (and shows them if it comes back face up); only landing or turning face down clears them
    // (0x4FBF30, 0x4FBE50, 0x4FB770). So before the card moves, its counts go to 0, while it is still at its place.
    let mut t = with_field();
    t.events(&[counter(true, 0x1, 4, 2, 2)]);
    let out = t.events(&[destroyed(loc(0, 4, 2, 1), 0x41)]);
    assert_eq!(counters(&out), [(0x27, [2 << 8, -2i32 as u32, 0, 0])]);
    let ids: Vec<u32> = out.iter().map(cmd).map(|(id, _)| id).collect();
    assert_eq!(ids[0], 0x27, "before the shatter and the move: {ids:?}");
    // Back on the field later: its counts start again from 0.
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 16, 0, 5), "to": loc(0, 4, 2, 1) })]);
    assert_eq!(counters(&t.events(&[counter(true, 0x1, 4, 2, 1)])), [(0x27, [2 << 8, 1, 0, 0])]);
    // Turned face down, the client empties the card's counters itself: nothing to drop when it leaves.
    t.events(&[json!({ "type": 53, "code": 4101, "controller": 0, "location": 4, "sequence": 2, "prev_position": 1,
        "position": 8 })]);
    assert_eq!(counters(&t.events(&[destroyed(loc(0, 4, 2, 8), 0x41)])), []);
}

#[test]
fn a_card_switching_between_monster_and_spell_zones_drops_its_counters_first() {
    for ((from, sequence, client_zone), (to, destination)) in
        [((4, 2, 2), (8, 2)), ((8, 1, 6), (4, 3))]
    {
        let mut t = with_field();
        t.events(&[counter(true, 1, from, sequence, 2)]);
        let out = t.events(&[json!({ "type": 50, "cid": 4101,
            "from": loc(0, from, sequence, 1), "to": loc(0, to, destination, 1), "reason": 0x800 })]);
        assert_eq!(out.first().map(cmd), Some((0x27, [client_zone << 8, -2i32 as u32, 0, 0])),
            "clear the card while it is still in its old zone: {out:?}");
        assert_eq!(counters(&t.events(&[counter(false, 1, to, destination, 1)])), []);
    }
}

#[test]
fn a_control_change_keeps_the_cards_counters() {
    // Counters belong to the card's map (+0x118..0x130, 0x4FB6C0), not its owner's field slot.
    let mut t = with_field();
    t.events(&[counter(true, 1, 4, 2, 2)]);
    let out = t.events(&[json!({"type":50,"cid":4101,"from":loc(0,4,2,1),"to":loc(1,4,0,1),"reason":16})]);
    assert!(counters(&out).is_empty(), "a control change must not remove counters: {out:?}");
    let removed = t.events(&[json!({"type":102,"counter_type":1,"controller":1,"location":4,"sequence":0,"count":1})]);
    assert_eq!(counters(&removed), [(0x27, [1, -1i32 as u32, 0, 0])]);
}

#[test]
fn a_control_swap_preserves_dynamic_stats_when_the_core_has_no_new_field_report() {
    let mut t = with_monsters();
    t.events(&[json!({"type":"field","monsters":[
        {"controller":0,"sequence":0,"position":1,"level":4,"attack":2300,"defense":900,"base_attack":1000,"base_defense":1000}
    ]})]);
    let out = t.events(&[json!({"type":55,"card1":card_at(0,4,0,4100),
        "card2":{"cid":4200,"controller":1,"location":4,"sequence":1,"position":8}})]);
    assert!(out.iter().map(cmd).any(|(id,p)| id==0x3EA && p==[0,4,2300,900]), "{out:?}");
}

#[test]
fn extra_decks_go_into_the_card_table_and_move_from_there() {
    // Each side's extra deck joins the card table at zone 0xC (uids after both main decks), the opponent's with row
    // 0 against a player. A card leaving the extra deck (a Fusion or Synchro Summon) is found by its id, wherever the
    // engine keeps it, and moves from zone 0xC: the client's extra deck pile counts it down (0x5000E0).
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).chain([150, 151, 250]).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    let table: Vec<_> = t.extra_decks([&[150, 151][..], &[250][..]]).iter().map(cmd).collect();
    assert_eq!(table, [(1000, [21, 150, 4150, 0xC << 8]), (1000, [22, 151, 4151, 0xC << 8 | 1 << 16]), (1000, [23, 0, 0, 1 | 0xC << 8])]);
    let out: Vec<_> = t
        .events(&[json!({ "type": 50, "cid": 4151,
            "from": { "controller": 0, "location": 64, "sequence": 0, "position": 10 },
            "to": { "controller": 0, "location": 4, "sequence": 2, "position": 1 } })])
        .iter()
        .map(cmd)
        .collect();
    let moved = out.iter().find(|(id, _)| *id == 0x1A).expect("the move");
    assert_eq!(moved.1[0] & 0xFFFF, 22, "uid 22, the card asked for");
    assert_eq!((moved.1[1] >> 1) & 0x1F, 0xC, "from the extra deck");
}

#[test]
fn an_extra_deck_summon_is_offered_on_the_extra_deck_pile() {
    // An idle prompt's Special Summon from the extra deck (location 64) gets its menu bit at the extra deck's place
    // (zone 0xC), at the card's index there, found by its id: the engine's sequence in its extra deck isn't ours.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).chain([150, 151]).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    t.extra_decks([&[150, 151][..], &[][..]]);
    let extra = json!({ "controller": 0, "location": 64, "sequence": 0, "cid": 4151 });
    let idle = json!({ "type": 11, "player": 0, "summons": [], "special_summons": [extra], "pos_changes": [],
        "monster_sets": [], "spell_sets": [], "activates": [], "to_bp": false, "to_ep": true });
    let Prompt::Client(out) = t.prompt(&idle) else { panic!("the client chooses") };
    // The client looks a pile's commands up at index 0 only (0x50B510 gives a pile index 0; 0x5204E0 is an exact
    // lookup), so the card at index 1 is offered there, with Confirm (the pile's view).
    let data = [0x00, 0x00, 0x0C, 0x00, 0, 0, 0x08, 0x04, 0, 0, 0x0D, 0, 0, 0, 0x04, 0, 5, 1];
    assert_eq!(out[0].get("COMIDDATA"), Some(&Value::Bin(data.to_vec())));
    // Even a lone Extra Deck monster is named in the list first (#92), "Select the monster(s) to Special Summon from
    // your Extra Deck." (26), with no pick needed: closed empty, the idle prompt comes back; picked, it answers.
    let summon = CardCommand { command: 2, player: 0, zone: 0xC, index: 0 };
    let Some(Prompt::Client(list)) = t.command(summon) else { panic!("the list") };
    let list: Vec<_> = list.iter().map(cmd).collect();
    assert!(list.contains(&(0x3F2, [151, 0, 0, 0])), "{list:?}");
    assert_eq!(list.last(), Some(&(0x37, [0, 1, 1, 0])), "{list:?}");
    assert!(matches!(t.dialog_result(0), Some(Prompt::Client(_))), "closed: asked again");
    t.command(summon);
    t.pick(0);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 1, "action": 1, "index": 0 }))));
}

#[test]
fn a_summon_from_the_deck_is_offered_on_the_deck_pile() {
    // Red-Eyes Black Metal Dragon (Special Summoned from the Deck by Metalmorph's procedure) and Familiar-Possessed - Wynn
    // (from the hand or the Deck) are listed by the engine at location 1 (Deck). The client has no place for a card in
    // the Deck, so the command was never offered and the duel stopped there (the preset-deck coverage). Like the other
    // piles', the command goes on the Deck pile (zone 0xD, index 0), which is clickable (Surrender's menu is on it):
    // the card list says which, even one (2026-12-28). The pile isn't highlighted (0x50A690 lights 0x808 only);
    // that the original offered Deck summons on the pile is a guess (its logs hold only the server's side).
    let mut t = with_cards();
    let deck = |cid: u32| json!({ "controller": 0, "location": 1, "sequence": 3, "cid": cid, "code": cid });
    let idle = |summons: Vec<serde_json::Value>| json!({ "type": 11, "player": 0, "summons": [], "special_summons": summons,
        "pos_changes": [], "monster_sets": [], "spell_sets": [], "activates": [], "to_bp": false, "to_ep": true });
    let Prompt::Client(out) = t.prompt(&idle(vec![deck(4101)])) else { panic!("the client chooses") };
    let bits = command_bits(&out);
    assert!(bits.iter().any(|&(p, b)| p == 0xD << 8 && b & 1 << 2 != 0), "the Deck pile offers Special Summon: {bits:?}");
    let summon = CardCommand { command: 2, player: 0, zone: 0xD, index: 0 };
    assert!(client_commands(t.command(summon).expect("the card list")).contains(&(0x3F2, [101, 0, 0, 0])));
    t.pick(0);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 1, "action": 1, "index": 0 }))));
    // Two cards in the Deck: the list asks which, and the pick answers with its entry.
    let Prompt::Client(_) = t.prompt(&idle(vec![deck(4101), deck(4102)])) else { panic!("the client chooses") };
    let Some(Prompt::Client(list)) = t.command(summon) else { panic!("the card list") };
    assert!(list.iter().map(cmd).any(|c| c.0 == 0x37), "{list:?}");
    t.pick(1);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 1, "action": 1, "index": 1 }))));
}

/// A duel against a player: rows 100.. are the client's deck, 200.. the opponent's, whose cards the client gets with row 0.
fn against_a_player() -> Translator {
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, other): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    Translator::against_player_in_order(0, [&client, &other], cids).0
}

#[test]
fn a_deck_trigger_is_asked_and_both_answers_reach_the_engine() {
    // An optional trigger of a card in the Deck (Theinen the Great Sphinx's EVENT_LEAVE_FIELD, range hand and Deck): the
    // engine's MSG_SELECT_CHAIN lists it at location 1. The client's chain question is the same Yes/No dialog with the
    // card's face (row 101 here, found among the Deck's cards by its id), and Yes and No both answer the engine: the
    // duel check's round trip finds no answer the dialog cannot give.
    let mut t = with_cards();
    let theinen = card_at(0, 1, 20, 4101);
    let Prompt::Client(out) = t.prompt(&select_chain(1, false, json!([theinen.clone()]))) else { panic!("the client chooses") };
    let faces: Vec<_> = out.iter().map(cmd).filter(|(id, _)| *id == 0x3F2).collect();
    assert_eq!(faces, [(0x3F2, [101, 0, 0, 0])], "the question shows the Deck card's face");
    assert!(out.iter().map(cmd).any(|c| c.0 == 0x36), "and asks it as the effect dialog");
    assert_eq!(t.unreachable_answers(), Vec::<String>::new());
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 8, "index": 0 }))), "Yes chains the Deck card's effect");
    t.prompt(&select_chain(1, false, json!([theinen])));
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 8, "index": null }))), "No leaves it");
}

#[test]
fn a_deck_trigger_shows_the_opponent_only_the_card_that_activates() {
    // The same trigger as the opponent's client sees it (against a player, the other side's rows are 0): the effect's
    // activation names the activating card (row 207 here, engine sequence 20 of a Deck whose first card is another one),
    // never the card the mirror lists first; the script's own MSG_CONFIRM_CARDS reveals the card to the opponent, and its
    // move to the field shows its face. No other card of the Deck is named anywhere in what the client receives.
    let mut t = against_a_player();
    let mut stream = vec![];
    let sphinx = |location: u32, sequence: u32, position: u32| loc(1, location, sequence, position);
    stream.extend(t.events(&[json!({ "type": 70, "code": 4207, "cid": 4207, "controller": 1, "location": 1, "sequence": 20, "position": 8,
        "triggering_controller": 1, "triggering_location": 1, "triggering_sequence": 20, "description": 0, "chain_size": 1 })]));
    stream.extend(t.events(&[
        json!({ "type": 100, "player": 1, "amount": 1000 }),
        json!({ "type": 31, "player": 0, "cards": [{ "cid": 4207, "code": 4207, "controller": 1, "location": 1, "sequence": 20 }] }),
        json!({ "type": 71, "chain_size": 1 }),
        json!({ "type": 72, "chain_size": 1 }),
        json!({ "type": 50, "cid": 4207, "from": sphinx(1, 20, 8), "to": sphinx(4, 2, 1), "reason": 0x800 }),
        json!({ "type": 73, "chain_size": 1 }),
        json!({ "type": 74 }),
    ]));
    let hidden = |v: u32| (200..210).contains(&v) && v != 207 || (4200..4210).contains(&v) && v != 4207;
    for m in &stream {
        let (id, params) = cmd(m);
        assert!(!params.iter().any(|&p| hidden(p)), "command {id:#x} {params:?} names a Deck card that did not activate");
    }
    let activated = stream.iter().map(cmd).find(|(id, _)| *id == 0x22).expect("the activation plays");
    assert_eq!(activated.1[1], 4207, "{activated:?}");
    assert!(stream.iter().map(cmd).any(|(id, p)| id == 1000 && p[1] == 207), "the card's face shows when it lands on the field");
}

#[test]
fn with_several_cards_able_a_piles_command_asks_which() {
    // Two extra deck monsters can be Special Summoned: the pile's Special Summon opens a card list of them with the
    // original's "Select the monster(s) to Special Summon from your Extra Deck." (26), one pick or none (back out).
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).chain([150, 151]).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    t.extra_decks([&[150, 151][..], &[][..]]);
    let extra = |seq, cid| json!({ "controller": 0, "location": 64, "sequence": seq, "cid": cid });
    let idle = json!({ "type": 11, "player": 0, "summons": [], "special_summons": [extra(0, 4151), extra(1, 4150)],
        "pos_changes": [], "monster_sets": [], "spell_sets": [], "activates": [], "to_bp": false, "to_ep": true });
    let Prompt::Client(out) = t.prompt(&idle) else { panic!("the client chooses") };
    assert_eq!(command_bits(&out), [(0xC << 8, 1 << 2 | 1 << 11), (0xD << 8, 1 << 10)]);
    let summon = CardCommand { command: 2, player: 0, zone: 0xC, index: 0 };
    let Some(Prompt::Client(list)) = t.command(summon) else { panic!("which one") };
    assert_eq!(
        list.iter().map(cmd).collect::<Vec<_>>(),
        [
            (0x3EF, [2, 1, 0, 0]),
            (0x3F1, [0x4C, 0x4C, 0, 0]),
            (0x3F2, [151, 150, 0, 0]),
            (0x3F3, [0, 0, 0, 0]),
            (0x3EC, [1, 0, 0, 0]),
            (0x3ED, [1 << 28 | 26, 0, 0, 0]),
            (0x37, [0, 1, 1, 0]),
        ]
    );
    t.pick(1);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 1, "action": 1, "index": 1 }))));
    // No pick: back to the prompt, nothing answered.
    t.prompt(&idle);
    t.command(summon);
    let Some(Prompt::Client(again)) = t.dialog_result(0) else { panic!("the prompt again") };
    assert_eq!(again.last().map(cmd), Some((4, [2, 0, 0, 0])));
}

#[test]
fn type_attribute_and_number_declarations_open_the_clients_dialogs() {
    // Dialog command 0x36 {kind, message, param3} (factory 0x4C8CD0, kinds by the table 0x4C9178):
    // - kind 5, DuelSelectTypeDialog (dlg_seltype.swf): param3 the allowed types as bits 1-22 in the client's order (UI
    //   texts 1031-1052: Dragon, Zombie, Fiend, Pyro, Sea Serpent, Rock, Machine, Fish, Dinosaur, Insect, Beast,
    //   Beast-Warrior, Plant, Aqua, Warrior, Winged Beast, Fairy, Spellcaster, Thunder, Reptile, Psychic, Divine-Beast),
    //   one pick; DLGResult the type's number.
    // - kind 7, DuelSelectAttrDialog (dlg_selattr.swf): param3 the allowed attributes (bits 1-7: LIGHT, DARK, WATER,
    //   FIRE, EARTH, WIND, DIVINE, texts 1061-1067) << 16 | how many to pick; DLGResult the picks as bits.
    // - kind 11, DuelSelectNumberDialog (dlg_selnum.swf, 0x4C6430): param3 max << 24 | step << 20 | min << 16 | its
    //   format text (302 "%d000LP" counts in thousands, 303 "%d00LP" in hundreds, others in ones: 283 "%d"); DLGResult the
    //   number in those units (0x4C66D0).
    // The answers carry EDOPro's race and attribute bits, and the number's index among the options.
    let mut t = with_cards();
    let race = json!({ "type": 140, "player": 0, "count": 1, "available": 0x2001 });
    let out = client_commands(t.prompt(&race));
    assert_eq!(out.last(), Some(&(0x36, [5, 1, 1 << 1 | 1 << 15, 0])), "Dragon and Warrior");
    assert!(out.contains(&(0x3ED, [1 << 28 | 241, 0, 0, 0])), "Select Type(s).");
    assert_eq!(t.dialog_result(15), Some(Prompt::Answer(json!({ "type": 16, "races": [1] }))), "Warrior");
    let attribute = json!({ "type": 141, "player": 0, "count": 1, "available": 0x30 });
    assert_eq!(client_commands(t.prompt(&attribute)).last(), Some(&(0x36, [7, 1, 0b110 << 16 | 1, 0])), "LIGHT and DARK");
    assert_eq!(t.dialog_result(1 << 2), Some(Prompt::Answer(json!({ "type": 17, "attributes": [0x20] }))), "DARK");
    // A level (Reasoning: hint 567 HINTMSG_LVRANK first) says "Declare monster level."; Duel.AnnounceLevel is only an
    // alias of AnnounceNumberRange, and the client's other cards declare counts and die rolls with it (Big Eye's "how
    // many cards", Ancient Telescope, Card Trooper, Sixth Sense), so without the hint the dialog has no message.
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 567 })]);
    let levels = json!({ "type": 143, "player": 0, "options": (1..=12).collect::<Vec<u32>>() });
    let out = client_commands(t.prompt(&levels));
    assert_eq!(out.last(), Some(&(0x36, [11, 1, 12 << 24 | 1 << 20 | 1 << 16 | 283, 0])));
    assert!(out.contains(&(0x3ED, [1 << 28 | 280, 0, 0, 0])), "Declare monster level.");
    assert_eq!(t.dialog_result(7), Some(Prompt::Answer(json!({ "type": 19, "value": 6 }))));
    let count = json!({ "type": 143, "player": 0, "options": (1..=5).collect::<Vec<u32>>() });
    let out = client_commands(t.prompt(&count));
    assert_eq!(out, [(0x36, [11, 0, 5 << 24 | 1 << 20 | 1 << 16 | 283, 0])], "Big Eye: no level text");
    let lp = json!({ "type": 143, "player": 0, "options": [500, 1000, 1500, 2000] });
    assert_eq!(client_commands(t.prompt(&lp)).last(), Some(&(0x36, [11, 0, 20 << 24 | 5 << 20 | 5 << 16 | 303, 0])));
    assert_eq!(t.dialog_result(15), Some(Prompt::Answer(json!({ "type": 19, "value": 2 }))), "1500 LP");
    // The engine may list them largest first (Card Trooper's "how many cards": 3, 2, 1): the answer is still the
    // index of the number clicked (the card sweep found 2 sent as 3).
    let trooper = json!({ "type": 143, "player": 0, "options": [3, 2, 1] });
    assert_eq!(client_commands(t.prompt(&trooper)).last(), Some(&(0x36, [11, 0, 3 << 24 | 1 << 20 | 1 << 16 | 283, 0])));
    assert_eq!(t.dialog_result(2), Some(Prompt::Answer(json!({ "type": 19, "value": 1 }))), "2 cards");
    t.prompt(&trooper);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 19, "value": 2 }))), "1 card");
}

#[test]
fn a_card_name_declaration_searches_the_clients_own_card_database() {
    // The card list's extended kinds (0x4C-0x4F, DuelCardListDialogEx 0x5131E0, dlg_cardlistex.swf) list the client's
    // own card database with a name search (CardDuelFilter 0x4976A0: 0x4C any card), not the server's rows; DLGResult is
    // the picked card's Konami id (0x4C8290, id & 0x3FFF). The answer names it by Konami id (the sidecar turns it into
    // a passcode); the core asks again if the card doesn't fit.
    let mut t = with_cards();
    let declare = json!({ "type": 142, "player": 0, "opcodes": [0x40000001_u64] });
    // Its message line (`message` 1, from the entries before it) says what to do; with the asking card (`by`), names it.
    assert_eq!(client_commands(t.prompt(&declare)).last(), Some(&(0x37, [0, 0x4C, 1, 0])));
    assert_eq!(t.dialog_result(4007), Some(Prompt::Answer(json!({ "type": 18, "cid": 4007 }))));
}

/// MSG_SELECT_SUM from the CPU (team 1) or the client (team 0): `select_max` 0 asks for exactly `amount`, 1 for at
/// least it with no card to spare; each card's `amount` is its level.
fn sum(team: u32, select_max: u32, amount: u32, must: &[u32], selects: &[u32]) -> serde_json::Value {
    let cards = |levels: &[u32]| levels.iter().map(|l| json!({ "code": 1, "controller": 0, "location": 2, "sequence": 0, "amount": l })).collect::<Vec<_>>();
    json!({ "type": 23, "player": team, "select_max": select_max, "amount": amount, "min": 1, "max": selects.len(),
            "selects_must": cards(must), "selects": cards(selects) })
}

#[test]
fn a_sum_prompt_is_answered_with_cards_that_make_the_sum() {
    // MSG_SELECT_SUM (23, a Ritual Summon's tributes) had no answer: the placeholder replied "no chain", the core asked
    // again, and the server looped. Response type 14 {indicies} indexes `selects`; the must cards count unpicked.
    let (mut t, _) = translator();
    let answer = |t: &mut Translator, m| match t.prompt(&m) {
        Prompt::Answer(r) => r,
        other => panic!("{other:?}"),
    };
    // At least 8 with no card to spare: two level 4s.
    assert_eq!(answer(&mut t, sum(1, 1, 8, &[], &[4, 4, 4])), json!({ "type": 14, "indicies": [0, 1] }));
    // A level 8 alone is enough, and the smallest set wins.
    assert_eq!(answer(&mut t, sum(1, 1, 8, &[], &[4, 4, 8])), json!({ "type": 14, "indicies": [2] }));
    // Exactly 7 from 3, 4 and 5.
    assert_eq!(answer(&mut t, sum(1, 0, 7, &[], &[3, 4, 5])), json!({ "type": 14, "indicies": [0, 1] }));
    // A must card counts: 4 of the 8 is already there.
    assert_eq!(answer(&mut t, sum(1, 1, 8, &[4], &[2, 4, 6])), json!({ "type": 14, "indicies": [1] }));
    // A card that counts as 1 or 2 (low and high 16 bits): 1 + 4 = 5 in a sum of exactly 6 needs the 2.
    assert_eq!(answer(&mut t, sum(1, 0, 6, &[], &[1 | 2 << 16, 4])), json!({ "type": 14, "indicies": [0, 1] }));
    // The client picks in the card list (a_sum_is_the_players_choice_in_the_card_list).
    assert!(matches!(t.prompt(&sum(0, 1, 8, &[], &[4, 4, 4])), Prompt::Client(_)));
}

#[test]
fn a_monster_turned_right_after_its_summon_lands_in_its_new_position() {
    // Live (Windows VM, Stumbling): the summoner's client got the summon move in attack position, RunSummon 0x38, the
    // chain, then CardFlipTurn 0x1C to defense, all in one batch. 0x1C waits only for the card manager, so it ran while
    // the summoner's longer summon effect still played, and the monster stood upright on that screen (the opponent's,
    // with a shorter effect, lay it down). Within a batch the summon move carries the position the card turns to.
    let cmd = |id: u32, p: [u32; 4]| yo3_server::duel::command(id, p);
    let mut out = vec![
        cmd(0x1A, [19 | 0x5A9 << 16, 0x116, 0x4002, 0]),
        cmd(0x38, [0, 19, 0, 0]),
        cmd(0x33, [1, 5, 1, 0]),
        cmd(0x34, [0, 0, 1, 0]),
        cmd(0x1C, [0xC002, 0, 0, 0]),
    ];
    yo3_server::translate::settle_positions(&mut out);
    assert_eq!(cmd_of(&out[0]), (0x1A, [19 | 0x5A9 << 16, 0x116, 0xC002, 0]));
    assert_eq!(cmd_of(&out[4]), (0x1C, [0xC002, 0, 0, 0]), "the turn stays (it changes nothing now)");
    // A turn with no summon effect in between, or of another slot, leaves the move as it was.
    let mut out = vec![cmd(0x1A, [19, 0x116, 0x4002, 0]), cmd(0x1C, [0xC002, 0, 0, 0])];
    yo3_server::translate::settle_positions(&mut out);
    assert_eq!(cmd_of(&out[0]).1[2], 0x4002);
    let mut out = vec![cmd(0x1A, [19, 0x116, 0x4002, 0]), cmd(0x38, [0, 19, 0, 0]), cmd(0x1C, [0xC004, 0, 0, 0])];
    yo3_server::translate::settle_positions(&mut out);
    assert_eq!(cmd_of(&out[0]).1[2], 0x4002);
    // A face-down Special Summon shown to the opponent for a moment (a confirm turns it up and back down): the monster
    // stays face down on the move. Settled face up, it arrived face up without its card (the duel check's rule, #79).
    let mut out = vec![
        cmd(0x1A, [80, 0x1B, 0x8005, 0]),
        cmd(0x39, [0x8005, 80, 0, 0]),
        cmd(0x1C, [0xC005, 0, 0, 0]),
        cmd(0x1C, [0x8005, 0, 0, 0]),
    ];
    yo3_server::translate::settle_positions(&mut out);
    assert_eq!(cmd_of(&out[0]).1[2], 0x8005);
}

fn cmd_of(m: &Message) -> (u32, [u32; 4]) {
    cmd(m)
}

#[test]
fn a_monster_that_changes_position_moves_onto_its_own_slot() {
    // Live (VM round): a player's own monster summoned and then turned (Stumbling to defense, Enemy Controller, Goblin
    // Elite Attack Force's own change) stayed upright on that player's screen through every CardFlipTurn 0x1C, on both
    // the Windows client and the headless one, while the other player saw it turn. A card that arrives by a move is
    // drawn in its position (a Set monster lies sideways on its owner's screen), so a monster's turn moves it onto its
    // own slot in the new position first, with its row, then turns it (the turn's sound).
    let mut t = with_cards();
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 0, 1) })]);
    let turned = json!({ "type": 53, "cid": 4100, "controller": 0, "location": 4, "sequence": 0, "prev_position": 1,
        "position": 4 });
    let out: Vec<_> = t.events(&[turned]).iter().map(cmd).collect();
    // Uid 1 (row 100).
    let moved: Vec<_> = out.iter().filter(|(id, _)| *id == 0x1A).map(|(_, p)| (p[0], p[1], p[2])).collect();
    assert_eq!(moved, [(1, 1 << 14, 1 << 14 | 1 << 15)], "{out:?}");
    assert_eq!(out.last(), Some(&(0x1C, [1 << 14 | 1 << 15, 0, 0, 0])));
}

#[test]
fn leaving_the_battle_phase_takes_the_swords_down() {
    // In battle mode the input wait (command 4 mode 3) draws swords over the player's possible attackers (effect
    // 0x3C, DuelBattle 0x4F8A90 keeps it at +0x64); only BattleSelect, BattleAttack and BattleEnd take it down
    // (0x4F8E40). A Battle Phase with no attack left them up into Main Phase 2 and the opponent's turn (live, the VM
    // round): a new phase after a battle phase sends BattleEnd, attack or not.
    let (mut t, _) = translator();
    let ids = |out: Vec<Message>| out.iter().map(cmd).map(|(id, _)| id).collect::<Vec<_>>();
    t.events(&[json!({ "type": 41, "phase": 4 })]);
    assert!(!ids(t.events(&[json!({ "type": 41, "phase": 8 })])).contains(&0xE));
    assert_eq!(ids(t.events(&[json!({ "type": 41, "phase": 0x100 })])), [0xE, 5]);
    // Main Phase 2 to the End Phase: no battle to end.
    assert_eq!(ids(t.events(&[json!({ "type": 41, "phase": 0x200 })])), [5]);
}

#[test]
fn magical_hats_list_of_two_says_how_many_and_two_picks_answer() {
    // Magical Hats (HINTMSG_SPSUMMON, then MSG_SELECT_CARD min 2 max 2 over the Spell/Traps of the Deck): the card
    // list opens as kind 6 (OK needs both picks; the Flash decides at the second, `dlg_cardlist.swf` onCardClick).
    // Live, with one card marked the list showed nothing about a second pick, so the dialog's text now ends with
    // "Select 2 card(s)." (duel prompt text 592, a line break, and the number entry 8, `0x519D60`).
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }] })]);
    t.events(&[json!({ "type": 2, "player": 0, "hint_type": 3, "hint": 509 })]);
    let deck = |seq, cid| card_at(0, 1, seq, cid);
    let select = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 2, "max": 2,
        "selects": [deck(0, 4101), deck(1, 4102), deck(2, 4103), deck(3, 4104), deck(4, 4105), deck(5, 4106)] });
    let out = client_commands(t.prompt(&select));
    assert_eq!(out.iter().find(|c| c.0 == 0x3EF), Some(&(0x3EF, [6, 2, 0, 0])));
    assert!(out.contains(&(0x3ED, [1 << 28 | 25, 2 << 28, 1 << 28 | 592, 8 << 28 | 2])), "{out:x?}");
    assert_eq!(out.last(), Some(&(0x37, [0, 6, 1, 0])));
    t.pick(4);
    t.pick(1);
    assert_eq!(t.dialog_result(2), Some(Prompt::Answer(json!({ "type": 5, "indicies": [4, 1] }))));
}

#[test]
fn a_card_leaving_a_list_zone_is_taken_by_its_id_when_the_mirror_is_out_of_step() {
    // The mirror takes the card at the engine's sequence; if another card sits there (the zones fell out of step),
    // the move must carry the card the engine named, not the stale one (a wrong card's art on the field), and come
    // from where the client has it: the client takes a hand card out of its hand by the move's index, not by uid
    // (0x5000E0 → 0x5005D0). From the engine's index it dropped another card and kept this one in its hand list after
    // it left; the next card into that hand renumbered the list (0x500640 → 0x4FB7F0) and crashed on it (0x516185).
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }, { "cid": 4102 }] })]);
    // The engine says the Spell (4100) leaves hand sequence 1 (the mirror holds 4101 there, 4100 at 0).
    let out = cmds(&t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 1, 10), "to": loc(0, 8, 1, 1) })]));
    // uid 1 holds row 100; its table entry and its move, from hand index 0.
    // A Spell from the hand face-up to a Spell/Trap zone: activated, move kind 4.
    assert_eq!(out[0], (0x48, [0, 4100, 1, 1]));
    assert_eq!(out[1], (1000, [1, 100, 4100, 0x600]));
    assert_eq!(out[2], (0x1A, [1 | 4 << 16, 0xB << 1, 0x400C, 0]));
}

#[test]
fn a_hand_shuffle_reorders_the_hand_on_the_client_too() {
    // MSG_SHUFFLE_HAND (33) {player, cards, cids}: the engine shuffles a hand after showing a card in it (a search's
    // confirm). Its later moves name the new sequences, so the mirror takes the engine's order and the client follows:
    // each hand card's table entry at its new index, then HandShuffle {player} (0x12, DuelCardManager 0x4FF000), which
    // rebuilds the hand from the table's (player, hand, index) entries (0x523DF0) in index order. Missed (live, the
    // CPU's Sangan search), the hands fell out of step and a card left the client's hand from the wrong index.
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }, { "cid": 4102 }] })]);
    let shuffle = |cids: [u32; 3]| json!({ "type": 33, "player": 0, "cards": [1, 2, 3], "cids": cids });
    let out: Vec<_> = t.events(&[shuffle([4102, 4100, 4101])]).iter().map(cmd).collect();
    let hand = |i: u32| 0xB << 8 | i << 16;
    assert_eq!(out, [(1000, [3, 102, 4102, hand(0)]), (1000, [1, 100, 4100, hand(1)]), (1000, [2, 101, 4101, hand(2)]), (0x12, [0, 0, 0, 0])]);
    // The engine's sequences now match: 4102 leaves from index 0, and the others move up.
    let out = cmds(&t.events(&[json!({ "type": 50, "cid": 4102, "from": loc(0, 2, 0, 10), "to": loc(0, 8, 1, 1) })]));
    assert_eq!(out[2], (0x1A, [3 | 4 << 16, 0xB << 1, 0x400C, 0]));
    assert_eq!(out[3..], [(1000, [1, 100, 4100, hand(0)]), (1000, [2, 101, 4101, hand(1)])]);
    // A shuffle that leaves the order as it is sends nothing; one that doesn't match the hand (a count or an id the
    // mirror doesn't have) is ignored rather than guessed.
    assert!(t.events(&[json!({ "type": 33, "player": 0, "cards": [1, 2], "cids": [4100, 4101] })]).is_empty());
    assert!(t.events(&[json!({ "type": 33, "player": 0, "cards": [1, 2], "cids": [4101, 4100, 4109] })]).is_empty());
}

#[test]
fn a_cancelable_list_of_two_names_the_count_too() {
    // A Tribute Summon of a Level 7 can be cancelled (can_cancel), so its list opens as kind 1 (OK needs none) with
    // max 2 (live: Gaia The Fierce Knight over two Marauding Captains showed only "Select the monster(s) as Tribute."):
    // the count line goes on whenever the engine needs two or more picks.
    let mut t = with_cards();
    let tribute = json!({ "type": 20, "player": 0, "can_cancel": true, "min": 2, "max": 2,
        "selects": [card_at(0, 2, 0, 4100), card_at(0, 2, 1, 4101)] });
    let out = listed(&mut t, &tribute);
    assert_eq!(out[0], (0x3EF, [2, 2, 0, 0]));
    assert_eq!(out[5], (0x3ED, [1 << 28 | 18, 2 << 28, 1 << 28 | 592, 8 << 28 | 2]));
    assert_eq!(out[6], (0x37, [0, 1, 1, 0]));
}

/// The client's monster zone 0 holds row 100 face-up attack and the CPU's zone 1 row 200 face-down defense.
fn with_monsters() -> Translator {
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }] })]);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 0, 1) })]);
    t.events(&[json!({ "type": 50, "cid": 4200, "from": loc(1, 2, 0, 10), "to": loc(1, 4, 1, 8) })]);
    t
}

#[test]
fn a_control_swap_trades_the_two_monsters_places() {
    // MSG_SWAP (55) {card1, card2}: Creature Swap's two monsters change sides. The client trades two field slots with
    // CardSwap 0x1B {_, place A, place B} (DuelCardManager 0x4FF000 case 0x1B): both field places (zone < 11), the
    // object in each slot (0x4F8240) moves to the other and takes that place's word as its place and position (+0x82,
    // 0x5000E0 with param_6 1, which leaves hands and piles alone), and the slots are swapped. Each card keeps its own
    // face and position, so each word carries the face of the card arriving there; then the cards' new table entries
    // and the monster records of both zones. Missed (the duel check, seed 6), the client showed each monster on its old
    // owner's side.
    let mut t = with_monsters();
    let out: Vec<_> = t
        .events(&[json!({ "type": 55, "card1": card_at(0, 4, 0, 4100), "card2": { "cid": 4200, "controller": 1, "location": 4, "sequence": 1, "position": 8 } })])
        .iter()
        .map(cmd)
        .collect();
    // Row 200 (uid 11) arrives at the client's zone 0 face-down defense, row 100 (uid 1) at the CPU's zone 1 face-up attack.
    let (a, b) = (1 << 15, 1 | 1 << 1 | 1 << 14);
    assert!(out.contains(&(0x1B, [0, b, a, 0])), "{out:x?}");
    assert!(out.contains(&(1000, [11, 200, 4200, 0])), "{out:x?}");
    assert!(out.contains(&(1000, [1, 100, 4100, 1 | 1 << 8])), "{out:x?}");
    // The face-up monster now on the CPU's side gets its record there; the face-down one none.
    assert!(out.contains(&(0x3EB, [1 | 1 << 8, 1000, 1000, 4100])), "{out:x?}");
}

#[test]
fn set_cards_shuffled_in_place_follow_the_engine() {
    // MSG_SHUFFLE_SET_CARD (36): Magical Hats shuffles the Set cards among their zones. The core's message gives only
    // the old places (ocgcore-wasm pairs them up as {from, to}), so the engine adds `places`: each shuffled zone and the
    // card it holds after the shuffle. Each card that changes zone is traded into place with CardSwap (0x1B), or moved
    // with 0x1A when its new zone is empty; then its table entry. Missed (the duel check, seeds 3, 9, 14, 20, 43, 56,
    // 57), the client showed the cards under the wrong hats.
    let mut t = with_monsters();
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 1, 0, 10), "to": loc(0, 4, 2, 8) })]);
    let shuffle = json!({ "type": 36, "location": 4, "cards": [], "places": [
        { "controller": 0, "location": 4, "sequence": 2, "position": 8, "cid": 4100 },
        { "controller": 0, "location": 4, "sequence": 3, "position": 8, "cid": 4101 },
        { "controller": 0, "location": 4, "sequence": 0, "position": 8, "cid": 0 } ] });
    let out: Vec<_> = t.events(&[shuffle]).iter().map(cmd).collect();
    // Row 100 (uid 1) goes to zone 2, trading with row 101 (uid 2), which goes on to the empty zone 3.
    assert!(out.contains(&(0x1B, [0, 2 << 1 | 1 << 15, 1 << 15, 0])), "{out:x?}");
    assert!(out.contains(&(0x1A, [2, 0, 3 << 1 | 1 << 15, 0])), "{out:x?}");
    assert!(out.contains(&(1000, [1, 100, 4100, 2 << 8])), "{out:x?}");
    assert!(out.contains(&(1000, [2, 101, 4101, 3 << 8])), "{out:x?}");
}

#[test]
fn a_token_that_changes_sides_moves_instead_of_vanishing() {
    // A token leaving the field is gone (CardVanish), but one whose control changes (Snatch Steal on a Sheep Token: a
    // move from one monster zone to the other side's) stays on the field. Missed (the duel check, seed 30), the client
    // lost it.
    let (mut t, _) = translator();
    t.tokens(HashMap::from([("Sheep Token".to_string(), vec![3900])]));
    let to = loc(0, 4, 2, 4);
    t.events(&[json!({ "type": 50, "cid": 0, "name": "Sheep Token", "from": loc(0, 0, 0, 0), "to": to })]);
    let out: Vec<_> = t
        .events(&[json!({ "type": 50, "cid": 0, "name": "Sheep Token", "from": loc(0, 4, 2, 4), "to": loc(1, 4, 1, 4), "reason": 0 })])
        .iter()
        .map(cmd)
        .collect();
    assert!(!out.iter().any(|(id, _)| *id == 0x1F), "{out:x?}");
    assert!(out.contains(&(0x1A, [0x4000, 2 << 1 | 1 << 14 | 1 << 15, 1 | 1 << 1 | 1 << 14 | 1 << 15, 0])), "{out:x?}");
}

#[test]
fn a_graveyard_and_deck_swap_moves_every_card_between_them() {
    // MSG_SWAP_GRAVE_DECK (35) {player, deck_size, returned_to_extra}: Exchange of the Spirit swaps a player's Graveyard and
    // Deck (Extra Deck monsters in the Graveyard go back to the Extra Deck). The sidecar adds the player's `grave` and
    // `extra` as they are afterwards. Each old Graveyard card moves out (to the Deck, or the Extra Deck when the engine's
    // has one more of it), then each new Graveyard card comes in from the Deck in the engine's order. Missed (the duel
    // check, seeds 152, 196, 244, 348, 387), the client's piles kept their old counts.
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 0, 5) })]);
    let swap = json!({ "type": 35, "player": 0, "deck_size": 9, "returned_to_extra": [],
        "grave": [{ "cid": 4105 }, { "cid": 4102 }], "extra": [] });
    let out: Vec<_> = t.events(&[swap]).iter().map(cmd).collect();
    let moves: Vec<_> = out.iter().filter(|(id, _)| *id == 0x1A).map(|(_, p)| (p[0], p[1] >> 1 & 0x1F, p[2] >> 1 & 0x1F, p[2] >> 6 & 0xFF)).collect();
    // Row 100 (uid 1) from the Graveyard (0xE) to the Deck (0xD), then rows 105 and 102 (uids 6, 3) from the Deck to
    // Graveyard indexes 0, 1.
    assert_eq!(moves, [(1, 0xE, 0xD, 0), (6, 0xD, 0xE, 0), (3, 0xD, 0xE, 1)], "{out:x?}");
}

#[test]
fn equips_and_targets_show_as_hover_markers_between_the_cards() {
    // The client draws relations while the pointer is on a face-up field card: 1017 {source place, target place, marker
    // type, 1 add} (pump 0x3F9 → 0x5224E0), the same with 0 removes the entry with all three (0x522530), places as
    // `player | zone << 8`, and 0x26 redraws the hovered card's (DuelFieldManager 0x50A690 → 0x50B1C0). Each link goes
    // both ways, so hovering either card shows it: an equip (MSG_EQUIP 93) with type 2 (the yellow ∞), a lasting target
    // (MSG_CARD_TARGET 96, gone with MSG_CANCEL_TARGET 97) with type 8 (the pink reticle). A card leaving the field takes
    // its links with it. Which type the original used for what is a guess (the client names none).
    let mut t = with_cards();
    let ids = |out: &[Message]| out.iter().map(cmd).filter(|(id, _)| [0x3F9, 0x26].contains(id)).collect::<Vec<_>>();
    // The client's monster (4100) to zone 2, its equip (4101) face-up to Spell/Trap zone 6.
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 2, 1) })]);
    let set = t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 8, 1, 1) })]);
    assert!(ids(&set).is_empty(), "no link yet: {:?}", ids(&set));
    let (monster, equip, cpu) = (2 << 8, 6 << 8, 1 | 1 << 8);
    let out = ids(&t.events(&[json!({ "type": 93, "card": loc(0, 8, 1, 1), "target": loc(0, 4, 2, 1) })]));
    assert_eq!(out, [(0x3F9, [equip, monster, 2, 1]), (0x3F9, [monster, equip, 2, 1]), (0x26, [0; 4])]);
    // A lasting target on the CPU's monster (zone 1), then its end.
    let out = ids(&t.events(&[json!({ "type": 96, "card": loc(0, 8, 1, 1), "target": loc(1, 4, 1, 1) })]));
    assert_eq!(out, [(0x3F9, [equip, cpu, 8, 1]), (0x3F9, [cpu, equip, 8, 1]), (0x26, [0; 4])]);
    let out = ids(&t.events(&[json!({ "type": 97, "card": loc(0, 8, 1, 1), "target": loc(1, 4, 1, 1) })]));
    assert_eq!(out, [(0x3F9, [equip, cpu, 8, 0]), (0x3F9, [cpu, equip, 8, 0]), (0x26, [0; 4])]);
    // Nothing changed: nothing sent.
    assert!(ids(&t.events(&[json!({ "type": 41, "phase": 4 })])).is_empty());
    // The equip goes to the Graveyard: its links go.
    let out = ids(&t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 8, 1, 1), "to": loc(0, 0x10, 0, 1) })]));
    assert_eq!(out, [(0x3F9, [equip, monster, 2, 0]), (0x3F9, [monster, equip, 2, 0]), (0x26, [0; 4])]);
}

#[test]
fn lasting_effects_in_the_field_report_show_as_hover_markers() {
    // The native engine's field report lists the lasting effects of field cards on face-up monsters (`relations`,
    // crates/yo3-engine/src/query.cpp): each is the client's marker of its kind (3 a Field Spell's, 5 a continuous
    // card's, 7 a negation's; guesses from Konami's logs), both ways, while both cards are there; a report without it
    // takes it away (#16).
    let mut t = with_cards();
    let marks = |out: &[Message]| out.iter().map(cmd).filter(|(id, _)| [0x3F9, 0x26].contains(id)).collect::<Vec<_>>();
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 2, 1) })]);
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 8, 5, 1) })]);
    let report = |relations: serde_json::Value| json!({ "type": "field", "monsters": [], "relations": relations });
    let field_spell = json!([{ "from": { "controller": 0, "location": 8, "sequence": 5 }, "to": { "controller": 0, "sequence": 2 }, "kind": 3 }]);
    let (spell, monster) = (10 << 8, 2 << 8);
    let out = marks(&t.events(&[report(field_spell.clone())]));
    assert_eq!(out, [(0x3F9, [spell, monster, 3, 1]), (0x3F9, [monster, spell, 3, 1]), (0x26, [0; 4])]);
    assert!(marks(&t.events(&[report(field_spell)])).is_empty(), "the same again: nothing sent");
    let out = marks(&t.events(&[report(json!([]))]));
    assert_eq!(out, [(0x3F9, [spell, monster, 3, 0]), (0x3F9, [monster, spell, 3, 0]), (0x26, [0; 4])]);
    // A relation to an empty slot draws nothing.
    let stray = json!([{ "from": { "controller": 0, "location": 8, "sequence": 5 }, "to": { "controller": 1, "sequence": 3 }, "kind": 5 }]);
    assert!(marks(&t.events(&[report(stray)])).is_empty());
}

#[test]
fn swords_of_revealing_light_marks_every_monster_it_holds_back() {
    // The engine gives Swords of Revealing Light (4354) no target (it keeps every monster the opponent controls from
    // attacking), so while it lies face up each of the opponent's monsters is marked from it with type 4 (the red circled
    // cross, a guess), both ways, and a monster that arrives later gets its marker too; the markers go with the Swords.
    // Set (face down), it marks nothing.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cards = (100..110).chain(200..210).chain([354]).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let client: Vec<u16> = (100..109).chain([354]).collect();
    let cpu: Vec<u16> = (200..210).collect();
    let (mut t, _) = Translator::new_in_order(0, [&client, &cpu], cards);
    let marks = |out: &[Message]| out.iter().map(cmd).filter(|(id, _)| [0x3F9, 0x26].contains(id)).collect::<Vec<_>>();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4354 }] })]);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }, { "cid": 4201 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4200, "from": loc(1, 2, 0, 10), "to": loc(1, 4, 1, 1) })]);
    // Set: nothing yet.
    let set = t.events(&[json!({ "type": 50, "cid": 4354, "from": loc(0, 2, 0, 10), "to": loc(0, 8, 1, 8) })]);
    assert!(marks(&set).is_empty(), "{:?}", marks(&set));
    let (swords, first, second) = (6 << 8, 1 | 1 << 8, 1 | 2 << 8);
    // Activated (flipped face up): the monster is marked both ways.
    let up = t.events(&[json!({ "type": 70, "code": 4354, "cid": 4354, "controller": 0, "location": 8, "sequence": 1, "chain_size": 1 })]);
    assert_eq!(marks(&up), [(0x3F9, [swords, first, 4, 1]), (0x3F9, [first, swords, 4, 1]), (0x26, [0; 4])], "{:?}", marks(&up));
    // A monster that arrives later is held back too.
    let arrives = t.events(&[json!({ "type": 50, "cid": 4201, "from": loc(1, 2, 0, 10), "to": loc(1, 4, 2, 1) })]);
    assert_eq!(marks(&arrives), [(0x3F9, [swords, second, 4, 1]), (0x3F9, [second, swords, 4, 1]), (0x26, [0; 4])], "{:?}", marks(&arrives));
    // The Swords go: both markers go.
    let gone = t.events(&[json!({ "type": 50, "cid": 4354, "from": loc(0, 8, 1, 1), "to": loc(0, 0x10, 0, 1) })]);
    assert_eq!(marks(&gone).len(), 5, "{:?}", marks(&gone));
    assert!(marks(&gone).iter().filter(|(id, _)| *id == 0x3F9).all(|(_, p)| p[3] == 0), "{:?}", marks(&gone));
}

#[test]
fn a_linked_card_that_changes_place_takes_its_markers_along() {
    // The links follow the cards, not the places: a monster that moves (here to another zone) has its markers re-sent at
    // its new place and removed from the old one.
    let mut t = with_cards();
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 2, 1) })]);
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 8, 1, 1) })]);
    t.events(&[json!({ "type": 93, "card": loc(0, 8, 1, 1), "target": loc(0, 4, 2, 1) })]);
    let out: Vec<_> = t
        .events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 4, 2, 1), "to": loc(0, 4, 3, 1) })])
        .iter()
        .map(cmd)
        .filter(|(id, _)| *id == 0x3F9)
        .collect();
    let (old, new, equip) = (2 << 8, 3 << 8, 6 << 8);
    assert_eq!(
        out,
        [(0x3F9, [equip, old, 2, 0]), (0x3F9, [old, equip, 2, 0]), (0x3F9, [equip, new, 2, 1]), (0x3F9, [new, equip, 2, 1])]
    );
}

#[test]
fn a_field_spell_changes_the_background_and_activations_and_summons_speak() {
    // As Konami's server sent them (227 original duel logs): a Field Spell face up in the Field zone changes the duel
    // field's background (command 7 {its Konami id}, DuelScene -> 0x50CD60), and back (7 {0}) when it leaves; an
    // activation's line (0x47 {player, 0x8000 | uid, step}: 2, then 3, which speaks) and its activation effect (0x22
    // {place as moves give it, Konami id, uid}, DuelScene) come before its ChainSet; a summon's line (0x44 {player,
    // 0x8000 | uid, kind}) before its summon effect.
    let mut t = with_cards();
    let field = |from: serde_json::Value, to: serde_json::Value| json!({ "type": 50, "cid": 4100, "from": from, "to": to });
    let hand = json!({ "controller": 0, "location": 2, "sequence": 0, "position": 10 });
    let zone = json!({ "controller": 0, "location": 8, "sequence": 5, "position": 1 });
    let grave = json!({ "controller": 0, "location": 16, "sequence": 0, "position": 1 });
    let out: Vec<_> = t.events(&[field(hand, zone.clone())]).iter().map(cmd).collect();
    assert_eq!(out.last(), Some(&(7, [4100, 0, 0, 0])), "{out:?}");
    let chaining = json!({ "type": 70, "code": 4100, "cid": 4100, "controller": 0, "location": 8, "sequence": 5, "chain_size": 1 });
    let out: Vec<_> = t.events(&[chaining]).iter().map(cmd).collect();
    let place = 10 << 1 | 1 << 14;
    assert_eq!(
        out,
        [(0x47, [0, 0x8001, 2, 0]), (0x47, [0, 0x8001, 3, 0]), (0x22, [place, 4100, 1, 0]), (0x33, [0, 10, 1, 0])]
    );
    let out: Vec<_> = t.events(&[field(zone, grave)]).iter().map(cmd).collect();
    assert_eq!(out.last(), Some(&(7, [0, 0, 0, 0])), "{out:?}");
    // The CPU's monster in its zone 1 (uid 11), Special Summoned: its line (kind 5), then the summon effect.
    let special = json!({ "type": 62, "code": 4200, "cid": 4200, "controller": 1, "location": 4, "sequence": 1, "position": 1 });
    let out: Vec<_> = t.events(&[special]).iter().map(cmd).collect();
    assert_eq!(out, [(0x44, [1, 0x8000 | 11, 5, 0]), (0x39, [1 | 1 << 1 | 1 << 14, 11, 0, 0])]);
}

#[test]
fn a_sum_is_the_players_choice_in_the_card_list() {
    // MSG_SELECT_SUM (23) {amount, select_max, min, max, selects, selects_must}: cards whose Levels make a total (a
    // Ritual Summon's tributes, Machina Fortress's discards). The client picks them in the card list; picks that don't
    // make the sum bring the list back (the server chose the smallest fit for the player before). Here at least 8
    // (select_max 1) with no card to spare, from Levels 4, 4 and 3, no bound on how many (min and max 0).
    let mut t = with_cards();
    let card = |seq: u32, cid: u32, level: u32| json!({ "code": cid, "cid": cid, "controller": 0, "location": 2, "sequence": seq, "position": 10, "amount": level });
    let sum = json!({ "type": 23, "player": 0, "amount": 8, "select_max": 1, "min": 0, "max": 0, "selects_must": [],
        "selects": [card(0, 4100, 4), card(1, 4101, 4), card(2, 4100, 3)] });
    let out = listed(&mut t, &sum);
    assert_eq!(out.first(), Some(&(0x3EF, [3, 3, 0, 0])), "the list of three, up to three picks: {out:?}");
    // Kind 1: any number of picks, confirmed with a right-click (dlg_cardlist.swf has no OK button: a list closes at
    // max picks, or on a right-click once the kind's minimum, 0 here, is reached; kind 0x27 held Machina Fortress's
    // discards at two picks of six, live). With no hint, the prompt table's 207 about matching the Level.
    assert_eq!(out.last(), Some(&(0x37, [0, 1, 1, 0])), "{out:?}");
    assert!(out.contains(&(0x3ED, [1 << 28 | 207, 0, 0, 0])), "{out:?}");
    // 4 + 3 = 7 is short: the list again, with its text.
    t.pick(0);
    t.pick(2);
    let Some(Prompt::Client(again)) = t.dialog_result(2) else { panic!("the list again") };
    assert!(again.iter().filter(|m| m.get("id").is_some()).map(cmd).any(|c| c == (0x3ED, [1 << 28 | 207, 0, 0, 0])));
    // 4 + 4 = 8.
    t.pick(1);
    t.pick(0);
    assert_eq!(t.dialog_result(2), Some(Prompt::Answer(json!({ "type": 14, "indicies": [1, 0] }))));
    // The duel check's round trip finds the sum the client can give.
    assert!(matches!(t.prompt(&sum), Prompt::Client(_)));
    assert_eq!(t.unreachable_answers(), Vec::<String>::new());
}

#[test]
fn a_sum_nothing_can_make_gets_no_window() {
    // A list no picks satisfy would hold the player forever: the automatic answer goes instead (the core refuses it,
    // and the repeated prompt ends the duel, robustness_contract.rs).
    let mut t = with_cards();
    let card = json!({ "code": 4100, "cid": 4100, "controller": 0, "location": 2, "sequence": 0, "position": 10, "amount": 1 });
    let sum = json!({ "type": 23, "player": 0, "amount": 100, "select_max": 1, "min": 1, "max": 1, "selects_must": [], "selects": [card] });
    assert!(matches!(t.prompt(&sum), Prompt::Answer(_)));
}

#[test]
fn cards_put_back_in_an_order_are_ordered_in_the_card_list() {
    // MSG_SORT_CARD (25) {player, cards}: the player orders cards (Big Eye: the Deck's top five). The card list orders
    // picks itself: dlg_cardlist.swf's onCardClick pushes each clicked card's position (a badge 1..N, a second click
    // takes it back) and decides at selMax picks; kind 6 needs all of max (0x4C72D0). Since v0.1.69 the prompt is one
    // server line saying the cards are dragged into order and which goes on top (the game's text 245 with
    // "Select %d card(s)." overflowed the window's one-line box): `texts::sort_words`.
    let mut t = with_cards();
    let sort = json!({ "type": 25, "player": 0,
        "cards": [card_at(0, 1, 9, 4105), card_at(0, 1, 8, 4106), card_at(0, 1, 7, 4107)] });
    let prompt = t.prompt(&sort);
    assert_eq!(server_texts(&prompt).into_iter().map(|(_, s)| s).collect::<Vec<_>>(),
        ["Drag the cards into order: card 1 goes on top of the Deck."]);
    assert_eq!(
        commands_any_text(prompt),
        [
            (0x3EF, [3, 3, 0, 0]),
            (0x3F1, [0x6D, 0x6D, 0x6D, 0]), // 0x20: an order
            (0x3F2, [105, 106, 107, 0]),
            (0x3F3, [0, 0, 0, 0]),
            (0x3EC, [1, 0, 0, 0]),
            (0x3ED, [1 << 28 | SERVER_TEXT, 0, 0, 0]),
            (0x37, [0, 6, 1, 0]),
        ]
    );
    // Clicked third, first, second: the engine's answer gives each card its rank (byte i = card i's place, 0 first;
    // playerop.cpp SortCard, processor.cpp's sort_decktop `tc[returns[i]] = card i`).
    t.pick(2);
    t.pick(0);
    t.pick(1);
    assert_eq!(t.dialog_result(3), Some(Prompt::Answer(json!({ "type": 15, "order": [1, 2, 0] }))));
}

#[test]
fn more_cards_than_can_be_dragged_say_to_pick_them_in_order() {
    // The ordering movie drags two to five cards (dlg_cardlist.swf shows five at once): Multiple Destruction's hand of
    // six said "Drag the cards into order" over a list picked by clicks. The game's own text 245 says it.
    let mut t = with_cards();
    for n in [1, 6] {
        let sort = json!({ "type": 25, "player": 0, "cards": (0..n).map(|i| card_at(0, 1, 9 - i, 4105)).collect::<Vec<_>>() });
        let prompt = t.prompt(&sort);
        assert_eq!(server_texts(&prompt), []);
        assert!(client_commands(prompt).contains(&(0x3ED, [1 << 28 | 245, 0, 0, 0])), "{n} cards");
    }
}

#[test]
fn a_choice_that_can_take_every_card_is_not_an_order() {
    // Ra's Disciple with two left in the Deck (1 to 2 of 2), Nimble Momonga, Soul Charge, Pot of Avarice with five
    // monsters (5 of 5): the connection DLL took any list with as many picks as cards for an order, so all of them
    // opened chosen and none could be left out (a player's reports, 2026-12-29). Only an order carries 0x20 (the DLL's
    // yo3_places_order): a choice starts with nothing picked, whatever its numbers.
    let mut t = with_cards();
    for (min, kind) in [(1, 0x27), (2, 6)] {
        let select = json!({ "type": 15, "player": 0, "can_cancel": false, "min": min, "max": 2,
            "selects": [card_at(0, 1, 0, 4105), card_at(0, 1, 1, 4106)] });
        let out = client_commands(t.prompt(&select));
        assert!(out.contains(&(0x3EF, [2, 2, 0, 0])) && out.contains(&(0x3F1, [0x4D, 0x4D, 0, 0])), "{out:?}");
        assert!(matches!(out.last(), Some(&(0x37, [0, k, _, 0])) if k == kind), "{out:?}");
    }
    // The player's one pick of the two is taken as it is.
    let select = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 2,
        "selects": [card_at(0, 1, 0, 4105), card_at(0, 1, 1, 4106)] });
    t.prompt(&select);
    t.pick(1);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 5, "indicies": [1] }))));
}

#[test]
fn one_card_looked_at_on_the_deck_is_still_shown() {
    // Card Advance with 1 declared: Duel.SortDecktop(tp,tp,1) sends MSG_SORT_CARD with one card. Answering it for the
    // player hid the card they had chosen to look at; the card list shows it, one pick (its only place) answers.
    let mut t = with_cards();
    let one = json!({ "type": 25, "player": 0, "cards": [card_at(0, 1, 9, 4105)] });
    let out = client_commands(t.prompt(&one));
    assert_eq!(out.first(), Some(&(0x3EF, [1, 1, 0, 0])), "{out:?}");
    assert_eq!(out.last(), Some(&(0x37, [0, 39, 1, 0])), "the one-pick card list");
    t.pick(0);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 15, "order": [0] }))));
}

#[test]
fn chain_links_triggered_together_are_ordered_by_the_player() {
    // MSG_SORT_CHAIN (21): the same ordered list, the first pick becoming chain link 1 (the core sorts the chain by the
    // ranks, processor.cpp). An incomplete or repeated order keeps the engine's own.
    let mut t = with_cards();
    let sort = json!({ "type": 21, "player": 0, "cards": [card_at(0, 4, 0, 4105), card_at(0, 4, 1, 4106)] });
    let out = client_commands(t.prompt(&sort));
    assert!(out.contains(&(0x3F1, [0x60, 0x60, 0, 0])), "marked as an order: {out:?}");
    assert_eq!(out.last(), Some(&(0x37, [0, 6, 1, 0])));
    t.pick(1);
    t.pick(1);
    assert_eq!(t.dialog_result(2), Some(Prompt::Answer(json!({ "type": 15, "order": null }))));
    // A single card needs no order.
    let one = json!({ "type": 21, "player": 0, "cards": [card_at(0, 4, 0, 4105)] });
    assert_eq!(t.prompt(&one), Prompt::Answer(json!({ "type": 15, "order": null })));
}

#[test]
fn disabled_zones_show_as_unusable() {
    // MSG_FIELD_DISABLED (56) {field_mask}: per player (× 16) monster zones bits 0-4 and Spell/Trap zones 8-12, set when
    // disabled (processor.cpp refresh_location_info_instant). The client's 1006 {mask} (pump 0x522A50 → engine +0x124)
    // has its own side in the low half and the opponent's in the high half, bits 0-4 the monster zones and 5-9 the
    // Spell/Trap zones, set when usable; DuelFieldManager reads it on the next 0x26 (0x50AA90) and DuelInvalidZone draws
    // a newly unusable zone (effect 0x2D) and a restored one (0x2E). Konami's logs: 0x3FF03FF at the opening, a Trap
    // Monster's Spell/Trap zone cleared while it stands as a monster.
    let mut t = with_cards();
    // Ground Collapse on the CPU's monster zones 1 and 2 and the client's Spell/Trap zone 4 (EDOPro sequences).
    let out: Vec<_> = t.events(&[json!({ "type": 56, "field_mask": (1u32 << 17 | 1 << 18) | 1 << 12 })]).iter().map(cmd).collect();
    assert_eq!(out, [(1006, [0x3FF & !(1 << 9) | (0x3FF & !0b110) << 16, 0, 0, 0]), (0x26, [0, 0, 0, 0])]);
    // All usable again.
    let out: Vec<_> = t.events(&[json!({ "type": 56, "field_mask": 0 })]).iter().map(cmd).collect();
    assert_eq!(out[0], (1006, [0x3FF03FF, 0, 0, 0]));
}

#[test]
fn a_set_card_shown_to_the_player_flips_up_and_back() {
    // MSG_CONFIRM_CARDS (31) {player: who is shown, cards} with a face-down field card the client can't see (Stern
    // Mystic's flip effect, Mind Crush-like looks): Konami's server sent the table entry with the row, CardCheat 0x1D
    // {place word | 0x4000, Konami id, uid} (the card object reloads its face, 0x4FF000), CardFlipTurn 0x1C face up,
    // then the entry back, CardCheat and the flip face down. Between them CardLockon 0x19 {player, zone, 2} pops the
    // card up. The owner's own view and a face-up card need nothing.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4201 }] })]);
    // The opponent Sets row 201 in monster zone 2 (face-down defense) and a Spell/Trap in its zone 3.
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4202 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4201, "from": loc(1, 2, 0, 10), "to": loc(1, 4, 2, 8) })]);
    t.events(&[json!({ "type": 50, "cid": 4202, "from": loc(1, 2, 0, 10), "to": loc(1, 8, 3, 10) })]);
    let shown = |cards: Vec<serde_json::Value>| json!({ "type": 31, "player": 0, "cards": cards });
    let out: Vec<_> = t.events(&[shown(vec![card_at(1, 4, 2, 4201)])]).iter().map(cmd).collect();
    // Face-down defense in zone 2: move place word 1 | 2 << 1 | 0x8000; face up adds 0x4000.
    let (down, up) = (1 | 2 << 1 | 0x8000, 1 | 2 << 1 | 0xC000);
    assert_eq!(
        out,
        [
            (1000, [12, 201, 4201, 1 | 2 << 8]),
            (0x1D, [up, 4201, 12, 0]),
            (0x1C, [up, 0, 0, 0]),
            (0x19, [1, 2, 2, 0]),
            (1000, [12, 0, 0, 1 | 2 << 8]),
            (0x1D, [down, 0, 12, 0]),
            (0x1C, [down, 0, 0, 0]),
        ]
    );
    // The Set Spell/Trap (zone 3 + 5): face down, no defense bit.
    let out: Vec<_> = t.events(&[shown(vec![card_at(1, 8, 3, 4202)])]).iter().map(cmd).collect();
    assert_eq!(out[2], (0x1C, [1 | 8 << 1 | 0x4000, 0, 0, 0]));
    // Shown to the opponent (player 1), or the client's own card: nothing.
    assert!(t.events(&[json!({ "type": 31, "player": 1, "cards": [card_at(1, 4, 2, 4201)] })]).is_empty());
}

#[test]
fn the_decks_revealed_top_cards_turn_over_on_the_pile() {
    // MSG_CONFIRM_DECKTOP (30) {player, cards} (Reversal Quiz, A Cat of Ill Omen): both players see the cards. Konami's
    // server (659 times in its logs) pointed the Deck's index 0 at the card (1000 {uid, row, id, player | 0xD << 8}),
    // DeckReset 0x16 once, CardCheat 0x1D {0x4000 | 0xD << 1 | player, id, uid}, DeckFlipTop 0x17 {player, 0xD} (the
    // pile's top turns over from the table's index 0, 0x4FF000 case 0x17) and the popup CardLockon 0x19 {player, 0xD,
    // 2}; then the top turns back and index 0 gets its entry again. The client's deck pile is otherwise never
    // renumbered, so the entry put back is the last one sent for that place.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    // The opponent's Deck (uids 11-20, hidden): its top two revealed, rows 207 and 203.
    let reveal = json!({ "type": 30, "player": 1, "cards": [card_at(1, 1, 9, 4207), card_at(1, 1, 8, 4203)] });
    let out: Vec<_> = t.events(&[reveal]).iter().map(cmd).collect();
    let deck0 = 1 | 0xD << 8;
    let up = 0x4000 | 0xD << 1 | 1;
    assert_eq!(
        out[..9],
        [
            (1000, [18, 207, 4207, deck0]),
            (0x16, [1, 0xD, 0, 0]),
            (0x1D, [up, 4207, 18, 0]),
            (0x17, [1, 0xD, 0, 0]),
            (0x19, [1, 0xD, 2, 0]),
            (0x17, [1, 0xD, 0, 0]),
            // Index 0's entry from the opening, hidden: uid 11, no row.
            (1000, [11, 0, 0, deck0]),
            (0x16, [1, 0xD, 0, 0]),
            (1000, [14, 203, 4203, deck0]),
        ]
    );
    assert_eq!(out.len(), 15, "{out:?}");
}

#[test]
fn a_face_up_deck_shows_its_top_card() {
    // Convulsion of Nature (EFFECT_REVERSE_DECK): MSG_REVERSE_DECK (37) turns both Decks over and MSG_DECK_TOP (38)
    // {player, count 0, cid, position face-up} names each top card, again after every change while they are turned
    // (processor.cpp, operations.cpp). The client's pile shows its top card's face when the table entry at index 0 has
    // the public flag (uid top byte; 0x4FE4D0 on DeckReset 0x16), as for a Graveyard. Turned back, the entry loses the
    // flag (and its row, for a hidden Deck).
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    // While reversed the cards keep their face-down position (field.cpp reverse_deck only reorders): the top is public
    // anyway. Outside a reversal only a card turned in the Deck (ReverseInDeck, face-up defense) is.
    let top = |p: u32, cid: u32| json!({ "type": 38, "player": p, "count": 0, "cid": cid, "position": 10 });
    let out: Vec<_> = t.events(&[json!({ "type": 37 }), top(0, 4105), top(1, 4206)]).iter().map(cmd).collect();
    assert_eq!(
        out,
        [(1000, [6 | 1 << 24, 105, 4105, 0xD << 8]), (0x16, [0, 0xD, 0, 0]), (1000, [17 | 1 << 24, 206, 4206, 1 | 0xD << 8]), (0x16, [1, 0xD, 0, 0])]
    );
    // A face-down top outside a reversal stays hidden.
    let mut quiet = t.clone();
    quiet.events(&[json!({ "type": 37 })]);
    assert!(quiet.events(&[top(0, 4105)]).iter().all(|m| cmd(m).0 != 1000 || cmd(m).1[0] & 1 << 24 == 0));
    // Turned back: both tops hidden again (the opponent's without a row).
    let out: Vec<_> = t.events(&[json!({ "type": 37 })]).iter().map(cmd).collect();
    assert_eq!(out, [(1000, [6, 105, 4105, 0xD << 8]), (0x16, [0, 0xD, 0, 0]), (1000, [17, 0, 0, 1 | 0xD << 8]), (0x16, [1, 0xD, 0, 0])]);
}

#[test]
fn a_zone_an_effect_disables_or_moves_to_is_the_players_click() {
    // MSG_SELECT_DISFIELD (24) {count, field_mask}: Ground Collapse and the other zone-disabling cards, Senet Switch's move
    // (hint 571 HINTMSG_TOZONE). The client has no zone dialog, but every zone, empty or not, is a click target
    // (0x509CD0) whose click sends the card command of the command map's entry keyed as a card on that zone would be
    // (monster zones zone 0, Spell/Trap zones zone 5, the index in bits 16-23; 0x50B510 → 0x4F9510): duelRequestName 2
    // {CommandID, player, position: the zone, index 0} (live 2026-11-13: an empty monster zone 2).
    // First an OK dialog with the client's own prompt (155 monster zones, 324 Spell/Trap zones, 472 a move to an
    // adjacent zone), then the zones as the map, a click each until `count`.
    let mut t = with_cards();
    // Two monster zones on either side; the client's zone 0 and the CPU's zone 1 are taken.
    let disable = json!({ "type": 24, "player": 0, "count": 2, "field_mask": !(0x1Fu32 | 0x1F << 16) | 1 | 1 << 17 });
    let out = client_commands(t.prompt(&disable));
    assert_eq!(out, [(0x3EC, [1, 0, 0, 0]), (0x3ED, [1 << 28 | 155, 0, 0, 0]), (0x36, [0, 1, 0, 0])]);
    let Some(Prompt::Client(out)) = t.dialog_result(0) else { panic!("the zones to click") };
    let map = &out[0];
    assert_eq!(cmd(&out[1]), (4, [2, 0, 0, 0]), "waits for the click in the main mode");
    let data = match map.get("COMIDDATA") { Some(Value::Bin(b)) => b.clone(), other => panic!("{other:?}") };
    let mut keys: Vec<u32> = data.chunks(8).map(|c| u32::from_be_bytes(c[..4].try_into().unwrap())).collect();
    keys.sort_unstable_by_key(|k| (k & 0xFF, *k));
    // Free: the client's zones 1-4 (side 0) and the CPU's 0, 2, 3, 4 (side 1), keyed side | index << 16.
    assert_eq!(keys, [0x1_0000, 0x2_0000, 0x3_0000, 0x4_0000, 1, 0x2_0001, 0x3_0001, 0x4_0001]);
    let click = |player: u32, zone: u32| CardCommand { command: 4, player, zone, index: 0 };
    // A taken zone is no answer: the zones again.
    assert!(matches!(t.command(click(0, 0)), Some(Prompt::Client(_))));
    // The client's zone 3, then the CPU's zone 2.
    assert!(matches!(t.command(click(0, 3)), Some(Prompt::Client(_))));
    assert_eq!(
        t.command(click(1, 2)),
        Some(Prompt::Answer(json!({ "type": 9, "places": [
            { "player": 0, "location": 4, "sequence": 3 }, { "player": 1, "location": 4, "sequence": 2 }] })))
    );
    // A move to an adjacent zone (hint 571): prompt 472.
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 571 })]);
    let adjacent = json!({ "type": 24, "player": 0, "count": 1, "field_mask": !0b1010u32 });
    let out = client_commands(t.prompt(&adjacent));
    assert_eq!(out[1], (0x3ED, [1 << 28 | 472, 0, 0, 0]));
}

#[test]
fn a_card_revealed_to_activate_speaks_its_line() {
    // DuelCutin 0x505A70 case 0x46 {player, 1, Konami id}: the avatar's speech slot 19, and the next 0x47 (the
    // activation line) stays silent (+0x68). Konami's logs (302 times): before a Set Spell/Trap turns face up to activate
    // (0x46, then the flip), and after the chain link's ChainSet for a hand card's effect.
    let mut t = with_cards();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4102 }, { "cid": 4103 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4102, "from": loc(0, 2, 0, 10), "to": loc(0, 8, 1, 10) })]);
    // The Set card turns face up (MSG_POS_CHANGE 53): 0x46 first.
    let out: Vec<_> = t.events(&[json!({ "type": 53, "cid": 4102, "controller": 0, "location": 8, "sequence": 1,
        "position": 1, "previous_position": 10 })]).iter().map(cmd).collect();
    assert_eq!(out[0], (0x46, [0, 1, 4102, 0]), "{out:?}");
    // A hand monster's effect (MSG_CHAINING 70 at the hand): after its ChainSet.
    let out: Vec<_> = t.events(&[json!({ "type": 70, "cid": 4103, "controller": 0, "location": 2, "sequence": 1,
        "triggering_controller": 0, "triggering_location": 2, "triggering_sequence": 1, "chain_size": 1 })]).iter().map(cmd).collect();
    let chain_set = out.iter().position(|(id, _)| *id == 0x33).expect("ChainSet");
    assert_eq!(out[chain_set + 1], (0x46, [0, 1, 4103, 0]), "{out:?}");
    // A Spell/Trap turning face up again (already face up) or a monster flip: no 0x46.
    let out: Vec<_> = t.events(&[json!({ "type": 53, "cid": 4102, "controller": 0, "location": 8, "sequence": 1,
        "position": 1, "previous_position": 1 })]).iter().map(cmd).collect();
    assert!(!out.iter().any(|(id, _)| *id == 0x46), "{out:?}");
}

#[test]
fn a_token_equipped_as_a_card_vanishes_when_it_leaves() {
    // Allure Queen LV3 equips an opponent's monster to itself, a token too: the token moves into her controller's
    // Spell/Trap zone, and leaves the duel from there when she does (MSG_MOVE to location 0). It shattered only from a
    // monster zone, so the client kept a token in the Spell/Trap zone (the card sweep, Allure Queen LV3 seed 3240).
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let mut cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    cids.insert(300, CardStats { cid: 3902, atk: 0, def: 0, level: 1, attribute: 5, race: 11 });
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::new_in_order(0, [&client, &cpu], cids);
    t.tokens(HashMap::from([("Sheep Token".to_string(), vec![300])]));
    let sheep = |from: serde_json::Value, to: serde_json::Value| json!({ "type": 50, "code": 73915052, "cid": 0,
        "name": "Sheep Token", "from": from, "to": to, "reason": 0 });
    let nowhere = json!({ "controller": 0, "location": 0, "sequence": 0, "position": 0 });
    t.events(&[sheep(nowhere.clone(), loc(0, 4, 2, 4))]);
    // Equipped to the CPU's monster: into the CPU's Spell/Trap zone 0.
    t.events(&[sheep(loc(0, 4, 2, 4), loc(1, 8, 0, 5))]);
    let out: Vec<_> = t.events(&[sheep(loc(1, 8, 0, 5), nowhere)]).iter().map(cmd).collect();
    assert_eq!(out, [(0x1F, [1, 5, 0, 0])], "it shatters off its Spell/Trap zone");
}

#[test]
fn options_without_a_label_are_worded_by_the_server() {
    // A card's options the client has no label for: the Select dialog (0x36 kind 4, 0x4C5880) with the engine's own
    // text for each (the card's strings, `option_texts`) as its labels, sent ahead as the server's texts (duel prompt
    // ids 0x3F00 + slot, which the connection DLL answers: the Select dialog keeps 14 bits of a label, 0x4C592E). An
    // option with a client label keeps it. The answer is the label's index, as for the client's own labels.
    let mut t = with_cards();
    let card = json!({ "type": 14, "player": 0, "options": [4100u64 << 20, 4100u64 << 20 | 1, 60], "option_cids": [4100, 4100, 0],
        "option_texts": ["Add 1 card to your hand", "Destroy 1 <card> & more", ""] });
    let prompt = t.prompt(&card);
    let texts = server_texts(&prompt);
    assert_eq!(texts, [(0x3F00, "Add 1 card to your hand".into()), (0x3F01, "Destroy 1 &lt;card&gt; &amp; more".into())]);
    assert_eq!(
        client_commands(prompt),
        [
            (0x3EF, [3, 0, 0, 0]),
            (0x3F0, [0x8000 | 0x3F00, 0x8000 | 0x3F01, 0x8000 | 400, 0]),
            (0x3EC, [1, 0, 0, 0]),
            (0x3ED, [1 << 28 | 276, 0, 0, 0]),
            (0x36, [4, 1, 0, 0]),
        ]
    );
    assert!(t.take_notes().is_empty(), "no chat lines");
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 4, "index": 1 }))));
    // The slots go round: the next text takes the next id. A label is one line: a longer text is cut at a word, with
    // "…" (live: Pyramid Energy's options showed 57 of their 61 characters).
    let long = "Increase the ATK of all face-up monsters on your field by 200";
    let again = t.prompt(&json!({ "type": 14, "player": 0, "options": [4100u64 << 20, 61], "option_texts": [long, ""] }));
    assert_eq!(server_texts(&again), [(0x3F02, "Increase the ATK of all face-up monsters on your field…".into())]);
}

#[test]
fn edopros_own_option_words_get_labels_too() {
    // "Add it to your hand, or Special Summon it" (utility.lua's aux.ToHandOrElse: The True Name and 129 others) mixes
    // EDOPro's own string 573 with the card's. The engine has no text for the first, so the card list asked with two
    // copies of the card and "2: Special Summon it" in the chat alone (a player's report, 2026-12-29).
    let mut t = with_cards();
    let ask = |options: serde_json::Value, texts: serde_json::Value| json!({ "type": 14, "player": 0, "options": options, "option_cids": [0, 4100], "option_texts": texts });
    let prompt = t.prompt(&ask(json!([573, 4100u64 << 20 | 3]), json!(["", "Special Summon it"])));
    assert_eq!(server_texts(&prompt), [(0x3F00, "Add to your hand".into()), (0x3F01, "Special Summon it".into())]);
    assert_eq!(client_commands(prompt)[1], (0x3F0, [0x8000 | 0x3F00, 0x8000 | 0x3F01, 0, 0]));
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 4, "index": 1 }))));
    let prompt = t.prompt(&ask(json!([573, 574]), json!(["", ""])));
    assert_eq!(server_texts(&prompt).into_iter().map(|(_, text)| text).collect::<Vec<_>>(), ["Add to your hand", "Send to the Graveyard"]);
    // The only one there is needs no window, as before.
    assert_eq!(t.prompt(&json!({ "type": 14, "player": 0, "options": [573], "option_texts": [""] })), Prompt::Answer(json!({ "type": 4, "index": 0 })));
}

#[test]
fn every_option_edopros_scripts_name_by_number_has_words() {
    // The numbers the card scripts pass to Duel.SelectOption and SelectEffect: one without words here is a choice between
    // unnamed cards. Skipped without the scripts (engine/fetch.sh).
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/vendor/CardScripts");
    let mut files = vec![root.join("utility.lua")];
    for folder in ["official", "unofficial", "goat", "pre-release"] {
        files.extend(std::fs::read_dir(root.join(folder)).into_iter().flatten().filter_map(Result::ok).map(|e| e.path()));
    }
    let mut missing = std::collections::BTreeMap::new();
    for file in files {
        let Ok(script) = std::fs::read(&file) else { continue };
        for line in String::from_utf8_lossy(&script).lines() {
            for call in ["SelectOption(", "SelectEffect("] {
                let Some((_, args)) = line.split_once(call) else { continue };
                let numbers = args.split(|c: char| !c.is_alphanumeric() && c != '_' && c != '.').filter_map(|w| w.parse::<u64>().ok());
                for n in numbers.filter(|n| (60..5000).contains(n)) {
                    if !yo3_server::translate::system_option_named(n) { missing.insert(n, file.display().to_string()); }
                }
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn an_effect_in_the_battle_phase_takes_the_swords_down() {
    // The swords over the possible attackers (effect 0x3C at DuelBattle +0x64) go only with an attack or the Battle
    // Phase's end, so those over monsters Tributed for Obelisk's effect hung over empty zones (a player's report,
    // 2026-12-29). An activation before any attack takes them down on every screen; the next battle question draws them again.
    let (mut t, _) = translator();
    let phase = |t: &mut Translator, phase: u32| t.events(&[json!({ "type": 41, "phase": phase })]).iter().map(cmd).collect::<Vec<_>>();
    let activation = json!({ "type": 70, "code": 4200, "cid": 4200, "controller": 1, "location": 4, "sequence": 1,
        "position": 1, "chain_size": 1, "description": 0 });
    let down = |out: &[(u32, [u32; 4])]| out.iter().filter(|c| **c == (0x5FB, [0; 4])).count();
    phase(&mut t, 4);
    let main: Vec<_> = t.events(std::slice::from_ref(&activation)).iter().map(cmd).collect();
    assert_eq!(down(&main), 0, "no swords in a Main Phase");
    t.events(&[json!({ "type": 74 })]);
    phase(&mut t, 8);
    let battle: Vec<_> = t.events(std::slice::from_ref(&activation)).iter().map(cmd).collect();
    assert_eq!(battle[0], (0x5FB, [0; 4]), "before the cost and the effect: {battle:?}");
}

#[test]
fn options_beyond_the_dialogs_four_labels_are_asked_a_page_at_a_time() {
    // More options than the Select dialog's four labels (0x4C5880 shows four): pages of three, worded as the dialog's
    // labels, with "More choices (page/pages)" as the fourth; the last page's goes back to the first (#16). Before,
    // the card list with the texts in the chat window.
    let mut t = with_cards();
    let seven: Vec<u64> = (0..7).map(|n| 4100u64 << 20 | n).collect();
    let card = json!({ "type": 14, "player": 0, "options": seven, "option_cids": vec![4100; 7],
        "option_texts": ["A", "B", "C", "D", "E", "F", "G"] });
    let labels = |p: &Prompt| server_texts(p).into_iter().map(|(_, s)| s).collect::<Vec<_>>();
    let select = |p: Prompt| client_commands(p).into_iter().filter(|(id, _)| matches!(id, 0x3EF | 0x36)).collect::<Vec<_>>();
    let first = t.prompt(&card);
    assert_eq!(labels(&first), ["A", "B", "C", "More choices (1/3)"]);
    assert_eq!(select(first), [(0x3EF, [4, 0, 0, 0]), (0x36, [4, 1, 0, 0])]);
    assert!(t.take_notes().is_empty(), "no chat lines");
    // "More choices": the next page; its options answer by their place in the engine's list.
    let Some(second) = t.dialog_result(3) else { panic!("the second page") };
    assert_eq!(labels(&second), ["D", "E", "F", "More choices (2/3)"]);
    let Some(third) = t.dialog_result(3) else { panic!("the third page") };
    assert_eq!(labels(&third), ["G", "More choices (3/3)"]);
    let Some(again) = t.dialog_result(1) else { panic!("back to the first page") };
    assert_eq!(labels(&again), ["A", "B", "C", "More choices (1/3)"]);
    t.dialog_result(3);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 4, "index": 4 }))), "E");
    // An option with no words keeps the card list, its texts in the chat window.
    let mut t = with_cards();
    let five: Vec<u64> = (0..5).map(|n| 4100u64 << 20 | n).collect();
    let unworded = json!({ "type": 14, "player": 0, "options": five, "option_cids": vec![4100; 5], "option_texts": ["A", "B", "", "D", "E"] });
    assert!(matches!(t.prompt(&unworded), Prompt::Client(_)));
    assert_eq!(t.take_notes(), ["1: A", "2: B", "4: D", "5: E"]);
}

#[test]
fn deck_top_cards_shown_to_the_player_turn_over_on_the_pile_too() {
    // Ancient Telescope and the other looks at a Deck's top cards show them with MSG_CONFIRM_CARDS (31) on Deck places
    // (sequence 0 is the bottom), to one player: the same reveal as MSG_CONFIRM_DECKTOP on the pile, for that player only.
    // A Deck card shown from elsewhere in it (a searched card on its way to the hand) keeps waiting to reach the hand.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    let look = |player: u32| json!({ "type": 31, "player": player, "cards": [card_at(1, 1, 9, 4207), card_at(1, 1, 8, 4203)] });
    let out: Vec<_> = t.events(&[look(0)]).iter().map(cmd).collect();
    assert_eq!(out[..5], [(1000, [18, 207, 4207, 1 | 0xD << 8]), (0x16, [1, 0xD, 0, 0]), (0x1D, [0x4000 | 0xD << 1 | 1, 4207, 18, 0]),
        (0x17, [1, 0xD, 0, 0]), (0x19, [1, 0xD, 2, 0])]);
    // Shown to the opponent: the client sees nothing.
    assert!(t.events(&[look(1)]).is_empty());
    // A card from the middle of the Deck: no pile reveal.
    assert!(t.events(&[json!({ "type": 31, "player": 0, "cards": [card_at(1, 1, 3, 4204)] })]).is_empty());
}

/// The summon commands only: the DuelSummon family (0x2A-0x32), RunSummon/RunSpSummon, RunFusion and the summon line.
fn summon_show(out: &[Message]) -> Vec<(u32, [u32; 4])> {
    out.iter().map(cmd).filter(|(id, _)| matches!(id, 0x2A..=0x32 | 0x38 | 0x39 | 0x3A | 0x44 | 1015 | 1016)).collect()
}

/// A translator with the client's extra deck rows 150 and 151, cid 4101 a Tuner, and 4100 (uid 1) and 4101 (uid 2)
/// face up in monster zones 1 and 2; the uid of extra deck row 150.
fn with_materials() -> (Translator, u32) {
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: if r == 101 { 3 } else { 4 }, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).chain([150, 151]).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::new_in_order(0, [&client, &cpu], cids);
    let table = t.extra_decks([&[150, 151][..], &[][..]]);
    let uid = table.iter().map(cmd).find(|(id, p)| *id == 1000 && p[1] == 150).map(|(_, p)| p[0]).expect("row 150's entry");
    t.tuners([4101].into());
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }] })]);
    for (cid, seq) in [(4100, 1), (4101, 2)] {
        t.events(&[json!({ "type": 50, "cid": cid, "reason": 0x10, "from": loc(0, 2, 0, 10), "to": loc(0, 4, seq, 1) })]);
    }
    (t, uid)
}

#[test]
fn a_tribute_summon_plays_its_tribute() {
    // DuelSummon 0x5165A0: TributeSet 0x2A {player, zone (11 the hand), the tribute's uid, 0} marks it (effect 0x25),
    // TributeRun 0x2C the same plays its tribute effect (0x24) before it goes; the summon line has kind 1 (Konami's
    // logs, 40 Tribute Summons: the Set, the line, the Run, the tribute's move, the summoned card's, RunSummon).
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4100, "reason": 0x10, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 2, 1) })]);
    let out = t.events(&[
        json!({ "type": 50, "cid": 4100, "reason": 0x12, "from": loc(0, 4, 2, 1), "to": loc(0, 16, 0, 1) }),
        // The engine's reason for a Tribute Summon's arrival has no summon bit (live): the line still has kind 1.
        json!({ "type": 50, "cid": 4101, "reason": 0, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 2, 1) }),
        json!({ "type": 60, "cid": 4101, "controller": 0, "location": 4, "sequence": 2, "position": 1 }),
    ]);
    assert_eq!(
        summon_show(&out),
        [(0x2A, [0, 2, 1, 0]), (0x2C, [0, 2, 1, 0]), (0x44, [0, 0x8000 | 2, 1, 0]), (0x38, [2 << 1 | 1 << 14, 2, 0, 0])]
    );
    // A tribute for a Set (face down, no MSG_SUMMONING) leaves the next summon a Normal Summon.
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4103 }] })]);
    t.events(&[
        json!({ "type": 50, "cid": 4101, "reason": 0x12, "from": loc(0, 4, 2, 1), "to": loc(0, 16, 1, 1) }),
        json!({ "type": 50, "cid": 4103, "reason": 0x10, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 2, 10) }),
    ]);
    t.events(&[json!({ "type": 50, "cid": 4103, "reason": 0x40, "from": loc(0, 4, 2, 10), "to": loc(0, 16, 2, 1) })]);
    // The next summon is a Normal Summon again.
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4102 }] })]);
    let out = t.events(&[
        json!({ "type": 50, "cid": 4102, "reason": 0x10, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 2, 1) }),
        json!({ "type": 60, "cid": 4102, "controller": 0, "location": 4, "sequence": 2, "position": 1 }),
    ]);
    assert_eq!(summon_show(&out)[0], (0x44, [0, 0x8000 | 3, 0, 0]), "{:?}", summon_show(&out));
}

#[test]
fn a_synchro_summon_tunes_its_materials() {
    // TuningSet 0x30 marks each material (effect 0x2B), TuningRun 0x32 plays its tuning (0x2A) with its level in
    // param4's low byte and 1 in the next for the first Tuner (the client adds the Tuners' and the others' levels).
    // As the Synchro arrives: its material list 1015 {count, the Tuner's uid, the others'} (DuelSynchro 0x507940 walks
    // it; without it the animation crashed the client, live 2026-11-15), RunFusion 0x3A {player, its uid, 2 << 16 | the number of materials} (DuelScene
    // 0x514290: 2 the Synchro animation) and the summon line with kind 8 (DuelCutin: a Synchro's own line). Konami's
    // logs (45 Synchro Summons) mark all the materials and say the line first; the engine sends the materials' moves
    // before it asks the Synchro's position and the arrival after, so each material is marked as it goes.
    let (mut t, synchro) = with_materials();
    let material = 0x8 | 0x80000;
    let out = t.events(&[
        json!({ "type": 50, "cid": 4101, "reason": material, "from": loc(0, 4, 2, 1), "to": loc(0, 16, 0, 1) }),
        json!({ "type": 50, "cid": 4100, "reason": material, "from": loc(0, 4, 1, 1), "to": loc(0, 16, 1, 1) }),
    ]);
    assert_eq!(summon_show(&out), [(0x30, [0, 2, 2, 0]), (0x30, [0, 1, 1, 0]), (0x32, [0, 2, 2, 0x100 | 3]), (0x32, [0, 1, 1, 4])]);
    let out = t.events(&[
        json!({ "type": 50, "cid": 4150, "reason": 0x800 | 0x80000, "from": loc(0, 64, 0, 10), "to": loc(0, 4, 2, 1) }),
        json!({ "type": 62, "cid": 4150, "controller": 0, "location": 4, "sequence": 2, "position": 1 }),
    ]);
    assert_eq!(
        summon_show(&out),
        [
            (1015, [2, 2, 1, 0]),
            (0x3A, [0, synchro, 2 << 16 | 2, 0]),
            (0x44, [0, 0x8000 | synchro, 8, 0]),
            (0x39, [2 << 1 | 1 << 14, synchro, 0, 0]),
        ]
    );
}

#[test]
fn a_fusion_summon_plays_its_materials_and_the_fusion() {
    // MaterialSet 0x2D / MaterialRun 0x2F (effects 0x27 / 0x26) for each material, then RunFusion {player, uid, the
    // number of materials} (0 << 16: the Fusion animation) and the line with kind 6 (Konami's logs).
    let (mut t, fusion) = with_materials();
    let material = 0x8 | 0x40000;
    let out = t.events(&[
        json!({ "type": 50, "cid": 4100, "reason": material, "from": loc(0, 4, 1, 1), "to": loc(0, 16, 0, 1) }),
        json!({ "type": 50, "cid": 4101, "reason": material, "from": loc(0, 4, 2, 1), "to": loc(0, 16, 1, 1) }),
    ]);
    assert_eq!(summon_show(&out), [(0x2D, [0, 1, 1, 0]), (0x2D, [0, 2, 2, 0]), (0x2F, [0, 1, 1, 0]), (0x2F, [0, 2, 2, 0])]);
    assert_eq!(material_order(&out), [(0x2D, 1), (0x2D, 2), (0x2F, 1), (0x1A, 1), (0x2F, 2), (0x1A, 2)]);
    let out = t.events(&[
        json!({ "type": 50, "cid": 4150, "reason": 0x800 | 0x40000, "from": loc(0, 64, 0, 10), "to": loc(0, 4, 0, 1) }),
        json!({ "type": 62, "cid": 4150, "controller": 0, "location": 4, "sequence": 0, "position": 1 }),
    ]);
    assert_eq!(
        summon_show(&out),
        [(1015, [2, 1, 2, 0]), (0x3A, [0, fusion, 2, 0]), (0x44, [0, 0x8000 | fusion, 6, 0]), (0x39, [1 << 14, fusion, 0, 0])]
    );
}

#[test]
fn an_opponents_fusion_shows_its_monster_and_its_materials_issue_79() {
    // Jaden's Fusion Summons showed only the light: against a player (an NPC too) the opponent's Extra Deck and hand are
    // in the client's card table without their cards (row 0), and the Fusion animation and the materials' effects draw
    // theirs from it. Konami's server sent each card's entry with its row first (its 228 duel logs never name a card
    // the client holds without one); so do we, and the duel check holds every duel to it (`duelcheck/shown.rs`).
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 1000, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).chain([250]).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, opening) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    let extra = t.extra_decks([&[][..], &[250][..]]);
    let fusion = extra.iter().map(cmd).find(|(id, _)| *id == 1000).map(|(_, p)| p[0] & 0xFF_FFFF).expect("the Extra Deck's entry");
    let mut stream: Vec<Message> = opening.into_iter().chain(extra).collect();
    stream.extend(t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }, { "cid": 4201 }] })]));
    let material = 0x8 | 0x40000;
    stream.extend(t.events(&[
        json!({ "type": 50, "cid": 4201, "reason": material, "from": loc(1, 2, 1, 10), "to": loc(1, 16, 0, 5) }),
        json!({ "type": 50, "cid": 4200, "reason": material, "from": loc(1, 2, 0, 10), "to": loc(1, 16, 1, 5) }),
    ]));
    let arrival = t.events(&[
        json!({ "type": 50, "cid": 4250, "reason": 0x800 | 0x40000, "from": loc(1, 64, 0, 10), "to": loc(1, 4, 0, 1) }),
        json!({ "type": 62, "cid": 4250, "controller": 1, "location": 4, "sequence": 0, "position": 1 }),
    ]);
    let shown = arrival.iter().map(cmd).position(|(id, p)| id == 1000 && p[0] & 0xFF_FFFF == fusion && p[1] == 250);
    let animation = arrival.iter().map(cmd).position(|(id, _)| id == 0x3A);
    assert!(shown.is_some() && shown < animation, "the monster's card before RunFusion: {:?}", arrival.iter().map(cmd).collect::<Vec<_>>());
    stream.extend(arrival);
    let mut check = yo3_server::duelcheck::shown::Shown::default();
    let problems: Vec<String> = stream.iter().map(cmd).filter_map(|(id, p)| check.command(id, p)).collect();
    assert_eq!(problems, Vec::<String>::new());
}

/// The material commands and the moves, in order: (id, the card's uid).
fn material_order(out: &[Message]) -> Vec<(u32, u32)> {
    out.iter()
        .map(cmd)
        .filter_map(|(id, p)| match id {
            0x2A..=0x32 => Some((id, p[2])),
            0x1A => Some((id, p[0])),
            _ => None,
        })
        .collect()
}

#[test]
fn a_fusion_from_the_hand_plays_each_materials_effect_before_its_move() {
    // Issue #40: Polymerization with its materials in the hand crashed the client (a null card model read at
    // 0x4FC4A9, under DuelSummon's Run 0x51649D) when both MaterialRuns came before the first material's move. Konami's
    // logs (5 Fusion Summons) mark the materials, then play each one's effect right before its own move. Live
    // (2026-11-15): Flame Swordsman from Flame Manipulator, or King of the Swamp in its place, and Masaki.
    let (mut t, _) = with_materials();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4102 }, { "cid": 4103 }] })]);
    let material = 0x8 | 0x40000;
    let out = t.events(&[
        json!({ "type": 50, "cid": 4103, "reason": material, "from": loc(0, 2, 1, 10), "to": loc(0, 16, 0, 5) }),
        json!({ "type": 50, "cid": 4102, "reason": material, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 1, 5) }),
    ]);
    let shown = summon_show(&out);
    assert_eq!(shown[..2], [(0x2D, [0, 11, 4, 0]), (0x2D, [0, 11, 3, 0])], "both marked in the hand (zone 11): {shown:?}");
    assert_eq!(material_order(&out), [(0x2D, 4), (0x2D, 3), (0x2F, 4), (0x1A, 4), (0x2F, 3), (0x1A, 3)]);
}

#[test]
fn two_copies_from_the_hand_are_two_materials() {
    // Ultimate Ancient Gear Golem from two Ancient Gear Golems and Gadjiltron Dragon in the hand (a deck from Konami's
    // logs, found by the duel check's summon rules): the engine gives each move's place as it happens, after the
    // earlier ones, so the first Golem and the second both leave the hand's index 0. Both were taken for the first
    // Golem's card: it was marked and played twice, the second Golem never, and its Run came after it had left.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 1000, def: 1000, level: 4, attribute: 2, race: 12 };
    let client: Vec<u16> = [100, 100].into_iter().chain(102..110).collect();
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let cpu: Vec<u16> = (200..210).collect();
    let (mut t, _) = Translator::new_in_order(0, [&client, &cpu], cids);
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4102 }, { "cid": 4100 }] })]);
    let material = 0x8 | 0x40000;
    let out = t.events(&[
        json!({ "type": 50, "cid": 4100, "reason": material, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 0, 5) }),
        json!({ "type": 50, "cid": 4102, "reason": material, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 1, 5) }),
        json!({ "type": 50, "cid": 4100, "reason": material, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 2, 5) }),
    ]);
    let order = material_order(&out);
    let sets: Vec<u32> = order.iter().filter(|(id, _)| *id == 0x2D).map(|&(_, uid)| uid).collect();
    let mut distinct = sets.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!((sets.len(), distinct.len()), (3, 3), "three different cards marked: {order:?}");
    // Each Run right before its own card's move, and each card moved once.
    let after_sets: Vec<(u32, u32)> = order[3..].to_vec();
    for pair in after_sets.chunks(2) {
        assert!(pair[0].0 == 0x2F && pair[1] == (0x1A, pair[0].1), "{order:?}");
    }
}

#[test]
fn a_synchro_summon_tunes_its_tuner_first() {
    // The engine may send the non-Tuner's move first (live: Giant Orc, then Krebons for Gaia Knight). TuningRun with
    // 1 in param4's second byte starts the client's level sums again (0x5165A0: the Tuners' at +0x64, the others' at
    // +0x68 reset), so a Tuner tuned second dropped the others' levels, and the Synchro animation that reads the sums
    // crashed the client (live, 2026-11-15). Konami's logs always tune the Tuner first: the materials of the batch
    // are marked and tuned together at the first one's move, the Tuner first.
    let (mut t, _) = with_materials();
    let material = 0x8 | 0x80000;
    let out = t.events(&[
        json!({ "type": 50, "cid": 4100, "reason": material, "from": loc(0, 4, 1, 1), "to": loc(0, 16, 0, 1) }),
        json!({ "type": 50, "cid": 4101, "reason": material, "from": loc(0, 4, 2, 1), "to": loc(0, 16, 1, 1) }),
    ]);
    let shown: Vec<_> = out.iter().map(cmd).filter(|(id, _)| matches!(id, 0x30 | 0x32 | 0x1A)).collect();
    assert_eq!(
        shown,
        [
            (0x30, [0, 2, 2, 0]),
            (0x30, [0, 1, 1, 0]),
            (0x32, [0, 2, 2, 0x100 | 3]),
            (0x32, [0, 1, 1, 4]),
            (0x1A, [1, 1 << 1 | 1 << 14, 0xE << 1 | 1 << 14, 0]),
            (0x1A, [2, 2 << 1 | 1 << 14, 0xE << 1 | 1 << 14 | 1 << 6, 0]),
        ],
        "both tuned before either moves, the Tuner first"
    );
}

#[test]
fn a_contact_fusion_plays_the_fusion() {
    // Gladiator Beast Gyzarus in Konami's logs: its materials go back to the Deck (ProjectIgnis' contact procedures
    // send them with REASON_COST | REASON_MATERIAL, no Fusion reason) with no Material commands, then the material
    // list 1015, RunFusion {player, uid, 1 << 16 | the number of materials} (kind 1: the Fusion animation) and the
    // line with kind 6.
    let (mut t, fusion) = with_materials();
    let material = 0x80 | 0x8;
    let out = t.events(&[
        json!({ "type": 50, "cid": 4100, "reason": material, "from": loc(0, 4, 1, 1), "to": loc(0, 1, 0, 10) }),
        json!({ "type": 50, "cid": 4101, "reason": material, "from": loc(0, 4, 2, 1), "to": loc(0, 1, 0, 10) }),
    ]);
    assert!(summon_show(&out).is_empty(), "{:?}", summon_show(&out));
    let out = t.events(&[
        json!({ "type": 50, "cid": 4150, "reason": 0x800, "from": loc(0, 64, 0, 10), "to": loc(0, 4, 1, 1) }),
        json!({ "type": 62, "cid": 4150, "controller": 0, "location": 4, "sequence": 1, "position": 1 }),
    ]);
    assert_eq!(
        summon_show(&out),
        [
            (1015, [2, 1, 2, 0]),
            (0x3A, [0, fusion, 1 << 16 | 2, 0]),
            (0x44, [0, 0x8000 | fusion, 6, 0]),
            (0x39, [1 << 1 | 1 << 14, fusion, 0, 0]),
        ]
    );
}

#[test]
fn with_auto_placing_off_the_player_picks_the_zone() {
    // The DUEL OPTIONS' auto card placing only reaches the server: ENTER 0x200A {player_id, autoSet} and the duel option
    // request 0xF {player, autoSet} (0x50F690, 0x515790), from `duelOption.auto_place`; the client never picks a zone by
    // itself. On (the default; every one of Konami's 19 saved players had it on) the server places the card centre out
    // as Konami's did. Off, MSG_SELECT_PLACE (18), where a summoned, Set or activated card goes, is the player's: the
    // client's own prompt (155 monster zones, 324 Spell/Trap zones) in an OK dialog, then a click on a free zone, as a
    // zone an effect takes (MSG_SELECT_DISFIELD).
    let mut t = with_cards();
    // The client's monster zones 0, 2, 3 and 4 are free (1 taken).
    let place = json!({ "type": 18, "player": 0, "count": 1, "field_mask": !0x1Fu32 | 1 << 1 });
    assert_eq!(
        t.prompt(&place),
        Prompt::Answer(json!({ "type": 10, "places": [{ "player": 0, "location": 4, "sequence": 2 }] })),
        "on: centre out"
    );
    t.auto_place(false);
    // The client's own zone prompts are the disabling effects' ("Select Monster Card Zones to render unusable.", 155):
    // a placement's words are the server's, through the connection DLL (0x7A12 {slot, text}, prompt 0x3F00 + slot).
    let p = t.prompt(&place);
    assert_eq!(server_texts(&p), [(0x3F00, "Select a Monster Card Zone to place the card in.".to_string())]);
    let out = client_commands(p);
    assert_eq!(out, [(0x3EC, [1, 0, 0, 0]), (0x3ED, [1 << 28 | 0x3F00, 0, 0, 0]), (0x36, [0, 1, 0, 0])]);
    let Some(Prompt::Client(out)) = t.dialog_result(0) else { panic!("the zones to click") };
    assert_eq!(cmd(&out[1]), (4, [2, 0, 0, 0]));
    let click = |zone: u32| CardCommand { command: 4, player: 0, zone, index: 0 };
    assert!(matches!(t.command(click(1)), Some(Prompt::Client(_))), "a taken zone: the zones again");
    assert_eq!(
        t.command(click(4)),
        Some(Prompt::Answer(json!({ "type": 10, "places": [{ "player": 0, "location": 4, "sequence": 4 }] })))
    );
    // A Spell/Trap.
    let spell = json!({ "type": 18, "player": 0, "count": 1, "field_mask": !(0x1Fu32 << 8) });
    assert_eq!(server_texts(&t.prompt(&spell))[0].1, "Select a Spell &amp; Trap Card Zone to place the card in.", "escaped for the dialog's HTML");
    t.dialog_result(0);
    t.command(click(5));
    // One free zone: nothing to choose.
    let one = json!({ "type": 18, "player": 0, "count": 1, "field_mask": !(1u32 << 3) });
    assert_eq!(t.prompt(&one), Prompt::Answer(json!({ "type": 10, "places": [{ "player": 0, "location": 4, "sequence": 3 }] })));
}

fn tosses(out: &[Message]) -> Vec<(u32, [u32; 4])> {
    out.iter().map(cmd).filter(|(id, _)| matches!(id, 0x3C | 0x3D)).collect()
}

#[test]
fn a_coin_toss_shows_its_coins_on_the_tossing_players_side() {
    // DuelScene `0x3C` RunCoin (0x51500E) makes DuelCoinToss (0x508050, duel_cointoss.swf): param1 is the player (bit 0,
    // the client's own side or the opponent's), the coins (bits 6-13) and the side that wins (bit 14); param3 holds
    // one bit per coin, 1 heads. Each coin's coinState is (its face == the winning side) | face << 1, which the SWF
    // plays as "tail", "tail_ok", "head" or "head_ok"; it has frames for one to three coins. Reported: a coin toss
    // (Sasuke Samurai #4) showed nothing. EDOPro's MSG_TOSS_COIN (130) {player, results}: true is heads.
    let (mut t, _) = translator();
    let toss = |player: u32, results: &[bool]| json!({ "type": 130, "player": player, "results": results });
    assert_eq!(tosses(&t.events(&[toss(0, &[true])])), [(0x3C, [1 << 6 | 1 << 14, 0, 1, 0])], "heads wins without a call");
    assert_eq!(tosses(&t.events(&[toss(1, &[false, true])])), [(0x3C, [1 | 2 << 6 | 1 << 14, 0, 0b10, 0])], "the CPU's two coins");
    let five = tosses(&t.events(&[toss(0, &[true, true, false, true, false])]));
    assert_eq!(five, [(0x3C, [3 << 6 | 1 << 14, 0, 0b011, 0]), (0x3C, [2 << 6 | 1 << 14, 0, 0b01, 0])], "three coins at most a toss");
}

#[test]
fn a_called_coin_toss_wins_on_the_called_side() {
    // Time Wizard: the player calls before the toss ("Coin Toss Selection:", MSG_SELECT_OPTION with EDOPro's
    // SELECT_HEADS/TAILS strings 60/61); the coin shows "ok" when it lands on the call.
    let (mut t, _) = translator();
    let call = json!({ "type": 14, "player": 0, "options": [60, 61] });
    assert!(matches!(t.prompt(&call), Prompt::Client(_)));
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 4, "index": 1 }))), "Tails");
    let out = t.events(&[json!({ "type": 130, "player": 0, "results": [true] })]);
    assert_eq!(tosses(&out), [(0x3C, [1 << 6, 0, 1, 0])], "heads, which loses a call of tails");
    let out = t.events(&[json!({ "type": 130, "player": 0, "results": [true] })]);
    assert_eq!(tosses(&out), [(0x3C, [1 << 6 | 1 << 14, 0, 1, 0])], "a call counts for its own toss only");
}

#[test]
fn each_die_rolls_on_the_rolling_players_side() {
    // DuelScene `0x3D` RunDice (0x5150CD) makes DuelDiceRoll (0x507D10, duel_diceroll.swf): param1 the player, param3
    // the face (diceResult, frames "dice1".."dice6"). One die a command. Reported: a dice roll (Graceful Dice) showed
    // nothing. EDOPro's MSG_TOSS_DICE (131) {player, results}.
    let (mut t, _) = translator();
    let out = t.events(&[json!({ "type": 131, "player": 0, "results": [4] }), json!({ "type": 131, "player": 1, "results": [2, 6] })]);
    assert_eq!(tosses(&out), [(0x3D, [0, 0, 4, 0]), (0x3D, [1, 0, 2, 0]), (0x3D, [1, 0, 6, 0])]);
}

#[test]
fn every_engine_message_type_is_accounted_for() {
    // Coin tosses and dice rolls (130, 131) once fell through `events` with no command, no log line and no failing
    // test: the duel stayed right, the player just saw nothing. Every type the engine decodes must be in
    // ENGINE_MESSAGES as shown, asked, ignored with a reason, or undecided (warned about in the server's log).
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let decode = std::fs::read_to_string(root.join("yo3-engine/src/decode.rs")).unwrap();
    let decoded: std::collections::BTreeSet<u64> = decode
        .lines()
        .filter_map(|l| l.trim_start().split_once(" =>").map(|(arms, _)| arms.to_owned()))
        .filter(|arms| arms.split(" | ").all(|a| a.parse::<u64>().is_ok()))
        .flat_map(|arms| arms.split(" | ").map(|a| a.parse::<u64>().unwrap()).collect::<Vec<_>>())
        .collect();
    assert!(decoded.contains(&130) && decoded.len() > 80, "decode.rs's message arms: {decoded:?}");
    let listed: Vec<u64> = ENGINE_MESSAGES.iter().map(|(k, _, _)| *k).collect();
    let set: std::collections::BTreeSet<u64> = listed.iter().copied().collect();
    assert_eq!(set.len(), listed.len(), "a type listed twice");
    let missing: Vec<_> = decoded.difference(&set).collect();
    assert!(missing.is_empty(), "decoded but not in ENGINE_MESSAGES: {missing:?}");
    let stale: Vec<_> = set.difference(&decoded).collect();
    assert!(stale.is_empty(), "in ENGINE_MESSAGES but not decoded: {stale:?}");
    // A type said to be shown or asked is one the server names (`ocg::msg`), with the same number.
    for (kind, name, handling) in ENGINE_MESSAGES {
        if matches!(handling, Handling::Shown | Handling::Asked) {
            let named = yo3_server::ocg::msg::ALL.iter().any(|&(n, k)| format!("MSG_{n}") == *name && k == *kind);
            assert!(named, "{name} ({kind}) is {handling:?} but ocg::msg has no constant for it");
        }
    }
}

#[test]
fn an_unknown_engine_message_is_noted_once_and_an_ignored_one_not_at_all() {
    // No type is undecided any more (#52); a type the table doesn't list still warns, once, and an ignored one never.
    let (mut t, _) = translator();
    assert!(ENGINE_MESSAGES.iter().all(|(_, _, h)| *h != Handling::Undecided), "every type is decided");
    t.events(&[json!({ "type": 61 }), json!({ "type": 250 }), json!({ "type": 250 }), json!({ "type": 34 }), json!({ "type": 54 })]);
    assert_eq!(t.unshown_messages(), [250], "not MSG_SUMMONED, REFRESH_DECK or SET");
}

#[test]
fn a_shuffled_deck_plays_the_shuffle() {
    // MSG_SHUFFLE_DECK {player}: DeckShuffle 0x15 {player} (DuelScene case 0x15; Konami's logs: 943 uses, all param2-4 0).
    let (mut t, _) = translator();
    let out = t.events(&[json!({ "type": 32, "player": 0 }), json!({ "type": 32, "player": 1 })]);
    assert_eq!(cmds(&out), [(0x15, [0, 0, 0, 0]), (0x15, [1, 0, 0, 0])]);
}

#[test]
fn a_targeting_effect_locks_on_to_its_targets_until_its_link_is_solved() {
    // MSG_BECOME_TARGET follows the link's MSG_CHAINING (processor.cpp: the targets are chosen after it). Konami's logs: the activation's effect (0x22), CardLockon
    // {player, zone, 0} on each target, the target marker (1017 type 8) from the activating card, ChainSet, and the
    // marker taken away after ChainRun. The opponent's monster 0 here is targeted by the client's Spell in zone 5.
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }] })]);
    let at = |c, l, s| json!({ "controller": c, "location": l, "sequence": s, "position": 1 });
    t.events(&[json!({ "type": 50, "cid": 4100, "reason": 0x10, "from": { "controller": 0, "location": 2, "sequence": 0, "position": 10 }, "to": at(0, 8, 0) })]);
    t.events(&[json!({ "type": 50, "cid": 4101, "reason": 0x10, "from": { "controller": 0, "location": 2, "sequence": 0, "position": 10 }, "to": at(0, 4, 0) })]);
    let out = t.events(&[
        json!({ "type": 70, "controller": 0, "location": 8, "sequence": 0, "position": 1, "cid": 4100, "chain_size": 1, "description": 0 }),
        json!({ "type": 83, "cards": [at(0, 4, 0)] }),
    ]);
    let ids: Vec<u32> = cmds(&out).iter().map(|c| c.0).collect();
    let lock = ids.iter().position(|&id| id == 0x19).expect("a lock-on");
    assert_eq!(cmds(&out)[lock], (0x19, [0, 0, 0, 0]));
    assert!(lock > ids.iter().position(|&id| id == 0x22).expect("the activation"), "after the activation's effect");
    assert!(lock > ids.iter().position(|&id| id == 0x33).expect("the chain link"), "after the link: the core picks targets after MSG_CHAINING");
    let marks: Vec<_> = cmds(&out).into_iter().filter(|c| c.0 == 1017).collect();
    assert!(marks.iter().all(|(_, p)| p[2] == 8 && p[3] == 1) && marks.len() == 2, "{marks:?}");
    let out = t.events(&[json!({ "type": 73, "chain_size": 1 })]);
    let gone: Vec<_> = cmds(&out).into_iter().filter(|c| c.0 == 1017).collect();
    assert!(gone.len() == 2 && gone.iter().all(|(_, p)| p[3] == 0), "{gone:?}");
}

#[test]
fn the_extra_deck_lights_up_only_when_a_summon_from_it_is_possible() {
    // The highlight needs Activate or Confirm (bits 3, 11: 0x50A690): Confirm goes on the Extra Deck with a Special Summon
    // from it, else only "See Details" (bit 1), which opens the same view and lights nothing (#16).
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).chain([150, 151]).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let make = || {
        let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids.clone());
        t.extra_decks([&[150, 151][..], &[][..]]);
        t
    };
    let mut t = make();
    let idle = |summons: Vec<serde_json::Value>| json!({ "type": 11, "player": 0, "summons": [], "special_summons": summons,
        "pos_changes": [], "monster_sets": [], "spell_sets": [], "activates": [], "to_bp": false, "to_ep": true });
    let Prompt::Client(out) = t.prompt(&idle(vec![])) else { panic!("the client chooses") };
    assert!(command_bits(&out).contains(&(0xC << 8, 1 << 1)), "{:?}", command_bits(&out));
    let Some(Prompt::Client(view)) = t.command(CardCommand { command: 1, player: 0, zone: 0xC, index: 0 }) else { panic!("the view opens") };
    assert!(cmds(&view).iter().any(|c| c.0 == 0x3EF), "the pile's card list");
    let mut t = make();
    let extra = json!({ "controller": 0, "location": 64, "sequence": 0, "cid": 4151 });
    let Prompt::Client(out) = t.prompt(&idle(vec![extra])) else { panic!("the client chooses") };
    assert!(command_bits(&out).contains(&(0xC << 8, 1 << 2 | 1 << 11)), "{:?}", command_bits(&out));
}

/// Issue #98: a card with two effects it can activate now (Gateway of the Six with 4 counters: 2 for ATK, 4 to add a Six
/// Samurai) asked which in the card list, the card twice, nothing saying which is which. The Select dialog asks now, each
/// effect labelled by its text (through the DLL), and its result is that effect's entry.
#[test]
fn a_cards_several_effects_are_asked_by_their_texts() {
    let (mut t, _) = translator();
    let gateway = |d: u64, text: &str| json!({ "code": 4101, "cid": 4101, "controller": 0, "location": 8, "sequence": 0,
        "description": d, "description_text": text });
    let idle = json!({ "type": 11, "player": 0, "summons": [], "special_summons": [], "pos_changes": [], "monster_sets": [], "spell_sets": [],
        "activates": [gateway(1, "Gain 500 ATK"), gateway(2, "Add 1 \"Six Samurai\" monster"), {"code": 4102, "cid": 4102, "controller": 0, "location": 2, "sequence": 0, "description": 0}],
        "to_bp": true, "to_ep": true });
    let Prompt::Client(_) = t.prompt(&idle) else { panic!("the client chooses") };
    let Some(Prompt::Client(out)) = t.command(CardCommand { command: 3, player: 0, zone: 5, index: 0 }) else { panic!("asked which") };
    let ids: Vec<u32> = out.iter().filter_map(|m| m.get("id").and_then(Value::as_u32)).collect();
    assert!(out.iter().any(|m| m.get("id").and_then(Value::as_u32) == Some(0x36) && m.get("param1").and_then(Value::as_u32) == Some(4)), "the Select dialog: {ids:?}");
    let words: Vec<String> = out.iter().filter_map(|m| m.get("text").and_then(Value::as_str)).collect();
    assert!(words.iter().any(|w| w.contains("Six Samurai")) && words.iter().any(|w| w.contains("500 ATK")), "each label its effect's text: {words:?}");
    assert_eq!(t.dialog_result(1).map(|p| match p { Prompt::Answer(a) => a, _ => json!(null) }), Some(json!({ "type": 1, "action": 5, "index": 1 })));
}

#[test]
fn the_real_numbering_gives_each_sides_cards_their_own_parity() {
    // The client reads a card's owner from its uid's parity (hover frame 0x50AC20, `(uid ^ side) & 1`; Konami's logs:
    // even the first player's): every card of the client's side gets an even uid, every card of the opponent's an odd
    // one, in the card table and the Extra Decks, whichever side goes first. Most tests here number cards in order
    // (`Translator::new_in_order`); this one, and the duel check's every self-played duel, use the server's numbering.
    // The client's place in the turn order: 0 first, 1 second.
    for order in [0, 1] {
        for against_player in [false, true] {
            let decks: [&[u16]; 2] = [&[1; 40], &[2; 41]];
            let (mut t, mut out) = if against_player {
                Translator::against_player(order, decks, HashMap::new())
            } else {
                Translator::new(order, decks, HashMap::new())
            };
            out.extend(t.extra_decks([&[3; 15], &[4; 7]]));
            let mut seen = std::collections::HashSet::new();
            let table: Vec<(u32, u32)> = out.iter()
                .filter(|m| m.get("duelRequestName") == Some(&Value::U32(0x11)) && m.get("id") == Some(&Value::U32(1000)))
                .map(|m| (m.get("param1").and_then(Value::as_u32).unwrap() & 0xFF_FFFF, m.get("param4").and_then(Value::as_u32).unwrap() & 1))
                .collect();
            assert_eq!(table.len(), 40 + 41 + 15 + 7);
            for (uid, side) in table {
                assert!(seen.insert(uid), "uid {uid} twice");
                assert_eq!(uid & 1, side, "uid {uid} on side {side} (order {order}, against a player {against_player})");
            }
        }
    }
}

#[test]
fn declaring_yokai_uses_client_bit_28_without_truncating_engine_bit_62() {
    let yokai = 1u64 << 62;
    let mut t = with_cards();
    let race = json!({ "type": 140, "player": 0, "count": 1, "available": yokai | 0x2000 });
    assert_eq!(client_commands(t.prompt(&race)).last(), Some(&(0x36, [5, 1, 1 << 28 | 1 << 1, 0])));
    assert!(t.unreachable_answers().is_empty(), "{:?}", t.unreachable_answers());
    assert_eq!(t.dialog_result(28), Some(Prompt::Answer(json!({ "type": 16, "races": [yokai] }))));
}

/// The command map a prompt's commands carry (duelRequestName 0x12), as (place, bits).
fn map_bits(out: &[Message]) -> Vec<(u32, u32)> {
    let at = out.iter().position(|m| m.get("COMIDDATA").is_some()).expect("a command map");
    command_bits(&out[at..])
}

#[test]
fn a_ritual_summons_tributes_are_clicked_in_the_hand_and_on_the_field_under_its_banner() {
    // Chaos Form's list (2026-12-10) didn't say which cards were in the hand and which on the field: a blind pick. The
    // client has what the original used: Confirm (bit 11) on each candidate in the command map (a hand card at zone 0xB,
    // a monster at zone 0, its slot), DuelSummon's Tribute mark on each card picked (0x2A {player, zone, uid, 0}; Reset
    // 0x2B clears them all and closes the banner), and the Ritual banner: command 1014
    // {stars still needed}, the message entries (207) and dialog kind 14 {_, 1, stars} (DuelRitualDialog 0x4C6A50, which
    // lights the target less 1014's count, 0x4C6D00, and closes a second after all are lit). Live: the banner over a
    // field pick showed 6 stars, 2 lit for a count of 4, and the click still went through. Here at least 8 (select_max
    // 1) under the Tribute hint, from two Level 4s in the hand and a Level 8 on the field.
    let (mut t, _) = translator();
    t.set_hints(true);
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }, { "cid": 4102 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4102, "from": loc(0, 2, 2, 10), "to": loc(0, 4, 2, 1) })]);
    let card = |location: u32, seq: u32, cid: u32, level: u32| json!({ "code": cid, "cid": cid, "controller": 0, "location": location, "sequence": seq, "position": 1, "amount": level });
    let sum = json!({ "type": 23, "player": 0, "amount": 8, "select_max": 1, "min": 0, "max": 0, "selects_must": [],
        "selects": [card(2, 0, 4100, 4), card(2, 1, 4101, 4), card(4, 2, 4102, 8)] });
    let ritual = |t: &mut Translator| {
        t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 500 })]);
        let Prompt::Client(out) = t.prompt(&sum) else { panic!("picked by clicks") };
        out
    };
    let out = ritual(&mut t);
    // The banner's words are the server's (a text slot, any): which kind of Ritual this is (select_max 1: 8 or more).
    assert_eq!(server_texts(&Prompt::Client(out.clone())).iter().map(|(_, w)| w.as_str()).collect::<Vec<_>>(),
        ["Tribute monsters whose Levels add up to 8 or more."]);
    assert_eq!(commands_any_text(Prompt::Client(out.clone())),
        [(1014, [8, 0, 0, 0]), (0x3EC, [1, 0, 0, 0]), (0x3ED, [1 << 28 | SERVER_TEXT, 0, 0, 0]), (0x36, [14, 1, 8, 0]), (4, [4, 0, 0, 0])]);
    assert_eq!(map_bits(&out), [(11 << 8, 1 << 11), (11 << 8 | 1 << 16, 1 << 11), (2 << 16, 1 << 11)]);
    let data = out.iter().find_map(|m| m.get("COMIDDATA").and_then(Value::as_bytes)).unwrap();
    assert_eq!(data.len(), 3 * 8, "three candidates and no right-click: the banner's picks are the clicks alone");
    assert!(t.take_notes()[0].starts_with("Click the monsters to Tribute in your hand and on the field until their Levels make 8 or more"));
    assert_eq!(t.unreachable_answers(), Vec::<String>::new());
    // A hand card picked: its mark, the banner's count, the clicks again.
    let hand = |index: u32| CardCommand { command: 11, player: 0, zone: 11, index };
    let Some(Prompt::Client(out)) = t.command(hand(0)) else { panic!("more to pick") };
    let picked = commands_any_text(Prompt::Client(out));
    assert!(matches!(picked[..], [(0x2A, [0, 11, uid, 0]), (1014, [4, 0, 0, 0]), (4, [4, 0, 0, 0])] if uid != 0), "{picked:?}");
    // Clicked again, it is taken back: Reset clears the marks and closes the banner, which opens again with 8 to go.
    let back = commands_any_text(t.command(hand(0)).unwrap());
    assert_eq!(back, [(0x2B, [0; 4]), (1014, [8, 0, 0, 0]), (0x3EC, [1, 0, 0, 0]), (0x3ED, [1 << 28 | SERVER_TEXT, 0, 0, 0]), (0x36, [14, 1, 8, 0]), (4, [4, 0, 0, 0])]);
    // Not Confirm, or not a candidate: nothing.
    assert_eq!(t.command(CardCommand { command: 4, player: 0, zone: 11, index: 0 }), None);
    assert_eq!(t.command(CardCommand { command: 11, player: 1, zone: 1, index: 0 }), None);
    // Both Level 4s make 8: the answer, and the next events start by clearing the marks and the count.
    t.command(hand(1));
    assert_eq!(t.command(hand(0)), Some(Prompt::Answer(json!({ "type": 14, "indicies": [1, 0] }))));
    assert_eq!(t.events(&[]).iter().map(cmd).collect::<Vec<_>>(), [(0x2B, [0; 4]), (1014, [0; 4])]);
    // The Level 8 on the field alone, clicked where it lies (zone 2, index 0).
    ritual(&mut t);
    assert_eq!(t.command(CardCommand { command: 11, player: 0, zone: 2, index: 0 }), Some(Prompt::Answer(json!({ "type": 14, "indicies": [2] }))));
    // A Level 4 and the Level 8 would pass 8 with a card to spare: once a Level 4 is picked the Level 8 is no longer lit
    // (the map holds the hand's two), and a click there does nothing.
    ritual(&mut t);
    let Some(Prompt::Client(out)) = t.command(hand(0)) else { panic!("more to pick") };
    assert_eq!(map_bits(&out), [(11 << 8, 1 << 11), (11 << 8 | 1 << 16, 1 << 11)]);
    assert_eq!(t.command(CardCommand { command: 11, player: 0, zone: 2, index: 0 }), None);
    // A right-click (the client sends none under the banner) changes nothing: no list, the pick stays.
    assert_eq!(t.finish(), None);
    let back = commands_any_text(t.command(hand(0)).unwrap());
    assert_eq!(back[0], (0x2B, [0; 4]), "the Level 4 was still picked, and is taken back: {back:?}");
    assert!(back.contains(&(1014, [8, 0, 0, 0])), "8 to go again: {back:?}");
}

#[test]
fn an_exact_ritual_says_so_and_takes_no_levels_past_its_total() {
    // Two kinds of Ritual (the player, 2026-12-11): Black Luster Ritual's Tributes make 8 or more (MSG_SELECT_SUM
    // select_max 1, the test above), Dragon Eyes Max Dragon's must make the Level exactly (select_max 0). The game's
    // 207 said the same for both; the banner and the chat line now say which. Here exactly 6 from Levels 4, 4 and 2.
    let (mut t, _) = translator();
    t.set_hints(true);
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }, { "cid": 4102 }] })]);
    let card = |seq: u32, cid: u32, level: u32| json!({ "code": cid, "cid": cid, "controller": 0, "location": 2, "sequence": seq, "position": 1, "amount": level });
    let sum = json!({ "type": 23, "player": 0, "amount": 6, "select_max": 0, "min": 0, "max": 0, "selects_must": [],
        "selects": [card(0, 4100, 4), card(1, 4101, 4), card(2, 4102, 2)] });
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 500 })]);
    let out = t.prompt(&sum);
    assert_eq!(server_texts(&out).iter().map(|(_, w)| w.as_str()).collect::<Vec<_>>(), ["Tribute monsters whose Levels add up to exactly 6."]);
    assert!(commands_any_text(out).contains(&(0x36, [14, 1, 6, 0])), "the banner of 6 stars");
    assert!(t.take_notes()[0].starts_with("Click the monsters to Tribute in your hand and on the field until their Levels make exactly 6 (click one"));
    // 4 + 4 = 8 would pass an exact 6 (live, 2026-12-12: the banner, all its stars lit, closed): with a Level 4
    // picked, the other is no longer lit, a click on it does nothing, and the banner counts the 2 still needed.
    let hand = |index: u32| CardCommand { command: 11, player: 0, zone: 11, index };
    let Some(Prompt::Client(out)) = t.command(hand(0)) else { panic!("more to pick") };
    assert_eq!(map_bits(&out), [(11 << 8, 1 << 11), (11 << 8 | 2 << 16, 1 << 11)]);
    assert!(commands_any_text(Prompt::Client(out)).contains(&(1014, [2, 0, 0, 0])));
    assert_eq!(t.command(hand(1)), None);
    // The Level 2 in: exactly 6.
    assert_eq!(t.command(hand(2)), Some(Prompt::Answer(json!({ "type": 14, "indicies": [0, 2] }))));
    // A Level that fits no pick at all (an 8 for an exact 6) is never lit.
    let big = json!({ "type": 23, "player": 0, "amount": 6, "select_max": 0, "min": 0, "max": 0, "selects_must": [],
        "selects": [card(0, 4100, 4), card(1, 4101, 8), card(2, 4102, 2)] });
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 500 })]);
    let Prompt::Client(out) = t.prompt(&big) else { panic!("picked by clicks") };
    assert_eq!(map_bits(&out), [(11 << 8, 1 << 11), (11 << 8 | 2 << 16, 1 << 11)]);
    assert_eq!(t.unreachable_answers(), Vec::<String>::new());
}

#[test]
fn a_tribute_summons_tributes_are_clicked_on_the_field() {
    // MSG_SELECT_TRIBUTE picked by clicks too: each monster marked as it is picked (no banner), and once the picks make
    // the Tribute (by their release values), the answer in click order. A cancellable Tribute is cancelled in the card
    // list the right-click opens. The CPU's is answered at once.
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 0, 1) })]);
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 1, 1) })]);
    let tribute = json!({ "type": 20, "player": 0, "can_cancel": true, "min": 2, "max": 2,
        "selects": [card_at(0, 4, 0, 4100), card_at(0, 4, 1, 4101)] });
    let Prompt::Client(out) = t.prompt(&tribute) else { panic!("picked by clicks") };
    assert_eq!(client_commands(Prompt::Client(out.clone())), [(4, [4, 0, 0, 0])]);
    assert_eq!(map_bits(&out), [(0, 1 << 11), (1 << 16, 1 << 11)]);
    assert_eq!(t.unreachable_answers(), Vec::<String>::new());
    let field = |zone: u32| CardCommand { command: 11, player: 0, zone, index: 0 };
    let picked = client_commands(t.command(field(1)).unwrap());
    assert!(matches!(picked[..], [(0x2A, [0, 1, uid, 0]), (4, [4, 0, 0, 0])] if uid != 0), "{picked:?}");
    assert_eq!(t.command(field(0)), Some(Prompt::Answer(json!({ "type": 12, "indicies": [1, 0] }))));
    assert_eq!(t.events(&[]).iter().map(cmd).collect::<Vec<_>>(), [(0x2B, [0; 4])]);
    // The right-click with one picked of two does nothing yet (the clicks again); with none picked it backs out.
    t.prompt(&tribute);
    t.command(field(0));
    assert_eq!(client_commands(t.finish().expect("the clicks again")).last(), Some(&(4, [4, 0, 0, 0])));
    t.command(field(0));
    assert_eq!(t.finish(), Some(Prompt::Answer(json!({ "type": 12, "indicies": null }))));
    let cpu = json!({ "type": 20, "player": 1, "can_cancel": false, "min": 1, "max": 1, "selects": [card_at(1, 4, 0, 4200)] });
    assert!(matches!(t.prompt(&cpu), Prompt::Answer(_)));
}

#[test]
fn a_ritual_tribute_in_the_graveyard_is_picked_on_its_pile() {
    // Chaos Form may banish a Blue-Eyes White Dragon from the Graveyard instead of Tributes: a sum candidate in a pile is
    // picked on the pile (Confirm at its index 0, where the client looks a pile's commands up): a card list of its
    // candidates, even of one (2026-12-28), whose pick picks one (no mark: a pile's card has no object of its own).
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }, { "cid": 4103 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4103, "from": loc(0, 2, 2, 10), "to": loc(0, 16, 0, 1) })]);
    let card = |location: u32, seq: u32, cid: u32, level: u32| json!({ "code": cid, "cid": cid, "controller": 0, "location": location, "sequence": seq, "position": 1, "amount": level });
    let one = json!({ "type": 23, "player": 0, "amount": 8, "select_max": 1, "min": 0, "max": 0, "selects_must": [],
        "selects": [card(2, 0, 4100, 4), card(16, 0, 4103, 8)] });
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 500 })]);
    let Prompt::Client(out) = t.prompt(&one) else { panic!("picked by clicks") };
    // The hand's Level 4 makes 8 with nothing (with the 8 it is a card to spare): only the pile is lit.
    assert_eq!(map_bits(&out), [(14 << 8, 1 << 11)]);
    assert_eq!(t.unreachable_answers(), Vec::<String>::new());
    let pile = CardCommand { command: 11, player: 0, zone: 14, index: 0 };
    assert!(client_commands(t.command(pile).expect("the list")).contains(&(0x3F2, [103, 0, 0, 0])));
    t.pick(0);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 14, "indicies": [1] }))));
    // Two in the Graveyard: the pile's click lists them, newest first, and a pick there picks it.
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 1, 10), "to": loc(0, 16, 1, 1) })]);
    let two = json!({ "type": 23, "player": 0, "amount": 8, "select_max": 1, "min": 0, "max": 0, "selects_must": [],
        "selects": [card(2, 0, 4100, 4), card(16, 0, 4103, 8), card(16, 1, 4101, 8)] });
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 500 })]);
    t.prompt(&two);
    assert_eq!(t.unreachable_answers(), Vec::<String>::new());
    let listed = client_commands(t.command(pile).unwrap());
    assert_eq!(listed.last(), Some(&(0x37, [0, 1, 1, 0])), "{listed:?}");
    t.pick(0);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 14, "indicies": [2] }))));
    // Closed with no pick: the clicks again.
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 500 })]);
    t.prompt(&two);
    t.command(pile);
    assert_eq!(client_commands(t.dialog_result(0).unwrap()), [(4, [4, 0, 0, 0])]);
}

#[test]
fn a_piles_list_names_the_cards_already_picked_there() {
    // Two candidates in one Graveyard: the pile's click lists them, and the list can't mark a picked one (its marks are
    // place icons, dlg_cardlist.swf), so its title names the pile's picks: picked again there, one is taken back.
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 0, 1) })]);
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 1, 1) })]);
    let grave = |seq: u32, cid: u32| json!({ "code": cid, "cid": cid, "controller": 0, "location": 16, "sequence": seq, "position": 1, "amount": 8 });
    let sum = json!({ "type": 23, "player": 0, "amount": 16, "select_max": 0, "min": 0, "max": 0, "selects_must": [],
        "selects": [grave(0, 4100), grave(1, 4101)] });
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 500 })]);
    t.prompt(&sum);
    let pile = CardCommand { command: 11, player: 0, zone: 14, index: 0 };
    let listed = t.command(pile).unwrap();
    assert_eq!(server_texts(&listed).iter().map(|(_, w)| w.as_str()).collect::<Vec<_>>(), ["Pick a card from the Graveyard."]);
    t.pick(0);
    assert!(matches!(t.dialog_result(1), Some(Prompt::Client(_))), "one of 16 picked: more to pick");
    let listed = t.command(pile).unwrap();
    let words = server_texts(&listed);
    assert_eq!(words.len(), 1);
    assert!(words[0].1.starts_with("Pick a card from the Graveyard. Picked: ") && words[0].1.ends_with(" (pick it again to take it back)."), "{words:?}");
}

#[test]
fn picking_and_giving_back_graveyard_cards_leaves_the_pile_as_it_lies() {
    // The player's call (2026-12-28): each pick put its card on the pile's top, and giving it back put the top back.
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 0, 1) })]);
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 1, 1) })]);
    let grave = |seq: u32, cid: u32| json!({ "code": cid, "cid": cid, "controller": 0, "location": 16, "sequence": seq, "position": 1, "amount": 8 });
    let sum = json!({ "type": 23, "player": 0, "amount": 16, "select_max": 0, "min": 0, "max": 0, "selects_must": [],
        "selects": [grave(0, 4100), grave(1, 4101)] });
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 500 })]);
    t.prompt(&sum);
    let pile = CardCommand { command: 11, player: 0, zone: 14, index: 0 };
    let no_top = |out: Prompt| assert!(!client_commands(out).iter().any(|c| c.0 == 0x18));
    // The list is newest first: its second card is the buried one, picked and then given back.
    for _ in 0..2 {
        t.command(pile);
        t.pick(1);
        no_top(t.dialog_result(1).expect("the clicks again"));
    }
    // Both: the answer, with nothing to put back.
    t.command(pile);
    t.pick(1);
    no_top(t.dialog_result(1).expect("one more"));
    t.command(pile);
    t.pick(0);
    assert!(matches!(t.dialog_result(1), Some(Prompt::Answer(_))));
    assert!(!t.events(&[]).iter().any(|m| cmd(m).0 == 0x18));
}

#[test]
fn past_sixteen_candidates_only_the_cards_that_still_fit_stay_lit() {
    // Every pick used to be tried up to 16 candidates and every card stayed lit past that; the sums the other cards can
    // still add are counted now, so 17 Level 4s and a Level 2 for an exact 6 light only the 2 after a 4.
    let (mut t, _) = translator();
    let drawn: Vec<serde_json::Value> = (0..18).map(|i| json!({ "cid": if i == 17 { 4102 } else { 4100 } })).collect();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": drawn })]);
    let card = |seq: u32, cid: u32, level: u32| json!({ "code": cid, "cid": cid, "controller": 0, "location": 2, "sequence": seq, "position": 1, "amount": level });
    let selects: Vec<serde_json::Value> = (0..18).map(|i| if i == 17 { card(i, 4102, 2) } else { card(i, 4100, 4) }).collect();
    let sum = json!({ "type": 23, "player": 0, "amount": 6, "select_max": 0, "min": 0, "max": 0, "selects_must": [], "selects": selects });
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 500 })]);
    let got = t.prompt(&sum);
    let Prompt::Client(out) = got else { panic!("picked by clicks: {got:?}") };
    assert_eq!(map_bits(&out).len(), 18);
    let hand = |index: u32| CardCommand { command: 11, player: 0, zone: 11, index };
    let Some(Prompt::Client(out)) = t.command(hand(0)) else { panic!("more to pick") };
    assert_eq!(map_bits(&out), [(11 << 8, 1 << 11), (11 << 8 | 17 << 16, 1 << 11)]);
    assert_eq!(t.command(hand(1)), None);
    assert_eq!(t.command(hand(17)), Some(Prompt::Answer(json!({ "type": 14, "indicies": [0, 17] }))));
}

#[test]
fn a_tribute_lights_only_the_monsters_that_still_fit() {
    // A Tribute of 2 (MSG_SELECT_TRIBUTE min 2 max 2) from two monsters and Double Coston (release_param 2: two
    // Tributes): with one monster picked Double Coston would make 3, so it is no longer lit and its click does nothing.
    // A monster that no Tribute holds (only Double Coston beside it: 1 alone is too few, 1 + 2 too many) is never lit.
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }, { "cid": 4102 }] })]);
    for (cid, seq) in [(4100, 0), (4101, 1), (4102, 2)] {
        t.events(&[json!({ "type": 50, "cid": cid, "from": loc(0, 2, 0, 10), "to": loc(0, 4, seq, 1) })]);
    }
    let mut coston = card_at(0, 4, 1, 4101);
    coston["release_param"] = json!(2);
    let three = json!({ "type": 20, "player": 0, "can_cancel": false, "min": 2, "max": 2,
        "selects": [card_at(0, 4, 0, 4100), coston.clone(), card_at(0, 4, 2, 4102)] });
    let Prompt::Client(out) = t.prompt(&three) else { panic!("picked by clicks") };
    assert_eq!(map_bits(&out), [(0, 1 << 11), (1 << 16, 1 << 11), (2 << 16, 1 << 11)]);
    let field = |zone: u32| CardCommand { command: 11, player: 0, zone, index: 0 };
    let Some(Prompt::Client(out)) = t.command(field(0)) else { panic!("more to pick") };
    assert_eq!(map_bits(&out), [(0, 1 << 11), (2 << 16, 1 << 11)]);
    assert_eq!(t.command(field(1)), None);
    assert_eq!(t.command(field(2)), Some(Prompt::Answer(json!({ "type": 12, "indicies": [0, 2] }))));
    let two = json!({ "type": 20, "player": 0, "can_cancel": false, "min": 2, "max": 2, "selects": [card_at(0, 4, 0, 4100), coston] });
    let Prompt::Client(out) = t.prompt(&two) else { panic!("picked by clicks") };
    assert_eq!(map_bits(&out), [(1 << 16, 1 << 11)]);
    assert_eq!(t.command(field(0)), None);
    assert_eq!(t.command(field(1)), Some(Prompt::Answer(json!({ "type": 12, "indicies": [1] }))));
}

#[test]
fn an_effects_cards_on_the_field_and_in_the_graveyard_are_clicked_there() {
    // The player asked (2026-12-12): an effect whose cards are on the field and in a pile went to the card list as soon
    // as one was in the pile. The Graveyard and banished piles are clicked as a Tribute's are: the field card lit and
    // clicked where it lies, the pile at its index 0, for a list of its candidates.
    // A choice from piles alone (Monster Reborn's) keeps the list, the natural view of a stack.
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }, { "cid": 4102 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 1, 1) })]);
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 0, 1) })]);
    t.events(&[json!({ "type": 50, "cid": 4102, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 1, 1) })]);
    let field = card_at(0, 4, 1, 4100);
    let grave = |seq: u32, cid: u32| json!({ "code": cid, "cid": cid, "controller": 0, "location": 16, "sequence": seq, "position": 1 });
    // One from the field or the Graveyard's two.
    let one = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1, "selects": [field, grave(0, 4101), grave(1, 4102)] });
    let Prompt::Client(out) = t.prompt(&one) else { panic!("picked by clicks") };
    assert_eq!(map_bits(&out), [(1 << 16, 1 << 11), (14 << 8, 1 << 11)], "the monster's slot and the Graveyard pile");
    assert_eq!(t.unreachable_answers(), Vec::<String>::new());
    let pile = CardCommand { command: 11, player: 0, zone: 14, index: 0 };
    let listed = client_commands(t.command(pile).expect("the pile's two listed"));
    assert_eq!(listed.last().map(|&(id, p)| (id, p[1])), Some((0x37, 1)), "{listed:?}");
    t.pick(0);
    assert_eq!(t.dialog_result(1), Some(Prompt::Answer(json!({ "type": 5, "indicies": [2] }))), "the newest, the engine's third");
    // The field card is clicked where it lies.
    t.prompt(&one);
    assert_eq!(t.command(CardCommand { command: 11, player: 0, zone: 1, index: 0 }), Some(Prompt::Answer(json!({ "type": 5, "indicies": [0] }))));
    // The Graveyard alone: the list.
    let reborn = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1, "selects": [grave(0, 4101), grave(1, 4102)] });
    let out = client_commands(t.prompt(&reborn));
    assert!(out.iter().any(|(id, _)| *id == 0x3F2), "the card list: {out:?}");
}

#[test]
fn a_lone_graveyard_candidate_is_listed_and_flashes_on_its_pile_when_picked() {
    // Chaos Form (live, 2026-12-12): its Blue-Eyes lay under another card, and a picked pile card had no mark (the Tribute
    // mark shows nothing there). The pile's click lists the one candidate, the pile as it lies (it was put on top until
    // 2026-12-28); picked, its lock-on flashes there (0x19 {player, 0xE | index << 8}) and the chat line names it.
    let (mut t, _) = translator();
    t.set_hints(true);
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }, { "cid": 4101 }, { "cid": 4102 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 1, 1) })]);
    t.events(&[json!({ "type": 50, "cid": 4101, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 0, 1) })]);
    t.events(&[json!({ "type": 50, "cid": 4102, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 1, 1) })]);
    let field = card_at(0, 4, 1, 4100);
    let buried = json!({ "code": 4101, "cid": 4101, "controller": 0, "location": 16, "sequence": 0, "position": 1 });
    let two = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 2, "max": 2, "selects": [field, buried] });
    let out = client_commands(t.prompt(&two));
    assert!(!out.iter().any(|(id, _)| *id == 0x18), "the pile as it lies: {out:?}");
    t.take_notes();
    let list = client_commands(t.command(CardCommand { command: 11, player: 0, zone: 14, index: 0 }).expect("the list"));
    assert!(list.contains(&(0x3F2, [101, 0, 0, 0])), "{list:?}");
    t.pick(0);
    let picked = client_commands(t.dialog_result(1).expect("picked"));
    assert!(!picked.iter().any(|(id, _)| *id == 0x18), "{picked:?}");
    assert!(picked.contains(&(0x19, [0, 14, 0, 0])), "its lock-on on the pile: {picked:?}");
    assert!(!picked.iter().any(|(id, _)| *id == 0x2A), "no Tribute mark there: {picked:?}");
    assert!(t.take_notes().iter().any(|n| n.starts_with("Picked ") && n.contains("from the Graveyard")));
}

#[test]
fn a_choice_from_the_opponents_hand_is_made_on_the_hand() {
    // The player's call (2026-12-12): an effect on the opponent's hand acts on the hand itself, never a list. Confiscation
    // shows the hand (MSG_CONFIRM_CARDS), then asks for a card of it: each shown card gets its table entry with its row
    // and HandOpen {player, 1, uid} holds it face up where it lies (uid 0 when it is the whole hand); Confirm on each; a
    // click on one answers, and HandOpen {player, 0, uid} turns them back ahead of what follows. A card never shown
    // stays face down (no entry, no open).
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }, { "cid": 4201 }] })]);
    let hand = |seq: u32, cid: u32| json!({ "code": cid, "cid": cid, "controller": 1, "location": 2, "sequence": seq, "position": 10 });
    let pick = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1, "selects": [hand(0, 4200), hand(1, 4201)] });
    t.events(&[json!({ "type": 31, "player": 0, "cards": [hand(0, 4200), hand(1, 4201)] })]);
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 501 })]);
    let Prompt::Client(raw) = t.prompt(&pick) else { panic!("picked on the hand") };
    let out = client_commands(Prompt::Client(raw.clone()));
    let opened: Vec<_> = out.iter().filter(|(id, _)| *id == 0x14).collect();
    // The whole hand shown: one HandOpen for it (uid 0; per card, live, the last of five stayed a card back).
    assert_eq!(opened, [&(0x14, [1, 1, 0, 0])], "the hand held face up: {out:?}");
    assert_eq!(out.iter().filter(|(id, _)| *id == 1000).count(), 2, "each card's entry with its row: {out:?}");
    assert!(!out.iter().any(|(id, _)| *id == 0x3F2), "no list: {out:?}");
    assert_eq!(command_bits(&raw[raw.len() - 2..]), [(1 | 11 << 8, 1 << 11), (1 | 11 << 8 | 1 << 16, 1 << 11)]);
    // The second card clicked: the answer, the hand face down again ahead of the events.
    assert_eq!(t.command(CardCommand { command: 11, player: 1, zone: 11, index: 1 }), Some(Prompt::Answer(json!({ "type": 5, "indicies": [1] }))));
    let after: Vec<_> = t.events(&[]).iter().map(cmd).filter(|(id, _)| *id == 0x14).collect();
    assert_eq!(after.len(), 2, "turned back: {after:?}");
    assert!(after.iter().all(|(_, p)| p[1] == 0));
    // Shuffled after the look (Duel.ShuffleHand): on screen, even in the order it had; a second shuffle in that order
    // isn't (the player no longer knows the places).
    let shuffle = json!({ "type": 33, "player": 1, "cards": [], "cids": [4200, 4201] });
    let ids = |t: &mut Translator| t.events(std::slice::from_ref(&shuffle)).iter().map(cmd).map(|(id, _)| id).collect::<Vec<_>>();
    assert!(ids(&mut t).contains(&0x12), "the looked-at hand shuffled");
    assert!(!ids(&mut t).contains(&0x12));
    // Never shown (a new turn): no entry, no open, still clicked on the hand.
    t.events(&[json!({ "type": 40, "player": 1 })]);
    let out = client_commands(t.prompt(&pick));
    assert!(!out.iter().any(|(id, _)| *id == 0x14 || *id == 0x3F2), "{out:?}");
}

#[test]
fn a_hand_an_effect_keeps_revealed_is_held_face_up_and_a_set_card_is_named() {
    // The Eye of Truth and Mind Scan (#150): the engine's field report lists the cards kept revealed (`public`). The
    // opponent's hand gets its table entries with rows and one HandOpen for the whole of it (0x4FF1E7: uid 0), a Set
    // monster its entry and its record (the card panel 0x453740 reads the Level and stats there; it previews the card
    // when its entry has a row, tools/mod/seen-cards.h). Let go: rows back to 0, the hand cards turned down.
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }, { "cid": 4201 }, { "cid": 4202 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4202, "from": loc(1, 2, 2, 10), "to": loc(1, 4, 1, 8) })]);
    let report = |public: serde_json::Value| json!({ "type": "field", "monsters": [], "public": public });
    let at = |c: u32, l: u32, s: u32| json!({ "controller": c, "location": l, "sequence": s });
    let shown: Vec<_> = t.events(&[report(json!([at(0, 2, 0), at(1, 2, 0), at(1, 2, 1), at(1, 4, 1)]))]).iter().map(cmd).collect();
    let rows = |out: &[(u32, [u32; 4])]| out.iter().filter(|(id, _)| *id == 1000).map(|(_, p)| p[1]).collect::<Vec<_>>();
    assert_eq!(rows(&shown), [200, 201, 202], "{shown:?}");
    assert_eq!(shown.iter().filter(|(id, _)| *id == 0x14).collect::<Vec<_>>(), [&(0x14, [1, 1, 0, 0])]);
    assert_eq!(shown.iter().filter(|(id, _)| *id == 1018).count(), 2, "the hand monsters' Levels: {shown:?}");
    assert!(shown.iter().any(|(id, _)| *id == 1001), "the Set monster's record: {shown:?}");
    assert!(t.events(&[]).is_empty(), "said once");
    let hidden: Vec<_> = t.events(&[report(json!([]))]).iter().map(cmd).collect();
    assert_eq!(rows(&hidden), [0, 0, 0], "{hidden:?}");
    assert_eq!(hidden.iter().filter(|(id, p)| *id == 0x14 && p[1] == 0).count(), 2, "{hidden:?}");
}

#[test]
fn destiny_draws_card_is_shown_to_its_player_and_a_back_to_the_other() {
    // Destiny Draw (#71): the engine's own hint 0xD0 (skills.lua) comes before the draw. Each client gets the marker 0x5F8
    // {side, row} (the connection DLL's movie, tools/mod/destiny-draw.h), then the draw as ever; the row only on the
    // screen of the player who draws. The next draw is an ordinary one.
    let batch = [json!({ "type": 2, "hint_type": 0xD0, "player": 1, "hint": 0 }), json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4201 }] })];
    let markers = |t: &mut Translator| t.events(&batch).iter().map(cmd).filter(|(id, _)| *id == 0x5F8).collect::<Vec<_>>();
    let cards: HashMap<u16, CardStats> = (200..210).map(|r| (r, CardStats { cid: 4000 + r, atk: 0, def: 0, level: 4, attribute: 2, race: 12 })).collect();
    let deck: Vec<u16> = (200..210).collect();
    // The engine's player 1 is this client (`first` 1), then the opponent (`first` 0).
    let (mut mine, _) = Translator::against_player(1, [&deck, &deck], cards.clone());
    assert_eq!(markers(&mut mine), [(0x5F8, [0, 201, 0, 0])]);
    let (mut theirs, _) = Translator::against_player(0, [&deck, &deck], cards.clone());
    assert_eq!(markers(&mut theirs), [(0x5F8, [1, 0, 0, 0])]);
    let after = mine.events(&batch[1..]);
    assert!(after.iter().map(cmd).all(|(id, _)| id != 0x5F8), "{after:?}");
}

#[test]
fn a_random_pick_runs_along_the_hand_and_stops_on_its_card() {
    // Delinquent Duo (2026-12-12, live): the opponent's randomly picked card went to the Graveyard with nothing to show
    // which. MSG_RANDOM_SELECTED of a hand card is the roulette marker 0x5F6 {player, index, rounds} (the connection
    // DLL runs the hover frame along the hand twice and stops on the card), then the card's lock-on (CardLockon 0x19
    // {player, zone | index << 8}): a face-down card's, with no face shown.
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }, { "cid": 4201 }, { "cid": 4202 }] })]);
    let out: Vec<_> = t.events(&[json!({ "type": 81, "player": 0,
        "cards": [{ "controller": 1, "location": 2, "sequence": 1, "position": 10 }] })]).iter().map(cmd).collect();
    assert_eq!(out, [(0x5F6, [1, 1, 2, 0]), (0x19, [1, 11 | 1 << 8, 0, 0])]);
    // Elsewhere (a card on the field, the client's monster zone 2): its lock-on alone.
    t.events(&[json!({ "type": 50, "cid": 4200, "from": loc(1, 2, 0, 10), "to": loc(1, 4, 2, 1) })]);
    let out: Vec<_> = t.events(&[json!({ "type": 81, "player": 0, "cards": [loc(1, 4, 2, 1)] })]).iter().map(cmd).collect();
    assert_eq!(out, [(0x19, [1, 2, 0, 0])]);
}

#[test]
fn an_attack_an_effect_makes_is_aimed_from_its_monster_on_the_field() {
    // Obelisk the Tormentor's Soul Energy MAX attacks inside its own resolution (Duel.CalculateDamage after a card choice
    // under the attack-target hint 549), with no attack command of the client's before it: the target went to the card
    // list. While the client's monster's link resolves, that monster is the attacker the target is aimed from on the
    // field, as for its own attack (#51); the engine's damage step then announces the attack (MSG_ATTACK).
    let mut t = with_cards();
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 4, 2, 1) })]);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4201 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4201, "from": loc(1, 2, 0, 10), "to": loc(1, 4, 3, 1) })]);
    t.events(&[json!({ "type": 70, "code": 4100, "cid": 4100, "controller": 0, "location": 4, "sequence": 2,
        "position": 1, "description": 0, "chain_size": 1 })]);
    t.events(&[json!({ "type": 72, "chain_size": 1 })]);
    let select = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1,
        "selects": [card_at(1, 4, 1, 4200), card_at(1, 4, 3, 4201)] });
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 549 })]);
    let Prompt::Client(out) = t.prompt(&select) else { panic!("aimed on the field") };
    assert_eq!(cmds(&out[..3]), [(0xA, [0; 4]), (0xC, [2 << 8, 1, u32::MAX, 0]), (0xB, [0; 4])]);
    assert_eq!(t.unreachable_answers(), Vec::<String>::new());
    assert_eq!(t.finish(), None, "no taking it back: the effect has resolved");
    assert_eq!(t.command(CardCommand { command: 11, player: 1, zone: 3, index: 0 }), Some(Prompt::Answer(json!({ "type": 5, "indicies": [1] }))));
    // Once the link is solved, a target prompt with no attacker is the card list again.
    t.events(&[json!({ "type": 73, "chain_size": 1 })]);
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 549 })]);
    assert_eq!(client_commands(t.prompt(&select)).last().map(|&(id, _)| id), Some(0x37));
}

/// The core never clears a turn count, and the field report doesn't look in hands: a card that popped up its count in
/// the Graveyard, went to the hand and came back with the same count showed it again (Gold Sarcophagus' card,
/// discarded at the End Phase with its 2, 2026-12-12). A count is popped up only when it changed.
#[test]
fn a_card_back_in_its_pile_with_the_same_count_pops_up_nothing() {
    let (mut t, _) = translator();
    t.events(&[json!({ "type": 90, "player": 0, "drawn": [{ "cid": 4100 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 0, 1) })]);
    let field = |counts: serde_json::Value| json!({ "type": "field", "monsters": [], "turn_counts": counts });
    let counted = json!([{ "controller": 0, "location": 16, "sequence": 0, "count": 2 }]);
    let popped = |out: &[Message]| cmds(out).into_iter().filter(|c| c.0 == 0x25).count();
    assert_eq!(popped(&t.events(&[field(counted.clone())])), 1, "the count arrives in the Graveyard: a pop-up");
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 16, 0, 1), "to": loc(0, 2, 0, 10) }), field(json!([]))]);
    t.events(&[json!({ "type": 50, "cid": 4100, "from": loc(0, 2, 0, 10), "to": loc(0, 16, 0, 1) })]);
    assert_eq!(popped(&t.events(&[field(counted)])), 0, "back with the 2 it had");
    let three = json!([{ "controller": 0, "location": 16, "sequence": 0, "count": 3 }]);
    assert_eq!(popped(&t.events(&[field(three)])), 1, "a new count still pops up");
}

/// 2026-12-18 (the player's call): the chat was spammed with "click it on the field" lines. A click hint reaches the
/// chat only when the player turned `/hints` on; the option lists' texts and a shown Deck are information and stay.
#[test]
fn click_hints_stay_out_of_the_chat_unless_the_player_turned_them_on() {
    let stats = |r: u16| CardStats { cid: 4000 + r, atk: 10 * r as u32, def: 1000, level: 4, attribute: 2, race: 12 };
    let cids = (100..110).chain(200..210).map(|r| (r, stats(r))).collect::<HashMap<_, _>>();
    let (client, cpu): (Vec<u16>, Vec<u16>) = ((100..110).collect(), (200..210).collect());
    let (mut t, _) = Translator::against_player_in_order(0, [&client, &cpu], cids);
    t.events(&[json!({ "type": 90, "player": 1, "drawn": [{ "cid": 4200 }, { "cid": 4201 }] })]);
    t.events(&[json!({ "type": 50, "cid": 4200, "from": loc(1, 2, 0, 10), "to": loc(1, 8, 0, 10) })]);
    t.events(&[json!({ "type": 50, "cid": 4201, "from": loc(1, 2, 0, 10), "to": loc(1, 8, 3, 10) })]);
    t.events(&[json!({ "type": 2, "hint_type": 3, "player": 0, "hint": 502 })]);
    let target = json!({ "type": 15, "player": 0, "can_cancel": false, "min": 1, "max": 1,
        "selects": [card_at(1, 8, 0, 4200), card_at(1, 8, 3, 4201)] });
    let Prompt::Client(_) = t.prompt(&target) else { panic!("the field") };
    assert!(t.take_notes().is_empty(), "no hint by default");
}

#[test]
fn the_anime_enemy_controllers_commands_are_pressed_on_a_pad() {
    // The anime Enemy Controller (c511000604) asks ↑ ← ↓ → A B C Start again and again until a combo is entered:
    // eight options a press, pages of three and "More choices" before. Now the number dialog from 0 to 7 (one press
    // each, the option's index), titled "[pad]" and the presses so far, which the connection DLL's pad
    // (flash/controller-pad) lays its buttons over; the number dialog answers with the number (0x4C6A50's result).
    let mut t = with_cards();
    let ask = |n: u32| json!({ "type": 14, "player": 0, "options": (0..8u64).map(|i| 5505u64 << 20 | i).collect::<Vec<_>>(),
        "option_cids": vec![5505; 8], "option_texts": vec![format!("{n}"); 8] });
    let first = t.prompt(&ask(0));
    assert_eq!(server_texts(&first), [(0x3F00, "[pad]".into())], "no presses yet");
    let dialog: Vec<_> = client_commands(first).into_iter().filter(|(id, _)| *id == 0x36).collect();
    assert_eq!(dialog, [(0x36, [11, 1, 7 << 24 | 1 << 20 | 283, 0])], "the number dialog, 0 to 7 by one");
    assert_eq!(t.dialog_result(0), Some(Prompt::Answer(json!({ "type": 4, "index": 0 }))), "↑");
    // The presses so far, for the pad's display.
    let second = t.prompt(&ask(1));
    assert_eq!(server_texts(&second).last().map(|(_, s)| s.clone()), Some("[pad]0".into()));
    assert_eq!(t.dialog_result(7), Some(Prompt::Answer(json!({ "type": 4, "index": 7 }))), "Start");
    let third = t.prompt(&ask(2));
    assert_eq!(server_texts(&third).last().map(|(_, s)| s.clone()), Some("[pad]07".into()));
    // A number off the pad asks again.
    assert!(matches!(t.dialog_result(9), Some(Prompt::Client(_))));
    // Another prompt between them starts a new combo.
    t.prompt(&json!({ "type": 14, "player": 0, "options": [4100u64 << 20, 61], "option_texts": ["A", "B"] }));
    t.dialog_result(0);
    assert_eq!(server_texts(&t.prompt(&ask(3))).last().map(|(_, s)| s.clone()), Some("[pad]".into()));
}
