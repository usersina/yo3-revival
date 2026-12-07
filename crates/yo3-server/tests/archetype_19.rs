//! DM/GX/5D's archetype batch 19 (rows 6904-6939 of engine/added/cards.tsv): Armed Dragon (the Thunder levels, Armed Dragon
//! LV10 White, the Spells and the support), Horus (the four Sons of Horus and the Black Flame Deity) and Gishki (the Mirrors,
//! the Evigishki Ritual Monsters and the Gishki monsters). These are printed cards: anime versions off. Each effect goes
//! through the real core with both seats' client models checked after every step (`duelcheck::scenario`); neither player has
//! a Battle Phase in turn 1, so team 0's attacks wait for turn 3.
//! Covered: the fuzz's flagged cards (Thunder LV3 and LV10, the Sons of Horus and the Deity, Catapult Cannon, Fist Armed
//! Dragon, the Evigishki and the Mirrors, Gishki Diviner and Psychelone: each needing a board or a Ritual Summon the
//! self-play never builds; no duel failed), the signature cards (the Thunder levels, LV10 White, Horus the Black Flame Deity,
//! Levianima, Photomirror and Nekromirror, Zielgigas, Catapult Cannon) and a seeded sample of the rest (Armed Dragon Blitz,
//! Gishki Grimness, Knight Armed Dragon, Gishki Vision, Gishki Mollusk). There are no Tokens.
//! No override. Not coverable: "King's Sarcophagus" is no card of this game (nor a row of this batch), so the Sons of Horus'
//! Special Summon from the Graveyard, Imsety's search for it and the Deity's hand effect (they all need it) stay unplayed;
//! "White Veil" (Armed Dragon LV10 White's search) likewise; Thunder LV3's draw (sent to the GY to activate a Dragon's
//! effect) needs a Dragon whose cost sends it from the field, and none in this game does.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

// The game's own cards.
const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
const DARK_BLADE: u16 = 5581; // Level 4 Warrior, 1800/1500, vanilla
const DARK_HOLE: u16 = 4342;
const RAIGEKI_BREAK: u16 = 5544; // Trap: discard 1 card; target 1 card on the field; destroy it

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// A duel (seed 7, 8000 LP) with team 0's Main Deck `deck` followed by Feral Imps up to 40, team 1's 40 Feral Imps, the
/// Extra Decks given and `spawns` in place. The core shuffles the Decks (the seed fixes it), so a test finds a card it
/// wants in a Deck by what the Deck holds, not by where it lies.
fn duel(deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let main: Vec<u16> = deck.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect();
    let decks = [(&main[..], extra[0]), (&[FILLER; 40][..], extra[1])];
    Some(Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap())
}

/// The usual duel: both Decks of filler.
fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(&[], [&[], &[]], spawns) }

/// Hand-size discards take Feral Imps and no other card, for both players.
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn hand_size(s: &Scenario, team: usize) -> usize {
    s.state()[team]["hand"].as_array().map_or(0, Vec::len)
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn deck_size(s: &Scenario, team: usize) -> i64 {
    s.state()[team]["deck"].as_i64().unwrap()
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn never_possible(s: &mut Scenario, plan: &[yo3_server::duelcheck::scenario::Action], why: &str) {
    let err = s.run(plan).expect_err(why);
    assert!(err.contains("never became possible"), "{why}: {err}");
}

const SWAMP_BATTLEGUARD: u16 = 4018; // Warrior, Level 5, 1800/1500 vanilla
const LAVA_BATTLEGUARD: u16 = 4560; // Warrior, Level 5, 1550/1800 vanilla
const DEEPSEA_WARRIOR: u16 = 4776; // WATER Warrior, Level 5, 1600/1800 vanilla

// ---------------------------------------------------------------------------------------------------------------
// The Armed Dragon Thunder levels
// ---------------------------------------------------------------------------------------------------------------

/// Armed Dragon Thunder LV3: "You can send 1 monster from your hand to the GY; send this card from the field to the GY, and
/// if you do, Special Summon 1 Level 5 or lower "Armed Dragon" monster from your hand or Deck." Feral Imp is the cost, Armed
/// Dragon LV5 comes from the Deck.
#[test]
fn thunder_lv3_trades_itself_for_a_level_5_armed_dragon() {
    let [lv3, lv5] = ["Armed Dragon Thunder LV3", "Armed Dragon LV5"].map(card);
    let Some(mut s) = duel(&[lv5], [&[], &[]], &[mon(0, lv3), hand(0, FILLER)]) else { return };
    keep_hands(&mut s);
    let deck = deck_size(&s, 0);
    s.run(&[Activate(lv3)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", lv3), 1, "Thunder LV3 went to the GY: {}", s.context());
    assert_eq!(s.count(0, "mzone", lv5), 1, "Armed Dragon LV5 came from the Deck: {}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "the hand monster was the cost: {}", s.context());
    assert_eq!(deck_size(&s, 0), deck - 1, "{}", s.context());
    // The Thunder level's second effect (sent to the GY to activate a Dragon's effect: draw 1) has no Dragon that sends it as
    // a cost in this game's cards: not covered.
}

/// Armed Dragon Thunder LV5 sends itself and a hand monster to bring a Level 7 or lower "Armed Dragon" (LV7) from the Deck.
#[test]
fn thunder_lv5_trades_itself_for_a_level_7_armed_dragon() {
    let [lv5, lv7] = ["Armed Dragon Thunder LV5", "Armed Dragon LV7"].map(card);
    let Some(mut s) = duel(&[lv7], [&[], &[]], &[mon(0, lv5), hand(0, FILLER)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(lv5)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", lv5), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", lv7), 1, "Armed Dragon LV7 came from the Deck: {}", s.context());
    assert_eq!(s.attack_of(0, lv7), Some(2800), "{}", s.context());
}

/// Armed Dragon Thunder LV7 brings a Level 10 or lower "Armed Dragon" from the Deck: Armed Dragon Thunder LV10. Summoned by
/// an Armed Dragon's effect it keeps its text: 3000 ATK is past 100 (no destruction by battle) and 1000 (its Quick Effect:
/// once per opponent's turn send 1 card from the hand, target 1 other card on the field and destroy it, then gain 1000 ATK).
#[test]
fn thunder_lv7_brings_thunder_lv10_whose_quick_effect_destroys_a_card() {
    let [lv7, lv10] = ["Armed Dragon Thunder LV7", "Armed Dragon Thunder LV10"].map(card);
    let Some(mut s) = duel(&[lv10], [&[], &[]], &[mon(0, lv7), hand(0, FILLER), mon(1, DARK_BLADE)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(lv7)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", lv10), 1, "Thunder LV10 is on the field: {}", s.context());
    assert_eq!(s.attack_of(0, lv10), Some(3000), "{}", s.context());
    assert_eq!(s.count(0, "grave", lv7), 1, "{}", s.context());
    // The opponent's turn: its Normal Summon gives the Quick Effect a window.
    s.prefer(&[(0, FILLER), (1, DARK_BLADE)]);
    s.run_both([&[EndTurn, Chain(lv10)], &[Summon(FILLER)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", DARK_BLADE), 0, "Dark Blade was destroyed: {}", s.context());
    assert_eq!(s.attack_of(0, lv10), Some(4000), "+1000 for the destruction: {}", s.context());
}

/// Armed Dragon LV10 White: "You can banish "Armed Dragon" monsters from your field and/or GY whose total Levels equal 10;
/// Special Summon this card from your hand, then you can add 1 "White Veil" from your Deck." Thunder LV7 and Thunder LV3 in
/// the Graveyard (3000/2000 stays in hand otherwise): both are banished and the Dragon comes. ("White Veil" is no card of
/// this game, so the search has nothing to find.) With only Level 7 of them it is not offered.
#[test]
fn armed_dragon_lv10_white_banishes_levels_totalling_10() {
    let [white, lv7, lv3] = ["Armed Dragon LV10 White", "Armed Dragon Thunder LV7", "Armed Dragon Thunder LV3"].map(card);
    let Some(mut s) = field(&[hand(0, white), grave(0, lv7), grave(0, lv3)]) else { return };
    s.run(&[Activate(white)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", white), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, white), Some(3000), "{}", s.context());
    assert_eq!((s.count(0, "removed", lv7), s.count(0, "removed", lv3)), (1, 1), "both were banished: {}", s.context());
    let Some(mut s) = field(&[hand(0, white), grave(0, lv7)]) else { return };
    never_possible(&mut s, &[Activate(white)], "7 is not 10");
    clean(&s);
}

/// Armed Dragon Catapult Cannon: Fusion of "VWXYZ-Dragon Catapult Cannon" and "Armed Dragon LV7", summoned from the Extra
/// Deck by banishing both from the field and/or Graveyard (no Polymerization): 3500/3000.
#[test]
fn armed_dragon_catapult_cannon_is_summoned_by_banishing_its_materials() {
    let [cannon, vwxyz, lv7] = ["Armed Dragon Catapult Cannon", "VWXYZ-Dragon Catapult Cannon", "Armed Dragon LV7"].map(card);
    // Both must have been Special Summoned during the Duel: VWXYZ by its own contact summon (XYZ-Dragon Cannon and VW-Tiger
    // Catapult on the field), Armed Dragon LV7 by Thunder LV5's effect, then the Fusion Monster.
    let [xyz, vw, lv5t] = ["XYZ-Dragon Cannon", "VW-Tiger Catapult", "Armed Dragon Thunder LV5"].map(card);
    let spawns = [mon(0, xyz), mon(0, vw), mon(0, lv5t), hand(0, FILLER)];
    let Some(mut s) = duel(&[lv7], [&[vwxyz, cannon], &[]], &spawns) else { return };
    keep_hands(&mut s);
    s.run(&[SpSummon(vwxyz), Activate(lv5t), SpSummon(cannon)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", cannon), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, cannon), Some(3500), "{}", s.context());
    assert_eq!((s.count(0, "removed", vwxyz), s.count(0, "removed", lv7)), (1, 1), "banished, not sent: {}", s.context());
}

/// Feast of the Wild LV5: "Special Summon up to 2 Level 5 Warrior-Type monsters from your hand and/or Graveyard, but their
/// effects are negated, also, for the rest of this turn, they cannot attack." Team 1 (it has a Battle Phase in its first
/// turn) Special Summons Swamp Battleguard from the hand and Lava Battleguard from the Graveyard, and attacks with the
/// Feral Imp it already had: the Warriors may not attack, the Imp may.
#[test]
fn feast_of_the_wild_lv5_summons_two_level_5_warriors_that_cannot_attack() {
    let [feast] = ["Feast of the Wild LV5"].map(card);
    let spawns = [hand(1, feast), hand(1, SWAMP_BATTLEGUARD), grave(1, LAVA_BATTLEGUARD), mon(1, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(1, SWAMP_BATTLEGUARD), (1, LAVA_BATTLEGUARD)]);
    s.prefer_most(true);
    s.run_both([&[EndTurn], &[Activate(feast), Attack(FILLER)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "mzone", SWAMP_BATTLEGUARD), s.count(1, "mzone", LAVA_BATTLEGUARD)), (1, 1), "{}", s.context());
    assert_eq!(s.count(1, "grave", feast), 1, "{}", s.context());
    assert_eq!(s.lp(0), 8000 - 1300, "the Imp attacked directly: {}", s.context());
    // The Warriors alone cannot attack: only Attack(Swamp) is asked and it is refused.
    let spawns = [hand(1, feast), hand(1, SWAMP_BATTLEGUARD)];
    let Some(mut s) = field(&spawns) else { return };
    let err = s.run_both([&[EndTurn], &[Activate(feast), Attack(SWAMP_BATTLEGUARD)]]).expect_err("no attack this turn");
    assert!(err.contains("can't attack") || err.contains("never became possible"), "{err}");
    assert_eq!(s.lp(0), 8000, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Horus
// ---------------------------------------------------------------------------------------------------------------

/// Horus the Black Flame Deity: "If a face-up "Horus" monster you control, except "Horus the Black Flame Deity", leaves the
/// field by an opponent's card effect: You can Special Summon this card from your hand, then you can send all other
/// monsters on the field to the GY." Team 1's Raigeki Break destroys Horus the Black Flame Dragon LV6; the Deity comes
/// from the hand and the Dragon's destroyer's Feral Imp goes to the Graveyard with the rest.
#[test]
fn horus_the_black_flame_deity_answers_a_horus_destroyed_by_an_opponents_card() {
    let [deity, lv6] = ["Horus the Black Flame Deity", "Horus the Black Flame Dragon LV6"].map(card);
    let spawns = [hand(0, deity), mon(0, lv6), set(1, RAIGEKI_BREAK), mon(1, FILLER), hand(1, DARK_BLADE)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, lv6), (1, DARK_BLADE), (0, FILLER), (1, FILLER)]);
    s.run_both([&[Chain(deity)], &[Activate(RAIGEKI_BREAK)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", deity), 1, "the Deity came: {}", s.context());
    assert_eq!(s.count(0, "grave", lv6), 1, "{}", s.context());
    assert_eq!(s.count(1, "mzone", FILLER), 0, "all other monsters went to the Graveyard: {}", s.context());
    assert_eq!(s.count(1, "grave", FILLER), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Gishki
// ---------------------------------------------------------------------------------------------------------------

/// Gishki Photomirror: "This card can be used to Ritual Summon any "Gishki" Ritual Monster. You must also pay Life Points
/// equal to the Level of the Ritual Summoned monster x 500 (when this card resolves)." Evigishki Levianima (Level 8) from
/// the hand costs 4000 and no monster to Tribute.
#[test]
fn gishki_photomirror_ritual_summons_for_500_life_points_a_level() {
    let [mirror, levianima] = ["Gishki Photomirror", "Evigishki Levianima"].map(card);
    let Some(mut s) = field(&[hand(0, mirror), hand(0, levianima)]) else { return };
    s.run(&[Activate(mirror)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", levianima), 1, "{}", s.context());
    assert_eq!(s.lp(0), 8000 - 4000, "8 x 500: {}", s.context());
    assert_eq!(s.count(0, "grave", mirror), 1, "{}", s.context());
}

/// Gishki Nekromirror: "Ritual Summon any "Gishki" Ritual Monster. You must also Tribute monsters from your hand or field,
/// whose total Levels exactly equal the Level of the Ritual Monster you Ritual Summon, OR Tribute 1 face-up monster your
/// opponent controls. If you Ritual Summon using this card, you lose LP equal to the original ATK of the Ritual Summoned
/// monster." Evigishki Gustkraken (Level 6, 2400 ATK): the opponent's Dark Blade is the Tribute (it goes to the Graveyard)
/// and 2400 LP are lost.
#[test]
fn gishki_nekromirror_tributes_an_opponents_monster_and_costs_the_original_atk() {
    let [mirror, gustkraken] = ["Gishki Nekromirror", "Evigishki Gustkraken"].map(card);
    let Some(mut s) = field(&[hand(0, mirror), hand(0, gustkraken), mon(1, DARK_BLADE)]) else { return };
    s.prefer(&[(1, DARK_BLADE)]);
    s.run(&[Activate(mirror)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gustkraken), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", DARK_BLADE), 1, "the opponent's monster was the Tribute: {}", s.context());
    assert_eq!(s.lp(0), 8000 - 2400, "{}", s.context());
}

/// Evigishki Neremanas: "If this card is Ritual Summoned: You can target 1 WATER monster in your GY; Special Summon it."
/// Summoned with Photomirror (Level 10: 5000 LP), it brings Deepsea Warrior from the Graveyard.
#[test]
fn evigishki_neremanas_brings_back_a_water_monster_when_ritual_summoned() {
    let [mirror, neremanas] = ["Gishki Photomirror", "Evigishki Neremanas"].map(card);
    let Some(mut s) = field(&[hand(0, mirror), hand(0, neremanas), grave(0, DEEPSEA_WARRIOR)]) else { return };
    s.prefer(&[(0, DEEPSEA_WARRIOR)]);
    s.run(&[Activate(mirror), Chain(neremanas)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", neremanas), 1, "{}", s.context());
    assert_eq!(s.lp(0), 8000 - 5000, "{}", s.context());
    assert_eq!(s.count(0, "mzone", DEEPSEA_WARRIOR), 1, "the WATER monster came back: {}", s.context());
}

/// Evigishki Levianima: "When this card declares an attack: Draw 1 card, and if you do, reveal it..." Its attack (turn 3)
/// draws a card (the turn's draw is one, the attack's another).
#[test]
fn evigishki_levianima_draws_when_it_attacks() {
    let levianima = card("Evigishki Levianima");
    let Some(mut s) = field(&[mon(0, levianima)]) else { return };
    s.run_both([&[EndTurn, EndTurn, Attack(levianima)], &[EndTurn]]).unwrap();
    clean(&s);
    let after_attack = hand_size(&s, 0);
    let Some(mut s2) = field(&[mon(0, FILLER)]) else { return };
    s2.run_both([&[EndTurn, EndTurn, Attack(FILLER)], &[EndTurn]]).unwrap();
    assert_eq!(after_attack, hand_size(&s2, 0) + 1, "one more card than an attack of a vanilla monster: {}", s.context());
}

/// Gishki Zielgigas: "Once per turn: You can pay 1000 Life Points; draw 1 card, and if you do, reveal it, then, if it was a
/// "Gishki" monster, shuffle 1 card from the field into the Deck."
#[test]
fn gishki_zielgigas_pays_1000_to_draw() {
    let zielgigas = card("Gishki Zielgigas");
    let Some(mut s) = field(&[mon(0, zielgigas)]) else { return };
    let hand = hand_size(&s, 0);
    s.run(&[Activate(zielgigas)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 7000, "{}", s.context());
    assert_eq!(hand_size(&s, 0), hand + 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Sons of Horus (their Summon from the GY needs "King's Sarcophagus", which this game has no card for)
// ---------------------------------------------------------------------------------------------------------------

/// Duamutef, Blessing of Horus: "Gains 1200 ATK/DEF for each "Horus" monster you control. If another card(s) you control
/// leaves the field by an opponent's card effect, while this card is in your Monster Zone: You can draw cards equal to the
/// number of monsters with different names in your Main Monster Zone." With Horus the Black Flame Dragon LV6 it has 2 x 1200
/// (the two Horus monsters count, itself too); Team 1's Raigeki Break destroys the LV6, and one different name is left: one
/// card is drawn.
#[test]
fn duamutef_gains_atk_for_each_horus_and_draws_when_another_card_leaves() {
    let [duamutef, lv6] = ["Duamutef, Blessing of Horus", "Horus the Black Flame Dragon LV6"].map(card);
    let spawns = [mon(0, duamutef), mon(0, lv6), set(1, RAIGEKI_BREAK)];
    let Some(mut s) = field(&spawns) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, lv6), (1, FILLER), (0, FILLER)]);
    assert_eq!(s.attack_of(0, duamutef), Some(2400), "{}", s.context());
    let hand = hand_size(&s, 0);
    s.run_both([&[Chain(duamutef)], &[Activate(RAIGEKI_BREAK)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", lv6), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, duamutef), Some(1200), "only itself is a Horus monster now: {}", s.context());
    assert!(hand_size(&s, 0) > hand, "a card was drawn: {} -> {}\n{}", hand, hand_size(&s, 0), s.context());
}

/// Hapi, Guidance of Horus: "If another card(s) you control leaves the field by an opponent's card effect, while this card is
/// in your Monster Zone: You can target 2 cards that are banished and/or in the GYs; either add both to the hand or shuffle
/// both into the Deck." Two cards in the Graveyards (Warwolf in the opponent's, Dark Magician in banishment) go to the hand.
#[test]
fn hapi_adds_two_cards_from_the_graveyards_or_banishment_to_the_hand() {
    let [hapi, lv6] = ["Hapi, Guidance of Horus", "Horus the Black Flame Dragon LV6"].map(card);
    let spawns = [mon(0, hapi), mon(0, lv6), set(1, RAIGEKI_BREAK), grave(1, WARWOLF), banished(1, DARK_MAGICIAN)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, lv6), (1, WARWOLF), (1, DARK_MAGICIAN), (1, FILLER), (0, FILLER)]);
    s.choose_options(&[0]);
    s.prefer_most(true);
    s.run_both([&[Chain(hapi)], &[Activate(RAIGEKI_BREAK)]]).unwrap();
    clean(&s);
    let got = [WARWOLF, DARK_MAGICIAN, lv6].iter().map(|&c| s.count(0, "hand", c) + s.count(1, "hand", c)).sum::<usize>();
    assert_eq!(got, 2, "two of the three cards in the Graveyards and banishment were added to a hand: {}", s.context());
}

/// Imsety, Glory of Horus: "If another card(s) you control leaves the field by an opponent's card effect, while this card is
/// in your Monster Zone: You can send 1 card on the field to the GY." Raigeki Break destroys the LV6, then Imsety sends the
/// opponent's Dark Blade to the Graveyard. (Its other effect searches "King's Sarcophagus": no such card in this game.)
#[test]
fn imsety_sends_a_card_when_another_leaves_the_field() {
    let [imsety, lv6] = ["Imsety, Glory of Horus", "Horus the Black Flame Dragon LV6"].map(card);
    let spawns = [mon(0, imsety), mon(0, lv6), set(1, RAIGEKI_BREAK), mon(1, DARK_BLADE)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, lv6), (1, DARK_BLADE), (1, FILLER), (0, FILLER)]);
    s.run_both([&[Chain(imsety)], &[Activate(RAIGEKI_BREAK)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", lv6), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", DARK_BLADE), 1, "Imsety sent the opponent's monster: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Armed Dragon's other cards
// ---------------------------------------------------------------------------------------------------------------

/// Fist Armed Dragon: "You can discard 1 card, then target 1 monster on the field with 2400 or less ATK; destroy it, then if
/// you destroyed a monster you control, you can Special Summon 1 Dragon monster from your hand or Deck, whose original Level
/// is 2 higher than that monster's." Armed Dragon LV3 (Level 3) is destroyed and Armed Dragon LV5 comes from the Deck; with
/// the opponent's Dark Blade as the target nothing is summoned.
#[test]
fn fist_armed_dragon_destroys_a_monster_and_may_summon_a_dragon_2_levels_higher() {
    let [fist, lv3, lv5] = ["Fist Armed Dragon", "Armed Dragon LV3", "Armed Dragon LV5"].map(card);
    let Some(mut s) = duel(&[lv5], [&[], &[]], &[mon(0, fist), mon(0, lv3), hand(0, FILLER)]) else { return };
    s.prefer(&[(0, lv3), (0, FILLER)]);
    s.run(&[Activate(fist)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", lv3), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", lv5), 1, "Level 3 + 2: {}", s.context());
    let Some(mut s) = duel(&[lv5], [&[], &[]], &[mon(0, fist), mon(1, DARK_BLADE), hand(0, FILLER)]) else { return };
    s.prefer(&[(1, DARK_BLADE), (0, FILLER)]);
    s.run(&[Activate(fist)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_BLADE), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", lv5), 0, "no monster of ours was destroyed: {}", s.context());
}

/// Fist Armed Dragon: "If this card is in your GY: You can target 1 Dragon monster you control; destroy it, and if you do,
/// Special Summon this card."
#[test]
fn fist_armed_dragon_returns_from_the_graveyard_destroying_a_dragon() {
    let [fist, lv3] = ["Fist Armed Dragon", "Armed Dragon LV3"].map(card);
    let Some(mut s) = field(&[grave(0, fist), mon(0, lv3)]) else { return };
    s.run(&[Activate(fist)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", fist), s.count(0, "grave", lv3)), (1, 1), "{}", s.context());
}

/// Armed Dragon Blitz: "Target 1 "Armed Dragon" monster you control; take 1 monster with the same name from your Deck or GY,
/// and either add it to your hand or Special Summon it, ignoring its Summoning conditions, but it cannot attack directly."
/// Another Armed Dragon LV5 from the Deck joins the one on the field (or the hand).
#[test]
fn armed_dragon_blitz_takes_a_copy_from_the_deck() {
    let [blitz, lv5] = ["Armed Dragon Blitz", "Armed Dragon LV5"].map(card);
    let Some(mut s) = duel(&[lv5], [&[], &[]], &[hand(0, blitz), mon(0, lv5)]) else { return };
    let deck = deck_size(&s, 0);
    s.run(&[Activate(blitz)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", blitz), 1, "{}", s.context());
    assert_eq!(deck_size(&s, 0), deck - 1, "a copy left the Deck: {}", s.context());
    assert_eq!(s.count(0, "mzone", lv5) + s.count(0, "hand", lv5), 2, "{}", s.context());
}

/// Knight Armed Dragon, the Armored Knight Dragon: "If you Special Summon a Level 5 or higher Dragon monster(s): You can
/// Special Summon this card from your hand." Thunder LV5's effect brings Armed Dragon LV7, then the Knight comes (Level 3,
/// 1400/1900).
#[test]
fn knight_armed_dragon_follows_the_summon_of_a_level_5_or_higher_dragon() {
    let [knight, lv5t, lv7] = ["Knight Armed Dragon, the Armored Knight Dragon", "Armed Dragon Thunder LV5", "Armed Dragon LV7"].map(card);
    let Some(mut s) = duel(&[lv7], [&[], &[]], &[hand(0, knight), mon(0, lv5t), hand(0, FILLER)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(lv5t), Chain(knight)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", lv7), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", knight), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, knight), Some(1400), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Gishki's other cards
// ---------------------------------------------------------------------------------------------------------------

/// Evigishki Gustkraken: "When this card is Ritual Summoned: Look at up to 2 random cards in your opponent's hand, then
/// shuffle 1 of them into the Deck." Ritual Summoned with Photomirror (Level 6: 3000 LP): the opponent's hand is one card
/// smaller and its Deck one larger.
#[test]
fn evigishki_gustkraken_shuffles_a_card_of_the_opponents_hand_into_the_deck() {
    let [mirror, gustkraken] = ["Gishki Photomirror", "Evigishki Gustkraken"].map(card);
    let Some(mut s) = field(&[hand(0, mirror), hand(0, gustkraken)]) else { return };
    let (h, d) = (hand_size(&s, 1), deck_size(&s, 1));
    s.run(&[Activate(mirror)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gustkraken), 1, "{}", s.context());
    assert_eq!(s.lp(0), 8000 - 3000, "{}", s.context());
    assert_eq!((hand_size(&s, 1), deck_size(&s, 1)), (h - 1, d + 1), "{}", s.context());
}

/// Gishki Diviner: "Once per turn: You can declare 1 card name; reveal the top card of your Deck, and if it is the declared
/// card, add it to your hand. Otherwise, return it to the top of the Deck." The Deck is all Feral Imps: declaring Feral Imp
/// takes the top card into the hand.
#[test]
fn gishki_diviner_adds_the_top_card_when_the_declaration_is_right() {
    let diviner = card("Gishki Diviner");
    let Some(mut s) = field(&[mon(0, diviner)]) else { return };
    s.declare_card(Some(FILLER));
    let (h, d) = (hand_size(&s, 0), deck_size(&s, 0));
    s.run(&[Activate(diviner)]).unwrap();
    clean(&s);
    assert_eq!((hand_size(&s, 0), deck_size(&s, 0)), (h + 1, d - 1), "{}", s.context());
}

/// Gishki Psychelone: "Once per turn: You can declare 1 Monster Type and Attribute; look at 1 random card in your opponent's
/// hand, and if it is a monster of the declared Type and Attribute, shuffle it into the Deck. Otherwise, return it to the
/// hand." On the field (Level 4, 2150/1650) it asks: the opponent's hand never grows, and it loses a card when the
/// declaration was Fiend/DARK (its Feral Imps).
#[test]
fn gishki_psychelone_looks_at_a_card_of_the_opponents_hand() {
    let psychelone = card("Gishki Psychelone");
    let Some(mut s) = field(&[mon(0, psychelone)]) else { return };
    let (h, d) = (hand_size(&s, 1), deck_size(&s, 1));
    s.run(&[Activate(psychelone)]).unwrap();
    clean(&s);
    let (h2, d2) = (hand_size(&s, 1), deck_size(&s, 1));
    assert!((h2, d2) == (h, d) || (h2, d2) == (h - 1, d + 1), "{} {} -> {} {}\n{}", h, d, h2, d2, s.context());
}

/// Gishki Grimness: "If this card is Normal or Special Summoned: You can Special Summon 1 "Gishki" monster from your Deck,
/// except "Gishki Grimness", also you can only declare attacks with Ritual Monsters until the end of this turn."
#[test]
fn gishki_grimness_summons_a_gishki_monster_from_the_deck() {
    let [grimness, mollusk] = ["Gishki Grimness", "Gishki Mollusk"].map(card);
    let Some(mut s) = duel(&[mollusk], [&[], &[]], &[hand(0, grimness)]) else { return };
    s.run(&[Summon(grimness), Chain(grimness)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", grimness), s.count(0, "mzone", mollusk)), (1, 1), "{}", s.context());
}

/// Gishki Vision: "You can discard this card; add 1 "Gishki" Ritual Monster from your Deck to your hand."
#[test]
fn gishki_vision_discards_itself_to_search_a_ritual_monster() {
    let [vision, levianima] = ["Gishki Vision", "Evigishki Levianima"].map(card);
    let Some(mut s) = duel(&[levianima], [&[], &[]], &[hand(0, vision)]) else { return };
    s.run(&[Activate(vision)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", vision), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", levianima), 1, "{}", s.context());
}

/// Gishki Mollusk: "When this card is sent to the Graveyard by a card effect: Look at the top 3 cards of your Deck, then
/// return them all to the top or to the bottom of the Deck, in any order." Dark Hole sends it; the Deck keeps its size.
#[test]
fn gishki_mollusk_looks_at_three_cards_when_destroyed_by_an_effect() {
    let [mollusk] = ["Gishki Mollusk"].map(card);
    let Some(mut s) = field(&[mon(0, mollusk), hand(1, DARK_HOLE)]) else { return };
    let d = deck_size(&s, 0);
    s.run_both([&[EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", mollusk), 1, "{}", s.context());
    assert_eq!(deck_size(&s, 0), d, "{}", s.context());
}
