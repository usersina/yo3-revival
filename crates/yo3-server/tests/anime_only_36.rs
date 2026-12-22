//! Anime-only cards, group 36 (rows 8867-8915 of engine/added/cards.tsv): ZEXAL's second, Reginald Kastle's (Shark's)
//! cards and more of Yuma Tsukumo's, with the Fish Spawn Token. These cards exist only in the anime, so every duel plays
//! with anime cards on (`Scenario::start_anime_field`). Each effect goes through the real core with both seats' client
//! models checked after every step (`duelcheck::scenario`). Every Trap is Set first, and neither player has a Battle Phase
//! in turn 1, so team 0's attacks wait for turn 3. A Trap given to a team's plan with `Chain` is used at the first chance
//! it is offered.
//! Covered: the cards the per-card fuzz flagged (Small Resistance, Transaction Summon, Rivals Unite, Last Chance, Desperate
//! Guard, Hyper Quick!, Light Wing Bumper, Upswell, Shield Fin, Deep Sea Attack, Tri-Slice, Break Stream, Final Offering,
//! Life Regeneration, Sea King's Verdict, Heraldry Catastrophe, Shark Splash, Hide and Shark, Deep Current: the random duels
//! never gave them what they wait for), Plate Salvage (its fix), the Token (Fish Spawn's), the cards the card tool sent to
//! `infinite_lp.rs` (Courageous Heart, Trap Reborn, Desperate Guard: half of ∞ is ∞), the signature cards (Battle Rush, Half
//! Guard, Guardraw, Battle Restart) and the seeded sample (Clean Barrier - Clear Force, Danger Draw (ARC-V), Extreme Pressure
//! Power, Panic Burial, Power Change Barrier, Shark Lair).
//! Plate Salvage stopped four fuzz duels (seeds 95922-95925): its script read its turn count's effect at the end of a turn
//! after the effect could already be deleted ("Attempting to access deleted object"). `engine/overrides/c511001170.lua`
//! keeps only the negation, which ends after the same two End Phases; those seeds are its check, and the scenario below
//! checks the negation's span. Two upstream bugs found here: Transaction Summon's "500 less battle damage" healed the
//! difference instead (`c511001573.lua`), and Final Offering could never be activated, as no card in the hand counts as
//! able to go to the hand (`c511001242.lua`).
//! Left out of the batch: Number Spell Caster (it Tributes a "Number" monster, every one an Xyz Monster) and Aqua Mirage
//! (only an Xyz Material). Session Draw's Xyz Summon never happens here; its extra draw does.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

// The game's own cards.
const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_BLADE: u16 = 5581; // Level 4 Warrior, 1800/1500, vanilla
const KATTAPILLAR: u16 = 4505; // 250/300, vanilla
const THUNDER_KID: u16 = 4217; // Level 2, 700/600, vanilla
const GREAT_WHITE: u16 = 4066; // WATER Fish, Level 4, 1600/800, vanilla
const CYBER_SHARK: u16 = 7852; // WATER Fish, Level 5, 2100/2000: a "Shark"
const AMPHIBIAN_BEAST: u16 = 5066; // a Level 6 Fish, 2400/2000
const PSYCHIC_KAPPA: u16 = 4298; // a Level 2 WATER monster, 400/1000, vanilla
const SANGAN: u16 = 4054; // an Effect Monster
const DIAN_KETO: u16 = 4348; // gain 1000 LP
const OOKAZI: u16 = 4352; // 800 damage to the opponent
const FISSURE: u16 = 4835; // destroy the opponent's face-up monster with the lowest ATK
const UMI: u16 = 4340; // Field Spell: Fish, Sea Serpent, Thunder and Aqua monsters gain 200 ATK/DEF
const AXE_OF_DESPAIR: u16 = 4310; // +1000 ATK
const MST: u16 = 4909; // Mystical Space Typhoon
const RING_OF_DESTRUCTION: u16 = 5005;
const RECKLESS_GREED: u16 = 5448; // a Normal Trap: draw 2
const NEGATE_ATTACK: u16 = 4804; // a Counter Trap
const SEVEN_TOOLS: u16 = 4863; // a Counter Trap: pay 1000 LP, negate a Trap's activation
const MIRROR_FORCE: u16 = 4887;
const SNATCH_STEAL: u16 = 4898;
const CHANGE_OF_HEART: u16 = 4860;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn mon_def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }

/// An anime-cards duel at `lp`, each Deck of one filler card: team 0's has `bottom` at its very bottom (out of the opening
/// hand and the first draws), for a card an effect fetches from the Deck.
fn duel(lp: u32, bottom: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let mine: Vec<u16> = bottom.iter().copied().chain(std::iter::repeat_n(FILLER, 40 - bottom.len())).collect();
    let decks = [(&mine[..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_anime_field(&dir, 7, lp, decks, spawns).unwrap();
    // Hand-size discards take Feral Imps and no other card, for both players.
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    Some(s)
}

/// The usual duel: 8000 LP.
fn field(bottom: &[u16], spawns: &[Spawn]) -> Option<Scenario> { duel(8000, bottom, spawns) }

fn deck(s: &Scenario, team: usize) -> u64 {
    s.state()[team]["deck"].as_u64().unwrap()
}

// ---------------------------------------------------------------------------------------------------------------
// The cards the per-card fuzz flagged
// ---------------------------------------------------------------------------------------------------------------

/// Small Resistance: "When your opponent's monster declares an attack: Target 1 Level 4 or lower monster with 1000 or less
/// ATK in your Graveyard; until the end of the Battle Phase, the attacking monster loses ATK equal to that target's ATK."
/// Warwolf (2000) attacks Dark Blade (1800) and loses Thunder Kid's 700: Dark Blade destroys it, 500 to team 1.
#[test]
fn small_resistance_takes_a_graveyard_monsters_atk_from_the_attacker() {
    let small = card("Small Resistance");
    let Some(mut s) = field(&[], &[set(0, small), grave(0, THUNDER_KID), mon(0, DARK_BLADE), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(small)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 8000 - 500), "{}", s.context());
}

/// Transaction Summon: "When a monster you control is targeted for an attack: You take 500 less battle damage from that
/// battle, then, after damage calculation, Special Summon 1 monster with 1000 or less ATK from your hand." Warwolf destroys
/// Dark Blade (200 less 500: no damage) and Kattapillar comes from the hand.
#[test]
fn transaction_summon_lowers_the_damage_and_summons_a_small_monster() {
    let transaction = card("Transaction Summon");
    let spawns = [set(0, transaction), hand(0, KATTAPILLAR), mon(0, DARK_BLADE), mon(1, WARWOLF)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.run_both([&[Chain(transaction)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", DARK_BLADE), s.count(0, "mzone", KATTAPILLAR)), (1, 1), "{}", s.context());
    assert_eq!(s.lp(0), 8000, "{}", s.context());
}

/// Rivals Unite: "When the attack of a monster you control is negated: Target the attack target; equip this card to that
/// target. Take control of the equipped monster. It cannot attack." Team 1 negates Dark Blade's attack on Warwolf with
/// Negate Attack; Rivals Unite takes Warwolf.
#[test]
fn rivals_unite_takes_the_attack_target_when_the_attack_is_negated() {
    let rivals = card("Rivals Unite");
    let spawns = [set(0, rivals), mon(0, DARK_BLADE), mon(1, WARWOLF), set(1, NEGATE_ATTACK)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.run_both([&[Attack(DARK_BLADE), Chain(rivals)], &[Chain(NEGATE_ATTACK)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", WARWOLF), s.count(1, "mzone", WARWOLF)), (1, 0), "{}", s.context());
}

/// Light Wing Bumper: "When a monster's attack is negated: Negate the effects of all monsters your opponent currently
/// controls, also all monsters your opponent currently controls lose 800 ATK." I negate Warwolf's attack with Negate Attack;
/// Light Wing Bumper takes 800 from it.
#[test]
fn light_wing_bumper_weakens_the_opponents_monsters_after_a_negated_attack() {
    let bumper = card("Light Wing Bumper");
    let Some(mut s) = field(&[], &[set(0, bumper), set(0, NEGATE_ATTACK), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(NEGATE_ATTACK), Chain(bumper)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", bumper), s.attack_of(1, WARWOLF), s.lp(0)), (1, Some(1200), 8000), "{}", s.context());
}

/// Last Chance: "When your opponent activates a Counter Trap Card: Target 1 Counter Trap Card in your opponent's Graveyard;
/// activate it as your own card." My Reckless Greed is answered by team 1's Seven Tools of the Bandit; Last Chance uses the
/// Seven Tools in team 1's Graveyard as mine and negates theirs: Reckless Greed draws its 2.
#[test]
fn last_chance_uses_a_counter_trap_from_the_opponents_graveyard() {
    let last = card("Last Chance");
    let spawns = [set(0, last), set(0, RECKLESS_GREED), set(1, SEVEN_TOOLS), grave(1, SEVEN_TOOLS)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.run_both([&[EndTurn, Activate(RECKLESS_GREED), ChainTo(last, SEVEN_TOOLS)], &[ChainTo(SEVEN_TOOLS, RECKLESS_GREED)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", last), 1, "{}", s.context());
    // The opening 5, the draws of turns 1 and 3, and Reckless Greed's 2.
    assert_eq!(deck(&s, 0), 40 - 5 - 2 - 2, "Reckless Greed resolved: {}", s.context());
}

/// Desperate Guard: "When a player would take damage from a card effect, if you control no monsters: Pay half your LP;
/// that damage becomes 0." Team 1's Ookazi: I pay 4000 and take none of the 800.
#[test]
fn desperate_guard_pays_half_the_lp_to_stop_effect_damage() {
    let guard = card("Desperate Guard");
    let Some(mut s) = field(&[], &[set(0, guard), hand(1, OOKAZI)]) else { return };
    s.run_both([&[Chain(guard)], &[Activate(OOKAZI)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 4000, "{}", s.context());
}

/// Hyper Quick!: "When this card is sent from the hand or field to the Graveyard: You can draw 1 card." My own Mystical
/// Space Typhoon destroys it, Set: I draw 1.
#[test]
fn hyper_quick_draws_a_card_when_it_goes_to_the_graveyard() {
    let quick = card("Hyper Quick!");
    let Some(mut s) = field(&[], &[set(0, quick), hand(0, MST)]) else { return };
    s.prefer(&[(0, quick), (0, FILLER), (1, FILLER)]);
    let before = deck(&s, 0);
    s.run(&[Activate(MST)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", quick), deck(&s, 0)), (1, before - 1), "{}", s.context());
}

/// Upswell: "If an opponent's monster is destroyed by battle: Target 1 WATER monster in your Graveyard; Special Summon that
/// target, but reduce its original ATK by 1000." Dark Blade destroys Kattapillar; Great White (1600) comes back with 600.
#[test]
fn upswell_brings_back_a_water_monster_1000_weaker() {
    let upswell = card("Upswell");
    let spawns = [set(0, upswell), grave(0, GREAT_WHITE), mon(0, DARK_BLADE), mon(1, KATTAPILLAR)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.run(&[Attack(DARK_BLADE), Chain(upswell)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", GREAT_WHITE), s.attack_of(0, GREAT_WHITE)), (1, Some(600)), "{}", s.context());
}

/// Shield Fin: "When a card or effect is activated during the Battle Phase: You can reduce the original ATK of the equipped
/// monster to 0, and if you do, it cannot be destroyed by battle, until the End Phase." Dark Blade, equipped, is attacked
/// by Warwolf; I answer the attack with Reckless Greed and Shield Fin with it: Dark Blade, 0 ATK, survives, and I take 2000.
#[test]
fn shield_fin_trades_the_atk_for_battle_protection() {
    let fin = card("Shield Fin");
    let spawns = [hand(0, fin), set(0, RECKLESS_GREED), mon(0, DARK_BLADE), mon(1, WARWOLF)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.prefer(&[(0, DARK_BLADE), (0, FILLER), (1, FILLER)]);
    s.run_both([&[Activate(fin), ChainOnAttack(RECKLESS_GREED), ChainTo(fin, RECKLESS_GREED)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", DARK_BLADE), s.lp(0)), (1, 8000 - 2000), "{}", s.context());
}

/// Deep Sea Attack: "Send 1 WATER monster with 2000 or more ATK from your hand to the Graveyard, then target 1 monster you
/// control; it can attack directly this turn." Cyber Shark is sent; Dark Blade attacks past Mystical Elf for 1800.
#[test]
fn deep_sea_attack_lets_a_monster_attack_directly() {
    let deep = card("Deep Sea Attack");
    let spawns = [hand(0, deep), hand(0, CYBER_SHARK), mon(0, DARK_BLADE), mon_def(1, MYSTICAL_ELF)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.run(&[EndTurn, Activate(deep), Attack(DARK_BLADE)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", CYBER_SHARK), s.lp(1)), (1, 8000 - 1800), "{}", s.context());
}
const MYSTICAL_ELF: u16 = 4008; // 800/2000, vanilla

/// Tri-Slice: "Tribute 1 Level 6, 9, or 12 Fish-Type monster; Special Summon 3 of the following WATER monsters from your
/// Deck with the same name as each other ... Level 6: Level 2 monsters." Amphibian Beast (Level 6) brings 3 Psychic Kappas.
#[test]
fn tri_slice_summons_three_same_name_water_monsters() {
    let tri = card("Tri-Slice");
    let Some(mut s) = field(&[PSYCHIC_KAPPA; 3], &[hand(0, tri), mon(0, AMPHIBIAN_BEAST)]) else { return };
    s.run(&[Activate(tri)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", AMPHIBIAN_BEAST), s.count(0, "mzone", PSYCHIC_KAPPA)), (1, 3), "{}", s.context());
}

/// Break Stream: "Target 1 monster you control; this turn, if it attacks, your opponent cannot activate any Spell/Trap Cards
/// until the end of the Damage Step. Also, this turn, each time it destroys an opponent's monster by battle: Target 1
/// Spell/Trap your opponent controls; destroy it." Dark Blade destroys Kattapillar (Mirror Force stays down) and then
/// Mirror Force.
#[test]
fn break_stream_destroys_a_spell_or_trap_after_a_battle() {
    let stream = card("Break Stream");
    let spawns = [hand(0, stream), mon(0, DARK_BLADE), mon(1, KATTAPILLAR), set(1, MIRROR_FORCE)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.prefer(&[(0, DARK_BLADE), (1, MIRROR_FORCE), (0, FILLER), (1, FILLER)]);
    s.run(&[EndTurn, Activate(stream), Attack(DARK_BLADE)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", KATTAPILLAR), s.count(1, "grave", MIRROR_FORCE)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "mzone", DARK_BLADE), 1, "{}", s.context());
}

/// Final Offering: "During the Battle Phase: Target 1 card in your hand; add it to another player's hand, then end the
/// Battle Phase." Warwolf's attack is answered with it: the Battle Phase ends, no damage.
#[test]
fn final_offering_ends_the_battle_phase() {
    let offering = card("Final Offering");
    let Some(mut s) = field(&[], &[set(0, offering), mon(1, WARWOLF)]) else { return };
    s.run_both([&[ChainOnAttack(offering)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", offering), s.lp(0)), (1, 8000), "{}", s.context());
}

/// Life Regeneration: "During your turn, when you would take damage from a card effect: Gain an equal amount of LP,
/// instead." My Ring of Destruction on Warwolf: team 1 takes 2000, I gain it.
#[test]
fn life_regeneration_turns_my_effect_damage_into_lp() {
    let life = card("Life Regeneration");
    let Some(mut s) = field(&[], &[set(0, life), set(0, RING_OF_DESTRUCTION), mon(1, WARWOLF)]) else { return };
    s.run(&[EndTurn, Activate(RING_OF_DESTRUCTION), ChainTo(life, RING_OF_DESTRUCTION)]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), s.lp(1)), (8000 + 2000, 8000 - 2000), "{}", s.context());
}

/// Sea King's Verdict: "When your opponent activates a Trap Card during the Battle Phase: Negate its activation, and if you
/// do, destroy it." Team 1's Mirror Force at Dark Blade's attack is negated.
#[test]
fn sea_kings_verdict_negates_a_trap_in_the_battle_phase() {
    let verdict = card("Sea King's Verdict");
    let spawns = [set(0, verdict), mon(0, DARK_BLADE), mon(1, KATTAPILLAR), set(1, MIRROR_FORCE)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.run_both([&[Attack(DARK_BLADE), ChainTo(verdict, MIRROR_FORCE)], &[ChainOnAttack(MIRROR_FORCE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", DARK_BLADE), s.count(1, "grave", MIRROR_FORCE)), (1, 1), "{}", s.context());
}

/// Heraldry Catastrophe: "Activate this card by targeting 1 face-up monster your opponent controls that you own; during the
/// End Phase of this turn, if that monster is still on the field under your opponent's control, destroy all face-up
/// monsters your opponent controls with ATK less than or equal to that target's ATK, and if you do, inflict damage to your
/// opponent equal to the combined ATK those monsters had on the field." Team 1 took Dark Blade (1800) with Snatch Steal;
/// at my End Phase Dark Blade and Kattapillar (250) are destroyed: 2050 damage.
#[test]
fn heraldry_catastrophe_destroys_the_weaker_monsters_beside_my_stolen_one() {
    let heraldry = card("Heraldry Catastrophe");
    let spawns = [set(0, heraldry), mon(0, DARK_BLADE), hand(1, SNATCH_STEAL), mon(1, KATTAPILLAR)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.prefer(&[(0, DARK_BLADE), (1, DARK_BLADE), (0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn, Activate(heraldry), EndTurn], &[Activate(SNATCH_STEAL)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", DARK_BLADE), s.count(1, "grave", KATTAPILLAR)), (1, 1), "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 2050, "{}", s.context());
}

/// Shark Splash: "When a "Shark" monster you control is destroyed: Target that monster; Special Summon it, but it loses
/// 1000 ATK, then inflict damage to your opponent equal to its current ATK." Team 1's Fissure destroys Cyber Shark (2100):
/// it comes back with 1100, and team 1 takes 1100.
#[test]
fn shark_splash_brings_back_a_destroyed_shark_and_burns_its_atk() {
    let splash = card("Shark Splash");
    let Some(mut s) = field(&[], &[set(0, splash), mon(0, CYBER_SHARK), hand(1, FISSURE)]) else { return };
    s.run_both([&[Chain(splash)], &[Activate(FISSURE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", CYBER_SHARK), s.attack_of(0, CYBER_SHARK)), (1, Some(1100)), "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 1100, "{}", s.context());
}

/// Hide and Shark: "When your opponent's monster declares an attack while you have 2000 or less LP: Pay half your LP;
/// banish 1 "Shark" monster you control and end the Battle Phase, then return the banished monster to your side of the
/// field, and if you do, it gains ATK equal to the amount of LP paid." At 2000 LP: I pay 1000, Cyber Shark comes back with
/// 3100, and Warwolf's attack is over.
#[test]
fn hide_and_shark_pays_half_ends_the_battle_and_powers_up_a_shark() {
    let hide = card("Hide and Shark");
    let Some(mut s) = duel(2000, &[], &[set(0, hide), mon(0, CYBER_SHARK), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(hide)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), s.attack_of(0, CYBER_SHARK)), (1000, Some(3100)), "{}", s.context());
}

/// Deep Current: "When an opponent's monster declares a direct attack: Negate the attack, and if you do, end the Battle
/// Phase."
#[test]
fn deep_current_negates_a_direct_attack() {
    let current = card("Deep Current");
    let Some(mut s) = field(&[], &[set(0, current), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(current)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", current), s.lp(0)), (1, 8000), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Plate Salvage (its fix), Fish Spawn (the Token)
// ---------------------------------------------------------------------------------------------------------------

/// Plate Salvage: "Until the End Phase of the 2nd turn after this card's activation, negate the effects of all Field Spells
/// on the field." Umi gives Great White 200; Plate Salvage takes it away until team 1's End Phase, and in my next turn
/// Great White has its 1800 again, and later End Phases pass without the upstream script's error.
#[test]
fn plate_salvage_negates_field_spells_for_two_turns() {
    let salvage = card("Plate Salvage");
    let Some(mut s) = field(&[], &[hand(0, UMI), hand(0, salvage), mon(0, GREAT_WHITE)]) else { return };
    s.run(&[Activate(UMI)]).unwrap();
    assert_eq!(s.attack_of(0, GREAT_WHITE), Some(1800), "Umi: {}", s.context());
    s.run(&[Activate(salvage)]).unwrap();
    assert_eq!(s.attack_of(0, GREAT_WHITE), Some(1600), "Umi negated: {}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    assert_eq!(s.attack_of(0, GREAT_WHITE), Some(1800), "Umi back in turn 3: {}", s.context());
    // Two more End Phases: the upstream script stopped the duel at one of them.
    s.run_both([&[EndTurn, EndTurn], &[EndTurn, EndTurn]]).unwrap();
    clean(&s);
}

/// Fish Spawn: "Pay 1000 LP; Special Summon 2 "Fish Spawn Tokens" (Fish-Type/WATER/Level 1/ATK 0/DEF 0)."
#[test]
fn fish_spawn_pays_1000_for_two_tokens() {
    let [spawn, token] = ["Fish Spawn", "Fish Spawn Token"].map(card);
    let Some(mut s) = field(&[], &[hand(0, spawn)]) else { return };
    s.run(&[Activate(spawn)]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), s.count(0, "mzone", token)), (7000, 2), "{}", s.context());
}

/// Courageous Heart: "Pay half your LP, then target 1 Effect Monster your opponent controls; this turn, negate that monster's
/// effects." I pay 4000 (its case at ∞ is in `infinite_lp.rs`).
#[test]
fn courageous_heart_pays_half_the_lp() {
    let heart = card("Courageous Heart");
    let Some(mut s) = field(&[], &[set(0, heart), mon(1, SANGAN)]) else { return };
    s.run(&[EndTurn, Activate(heart)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", heart), s.lp(0)), (1, 4000), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The signature cards
// ---------------------------------------------------------------------------------------------------------------

/// Battle Rush: "When a monster you control battles an opponent's monster: Your monster cannot be destroyed by that battle,
/// also your opponent takes any battle damage you would have taken from that battle." Dark Blade attacks Warwolf: it stays,
/// and team 1 takes the 200.
#[test]
fn battle_rush_keeps_my_monster_and_turns_the_damage_back() {
    let rush = card("Battle Rush");
    let Some(mut s) = field(&[], &[set(0, rush), mon(0, DARK_BLADE), mon(1, WARWOLF)]) else { return };
    s.run(&[Attack(DARK_BLADE), Chain(rush)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_BLADE), 1, "{}", s.context());
    assert_eq!((s.lp(0), s.lp(1)), (8000, 8000 - 200), "{}", s.context());
}

/// Half Guard: "If an Attack Position monster you control would be destroyed by battle: It cannot be destroyed by that
/// battle, and after damage calculation, change it to Defense Position." Warwolf attacks Dark Blade: it stays, in Defense.
#[test]
fn half_guard_keeps_my_monster_and_puts_it_in_defense() {
    let half = card("Half Guard");
    let Some(mut s) = field(&[], &[set(0, half), mon(0, DARK_BLADE), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(half)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", DARK_BLADE), s.position_of(0, DARK_BLADE)), (1, Some(4)), "{}", s.context());
}

/// Guardraw: "Change 1 face-up Attack Position monster you control to face-up Defense Position, then draw 1 card."
#[test]
fn guardraw_puts_a_monster_in_defense_and_draws() {
    let guardraw = card("Guardraw");
    let Some(mut s) = field(&[], &[set(0, guardraw), mon(0, DARK_BLADE)]) else { return };
    s.run(&[EndTurn]).unwrap();
    let before = deck(&s, 0);
    s.run(&[Activate(guardraw)]).unwrap();
    clean(&s);
    assert_eq!((s.position_of(0, DARK_BLADE), deck(&s, 0)), (Some(4), before - 2), "turn 3's draw and the effect's: {}", s.context());
}

/// Battle Restart: "When an attack is declared involving a monster you control and an opponent's monster: Monsters cannot be
/// destroyed by this battle, neither player takes battle damage from this battle, also the monster that attacked can
/// declare an attack once again during this Battle Phase." Dark Blade's first attack on Kattapillar does nothing; the
/// second destroys it.
#[test]
fn battle_restart_lets_the_attacker_attack_again() {
    let restart = card("Battle Restart");
    let Some(mut s) = field(&[], &[set(0, restart), mon(0, DARK_BLADE), mon(1, KATTAPILLAR)]) else { return };
    s.run(&[Attack(DARK_BLADE), Chain(restart), Attack(DARK_BLADE)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", KATTAPILLAR), s.lp(1)), (1, 8000 - 1550), "the second attack: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The seeded sample
// ---------------------------------------------------------------------------------------------------------------

/// Clean Barrier - Clear Force: "When an opponent's monster declares an attack: The ATK of all face-up monsters your
/// opponent currently controls becomes their original ATK, also negate any card effects that would change the ATK of a
/// monster(s) your opponent controls." Warwolf with Axe of Despair (3000) attacks Cyber Shark (2100) with 2000: destroyed.
#[test]
fn clean_barrier_puts_the_attackers_back_to_their_original_atk() {
    let barrier = card("Clean Barrier - Clear Force");
    let spawns = [set(0, barrier), mon(0, CYBER_SHARK), mon(1, WARWOLF), hand(1, AXE_OF_DESPAIR)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.prefer(&[(1, WARWOLF), (0, FILLER), (1, FILLER)]);
    s.run_both([&[Chain(barrier)], &[Activate(AXE_OF_DESPAIR), Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 8000 - 100), "{}", s.context());
}

/// Danger Draw (ARC-V): "Send 1 Spell from your hand to the Graveyard; draw 1 card, and if it was a monster, you take damage
/// equal to that monster's ATK." Dian Keto is sent; the draw is a Feral Imp: 1300 damage.
#[test]
fn danger_draw_burns_the_drawn_monsters_atk() {
    let danger = card("Danger Draw (ARC-V)");
    let Some(mut s) = field(&[], &[set(0, danger), hand(0, DIAN_KETO)]) else { return };
    s.run(&[EndTurn, Activate(danger)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", DIAN_KETO), s.lp(0)), (1, 8000 - 1300), "{}", s.context());
}

/// Extreme Pressure Power: "Target 1 monster you control; destroy it, and if you do, send it to the Graveyard, then draw 1
/// card."
#[test]
fn extreme_pressure_power_destroys_my_monster_and_draws() {
    let extreme = card("Extreme Pressure Power");
    let Some(mut s) = field(&[], &[set(0, extreme), mon(0, DARK_BLADE)]) else { return };
    s.run(&[EndTurn]).unwrap();
    let before = deck(&s, 0);
    s.run(&[Activate(extreme)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", DARK_BLADE), deck(&s, 0)), (1, before - 2), "turn 3's draw and the effect's: {}", s.context());
}

/// Panic Burial: "Target 1 face-up monster your opponent controls; inflict 100 damage to your opponent for each monster sent
/// to the Graveyard this turn, and if you do, that target loses ATK equal to the damage inflicted." Extreme Pressure Power
/// sends Dark Blade first: 100 damage, Warwolf 1900.
#[test]
fn panic_burial_counts_the_monsters_sent_to_the_graveyard_this_turn() {
    let [panic, extreme] = ["Panic Burial", "Extreme Pressure Power"].map(card);
    let Some(mut s) = field(&[], &[set(0, panic), set(0, extreme), mon(0, DARK_BLADE), mon(1, WARWOLF)]) else { return };
    s.run(&[EndTurn, Activate(extreme), Activate(panic)]).unwrap();
    clean(&s);
    assert_eq!((s.lp(1), s.attack_of(1, WARWOLF)), (8000 - 100, Some(1900)), "{}", s.context());
}

/// Power Change Barrier: "Activate by targeting 1 face-up Attack Position monster you control. If that monster is targeted
/// by your opponent's card effect: Negate the activation, also that monster loses 600 ATK." Team 1's Change of Heart on
/// Dark Blade is negated; Dark Blade stays mine with 1200.
#[test]
fn power_change_barrier_negates_an_effect_targeting_my_monster() {
    let barrier = card("Power Change Barrier");
    let spawns = [set(0, barrier), mon(0, DARK_BLADE), hand(1, DIAN_KETO), hand(1, CHANGE_OF_HEART)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.prefer(&[(0, DARK_BLADE), (0, FILLER), (1, FILLER)]);
    // Used in team 1's turn (in answer to Dian Keto): it is destroyed in the End Phase of the turn it is used.
    s.run_both([&[EndTurn, ChainTo(barrier, DIAN_KETO)], &[Activate(DIAN_KETO), Activate(CHANGE_OF_HEART)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", DARK_BLADE), s.attack_of(0, DARK_BLADE)), (1, Some(1200)), "{}", s.context());
}

/// Shark Lair: "Activate by sending 1 Fish-Type monster from your hand to the Graveyard. Monsters your opponent controls
/// with less ATK than the sent monster's ATK cannot attack." Cyber Shark (2100) is sent: Warwolf (2000) never attacks.
#[test]
fn shark_lair_stops_weaker_monsters_from_attacking() {
    let lair = card("Shark Lair");
    let Some(mut s) = field(&[], &[hand(0, lair), hand(0, CYBER_SHARK), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, CYBER_SHARK), (0, FILLER), (1, FILLER)]);
    s.run(&[Activate(lair)]).unwrap();
    let err = s.run_both([&[], &[Attack(WARWOLF)]]).unwrap_err();
    assert!(err.contains("can't attack"), "{err}");
    clean(&s);
    assert_eq!(s.lp(0), 8000, "{}", s.context());
}
