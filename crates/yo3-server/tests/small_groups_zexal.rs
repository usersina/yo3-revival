//! Post-5D's batch 8 (engine/added/cards.tsv, "Post-5D's batch 8: ZEXAL's printed cards in no deck of their own"): the
//! printed cards ZEXAL's duelists played outside a deck of their own, small groups (Bounzer, Butterspy, Malicevorous,
//! Super Defense Robot, Crashbug) and cards in no archetype. Printed cards: anime off (`Scenario::start_field`). Each
//! scenario runs the real core and compares both clients' boards after each step. Covered: summons by their own
//! conditions (Night Express Knight, Hammer Bounzer, Schwarzschild Limit Dragon, Mythic Water Dragon, Parsec, Gillagillancer,
//! Silent Angler, Malicevorous Fork, Garbage Lord), summon triggers (Malicevorous Knife, Achacha Archer, Big Whale), ignition
//! effects (Deep Sweeper, Chachaka Archer, Cardcar D, Garbage Ogre), Spells and Traps (Burst Rebirth, Iron Call, Reverse
//! Glasses, Doom Donuts' flip). The rest is played by the self-play and fuzz of `task check:added`.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 EARTH Beast-Warrior, 2000/100, no effect
const POLYMERIZATION: u16 = 4837;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}\n{}", s.problems, s.context());
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn setmon(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterSet, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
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

/// Night Express Knight: "You can Normal Summon this card without Tributing, but its original ATK becomes 0."
#[test]
fn night_express_knight_is_normal_summoned_without_tributes_at_0_atk() {
    let knight = card("Night Express Knight");
    let Some(mut s) = field(&buried(&[hand(0, knight)])) else { return };
    s.run(&[Summon(knight)]).unwrap();
    assert_eq!(s.attack_of(0, knight), Some(0), "{}", s.context());
    clean(&s);
}

/// Hammer Bounzer: "If your opponent controls a card and you control no cards, you can Normal Summon this card without
/// Tributing."
#[test]
fn hammer_bounzer_is_normal_summoned_without_tributes_on_an_empty_field() {
    let hammer = card("Hammer Bounzer");
    let Some(mut s) = field(&buried(&[hand(0, hammer), mon(1, WARWOLF)])) else { return };
    s.run(&[Summon(hammer)]).unwrap();
    assert_eq!(s.count(0, "mzone", hammer), 1, "{}", s.context());
    clean(&s);
}

/// Schwarzschild Limit Dragon: "If your opponent controls a monster with 2000 or more ATK, you can Special Summon this card".
/// Parsec, the Interstellar Dragon: "If you control a Level 8 monster, you can Normal Summon this card without Tributing."
#[test]
fn schwarzschild_special_summons_itself_and_parsec_follows_without_tributes() {
    let [schwarzschild, parsec] = ["Schwarzschild Limit Dragon", "Parsec, the Interstellar Dragon"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, schwarzschild), hand(0, parsec), mon(1, WARWOLF)])) else { return };
    s.run(&[SpSummon(schwarzschild), Summon(parsec)]).unwrap();
    assert_eq!((s.count(0, "mzone", schwarzschild), s.count(0, "mzone", parsec)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Mythic Water Dragon: "If you control an EARTH monster, you can Special Summon this card (from your hand)."
#[test]
fn mythic_water_dragon_special_summons_itself_beside_an_earth_monster() {
    let dragon = card("Mythic Water Dragon");
    let Some(mut s) = field(&buried(&[hand(0, dragon), mon(0, WARWOLF)])) else { return };
    s.run(&[SpSummon(dragon)]).unwrap();
    assert_eq!(s.count(0, "mzone", dragon), 1, "{}", s.context());
    clean(&s);
}

/// Gillagillancer: "If your opponent controls a monster and you control no monsters, you can Special Summon this card".
#[test]
fn gillagillancer_special_summons_itself_onto_an_empty_field() {
    let lancer = card("Gillagillancer");
    let Some(mut s) = field(&buried(&[hand(0, lancer), mon(1, WARWOLF)])) else { return };
    s.run(&[SpSummon(lancer)]).unwrap();
    assert_eq!(s.count(0, "mzone", lancer), 1, "{}", s.context());
    clean(&s);
}

/// Silent Angler: "If you control a WATER monster, you can Special Summon this card (from your hand)". Needle Sunfish.
#[test]
fn silent_angler_special_summons_itself_beside_a_water_monster() {
    let [angler, sunfish] = ["Silent Angler", "Needle Sunfish"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, angler), mon(0, sunfish)])) else { return };
    s.run(&[SpSummon(angler)]).unwrap();
    assert_eq!(s.count(0, "mzone", angler), 1, "{}", s.context());
    clean(&s);
}

/// Malicevorous Fork: "You can send 1 other Fiend-Type monster from your hand to the Graveyard; Special Summon this card".
/// Malicevorous Knife: "When this card is Normal Summoned: You can target 1 "Malicevorous" monster in your Graveyard except
/// "Malicevorous Knife"; Special Summon that target." Fork sends a Feral Imp (a Fiend); Knife brings back a second Fork.
#[test]
fn malicevorous_fork_and_knife_summon_each_other() {
    let [fork, knife] = ["Malicevorous Fork", "Malicevorous Knife"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, fork), hand(0, knife), grave(0, fork)])) else { return };
    s.run(&[Activate(fork), Summon(knife), Chain(knife)]).unwrap();
    assert_eq!((s.count(0, "mzone", fork), s.count(0, "mzone", knife)), (2, 1), "{}", s.context());
    clean(&s);
}

/// Garbage Ogre: "You can send this card from your hand to the Graveyard; add 1 "Garbage Lord" from your Deck to your
/// hand." Garbage Lord: "You can Special Summon this card (from your hand) by paying 2000 Life Points."
#[test]
fn garbage_ogre_searches_garbage_lord_which_pays_2000_to_summon_itself() {
    let [ogre, lord] = ["Garbage Ogre", "Garbage Lord"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, ogre), deck(0, lord)])) else { return };
    s.run(&[Activate(ogre), SpSummon(lord)]).unwrap();
    assert_eq!((s.count(0, "grave", ogre), s.count(0, "mzone", lord), s.lp(0)), (1, 1, 6000), "{}", s.context());
    clean(&s);
}

/// Achacha Archer: "When this card is Normal or Flip Summoned: Inflict 500 damage to your opponent."
#[test]
fn achacha_archer_burns_500_when_summoned() {
    let archer = card("Achacha Archer");
    let Some(mut s) = field(&buried(&[hand(0, archer)])) else { return };
    s.run(&[Summon(archer)]).unwrap();
    assert_eq!(s.lp(1), 7500, "{}", s.context());
    clean(&s);
}

/// Big Whale: "When this card is Tribute Summoned: You can Tribute this card; Special Summon 3 Level 3 WATER monsters from
/// your Deck." Two Feral Imps are its Tributes; Needle Sunfish, Big Jaws and Friller Rabca come out.
#[test]
fn big_whale_tributes_itself_for_three_level_3_water_monsters() {
    let [whale, sunfish, jaws, rabca] = ["Big Whale", "Needle Sunfish", "Big Jaws", "Friller Rabca"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, whale), mon(0, FILLER), mon(0, FILLER), deck(0, sunfish), deck(0, jaws), deck(0, rabca)])) else { return };
    s.prefer_most(true);
    s.run(&[Summon(whale), Chain(whale)]).unwrap();
    assert_eq!([sunfish, jaws, rabca].map(|c| s.count(0, "mzone", c)), [1, 1, 1], "{}", s.context());
    clean(&s);
}

/// Deep Sweeper: "You can Tribute this card, then target 1 Spell/Trap Card on the field; destroy that target."
#[test]
fn deep_sweeper_tributes_itself_to_destroy_a_set_card() {
    let sweeper = card("Deep Sweeper");
    let Some(mut s) = field(&buried(&[mon(0, sweeper), set(1, POLYMERIZATION)])) else { return };
    s.run(&[Activate(sweeper)]).unwrap();
    assert_eq!((s.count(0, "grave", sweeper), s.count(1, "grave", POLYMERIZATION)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Chachaka Archer: "Once per turn: You can target 1 Spell/Trap Card on the field; destroy it."
#[test]
fn chachaka_archer_destroys_a_set_card() {
    let archer = card("Chachaka Archer");
    let Some(mut s) = field(&buried(&[mon(0, archer), set(1, POLYMERIZATION)])) else { return };
    s.run(&[Activate(archer)]).unwrap();
    assert_eq!(s.count(1, "grave", POLYMERIZATION), 1, "{}", s.context());
    clean(&s);
}

/// Cardcar D: "During your Main Phase 1, if this card was Normal Summoned this turn: You can Tribute this card; draw 2
/// cards, then it becomes the End Phase."
#[test]
fn cardcar_d_tributes_itself_to_draw_2() {
    let cardcar = card("Cardcar D");
    let Some(mut s) = field(&buried(&[hand(0, cardcar)])) else { return };
    let before = s.count(0, "hand", FILLER);
    s.run(&[Summon(cardcar), Activate(cardcar)]).unwrap();
    // the End Phase's hand-size discard follows at once: the two drawn Feral Imps are in the hand or the Graveyard
    let drawn = s.count(0, "hand", FILLER) + s.count(0, "grave", FILLER) - before;
    assert_eq!((s.count(0, "grave", cardcar), drawn), (1, 2), "{}", s.context());
    clean(&s);
}

/// Burst Rebirth: "Pay 2000 Life Points, then target 1 monster in your Graveyard; Special Summon that target in face-down
/// Defense Position."
#[test]
fn burst_rebirth_pays_2000_and_sets_a_monster_from_the_graveyard() {
    let rebirth = card("Burst Rebirth");
    let Some(mut s) = field(&buried(&[set(0, rebirth), grave(0, WARWOLF)])) else { return };
    s.run(&[EndTurn, Activate(rebirth)]).unwrap();
    assert_eq!((s.lp(0), s.position_of(0, WARWOLF)), (6000, Some(8)), "{}", s.context());
    clean(&s);
}

/// Iron Call: "If you control a Machine monster: Target 1 Level 4 or lower Machine monster in your GY; Special Summon that
/// target". Aye-Iron on the field, Jumbo Drill back.
#[test]
fn iron_call_revives_a_machine() {
    let [call, aye_iron, drill] = ["Iron Call", "Aye-Iron", "Jumbo Drill"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, call), mon(0, aye_iron), grave(0, drill)])) else { return };
    s.run(&[Activate(call)]).unwrap();
    assert_eq!(s.count(0, "mzone", drill), 1, "{}", s.context());
    clean(&s);
}

/// Reverse Glasses: "Halve the ATK of all face-up monsters currently on the field, until the End Phase." Warwolf 2000 to
/// 1000 on both sides, at team 1's attack.
#[test]
fn reverse_glasses_halves_every_monsters_atk() {
    let glasses = card("Reverse Glasses");
    let Some(mut s) = field(&buried(&[set(0, glasses), mon(0, WARWOLF), mon(1, WARWOLF)])) else { return };
    s.run_both([&[EndTurn, ChainOnAttack(glasses)], &[Attack(WARWOLF)]]).unwrap();
    // halved to 1000 each, the attack on team 0's Warwolf destroys both
    assert_eq!((s.count(0, "grave", WARWOLF), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Doom Donuts: "FLIP: Destroy all face-up monsters on the field with an original ATK or DEF of 0." Night Express Knight
/// Reverse Buster (1500/0) goes; Warwolf (2000/100) stays.
#[test]
fn doom_donuts_flipped_destroys_monsters_with_0_atk_or_def() {
    let [donuts, buster] = ["Doom Donuts", "Reverse Buster"].map(card);
    let Some(mut s) = field(&buried(&[setmon(0, donuts), mon(1, buster), mon(1, WARWOLF)])) else { return };
    s.run(&[Reposition(donuts)]).unwrap();
    assert_eq!((s.count(1, "grave", buster), s.count(1, "mzone", WARWOLF)), (1, 1), "{}", s.context());
    clean(&s);
}

/// The anime Heartfelt Appeal: "When you take battle damage from your opponent's direct attack: Take control of the 1
/// monster your opponent controls with the highest DEF". Plasma Ball attacks directly and destroys itself at that damage
/// ("When this card inflicts Battle Damage to your opponent by a direct attack: Destroy this card"): Heartfelt Appeal
/// resolves at that damage and Plasma Ball still ends in the Graveyard. The case with no face-up monster left at its
/// resolution is engine/overrides/c511247013.lua, found by the card fuzz (`YO3_FUZZ_CARDS=9781`, seed 93400).
#[test]
fn anime_heartfelt_appeal_resolves_at_plasma_balls_direct_attack() {
    let [appeal, ball] = ["Heartfelt Appeal", "Plasma Ball"].map(card);
    let Some(dir) = engine_dir() else { return };
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let spawns = buried(&[set(0, appeal), mon(1, ball)]);
    let mut s = Scenario::start_anime_field(&dir, 7, 8000, decks, &spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn, Chain(appeal)], &[Attack(ball)]]).unwrap();
    assert_eq!((s.lp(0), s.count(1, "grave", ball), s.count(0, "grave", appeal)), (8000 - 900, 1, 1), "{}", s.context());
    clean(&s);
}
