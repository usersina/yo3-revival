//! Staples, part 3 (rows 8135-8137 of engine/added/cards.tsv: the printed staples the owner picked on 2026-12-13): Pot of
//! Prosperity (the 3 or 6 declaration offered only when the Extra Deck holds enough, the Deck-top add and the cards banished
//! as cost), Dimensional Barrier (the five-option type window the client has to show, then a Synchro declared: its Special
//! Summon refused and the effects of one on the field negated) and Borreload Savage Dragon (no Link Monster can exist here:
//! its equip trigger has no target and its negate's counter cost can never be paid, so it is a 3000 ATK body). Printed cards,
//! anime off (`Scenario::start_field`); each effect goes through the real core with both seats' client models checked.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};
use yo3_server::ocg::{Response, msg};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const GIANT_SOLDIER: u16 = 4080; // Level 3 Rock, 1300/2000
const BATTLE_WARRIOR: u16 = 4106; // Level 3 EARTH Warrior, 700/1000
const POT_OF_GREED: u16 = 4844;
const BEWD: u16 = 4007; // Blue-Eyes White Dragon

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// `cards` with six Feral Imps on top of team 0's Deck first: a Deck spawn lies on top, and the opening hand (5) and turn 1's
/// draw (1) would take a card a test means to find in the Deck.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

fn field_extra(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], extra), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard at the end of turn 1 takes Feral Imps
    Some(s)
}

/// Whether the idle prompt now offers this card among its activations / Special Summons.
fn offers(s: &Scenario, list: &str, cid: u16) -> bool {
    s.prompt()[list].as_array().is_some_and(|v| v.iter().any(|c| c["cid"] == cid))
}

fn is_number_ask(p: &serde_json::Value) -> bool { p["type"] == msg::ANNOUNCE_NUMBER }

// ---------------------------------------------------------------------------------------------------------------
// Pot of Prosperity
// ---------------------------------------------------------------------------------------------------------------

/// Pot of Prosperity: "Banish 3 or 6 cards from your Extra Deck, face-down; excavate that many cards from the top of your Deck,
/// add 1 of them to your hand, and place the rest on the bottom of your Deck..." With 6 Extra Deck cards the declaration offers
/// both 3 and 6 (through the client's windows too); 3 banishes 3 face-down and Blue-Eyes, among the top 3 cards, reaches the hand.
#[test]
fn pot_of_prosperity_offers_3_and_6_and_adds_one_of_three() {
    let (pot, goyo) = (card("Pot of Prosperity"), card("Goyo Guardian"));
    let spawns = buried(&[deck(0, BEWD), deck(0, GIANT_SOLDIER), deck(0, BATTLE_WARRIOR)]).into_iter().chain([hand(0, pot)]).collect::<Vec<_>>();
    let Some(mut s) = field_extra(&[goyo; 6], &spawns) else { return };
    s.prefer(&[(0, BEWD)]);
    s.run_to(&[Activate(pot)], is_number_ask).unwrap();
    assert_eq!(s.prompt()["options"], serde_json::json!([3, 6]), "3 and 6 on offer: {}", s.context());
    let windows = s.windows(0).expect("the declaration goes to the player as the client's windows");
    assert!(!windows.is_empty());
    clean(&s);
    let deck_before = s.state()[0]["deck"].as_u64().unwrap();
    s.declare_number(Some(3));
    s.run(&[]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", goyo), 3, "3 banished as cost: {}", s.context());
    assert_eq!(s.count(0, "extra", goyo), 3, "3 left in the Extra Deck: {}", s.context());
    assert_eq!(s.count(0, "hand", BEWD), 1, "Blue-Eyes was added: {}", s.context());
    assert_eq!(s.count(0, "grave", pot), 1, "{}", s.context());
    assert_eq!(s.state()[0]["deck"].as_u64().unwrap(), deck_before - 1, "one card left the Deck: {}", s.context());
}

/// Pot of Prosperity, declaring 6: six face-down banished from the Extra Deck, the sixth Deck-top card chosen into the hand.
#[test]
fn pot_of_prosperity_declaring_six_banishes_six() {
    let (pot, goyo) = (card("Pot of Prosperity"), card("Goyo Guardian"));
    let spawns = buried(&[deck(0, GIANT_SOLDIER), deck(0, FILLER), deck(0, FILLER), deck(0, FILLER), deck(0, FILLER), deck(0, BEWD)])
        .into_iter().chain([hand(0, pot)]).collect::<Vec<_>>();
    let Some(mut s) = field_extra(&[goyo; 7], &spawns) else { return };
    s.prefer(&[(0, BEWD)]);
    s.declare_number(Some(6));
    s.run(&[Activate(pot)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", goyo), s.count(0, "extra", goyo)), (6, 1), "{}", s.context());
    assert_eq!(s.count(0, "hand", BEWD), 1, "the sixth card of the Deck top was found: {}", s.context());
}

/// Pot of Prosperity: with exactly 3 Extra Deck cards only 3 is offered; with 2 the card cannot be activated at all.
#[test]
fn pot_of_prosperity_needs_three_cards_in_the_extra_deck() {
    let (pot, goyo) = (card("Pot of Prosperity"), card("Goyo Guardian"));
    let spawns = buried(&[deck(0, BEWD), deck(0, GIANT_SOLDIER), deck(0, BATTLE_WARRIOR)]).into_iter().chain([hand(0, pot)]).collect::<Vec<_>>();
    let Some(mut s) = field_extra(&[goyo; 2], &spawns) else { return };
    s.run(&[]).unwrap();
    assert!(!offers(&s, "activates", pot), "2 Extra Deck cards: not offered: {}", s.context());
    clean(&s);

    let Some(mut s) = field_extra(&[goyo; 3], &spawns) else { return };
    s.run_to(&[Activate(pot)], is_number_ask).unwrap();
    assert_eq!(s.prompt()["options"], serde_json::json!([3]), "only 3 with 3 cards: {}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Dimensional Barrier
// ---------------------------------------------------------------------------------------------------------------

/// Dimensional Barrier: "Declare 1 of these card types: Ritual, Fusion, Synchro, Xyz or Pendulum. Neither player can Special
/// Summon monsters of the declared type this turn..." The five-option window is shown to the client without a model problem;
/// Synchro (index 2): Goyo Guardian, offered as a Synchro Summon in the control, is not offered after the Barrier.
#[test]
fn dimensional_barrier_refuses_the_declared_special_summon() {
    let (barrier, krebons, goyo) = (card("Dimensional Barrier"), card("Krebons"), card("Goyo Guardian"));
    let spawns = [set(0, barrier), mon(0, krebons), mon(0, FILLER)];
    let Some(mut s) = field_extra(&[goyo], &spawns) else { return };
    s.run(&[]).unwrap();
    assert!(offers(&s, "special_summons", goyo), "the control: Goyo Guardian can be Synchro Summoned: {}", s.context());

    let Some(mut s) = field_extra(&[goyo], &spawns) else { return };
    s.run_to(&[Activate(barrier)], |p| p["type"] == msg::SELECT_OPTION).unwrap();
    assert_eq!(s.prompt()["options"].as_array().map(Vec::len), Some(5), "Ritual, Fusion, Synchro, Xyz, Pendulum: {}", s.context());
    assert!(s.windows(0).is_some(), "the client gets the option window: {}", s.context());
    clean(&s);
    s.respond(Response::Option(2).json()).unwrap();
    s.run(&[]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", barrier), 1, "{}", s.context());
    assert!(!offers(&s, "special_summons", goyo), "no Synchro Summon this turn: {}", s.context());
}

/// Dimensional Barrier on Synchro: "...the effects of monsters of that type on the field are negated." Goyo Guardian's "when this
/// card destroys a monster by battle: Special Summon it to your side" is used in the control (the Imp crosses over) and is gone
/// after the Barrier (the Imp goes to its Graveyard).
#[test]
fn dimensional_barrier_negates_the_effects_of_the_declared_type_on_the_field() {
    let (barrier, goyo) = (card("Dimensional Barrier"), card("Goyo Guardian"));
    let spawns = [set(0, barrier), mon(0, goyo), mon(1, FILLER)];
    let Some(mut s) = field_extra(&[], &spawns) else { return };
    s.run_both([&[EndTurn, Attack(goyo), Chain(goyo)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", FILLER), 1, "the control: the Imp came over: {}", s.context());

    let Some(mut s) = field_extra(&[], &spawns) else { return };
    s.choose_options(&[2]);
    s.run_both([&[EndTurn, Activate(barrier), Attack(goyo), Chain(goyo)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", FILLER), 1, "the Imp was destroyed: {}", s.context());
    assert_eq!(s.count(0, "mzone", FILLER), 0, "Goyo's effect was negated: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Borreload Savage Dragon
// ---------------------------------------------------------------------------------------------------------------

/// Borreload Savage Dragon: "When this card is Synchro Summoned: You can equip 1 Link Monster from your Graveyard to this card"
/// and "(Quick Effect) when your opponent activates a card or effect: You can remove 1 Borreload Counter from this card; negate
/// the activation..." No Link Monster can exist here: Krebons and two Level 3 monsters Synchro Summon it (a Level 8, 3000 ATK),
/// no equip trigger is offered (the chain never asks), and when team 1 activates Pot of Greed it is not asked either (no
/// counter to pay with): Pot of Greed resolves, the Dragon stays at 3000 and no card was equipped.
#[test]
fn borreload_savage_dragon_has_no_equip_and_no_negate_here() {
    let (borreload, krebons) = (card("Borreload Savage Dragon"), card("Krebons"));
    let spawns = [mon(0, krebons), mon(0, GIANT_SOLDIER), mon(0, BATTLE_WARRIOR), hand(1, POT_OF_GREED)];
    let Some(mut s) = field_extra(&[borreload], &spawns) else { return };
    s.run(&[]).unwrap();
    assert!(offers(&s, "special_summons", borreload), "Synchro Summon on offer: {}", s.context());
    // Neither the equip trigger nor the negate is ever put to team 0, as a chain chance or as a yes/no.
    let asked = |p: &serde_json::Value| {
        let named = |list: &str| p[list].as_array().is_some_and(|v| v.iter().any(|c| c["cid"] == borreload));
        (p["type"] == msg::SELECT_CHAIN && named("selects")) || (p["type"] == msg::SELECT_EFFECTYN && p["cid"] == borreload)
    };
    s.run_to(&[SpSummon(borreload), EndTurn], asked).unwrap();
    assert!(!asked(s.prompt()), "no Synchro-Summon trigger: {}", s.context());
    // Team 1's turn: it activates Pot of Greed, and every prompt on the way is checked for Borreload's negate.
    for _ in 0..40 {
        let p = s.prompt().clone();
        assert!(!asked(&p), "the negate was offered: {}", s.context());
        if s.count(1, "grave", POT_OF_GREED) == 1 {
            break;
        }
        let at = (p["type"] == msg::SELECT_IDLECMD && p["player"] == 1).then(|| p["activates"].as_array()?.iter().position(|c| c["cid"] == POT_OF_GREED)).flatten();
        match at {
            Some(i) => s.respond(serde_json::json!({"type": 1, "action": yo3_server::ocg::idle::ACTIVATE, "index": i})).unwrap(),
            None => s.pass().unwrap(),
        }
    }
    clean(&s);
    assert_eq!(s.count(0, "mzone", borreload), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, borreload), Some(3000), "a 3000 ATK body: {}", s.context());
    assert_eq!(s.count(1, "grave", POT_OF_GREED), 1, "Pot of Greed resolved, not negated: {}", s.context());
    assert_eq!(s.state()[0]["szone"].as_array().map_or(0, |z| z.iter().filter(|c| !c.is_null()).count()), 0, "nothing equipped: {}", s.context());
}
