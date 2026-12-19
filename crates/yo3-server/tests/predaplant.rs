//! Post-5D's batch 2 (engine/added/cards.tsv, "Post-5D's batch 2: Predaplant (Yuri, ARC-V)"): Yuri's Predaplants with the
//! Starving Venom Fusion Dragons and their Spells. Printed cards: anime off (`Scenario::start_field`). Each scenario runs
//! the real core and compares both clients' boards after each step.
//! Covered: the searches (Longinephila, Byblisp, Ophrys Scorpio with Darlingtonia Cobra, Lilizard, Predapractice,
//! Predaprimitive, Ambulomelides), the Predator Counters and the Level 1 they bring (Flytrap, Spinodionaea, Predaplanning,
//! Dragostapelia), what the counters open (Drosophyllum Hydra, Banksiogre and Heliamphorhynchus Special Summoned,
//! Pterapenthes taking control, Moray Nepenthes' ATK), each way the deck Fusion Summons (Polymerization, Chlamydosundew,
//! Predaprime Fusion), the revives (Predaponics, Predapruning) and the Fusion Monsters' effects (Chimerafflesia, Greedy
//! Venom, Thorns of Violet Poison with Starving Venom). Not covered here: the self-play and fuzz of `task check:added`.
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
// Searches
// ---------------------------------------------------------------------------------------------------------------

/// Predaplant Longinephila: "If this card is Normal or Special Summoned: You can add 1 "Predap" card from your Deck to your
/// hand, except "Predaplant Longinephila"."
#[test]
fn longinephila_searches_a_predap_card() {
    let [longi, planning] = ["Predaplant Longinephila", "Predaplanning"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, longi), deck(0, planning)])) else { return };
    s.run(&[Summon(longi), Chain(longi)]).unwrap();
    assert_eq!(s.count(0, "hand", planning), 1, "{}", s.context());
    clean(&s);
}

/// Predaplant Ophrys Scorpio: "If this card is Normal or Special Summoned: You can send 1 monster from your hand to the GY;
/// Special Summon 1 "Predaplant" monster from your Deck". Predaplant Darlingtonia Cobra: "If this card is Special Summoned
/// by the effect of a "Predaplant" monster: You can add 1 "Polymerization" Spell Card or "Fusion" Spell Card from your
/// Deck to your hand."
#[test]
fn ophrys_scorpio_summons_darlingtonia_cobra_which_searches_polymerization() {
    let [ophrys, cobra] = ["Predaplant Ophrys Scorpio", "Predaplant Darlingtonia Cobra"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, ophrys), deck(0, cobra), deck(0, POLYMERIZATION)])) else { return };
    s.run(&[Summon(ophrys), Chain(ophrys), Chain(cobra)]).unwrap();
    assert_eq!((s.count(0, "mzone", cobra), s.count(0, "hand", POLYMERIZATION)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Predaplanning (a Trap): "Send 1 "Predaplant" monster from your Deck to the GY; place 1 Predator Counter on each face-up monster
/// on the field, and if you do, any of those monsters that are Level 2 or higher become Level 1". It sends Predaplant
/// Byblisp: "If this card is sent to the GY: You can add 1 "Predaplant" monster from your Deck to your hand, except
/// "Predaplant Byblisp"."
#[test]
fn predaplanning_makes_every_monster_level_1_and_byblisp_searches() {
    let [planning, byblisp, flytrap] = ["Predaplanning", "Predaplant Byblisp", "Predaplant Flytrap"].map(card);
    let Some(mut s) = field(&buried(&[set(0, planning), deck(0, byblisp), deck(0, flytrap), mon(1, WARWOLF)])) else { return };
    s.prefer(&[(0, byblisp), (0, flytrap), (0, FILLER)]);
    s.run(&[Activate(planning), Chain(byblisp)]).unwrap();
    assert_eq!(s.level_of(1, WARWOLF), Some(1), "{}", s.context());
    assert_eq!((s.count(0, "grave", byblisp), s.count(0, "hand", flytrap)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Predaplant Lilizard: "If you control a "Predaplant" or "Starving Venom" monster and this card is in your hand: You can
/// Special Summon this card, then you can add 1 "Polymerization" from your Deck to your hand."
#[test]
fn lilizard_special_summons_itself_and_searches_polymerization() {
    let [lilizard, flytrap] = ["Predaplant Lilizard", "Predaplant Flytrap"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, lilizard), mon(0, flytrap), deck(0, POLYMERIZATION)])) else { return };
    s.run(&[Activate(lilizard)]).unwrap();
    assert_eq!((s.count(0, "mzone", lilizard), s.count(0, "hand", POLYMERIZATION)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Predapractice: "Special Summon 1 "Predaplant" monster from your hand, then add 1 "Predap" card from your Deck to your
/// hand, except "Predapractice"".
#[test]
fn predapractice_summons_a_predaplant_and_searches() {
    let [practice, flytrap, planning] = ["Predapractice", "Predaplant Flytrap", "Predaplanning"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, practice), hand(0, flytrap), deck(0, planning)])) else { return };
    s.run(&[Activate(practice)]).unwrap();
    assert_eq!((s.count(0, "mzone", flytrap), s.count(0, "hand", planning)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Predaprimitive: "Send 1 "Predap" card from your Deck to the GY, except "Predaprimitive"; add 1 "Polymerization" Spell or
/// "Fusion" Spell from your Deck to your hand".
#[test]
fn predaprimitive_sends_a_predap_card_and_searches_polymerization() {
    let [primitive, planning] = ["Predaprimitive", "Predaplanning"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, primitive), deck(0, planning), deck(0, POLYMERIZATION)])) else { return };
    s.run(&[Activate(primitive)]).unwrap();
    assert_eq!((s.count(0, "grave", planning), s.count(0, "hand", POLYMERIZATION)), (1, 1), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Predator Counters
// ---------------------------------------------------------------------------------------------------------------

/// Predaplant Flytrap: "Once per turn: You can target 1 face-up monster your opponent controls; place 1 Predator Counter on
/// it, and if it is Level 2 or higher, it becomes Level 1 as long as it has a Predator Counter."
#[test]
fn flytrap_makes_the_opponents_monster_level_1() {
    let flytrap = card("Predaplant Flytrap");
    let Some(mut s) = field(&[mon(0, flytrap), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(flytrap)]).unwrap();
    assert_eq!(s.level_of(1, WARWOLF), Some(1), "{}", s.context());
    clean(&s);
}

/// Predaplant Spinodionaea: "If this card is Normal or Special Summoned: You can target 1 face-up monster your opponent
/// controls; place 1 Predator Counter on it, and if it is Level 2 or higher, it becomes Level 1".
#[test]
fn spinodionaea_places_a_counter_when_summoned() {
    let spino = card("Predaplant Spinodionaea");
    let Some(mut s) = field(&[hand(0, spino), mon(1, WARWOLF)]) else { return };
    s.run(&[Summon(spino), Chain(spino)]).unwrap();
    assert_eq!(s.level_of(1, WARWOLF), Some(1), "{}", s.context());
    clean(&s);
}

/// Predaplant Dragostapelia: "Once per turn (Quick Effect): You can target 1 face-up monster your opponent controls; place
/// 1 Predator Counter on it, and if it is Level 2 or higher, it becomes Level 1".
#[test]
fn dragostapelia_places_a_counter() {
    let drago = card("Predaplant Dragostapelia");
    let Some(mut s) = field(&[mon(0, drago), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(drago)]).unwrap();
    assert_eq!(s.level_of(1, WARWOLF), Some(1), "{}", s.context());
    clean(&s);
}

/// Predaplant Drosophyllum Hydra: "You can Special Summon this card (from your hand or GY) by Tributing 1 monster on either
/// player's field with a Predator Counter." Flytrap places the counter on the opponent's Warwolf first.
#[test]
fn drosophyllum_hydra_tributes_the_opponents_countered_monster() {
    let [flytrap, hydra] = ["Predaplant Flytrap", "Predaplant Drosophyllum Hydra"].map(card);
    let Some(mut s) = field(&[mon(0, flytrap), hand(0, hydra), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(flytrap), SpSummon(hydra)]).unwrap();
    assert_eq!((s.count(0, "mzone", hydra), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Predaplant Banksiogre: "You can Special Summon this card (from your hand) by Tributing 1 opponent's monster with a
/// Predator Counter."
#[test]
fn banksiogre_tributes_the_opponents_countered_monster() {
    let [flytrap, ogre] = ["Predaplant Flytrap", "Predaplant Banksiogre"].map(card);
    let Some(mut s) = field(&[mon(0, flytrap), hand(0, ogre), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(flytrap), SpSummon(ogre)]).unwrap();
    assert_eq!((s.count(0, "mzone", ogre), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Predaplant Heliamphorhynchus: "If your opponent controls a monster with a Predator Counter: You can Special Summon this
/// card from your hand."
#[test]
fn heliamphorhynchus_comes_out_when_the_opponent_has_a_counter() {
    let [flytrap, helia] = ["Predaplant Flytrap", "Predaplant Heliamphorhynchus"].map(card);
    let Some(mut s) = field(&[mon(0, flytrap), hand(0, helia), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(flytrap), Activate(helia)]).unwrap();
    assert_eq!(s.count(0, "mzone", helia), 1, "{}", s.context());
    clean(&s);
}

/// Predaplant Pterapenthes: "Once per turn: You can target 1 monster your opponent controls with a Level less than or equal
/// to this card's; take control of it until the End Phase." Warwolf is Level 4 until Flytrap makes it Level 1.
#[test]
fn pterapenthes_takes_a_level_1_monster() {
    let [flytrap, ptera] = ["Predaplant Flytrap", "Predaplant Pterapenthes"].map(card);
    let Some(mut s) = field(&[mon(0, flytrap), mon(0, ptera), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(flytrap), Activate(ptera)]).unwrap();
    assert!(s.monster(0, WARWOLF).is_some(), "Warwolf wasn't taken: {}", s.context());
    clean(&s);
}

/// Predaplant Moray Nepenthes: "This card gains 200 ATK for each Predator Counter on the field."
#[test]
fn moray_nepenthes_gains_atk_for_a_counter() {
    let [flytrap, moray] = ["Predaplant Flytrap", "Predaplant Moray Nepenthes"].map(card);
    let Some(mut s) = field(&[mon(0, flytrap), mon(0, moray), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(flytrap)]).unwrap();
    assert_eq!(s.attack_of(0, moray), Some(1800), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Fusion Summons
// ---------------------------------------------------------------------------------------------------------------

/// Predaplant Chimerafflesia: "1 "Predaplant" monster + 1 DARK monster", by Polymerization from the hand. Then "Once per
/// turn: You can target 1 monster on the field with a Level less than or equal to this card's; banish it."
#[test]
fn polymerization_fusion_summons_chimerafflesia_which_banishes() {
    let [chimera, flytrap] = ["Predaplant Chimerafflesia", "Predaplant Flytrap"].map(card);
    let Some(mut s) = duel(&[chimera], &[hand(0, POLYMERIZATION), hand(0, flytrap), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    assert_eq!(s.count(0, "mzone", chimera), 1, "{}", s.context());
    s.prefer(&[(1, WARWOLF), (0, FILLER)]); // the target: any monster of its Level or lower, itself too
    s.run(&[Activate(chimera)]).unwrap();
    assert_eq!(s.count(1, "removed", WARWOLF), 1, "{}", s.context());
    clean(&s);
}

/// Predaplant Ambulomelides: "2 "Predaplant" monsters. If this card is Fusion Summoned: You can add 1 "Predaplant" monster
/// or 1 "Predap" Spell/Trap from your Deck, GY, or face-up Extra Deck to your hand."
#[test]
fn ambulomelides_searches_when_fusion_summoned() {
    let [ambulo, flytrap, spino, byblisp] =
        ["Predaplant Ambulomelides", "Predaplant Flytrap", "Predaplant Spinodionaea", "Predaplant Byblisp"].map(card);
    let spawns = buried(&[hand(0, POLYMERIZATION), hand(0, flytrap), hand(0, spino), deck(0, byblisp)]);
    let Some(mut s) = duel(&[ambulo], &spawns) else { return };
    s.prefer(&[(0, byblisp), (0, FILLER)]);
    s.run(&[Activate(POLYMERIZATION), Chain(ambulo)]).unwrap();
    assert_eq!((s.count(0, "mzone", ambulo), s.count(0, "hand", byblisp)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Predaplant Chlamydosundew: "During your Main Phase: You can Fusion Summon 1 DARK Fusion Monster from your Extra Deck,
/// using monsters from your hand, field [...] as Fusion Material, including this card." Starving Venom Fusion Dragon:
/// "2 DARK monsters on the field, except Tokens".
#[test]
fn chlamydosundew_fusion_summons_starving_venom() {
    let [sundew, venom] = ["Predaplant Chlamydosundew", "Starving Venom Fusion Dragon"].map(card);
    let Some(mut s) = duel(&[venom], &[mon(0, sundew), mon(0, FILLER)]) else { return };
    s.run(&[Activate(sundew)]).unwrap();
    assert_eq!((s.count(0, "mzone", venom), s.count(0, "grave", sundew)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Predaprime Fusion: "If a "Predaplant" monster(s) is on the field: Fusion Summon 1 DARK Fusion Monster from your Extra
/// Deck, using monsters from either field as material, including 2 or more DARK monsters you control."
#[test]
fn predaprime_fusion_summons_starving_venom() {
    let [prime, flytrap, venom] = ["Predaprime Fusion", "Predaplant Flytrap", "Starving Venom Fusion Dragon"].map(card);
    let Some(mut s) = duel(&[venom], &[hand(0, prime), mon(0, flytrap), mon(0, FILLER)]) else { return };
    s.run(&[Activate(prime)]).unwrap();
    assert_eq!((s.count(0, "mzone", venom), s.count(0, "grave", flytrap)), (1, 1), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Revives and the Fusion Monsters
// ---------------------------------------------------------------------------------------------------------------

/// Predaponics: "Once per turn: You can Special Summon 1 Level 4 or lower "Predaplant" monster from your hand or GY, but
/// negate its effects".
#[test]
fn predaponics_revives_a_predaplant() {
    let [ponics, flytrap] = ["Predaponics", "Predaplant Flytrap"].map(card);
    let Some(mut s) = field(&[spell(0, ponics), grave(0, flytrap)]) else { return };
    s.run(&[Activate(ponics)]).unwrap();
    assert_eq!(s.count(0, "mzone", flytrap), 1, "{}", s.context());
    clean(&s);
}

/// Predapruning: "Activate this card by targeting 1 "Predaplant" monster in your Graveyard; Special Summon it and equip it
/// with this card."
#[test]
fn predapruning_revives_and_equips() {
    let [pruning, flytrap] = ["Predapruning", "Predaplant Flytrap"].map(card);
    let Some(mut s) = field(&[hand(0, pruning), grave(0, flytrap)]) else { return };
    s.run(&[Activate(pruning)]).unwrap();
    assert_eq!((s.count(0, "mzone", flytrap), s.count(0, "szone", pruning)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Greedy Venom Fusion Dragon: "Once per turn: You can target 1 face-up monster on the field; until the end of this turn,
/// change that target's ATK to 0, also that target has its effects negated."
#[test]
fn greedy_venom_makes_a_monster_0_atk() {
    let greedy = card("Greedy Venom Fusion Dragon");
    let Some(mut s) = field(&[mon(0, greedy), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF)]); // the target: any face-up monster, itself too
    s.run(&[Activate(greedy)]).unwrap();
    assert_eq!(s.attack_of(1, WARWOLF), Some(0), "{}", s.context());
    clean(&s);
}

/// Thorns of Violet Poison: "Target 1 "Starving Venom Fusion Dragon" in your Monster Zone; it cannot attack this turn, also
/// destroy as many monsters your opponent controls as possible with less ATK than that monster".
#[test]
fn thorns_of_violet_poison_destroys_the_weaker_monsters() {
    let [thorns, venom] = ["Thorns of Violet Poison", "Starving Venom Fusion Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, thorns), mon(0, venom), mon(1, WARWOLF), mon(1, FILLER)]) else { return };
    s.decline(&[thorns]); // keep the hand: no discard for damage
    s.run(&[Activate(thorns)]).unwrap();
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(1, "grave", FILLER)), (1, 1), "{}", s.context());
    clean(&s);
}
