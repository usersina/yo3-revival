//! DM/GX/5D's archetype batch 33 (rows 7356-7389 of engine/added/cards.tsv): the Fishborg cards (Archer, Doctor, Harpooner,
//! Launcher, Planter), the Dragunity cards (Arma Gram, Couse, Divine Lance, Divine Wind, Draft, Falchion, Glow, Guisarme,
//! Knights Areadbhair, Areus, Ascalon, Gormfaobhar and Luin, Legatus, Legion, Oubliette, Quirinus, Remus, Senatus, Whirlwind),
//! Majestic Absorption, Majestic Mirage and Shooting Majestic Star Dragon, and the Reptilianne cards (Coatl, Lamia, Melusine,
//! Nyami, Ramifications, Recoil).
//! Printed cards: a plain duel with the anime versions off (`Scenario::start_field`), each effect through the real core with both
//! seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: the cards the fuzz flagged (see the report), the signature cards (Dragunity Knight - Areadbhair, Ascalon, Luin, Gormfaobhar,
//! Divine Lance, Falchion, Reptilianne Melusine, Shooting Majestic Star Dragon) and the seeded 30% of the rest (`random.Random(33)`:
//! Dragunity Falchion, Knight - Areus, Knight - Luin, Knight - Ascalon, Oubliette, Knight - Gormfaobhar, Arma Gram, Reptilianne Coatl,
//! Nyami, Lamia).
//! Not coverable: Shooting Majestic Star Dragon's extra attacks and its negation of an Effect Monster's effects (the board it needs
//! is a Level 11 Synchro Summoned from "Majestic Dragon" plus a Synchro Monster: its banish-and-negate answer is tested).
//! Also covered from the fuzz: Dragunity Glow, Fishborg Harpooner. Left: Couse and Guisarme's equip-zone Summons (the same
//! equip-zone setup Areus needed: a properly Synchro Summoned Dragunity, not tried for these yet), Reptilianne Recoil.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7, 2500/2100
const DARK_HOLE: u16 = 4342;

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

fn field_extra(extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], extra, spawns) }

fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}



/// Dragunity Falchion: "You can banish this card from your hand or GY, then target 1 "Dragunity" monster you control; equip 1 Dragon
/// "Dragunity" monster from your Deck or GY to it as an Equip Spell." Falchion is banished and Dragunity Aklys comes from the Deck as an
/// Equip Spell on Dragunity Phalanx.
#[test]
fn dragunity_falchion_equips_a_dragunity_dragon_from_the_deck() {
    let [falchion, phalanx, aklys] = ["Dragunity Falchion", "Dragunity Phalanx", "Dragunity Aklys"].map(card);
    let deck = deck_of(&[aklys]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, falchion), mon(0, phalanx)]) else { return };
    s.run(&[Activate(falchion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", falchion), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", aklys), 1, "Aklys is an Equip Spell: {}", s.context());
}

/// Dragunity Knight - Areus: "While this card is equipped to a monster: You can Special Summon this card, then you can Special Summon 1
/// "Dragunity" Tuner from your GY." Areus must have been properly Summoned (its revive limit): Synchro Summoned from Aklys and Gae
/// Dearg, sent to the Graveyard by Dark Hole, equipped to Phalanx by Falchion; then it comes back to the field and Aklys follows.
#[test]
fn dragunity_knight_areus_comes_from_the_equip_zone_with_a_tuner() {
    let [falchion, phalanx, areus, aklys, gae, hole] = ["Dragunity Falchion", "Dragunity Phalanx", "Dragunity Knight - Areus",
        "Dragunity Aklys", "Dragunity Knight - Gae Dearg", "Dark Hole"].map(card);
    let spawns = [hand(0, falchion), hand(0, phalanx), hand(0, hole), mon(0, aklys), mon(0, gae)];
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[areus], &[]], &spawns) else { return };
    s.prefer(&[(0, FILLER), (0, aklys), (0, gae), (0, phalanx), (0, areus)]);
    s.run(&[SpSummon(areus), Activate(hole), Summon(phalanx)]).unwrap();
    assert_eq!((s.count(0, "grave", areus), s.count(0, "grave", aklys)), (1, 1), "{}", s.context());
    s.prefer(&[(0, phalanx), (0, areus), (0, aklys)]);
    s.run(&[Activate(falchion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", areus), 1, "equipped: {}", s.context());
    s.run(&[Activate(areus)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", areus), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", aklys), 1, "{}", s.context());
}

/// Dragunity Knight - Luin: "If this card is Special Summoned: You can target 1 "Dragunity" monster in your GY; equip it to this card."
/// Phalanx (Level 2 Tuner) and Dragunity Dux (Level 4) make Level 6 Luin and Aklys is equipped from the Graveyard.
#[test]
fn dragunity_knight_luin_equips_a_dragunity_monster_from_the_graveyard() {
    let [luin, phalanx, dux, aklys] = ["Dragunity Knight - Luin", "Dragunity Phalanx", "Dragunity Dux", "Dragunity Aklys"].map(card);
    let Some(mut s) = field_extra([&[luin], &[]], &[mon(0, phalanx), mon(0, dux), grave(0, aklys)]) else { return };
    s.prefer(&[(0, aklys)]);
    s.run(&[SpSummon(luin), Chain(luin)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", luin), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", aklys), 1, "{}", s.context());
}

/// Dragunity Knight - Gormfaobhar: "When this card is Synchro Summoned: You can target 1 "Dragunity" Tuner in your GY; equip it to this
/// card." Darkspear (Level 3 Tuner) and Dux (Level 4) make Level 7 Gormfaobhar and Phalanx is equipped from the Graveyard.
#[test]
fn gormfaobhar_equips_a_dragunity_tuner_when_synchro_summoned() {
    let [gorm, darkspear, dux, phalanx] = ["Dragunity Knight - Gormfaobhar", "Dragunity Darkspear", "Dragunity Dux", "Dragunity Phalanx"].map(card);
    let Some(mut s) = field_extra([&[gorm], &[]], &[mon(0, darkspear), mon(0, dux), grave(0, phalanx)]) else { return };
    s.prefer(&[(0, phalanx)]);
    s.run(&[SpSummon(gorm), Chain(gorm)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", gorm), s.count(0, "szone", phalanx)), (1, 1), "{}", s.context());
}

/// Dragunity Knight - Ascalon: "You can banish 1 "Dragunity" monster from your GY, then target 1 monster your opponent controls; banish
/// it." Phalanx is banished with Dark Magician.
#[test]
fn dragunity_knight_ascalon_banishes_a_monster() {
    let [ascalon, phalanx] = ["Dragunity Knight - Ascalon", "Dragunity Phalanx"].map(card);
    let Some(mut s) = field(&[mon(0, ascalon), grave(0, phalanx), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(ascalon)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", phalanx), s.count(1, "removed", DARK_MAGICIAN)), (1, 1), "{}", s.context());
}

/// Dragunity Oubliette, a Counter Trap: "When your opponent activates a Spell/Trap Card while you control a "Dragunity" Synchro Monster:
/// Negate the activation, and if you do, banish that card." Team 1's Dark Hole is negated and banished.
#[test]
fn dragunity_oubliette_negates_and_banishes_a_spell() {
    let [oubliette, ascalon] = ["Dragunity Oubliette", "Dragunity Knight - Ascalon"].map(card);
    let spawns = [set(0, oubliette), mon(0, ascalon), hand(1, DARK_HOLE), mon(1, WARWOLF)];
    let Some(mut s) = field(&spawns) else { return };
    keep_hands(&mut s);
    s.run_both([&[Chain(oubliette)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "removed", DARK_HOLE), 1, "banished: {}", s.context());
    assert_eq!((s.count(0, "mzone", ascalon), s.count(1, "mzone", WARWOLF)), (1, 1), "no Dark Hole: {}", s.context());
}

/// Dragunity Knight - Areadbhair: "When your opponent activates a monster effect (Quick Effect): You can banish 1 "Dragunity" monster
/// from your GY; negate the activation, and if you do, banish that card." Team 1's Reptilianne Nyami (a Quick Effect sent from its
/// hand) is negated and banished, Phalanx being the cost.
#[test]
fn areadbhair_negates_and_banishes_a_monster_effect() {
    let [areadbhair, phalanx, nyami, lamia] = ["Dragunity Knight - Areadbhair", "Dragunity Phalanx", "Reptilianne Nyami", "Reptilianne Lamia"].map(card);
    let spawns = [mon(0, areadbhair), grave(0, phalanx), hand(1, nyami), grave(1, lamia), mon(0, WARWOLF)];
    let Some(mut s) = field(&spawns) else { return };
    s.run_both([&[Chain(areadbhair)], &[Activate(nyami)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", phalanx), 1, "the cost: {}", s.context());
    assert_eq!(s.attack_of(0, WARWOLF), Some(2000), "Nyami's effect was negated: {}", s.context());
}

/// Reptilianne Coatl: "If you control a DARK Reptile monster: You can Special Summon this card from your hand." Lamia (DARK Reptile)
/// on the field lets it come.
#[test]
fn reptilianne_coatl_comes_next_to_a_dark_reptile() {
    let [coatl, lamia] = ["Reptilianne Coatl", "Reptilianne Lamia"].map(card);
    let Some(mut s) = field(&[hand(0, coatl), mon(0, lamia)]) else { return };
    s.run(&[Activate(coatl)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", coatl), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, coatl), mon(0, WARWOLF)]) else { return };
    let err = s.run(&[Activate(coatl)]).expect_err("no DARK Reptile");
    assert!(err.contains("never became possible"), "{err}");
}

/// Reptilianne Nyami: "During the Main Phase, if you have a Reptile monster in your GY (Quick Effect): You can send this card from your
/// hand to the GY, then target 1 face-up monster your opponent controls; change its ATK to 0." Dark Magician falls to 0.
#[test]
fn reptilianne_nyami_zeroes_a_monsters_attack() {
    let [nyami, lamia] = ["Reptilianne Nyami", "Reptilianne Lamia"].map(card);
    let Some(mut s) = field(&[hand(0, nyami), grave(0, lamia), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(nyami)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(1, DARK_MAGICIAN), Some(0), "{}", s.context());
    assert_eq!(s.count(0, "grave", nyami), 1, "{}", s.context());
}

/// Reptilianne Lamia: "If this card is in your hand and all monsters you control are face-up Reptile monsters (min. 1): You can target 1
/// face-up monster your opponent controls; change its ATK to 0, and if you do, Special Summon this card, then take damage equal to that
/// monster's original ATK." With Nyami on the field, Dark Magician falls to 0 and team 0 takes 2500.
#[test]
fn reptilianne_lamia_zeroes_a_monster_and_costs_its_attack_in_damage() {
    let [lamia, nyami] = ["Reptilianne Lamia", "Reptilianne Nyami"].map(card);
    let Some(mut s) = field(&[hand(0, lamia), mon(0, nyami), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(lamia)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(1, DARK_MAGICIAN), Some(0), "{}", s.context());
    assert_eq!((s.count(0, "mzone", lamia), s.lp(0)), (1, 5500), "{}", s.context());
}

/// Reptilianne Melusine: "Once per Chain, when your opponent activates a monster effect, except during the Damage Step (Quick Effect):
/// You can target 1 face-up monster your opponent controls; change its ATK to 0." Team 1 activates Reptilianne Nyami's effect (against
/// Melusine's Warwolf-side target); Melusine zeroes Warwolf of team 1 first.
#[test]
fn reptilianne_melusine_zeroes_a_monster_when_the_opponent_activates_a_monster_effect() {
    let [melusine, nyami, lamia] = ["Reptilianne Melusine", "Reptilianne Nyami", "Reptilianne Lamia"].map(card);
    let spawns = [mon(0, melusine), mon(1, WARWOLF), hand(1, nyami), grave(1, lamia)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(1, WARWOLF)]);
    s.run_both([&[Chain(melusine)], &[Activate(nyami)]]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(1, WARWOLF), Some(0), "{}", s.context());
}

/// Dragunity Arma Gram: "You can banish 2 Dragon and/or Winged Beast monsters from your GY; Special Summon this card from your hand or
/// GY." Luster Dragon and Dragunity Dux are banished and Arma Gram comes from the hand.
#[test]
fn dragunity_arma_gram_comes_by_banishing_two_dragons_or_winged_beasts() {
    let [arma, luster, dux] = ["Dragunity Arma Gram", "Luster Dragon", "Dragunity Dux"].map(card);
    let Some(mut s) = field(&[hand(0, arma), grave(0, luster), grave(0, dux)]) else { return };
    s.run(&[Activate(arma)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", arma), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", luster) + s.count(0, "removed", dux), 2, "{}", s.context());
}

/// Dragunity Divine Lance: "Equip only to a "Dragunity" monster. It gains ATK equal to its Level x 100... During your Main Phase: You can
/// equip 1 Dragon-Type "Dragunity" Tuner monster from your Deck to the monster equipped with this card." Phalanx (500, Level 2) gains
/// 200, then Aklys is equipped from the Deck.
#[test]
fn dragunity_divine_lance_raises_the_attack_and_equips_a_tuner() {
    let [lance, phalanx, aklys] = ["Dragunity Divine Lance", "Dragunity Phalanx", "Dragunity Aklys"].map(card);
    let deck = deck_of(&[aklys]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, lance), mon(0, phalanx)]) else { return };
    s.run(&[Activate(lance)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, phalanx), Some(700), "{}", s.context());
    s.run(&[Activate(lance)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", aklys), 1, "{}", s.context());
}

/// Dragunity Legatus: "If you control "Dragon Ravine" or a "Dragunity" monster: You can Special Summon this card from your hand."
#[test]
fn dragunity_legatus_comes_next_to_a_dragunity_monster() {
    let [legatus, phalanx] = ["Dragunity Legatus", "Dragunity Phalanx"].map(card);
    let Some(mut s) = field(&[hand(0, legatus), mon(0, phalanx)]) else { return };
    s.run(&[Activate(legatus)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", legatus), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, legatus), mon(0, WARWOLF)]) else { return };
    let err = s.run(&[Activate(legatus)]).expect_err("no Dragunity monster");
    assert!(err.contains("never became possible"), "{err}");
}

/// Shooting Majestic Star Dragon: "Once per turn, when your opponent activates a card or effect (Quick Effect): You can banish this card
/// (until the End Phase), and if you do, negate the activation, and if you do that, banish that card." Team 1's Dark Hole is negated and
/// banished; Shooting Majestic Star Dragon returns in the End Phase.
#[test]
fn shooting_majestic_star_dragon_banishes_what_the_opponent_activates() {
    let shooting = card("Shooting Majestic Star Dragon");
    let spawns = [mon(0, shooting), hand(1, DARK_HOLE), mon(1, WARWOLF)];
    let Some(mut s) = field(&spawns) else { return };
    keep_hands(&mut s);
    s.run_both([&[Chain(shooting)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "removed", DARK_HOLE), 1, "{}", s.context());
    assert_eq!(s.count(1, "mzone", WARWOLF), 1, "{}", s.context());
}

/// Fishborg Launcher: "If you have a monster(s) in your GY other than "Fishborg Launcher", and all of them are WATER: You can Special
/// Summon this card from your GY, but banish it when it leaves the field." Fishborg Archer (WATER) is the only other monster there.
#[test]
fn fishborg_launcher_returns_when_the_graveyard_holds_only_water_monsters() {
    let [launcher, archer] = ["Fishborg Launcher", "Fishborg Archer"].map(card);
    let Some(mut s) = field(&[grave(0, launcher), grave(0, archer)]) else { return };
    s.run(&[Activate(launcher)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", launcher), 1, "{}", s.context());
    let Some(mut s) = field(&[grave(0, launcher), grave(0, WARWOLF)]) else { return };
    let err = s.run(&[Activate(launcher)]).expect_err("a non-WATER monster is in the Graveyard");
    assert!(err.contains("never became possible"), "{err}");
}

/// Dragunity Glow: "Add 1 Level 5 or higher "Dragunity" monster from your Deck or GY to your hand."
#[test]
fn dragunity_glow_adds_a_high_level_dragunity_monster() {
    let [glow, areadbhair] = ["Dragunity Glow", "Dragunity Arma Gram"].map(card);
    let deck = deck_of(&[areadbhair]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, glow)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(glow)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", areadbhair), 1, "{}", s.context());
}

/// Fishborg Harpooner: "You can reveal this card and 1 WATER monster in your hand; Special Summon 1 of them and discard the other."
#[test]
fn fishborg_harpooner_summons_one_of_two_revealed_cards() {
    let [harpooner, abyss] = ["Fishborg Harpooner", "Gishki Abyss"].map(card);
    let Some(mut s) = field(&[hand(0, harpooner), hand(0, abyss)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(harpooner)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", harpooner) + s.count(0, "mzone", abyss), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", harpooner) + s.count(0, "grave", abyss), 1, "{}", s.context());
}
