//! Batch 25 (rows 7105-7137): the Crystal Beast support (Aegis, Boon, Brilliance, Miracle, Rainbow Overdragon and Dragon...),
//! Volcanic, Scrap and the Bamboo Swords: the newer printed cards of the DM/GX/5D's archetypes. Covered: every card the fuzz
//! flagged except the ones listed below, the Crystal Beast Token (through Crystal Aegis) and a share of the rest. Each test
//! checks what the card's text does. No override was needed.
//!
//! Traps are Set for team 1 and activated in its turn 2 (a Continuous Trap's quick effect needs the Trap activated first:
//! `Chain` on its card would take the Activate). A `Chain(card)` for a card with two optional effects takes the first one
//! offered.
//!
//! Not covered: Crystal Conclave (two optional effects on one card: the harness can't choose the trigger), Ultimate Crystal
//! Magic and Ultimate Crystal Rainbow Dragon Overdrive (seven different Crystal Beasts and an "Ultimate Crystal" Special
//! Summoned during the Duel), Blaze Cannon (it needs "The Winged Dragon of Ra"), Scrap Warrior (the Synchro Summon), Scrap
//! Garage and Crystal Beast Rainbow Dragon's Spell & Trap Zone effects, Burning Bamboo Sword's skipped Main Phase, Original
//! Bamboo Sword's direct-attack destruction, Scrap Raptor, Scrap Mind Reader and Scrap Synchron.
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

const RUBY: &str = "Crystal Beast Ruby Carbuncle"; // Level 3 LIGHT Beast, 300/300: destroyed, it goes to the Spell & Trap Zone
const SAPPHIRE: &str = "Crystal Beast Sapphire Pegasus"; // Level 4 LIGHT Beast, 1800/1200

/// Crystal Aegis: "Target 1 "Crystal Beast" Monster Card you control; destroy it, then Special Summon 1 "Crystal Beast Token"
/// with the destroyed monster's original Type, Attribute, Level, and ATK/DEF." Ruby Carbuncle is destroyed (and placed in the
/// Spell & Trap Zone) and the Token has its 300/300 and Level 3.
#[test]
fn crystal_aegis_replaces_a_crystal_beast_with_a_token() {
    let [aegis, ruby, token] = ["Crystal Aegis", RUBY, "Crystal Beast Token"].map(card);
    let Some(mut s) = field(&[hand(0, aegis), mon(0, ruby)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(aegis)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", ruby), s.count(0, "szone", ruby)), (0, 1), "{}", s.context());
    assert_eq!(s.count(0, "mzone", token), 1, "{}", s.context());
    let t = s.monster(0, token).unwrap();
    assert_eq!((t["attack"].as_i64(), t["defense"].as_i64(), t["level"].as_i64()), (Some(300), Some(300), Some(3)), "{t}");
}

/// Crystal Boon (a Trap, Set for the opponent's turn 2): "Special Summon up to 2 "Crystal Beast" Monster Cards from your
/// Spell & Trap Zone, and if you do, gain LP equal to their combined original ATK." Team 0's Dark Hole destroys Ruby
/// Carbuncle and Sapphire Pegasus, which go to the Spell & Trap Zone; the Trap brings them back for 300 + 1800.
#[test]
fn crystal_boon_summons_crystal_beasts_from_the_spell_and_trap_zone() {
    let [boon, ruby, sapphire] = ["Crystal Boon", RUBY, SAPPHIRE].map(card);
    let Some(mut s) = field(&[hand(0, DARK_HOLE), mon(1, ruby), mon(1, sapphire), set(1, boon)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(1, ruby), (1, sapphire), (0, FILLER), (1, FILLER)]);
    s.prefer_most(true);
    s.run_both([&[Activate(DARK_HOLE), EndTurn], &[Activate(boon)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "mzone", ruby), s.count(1, "mzone", sapphire)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(1, sapphire), Some(1800), "{}", s.context());
    assert_eq!(s.lp(1), 8000 + 300 + 1800, "{}", s.context());
}

/// Crystal Brilliance (a Trap): "Each "Crystal Beast" monster you control gains ATK equal to its original DEF." Sapphire
/// Pegasus: 1800 + 1200.
#[test]
fn crystal_brilliance_adds_the_original_defense_to_the_attack() {
    let [brilliance, sapphire] = ["Crystal Brilliance", SAPPHIRE].map(card);
    let Some(mut s) = field(&[set(1, brilliance), mon(1, sapphire)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn], &[Activate(brilliance)]]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(1, sapphire), Some(3000), "{}", s.context());
}

/// Crystal Miracle (a Trap): "When a Spell/Trap Card, or monster effect, is activated: Destroy 1 "Crystal Beast" card you
/// control, and if you do, negate that activation, and if you do that, destroy that card." The opponent's Dark Hole is negated:
/// Ruby Carbuncle is destroyed instead, Dark Magician stays.
#[test]
fn crystal_miracle_destroys_a_crystal_beast_to_negate_a_card() {
    let [miracle, ruby] = ["Crystal Miracle", RUBY].map(card);
    let Some(mut s) = field(&[hand(0, miracle), mon(0, ruby), mon(0, DARK_MAGICIAN), hand(1, DARK_HOLE)]) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run_both([&[SetSpell(miracle), EndTurn, Chain(miracle)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "Dark Hole was negated: {}", s.context());
    assert_eq!(s.count(0, "mzone", ruby), 0, "{}", s.context());
}

/// Rainbow Overdragon: "Once per turn: You can banish 1 "Crystal Beast" monster from your GY; this card gains ATK equal to the
/// banished monster's, until the end of this turn." Sapphire Pegasus (1800) in the Graveyard: 4000 + 1800.
#[test]
fn rainbow_overdragon_gains_the_attack_of_a_banished_crystal_beast() {
    let [overdragon, sapphire] = ["Rainbow Overdragon", SAPPHIRE].map(card);
    let Some(mut s) = field(&[mon(0, overdragon), grave(0, sapphire)]) else { return };
    s.run(&[Activate(overdragon)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", sapphire), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, overdragon), Some(5800), "{}", s.context());
}

/// Crystal Beast Rainbow Dragon: "When an attack is declared involving a "Crystal Beast" monster: You can Special Summon this
/// card from your hand." Sapphire Pegasus attacks in turn 3.
#[test]
fn crystal_beast_rainbow_dragon_joins_when_a_crystal_beast_attacks() {
    let [rainbow, sapphire] = ["Crystal Beast Rainbow Dragon", SAPPHIRE].map(card);
    let Some(mut s) = field(&[hand(0, rainbow), mon(0, sapphire), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, EndTurn, Attack(sapphire), Chain(rainbow)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", rainbow), 1, "{}", s.context());
}

/// Awakening of the Crystal Ultimates: "If you control an "Ultimate Crystal" monster, you can activate 1 or 2 of these effects
/// in sequence, instead (and do not have to reveal a monster). ... Special Summon 1 "Crystal Beast" Monster Card from your
/// hand, Deck, GY, or Spell & Trap Zone." Rainbow Overdragon (treated as an "Ultimate Crystal" card) is on the field; Ruby
/// Carbuncle comes from the Deck.
#[test]
fn awakening_of_the_crystal_ultimates_summons_a_crystal_beast() {
    let [awakening, overdragon, ruby] = ["Awakening of the Crystal Ultimates", "Rainbow Overdragon", RUBY].map(card);
    let Some(mut s) = duel(&[ruby], [&[], &[]], &[hand(0, awakening), mon(0, overdragon)]) else { return };
    keep_hands(&mut s);
    s.choose_options(&[1]);
    s.run(&[Activate(awakening)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ruby), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Volcanic
// ---------------------------------------------------------------------------------------------------------------

/// Volcanic Blaze Accelerator: "Once per turn, during your Main Phase: You can Special Summon 1 "Volcanic" monster from your
/// hand." Volcanic Trooper comes from the hand.
#[test]
fn volcanic_blaze_accelerator_summons_a_volcanic_monster_from_the_hand() {
    let [accelerator, trooper] = ["Volcanic Blaze Accelerator", "Volcanic Trooper"].map(card);
    let Some(mut s) = field(&[spell(0, accelerator), hand(0, trooper)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(accelerator)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", trooper), 1, "{}", s.context());
}

/// Volcanic Blaze Accelerator: "Once per turn: You can target 1 face-up monster your opponent controls; send 1 Level 1 Pyro
/// monster from your Deck to the GY, and if you do, destroy that monster." Volcanic Rimfire (Level 1 Pyro) goes from the Deck;
/// Dark Magician is destroyed.
#[test]
fn volcanic_blaze_accelerator_destroys_a_monster_for_a_level_1_pyro() {
    let [accelerator, rimfire] = ["Volcanic Blaze Accelerator", "Volcanic Rimfire"].map(card);
    let Some(mut s) = duel(&[rimfire], [&[], &[]], &[spell(0, accelerator), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(accelerator)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", rimfire), 1, "{}", s.context());
}

/// Blaze Accelerator Reload: "During the Main Phase: You can send 1 "Volcanic" card from your hand to the GY, and if you do,
/// draw 1 card."
#[test]
fn blaze_accelerator_reload_discards_a_volcanic_card_to_draw() {
    let [reload, rimfire] = ["Blaze Accelerator Reload", "Volcanic Rimfire"].map(card);
    let Some(mut s) = field(&[spell(0, reload), hand(0, rimfire)]) else { return };
    keep_hands(&mut s);
    let before = hand_size(&s, 0);
    s.run(&[Activate(reload)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", rimfire), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), before, "sent 1, drew 1: {}", s.context());
}

/// Volcanic Inferno (a Continuous Trap: Set, then activated in turn 2): "When your opponent activates a monster effect on the
/// field: You can banish 1 Pyro monster from your GY; inflict 500 damage to your opponent, then, if you banished a "Volcanic"
/// monster to activate this effect, you can negate that effect." The opponent's Marauding Captain is Summoned in turn 3 and its
/// effect is answered with Volcanic Rimfire: 500 damage.
#[test]
fn volcanic_inferno_burns_the_opponent_when_a_monster_effect_is_activated() {
    let [inferno, rimfire, captain] = ["Volcanic Inferno", "Volcanic Rimfire", "Marauding Captain"].map(card);
    let Some(mut s) = field(&[set(1, inferno), grave(1, rimfire), hand(0, captain)]) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn, Summon(captain)], &[Activate(inferno), EndTurn, Chain(inferno)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "removed", rimfire), 1, "{}", s.context());
    assert_eq!(s.lp(0), 7500, "{}", s.context());
}

/// Volcanic Emperor: "Must be Special Summoned (from your hand or GY) by banishing 3 Pyro monsters or 1 "Blaze Accelerator"
/// card from your face-up field and/or GY. When Summoned this way: You can inflict 500 damage to your opponent for each banished
/// Pyro monster." Three Rimfires are banished, 1500 damage.
#[test]
fn volcanic_emperor_banishes_three_pyro_monsters_and_burns() {
    let [emperor, rimfire] = ["Volcanic Emperor", "Volcanic Rimfire"].map(card);
    let Some(mut s) = field(&[hand(0, emperor), grave(0, rimfire), grave(0, rimfire), grave(0, rimfire)]) else { return };
    keep_hands(&mut s);
    s.run(&[SpSummon(emperor), Chain(emperor)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", emperor), s.count(0, "removed", rimfire)), (1, 3), "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 1500, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Scrap and Bamboo Sword
// ---------------------------------------------------------------------------------------------------------------

/// Scrap Factory: "All "Scrap" monsters on the field gain 200 ATK/DEF. When a face-up "Scrap" monster(s) on the field is
/// destroyed by a card effect and sent to the GY: You can Special Summon 1 "Scrap" monster from your Deck." Scrap Breaker
/// (2100) is 2300, Dark Hole destroys it and Scrap Kong comes from the Deck.
#[test]
fn scrap_factory_boosts_scrap_monsters_and_replaces_a_destroyed_one() {
    let [factory, breaker, raptor] = ["Scrap Factory", "Scrap Breaker", "Scrap Raptor"].map(card);
    let Some(mut s) = duel(&[raptor], [&[], &[]], &[spell(0, factory), mon(0, breaker), hand(0, DARK_HOLE)]) else { return };
    keep_hands(&mut s);
    assert_eq!(s.attack_of(0, breaker), Some(2300), "{}", s.context());
    s.run(&[Activate(DARK_HOLE), Chain(factory)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", raptor), 1, "{}", s.context());
}

/// Scrap Kong: "When this card is Normal Summoned, destroy it. If this card is destroyed by the effect of a "Scrap" card and
/// sent to the Graveyard, you can select 1 "Scrap" monster in your Graveyard, except "Scrap Kong", and add it to your hand."
/// Scrap Breaker comes back from the Graveyard.
#[test]
fn scrap_kong_destroys_itself_and_adds_a_scrap_monster() {
    let [kong, breaker] = ["Scrap Kong", "Scrap Breaker"].map(card);
    let Some(mut s) = field(&[hand(0, kong), grave(0, breaker)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(kong), Chain(kong)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", kong), s.count(0, "hand", breaker)), (1, 1), "{}", s.context());
}

/// Scrap Fist: "Target 1 "Junk Warrior" you control; if it battles an opponent's monster this turn ... Double any battle
/// damage your opponent takes. It cannot be destroyed by battle. Destroy the opponent's monster that battled it at the end of
/// the Damage Step." Junk Warrior (2300) attacks Warwolf (2000) in turn 3: 300 doubled to 600, Warwolf is destroyed.
#[test]
fn scrap_fist_doubles_battle_damage_for_junk_warrior() {
    let [fist, junk] = ["Scrap Fist", "Junk Warrior"].map(card);
    let Some(mut s) = field(&[hand(0, fist), mon(0, junk), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, EndTurn, Activate(fist), Attack(junk)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 8000 - 600, "{}", s.context());
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
}

/// Original Bamboo Sword: "You can send this equipped card to the GY; equip 1 "Bamboo Sword" Equip Spell from your Deck to
/// 1 face-up monster on the field, except "Original Bamboo Sword"." Cursed Bamboo Sword is equipped from the Deck.
#[test]
fn original_bamboo_sword_passes_itself_on() {
    let [original, cursed] = ["Original Bamboo Sword", "Cursed Bamboo Sword"].map(card);
    let Some(mut s) = duel(&[cursed], [&[], &[]], &[hand(0, original), mon(0, DARK_BLADE)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(original), Activate(original)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", original), s.count(0, "szone", cursed)), (1, 1), "{}", s.context());
}
