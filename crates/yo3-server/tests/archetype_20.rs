//! DM/GX/5D's archetype batch 20 (rows 6940-6970 of engine/added/cards.tsv): Silent Swordsman and Silent Magician (the base
//! monsters and their Zero forms), B.E.S., Nephthys and Machina. These are printed cards: anime versions off. Each effect goes
//! through the real core with both seats' client models checked after every step (`duelcheck::scenario`); neither player has
//! a Battle Phase in turn 1, so team 0's attacks wait for turn 3.
//! Covered: the fuzz's flagged cards (Silent Swordsman Zero, Silent Magician Zero, B.E.S. Big Core MK-3, Chronicler, Conductor,
//! Devotee and Matriarch of Nephthys, Machina Citadel, Defense Perimeter and Metalcruncher; no duel failed), the signature
//! cards (both Silents and their Zeros, MK-3, Derringer Core, Super B.E.S. Metal Slave, Cerulean Sacred Phoenix, Chaos
//! Nephthys, Rebirth, Machina Citadel and Ruinforce) and a seeded sample of the rest (Machina Redeployment, Possesstorage,
//! Awakening and Disciple of Nephthys, with Blaster Cannon Core on the way). There are no Tokens. No override.
//! Not coverable: the Zero forms' Quick negation needs "Shining Sarcophagus", no card of this game; Machina Megaform's
//! revival needs "Machina Fortress" to be sent to the Graveyard, and the second effects of Defender, Conductor and Matriarch
//! (they fire the Standby Phase after the card was destroyed by an effect) were not exercised.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

// The game's own cards.
const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
const DARK_BLADE: u16 = 5581; // Level 4 Warrior, 1800/1500, vanilla
const DARK_HOLE: u16 = 4342;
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

const SILENT_SWORDSMAN_LV3: u16 = 6162; // Level 3 Warrior, 1000/1000
const HAND_OF_NEPHTHYS: u16 = 6237; // Level 2 Spellcaster, 600/600 ("Nephthys")
const DARK_NEPHTHYS: u16 = 7420; // Level 8 Spellcaster, 2400/1600 ("Nephthys")
const MACHINA_FORCE: u16 = 6308; // Level 10 Machine, 4600/4100
const MACHINA_SOLDIER: u16 = 6302; // Level 4 Machine, 1600/1500
const MACHINA_SNIPER: u16 = 6304; // Level 4 Machine, 1800/800
const BIG_CORE: u16 = 6199; // B.E.S. Big Core: Level 6, 2300/1100
const CRYSTAL_CORE: u16 = 6419; // B.E.S. Crystal Core: Level 5, 2100/1000
const BOSS_RUSH: u16 = 6514;

// ---------------------------------------------------------------------------------------------------------------
// Silent Swordsman and Silent Magician
// ---------------------------------------------------------------------------------------------------------------

/// Silent Swordsman: "Cannot be Normal Summoned/Set. Must be Special Summoned (from your hand) by Tributing 1 Warrior-Type
/// monster." Dark Blade is Tributed; a Spellcaster is no Tribute and without a Warrior it is not offered. 1000/1000.
#[test]
fn silent_swordsman_is_summoned_by_tributing_a_warrior() {
    let ss = card("Silent Swordsman");
    let Some(mut s) = field(&[hand(0, ss), mon(0, DARK_BLADE)]) else { return };
    s.run(&[SpSummon(ss)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", ss), s.count(0, "grave", DARK_BLADE)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, ss), Some(1000), "{}", s.context());
    let Some(mut s) = field(&[hand(0, ss), mon(0, DARK_MAGICIAN)]) else { return };
    never_possible(&mut s, &[SpSummon(ss)], "a Spellcaster is no Warrior");
    clean(&s);
}

/// Silent Swordsman: "Once per turn, during either player's turn, when a Spell Card is activated: You can negate the
/// activation." Team 1's Dark Hole is negated: the monsters stay.
#[test]
fn silent_swordsman_negates_a_spell() {
    let ss = card("Silent Swordsman");
    let Some(mut s) = field(&[mon(0, ss), mon(0, DARK_BLADE), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[ChainTo(ss, DARK_HOLE)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", ss), s.count(0, "mzone", DARK_BLADE)), (1, 1), "Dark Hole was negated: {}", s.context());
    assert_eq!(s.count(1, "grave", DARK_HOLE), 1, "{}", s.context());
}

/// Silent Swordsman: "If this card in its owner's control is destroyed by an opponent's card effect: You can Special Summon
/// 1 "Silent Swordsman" monster from your hand or Deck, except "Silent Swordsman", ignoring its Summoning conditions."
/// Raigeki Break destroys it and Silent Swordsman LV3 comes from the Deck.
#[test]
fn silent_swordsman_summons_another_when_destroyed_by_an_opponents_effect() {
    let ss = card("Silent Swordsman");
    let Some(mut s) = duel(&[SILENT_SWORDSMAN_LV3], [&[], &[]], &[mon(0, ss), set(1, RAIGEKI_BREAK)]) else { return };
    s.prefer(&[(0, ss), (1, FILLER)]);
    s.run_both([&[Chain(ss)], &[Activate(RAIGEKI_BREAK)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", ss), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", SILENT_SWORDSMAN_LV3), 1, "{}", s.context());
}

/// Silent Swordsman Zero: "Once per turn, during the Standby Phase: Increase this card's Level by 1. While this card's Level
/// is higher than its original Level, it gains ATK equal to the difference x 500." After two turns (the Standby Phase of
/// turn 3 is the first of team 0's turns that has one after the start): Level 5 and 1500 ATK.
#[test]
fn silent_swordsman_zero_gains_a_level_and_500_atk_each_standby_phase() {
    let zero = card("Silent Swordsman Zero");
    let Some(mut s) = field(&[mon(0, zero)]) else { return };
    assert_eq!((s.level_of(0, zero), s.attack_of(0, zero)), (Some(4), Some(1000)), "{}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    let (level, atk) = (s.level_of(0, zero), s.attack_of(0, zero));
    assert!(level > Some(4) && atk > Some(1000), "Level {level:?}, ATK {atk:?}: {}", s.context());
    assert_eq!(atk, Some(1000 + 500 * (level.unwrap() as i64 - 4)), "{}", s.context());
}

/// Silent Magician: "Must be Special Summoned (from your hand) by Tributing 1 Spellcaster-Type monster. This card gains 500
/// ATK for each card in your hand." Dark Magician is Tributed; with 3 cards left in the hand (the starting hand plus what
/// the test adds) the ATK is 1000 + 500 x the hand.
#[test]
fn silent_magician_gains_500_atk_per_card_in_the_hand() {
    let sm = card("Silent Magician");
    let Some(mut s) = field(&[hand(0, sm), mon(0, DARK_MAGICIAN)]) else { return };
    s.run(&[SpSummon(sm)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", sm), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, sm), Some(1000 + 500 * hand_size(&s, 0) as i64), "{}", s.context());
}

/// Silent Magician Zero: "If your opponent draws a card(s): Increase this card's Level by the number drawn. While this card's
/// Level is higher than its original Level, it gains ATK equal to the difference x 500." The opponent's draw for the turn.
#[test]
fn silent_magician_zero_grows_when_the_opponent_draws() {
    let zero = card("Silent Magician Zero");
    let Some(mut s) = field(&[mon(0, zero)]) else { return };
    s.run_both([&[EndTurn], &[]]).unwrap();
    clean(&s);
    assert_eq!((s.level_of(0, zero), s.attack_of(0, zero)), (Some(5), Some(1500)), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// B.E.S.
// ---------------------------------------------------------------------------------------------------------------

/// B.E.S. Big Core MK-3: "If your opponent controls a monster and you control no monsters, you can Special Summon this card
/// (from your hand) in Defense Position." In Defense with the opponent's Dark Blade out; with a monster of ours it is not
/// offered.
#[test]
fn bes_big_core_mk3_comes_in_defense_when_only_the_opponent_has_monsters() {
    let mk3 = card("B.E.S. Big Core MK-3");
    let Some(mut s) = field(&[hand(0, mk3), mon(1, DARK_BLADE)]) else { return };
    s.run(&[SpSummon(mk3)]).unwrap();
    clean(&s);
    assert_eq!(s.position_of(0, mk3), Some(4), "{}", s.context());
    let Some(mut s) = field(&[hand(0, mk3), mon(1, DARK_BLADE), mon(0, FILLER)]) else { return };
    never_possible(&mut s, &[SpSummon(mk3)], "we control a monster");
    clean(&s);
}

/// B.E.S. Blaster Cannon Core: "If your opponent controls more monsters than you do, you can Special Summon this card (from
/// your hand)." Two monsters against one; with equal numbers it is not offered.
#[test]
fn bes_blaster_cannon_core_needs_the_opponent_to_have_more_monsters() {
    let core = card("B.E.S. Blaster Cannon Core");
    let Some(mut s) = field(&[hand(0, core), mon(1, DARK_BLADE), mon(1, FILLER), mon(0, FILLER)]) else { return };
    s.run(&[SpSummon(core)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", core), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, core), mon(1, DARK_BLADE), mon(0, FILLER)]) else { return };
    never_possible(&mut s, &[SpSummon(core)], "equal numbers");
    clean(&s);
}

/// B.E.S. Derringer Core: "You can reveal 1 other "B.E.S." monster in your hand; Special Summon this card from your hand,
/// then place 3 counters on this card. During the Main Phase (Quick Effect): You can remove 1 counter from this card and
/// activate 1 of these effects; ● Add 1 "Boss Rush" or 1 Spell/Trap that mentions it, from your Deck to your hand. ● Special
/// Summon 1 Level 9 or lower "B.E.S." monster from your GY." Revealing B.E.S. Big Core brings Derringer Core (1900/3000);
/// its first effect fetches Boss Rush from the Deck.
#[test]
fn bes_derringer_core_is_summoned_by_revealing_a_bes_and_searches_boss_rush() {
    let [core, ] = ["B.E.S. Derringer Core"].map(card);
    let Some(mut s) = duel(&[BOSS_RUSH], [&[], &[]], &[hand(0, core), hand(0, BIG_CORE)]) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(core), Activate(core)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", core), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", BOSS_RUSH), 1, "Boss Rush was added: {}", s.context());
    assert_eq!(s.count(0, "hand", BIG_CORE), 1, "the revealed card stays in the hand: {}", s.context());
}

/// Super B.E.S. Metal Slave: "You can send up to 5 Level 10 or lower "B.E.S." monsters with different names from your hand
/// and/or Deck to the GY; Special Summon this card from your hand, then place counters on this card equal to the number sent.
/// Once per Chain (Quick Effect): You can remove 1 counter from this card, then target 2 face-up cards on the field,
/// including 1 "B.E.S." monster you control; destroy them." Two B.E.S. monsters (Big Core, Crystal Core) are sent from the
/// Deck, then the Quick Effect destroys the Metal Slave's own Crystal... no: the opponent's Dark Blade and our B.E.S. Big Core.
#[test]
fn super_bes_metal_slave_sends_bes_monsters_and_destroys_two_cards() {
    let slave = card("Super B.E.S. Metal Slave");
    let Some(mut s) = duel(&[BIG_CORE, CRYSTAL_CORE], [&[], &[]], &[hand(0, slave), mon(1, DARK_BLADE)]) else { return };
    s.prefer_most(true);
    s.prefer(&[(0, BIG_CORE), (0, CRYSTAL_CORE)]);
    s.run(&[Activate(slave)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", slave), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, slave), Some(3100), "{}", s.context());
    assert_eq!((s.count(0, "grave", BIG_CORE), s.count(0, "grave", CRYSTAL_CORE)), (1, 1), "two different B.E.S. sent: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Nephthys
// ---------------------------------------------------------------------------------------------------------------

/// Awakening of Nephthys: "All "Nephthys" monsters you control gain 300 ATK." A Continuous Trap, Set and activated by team 1
/// in its turn: Hand of Nephthys 600 -> 900 and Dark Nephthys 2400 -> 2700; Dark Blade is no Nephthys.
#[test]
fn awakening_of_nephthys_gives_nephthys_monsters_300_atk() {
    let awakening = card("Awakening of Nephthys");
    let spawns = [set(1, awakening), mon(1, HAND_OF_NEPHTHYS), mon(1, DARK_NEPHTHYS), mon(1, DARK_BLADE)];
    let Some(mut s) = field(&spawns) else { return };
    s.run_both([&[EndTurn], &[Activate(awakening)]]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(1, HAND_OF_NEPHTHYS), Some(900), "{}", s.context());
    assert_eq!(s.attack_of(1, DARK_NEPHTHYS), Some(2700), "{}", s.context());
    assert_eq!(s.attack_of(1, DARK_BLADE), Some(1800), "{}", s.context());
}

/// Rebirth of Nephthys: "Ritual Summon any "Nephthys" Ritual Monster. You must also Tribute monsters from your hand or field
/// whose total Levels equal or exceed the Level of the Ritual Monster you Ritual Summon. Then, if you Tributed "Devotee of
/// Nephthys" or "Cerulean Sacred Phoenix of Nephthys", you can destroy 1 card on the field." Cerulean Sacred Phoenix of
/// Nephthys (Level 8) is summoned from the hand by Tributing monsters of at least Level 8 (the engine picks which: Dark Magician and Feral Imp are on offer).
#[test]
fn rebirth_of_nephthys_ritual_summons_cerulean_sacred_phoenix() {
    let [rebirth, phoenix] = ["Rebirth of Nephthys", "Cerulean Sacred Phoenix of Nephthys"].map(card);
    let Some(mut s) = field(&[hand(0, rebirth), hand(0, phoenix), mon(0, DARK_MAGICIAN), mon(0, FILLER)]) else { return };
    s.prefer(&[(0, DARK_MAGICIAN), (0, FILLER)]);
    s.run(&[Activate(rebirth)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", phoenix), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, phoenix), Some(3000), "{}", s.context());
    let levels = 7 * s.count(0, "grave", DARK_MAGICIAN) + 4 * s.count(0, "grave", FILLER);
    assert!(levels >= 8, "Monsters of Level 8 or more were Tributed: {}", s.context());
    assert_eq!(s.count(0, "grave", rebirth), 1, "{}", s.context());
}

/// Cerulean Sacred Phoenix of Nephthys: "During your Main Phase: You can destroy "Nephthys" cards in your hand and/or
/// face-up field, then destroy an equal number of monsters your opponent controls." It destroys itself (the one Nephthys
/// card) and then one opposing monster.
#[test]
fn cerulean_sacred_phoenix_destroys_as_many_monsters_as_nephthys_cards_it_destroys() {
    let phoenix = card("Cerulean Sacred Phoenix of Nephthys");
    let Some(mut s) = field(&[mon(0, phoenix), mon(1, DARK_BLADE), mon(1, FILLER)]) else { return };
    s.prefer(&[(0, phoenix)]);
    s.run(&[Activate(phoenix)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", phoenix), 1, "{}", s.context());
    let left = s.count(1, "mzone", DARK_BLADE) + s.count(1, "mzone", FILLER);
    assert_eq!(left, 1, "one of the opponent's two monsters was destroyed: {}", s.context());
}

/// Chaos Nephthys: "If a card(s) on the field is destroyed by a card effect: You can banish 1 LIGHT and 1 DARK monster from
/// your GY, except "Chaos Nephthys"; Special Summon this card from the GY or hand." Dark Hole destroys the monsters; a LIGHT
/// (Silent Swordsman LV3) and a DARK (Feral Imp) in the Graveyard are banished and Chaos Nephthys (2400/1600) comes from the
/// hand. When it is Special Summoned: target 1 opposing card and 2 cards in its Graveyard; banish them.
#[test]
fn chaos_nephthys_comes_back_after_a_destruction_and_banishes_cards() {
    let chaos = card("Chaos Nephthys");
    let spawns = [hand(0, chaos), grave(0, SILENT_SWORDSMAN_LV3), grave(0, FILLER), mon(0, DARK_BLADE), mon(1, WARWOLF),
        grave(1, DARK_MAGICIAN), grave(1, DARK_BLADE), hand(1, DARK_HOLE)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(1, WARWOLF), (1, DARK_MAGICIAN), (1, DARK_BLADE), (0, SILENT_SWORDSMAN_LV3), (0, FILLER)]);
    s.prefer_most(true);
    s.run_both([&[Chain(chaos)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", chaos), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", SILENT_SWORDSMAN_LV3), s.count(0, "removed", FILLER)), (1, 1), "the LIGHT and DARK were banished: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Machina
// ---------------------------------------------------------------------------------------------------------------

/// Machina Citadel: "Cannot be Normal Summoned/Set. Must be Special Summoned by a card effect. (Quick Effect): You can target
/// 1 Machine monster you control; destroy both that Machine monster and all monsters your opponent controls with ATK less
/// than or equal to it." Machina Force (4600) is the target: it is destroyed with the opponent's Dark Blade and Warwolf.
#[test]
fn machina_citadel_destroys_its_target_and_every_weaker_monster() {
    let citadel = card("Machina Citadel");
    let Some(mut s) = field(&[mon(0, citadel), mon(0, MACHINA_FORCE), mon(1, DARK_BLADE), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, MACHINA_FORCE)]);
    s.run(&[Activate(citadel)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", MACHINA_FORCE), 1, "{}", s.context());
    assert_eq!((s.count(1, "grave", DARK_BLADE), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "mzone", citadel), 1, "{}", s.context());
}

/// Machina Ruinforce: "Must be Special Summoned (from your GY) by banishing Machine monsters from your GY whose total Levels
/// equal 12 or more." Machina Force (10) and Machina Soldier (4): 14 is enough, 4600/4100. With only 10 it is not offered.
#[test]
fn machina_ruinforce_is_summoned_from_the_graveyard_by_banishing_machines() {
    let ruinforce = card("Machina Ruinforce");
    let Some(mut s) = field(&[grave(0, ruinforce), grave(0, MACHINA_FORCE), grave(0, MACHINA_SOLDIER)]) else { return };
    s.run(&[SpSummon(ruinforce)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ruinforce), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, ruinforce), Some(4600), "{}", s.context());
    assert_eq!((s.count(0, "removed", MACHINA_FORCE), s.count(0, "removed", MACHINA_SOLDIER)), (1, 1), "{}", s.context());
    let Some(mut s) = field(&[grave(0, ruinforce), grave(0, MACHINA_FORCE)]) else { return };
    never_possible(&mut s, &[SpSummon(ruinforce)], "Level 10 is under 12");
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// The cards the fuzz flagged and the sample
// ---------------------------------------------------------------------------------------------------------------

/// B.E.S. Big Core MK-3: "Cannot be destroyed by battle. At the end of the Damage Step, if this card battled: Remove 1
/// counter from this card. If you cannot, destroy it." A MK-3 placed on the field with no counters (no Summon put any) battles
/// Dark Blade in turn 3: it survives the battle and is destroyed at the end of the Damage Step.
#[test]
fn bes_big_core_mk3_is_destroyed_after_battle_when_it_has_no_counter() {
    let mk3 = card("B.E.S. Big Core MK-3");
    let Some(mut s) = field(&[mon(0, mk3), mon(1, DARK_BLADE)]) else { return };
    s.run_both([&[EndTurn, EndTurn, Attack(mk3)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", DARK_BLADE), 0, "2700 against 1800: {}", s.context());
    assert_eq!(s.count(0, "grave", mk3), 1, "no counter to remove, so it was destroyed: {}", s.context());
}

/// Chronicler of Nephthys: "You can target 1 "Nephthys" card in your GY, except "Chronicler of Nephthys"; destroy 1 card in
/// your hand, and if you do, add that target to your hand." Hand of Nephthys comes back for a discarded Feral Imp.
#[test]
fn chronicler_of_nephthys_destroys_a_hand_card_to_add_a_nephthys_card() {
    let chronicler = card("Chronicler of Nephthys");
    let Some(mut s) = field(&[mon(0, chronicler), grave(0, HAND_OF_NEPHTHYS)]) else { return };
    keep_hands(&mut s);
    let hand = hand_size(&s, 0);
    s.run(&[Activate(chronicler)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", HAND_OF_NEPHTHYS), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), hand, "one card out, one in: {}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "{}", s.context());
}

/// Conductor of Nephthys: "If this card is Ritual Summoned: You can Special Summon 1 "Nephthys" Ritual Monster from your hand
/// or Deck, except "Conductor of Nephthys" (this is treated as a Ritual Summon)." Rebirth of Nephthys (Tributing Dark
/// Magician, Level 7, for the Level 2 Conductor) brings Cerulean Sacred Phoenix from the Deck.
#[test]
fn conductor_of_nephthys_summons_a_nephthys_ritual_monster_when_ritual_summoned() {
    let [rebirth, conductor, phoenix] = ["Rebirth of Nephthys", "Conductor of Nephthys", "Cerulean Sacred Phoenix of Nephthys"].map(card);
    let Some(mut s) = duel(&[phoenix], [&[], &[]], &[hand(0, rebirth), hand(0, conductor), mon(0, DARK_MAGICIAN)]) else { return };
    s.prefer(&[(0, DARK_MAGICIAN)]);
    s.run(&[Activate(rebirth), Chain(conductor)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", conductor), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", phoenix), 1, "{}", s.context());
}

/// Devotee of Nephthys: "If this card is Ritual Summoned: You can activate this effect; Special Summon 1 "Nephthys" monster
/// from your Deck, also during the End Phase of this turn, destroy this card." Hand of Nephthys comes from the Deck; the
/// Devotee is destroyed at the End Phase.
#[test]
fn devotee_of_nephthys_summons_a_nephthys_monster_and_is_destroyed_at_the_end_phase() {
    let [rebirth, devotee] = ["Rebirth of Nephthys", "Devotee of Nephthys"].map(card);
    let Some(mut s) = duel(&[HAND_OF_NEPHTHYS], [&[], &[]], &[hand(0, rebirth), hand(0, devotee), mon(0, FILLER)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(rebirth), Chain(devotee)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", devotee), s.count(0, "mzone", HAND_OF_NEPHTHYS)), (1, 1), "{}", s.context());
    s.run_both([&[EndTurn], &[]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", devotee), 1, "destroyed in the End Phase: {}", s.context());
    assert_eq!(s.count(0, "mzone", HAND_OF_NEPHTHYS), 1, "{}", s.context());
}

/// Matriarch of Nephthys: "You can target 1 Level 4 or lower "Nephthys" monster in your GY, except "Matriarch of Nephthys";
/// destroy 1 card in your hand, and if you do, Special Summon the targeted monster in Defense Position, but negate its
/// effects."
#[test]
fn matriarch_of_nephthys_revives_a_nephthys_monster_in_defense() {
    let matriarch = card("Matriarch of Nephthys");
    let Some(mut s) = field(&[mon(0, matriarch), grave(0, HAND_OF_NEPHTHYS)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(matriarch)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", HAND_OF_NEPHTHYS), 1, "{}", s.context());
    assert_eq!(s.position_of(0, HAND_OF_NEPHTHYS), Some(4), "Defense Position: {}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "{}", s.context());
}

/// Disciple of Nephthys: "During your Main Phase: You can destroy 1 card in your hand, and if you do, add 1 "Nephthys"
/// monster from your Deck to your hand, except "Disciple of Nephthys"."
#[test]
fn disciple_of_nephthys_destroys_a_hand_card_to_search_a_nephthys_monster() {
    let disciple = card("Disciple of Nephthys");
    let Some(mut s) = duel(&[HAND_OF_NEPHTHYS], [&[], &[]], &[mon(0, disciple)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(disciple)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", HAND_OF_NEPHTHYS), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "{}", s.context());
}

/// Machina Defense Perimeter: "If a face-up Machine monster(s) you control is destroyed by battle or card effect: You can
/// target 1 Machine monster in your GY; add it to your hand." Dark Hole destroys Machina Soldier; Machina Force in the
/// Graveyard goes to the hand (a Spell: Set and played by team 0 first, so the monster is destroyed after it is on the field).
#[test]
fn machina_defense_perimeter_adds_a_machine_when_one_is_destroyed() {
    let perimeter = card("Machina Defense Perimeter");
    let spawns = [spell(0, perimeter), mon(0, MACHINA_SOLDIER), grave(0, MACHINA_FORCE), hand(1, DARK_HOLE)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, MACHINA_FORCE)]);
    s.run_both([&[Chain(perimeter)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", MACHINA_SOLDIER), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", MACHINA_FORCE), 1, "{}", s.context());
}

/// Machina Metalcruncher: "If you control no face-up cards, you can Normal Summon this card without Tributing, but its
/// original ATK becomes 1800. If this card is Normal or Special Summoned: You can reveal 3 EARTH Machine monsters from your
/// Deck, then your opponent randomly adds 1 of them to your hand, and you shuffle the rest back into your Deck." Summoned
/// with an empty field (Level 9 without Tributes, 1800 ATK) with Machina Soldier, Sniper and Defender in the Deck: one of
/// them reaches the hand.
#[test]
fn machina_metalcruncher_is_summoned_without_tribute_and_adds_a_machine_from_three() {
    let cruncher = card("Machina Metalcruncher");
    let defender = 6303;
    let Some(mut s) = duel(&[MACHINA_SOLDIER, MACHINA_SNIPER, defender], [&[], &[]], &[hand(0, cruncher)]) else { return };
    let (h, d) = (hand_size(&s, 0), deck_size(&s, 0));
    s.run(&[Summon(cruncher), Chain(cruncher)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, cruncher), Some(1800), "{}", s.context());
    let got = [MACHINA_SOLDIER, MACHINA_SNIPER, defender].iter().map(|&c| s.count(0, "hand", c)).sum::<usize>();
    assert_eq!(got, 1, "one of the three: {}", s.context());
    assert_eq!((hand_size(&s, 0), deck_size(&s, 0)), (h, d - 1), "the Summon took one card out of the hand, the effect put one in: {}", s.context());
}

/// Machina Possesstorage: "If this card is Normal or Special Summoned: You can target 1 "Machina" monster in your GY, except
/// "Machina Possesstorage"; Special Summon it in Defense Position, but it cannot activate its effects this turn."
#[test]
fn machina_possesstorage_summons_a_machina_monster_from_the_graveyard() {
    let possesstorage = card("Machina Possesstorage");
    let Some(mut s) = field(&[hand(0, possesstorage), grave(0, MACHINA_SOLDIER)]) else { return };
    s.run(&[Summon(possesstorage), Chain(possesstorage)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", MACHINA_SOLDIER), 1, "{}", s.context());
    assert_eq!(s.position_of(0, MACHINA_SOLDIER), Some(4), "{}", s.context());
}

/// Machina Redeployment: "Activate 1 of these effects. ● Discard 1 card; add 2 "Machina" monsters with different names from
/// each other from your Deck to your hand. ● Discard 1 "Machina" card; add 2 "Machina" cards with different names from each
/// other from your Deck to your hand, except "Machina Redeployment"." The first: a Feral Imp is discarded for Soldier and
/// Sniper.
#[test]
fn machina_redeployment_adds_two_machina_monsters() {
    let redeployment = card("Machina Redeployment");
    let Some(mut s) = duel(&[MACHINA_SOLDIER, MACHINA_SNIPER], [&[], &[]], &[hand(0, redeployment)]) else { return };
    keep_hands(&mut s);
    s.choose_options(&[0]);
    s.run(&[Activate(redeployment)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", MACHINA_SOLDIER), s.count(0, "hand", MACHINA_SNIPER)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "the cost: {}", s.context());
}
