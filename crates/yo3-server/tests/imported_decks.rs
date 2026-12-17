//! Cards an imported EDOPro deck needed (rows 8138-8149 of engine/added/cards.tsv): Peropero Cerperus, Galaxy Cyclone, Elder
//! Entity Norden, PSY-Framelord Omega, Odd-Eyes Meteorburst Dragon, Clear Wing Synchro Dragon, Burning Soul and Jar of
//! Avarice as printed (and Clear Wing's and Burning Soul's anime versions), and the anime-only Magician's Library, Spell
//! Books from the Pot, Card of Compensation and Heaven's Lost Property (anime cards on). Each effect goes through the real
//! core with both seats' client models checked after every step.
//! Not playable here: Odd-Eyes Meteorburst Dragon's Special Summon from the Pendulum Zone (the game has none, so it is never
//! offered); Norden's Xyz Materials (two Synchro Monsters do).
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const BASIC_INSECT: u16 = 4056; // a Level 2 Insect, 500/700, no effect
const MUMMY: u16 = 5420; // Giant Axe Mummy: Level 5, 1700/2000
const NITRO: u16 = 7700; // Nitro Synchron: a Level 2 Tuner
const GAIA: u16 = 7697; // Gaia Knight, the Force of Earth: a Level 6 Synchro Monster, 2600/800, no effect
const MAN_EATER_BUG: u16 = 4507; // FLIP: target 1 monster on the field; destroy it
const ENVOY: u16 = 5835; // Black Luster Soldier - Envoy of the Beginning: Level 8, 3000 ATK, banishes a monster once a turn
const POT_OF_GREED: u16 = 4844;
const POLYMERIZATION: u16 = 4837;
const TRIBUTE_TO_THE_DOOMED: u16 = 4856; // discard 1 card; target 1 monster on the field; destroy it
const BANNER_OF_COURAGE: u16 = 5538; // a Continuous Spell

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn mon_set(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterSet, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }
fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// Team 0's Deck has `bottom` at its very bottom (out of the opening hand and the first draws).
fn duel(anime: bool, bottom: &[u16], extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let mine: Vec<u16> = bottom.iter().copied().chain(std::iter::repeat_n(FILLER, 40 - bottom.len())).collect();
    let decks = [(&mine[..], extra), (&[FILLER; 40][..], &[][..])];
    let start = if anime { Scenario::start_anime_field } else { Scenario::start_field };
    let mut s = start(&dir, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard takes Feral Imps
    Some(s)
}
fn printed(spawns: &[Spawn]) -> Option<Scenario> { duel(false, &[], &[], spawns) }
fn anime(spawns: &[Spawn]) -> Option<Scenario> { duel(true, &[], &[], spawns) }

/// Whether the idle prompt now offers this card in that list.
fn offers(s: &Scenario, list: &str, cid: u16) -> bool {
    s.prompt()[list].as_array().is_some_and(|v| v.iter().any(|c| c["cid"] == cid))
}

/// Peropero Cerperus: "If you take damage by battle or an opponent's card effect while this card is in the GY: You can banish
/// this card from the GY, then target 1 card on the field; destroy it."
#[test]
fn peropero_cerperus_answers_battle_damage_from_the_graveyard() {
    let cerperus = card("Peropero Cerperus");
    let Some(mut s) = printed(&[grave(0, cerperus), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, WARWOLF), (0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn, Chain(cerperus)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 6000, "{}", s.context());
    assert_eq!((s.count(0, "removed", cerperus), s.count(1, "grave", WARWOLF)), (1, 1), "banished, and the attacker destroyed: {}", s.context());
}

/// Galaxy Cyclone: "Target 1 Set Spell/Trap on the field; destroy it. During your Main Phase, except the turn this card was
/// sent to the GY: You can banish this card from your GY, then target 1 face-up Spell/Trap on the field; destroy it."
#[test]
fn galaxy_cyclone_takes_a_set_card_then_a_face_up_one_on_a_later_turn() {
    let cyclone = card("Galaxy Cyclone");
    let Some(mut s) = printed(&[hand(0, cyclone), set(1, POT_OF_GREED), spell(1, BANNER_OF_COURAGE)]) else { return };
    s.run(&[Activate(cyclone)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", POT_OF_GREED), s.count(1, "szone", BANNER_OF_COURAGE)), (1, 1), "the Set card only: {}", s.context());
    assert!(!offers(&s, "activates", cyclone), "not the turn it went to the Graveyard: {}", s.context());
    s.run(&[EndTurn, Activate(cyclone)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", cyclone), s.count(1, "grave", BANNER_OF_COURAGE)), (1, 1), "{}", s.context());
}

/// Elder Entity Norden: "1 Synchro or Xyz Monster + 1 Synchro or Xyz Monster. When this card is Special Summoned from the
/// Extra Deck: You can target 1 Level 4 or lower monster in your GY; Special Summon it, but its effects are negated, also
/// banish it when this card leaves the field."
#[test]
fn elder_entity_norden_brings_a_monster_back_and_takes_it_along() {
    let norden = card("Elder Entity Norden");
    let spawns = [hand(0, POLYMERIZATION), hand(0, TRIBUTE_TO_THE_DOOMED), mon(0, GAIA), mon(0, GAIA), grave(0, WARWOLF)];
    let Some(mut s) = duel(false, &[], &[norden], &spawns) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", norden), s.count(0, "mzone", WARWOLF), s.count(0, "grave", GAIA)), (1, 1, 2), "{}", s.context());
    s.prefer(&[(0, norden), (0, FILLER)]);
    s.run(&[Activate(TRIBUTE_TO_THE_DOOMED)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", norden), s.count(0, "removed", WARWOLF)), (1, 1), "Norden left, the monster is banished: {}", s.context());
}

/// PSY-Framelord Omega, Synchro Summoned (a Level 2 Tuner, 4 and 2): "banish both this face-up card from the field and 1
/// random card from your opponent's hand, face-up, until your next Standby Phase."
#[test]
fn psy_framelord_omega_leaves_with_a_card_of_the_opponents_hand_and_comes_back() {
    let omega = card("PSY-Framelord Omega");
    let Some(mut s) = duel(false, &[], &[omega], &[mon(0, NITRO), mon(0, WARWOLF), mon(0, BASIC_INSECT)]) else { return };
    s.run(&[SpSummon(omega)]).unwrap();
    let held = s.count(1, "hand", FILLER);
    s.run(&[Activate(omega)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", omega), s.count(1, "removed", FILLER), s.count(1, "hand", FILLER)), (1, 1, held - 1), "{}", s.context());
    s.run(&[EndTurn, EndTurn]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", omega), s.count(1, "removed", FILLER)), (1, 0), "both back: {}", s.context());
}

/// PSY-Framelord Omega: "during your opponent's Standby Phase: You can target 1 banished card; return it to the GY", and in
/// the Graveyard "You can target 1 other card in the GY; shuffle both that card and this card from the GY into the Deck."
#[test]
fn psy_framelord_omega_returns_banished_cards_and_itself() {
    let omega = card("PSY-Framelord Omega");
    let Some(mut s) = printed(&[mon(0, omega), banished(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(omega)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "removed", WARWOLF), s.count(1, "grave", WARWOLF)), (0, 1), "{}", s.context());

    let Some(mut s) = printed(&[grave(0, omega), grave(0, WARWOLF)]) else { return };
    s.run(&[Activate(omega)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "extra", omega), s.count(0, "grave", omega), s.count(0, "grave", WARWOLF)), (1, 0, 0), "{}", s.context());
}

/// Odd-Eyes Meteorburst Dragon (Level 7): "Monsters in your opponent's possession cannot activate their effects during the
/// Battle Phase." Man-Eater Bug, attacked face-down, doesn't destroy anything; without the Dragon it destroys the attacker.
#[test]
fn odd_eyes_meteorburst_dragon_silences_the_battle_phase() {
    let meteor = card("Odd-Eyes Meteorburst Dragon");
    let Some(mut s) = printed(&[mon(0, WARWOLF), mon_set(1, MAN_EATER_BUG)]) else { return };
    s.prefer(&[(1, WARWOLF), (0, FILLER), (1, FILLER)]);
    s.run(&[EndTurn, Attack(WARWOLF), EndTurn]).unwrap();
    assert_eq!(s.count(0, "grave", WARWOLF), 1, "the control: the FLIP effect took the attacker: {}", s.context());

    let Some(mut s) = duel(false, &[], &[meteor], &[mon(0, NITRO), mon(0, MUMMY), mon_set(1, MAN_EATER_BUG)]) else { return };
    s.prefer(&[(1, meteor), (0, FILLER), (1, FILLER)]);
    s.run(&[SpSummon(meteor), EndTurn, Attack(meteor), EndTurn]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", MAN_EATER_BUG), s.count(0, "mzone", meteor)), (1, 1), "{}", s.context());
}

/// Clear Wing Synchro Dragon: "when another Level 5 or higher monster activates its effect on the field: You can negate the
/// activation, and if you do, destroy it", then "this card gains ATK equal to the destroyed monster's original ATK until the
/// end of this turn". Its anime version does the same by its own script.
#[test]
fn clear_wing_synchro_dragon_negates_a_big_monsters_effect_and_takes_its_atk() {
    let wing = card("Clear Wing Synchro Dragon");
    for start in [printed, anime] {
        let Some(mut s) = start(&[mon(0, wing), mon(1, ENVOY)]) else { return };
        s.run_both([&[EndTurn, Chain(wing)], &[Activate(ENVOY)]]).unwrap();
        clean(&s);
        assert_eq!((s.count(0, "mzone", wing), s.count(1, "grave", ENVOY)), (1, 1), "{}", s.context());
        assert_eq!(s.attack_of(0, wing), Some(2500 + 3000), "{}", s.context());
    }
}

/// Burning Soul, as printed: "If you control a Level 8 or higher Synchro Monster: Add 1 card from your GY to your hand ...
/// then, immediately after this effect resolves, Synchro Summon using monsters you control as material." Its anime version
/// only adds the card, with no condition.
#[test]
fn burning_soul_recovers_a_card_and_synchro_summons() {
    let (soul, omega) = (card("Burning Soul"), card("PSY-Framelord Omega"));
    let materials = [hand(0, soul), grave(0, POT_OF_GREED), mon(0, NITRO), mon(0, WARWOLF)];
    let Some(s) = duel(false, &[], &[GAIA], &materials) else { return };
    assert!(!offers(&s, "activates", soul), "no Level 8 Synchro Monster: {}", s.context());

    let spawns: Vec<Spawn> = materials.into_iter().chain([mon(0, omega)]).collect();
    let Some(mut s) = duel(false, &[], &[GAIA], &spawns) else { return };
    s.run(&[Activate(soul)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", POT_OF_GREED), s.count(0, "mzone", GAIA), s.count(0, "mzone", omega)), (1, 1, 1), "{}", s.context());

    let Some(mut s) = anime(&[hand(0, soul), grave(0, POT_OF_GREED)]) else { return };
    s.run(&[Activate(soul)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", POT_OF_GREED), s.count(0, "grave", soul)), (1, 1), "{}", s.context());
}

/// Jar of Avarice: "Target 5 cards in your GY, except "Jar of Avarice"; shuffle all 5 into the Deck, then draw 1 card."
#[test]
fn jar_of_avarice_shuffles_five_and_draws() {
    let jar = card("Jar of Avarice");
    let Some(s) = printed(&[set(0, jar), grave(0, WARWOLF), grave(0, WARWOLF), grave(0, WARWOLF), grave(0, WARWOLF)]) else { return };
    assert!(!offers(&s, "activates", jar), "four cards aren't enough: {}", s.context());
    let Some(mut s) = printed(&[set(0, jar), grave(0, WARWOLF), grave(0, WARWOLF), grave(0, WARWOLF), grave(0, WARWOLF), grave(0, WARWOLF)]) else { return };
    let before = s.state()[0]["deck"].as_u64().unwrap();
    s.run(&[Activate(jar)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", WARWOLF), s.count(0, "grave", jar)), (0, 1), "{}", s.context());
    assert_eq!(s.state()[0]["deck"].as_u64().unwrap(), before + 5 - 1, "{}", s.context());
}

/// Magician's Library (anime): "Add 1 Spell from your Deck to your hand."
#[test]
fn magicians_library_adds_a_spell() {
    let library = card("Magician's Library");
    let Some(mut s) = duel(true, &[POT_OF_GREED], &[], &[hand(0, library)]) else { return };
    s.run(&[Activate(library)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", POT_OF_GREED), s.count(0, "grave", library)), (1, 1), "{}", s.context());
}

/// Spell Books from the Pot (anime): "Both players draw 3 cards."
#[test]
fn spell_books_from_the_pot_draws_three_each() {
    let books = card("Spell Books from the Pot");
    let Some(mut s) = anime(&[hand(0, books)]) else { return };
    let before = [0, 1].map(|t| s.count(t, "hand", FILLER));
    s.run(&[Activate(books)]).unwrap();
    clean(&s);
    assert_eq!([0, 1].map(|t| s.count(t, "hand", FILLER)), before.map(|n| n + 3), "{}", s.context());
}

/// Card of Compensation (anime): "When this card is sent from your hand to the Graveyard, draw 2 cards."
#[test]
fn card_of_compensation_draws_two_when_discarded() {
    let comp = card("Card of Compensation");
    let Some(mut s) = anime(&[hand(0, comp), hand(0, TRIBUTE_TO_THE_DOOMED), mon(1, WARWOLF)]) else { return };
    let before = s.count(0, "hand", FILLER);
    s.prefer(&[(0, comp), (0, WARWOLF)]);
    s.run(&[Activate(TRIBUTE_TO_THE_DOOMED)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", comp), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "hand", FILLER), before + 2, "{}", s.context());
}

/// Heaven's Lost Property (anime): "Both players draw 3 cards and then discard 2 cards."
#[test]
fn heavens_lost_property_draws_three_and_discards_two_each() {
    let lost = card("Heaven's Lost Property");
    let Some(mut s) = anime(&[hand(0, lost)]) else { return };
    let before = [0, 1].map(|t| s.count(t, "hand", FILLER));
    s.run(&[Activate(lost)]).unwrap();
    clean(&s);
    assert_eq!([0, 1].map(|t| s.count(t, "hand", FILLER)), before.map(|n| n + 1), "{}", s.context());
    assert_eq!([0, 1].map(|t| s.count(t, "grave", FILLER)), [2, 2], "{}", s.context());
}
