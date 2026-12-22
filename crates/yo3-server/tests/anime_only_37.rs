//! Anime-only cards, group 37 (rows 8916-8950 of engine/added/cards.tsv): ZEXAL's third, Kite Tenjo's Photon cards and
//! Vector's. These cards exist only in the anime, so every duel plays with anime cards on (`Scenario::start_anime_field`).
//! Each effect goes through the real core with both seats' client models checked after every step (`duelcheck::scenario`).
//! Every Trap is Set first, and neither player has a Battle Phase in turn 1, so team 0's attacks wait for turn 3. A Trap
//! given to a team's plan with `Chain` is used at the first chance it is offered.
//! Covered: the cards the per-card fuzz flagged (Photon Sublimation, Photon Prevent, Dragonic Divine, Photon Shock, Photon
//! Escape, Destruction Reward, Power Exchange, Umbral Horror Retaliation, Barian Explosion, Disaster Conspiracy, Giant Sky
//! Sword, Damage Pot: the random duels never gave them what they wait for), the cards the card tool sent to
//! `infinite_lp.rs` (Mirror Shade, Evil 1), the signature cards (Photon Specter, Photon Wind, Photon Hurricane, Photon World,
//! Galaxy Burst, Umbral Horror Golem) and the seeded sample (Card of Adversity, Guard Off, Prevent and Draw, Umbral Horror
//! Refresh). The "Photon" monster a player holds is the game's Photon Thrasher (and Photon Specter, of this batch).
//! Giant Sky Sword waited upstream for a monster under another player's control, which its text does not ask
//! (`engine/overrides/c511001553.lua`).
//! Left out of the batch: Destiny Overlay (an Xyz Summon), Cursed Chaos and Chaos Rising ("Number C" monsters, all Xyz
//! Monsters) and Galaxy Shockwave (no "Galaxy" monster is in the game or added).
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

// The game's own cards.
const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_BLADE: u16 = 5581; // Level 4 Warrior, 1800/1500, vanilla
const KATTAPILLAR: u16 = 4505; // 250/300, vanilla
const SUMMONED_SKULL: u16 = 4028; // Level 6, 2500/1200, vanilla
const BLUE_EYES: u16 = 4007; // a Level 8 Dragon, 3000/2500
const THRASHER: u16 = 9882; // Photon Thrasher: a "Photon" monster, Level 4, 2100/0
const MARSHMALLON: u16 = 6000; // cannot be destroyed by battle, 300/500
const SANGAN: u16 = 4054; // an Effect Monster
const LAVA_BATTLEGUARD: u16 = 4560; // a "Battleguard"
const DIAN_KETO: u16 = 4348; // gain 1000 LP
const OOKAZI: u16 = 4352; // 800 damage to the opponent
const FISSURE: u16 = 4835; // destroy the opponent's face-up monster with the lowest ATK
const SNATCH_STEAL: u16 = 4898; // take control of a monster
const AXE_OF_DESPAIR: u16 = 4310; // +1000 ATK
const MST: u16 = 4909; // Mystical Space Typhoon
const MIRROR_FORCE: u16 = 4887;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn mon_def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }

/// An anime-cards duel at `lp`, each Deck of 40 filler cards.
fn duel(lp: u32, spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_anime_field(&dir, 7, lp, decks, spawns).unwrap();
    // Hand-size discards take Feral Imps and no other card, for both players.
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    Some(s)
}

/// The usual duel: 8000 LP.
fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(8000, spawns) }

fn deck(s: &Scenario, team: usize) -> u64 {
    s.state()[team]["deck"].as_u64().unwrap()
}

// ---------------------------------------------------------------------------------------------------------------
// The cards the per-card fuzz flagged
// ---------------------------------------------------------------------------------------------------------------

/// Photon Sublimation: "Banish 2 "Photon" monsters from your Graveyard; draw 2 cards."
#[test]
fn photon_sublimation_banishes_two_photons_to_draw_two() {
    let sublimation = card("Photon Sublimation");
    let Some(mut s) = field(&[hand(0, sublimation), grave(0, THRASHER), grave(0, THRASHER)]) else { return };
    let before = deck(&s, 0);
    s.run(&[Activate(sublimation)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", THRASHER), deck(&s, 0)), (2, before - 2), "{}", s.context());
}

/// Photon Prevent: "When you would take damage from a card effect, if you control a "Photon" monster: You take no damage
/// from that effect."
#[test]
fn photon_prevent_stops_effect_damage_beside_a_photon() {
    let prevent = card("Photon Prevent");
    let Some(mut s) = field(&[set(0, prevent), mon(0, THRASHER), hand(1, OOKAZI)]) else { return };
    s.run_both([&[Chain(prevent)], &[Activate(OOKAZI)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", prevent), s.lp(0)), (1, 8000), "{}", s.context());
}

/// Dragonic Divine: "If you control a Level 8 or higher Dragon-Type monster: Pay 1000 LP; add to your hand, the top-most
/// Spell in your Graveyard that was activated this turn." Dian Keto (+1000) comes back after paying 1000.
#[test]
fn dragonic_divine_takes_back_a_spell_used_this_turn() {
    let divine = card("Dragonic Divine");
    let Some(mut s) = field(&[hand(0, divine), hand(0, DIAN_KETO), mon(0, BLUE_EYES)]) else { return };
    s.run(&[Activate(DIAN_KETO), Activate(divine)]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), s.count(0, "hand", DIAN_KETO), s.count(0, "grave", divine)), (8000, 1, 1), "{}", s.context());
}

/// Photon Shock: "When you would take battle damage from a battle involving a "Photon" monster you control: Your opponent
/// takes the same amount of battle damage you would take." Blue-Eyes (3000) attacks Photon Thrasher (2100): team 1 takes 900.
#[test]
fn photon_shock_gives_the_opponent_my_battle_damage() {
    let shock = card("Photon Shock");
    let Some(mut s) = field(&[set(0, shock), mon(0, THRASHER), mon(1, BLUE_EYES)]) else { return };
    s.run_both([&[Chain(shock)], &[Attack(BLUE_EYES)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", shock), s.lp(1)), (1, 8000 - 900), "{}", s.context());
}

/// Photon Escape: "When a "Photon" monster is targeted for an attack: Banish that target, then end the Battle Phase."
#[test]
fn photon_escape_banishes_the_target_and_ends_the_battle_phase() {
    let escape = card("Photon Escape");
    let Some(mut s) = field(&[set(0, escape), mon(0, THRASHER), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(escape)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", THRASHER), s.lp(0)), (1, 8000), "{}", s.context());
}

/// Destruction Reward: "When exactly 1 monster your opponent controls is destroyed: ... If the destroyed monster is Level 5
/// or 6: Draw 1 card." My Fissure destroys Summoned Skull (Level 6): I draw 1.
#[test]
fn destruction_reward_draws_for_a_destroyed_level_6() {
    let reward = card("Destruction Reward");
    let Some(mut s) = field(&[set(0, reward), hand(0, FISSURE), mon(1, SUMMONED_SKULL)]) else { return };
    s.run(&[EndTurn]).unwrap();
    let before = deck(&s, 0);
    s.run(&[Activate(FISSURE), Chain(reward)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", SUMMONED_SKULL), deck(&s, 0)), (1, before - 2), "turn 3's draw and the effect's: {}", s.context());
}

/// Power Exchange: "When you would take damage from a card effect: 1 face-up monster you control loses ATK equal to that
/// damage, and if it does, that damage becomes 0." Ookazi's 800 comes off Dark Blade.
#[test]
fn power_exchange_pays_effect_damage_with_atk() {
    let exchange = card("Power Exchange");
    let Some(mut s) = field(&[set(0, exchange), mon(0, DARK_BLADE), hand(1, OOKAZI)]) else { return };
    s.run_both([&[Chain(exchange)], &[Activate(OOKAZI)]]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), s.attack_of(0, DARK_BLADE)), (8000, Some(1000)), "{}", s.context());
}

/// Umbral Horror Retaliation: "When an "Umbral Horror" monster you control is destroyed by battle: Destroy the monster that
/// destroyed it." Warwolf destroys Umbral Horror Golem in Defense, and is destroyed.
#[test]
fn umbral_horror_retaliation_destroys_the_monster_that_won() {
    let [retaliation, golem] = ["Umbral Horror Retaliation", "Umbral Horror Golem"].map(card);
    let Some(mut s) = field(&[set(0, retaliation), mon_def(0, golem), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(retaliation)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", golem), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
}

/// Barian Explosion: "Look at your opponent's hand, destroy all cards in their hand if there is a "Barian" or "Battleguard"
/// card in it, and if you do, inflict 1000 damage to your opponent." Team 1 holds Lava Battleguard.
#[test]
fn barian_explosion_destroys_a_hand_with_a_battleguard() {
    let explosion = card("Barian Explosion");
    let Some(mut s) = field(&[set(0, explosion), hand(1, LAVA_BATTLEGUARD)]) else { return };
    s.run(&[EndTurn, Activate(explosion)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "hand", LAVA_BATTLEGUARD), s.count(1, "grave", LAVA_BATTLEGUARD)), (0, 1), "{}", s.context());
    assert_eq!((s.count(1, "hand", FILLER), s.lp(1)), (0, 8000 - 1000), "{}", s.context());
}

/// Disaster Conspiracy: "If a monster you control that your opponent owns is destroyed by battle with an opponent's
/// monster, and you take 1000 or more battle damage from that battle: Send all monsters that have more ATK than the
/// destroyed monster from your opponent's Deck to the Graveyard." I took team 1's Kattapillar (250) with Snatch Steal;
/// Warwolf destroys it for 1750, and every Feral Imp (1300) of team 1's Deck goes to the Graveyard.
#[test]
fn disaster_conspiracy_mills_the_stronger_monsters_after_my_stolen_one_falls() {
    let conspiracy = card("Disaster Conspiracy");
    let spawns = [set(0, conspiracy), hand(0, SNATCH_STEAL), mon(1, KATTAPILLAR), mon(1, WARWOLF)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(1, KATTAPILLAR), (0, FILLER), (1, FILLER)]);
    s.run(&[Activate(SNATCH_STEAL)]).unwrap();
    assert_eq!(s.count(0, "mzone", KATTAPILLAR), 1, "{}", s.context());
    s.run_both([&[Chain(conspiracy)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", KATTAPILLAR), s.lp(0)), (1, 8000 - 1750), "{}", s.context());
    assert_eq!(deck(&s, 1), 0, "team 1's Deck milled: {}", s.context());
}

/// Giant Sky Sword: "If you have 1000 or less LP: Return control of all monsters on the field to their original owners,
/// then banish all monsters your opponent controls." Upstream it waited for a monster under another player's control
/// (`engine/overrides/c511001553.lua`).
#[test]
fn giant_sky_sword_banishes_the_opponents_monsters_at_1000_lp() {
    let sword = card("Giant Sky Sword");
    let Some(mut s) = duel(1000, &[set(0, sword), mon(1, WARWOLF)]) else { return };
    s.run(&[EndTurn, Activate(sword)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "removed", WARWOLF), 1, "{}", s.context());
}

/// Damage Pot: "During damage calculation, when you would take battle damage: Activate this card; neither player takes any
/// battle damage from this battle. If this card leaves the field: Inflict damage to both players equal to the amount of
/// battle damage you would have taken at the activation of this card." Warwolf beats Kattapillar for no damage; team 1's
/// Mystical Space Typhoon destroys the Pot: 1750 to both.
#[test]
fn damage_pot_holds_the_damage_until_it_leaves() {
    let pot = card("Damage Pot");
    let spawns = [set(0, pot), mon(0, KATTAPILLAR), mon(1, WARWOLF), hand(1, MST)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, pot), (0, FILLER), (1, FILLER)]);
    s.run_both([&[Chain(pot)], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!((s.lp(0), s.count(0, "szone", pot)), (8000, 1), "no battle damage: {}", s.context());
    s.run_both([&[], &[Activate(MST)]]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), s.lp(1)), (8000 - 1750, 8000 - 1750), "{}", s.context());
}

/// Mirror Shade: "Pay half your LP; you take no battle damage this turn." (Its case at ∞ is in `infinite_lp.rs`.)
#[test]
fn mirror_shade_pays_half_for_no_battle_damage() {
    let shade = card("Mirror Shade");
    let Some(mut s) = field(&[set(0, shade), mon(1, WARWOLF)]) else { return };
    s.run_both([&[ChainOnAttack(shade)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 4000, "{}", s.context());
}

/// Evil 1: "During damage calculation, if a monster you control battles an opponent's monster: Activate this card;
/// monsters cannot be destroyed by this battle, also the battle damage taken becomes equal to the Life Points of the player
/// who would take that damage -1." Dark Blade attacks Warwolf: I am left at 1, both monsters stay.
#[test]
fn evil_1_leaves_the_loser_at_1_lp() {
    let evil = card("Evil 1");
    let Some(mut s) = field(&[set(0, evil), mon(0, DARK_BLADE), mon(1, WARWOLF)]) else { return };
    s.run(&[Attack(DARK_BLADE), Chain(evil)]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), s.count(0, "mzone", DARK_BLADE), s.count(1, "mzone", WARWOLF)), (1, 1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The signature cards
// ---------------------------------------------------------------------------------------------------------------

/// Photon Specter: "When your opponent's monster declares a direct attack: You can banish this card from your Graveyard,
/// then target 1 "Photon" monster in your Graveyard; Special Summon that target in face-up Attack Position. It loses 1000
/// ATK, also its effects are negated. It cannot be destroyed by battle this turn." Photon Thrasher comes back at 1100.
#[test]
fn photon_specter_brings_back_a_photon_from_the_graveyard() {
    let specter = card("Photon Specter");
    let Some(mut s) = field(&[grave(0, specter), grave(0, THRASHER), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(specter)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", specter), s.count(0, "mzone", THRASHER)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, THRASHER), Some(1100), "{}", s.context());
}

/// Photon Wind: "During your Battle Phase, when a monster you control inflicts battle damage to your opponent during a
/// battle with an opponent's monster but did not destroy that monster by battle: Inflict 1000 damage to your opponent, then
/// draw 1 card." Dark Blade hits Marshmallon (300, never destroyed by battle): 1500 and 1000.
#[test]
fn photon_wind_burns_and_draws_after_a_battle_that_destroyed_nothing() {
    let wind = card("Photon Wind");
    let Some(mut s) = field(&[set(0, wind), mon(0, DARK_BLADE), mon(1, MARSHMALLON)]) else { return };
    s.run(&[EndTurn]).unwrap();
    let before = deck(&s, 0);
    s.run(&[Attack(DARK_BLADE), Chain(wind)]).unwrap();
    clean(&s);
    assert_eq!((s.lp(1), deck(&s, 0)), (8000 - 1500 - 1000, before - 2), "turn 3's draw and the effect's: {}", s.context());
}

/// Photon Hurricane: "Target Spell/Trap Cards your opponent controls, up to the number of cards in your hand; return those
/// targets to the hand."
#[test]
fn photon_hurricane_returns_the_opponents_set_cards() {
    let hurricane = card("Photon Hurricane");
    let Some(mut s) = field(&[hand(0, hurricane), set(1, MIRROR_FORCE)]) else { return };
    s.run(&[Activate(hurricane)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "szone", MIRROR_FORCE), s.count(1, "hand", MIRROR_FORCE)), (0, 1), "{}", s.context());
}

/// Photon World: "When a "Photon" monster is Normal or Special Summoned: Inflict damage to all players that do not control a
/// "Photon" monster equal to the Summoned monster's Level x100." Photon Thrasher (Level 4): 400 to team 1 only.
#[test]
fn photon_world_burns_the_players_without_a_photon() {
    let world = card("Photon World");
    let Some(mut s) = field(&[hand(0, world), hand(0, THRASHER)]) else { return };
    s.run(&[Activate(world), Summon(THRASHER)]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), s.lp(1)), (8000, 8000 - 400), "{}", s.context());
}

/// Galaxy Burst: "Target up to 2 face-up cards your opponent controls; until the End Phase, the effects of those targets
/// are negated and the ATK of 1 "Photon" monster you control is halved."
#[test]
fn galaxy_burst_negates_and_halves_a_photon() {
    let burst = card("Galaxy Burst");
    let Some(mut s) = field(&[set(0, burst), mon(0, THRASHER), mon(1, SANGAN)]) else { return };
    s.run(&[EndTurn, Activate(burst)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", burst), s.attack_of(0, THRASHER)), (1, Some(1050)), "{}", s.context());
}

/// Umbral Horror Golem: "Once per turn, when this face-up Attack Position card is targeted for an attack: You can negate
/// the attack."
#[test]
fn umbral_horror_golem_negates_an_attack_on_it() {
    let golem = card("Umbral Horror Golem");
    let Some(mut s) = field(&[mon(0, golem), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(golem)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", golem), s.lp(0)), (1, 8000), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The seeded sample
// ---------------------------------------------------------------------------------------------------------------

/// Card of Adversity: "If only your opponent controls a monster, including a Special Summoned monster: Draw 2 cards." Team 1
/// Special Summons Photon Thrasher (by its own effect, with no monster of its own); in turn 3 I draw 2.
#[test]
fn card_of_adversity_draws_two_when_only_the_opponent_has_monsters() {
    let adversity = card("Card of Adversity");
    let Some(mut s) = field(&[hand(0, adversity), hand(1, THRASHER)]) else { return };
    let before = deck(&s, 0);
    s.run_both([&[EndTurn, Activate(adversity)], &[SpSummon(THRASHER)]]).unwrap();
    clean(&s);
    assert_eq!(deck(&s, 0), before - 1 - 2, "turn 3's draw and the effect's: {}", s.context());
}

/// Guard Off: "The DEF of all monsters currently on the field becomes 0, then inflict 400 damage to your opponent for each
/// monster you control that has 0 DEF." Two monsters of mine: 800.
#[test]
fn guard_off_burns_400_per_monster_of_mine() {
    let guard = card("Guard Off");
    let Some(mut s) = field(&[set(0, guard), mon(0, DARK_BLADE), mon(0, KATTAPILLAR), mon(1, WARWOLF)]) else { return };
    s.run(&[EndTurn, Activate(guard)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 8000 - 800, "{}", s.context());
}

/// Prevent and Draw: "If you would take damage from a card effect: Halve that damage, then draw 1 card."
#[test]
fn prevent_and_draw_halves_effect_damage_and_draws() {
    let prevent = card("Prevent and Draw");
    let Some(mut s) = field(&[set(0, prevent), hand(1, OOKAZI)]) else { return };
    let before = deck(&s, 0);
    s.run_both([&[Chain(prevent)], &[Activate(OOKAZI)]]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), deck(&s, 0)), (8000 - 400, before - 1), "{}", s.context());
}

/// Umbral Horror Refresh: "Target 1 face-up monster whose current ATK is different than its original ATK; its ATK becomes
/// its original ATK, and if it does, gain LP equal to the change in ATK." Dark Blade with Axe of Despair (2800) goes back
/// to 1800: I gain 1000.
#[test]
fn umbral_horror_refresh_resets_the_atk_and_gains_the_change() {
    let refresh = card("Umbral Horror Refresh");
    let Some(mut s) = field(&[hand(0, refresh), hand(0, AXE_OF_DESPAIR), mon(0, DARK_BLADE)]) else { return };
    s.run(&[Activate(AXE_OF_DESPAIR), Activate(refresh)]).unwrap();
    clean(&s);
    assert_eq!((s.attack_of(0, DARK_BLADE), s.lp(0)), (Some(1800), 9000), "{}", s.context());
}
