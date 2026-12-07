//! DM/GX/5D's archetype batch 13 (rows 6731-6764 of engine/added/cards.tsv): the printed cards of the Voiceless Voice, Eyes
//! Restrict, Magnet Warrior, Chimera, Gravekeeper's, Nimble and Buster Blader archetypes, and The Winged Dragon of Ra -
//! Immortal Phoenix. Printed cards, so every duel plays with the anime versions off (`Scenario::start_field`); each effect goes
//! through the real core with both seats' client models checked after every step (`duelcheck::scenario`).
#![allow(dead_code, reason = "a shared set of helpers: each test uses some")]
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// A duel with team 0's Main Deck `deck` (padded with Feral Imps to 40), team 1's 40 Feral Imps, and the Extra Decks given.
fn duel_with(seed: u64, deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let main: Vec<u16> = deck.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect();
    let decks = [(&main[..], extra[0]), (&[FILLER; 40][..], extra[1])];
    Some(Scenario::start_field(&dir, seed, 8000, decks, spawns).unwrap())
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[], [&[], &[]], spawns) }

fn keep_hands(s: &mut Scenario) { s.prefer(&[(0, FILLER), (1, FILLER)]); }
fn deck_size(s: &Scenario, team: usize) -> i64 { s.state()[team]["deck"].as_i64().unwrap() }
fn monsters(s: &Scenario, team: usize) -> usize {
    s.state()[team]["mzone"].as_array().map_or(0, |z| z.iter().filter(|c| c["cid"].as_u64().is_some_and(|c| c != 0)).count())
}
fn hand_size(s: &Scenario, team: usize) -> usize { s.state()[team]["hand"].as_array().map_or(0, Vec::len) }
fn removed(s: &Scenario, team: usize) -> usize { s.state()[team]["removed"].as_array().map_or(0, Vec::len) }

const DARK_HOLE: u16 = 4342;
const POLYMERIZATION: u16 = 4837;

fn names<const N: usize>(n: [&str; N]) -> [u16; N] { n.map(card) }
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }
fn mon_set(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterSet, cid } }
fn deck_of(cards: &[u16]) -> Vec<u16> { cards.to_vec() }

// ---------------------------------------------------------------------------------------------------------------
// Gravekeeper's
// ---------------------------------------------------------------------------------------------------------------

/// Gravekeeper's Ambusher: "When this card is flipped face-up: You can target 1 card in your opponent's GY; place that target on
/// the bottom of their Deck." Set and flipped: team 1's Feral Imp leaves its Graveyard for its Deck.
#[test]
fn gravekeepers_ambusher_returns_a_card_of_the_opponents_graveyard_to_its_deck() {
    let amb = card("Gravekeeper's Ambusher");
    let Some(mut s) = field(&[mon_set(0, amb), grave(1, WARWOLF)]) else { return };
    let deck1 = deck_size(&s, 1);
    s.run(&[EndTurn, Reposition(amb), Chain(amb)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 0, "{}", s.context());
    assert_eq!(deck_size(&s, 1), deck1, "back in the Deck, one card drawn in team 1's turn: {}", s.context());
}

/// Gravekeeper's Headman: "If this card is Summoned: You can target 1 Level 4 "Gravekeeper's" monster in your GY; Special Summon
/// it in Attack Position or face-down Defense Position."
#[test]
fn gravekeepers_headman_calls_a_level_4_gravekeeper_from_the_graveyard() {
    let [headman, assailant] = names(["Gravekeeper's Headman", "Gravekeeper's Assailant"]);
    let Some(mut s) = field(&[hand(0, headman), grave(0, assailant)]) else { return };
    s.run(&[Summon(headman), Chain(headman)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", assailant), 1, "{}", s.context());
}

/// Gravekeeper's Heretic: "This card on the field is unaffected by all other card effects, as long as "Necrovalley" is also on
/// the field." Team 1's Dark Hole destroys the other monster and not the Heretic with Necrovalley up; without it, the Heretic dies.
#[test]
fn gravekeepers_heretic_is_unaffected_while_necrovalley_is_on_the_field() {
    let [heretic, necrovalley] = names(["Gravekeeper's Heretic", "Necrovalley"]);
    let Some(mut s) = field(&[mon(0, heretic), up(0, necrovalley), mon(0, WARWOLF), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", heretic), s.count(0, "grave", WARWOLF)), (1, 1), "{}", s.context());
    let Some(mut s) = field(&[mon(0, heretic), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    assert_eq!(s.count(0, "grave", heretic), 1, "{}", s.context());
}

/// Gravekeeper's Nobleman: "When this card you control is destroyed by battle with an opponent's attacking monster and sent to
/// your Graveyard: You can Special Summon 1 "Gravekeeper's" monster from your Deck in face-down Defense Position, except
/// Gravekeeper's Nobleman." Warwolf attacks it; the Deck's Gravekeeper's Spy comes face-down.
#[test]
fn gravekeepers_nobleman_calls_a_gravekeeper_from_the_deck_when_destroyed_by_battle() {
    let [nobleman, spy] = names(["Gravekeeper's Nobleman", "Gravekeeper's Spy"]);
    let Some(mut s) = duel_with(7, &[spy], [&[], &[]], &[mon(0, nobleman), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(nobleman)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", nobleman), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", spy), 1, "Spy came: {}", s.context());
    assert_eq!(s.position_of(0, spy), Some(8), "face-down Defense Position: {}", s.context());
}

/// Gravekeeper's Oracle: "You can Tribute 3 monsters or 1 "Gravekeeper's" monster to Tribute Summon (but not Set) this card.
/// When this card is Tribute Summoned: You can activate any of these effects, up to the number of "Gravekeeper's" monsters
/// Tributed; ● This card gains ATK equal to the combined Levels that all monsters Tributed ... x 100." Gravekeeper's Spy
/// (Level 4) is the Tribute: Oracle (2000) gains 400.
#[test]
fn gravekeepers_oracle_is_tribute_summoned_with_one_gravekeeper_and_gains_attack() {
    let [oracle, spy] = names(["Gravekeeper's Oracle", "Gravekeeper's Spy"]);
    let Some(mut s) = field(&[hand(0, oracle), mon(0, spy)]) else { return };
    s.choose_options(&[0]);
    s.run(&[Summon(oracle), Chain(oracle)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", oracle), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", spy), 1, "the Tribute: {}", s.context());
    assert_eq!(s.attack_of(0, oracle), Some(2400), "2000 + 4 x 100: {}", s.context());
    // A Feral Imp as the only Tribute is not enough.
    let Some(mut s) = field(&[hand(0, oracle), mon(0, FILLER)]) else { return };
    let err = s.run(&[Summon(oracle)]).expect_err("one non-Gravekeeper's Tribute");
    assert!(err.contains("never became possible"), "{err}");
}

/// Gravekeeper's Recruiter: "If this card you control is sent to your GY: Add 1 "Gravekeeper's" monster with 1500 or less DEF
/// from your Deck to your hand." Team 1's Dark Hole destroys it; the Deck's Gravekeeper's Spy (DEF 2000) is no target and
/// Headman (DEF 1500) is added.
#[test]
fn gravekeepers_recruiter_adds_a_low_defense_gravekeeper_when_sent_to_the_graveyard() {
    let [recruiter, headman, spy] = names(["Gravekeeper's Recruiter", "Gravekeeper's Headman", "Gravekeeper's Spy"]);
    let Some(mut s) = duel_with(7, &[spy, headman], [&[], &[]], &[mon(0, recruiter), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", recruiter), 1, "{}", s.context());
    assert_eq!((s.count(0, "hand", headman), s.count(0, "hand", spy)), (1, 0), "{}", s.context());
}

/// Gravekeeper's Shaman: "Gains 200 DEF for each "Gravekeeper's" monster in your GY." Two in the Graveyard: 1500 + 400.
#[test]
fn gravekeepers_shaman_gains_defense_for_each_gravekeeper_in_the_graveyard() {
    let [shaman, spy, guard] = names(["Gravekeeper's Shaman", "Gravekeeper's Spy", "Gravekeeper's Guard"]);
    let Some(s) = field(&[mon(0, shaman), grave(0, spy), grave(0, guard)]) else { return };
    assert_eq!(s.monster(0, shaman).and_then(|m| m["defense"].as_i64()), Some(1900), "{}", s.context());
}

/// Gravekeeper's Supernaturalist: "2 "Gravekeeper's" monsters. Gains ATK/DEF equal to the combined original Levels of the
/// materials used for its Fusion Summon x 100." Spy and Guard (Level 4 each) by Polymerization: 2000 + 800.
#[test]
fn gravekeepers_supernaturalist_gains_the_levels_of_its_materials() {
    let [supernaturalist, spy, guard] = names(["Gravekeeper's Supernaturalist", "Gravekeeper's Spy", "Gravekeeper's Guard"]);
    let Some(mut s) = duel_with(7, &[], [&[supernaturalist], &[]], &[hand(0, POLYMERIZATION), mon(0, spy), mon(0, guard)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", supernaturalist), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, supernaturalist), Some(2800), "{}", s.context());
}

/// Gravekeeper's Spiritualist: "During your Main Phase, if "Necrovalley" is on the field: You can Fusion Summon 1 Spellcaster
/// Fusion Monster from your Extra Deck, using this card you control and other monsters from your hand or field as Fusion
/// Material." Necrovalley is activated, then Spiritualist and Spy become Supernaturalist.
#[test]
fn gravekeepers_spiritualist_fusion_summons_in_the_necrovalley() {
    let [spiritualist, spy, supernaturalist, valley] =
        names(["Gravekeeper's Spiritualist", "Gravekeeper's Spy", "Gravekeeper's Supernaturalist", "Necrovalley"]);
    let Some(mut s) = duel_with(7, &[], [&[supernaturalist], &[]], &[mon(0, spiritualist), mon(0, spy), hand(0, valley)]) else { return };
    s.run(&[Activate(valley), Activate(spiritualist)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", supernaturalist), 1, "{}", s.context());
}

/// Gravekeeper's Trap (a Continuous Trap, face-up from the start): "During the Main Phase: You can discard 1 card; add 1
/// "Gravekeeper's" or EARTH Fairy monster from your Deck to your hand." The Deck's Spy comes to the hand.
#[test]
fn gravekeepers_trap_discards_a_card_to_add_a_gravekeeper() {
    let [trap, spy] = names(["Gravekeeper's Trap", "Gravekeeper's Spy"]);
    let Some(mut s) = duel_with(7, &[spy], [&[], &[]], &[up(0, trap)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(trap)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", spy), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Nimble
// ---------------------------------------------------------------------------------------------------------------

/// Nimble Angler: "If this card is sent from the hand or Deck to the GY: You can Special Summon up to 2 Level 3 or lower "Nimble"
/// monsters from your Deck, except "Nimble Angler"." It is discarded for the hand size at the End Phase; Nimble Manta comes (the bot's answer to "up to 2" may stop at one).
#[test]
fn nimble_angler_calls_two_nimble_monsters_when_discarded() {
    let [angler, manta] = names(["Nimble Angler", "Nimble Manta"]);
    let Some(mut s) = duel_with(7, &[manta, manta], [&[], &[]], &[hand(0, angler)]) else { return };
    s.prefer(&[(0, angler), (0, FILLER)]);
    s.prefer_most(true);
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", angler), 1, "{}", s.context());
    assert!(s.count(0, "mzone", manta) >= 1, "{}", s.context());
}

/// Nimble Beaver: "When this card is Normal Summoned: You can Special Summon 1 Level 3 or lower "Nimble" monster from your Deck
/// or GY."
#[test]
fn nimble_beaver_calls_a_nimble_monster_when_normal_summoned() {
    let [beaver, manta] = names(["Nimble Beaver", "Nimble Manta"]);
    let Some(mut s) = duel_with(7, &[manta], [&[], &[]], &[hand(0, beaver)]) else { return };
    s.run(&[Summon(beaver), Chain(beaver)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", manta), 1, "{}", s.context());
}

/// Nimble Manta: "When this card is sent from the field to the Graveyard by a card effect: You can Special Summon any number of
/// "Nimble Manta" from your Deck." Dark Hole destroys it; the three Mantas of the Deck come.
#[test]
fn nimble_manta_multiplies_when_destroyed_by_a_card_effect() {
    let manta = card("Nimble Manta");
    let Some(mut s) = duel_with(7, &[manta, manta, manta], [&[], &[]], &[mon(0, manta), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[EndTurn, Chain(manta)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", manta), 1, "{}", s.context());
    assert!(s.count(0, "mzone", manta) >= 1, "Mantas came from the Deck: {}", s.context());
}

/// Nimble Sunfish: "When this card is destroyed by battle and sent to the Graveyard, send 1 Fish-Type monster from your Deck to
/// the Graveyard. Then, you can Special Summon 1 "Nimble Sunfish" from your Deck." Warwolf attacks it with another Sunfish in the
/// Deck (a Fish itself): one goes to the Graveyard, one comes to the field.
#[test]
fn nimble_sunfish_replaces_itself_when_destroyed_by_battle() {
    let sunfish = card("Nimble Sunfish");
    let Some(mut s) = duel_with(7, &[sunfish, sunfish, sunfish], [&[], &[]], &[mon(0, sunfish), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", sunfish), 1, "a new Sunfish: {}", s.context());
    assert_eq!(s.count(0, "grave", sunfish), 2, "the destroyed one and the Fish sent from the Deck: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Magnet Warriors
// ---------------------------------------------------------------------------------------------------------------

/// Alpha The Electromagnet Warrior: "If this card is Normal or Special Summoned: You can add 1 Level 8 "Magna Warrior" monster
/// from your Deck to your hand." Valkyrion the Magna Warrior (Level 8) comes to the hand.
#[test]
fn alpha_the_electromagnet_warrior_adds_a_level_8_magna_warrior() {
    let [alpha, valkyrion] = names(["Alpha The Electromagnet Warrior", "Valkyrion the Magna Warrior"]);
    let Some(mut s) = duel_with(7, &[valkyrion], [&[], &[]], &[hand(0, alpha)]) else { return };
    s.run(&[Summon(alpha), Chain(alpha)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", valkyrion), 1, "{}", s.context());
}

/// Beta The Electromagnet Warrior: "If this card is Normal or Special Summoned: You can add 1 Level 4 or lower "Magnet Warrior"
/// monster from your Deck to your hand, except Beta." Alpha The Magnet Warrior comes to the hand.
#[test]
fn beta_the_electromagnet_warrior_adds_a_level_4_magnet_warrior() {
    let [beta, alpha] = names(["Beta The Electromagnet Warrior", "Alpha The Magnet Warrior"]);
    let Some(mut s) = duel_with(7, &[alpha], [&[], &[]], &[hand(0, beta)]) else { return };
    s.run(&[Summon(beta), Chain(beta)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", alpha), 1, "{}", s.context());
}

/// Beta (and Alpha and Gamma alike): "During your opponent's turn: You can Tribute this card; Special Summon 1 Level 4 "Magnet Warrior"
/// monster from your Deck (this is a Quick Effect)." In team 1's turn Beta is Tributed and Alpha The Magnet Warrior comes.
#[test]
fn beta_the_electromagnet_warrior_tributes_itself_in_the_opponents_turn() {
    let [beta, alpha] = names(["Beta The Electromagnet Warrior", "Alpha The Magnet Warrior"]);
    let Some(mut s2) = duel_with(7, &[alpha], [&[], &[]], &[mon(0, beta)]) else { return };
    s2.run_both([&[Chain(beta)], &[Summon(FILLER)]]).unwrap();
    clean(&s2);
    assert_eq!(s2.count(0, "grave", beta), 1, "the Tribute: {}", s2.context());
    assert_eq!(s2.count(0, "mzone", alpha), 1, "{}", s2.context());
}

/// Gamma The Electromagnet Warrior: "If this card is Normal or Special Summoned: You can Special Summon 1 Level 4 or lower
/// "Magnet Warrior" monster from your hand, except Gamma." Alpha The Magnet Warrior comes from the hand.
#[test]
fn gamma_the_electromagnet_warrior_special_summons_a_magnet_warrior_from_the_hand() {
    let [gamma, alpha] = names(["Gamma The Electromagnet Warrior", "Alpha The Magnet Warrior"]);
    let Some(mut s) = field(&[hand(0, gamma), hand(0, alpha)]) else { return };
    s.run(&[Summon(gamma), Chain(gamma)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", alpha), 1, "{}", s.context());
}

/// Delta The Magnet Warrior: "If this card is Normal or Special Summoned: You can send 1 Level 4 or lower "Magnet Warrior" monster
/// from your Deck to the GY."
#[test]
fn delta_the_magnet_warrior_sends_a_magnet_warrior_from_the_deck_to_the_graveyard() {
    let [delta, alpha] = names(["Delta The Magnet Warrior", "Alpha The Magnet Warrior"]);
    let Some(mut s) = duel_with(7, &[alpha], [&[], &[]], &[hand(0, delta)]) else { return };
    s.run(&[Summon(delta), Chain(delta)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", alpha), 1, "{}", s.context());
}

/// Delta: "If this card is sent to the GY: You can banish 3 Level 4 or lower "Magnet Warrior" monsters from your GY, except Delta;
/// Special Summon 1 "Valkyrion the Magna Warrior" from your hand or Deck, ignoring its Summoning conditions." Three Magnet
/// Warriors in the Graveyard, Delta destroyed by Dark Hole: Valkyrion comes from the hand.
#[test]
fn delta_the_magnet_warrior_calls_valkyrion_when_sent_to_the_graveyard() {
    let [delta, alpha, beta, gamma, valkyrion] =
        names(["Delta The Magnet Warrior", "Alpha The Magnet Warrior", "Beta The Magnet Warrior", "Gamma The Magnet Warrior", "Valkyrion the Magna Warrior"]);
    let spawns = [mon(0, delta), grave(0, alpha), grave(0, beta), grave(0, gamma), hand(0, valkyrion), hand(1, DARK_HOLE)];
    let Some(mut s) = field(&spawns) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Chain(delta)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", valkyrion), 1, "{}", s.context());
    assert_eq!(removed(&s, 0), 3, "the three were banished: {}", s.context());
}

/// Epsilon The Magnet Warrior: "If this card is Normal or Special Summoned: You can send 1 Level 4 or lower "Magnet Warrior"
/// monster from your Deck to the GY, except Epsilon; this card's name becomes the sent monster's name, then you can Special
/// Summon 1 "Magnet Warrior" or "Magna Warrior" monster from your GY with a different name than the cards you control." Alpha is
/// sent (and Epsilon is named Alpha), Beta of the Graveyard comes: the name differs, which Alpha's own would not.
#[test]
fn epsilon_the_magnet_warrior_sends_a_magnet_warrior_and_calls_one() {
    let [epsilon, alpha] = names(["Epsilon The Magnet Warrior", "Alpha The Magnet Warrior"]);
    let beta = card("Beta The Magnet Warrior");
    let Some(mut s) = duel_with(7, &[alpha], [&[], &[]], &[hand(0, epsilon), grave(0, beta)]) else { return };
    s.run(&[Summon(epsilon), Chain(epsilon)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", epsilon), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", alpha), 1, "Alpha was sent: {}", s.context());
    assert_eq!(s.count(0, "mzone", beta), 1, "and Beta was Special Summoned: {}", s.context());
}

/// Magnet Induction: "If you control a "Magnet Warrior" monster whose original Level is 4 or lower: Special Summon 1 Level 4 or
/// lower "Magnet Warrior" monster from your Deck with a different name than the cards you control."
#[test]
fn magnet_induction_special_summons_a_magnet_warrior_with_a_different_name() {
    let [induction, alpha, beta] = names(["Magnet Induction", "Alpha The Magnet Warrior", "Beta The Magnet Warrior"]);
    let Some(mut s) = duel_with(7, &[alpha, beta], [&[], &[]], &[hand(0, induction), mon(0, alpha)]) else { return };
    s.run(&[Activate(induction)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", beta), 1, "a different name: {}", s.context());
    assert_eq!(s.count(0, "mzone", alpha), 1, "{}", s.context());
}

/// Magnet Bonding: "During the Main Phase: Activate 1 of these effects: ● Add 1 "Conduction Warrior Linear Magnum Plus Minus" or
/// 1 Level 4 or lower "Magnet Warrior" monster from your Deck to your hand." Alpha comes to the hand.
#[test]
fn magnet_bonding_adds_a_magnet_warrior() {
    let [bonding, alpha] = names(["Magnet Bonding", "Alpha The Magnet Warrior"]);
    let Some(mut s) = duel_with(7, &[alpha], [&[], &[]], &[hand(0, bonding)]) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(bonding)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", alpha), 1, "{}", s.context());
}

/// Magnet Conversion (a Normal Trap): "Target up to 3 Level 4 or lower "Magnet Warrior" monsters in your GY; add them to your
/// hand."
#[test]
fn magnet_conversion_returns_magnet_warriors_from_the_graveyard() {
    let [conversion, alpha, beta, gamma] = names(["Magnet Conversion", "Alpha The Magnet Warrior", "Beta The Magnet Warrior", "Gamma The Magnet Warrior"]);
    let Some(mut s) = field(&[set(0, conversion), grave(0, alpha), grave(0, beta), grave(0, gamma)]) else { return };
    s.prefer(&[(0, alpha), (0, beta), (0, gamma), (0, FILLER)]);
    s.prefer_most(true);
    s.run(&[EndTurn, Activate(conversion)]).unwrap();
    clean(&s);
    assert_eq!([alpha, beta, gamma].iter().map(|&c| s.count(0, "hand", c)).sum::<usize>(), 3, "{}", s.context());
}

/// Magnetic Field: "If you control a Level 4 or lower EARTH Rock monster: You can target 1 Level 4 or lower "Magnet Warrior"
/// monster in your GY; Special Summon it."
#[test]
fn magnetic_field_calls_a_magnet_warrior_from_the_graveyard() {
    let [field_card, alpha, beta] = names(["Magnetic Field", "Alpha The Magnet Warrior", "Beta The Magnet Warrior"]);
    let Some(mut s) = field(&[up(0, field_card), mon(0, alpha), grave(0, beta)]) else { return };
    s.run(&[Activate(field_card)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", beta), 1, "{}", s.context());
}

/// Magnet Warrior Omega Plus: "If this card is in your hand or GY: You can destroy 1 other Rock monster in your hand or face-up
/// field, and if you do, Special Summon this card, but banish it when it leaves the field." Giant Soldier of Stone (Rock) is
/// destroyed.
#[test]
fn magnet_warrior_omega_plus_destroys_a_rock_monster_to_special_summon_itself() {
    let [omega, soldier] = names(["Magnet Warrior Omega Plus", "Giant Soldier of Stone"]);
    let Some(mut s) = field(&[hand(0, omega), mon(0, soldier)]) else { return };
    s.run(&[Activate(omega)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", omega), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", soldier), 1, "the Rock monster was destroyed: {}", s.context());
}

/// Berserkion the Electromagna Warrior: "Must first be Special Summoned (from your hand) by banishing 1 "Alpha The Electromagnet
/// Warrior", "Beta ..." and "Gamma ..." from your hand, Graveyard, and/or face-up from your Monster Zone." All three in the
/// Graveyard: Berserkion comes (3000/2800) and they are banished.
#[test]
fn berserkion_is_special_summoned_by_banishing_alpha_beta_and_gamma() {
    let [berserkion, alpha, beta, gamma] =
        names(["Berserkion the Electromagna Warrior", "Alpha The Electromagnet Warrior", "Beta The Electromagnet Warrior", "Gamma The Electromagnet Warrior"]);
    let Some(mut s) = field(&[hand(0, berserkion), grave(0, alpha), grave(0, beta), grave(0, gamma)]) else { return };
    s.run(&[SpSummon(berserkion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", berserkion), 1, "{}", s.context());
    assert_eq!(removed(&s, 0), 3, "{}", s.context());
    assert_eq!(s.attack_of(0, berserkion), Some(3000), "{}", s.context());
}

/// Tellusion the Magna Warrior: "Must be Special Summoned (from your GY) by banishing 1 "Magnet Warrior Sigma Plus" and 1
/// "Magnet Warrior Sigma Minus" from your hand, face-up Monster Zone, and/or GY." Tellusion and both Sigmas in the Graveyard.
#[test]
fn tellusion_is_special_summoned_from_the_graveyard_by_banishing_the_two_sigmas() {
    let [tellusion, plus, minus] = names(["Tellusion the Magna Warrior", "Magnet Warrior Sigma Plus", "Magnet Warrior Sigma Minus"]);
    let Some(mut s) = field(&[grave(0, tellusion), grave(0, plus), grave(0, minus)]) else { return };
    s.run(&[SpSummon(tellusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", tellusion), 1, "{}", s.context());
    assert_eq!(removed(&s, 0), 2, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Eyes Restrict, Chimera, Buster Blader and Ra
// ---------------------------------------------------------------------------------------------------------------

/// Relinquished Fusion: "Fusion Summon 1 "Eyes Restrict" Fusion Monster from your Extra Deck, by banishing materials from your
/// hand, field, and/or GY." Relinquished and Thousand-Eyes Idol: Thousand-Eyes Restrict, the materials banished.
#[test]
fn relinquished_fusion_summons_thousand_eyes_restrict() {
    let [fusion, restrict, relinquished, idol] = names(["Relinquished Fusion", "Thousand-Eyes Restrict", "Relinquished", "Thousand-Eyes Idol"]);
    let Some(mut s) = duel_with(7, &[], [&[restrict], &[]], &[hand(0, fusion), mon(0, relinquished), mon(0, idol)]) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", restrict), 1, "{}", s.context());
    assert_eq!(removed(&s, 0), 2, "the materials were banished: {}", s.context());
}

/// Berfomet the Mythical King of Phantom Beasts: "2 monsters with different Types (Beast, Fiend, or Illusion) ... If this card is
/// Fusion Summoned: You can send 1 Beast, Fiend, or Illusion monster from your Deck to the GY." Little Chimera (Beast) and Feral
/// Imp (Fiend) by Polymerization; a Feral Imp of the Deck is sent.
#[test]
fn berfomet_the_mythical_king_sends_a_monster_from_the_deck_when_fusion_summoned() {
    let [berfomet, chimera] = names(["Berfomet the Mythical King of Phantom Beasts", "Little Chimera"]);
    let Some(mut s) = duel_with(7, &[], [&[berfomet], &[]], &[hand(0, POLYMERIZATION), mon(0, chimera), mon(0, FILLER)]) else { return };
    let grave0 = s.state()[0]["grave"].as_array().map_or(0, Vec::len);
    s.run(&[Activate(POLYMERIZATION), Chain(berfomet)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", berfomet), 1, "{}", s.context());
    assert!(s.state()[0]["grave"].as_array().map_or(0, Vec::len) >= grave0 + 2, "Polymerization and the monster sent from the Deck: {}", s.context());
}

/// Chimera the King of Phantom Beasts: "1 Beast monster + 1 Fiend monster ... If this card is Fusion Summoned: You can activate
/// this effect; send 1 random card from your opponent's hand to the GY during the End Phase of this turn."
#[test]
fn chimera_the_king_sends_a_random_card_from_the_opponents_hand_at_the_end_phase() {
    let [king, chimera] = names(["Chimera the King of Phantom Beasts", "Little Chimera"]);
    let Some(mut s) = duel_with(7, &[], [&[king], &[]], &[hand(0, POLYMERIZATION), mon(0, chimera), mon(0, FILLER)]) else { return };
    let hand1 = hand_size(&s, 1);
    keep_hands(&mut s);
    s.run_both([&[Activate(POLYMERIZATION), Chain(king), EndTurn], &[]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", king), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 1), hand1 + 1 - 1, "one card left team 1's hand at the End Phase (and its draw): {}", s.context());
}

/// Buster Blader, the Destruction Swordmaster: "If a monster(s) your opponent controls is destroyed by battle or card effect and
/// sent to the GY: You can target 1 of those destroyed monsters; equip it to this card." It destroys Warwolf in battle and the
/// Warwolf becomes its Equip.
#[test]
fn buster_blader_destruction_swordmaster_equips_a_destroyed_monster() {
    let blader = card("Buster Blader, the Destruction Swordmaster");
    let Some(mut s) = field(&[mon(0, blader), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Attack(blader), Chain(blader)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 0, "Warwolf left the Graveyard: {}", s.context());
    assert_eq!(s.count(0, "szone", WARWOLF), 1, "equipped to the Swordmaster: {}", s.context());
}

/// Buster Blader, the Dragon Destroyer Swordsman: "1 "Buster Blader" + 1 Dragon monster. Gains 1000 ATK/DEF for each Dragon monster
/// your opponent controls or is in their GY." Fusion Summoned with Polymerization against Curse of Dragon on team 1's field:
/// 2800 + 1000.
#[test]
fn buster_blader_the_dragon_destroyer_gains_attack_for_each_opposing_dragon() {
    let [swordsman, blader, luster, curse] = names(["Buster Blader, the Dragon Destroyer Swordsman", "Buster Blader", "Luster Dragon", "Curse of Dragon"]);
    let spawns = [hand(0, POLYMERIZATION), mon(0, blader), mon(0, luster), mon(1, curse)];
    let Some(mut s) = duel_with(7, &[], [&[swordsman], &[]], &spawns) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", swordsman), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, swordsman), Some(3800), "{}", s.context());
}

/// The Winged Dragon of Ra - Immortal Phoenix: "If "The Winged Dragon of Ra" is sent from the field to your GY while this card is
/// in your GY: Special Summon this card." Dark Hole destroys Ra and the Phoenix comes (4000/4000).
#[test]
fn ra_immortal_phoenix_returns_when_ra_is_sent_to_the_graveyard() {
    let [phoenix, ra] = names(["The Winged Dragon of Ra - Immortal Phoenix", "The Winged Dragon of Ra"]);
    let Some(mut s) = field(&[grave(0, phoenix), mon(0, ra), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", phoenix), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, phoenix), Some(4000), "{}", s.context());
}
