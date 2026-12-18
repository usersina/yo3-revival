//! Post-5D's batch 1 (engine/added/cards.tsv, "Post-5D's batch 1: Frightfur (Sora, ARC-V)"): Sora's Fluffals, Edge Imps
//! and Frightfurs, with Toy Vendor, Suture Rebirth and Fusion Fright Waltz. Printed cards: anime off
//! (`Scenario::start_field`). Each scenario runs the real core and compares both clients' boards after each step.
//! Covered: the deck's searches (Fluffal Dog, Owl, Bear, Frightfur Patchwork), each way it Fusion Summons (Polymerization,
//! Frightfur Fusion from the GY, Frightfur Factory, Fluffal Owl's own), the Fusion Materials' triggers (Fluffal Cat,
//! Penguin), its Special Summons (Mouse, Penguin, Sheep, Edge Imp Sabres), its revives (Frightfur Reborn, Suture Rebirth,
//! Designer Frightfur) and the Fusion Monsters' effects (Kraken, Leo, Tiger, Daredevil), Edge Imp Tomahawk's burn and Toy
//! Vendor's search. Not covered here: the self-play and fuzz of `task check:added` play the rest.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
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

/// Fluffal Dog: "When this card is Normal or Special Summoned from the hand: You can add 1 "Edge Imp Sabres" or 1 "Fluffal"
/// monster from your Deck to your hand, except "Fluffal Dog"."
#[test]
fn fluffal_dog_searches_a_fluffal() {
    let [dog, bear] = ["Fluffal Dog", "Fluffal Bear"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, dog), deck(0, bear)])) else { return };
    s.run(&[Summon(dog), Chain(dog)]).unwrap();
    assert_eq!((s.count(0, "mzone", dog), s.count(0, "hand", bear)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Fluffal Owl: "When this card is Normal or Special Summoned from the hand: You can add 1 "Polymerization" from your Deck
/// to your hand."
#[test]
fn fluffal_owl_searches_polymerization() {
    let owl = card("Fluffal Owl");
    let Some(mut s) = field(&buried(&[hand(0, owl), deck(0, POLYMERIZATION)])) else { return };
    s.run(&[Summon(owl), Chain(owl)]).unwrap();
    assert_eq!(s.count(0, "hand", POLYMERIZATION), 1, "{}", s.context());
    clean(&s);
}

/// Fluffal Bear: "You can send this card from your hand to the Graveyard; Set 1 "Toy Vendor" directly from your Deck to your
/// Spell & Trap Zone."
#[test]
fn fluffal_bear_sets_toy_vendor_from_the_deck() {
    let [bear, vendor] = ["Fluffal Bear", "Toy Vendor"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, bear), deck(0, vendor)])) else { return };
    s.run(&[Activate(bear)]).unwrap();
    assert_eq!((s.count(0, "grave", bear), s.count(0, "szone", vendor)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Frightfur Patchwork: "Add 1 "Edge Imp" monster and 1 "Polymerization" from your Deck to your hand."
#[test]
fn frightfur_patchwork_adds_an_edge_imp_and_polymerization() {
    let [patchwork, sabres] = ["Frightfur Patchwork", "Edge Imp Sabres"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, patchwork), deck(0, sabres), deck(0, POLYMERIZATION)])) else { return };
    s.run(&[Activate(patchwork)]).unwrap();
    assert_eq!((s.count(0, "hand", sabres), s.count(0, "hand", POLYMERIZATION)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Toy Vendor: "If this card is sent to the Graveyard: You can add 1 "Edge Imp Sabres" or 1 "Fluffal" monster from your
/// Deck to your hand." Fluffal Wings sends it (after banishing itself and a Fluffal to draw).
#[test]
fn toy_vendor_searches_when_fluffal_wings_sends_it_to_the_graveyard() {
    let [wings, vendor, bear, sabres] = ["Fluffal Wings", "Toy Vendor", "Fluffal Bear", "Edge Imp Sabres"].map(card);
    let Some(mut s) = field(&buried(&[grave(0, wings), grave(0, bear), spell(0, vendor), deck(0, sabres)])) else { return };
    s.prefer(&[(0, bear), (0, sabres), (0, FILLER)]);
    s.run(&[Activate(wings)]).unwrap(); // Toy Vendor's trigger is answered yes within Wings' chain
    assert_eq!((s.count(0, "removed", wings), s.count(0, "removed", bear)), (1, 1), "{}", s.context());
    assert_eq!((s.count(0, "grave", vendor), s.count(0, "hand", sabres)), (1, 1), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Fusion Summons
// ---------------------------------------------------------------------------------------------------------------

/// Frightfur Bear: ""Edge Imp Sabres" + "Fluffal Bear"", by Polymerization from the hand.
#[test]
fn polymerization_fusion_summons_frightfur_bear() {
    let [fbear, sabres, bear] = ["Frightfur Bear", "Edge Imp Sabres", "Fluffal Bear"].map(card);
    let Some(mut s) = duel(&[fbear], &[hand(0, POLYMERIZATION), hand(0, sabres), hand(0, bear)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    assert_eq!((s.count(0, "mzone", fbear), s.count(0, "grave", sabres), s.count(0, "grave", bear)), (1, 1, 1), "{}", s.context());
    clean(&s);
}

/// Fluffal Cat: "If this card is sent to the Graveyard as a Fusion Material for a Fusion Summon: You can target 1
/// "Polymerization" in your Graveyard; add it to your hand." Frightfur Wolf: "Edge Imp Sabres" + 1 or more "Fluffal".
#[test]
fn fluffal_cat_returns_polymerization_after_a_fusion_summon() {
    let [wolf, sabres, cat] = ["Frightfur Wolf", "Edge Imp Sabres", "Fluffal Cat"].map(card);
    let Some(mut s) = duel(&[wolf], &[hand(0, POLYMERIZATION), hand(0, sabres), hand(0, cat)]) else { return };
    s.run(&[Activate(POLYMERIZATION), Chain(cat)]).unwrap();
    assert_eq!((s.count(0, "mzone", wolf), s.count(0, "hand", POLYMERIZATION)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Fluffal Penguin: "If this card is sent to the Graveyard as a Fusion Material for a Fusion Summon of a "Frightfur" Fusion
/// Monster: You can draw 2 cards, then discard 1 card." Frightfur Tiger: "Edge Imp Sabres" + 1 or more "Fluffal".
#[test]
fn fluffal_penguin_draws_two_and_discards_one_after_a_frightfur_fusion() {
    let [tiger, sabres, penguin] = ["Frightfur Tiger", "Edge Imp Sabres", "Fluffal Penguin"].map(card);
    let Some(mut s) = duel(&[tiger], &[hand(0, POLYMERIZATION), hand(0, sabres), hand(0, penguin)]) else { return };
    let before = s.state()[0]["hand"].as_array().map_or(0, Vec::len);
    s.run(&[Activate(POLYMERIZATION), Chain(penguin)]).unwrap();
    let after = s.state()[0]["hand"].as_array().map_or(0, Vec::len);
    assert_eq!(s.count(0, "mzone", tiger), 1, "{}", s.context());
    assert_eq!(after, before - 3 + 1, "three cards to the Fusion, two drawn, one discarded: {}", s.context());
    clean(&s);
}

/// Frightfur Fusion: "Fusion Summon 1 "Frightfur" Fusion Monster from your Extra Deck, by banishing Fusion Materials listed
/// on it from your field or Graveyard."
#[test]
fn frightfur_fusion_banishes_materials_from_the_graveyard() {
    let [fusion, fbear, sabres, bear] = ["Frightfur Fusion", "Frightfur Bear", "Edge Imp Sabres", "Fluffal Bear"].map(card);
    let Some(mut s) = duel(&[fbear], &[hand(0, fusion), grave(0, sabres), grave(0, bear)]) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    assert_eq!((s.count(0, "mzone", fbear), s.count(0, "removed", sabres), s.count(0, "removed", bear)), (1, 1, 1), "{}", s.context());
    clean(&s);
}

/// Frightfur Factory: "You can banish 1 "Polymerization" Spell Card or "Fusion" Spell Card from your Graveyard; Fusion
/// Summon 1 "Frightfur" Fusion Monster from your Extra Deck, using monsters from your hand or your side of the field."
#[test]
fn frightfur_factory_banishes_polymerization_to_fusion_summon() {
    let [factory, fbear, sabres, bear] = ["Frightfur Factory", "Frightfur Bear", "Edge Imp Sabres", "Fluffal Bear"].map(card);
    let Some(mut s) = duel(&[fbear], &[spell(0, factory), grave(0, POLYMERIZATION), hand(0, sabres), hand(0, bear)]) else { return };
    s.run(&[Activate(factory)]).unwrap();
    assert_eq!((s.count(0, "mzone", fbear), s.count(0, "removed", POLYMERIZATION)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Fluffal Owl: "You can pay 500 LP; Fusion Summon 1 "Frightfur" Fusion Monster from your Extra Deck, using monsters from
/// your hand or field as Fusion Materials." Owl itself and Edge Imp Sabres make Frightfur Wolf.
#[test]
fn fluffal_owl_pays_500_to_fusion_summon_a_frightfur() {
    let [owl, wolf, sabres] = ["Fluffal Owl", "Frightfur Wolf", "Edge Imp Sabres"].map(card);
    let Some(mut s) = duel(&[wolf], &[mon(0, owl), hand(0, sabres)]) else { return };
    s.run(&[Activate(owl)]).unwrap();
    assert_eq!((s.count(0, "mzone", wolf), s.lp(0)), (1, 7500), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Special Summons and revives
// ---------------------------------------------------------------------------------------------------------------

/// Fluffal Mouse: "During your Main Phase: You can Special Summon up to 2 copies of "Fluffal Mouse" from your Deck."
#[test]
fn fluffal_mouse_summons_two_copies_from_the_deck() {
    let mouse = card("Fluffal Mouse");
    let Some(mut s) = field(&buried(&[mon(0, mouse), deck(0, mouse), deck(0, mouse)])) else { return };
    s.run(&[Activate(mouse)]).unwrap();
    let summoned = s.count(0, "mzone", mouse) - 1;
    assert!((1..=2).contains(&summoned), "one or two copies (\"up to 2\"): {}", s.context());
    assert_eq!(s.count(0, "mzone", mouse) + s.count(0, "deck_cards", mouse), 3, "{}", s.context());
    clean(&s);
}

/// Fluffal Penguin: "During your Main Phase: You can Special Summon 1 "Fluffal" monster from your hand, except "Fluffal
/// Penguin"."
#[test]
fn fluffal_penguin_summons_a_fluffal_from_the_hand() {
    let [penguin, leo] = ["Fluffal Penguin", "Fluffal Leo"].map(card);
    let Some(mut s) = field(&[mon(0, penguin), hand(0, leo)]) else { return };
    s.run(&[Activate(penguin)]).unwrap();
    assert_eq!(s.count(0, "mzone", leo), 1, "{}", s.context());
    clean(&s);
}

/// Fluffal Sheep: "If you control a "Fluffal" monster, except "Fluffal Sheep", you can Special Summon this card (from your
/// hand)."
#[test]
fn fluffal_sheep_summons_itself_beside_a_fluffal() {
    let [sheep, leo] = ["Fluffal Sheep", "Fluffal Leo"].map(card);
    let Some(mut s) = field(&[mon(0, leo), hand(0, sheep)]) else { return };
    s.run(&[SpSummon(sheep)]).unwrap();
    assert_eq!(s.count(0, "mzone", sheep), 1, "{}", s.context());
    clean(&s);
}

/// Edge Imp Sabres: "If this card is in your GY: You can place 1 card from your hand on the top of the Deck; Special Summon
/// this card in Defense Position."
#[test]
fn edge_imp_sabres_returns_a_card_to_the_deck_to_revive_itself() {
    let sabres = card("Edge Imp Sabres");
    let Some(mut s) = field(&[grave(0, sabres)]) else { return };
    s.run(&[Activate(sabres)]).unwrap();
    assert_eq!((s.count(0, "mzone", sabres), s.count(0, "grave", sabres)), (1, 0), "{}", s.context());
    clean(&s);
}

/// Frightfur Reborn: "Target 1 "Frightfur" monster in your Graveyard; Special Summon it." Edge Imp Frightfuloid is "always
/// treated as a "Frightfur" card" (a Fusion Monster put in the GY without its Fusion Summon can't be revived).
#[test]
fn frightfur_reborn_revives_a_frightfur() {
    let [reborn, frightfuloid] = ["Frightfur Reborn", "Edge Imp Frightfuloid"].map(card);
    let Some(mut s) = field(&[hand(0, reborn), grave(0, frightfuloid)]) else { return };
    s.run(&[Activate(reborn)]).unwrap();
    assert_eq!(s.count(0, "mzone", frightfuloid), 1, "{}", s.context());
    clean(&s);
}

/// Suture Rebirth: "Target 1 "Fluffal" or "Frightfur" monster in your Graveyard; Special Summon it, but its effects are
/// negated."
#[test]
fn suture_rebirth_revives_a_fluffal() {
    let [suture, leo] = ["Suture Rebirth", "Fluffal Leo"].map(card);
    let Some(mut s) = field(&[hand(0, suture), grave(0, leo)]) else { return };
    s.run(&[Activate(suture)]).unwrap();
    assert_eq!(s.count(0, "mzone", leo), 1, "{}", s.context());
    clean(&s);
}

/// Designer Frightfur (a Normal Trap): "Target 1 "Edge Imp" or "Fluffal" monster in your Graveyard; Special Summon it."
/// Set, then activated the next turn.
#[test]
fn designer_frightfur_revives_an_edge_imp() {
    let [designer, sabres] = ["Designer Frightfur", "Edge Imp Sabres"].map(card);
    let Some(mut s) = field(&[set(0, designer), grave(0, sabres)]) else { return };
    s.run(&[EndTurn, Activate(designer)]).unwrap();
    assert_eq!(s.count(0, "mzone", sabres), 1, "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// The Fusion Monsters and the burn
// ---------------------------------------------------------------------------------------------------------------

/// Frightfur Kraken: "Once per turn: You can target 1 monster your opponent controls; send it to the Graveyard."
#[test]
fn frightfur_kraken_sends_an_opponents_monster_to_the_graveyard() {
    let kraken = card("Frightfur Kraken");
    let Some(mut s) = field(&[mon(0, kraken), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(kraken)]).unwrap();
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
    clean(&s);
}

/// Frightfur Leo: "You can target 1 face-up monster your opponent controls; destroy it, and if you do, inflict damage to
/// your opponent equal to the destroyed monster's original ATK."
#[test]
fn frightfur_leo_destroys_a_monster_and_burns_its_attack() {
    let leo = card("Frightfur Leo");
    let Some(mut s) = field(&[mon(0, leo), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(leo)]).unwrap();
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 8000 - 2000), "{}", s.context());
    clean(&s);
}

/// Frightfur Tiger: "All "Frightfur" monsters you control gain 300 ATK for each "Fluffal" monster and "Frightfur" monster
/// you control." Tiger (1900) and a Fluffal Leo: 1900 + 2 × 300.
#[test]
fn frightfur_tiger_gains_attack_for_each_fluffal_and_frightfur() {
    let [tiger, leo] = ["Frightfur Tiger", "Fluffal Leo"].map(card);
    let Some(mut s) = field(&[mon(0, tiger), mon(0, leo)]) else { return };
    s.pass().unwrap();
    assert_eq!(s.attack_of(0, tiger), Some(1900 + 600), "{}", s.context());
    clean(&s);
}

/// Frightfur Daredevil: "When this card destroys an opponent's monster by battle: You can inflict 1000 damage to your
/// opponent." 3000 into Warwolf's 2000: 1000 battle damage and 1000 more.
#[test]
fn frightfur_daredevil_burns_1000_after_destroying_a_monster() {
    let daredevil = card("Frightfur Daredevil");
    let Some(mut s) = field(&[mon(0, daredevil), mon(1, WARWOLF)]) else { return };
    s.run(&[Attack(daredevil), Chain(daredevil)]).unwrap();
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 8000 - 1000 - 1000), "{}", s.context());
    clean(&s);
}

/// Edge Imp Tomahawk: "You can send 1 "Edge Imp" monster from your hand to the Graveyard; inflict 800 damage to your
/// opponent."
#[test]
fn edge_imp_tomahawk_sends_an_edge_imp_for_800_damage() {
    let [tomahawk, sabres] = ["Edge Imp Tomahawk", "Edge Imp Sabres"].map(card);
    let Some(mut s) = field(&[mon(0, tomahawk), hand(0, sabres)]) else { return };
    s.prefer(&[(0, sabres)]);
    s.choose_options(&[0]);
    s.run(&[Activate(tomahawk)]).unwrap();
    assert_eq!((s.count(0, "grave", sabres), s.lp(1)), (1, 7200), "{}", s.context());
    clean(&s);
}
