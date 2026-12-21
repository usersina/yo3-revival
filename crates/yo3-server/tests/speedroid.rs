//! Post-5D's batch 4 (engine/added/cards.tsv, "Post-5D's batch 4: Speedroid and Windwitch (Yugo and Rin, ARC-V)"): Yugo's
//! Speedroids and Hi-Speedroids with the Clear Wing dragons, and Rin's Windwitches. Printed cards: anime off
//! (`Scenario::start_field`). Each scenario runs the real core and compares both clients' boards after each step.
//! Covered: the Speedroids' summons and searches (Terrortop, Taketomborg, Double Yoyo, Horse Stilts, Red-Eyed Dice's
//! Level, Ohajikid's Synchro Summon), the Spells (Scratch, Speed Recovery, Speedlift, Shock Surprise, Hi-Speed Re-Level,
//! Speedroid Wheel), Pachingo-Kart, each Synchro Summon with its effect (Kendama's piercing, Chanbara's second attack,
//! Kitedrake's wipe, Clear Wing Synchro Dragon of the Four Heavenly Dragons, Crystal Wing), and the Windwitches (Ice
//! Bell with Glass Bell, Winter Bell and Diamond Bell's damage, Crystal Bell's Fusion, Windwitch Chimes, Icy Breeze
//! Refrain). Speedroid Wheel at ∞ LP is in `tests/infinite_lp.rs`. Not covered here: the Quick Effects and Graveyard
//! effects (Tri-Eyed Dice, Gum Prize, Menko, Dupligate, Hagoita, Clear Wing Rider, Dice Roll Battle, Re-dyce-cle); the
//! self-play and fuzz of `task check:added` play them.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 EARTH, 2000/100, no effect
const POLYMERIZATION: u16 = 4837;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}\n{}", s.problems, s.context());
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }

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

// ---------------------------------------------------------------------------------------------------------------
// Speedroids: summons and searches
// ---------------------------------------------------------------------------------------------------------------

/// Speedroid Terrortop: "If you control no monsters, you can Special Summon this card (from your hand). When this card is
/// Normal or Special Summoned: You can add 1 "Speedroid" monster from your Deck to your hand, except "Speedroid
/// Terrortop"."
#[test]
fn terrortop_special_summons_itself_and_searches_a_speedroid() {
    let [terrortop, taketomborg] = ["Speedroid Terrortop", "Speedroid Taketomborg"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, terrortop), deck(0, taketomborg)])) else { return };
    s.run(&[SpSummon(terrortop), Chain(terrortop)]).unwrap();
    assert_eq!((s.count(0, "mzone", terrortop), s.count(0, "hand", taketomborg)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Speedroid Taketomborg: "If you control a WIND monster, you can Special Summon this card (from your hand). You can
/// Tribute this card; Special Summon 1 "Speedroid" Tuner from your Deck." With Terrortop (WIND) on the field.
#[test]
fn taketomborg_special_summons_itself_and_tributes_for_a_speedroid_tuner() {
    let [taketomborg, terrortop, dice] = ["Speedroid Taketomborg", "Speedroid Terrortop", "Speedroid Red-Eyed Dice"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, taketomborg), mon(0, terrortop), deck(0, dice)])) else { return };
    s.decline(&[dice]);
    s.run(&[SpSummon(taketomborg), Activate(taketomborg)]).unwrap();
    assert_eq!((s.count(0, "grave", taketomborg), s.count(0, "mzone", dice)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Speedroid Double Yoyo: "When this card is Normal Summoned: You can target 1 Level 3 or lower "Speedroid" monster in
/// your GY; Special Summon it."
#[test]
fn double_yoyo_revives_a_level_3_speedroid() {
    let [yoyo, terrortop] = ["Speedroid Double Yoyo", "Speedroid Terrortop"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, yoyo), grave(0, terrortop)])) else { return };
    s.decline(&[terrortop]);
    s.run(&[Summon(yoyo), Chain(yoyo)]).unwrap();
    assert_eq!((s.count(0, "mzone", yoyo), s.count(0, "mzone", terrortop)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Speedroid Horse Stilts: "When this card is Normal Summoned: You can Special Summon 1 Level 4 or lower "Speedroid"
/// monster from your hand."
#[test]
fn horse_stilts_special_summons_a_speedroid_from_the_hand() {
    let [stilts, razorang] = ["Speedroid Horse Stilts", "Speedroid Razorang"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, stilts), hand(0, razorang)])) else { return };
    s.run(&[Summon(stilts), Chain(stilts)]).unwrap();
    assert_eq!((s.count(0, "mzone", stilts), s.count(0, "mzone", razorang)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Speedroid Red-Eyed Dice: "When this card is Normal or Special Summoned: You can target 1 "Speedroid" monster you
/// control, except "Speedroid Red-Eyed Dice", and declare a Level from 1 to 6; it becomes that Level until the end of this
/// turn." Razorang (Level 4) takes the first Level offered.
#[test]
fn red_eyed_dice_changes_a_speedroids_level() {
    let [dice, razorang] = ["Speedroid Red-Eyed Dice", "Speedroid Razorang"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, dice), mon(0, razorang)])) else { return };
    s.run(&[Summon(dice), Chain(dice)]).unwrap();
    let level = s.level_of(0, razorang);
    assert!(level.is_some_and(|l| (1..=6).contains(&l) && l != 4), "Level {level:?}: {}", s.context());
    clean(&s);
}

/// Speedroid Ohajikid: "When this card is Normal Summoned: You can target 1 Tuner monster in either player's Graveyard;
/// Special Summon it to your side of the field, and if you do, immediately after this effect resolves, Synchro Summon 1
/// WIND Synchro Monster, using that monster and this card only." The opponent's Tri-Eyed Dice (3) and Ohajikid (3):
/// Hi-Speedroid Kendama; the Dice goes back to its owner's Graveyard.
#[test]
fn ohajikid_revives_a_tuner_and_synchro_summons_kendama() {
    let [ohajikid, tri, kendama] = ["Speedroid Ohajikid", "Speedroid Tri-Eyed Dice", "Hi-Speedroid Kendama"].map(card);
    let Some(mut s) = duel(&[kendama], &buried(&[hand(0, ohajikid), grave(1, tri)])) else { return };
    s.run(&[Summon(ohajikid), Chain(ohajikid)]).unwrap();
    assert_eq!((s.count(0, "mzone", kendama), s.count(0, "grave", ohajikid), s.count(1, "grave", tri)), (1, 1, 1), "{}", s.context());
    clean(&s);
}

/// Speedroid Pachingo-Kart: "Once per turn: You can discard 1 Machine-Type monster, then target 1 monster on the field;
/// destroy it."
#[test]
fn pachingo_kart_discards_a_machine_to_destroy_a_monster() {
    let [kart, razorang] = ["Speedroid Pachingo-Kart", "Speedroid Razorang"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, kart), hand(0, razorang), mon(1, WARWOLF)])) else { return };
    s.prefer(&[(0, razorang), (1, WARWOLF)]);
    s.run(&[Activate(kart)]).unwrap();
    assert_eq!((s.count(0, "grave", razorang), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Speedroid Spells
// ---------------------------------------------------------------------------------------------------------------

/// Speedroid Scratch: "Send 1 "Speedroid" card from your hand to the GY; add 1 "Speedroid" monster from your Deck to your
/// hand."
#[test]
fn speedroid_scratch_sends_a_speedroid_and_searches_another() {
    let [scratch, razorang, terrortop] = ["Speedroid Scratch", "Speedroid Razorang", "Speedroid Terrortop"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, scratch), hand(0, razorang), deck(0, terrortop)])) else { return };
    s.prefer(&[(0, razorang), (0, terrortop)]);
    s.run(&[Activate(scratch)]).unwrap();
    assert_eq!((s.count(0, "grave", razorang), s.count(0, "hand", terrortop)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Speed Recovery: "Target 1 "Speedroid" monster in your GY; Special Summon it."
#[test]
fn speed_recovery_revives_a_speedroid() {
    let [recovery, razorang] = ["Speed Recovery", "Speedroid Razorang"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, recovery), grave(0, razorang)])) else { return };
    s.run(&[Activate(recovery)]).unwrap();
    assert_eq!(s.count(0, "mzone", razorang), 1, "{}", s.context());
    clean(&s);
}

/// Speedlift: "If you control exactly 1 Tuner and no other monsters: Special Summon 1 Level 4 or lower "Speedroid" monster
/// from your Deck."
#[test]
fn speedlift_special_summons_a_speedroid_from_the_deck() {
    let [lift, dice, terrortop] = ["Speedlift", "Speedroid Red-Eyed Dice", "Speedroid Terrortop"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, lift), mon(0, dice), deck(0, terrortop)])) else { return };
    s.decline(&[terrortop]);
    s.run(&[Activate(lift)]).unwrap();
    assert_eq!(s.count(0, "mzone", terrortop), 1, "{}", s.context());
    clean(&s);
}

/// Shock Surprise: "Banish up to 2 "Speedroid" monsters from your Graveyard, then target that many cards on the field;
/// destroy them."
#[test]
fn shock_surprise_banishes_speedroids_to_destroy_that_many_cards() {
    let [shock, razorang, terrortop] = ["Shock Surprise", "Speedroid Razorang", "Speedroid Terrortop"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, shock), grave(0, razorang), grave(0, terrortop), mon(1, WARWOLF), mon(1, FILLER)])) else { return };
    s.prefer_most(true);
    s.prefer(&[(0, razorang), (0, terrortop), (1, WARWOLF), (1, FILLER)]);
    s.run(&[Activate(shock)]).unwrap();
    assert_eq!((s.count(0, "removed", razorang) + s.count(0, "removed", terrortop), s.count(1, "mzone", WARWOLF) + s.count(1, "mzone", FILLER)),
        (2, 0), "{}", s.context());
    clean(&s);
}

/// Hi-Speed Re-Level: "Banish 1 "Speedroid" monster from your Graveyard, then target 1 Synchro Monster you control; until
/// the end of this turn, change its Level to the banished monster's Level, and it gains ATK equal to that monster's Level x
/// 500." Razorang (Level 4) on Kendama (Level 6, 2200): Level 4, 4200.
#[test]
fn hi_speed_re_level_gives_a_synchro_the_banished_level_and_its_atk() {
    let [relevel, razorang, kendama] = ["Hi-Speed Re-Level", "Speedroid Razorang", "Hi-Speedroid Kendama"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, relevel), grave(0, razorang), mon(0, kendama)])) else { return };
    s.run(&[Activate(relevel)]).unwrap();
    assert_eq!((s.level_of(0, kendama), s.attack_of(0, kendama), s.count(0, "removed", razorang)), (Some(4), Some(4200), 1), "{}", s.context());
    clean(&s);
}

/// Speedroid Wheel: "Discard 1 card; roll a six-sided die, then Special Summon, from your hand and/or Deck, 1 or 2
/// "Speedroid" monsters whose total Levels equal the result, but negate their effects. If you do not Special Summon, you
/// lose LP equal to the result x 500." No Speedroid to summon: a loss of 500 to 3000.
#[test]
fn speedroid_wheel_without_speedroids_loses_500_per_pip() {
    let wheel = card("Speedroid Wheel");
    let Some(mut s) = field(&buried(&[hand(0, wheel)])) else { return };
    s.run(&[Activate(wheel)]).unwrap();
    let lost = 8000 - s.lp(0);
    assert!((500..=3000).contains(&lost) && lost % 500 == 0, "lost {lost}: {}", s.context());
    assert_eq!(s.count(0, "grave", wheel), 1, "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Synchro Summons
// ---------------------------------------------------------------------------------------------------------------

/// Hi-Speedroid Kendama: "If this card attacks a Defense Position monster, inflict piercing battle damage to your
/// opponent." Tri-Eyed Dice (3, Tuner) and Terrortop (3); Warwolf in Defense (100): 2100.
#[test]
fn kendama_is_synchro_summoned_and_pierces() {
    let [kendama, tri, terrortop] = ["Hi-Speedroid Kendama", "Speedroid Tri-Eyed Dice", "Speedroid Terrortop"].map(card);
    let Some(mut s) = duel(&[kendama], &buried(&[mon(0, tri), mon(0, terrortop), def(1, WARWOLF)])) else { return };
    s.run(&[SpSummon(kendama), Attack(kendama)]).unwrap();
    assert_eq!((s.count(0, "mzone", kendama), s.count(1, "grave", WARWOLF), s.lp(1)), (1, 1, 8000 - 2100), "{}", s.context());
    clean(&s);
}

/// Hi-Speedroid Chanbara: "This card can make a second attack during each Battle Phase. At the start of the Damage Step,
/// if this card battles: It gains 200 ATK." Red-Eyed Dice (1, Tuner) and Razorang (4): two direct attacks, each 200 more
/// (the core counts a direct attack as battling), 2200 and 2400.
#[test]
fn chanbara_is_synchro_summoned_and_attacks_twice() {
    let [chanbara, dice, razorang] = ["Hi-Speedroid Chanbara", "Speedroid Red-Eyed Dice", "Speedroid Razorang"].map(card);
    let Some(mut s) = duel(&[chanbara], &buried(&[mon(0, dice), mon(0, razorang)])) else { return };
    s.run(&[SpSummon(chanbara), Attack(chanbara), Attack(chanbara)]).unwrap();
    assert_eq!(s.lp(1), 8000 - 2200 - 2400, "{}", s.context());
    clean(&s);
}

/// Hi-Speedroid Kitedrake: "If this card is Synchro Summoned: You can activate 1 of these effects; ● Destroy all other
/// cards on the field." Darumaknocker (4, a WIND Machine Tuner) and Razorang (4).
#[test]
fn kitedrake_is_synchro_summoned_and_destroys_every_other_card() {
    let [kitedrake, daruma, razorang] = ["Hi-Speedroid Kitedrake", "Speedroid Darumaknocker", "Speedroid Razorang"].map(card);
    let Some(mut s) = duel(&[kitedrake], &buried(&[mon(0, daruma), mon(0, razorang), mon(1, WARWOLF), mon(1, FILLER)])) else { return };
    s.choose_options(&[0]);
    s.decline(&[daruma]);
    s.run(&[SpSummon(kitedrake), Chain(kitedrake)]).unwrap();
    assert_eq!((s.count(0, "mzone", kitedrake), s.count(1, "grave", WARWOLF), s.count(1, "grave", FILLER)), (1, 1, 1), "{}", s.context());
    clean(&s);
}

/// Clear Wing Synchro Dragon of the Four Heavenly Dragons: "If this card is Special Summoned: You can destroy 1 Effect
/// Monster your opponent controls, and if you do, this card gains ATK equal to that monster's original ATK." Tri-Eyed
/// Dice (3) and Razorang (4); Marauding Captain (1200): 3700.
#[test]
fn four_heavenly_clear_wing_destroys_an_effect_monster_and_takes_its_atk() {
    let [dragon, tri, razorang, captain] =
        ["Clear Wing Synchro Dragon of the Four Heavenly Dragons", "Speedroid Tri-Eyed Dice", "Speedroid Razorang", "Marauding Captain"].map(card);
    let Some(mut s) = duel(&[dragon], &buried(&[mon(0, tri), mon(0, razorang), mon(1, captain)])) else { return };
    s.run(&[SpSummon(dragon), Chain(dragon)]).unwrap();
    assert_eq!((s.count(1, "grave", captain), s.attack_of(0, dragon)), (1, Some(2500 + 1200)), "{}", s.context());
    clean(&s);
}

/// Crystal Wing Synchro Dragon: "1 Tuner + 1+ non-Tuner Synchro Monsters." Tri-Eyed Dice (3, Tuner) and Hi-Speedroid
/// Chanbara (5, a Synchro Monster): Level 8, 3000.
#[test]
fn crystal_wing_is_synchro_summoned_with_a_synchro_monster() {
    let [crystal, tri, chanbara] = ["Crystal Wing Synchro Dragon", "Speedroid Tri-Eyed Dice", "Hi-Speedroid Chanbara"].map(card);
    let Some(mut s) = duel(&[crystal], &buried(&[mon(0, tri), mon(0, chanbara)])) else { return };
    s.run(&[SpSummon(crystal)]).unwrap();
    assert_eq!((s.count(0, "mzone", crystal), s.attack_of(0, crystal)), (1, Some(3000)), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Windwitches
// ---------------------------------------------------------------------------------------------------------------

/// Windwitch - Ice Bell: "If you control no monsters: You can Special Summon this card from your hand, then you can Special
/// Summon 1 "Windwitch" monster from your Deck ... If this card is Normal or Special Summoned: You can inflict 500 damage
/// to your opponent." Glass Bell comes from the Deck: "If this card is Normal or Special Summoned: You can add 1
/// "Windwitch" monster from your Deck to your hand, except "Windwitch - Glass Bell"."
#[test]
fn ice_bell_brings_glass_bell_which_searches_and_burns_500() {
    let [ice, glass, freeze] = ["Windwitch - Ice Bell", "Windwitch - Glass Bell", "Windwitch - Freeze Bell"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, ice), deck(0, glass), deck(0, freeze)])) else { return };
    s.prefer(&[(0, glass), (0, freeze)]);
    s.run(&[Activate(ice), Chain(ice), Chain(glass)]).unwrap();
    assert_eq!((s.count(0, "mzone", ice), s.count(0, "mzone", glass), s.count(0, "hand", freeze), s.lp(1)), (1, 1, 1, 7500), "{}", s.context());
    clean(&s);
}

/// Windwitch - Winter Bell: "1 Tuner + 1+ non-Tuner WIND monsters. You can target 1 "Windwitch" monster in your GY;
/// inflict damage to your opponent equal to that target's Level x 200." Glass Bell (4, Tuner) and Freeze Bell (3): the
/// damage from Freeze Bell is 600.
#[test]
fn winter_bell_is_synchro_summoned_and_burns_for_a_windwitchs_level() {
    let [winter, glass, freeze] = ["Windwitch - Winter Bell", "Windwitch - Glass Bell", "Windwitch - Freeze Bell"].map(card);
    let Some(mut s) = duel(&[winter], &buried(&[mon(0, glass), mon(0, freeze)])) else { return };
    s.prefer(&[(0, freeze)]);
    s.run(&[SpSummon(winter), Activate(winter)]).unwrap();
    assert_eq!((s.count(0, "mzone", winter), s.lp(1)), (1, 8000 - 3 * 200), "{}", s.context());
    clean(&s);
}

/// Windwitch - Diamond Bell: "If this card is Synchro Summoned: You can target 1 "Windwitch" monster in your GY; inflict
/// damage to your opponent equal to half its ATK. Once per turn, if your opponent takes battle or effect damage: You can
/// target 1 card on the field; destroy it." Blizzard Bell (5, Tuner) and Freeze Bell (3): 900, then Warwolf destroyed.
#[test]
fn diamond_bell_burns_half_a_windwitchs_atk_then_destroys_a_card() {
    let [diamond, blizzard, freeze] = ["Windwitch - Diamond Bell", "Windwitch - Blizzard Bell", "Windwitch - Freeze Bell"].map(card);
    let Some(mut s) = duel(&[diamond], &buried(&[mon(0, blizzard), mon(0, freeze), mon(1, WARWOLF)])) else { return };
    s.prefer(&[(0, blizzard), (1, WARWOLF)]);
    s.run(&[SpSummon(diamond), Chain(diamond), Chain(diamond)]).unwrap();
    assert_eq!((s.lp(1), s.count(1, "grave", WARWOLF), s.count(0, "mzone", diamond)), (8000 - 900, 1, 1), "{}", s.context());
    clean(&s);
}

/// Windwitch - Crystal Bell: ""Windwitch - Winter Bell" + 1 "Windwitch" monster", by Polymerization: Winter Bell on the
/// field and Glass Bell in the hand.
#[test]
fn crystal_bell_is_fusion_summoned_from_winter_bell() {
    let [crystal, winter, glass] = ["Windwitch - Crystal Bell", "Windwitch - Winter Bell", "Windwitch - Glass Bell"].map(card);
    let Some(mut s) = duel(&[crystal], &buried(&[hand(0, POLYMERIZATION), mon(0, winter), hand(0, glass)])) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    assert_eq!((s.count(0, "mzone", crystal), s.count(0, "grave", winter), s.count(0, "grave", glass)), (1, 1, 1), "{}", s.context());
    clean(&s);
}

/// Windwitch Chimes: "Target 1 "Windwitch" monster you control; Special Summon 1 "Windwitch" monster with a different name
/// from your Deck in Defense Position."
#[test]
fn windwitch_chimes_special_summons_another_windwitch_in_defense() {
    let [chimes, glass, freeze] = ["Windwitch Chimes", "Windwitch - Glass Bell", "Windwitch - Freeze Bell"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, chimes), mon(0, glass), deck(0, freeze)])) else { return };
    s.run(&[Activate(chimes)]).unwrap();
    assert_eq!(s.count(0, "mzone", freeze), 1, "{}", s.context());
    assert_eq!(s.position_of(0, freeze), Some(4), "face-up Defense: {}", s.context());
    clean(&s);
}

/// Icy Breeze Refrain: "● Target 1 "Windwitch" monster in your GY; Special Summon it in Defense Position."
#[test]
fn icy_breeze_refrain_revives_a_windwitch_in_defense() {
    let [refrain, ice] = ["Icy Breeze Refrain", "Windwitch - Ice Bell"].map(card);
    let Some(mut s) = field(&buried(&[Spawn { team: 0, place: SpellSet, cid: refrain }, grave(0, ice)])) else { return };
    s.decline(&[ice]);
    s.run(&[EndTurn, Activate(refrain)]).unwrap();
    assert_eq!((s.count(0, "mzone", ice), s.position_of(0, ice)), (1, Some(4)), "{}", s.context());
    clean(&s);
}
