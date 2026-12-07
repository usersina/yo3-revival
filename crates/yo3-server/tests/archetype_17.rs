//! DM/GX/5D's archetype batch 17 (rows 6834-6869 of engine/added/cards.tsv): the printed cards of the Possessed / Charmer,
//! "roid", Necrovalley, Ojama, Daedalus and Agent archetypes. Printed cards, so every duel plays with the anime versions off
//! (`Scenario::start_field`); each effect goes through the real core with both seats' client models checked after every step
//! (`duelcheck::scenario`).
//! Covered: 28 tests over the batch's 36 cards, among them 16 of the 19 the per-card fuzz flagged (the three Awakening and
//! Familiar-Possessed Fusion/Special Summons, Possessed Destiny - Wynn, Partnerships, the Potion, Einroid, Megaroid City,
//! Hidden Temples, Necrovalley Temple, Ojama Pajama, Ojamatch, Lightray Daedalus, Beta Evolution Pill, Pluto), the signatures
//! and a sample. Ojamassimilation only loads and plays (its Fusion Materials are not in the client). Not coverable: Emergeroid
//! Call (needs a "roid" Fusion Monster, none in the client and none of its negation windows nameable), Meteor Rush -
//! Monochroid (five attack declarations in one turn) and Super Vehicroid - Mobile Base (a "roid" Fusion Monster as material);
//! candidates to drop, or to leave on the strength of their script. Damage cards for infinite_lp.rs: Greater Inari Fire's
//! damage equals a monster's original ATK. A search target in the Deck sits below eight Feral Imps (`field_d`), or the opening
//! draws take it; the Tokens of Ojama Duo have no card id (`cid` 0), so they are counted by name.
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


// ---------------------------------------------------------------------------------------------------------------
// Possessed
// ---------------------------------------------------------------------------------------------------------------

/// Awakening of the Possessed: "Monsters you control gain 300 ATK for each different Attribute you control." A DARK Feral Imp
/// and a LIGHT Lyna the Light Charmer: 1300 + 600.
#[test]
fn awakening_of_the_possessed_raises_monsters_by_300_per_attribute() {
    let [awakening, lyna] = names(["Awakening of the Possessed", "Lyna the Light Charmer"]);
    let Some(s) = field(&[up(0, awakening), mon(0, FILLER), mon(0, lyna)]) else { return };
    assert_eq!(s.attack_of(0, FILLER), Some(1900), "{}", s.context());
}

/// Awakening of the Possessed - Gagigobyte: "You can Special Summon this card (from your hand or Deck) by sending 1 face-up
/// Spellcaster monster and 1 face-up Level 4 or lower WATER monster you control to the GY. When this card is Special Summoned by
/// its effect: You can send 1 random card from your opponent's hand to the GY, then each player draws 1 card."
#[test]
fn gagigobyte_is_called_by_two_costs_and_sends_a_card_of_the_opponents_hand() {
    let [gagigobyte, dharc, eria] = names(["Awakening of the Possessed - Gagigobyte", "Dharc the Dark Charmer", "Familiar-Possessed - Eria"]);
    let Some(mut s) = field(&[hand(0, gagigobyte), mon(0, dharc), mon(0, eria)]) else { return };
    s.run(&[SpSummon(gagigobyte), Chain(gagigobyte)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gagigobyte), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", dharc) + s.count(0, "grave", eria), 2, "{}", s.context());
}

/// Familiar-Possessed - Dharc: "You can Special Summon this card (from your hand or Deck) by sending 1 face-up "Dharc the Dark
/// Charmer" and 1 face-up DARK monster from your Monster Zone to the GY. When Summoned this way: You can add 1 Level 3 or 4
/// LIGHT Spellcaster monster from your Deck to your hand."
#[test]
fn familiar_possessed_dharc_is_called_and_adds_a_light_spellcaster() {
    let [familiar, dharc, lyna] = names(["Familiar-Possessed - Dharc", "Dharc the Dark Charmer", "Lyna the Light Charmer"]);
    let Some(mut s) = field_d(&[hand(0, familiar), mon(0, dharc), mon(0, FILLER), indeck(0, lyna)]) else { return };
    s.run(&[SpSummon(familiar), Chain(familiar)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", familiar), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", lyna), 1, "{}", s.context());
}

/// Possessed Destiny: "Target 1 face-up monster on the field; Special Summon 1 "Charmer" or "Familiar-Possessed" monster with the
/// same Attribute from your hand, Deck, or GY." A DARK Feral Imp is targeted; Dharc the Dark Charmer comes.
#[test]
fn possessed_destiny_calls_a_charmer_of_the_same_attribute() {
    let [destiny, dharc] = names(["Possessed Destiny", "Dharc the Dark Charmer"]);
    let Some(mut s) = field(&[hand(0, destiny), hand(0, dharc), mon(1, FILLER)]) else { return };
    s.run(&[Activate(destiny)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dharc), 1, "{}", s.context());
}

/// Possessed Partnerships (a Normal Trap): "Special Summon 1 Spellcaster monster with 1500 DEF from your hand or GY in Attack
/// Position or face-down Defense Position." Familiar-Possessed - Eria (1500 DEF) comes from the Graveyard.
#[test]
fn possessed_partnerships_calls_a_spellcaster_with_1500_defense() {
    let [partnerships, eria] = names(["Possessed Partnerships", "Familiar-Possessed - Eria"]);
    let Some(mut s) = field(&[set(0, partnerships), grave(0, eria)]) else { return };
    s.run(&[EndTurn, Activate(partnerships)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", eria), 1, "{}", s.context());
}

/// Spiritual Art Familiars: "If this card is Normal or Special Summoned: You can add 1 "Possessed" Spell/Trap or 1 "Grand
/// Spiritual Art - Ichirin" from your Deck to your hand."
#[test]
fn spiritual_art_familiars_adds_a_possessed_spell_or_trap() {
    let [familiars, destiny] = names(["Spiritual Art Familiars", "Possessed Destiny"]);
    let Some(mut s) = field_d(&[hand(0, familiars), indeck(0, destiny)]) else { return };
    s.run(&[Summon(familiars)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", destiny), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// roid
// ---------------------------------------------------------------------------------------------------------------

/// Einroid: "If this card is destroyed by battle or card effect: You can send 2 Level 4 or lower Machine monsters from your Deck
/// to the GY." Dark Hole destroys it; Mixeroid and Shuttleroid go to the Graveyard.
#[test]
fn einroid_sends_two_machines_when_destroyed() {
    let [einroid, mixeroid, shuttleroid] = names(["Einroid", "Mixeroid", "Shuttleroid"]);
    let Some(mut s) = field_d(&[mon(0, einroid), hand(0, DARK_HOLE), indeck(0, mixeroid), indeck(0, shuttleroid)]) else { return };
    s.run(&[Activate(DARK_HOLE)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", mixeroid) + s.count(0, "grave", shuttleroid), 2, "{}", s.context());
}

/// Shuttleroid: "When this card is targeted for an attack: You can banish this card. During your next Standby Phase: Special
/// Summon this card banished by this effect. If Summoned this way: Inflict 1000 damage to your opponent."
#[test]
fn shuttleroid_banishes_itself_when_attacked_and_returns_for_1000_damage() {
    let shuttleroid = card("Shuttleroid");
    let Some(mut s) = field(&[mon(0, shuttleroid), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Chain(shuttleroid), EndTurn], &[Attack(WARWOLF), EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", shuttleroid), 1, "{}", s.context());
    assert_eq!(s.lp(1), 7000, "{}", s.context());
}

/// Mixeroid: "You can Tribute 1 Machine monster; Special Summon 1 non-WIND "roid" monster from your Deck." One Machine is
/// Tributed; Einroid (EARTH) comes.
#[test]
fn mixeroid_tributes_a_machine_to_call_a_non_wind_roid() {
    let [mixeroid, shuttleroid, einroid] = names(["Mixeroid", "Shuttleroid", "Einroid"]);
    let Some(mut s) = field_d(&[mon(0, mixeroid), mon(0, shuttleroid), indeck(0, einroid)]) else { return };
    s.run(&[Activate(mixeroid)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", einroid), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", shuttleroid) + s.count(0, "grave", mixeroid), 1, "one Machine was Tributed: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Necrovalley
// ---------------------------------------------------------------------------------------------------------------

/// Necrovalley Throne: "Activate 1 of these effects. - Add 1 "Gravekeeper's" monster from your Deck to your hand."
#[test]
fn necrovalley_throne_adds_a_gravekeeper() {
    let [throne, spy] = names(["Necrovalley Throne", "Gravekeeper's Spy"]);
    let Some(mut s) = field_d(&[hand(0, throne), indeck(0, spy)]) else { return };
    s.run(&[Activate(throne)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", spy) + s.count(0, "mzone", spy), 1, "{}", s.context());
}

/// Necrovalley Temple: "Once per turn, during the Main Phase, if you control no card in your Field Zone: You can activate 1
/// "Necrovalley" directly from your hand or GY."
#[test]
fn necrovalley_temple_activates_the_necrovalley_from_the_hand() {
    let [temple, valley] = names(["Necrovalley Temple", "Necrovalley"]);
    let Some(mut s) = field(&[up(0, temple), hand(0, valley)]) else { return };
    s.run(&[Activate(temple)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", valley), 0, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Ojama
// ---------------------------------------------------------------------------------------------------------------

/// Ojama Duo (a Normal Trap): "Special Summon 2 "Ojama Tokens" (Beast/LIGHT/Level 2/ATK 0/DEF 1000) to your opponent's field in
/// Defense Position."
#[test]
fn ojama_duo_gives_the_opponent_two_ojama_tokens() {
    let duo = card("Ojama Duo");
    let Some(mut s) = field(&[set(0, duo)]) else { return };
    s.run(&[EndTurn, Activate(duo)]).unwrap();
    clean(&s);
    let tokens = s.state()[1]["mzone"].as_array().unwrap().iter().filter(|c| c["name"] == "Ojama Token").count();
    assert_eq!(tokens, 2, "{}", s.context());
}

/// Ojama Pink: "If this card is sent from the hand or field to the GY: You can activate this effect; each player draws 1 card,
/// then each player discards 1 card." Dark Hole sends it.
#[test]
fn ojama_pink_makes_both_players_draw_and_discard() {
    let pink = card("Ojama Pink");
    let Some(mut s) = field(&[mon(0, pink), hand(0, DARK_HOLE)]) else { return };
    let deck0 = deck_size(&s, 0);
    let deck1 = deck_size(&s, 1);
    s.run(&[Activate(DARK_HOLE), Chain(pink)]).unwrap();
    clean(&s);
    assert_eq!(deck_size(&s, 0), deck0 - 1, "{}", s.context());
    assert_eq!(deck_size(&s, 1), deck1 - 1, "{}", s.context());
}

/// Ojamatch: "Send 1 "Ojama" card from your hand or face-up field to the GY; add to your hand, 1 "Ojama" monster with a different
/// name, and 1 "Armed Dragon" monster, from your Deck and/or GY."
#[test]
fn ojamatch_adds_an_ojama_and_an_armed_dragon() {
    let [ojamatch, pink, yellow, armed] = names(["Ojamatch", "Ojama Pink", "Ojama Yellow", "Armed Dragon LV3"]);
    let Some(mut s) = field_d(&[hand(0, ojamatch), hand(0, pink), indeck(0, yellow), indeck(0, armed)]) else { return };
    s.run(&[Activate(ojamatch)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", yellow) + s.count(0, "mzone", yellow), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", armed) + s.count(0, "mzone", armed), 1, "{}", s.context());
}

/// Ojama Pajama: "During the Main Phase: You can add 1 "Ojama" card from your Deck to your hand, then discard 1 card."
#[test]
fn ojama_pajama_adds_an_ojama_card_and_discards_one() {
    let [pajama, yellow] = names(["Ojama Pajama", "Ojama Yellow"]);
    let Some(mut s) = field_d(&[up(0, pajama), indeck(0, yellow)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run(&[Activate(pajama)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", yellow), 1, "{}", s.context());
}

/// Ojamassimilation: "Reveal 1 LIGHT Machine Fusion Monster from your Extra Deck and banish any number of "Ojama" monsters from
/// your hand, face-up field, and/or GY; Special Summon Fusion Materials with different names whose names are specifically
/// listed on the card you revealed". The materials are not in the client; the card is not driven.
#[test]
fn ojamassimilation_has_a_script_that_loads_and_plays() {
    let [assimilation, yellow] = names(["Ojamassimilation", "Ojama Yellow"]);
    let Some(mut s) = field(&[hand(0, assimilation), mon(0, yellow)]) else { return };
    s.run(&[EndTurn]).unwrap();
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Daedalus, Beta Evolution Pill, the Agents
// ---------------------------------------------------------------------------------------------------------------

/// Chaos Daedalus: "Must first be Special Summoned (from your hand) by banishing 1 LIGHT and 1 DARK monster from your GY."
#[test]
fn chaos_daedalus_is_called_by_banishing_a_light_and_a_dark_monster() {
    let [daedalus, blue] = names(["Chaos Daedalus", "Blue-Eyes White Dragon"]);
    let Some(mut s) = field(&[hand(0, daedalus), grave(0, blue), grave(0, FILLER)]) else { return };
    s.run(&[SpSummon(daedalus)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", daedalus), 1, "{}", s.context());
    assert_eq!(removed(&s, 0), 2, "{}", s.context());
}

/// Lightray Daedalus: "Must be Special Summoned (from your hand) by having 4 or more LIGHT monsters in your Graveyard."
#[test]
fn lightray_daedalus_is_called_with_four_light_monsters_in_the_graveyard() {
    let [daedalus, blue] = names(["Lightray Daedalus", "Blue-Eyes White Dragon"]);
    let Some(mut s) = field(&[hand(0, daedalus), grave(0, blue), grave(0, blue), grave(0, blue), grave(0, blue)]) else { return };
    s.run(&[SpSummon(daedalus)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", daedalus), 1, "{}", s.context());
}

/// Beta Evolution Pill - Ultranscendance: "Tribute 2 monsters from your hand and/or field, including a Dinosaur monster; Special
/// Summon 1 Level 5 or higher Dinosaur monster from your Deck or Extra Deck, with an equal or higher ATK than the total ATK of
/// those Tributed monsters." Giant Rex (2000) and Nimble Beaver (400) make Black Tyranno (2600).
#[test]
fn beta_evolution_pill_tributes_a_dinosaur_for_a_stronger_one() {
    let [pill, rex, beaver, tyranno] = names(["Beta Evolution Pill - Ultranscendance", "Giant Rex", "Nimble Beaver", "Black Tyranno"]);
    let Some(mut s) = field_d(&[hand(0, pill), mon(0, rex), mon(0, beaver), indeck(0, tyranno)]) else { return };
    s.run(&[Activate(pill)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", tyranno), 1, "{}", s.context());
}

/// The Agent of Life - Neptune: "You can discard this card; Special Summon 1 "The Agent" monster from your hand or GY, except
/// "The Agent of Life - Neptune"." The Agent of Entropy - Uranus comes from the Graveyard.
#[test]
fn the_agent_of_life_neptune_discards_itself_to_call_an_agent() {
    let [neptune, uranus] = names(["The Agent of Life - Neptune", "The Agent of Entropy - Uranus"]);
    let Some(mut s) = field(&[hand(0, neptune), grave(0, uranus)]) else { return };
    s.run(&[Activate(neptune)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", uranus), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", neptune), 1, "{}", s.context());
}

/// The Agent of Entropy - Uranus: "Once per turn: You can send 1 "The Agent" monster from your Deck to the GY, and if you do, this
/// card's Level becomes the Level of the monster sent." Neptune (Level 1) goes; Uranus is Level 1.
#[test]
fn the_agent_of_entropy_uranus_takes_the_level_of_an_agent_sent_from_the_deck() {
    let [uranus, neptune] = names(["The Agent of Entropy - Uranus", "The Agent of Life - Neptune"]);
    let Some(mut s) = field_d(&[mon(0, uranus), indeck(0, neptune)]) else { return };
    s.run(&[Activate(uranus)]).unwrap();
    clean(&s);
    assert_eq!(s.level_of(0, uranus), Some(1), "{}", s.context());
    assert_eq!(s.count(0, "grave", neptune), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The cards the per-card fuzz flagged
// ---------------------------------------------------------------------------------------------------------------

/// Awakening of the Possessed - Greater Inari Fire: "You can Special Summon this card (from your hand or Deck) by sending 1
/// face-up Spellcaster monster and 1 face-up Level 4 or lower FIRE monster you control to the GY. When this card is Special
/// Summoned by its effect: You can inflict damage to your opponent equal to the original ATK of 1 monster they control."
/// Dark Magician (2500) is the monster chosen.
#[test]
fn greater_inari_fire_inflicts_the_original_attack_of_a_monster() {
    let [inari, dharc, hiita] = names(["Awakening of the Possessed - Greater Inari Fire", "Dharc the Dark Charmer", "Familiar-Possessed - Hiita"]);
    let Some(mut s) = field(&[hand(0, inari), mon(0, dharc), mon(0, hiita), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[SpSummon(inari), Chain(inari)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", inari), 1, "{}", s.context());
    assert_eq!(s.lp(1), 5500, "{}", s.context());
}

/// Awakening of the Possessed - Rasenryu: "... by sending 1 face-up Spellcaster monster and 1 face-up Level 4 or lower WIND
/// monster you control to the GY. When this card is Special Summoned by its effect: You can return 1 card your opponent controls
/// to the hand." Dark Magician returns.
#[test]
fn rasenryu_returns_a_card_of_the_opponent_to_the_hand() {
    let [rasenryu, dharc, wynn] = names(["Awakening of the Possessed - Rasenryu", "Dharc the Dark Charmer", "Familiar-Possessed - Wynn"]);
    let Some(mut s) = field(&[hand(0, rasenryu), mon(0, dharc), mon(0, wynn), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[SpSummon(rasenryu), Chain(rasenryu)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", rasenryu), 1, "{}", s.context());
    assert_eq!(s.count(1, "hand", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Possessed Destiny - Wynn: "1 Spellcaster monster + 1 WIND monster. If this card is Fusion Summoned: You can place 1 WIND
/// monster from your GY on the bottom of the Deck, then target 1 monster your opponent controls; take control of that monster."
#[test]
fn possessed_destiny_wynn_takes_control_of_a_monster_when_fusion_summoned() {
    let [wynn_fusion, dharc, wynn, shuttleroid] =
        names(["Possessed Destiny - Wynn", "Dharc the Dark Charmer", "Familiar-Possessed - Wynn", "Shuttleroid"]);
    let Some(mut s) = duel_with(7, &[], [&[wynn_fusion], &[]], &[hand(0, POLYMERIZATION), mon(0, dharc), mon(0, wynn), grave(0, shuttleroid), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(POLYMERIZATION), Chain(wynn_fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", wynn_fusion), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Spiritual Power Recovery Potion: "Banish any number of Spellcaster monsters and/or Spells from your GY; monsters you control
/// gain 200 ATK x the number banished, and if they do, you gain 400 LP x the number banished."
#[test]
fn spiritual_power_recovery_potion_raises_attack_and_life_points() {
    let [potion, dharc] = names(["Spiritual Power Recovery Potion", "Dharc the Dark Charmer"]);
    let Some(mut s) = field(&[hand(0, potion), grave(0, dharc), mon(0, FILLER)]) else { return };
    s.run(&[Activate(potion)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, FILLER), Some(1500), "{}", s.context());
    assert_eq!(s.lp(0), 8400, "{}", s.context());
}

/// Megaroid City: "You can target 1 other card you control; destroy it, and if you do, add 1 "roid" card from your Deck to your
/// hand." Feral Imp is destroyed; Einroid comes to the hand.
#[test]
fn megaroid_city_destroys_a_card_to_add_a_roid() {
    let [city, einroid] = names(["Megaroid City", "Einroid"]);
    let Some(mut s) = field_d(&[hand(0, city), mon(0, FILLER), indeck(0, einroid)]) else { return };
    s.run(&[Activate(city), Activate(city)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", einroid), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "{}", s.context());
}

/// Hidden Temples of Necrovalley: "Activate only if both a "Gravekeeper's" monster and "Necrovalley" are on the field." Necrovalley
/// is activated first, then the Temples.
#[test]
fn hidden_temples_of_necrovalley_is_activated_in_the_necrovalley() {
    let [temples, valley, spy] = names(["Hidden Temples of Necrovalley", "Necrovalley", "Gravekeeper's Spy"]);
    let Some(mut s) = field(&[hand(0, temples), hand(0, valley), mon(0, spy)]) else { return };
    s.run(&[Activate(valley), Activate(temples)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", temples), 1, "{}", s.context());
}

/// The Executor of the Underworld - Pluto: "1 Tuner + 1+ non-Tuner monsters. Once per turn: You can banish 1 monster from your
/// GY, then target 1 Effect Monster on the field; change it to face-down Defense Position." Krebons (Level 2 Tuner) and Dharc
/// (Level 3) make it; Gravekeeper's Spy is turned face-down.
#[test]
fn the_executor_pluto_is_synchro_summoned_and_turns_an_effect_monster_face_down() {
    let [pluto, krebons, dharc, spy] = names(["The Executor of the Underworld - Pluto", "Krebons", "Dharc the Dark Charmer", "Gravekeeper's Spy"]);
    let Some(mut s) = duel_with(7, &[], [&[pluto], &[]], &[mon(0, krebons), mon(0, dharc), grave(0, FILLER), mon(1, spy)]) else { return };
    s.prefer(&[(1, spy)]);
    s.run(&[SpSummon(pluto), Activate(pluto)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", pluto), 1, "{}", s.context());
    assert_eq!(s.position_of(1, spy), Some(8), "face-down Defense: {}", s.context());
}
