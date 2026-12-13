//! Staples, group 1 (rows 8129-8131 of engine/added/cards.tsv: popular printed cards the game never had): Called by the Grave,
//! Drowning Mirror Force and Trap Trick. Printed cards, anime off (`Scenario::start_field`); each effect goes through the real
//! core with both seats' client models checked after every step. Called by the Grave banishes a monster from the opponent's
//! Graveyard and negates its same-name copies (Tribe-Infecting Virus's ignition effect, against a control without the card), Drowning
//! Mirror Force shuffles only the Attack Position monsters at a direct attack, Trap Trick banishes a Normal Trap and Sets the
//! same one from the Deck so it can be activated this turn, then keeps its controller to one more Trap activation.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const GIANT_SOLDIER: u16 = 4080; // Giant Soldier of Stone: Level 3 Rock, 1300/2000, no effect

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// `cards` with six Feral Imps on top of team 0's Deck first: a Deck spawn lies on top, and the opening hand (5) and turn 1's
/// draw (1) would take a card a test means to find in the Deck.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

fn field(spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard at the end of turn 1 takes Feral Imps
    Some(s)
}

/// Whether the idle prompt now offers this card among its activations / Special Summons.
fn offers(s: &Scenario, list: &str, cid: u16) -> bool {
    s.prompt()[list].as_array().is_some_and(|v| v.iter().any(|c| c["cid"] == cid))
}

// ---------------------------------------------------------------------------------------------------------------
// Called by the Grave
// ---------------------------------------------------------------------------------------------------------------

/// Called by the Grave: "Target 1 monster in your opponent's GY; banish it, and if you do, until the end of the next turn, its
/// effects are negated, as well as the activated effects and effects on the field of monsters with the same original name."
/// Team 1's Tribe-Infecting Virus lies in its Graveyard and another stands on its field; team 1 activates it in its turn.
/// After Called by the Grave the Graveyard copy is banished and the field copy's activation is negated when it resolves (the
/// copy stays; in the control it destroys itself by declaring Warrior).
#[test]
fn called_by_the_grave_banishes_the_target_and_negates_its_namesakes() {
    let [cbtg, virus] = ["Called by the Grave", "Tribe-Infecting Virus"].map(card);
    let spawns = [hand(0, cbtg), mon(0, GIANT_SOLDIER), grave(1, virus), mon(1, virus)];

    // The control: the field copy's effect resolves (the engine declares the Warrior Type: it destroys itself).
    let Some(mut s) = field(&spawns[1..]) else { return };
    s.run_both([&[EndTurn], &[Activate(virus)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", virus), 2, "control: the effect resolved: {}", s.context());

    let Some(mut s) = field(&spawns) else { return };
    s.run_both([&[Activate(cbtg), EndTurn], &[Activate(virus)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", virus), s.count(1, "removed", virus)), (0, 1), "banished: {}", s.context());
    assert_eq!(s.count(0, "grave", cbtg), 1, "the Quick-Play went to the Graveyard: {}", s.context());
    assert_eq!(s.count(1, "mzone", virus), 1, "the field copy's activation was negated: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Drowning Mirror Force
// ---------------------------------------------------------------------------------------------------------------

/// Drowning Mirror Force: "When an opponent's monster declares a direct attack: Shuffle all your opponent's Attack Position
/// monsters into the Deck." Team 0 Sets it; team 1 attacks directly with Feral Imp while Giant Soldier of Stone stands in
/// Defense Position: the Imp is shuffled into the Deck and the attack stops (no damage), the Defense monster stays.
#[test]
fn drowning_mirror_force_shuffles_the_attackers_into_the_deck() {
    let dmf = card("Drowning Mirror Force");
    let Some(mut s) = field(&[hand(0, dmf), mon(1, FILLER), def(1, GIANT_SOLDIER)]) else { return };
    s.run_both([&[SetSpell(dmf), EndTurn, ChainOnAttack(dmf)], &[EndTurn, Attack(FILLER)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", dmf), 1, "the Trap was used: {}", s.context());
    assert_eq!(s.count(1, "mzone", FILLER), 0, "the Attack Position monster left: {}", s.context());
    assert_eq!(s.count(1, "grave", FILLER), 0, "shuffled, not destroyed: {}", s.context());
    assert_eq!(s.count(1, "removed", FILLER), 0, "{}", s.context());
    assert_eq!(s.count(1, "mzone", GIANT_SOLDIER), 1, "the Defense Position monster stays: {}", s.context());
    assert_eq!(s.lp(0), 8000, "the attack never landed: {}", s.context());
}

/// Drowning Mirror Force answers a direct attack only: with a monster of team 0's on the field the attack is on that monster,
/// so the Set Trap is not chained and stays Set.
#[test]
fn drowning_mirror_force_ignores_an_attack_on_a_monster() {
    let dmf = card("Drowning Mirror Force");
    let Some(mut s) = field(&[hand(0, dmf), mon(0, GIANT_SOLDIER), mon(1, FILLER)]) else { return };
    let err = s.run_both([&[SetSpell(dmf), EndTurn, ChainOnAttack(dmf)], &[EndTurn, Attack(FILLER)]]).expect_err("no direct attack");
    assert!(err.contains("never became possible"), "{err}");
    clean(&s);
    assert_eq!(s.count(0, "szone", dmf), 1, "the Trap was not used: {}", s.context());
    assert_eq!(s.count(0, "grave", dmf), 0, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Trap Trick
// ---------------------------------------------------------------------------------------------------------------

/// Trap Trick: "Banish 1 Normal Trap from your Deck, except "Trap Trick", and if you do, Set 1 card with the same name directly
/// from your Deck. It can be activated this turn." Raigeki Break is the Deck's Normal Trap, twice: one is banished, the other
/// is Set and activated in the same turn, destroying team 1's Feral Imp (its discard cost a Feral Imp of team 0's hand).
#[test]
fn trap_trick_sets_a_normal_trap_that_can_be_activated_this_turn() {
    let [trick, raigeki] = ["Trap Trick", "Raigeki Break"].map(card);
    let spawns = buried(&[set(0, trick), deck(0, raigeki), deck(0, raigeki), mon(1, FILLER)]);
    let Some(mut s) = field(&spawns) else { return };
    s.run(&[Activate(trick)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", raigeki), 1, "one banished: {}", s.context());
    assert_eq!(s.count(0, "szone", raigeki), 1, "one Set: {}", s.context());
    assert_eq!(s.count(0, "deck", raigeki), 0, "{}", s.context());
    assert!(offers(&s, "activates", raigeki), "the Set Trap can be activated this turn: {}", s.context());
    s.run(&[Activate(raigeki)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", FILLER), 0, "Raigeki Break destroyed the Imp: {}", s.context());
    assert_eq!(s.count(0, "grave", raigeki), 1, "{}", s.context());
}

/// Trap Trick: "You can only activate 1 Trap Card for the rest of this turn after this card resolves." A Set Compulsory
/// Evacuation Device is offered before Trap Trick and still after it (one more Trap is allowed), but once the Trick's Raigeki
/// Break has been activated it is not offered any more.
#[test]
fn trap_trick_keeps_its_controller_to_one_more_trap_this_turn() {
    let [trick, raigeki, device] = ["Trap Trick", "Raigeki Break", "Compulsory Evacuation Device"].map(card);
    let spawns = buried(&[set(0, trick), set(0, device), deck(0, raigeki), deck(0, raigeki), mon(1, FILLER)]);
    let Some(mut s) = field(&spawns) else { return };
    s.run(&[]).unwrap();
    assert!(offers(&s, "activates", device), "before: {}", s.context());
    s.run(&[Activate(trick)]).unwrap();
    clean(&s);
    assert!(offers(&s, "activates", raigeki), "the new Trap is open: {}", s.context());
    assert!(offers(&s, "activates", device), "one more Trap is allowed: {}", s.context());
    s.run(&[Activate(raigeki)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", raigeki), 1, "{}", s.context());
    assert!(!offers(&s, "activates", device), "the other Trap is locked: {}", s.context());
}
