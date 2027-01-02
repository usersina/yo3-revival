//! Post-5D's batch 13 (engine/added, "Post-5D's batch 13: Kite Tenjo's Photon and Galaxy (ZEXAL)"): Kite's Photon and
//! Galaxy monsters without the Xyz Monsters the game can't show, and the anime-only support they bring back (Galaxy Rebirth,
//! Galaxy Shockwave). Printed cards play with anime off (`Scenario::start_field`), the anime versions and the anime-only
//! cards with it on (`start_anime_field`); Photon Dragon, Galaxy Tyranno and
//! Photon Caesar keep their printed effects there (engine/anime/cards.tsv says why). Each scenario runs the real core and compares both clients' boards after each
//! step. Neither player has a Battle Phase in turn 1, so team 0's attacks wait for turn 3.
//! Not here: the effects that want an Xyz Monster (Galaxy Cleric and Cloudragon as material, Afterglow Dragon detached,
//! Galaxy Tyranno's Xyz Summon), which never come up, and Photon Cerberus, Photon Circle and Photon Crusher, which the fuzz
//! and self-play play.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 EARTH, 2000/100, no effect
const KATTAPILLAR: u16 = 4505; // 250/300, vanilla
const SUMMONED_SKULL: u16 = 4028; // Level 6, 2500/1200, vanilla
const BLUE_EYES: u16 = 4007; // a Level 8 Dragon, 3000/2500
const POLYMERIZATION: u16 = 4837;
const MIRROR_FORCE: u16 = 4887;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}\n{}", s.problems, s.context());
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn mon_set(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterSet, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(cid: u16) -> Spawn { Spawn { team: 0, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

fn duel(anime: bool, extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], extra), (&[FILLER; 40][..], &[][..])];
    // Ten fillers on top of the cards given for the Deck, so the opening and turn draws leave them in it.
    let (below, rest): (Vec<Spawn>, Vec<Spawn>) = spawns.iter().partition(|s| matches!(s.place, Deck));
    let all: Vec<Spawn> = rest.into_iter().chain([deck(FILLER); 10]).chain(below).collect();
    let start = if anime { Scenario::start_anime_field } else { Scenario::start_field };
    let mut s = start(&dir, 7, 8000, decks, &all).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard takes Feral Imps, not the card under test
    Some(s)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(false, &[], spawns) }
fn anime(spawns: &[Spawn]) -> Option<Scenario> { duel(true, &[], spawns) }

fn gepd() -> u16 { card("Galaxy-Eyes Photon Dragon") }

// ---------------------------------------------------------------------------------------------------------------
// Galaxy-Eyes Photon Dragon and the ways to it
// ---------------------------------------------------------------------------------------------------------------

/// "You can Special Summon this card (from your hand) by Tributing 2 monsters with 2000 or more ATK."
#[test]
fn photon_dragon_tributes_two_strong_monsters() {
    for start in [field, anime] {
        let Some(mut s) = start(&[hand(0, gepd()), mon(0, WARWOLF), mon(0, WARWOLF)]) else { return };
        s.run(&[SpSummon(gepd())]).unwrap();
        assert_eq!((s.count(0, "mzone", gepd()), s.count(0, "grave", WARWOLF)), (1, 2), "{}", s.context());
        clean(&s);
    }
}

/// "During the Battle Step, if this card battles an opponent's monster (Quick Effect): You can target that opponent's
/// monster; banish both … Return those banished monsters to the field at the end of the Battle Phase". Blue-Eyes White
/// Dragon has the same ATK: fought out, both would be destroyed.
#[test]
fn photon_dragon_leaves_with_its_enemy_and_both_return() {
    for start in [field, anime] {
        let Some(mut s) = start(&[mon(0, gepd()), mon(1, BLUE_EYES)]) else { return };
        s.run(&[Attack(gepd()), Chain(gepd())]).unwrap();
        assert_eq!((s.count(0, "removed", gepd()), s.count(1, "removed", BLUE_EYES)), (1, 1), "{}", s.context());
        s.run(&[EndTurn]).unwrap();
        assert_eq!((s.count(0, "mzone", gepd()), s.count(1, "mzone", BLUE_EYES)), (1, 1), "{}", s.context());
        clean(&s);
    }
}

/// Galaxy Knight: "If you control a "Photon" or "Galaxy" monster, you can Normal Summon this card without Tributing. If
/// Summoned this way: Target 1 "Galaxy-Eyes Photon Dragon" in your GY (if possible); regardless, this card loses 1000 ATK,
/// and if it does, Special Summon that target (if any) in Defense Position."
#[test]
fn galaxy_knight_needs_no_tribute_and_brings_the_dragon_back() {
    let [knight, crusher] = ["Galaxy Knight", "Photon Crusher"].map(card);
    let Some(mut s) = field(&[hand(0, knight), mon(0, crusher), grave(0, gepd())]) else { return };
    s.run(&[Summon(knight)]).unwrap();
    assert_eq!((s.attack_of(0, knight), s.count(0, "mzone", crusher)), (Some(1800), 1), "{}", s.context());
    assert_eq!((s.count(0, "mzone", gepd()), s.position_of(0, gepd())), (1, Some(4)), "{}", s.context());
    clean(&s);
}

/// Galaxy Knight's anime version: "If you control a face-up "Galaxy Knight", you can Special Summon this card (from your
/// hand)."
#[test]
fn the_anime_galaxy_knight_follows_another() {
    let knight = card("Galaxy Knight");
    let Some(mut s) = anime(&[hand(0, knight), mon(0, knight)]) else { return };
    s.run(&[SpSummon(knight)]).unwrap();
    assert_eq!((s.count(0, "mzone", knight), s.attack_of(0, knight)), (2, Some(2000)), "{}", s.context());
    clean(&s);
}

/// Luminous Dragon Ritual brings Paladin of Photon Dragon: "You can Tribute this card; Special Summon 1 "Galaxy-Eyes Photon
/// Dragon" from your hand or Deck."
#[test]
fn paladin_is_ritual_summoned_and_gives_way_to_the_dragon() {
    let [ritual, paladin] = ["Luminous Dragon Ritual", "Paladin of Photon Dragon"].map(card);
    for start in [field, anime] {
        let Some(mut s) = start(&[hand(0, ritual), hand(0, paladin), deck(gepd())]) else { return };
        s.run(&[Activate(ritual)]).unwrap();
        assert_eq!((s.count(0, "mzone", paladin), s.count(0, "grave", FILLER)), (1, 1), "{}", s.context());
        s.run(&[Activate(paladin)]).unwrap();
        assert_eq!((s.count(0, "mzone", gepd()), s.count(0, "grave", paladin)), (1, 1), "{}", s.context());
        clean(&s);
    }
}

/// Galaxy-Eyes Photon Change Dragon: "You can Special Summon this card (from your hand) by Tributing 2 face-up monsters on
/// either field with 2000 or more ATK, including a monster you control." Then "You can banish this card you control; Special
/// Summon 1 "Galaxy-Eyes Photon Dragon" from your Deck or GY".
#[test]
fn photon_change_dragon_takes_an_enemy_monster_and_turns_into_the_dragon() {
    let change = card("Galaxy-Eyes Photon Change Dragon");
    let Some(mut s) = field(&[hand(0, change), mon(0, WARWOLF), mon(1, BLUE_EYES), deck(gepd())]) else { return };
    s.prefer(&[(0, WARWOLF), (1, BLUE_EYES)]);
    s.run(&[SpSummon(change)]).unwrap();
    assert_eq!((s.count(0, "grave", WARWOLF), s.count(1, "grave", BLUE_EYES)), (1, 1), "{}", s.context());
    s.run(&[Activate(change)]).unwrap();
    assert_eq!((s.count(0, "removed", change), s.count(0, "mzone", gepd())), (1, 1), "{}", s.context());
    clean(&s);
}

/// Galaxy-Eyes Cloudragon: "You can Tribute this card; Special Summon 1 "Galaxy-Eyes" monster from your hand or Graveyard".
/// Galaxy-Eyes Afterglow Dragon: "If you control a "Galaxy-Eyes" monster: You can Special Summon this card from your hand in
/// Defense Position."
#[test]
fn cloudragon_becomes_the_dragon_and_afterglow_joins_it() {
    let [cloud, afterglow] = ["Galaxy-Eyes Cloudragon", "Galaxy-Eyes Afterglow Dragon"].map(card);
    let Some(mut s) = field(&[mon(0, cloud), grave(0, gepd()), hand(0, afterglow)]) else { return };
    s.prefer(&[(0, gepd())]);
    s.run(&[Activate(cloud), Activate(afterglow)]).unwrap();
    assert_eq!((s.count(0, "mzone", gepd()), s.position_of(0, afterglow)), (1, Some(4)), "{}", s.context());
    clean(&s);
}

/// Photon Vanisher: "Must first be Special Summoned (from your hand) while you control a "Photon" or "Galaxy" monster …
/// If this card is Special Summoned: You can add 1 "Galaxy-Eyes Photon Dragon" from your Deck to your hand."
#[test]
fn photon_vanisher_fetches_the_dragon() {
    let [vanisher, crusher] = ["Photon Vanisher", "Photon Crusher"].map(card);
    let Some(mut s) = field(&[hand(0, vanisher), mon(0, crusher), deck(gepd())]) else { return };
    s.run(&[SpSummon(vanisher), Chain(vanisher)]).unwrap();
    assert_eq!((s.count(0, "mzone", vanisher), s.count(0, "hand", gepd())), (1, 1), "{}", s.context());
    clean(&s);
}

/// Galactikuriboh: "When an opponent's monster declares an attack: You can discard this card; Special Summon 1 "Galaxy-Eyes
/// Photon Dragon" from your hand or Deck, then change the attack target to it".
#[test]
fn galactikuriboh_puts_the_dragon_in_the_way() {
    let kuriboh = card("Galactikuriboh");
    for start in [field, anime] {
        let Some(mut s) = start(&[hand(0, kuriboh), deck(gepd()), mon(1, WARWOLF)]) else { return };
        s.decline(&[gepd()]);
        s.run_both([&[Chain(kuriboh)], &[Attack(WARWOLF)]]).unwrap();
        assert_eq!((s.count(0, "mzone", gepd()), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
        assert_eq!((s.lp(0), s.lp(1)), (8000, 7000), "{}", s.context());
        clean(&s);
    }
}

/// Galactikuriboh: "If a "Photon" or "Galaxy" monster(s) you control would be destroyed by battle …, you can banish this card
/// from your GY instead."
#[test]
fn galactikuriboh_saves_a_photon_monster_from_the_graveyard() {
    let [kuriboh, crusher] = ["Galactikuriboh", "Photon Crusher"].map(card);
    let Some(mut s) = field(&[grave(0, kuriboh), mon(0, crusher), mon(1, BLUE_EYES)]) else { return };
    s.run_both([&[EndTurn], &[Attack(BLUE_EYES), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "mzone", crusher), s.count(0, "removed", kuriboh)), (1, 1), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Searches and summons
// ---------------------------------------------------------------------------------------------------------------

/// Galaxy Soldier: "You can send 1 other LIGHT monster from your hand to the GY; Special Summon this card from your hand in
/// Defense Position. When this card is Special Summoned: You can add 1 "Galaxy" monster from your Deck to your hand." The
/// card sent is Photon Emperor: "If this card is sent to the GY, except from the field, while another "Photon" or "Galaxy"
/// monster is on your field or in your GY: You can Special Summon this card in Defense Position."
#[test]
fn galaxy_soldier_searches_and_photon_emperor_follows() {
    let [soldier, emperor, wizard, crusher] = ["Galaxy Soldier", "Photon Emperor", "Galaxy Wizard", "Photon Crusher"].map(card);
    let Some(mut s) = field(&[hand(0, soldier), hand(0, emperor), mon(0, crusher), deck(wizard)]) else { return };
    s.prefer(&[(0, emperor), (0, wizard)]);
    s.run(&[Activate(soldier), Chain(soldier), Chain(emperor)]).unwrap();
    assert_eq!((s.position_of(0, soldier), s.position_of(0, emperor)), (Some(4), Some(4)), "{}", s.context());
    assert_eq!(s.count(0, "hand", wizard), 1, "{}", s.context());
    clean(&s);
}

/// Galaxy Wizard: "Once per turn: You can increase this card's Level by 4 until the end of this turn. You can Tribute this
/// card; add 1 "Galaxy" card from your Deck to your hand".
#[test]
fn galaxy_wizard_grows_then_searches() {
    let wizard = card("Galaxy Wizard");
    let Some(mut s) = field(&[mon(0, wizard), deck(gepd())]) else { return };
    s.run(&[Activate(wizard)]).unwrap();
    assert_eq!(s.level_of(0, wizard), Some(8), "{}", s.context());
    s.run(&[Activate(wizard)]).unwrap();
    assert_eq!((s.count(0, "grave", wizard), s.count(0, "hand", gepd())), (1, 1), "{}", s.context());
    clean(&s);
}

/// Galaxy Defense Robot Orbital 7: "You can Tribute this card from your hand or field; take 1 "Photon" monster and 1
/// "Galaxy" monster from your Deck, add 1 of them to your hand, and send the other to the GY".
#[test]
fn orbital_7_takes_one_of_each() {
    let [orbital, crusher, wizard] = ["Galaxy Defense Robot Orbital 7", "Photon Crusher", "Galaxy Wizard"].map(card);
    let Some(mut s) = field(&[hand(0, orbital), deck(crusher), deck(wizard)]) else { return };
    s.run(&[Activate(orbital)]).unwrap();
    let places = |s: &Scenario, c| (s.count(0, "hand", c), s.count(0, "grave", c));
    let (a, b) = (places(&s, crusher), places(&s, wizard));
    assert!([a, b] == [(1, 0), (0, 1)] || [a, b] == [(0, 1), (1, 0)], "{}", s.context());
    clean(&s);
}

/// Photon Orbital: "You can target 1 "Photon" or "Galaxy" monster you control; equip this monster from your hand or field to
/// that target. It gains 500 ATK … You can send this Equip Card to the GY; add 1 "Photon" or "Galaxy" monster from your Deck
/// to your hand". Photon Lizard: "You can Tribute this card; add 1 Level 4 or lower "Photon" monster from your Deck".
#[test]
fn photon_orbital_equips_then_searches_and_photon_lizard_searches() {
    let [orbital, crusher, lizard, satellite] = ["Photon Orbital", "Photon Crusher", "Photon Lizard", "Photon Satellite"].map(card);
    let Some(mut s) = field(&[hand(0, orbital), mon(0, crusher), deck(lizard), deck(satellite)]) else { return };
    s.prefer(&[(0, crusher), (0, lizard), (0, satellite)]);
    s.run(&[Activate(orbital)]).unwrap();
    assert_eq!((s.attack_of(0, crusher), s.count(0, "szone", orbital)), (Some(2500), 1), "{}", s.context());
    s.run(&[Activate(orbital)]).unwrap();
    assert_eq!((s.count(0, "grave", orbital), s.count(0, "hand", lizard)), (1, 1), "{}", s.context());
    s.run(&[Summon(lizard), Activate(lizard)]).unwrap();
    assert_eq!((s.count(0, "grave", lizard), s.count(0, "hand", satellite)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Photon Caesar: "When this card is Normal or Flip Summoned: You can Special Summon 1 "Photon Caesar" from your hand or
/// Deck." Photon Delta Wing does it too: "… from your hand or Deck in Defense Position".
#[test]
fn caesar_and_delta_wing_bring_their_twins() {
    for (name, tributes) in [("Photon Caesar", 2), ("Photon Delta Wing", 0)] {
        let c = card(name);
        let spawns: Vec<Spawn> = [hand(0, c), deck(c)].into_iter().chain(vec![mon(0, KATTAPILLAR); tributes]).collect();
        let Some(mut s) = field(&spawns) else { return };
        s.run(&[Summon(c), Chain(c)]).unwrap();
        assert_eq!(s.count(0, "mzone", c), 2, "{name}: {}", s.context());
        clean(&s);
    }
}

/// Photon Delta Wing: "Your opponent cannot declare an attack while you control another "Photon Delta Wing"."
#[test]
fn two_delta_wings_stop_every_attack() {
    let wing = card("Photon Delta Wing");
    let Some(mut s) = field(&[mon(0, wing), mon(0, wing), mon(1, BLUE_EYES)]) else { return };
    let attacked = s.run_both([&[], &[Attack(BLUE_EYES)]]);
    assert!(attacked.is_err(), "Blue-Eyes attacked: {}", s.context());
    assert_eq!((s.count(0, "mzone", wing), s.lp(0)), (2, 8000), "{}", s.context());
    clean(&s);
}

/// Galaxy Worm: "When this card is Normal Summoned, and you control no other monsters: You can Special Summon 1 Level 3 or
/// lower "Galaxy" Effect Monster from your Deck".
#[test]
fn galaxy_worm_brings_a_small_galaxy_monster() {
    let [worm, sage] = ["Galaxy Worm", "Galaxy Mirror Sage"].map(card);
    let Some(mut s) = field(&[hand(0, worm), deck(sage)]) else { return };
    s.run(&[Summon(worm), Chain(worm)]).unwrap();
    assert_eq!(s.count(0, "mzone", sage), 1, "{}", s.context());
    clean(&s);
}

/// Galaxy Summoner: "You can target 1 "Photon" or "Galaxy" monster in your GY, except "Galaxy Summoner"; Special Summon it in
/// Defense Position." The Level 4 LIGHT monster it brings lets Galaxy War Drake come from the hand.
#[test]
fn galaxy_summoner_revives_and_war_drake_follows() {
    let [summoner, wizard, drake] = ["Galaxy Summoner", "Galaxy Wizard", "Galaxy War Drake"].map(card);
    let Some(mut s) = field(&[hand(0, summoner), grave(0, wizard), hand(0, drake)]) else { return };
    s.run(&[Summon(summoner), Chain(summoner), Chain(drake)]).unwrap();
    assert_eq!((s.position_of(0, wizard), s.count(0, "mzone", drake)), (Some(4), 1), "{}", s.context());
    clean(&s);
}

/// Galaxy Brave: "You can reveal 1 "Photon" monster in your hand; Special Summon this card, and if you do, its Level becomes
/// the Level of that "Photon" monster. If this card is Normal or Special Summoned: You can target 1 "Galaxy" monster in your
/// GY; this card's ATK/DEF become that monster's ATK/DEF."
#[test]
fn galaxy_brave_takes_a_level_and_a_strength() {
    let [brave, crusher] = ["Galaxy Brave", "Photon Crusher"].map(card);
    let Some(mut s) = field(&[hand(0, brave), hand(0, crusher), grave(0, gepd())]) else { return };
    s.run(&[Activate(brave), Chain(brave)]).unwrap();
    assert_eq!((s.level_of(0, brave), s.attack_of(0, brave)), (Some(4), Some(3000)), "{}", s.context());
    clean(&s);
}

/// Galaxy Cleric: "You can target 5 "Photon" and/or "Galaxy" cards with different names in your GY; shuffle them into the
/// Deck, then draw 2 cards."
#[test]
fn galaxy_cleric_shuffles_five_names_back_and_draws() {
    let cleric = card("Galaxy Cleric");
    let names = ["Photon Crusher", "Photon Lizard", "Galaxy Wizard", "Galaxy Soldier", "Photon Satellite"].map(card);
    let spawns: Vec<Spawn> = [hand(0, cleric)].into_iter().chain(names.map(|c| grave(0, c))).collect();
    let Some(mut s) = field(&spawns) else { return };
    let (cards, hand_before) = (s.state()[0]["deck"].as_u64().unwrap(), s.state()[0]["hand"].as_array().unwrap().len());
    s.run(&[Summon(cleric), Chain(cleric)]).unwrap();
    assert_eq!(s.state()[0]["deck"].as_u64().unwrap(), cards + 5 - 2, "{}", s.context());
    assert_eq!(s.state()[0]["hand"].as_array().unwrap().len(), hand_before - 1 + 2, "{}", s.context());
    clean(&s);
}

/// Twin Photon Lizard: "2 "Photon" monsters. You can Tribute this card; Special Summon, from your Graveyard, both of the
/// Fusion Material Monsters used for the Fusion Summon of this card."
#[test]
fn twin_photon_lizard_gives_its_materials_back() {
    let [twin, crusher, satellite] = ["Twin Photon Lizard", "Photon Crusher", "Photon Satellite"].map(card);
    let spawns = [hand(0, POLYMERIZATION), mon(0, crusher), mon(0, satellite)];
    let Some(mut s) = duel(false, &[twin], &spawns) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    assert_eq!((s.count(0, "mzone", twin), s.count(0, "mzone", crusher)), (1, 0), "{}", s.context());
    s.run(&[Activate(twin)]).unwrap();
    assert_eq!([twin, crusher, satellite].map(|c| s.count(0, "mzone", c)), [0, 1, 1], "{}", s.context());
    clean(&s);
}

/// Galaxy Mirror Sage: "FLIP: You gain 500 LP for each "Galaxy" monster in your Graveyard. When this card is destroyed and
/// sent from the field to the Graveyard after being flipped face-up: You can Special Summon 1 Level 4 or lower "Galaxy"
/// monster from your Deck or Graveyard in face-down Defense Position."
#[test]
fn galaxy_mirror_sage_heals_and_leaves_another_behind() {
    let [sage, wizard] = ["Galaxy Mirror Sage", "Galaxy Wizard"].map(card);
    let Some(mut s) = field(&[mon_set(0, sage), grave(0, wizard), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, wizard)]);
    s.run_both([&[Chain(sage)], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!((s.count(0, "grave", sage), s.position_of(0, wizard)), (1, Some(8)), "{}", s.context());
    assert!(s.lp(0) > 8000, "{}", s.context());
    clean(&s);
}

/// Photon Advancer: "If a "Photon" monster is on the field, you can Special Summon this card (from your hand) … Gains 1000
/// ATK if another "Photon" monster is on the field." Photon Satellite: "You can target 1 other "Photon" monster you control;
/// the Levels of both that monster and this card become the combined current Levels".
#[test]
fn photon_advancer_joins_and_satellite_adds_the_levels() {
    let [advancer, satellite] = ["Photon Advancer", "Photon Satellite"].map(card);
    let Some(mut s) = field(&[hand(0, advancer), mon(0, satellite)]) else { return };
    s.run(&[SpSummon(advancer)]).unwrap();
    assert_eq!(s.attack_of(0, advancer), Some(2000), "{}", s.context());
    s.run(&[Activate(satellite)]).unwrap();
    assert_eq!((s.level_of(0, advancer), s.level_of(0, satellite)), (Some(5), Some(5)), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Strength, battle and the opponent's cards
// ---------------------------------------------------------------------------------------------------------------

/// Photon Sabre Tiger: "You can add 1 "Photon Sabre Tiger" from your Deck to your hand. If you do not control another "Photon
/// Sabre Tiger", this card loses 800 ATK."
#[test]
fn photon_sabre_tiger_is_weaker_alone() {
    let tiger = card("Photon Sabre Tiger");
    let Some(mut s) = field(&[hand(0, tiger), deck(tiger)]) else { return };
    s.run(&[Summon(tiger), Chain(tiger)]).unwrap();
    assert_eq!((s.attack_of(0, tiger), s.count(0, "hand", tiger)), (Some(1200), 1), "{}", s.context());
    clean(&s);
}

/// Photon Pirate: "You can banish 1 "Photon" monster from your Graveyard; this card gains 1000 ATK until the End Phase." Photon
/// Chargeman: "You can make this card's ATK become double its original ATK, until your next Standby Phase."
#[test]
fn photon_pirate_and_chargeman_grow() {
    let [pirate, chargeman, crusher] = ["Photon Pirate", "Photon Chargeman", "Photon Crusher"].map(card);
    let Some(mut s) = field(&[mon(0, pirate), mon(0, chargeman), grave(0, crusher)]) else { return };
    s.run(&[Activate(pirate), Activate(chargeman)]).unwrap();
    assert_eq!((s.attack_of(0, pirate), s.attack_of(0, chargeman)), (Some(2000), Some(2000)), "{}", s.context());
    assert_eq!(s.count(0, "removed", crusher), 1, "{}", s.context());
    clean(&s);
}

/// Galaxy Dragon: "This card cannot attack directly, and can only attack Dragon-Type monsters. If this card battles a
/// Dragon-Type monster, this card gains 1000 ATK during the Damage Step only". 3000 against Blue-Eyes: both fall.
#[test]
fn galaxy_dragon_matches_blue_eyes() {
    let dragon = card("Galaxy Dragon");
    let Some(mut s) = field(&[mon(0, dragon), mon(1, BLUE_EYES)]) else { return };
    s.run(&[Attack(dragon), EndTurn]).unwrap();
    assert_eq!((s.count(0, "grave", dragon), s.count(1, "grave", BLUE_EYES)), (1, 1), "{}", s.context());
    assert_eq!((s.lp(0), s.lp(1)), (8000, 8000), "{}", s.context());
    clean(&s);
}

/// Photon Wyvern: "When this card is Normal or Flip Summoned: Destroy all Set cards your opponent controls."
#[test]
fn photon_wyvern_destroys_the_set_cards() {
    let wyvern = card("Photon Wyvern");
    let spawns = [hand(0, wyvern), mon(0, KATTAPILLAR), mon(0, KATTAPILLAR), set(1, MIRROR_FORCE), mon_set(1, WARWOLF), mon(1, SUMMONED_SKULL)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, KATTAPILLAR)]);
    s.run(&[Summon(wyvern), EndTurn]).unwrap();
    assert_eq!((s.count(1, "grave", MIRROR_FORCE), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
    assert_eq!(s.count(1, "mzone", SUMMONED_SKULL), 1, "{}", s.context());
    clean(&s);
}

/// Photon Leo: "When this card is Normal Summoned: You can have your opponent shuffle their entire hand into the Deck, then
/// they draw the same number of cards".
#[test]
fn photon_leo_changes_the_opponents_hand() {
    let leo = card("Photon Leo");
    let Some(mut s) = field(&[hand(0, leo), mon(0, KATTAPILLAR), hand(1, BLUE_EYES)]) else { return };
    let before = s.state()[1]["hand"].as_array().unwrap().len();
    s.run(&[Summon(leo), Chain(leo)]).unwrap();
    assert_eq!(s.state()[1]["hand"].as_array().unwrap().len(), before, "{}", s.context());
    clean(&s);
}

/// Kuriphoton: "You can send this card from your hand to the GY and pay 2000 LP; you take no damage this turn."
#[test]
fn kuriphoton_stops_the_damage_for_2000() {
    let kuri = card("Kuriphoton");
    let Some(mut s) = field(&[hand(0, kuri), mon(1, BLUE_EYES)]) else { return };
    s.run_both([&[ChainOnAttack(kuri)], &[Attack(BLUE_EYES)]]).unwrap();
    s.run(&[EndTurn]).unwrap();
    assert_eq!((s.count(0, "grave", kuri), s.lp(0)), (1, 6000), "{}", s.context());
    clean(&s);
}

/// Photon Jumper: "When an opponent's monster declares an attack: You can activate this effect; skip your next Battle Phase,
/// also Special Summon this card from your hand, then end this Battle Phase."
#[test]
fn photon_jumper_ends_the_battle_phase() {
    let jumper = card("Photon Jumper");
    for start in [field, anime] {
        let Some(mut s) = start(&[hand(0, jumper), mon(1, BLUE_EYES)]) else { return };
        s.run_both([&[Chain(jumper)], &[Attack(BLUE_EYES)]]).unwrap();
        assert_eq!((s.count(0, "mzone", jumper), s.lp(0)), (1, 8000), "{}", s.context());
        clean(&s);
    }
}

/// Galaxy Tyranno: "When a "Galaxy" monster you control is targeted for an attack: You can Special Summon this card from your
/// hand in Defense Position." Its Xyz Summon has nothing to summon here and is never asked.
#[test]
fn galaxy_tyranno_comes_when_a_galaxy_monster_is_attacked() {
    let [tyranno, soldier] = ["Galaxy Tyranno", "Galaxy Soldier"].map(card);
    let Some(mut s) = field(&[hand(0, tyranno), mon(0, soldier), mon(1, BLUE_EYES)]) else { return };
    s.run_both([&[Chain(tyranno)], &[Attack(BLUE_EYES)]]).unwrap();
    assert_eq!(s.position_of(0, tyranno), Some(4), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// The anime-only support
// ---------------------------------------------------------------------------------------------------------------

/// Galaxy Rebirth: "Target 1 "Galaxy" monster in your Graveyard; Special Summon it and equip it with this card. Its ATK is
/// halved. During your End Phase, if the equipped monster did not inflict battle damage to your opponent this turn: Destroy
/// it." Turn 1 has no Battle Phase: Galaxy Soldier's own End Phase destroys it.
#[test]
fn galaxy_rebirth_revives_for_a_turn() {
    let [rebirth, soldier] = ["Galaxy Rebirth", "Galaxy Soldier"].map(card);
    let Some(mut s) = anime(&[hand(0, rebirth), grave(0, soldier)]) else { return };
    s.decline(&[soldier]);
    s.run(&[Activate(rebirth)]).unwrap();
    assert_eq!((s.attack_of(0, soldier), s.count(0, "szone", rebirth)), (Some(1000), 1), "{}", s.context());
    s.run(&[EndTurn]).unwrap();
    assert_eq!((s.count(0, "grave", soldier), s.count(0, "grave", rebirth)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Galaxy Rebirth keeps a monster that did battle damage that turn.
#[test]
fn galaxy_rebirth_keeps_a_monster_that_hits() {
    let [rebirth, soldier] = ["Galaxy Rebirth", "Galaxy Soldier"].map(card);
    let Some(mut s) = anime(&[hand(0, rebirth), grave(0, soldier)]) else { return };
    s.decline(&[soldier]);
    s.run(&[EndTurn, Activate(rebirth), Attack(soldier), EndTurn]).unwrap();
    assert_eq!((s.count(0, "mzone", soldier), s.lp(1)), (1, 7000), "{}", s.context());
    clean(&s);
}

/// Galaxy Shockwave: "Once per battle, when an attack is declared involving that target and an opponent's monster with an ATK
/// equal to your monster's ATK (Quick Effect): You can banish 1 "Galaxy" monster from your Deck; that target gains 1500 ATK".
/// Blue-Eyes against Photon Dragon: 1500 damage instead of both falling.
#[test]
fn galaxy_shockwave_breaks_a_tie() {
    let [shockwave, wizard] = ["Galaxy Shockwave", "Galaxy Wizard"].map(card);
    let Some(mut s) = anime(&[set(0, shockwave), mon(0, gepd()), mon(1, BLUE_EYES), deck(wizard)]) else { return };
    s.decline(&[gepd()]);
    s.run(&[Attack(gepd()), ChainOnAttack(shockwave)]).unwrap();
    s.run(&[EndTurn]).unwrap();
    assert_eq!((s.count(1, "grave", BLUE_EYES), s.count(0, "mzone", gepd())), (1, 1), "{}", s.context());
    assert_eq!((s.lp(1), s.count(0, "removed", wizard)), (6500, 1), "{}", s.context());
    clean(&s);
}
