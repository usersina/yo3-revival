//! DM/GX/5D's support cards that name one of the game's cards, batch 40 (rows 7575-7606 of engine/added/cards.tsv): the cards
//! of Black Luster Soldier (Super Soldier Shield, Super Soldier Synthesis, Dragon Master Magia), Gate Guardian (Labyrinth
//! Heavy Tank, Riryoku Guardian, Prey of the Jirai Gumo), Magician of Faith, Max Metalmorph and Metalmorph (Zoa, Metal
//! Illusionist), Thousand-Eyes Restrict and Relinquished (Golden-Eyes Idol), Lord of D., Chimera, Jinzo (Psychic Bounder,
//! Everlasting Alloy), Dark Magician Girl (Palladium Oracle Mana), Toon World (Evil Box), Mirror Force and Buster Blader.
//! These are printed cards, so every duel plays with anime cards off (`Scenario::start_field`); each effect goes through the
//! real core with both seats' client models checked after every step (`duelcheck::scenario`). A Trap or Quick-Play Spell
//! answering the opponent is Set first, and neither player has a Battle Phase in turn 1.
//! Covered: the signature cards of each game card's deck (Super Soldier Shield and Synthesis, Dragon Master Magia, Labyrinth
//! Heavy Tank, Riryoku Guardian, Zoa the Fiendish Beast, Metal Illusionist, The King of D., Palladium Oracle Mana, Buster
//! Whelp, Dragon Buster Destruction Sword) and the seeded 30% of the rest (`random.Random(40)`: Mirror Force Launcher, Golden-Eyes Idol, Evil Box, Chaos
//! Scepter Blast, Super Soldier Synthesis, Prey of the Jirai Gumo, Magician of Faithfulness, Psychic Bounder, Chimera
//! Fusion, Everlasting Alloy).
//! The per-card fuzz (rows 7575-7638, 8 duels each) flagged Super Soldier Shield, Dragon Master Magia, Double Attack!, Riryoku Guardian,
//! Neutron Blast, Magician of Faithfulness, Metalzoa X, Metal Illusionist, Chaos Scepter Blast, Illusionist Faceless Magician, Golden-Eyes
//! Idol, Cosmos Channelling and Everlasting Alloy: each has a test below (none activated for want of a board the self-play never builds).
//! The batch has no Tokens and no override. Not covered: the second halves of cards whose point is a once-a-game board
//! (Dragon Master Magia's once-per-card-type counter and its leave-the-field recovery, Metalzoa X's Quick Effect pair), the
//! Normal Summon extras the harness cannot step (Funny Dark Rabbit, Comic Cat), and Riryoku Guardian's case at infinite LP
//! (the coordinator's: `infinite_lp.rs`). The batch has no Xyz, Link or Pendulum clause.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
const POLYMERIZATION: u16 = 4837;
const RAIGEKI: u16 = 4343;
const RAIGEKI_BREAK: u16 = 5544; // Trap: discard 1 card; target 1 card on the field; destroy it

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn face_up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// A duel with the given seed, team 0's Main Deck being `deck` and team 1's 40 Feral Imps; printed cards (anime off).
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

fn removed(s: &Scenario, team: usize) -> usize {
    s.state()[team]["removed"].as_array().map_or(0, Vec::len)
}

fn mzone(s: &Scenario, team: usize) -> usize {
    s.state()[team]["mzone"].as_array().map_or(0, |z| z.iter().filter(|c| c["cid"].as_u64().is_some_and(|c| c != 0)).count())
}

fn never(err: String) {
    assert!(err.contains("never became possible"), "{err}");
}

// ---------------------------------------------------------------------------------------------------------------
// Black Luster Soldier
// ---------------------------------------------------------------------------------------------------------------

/// Super Soldier Shield: "When a Spell/Trap Card, or monster effect, is activated that targets a monster(s) on the field, while
/// you control a "Black Luster Soldier" monster: Negate the activation, and if you do, destroy that card." Team 1's Raigeki Break
/// aims at Warwolf next to Black Luster Soldier: negated and destroyed, Warwolf stays. With no Black Luster Soldier the Shield
/// is not played and Raigeki Break destroys Warwolf.
#[test]
fn super_soldier_shield_negates_a_card_that_targets_while_black_luster_soldier_is_there() {
    let shield = card("Super Soldier Shield");
    let bls = card("Black Luster Soldier");
    let Some(mut s) = field(&[set(0, shield), mon(0, bls), mon(0, WARWOLF), set(1, RAIGEKI_BREAK)]) else { return };
    s.prefer(&[(0, WARWOLF), (1, FILLER)]);
    s.run_both([&[Chain(shield)], &[Activate(RAIGEKI_BREAK)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", WARWOLF), 1, "Warwolf is safe: {}", s.context());
    assert_eq!(s.count(1, "grave", RAIGEKI_BREAK), 1, "Raigeki Break was negated and destroyed: {}", s.context());
    assert_eq!(s.count(0, "grave", shield), 1, "{}", s.context());
    // The control: no Black Luster Soldier.
    let Some(mut s) = field(&[set(0, shield), mon(0, WARWOLF), set(1, RAIGEKI_BREAK)]) else { return };
    s.prefer(&[(0, WARWOLF), (1, FILLER)]);
    never(s.run_both([&[Chain(shield)], &[Activate(RAIGEKI_BREAK)]]).expect_err("no Black Luster Soldier"));
    assert_eq!(s.count(0, "grave", WARWOLF), 1, "Raigeki Break destroyed Warwolf: {}", s.context());
}

/// Super Soldier Synthesis: "Ritual Summon any Black Luster Soldier Ritual Monster from your hand or Graveyard. You must also send
/// 1 LIGHT and 1 DARK monster (1 from your hand and 1 from your Deck) to the Graveyard, whose total Levels exactly equal 8." Black
/// Luster Soldier (hand) comes with Feral Imp (DARK 4, hand) and Mystical Elf (LIGHT 4, Deck) sent to the Graveyard.
#[test]
fn super_soldier_synthesis_ritual_summons_black_luster_soldier_for_a_light_and_a_dark_monster() {
    let [synthesis, bls, elf] = ["Super Soldier Synthesis", "Black Luster Soldier", "Mystical Elf"].map(card);
    let Some(mut s) = duel_with(7, &deck_of(&[elf]), [&[], &[]], &[hand(0, synthesis), hand(0, bls), hand(0, FILLER)]) else { return };
    s.prefer(&[(0, FILLER), (0, elf), (0, bls)]);
    s.run(&[Activate(synthesis)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", bls), 1, "Black Luster Soldier came: {}", s.context());
    assert_eq!(s.count(0, "grave", elf), 1, "the LIGHT monster from the Deck: {}", s.context());
    assert_eq!(s.count(0, "grave", synthesis), 1, "{}", s.context());
}

/// Dragon Master Magia: "When your opponent activates a card or effect (Quick Effect): You can negate the activation, and if you
/// do, destroy that card." Team 1's Raigeki is negated and destroyed: Warwolf and the Fusion Monster live.
#[test]
fn dragon_master_magia_negates_the_opponents_raigeki() {
    let magia = card("Dragon Master Magia");
    let Some(mut s) = field_extra([&[magia], &[]], &[mon(0, magia), mon(0, WARWOLF), hand(1, RAIGEKI)]) else { return };
    s.run_both([&[Chain(magia)], &[Activate(RAIGEKI)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", magia), s.count(0, "mzone", WARWOLF)), (1, 1), "nothing was destroyed: {}", s.context());
    assert_eq!(s.count(1, "grave", RAIGEKI), 1, "Raigeki was negated and destroyed: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Gate Guardian
// ---------------------------------------------------------------------------------------------------------------

/// Labyrinth Heavy Tank: "You can Normal Summon this card without Tributing. ... During your Main Phase: You can place 1 of your
/// "Sanga of the Thunder", "Kazejin", or "Suijin" ... face-up in your Spell & Trap Zone as a Continuous Spell, then, if you control
/// a "Labyrinth Wall" card, you can destroy 1 monster your opponent controls." A Level 7 summoned from the hand with no Tribute
/// places Kazejin; with Labyrinth Wall on the field the opponent's Dark Magician is destroyed, without it it stays.
#[test]
fn labyrinth_heavy_tank_places_kazejin_and_destroys_a_monster_with_labyrinth_wall() {
    let [tank, kazejin, wall] = ["Labyrinth Heavy Tank", "Kazejin", "Labyrinth Wall"].map(card);
    let Some(mut s) = field(&[hand(0, tank), hand(0, kazejin), face_up(0, wall), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Summon(tank), Activate(tank)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", tank), 1, "no Tribute: {}", s.context());
    assert_eq!(s.count(0, "szone", kazejin), 1, "Kazejin is a Continuous Spell: {}", s.context());
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "destroyed with Labyrinth Wall: {}", s.context());
    // Without Labyrinth Wall the monster stays.
    let Some(mut s) = field(&[hand(0, tank), hand(0, kazejin), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Summon(tank), Activate(tank)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", kazejin), 1, "{}", s.context());
    assert_eq!(s.count(1, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Riryoku Guardian: "If your LP are lower than your opponent's: Target 1 monster you control with "Gate Guardian" in its original
/// name; halve your opponent's LP, then that monster gains ATK equal to your opponent's LP." Team 1's Ookazi takes 800 of
/// team 0's LP; then Gate Guardian gains 4000 and the opponent has 4000 LP. At equal LP it is not offered.
#[test]
fn riryoku_guardian_halves_the_opponents_lp_and_adds_it_to_gate_guardian() {
    let [riryoku, gate] = ["Riryoku Guardian", "Gate Guardian"].map(card);
    let Some(mut s) = field(&[hand(0, riryoku), mon(0, gate), hand(1, card("Ookazi"))]) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn, Activate(riryoku)], &[Activate(card("Ookazi"))]]).unwrap();
    clean(&s);
    assert!(s.lp(0) < 8000, "team 0 took damage: {}", s.context());
    assert_eq!(s.lp(1), 4000, "halved: {}", s.context());
    assert_eq!(s.attack_of(0, gate), Some(3750 + 4000), "Gate Guardian gained the new LP as ATK: {}", s.context());
    // Equal LP: not offered.
    let Some(mut s) = field(&[hand(0, riryoku), mon(0, gate)]) else { return };
    never(s.run(&[Activate(riryoku)]).expect_err("LP are not lower"));
}

/// Prey of the Jirai Gumo: "Special Summon this card as a Normal Monster (Insect/EARTH/Level 5/ATK 2100/DEF 100) ... (this card is
/// also still a Trap)." Set and activated, it is an Insect Level 5 with 2100 ATK on the field.
#[test]
fn prey_of_the_jirai_gumo_becomes_a_monster() {
    let prey = card("Prey of the Jirai Gumo");
    let Some(mut s) = field(&[set(0, prey)]) else { return };
    s.run(&[Activate(prey)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", prey), 1, "{}", s.context());
    assert_eq!((s.attack_of(0, prey), s.level_of(0, prey)), (Some(2100), Some(5)), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Magician of Faith
// ---------------------------------------------------------------------------------------------------------------

/// Magician of Faithfulness: "FLIP: You can target 1 Spell in your GY; add it to your hand, then you can Special Summon 1
/// "Magician of Faith" or "Magician of Faithfulness" from your Deck in face-down Defense Position." Flipped, it takes Monster
/// Reborn back and Sets Magician of Faith from the Deck.
#[test]
fn magician_of_faithfulness_flip_returns_a_spell_and_sets_magician_of_faith() {
    let [faithful, faith, reborn] = ["Magician of Faithfulness", "Magician of Faith", "Monster Reborn"].map(card);
    let spawns = [Spawn { team: 0, place: MonsterSet, cid: faithful }, grave(0, reborn)];
    let Some(mut s) = duel_with(7, &deck_of(&[faith]), [&[], &[]], &spawns) else { return };
    s.run(&[Reposition(faithful), Chain(faithful)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", reborn), 1, "the Spell is back in my hand: {}", s.context());
    assert_eq!(s.count(0, "mzone", faith), 1, "Magician of Faith is on the field: {}", s.context());
    assert_eq!(s.position_of(0, faith), Some(8), "face-down Defense: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Max Metalmorph and Metalmorph
// ---------------------------------------------------------------------------------------------------------------

/// Zoa the Fiendish Beast: "During your Main Phase: You can Set 1 "Metalmorph" Trap from your Deck." A Metalmorph from the Deck is
/// Set on the Spell & Trap Zone.
#[test]
fn zoa_the_fiendish_beast_sets_a_metalmorph() {
    let [zoa, metalmorph] = ["Zoa the Fiendish Beast", "Metalmorph"].map(card);
    let Some(mut s) = duel_with(7, &deck_of(&[metalmorph]), [&[], &[]], &[mon(0, zoa)]) else { return };
    s.run(&[Activate(zoa)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", metalmorph), 1, "Metalmorph is Set: {}", s.context());
}

/// Metal Illusionist: "If this card is Normal or Special Summoned: You can Set 1 "Metalmorph" Trap from your Deck, then if "Max
/// Metalmorph" is in your GY, you can draw 1 card." With Max Metalmorph in the Graveyard the Illusionist Sets Metalmorph and draws;
/// without it, the Trap is Set but no card is drawn.
#[test]
fn metal_illusionist_sets_a_metalmorph_and_draws_with_max_metalmorph_in_the_graveyard() {
    let [illusionist, metalmorph, max] = ["Metal Illusionist", "Metalmorph", "Max Metalmorph"].map(card);
    let hand_size = |s: &Scenario| s.state()[0]["hand"].as_array().map_or(0, Vec::len);
    let Some(mut s) = duel_with(7, &deck_of(&[metalmorph]), [&[], &[]], &[hand(0, illusionist), grave(0, max)]) else { return };
    let before = hand_size(&s);
    s.run(&[Summon(illusionist), Chain(illusionist)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", metalmorph), 1, "{}", s.context());
    assert_eq!(hand_size(&s), before, "the Illusionist left the hand, one card was drawn: {}", s.context());
    let Some(mut s) = duel_with(7, &deck_of(&[metalmorph]), [&[], &[]], &[hand(0, illusionist)]) else { return };
    let before = hand_size(&s);
    s.run(&[Summon(illusionist), Chain(illusionist)]).unwrap();
    assert_eq!(s.count(0, "szone", metalmorph), 1, "{}", s.context());
    assert_eq!(hand_size(&s), before - 1, "no Max Metalmorph in the Graveyard, no draw: {}", s.context());
}

/// Metalzoa X: "You can reveal this card in your hand; Set 1 "Metalmorph" Trap from your Deck, and if you do, shuffle this card into
/// the Deck." Revealed from the hand, it Sets Metalmorph and goes into the Deck.
#[test]
fn metalzoa_x_reveals_itself_to_set_a_metalmorph() {
    let [metalzoa, metalmorph] = ["Metalzoa X", "Metalmorph"].map(card);
    let Some(mut s) = duel_with(7, &deck_of(&[metalmorph]), [&[], &[]], &[hand(0, metalzoa)]) else { return };
    s.run(&[Activate(metalzoa)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", metalmorph), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", metalzoa), 0, "shuffled into the Deck: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Eyes Restrict and Relinquished, Lord of D., Chimera, Jinzo
// ---------------------------------------------------------------------------------------------------------------

/// Chaos Scepter Blast: "If you control a Level 8 or higher Spellcaster-Type monster: Banish 1 card on the field face-down." With
/// Dark Magician of Chaos (Level 8) on the field the opponent's Dark Magician is banished; with only Dark Magician (Level 7) the
/// Spell is not offered.
#[test]
fn chaos_scepter_blast_banishes_a_card_while_a_level_8_spellcaster_is_there() {
    let [blast, chaos] = ["Chaos Scepter Blast", "Dark Magician of Chaos"].map(card);
    let Some(mut s) = field(&[hand(0, blast), mon(0, chaos), mon(1, DARK_MAGICIAN)]) else { return };
    s.prefer(&[(1, DARK_MAGICIAN)]);
    s.run(&[Activate(blast)]).unwrap();
    clean(&s);
    assert_eq!((mzone(&s, 1), removed(&s, 1)), (0, 1), "banished: {}", s.context());
    assert_eq!(mzone(&s, 0), 1, "my monster stays: {}", s.context());
    let Some(mut s) = field(&[hand(0, blast), mon(0, DARK_MAGICIAN), mon(1, WARWOLF)]) else { return };
    never(s.run(&[Activate(blast)]).expect_err("Level 7 is not enough"));
}

/// Golden-Eyes Idol: "Once per turn (Quick Effect): You can activate this effect; look at your opponent's hand, also this card's
/// name becomes "Thousand-Eyes Idol" until the End Phase." It resolves with no change to the field; its name change is what the
/// card itself shows, which the harness does not read.
#[test]
fn golden_eyes_idol_looks_at_the_opponents_hand() {
    let idol = card("Golden-Eyes Idol");
    let Some(mut s) = field(&[mon(0, idol)]) else { return };
    s.run(&[Activate(idol)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", idol), 1, "{}", s.context());
}

/// Golden-Eyes Idol: "If this card is banished, or sent to the GY by card effect: You can target 1 Effect Monster your opponent
/// controls; equip that Effect Monster to 1 "Eyes Restrict" or "Relinquished" monster you control that cannot be Normal Summoned."
/// Raigeki Break destroys the Idol; Magician of Faith (opponent's) is equipped to Relinquished.
#[test]
fn golden_eyes_idol_equips_an_opponents_monster_to_relinquished_when_destroyed() {
    let [idol, relinquished, faith] = ["Golden-Eyes Idol", "Relinquished", "Magician of Faith"].map(card);
    let spawns = [mon(0, idol), mon(0, relinquished), mon(1, faith), set(1, RAIGEKI_BREAK)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, idol), (1, faith)]);
    s.run_both([&[Chain(idol)], &[Activate(RAIGEKI_BREAK)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", idol), 1, "{}", s.context());
    assert_eq!(s.count(1, "mzone", faith), 0, "Magician of Faith left the opponent's field: {}", s.context());
    assert_eq!(s.count(0, "szone", faith), 1, "and is an Equip Card of mine: {}", s.context());
}

/// The King of D.: "When this card is Normal Summoned: You can discard 1 Spell/Trap; add 1 "The Flute of Summoning Dragon", ... from
/// your Deck to your hand." Summoned with Polymerization to discard, it takes the Flute from the Deck.
#[test]
fn the_king_of_d_discards_a_spell_for_the_flute() {
    let [king, flute] = ["The King of D.", "The Flute of Summoning Dragon"].map(card);
    let Some(mut s) = duel_with(7, &deck_of(&[flute]), [&[], &[]], &[hand(0, king), hand(0, POLYMERIZATION)]) else { return };
    s.prefer(&[(0, POLYMERIZATION)]);
    s.run(&[Summon(king), Chain(king)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", flute), 1, "the Flute is in my hand: {}", s.context());
    assert_eq!(s.count(0, "grave", POLYMERIZATION), 1, "Polymerization was discarded: {}", s.context());
}

/// Chimera Fusion: "During the Main Phase: Fusion Summon 1 Fusion Monster from your Extra Deck, using monsters from your hand or
/// field as material, including a Beast or Fiend monster." Berfomet (Fiend) and Gazelle (Beast) make Chimera the Flying Mythical Beast.
#[test]
fn chimera_fusion_summons_chimera_from_berfomet_and_gazelle() {
    let [fusion, chimera, gazelle, berfomet] = ["Chimera Fusion", "Chimera the Flying Mythical Beast", "Gazelle the King of Mythical Beasts", "Berfomet"].map(card);
    let Some(mut s) = field_extra([&[chimera], &[]], &[hand(0, fusion), hand(0, gazelle), hand(0, berfomet)]) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", chimera), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", gazelle), s.count(0, "grave", berfomet)), (1, 1), "the materials: {}", s.context());
}

/// Chimera Fusion, from the Graveyard: "if this card is in your GY and you have "Chimera the Flying Mythical Beast" on your field or
/// in your GY: Banish this card, and if you do, Special Summon both 1 "Gazelle ..." and 1 "Berfomet" from your Deck and/or GY."
#[test]
fn chimera_fusion_banishes_itself_for_gazelle_and_berfomet() {
    let [fusion, chimera, gazelle, berfomet] = ["Chimera Fusion", "Chimera the Flying Mythical Beast", "Gazelle the King of Mythical Beasts", "Berfomet"].map(card);
    let spawns = [grave(0, fusion), mon(0, chimera)];
    let Some(mut s) = duel_with(7, &deck_of(&[gazelle, berfomet]), [&[chimera], &[]], &spawns) else { return };
    s.choose_options(&[1]);
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", gazelle), s.count(0, "mzone", berfomet)), (1, 1), "{}", s.context());
    assert_eq!(removed(&s, 0), 1, "Chimera Fusion is banished: {}", s.context());
}

/// Psychic Bounder: "If this card is Normal or Special Summoned: You can add 1 "Jinzo" ... from your Deck to your hand."
#[test]
fn psychic_bounder_searches_jinzo() {
    let [bounder, jinzo] = ["Psychic Bounder", "Jinzo"].map(card);
    let Some(mut s) = duel_with(7, &deck_of(&[jinzo]), [&[], &[]], &[hand(0, bounder)]) else { return };
    s.run(&[Summon(bounder), Chain(bounder)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", bounder), s.count(0, "hand", jinzo)), (1, 1), "{}", s.context());
}

/// Everlasting Alloy: "If you control "Jinzo": ... When a card or effect is activated that targets a Machine monster(s) you control:
/// Negate that effect." Team 1's Change of Heart aims at Jinzo: negated, Jinzo stays with its owner. Without the Alloy
/// Change of Heart takes it.
#[test]
fn everlasting_alloy_negates_a_card_that_targets_jinzo() {
    let [alloy, jinzo, heart] = ["Everlasting Alloy", "Jinzo", "Change of Heart"].map(card);
    let Some(mut s) = field(&[set(0, alloy), mon(0, jinzo), hand(1, heart)]) else { return };
    s.choose_options(&[1]);
    s.run_both([&[ChainTo(alloy, heart)], &[Activate(heart)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", jinzo), 1, "Jinzo stays: {}", s.context());
    assert_eq!(s.count(1, "grave", heart), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", alloy), 1, "{}", s.context());
    let Some(mut s) = field(&[mon(0, jinzo), hand(1, heart)]) else { return };
    s.run_both([&[EndTurn], &[Activate(heart)]]).unwrap();
    assert_eq!(s.count(1, "mzone", jinzo), 1, "without the Alloy Jinzo is taken: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Dark Magician Girl, Toon World, Mirror Force, Buster Blader
// ---------------------------------------------------------------------------------------------------------------

/// Palladium Oracle Mana: "Level 7 or higher Spellcaster monsters you control cannot be destroyed by card effects. If this card is
/// destroyed by battle or card effect: You can Special Summon 1 "Dark Magician Girl" from your hand, Deck, or GY." Team 1's Raigeki
/// destroys Mana (Level 6) and spares Dark Magician (Level 7); Mana's destruction brings Dark Magician Girl from the Deck.
#[test]
fn palladium_oracle_mana_protects_high_level_spellcasters_and_brings_dark_magician_girl() {
    let [mana, dmg] = ["Palladium Oracle Mana", "Dark Magician Girl"].map(card);
    let Some(mut s) = duel_with(7, &deck_of(&[dmg]), [&[], &[]], &[mon(0, mana), mon(0, DARK_MAGICIAN), hand(1, RAIGEKI)]) else { return };
    s.run_both([&[Chain(mana)], &[Activate(RAIGEKI)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "Dark Magician survived: {}", s.context());
    assert_eq!(s.count(0, "grave", mana), 1, "Mana did not: {}", s.context());
    assert_eq!(s.count(0, "mzone", dmg), 1, "Dark Magician Girl came from the Deck: {}", s.context());
}

/// Evil Box: "If you control "Toon World": You can Special Summon this card from your hand, then you can add to your hand or Set 1
/// "Toon" Trap from your Deck." With Toon World in play it comes from the hand and Sets Toon Defense; without Toon World it is
/// not offered.
#[test]
fn evil_box_comes_out_with_toon_world_and_sets_a_toon_trap() {
    let [bx, world, defense] = ["Evil Box", "Toon World", "Toon Defense"].map(card);
    let Some(mut s) = duel_with(7, &deck_of(&[defense]), [&[], &[]], &[hand(0, bx), face_up(0, world)]) else { return };
    s.run(&[Activate(bx)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", bx), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", defense) + s.count(0, "hand", defense), 1, "Toon Defense is in hand or Set: {}", s.context());
    let Some(mut s) = field(&[hand(0, bx)]) else { return };
    never(s.run(&[Activate(bx)]).expect_err("no Toon World"));
}

/// Mirror Force Launcher: "Once per turn, during your Main Phase: You can discard 1 monster; add 1 "Mirror Force" from your Deck or
/// GY to your hand." Feral Imp is discarded, Mirror Force comes from the Deck.
#[test]
fn mirror_force_launcher_discards_a_monster_for_mirror_force() {
    let [launcher, mirror] = ["Mirror Force Launcher", "Mirror Force"].map(card);
    let Some(mut s) = duel_with(7, &deck_of(&[mirror]), [&[], &[]], &[set(0, launcher), hand(0, FILLER)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run(&[Activate(launcher)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", mirror), 1, "{}", s.context());
    assert!(s.count(0, "grave", FILLER) >= 1, "a monster was discarded: {}", s.context());
}

/// Buster Whelp of the Destruction Swordsman: "When this card is Normal Summoned: You can add 1 "Destruction Sword" card from your
/// Deck to your hand." Dragon Buster Destruction Sword comes from the Deck.
#[test]
fn buster_whelp_searches_a_destruction_sword() {
    let [whelp, sword] = ["Buster Whelp of the Destruction Swordsman", "Dragon Buster Destruction Sword"].map(card);
    let Some(mut s) = duel_with(7, &deck_of(&[sword]), [&[], &[]], &[hand(0, whelp)]) else { return };
    s.run(&[Summon(whelp), Chain(whelp)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", whelp), s.count(0, "hand", sword)), (1, 1), "{}", s.context());
}

/// Dragon Buster Destruction Sword: "You can target 1 "Buster Blader" you control; equip this monster from your hand or field to that
/// monster." It becomes an Equip Card of Buster Blader.
#[test]
fn dragon_buster_destruction_sword_equips_buster_blader() {
    let [sword, blader] = ["Dragon Buster Destruction Sword", "Buster Blader"].map(card);
    let Some(mut s) = field(&[hand(0, sword), mon(0, blader)]) else { return };
    s.run(&[Activate(sword)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", sword), 1, "equipped: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// What the fuzz flagged
// ---------------------------------------------------------------------------------------------------------------

/// Double Attack! Wind and Thunder!!: "If you control a "Gate Guardian" monster: Target 1 card on the field; destroy it. During your Main
/// Phase: You can banish this card from your GY; add 1 of your "Sanga of the Thunder", "Kazejin", or "Suijin" that is banished or in your
/// Deck to your hand." The fuzz never had a Gate Guardian: with one the opponent's Dark Magician is destroyed; from the Graveyard it
/// takes Sanga of the Thunder from the Deck.
#[test]
fn double_attack_wind_and_thunder_destroys_a_card_and_adds_a_god_of_the_gate() {
    let [double, gate, sanga] = ["Double Attack! Wind and Thunder!!", "Gate Guardian", "Sanga of the Thunder"].map(card);
    let Some(mut s) = field(&[hand(0, double), mon(0, gate), mon(1, DARK_MAGICIAN)]) else { return };
    s.prefer(&[(1, DARK_MAGICIAN)]);
    s.run(&[Activate(double)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "{}", s.context());
    let Some(mut s) = duel_with(7, &deck_of(&[sanga]), [&[], &[]], &[grave(0, double)]) else { return };
    s.run(&[Activate(double)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", sanga), removed(&s, 0)), (1, 1), "Sanga is in my hand and the Spell banished: {}", s.context());
    let Some(mut s) = field(&[hand(0, double), mon(0, WARWOLF), mon(1, DARK_MAGICIAN)]) else { return };
    never(s.run(&[Activate(double)]).expect_err("no Gate Guardian"));
}

/// Illusionist Faceless Magician: "If a face-up "Eyes Restrict" Fusion Monster(s) or "Relinquished" you control is destroyed by battle or
/// card effect: You can Special Summon this card from the GY ... or hand (even if not)." Team 1's Raigeki destroys Relinquished and the
/// Magician comes from the hand.
#[test]
fn illusionist_faceless_magician_follows_a_destroyed_relinquished() {
    let [magician, relinquished] = ["Illusionist Faceless Magician", "Relinquished"].map(card);
    let Some(mut s) = field(&[hand(0, magician), mon(0, relinquished), hand(1, RAIGEKI)]) else { return };
    s.run_both([&[Chain(magician)], &[Activate(RAIGEKI)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", relinquished), s.count(0, "mzone", magician)), (1, 1), "{}", s.context());
}

/// Cosmos Channelling: "You can send 1 monster you control that is owned by your opponent to the GY; Special Summon 1 Machine monster
/// from your hand or GY." Change of Heart takes Dark Magician; Channelling sends it to the Graveyard (it goes to its owner's) and
/// Jinzo comes from the hand.
#[test]
fn cosmos_channelling_sends_a_stolen_monster_for_a_machine() {
    let [cosmos, heart, jinzo] = ["Cosmos Channelling", "Change of Heart", "Jinzo"].map(card);
    let spawns = [hand(0, cosmos), hand(0, heart), hand(0, jinzo), mon(1, DARK_MAGICIAN)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(1, DARK_MAGICIAN)]);
    s.run(&[Activate(heart), Activate(cosmos), Activate(cosmos)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "the stolen monster went to its owner's Graveyard: {}", s.context());
    assert_eq!(s.count(0, "mzone", jinzo), 1, "{}", s.context());
}

/// Neutron Blast: "Target 1 Fusion Summoned "Blue-Eyes Ultimate Dragon" you control; this turn, it can make a second and third attack
/// during each Battle Phase." Fusion Summoned in turn 3 with Polymerization, it destroys three Defense Position monsters in one Battle Phase.
#[test]
fn neutron_blast_gives_blue_eyes_ultimate_dragon_three_attacks() {
    let [blast, bewd, beud] = ["Neutron Blast", "Blue-Eyes White Dragon", "Blue-Eyes Ultimate Dragon"].map(card);
    let spawns = [hand(0, POLYMERIZATION), hand(0, bewd), hand(0, bewd), hand(0, bewd), hand(0, blast),
        Spawn { team: 1, place: MonsterDefense, cid: FILLER }, Spawn { team: 1, place: MonsterDefense, cid: FILLER }, Spawn { team: 1, place: MonsterDefense, cid: FILLER }];
    let Some(mut s) = field_extra([&[beud], &[]], &spawns) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn, Activate(POLYMERIZATION), Activate(blast), Attack(beud), Attack(beud), Attack(beud)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", FILLER), 3, "three attacks, three monsters: {}", s.context());
    assert_eq!(s.count(0, "mzone", beud), 1, "{}", s.context());
}
