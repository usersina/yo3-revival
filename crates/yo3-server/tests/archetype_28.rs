//! DM/GX/5D's archetype batch 28 (rows 7190-7219 of engine/added/cards.tsv): the Lightsworn cards of the Twilightsworn
//! and later years (Lightsworn Aegis, Dragonling, Judgment, Sanctuary, Felis, Lumina, Lyla, Jain, Ryko, Michael, Minerva,
//! Raiden) and the Junk cards (Anchor, Armor, Breaker, Changer, Converter, Dragonlet, Giant, Mail, Meister, Puppet,
//! Signal, Sleep, Speeder, Warrior Extreme, Warrior/Assault Mode, Starjunk Synchron, Starlight Junktion).
//! These are printed cards: a plain duel with the anime versions off (`Scenario::start_field`), each effect through the
//! real core with both seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: the cards the per-card fuzz flagged (see the report), the signature cards (Michael, Raiden, Minerva the
//! Athenian Lightsworn, Lyla, Junk Warrior Extreme, Starjunk Synchron, Junk Speeder), and the seeded 30% of the rest
//! (`random.Random(28)`: Lightsworn Dragonling, Lightsworn Judgment, Lightsworn Sanctuary, Junk Signal, Junk Converter,
//! Junk Giant, Junk Puppet, Junk Warrior/Assault Mode), plus Junk Armor and Junk Dragonlet from the fuzz. The other flagged cards
//! (Felis, Aegis, Lumina, Junk Anchor, Junk Mail) need a Deck-to-GY monster effect or a live Synchro Summon chain and are left.
//! Not coverable: Junk Puppet's whole effect needs a "Gimmick Puppet" monster, and the game has none: the test shows
//! that it is not offered without one.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7, 2500/2100

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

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

fn deck_size(s: &Scenario, team: usize) -> i64 {
    s.state()[team]["deck"].as_i64().unwrap()
}

/// Lightsworn Dragonling: "If you have a "Lightsworn" monster in your GY: You can Special Summon this card from your hand. If this
/// card is Special Summoned: You can send 1 "Lightsworn" card from your Deck to the GY, except "Lightsworn Dragonling"." With Garoth
/// in the Graveyard it comes from the hand, then sends Wulf from the Deck (Wulf, sent from the Deck, Special Summons itself). Without
/// a Lightsworn monster in the Graveyard it cannot be Special Summoned.
#[test]
fn lightsworn_dragonling_comes_from_the_hand_and_sends_a_lightsworn_card() {
    let [dragonling, garoth, wulf] = ["Lightsworn Dragonling", "Garoth, Lightsworn Warrior", "Wulf, Lightsworn Beast"].map(card);
    let deck = deck_of(&[wulf, wulf]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, dragonling), grave(0, garoth)]) else { return };
    let before = deck_size(&s, 0);
    s.run(&[Activate(dragonling), Chain(dragonling)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragonling), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", wulf) + s.count(0, "grave", wulf), 1, "Wulf was sent from the Deck (and Special Summoned itself): {}", s.context());
    assert_eq!(deck_size(&s, 0), before - 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, dragonling)]) else { return };
    let err = s.run(&[Activate(dragonling)]).expect_err("no Lightsworn monster in the Graveyard");
    assert!(err.contains("never became possible"), "{err}");
}

/// Lightsworn Judgment, a Trap: "Place this card on top of the Deck. If this card is sent from the Deck to the Graveyard by a
/// "Lightsworn" monster's effect: You can add 1 "Judgment Dragon" from your Deck to your hand." Set and activated, it goes on top of
/// the Deck; Raiden's Main Phase effect (send the top 2 cards) then sends it to the Graveyard and Judgment Dragon comes to the hand.
#[test]
fn lightsworn_judgment_goes_on_the_deck_and_fetches_judgment_dragon() {
    let [judgment, raiden, dragon] = ["Lightsworn Judgment", "Raiden, Hand of the Lightsworn", "Judgment Dragon"].map(card);
    let deck = deck_of(&[dragon]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[set(0, judgment), mon(0, raiden)]) else { return };
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    let before = deck_size(&s, 0);
    s.run(&[Activate(judgment)]).unwrap();
    clean(&s);
    assert_eq!(deck_size(&s, 0), before + 1, "it went on top of the Deck: {}", s.context());
    assert_eq!(s.count(0, "grave", judgment), 0, "{}", s.context());
    s.run(&[Activate(raiden), Chain(judgment)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", judgment), 1, "Raiden sent it to the Graveyard: {}", s.context());
    assert_eq!(s.count(0, "hand", dragon), 1, "Judgment Dragon was added to the hand: {}", s.context());
}

/// Lightsworn Sanctuary, a Field Spell: "Once per turn: You can send 1 "Lightsworn" monster from your hand to the Graveyard, then
/// target 1 other "Lightsworn" monster in your Graveyard; add it to your hand." Wulf goes from the hand to the Graveyard and Garoth
/// from the Graveyard to the hand.
#[test]
fn lightsworn_sanctuary_swaps_a_lightsworn_card_from_the_hand_for_one_in_the_graveyard() {
    let [sanctuary, ryko, garoth] = ["Lightsworn Sanctuary", "Ryko, Lightsworn Hunter", "Garoth, Lightsworn Warrior"].map(card);
    let Some(mut s) = field(&[up(0, sanctuary), hand(0, ryko), grave(0, garoth)]) else { return };
    s.run(&[Activate(sanctuary)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", ryko), s.count(0, "hand", ryko)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "hand", garoth), s.count(0, "grave", garoth)), (1, 0), "{}", s.context());
}

/// Lyla, Twilightsworn Enchantress: "Once per turn, if your other "Lightsworn" monster's effect is activated: Send the top 3 cards of
/// your Deck to the GY." Raiden's effect (send the top 2) with Lyla on the field sends 2 and then 3: five cards leave the Deck.
#[test]
fn lyla_twilightsworn_mills_three_when_another_lightsworn_monster_activates() {
    let [lyla, raiden] = ["Lyla, Twilightsworn Enchantress", "Raiden, Hand of the Lightsworn"].map(card);
    let Some(mut s) = field(&[mon(0, lyla), mon(0, raiden)]) else { return };
    let before = deck_size(&s, 0);
    s.run(&[Activate(raiden)]).unwrap();
    clean(&s);
    assert_eq!(deck_size(&s, 0), before - 5, "2 and 3: {}", s.context());
}

/// Lyla, Twilightsworn Enchantress, first effect: "when a Spell/Trap Card or effect is activated (Quick Effect): You can banish 1
/// "Lightsworn" monster from your hand or GY, then target 1 face-up Spell/Trap on the field; destroy it." Team 1 activates Dark Hole;
/// Lyla banishes Garoth from the Graveyard and destroys team 1's face-up Lightsworn Sanctuary.
#[test]
fn lyla_twilightsworn_banishes_a_lightsworn_monster_to_destroy_a_spell_or_trap() {
    let [lyla, garoth, sanctuary] = ["Lyla, Twilightsworn Enchantress", "Garoth, Lightsworn Warrior", "Lightsworn Sanctuary"].map(card);
    let dark_hole = card("Dark Hole");
    let spawns = [mon(0, lyla), grave(0, garoth), up(1, sanctuary), hand(1, dark_hole)];
    let Some(mut s) = field(&spawns) else { return };
    keep_hands(&mut s);
    s.run_both([&[Chain(lyla)], &[Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", garoth), 1, "Garoth was the cost: {}", s.context());
    assert_eq!(s.count(1, "grave", sanctuary), 1, "the Field Spell was destroyed: {}", s.context());
}

/// Raiden, Hand of the Lightsworn: "During your Main Phase: You can send the top 2 cards of your Deck to the GY, then if any
/// "Lightsworn" monsters were sent to the GY by this effect, this card gains 200 ATK until the end of your opponent's turn." With a
/// Deck of Garoth, the top two are Garoth: Raiden gains 200 (1900); with a Deck of Feral Imps it gains nothing.
#[test]
fn raiden_gains_200_attack_when_it_sends_a_lightsworn_monster() {
    let [raiden, garoth] = ["Raiden, Hand of the Lightsworn", "Garoth, Lightsworn Warrior"].map(card);
    let deck: Vec<u16> = vec![garoth; 40];
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[mon(0, raiden)]) else { return };
    s.run(&[Activate(raiden)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, raiden), Some(1900), "{}", s.context());
    assert_eq!(s.count(0, "grave", garoth), 2, "{}", s.context());
    let Some(mut s) = field(&[mon(0, raiden)]) else { return };
    s.run(&[Activate(raiden)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, raiden), Some(1700), "no Lightsworn monster was sent: {}", s.context());
}

/// Michael, the Arch-Lightsworn: "Once per turn: You can pay 1000 LP, then target 1 card on the field; banish that target." Team 0
/// pays 1000 Life Points and Dark Magician of team 1 is banished.
#[test]
fn michael_banishes_a_card_for_1000_life_points() {
    let michael = card("Michael, the Arch-Lightsworn");
    let Some(mut s) = field(&[mon(0, michael), mon(1, DARK_MAGICIAN)]) else { return };
    s.prefer(&[(1, DARK_MAGICIAN)]);
    s.run(&[Activate(michael)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "removed", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.lp(0), 7000, "{}", s.context());
}

/// Michael, the Arch-Lightsworn: "Once per turn, during your End Phase: Send the top 3 cards of your Deck to the Graveyard."
#[test]
fn michael_sends_three_cards_in_the_end_phase() {
    let michael = card("Michael, the Arch-Lightsworn");
    let Some(mut s) = field(&[mon(0, michael)]) else { return };
    let before = deck_size(&s, 0);
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    // The first turn draws nothing; the End Phase of turn 1 milled 3 and turn 3's draw took 1.
    assert_eq!(deck_size(&s, 0), before - 3 - 1, "{}", s.context());
}

/// Minerva, the Athenian Lightsworn: "You can banish up to 4 "Lightsworn" monsters from your GY; send that many cards from the top
/// of your Deck to the GY." Four Lightsworn monsters in the Graveyard are banished and four cards leave the Deck.
#[test]
fn minerva_the_athenian_trades_lightsworn_monsters_in_the_graveyard_for_the_top_of_the_deck() {
    let [minerva, garoth, ryko] = ["Minerva, the Athenian Lightsworn", "Garoth, Lightsworn Warrior", "Ryko, Lightsworn Hunter"].map(card);
    let spawns = [mon(0, minerva), grave(0, garoth), grave(0, ryko), grave(0, garoth), grave(0, ryko)];
    let Some(mut s) = field(&spawns) else { return };
    let before = deck_size(&s, 0);
    s.prefer(&[(0, garoth), (0, ryko)]);
    s.prefer_most(true);
    s.run(&[Activate(minerva)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", garoth) + s.count(0, "removed", ryko), 4, "{}", s.context());
    assert_eq!(deck_size(&s, 0), before - 4, "{}", s.context());
}

/// Junk Signal, first effect: "Tribute 1 monster; Special Summon 1 monster, except the Tributed monster, from your hand, Deck, or
/// GY, that is "Junk Warrior" or "Stardust Dragon", or that mentions either of them." Feral Imp is Tributed and Starjunk Synchron comes
/// from the hand (a Synchro Monster in the Graveyard has no proper Summon behind it: Starjunk Synchron, which names Junk Warrior,
/// is the one that can come).
#[test]
fn junk_signal_tributes_a_monster_for_junk_warrior() {
    let [signal, warrior] = ["Junk Signal", "Starjunk Synchron"].map(card);
    let Some(mut s) = field(&[hand(0, signal), mon(0, FILLER), hand(0, warrior)]) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(signal)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", warrior), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "the Tribute: {}", s.context());
    assert_eq!(s.count(0, "grave", signal), 1, "{}", s.context());
}

/// Junk Converter: "You can discard this card and 1 Tuner; add 1 "Synchron" monster from your Deck to your hand." Converter and
/// Junk Synchron are discarded and Nitro Synchron comes to the hand.
#[test]
fn junk_converter_discards_itself_and_a_tuner_for_a_synchron() {
    let [converter, tuner, nitro] = ["Junk Converter", "Junk Synchron", "Nitro Synchron"].map(card);
    let deck = deck_of(&[nitro]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, converter), hand(0, tuner)]) else { return };
    s.run(&[Activate(converter)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", converter), s.count(0, "grave", tuner)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "hand", nitro), 1, "{}", s.context());
}

/// Junk Giant: "If your opponent controls a Level 5 or higher monster, you can Special Summon this card (from your hand)."
/// Team 1's Dark Magician (Level 7) allows it; with only Warwolf (Level 4) it is not offered.
#[test]
fn junk_giant_comes_from_the_hand_against_a_high_level_monster() {
    let giant = card("Junk Giant");
    let Some(mut s) = field(&[hand(0, giant), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[SpSummon(giant)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", giant), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, giant), mon(1, WARWOLF)]) else { return };
    let err = s.run(&[SpSummon(giant)]).expect_err("a Level 4 monster is no reason");
    assert!(err.contains("never became possible"), "{err}");
}

/// Junk Puppet: "Target 1 "Gimmick Puppet" monster in your GY; Special Summon it." The game has no Gimmick Puppet monster, so the
/// Spell is not offered with other monsters in the Graveyard.
#[test]
fn junk_puppet_needs_a_gimmick_puppet_in_the_graveyard() {
    let puppet = card("Junk Puppet");
    let Some(mut s) = field(&[hand(0, puppet), grave(0, WARWOLF)]) else { return };
    let err = s.run(&[Activate(puppet)]).expect_err("no Gimmick Puppet");
    assert!(err.contains("never became possible"), "{err}");
}

/// Junk Warrior/Assault Mode: "Gains 1000 ATK for each "/Assault Mode" monster you control." Assault Mode Activate Tributes Junk
/// Warrior and Special Summons it from the Deck: 2800 + 1000 for itself.
#[test]
fn junk_warrior_assault_mode_comes_with_assault_mode_activate_and_gains_attack() {
    let [assault, warrior, activate] = ["Junk Warrior/Assault Mode", "Junk Warrior", "Assault Mode Activate"].map(card);
    let deck = deck_of(&[assault]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[set(0, activate), mon(0, warrior)]) else { return };
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    s.run(&[Activate(activate)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", warrior), 1, "the Tribute: {}", s.context());
    assert_eq!(s.count(0, "mzone", assault), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, assault), Some(3800), "{}", s.context());
}

/// Junk Warrior Extreme: "If this card is Synchro Summoned: You can Special Summon as many Level 2 or lower monsters as possible
/// from your GY." Level 2 Quillbolt Hedgehog in the Graveyard comes back when Extreme is Synchro Summoned from Junk Synchron and a
/// Level 5 monster.
#[test]
fn junk_warrior_extreme_brings_back_level_2_monsters_when_synchro_summoned() {
    let [extreme, synchron, hedgehog] = ["Junk Warrior Extreme", "Junk Synchron", "Quillbolt Hedgehog"].map(card);
    let level5 = card("Catapult Turtle");
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[extreme], &[]], &[mon(0, synchron), mon(0, level5), grave(0, hedgehog)]) else { return };
    s.run(&[SpSummon(extreme), Chain(extreme)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", extreme), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", hedgehog), 1, "{}", s.context());
}

/// Starjunk Synchron: "If this card is in your hand: You can target 1 Level 2 or lower monster in your GY; Special Summon this card,
/// and if you do, Special Summon that monster, but negate its effects." Quillbolt Hedgehog returns with it.
#[test]
fn starjunk_synchron_comes_from_the_hand_with_a_level_2_monster() {
    let [starjunk, hedgehog] = ["Starjunk Synchron", "Quillbolt Hedgehog"].map(card);
    let Some(mut s) = field(&[hand(0, starjunk), grave(0, hedgehog)]) else { return };
    s.run(&[Activate(starjunk)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", starjunk), s.count(0, "mzone", hedgehog)), (1, 1), "{}", s.context());
}

/// Junk Speeder: "If this card is Synchro Summoned: You can Special Summon as many "Synchron" Tuners as possible with different
/// Levels from your Deck, in Defense Position." Synchro Summoned from Junk Synchron (Level 3) and Quillbolt Hedgehog (Level 2), it brings
/// the Deck's Synchron Tuners of Levels 1, 2 and 3 (Jet, Nitro and Junk Synchron, two of each in the Deck), one of each Level.
#[test]
fn junk_speeder_brings_synchron_tuners_of_different_levels() {
    let [speeder, nitro, jet, synchron] = ["Junk Speeder", "Nitro Synchron", "Jet Synchron", "Junk Synchron"].map(card);
    let kid = card("Quillbolt Hedgehog");
    let deck = deck_of(&[jet, jet, synchron, synchron, nitro, nitro]);
    let Some(mut s) = duel_with(7, &deck, [&[speeder], &[]], &[mon(0, synchron), mon(0, kid)]) else { return };
    s.run(&[SpSummon(speeder), Chain(speeder)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", speeder), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", jet), s.count(0, "mzone", synchron), s.count(0, "mzone", nitro)), (1, 1, 1), "{}", s.context());
    assert_eq!(s.position_of(0, jet), Some(4), "Defense Position: {}", s.context());
}

/// Junk Armor: "You can Tribute this card; Special Summon 1 "Junk" or "Synchron" monster from your Deck in Defense Position, except
/// "Junk Armor"." Armor is Tributed and Junk Synchron comes from the Deck.
#[test]
fn junk_armor_tributes_for_a_junk_monster_from_the_deck() {
    let [armor, synchron] = ["Junk Armor", "Junk Synchron"].map(card);
    let deck = deck_of(&[synchron]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[mon(0, armor)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(armor)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", armor), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", synchron), 1, "{}", s.context());
}

/// Junk Dragonlet: "If you control a Synchro Monster, you can Special Summon this card (from your hand)." Junk Warrior is on the field.
#[test]
fn junk_dragonlet_summons_itself_beside_a_synchro_monster() {
    let [dragonlet, warrior] = ["Junk Dragonlet", "Junk Warrior"].map(card);
    let Some(mut s) = field(&[hand(0, dragonlet), mon(0, warrior)]) else { return };
    keep_hands(&mut s);
    s.run(&[SpSummon(dragonlet)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragonlet), 1, "{}", s.context());
}
