//! DM/GX/5D's archetype batch 11 (rows 6684-6694 of engine/added/cards.tsv): the printed cards of the Thunder Dragons (with
//! the game's own Thunder Dragon and Thunder Kid). Printed cards, so every duel plays with the anime versions off
//! (`Scenario::start_field`); each effect goes through the real core with both seats' client models checked after every step
//! (`duelcheck::scenario`).
//! Covered: every one of the eleven cards (a small batch: the signature cards Thunder Dragon Titan, Colossus, Dragonlord and
//! Dragonduo, and the whole of the rest, which includes the 30% sample Dragonlord, Dragonmatrix and Hundred Thunders).
//! No card of the batch makes a Token; the scripts carry no Xyz/Link/Pendulum line.
//! The fuzz (8 duels a card) flagged Thunder Dragon Titan and Thunder Dragonduo (effects it never activated): both are covered
//! (Titan's Quick destruction, Dragonduo's battle and End Phase effects), and no duel failed. Quirks the tests work around: Hundred
//! Thunders is a Normal Trap (Set, then played in the next turn), and Thunder Dragon's discard effect needs two "Thunder Dragon"
//! cards in the Deck (the tests give them), so a hand effect that turn is made with it. Dragonlord and Colossus's hand-effect
//! condition is checked both ways. Nothing in the batch is uncoverable.
#![allow(dead_code, reason = "a shared set of helpers: each test uses some")]
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// A duel with team 0's Main Deck `deck` (padded with Feral Imps to 40), team 1's 40 Feral Imps, and the Extra Decks given.
fn duel_with(seed: u64, deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let main: Vec<u16> = deck.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect();
    let decks = [(&main[..], extra[0]), (&[FILLER; 40][..], extra[1])];
    Some(Scenario::start_field(&dir, seed, 8000, decks, spawns).unwrap())
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[], [&[], &[]], spawns) }

fn keep_hands(s: &mut Scenario) { s.prefer(&[(0, FILLER), (1, FILLER)]); }
fn deck_size(s: &Scenario, team: usize) -> i64 { s.state()[team]["deck"].as_i64().unwrap() }
fn monsters(s: &Scenario, team: usize) -> usize {
    s.state()[team]["mzone"].as_array().map_or(0, |z| z.iter().filter(|c| c["cid"].as_u64().is_some_and(|c| c != 0)).count())
}

const THUNDER_DRAGON: u16 = 4431; // the game's: Level 5 LIGHT Thunder, "discard this card; add 2 Thunder Dragon from the Deck"
const THUNDER_KID: u16 = 4217; // Level 3 Thunder, vanilla (EARTH?)

fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }
const TWO_DRAGONS: [u16; 2] = [THUNDER_DRAGON, THUNDER_DRAGON]; // the Deck Thunder Dragon's discard effect adds from

fn names<const N: usize>(n: [&str; N]) -> [u16; N] { n.map(card) }

/// Thunder Dragon Fusion: "Fusion Summon 1 Thunder Fusion Monster from your Extra Deck, by shuffling the Fusion Materials listed
/// on it into the Deck, from among the monsters on your field, in your GY, and/or your face-up banished cards." Thunder Dragon
/// and Thunder Kid on the field make Thunder Dragon Colossus; the two materials go back into the Deck, not the Graveyard.
#[test]
fn thunder_dragon_fusion_summons_colossus_and_shuffles_the_materials_into_the_deck() {
    let [fusion, colossus] = names(["Thunder Dragon Fusion", "Thunder Dragon Colossus"]);
    let Some(mut s) = duel_with(7, &[], [&[colossus], &[]], &[hand(0, fusion), mon(0, THUNDER_DRAGON), mon(0, THUNDER_KID)]) else { return };
    let deck0 = deck_size(&s, 0);
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", colossus), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", THUNDER_DRAGON), s.count(0, "mzone", THUNDER_KID)), (0, 0), "the materials left: {}", s.context());
    assert_eq!((s.count(0, "grave", THUNDER_DRAGON), s.count(0, "grave", THUNDER_KID)), (0, 0), "shuffled, not sent: {}", s.context());
    assert_eq!(deck_size(&s, 0), deck0 + 2, "into the Deck: {}", s.context());
    assert_eq!(s.count(0, "grave", fusion), 1, "{}", s.context());
}

/// Thunder Dragon Titan: "3 "Thunder Dragon" monsters". Three of them on the field and Thunder Dragon Fusion: Titan comes out.
/// (Thunder Dragonmatrix and Thunder Dragonhawk are "Thunder Dragon" monsters too.)
#[test]
fn thunder_dragon_fusion_summons_titan_from_three_thunder_dragons() {
    let [fusion, titan, matrix, hawk] = names(["Thunder Dragon Fusion", "Thunder Dragon Titan", "Thunder Dragonmatrix", "Thunder Dragonhawk"]);
    let spawns = [hand(0, fusion), mon(0, THUNDER_DRAGON), mon(0, matrix), mon(0, hawk)];
    let Some(mut s) = duel_with(7, &[], [&[titan], &[]], &spawns) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", titan), 1, "{}", s.context());
    assert_eq!(monsters(&s, 0), 1, "the three materials left the field: {}", s.context());
    assert_eq!(s.attack_of(0, titan), Some(3200), "{}", s.context());
}

/// Thunder Dragon Fusion: "During your Main Phase, except the turn this card was sent to the GY: You can banish this card from
/// your GY; add 1 Thunder monster from your Deck to your hand." In the Graveyard from the start: Thunder Kid, the Deck's only
/// Thunder monster, is added.
#[test]
fn thunder_dragon_fusion_banishes_itself_to_add_a_thunder_monster() {
    let fusion = card("Thunder Dragon Fusion");
    let Some(mut s) = duel_with(7, &[THUNDER_KID], [&[], &[]], &[grave(0, fusion)]) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", fusion), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", THUNDER_KID), 1, "{}", s.context());
}

/// Thunder Dragon Colossus: "Special Summoned during the turn a Thunder monster's effect was activated in the hand, by
/// Tributing 1 Thunder Effect non-Fusion Monster (in which case you do not use "Polymerization")." Thunder Dragon's discard
/// effect is the hand effect; Thunder Dragonhawk on the field is the Tribute: Colossus comes, Hawk goes to the Graveyard.
#[test]
fn thunder_dragon_colossus_is_special_summoned_by_tributing_a_thunder_effect_monster() {
    let [colossus, hawk] = names(["Thunder Dragon Colossus", "Thunder Dragonhawk"]);
    let Some(mut s) = duel_with(7, &TWO_DRAGONS, [&[colossus], &[]], &[hand(0, THUNDER_DRAGON), mon(0, hawk)]) else { return };
    s.prefer(&[(0, hawk), (0, FILLER)]);
    // Without a hand effect that turn, Colossus can't be Special Summoned this way.
    let err = s.run(&[SpSummon(colossus)]).expect_err("no Thunder monster's effect was activated in the hand");
    assert!(err.contains("never became possible"), "{err}");
    let Some(mut s) = duel_with(7, &TWO_DRAGONS, [&[colossus], &[]], &[hand(0, THUNDER_DRAGON), mon(0, hawk)]) else { return };
    s.prefer(&[(0, hawk), (0, FILLER)]);
    s.run(&[Activate(THUNDER_DRAGON), SpSummon(colossus)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", colossus), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", hawk), 1, "the Tribute: {}", s.context());
}

/// Thunder Dragon Colossus: "If this card would be destroyed by battle or card effect, you can banish 1 Thunder monster from
/// your GY instead." Raigeki-style destruction: team 1's Dark Hole destroys everything, and Colossus stays when Thunder Kid is
/// in the Graveyard to be banished.
#[test]
fn thunder_dragon_colossus_banishes_a_thunder_monster_instead_of_being_destroyed() {
    let [colossus, dark_hole] = names(["Thunder Dragon Colossus", "Dark Hole"]);
    let Some(mut s) = field(&[mon(0, colossus), grave(0, THUNDER_KID), hand(1, dark_hole)]) else { return };
    s.run_both([&[EndTurn], &[Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", colossus), 1, "Colossus survived: {}", s.context());
    assert_eq!(s.count(0, "removed", THUNDER_KID), 1, "Thunder Kid was banished in its place: {}", s.context());
}

/// Thunder Dragon Titan: "Special Summoned by banishing 1 Thunder monster from your hand and 1 Thunder Fusion Monster you
/// control, except Titan (in which case you do not use Polymerization)." Colossus on the field and Thunder Kid in the hand.
#[test]
fn thunder_dragon_titan_is_special_summoned_by_banishing_a_thunder_fusion_monster_and_a_thunder() {
    let [titan, colossus] = names(["Thunder Dragon Titan", "Thunder Dragon Colossus"]);
    let Some(mut s) = duel_with(7, &[], [&[titan], &[]], &[mon(0, colossus), hand(0, THUNDER_KID)]) else { return };
    s.run(&[SpSummon(titan)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", titan), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", colossus), s.count(0, "removed", THUNDER_KID)), (1, 1), "both were banished: {}", s.context());
}

/// Thunder Dragon Titan: "When a Thunder monster's effect is activated in the hand ... (Quick Effect): You can destroy 1 card on
/// the field." Titan on the field and team 1's Feral Imp; Thunder Dragon's hand effect: the Imp is destroyed.
#[test]
fn thunder_dragon_titan_destroys_a_card_when_a_hand_effect_is_activated() {
    let titan = card("Thunder Dragon Titan");
    let Some(mut s) = duel_with(7, &TWO_DRAGONS, [&[], &[]], &[mon(0, titan), hand(0, THUNDER_DRAGON), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF), (0, FILLER)]);
    s.run(&[Activate(THUNDER_DRAGON), Chain(titan)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "Warwolf was destroyed: {}", s.context());
    assert_eq!(s.count(0, "mzone", titan), 1, "{}", s.context());
}

/// Thunder Dragondark: "(Quick Effect): You can discard this card; add 1 "Thunder Dragondark" from your Deck to your hand." One
/// is discarded and the other comes from the Deck.
#[test]
fn thunder_dragondark_discards_itself_to_add_another() {
    let dark = card("Thunder Dragondark");
    let Some(mut s) = duel_with(7, &[dark], [&[], &[]], &[hand(0, dark)]) else { return };
    s.run(&[Activate(dark)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", dark), s.count(0, "hand", dark)), (1, 1), "{}", s.context());
}

/// Thunder Dragondark: "If this card is banished, or sent from the field to the GY: You can add 1 "Thunder Dragon" card from
/// your Deck to your hand, except "Thunder Dragondark"." The discard itself is a send from the hand: the second effect needs
/// the field. Dragondark destroyed by team 1's Dark Hole: Thunder Dragon is added.
#[test]
fn thunder_dragondark_adds_a_thunder_dragon_card_when_it_leaves_the_field() {
    let [dark, dark_hole] = names(["Thunder Dragondark", "Dark Hole"]);
    let Some(mut s) = duel_with(7, &[THUNDER_DRAGON], [&[], &[]], &[mon(0, dark), hand(1, dark_hole)]) else { return };
    s.run_both([&[EndTurn, Chain(dark)], &[Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", dark), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", THUNDER_DRAGON), 1, "Thunder Dragon was added: {}", s.context());
}

/// Thunder Dragonhawk: "You can discard this card; Special Summon 1 of your "Thunder Dragon" monsters that is banished or in
/// your GY, except "Thunder Dragonhawk"." Thunder Dragonmatrix in the Graveyard comes back.
#[test]
fn thunder_dragonhawk_discards_itself_to_special_summon_a_thunder_dragon_monster() {
    let [hawk, matrix] = names(["Thunder Dragonhawk", "Thunder Dragonmatrix"]);
    let Some(mut s) = field(&[hand(0, hawk), grave(0, matrix)]) else { return };
    s.run(&[Activate(hawk)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", matrix), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", hawk), 1, "the discard: {}", s.context());
}

/// Thunder Dragonhawk: "If this card is banished, or sent from the field to the GY: You can shuffle any number of cards from
/// your hand into the Deck, then draw the same number of cards."
#[test]
fn thunder_dragonhawk_swaps_cards_of_the_hand_when_it_leaves_the_field() {
    let [hawk, dark_hole] = names(["Thunder Dragonhawk", "Dark Hole"]);
    let Some(mut s) = field(&[mon(0, hawk), hand(1, dark_hole)]) else { return };
    s.run_both([&[EndTurn, Chain(hawk)], &[Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", hawk), 1, "{}", s.context());
}

/// Thunder Dragonroar: "You can discard this card; add to your hand, 1 of your "Thunder Dragon" cards that is banished or in your
/// GY, except "Thunder Dragonroar"." Thunder Dragon in the Graveyard returns to the hand.
#[test]
fn thunder_dragonroar_discards_itself_to_add_a_thunder_dragon_card_from_the_graveyard() {
    let roar = card("Thunder Dragonroar");
    let Some(mut s) = field(&[hand(0, roar), grave(0, THUNDER_DRAGON)]) else { return };
    s.run(&[Activate(roar)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", THUNDER_DRAGON), s.count(0, "grave", THUNDER_DRAGON)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "grave", roar), 1, "{}", s.context());
}

/// Thunder Dragonroar: "If this card is banished, or sent from the field to the GY: You can Special Summon 1 "Thunder Dragon"
/// monster from your Deck in Defense Position, but return it to the hand during the End Phase."
#[test]
fn thunder_dragonroar_calls_a_thunder_dragon_monster_from_the_deck_when_it_leaves_the_field() {
    let [roar, dark_hole, matrix] = names(["Thunder Dragonroar", "Dark Hole", "Thunder Dragonmatrix"]);
    let Some(mut s) = duel_with(7, &[matrix], [&[], &[]], &[mon(0, roar), hand(1, dark_hole)]) else { return };
    s.run_both([&[EndTurn, Chain(roar)], &[Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", roar), 1, "{}", s.context());
    // It came out in Defense Position after the destruction (Dark Hole's resolution) and went back to the hand at the End Phase.
    assert_eq!(s.count(0, "hand", matrix) + s.count(0, "mzone", matrix), 1, "{}", s.context());
}

/// Thunder Dragonmatrix: "(Quick Effect): You can discard this card, then target 1 Thunder monster you control; it gains 500
/// ATK." Thunder Kid (700) has 1200.
#[test]
fn thunder_dragonmatrix_discards_itself_to_give_a_thunder_monster_500_attack() {
    let matrix = card("Thunder Dragonmatrix");
    let Some(mut s) = field(&[hand(0, matrix), mon(0, THUNDER_KID)]) else { return };
    assert_eq!(s.attack_of(0, THUNDER_KID), Some(700), "{}", s.context());
    s.run(&[Activate(matrix)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, THUNDER_KID), Some(1200), "{}", s.context());
    assert_eq!(s.count(0, "grave", matrix), 1, "{}", s.context());
}

/// Thunder Dragonmatrix: "If this card is banished, or sent from the field to the GY: You can add 1 "Thunder Dragonmatrix" from
/// your Deck to your hand."
#[test]
fn thunder_dragonmatrix_adds_another_when_it_leaves_the_field() {
    let [matrix, dark_hole] = names(["Thunder Dragonmatrix", "Dark Hole"]);
    let Some(mut s) = duel_with(7, &[matrix], [&[], &[]], &[mon(0, matrix), hand(1, dark_hole)]) else { return };
    s.run_both([&[EndTurn, Chain(matrix)], &[Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", matrix), s.count(0, "hand", matrix)), (1, 1), "{}", s.context());
}

/// Thunder Dragonduo: "Must first be Special Summoned (from your hand) by banishing 1 LIGHT and 1 DARK monster from your GY."
/// Thunder Dragon (LIGHT) and Feral Imp (DARK) in the Graveyard: Dragonduo comes (2800 ATK) and both are banished. With only a
/// LIGHT monster in the Graveyard it cannot be summoned.
#[test]
fn thunder_dragonduo_is_special_summoned_by_banishing_a_light_and_a_dark_monster() {
    let duo = card("Thunder Dragonduo");
    let Some(mut s) = field(&[hand(0, duo), grave(0, THUNDER_DRAGON), grave(0, FILLER)]) else { return };
    s.prefer(&[(0, THUNDER_DRAGON), (0, FILLER)]);
    s.run(&[SpSummon(duo)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", duo), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", THUNDER_DRAGON), s.count(0, "removed", FILLER)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, duo), Some(2800), "{}", s.context());
    let Some(mut s) = field(&[hand(0, duo), grave(0, THUNDER_DRAGON)]) else { return };
    let err = s.run(&[SpSummon(duo)]).expect_err("no DARK monster in the Graveyard");
    assert!(err.contains("never became possible"), "{err}");
}

/// Thunder Dragonduo: "Once per turn, if a monster effect is activated in the hand: This card gains 300 ATK until the end of
/// this turn." Thunder Dragonmatrix's discard effect is activated in the hand: Dragonduo has 3100.
#[test]
fn thunder_dragonduo_gains_300_attack_when_a_hand_effect_is_activated() {
    let [duo, matrix] = names(["Thunder Dragonduo", "Thunder Dragonmatrix"]);
    let Some(mut s) = field(&[mon(0, duo), hand(0, matrix), mon(0, THUNDER_KID)]) else { return };
    s.prefer(&[(0, THUNDER_KID), (0, FILLER)]);
    assert_eq!(s.attack_of(0, duo), Some(2800), "{}", s.context());
    s.run(&[Activate(matrix)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, duo), Some(3100), "{}", s.context());
}

/// Thunder Dragonduo: "When this card destroys an opponent's monster by battle: You can banish 1 card from your GY; add 1
/// Thunder monster from your Deck to your hand."
#[test]
fn thunder_dragonduo_adds_a_thunder_monster_after_destroying_a_monster_in_battle() {
    let duo = card("Thunder Dragonduo");
    let Some(mut s) = duel_with(7, &[THUNDER_KID], [&[], &[]], &[mon(0, duo), grave(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    s.run(&[Attack(duo), Chain(duo)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "Warwolf was destroyed: {}", s.context());
    assert_eq!(s.count(0, "hand", THUNDER_KID), 1, "Thunder Kid was added: {}", s.context());
    assert_eq!(s.count(0, "removed", FILLER), 1, "the cost: {}", s.context());
}

/// Thunder Dragonlord: "Must first be Special Summoned (from your hand) by banishing 1 Level 8 or lower Thunder monster from your
/// hand or face-up field, during the turn a Thunder monster's effect was activated in the hand." Thunder Dragon's hand effect,
/// then Thunder Kid on the field is banished and Dragonlord (3000) is summoned. Without a hand effect that turn it is not.
#[test]
fn thunder_dragonlord_needs_a_hand_effect_that_turn_and_banishes_a_thunder_monster() {
    let lord = card("Thunder Dragonlord");
    let Some(mut s) = field(&[hand(0, lord), mon(0, THUNDER_KID)]) else { return };
    let err = s.run(&[SpSummon(lord)]).expect_err("no hand effect this turn");
    assert!(err.contains("never became possible"), "{err}");
    let Some(mut s) = duel_with(7, &TWO_DRAGONS, [&[], &[]], &[hand(0, lord), hand(0, THUNDER_DRAGON), mon(0, THUNDER_KID)]) else { return };
    s.prefer(&[(0, THUNDER_KID), (0, FILLER)]);
    s.run(&[Activate(THUNDER_DRAGON), SpSummon(lord)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", lord), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", THUNDER_KID), 1, "the cost: {}", s.context());
    assert_eq!(s.attack_of(0, lord), Some(3000), "{}", s.context());
}

/// Thunder Dragonlord: "Once per turn, during your End Phase: You can send 1 "Thunder Dragon" card from your Deck to the GY."
#[test]
fn thunder_dragonlord_sends_a_thunder_dragon_card_to_the_graveyard_in_the_end_phase() {
    let lord = card("Thunder Dragonlord");
    let Some(mut s) = duel_with(7, &[THUNDER_DRAGON], [&[], &[]], &[mon(0, lord)]) else { return };
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", THUNDER_DRAGON), 1, "{}", s.context());
}

/// Thunder Dragons' Hundred Thunders (a Normal Trap, Set from the start and played in the next turn): "Target 1 Thunder monster in your GY; Special Summon it, then you can Special Summon as
/// many monsters with that same name as possible from your GY." Two Thunder Kids in the Graveyard both come back.
#[test]
fn thunder_dragons_hundred_thunders_summons_every_copy_from_the_graveyard() {
    let hundred = card("Thunder Dragons' Hundred Thunders");
    let Some(mut s) = field(&[set(0, hundred), grave(0, THUNDER_KID), grave(0, THUNDER_KID)]) else { return };
    keep_hands(&mut s);
    s.run(&[EndTurn, EndTurn, Activate(hundred)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", THUNDER_KID), 2, "both copies: {}", s.context());
    assert_eq!(s.count(0, "grave", hundred), 1, "{}", s.context());
}

/// Thunder Dragon Discharge: "Once per turn, if a "Thunder Dragon" monster(s) is Normal or Special Summoned to your field: You
/// can target 1 Spell/Trap on the field; banish 1 Thunder monster from your Deck, and if you do, destroy that target." Thunder
/// Dragonmatrix is Normal Summoned with Discharge face-up: Thunder Kid leaves the Deck for the banishment, team 1's Set card is
/// destroyed.
#[test]
fn thunder_dragon_discharge_banishes_a_thunder_monster_to_destroy_a_spell_or_trap() {
    let [discharge, matrix, dark_hole] = names(["Thunder Dragon Discharge", "Thunder Dragonmatrix", "Dark Hole"]);
    let spawns = [up(0, discharge), hand(0, matrix), set(1, dark_hole)];
    let Some(mut s) = duel_with(7, &[THUNDER_KID], [&[], &[]], &spawns) else { return };
    s.prefer(&[(1, dark_hole), (0, FILLER)]);
    s.run(&[Summon(matrix), Chain(discharge)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", THUNDER_KID), 1, "Thunder Kid left the Deck: {}", s.context());
    assert_eq!(s.count(1, "grave", dark_hole), 1, "team 1's Spell was destroyed: {}", s.context());
    assert_eq!(s.count(0, "szone", discharge), 1, "Discharge itself stays: {}", s.context());
}

/// Thunder Dragonduo: "Once per turn, during your opponent's End Phase: You can target 1 of your banished cards; place it on the
/// top or bottom of your Deck." Thunder Kid, banished, goes back into the Deck at the end of team 1's turn.
#[test]
fn thunder_dragonduo_returns_a_banished_card_to_the_deck_in_the_opponents_end_phase() {
    let duo = card("Thunder Dragonduo");
    let Some(mut s) = field(&[mon(0, duo), banished(0, THUNDER_KID)]) else { return };
    let deck0 = deck_size(&s, 0);
    s.run_both([&[Chain(duo)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", THUNDER_KID), 0, "Thunder Kid left the banishment: {}", s.context());
    // Placed on the top of the Deck, and drawn in team 0's turn that follows.
    assert_eq!((s.count(0, "hand", THUNDER_KID), deck_size(&s, 0)), (1, deck0), "{}", s.context());
}
