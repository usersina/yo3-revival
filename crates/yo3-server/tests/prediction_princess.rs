//! Post-5D's batch 7 (engine/added/cards.tsv, "Post-5D's batch 7: Prediction Princess (Aura, ARC-V)"): Aura's Prediction
//! Princesses, Flip monsters that bring the Ritual Monster Tarotrei and its Ritual Spells. Printed cards: anime off
//! (`Scenario::start_field`). Each scenario runs the real core and compares both clients' boards after each step.
//! Covered: each Flip effect (Arrowsylph, Crystaldine, Coinorma, Petalelf, Astromorrigan, Bibliomuse), Tarotrei's Ritual
//! Summon with each Ritual Spell (Underworld Ritual of Prediction from the Graveyard), Tarotrei turning a monster
//! face-down, Bibliomuse coming back Set when Tributed, Prediction Ritual's search from the Graveyard and Black
//! Cat-astrophe ending a Battle Phase. Not covered here: Tarotrei's End Phase summon and its flip face-up, the Ritual
//! Spells' Standby Phase effect and Black Cat-astrophe's banish; the self-play and fuzz of `task check:added` play them.
//! Prediction Princess Tarotreith is left out: the client has no Ritual Monster of its kind.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 EARTH, 2000/100, no effect

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}\n{}", s.problems, s.context());
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn setmon(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterSet, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// Six filler cards on top of the Deck, so the opening and turn draws leave these cards in it.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

fn field(spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard takes Feral Imps, not the card under test
    Some(s)
}

fn pp(name: &str) -> u16 { card(&format!("Prediction Princess {name}")) }

/// Arrowsylph: "FLIP: You can add 1 Ritual Spell from your Deck or GY to your hand."
#[test]
fn arrowsylph_flipped_adds_a_ritual_spell() {
    let arrowsylph = pp("Arrowsylph");
    let ritual = card("Prediction Ritual");
    let Some(mut s) = field(&buried(&[setmon(0, arrowsylph), deck(0, ritual)])) else { return };
    s.run(&[Reposition(arrowsylph), Chain(arrowsylph)]).unwrap();
    assert_eq!(s.count(0, "hand", ritual), 1, "{}", s.context());
    clean(&s);
}

/// Crystaldine: "FLIP: You can add 1 Ritual Monster from your Deck or GY to your hand."
#[test]
fn crystaldine_flipped_adds_a_ritual_monster() {
    let [crystaldine, tarotrei] = ["Crystaldine", "Tarotrei"].map(pp);
    let Some(mut s) = field(&buried(&[setmon(0, crystaldine), deck(0, tarotrei)])) else { return };
    s.run(&[Reposition(crystaldine), Chain(crystaldine)]).unwrap();
    assert_eq!(s.count(0, "hand", tarotrei), 1, "{}", s.context());
    clean(&s);
}

/// Coinorma: "FLIP: You can Special Summon 1 Level 3 or higher Flip monster from your hand or Deck in face-down Defense
/// Position." Petalelf from the Deck.
#[test]
fn coinorma_flipped_sets_a_flip_monster_from_the_deck() {
    let [coinorma, petalelf] = ["Coinorma", "Petalelf"].map(pp);
    let Some(mut s) = field(&buried(&[setmon(0, coinorma), deck(0, petalelf)])) else { return };
    s.run(&[Reposition(coinorma), Chain(coinorma)]).unwrap();
    assert_eq!((s.count(0, "mzone", petalelf), s.position_of(0, petalelf)), (1, Some(8)), "{}", s.context());
    clean(&s);
}

/// Petalelf: "FLIP: You can change all face-up Attack Position monsters your opponent controls to face-up Defense Position."
#[test]
fn petalelf_flipped_puts_the_opponents_monsters_in_defense() {
    let petalelf = pp("Petalelf");
    let Some(mut s) = field(&buried(&[setmon(0, petalelf), mon(1, WARWOLF)])) else { return };
    s.run(&[Reposition(petalelf), Chain(petalelf)]).unwrap();
    assert_eq!(s.position_of(1, WARWOLF), Some(4), "{}", s.context());
    clean(&s);
}

/// Astromorrigan: "FLIP: During the End Phase of this turn, destroy as many Defense Position monsters your opponent controls
/// as possible, and if you do, inflict 500 damage to your opponent for each monster destroyed."
#[test]
fn astromorrigan_flipped_destroys_defense_monsters_at_the_end_phase() {
    let astromorrigan = pp("Astromorrigan");
    let Some(mut s) = field(&buried(&[setmon(0, astromorrigan), def(1, WARWOLF)])) else { return };
    s.run_both([&[Reposition(astromorrigan), EndTurn], &[]]).unwrap();
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 8000 - 500), "{}", s.context());
    clean(&s);
}

/// Bibliomuse: "FLIP: You can add 1 "Prediction Princess" monster, except "Prediction Princess Bibliomuse", and 1 Ritual Spell
/// from your Deck to your hand."
#[test]
fn bibliomuse_flipped_adds_a_princess_and_a_ritual_spell() {
    let [bibliomuse, petalelf] = ["Bibliomuse", "Petalelf"].map(pp);
    let ritual = card("Prediction Ritual");
    let Some(mut s) = field(&buried(&[setmon(0, bibliomuse), deck(0, petalelf), deck(0, ritual)])) else { return };
    s.run(&[Reposition(bibliomuse), Chain(bibliomuse)]).unwrap();
    assert_eq!((s.count(0, "hand", petalelf), s.count(0, "hand", ritual)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Tarotrei: "You can Ritual Summon this card with "Prediction Ritual"." Bibliomuse (Level 9) from the hand is the Tribute,
/// and "If this card is Tributed and sent to the GY: You can Special Summon this card in face-down Defense Position."
#[test]
fn tarotrei_is_ritual_summoned_and_bibliomuse_comes_back_set() {
    let [tarotrei, bibliomuse] = ["Tarotrei", "Bibliomuse"].map(pp);
    let ritual = card("Prediction Ritual");
    let Some(mut s) = field(&buried(&[hand(0, ritual), hand(0, tarotrei), hand(0, bibliomuse)])) else { return };
    s.prefer(&[(0, bibliomuse)]);
    s.run(&[Activate(ritual), Chain(bibliomuse)]).unwrap();
    assert_eq!((s.count(0, "mzone", tarotrei), s.position_of(0, bibliomuse)), (1, Some(8)), "{}", s.context());
    clean(&s);
}

/// Underworld Ritual of Prediction: "Ritual Summon any "Prediction Princess" Ritual Monster from your hand or GY". Tarotrei
/// from the Graveyard, two Feral Imps and a Petalelf (11) on the field as the Tributes.
#[test]
fn underworld_ritual_summons_tarotrei_from_the_graveyard() {
    let [tarotrei, petalelf] = ["Tarotrei", "Petalelf"].map(pp);
    let ritual = card("Underworld Ritual of Prediction");
    let Some(mut s) = field(&buried(&[hand(0, ritual), grave(0, tarotrei), mon(0, FILLER), mon(0, FILLER), mon(0, petalelf)])) else { return };
    s.prefer_most(true);
    s.run(&[Activate(ritual)]).unwrap();
    assert_eq!(s.count(0, "mzone", tarotrei), 1, "{}", s.context());
    clean(&s);
}

/// Tarotrei: "(Quick Effect): You can target 1 face-up monster on the field; change it to face-down Defense Position."
#[test]
fn tarotrei_turns_a_monster_face_down() {
    let tarotrei = pp("Tarotrei");
    let Some(mut s) = field(&buried(&[mon(0, tarotrei), mon(1, WARWOLF)])) else { return };
    s.prefer(&[(1, WARWOLF)]);
    s.run(&[Activate(tarotrei)]).unwrap();
    assert_eq!(s.position_of(1, WARWOLF), Some(8), "{}", s.context());
    clean(&s);
}

/// Prediction Ritual: "During your Main Phase, except the turn this card was sent to the GY: You can banish this card from
/// your GY; add 1 "Prediction Princess" monster from your Deck to your hand."
#[test]
fn prediction_ritual_banished_from_the_graveyard_searches_a_princess() {
    let petalelf = pp("Petalelf");
    let ritual = card("Prediction Ritual");
    // two more Feral Imps on top: the turn's draws come before the search
    let Some(mut s) = field(&buried(&[deck(0, FILLER), deck(0, FILLER), grave(0, ritual), deck(0, petalelf)])) else { return };
    s.run(&[EndTurn, Activate(ritual)]).unwrap();
    assert_eq!((s.count(0, "removed", ritual), s.count(0, "hand", petalelf)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Black Cat-astrophe: "During your opponent's Battle Phase, if you control 2 or more face-down Defense Position monsters: End
/// the Battle Phase."
#[test]
fn black_cat_astrophe_ends_the_opponents_battle_phase() {
    let [petalelf, coinorma] = ["Petalelf", "Coinorma"].map(pp);
    let cat = card("Black Cat-astrophe");
    let Some(mut s) = field(&buried(&[setmon(0, petalelf), setmon(0, coinorma), set(0, cat), mon(1, WARWOLF)])) else { return };
    s.run_both([&[EndTurn, ChainOnAttack(cat)], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!((s.count(0, "grave", cat), s.position_of(0, petalelf), s.position_of(0, coinorma)), (1, Some(8), Some(8)), "{}", s.context());
    clean(&s);
}
