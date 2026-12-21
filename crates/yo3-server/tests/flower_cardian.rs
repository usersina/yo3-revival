//! Post-5D's batch 11 (engine/added/cards.tsv, "Post-5D's batch 11: Flower Cardian (ARC-V)"): the Flower Cardians, a deck
//! of hanafuda cards that draw and show, and their Spells and Trap. Printed cards: anime off (`Scenario::start_field`).
//! Each scenario runs the real core and compares both clients' boards after each step. Covered: the draw-and-show of Flower
//! Cardian Pine (a Flower Cardian kept, anything else sent away), the summons by condition (Cherry Blossom, Zebra Grass)
//! and by Tribute (Pine with Crane), and Recardination, Flower Gathering and Super Koi Koi. The Synchro Monsters' wider
//! materials are in `tests/material_search.rs`; the rest is played by the self-play and fuzz of `task check:added`.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 EARTH Beast-Warrior, 2000/100, no effect

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}\n{}", s.problems, s.context());
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }

/// Six filler cards on top of the Deck, the opening and first draws: the first card given after them is the next drawn.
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

/// Flower Cardian Pine: "If this card is Normal Summoned: Draw 1 card, show it, then send it to the GY unless it is a
/// "Flower Cardian" monster." Cherry Blossom on top is kept; a Feral Imp is sent away.
#[test]
fn flower_cardian_pine_keeps_a_drawn_flower_cardian_and_sends_anything_else_away() {
    let [pine, cherry] = ["Flower Cardian Pine", "Flower Cardian Cherry Blossom"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, pine), deck(0, cherry)])) else { return };
    s.run(&[Summon(pine)]).unwrap();
    assert_eq!(s.count(0, "hand", cherry), 1, "{}", s.context());
    clean(&s);
    let Some(mut s) = field(&buried(&[hand(0, pine), deck(0, WARWOLF)])) else { return };
    s.run(&[Summon(pine)]).unwrap();
    assert_eq!((s.count(0, "hand", WARWOLF), s.count(0, "grave", WARWOLF)), (0, 1), "{}", s.context());
    clean(&s);
}

/// Flower Cardian Cherry Blossom: "If you control a Level 2 or lower "Flower Cardian" monster: You can Special Summon this
/// card from your hand". Zebra Grass: "While you control a Level 7 or lower "Flower Cardian" monster: You can Special
/// Summon this card from your hand" (effects they activate in the hand). Pine (Level 1) lets Cherry Blossom out, Cherry
/// Blossom (Level 3) Zebra Grass.
#[test]
fn cherry_blossom_and_zebra_grass_follow_lower_flower_cardians() {
    let [pine, cherry, zebra] = ["Flower Cardian Pine", "Flower Cardian Cherry Blossom", "Flower Cardian Zebra Grass"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, pine), hand(0, cherry), hand(0, zebra)])) else { return };
    s.decline(&[zebra]);
    s.run(&[Activate(cherry), Activate(zebra)]).unwrap();
    assert_eq!((s.count(0, "mzone", cherry), s.count(0, "mzone", zebra)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Flower Cardian Pine with Crane: "Must first be Special Summoned (from your hand) by Tributing 1 Level 1 "Flower
/// Cardian" monster ... If this card is Special Summoned: Draw 1 card, and if you do, show it".
#[test]
fn pine_with_crane_tributes_pine_and_draws() {
    let [pine, crane] = ["Flower Cardian Pine", "Flower Cardian Pine with Crane"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, pine), hand(0, crane), deck(0, WARWOLF)])) else { return };
    s.run(&[SpSummon(crane)]).unwrap();
    assert_eq!((s.count(0, "mzone", crane), s.count(0, "grave", pine), s.count(0, "deck", WARWOLF)), (1, 1, 0), "{}", s.context());
    clean(&s);
}

/// Recardination: "Target 1 "Flower Cardian" monster in your Graveyard; add it to your hand, then you can Special Summon 1
/// "Flower Cardian" monster from your hand, ignoring its Summoning conditions." Pine with Crane comes back and out.
#[test]
fn recardination_brings_back_pine_with_crane_ignoring_its_conditions() {
    let [recardination, crane] = ["Recardination", "Flower Cardian Pine with Crane"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, recardination), grave(0, crane)])) else { return };
    s.prefer(&[(0, crane)]);
    s.run(&[Activate(recardination)]).unwrap();
    assert_eq!(s.count(0, "mzone", crane), 1, "{}", s.context());
    clean(&s);
}

/// Flower Gathering: "Special Summon 4 "Flower Cardian" monsters with 100 ATK and different names from your Deck in Attack
/// Position, but their effects are negated".
#[test]
fn flower_gathering_summons_four_100_atk_flower_cardians() {
    let gathering = card("Flower Gathering");
    let names = ["Flower Cardian Pine", "Flower Cardian Cherry Blossom", "Flower Cardian Zebra Grass", "Flower Cardian Willow"];
    let cards = names.map(card);
    let mut spawns = vec![hand(0, gathering)];
    spawns.extend(cards.iter().map(|&c| deck(0, c)));
    let Some(mut s) = field(&buried(&spawns)) else { return };
    s.run(&[Activate(gathering)]).unwrap();
    assert_eq!(cards.map(|c| s.count(0, "mzone", c)), [1; 4], "{}", s.context());
    clean(&s);
}

/// Super Koi Koi: "Excavate the top 3 cards of your Deck and Special Summon as many "Flower Cardian" monsters among them as
/// possible, ignoring their Summoning conditions, but their Levels become 2 ... Banish the remaining cards, face-down, and
/// if you do, lose 1000 LP for each." Two Flower Cardians and a Feral Imp: two out at Level 2, 1000 LP lost.
#[test]
fn super_koi_koi_summons_the_flower_cardians_on_top_at_level_2() {
    let [koi, willow, crane] = ["Super Koi Koi", "Flower Cardian Willow", "Flower Cardian Pine with Crane"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, koi), deck(0, willow), deck(0, crane), deck(0, FILLER)])) else { return };
    s.run(&[Activate(koi)]).unwrap();
    assert_eq!((s.level_of(0, willow), s.level_of(0, crane), s.lp(0)), (Some(2), Some(2), 7000), "{}", s.context());
    clean(&s);
}
