//! Batch 27 (rows 7165-7189): the Ice Barrier monsters and spells (Ekhajar, Trishula Zero Dragon, Georgius, Prior, Zuijin,
//! Mirror Mage with its Token and more), Shrine of Mist Valley, Neo Flamvell Lady and the X-Saber and XX-Saber monsters with
//! Gottoms' Second Call: the newer printed cards of the DM/GX/5D's archetypes. Covered: every card the fuzz flagged except the
//! ones listed below, the Ice Barrier Token (through Mirror Mage) and the seeded 30% sample. Each test checks what the card's
//! text does. No override was needed.
//!
//! Not covered: the Synchro Monsters Ekhajar, Trishula Zero Dragon, X-Saber Gottoms (no Synchro Summon is reachable with the
//! few Tuners the game has of these types; Commander Souza is only checked as a stat), Frozen Domain of the Ice Barrier (it
//! answers a Summon from the Extra Deck), the Judge's LP loss and shuffle effect, Revealer's and Zuijin's second effects,
//! Winds Over's Graveyard effect, Georgius' Normal Summon effect, Pellina's Synchro Material effect and X-Saber Bruno's Quick Synchro Summon.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

// The game's own cards.
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const DARK_BLADE: u16 = 5581; // Level 4 Warrior, 1800/1500, vanilla
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const DARK_HOLE: u16 = 4342;
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const RAIGEKI_BREAK: u16 = 5544; // Trap: discard 1 card; target 1 card on the field; destroy it

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn mon_def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// A duel (seed 7, 8000 LP) with team 0's Main Deck `deck` followed by Feral Imps up to 40, team 1's 40 Feral Imps, the
/// Extra Decks given and `spawns` in place. The core shuffles the Decks (the seed fixes it), so a test finds a card it
/// wants in a Deck by what the Deck holds, not by where it lies.
fn duel(deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let main: Vec<u16> = deck.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect();
    let decks = [(&main[..], extra[0]), (&[FILLER; 40][..], extra[1])];
    Some(Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap())
}

/// The usual duel: both Decks of filler.
fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(&[], [&[], &[]], spawns) }

/// Hand-size discards take Feral Imps and no other card, for both players.
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn hand_size(s: &Scenario, team: usize) -> usize {
    s.state()[team]["hand"].as_array().map_or(0, Vec::len)
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn deck_size(s: &Scenario, team: usize) -> i64 {
    s.state()[team]["deck"].as_i64().unwrap()
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn never_possible(s: &mut Scenario, plan: &[yo3_server::duelcheck::scenario::Action], why: &str) {
    let err = s.run(plan).expect_err(why);
    assert!(err.contains("never became possible"), "{why}: {err}");
}

fn ib(name: &str) -> u16 { card(&format!("{name} of the Ice Barrier")) }
fn xs(name: &str) -> u16 { card(&format!("X-Saber {name}")) }
const AVIAN: u16 = 6310;
const BURSTINATRIX: u16 = 6311;

/// Prior of the Ice Barrier: "If you control an "Ice Barrier" monster, you can Special Summon this card (from your hand)."
#[test]
fn prior_of_the_ice_barrier_comes_out_beside_an_ice_barrier_monster() {
    let [prior, judge] = [ib("Prior"), card("Judge of the Ice Barrier")];
    let Some(mut s) = field(&[hand(0, prior), mon(0, judge)]) else { return };
    s.run(&[SpSummon(prior)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", prior), 1, "{}", s.context());
}

/// Prior of the Ice Barrier: "You can Tribute this card, then target 1 "Ice Barrier" monster in your GY, except "Prior of the
/// Ice Barrier"; Special Summon that target."
#[test]
fn prior_of_the_ice_barrier_tributes_to_revive_an_ice_barrier_monster() {
    let [prior, speaker] = [ib("Prior"), card("Speaker for the Ice Barriers")];
    let Some(mut s) = field(&[mon(0, prior), grave(0, speaker)]) else { return };
    s.run(&[Activate(prior)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", speaker), s.count(0, "grave", prior)), (1, 1), "{}", s.context());
}

/// Speaker for the Ice Barriers: "If you control an "Ice Barrier" monster: You can Special Summon this card from your hand."
#[test]
fn speaker_for_the_ice_barriers_comes_out_from_the_hand() {
    let [speaker, judge] = [card("Speaker for the Ice Barriers"), card("Judge of the Ice Barrier")];
    let Some(mut s) = field(&[hand(0, speaker), mon(0, judge)]) else { return };
    s.run(&[Activate(speaker)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", speaker), 1, "{}", s.context());
}

/// Georgius, Swordman of the Ice Barrier: "If you control an "Ice Barrier" monster: You can Special Summon this card from your
/// hand in Defense Position."
#[test]
fn georgius_comes_out_in_defense_position() {
    let [georgius, judge] = [card("Georgius, Swordman of the Ice Barrier"), card("Judge of the Ice Barrier")];
    let Some(mut s) = field(&[hand(0, georgius), mon(0, judge)]) else { return };
    s.run(&[Activate(georgius)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", georgius), s.position_of(0, georgius)), (1, Some(4)), "{}", s.context());
}

/// Hexa Spirit of the Ice Barrier: "While you control another "Ice Barrier" monster, monsters your opponent controls lose 500
/// ATK/DEF." Dark Magician (2500) is 2000 beside Hexa and Judge.
#[test]
fn hexa_spirit_weakens_the_opponents_monsters() {
    let [hexa, judge] = [ib("Hexa Spirit"), card("Judge of the Ice Barrier")];
    let Some(s) = field(&[mon(0, hexa), mon(0, judge), mon(1, DARK_MAGICIAN)]) else { return };
    assert_eq!(s.attack_of(1, DARK_MAGICIAN), Some(2000), "{}", s.context());
}

/// Hexa Spirit of the Ice Barrier alone does nothing: it needs another "Ice Barrier" monster.
#[test]
fn hexa_spirit_alone_weakens_nothing() {
    let Some(s) = field(&[mon(0, ib("Hexa Spirit")), mon(1, DARK_MAGICIAN)]) else { return };
    assert_eq!(s.attack_of(1, DARK_MAGICIAN), Some(2500), "{}", s.context());
}

/// Zuijin of the Ice Barrier: "You can Tribute this card; Special Summon 1 Level 5 or higher "Ice Barrier" monster from your hand."
/// General Wayne (Level 5) comes from the hand.
#[test]
fn zuijin_tributes_for_a_level_5_ice_barrier_monster() {
    let [zuijin, wayne] = [ib("Zuijin"), ib("General Wayne")];
    let Some(mut s) = field(&[mon(0, zuijin), hand(0, wayne)]) else { return };
    s.run(&[Activate(zuijin)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", wayne), s.count(0, "grave", zuijin)), (1, 1), "{}", s.context());
}

/// Revealer of the Ice Barrier: "You can discard 1 card; Special Summon 1 "Ice Barrier" Tuner from your Deck". Hexa Spirit is the Tuner.
#[test]
fn revealer_summons_an_ice_barrier_tuner_from_the_deck() {
    let [revealer, hexa] = [ib("Revealer"), ib("Hexa Spirit")];
    let Some(mut s) = duel(&[hexa], [&[], &[]], &[mon(0, revealer), hand(0, FILLER)]) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run(&[Activate(revealer)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", hexa), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "the discard: {}", s.context());
}

/// General Wayne of the Ice Barrier: it comes out from the hand beside an Ice Barrier monster. "If this card is Normal or Special Summoned: You can add 1 "Ice Barrier" Spell/Trap from
/// your Deck to your hand." Freezing Chains comes to the hand.
#[test]
fn general_wayne_adds_an_ice_barrier_spell_or_trap() {
    let [wayne, chains, judge] = [ib("General Wayne"), ib("Freezing Chains"), card("Judge of the Ice Barrier")];
    let Some(mut s) = duel(&[chains], [&[], &[]], &[hand(0, wayne), mon(0, judge), mon(1, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(wayne), Chain(wayne)]).unwrap_or_else(|e| panic!("{e}"));
    clean(&s);
    assert_eq!(s.count(0, "hand", chains), 1, "{}", s.context());
}

/// Freezing Chains of the Ice Barrier: "When this card is activated: You can target 1 Level 4 or lower "Ice Barrier" monster in
/// your GY; Special Summon it."
#[test]
fn freezing_chains_revives_a_low_level_ice_barrier_monster() {
    let [chains, speaker] = [ib("Freezing Chains"), card("Speaker for the Ice Barriers")];
    let Some(mut s) = field(&[hand(0, chains), grave(0, speaker)]) else { return };
    s.run(&[Activate(chains)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", speaker), 1, "{}", s.context());
}

/// Winds Over the Ice Barrier: "Tribute any number of "Ice Barrier" monsters; Special Summon from your Deck that many Level 4 or
/// lower "Ice Barrier" monsters with different names from each other." One Tribute brings one monster.
#[test]
fn winds_over_the_ice_barrier_trades_a_tribute_for_a_deck_monster() {
    let [winds, judge, speaker] = [card("Winds Over the Ice Barrier"), card("Judge of the Ice Barrier"), card("Speaker for the Ice Barriers")];
    let Some(mut s) = duel(&[speaker], [&[], &[]], &[hand(0, winds), mon(0, judge)]) else { return };
    s.run(&[Activate(winds)]).unwrap_or_else(|e| panic!("{e}"));
    clean(&s);
    assert_eq!((s.count(0, "mzone", judge), s.count(0, "mzone", speaker)), (0, 1), "{}", s.context());
}

/// Mirror Mage of the Ice Barrier: "You can Tribute 1 other Effect Monster; Special Summon up to 3 "Ice Barrier Tokens" (Aqua/
/// WATER/Level 1/ATK 0/DEF 0), and if you do, increase this card's Level by that number". Three Tokens, Level 2 to 5.
#[test]
fn mirror_mage_makes_ice_barrier_tokens_and_grows() {
    let [mage, judge] = [ib("Mirror Mage"), card("Judge of the Ice Barrier")];
    let token = card("Ice Barrier Token");
    let Some(mut s) = field(&[mon(0, mage), mon(0, judge)]) else { return };
    s.prefer_most(true);
    s.declare_number(Some(3));
    s.run(&[Activate(mage)]).unwrap_or_else(|e| panic!("{e}"));
    clean(&s);
    assert_eq!(s.count(0, "mzone", token), 3, "{}", s.context());
    assert_eq!(s.level_of(0, mage), Some(5), "{}", s.context());
    assert_eq!(s.count(0, "grave", judge), 1, "{}", s.context());
}

/// Ice Barrier (Trap): "When an attack is declared involving your opponent's monster: Change that opponent's monster's ATK to
/// 0, negate its effects, also it cannot change its battle position." Dark Magician attacks in turn 2 and deals no damage.
#[test]
fn ice_barrier_takes_the_attackers_attack_away() {
    let barrier = card("Ice Barrier");
    let Some(mut s) = field(&[set(0, barrier), mon(0, FILLER), mon(1, DARK_MAGICIAN)]) else { return };
    s.run_both([&[ChainOnAttack(barrier)], &[EndTurn, Attack(DARK_MAGICIAN)]]).unwrap_or_else(|e| panic!("{e}"));
    clean(&s);
    assert_eq!(s.lp(0), 8000, "the attack was 0: {}", s.context());
    assert_eq!(s.count(0, "mzone", FILLER), 1, "{}", s.context());
}

/// Shrine of Mist Valley: "Once per turn, when a WIND monster(s) is destroyed by a card effect and sent to your Graveyard: You
/// can Special Summon 1 Level 3 or lower WIND monster from your hand or Deck." Dark Hole destroys Avian; the second Avian comes from the hand.
#[test]
fn shrine_of_mist_valley_summons_a_wind_monster_after_one_is_destroyed() {
    let shrine = card("Shrine of Mist Valley");
    let Some(mut s) = field(&[spell(0, shrine), mon(0, AVIAN), hand(0, AVIAN), hand(0, DARK_HOLE)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(DARK_HOLE), Chain(shrine)]).unwrap_or_else(|e| panic!("{e}"));
    clean(&s);
    assert_eq!((s.count(0, "mzone", AVIAN), s.count(0, "grave", AVIAN)), (1, 1), "{}", s.context());
}

/// Neo Flamvell Lady: "(Quick Effect): You can send 1 FIRE monster from your hand to the GY, then target 1 card in your
/// opponent's GY; banish that card."
#[test]
fn neo_flamvell_lady_banishes_a_card_in_the_opponents_graveyard() {
    let lady = card("Neo Flamvell Lady");
    let Some(mut s) = field(&[mon(0, lady), hand(0, BURSTINATRIX), grave(1, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(lady)]).unwrap_or_else(|e| panic!("{e}"));
    clean(&s);
    assert_eq!(s.count(1, "removed", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", BURSTINATRIX), 1, "{}", s.context());
}

/// X-Saber Bruno: "If this card is in your hand: You can banish 1 other EARTH monster from your hand, face-up field, or GY;
/// Special Summon this card." Warwolf is banished.
#[test]
fn x_saber_bruno_banishes_an_earth_monster_to_come_out() {
    let bruno = xs("Bruno");
    let Some(mut s) = field(&[hand(0, bruno), hand(0, WARWOLF)]) else { return };
    s.run(&[Activate(bruno)]).unwrap_or_else(|e| panic!("{e}"));
    clean(&s);
    assert_eq!((s.count(0, "mzone", bruno), s.count(0, "removed", WARWOLF)), (1, 1), "{}", s.context());
}

/// X-Saber Pellina: "If this card is Normal or Special Summoned: You can send it to the GY; Special Summon 2 "X-Saber" monsters
/// from your Deck, except "X-Saber Pellina", but destroy them during the End Phase."
#[test]
fn x_saber_pellina_calls_two_x_sabers_from_the_deck() {
    let [pellina, bruno] = [xs("Pellina"), xs("Bruno")];
    let boggart = card("XX-Saber Boggart Knight");
    let Some(mut s) = duel(&[bruno, boggart, boggart], [&[], &[]], &[hand(0, pellina)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(pellina), Chain(pellina)]).unwrap_or_else(|e| panic!("{e}"));
    clean(&s);
    assert_eq!(s.count(0, "grave", pellina), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", bruno) + s.count(0, "mzone", boggart), 2, "{}", s.context());
}

/// XX-Saber Boggart Knight: "When this card is Normal Summoned: You can Special Summon 1 Level 4 or lower "X-Saber" monster
/// from your hand." Pellina comes out.
#[test]
fn xx_saber_boggart_knight_summons_an_x_saber_from_the_hand() {
    let [boggart, pellina] = [card("XX-Saber Boggart Knight"), xs("Pellina")];
    let Some(mut s) = field(&[hand(0, boggart), hand(0, pellina)]) else { return };
    s.run(&[Summon(boggart), Chain(boggart)]).unwrap_or_else(|e| panic!("{e}"));
    clean(&s);
    assert_eq!(s.count(0, "mzone", pellina), 1, "{}", s.context());
}

/// XX-Saber Darksoul: "During the End Phase, if this card was sent from your side of the field to your Graveyard this turn:
/// You can add 1 "X-Saber" monster from your Deck to your hand." Dark Hole destroys it; Bruno is added in the End Phase.
#[test]
fn xx_saber_darksoul_adds_an_x_saber_in_the_end_phase() {
    let [darksoul, bruno] = [card("XX-Saber Darksoul"), xs("Bruno")];
    let Some(mut s) = duel(&[bruno], [&[], &[]], &[mon(0, darksoul), hand(0, DARK_HOLE)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(DARK_HOLE), EndTurn, Chain(darksoul)]).unwrap_or_else(|e| panic!("{e}"));
    clean(&s);
    assert_eq!(s.count(0, "hand", bruno), 1, "{}", s.context());
}

/// Gottoms' Second Call: "If you control an "X-Saber" Synchro Monster: You can target 2 "X-Saber" monsters in your Graveyard;
/// Special Summon both targets, ignoring their Summoning conditions, but change their ATK to 0, also destroy them during the
/// End Phase." Commander Souza is the Synchro Monster.
#[test]
fn gottoms_second_call_revives_two_x_sabers_with_no_attack() {
    let [call, souza, pellina, boggart] = [card("Gottoms' Second Call"), card("Commander Souza, Swordmaster"), xs("Pellina"), card("XX-Saber Boggart Knight")];
    let Some(mut s) = field(&[hand(0, call), mon(0, souza), grave(0, pellina), grave(0, boggart)]) else { return };
    keep_hands(&mut s);
    s.prefer_most(true);
    s.run(&[Activate(call)]).unwrap_or_else(|e| panic!("{e}"));
    clean(&s);
    assert_eq!((s.count(0, "mzone", pellina), s.count(0, "mzone", boggart)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, pellina), Some(0), "{}", s.context());
}

/// Commander Souza, Swordmaster: "Gains 200 ATK for each banished monster." Two banished monsters: 2500 + 400.
#[test]
fn commander_souza_grows_with_the_banished_monsters() {
    let souza = card("Commander Souza, Swordmaster");
    let Some(s) = field(&[mon(0, souza), banished(0, FILLER), banished(1, DARK_MAGICIAN)]) else { return };
    assert_eq!(s.attack_of(0, souza), Some(2900), "{}", s.context());
}

/// Judge of the Ice Barrier: "While you control another "Ice Barrier" monster, each time your opponent activates a card or
/// effect by paying LP, they lose 500 LP". Not testable without an LP-paying card of the opponent's: the monster only stands
/// as the enabler of the other tests.
#[test]
fn judge_of_the_ice_barrier_can_stand_beside_another_ice_barrier_monster() {
    let [judge, speaker] = [card("Judge of the Ice Barrier"), card("Speaker for the Ice Barriers")];
    let Some(s) = field(&[mon(0, judge), mon(0, speaker)]) else { return };
    assert_eq!((s.count(0, "mzone", judge), s.count(0, "mzone", speaker)), (1, 1), "{}", s.context());
}
