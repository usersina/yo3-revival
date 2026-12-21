//! Post-5D's batch 12 (engine/added/cards.tsv, "Post-5D's batch 12: Celina's Lunalight (ARC-V)"): Celina's Lunalights,
//! Beast-Warriors that search, revive and fuse each other. Printed cards: anime off (`Scenario::start_field`). Each
//! scenario runs the real core and compares both clients' boards after each step. Covered: Gold Leo's search and discard,
//! White Rabbit's revival with Blue Cat's doubling, Emerald Bird's draw sending Silver Hound for its summon from the Deck,
//! Purple Butterfly's boost from the hand, and Lunalight Fusion. Lunalight Masquerade's wider materials are in
//! `tests/material_search.rs`; the rest is played by the self-play and fuzz of `task check:added`. Lunalight Wolf and
//! Lunalight Tiger are Pendulum Monsters, which the client can't show: left out.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}\n{}", s.problems, s.context());
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn extra(team: u32, cid: u16) -> Spawn { Spawn { team, place: Extra, cid } }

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

/// Lunalight Gold Leo: "If this card is Normal or Special Summoned: You can add 1 "Lunalight" monster from your Deck to
/// your hand, except "Lunalight Gold Leo", then discard 1 card. If a "Lunalight" monster(s) is sent to your GY, while this
/// card is in your Monster Zone ...: You can target 1 of them; add it to your hand." Blue Cat is searched, discarded and
/// back in the hand; the six Feral Imps stay.
#[test]
fn gold_leo_searches_discards_and_takes_the_discarded_lunalight_back() {
    let [leo, cat] = ["Lunalight Gold Leo", "Lunalight Blue Cat"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, leo), deck(0, cat)])) else { return };
    s.prefer(&[(0, cat)]);
    s.run(&[Summon(leo)]).unwrap();
    assert_eq!((s.count(0, "hand", cat), s.count(0, "grave", cat), s.count(0, "hand", FILLER)), (1, 0, 6), "{}", s.context());
    clean(&s);
}

/// Lunalight White Rabbit: "When this card is Normal Summoned: You can target 1 "Lunalight" monster in your Graveyard ...
/// Special Summon it in Defense Position." Blue Cat: "If this card is Special Summoned: You can target 1 "Lunalight"
/// monster you control, except "Lunalight Blue Cat"; its ATK becomes double its original ATK": Rabbit's 800 becomes 1600.
#[test]
fn white_rabbit_revives_blue_cat_which_doubles_the_rabbit() {
    let [rabbit, cat] = ["Lunalight White Rabbit", "Lunalight Blue Cat"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, rabbit), grave(0, cat)])) else { return };
    s.run(&[Summon(rabbit)]).unwrap();
    assert_eq!((s.position_of(0, cat), s.attack_of(0, rabbit)), (Some(4), Some(1600)), "{}", s.context());
    clean(&s);
}

/// Lunalight Emerald Bird: "If this card is Normal or Special Summoned: You can send 1 "Lunalight" card from your hand to
/// the GY, and if you do, draw 1 card." Silver Hound sent so: "If this card is sent to the GY by card effect: You can
/// Special Summon 1 "Lunalight" monster from your Deck, except "Lunalight Silver Hound"". Blue Cat comes from the Deck.
#[test]
fn emerald_bird_sends_silver_hound_which_summons_from_the_deck() {
    let [bird, hound, cat] = ["Lunalight Emerald Bird", "Lunalight Silver Hound", "Lunalight Blue Cat"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, bird), hand(0, hound), deck(0, FILLER), deck(0, cat)])) else { return };
    s.prefer(&[(0, hound), (0, cat)]);
    s.run(&[Summon(bird)]).unwrap();
    assert_eq!((s.count(0, "grave", hound), s.count(0, "mzone", cat)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Lunalight Purple Butterfly: "You can send this card from your hand or field to the Graveyard, then target 1 "Lunalight"
/// monster you control; it gains 1000 ATK until the end of this turn." Blue Cat: 1600 + 1000.
#[test]
fn purple_butterfly_from_the_hand_gives_1000_atk() {
    let [butterfly, cat] = ["Lunalight Purple Butterfly", "Lunalight Blue Cat"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, butterfly), mon(0, cat)])) else { return };
    s.run(&[Activate(butterfly)]).unwrap();
    assert_eq!((s.count(0, "grave", butterfly), s.attack_of(0, cat)), (1, Some(2600)), "{}", s.context());
    clean(&s);
}

/// Lunalight Fusion: "Fusion Summon 1 "Lunalight" Fusion Monster from your Extra Deck, using monsters from your hand or
/// field as Fusion Material." Cat Dancer ("2 "Lunalight" monsters") from Blue Cat and Gold Leo in the hand.
#[test]
fn lunalight_fusion_summons_cat_dancer_from_the_hand() {
    let [fusion, dancer, cat, leo] = ["Lunalight Fusion", "Lunalight Cat Dancer", "Lunalight Blue Cat", "Lunalight Gold Leo"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, fusion), hand(0, cat), hand(0, leo), extra(0, dancer)])) else { return };
    s.prefer(&[(0, dancer), (0, cat), (0, leo)]);
    s.run(&[Activate(fusion)]).unwrap();
    assert_eq!((s.count(0, "mzone", dancer), s.count(0, "grave", cat), s.count(0, "grave", leo)), (1, 1, 1), "{}", s.context());
    clean(&s);
}
