//! DM/GX/5D's archetype batch 30 (rows 7257-7287 of engine/added/cards.tsv): the Morphtronic cards (Converter, Earfon, Scannen,
//! Smartfon, Telefon), the Fabled ones (Andwraith, Gammajin, Levilazebul, Marcosia, Realm's Revival, Treason, Stairway to a
//! Fabled Realm, The Fabled Abanc, The Fabled Behilmoth), the Rose Dragons (Black Rose Dragon/Assault Mode, Bramble, Red,
//! Roxrose, Ruddy, White Rose Dragon), the Naturia cards (Blessing, Camellia, Gaiastrio, Marron, Mole Cricket, Pineapple, Sacred
//! Tree), Reactor Slime and the Assault Modes of Crimson Blader, Red Nova Dragon and T.G. Halberd Cannon.
//! Printed cards: a plain duel with the anime versions off (`Scenario::start_field`), each effect through the real core with both
//! seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: the cards the fuzz flagged (see the report), the Token (Reactor Slime's Slime Tokens), the signature cards (Bramble
//! Rose Dragon, Red Rose Dragon, Fabled Treason, Naturia Gaiastrio, Black Rose Dragon/Assault Mode, The Fabled Behilmoth,
//! Morphtronic Smartfon) and the seeded 30% of the rest (`random.Random(30)`: Roxrose Dragon, Naturia Pineapple, Fabled Realm's
//! Revival, White Rose Dragon, Morphtronic Converter, Reactor Slime, Naturia Blessing, Fabled Gammajin, Fabled Marcosia).
//! Not coverable: Morphtronic Smartfon's six-sided die (a roll the duel decides by chance: only its Special Summon is tested).
//! Also covered from the fuzz: Naturia Mole Cricket. Left: Morphtronic Earfon and Ruddy Rose Dragon (Synchro Summons of Synchro
//! chains), Naturia Sacred Tree (its Tribute effects need an Insect and a Plant), the Assault Mode cards.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7, 2500/2100
const RAIGEKI_BREAK: u16 = 5544; // Trap: discard 1 card; target 1 card on the field; destroy it

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

fn duel_with(seed: u64, deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(deck, extra[0]), (&[FILLER; 40][..], extra[1])];
    Some(Scenario::start_field(&dir, seed, 8000, decks, spawns).unwrap())
}

/// Team 0's Main Deck of `cards` and then Feral Imps up to 40.
fn deck_of(cards: &[u16]) -> Vec<u16> {
    cards.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect()
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], [&[], &[]], spawns) }

fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}



fn field_extra(extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], extra, spawns) }

fn hand_size(s: &Scenario, team: usize) -> usize {
    s.state()[team]["hand"].as_array().map_or(0, Vec::len)
}

/// Roxrose Dragon: "If this card is Normal or Special Summoned: You can add 1 card that mentions "Black Rose Dragon" from your Deck to
/// your hand, except "Roxrose Dragon"." Red Rose Dragon (which names it) comes from the Deck.
#[test]
fn roxrose_dragon_searches_a_card_that_mentions_black_rose_dragon() {
    let [roxrose, red] = ["Roxrose Dragon", "Red Rose Dragon"].map(card);
    let deck = deck_of(&[red]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, roxrose)]) else { return };
    s.run(&[Summon(roxrose), Chain(roxrose)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", red), 1, "{}", s.context());
}

/// Naturia Pineapple: "All face-up monsters you control become Plant monsters." Warwolf (Beast-Warrior) is a Plant (race 0x400) while
/// Pineapple is on the field.
#[test]
fn naturia_pineapple_makes_the_monsters_plants() {
    let pineapple = card("Naturia Pineapple");
    let Some(s) = field(&[mon(0, pineapple), mon(0, WARWOLF)]) else { return };
    clean(&s);
    assert_eq!(s.monster(0, WARWOLF).unwrap()["race"].as_i64(), Some(0x400), "{}", s.context());
}

/// Naturia Pineapple: "Once per turn, during your Standby Phase, if you do not control a face-up "Naturia Pineapple", and have no
/// monsters in your GY except Plant or Beast: You can Special Summon this card from your GY. You must control no Spells or Traps."
/// In turn 3's Standby Phase it comes back from a Graveyard of only a Plant (Naturia Marron).
#[test]
fn naturia_pineapple_returns_in_the_standby_phase() {
    let [pineapple, marron] = ["Naturia Pineapple", "Naturia Marron"].map(card);
    let Some(mut s) = field(&[grave(0, pineapple), grave(0, marron)]) else { return };
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", pineapple), 1, "{}", s.context());
}

/// Fabled Realm's Revival: "When this card is activated: You can Set 1 "Fabled" Spell/Trap from your Deck... Once per turn: You can
/// discard 1 "Fabled" card, then activate 1 of these effects; Draw 1 card." Fabled Treason is Set from the Deck, then a Fabled
/// Marcosia is discarded for a draw.
#[test]
fn fabled_realms_revival_sets_a_fabled_trap_and_draws_for_a_discard() {
    let [revival, treason, marcosia] = ["Fabled Realm's Revival", "Fabled Treason", "Fabled Marcosia"].map(card);
    let deck = deck_of(&[treason]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, revival), hand(0, marcosia)]) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(revival)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", treason), 1, "Treason was Set: {}", s.context());
    let hand0 = hand_size(&s, 0);
    s.run(&[Activate(revival)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", marcosia), 1, "the discard: {}", s.context());
    assert_eq!(hand_size(&s, 0), hand0 - 1 + 1, "one discarded, one drawn: {}", s.context());
}

/// White Rose Dragon: "When this card is Normal Summoned: You can Special Summon 1 "Rose Dragon" monster from your hand or GY, except
/// "White Rose Dragon"." Red Rose Dragon comes from the Graveyard.
#[test]
fn white_rose_dragon_summons_a_rose_dragon_from_the_graveyard() {
    let [white, red] = ["White Rose Dragon", "Red Rose Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, white), grave(0, red)]) else { return };
    s.run(&[Summon(white), Chain(white)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", white), s.count(0, "mzone", red)), (1, 1), "{}", s.context());
}

/// Morphtronic Converter, Attack Position: "Special Summon 1 "Morphtronic" monster from your Deck with a different name than that
/// targeted monster, then place that targeted monster on top of the Deck." Celfon is replaced by Cameran from the Deck.
#[test]
fn morphtronic_converter_swaps_an_attack_position_monster_for_one_from_the_deck() {
    let [converter, celfon, cameran] = ["Morphtronic Converter", "Morphtronic Celfon", "Morphtronic Cameran"].map(card);
    let deck = deck_of(&[cameran]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, converter), mon(0, celfon)]) else { return };
    s.run(&[Activate(converter)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", cameran), s.count(0, "mzone", celfon)), (1, 0), "{}", s.context());
}

/// Morphtronic Converter, Defense Position: "Change that targeted monster to Attack Position, and if you do, Special Summon 1 Level 4
/// or lower Machine monster from your hand." Celfon in Defense Position goes to Attack Position and Cameran comes from the hand.
#[test]
fn morphtronic_converter_turns_a_defense_position_monster_and_summons_from_the_hand() {
    let [converter, celfon, cameran] = ["Morphtronic Converter", "Morphtronic Celfon", "Morphtronic Cameran"].map(card);
    let spawns = [hand(0, converter), Spawn { team: 0, place: MonsterDefense, cid: celfon }, hand(0, cameran)];
    let Some(mut s) = field(&spawns) else { return };
    s.run(&[Activate(converter)]).unwrap();
    clean(&s);
    assert_eq!(s.position_of(0, celfon), Some(1), "Attack Position: {}", s.context());
    assert_eq!(s.count(0, "mzone", cameran), 1, "{}", s.context());
}

/// Reactor Slime: "During your Main Phase: You can activate this effect; Special Summon 2 "Slime Tokens", also you cannot Normal or
/// Special Summon monsters for the rest of this turn, except Divine-Beast monsters." Two Tokens come (500/500: the zone holds
/// three monsters) and the Normal Summon of a Feral Imp is no longer possible.
#[test]
fn reactor_slime_makes_two_slime_tokens_and_stops_summons() {
    let slime = card("Reactor Slime");
    let Some(mut s) = field(&[mon(0, slime), hand(0, FILLER)]) else { return };
    s.run(&[Activate(slime)]).unwrap();
    clean(&s);
    let zone = s.state()[0]["mzone"].as_array().unwrap().clone();
    let on_field = zone.iter().filter(|c| c["attack"].as_i64() == Some(500)).count();
    assert_eq!(on_field, 3, "Reactor Slime and its two Tokens, all 500 ATK: {}", s.context());
    let offered = s.prompt()["summons"].as_array().map_or(0, Vec::len);
    assert_eq!(offered, 0, "no Normal Summon is offered for the rest of the turn: {}", s.context());
}

// The Slime Tokens Reactor Slime makes carry the passcode 79387393 (`Duel.CreateToken(tp,id+1)`), which has no Konami id, so
// the engine's state names them card 0; the translator shows them as the game's own "Slime Token" by name (`token_card_rows`),
// and the duel check above finds the client's field equal to the engine's with both Tokens on it.

/// Naturia Blessing, first effect: "Special Summon 1 "Naturia" monster from your hand or GY." Naturia Marron comes back from the
/// Graveyard.
#[test]
fn naturia_blessing_summons_a_naturia_monster() {
    let [blessing, marron] = ["Naturia Blessing", "Naturia Marron"].map(card);
    let Some(mut s) = field(&[hand(0, blessing), grave(0, marron)]) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(blessing)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", marron), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", blessing), 1, "{}", s.context());
}

/// Fabled Gammajin: "If this card is Synchro Summoned: You can Special Summon 1 "Fabled" monster from your hand or Deck." Fabled
/// Kushano (Level 3 Tuner) and Fabled Lurrie (Level 1) make the Level 4 Synchro Monster, and Fabled Grimro comes from the Deck.
#[test]
fn fabled_gammajin_summons_a_fabled_monster_when_synchro_summoned() {
    let [gammajin, kushano, lurrie, grimro] = ["Fabled Gammajin", "Fabled Kushano", "Fabled Lurrie", "Fabled Grimro"].map(card);
    let deck = deck_of(&[grimro]);
    let Some(mut s) = duel_with(7, &deck, [&[gammajin], &[]], &[mon(0, kushano), mon(0, lurrie)]) else { return };
    s.run(&[SpSummon(gammajin), Chain(gammajin)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", gammajin), s.count(0, "mzone", grimro)), (1, 1), "{}", s.context());
}

/// Fabled Marcosia: "If this card is in your hand: You can discard up to 2 monsters, except "Fabled Marcosia", but including another
/// "Fabled" monster, and if you do, Special Summon this card. If Summoned this way, this card gains 200 ATK for each monster
/// discarded." Two discarded (Fabled Grimro and a Feral Imp) make it 1700 + 400.
#[test]
fn fabled_marcosia_comes_from_the_hand_for_discards() {
    let [marcosia, grimro] = ["Fabled Marcosia", "Fabled Grimro"].map(card);
    let Some(mut s) = field(&[hand(0, marcosia), hand(0, grimro)]) else { return };
    s.prefer(&[(0, grimro), (0, FILLER)]);
    s.prefer_most(true);
    s.run(&[Activate(marcosia)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", marcosia), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, marcosia), Some(2100), "{}", s.context());
    assert_eq!(s.count(0, "grave", grimro), 1, "{}", s.context());
}

/// Bramble Rose Dragon: "During the Main Phase (Quick Effect): You can Tribute this card; Special Summon 1 "Black Rose Dragon" from
/// your Extra Deck (this is treated as a Synchro Summon)."
#[test]
fn bramble_rose_dragon_becomes_black_rose_dragon() {
    let [bramble, black] = ["Bramble Rose Dragon", "Black Rose Dragon"].map(card);
    let Some(mut s) = field_extra([&[black], &[]], &[mon(0, bramble), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(bramble)]).unwrap();
    clean(&s);
    // Black Rose Dragon: "If this card is Special Summoned: You can destroy all cards on the field" (its controller's choice,
    // taken by the duel's answer): both it and Dark Magician are in the Graveyards afterwards, Bramble as the Tribute.
    assert_eq!(s.count(0, "grave", bramble), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", black) + s.count(0, "mzone", black), 1, "Black Rose Dragon came: {}", s.context());
}

/// Bramble Rose Dragon: "Each time your opponent activates a monster effect, inflict 600 damage to your opponent, and if you do, all
/// monsters your opponent currently controls lose 600 ATK." Team 1 activates a monster effect
/// (Fabled Marcosia from its hand): team 1 takes 600 and its Warwolf loses 600 ATK.
#[test]
fn bramble_rose_dragon_punishes_a_monster_effect() {
    let [bramble, marcosia, grimro] = ["Bramble Rose Dragon", "Fabled Marcosia", "Fabled Grimro"].map(card);
    let spawns = [mon(0, bramble), hand(1, marcosia), hand(1, grimro), mon(1, WARWOLF)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(1, grimro)]);
    s.run_both([&[EndTurn], &[Activate(marcosia)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 7400, "{}", s.context());
    assert_eq!(s.attack_of(1, WARWOLF), Some(2000 - 600), "the monster already there lost 600: {}", s.context());
}

/// Red Rose Dragon: "If this card is sent to the GY as Synchro Material: You can Special Summon 1 "Rose Dragon" monster from your
/// hand or Deck, except "Red Rose Dragon"." Red Rose Dragon (Level 3 Tuner) and Warwolf (Level 4) make Black Rose Dragon and White
/// Rose Dragon comes from the Deck.
#[test]
fn red_rose_dragon_brings_a_rose_dragon_when_used_as_material() {
    let [red, black, white] = ["Red Rose Dragon", "Black Rose Dragon", "White Rose Dragon"].map(card);
    let deck = deck_of(&[white]);
    let Some(mut s) = duel_with(7, &deck, [&[black], &[]], &[mon(0, red), mon(0, WARWOLF)]) else { return };
    s.run(&[SpSummon(black), Chain(red)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", black), s.count(0, "mzone", white)), (1, 1), "{}", s.context());
}

/// Fabled Treason, a Trap: "Target 1 "Fabled" monster in your GY and 1 face-up card on the field; discard 1 card, and if you do,
/// Special Summon that monster from your GY, and if you do that, destroy that card on the field." Fabled Grimro returns and Dark
/// Magician of team 1 is destroyed.
#[test]
fn fabled_treason_revives_a_fabled_monster_and_destroys_a_card() {
    let [treason, grimro] = ["Fabled Treason", "Fabled Grimro"].map(card);
    let Some(mut s) = field(&[set(0, treason), grave(0, grimro), mon(1, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(1, DARK_MAGICIAN)]);
    s.run(&[Activate(treason)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", grimro), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "the discard: {}", s.context());
}

/// Naturia Gaiastrio: "During either player's turn, when a card or effect is activated that targets exactly 1 card on the field: You
/// can send 1 card from your hand to the Graveyard; negate the activation, and if you do, destroy that card." Team 1's Raigeki Break
/// aims at Gaiastrio; it is negated and destroyed, and a Feral Imp goes from team 0's hand to the Graveyard.
#[test]
fn naturia_gaiastrio_negates_a_card_that_targets_one_card() {
    let gaiastrio = card("Naturia Gaiastrio");
    let spawns = [mon(0, gaiastrio), set(1, RAIGEKI_BREAK)];
    let Some(mut s) = field(&spawns) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, gaiastrio), (1, FILLER)]);
    s.run_both([&[Chain(gaiastrio)], &[Activate(RAIGEKI_BREAK)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gaiastrio), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", RAIGEKI_BREAK), 1, "negated and destroyed: {}", s.context());
    assert!(s.count(0, "grave", FILLER) >= 1, "the card sent from the hand: {}", s.context());
}

/// Black Rose Dragon/Assault Mode: "You can reveal this card in your hand; shuffle it into the Deck, and if you do, change the ATK of
/// 1 face-up monster on the field to 0." Dark Magician of team 1 drops to 0 ATK.
#[test]
fn black_rose_dragon_assault_mode_zeroes_a_monsters_attack_from_the_hand() {
    let assault = card("Black Rose Dragon/Assault Mode");
    let Some(mut s) = field(&[hand(0, assault), mon(1, DARK_MAGICIAN)]) else { return };
    s.prefer(&[(1, DARK_MAGICIAN)]);
    s.run(&[Activate(assault)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(1, DARK_MAGICIAN), Some(0), "{}", s.context());
    assert_eq!(s.count(0, "hand", assault), 0, "shuffled into the Deck: {}", s.context());
}

/// The Fabled Behilmoth: "If this card is in your hand: You can discard 2 or more "Fabled" monsters, including this card, and if you do,
/// Special Summon 1 "Fabled" Synchro Monster from your Extra Deck whose Level equals the discarded monsters' total original Levels."
/// Behilmoth (Level 2) and Fabled Krus (Level 2) make Level 4: Fabled Gammajin.
#[test]
fn the_fabled_behilmoth_discards_for_a_fabled_synchro_monster() {
    let [behilmoth, krus, gammajin] = ["The Fabled Behilmoth", "Fabled Krus", "Fabled Gammajin"].map(card);
    let Some(mut s) = field_extra([&[gammajin], &[]], &[hand(0, behilmoth), hand(0, krus)]) else { return };
    s.run(&[Activate(behilmoth)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gammajin), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", krus), 1, "{}", s.context());
}

/// Morphtronic Smartfon: "Cannot be Normal Summoned/Set. Must first be Special Summoned (from your hand) by banishing 1 "Morphtronic"
/// monster from your Graveyard." Celfon is banished and Smartfon comes; with no Morphtronic in the Graveyard it cannot.
#[test]
fn morphtronic_smartfon_is_special_summoned_by_banishing_a_morphtronic_monster() {
    let [smartfon, celfon] = ["Morphtronic Smartfon", "Morphtronic Celfon"].map(card);
    let Some(mut s) = field(&[hand(0, smartfon), grave(0, celfon)]) else { return };
    s.run(&[SpSummon(smartfon)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", smartfon), s.count(0, "removed", celfon)), (1, 1), "{}", s.context());
    let Some(mut s) = field(&[hand(0, smartfon), grave(0, WARWOLF)]) else { return };
    let err = s.run(&[SpSummon(smartfon)]).expect_err("nothing to banish");
    assert!(err.contains("never became possible"), "{err}");
}

/// Naturia Mole Cricket: "During the Main Phase (Quick Effect): You can Tribute this card; Special Summon 1 "Naturia" monster from your
/// Deck, or you can Special Summon 2 "Naturia" monsters if your opponent controls a monster with the highest ATK on the field."
/// The Cricket is Tributed; Naturia Pineapple comes from the Deck.
#[test]
fn naturia_mole_cricket_tributes_for_a_naturia_monster() {
    let [cricket, pineapple] = ["Naturia Mole Cricket", "Naturia Pineapple"].map(card);
    let deck = deck_of(&[pineapple]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[mon(0, cricket)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(cricket)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", cricket), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", pineapple), 1, "{}", s.context());
}
