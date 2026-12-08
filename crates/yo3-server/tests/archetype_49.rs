//! Batch 49 (rows 7791-7793 of engine/added/cards.tsv): the cards an imported Blue-Eyes deck needed that no rule had brought.
//! The White Stone of Ancients supports "Blue-Eyes" without being one (no set code, no game card named in quotes); The Melody
//! of Awakening Dragon and Dragon Revival Rhapsody are in no archetype. Printed cards, anime off (`Scenario::start_field`).
//! Covered: every effect: the Stone's End Phase summon and its banish to recover a Blue-Eyes, the Melody's discard and two
//! Dragons searched, the Rhapsody's two Dragons revived under a Spellcaster and the opponent's damage cut to nothing.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const BEWD: u16 = 4007; // Blue-Eyes White Dragon: Level 8 Dragon Normal Monster, 3000/2500
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100 (5165 is another card of that name)

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }

/// `cards` with six Feral Imps on top of team 0's Deck first: the opening hand (5) and turn 1's draw (1) take those.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

fn field(spawns: &[Spawn]) -> Option<Scenario> {
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_field(&engine_dir()?, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    Some(s)
}

/// The Melody of Awakening Dragon: "Discard 1 card; add up to 2 Dragon monsters with 3000 or more ATK and 2500 or less DEF from
/// your Deck to your hand." A Feral Imp is the discard; both Blue-Eyes White Dragons in the Deck come to the hand.
#[test]
fn the_melody_of_awakening_dragon_discards_one_and_searches_two_dragons() {
    let melody = card("The Melody of Awakening Dragon");
    let Some(mut s) = field(&buried(&[hand(0, melody), deck(0, BEWD), deck(0, BEWD)])) else { return };
    s.prefer(&[(0, FILLER), (0, BEWD)]);
    s.prefer_most(true);
    s.run(&[Activate(melody)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", BEWD), 2, "{}", s.context());
    assert_eq!((s.count(0, "grave", melody), s.count(0, "grave", FILLER)), (1, 1), "{}", s.context());
}

/// The White Stone of Ancients: "Once per turn, during the End Phase, if this card is in the GY because it was sent there this
/// turn: You can Special Summon 1 "Blue-Eyes" monster from your Deck." The Melody discards the Stone; in that turn's End Phase
/// it Summons the Blue-Eyes White Dragon left in the Deck.
#[test]
fn the_white_stone_of_ancients_summons_a_blue_eyes_in_the_end_phase_it_was_sent() {
    let [stone, melody] = ["The White Stone of Ancients", "The Melody of Awakening Dragon"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, melody), hand(0, stone), deck(0, BEWD), deck(0, BEWD)])) else { return };
    s.prefer(&[(0, stone), (0, BEWD)]);
    s.run_both([&[Activate(melody), Chain(stone), EndTurn], &[EndTurn]]).ok();
    clean(&s);
    assert_eq!(s.count(0, "grave", stone), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", BEWD), 1, "summoned from the Deck in the End Phase: {}", s.context());
}

/// The White Stone of Ancients: "You can banish this card from your GY, then target 1 "Blue-Eyes" monster in your GY; add it to
/// your hand." The Stone is banished and the Blue-Eyes White Dragon in the Graveyard returns to the hand.
#[test]
fn the_white_stone_of_ancients_banishes_itself_to_recover_a_blue_eyes() {
    let stone = card("The White Stone of Ancients");
    let Some(mut s) = field(&[grave(0, stone), grave(0, BEWD)]) else { return };
    s.run(&[Activate(stone)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", stone), s.count(0, "hand", BEWD), s.count(0, "grave", BEWD)), (1, 1, 0), "{}", s.context());
}

/// Dragon Revival Rhapsody: "If you control a Spellcaster monster: You can target up to 2 Dragon monsters in your GY, including at
/// least 1 Normal Monster; Special Summon them, also for the rest of this turn after this card resolves, your opponent takes no
/// damage." Under Dark Magician two Blue-Eyes White Dragons come back in turn 3; one destroys team 1's Feral Imp in battle and
/// team 1 keeps 8000 LP.
/// Without a Spellcaster it can't be activated.
#[test]
fn dragon_revival_rhapsody_revives_two_dragons_and_the_opponent_takes_no_damage() {
    let (rhapsody, magician) = (card("Dragon Revival Rhapsody"), DARK_MAGICIAN);
    let Some(mut s) = field(&[hand(0, rhapsody), mon(0, magician), grave(0, BEWD), grave(0, BEWD), mon(1, FILLER)]) else { return };
    s.prefer(&[(0, BEWD), (0, FILLER), (1, FILLER)]); // the Dragons to revive, and Feral Imps at turn 1's hand-size discard
    s.prefer_most(true);
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    let imps = s.count(1, "grave", FILLER);
    s.run(&[Activate(rhapsody), Attack(BEWD)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", BEWD), 2, "{}", s.context());
    assert_eq!(s.count(1, "grave", FILLER) - imps, 1, "a Blue-Eyes attacked and destroyed the Imp: {}", s.context());
    assert_eq!(s.lp(1), 8000, "no damage for the rest of the turn, not the 1700 of that battle: {}", s.context());

    let Some(mut s) = field(&[hand(0, rhapsody), grave(0, BEWD), grave(0, BEWD)]) else { return };
    assert!(s.run(&[Activate(rhapsody)]).is_err(), "no Spellcaster: {}", s.context());
    clean(&s);
    assert_eq!(s.count(0, "hand", rhapsody), 1, "{}", s.context());
}
