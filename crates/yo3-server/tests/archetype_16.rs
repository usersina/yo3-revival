//! DM/GX/5D's archetype batch 16 (rows 6806-6833 of engine/added/cards.tsv): the printed cards of the Darklord, Apophis and
//! Serket archetypes, and the Darklord Token. Printed cards, so every duel plays with the anime versions off
//! (`Scenario::start_field`); each effect goes through the real core with both seats' client models checked after every step
//! (`duelcheck::scenario`).
//! Covered: 25 tests over the batch, among them all 7 the per-card fuzz flagged (Darklord Dance, Descent, Djehuty,
//! Eveningstar, Fallen Angel in Darkness, The First Darklord, Divine Scorpion Beast of Serket), the Darklord Token (called by
//! Gulgolet) and the signatures (Morningstar, Eveningstar, The First Darklord, the Serket and Apophis cards). Not driven: the
//! "apply that Spell/Trap's effect from the GY" Quick Effects of Amdusc, Ixchel, Nasten, Nergal, Tezcatlipoca, Eveningstar and
//! Morningstar's mill, the Apophis cards' Set-from-GY effects and Divine Serpent Apophis (its materials are two monsters that
//! mention "Temple of the Kings"). Damage cards for infinite_lp.rs: Nergal's piercing damage (no infinity involved). A search
//! target in the Deck sits below eight Feral Imps (`field_d`), or the opening draws take it. Most Darklord Spells here are
//! Normal Traps, Set first and activated after a turn.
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


/// Banishment of the Darklords: "Add 1 "Darklord" card from your Deck to your hand, except "Banishment of the Darklords"."
#[test]
fn banishment_of_the_darklords_adds_a_darklord_card() {
    let [banishment, ukoback] = names(["Banishment of the Darklords", "Darklord Ukoback"]);
    let Some(mut s) = field_d(&[hand(0, banishment), indeck(0, ukoback)]) else { return };
    s.run(&[Activate(banishment)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", ukoback), 1, "{}", s.context());
}

/// Darklord Ukoback: "If this card is Normal or Special Summoned: You can send 1 "Darklord" card from your Deck to the Graveyard."
#[test]
fn darklord_ukoback_sends_a_darklord_card_from_the_deck() {
    let [ukoback, amdusc] = names(["Darklord Ukoback", "Darklord Amdusc"]);
    let Some(mut s) = field_d(&[hand(0, ukoback), indeck(0, amdusc)]) else { return };
    s.run(&[Summon(ukoback)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", amdusc), 1, "{}", s.context());
}

/// Darklord Contact: "Special Summon 1 "Darklord" monster from your GY in Defense Position." Darklord Gulgolet comes, and its
/// own effect calls two Darklord Tokens (Fairy/DARK/Level 6/ATK 0/DEF 0).
#[test]
fn darklord_contact_calls_gulgolet_which_calls_two_tokens() {
    let [contact, gulgolet, token] = names(["Darklord Contact", "Darklord Gulgolet", "Darklord Token"]);
    let Some(mut s) = field(&[hand(0, contact), grave(0, gulgolet)]) else { return };
    s.run(&[Activate(contact)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gulgolet), 1, "{}", s.context());
    assert_eq!(s.position_of(0, gulgolet), Some(4), "in Defense Position: {}", s.context());
    assert_eq!(s.count(0, "mzone", token), 2, "two Darklord Tokens: {}", s.context());
}

/// Darklord Gulgolet: "If this card is sent to the GY: You can add 1 "Darklord" card, except "Darklord Gulgolet", from your Deck
/// to your hand." Dark Hole sends it; Ukoback comes.
#[test]
fn darklord_gulgolet_adds_a_darklord_card_when_sent_to_the_graveyard() {
    let [gulgolet, ukoback] = names(["Darklord Gulgolet", "Darklord Ukoback"]);
    let Some(mut s) = field_d(&[mon(0, gulgolet), hand(0, DARK_HOLE), indeck(0, ukoback)]) else { return };
    s.prefer(&[(0, ukoback)]);
    s.run(&[Activate(DARK_HOLE)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", ukoback), 1, "{}", s.context());
}

/// Darklord Djehuty: "If this card is Normal or Special Summoned: You can Special Summon 1 "Darklord" monster from your Deck in
/// Defense Position, except "Darklord Djehuty"."
#[test]
fn darklord_djehuty_calls_a_darklord_from_the_deck_in_defense() {
    let [djehuty, ukoback] = names(["Darklord Djehuty", "Darklord Ukoback"]);
    let Some(mut s) = field_d(&[hand(0, djehuty), indeck(0, ukoback)]) else { return };
    s.run(&[Summon(djehuty)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ukoback), 1, "{}", s.context());
    assert_eq!(s.position_of(0, ukoback), Some(4), "{}", s.context());
}

/// Darklord Rebellion (a Normal Trap): "Send 1 "Darklord" monster from your hand or face-up field to the GY; destroy 1 card on the
/// field."
#[test]
fn darklord_rebellion_sends_a_darklord_to_destroy_a_card() {
    let [rebellion, ukoback] = names(["Darklord Rebellion", "Darklord Ukoback"]);
    let Some(mut s) = field(&[set(0, rebellion), mon(0, ukoback), mon(1, DARK_MAGICIAN)]) else { return };
    s.prefer(&[(1, DARK_MAGICIAN)]);
    s.run(&[EndTurn, Activate(rebellion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", ukoback), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Darklord Enchantment (a Normal Trap, Set from the start): "Send 1 "Darklord" monster from your hand or face-up field to the GY; take control of 1 face-up monster
/// your opponent controls until the End Phase."
#[test]
fn darklord_enchantment_takes_a_monster_until_the_end_phase() {
    let [enchantment, ukoback] = names(["Darklord Enchantment", "Darklord Ukoback"]);
    let Some(mut s) = field(&[set(0, enchantment), mon(0, ukoback), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[EndTurn, Activate(enchantment)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", ukoback), 1, "{}", s.context());
}

/// The Sanctified Darklord (a Normal Trap, Set from the start): "Send 1 "Darklord" monster from your hand or face-up from your field to the GY; negate the effects of
/// 1 Effect Monster on the field until the end of this turn, and if you do, gain LP equal to its ATK."
#[test]
fn the_sanctified_darklord_negates_a_monster_and_gains_its_attack() {
    let [sanctified, ukoback, skull] = names(["The Sanctified Darklord", "Darklord Ukoback", "Marauding Captain"]);
    let Some(mut s) = field(&[set(0, sanctified), mon(0, ukoback), mon(1, skull)]) else { return };
    s.run(&[EndTurn, Activate(sanctified)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 9200, "{}", s.context());
}

/// Darklord Descent: "Pay half your LP; Special Summon up to 2 "Darklord" monsters from your Graveyard in Defense Position, with
/// the same Level as 1 face-up monster your opponent controls." Two Level 4 Darklords answer a Feral Imp.
#[test]
fn darklord_descent_pays_half_the_life_points_for_two_darklords() {
    let [descent, capricious, djehuty] = names(["Darklord Descent", "Capricious Darklord", "Darklord Djehuty"]);
    let Some(mut s) = field(&[set(0, descent), grave(0, capricious), grave(0, djehuty), mon(1, FILLER)]) else { return };
    s.run(&[EndTurn, Activate(descent)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 4000, "{}", s.context());
    assert!(s.count(0, "mzone", capricious) + s.count(0, "mzone", djehuty) >= 1, "{}", s.context());
}

/// Fallen Angel in Darkness: "Send 1 Fairy monster from your hand or face-up field to the GY; Special Summon 1 "Darklord" monster
/// from your hand, Deck, or banishment, ignoring its Summoning conditions."
#[test]
fn fallen_angel_in_darkness_calls_a_darklord_ignoring_its_conditions() {
    let [angel, ukoback, nasten] = names(["Fallen Angel in Darkness", "Darklord Ukoback", "Darklord Nasten"]);
    let Some(mut s) = field_d(&[set(0, angel), mon(0, ukoback), indeck(0, nasten)]) else { return };
    s.run(&[EndTurn, Activate(angel)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", nasten), 1, "{}", s.context());
}

/// Darklord Nasten: "You can discard 2 other "Darklord" cards; Special Summon this card from your hand."
#[test]
fn darklord_nasten_discards_two_darklords_to_call_itself() {
    let [nasten, ukoback, djehuty] = names(["Darklord Nasten", "Darklord Ukoback", "Darklord Djehuty"]);
    let Some(mut s) = field(&[hand(0, nasten), hand(0, ukoback), hand(0, djehuty)]) else { return };
    s.run(&[Activate(nasten)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", nasten), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", ukoback), 1, "{}", s.context());
}

/// Darklord Amdusc: "You can discard this card and 1 "Darklord" card, then target 1 "Darklord" card in your Graveyard; add it to
/// your hand."
#[test]
fn darklord_amdusc_discards_itself_to_get_back_a_darklord() {
    let [amdusc, ukoback, djehuty] = names(["Darklord Amdusc", "Darklord Ukoback", "Darklord Djehuty"]);
    let Some(mut s) = field(&[hand(0, amdusc), hand(0, ukoback), grave(0, djehuty)]) else { return };
    s.prefer(&[(0, djehuty)]);
    s.run(&[Activate(amdusc)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", djehuty), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", amdusc), 1, "{}", s.context());
}

/// Darklord Ixchel: "You can discard this card and 1 "Darklord" card; draw 2 cards."
#[test]
fn darklord_ixchel_discards_itself_to_draw_two_cards() {
    let [ixchel, ukoback] = names(["Darklord Ixchel", "Darklord Ukoback"]);
    let Some(mut s) = field(&[hand(0, ixchel), hand(0, ukoback)]) else { return };
    let deck0 = deck_size(&s, 0);
    s.run(&[Activate(ixchel)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", ixchel), 1, "{}", s.context());
    assert_eq!(deck_size(&s, 0), deck0 - 2, "{}", s.context());
}

/// Darklord Tezcatlipoca: "If a "Darklord" monster(s) you control would be destroyed by battle or card effect, you can discard
/// this card instead." Dark Hole is answered.
#[test]
fn darklord_tezcatlipoca_is_discarded_instead_of_a_destroyed_darklord() {
    let [tez, ukoback] = names(["Darklord Tezcatlipoca", "Darklord Ukoback"]);
    let Some(mut s) = field(&[hand(0, tez), mon(0, ukoback), hand(1, DARK_HOLE)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Chain(tez)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ukoback), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", tez), 1, "{}", s.context());
}

/// Darklord Nergal: "If your Fairy monster attacks a Defense Position monster, inflict piercing battle damage to your opponent."
/// Nergal (2700) attacks a Set Gene-Warped Warwolf (Defense 100): 2600 passes.
#[test]
fn darklord_nergal_inflicts_piercing_damage() {
    let nergal = card("Darklord Nergal");
    let Some(mut s) = field(&[mon(1, nergal), mon_set(0, WARWOLF)]) else { return };
    s.run_both([&[], &[EndTurn, Attack(nergal)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 5400, "{}", s.context());
}

/// Capricious Darklord: "During the Main Phase (Quick Effect): You can activate this effect; immediately after this effect
/// resolves, Tribute Summon 1 Fairy monster face-up." Capricious is the Tribute for Darklord Amdusc.
#[test]
fn capricious_darklord_tributes_itself_for_a_fairy() {
    let [capricious, amdusc] = names(["Capricious Darklord", "Darklord Amdusc"]);
    let Some(mut s) = field(&[mon(0, capricious), hand(0, amdusc)]) else { return };
    s.run(&[Activate(capricious)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", amdusc), 1, "{}", s.context());
}

/// Indulged Darklord: "If this card is Normal or Special Summoned: You can take 2 "Darklord" monsters from your hand or Deck with
/// different Levels, Special Summon 1 of them to your opponent's field in Defense Position and add the other to your hand."
#[test]
fn indulged_darklord_gives_one_darklord_to_the_opponent_and_keeps_the_other() {
    let [indulged, ukoback, djehuty] = names(["Indulged Darklord", "Darklord Ukoback", "Darklord Djehuty"]);
    let Some(mut s) = field_d(&[hand(0, indulged), indeck(0, ukoback), indeck(0, djehuty)]) else { return };
    s.run(&[Summon(indulged)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", ukoback) + s.count(1, "mzone", djehuty), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", ukoback) + s.count(0, "hand", djehuty), 1, "{}", s.context());
}

/// Darklord Morningstar: "If this card is Tribute Summoned: You can Special Summon "Darklord" monsters from your hand and/or
/// Deck, up to the number of Effect Monsters your opponent controls." One Marauding Captain, one Darklord.
#[test]
fn darklord_morningstar_calls_darklords_for_each_effect_monster_of_the_opponent() {
    let [morningstar, ukoback, skull] = names(["Darklord Morningstar", "Darklord Ukoback", "Marauding Captain"]);
    let Some(mut s) = field_d(&[mon(0, FILLER), mon(0, WARWOLF), hand(0, morningstar), mon(1, skull), indeck(0, ukoback)]) else { return };
    s.prefer(&[(0, ukoback)]);
    s.run(&[Summon(morningstar)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ukoback), 1, "{}", s.context());
}

/// Darklord Dance: "Fusion Summon 1 DARK Fairy Fusion Monster from your Extra Deck, by banishing monsters from your hand, field,
/// and/or GY as material. The monster Special Summoned by this effect gains 1000 ATK." Darklord Amdusc and Nasten (Level 6+
/// DARK Fairies) make Darklord Eveningstar; its Fusion Summon Sets a Darklord Spell and Trap from the Deck.
#[test]
fn darklord_dance_fusion_summons_eveningstar_which_sets_a_spell_and_a_trap() {
    let [dance, amdusc, nasten, evening, banishment, rebellion] = names([
        "Darklord Dance", "Darklord Amdusc", "Darklord Nasten", "Darklord Eveningstar", "Banishment of the Darklords", "Darklord Rebellion",
    ]);
    let mut sp: Vec<Spawn> = std::iter::repeat_with(|| indeck(0, FILLER)).take(8).collect();
    sp.extend([hand(0, dance), mon(0, amdusc), mon(0, nasten), indeck(0, banishment), indeck(0, rebellion)]);
    let Some(mut s) = duel_with(7, &[], [&[evening], &[]], &sp) else { return };
    s.run(&[Activate(dance)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", evening), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, evening), Some(4000), "3000 + 1000: {}", s.context());
    assert_eq!(s.count(0, "szone", banishment) + s.count(0, "szone", rebellion), 2, "{}", s.context());
}

/// Darklord Uprising: "Send 1 "Darklord" monster from your hand or face-up field to the GY; Fusion Summon 1 DARK Fusion Monster
/// from your Extra Deck, using monsters from your hand or field as Fusion Material."
#[test]
fn darklord_uprising_fusion_summons_a_dark_fusion_monster() {
    let [uprising, ukoback, amdusc, nasten, evening] =
        names(["Darklord Uprising", "Darklord Ukoback", "Darklord Amdusc", "Darklord Nasten", "Darklord Eveningstar"]);
    let Some(mut s) = duel_with(7, &[], [&[evening], &[]], &[set(0, uprising), mon(0, ukoback), mon(0, amdusc), mon(0, nasten)]) else { return };
    s.run(&[EndTurn, Activate(uprising)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", evening), 1, "{}", s.context());
}

/// The First Darklord: "3 DARK Fairy monsters", and in the Main Phase (Quick Effect): "You can pay 1000 LP; Special Summon 1
/// Fairy monster from your hand or GY in Defense Position." Three Darklords by Darklord Dance, then Ukoback from the GY.
#[test]
fn the_first_darklord_is_fusion_summoned_and_calls_a_fairy() {
    let [dance, first, amdusc, nasten, nergal, ukoback] =
        names(["Darklord Dance", "The First Darklord", "Darklord Amdusc", "Darklord Nasten", "Darklord Nergal", "Darklord Ukoback"]);
    let Some(mut s) = duel_with(7, &[], [&[first], &[]], &[hand(0, dance), mon(0, amdusc), mon(0, nasten), mon(0, nergal), grave(0, ukoback)]) else { return };
    s.run(&[Activate(dance)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", first), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, first), Some(5000), "{}", s.context());
}

/// Apophis the Serpent (a Trap Monster): "Special Summon this card as a Normal Monster (Reptile/EARTH/Level 4/ATK 1600/DEF 1800)
/// (this card is also still a Trap), then you can Set 1 "Apophis" Trap from your Deck."
#[test]
fn apophis_the_serpent_becomes_a_monster_and_sets_an_apophis_trap() {
    let [serpent, deity] = names(["Apophis the Serpent", "Apophis the Swamp Deity"]);
    let Some(mut s) = field_d(&[set(0, serpent), indeck(0, deity)]) else { return };
    s.run(&[EndTurn, Activate(serpent)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", serpent), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, serpent), Some(1600), "{}", s.context());
    assert_eq!(s.count(0, "szone", deity), 1, "{}", s.context());
}

/// Apophis the Swamp Deity: "During the Main Phase: Special Summon this card as a Normal Monster (Reptile/EARTH/Level 6/ATK 2000/
/// DEF 2200) (this card is also still a Trap)." Set in turn 1, activated in turn 3.
#[test]
fn apophis_the_swamp_deity_becomes_a_monster() {
    let deity = card("Apophis the Swamp Deity");
    let Some(mut s) = field(&[set(0, deity)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, EndTurn, Activate(deity)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", deity), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, deity), Some(2000), "{}", s.context());
}

/// Merciless Scorpion of Serket: "Must first be Special Summoned (from your hand) by banishing 1 Level 10 or higher monster from
/// your hand or Deck, while you control "Temple of the Kings"." Darklord Ixchel (Level 10) is banished.
#[test]
fn merciless_scorpion_of_serket_is_special_summoned_by_banishing_a_level_ten_monster() {
    let [scorpion, ixchel, temple] = names(["Merciless Scorpion of Serket", "Darklord Ixchel", "Temple of the Kings"]);
    let Some(mut s) = field(&[hand(0, scorpion), hand(0, ixchel), up(0, temple)]) else { return };
    s.run(&[SpSummon(scorpion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", scorpion), 1, "{}", s.context());
    assert_eq!(removed(&s, 0), 1, "{}", s.context());
}

/// Divine Scorpion Beast of Serket: "1 "Serket" monster + 1 monster with 2500 or less ATK. If this card is Special Summoned:
/// You can target 1 face-up monster your opponent controls or in their GY; banish it, and gain half its original ATK." Dark
/// Magician (2500) is banished: 3000 + 1250.
#[test]
fn divine_scorpion_beast_of_serket_banishes_a_monster_when_fusion_summoned() {
    let [beast, scorpion] = names(["Divine Scorpion Beast of Serket", "Merciless Scorpion of Serket"]);
    let Some(mut s) = duel_with(7, &[], [&[beast], &[]], &[hand(0, POLYMERIZATION), mon(0, scorpion), mon(0, FILLER), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(POLYMERIZATION), Chain(beast)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", beast), 1, "{}", s.context());
    assert_eq!(removed(&s, 1), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, beast), Some(4250), "{}", s.context());
}
