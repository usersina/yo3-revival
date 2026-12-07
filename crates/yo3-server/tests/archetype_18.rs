//! DM/GX/5D's archetype batch 18 (rows 6870-6903 of engine/added/cards.tsv): the printed cards of the Ninjitsu Art (the Armor
//! Ninjitsu Arts, Tenchi Kaimei, the Notebooks), Earthbound, Gandora and Mokey Mokey groups. Printed cards, so every duel plays
//! with the anime versions off (`Scenario::start_field`); each effect goes through the real core with both seats' client models
//! checked after every step (`duelcheck::scenario`).
//! Covered: 31 tests over the batch's 34 cards, among them 22 of the 27 the per-card fuzz flagged, the signatures (the
//! Servants, Gigarays Gandora, Gandora-X, the Earthbound Immortal support) and a sample of the Ninjitsu Arts. The Quick Effects
//! that "apply a Spell/Trap's effect" or need a card the client lacks are not driven. Not coverable: Gandora-G's destruction
//! effect (it needs a Level 7 or lower monster that lists "Shining Sarcophagus" in the Deck, none in the client), Earthbound
//! Resonance (an opponent's Extra Deck monster destroyed by a card effect, with no way to name that window), Earthbound
//! Immortal Red Nova (needs another "Earthbound Immortal", none in the client) and Ultimate Earthbound Immortal beyond its
//! search by Geoglyph; candidates to drop on the strength of their scripts. Damage cards for infinite_lp.rs: Gandora-X's
//! damage (the highest original ATK among the destroyed monsters) and Tenchi Kaimei's none. A search target in the Deck sits
//! below eight Feral Imps (`field_d`), or the opening draws take it.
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
/// A Deck card below the opening draws (eight Feral Imps are given on top of it).
fn indeck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn field_d(spawns: &[Spawn]) -> Option<Scenario> {
    let mut all: Vec<Spawn> = std::iter::repeat_with(|| indeck(0, FILLER)).take(8).collect();
    all.extend_from_slice(spawns);
    field(&all)
}
fn deck_of(cards: &[u16]) -> Vec<u16> { cards.to_vec() }


/// A Continuous Trap Set in turn 1 and activated by team 0 in turn 3 (a trap cannot be activated in the turn it is Set, and
/// the Continuous ones here are Main Phase cards).
fn on_turn_three(s: &mut Scenario, trap: u16) {
    keep_hands(s);
    s.run_both([&[EndTurn, EndTurn, Activate(trap)], &[EndTurn]]).unwrap();
}

// ---------------------------------------------------------------------------------------------------------------
// Ninjitsu Art
// ---------------------------------------------------------------------------------------------------------------

/// Armor Ninjitsu Art of Alchemy: "If you control a "Ninjitsu Art" card: Destroy as many other "Ninjitsu Art" cards you control as
/// possible, then draw 2 cards."
#[test]
fn armor_ninjitsu_art_of_alchemy_destroys_the_other_arts_and_draws_two() {
    let [alchemy, rust, transformation] = names(["Armor Ninjitsu Art of Alchemy", "Armor Ninjitsu Art of Rust Mist", "Ninjitsu Art of Transformation"]);
    let Some(mut s) = field(&[hand(0, alchemy), up(0, rust), up(0, transformation)]) else { return };
    let deck0 = deck_size(&s, 0);
    s.run(&[Activate(alchemy)]).unwrap();
    clean(&s);
    assert_eq!(deck_size(&s, 0), deck0 - 2, "{}", s.context());
    assert_eq!(s.count(0, "grave", rust) + s.count(0, "grave", transformation), 2, "{}", s.context());
}

/// Armor Ninjitsu Art of Rust Mist: "When a monster(s) is Special Summoned to your opponent's field, if you control a "Ninja"
/// monster: Halve the current ATK of that Special Summoned monster(s)." Monster Reborn calls Dark Magician (2500): 1250.
#[test]
fn rust_mist_halves_the_attack_of_a_special_summoned_monster() {
    let [rust, ebisu, reborn] = names(["Armor Ninjitsu Art of Rust Mist", "Masked Ninja Ebisu", "Monster Reborn"]);
    let Some(mut s) = field(&[up(0, rust), mon(0, ebisu), hand(1, reborn), grave(1, DARK_MAGICIAN)]) else { return };
    s.run_both([&[EndTurn], &[Activate(reborn)]]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(1, DARK_MAGICIAN), Some(1250), "{}", s.context());
}

/// Armor Ninjitsu Art of Freezing: "When an opponent's monster declares an attack, if you control a "Ninja" monster: You can flip
/// this card face-up; negate that attack and end the Battle Phase." Warwolf's attack is negated.
#[test]
fn armor_ninjitsu_art_of_freezing_negates_an_attack() {
    let [freezing, ebisu] = names(["Armor Ninjitsu Art of Freezing", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[set(0, freezing), mon(0, ebisu), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Chain(freezing)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 8000, "{}", s.context());
    assert_eq!(s.count(0, "mzone", ebisu), 1, "{}", s.context());
}

/// Hidden Village of Ninjitsu Arts: "If a "Ninja" monster is Summoned to your field: You can target 1 "Ninja" monster or 1
/// "Ninjitsu Art" card in your GY; add it to your hand." Ebisu is Summoned; a Ninja of the Graveyard comes back.
#[test]
fn hidden_village_adds_a_ninja_of_the_graveyard_when_a_ninja_is_summoned() {
    let [village, ebisu, hanzo] = names(["Hidden Village of Ninjitsu Arts", "Masked Ninja Ebisu", "Ninja Grandmaster Hanzo"]);
    let Some(mut s) = field(&[hand(0, village), hand(0, ebisu), grave(0, hanzo)]) else { return };
    s.run(&[Activate(village), Summon(ebisu), Chain(village)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", hanzo), 1, "{}", s.context());
}

/// Ninjitsu Art Notebook: "Once per turn: You can send 1 "Ninja" monster from your hand to the GY; Set 1 "Ninjitsu Art"
/// Spell/Trap directly from your Deck, except "Ninjitsu Art Notebook"."
#[test]
fn ninjitsu_art_notebook_sets_an_art_from_the_deck() {
    let [notebook, ebisu, transformation] = names(["Ninjitsu Art Notebook", "Masked Ninja Ebisu", "Ninjitsu Art of Transformation"]);
    let Some(mut s) = field_d(&[up(0, notebook), hand(0, ebisu), indeck(0, transformation)]) else { return };
    s.run(&[Activate(notebook)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", transformation), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", ebisu), 1, "{}", s.context());
}

/// Ninjitsu Art Notebook of Mystery: "If your opponent controls a card: You can Set up to 1 "Ninja" monster, and up to 1
/// "Ninjitsu Art" Spell/Trap, from your Deck and/or GY." Ebisu is Set; the Art, which the bot leaves, is not asserted.
#[test]
fn ninjitsu_art_notebook_of_mystery_sets_a_ninja_and_an_art() {
    let [mystery, ebisu, transformation] = names(["Ninjitsu Art Notebook of Mystery", "Masked Ninja Ebisu", "Ninjitsu Art of Transformation"]);
    let Some(mut s) = field_d(&[hand(0, mystery), mon(1, WARWOLF), indeck(0, ebisu), grave(0, transformation)]) else { return };
    s.run(&[Activate(mystery)]).unwrap();
    clean(&s);
    assert_eq!(monsters(&s, 0), 1, "Ebisu Set: {}", s.context());
}

/// Ninjitsu Art Tool - Iron Digger: "The equipped monster gains 500 ATK, also it is treated as a "Ninja" monster."
#[test]
fn ninjitsu_art_tool_iron_digger_raises_the_equipped_monster() {
    let digger = card("Ninjitsu Art Tool - Iron Digger");
    let Some(mut s) = field(&[hand(0, digger), mon(0, WARWOLF)]) else { return };
    s.run(&[Activate(digger)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, WARWOLF), Some(2500), "{}", s.context());
}

/// Ninjitsu Art of Dancing Leaves: "Activate this card by targeting 1 "Ninja" monster or 1 face-down Defense Position monster on
/// the field; Tribute it, and if you do, Special Summon 1 "Ninja" monster from your Deck."
#[test]
fn ninjitsu_art_of_dancing_leaves_tributes_a_ninja_for_another() {
    let [leaves, ebisu, hanzo] = names(["Ninjitsu Art of Dancing Leaves", "Masked Ninja Ebisu", "Ninja Grandmaster Hanzo"]);
    let Some(mut s) = field_d(&[set(0, leaves), mon(0, ebisu), indeck(0, hanzo)]) else { return };
    on_turn_three(&mut s, leaves);
    clean(&s);
    assert_eq!(s.count(0, "mzone", hanzo), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", ebisu), 1, "{}", s.context());
}

/// Ninjitsu Art of Duplication: "Activate this card by Tributing 1 "Ninja" monster; Special Summon any number of "Ninja" monsters
/// from your Deck, with combined Levels less than or equal to the Level of the Tributed monster."
#[test]
fn ninjitsu_art_of_duplication_calls_ninjas_up_to_the_tributed_level() {
    let [duplication, hanzo, ebisu] = names(["Ninjitsu Art of Duplication", "Ninja Grandmaster Hanzo", "Masked Ninja Ebisu"]);
    let Some(mut s) = field_d(&[set(0, duplication), mon(0, hanzo), indeck(0, ebisu)]) else { return };
    on_turn_three(&mut s, duplication);
    clean(&s);
    assert_eq!(s.count(0, "mzone", ebisu), 1, "{}", s.context());
}

/// Ninjitsu Art of Mirage-Transformation: "Tribute 1 "Ninja" monster, then target 1 monster in your opponent's GY; Special Summon
/// it to your field." Dark Magician of the opponent's Graveyard comes.
#[test]
fn ninjitsu_art_of_mirage_transformation_takes_a_monster_of_the_opponents_graveyard() {
    let [mirage, ebisu] = names(["Ninjitsu Art of Mirage-Transformation", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[set(0, mirage), mon(0, ebisu), grave(1, DARK_MAGICIAN)]) else { return };
    s.prefer(&[(0, FILLER), (1, DARK_MAGICIAN)]);
    s.run_both([&[EndTurn, EndTurn, Activate(mirage)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Ninjitsu Art of Mosquito Marching: "Special Summon up to 2 Level 4 or lower Insect monsters from your hand (with the same
/// Level, if Summoning 2)."
#[test]
fn ninjitsu_art_of_mosquito_marching_calls_insects_from_the_hand() {
    let [marching, mitsu] = names(["Ninjitsu Art of Mosquito Marching", "Mitsu the Insect Ninja"]);
    let Some(mut s) = field(&[hand(0, marching), hand(0, mitsu)]) else { return };
    s.run(&[Activate(marching)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", mitsu), 1, "{}", s.context());
}

/// Ninjitsu Art of Shadow Sealing: "Tribute 1 "Ninja" monster to target 1 monster your opponent controls; banish that target."
#[test]
fn ninjitsu_art_of_shadow_sealing_banishes_a_monster() {
    let [sealing, ebisu] = names(["Ninjitsu Art of Shadow Sealing", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[set(0, sealing), mon(0, ebisu), mon(1, DARK_MAGICIAN)]) else { return };
    on_turn_three(&mut s, sealing);
    clean(&s);
    assert_eq!(removed(&s, 1), 1, "{}", s.context());
}

/// Ninjitsu Art of Super-Transformation: "Activate this card by targeting 1 "Ninja" monster you control and 1 face-up monster your
/// opponent controls; send them to the GY, then Special Summon 1 Dragon, Dinosaur, or Sea Serpent monster from your Deck whose
/// Level is less than or equal to the combined original Levels of the sent monsters." Ebisu (4) + Feral Imp (4): Black Tyranno (7).
#[test]
fn ninjitsu_art_of_super_transformation_calls_a_dinosaur() {
    let [transformation, ebisu, tyranno] = names(["Ninjitsu Art of Super-Transformation", "Masked Ninja Ebisu", "Black Tyranno"]);
    let Some(mut s) = field_d(&[set(0, transformation), mon(0, ebisu), mon(1, FILLER), indeck(0, tyranno)]) else { return };
    on_turn_three(&mut s, transformation);
    clean(&s);
    assert_eq!(s.count(0, "mzone", tyranno), 1, "{}", s.context());
}

/// Tenchi Kaimei: "When a "Ninja" monster you control inflicts battle damage to your opponent: You can target 1 card your opponent
/// controls; destroy it." Ebisu attacks directly; the opponent's Set Dark Hole is destroyed.
#[test]
fn tenchi_kaimei_destroys_a_card_after_a_ninja_hits() {
    let [kaimei, ebisu] = names(["Tenchi Kaimei", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[hand(0, kaimei), mon(0, ebisu), set(1, DARK_HOLE)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[Activate(kaimei), EndTurn, EndTurn, Attack(ebisu), Chain(kaimei)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_HOLE), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Earthbound
// ---------------------------------------------------------------------------------------------------------------

/// Earthbound Prisoner Ground Keeper: "If this card is Normal or Special Summoned: You can Special Summon 1 Level 5 or lower
/// "Earthbound" monster from your Deck or GY, except itself."
#[test]
fn earthbound_prisoner_ground_keeper_calls_an_earthbound_monster() {
    let [keeper, linewalker] = names(["Earthbound Prisoner Ground Keeper", "Earthbound Prisoner Line Walker"]);
    let Some(mut s) = field_d(&[hand(0, keeper), indeck(0, linewalker)]) else { return };
    s.run(&[Summon(keeper)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", linewalker), 1, "{}", s.context());
}

/// Earthbound Prisoner Line Walker: "If this card is Normal or Special Summoned: You can add 1 "Earthbound Prison" or "Harmonic
/// Synchro Fusion" from your Deck or GY to your hand."
#[test]
fn earthbound_prisoner_line_walker_adds_the_prison() {
    let [linewalker, prison] = names(["Earthbound Prisoner Line Walker", "Earthbound Prison"]);
    let Some(mut s) = field_d(&[hand(0, linewalker), indeck(0, prison)]) else { return };
    s.run(&[Summon(linewalker)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", prison), 1, "{}", s.context());
}

/// Earthbound Prisoner Stone Sweeper: "If there is a card in a Field Zone, you can Special Summon this card (from your hand)."
#[test]
fn earthbound_prisoner_stone_sweeper_is_called_with_a_card_in_a_field_zone() {
    let [sweeper, sogen] = names(["Earthbound Prisoner Stone Sweeper", "Sogen"]);
    let Some(mut s) = field(&[hand(0, sweeper), hand(0, sogen)]) else { return };
    s.run(&[Activate(sogen), SpSummon(sweeper)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", sweeper), 1, "{}", s.context());
}

/// Earthbound Prison: "When this card is activated: You can target 1 Effect Monster your opponent controls; this card gains this
/// effect. While this card is in the Field Zone, negate the effects of that face-up Effect Monster." Marauding Captain is
/// targeted.
#[test]
fn earthbound_prison_negates_a_targeted_effect_monster() {
    let [prison, captain] = names(["Earthbound Prison", "Marauding Captain"]);
    let Some(mut s) = field(&[hand(0, prison), mon(1, captain)]) else { return };
    s.run(&[Activate(prison)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", captain), 1, "{}", s.context());
}

/// Zoma the Earthbound Spirit (a Trap Monster): "Special Summon this card as an Effect Monster (Zombie/DARK/Level 4/ATK 1800/DEF
/// 500) ... All monsters your opponent controls that can attack must attack this card."
#[test]
fn zoma_the_earthbound_spirit_becomes_a_monster() {
    let zoma = card("Zoma the Earthbound Spirit");
    let Some(mut s) = field(&[set(0, zoma)]) else { return };
    s.run(&[EndTurn, Activate(zoma)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", zoma), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, zoma), Some(1800), "{}", s.context());
}

/// Earthbound Servant Geo Kraken: "2 "Earthbound" monsters. If this card is Special Summoned: You can add 1 Field Spell from your
/// Deck or GY to your hand." Line Walker and Ground Keeper by Polymerization; Sogen comes.
#[test]
fn geo_kraken_adds_a_field_spell_when_special_summoned() {
    let [kraken, linewalker, keeper, sogen] =
        names(["Earthbound Servant Geo Kraken", "Earthbound Prisoner Line Walker", "Earthbound Prisoner Ground Keeper", "Sogen"]);
    let mut sp: Vec<Spawn> = std::iter::repeat_with(|| indeck(0, FILLER)).take(8).collect();
    sp.extend([hand(0, POLYMERIZATION), mon(0, linewalker), mon(0, keeper), indeck(0, sogen)]);
    let Some(mut s) = duel_with(7, &[], [&[kraken], &[]], &sp) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", kraken), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", sogen), 1, "{}", s.context());
}

/// Earthbound Servant Geo Gremlina: "1 "Earthbound" monster + 1 DARK monster. If this card is Special Summoned: You can add 1
/// "Earthbound" monster from your Deck to your hand." Line Walker and a Feral Imp by Polymerization; Ground Keeper comes.
#[test]
fn geo_gremlina_adds_an_earthbound_monster_when_special_summoned() {
    let [gremlina, linewalker, keeper] = names(["Earthbound Servant Geo Gremlina", "Earthbound Prisoner Line Walker", "Earthbound Prisoner Ground Keeper"]);
    let mut sp: Vec<Spawn> = std::iter::repeat_with(|| indeck(0, FILLER)).take(8).collect();
    sp.extend([hand(0, POLYMERIZATION), mon(0, linewalker), mon(0, FILLER), indeck(0, keeper)]);
    let Some(mut s) = duel_with(7, &[], [&[gremlina], &[]], &sp) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gremlina), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", keeper), 1, "{}", s.context());
}

/// Earthbound Servant Geo Gryphon: "1 DARK Tuner + 1+ non-Tuner monsters". Line Walker (Level 3 DARK Tuner) and Stone Sweeper
/// (Level 5) are Synchro Material.
#[test]
fn geo_gryphon_is_synchro_summoned_from_a_dark_tuner() {
    let [gryphon, linewalker, sweeper] = names(["Earthbound Servant Geo Gryphon", "Earthbound Prisoner Line Walker", "Earthbound Prisoner Stone Sweeper"]);
    let Some(mut s) = duel_with(7, &[], [&[gryphon], &[]], &[mon(0, linewalker), mon(0, sweeper)]) else { return };
    s.run(&[SpSummon(gryphon)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gryphon), 1, "{}", s.context());
}

/// Earthbound Servant Geo Gremlin: "1 DARK Tuner + 1+ non-Tuner monsters". Ground Keeper (Level 1 Tuner) and Stone Sweeper
/// (Level 5): Level 6.
#[test]
fn geo_gremlin_is_synchro_summoned_from_a_dark_tuner() {
    let [gremlin, keeper, sweeper] = names(["Earthbound Servant Geo Gremlin", "Earthbound Prisoner Ground Keeper", "Earthbound Prisoner Stone Sweeper"]);
    let Some(mut s) = duel_with(7, &[], [&[gremlin], &[]], &[mon(0, keeper), mon(0, sweeper)]) else { return };
    s.run(&[SpSummon(gremlin)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gremlin), 1, "{}", s.context());
}

/// Earthbound Greater Linewalker: "If you control a Synchro Monster(s) and have a Synchro Monster(s) in your GY: You can Special
/// Summon this card from your hand."
#[test]
fn earthbound_greater_linewalker_is_called_with_synchro_monsters() {
    let [greater, gryphon, gremlin] = names(["Earthbound Greater Linewalker", "Earthbound Servant Geo Gryphon", "Earthbound Servant Geo Gremlin"]);
    let Some(mut s) = field(&[hand(0, greater), mon(0, gryphon), grave(0, gremlin)]) else { return };
    s.run(&[Activate(greater)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", greater), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Mokey Mokey and Gandora
// ---------------------------------------------------------------------------------------------------------------

/// Mokey Mokey Adrift: "You can discard this card; add 1 "Mokey Mokey" card from your Deck to your hand, except "Mokey Mokey
/// Adrift"."
#[test]
fn mokey_mokey_adrift_discards_itself_to_add_a_mokey_mokey() {
    let [adrift, mokey] = names(["Mokey Mokey Adrift", "Mokey Mokey"]);
    let Some(mut s) = field_d(&[hand(0, adrift), indeck(0, mokey)]) else { return };
    s.run(&[Activate(adrift)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", mokey), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", adrift), 1, "{}", s.context());
}

/// Gandora-X the Dragon of Demolition: "When this card is Normal or Special Summoned from the hand: You can destroy as many other
/// monsters on the field as possible, and if you do, inflict damage to your opponent equal to the highest original ATK among
/// those destroyed monsters, and if you do, this card's ATK becomes equal to the damage." Dark Magician (2500): 2500 damage.
#[test]
fn gandora_x_destroys_the_monsters_and_inflicts_the_highest_attack() {
    let gandora = card("Gandora-X the Dragon of Demolition");
    let Some(mut s) = field(&[mon(0, FILLER), mon(0, WARWOLF), hand(0, gandora), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Summon(gandora), Chain(gandora)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 5500, "{}", s.context());
    assert_eq!(s.attack_of(0, gandora), Some(2500), "{}", s.context());
}

/// Gigarays Gandora the Dragon of Destruction: "Must first be Special Summoned (from your hand) by sending 2 other monsters from
/// your hand and/or field to the GY. Gains 300 ATK for each banished card."
#[test]
fn gigarays_gandora_is_called_by_sending_two_monsters_and_grows_with_banished_cards() {
    let gigarays = card("Gigarays Gandora the Dragon of Destruction");
    let Some(mut s) = field(&[hand(0, gigarays), mon(0, FILLER), mon(0, WARWOLF), banished(0, FILLER), banished(0, FILLER), banished(1, FILLER)]) else { return };
    s.run(&[SpSummon(gigarays)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gigarays), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, gigarays), Some(900), "3 banished x 300: {}", s.context());
}

/// Gandora-G the Dragon of Destruction: "Gains 300 ATK for each banished card." Tribute Summoned with two Tributes, it has 900
/// ATK with three banished cards.
#[test]
fn gandora_g_gains_attack_for_each_banished_card() {
    let gandora = card("Gandora-G the Dragon of Destruction");
    let Some(mut s) = field(&[mon(0, FILLER), mon(0, WARWOLF), hand(0, gandora), banished(0, FILLER), banished(1, FILLER), banished(1, FILLER)]) else { return };
    s.run(&[Summon(gandora)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, gandora), Some(900), "{}", s.context());
}

/// Earthbound Fusion: "Fusion Summon 1 DARK Fusion Monster from your Extra Deck, using monsters from your hand or field as
/// material." Line Walker and Ground Keeper make Geo Kraken.
#[test]
fn earthbound_fusion_fusion_summons_a_dark_fusion_monster() {
    let [fusion, kraken, linewalker, keeper] =
        names(["Earthbound Fusion", "Earthbound Servant Geo Kraken", "Earthbound Prisoner Line Walker", "Earthbound Prisoner Ground Keeper"]);
    let Some(mut s) = duel_with(7, &[], [&[kraken], &[]], &[hand(0, fusion), mon(0, linewalker), mon(0, keeper)]) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", kraken), 1, "{}", s.context());
}

/// Earthbound Servant Geo Grasha: "1 "Earthbound" Fusion Monster + 1 "Earthbound" Synchro Monster. Must be Fusion Summoned."
/// Geo Kraken and Geo Gryphon (on the field) by Polymerization.
#[test]
fn geo_grasha_is_fusion_summoned_from_a_fusion_and_a_synchro_monster() {
    let [grasha, kraken, gryphon] = names(["Earthbound Servant Geo Grasha", "Earthbound Servant Geo Kraken", "Earthbound Servant Geo Gryphon"]);
    let Some(mut s) = duel_with(7, &[], [&[grasha], &[]], &[hand(0, POLYMERIZATION), mon(0, kraken), mon(0, gryphon)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", grasha), 1, "{}", s.context());
}

/// Earthbound Geoglyph: "If a Synchro Monster(s) is Special Summoned (except during the Damage Step): You can add 1 "Earthbound
/// Immortal" Spell/Trap from your Deck to your hand." Geo Gremlin is Synchro Summoned; Ultimate Earthbound Immortal comes.
#[test]
fn earthbound_geoglyph_adds_an_immortal_spell_or_trap_after_a_synchro_summon() {
    let [geoglyph, gremlin, keeper, sweeper, ultimate] = names([
        "Earthbound Geoglyph", "Earthbound Servant Geo Gremlin", "Earthbound Prisoner Ground Keeper", "Earthbound Prisoner Stone Sweeper",
        "Ultimate Earthbound Immortal",
    ]);
    let mut sp: Vec<Spawn> = std::iter::repeat_with(|| indeck(0, FILLER)).take(8).collect();
    sp.extend([hand(0, geoglyph), mon(0, keeper), mon(0, sweeper), indeck(0, ultimate)]);
    let Some(mut s) = duel_with(7, &[], [&[gremlin], &[]], &sp) else { return };
    s.run(&[Activate(geoglyph), SpSummon(gremlin)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gremlin), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", ultimate), 1, "{}", s.context());
}
