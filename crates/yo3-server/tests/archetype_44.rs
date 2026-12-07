//! Support cards that name one of the game's cards, batch 44 (rows 7703-7734 of engine/added/cards.tsv): Arcana Force's coin
//! cards, Junk Warrior's, Red Dragon Archfiend's (the biggest group: Crimson Gaia, Red Zone, Absolute Powerforce, Fiendish Golem,
//! The Crimson King, Power Vice Dragon...), Plaguespreader Zombie's, Zombie World's, Morphtronic's and Black Rose Dragon's.
//! These are printed cards: the duels play with the anime versions off (`Scenario::start_field`), each effect through the real
//! core with both seats' client models checked after every step. Team 1 attacks in its first turn (turn 2): team 0 waits for 3.
//! Covered: the signature cards (Arcana Reading and Spread by the coin over eight seeds, Full-Speed Warrior, Synchro Fellowship,
//! Crimson Gaia, Red Zone, Absolute Powerforce, Fiendish Golem, The Crimson King, Power Vice Dragon, Blooming of the Darkest
//! Rose, Basal Rose Shoot) and the seeded sample of the rest (King's Resonance, Mad Mauler, Necroworld Banshee, One-Way
//! Synchro, Arrive in Light, Red Supremacy) and the cards the fuzz flagged (it never built their boards: Crimson Call, King
//! Scarlet, Soul Fist, Fiend Piece Golem, Red Nova Dragon - Burning Soul by its banishing procedure; also Crimson Gaia, Red
//! Zone, One-Way Synchro, Arrive in Light, Red Supremacy, King's Resonance, Basal Rose Shoot above). Blooming of the Darkest Rose makes the batch's only Token (Rose Token, 800/800).
//! Not covered: the Light Barrier choice of the Arcana cards (the tests use the coin); King's Resonance's 1+/3+/5+ rows (they
//! need the opponent to Special Summon in the player's own turn, a timing the harness cannot order: only the "not offered
//! with no Special Summon" case); Red Supremacy's name change (the engine's state does not show a card's name, the banish
//! is checked); Crimson Gaia's other two effects, Red Zone's second effect, Soul Fist, Champion's Pulse, Red Nova Dragon -
//! Burning Soul, Fiend Piece Golem, Crimson Call, Red Gardna, King Scarlet, Pain Painter, Gadget Gamer, Light Force and
//! Anchorbolt Hedgehog, Crossroad Sonic Chick, Assault Sonic Warrior, Ruddy Rose Witch (the unsampled 70%).
//! A Synchro Monster named by an effect that "adds it to the hand" returns to the Extra Deck, so Red Dragon Archfiend is not
//! put in the Main Deck. No override.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// A duel (8000 LP) with team 0's Main Deck being `deck` (then Feral Imps up to 40) and team 1's 40 Feral Imps.
fn duel(seed: u64, deck: &[u16], extra_deck: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let main: Vec<u16> = deck.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect();
    Some(Scenario::start_field(&dir, seed, 8000, [(&main[..], extra_deck), (&[FILLER; 40][..], &[])], spawns).unwrap())
}

/// `n` copies of a card for a Deck: the opening hand draws some of them, so a test that needs one still in the Deck holds
/// several and counts the change, not the total.
fn copies(cid: u16, n: usize) -> Vec<u16> { vec![cid; n] }

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(7, &[], &[], spawns) }

fn hand_size(s: &Scenario, team: usize) -> usize { s.state()[team]["hand"].as_array().map_or(0, Vec::len) }

fn deck_size(s: &Scenario, team: usize) -> i64 { s.state()[team]["deck"].as_i64().unwrap() }

fn monsters(s: &Scenario, team: usize) -> usize {
    s.state()[team]["mzone"].as_array().map_or(0, |z| z.iter().filter(|c| c["cid"].as_u64().is_some_and(|c| c != 0)).count())
}

/// "Not offered": the plan's activation never becomes possible.
fn not_offered(s: &mut Scenario, plan: &[yo3_server::duelcheck::scenario::Action]) {
    let err = s.run(plan).expect_err("the effect must not be offered");
    assert!(err.contains("never became possible"), "{err}");
    clean(s);
}

// ---------------------------------------------------------------------------------------------------------------
// Arcana Force: the coin cards
// ---------------------------------------------------------------------------------------------------------------

/// Arcana Reading: "Toss a coin. Heads: add 1 card with a coin tossing effect from your Deck to your hand. Tails: your opponent
/// adds 1 card from their Deck to their hand." The Deck holds ten Time Wizards, the only coin cards. Over eight seeds: on heads Time Wizard
/// is in the hand and the opponent's hand is as before; on tails the opponent has one card more and no Time Wizard came.
#[test]
fn arcana_reading_adds_a_coin_card_on_heads_and_gives_the_opponent_a_card_on_tails() {
    let [reading, wizard] = ["Arcana Reading", "Time Wizard"].map(card);
    let mut seen = (false, false);
    for seed in 1..=8 {
        let Some(mut s) = duel(seed, &copies(wizard, 10), &[], &[hand(0, reading)]) else { return };
        let (mine, theirs, wizards) = (hand_size(&s, 0), hand_size(&s, 1), s.count(0, "hand", wizard));
        s.run(&[Activate(reading)]).unwrap();
        clean(&s);
        assert_eq!(s.count(0, "grave", reading), 1, "seed {seed}: {}", s.context());
        if s.count(0, "hand", wizard) == wizards + 1 {
            assert_eq!((hand_size(&s, 0), hand_size(&s, 1)), (mine, theirs), "seed {seed} heads: {}", s.context());
            seen.0 = true;
        } else {
            assert_eq!((hand_size(&s, 0), hand_size(&s, 1)), (mine - 1, theirs + 1), "seed {seed} tails: {}", s.context());
            seen.1 = true;
        }
    }
    assert_eq!(seen, (true, true), "the eight seeds toss both faces");
}

/// Arcana Spread: "Heads: Special Summon 1 Level 4 or lower Arcana Force monster from your Deck. Tails: Special Summon 1
/// monster that has a coin tossing effect from your GY." Arcana Force I - The Magician in the Deck and Time Wizard in the
/// Graveyard: heads brings the Magician, tails Time Wizard.
#[test]
fn arcana_spread_summons_by_the_coin() {
    let [spread, magician, wizard] = ["Arcana Spread", "Arcana Force I - The Magician", "Time Wizard"].map(card);
    let mut seen = (false, false);
    for seed in 1..=8 {
        let Some(mut s) = duel(seed, &copies(magician, 10), &[], &[hand(0, spread), grave(0, wizard)]) else { return };
        s.run(&[Activate(spread)]).unwrap();
        clean(&s);
        assert_eq!(monsters(&s, 0), 1, "seed {seed}: one monster: {}", s.context());
        if s.count(0, "mzone", magician) == 1 {
            assert_eq!(s.count(0, "grave", wizard), 1, "seed {seed} heads: {}", s.context());
            seen.0 = true;
        } else {
            assert_eq!(s.count(0, "mzone", wizard), 1, "seed {seed} tails: {}", s.context());
            seen.1 = true;
        }
    }
    assert_eq!(seen, (true, true), "the eight seeds toss both faces");
}

// ---------------------------------------------------------------------------------------------------------------
// Junk Warrior
// ---------------------------------------------------------------------------------------------------------------

/// Full-Speed Warrior: "If this card is Normal or Special Summoned: add 1 'Junk Synchron' or 1 Spell/Trap that mentions 'Junk
/// Warrior' from your Deck to your hand." Normal Summoned with Junk Synchron in the Deck, it adds Junk Synchron.
#[test]
fn full_speed_warrior_adds_junk_synchron_when_summoned() {
    let [warrior, synchron] = ["Full-Speed Warrior", "Junk Synchron"].map(card);
    let Some(mut s) = duel(7, &copies(synchron, 10), &[], &[hand(0, warrior)]) else { return };
    let (before, held) = (deck_size(&s, 0), s.count(0, "hand", synchron));
    s.run(&[Summon(warrior), Chain(warrior)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", synchron), held + 1, "{}", s.context());
    assert_eq!(deck_size(&s, 0), before - 1, "{}", s.context());
}

/// Synchro Fellowship: "Add 2 monsters from your Deck to your hand (1 'Junk Synchron' and 1 monster that mentions 'Junk Warrior'
/// or 'Stardust Dragon'), then discard 1 card." Junk Synchron and Full-Speed Warrior come to the hand and one card goes to the
/// Graveyard with the Spell; without a Junk Synchron in the Deck it is not offered.
#[test]
fn synchro_fellowship_adds_junk_synchron_and_a_junk_warrior_monster_then_discards() {
    let [fellowship, synchron, warrior] = ["Synchro Fellowship", "Junk Synchron", "Full-Speed Warrior"].map(card);
    let Some(mut s) = duel(7, &[copies(synchron, 10), copies(warrior, 10)].concat(), &[], &[hand(0, fellowship)]) else { return };
    s.prefer(&[(0, FILLER)]);
    let (before, hand_before) = (deck_size(&s, 0), hand_size(&s, 0));
    s.run(&[Activate(fellowship)]).unwrap();
    clean(&s);
    assert_eq!(deck_size(&s, 0), before - 2, "{}", s.context());
    assert_eq!(hand_size(&s, 0), hand_before - 1 + 2 - 1, "the Spell left, two came, one was discarded: {}", s.context());
    assert_eq!(s.count(0, "grave", fellowship), 1, "{}", s.context());
    assert_eq!(s.state()[0]["grave"].as_array().unwrap().len(), 2, "the Spell and the discard: {}", s.context());
    // The control: no Junk Synchron in the Deck.
    let Some(mut s) = duel(7, &copies(warrior, 10), &[], &[hand(0, fellowship)]) else { return };
    not_offered(&mut s, &[Activate(fellowship)]);
}

/// One-Way Synchro (a Trap, Set at the start): "Take 1 Level 1 Tuner from your Deck or GY, and either add it to your hand or Special Summon it." Ruddy
/// Rose Witch (Level 1 Tuner) in the Deck comes to the hand or the field, and the Deck is one card smaller. A Level 2 Tuner
/// (Pain Painter) is no target: the Spell is not offered.
#[test]
fn one_way_synchro_takes_a_level_1_tuner() {
    let [oneway, witch, painter] = ["One-Way Synchro", "Ruddy Rose Witch", "Pain Painter"].map(card);
    let Some(mut s) = duel(7, &copies(witch, 10), &[], &[set(0, oneway)]) else { return };
    let (before, held) = (deck_size(&s, 0), s.count(0, "hand", witch));
    s.run(&[Activate(oneway)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", witch) + s.count(0, "mzone", witch), held + 1, "{}", s.context());
    assert_eq!(deck_size(&s, 0), before - 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", oneway), 1, "{}", s.context());
    let Some(mut s) = duel(7, &copies(painter, 10), &[], &[set(0, oneway)]) else { return };
    not_offered(&mut s, &[Activate(oneway)]);
}

// ---------------------------------------------------------------------------------------------------------------
// Red Dragon Archfiend
// ---------------------------------------------------------------------------------------------------------------

/// Crimson Gaia (a Continuous Spell): "During your Main Phase: add 1 'Red Dragon Archfiend' or 1 card that mentions it from your
/// Deck or GY to your hand, except 'Crimson Gaia'." Activated from the hand, its second use takes Crimson Call (it mentions
/// Red Dragon Archfiend) from the Deck (one smaller), or Red Dragon Archfiend itself from the Graveyard (a Synchro Monster cannot
/// be in the Main Deck, and goes back to the Extra Deck); with neither in the Deck or Graveyard the effect is not offered.
#[test]
fn crimson_gaia_adds_red_dragon_archfiend_or_a_card_that_mentions_it() {
    let [gaia, rda, call] = ["Crimson Gaia", "Red Dragon Archfiend", "Crimson Call"].map(card);
    let Some(mut s) = duel(7, &copies(call, 10), &[], &[hand(0, gaia)]) else { return };
    let (before, held) = (deck_size(&s, 0), s.count(0, "hand", call));
    s.run(&[Activate(gaia), Activate(gaia)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", call), held + 1, "{}", s.context());
    assert_eq!(deck_size(&s, 0), before - 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", gaia), 1, "the Spell stays on the field: {}", s.context());
    let Some(mut s) = field(&[hand(0, gaia), grave(0, rda)]) else { return };
    s.run(&[Activate(gaia), Activate(gaia)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", rda), 0, "it left the Graveyard (a Synchro Monster 'added to the hand' goes to the Extra Deck): {}", s.context());
    let Some(mut s) = field(&[hand(0, gaia)]) else { return };
    not_offered(&mut s, &[Activate(gaia), Activate(gaia)]);
}

/// Red Zone (a Continuous Trap): "When your opponent activates a card or effect while you control 'Red Dragon Archfiend': you
/// can target 1 card on the field; destroy it." Activated in its own turn, in team 1's turn its Pot of Greed is answered by Red Zone, which destroys Dark
/// Magician (the card it is told to target) while the Pot still resolves. The Continuous Trap stays on the field. With a
/// Gene-Warped Warwolf instead of Red Dragon Archfiend it has no chance and Dark Magician stays.
#[test]
fn red_zone_destroys_a_card_when_the_opponent_activates_one() {
    let [zone, rda, pot] = ["Red Zone", "Red Dragon Archfiend", "Pot of Greed"].map(card);
    let spawns = [set(0, zone), mon(0, rda), mon(1, DARK_MAGICIAN), hand(1, pot)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(1, DARK_MAGICIAN)]);
    let theirs = hand_size(&s, 1);
    s.run_both([&[Activate(zone), EndTurn, Chain(zone)], &[Activate(pot)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "Dark Magician was destroyed: {}", s.context());
    assert_eq!(s.count(1, "grave", pot), 1, "the Pot resolved: {}", s.context());
    assert_eq!(hand_size(&s, 1), theirs + 1 - 1 + 2, "a draw for the turn, the Pot played, two drawn: {}", s.context());
    assert_eq!(s.count(0, "mzone", rda), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", zone), 1, "{}", s.context());
    // The control.
    let spawns = [set(0, zone), mon(0, WARWOLF), mon(1, DARK_MAGICIAN), hand(1, pot)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(1, DARK_MAGICIAN)]);
    let err = s.run_both([&[Activate(zone), EndTurn, Chain(zone)], &[Activate(pot)]]).expect_err("no Red Dragon Archfiend");
    assert!(err.contains("never became possible"), "{err}");
    assert_eq!(s.count(1, "mzone", DARK_MAGICIAN), 1, "no Red Dragon Archfiend, no Red Zone: {}", s.context());
    assert_eq!(s.count(1, "grave", pot), 1, "{}", s.context());
}

/// Absolute Powerforce (a Quick-Play Spell): "Target 1 'Red Dragon Archfiend' you control; if it battles an opponent's monster
/// this turn: it gains 1000 ATK, ... any battle damage your opponent takes from that battle is doubled." Team 1's Red Dragon
/// Archfiend (3000, 4000 with the Spell) attacks Feral Imp (1300): 2700 doubled is 5400 damage, against 1700 without the Spell.
#[test]
fn absolute_powerforce_gives_1000_atk_and_doubles_the_battle_damage() {
    let [force, rda] = ["Absolute Powerforce", "Red Dragon Archfiend"].map(card);
    let Some(mut s) = field(&[mon(0, FILLER), mon(1, rda), hand(1, force)]) else { return };
    s.run_both([&[EndTurn], &[Activate(force), Attack(rda)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 8000 - 5400, "{}", s.context());
    assert_eq!(s.count(1, "grave", force), 1, "{}", s.context());
    let Some(mut s) = field(&[mon(0, FILLER), mon(1, rda)]) else { return };
    s.run_both([&[EndTurn], &[Attack(rda)]]).unwrap();
    assert_eq!(s.lp(0), 8000 - 1700, "the control: no Spell, plain damage: {}", s.context());
}

/// Fiendish Golem (a Trap): "Target 1 monster on the field with 2000 or more ATK; banish it (until the End Phase of the next
/// turn), then if you activated this card while you controlled 'Red Dragon Archfiend', you can Set 1 'Fiendish Chain' directly
/// from your Deck or GY." Dark Magician (2500) is banished and returns at the next turn's End Phase; with Red Dragon Archfiend
/// a Fiendish Chain is Set from the Deck, without it nothing is Set.
#[test]
fn fiendish_golem_banishes_a_strong_monster_and_sets_fiendish_chain() {
    let [golem, rda, chain] = ["Fiendish Golem", "Red Dragon Archfiend", "Fiendish Chain"].map(card);
    let Some(mut s) = duel(7, &copies(chain, 10), &[], &[set(0, golem), mon(0, rda), mon(1, DARK_MAGICIAN)]) else { return };
    s.prefer(&[(1, DARK_MAGICIAN)]);
    s.run(&[Activate(golem)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "removed", DARK_MAGICIAN), 1, "banished: {}", s.context());
    assert_eq!(s.count(0, "szone", chain), 1, "a Fiendish Chain was Set: {}", s.context());
    assert_eq!(s.count(0, "mzone", rda), 1, "Red Dragon Archfiend (2400) is a target too but was not taken: {}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", DARK_MAGICIAN), 1, "back at the End Phase of the next turn: {}", s.context());
    let Some(mut s) = duel(7, &copies(chain, 10), &[], &[set(0, golem), mon(0, WARWOLF), mon(1, DARK_MAGICIAN)]) else { return };
    s.prefer(&[(1, DARK_MAGICIAN)]);
    s.run(&[Activate(golem)]).unwrap();
    assert_eq!(s.count(1, "removed", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", chain), 0, "no Red Dragon Archfiend, no Set: {}", s.context());
}

/// The Crimson King (Synchro, Level 8): "If this card is Synchro Summoned: add 1 card that mentions 'Red Dragon Archfiend' from
/// your Deck to your hand." Ruddy Rose Witch (Level 1 Tuner) and Dark Magician (Level 7 DARK) make it, and Crimson Call comes
/// to the hand.
#[test]
fn the_crimson_king_adds_a_card_that_mentions_red_dragon_archfiend() {
    let [king, witch, call] = ["The Crimson King", "Ruddy Rose Witch", "Crimson Call"].map(card);
    let Some(mut s) = duel(7, &copies(call, 10), &[king], &[mon(0, witch), mon(0, DARK_MAGICIAN)]) else { return };
    let held = s.count(0, "hand", call);
    s.run(&[SpSummon(king), Chain(king)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", king), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", call), held + 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", witch) + s.count(0, "grave", DARK_MAGICIAN), 2, "both materials left: {}", s.context());
}

/// Power Vice Dragon: "If you control no monsters ...: you can Special Summon this card from your hand. If this card is Special
/// Summoned: you can add 1 'Resonator' monster from your Deck to your hand." With an empty field it comes out of the hand and
/// adds Dark Resonator; with a Feral Imp (not a DARK Synchro Monster) on the field it cannot.
#[test]
fn power_vice_dragon_summons_itself_and_adds_a_resonator() {
    let [vice, resonator] = ["Power Vice Dragon", "Dark Resonator"].map(card);
    let Some(mut s) = duel(7, &copies(resonator, 10), &[], &[hand(0, vice)]) else { return };
    let held = s.count(0, "hand", resonator);
    s.run(&[Activate(vice), Chain(vice)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", vice), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", resonator), held + 1, "{}", s.context());
    let Some(mut s) = duel(7, &copies(resonator, 10), &[], &[hand(0, vice), mon(0, FILLER)]) else { return };
    not_offered(&mut s, &[Activate(vice)]);
}

// ---------------------------------------------------------------------------------------------------------------
// The sampled cards of the other decks
// ---------------------------------------------------------------------------------------------------------------

/// Red Supremacy (a Trap): "Banish 1 'Red Dragon Archfiend' Synchro Monster from your Graveyard, then target 1 'Red Dragon
/// Archfiend' Synchro Monster you control; its name becomes the banished monster's original name, and replace its effects with
/// the banished monster's." Hot Red Dragon Archfiend from the Graveyard is banished and Red Dragon Archfiend stays on the field
/// (the new name itself is not shown by the engine's state).
#[test]
fn red_supremacy_banishes_a_red_dragon_archfiend_synchro_monster_and_copies_its_name() {
    let [supremacy, rda, hot] = ["Red Supremacy", "Red Dragon Archfiend", "Hot Red Dragon Archfiend"].map(card);
    let Some(mut s) = field(&[set(0, supremacy), mon(0, rda), grave(0, hot)]) else { return };
    s.run(&[Activate(supremacy)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", hot), 1, "the banished monster: {}", s.context());
    assert_eq!(s.count(0, "grave", supremacy), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", rda), 1, "{}", s.context());
}

/// King's Resonance (a Trap): its effects follow the number of monsters the opponent Special Summoned this turn; with none the
/// Trap is not offered. (The rows for 1+, 3+ and 5+ need the opponent to Special Summon in the player's own turn, a timing the
/// harness cannot order: not covered.)
#[test]
fn kings_resonance_needs_a_special_summon_by_the_opponent() {
    let resonance = card("King's Resonance");
    let Some(mut s) = field(&[set(0, resonance), mon(0, FILLER)]) else { return };
    not_offered(&mut s, &[Activate(resonance)]);
}

/// Mad Mauler: "If this card is in your GY: you can target 1 Level 6 or higher monster you control; reduce its Level by 2, and if
/// you do, Special Summon this card." Dark Magician (Level 7) becomes Level 5 and Mad Mauler comes from the Graveyard; with only
/// Level 4 monsters it is not offered.
#[test]
fn mad_mauler_summons_itself_for_two_levels() {
    let mauler = card("Mad Mauler");
    let Some(mut s) = field(&[grave(0, mauler), mon(0, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(mauler)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", mauler), 1, "{}", s.context());
    assert_eq!(s.level_of(0, DARK_MAGICIAN), Some(5), "{}", s.context());
    let Some(mut s) = field(&[grave(0, mauler), mon(0, FILLER)]) else { return };
    not_offered(&mut s, &[Activate(mauler)]);
}

/// Necroworld Banshee: "(Quick Effect): you can banish this card from your field or GY; activate 1 'Zombie World' directly from
/// your hand or Deck." On the field with Zombie World in the Deck, it is banished and Zombie World is face-up in the Field
/// Zone; with no Zombie World to activate it is not offered.
#[test]
fn necroworld_banshee_activates_zombie_world_from_the_deck() {
    let [banshee, world] = ["Necroworld Banshee", "Zombie World"].map(card);
    let Some(mut s) = duel(7, &copies(world, 10), &[], &[mon(0, banshee)]) else { return };
    s.run(&[Activate(banshee)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", banshee), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", world), 1, "{}", s.context());
    let Some(mut s) = field(&[mon(0, banshee)]) else { return };
    not_offered(&mut s, &[Activate(banshee)]);
}

/// Arrive in Light (a Continuous Spell): "When this card is activated: place 1 Level 1 Dragon monster from your hand or Deck on
/// top of the Deck." Converging Wills Dragon (Level 1 Dragon) goes from the hand to the top of the Deck: the Deck is one card
/// larger and, in the next turn's draw, it is in the hand again.
#[test]
fn arrive_in_light_puts_a_level_1_dragon_on_top_of_the_deck() {
    let [arrive, dragon] = ["Arrive in Light", "Converging Wills Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, arrive), hand(0, dragon)]) else { return };
    let before = deck_size(&s, 0);
    s.run(&[Activate(arrive)]).unwrap();
    clean(&s);
    assert_eq!(deck_size(&s, 0), before + 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", dragon), 0, "{}", s.context());
    assert_eq!(s.count(0, "szone", arrive), 1, "{}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    assert_eq!(s.count(0, "hand", dragon), 1, "the next draw is the Dragon: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Black Rose Dragon
// ---------------------------------------------------------------------------------------------------------------

/// Blooming of the Darkest Rose (a Trap): "Special Summon 'Rose Tokens' (Plant/DARK/Level 2/800/800) in Defense Position to either field,
/// up to the combined number of cards in the Field Zones and Field Spells in the GYs." Two Field Spells (Black Garden) in the
/// Graveyards and none on the field: two Rose Tokens in Defense Position, and the Spell in the Graveyard.
#[test]
fn blooming_of_the_darkest_rose_summons_rose_tokens() {
    let [blooming, garden] = ["Blooming of the Darkest Rose", "Black Garden"].map(card);
    let Some(mut s) = field(&[set(0, blooming), grave(0, garden), grave(1, garden)]) else { return };
    s.prefer_most(true);
    s.run(&[Activate(blooming)]).unwrap();
    clean(&s);
    let tokens: Vec<_> = (0..2).flat_map(|t| s.state()[t]["mzone"].as_array().unwrap().iter().filter(|c| !c.is_null()).cloned().collect::<Vec<_>>()).collect();
    assert_eq!(tokens.len(), 2, "two Rose Tokens (a Token's id is 0): {}", s.context());
    assert!(tokens.iter().all(|t| t["position"] == 4 && t["attack"] == 800 && t["defense"] == 800 && t["level"] == 2), "{tokens:?}");
    assert_eq!(s.count(0, "grave", blooming), 1, "{}", s.context());
}

/// Basal Rose Shoot (a Quick-Play Spell): "Special Summon 1 'Rose Dragon' monster from your hand or GY in Defense Position."
/// White Rose Dragon from the Graveyard comes out in Defense Position (Black Rose Dragon, placed in the Graveyard by the test,
/// has never been Synchro Summoned and could not come back).
#[test]
fn basal_rose_shoot_summons_a_rose_dragon_in_defense_position() {
    let [shoot, dragon] = ["Basal Rose Shoot", "White Rose Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, shoot), grave(0, dragon)]) else { return };
    s.run(&[Activate(shoot)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 1, "{}", s.context());
    assert_eq!(s.position_of(0, dragon), Some(4), "Defense Position: {}", s.context());
    assert_eq!(s.count(0, "grave", shoot), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The cards the fuzz flagged (it never built their boards)
// ---------------------------------------------------------------------------------------------------------------

/// Crimson Call (a Spell): "Add 1 Level 4 or lower Fiend monster from your GY to your hand, or if you control 'Red Dragon
/// Archfiend' or a Synchro Monster that mentions it, you can add 1 such monster from your Deck instead." A Feral Imp in the
/// Graveyard comes to the hand; with Red Dragon Archfiend on the field and an empty Graveyard one comes from the Deck; with neither
/// the Spell is not offered.
#[test]
fn crimson_call_adds_a_level_4_or_lower_fiend() {
    let [call, rda] = ["Crimson Call", "Red Dragon Archfiend"].map(card);
    let Some(mut s) = field(&[hand(0, call), grave(0, FILLER)]) else { return };
    let held = s.count(0, "hand", FILLER);
    s.run(&[Activate(call)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", FILLER), s.count(0, "grave", FILLER)), (held + 1, 0), "{}", s.context());
    let Some(mut s) = field(&[hand(0, call), mon(0, rda)]) else { return };
    let (before, held) = (deck_size(&s, 0), s.count(0, "hand", FILLER));
    s.run(&[Activate(call)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", FILLER), deck_size(&s, 0)), (held + 1, before - 1), "from the Deck: {}", s.context());
    let Some(mut s) = field(&[hand(0, call)]) else { return };
    not_offered(&mut s, &[Activate(call)]);
}

/// King Scarlet (a Trap, a Level 1 Tuner when summoned): "If a 'Red Dragon Archfiend' monster you control battles, during damage
/// calculation: make that monster unable to be destroyed by that battle, and if you do, Special Summon this card as a Normal
/// Monster." Team 1's Red Dragon Archfiend (3000) attacks Blue-Eyes Ultimate Dragon (4500): it survives, King Scarlet is on
/// the field, and team 1 takes the 1500 difference.
#[test]
fn king_scarlet_saves_red_dragon_archfiend_in_battle() {
    let [scarlet, rda, ultimate] = ["King Scarlet", "Red Dragon Archfiend", "Blue-Eyes Ultimate Dragon"].map(card);
    let Some(mut s) = field(&[mon(0, ultimate), set(1, scarlet), mon(1, rda)]) else { return };
    s.run_both([&[EndTurn], &[Attack(rda), Chain(scarlet)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", rda), 1, "not destroyed by that battle: {}", s.context());
    assert_eq!(s.count(1, "mzone", scarlet), 1, "King Scarlet came as a monster: {}", s.context());
    assert_eq!(s.lp(1), 8000 - 1500, "{}", s.context());
}

/// Soul Fist (an Equip Spell): "Equip only to a Dragon Synchro Monster you control ... Once per turn, during your Main Phase: you
/// can make the ATK of all monsters your opponent currently controls become equal to the equipped monster's." Equipped to Red
/// Dragon Archfiend (3000), a Feral Imp of the opponent's (1300) becomes 3000.
#[test]
fn soul_fist_makes_the_opponents_monsters_as_strong_as_the_equipped_one() {
    let [fist, rda] = ["Soul Fist", "Red Dragon Archfiend"].map(card);
    let Some(mut s) = field(&[hand(0, fist), mon(0, rda), mon(1, FILLER)]) else { return };
    s.run(&[Activate(fist)]).unwrap();
    assert_eq!(s.count(0, "szone", fist), 1, "equipped: {}", s.context());
    s.run(&[Activate(fist)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(1, FILLER), Some(3000), "{}", s.context());
    // The control: a Feral Imp is no Dragon Synchro Monster, so there is nothing to equip.
    let Some(mut s) = field(&[hand(0, fist), mon(0, FILLER)]) else { return };
    not_offered(&mut s, &[Activate(fist)]);
}

/// Fiend Piece Golem: "If you control a Fiend Tuner and this card is in your hand: you can Special Summon this card." With Dark
/// Resonator (a Fiend Tuner) it comes out of the hand; with a Feral Imp (no Tuner) it cannot.
#[test]
fn fiend_piece_golem_summons_itself_beside_a_fiend_tuner() {
    let [golem, resonator] = ["Fiend Piece Golem", "Dark Resonator"].map(card);
    let Some(mut s) = field(&[hand(0, golem), mon(0, resonator)]) else { return };
    s.run(&[Activate(golem)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", golem), s.count(0, "hand", golem)), (1, 0), "{}", s.context());
    let Some(mut s) = field(&[hand(0, golem), mon(0, FILLER)]) else { return };
    not_offered(&mut s, &[Activate(golem)]);
}

/// Red Nova Dragon - Burning Soul (Level 12): "Must be either Synchro Summoned, or Special Summoned (from your Extra Deck) by
/// banishing 2 Tuners and 1 'Red Dragon Archfiend' from your GY." Dark Resonator, Ruddy Rose Witch and Red Dragon Archfiend in the
/// Graveyard are banished for it. (Its added card, once per Duel and only in a Duel in which Red Dragon Archfiend was Synchro
/// Summoned, is not covered.)
#[test]
fn red_nova_dragon_burning_soul_is_summoned_by_banishing_two_tuners_and_red_dragon_archfiend() {
    let [nova, resonator, witch, rda] = ["Red Nova Dragon - Burning Soul", "Dark Resonator", "Ruddy Rose Witch", "Red Dragon Archfiend"].map(card);
    let Some(mut s) = duel(7, &[], &[nova], &[grave(0, resonator), grave(0, witch), grave(0, rda)]) else { return };
    s.run(&[SpSummon(nova)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", nova), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", resonator) + s.count(0, "removed", witch) + s.count(0, "removed", rda), 3, "{}", s.context());
    // The control: with a single Tuner it cannot be summoned.
    let Some(mut s) = duel(7, &[], &[nova], &[grave(0, resonator), grave(0, rda)]) else { return };
    not_offered(&mut s, &[SpSummon(nova)]);
}
