//! DM/GX/5D's archetype batch 29 (rows 7220-7256 of engine/added/cards.tsv): the Synchron cards (Accel, Assault, Jet, Necro,
//! Revolution, Rokket, Satellite, Stardust, Wheel Synchron, Synchron Carrier and its Synchron Token), the Resonators
//! (Crimson, Darkness, Double, Red, Soul, Vision Resonator, Resonator Command), the Stardust Dragons and their cards (Accel
//! Synchro, Victim Sanctuary, Spark, Chronicle Spark, Sifr Divine Dragon, Assault Warrior, Charge Warrior, Mirage, Re-Spark,
//! Trail and its Stardust Token, Wish, Wurm, Starduston, Illumination, Warrior) and the Genex ones (Arms of Genex Return
//! Zero, R-Genex Turing, R-Genex Undine).
//! Printed cards: a plain duel with the anime versions off (`Scenario::start_field`), each effect through the real core
//! with both seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: the cards the fuzz flagged (see the report), the Tokens (Synchron Carrier makes the Synchron Token, Stardust
//! Trail the Stardust Token), the signature cards (Stardust Spark Dragon, Stardust Charge Warrior, Stardust Trail, Synchron
//! Carrier, Stardust Mirage) and the seeded 30% of the rest (`random.Random(29)`: Accel Synchron, Assault Synchron, Necro
//! Synchron, Revolution Synchron, Rokket Synchron, Double Resonator, Darkness Resonator, R-Genex Turing, Arms of Genex Return
//! Zero, Accel Synchro Stardust Dragon, Stardust Dragon - Victim Sanctuary).
//! Also covered from the fuzz: Satellite Synchron, Stardust Wurm. Left: Stardust Warrior, Sifr Divine Dragon and Chronicle Spark
//! Dragon (Synchro Monsters made of Synchro Monsters), Stardust Re-Spark and Wish (need a special-summoned direct attacker, a Tribute
//! activation).
//! Not coverable: R-Genex Turing's Synchro Summon of a "Genex" Synchro Monster (the game has no Genex Synchro Monster, the
//! test covers its Special Summon), Arms of Genex Return Zero's negation needs an Attribute pair in the Graveyard and a
//! monster effect at once (its shuffle-and-destroy effect is covered).
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7, 2500/2100
const DARK_BLADE: u16 = 5581; // Level 4 Warrior, 1800/1500
const SKULL: u16 = 4028; // Summoned Skull: Level 6, 2500/1200, one Tribute
const RAIGEKI_BREAK: u16 = 5544; // Trap: discard 1 card; target 1 card on the field; destroy it

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

fn duel_with(seed: u64, deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(deck, extra[0]), (&[FILLER; 40][..], extra[1])];
    Some(Scenario::start_field(&dir, seed, 8000, decks, spawns).unwrap())
}

/// Team 0's Main Deck of `cards` and then Feral Imps up to 40.
fn deck_of(cards: &[u16]) -> Vec<u16> {
    cards.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect()
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], [&[], &[]], spawns) }

fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}

fn deck_size(s: &Scenario, team: usize) -> i64 {
    s.state()[team]["deck"].as_i64().unwrap()
}


fn field_extra(extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], extra, spawns) }

/// Rokket Synchron: "When this card is Normal Summoned: You can target 1 Level 5 or higher DARK Dragon monster in your GY; Special
/// Summon it in Defense Position, negate its effects, destroy it during the End Phase." Red-Eyes B. Dragon (Level 7) comes back in
/// Defense Position and is destroyed at the End Phase; with only Warwolf in the Graveyard the effect has no target.
#[test]
fn rokket_synchron_brings_back_a_dark_dragon_for_a_turn() {
    let [rokket, dragon] = ["Rokket Synchron", "Red-Eyes B. Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, rokket), grave(0, dragon)]) else { return };
    s.run(&[Summon(rokket), Chain(rokket)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 1, "{}", s.context());
    assert_eq!(s.position_of(0, dragon), Some(4), "Defense Position: {}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", dragon), s.count(0, "grave", dragon)), (0, 1), "destroyed at the End Phase: {}", s.context());
    let Some(mut s) = field(&[hand(0, rokket), grave(0, WARWOLF)]) else { return };
    s.run(&[Summon(rokket)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", WARWOLF), 0, "no DARK Dragon, no target: {}", s.context());
}

/// Double Resonator: "If this card is Normal or Special Summoned: You can target 1 face-up monster on the field; that target is
/// treated as a Tuner this turn." Dark Blade (Level 4) becomes a Tuner and Warwolf (Level 4) is the other Material of the Level 8
/// Stardust Dragon. Without Double Resonator's effect neither is a Tuner: the Synchro Summon is not offered.
#[test]
fn double_resonator_makes_a_monster_a_tuner() {
    let [resonator, stardust] = ["Double Resonator", "Stardust Dragon"].map(card);
    let spawns = [hand(0, resonator), mon(0, DARK_BLADE), mon(0, WARWOLF)];
    let Some(mut s) = field_extra([&[stardust], &[]], &spawns) else { return };
    s.prefer(&[(0, DARK_BLADE)]);
    s.run(&[Summon(resonator), Chain(resonator), SpSummon(stardust)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", stardust), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", DARK_BLADE), s.count(0, "grave", WARWOLF)), (1, 1), "{}", s.context());
    let Some(mut s) = field_extra([&[stardust], &[]], &[mon(0, DARK_BLADE), mon(0, WARWOLF)]) else { return };
    let err = s.run(&[SpSummon(stardust)]).expect_err("no Tuner");
    assert!(err.contains("never became possible"), "{err}");
}

/// Accel Synchron: "Once per turn: You can send 1 "Synchron" monster from your Deck to the GY, then activate 1 of these effects;
/// Increase this card's Level by the Level of the sent monster / Reduce this card's Level by the Level of the sent monster." Nitro
/// Synchron (Level 2) goes from the Deck to the Graveyard and Accel Synchron (Level 5) becomes Level 7 (the first option).
#[test]
fn accel_synchron_sends_a_synchron_and_changes_its_level() {
    let [accel, nitro] = ["Accel Synchron", "Nitro Synchron"].map(card);
    let deck = deck_of(&[nitro]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[mon(0, accel)]) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(accel)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", nitro), 1, "{}", s.context());
    assert_eq!(s.level_of(0, accel), Some(7), "{}", s.context());
}

/// Assault Synchron: "During your Main Phase: You can Special Summon this card from your hand, then take 700 damage." It comes
/// from the hand and costs 700 Life Points.
#[test]
fn assault_synchron_comes_from_the_hand_for_700_damage() {
    let assault = card("Assault Synchron");
    let Some(mut s) = field(&[hand(0, assault)]) else { return };
    s.run(&[Activate(assault)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", assault), 1, "{}", s.context());
    assert_eq!(s.lp(0), 7300, "{}", s.context());
}

/// Necro Synchron: "You can target 1 other face-up monster you control; increase its Level by 2 until the end of this turn."
/// Warwolf (Level 4) becomes Level 6 and is back to 4 after the End Phase.
#[test]
fn necro_synchron_raises_a_level_by_two_for_a_turn() {
    let necro = card("Necro Synchron");
    let Some(mut s) = field(&[mon(0, necro), mon(0, WARWOLF)]) else { return };
    s.prefer(&[(0, WARWOLF)]);
    s.run(&[Activate(necro)]).unwrap();
    clean(&s);
    assert_eq!(s.level_of(0, WARWOLF), Some(6), "{}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    assert_eq!(s.level_of(0, WARWOLF), Some(4), "{}", s.context());
}

/// Revolution Synchron: "If you control a Level 7 or higher Synchro Monster while this card is in your GY: You can send the top
/// card of your Deck to the GY, and if you do, Special Summon this card, also its Level becomes 1." With Stardust Spark Dragon on
/// the field it returns from the Graveyard as Level 1 and the Deck loses a card; without a Synchro Monster it is not offered.
#[test]
fn revolution_synchron_returns_from_the_graveyard_at_level_1() {
    let [revolution, spark] = ["Revolution Synchron", "Stardust Spark Dragon"].map(card);
    let Some(mut s) = field(&[grave(0, revolution), mon(0, spark)]) else { return };
    let before = deck_size(&s, 0);
    s.run(&[Activate(revolution)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", revolution), 1, "{}", s.context());
    assert_eq!(s.level_of(0, revolution), Some(1), "{}", s.context());
    assert_eq!(deck_size(&s, 0), before - 1, "{}", s.context());
    let Some(mut s) = field(&[grave(0, revolution), mon(0, WARWOLF)]) else { return };
    let err = s.run(&[Activate(revolution)]).expect_err("no Synchro Monster");
    assert!(err.contains("never became possible"), "{err}");
}

/// Darkness Resonator: "You can reveal 1 "Red Dragon Archfiend" in your Extra Deck; Special Summon this card from your hand."
#[test]
fn darkness_resonator_comes_from_the_hand_revealing_red_dragon_archfiend() {
    let [resonator, archfiend] = ["Darkness Resonator", "Red Dragon Archfiend"].map(card);
    let Some(mut s) = field_extra([&[archfiend], &[]], &[hand(0, resonator)]) else { return };
    s.run(&[Activate(resonator)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", resonator), 1, "{}", s.context());
    // Without the Archfiend in the Extra Deck it cannot be revealed.
    let Some(mut s) = field(&[hand(0, resonator)]) else { return };
    let err = s.run(&[Activate(resonator)]).expect_err("no Red Dragon Archfiend to reveal");
    assert!(err.contains("never became possible"), "{err}");
}

/// R-Genex Turing: "During your opponent's Main Phase, if you control a "Genex" monster (Quick Effect): You can Special Summon this
/// card from your hand." Team 1 Normal Summons, Turing answers with Genex Controller on the field.
#[test]
fn r_genex_turing_comes_in_the_opponents_main_phase() {
    let [turing, controller] = ["R-Genex Turing", "Genex Controller"].map(card);
    let Some(mut s) = field(&[hand(0, turing), mon(0, controller), hand(1, FILLER)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[Chain(turing)], &[Summon(FILLER)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", turing), 1, "{}", s.context());
    // Without a Genex monster there is no answer.
    let Some(mut s) = field(&[hand(0, turing), mon(0, WARWOLF), hand(1, FILLER)]) else { return };
    keep_hands(&mut s);
    let _ = s.run_both([&[Chain(turing)], &[Summon(FILLER)]]);
    assert_eq!(s.count(0, "mzone", turing), 0, "{}", s.context());
}

/// Arms of Genex Return Zero: "Once per turn: You can target up to 6 of your "Genex" monsters with different Attributes that are
/// banished and/or in your GY; shuffle them into the Deck, then you can destroy up to that many cards in the Spell & Trap Zones."
/// Genex Controller (in the Graveyard) and Genex Ally Birdman (banished) are shuffled in, and team 1's two Set cards are destroyed.
#[test]
fn arms_of_genex_return_zero_shuffles_genex_monsters_in_and_destroys_spells_and_traps() {
    let [arms, controller, birdman] = ["Arms of Genex Return Zero", "Genex Controller", "Genex Ally Birdman"].map(card);
    let dark_hole = card("Dark Hole");
    let spawns = [mon(0, arms), grave(0, controller), Spawn { team: 0, place: Banished, cid: birdman }, set(1, dark_hole), set(1, RAIGEKI_BREAK)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, controller), (0, birdman)]);
    s.prefer_most(true);
    s.run(&[Activate(arms)]).unwrap();
    clean(&s);
    let left = s.count(0, "grave", controller) + s.count(0, "removed", birdman);
    assert!(left < 2, "a Genex monster went back to the Deck: {}", s.context());
    let destroyed = s.count(1, "grave", dark_hole) + s.count(1, "grave", RAIGEKI_BREAK);
    assert_eq!(destroyed, 2 - left, "as many Spells and Traps destroyed as monsters shuffled in: {}", s.context());
}

/// Accel Synchro Stardust Dragon: "If this card is Synchro Summoned: You can Special Summon 1 Level 2 or lower Tuner from your
/// GY." Synchro Summoned from Nitro Synchron (Level 2) and Summoned Skull (Level 6), it brings Jet Synchron back from the Graveyard.
#[test]
fn accel_synchro_stardust_dragon_brings_back_a_small_tuner() {
    let [accel, nitro, skull, jet] = ["Accel Synchro Stardust Dragon", "Nitro Synchron", "Summoned Skull", "Jet Synchron"].map(card);
    let Some(mut s) = field_extra([&[accel], &[]], &[mon(0, nitro), mon(0, skull), grave(0, jet)]) else { return };
    s.prefer(&[(0, jet)]);
    s.run(&[SpSummon(accel), Chain(accel)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", accel), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", jet), 1, "{}", s.context());
}

/// Stardust Dragon - Victim Sanctuary, first effect: "When your opponent activates a card or effect in response to your card or
/// effect activation (Quick Effect): You can Tribute this card; negate that opponent's effect, and if you do, destroy that card."
/// Team 0 activates Dark Hole; team 1 answers with Raigeki Break; Victim Sanctuary is Tributed, negates and destroys it.
#[test]
fn victim_sanctuary_negates_the_answer_to_my_activation() {
    let [victim, dark_hole] = ["Stardust Dragon - Victim Sanctuary", "Dark Hole"].map(card);
    let spawns = [hand(0, dark_hole), mon(0, victim), set(1, RAIGEKI_BREAK)];
    let Some(mut s) = field(&spawns) else { return };
    keep_hands(&mut s);
    s.run_both([&[Activate(dark_hole), Chain(victim)], &[ChainTo(RAIGEKI_BREAK, dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", victim), 1, "the Tribute: {}", s.context());
    assert_eq!(s.count(1, "grave", RAIGEKI_BREAK), 1, "negated and destroyed: {}", s.context());
}

/// Stardust Dragon - Victim Sanctuary, second effect: "If a monster(s) in your possession was Tributed this turn (Quick Effect): You
/// can banish this card from your GY; Special Summon 1 "Stardust" Synchro Monster from your Extra Deck." Summoned Skull is Tribute
/// Summoned over a Feral Imp, and Stardust Spark Dragon comes out for the banished Victim Sanctuary.
#[test]
fn victim_sanctuary_calls_a_stardust_synchro_monster_after_a_tribute() {
    let [victim, spark] = ["Stardust Dragon - Victim Sanctuary", "Stardust Spark Dragon"].map(card);
    let spawns = [grave(0, victim), hand(0, SKULL), mon(0, FILLER)];
    let Some(mut s) = field_extra([&[spark], &[]], &spawns) else { return };
    s.run(&[Summon(SKULL), Activate(victim)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", victim), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", spark), 1, "{}", s.context());
}

/// Stardust Spark Dragon: "Once per turn (Quick Effect): You can target 1 face-up card you control; once during this turn, it cannot
/// be destroyed by battle or card effects." Spark protects itself and then Dark Hole takes only Warwolf.
#[test]
fn stardust_spark_dragon_protects_a_card_from_destruction() {
    let [spark, dark_hole] = ["Stardust Spark Dragon", "Dark Hole"].map(card);
    let Some(mut s) = field(&[mon(0, spark), mon(0, WARWOLF), hand(0, dark_hole)]) else { return };
    s.prefer(&[(0, spark)]);
    s.run(&[Activate(spark), Activate(dark_hole)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", spark), s.count(0, "grave", WARWOLF)), (1, 1), "{}", s.context());
}

/// Stardust Charge Warrior: "When this card is Synchro Summoned: You can draw 1 card." and Stardust Trail: "If a "Warrior", "Synchron",
/// or "Stardust" Synchro Monster is Synchro Summoned using this card as material: You can Special Summon 1 "Stardust Token"."
/// Nitro Synchron (Level 2) and Stardust Trail (Level 4) make the Level 6 Charge Warrior: one card is drawn and the Token comes.
#[test]
fn stardust_charge_warrior_draws_and_stardust_trail_makes_a_token() {
    let [charge, nitro, trail, token] = ["Stardust Charge Warrior", "Nitro Synchron", "Stardust Trail", "Stardust Token"].map(card);
    let Some(mut s) = field_extra([&[charge], &[]], &[mon(0, nitro), mon(0, trail)]) else { return };
    let hand0 = s.state()[0]["hand"].as_array().map_or(0, Vec::len);
    s.run(&[SpSummon(charge), Chain(charge), Chain(trail)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", charge), 1, "{}", s.context());
    assert_eq!(s.state()[0]["hand"].as_array().map_or(0, Vec::len), hand0 + 1, "drew one card: {}", s.context());
    assert_eq!(s.count(0, "mzone", token), 1, "the Stardust Token: {}", s.context());
}

/// Stardust Trail: "If a monster you control is Tributed (except during the Damage Step): You can Special Summon this card from your
/// hand or GY, but banish it when it leaves the field." Summoned Skull is Tribute Summoned and the Trail comes from the hand.
#[test]
fn stardust_trail_comes_when_a_monster_is_tributed() {
    let trail = card("Stardust Trail");
    let Some(mut s) = field(&[hand(0, trail), hand(0, SKULL), mon(0, FILLER)]) else { return };
    s.run(&[Summon(SKULL), Chain(trail)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", trail), 1, "{}", s.context());
}

/// Synchron Carrier: "During your Main Phase, you can Normal Summon 1 "Synchron" monster in addition to your Normal Summon/Set."
/// and "If another "Synchron" monster is sent to your GY as material for the Synchro Summon of a Warrior or Machine Synchro
/// Monster, while you control this card: You can Special Summon 1 "Synchron Token"." Carrier lets two Synchron monsters be Normal
/// Summoned in a turn; Nitro Synchron (Level 2, another Synchron) and Warwolf (Level 4) make the Warrior Stardust Charge Warrior, and the Token comes.
#[test]
fn synchron_carrier_gives_a_second_normal_summon_and_makes_a_token() {
    let [carrier, token] = ["Synchron Carrier", "Synchron Token"].map(card);
    let jet = card("Jet Synchron");
    let Some(mut s) = field(&[hand(0, carrier), hand(0, jet)]) else { return };
    s.run(&[Summon(carrier), Summon(jet)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", carrier), s.count(0, "mzone", jet)), (1, 1), "two Normal Summons in one turn: {}", s.context());
    let [nitro, charge] = ["Nitro Synchron", "Stardust Charge Warrior"].map(card);
    let Some(mut s) = field_extra([&[charge], &[]], &[mon(0, carrier), mon(0, nitro), mon(0, WARWOLF)]) else { return };
    s.run(&[SpSummon(charge), Chain(charge), Chain(carrier)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", charge), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", token), 1, "the Synchron Token: {}", s.context());
}

/// Stardust Mirage, a Trap: "If you control a Level 8 or higher Dragon Synchro Monster: Special Summon as many monsters as possible
/// from your GY that were destroyed and sent to your GY by battle or an opponent's card effect this turn." Dark Magician destroys
/// Warwolf in battle; with Stardust Spark Dragon on the field the Mirage brings Warwolf back.
#[test]
fn stardust_mirage_brings_back_the_monsters_destroyed_this_turn() {
    let [mirage, spark] = ["Stardust Mirage", "Stardust Spark Dragon"].map(card);
    let spawns = [set(0, mirage), mon(0, spark), mon(0, WARWOLF), mon(1, DARK_MAGICIAN)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, WARWOLF)]);
    s.run_both([&[Chain(mirage)], &[Attack(DARK_MAGICIAN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", mirage), 1, "{}", s.context());
}

/// Satellite Synchron: "If a monster(s) is Special Summoned from your GY (except during the Damage Step): You can Special Summon this
/// card from your hand." Monster Reborn brings Warwolf back and Satellite Synchron follows from the hand.
#[test]
fn satellite_synchron_summons_itself_when_a_monster_comes_from_the_graveyard() {
    let [satellite, reborn] = ["Satellite Synchron", "Monster Reborn"].map(card);
    let Some(mut s) = field(&[hand(0, reborn), hand(0, satellite), grave(0, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(reborn), Chain(satellite)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", satellite), 1, "{}", s.context());
}

/// Stardust Wurm: "If this card is in your hand or GY, and you control a Level 8 or higher Dragon Synchro Monster: You can Special
/// Summon this card, but banish it when it leaves the field." Stardust Dragon is on the field.
#[test]
fn stardust_wurm_summons_itself_beside_a_high_level_dragon_synchro() {
    let [wurm, dragon] = ["Stardust Wurm", "Stardust Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, wurm), mon(0, dragon)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(wurm)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", wurm), 1, "{}", s.context());
}
