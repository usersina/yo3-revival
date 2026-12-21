//! Post-5D's batch 3 (engine/added/cards.tsv, "Post-5D's batch 3: Melodious (Zuzu, ARC-V)"): Zuzu's Melodious Divas,
//! Songstresses and Maestras, their Fusion Spells and the Melodious supporters. Printed cards: anime off
//! (`Scenario::start_field`). Each scenario runs the real core and compares both clients' boards after each step.
//! Covered: the summons from the hand (Solo, Canon, Sonata with its ATK, Serenade as two Tributes, Mozarta), the searches
//! and revives (Tamtam, 1st Movement Solo with Soprano, Shopina, Bacha), each way the deck Fusion Summons (Polymerization,
//! Soprano, Melodious Concerto, Ostinato with its End Phase), the Fusion Monsters' effects (Bloom Prima's ATK, Schuberta,
//! Flowering Etoile, Bloom Diva in battle) and Fortissimo and Melodious Illusion (a Trap). Not covered here: Aria, Elegy,
//! Opera and Score's protections and battle effects, Tamtam's and Bacha's Graveyard effects, Concerto's draw; the
//! self-play and fuzz of `task check:added` play them.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 EARTH, 2000/100, no effect
const POLYMERIZATION: u16 = 4837;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}\n{}", s.problems, s.context());
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// Six filler cards on top of the Deck, so the opening and turn draws leave these cards in it.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

fn duel(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], extra), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard takes Feral Imps, not the card under test
    Some(s)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(&[], spawns) }

// ---------------------------------------------------------------------------------------------------------------
// Summons from the hand
// ---------------------------------------------------------------------------------------------------------------

/// Solo the Melodious Songstress: "If your opponent controls a monster and you control no monsters, you can Special Summon
/// this card (from your hand)."
#[test]
fn solo_special_summons_itself_against_a_monster() {
    let solo = card("Solo the Melodious Songstress");
    let Some(mut s) = field(&[hand(0, solo), mon(1, WARWOLF)]) else { return };
    s.run(&[SpSummon(solo)]).unwrap();
    assert_eq!(s.count(0, "mzone", solo), 1, "{}", s.context());
    clean(&s);
}

/// Canon the Melodious Diva: "If you control a "Melodious" monster, you can Special Summon this card (from your hand)."
/// Sonata the Melodious Diva, the same way: "While this Special Summoned card is on the field, all Fairy-Type monsters you
/// control gain 500 ATK and DEF."
#[test]
fn canon_and_sonata_special_summon_themselves_and_sonata_raises_the_fairies() {
    let [canon, sonata, aria] = ["Canon the Melodious Diva", "Sonata the Melodious Diva", "Aria the Melodious Diva"].map(card);
    let Some(mut s) = field(&[hand(0, canon), hand(0, sonata), mon(0, aria)]) else { return };
    s.run(&[SpSummon(canon), SpSummon(sonata)]).unwrap();
    assert_eq!((s.count(0, "mzone", canon), s.count(0, "mzone", sonata)), (1, 1), "{}", s.context());
    assert_eq!((s.attack_of(0, canon), s.attack_of(0, aria), s.attack_of(0, sonata)), (Some(1900), Some(2100), Some(1700)), "{}", s.context());
    clean(&s);
}

/// Serenade the Melodious Diva: "This card can be treated as 2 Tributes for the Tribute Summon of a Fairy-Type monster."
/// Mozarta the Melodious Maestra (Level 8) on Serenade alone.
#[test]
fn serenade_is_two_tributes_for_mozarta() {
    let [serenade, mozarta] = ["Serenade the Melodious Diva", "Mozarta the Melodious Maestra"].map(card);
    let Some(mut s) = field(&[mon(0, serenade), hand(0, mozarta)]) else { return };
    s.run(&[Summon(mozarta)]).unwrap();
    assert_eq!((s.count(0, "mzone", mozarta), s.count(0, "grave", serenade)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Mozarta the Melodious Maestra: "Once per turn: You can Special Summon 1 LIGHT Fairy-Type monster from your hand."
#[test]
fn mozarta_special_summons_a_light_fairy_from_the_hand() {
    let [mozarta, canon] = ["Mozarta the Melodious Maestra", "Canon the Melodious Diva"].map(card);
    let Some(mut s) = field(&[mon(0, mozarta), hand(0, canon)]) else { return };
    s.run(&[Activate(mozarta)]).unwrap();
    assert_eq!(s.count(0, "mzone", canon), 1, "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Searches and revives
// ---------------------------------------------------------------------------------------------------------------

/// Tamtam the Melodious Diva: "If this card is Special Summoned while you control a "Melodious" monster: You can add 1
/// "Polymerization" from your Deck or GY to your hand." Special Summoned by Mozarta beside it (Tamtam alone doesn't count).
#[test]
fn tamtam_searches_polymerization_when_special_summoned_beside_a_melodious() {
    let [mozarta, tamtam] = ["Mozarta the Melodious Maestra", "Tamtam the Melodious Diva"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, mozarta), hand(0, tamtam), deck(0, POLYMERIZATION)])) else { return };
    s.run(&[Activate(mozarta), Chain(tamtam)]).unwrap();
    assert_eq!((s.count(0, "mzone", tamtam), s.count(0, "hand", POLYMERIZATION)), (1, 1), "{}", s.context());
    clean(&s);
}

/// 1st Movement Solo: "If you control no monsters: Special Summon 1 Level 4 or lower "Melodious" monster from your hand or
/// Deck." It brings Soprano the Melodious Songstress: "When this card is Special Summoned: You can target 1 "Melodious"
/// monster in your Graveyard, except "Soprano the Melodious Songstress"; add it to your hand."
#[test]
fn first_movement_solo_summons_soprano_which_returns_a_melodious() {
    let [solo, soprano, canon] = ["1st Movement Solo", "Soprano the Melodious Songstress", "Canon the Melodious Diva"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, solo), deck(0, soprano), grave(0, canon)])) else { return };
    s.prefer(&[(0, soprano), (0, canon)]);
    s.run(&[Activate(solo), Chain(soprano)]).unwrap();
    assert_eq!((s.count(0, "mzone", soprano), s.count(0, "hand", canon)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Shopina the Melodious Maestra: "Once per turn: You can target 1 LIGHT Fairy-Type monster in your Graveyard; add it to
/// your hand."
#[test]
fn shopina_returns_a_light_fairy_from_the_graveyard() {
    let [shopina, canon] = ["Shopina the Melodious Maestra", "Canon the Melodious Diva"].map(card);
    let Some(mut s) = field(&[mon(0, shopina), grave(0, canon)]) else { return };
    s.run(&[Activate(shopina)]).unwrap();
    assert_eq!(s.count(0, "hand", canon), 1, "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Fusion Summons and the Fusion Monsters
// ---------------------------------------------------------------------------------------------------------------

/// Bloom Prima the Melodious Choir: "1 "Melodious Maestra" monster + 1 or more "Melodious" monsters. This card gains 300
/// ATK for each Fusion Material used for its Fusion Summon." By Polymerization from the hand, on two materials: 1900+600.
#[test]
fn polymerization_fusion_summons_bloom_prima_with_300_atk_a_material() {
    let [prima, mozarta, canon] = ["Bloom Prima the Melodious Choir", "Mozarta the Melodious Maestra", "Canon the Melodious Diva"].map(card);
    let Some(mut s) = duel(&[prima], &[hand(0, POLYMERIZATION), hand(0, mozarta), hand(0, canon)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    assert_eq!(s.count(0, "mzone", prima), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, prima), Some(1900 + 600), "{}", s.context());
    clean(&s);
}

/// Bacha the Melodious Maestra: "2 "Melodious" monsters. If this card is Special Summoned: You can Special Summon 1
/// "Melodious" monster from your Deck."
#[test]
fn bacha_summons_a_melodious_from_the_deck() {
    let [bacha, canon, aria, sonata] =
        ["Bacha the Melodious Maestra", "Canon the Melodious Diva", "Aria the Melodious Diva", "Sonata the Melodious Diva"].map(card);
    let Some(mut s) = duel(&[bacha], &buried(&[hand(0, POLYMERIZATION), hand(0, canon), hand(0, aria), deck(0, sonata)])) else { return };
    s.prefer(&[(0, canon), (0, aria), (0, sonata)]);
    s.run(&[Activate(POLYMERIZATION), Chain(bacha)]).unwrap();
    assert_eq!((s.count(0, "mzone", bacha), s.count(0, "mzone", sonata)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Soprano the Melodious Songstress: "Once per turn: You can Fusion Summon 1 "Melodious" Fusion Monster from your Extra
/// Deck, using monsters you control as Fusion Materials, including this card." Schuberta the Melodious Maestra: "2
/// "Melodious" monsters. During either player's turn: You can target up to 3 cards in any Graveyard(s); banish them, and if
/// you do, this card gains 200 ATK for each."
#[test]
fn soprano_fusion_summons_schuberta_which_banishes_from_the_graveyards() {
    let [soprano, canon, schuberta] = ["Soprano the Melodious Songstress", "Canon the Melodious Diva", "Schuberta the Melodious Maestra"].map(card);
    let Some(mut s) = duel(&[schuberta], &[mon(0, soprano), mon(0, canon), grave(1, WARWOLF)]) else { return };
    s.run(&[Activate(soprano)]).unwrap();
    assert_eq!((s.count(0, "mzone", schuberta), s.count(0, "grave", soprano), s.count(0, "grave", canon)), (1, 1, 1), "{}", s.context());
    s.prefer(&[(1, WARWOLF), (0, soprano), (0, canon)]);
    s.prefer_most(true);
    s.run(&[Activate(schuberta)]).unwrap();
    assert_eq!(s.count(1, "removed", WARWOLF), 1, "{}", s.context());
    let banished = 1 + s.count(0, "removed", soprano) + s.count(0, "removed", canon);
    assert_eq!(s.attack_of(0, schuberta), Some(2400 + 200 * banished as i64), "{}", s.context());
    clean(&s);
}

/// Melodious Concerto: "Fusion Summon 1 Fairy Fusion Monster from your Extra Deck, using monsters from your hand, field,
/// and/or Pendulum Zones."
#[test]
fn melodious_concerto_fusion_summons_a_fairy() {
    let [concerto, canon, aria, schuberta] =
        ["Melodious Concerto", "Canon the Melodious Diva", "Aria the Melodious Diva", "Schuberta the Melodious Maestra"].map(card);
    let Some(mut s) = duel(&[schuberta], &[hand(0, concerto), hand(0, canon), mon(0, aria)]) else { return };
    s.run(&[Activate(concerto)]).unwrap();
    assert_eq!((s.count(0, "mzone", schuberta), s.count(0, "grave", canon), s.count(0, "grave", aria)), (1, 1, 1), "{}", s.context());
    clean(&s);
}

/// Ostinato: "If you control no monsters: Fusion Summon 1 "Melodious" Fusion Monster from your Extra Deck, using 2 monsters
/// from your hand and/or Deck as Fusion Material. During the End Phase of this turn, destroy the monster Fusion Summoned by
/// this effect, and if you do, if all the Fusion Materials that were used for its Fusion Summon are in your GY, you can
/// Special Summon all of them." Both materials from the Deck; at the End Phase Schuberta goes and they come back.
#[test]
fn ostinato_fusion_summons_from_the_deck_and_the_materials_come_back() {
    let [ostinato, canon, aria, schuberta] =
        ["Ostinato", "Canon the Melodious Diva", "Aria the Melodious Diva", "Schuberta the Melodious Maestra"].map(card);
    let Some(mut s) = duel(&[schuberta], &buried(&[hand(0, ostinato), deck(0, canon), deck(0, aria)])) else { return };
    s.prefer(&[(0, canon), (0, aria)]);
    s.run(&[Activate(ostinato)]).unwrap();
    assert_eq!((s.count(0, "mzone", schuberta), s.count(0, "grave", canon), s.count(0, "grave", aria)), (1, 1, 1), "{}", s.context());
    s.run(&[EndTurn]).unwrap();
    assert_eq!(s.count(0, "grave", schuberta) + s.count(0, "extra", schuberta), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", canon), s.count(0, "mzone", aria)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Flowering Etoile the Melodious Magnificat: "(Quick Effect): You can banish (until the End Phase) any number of
/// "Melodious" monsters you control, then you can return up to that many face-up cards your opponent controls to the hand."
#[test]
fn flowering_etoile_banishes_a_melodious_and_returns_a_monster() {
    let [etoile, canon] = ["Flowering Etoile the Melodious Magnificat", "Canon the Melodious Diva"].map(card);
    let Some(mut s) = field(&[mon(0, etoile), mon(0, canon), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, canon), (1, WARWOLF)]);
    s.run(&[Activate(etoile)]).unwrap();
    assert_eq!((s.count(0, "removed", canon), s.count(1, "hand", WARWOLF)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Bloom Diva the Melodious Choir: "Cannot be destroyed by battle or card effects, also you take no battle damage from
/// attacks involving this card." Its 1000 ATK into Warwolf's 2000: Bloom Diva stays, no LP lost.
#[test]
fn bloom_diva_survives_battle_without_battle_damage() {
    let diva = card("Bloom Diva the Melodious Choir");
    let Some(mut s) = field(&[mon(0, diva), mon(1, WARWOLF)]) else { return };
    s.run(&[Attack(diva)]).unwrap();
    assert_eq!((s.count(0, "mzone", diva), s.lp(0)), (1, 8000), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Spells
// ---------------------------------------------------------------------------------------------------------------

/// Fortissimo (a Continuous Spell): "Once per turn: You can target 1 "Melodious" monster you control; it gains 800 ATK
/// until your next Standby Phase".
#[test]
fn fortissimo_gives_a_melodious_800_atk() {
    let [fortissimo, canon] = ["Fortissimo", "Canon the Melodious Diva"].map(card);
    let Some(mut s) = field(&[spell(0, fortissimo), mon(0, canon)]) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(fortissimo)]).unwrap();
    assert_eq!(s.attack_of(0, canon), Some(1400 + 800), "{}", s.context());
    clean(&s);
}

/// Melodious Illusion (a Normal Trap, Set and used the next turn): "Target 1 "Melodious" monster you control; this turn, that face-up monster you control is unaffected
/// by your opponent's Spell/Trap effects, and it can make a second attack during each Battle Phase." Opera attacks twice:
/// 2300 twice to the opponent, who has no monsters.
#[test]
fn melodious_illusion_gives_a_second_attack() {
    let [illusion, opera] = ["Melodious Illusion", "Opera the Melodious Diva"].map(card);
    let Some(mut s) = field(&[set(0, illusion), mon(0, opera)]) else { return };
    s.run(&[EndTurn, Activate(illusion), Attack(opera), Attack(opera)]).unwrap();
    assert_eq!(s.lp(1), 8000 - 2300 * 2, "{}", s.context());
    clean(&s);
}
