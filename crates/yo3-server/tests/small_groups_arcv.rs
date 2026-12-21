//! Post-5D's batch 9 (engine/added/cards.tsv, "Post-5D's batch 9: ARC-V's printed cards in no deck of their own"): the
//! printed cards ARC-V's duelists played outside a deck of their own, small groups (Yosenju, Aquaactress, Goyo, the Star
//! Fusions) and cards in no archetype. Printed cards: anime off (`Scenario::start_field`). Each scenario runs the real
//! core and compares both clients' boards after each step. Covered: summon triggers (Yosenju Kama 1, Senko the Skybolt
//! Star), summons by their own conditions (Cockadoodledoo), ignition effects (Aquaactress Arowana and Guppy), Spells
//! (Smile World, Nanana, Draw Muscle, Mimiclay) and Traps at an attack (Quaking, Storming and Blazing Mirror Force, Wall
//! of Disruption, Punch-in-the-Box). The rest is played by the self-play and fuzz of `task check:added`.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 EARTH Beast-Warrior, 2000/100, no effect

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}\n{}", s.problems, s.context());
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn defmon(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// Six filler cards on top of the Deck, so the opening and turn draws leave these cards in it.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

fn field(spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard takes Feral Imps, not the card under test
    Some(s)
}

/// Yosenju Kama 1: "If this card is Normal Summoned, you can: Immediately after this effect resolves, Normal Summon 1
/// "Yosenju" monster from your hand, except "Yosenju Kama 1"." Kama 2 follows it.
#[test]
fn yosenju_kama_1_normal_summons_kama_2_right_after() {
    let [kama1, kama2] = ["Yosenju Kama 1", "Yosenju Kama 2"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, kama1), hand(0, kama2)])) else { return };
    s.prefer(&[(0, kama2)]);
    s.run(&[Summon(kama1), Chain(kama1)]).unwrap();
    assert_eq!((s.count(0, "mzone", kama1), s.count(0, "mzone", kama2)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Senko the Skybolt Star: "If an EARTH monster(s) is Normal or Special Summoned to your field: You can Special Summon
/// this card from your hand." Warwolf is EARTH.
#[test]
fn senko_follows_an_earth_monsters_summon_from_the_hand() {
    let senko = card("Senko the Skybolt Star");
    let Some(mut s) = field(&buried(&[hand(0, senko), hand(0, WARWOLF)])) else { return };
    s.run(&[Summon(WARWOLF), Chain(senko)]).unwrap();
    assert_eq!(s.count(0, "mzone", senko), 1, "{}", s.context());
    clean(&s);
}

/// Cockadoodledoo: "If there are no monsters on the field, you can Special Summon this card (from your hand) as a Level
/// 3 monster."
#[test]
fn cockadoodledoo_comes_out_as_level_3_on_an_empty_field() {
    let cock = card("Cockadoodledoo");
    let Some(mut s) = field(&buried(&[hand(0, cock)])) else { return };
    s.run(&[SpSummon(cock)]).unwrap();
    assert_eq!((s.count(0, "mzone", cock), s.level_of(0, cock)), (1, Some(3)), "{}", s.context());
    clean(&s);
}

/// Aquaactress Arowana: "Once per turn: You can add 1 "Aquaactress" monster from your Deck to your hand." Aquaactress
/// Guppy: "Once per turn: You can Special Summon 1 "Aquaactress" monster from your hand." Arowana finds Tetra, Guppy
/// brings it out.
#[test]
fn aquaactress_arowana_searches_and_guppy_summons_from_the_hand() {
    let [arowana, guppy, tetra] = ["Aquaactress Arowana", "Aquaactress Guppy", "Aquaactress Tetra"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, arowana), mon(0, guppy), deck(0, tetra)])) else { return };
    s.run(&[Activate(arowana), Activate(guppy)]).unwrap();
    assert_eq!((s.count(0, "mzone", tetra), s.count(0, "deck", tetra)), (1, 0), "{}", s.context());
    clean(&s);
}

/// Smile World: "All face-up monsters currently on the field gain 100 ATK for each monster currently on the field, until
/// the end of this turn." Two monsters: 200 each.
#[test]
fn smile_world_raises_every_monster_by_100_a_monster() {
    let smile = card("Smile World");
    let Some(mut s) = field(&buried(&[hand(0, smile), mon(0, WARWOLF), mon(1, WARWOLF)])) else { return };
    s.run(&[Activate(smile)]).unwrap();
    assert_eq!((s.attack_of(0, WARWOLF), s.attack_of(1, WARWOLF)), (Some(2200), Some(2200)), "{}", s.context());
    clean(&s);
}

/// Nanana: "Target 1 Level 7 or Rank 7 monster you control; it gains 700 ATK/DEF until the end of this turn." Senko is
/// Level 7 (2400 ATK).
#[test]
fn nanana_raises_a_level_7_monster_by_700() {
    let [nanana, senko] = ["Nanana", "Senko the Skybolt Star"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, nanana), mon(0, senko)])) else { return };
    s.run(&[Activate(nanana)]).unwrap();
    assert_eq!(s.attack_of(0, senko), Some(3100), "{}", s.context());
    clean(&s);
}

/// Draw Muscle: "Target 1 Defense Position monster you control with 1000 or less DEF; draw 1 card". Warwolf's DEF is 100.
#[test]
fn draw_muscle_draws_for_a_low_defense_monster() {
    let muscle = card("Draw Muscle");
    let Some(mut s) = field(&buried(&[hand(0, muscle), defmon(0, WARWOLF)])) else { return };
    let before = s.count(0, "hand", FILLER);
    s.run(&[Activate(muscle)]).unwrap();
    assert_eq!((s.count(0, "grave", muscle), s.count(0, "hand", FILLER)), (1, before + 1), "{}", s.context());
    clean(&s);
}

/// Mimiclay: "If your opponent controls a monster: Target 1 Level 2 or lower Defense Position monster you control;
/// Special Summon from your Deck, in Defense Position, 1 monster with the same name". A second Guppy comes out.
#[test]
fn mimiclay_copies_a_level_2_defender_from_the_deck() {
    let [mimiclay, guppy] = ["Mimiclay", "Aquaactress Guppy"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, mimiclay), defmon(0, guppy), deck(0, guppy), mon(1, WARWOLF)])) else { return };
    s.run(&[Activate(mimiclay)]).unwrap();
    assert_eq!(s.count(0, "mzone", guppy), 2, "{}", s.context());
    clean(&s);
}

/// Quaking Mirror Force: "When an opponent's monster declares an attack: Change all your opponent's Attack Position
/// monsters to face-down Defense Position."
#[test]
fn quaking_mirror_force_sets_the_attackers_face_down() {
    let quaking = card("Quaking Mirror Force");
    let Some(mut s) = field(&buried(&[set(0, quaking), mon(1, WARWOLF)])) else { return };
    s.run_both([&[EndTurn, ChainOnAttack(quaking)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.position_of(1, WARWOLF)), (8000, Some(8)), "{}", s.context());
    clean(&s);
}

/// Storming Mirror Force: "When an opponent's monster declares an attack: Return all your opponent's Attack Position
/// monsters to the hand."
#[test]
fn storming_mirror_force_returns_the_attackers_to_the_hand() {
    let storming = card("Storming Mirror Force");
    let Some(mut s) = field(&buried(&[set(0, storming), mon(1, WARWOLF)])) else { return };
    s.run_both([&[EndTurn, ChainOnAttack(storming)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.count(1, "mzone", WARWOLF), s.count(1, "hand", WARWOLF)), (8000, 0, 1), "{}", s.context());
    clean(&s);
}

/// Blazing Mirror Force: "Destroy as many Attack Position monsters your opponent controls as possible, and if you do,
/// take damage equal to half the combined original ATK of those destroyed monsters, then inflict damage to your opponent
/// equal to the damage you took." Two Warwolves: 2000 each way.
#[test]
fn blazing_mirror_force_destroys_the_attackers_and_both_take_half() {
    let blazing = card("Blazing Mirror Force");
    let Some(mut s) = field(&buried(&[set(0, blazing), mon(1, WARWOLF), mon(1, WARWOLF)])) else { return };
    s.run_both([&[EndTurn, ChainOnAttack(blazing)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.lp(1), s.count(1, "grave", WARWOLF)), (6000, 6000, 2), "{}", s.context());
    clean(&s);
}

/// Wall of Disruption: "When an opponent's monster declares an attack: All Attack Position monsters your opponent
/// currently controls lose 800 ATK for each monster they control." Two Warwolves: 1600 each, 400 left.
#[test]
fn wall_of_disruption_cuts_800_atk_a_monster() {
    let wall = card("Wall of Disruption");
    let Some(mut s) = field(&buried(&[set(0, wall), mon(1, WARWOLF), mon(1, WARWOLF)])) else { return };
    s.run_both([&[EndTurn, ChainOnAttack(wall)], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!(s.attack_of(1, WARWOLF), Some(400), "{}", s.context());
    clean(&s);
}

/// Punch-in-the-Box: "When your opponent's monster declares an attack while they control 2 or more monsters: Target the
/// attacking monster; negate that attack, and if you do, send 1 other monster they control to the Graveyard, then the
/// targeted monster loses ATK equal to the original ATK or DEF (whichever is higher)". Feral Imp's DEF 1400 off Warwolf.
#[test]
fn punch_in_the_box_sends_the_other_monster_and_cuts_the_attacker() {
    let punch = card("Punch-in-the-Box");
    let Some(mut s) = field(&buried(&[set(0, punch), mon(1, WARWOLF), mon(1, FILLER)])) else { return };
    s.run_both([&[EndTurn, ChainOnAttack(punch)], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!((s.lp(0), s.count(1, "mzone", FILLER), s.attack_of(1, WARWOLF)), (8000, 0, Some(600)), "{}", s.context());
    clean(&s);
}
