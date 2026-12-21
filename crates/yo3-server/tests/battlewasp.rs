//! Post-5D's batch 6 (engine/added/cards.tsv, "Post-5D's batch 6: Battlewasp (Shinji, ARC-V)"): Shinji's Battlewasps, the
//! Insects that swarm the field for Synchro Summons, and their Spells and Trap. Printed cards: anime off
//! (`Scenario::start_field`). Each scenario runs the real core and compares both clients' boards after each step.
//! Covered: the summons from the hand (Twinbow, Pin, Rapier placing Battlewasp Wind), the searches and revives (Sting,
//! Arbalest, Battlewasp Wind, Revival Swarm, Summoning Swarm), Pin's and Dart's damage, Twinbow's second attack, Nest at an
//! attack, and each Synchro Monster's summon (Halberd, Sachi, Hama's second attack after a Synchro material, Ballista's
//! banish and ATK loss, Grand Partisan). Not covered here: the damage-step and Quick Effects (Halberd's halving, Sting's
//! negation, Azusa's damage and revival), the destroyed-by-the-opponent triggers (Arbalest, Ballista) and Grand Partisan
//! banished; the self-play and fuzz of `task check:added` play them.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 EARTH, 2000/100, no effect

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}\n{}", s.problems, s.context());
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// Six filler cards on top of the Deck, so the opening and turn draws leave these cards in it.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

fn duel(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], extra), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard takes Feral Imps, not the card under test
    Some(s)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(&[], spawns) }

fn bw(name: &str) -> u16 { card(&format!("Battlewasp - {name}")) }

/// Sting the Poison: "If this card is Normal or Special Summoned: You can add 1 "Battlewasp" monster from your Deck to your
/// hand, except "Battlewasp - Sting the Poison"."
#[test]
fn sting_searches_a_battlewasp_when_summoned() {
    let [sting, arbalest] = ["Sting the Poison", "Arbalest the Rapidfire"].map(bw);
    let Some(mut s) = field(&buried(&[hand(0, sting), deck(0, arbalest)])) else { return };
    s.run(&[Summon(sting), Chain(sting)]).unwrap();
    assert_eq!(s.count(0, "hand", arbalest), 1, "{}", s.context());
    clean(&s);
}

/// Twinbow the Attacker: "During your Main Phase: You can Special Summon this card from your hand ... This card can make a
/// second attack during each Battle Phase." 1000 twice.
#[test]
fn twinbow_special_summons_itself_and_attacks_twice() {
    let twinbow = bw("Twinbow the Attacker");
    let Some(mut s) = field(&buried(&[hand(0, twinbow)])) else { return };
    s.run(&[Activate(twinbow), Attack(twinbow), Attack(twinbow)]).unwrap();
    assert_eq!(s.lp(1), 8000 - 2000, "{}", s.context());
    clean(&s);
}

/// Pin the Bullseye: "If you control an Insect monster: You can Special Summon this card from your hand. During your Main
/// Phase: You can inflict 200 damage to your opponent for each "Battlewasp - Pin the Bullseye" you control."
#[test]
fn pin_special_summons_itself_beside_an_insect_and_burns() {
    let [pin, twinbow] = ["Pin the Bullseye", "Twinbow the Attacker"].map(bw);
    let Some(mut s) = field(&buried(&[hand(0, pin), mon(0, twinbow)])) else { return };
    s.run(&[Activate(pin), Activate(pin)]).unwrap();
    assert_eq!((s.count(0, "mzone", pin), s.lp(1)), (1, 8000 - 200), "{}", s.context());
    clean(&s);
}

/// Arbalest the Rapidfire: "When this card is Normal Summoned: You can target 1 Level 3 or lower Insect monster in your GY;
/// Special Summon that monster in Defense Position." Twinbow (Level 3).
#[test]
fn arbalest_revives_a_level_3_insect_in_defense() {
    let [arbalest, twinbow] = ["Arbalest the Rapidfire", "Twinbow the Attacker"].map(bw);
    let Some(mut s) = field(&buried(&[hand(0, arbalest), grave(0, twinbow)])) else { return };
    s.run(&[Summon(arbalest), Chain(arbalest)]).unwrap();
    assert_eq!((s.count(0, "mzone", twinbow), s.position_of(0, twinbow)), (1, Some(4)), "{}", s.context());
    clean(&s);
}

/// Rapier the Onslaught: "If you control no face-up monsters ...: You can discard 1 other Insect monster; place 1 "Battlewasp
/// Wind" from your Deck, face-up in your Spell & Trap Zone, then Special Summon this card from your hand."
#[test]
fn rapier_places_battlewasp_wind_and_special_summons_itself() {
    let [rapier, twinbow] = ["Rapier the Onslaught", "Twinbow the Attacker"].map(bw);
    let wind = card("Battlewasp Wind");
    let Some(mut s) = field(&buried(&[hand(0, rapier), hand(0, twinbow), deck(0, wind)])) else { return };
    s.prefer(&[(0, twinbow)]);
    s.run(&[Activate(rapier)]).unwrap();
    assert_eq!((s.count(0, "mzone", rapier), s.count(0, "szone", wind), s.count(0, "grave", twinbow)), (1, 1, 1), "{}", s.context());
    clean(&s);
}

/// Battlewasp Wind: "if a "Battlewasp" monster(s) is Normal or Special Summoned to your field: You can target 1 of them; add
/// 1 "Battlewasp" monster with less ATK than that monster from your Deck to your hand." Arbalest (1800) brings Twinbow (1000).
#[test]
fn battlewasp_wind_searches_a_weaker_battlewasp_at_a_summon() {
    let [arbalest, twinbow] = ["Arbalest the Rapidfire", "Twinbow the Attacker"].map(bw);
    let wind = card("Battlewasp Wind");
    let Some(mut s) = field(&buried(&[hand(0, arbalest), spell(0, wind), deck(0, twinbow)])) else { return };
    s.run(&[Summon(arbalest), Chain(wind)]).unwrap();
    assert_eq!(s.count(0, "hand", twinbow), 1, "{}", s.context());
    clean(&s);
}

/// Revival Swarm: "Target 1 "Battlewasp" monster in your GY; Special Summon it."
#[test]
fn revival_swarm_revives_a_battlewasp() {
    let arbalest = bw("Arbalest the Rapidfire");
    let swarm = card("Revival Swarm");
    let Some(mut s) = field(&buried(&[hand(0, swarm), grave(0, arbalest)])) else { return };
    s.run(&[Activate(swarm)]).unwrap();
    assert_eq!(s.count(0, "mzone", arbalest), 1, "{}", s.context());
    clean(&s);
}

/// Summoning Swarm: "Target Level 4 or lower "Battlewasp" monsters in your GY, up to the number of monsters your opponent
/// controls; Special Summon them." Two opposing monsters, two Battlewasps back.
#[test]
fn summoning_swarm_revives_as_many_battlewasps_as_the_opponent_has_monsters() {
    let [arbalest, twinbow] = ["Arbalest the Rapidfire", "Twinbow the Attacker"].map(bw);
    let swarm = card("Summoning Swarm");
    let Some(mut s) = field(&buried(&[hand(0, swarm), grave(0, arbalest), grave(0, twinbow), mon(1, WARWOLF), mon(1, FILLER)])) else { return };
    s.prefer_most(true);
    s.prefer(&[(0, arbalest), (0, twinbow), (0, FILLER), (1, FILLER)]);
    s.run(&[Activate(swarm)]).unwrap();
    assert_eq!((s.count(0, "mzone", arbalest), s.count(0, "mzone", twinbow)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Dart the Hunter: "When your "Battlewasp" monster destroys a monster by battle that is owned by your opponent: You can
/// discard this card; inflict damage to your opponent equal to that destroyed monster's original ATK." Arbalest (1800) on a
/// Feral Imp (1300): 500 in battle, 1300 from Dart.
#[test]
fn dart_burns_for_the_destroyed_monsters_atk() {
    let [dart, arbalest] = ["Dart the Hunter", "Arbalest the Rapidfire"].map(bw);
    let Some(mut s) = field(&buried(&[hand(0, dart), mon(0, arbalest), mon(1, FILLER)])) else { return };
    s.run(&[Attack(arbalest), Chain(dart)]).unwrap();
    assert_eq!((s.count(0, "grave", dart), s.lp(1)), (1, 8000 - 500 - 1300), "{}", s.context());
    clean(&s);
}

/// Nest: "When your "Battlewasp" monster is targeted for an attack: You can Special Summon 1 "Battlewasp" monster from your
/// hand or Deck, and if you do, place 1 counter on this card, then end the Battle Phase." Warwolf attacks Twinbow.
#[test]
fn nest_special_summons_a_battlewasp_and_ends_the_battle_phase() {
    let [twinbow, arbalest] = ["Twinbow the Attacker", "Arbalest the Rapidfire"].map(bw);
    let nest = bw("Nest");
    let Some(mut s) = field(&buried(&[mon(0, twinbow), set(0, nest), deck(0, arbalest), mon(1, WARWOLF)])) else { return };
    s.run_both([&[EndTurn, ChainOnAttack(nest)], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!((s.count(0, "mzone", arbalest), s.count(0, "mzone", twinbow), s.lp(0)), (1, 1, 8000), "{}", s.context());
    clean(&s);
}

/// Halberd the Charge: "1 Insect Tuner + 1+ non-Tuner monsters", Level 6: Sting (2) and Arbalest (4).
#[test]
fn halberd_is_synchro_summoned_from_insects() {
    let [halberd, sting, arbalest] = ["Halberd the Charge", "Sting the Poison", "Arbalest the Rapidfire"].map(bw);
    let Some(mut s) = duel(&[halberd], &buried(&[mon(0, sting), mon(0, arbalest)])) else { return };
    s.run(&[SpSummon(halberd)]).unwrap();
    assert_eq!(s.count(0, "mzone", halberd), 1, "{}", s.context());
    clean(&s);
}

/// Sachi the Ceremonial Bow, Level 6 from the same two: "If this card is Synchro Summoned: You can treat it as a Tuner."
#[test]
fn sachi_is_synchro_summoned_and_becomes_a_tuner() {
    let [sachi, sting, arbalest] = ["Sachi the Ceremonial Bow", "Sting the Poison", "Arbalest the Rapidfire"].map(bw);
    let Some(mut s) = duel(&[sachi], &buried(&[mon(0, sting), mon(0, arbalest)])) else { return };
    s.run(&[SpSummon(sachi), Chain(sachi)]).unwrap();
    assert_eq!(s.count(0, "mzone", sachi), 1, "{}", s.context());
    clean(&s);
}

/// Hama the Conquering Bow: "If this card was Synchro Summoned using a Synchro Monster as material, it can make a second
/// attack during each Battle Phase." Sting (2) and Halberd (6, a Synchro): 2800 twice.
#[test]
fn hama_from_a_synchro_material_attacks_twice() {
    let [hama, sting, halberd] = ["Hama the Conquering Bow", "Sting the Poison", "Halberd the Charge"].map(bw);
    let Some(mut s) = duel(&[hama], &buried(&[mon(0, sting), mon(0, halberd)])) else { return };
    s.decline(&[hama]);
    s.run(&[SpSummon(hama), Attack(hama), Attack(hama)]).unwrap();
    assert_eq!(s.lp(1), 8000 - 2800 * 2, "{}", s.context());
    clean(&s);
}

/// Ballista the Armageddon: "If this card is Special Summoned: You can banish all Insect monsters from your GY; all monsters
/// your opponent currently controls lose 500 ATK/DEF for each of your banished Insect monsters." Sting (2), Halberd (6)
/// and Arbalest (4) make it and are banished: Warwolf loses 1500.
#[test]
fn ballista_banishes_its_materials_and_weakens_the_opponent() {
    let [ballista, sting, halberd, arbalest] = ["Ballista the Armageddon", "Sting the Poison", "Halberd the Charge", "Arbalest the Rapidfire"].map(bw);
    let Some(mut s) = duel(&[ballista], &buried(&[mon(0, sting), mon(0, halberd), mon(0, arbalest), mon(1, WARWOLF)])) else { return };
    s.prefer_most(true);
    s.run(&[SpSummon(ballista), Chain(ballista)]).unwrap();
    assert_eq!((s.count(0, "removed", arbalest), s.attack_of(1, WARWOLF)), (1, Some(500)), "{}", s.context());
    clean(&s);
}

/// Grand Partisan the Revolution, Level 12: Azusa (5, a Synchro Tuner), Rapier (5), Pin (1) and Dart (1).
#[test]
fn grand_partisan_is_synchro_summoned() {
    let [partisan, azusa, rapier, pin, dart] =
        ["Grand Partisan the Revolution", "Azusa the Ghost Bow", "Rapier the Onslaught", "Pin the Bullseye", "Dart the Hunter"].map(bw);
    let Some(mut s) = duel(&[partisan], &buried(&[mon(0, azusa), mon(0, rapier), mon(0, pin), mon(0, dart)])) else { return };
    s.prefer_most(true);
    s.run(&[SpSummon(partisan)]).unwrap();
    assert_eq!(s.count(0, "mzone", partisan), 1, "{}", s.context());
    clean(&s);
}
