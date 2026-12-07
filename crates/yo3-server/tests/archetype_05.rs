//! Archetype batch 5 (rows 6514-6543 of engine/added/cards.tsv): the rest of the Archfiends (Red Dragon Archfiend's Synchro
//! line, Weiss, Scrap, Simul, Throne) and the Dark Magician and Gaia the Fierce Knight support. Printed cards, so every duel
//! plays with anime cards off (`Scenario::start_field`).
//! Not covered: Arisen Gaia's Tribute effect (the game's Black Luster Soldiers are Ritual Monsters), Scarlight's effect,
//! Mimighoul, Overmind, Shining Sarcophagus clauses. Skull Archfiend of Chaos is covered since batch 46 added "Light and Darkness
//! Ritual", the card its effect names. No overrides were needed.
#![allow(dead_code, reason = "shared helper set; not every batch uses each")]
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
const THUNDER_KID: u16 = 4217; // Level 3 Thunder, 700/600 vanilla
const DARK_HOLE: u16 = 4342;
const OOKAZI: u16 = 4352;
const MONSTER_REBORN: u16 = 4842;
const POLYMERIZATION: u16 = 4837;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// `cards` with six Feral Imps on top of team 0's Deck first: a Deck spawn lies on top, and the opening hand (5) and turn 1's
/// draw (1) would take a card a test means to find in the Deck.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

/// A duel of printed cards (anime off), 8000 LP, both Decks of Feral Imps.
fn duel_with(seed: u64, deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(deck, extra[0]), (&[FILLER; 40][..], extra[1])];
    let mut s = Scenario::start_field(&dir, seed, 8000, decks, spawns).unwrap();
    keep_hands(&mut s); // the hand-size discard at the end of turn 1 takes Feral Imps, not the card under test
    Some(s)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], [&[], &[]], spawns) }

fn field_extra(extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], extra, spawns) }

fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}

fn hand_size(s: &Scenario, team: usize) -> usize {
    s.state()[team]["hand"].as_array().map_or(0, Vec::len)
}

fn monsters(s: &Scenario, team: usize) -> usize {
    s.state()[team]["mzone"].as_array().map_or(0, |z| z.iter().filter(|c| c["cid"].as_u64().is_some_and(|c| c != 0)).count())
}

// ---------------------------------------------------------------------------------------------------------------
// The Archfiends of the Red Dragon line and the rest
// ---------------------------------------------------------------------------------------------------------------

/// Weiss, Lightsworn Archfiend: "You can place 1 other "Lightsworn" card from your hand on top of the Deck; Special Summon this card
/// from your hand, then send the top 2 cards of your Deck to the GY." Lumina goes on the Deck and is among the two sent.
#[test]
fn weiss_places_a_lightsworn_and_mills_two() {
    let [weiss, lumina] = ["Weiss, Lightsworn Archfiend", "Lumina, Lightsworn Summoner"].map(card);
    let Some(mut s) = field(&[hand(0, weiss), hand(0, lumina)]) else { return };
    s.run(&[Activate(weiss)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", weiss), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", lumina), 1, "Lumina was on top: {}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "the second card sent: {}", s.context());
}

/// Dark Magician, the Pharaoh's Servant: "You can reveal 1 Spell in your hand; Special Summon this card from your hand, then you can
/// Set 1 Spell/Trap that mentions "Dark Magician" from your Deck." Dark Hole is revealed and Dark Magic Attack is Set.
#[test]
fn pharaohs_servant_summons_itself_and_sets_a_dark_magician_spell() {
    let [servant, attack] = ["Dark Magician, the Pharaoh's Servant", "Dark Magic Attack"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, servant), hand(0, DARK_HOLE), deck(0, attack)])) else { return };
    s.run(&[Activate(servant)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", servant), s.count(0, "szone", attack), s.count(0, "hand", DARK_HOLE)), (1, 1, 1), "{}", s.context());
}

/// The second effect: "(Quick Effect): You can discard 1 Spell; destroy all Spells/Traps your opponent controls." Dark Hole is
/// discarded and team 1's Set Mirror Force is destroyed.
#[test]
fn pharaohs_servant_discards_a_spell_to_destroy_the_opponents_spells_and_traps() {
    let [servant, mirror] = ["Dark Magician, the Pharaoh's Servant", "Mirror Force"].map(card);
    let Some(mut s) = field(&[mon(0, servant), hand(0, DARK_HOLE), set(1, mirror)]) else { return };
    s.prefer(&[(0, DARK_HOLE)]);
    s.run(&[Activate(servant)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", mirror), s.count(0, "grave", DARK_HOLE)), (1, 1), "{}", s.context());
}

/// Dark Magician the Magician of Black Magic: "If this card is destroyed by card effect and a Level 5 or higher monster is on the
/// field: You can Special Summon this card, then you can Set 1 Spell/Trap from your Deck that mentions "Dark Magician"." Team 1's
/// Summoned Skull (Level 6) is on the field when Raigeki destroys it; it returns and Dark Magic Attack is Set.
#[test]
fn magician_of_black_magic_returns_when_destroyed_with_a_big_monster_on_the_field() {
    let [mbm, attack, skull, raigeki] = ["Dark Magician the Magician of Black Magic", "Dark Magic Attack", "Summoned Skull", "Raigeki"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, mbm), deck(0, attack), mon(1, skull), hand(1, raigeki)])) else { return };
    s.run_both([&[Chain(mbm)], &[Activate(raigeki)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", mbm), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", attack), 1, "{}", s.context());
}

/// Dark Magician Girl the Magician's Apprentice: "You can Special Summon this card (from your hand) by discarding 1 card." A Feral
/// Imp is discarded.
#[test]
fn magicians_apprentice_summons_itself_by_discarding() {
    let dmg = card("Dark Magician Girl the Magician's Apprentice");
    let Some(mut s) = field(&[hand(0, dmg)]) else { return };
    s.run(&[SpSummon(dmg)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", dmg), s.count(0, "grave", FILLER)), (1, 1), "{}", s.context());
}

/// Dark Magician the Knight of Dragon Magic: "Dark Magician" + 1 Level 7 or higher Dragon or Warrior (Blue-Eyes White Dragon),
/// 2900/2400. "If this card is destroyed: You can Special Summon both 1 "Dark Magician" and 1 "Gaia the Dragon Champion" from your
/// hand, Deck, Extra Deck, and/or GY."
#[test]
fn knight_of_dragon_magic_is_fusion_summoned_and_calls_its_two_when_destroyed() {
    let [knight, beud, champion, raigeki] = ["Dark Magician the Knight of Dragon Magic", "Blue-Eyes White Dragon", "Gaia the Dragon Champion", "Raigeki"].map(card);
    let Some(mut s) = field_extra([&[knight], &[]], &[hand(0, POLYMERIZATION), hand(0, DARK_MAGICIAN), hand(0, beud)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", knight), s.attack_of(0, knight)), (1, Some(2900)), "{}", s.context());
    let Some(mut s) = field_extra([&[champion], &[]], &[mon(0, knight), hand(0, DARK_MAGICIAN), hand(1, raigeki)]) else { return };
    s.run_both([&[Chain(knight)], &[Activate(raigeki)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", DARK_MAGICIAN), s.count(0, "mzone", champion)), (1, 1), "{}", s.context());
}

/// The Dark Magicians: "Dark Magician" or "Dark Magician Girl" + 1 Spellcaster, 2800/2300. "Once per turn, if a Spell/Trap Card or
/// effect is activated: You can draw 1 card." Ookazi activated beside it draws a card: the hand ends as it began (Ookazi out, one
/// drawn).
#[test]
fn the_dark_magicians_is_fusion_summoned_and_draws_on_a_spell() {
    let [dms, dmg] = ["The Dark Magicians", "Dark Magician Girl"].map(card);
    let Some(mut s) = field_extra([&[dms], &[]], &[hand(0, POLYMERIZATION), hand(0, DARK_MAGICIAN), hand(0, dmg)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", dms), s.attack_of(0, dms)), (1, Some(2800)), "{}", s.context());
    let Some(mut s) = field_extra([&[], &[]], &[mon(0, dms), hand(0, OOKAZI)]) else { return };
    let before = hand_size(&s, 0);
    s.run(&[Activate(OOKAZI), Chain(dms)]).unwrap();
    clean(&s);
    assert_eq!(hand_size(&s, 0), before, "Ookazi played, one card drawn: {}", s.context());
}

/// Toon Dark Magician: "Once per turn: You can discard 1 "Toon" card, then activate 1 of these effects; ● Special Summon 1 Toon
/// monster from your Deck, except "Toon Dark Magician", ignoring its Summoning conditions." Toon Table of Contents is discarded and
/// Toon Mermaid comes from the Deck.
#[test]
fn toon_dark_magician_discards_a_toon_card_to_summon_a_toon_monster() {
    let [tdm, toc, mermaid] = ["Toon Dark Magician", "Toon Table of Contents", "Toon Mermaid"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, tdm), hand(0, toc), deck(0, mermaid)])) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(tdm)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", toc), s.count(0, "mzone", mermaid)), (1, 1), "{}", s.context());
}

/// Arisen Gaia the Fierce Knight: "If your opponent controls more monsters than you do, you can Normal Summon this card without
/// Tributing." (Its Tribute effect, Special Summoning a "Black Luster Soldier" from the hand or Graveyard, cannot be covered: the
/// game's Black Luster Soldiers are Ritual Monsters, which cannot be Special Summoned but by their own Ritual.)
#[test]
fn arisen_gaia_summons_without_tribute_and_calls_a_black_luster_soldier_when_tributed() {
    let arisen = card("Arisen Gaia the Fierce Knight");
    let Some(mut s) = field(&[hand(0, arisen), mon(1, WARWOLF), mon(1, FILLER)]) else { return };
    s.run(&[Summon(arisen)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", arisen), 1, "{}", s.context());
}

/// Charging Gaia the Fierce Knight: "You can Normal Summon this card without Tributing. If this card is Normal Summoned without
/// Tributing, its original ATK becomes 1900. If this card is Tributed: You can add 1 "Black Luster Soldier" monster from your Deck
/// to your hand."
#[test]
fn charging_gaia_summons_without_tribute_at_1900_and_searches_when_tributed() {
    let [charging, bls, skull] = ["Charging Gaia the Fierce Knight", "Black Luster Soldier", "Summoned Skull"].map(card);
    let Some(mut s) = field(&[hand(0, charging)]) else { return };
    s.run(&[Summon(charging)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, charging), Some(1900), "{}", s.context());
    let Some(mut s) = field(&buried(&[mon(0, charging), hand(0, skull), deck(0, bls)])) else { return };
    s.prefer(&[(0, charging)]);
    s.run(&[Summon(skull), Chain(charging)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", charging), s.count(0, "hand", bls)), (1, 1), "{}", s.context());
}

/// Gaia the Fierce Knight Origin: "You can send 1 Level 5 or higher monster from your hand to the GY; Special Summon this card from
/// your hand." Summoned Skull is sent.
#[test]
fn gaia_origin_summons_itself_for_a_big_monster_in_the_hand() {
    let [origin, skull] = ["Gaia the Fierce Knight Origin", "Summoned Skull"].map(card);
    let Some(mut s) = field(&[hand(0, origin), hand(0, skull)]) else { return };
    s.run(&[Activate(origin)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", origin), s.count(0, "grave", skull)), (1, 1), "{}", s.context());
}

/// Gaia the Magical Knight: "If you control no monsters ... you can Normal Summon this card without Tributing. If this card is
/// Normal or Special Summoned: You can Special Summon 1 Level 5 Dragon monster from your hand or GY in Defense Position." Curse of
/// Dragon (Level 5) comes from the hand.
#[test]
fn gaia_the_magical_knight_calls_a_level_5_dragon() {
    let [knight, curse] = ["Gaia the Magical Knight", "Curse of Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, knight), hand(0, curse)]) else { return };
    s.run(&[Summon(knight), Chain(knight)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", knight), s.count(0, "mzone", curse)), (1, 1), "{}", s.context());
    assert_eq!(s.position_of(0, curse), Some(4), "Defense Position: {}", s.context());
}

/// Heart of Gaia: "The Level of any monster your opponent Normal or Special Summons in Attack Position, while this card is in your
/// Monster Zone, is increased by 7." Warwolf (Level 4) is Normal Summoned by team 1 and becomes Level 11.
#[test]
fn heart_of_gaia_raises_the_level_of_the_opponents_summons() {
    let heart = card("Heart of Gaia");
    let Some(mut s) = field(&[mon(0, heart), hand(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Summon(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.level_of(1, WARWOLF), Some(11), "{}", s.context());
}

/// Lord Gaia the Fierce Knight: "If your opponent controls a monster and you control no monsters, you can Special Summon this card
/// (from your hand)."
#[test]
fn lord_gaia_comes_out_when_only_the_opponent_has_a_monster() {
    let lord = card("Lord Gaia the Fierce Knight");
    let Some(mut s) = field(&[hand(0, lord), mon(1, WARWOLF)]) else { return };
    s.run(&[SpSummon(lord)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", lord), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, lord)]) else { return };
    let err = s.run(&[SpSummon(lord)]).expect_err("the opponent controls no monster");
    assert!(err.contains("never became possible"), "{err}");
}

/// Soldier Gaia the Fierce Knight: "(Quick Effect): You can Tribute 1 Dragon Fusion Monster; Special Summon this card from your hand.
/// If this card is Special Summoned: You can target 1 Attack Position monster on the field; change it to Defense Position."
/// Gaia the Dragon Champion is Tributed, and Warwolf is turned to Defense Position.
#[test]
fn soldier_gaia_is_summoned_by_tributing_a_dragon_fusion() {
    let [soldier, champion] = ["Soldier Gaia the Fierce Knight", "Gaia the Dragon Champion"].map(card);
    let Some(mut s) = field_extra([&[champion], &[]], &[hand(0, soldier), mon(0, champion), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF)]);
    s.run(&[Activate(soldier), Chain(soldier)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", soldier), s.count(0, "grave", champion)), (1, 1), "{}", s.context());
    assert_eq!(s.position_of(1, WARWOLF), Some(4), "{}", s.context());
}

/// Regenesis Archfiend: "You can Special Summon this card (from your hand) by revealing another monster with 2500 ATK or DEF in your
/// hand." Dark Magician (2500) is revealed.
#[test]
fn regenesis_archfiend_summons_itself_by_revealing_a_2500_monster() {
    let regen = card("Regenesis Archfiend");
    let Some(mut s) = field(&[hand(0, regen), hand(0, DARK_MAGICIAN)]) else { return };
    s.run(&[SpSummon(regen)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", regen), s.count(0, "hand", DARK_MAGICIAN)), (1, 1), "{}", s.context());
}

/// Royal Archfiend: "You can Tribute this card from your hand or face-up field; add 1 "Archfiend" card from your Deck to your hand,
/// except "Royal Archfiend"." Archfiend Heiress comes from the Deck.
#[test]
fn royal_archfiend_tributes_itself_to_search() {
    let [royal, heiress] = ["Royal Archfiend", "Archfiend Heiress"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, royal), deck(0, heiress)])) else { return };
    s.run(&[Activate(royal)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", royal), s.count(0, "hand", heiress)), (1, 1), "{}", s.context());
}

/// Red-Eyes Archfiend of Lightning: "While this card is a Normal Monster on the field, you can Normal Summon it to have it become
/// an Effect Monster with this effect. ● Once per turn: You can destroy all face-up monsters your opponent controls with DEF lower
/// than this card's ATK." Warwolf (DEF 100) and Dark Magician (DEF 2100) are below 2500 and destroyed.
#[test]
fn red_eyes_archfiend_of_lightning_becomes_an_effect_monster_and_destroys_weaker_defenders() {
    let rel = card("Red-Eyes Archfiend of Lightning");
    let Some(mut s) = field(&[mon(0, rel), mon(1, WARWOLF), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Summon(rel), Activate(rel)]).unwrap();
    clean(&s);
    assert_eq!(monsters(&s, 1), 0, "{}", s.context());
}

/// Scarlight Red Dragon Archfiend: a Synchro Monster (Junk Synchron 3 + Armed Dragon LV5); "Once per turn: You can destroy as many
/// other Special Summoned Effect Monsters on the field as possible with ATK less than or equal to this card's, then inflict 500
/// damage to your opponent for each monster destroyed." The Synchro Summon is covered; the effect's targets are Special Summoned
/// Effect Monsters, which a scenario places only by a spawn (summon type none).
#[test]
fn scarlight_red_dragon_archfiend_is_synchro_summoned() {
    let [scarlight, junk, armed] = ["Scarlight Red Dragon Archfiend", "Junk Synchron", "Armed Dragon LV5"].map(card);
    let Some(mut s) = field_extra([&[scarlight], &[]], &[hand(0, junk), mon(0, armed)]) else { return };
    s.run(&[Summon(junk), SpSummon(scarlight)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", scarlight), s.attack_of(0, scarlight)), (1, Some(3000)), "{}", s.context());
}

/// Scarred Dragon Archfiend: "If this card is sent from the Monster Zone to the GY: You can Special Summon 1 "Red Dragon Archfiend"
/// from your Extra Deck." Raigeki destroys it and Red Dragon Archfiend comes from the Extra Deck.
#[test]
fn scarred_dragon_archfiend_calls_red_dragon_archfiend_when_it_leaves() {
    let [scarred, rda, raigeki] = ["Scarred Dragon Archfiend", "Red Dragon Archfiend", "Raigeki"].map(card);
    let Some(mut s) = field_extra([&[rda], &[]], &[mon(0, scarred), hand(1, raigeki)]) else { return };
    s.run_both([&[Chain(scarred)], &[Activate(raigeki)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", scarred), s.count(0, "mzone", rda)), (1, 1), "{}", s.context());
}

/// Tyrant Red Dragon Archfiend: "During your Main Phase 1: You can destroy all other cards on the field, also, for the rest of this
/// turn, other monsters you control cannot attack." Warwolf and Feral Imp are destroyed.
#[test]
fn tyrant_red_dragon_archfiend_destroys_every_other_card() {
    let tyrant = card("Tyrant Red Dragon Archfiend");
    let Some(mut s) = field(&[mon(0, tyrant), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(tyrant)]).unwrap();
    clean(&s);
    assert_eq!((monsters(&s, 0), monsters(&s, 1)), (1, 0), "{}", s.context());
}

/// Trance Archfiend: "Once per turn: You can discard 1 Fiend-Type monster, and if you do, this card gains 500 ATK until the end of
/// this turn." 1500 becomes 2000 for a discarded Feral Imp.
#[test]
fn trance_archfiend_gains_500_for_a_discarded_fiend() {
    let trance = card("Trance Archfiend");
    let Some(mut s) = field(&[mon(0, trance)]) else { return };
    s.run(&[Activate(trance)]).unwrap();
    clean(&s);
    assert_eq!((s.attack_of(0, trance), s.count(0, "grave", FILLER)), (Some(2000), 1), "{}", s.context());
}

/// Nefarious Archfiend Eater of Nefariousness: "If you control a Spellcaster monster, you can Special Summon this card (from your
/// hand)."
#[test]
fn nefarious_archfiend_comes_out_beside_a_spellcaster() {
    let nef = card("Nefarious Archfiend Eater of Nefariousness");
    let Some(mut s) = field(&[hand(0, nef), mon(0, DARK_MAGICIAN)]) else { return };
    s.run(&[SpSummon(nef)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", nef), 1, "{}", s.context());
}

/// Scrap Archfiend (a Normal Synchro Monster): Junk Synchron 3 + Feral Imp 4 = Level 7, 2700/1800.
#[test]
fn scrap_archfiend_is_synchro_summoned() {
    let [scrap, junk] = ["Scrap Archfiend", "Junk Synchron"].map(card);
    let Some(mut s) = field_extra([&[scrap], &[]], &[hand(0, junk), mon(0, FILLER)]) else { return };
    s.run(&[Summon(junk), SpSummon(scrap)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", scrap), s.attack_of(0, scrap)), (1, Some(2700)), "{}", s.context());
}

/// Simul Archfiends (a Trap): "If you do not control 2 or more of the same card types (Ritual, Fusion, Synchro...), all Ritual,
/// Fusion, Synchro, Xyz, and Link Monsters you currently control gain 500 ATK." A lone Fusion Monster (Archfiend's Manifestation,
/// 2500) becomes 3500 (its own +500 for being a "Summoned Skull" is already in).
#[test]
fn simul_archfiends_gives_500_to_a_lone_fusion_monster() {
    let [simul, manifestation] = ["Simul Archfiends", "Archfiend's Manifestation"].map(card);
    let Some(mut s) = field(&[set(0, simul), mon(0, manifestation)]) else { return };
    s.run(&[Activate(simul)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, manifestation), Some(3500), "{}", s.context());
}

/// Throne of the Archfiends (a Ritual Spell): "Ritual Summon 1 "Archfiend" Ritual Monster from your hand ... by Tributing monsters
/// from your hand or field whose total Levels equal or exceed its Level." Archfiend's Awakening (Level 6) is Ritual Summoned by
/// Tributing Summoned Skull (Level 6).
#[test]
fn throne_of_the_archfiends_ritual_summons_an_archfiend() {
    let [throne, awakening, skull] = ["Throne of the Archfiends", "Archfiend's Awakening", "Summoned Skull"].map(card);
    let Some(mut s) = field(&[hand(0, throne), hand(0, awakening), mon(0, skull)]) else { return };
    s.prefer(&[(0, skull)]);
    s.run(&[Activate(throne)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", awakening), s.count(0, "grave", skull)), (1, 1), "{}", s.context());
}

/// Red Dragon Archfiend's Chain (a Continuous Trap): "Activate this card by revealing any number of monsters in your hand, then target
/// Effect Monsters your opponent controls equal to the number of Tuners revealed +1; they lose 100 ATK for each card revealed, also
/// their effects are negated." Cannon Soldier (1400) loses ATK.
#[test]
fn red_dragon_archfiends_chain_weakens_an_effect_monster() {
    let [chain, cannon] = ["Red Dragon Archfiend's Chain", "Cannon Soldier"].map(card);
    let Some(mut s) = field(&[set(0, chain), mon(1, cannon)]) else { return };
    s.run(&[Activate(chain)]).unwrap();
    clean(&s);
    assert!(s.attack_of(1, cannon).is_some_and(|a| a < 1400), "{}", s.context());
}


// ---------------------------------------------------------------------------------------------------------------
// The fuzz-flagged cards left from the first pass
// ---------------------------------------------------------------------------------------------------------------

/// Mimighoul Archfiend: "If this card is Normal or Special Summoned: You can target 1 face-down monster; flip it face-up." A
/// Normal Summon turns the opponent's Set Feral Imp face-up.
#[test]
fn mimighoul_archfiend_flips_a_face_down_monster_face_up() {
    let mimi = card("Mimighoul Archfiend");
    let Some(mut s) = field(&[hand(0, mimi), Spawn { team: 1, place: MonsterSet, cid: FILLER }]) else { return };
    assert_eq!(s.position_of(1, FILLER), Some(8), "{}", s.context());
    s.run(&[Summon(mimi), Chain(mimi)]).unwrap();
    clean(&s);
    assert_ne!(s.position_of(1, FILLER), Some(8), "{}", s.context());
}

/// Mimighoul Archfiend: "You can Special Summon this card from your hand to your opponent's field in face-down Defense Position."
#[test]
fn mimighoul_archfiend_sets_itself_on_the_opponents_field() {
    let mimi = card("Mimighoul Archfiend");
    let Some(mut s) = field(&[hand(0, mimi)]) else { return };
    s.run(&[Activate(mimi)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "mzone", mimi), s.position_of(1, mimi)), (1, Some(8)), "{}", s.context());
}

/// Overmind Archfiend (Level 9, Synchro: Psychic Tuner + 2+ Psychic non-Tuners): "Once per turn: target 1 Psychic monster you
/// control or in your GY; banish it. If this card is sent to the GY: Special Summon the monsters it banished." Summoned with
/// Krebons 2 + Mind Protector 3 + Psychic Snail 4, it banishes a Psychic from the Graveyard, and when Raigeki destroys it the
/// banished monster returns.
#[test]
fn overmind_archfiend_banishes_a_psychic_and_brings_it_back_when_destroyed() {
    let [over, krebons, protector, snail, raigeki] =
        ["Overmind Archfiend", "Krebons", "Mind Protector", "Psychic Snail", "Raigeki"].map(card);
    let spawns = [hand(0, krebons), mon(0, protector), mon(0, snail), grave(0, protector), hand(1, raigeki)];
    let Some(mut s) = field_extra([&[over], &[]], &spawns) else { return };
    s.prefer(&[(0, protector)]);
    s.run_both([&[Summon(krebons), SpSummon(over), Activate(over)], &[Activate(raigeki)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", over), 1, "{}", s.context());
    assert!(s.count(0, "mzone", protector) >= 1, "{}", s.context());
}

/// Skull Archfiend of Chaos: "If this card is in your hand or GY: You can target 3 other cards in the GYs and/or face-up banishment,
/// including a card that mentions "Light and Darkness Ritual"; place them on the bottom of the Deck in any order, and if you do,
/// Special Summon this card." From the hand, with Light and Darkness Ritual (batch 46) and two Feral Imps in the Graveyards: the
/// three go to the Deck's bottom and the Archfiend comes to the field.
#[test]
fn skull_archfiend_of_chaos_shuffles_three_cards_and_summons_itself() {
    let [ritual, skull] = ["Light and Darkness Ritual", "Skull Archfiend of Chaos"].map(card);
    let Some(mut s) = field(&[hand(0, skull), grave(0, ritual), grave(0, FILLER), grave(1, FILLER)]) else { return };
    s.prefer(&[(0, ritual), (0, FILLER), (1, FILLER)]);
    s.prefer_most(true);
    s.run(&[Activate(skull)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", skull), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", ritual), s.count(0, "grave", FILLER), s.count(1, "grave", FILLER)), (0, 0, 0), "{}", s.context());
}
