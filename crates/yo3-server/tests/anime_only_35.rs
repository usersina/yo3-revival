//! Anime-only cards, group 35 (rows 8830-8866 of engine/added/cards.tsv): the first of ZEXAL's, Yuma Tsukumo's cards
//! (the anime's texts). These cards exist only in the anime, so every duel plays with anime cards on
//! (`Scenario::start_anime_field`). Each effect goes through the real core with both seats' client models checked after
//! every step (`duelcheck::scenario`). Every Trap is Set first, and neither player has a Battle Phase in turn 1, so team 0's
//! attacks wait for turn 3. A Trap given to a team's plan with `Chain` is used at the first chance it is offered.
//! Covered: the cards the per-card fuzz flagged (Gagaga Guardian, Revenge Attack, Comeback, Extra Blast, Double Tension,
//! Flash Effect, Double Bind, Reserve Cyclone, Pixie Gong, and Guard Robe Exchange's damage: the random duels never gave them what they wait for), the
//! signature cards (the Statues and Statue Zone, Plus Star 123, Three Card Summon), Flip Flap (a Lua error in the count before the batch), Giant Hunter (the card tool's case at ∞,
//! in `infinite_lp.rs` too) and the seeded sample (Clear Robe, Gamusharush, Golden Form, Guts Guard, Release Lease,
//! Reservation Reward, Vector Change).
//! The fuzz's one failing duel (Mystical Donator, seed 95335) was another card's: the Boss Duel's Don Thousand/Spell A
//! copied Rose Curse after its event had passed, and Rose Curse's script stopped on a Lua error. `engine/overrides/
//! c95000023.lua` ends such a copy without an effect; the fuzz of that seed passes.
//! Double Bind was never offered: it waits for an event that only the stats-changed procedure raises, which its script
//! never turned on. `engine/overrides/c511027048.lua` turns it on.
//! The live check (2026-12-22, an NPC duel against Kaiba with --duel-field) found the Statues' Special Summon asking for a
//! position: their text says face-up Attack Position, and `c511000703.lua`/`c511000704.lua` now summon them so.
//! Left out of the batch: the seven cards that read Xyz Monsters (Utopia Sword, Utopian Hope, Numbers Evocation, Numbers
//! Impact, Gagagamirror, Overlay Banish) or the Kurivolt Tokens of an Xyz Monster (Voltage Summon), and V Call, whose
//! "V" monsters (V Salamander, Number C39: Utopia Ray V, V-LAN Hydra) are all an Xyz Monster's or a Link's.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

// The game's own cards.
const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_BLADE: u16 = 5581; // Level 4 Warrior, 1800/1500, vanilla
const MYSTICAL_ELF: u16 = 4008; // 800/2000, vanilla
const MILLENNIUM_SHIELD: u16 = 4368; // 0/3000, vanilla
const CELTIC_GUARDIAN: u16 = 4047; // 1400/1200, vanilla
const THUNDER_KID: u16 = 4217; // 700/600, vanilla
const KATTAPILLAR: u16 = 4505; // 250/300, vanilla
const SANGAN: u16 = 4054; // a Level 3 monster
const MUMMY: u16 = 5420; // Giant Axe Mummy: Level 5, 1700/2000
const DIAN_KETO: u16 = 4348; // gain 1000 LP
const FISSURE: u16 = 4835; // destroy the opponent's face-up monster with the lowest ATK
const SHRINK: u16 = 5355; // a Quick-Play Spell: a monster's original ATK halved this turn
const RUSH_RECKLESSLY: u16 = 4905; // a Quick-Play Spell: a monster gains 700 ATK this turn
const SNATCH_STEAL: u16 = 4898;
const CHANGE_OF_HEART: u16 = 4860;
const MIRROR_FORCE: u16 = 4887;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn mon_def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// An anime-cards duel at 8000 LP, each Deck of one filler card: team 0's has `bottom` at its very bottom (out of the
/// opening hand and the first draws), for a card an effect fetches from the Deck.
fn field(bottom: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let mine: Vec<u16> = bottom.iter().copied().chain(std::iter::repeat_n(FILLER, 40 - bottom.len())).collect();
    let decks = [(&mine[..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_anime_field(&dir, 7, 8000, decks, spawns).unwrap();
    // Hand-size discards take Feral Imps and no other card, for both players.
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    Some(s)
}

// ---------------------------------------------------------------------------------------------------------------
// The cards the per-card fuzz flagged
// ---------------------------------------------------------------------------------------------------------------

/// Gagaga Guardian: "When an opponent's monster declares a direct attack: You can Special Summon this card from your hand
/// in face-up Defense Position." Team 1's Warwolf attacks directly in turn 2: Gagaga Guardian (0/2000) comes from the hand
/// in Defense Position, and the attack (replayed on it, or stopped) does no damage.
#[test]
fn gagaga_guardian_comes_from_the_hand_at_a_direct_attack() {
    let guardian = card("Gagaga Guardian");
    let Some(mut s) = field(&[], &[hand(0, guardian), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(guardian)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", guardian), s.position_of(0, guardian)), (1, Some(4)), "{}", s.context());
    assert_eq!(s.lp(0), 8000, "no damage: {}", s.context());
}

/// Revenge Attack: "If a monster you control attacks an opponent's monster and the opponent's monster is not destroyed by
/// battle at the end of the Damage Step: Your monster can attack once again, and it gains 1000 ATK." Dark Blade (1800)
/// attacks Mystical Elf (DEF 2000) and bounces off (200 to me); with 2800 its second attack destroys the Elf.
#[test]
fn revenge_attack_gives_a_second_attack_with_1000_more_atk() {
    let revenge = card("Revenge Attack");
    let Some(mut s) = field(&[], &[set(0, revenge), mon(0, DARK_BLADE), mon_def(1, MYSTICAL_ELF)]) else { return };
    s.run(&[Attack(DARK_BLADE), Chain(revenge), Attack(DARK_BLADE)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", MYSTICAL_ELF), 1, "the second attack destroyed it: {}", s.context());
    assert_eq!((s.lp(0), s.attack_of(0, DARK_BLADE)), (8000 - 200, Some(2800)), "{}", s.context());
}

/// Double Tension: "When a monster you control declares a second attack on the same turn: That monster's ATK is doubled,
/// during the Damage Step only." Revenge Attack gives Dark Blade its second attack (2800) on Millennium Shield (DEF
/// 3000): doubled to 5600 it destroys the Shield, which 2800 alone would not.
#[test]
fn double_tension_doubles_the_atk_of_a_second_attack() {
    let [revenge, tension] = ["Revenge Attack", "Double Tension"].map(card);
    let spawns = [set(0, revenge), set(0, tension), mon(0, DARK_BLADE), mon_def(1, MILLENNIUM_SHIELD)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.run(&[Attack(DARK_BLADE), Chain(revenge), Attack(DARK_BLADE), Chain(tension)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", MILLENNIUM_SHIELD), 1, "destroyed by the doubled attack: {}", s.context());
    assert_eq!(s.lp(0), 8000 - 1200, "only the first attack bounced: {}", s.context());
}

/// Flash Effect: "During the Battle Phase, when a monster effect is activated on the field: Target that monster; during this
/// Battle Phase, it gains 800 ATK, but the effects of all Effect Monsters on the field are negated." Gate Defender (0/2000,
/// Attack Position) negates team 1's attack, and I answer it with Flash Effect: the negation is gone, Gate Defender has
/// 800 ATK, and Warwolf (2000) destroys it for 1200.
#[test]
fn flash_effect_negates_a_monster_effect_in_battle_and_gives_it_800() {
    let [flash, gate] = ["Flash Effect", "Gate Defender"].map(card);
    let Some(mut s) = field(&[], &[set(0, flash), mon(0, gate), mon(1, WARWOLF)]) else { return };
    s.run_both([&[ChainTo(flash, gate)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", gate), 1, "the attack went on: {}", s.context());
    assert_eq!(s.lp(0), 8000 - (2000 - 800), "{}", s.context());
}

/// Double Bind: "Target 1 monster you control whose ATK was decreased this turn; during this turn's Battle Phase, that
/// target's ATK is doubled." Shrink halves Dark Blade to 900; Double Bind doubles that to 1800 in the Battle Phase, so it
/// destroys Celtic Guardian (1400) for 400, where 900 would have lost.
#[test]
fn double_bind_doubles_a_lowered_atk_in_the_battle_phase() {
    let bind = card("Double Bind");
    let spawns = [set(0, bind), hand(0, SHRINK), mon(0, DARK_BLADE), mon(1, CELTIC_GUARDIAN)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.prefer(&[(0, DARK_BLADE), (0, FILLER), (1, FILLER)]);
    s.run(&[EndTurn, Activate(SHRINK), Chain(bind), Attack(DARK_BLADE)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", CELTIC_GUARDIAN), 1, "{}", s.context());
    assert_eq!((s.lp(0), s.lp(1)), (8000, 8000 - 400), "{}", s.context());
}

/// Reserve Cyclone: "When control of 1 monster you control changes to your opponent and that monster is Tributed: Target 1
/// Spell/Trap your opponent controls; destroy it." Team 1 takes my Dark Blade with Change of Heart and Tributes it for Giant
/// Axe Mummy; Reserve Cyclone destroys team 1's Set Mirror Force.
#[test]
fn reserve_cyclone_destroys_a_spell_or_trap_when_my_stolen_monster_is_tributed() {
    let cyclone = card("Reserve Cyclone");
    let spawns = [set(0, cyclone), mon(0, DARK_BLADE), hand(1, CHANGE_OF_HEART), hand(1, MUMMY), set(1, MIRROR_FORCE)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.prefer(&[(0, DARK_BLADE), (1, MIRROR_FORCE), (0, FILLER), (1, FILLER)]);
    s.run_both([&[Chain(cyclone)], &[Activate(CHANGE_OF_HEART), Summon(MUMMY)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", DARK_BLADE), s.count(1, "mzone", MUMMY)), (1, 1), "{}", s.context());
    assert_eq!(s.count(1, "grave", MIRROR_FORCE), 1, "destroyed by Reserve Cyclone: {}", s.context());
}

/// Pixie Gong: "When you take battle damage from a direct attack: Special Summon 1 Level 3 or lower "Pixie" or "Fairy"
/// monster from your Deck in face-up Attack Position." Warwolf's direct attack (2000) brings Joe the Pixie from the Deck.
#[test]
fn pixie_gong_summons_a_pixie_from_the_deck_after_a_direct_attack() {
    let [gong, joe] = ["Pixie Gong", "Joe the Pixie"].map(card);
    let Some(mut s) = field(&[joe], &[set(0, gong), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(gong)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", joe), s.position_of(0, joe)), (1, Some(1)), "{}", s.context());
    assert_eq!(s.lp(0), 6000, "{}", s.context());
}

/// Extra Blast: "When an opponent's monster is destroyed by a card effect: Inflict 500 damage to your opponent." Fissure
/// destroys team 1's Warwolf.
#[test]
fn extra_blast_burns_500_when_the_opponents_monster_is_destroyed_by_an_effect() {
    let blast = card("Extra Blast");
    let Some(mut s) = field(&[], &[set(0, blast), hand(0, FISSURE), mon(1, WARWOLF)]) else { return };
    s.run(&[EndTurn, Activate(FISSURE), Chain(blast)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 8000 - 500), "{}", s.context());
}

/// Comeback: "Target 1 face-up monster your opponent controls that you own; take control of it." Team 1 took Dark Blade
/// with Snatch Steal; Comeback takes it back.
#[test]
fn comeback_takes_back_my_own_monster() {
    let comeback = card("Comeback");
    let Some(mut s) = field(&[], &[hand(0, comeback), mon(0, DARK_BLADE), hand(1, SNATCH_STEAL)]) else { return };
    s.prefer(&[(0, DARK_BLADE), (1, DARK_BLADE), (0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn, Activate(comeback)], &[Activate(SNATCH_STEAL)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", DARK_BLADE), s.count(1, "mzone", DARK_BLADE)), (1, 0), "{}", s.context());
}

/// Guard Robe Exchange: "The equipped monster gains 500 ATK. When the equipped monster's ATK is changed by another card
/// effect: You can inflict damage to your opponent equal to the change in ATK." Dark Blade, equipped (2300), gains 700
/// from Rush Recklessly: 700 damage to team 1.
#[test]
fn guard_robe_exchange_burns_the_change_in_atk() {
    let robe = card("Guard Robe Exchange");
    let Some(mut s) = field(&[], &[hand(0, robe), hand(0, RUSH_RECKLESSLY), mon(0, DARK_BLADE)]) else { return };
    s.prefer(&[(0, DARK_BLADE), (0, FILLER), (1, FILLER)]);
    s.run(&[Activate(robe), Activate(RUSH_RECKLESSLY)]).unwrap();
    clean(&s);
    assert_eq!((s.attack_of(0, DARK_BLADE), s.lp(1)), (Some(1800 + 500 + 700), 8000 - 700), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The signature cards
// ---------------------------------------------------------------------------------------------------------------

/// Statue Dark Magician: "If "Statue Zone" is not on the field, you can Special Summon this card (from your hand) in face-up
/// Attack Position. This card's ATK/DEF become 0 and cannot attack." Statue Zone: "Negate the effects of face-up "Statue"
/// monsters on the field." Summoned from the hand it has 0 ATK; Statue Zone then gives it its 2500 back.
#[test]
fn statue_dark_magician_comes_from_the_hand_with_0_atk_and_statue_zone_negates_that() {
    let [statue, zone] = ["Statue Dark Magician", "Statue Zone"].map(card);
    let Some(mut s) = field(&[], &[hand(0, statue), hand(0, zone)]) else { return };
    s.run(&[SpSummon(statue)]).unwrap();
    clean(&s);
    assert_eq!((s.position_of(0, statue), s.attack_of(0, statue)), (Some(1), Some(0)), "{}", s.context());
    s.run(&[Activate(zone)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, statue), Some(2500), "its effects negated: {}", s.context());
}

/// Statue Dark Magician Girl's Special Summon is "in face-up Attack Position": a player who would rather have Defense is not
/// asked (the upstream script offered both; `engine/overrides/c511000703.lua`, and `c511000704.lua` for Statue Dark
/// Magician).
#[test]
fn the_statues_come_only_in_attack_position() {
    for name in ["Statue Dark Magician Girl", "Statue Dark Magician"] {
        let statue = card(name);
        let Some(mut s) = field(&[], &[hand(0, statue)]) else { return };
        s.prefer_position(Some(4));
        s.run(&[SpSummon(statue)]).unwrap();
        clean(&s);
        assert_eq!(s.position_of(0, statue), Some(1), "{name}: {}", s.context());
    }
}

/// Statue Dark Magician Girl with Statue Zone already on the field: its Special Summon from the hand is never offered.
#[test]
fn statue_dark_magician_girl_cannot_come_while_statue_zone_is_on_the_field() {
    let [statue, zone] = ["Statue Dark Magician Girl", "Statue Zone"].map(card);
    let Some(mut s) = field(&[], &[hand(0, statue), spell(0, zone)]) else { return };
    let err = s.run(&[SpSummon(statue)]).unwrap_err();
    assert!(err.contains("never became possible"), "{err}");
    clean(&s);
}

/// Plus Star 123: "Target 1 face-up Level 4 or lower monster you control; increase its Level by up to 3." Dark Blade
/// (Level 4) becomes Level 7, the declared 3.
#[test]
fn plus_star_123_raises_a_level_by_the_number_declared() {
    let plus = card("Plus Star 123");
    let Some(mut s) = field(&[], &[hand(0, plus), mon(0, DARK_BLADE)]) else { return };
    s.declare_number(Some(3));
    s.run(&[Activate(plus)]).unwrap();
    clean(&s);
    assert_eq!(s.level_of(0, DARK_BLADE), Some(7), "{}", s.context());
}

/// Three Card Summon: "Reveal 3 Level 4 or lower monsters with the same Level in your hand; Special Summon 1 of those
/// monsters." The opening hand's Feral Imps (Level 4): one comes to the field, and the Normal Summon is still there.
#[test]
fn three_card_summon_special_summons_one_of_three_revealed_monsters() {
    let three = card("Three Card Summon");
    let Some(mut s) = field(&[], &[hand(0, three)]) else { return };
    s.run(&[Activate(three), Summon(FILLER)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", FILLER), 2, "one Special Summoned, one Normal Summoned: {}", s.context());
}

/// Giant Hunter: "If your LP are lower than your opponent's, the ATK of the equipped monster's attack target is halved
/// until the end of the Battle Phase." Team 1 gains 1000 LP with Dian Keto; my Dark Blade (1800), equipped, attacks
/// Warwolf (2000, halved to 1000) and destroys it for 800.
#[test]
fn giant_hunter_halves_the_attack_targets_atk_when_my_lp_are_lower() {
    let hunter = card("Giant Hunter");
    let Some(mut s) = field(&[], &[hand(0, hunter), mon(0, DARK_BLADE), mon(1, WARWOLF), hand(1, DIAN_KETO)]) else { return };
    s.prefer(&[(0, DARK_BLADE), (0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn, Activate(hunter), Attack(DARK_BLADE)], &[Activate(DIAN_KETO)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
    assert_eq!((s.lp(0), s.lp(1)), (8000, 9000 - 800), "{}", s.context());
}

/// Giant Hunter with equal LP: Warwolf keeps its 2000, and Dark Blade is destroyed.
#[test]
fn giant_hunter_does_nothing_with_equal_lp() {
    let hunter = card("Giant Hunter");
    let Some(mut s) = field(&[], &[hand(0, hunter), mon(0, DARK_BLADE), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, DARK_BLADE), (0, FILLER), (1, FILLER)]);
    s.run(&[EndTurn, Activate(hunter), Attack(DARK_BLADE)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", DARK_BLADE), s.lp(0)), (1, 8000 - 200), "{}", s.context());
}

/// Flip Flap: "Target 1 Attack Position monster on the field; change its battle position." Team 1's Warwolf goes to
/// face-up Defense Position. The count before the batch listed Flip Flap among the scripts with a Lua error; with every
/// anime card of the three series in one fuzz, the error was another card's (as Mystical Donator's was here).
#[test]
fn flip_flap_changes_an_attack_position_monster_to_defense() {
    let flap = card("Flip Flap");
    let Some(mut s) = field(&[], &[hand(0, flap), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(flap)]).unwrap();
    clean(&s);
    assert_eq!(s.position_of(1, WARWOLF), Some(4), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The seeded sample
// ---------------------------------------------------------------------------------------------------------------

/// Clear Robe: "If exactly 1 monster you control (and no other cards) would leave the field: Its ATK/DEF become 0 instead."
/// Team 1's Fissure targets my only monster, Dark Blade: it stays, with 0 ATK.
#[test]
fn clear_robe_keeps_my_monster_on_the_field_with_0_atk() {
    let robe = card("Clear Robe");
    let Some(mut s) = field(&[], &[set(0, robe), mon(0, DARK_BLADE), hand(1, FISSURE)]) else { return };
    s.run_both([&[Chain(robe)], &[Activate(FISSURE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", DARK_BLADE), s.attack_of(0, DARK_BLADE)), (1, Some(0)), "{}", s.context());
}

/// Gamusharush: "When a monster you control battles an opponent's monster: Reduce the ATK of the monster you control to 0,
/// and if you do, inflict 600 damage to your opponent." Dark Blade attacks Warwolf: with 0 ATK it is destroyed (2000 to
/// me), and team 1 takes 600.
#[test]
fn gamusharush_trades_my_monsters_atk_for_600_damage() {
    let rush = card("Gamusharush");
    let Some(mut s) = field(&[], &[set(0, rush), mon(0, DARK_BLADE), mon(1, WARWOLF)]) else { return };
    s.run(&[Attack(DARK_BLADE), Chain(rush)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", DARK_BLADE), 1, "{}", s.context());
    assert_eq!((s.lp(0), s.lp(1)), (8000 - 2000, 8000 - 600), "{}", s.context());
}

/// Golden Form: "When (exactly) 1 Defense Position monster you control is changed to Attack Position: Target that monster;
/// its ATK is doubled until your next Standby Phase." Dark Blade goes from Defense to Attack Position: 3600.
#[test]
fn golden_form_doubles_a_monster_changed_to_attack_position() {
    let golden = card("Golden Form");
    let Some(mut s) = field(&[], &[set(0, golden), mon_def(0, DARK_BLADE)]) else { return };
    s.run(&[EndTurn, Reposition(DARK_BLADE), Chain(golden)]).unwrap();
    clean(&s);
    assert_eq!((s.position_of(0, DARK_BLADE), s.attack_of(0, DARK_BLADE)), (Some(1), Some(3600)), "{}", s.context());
}

/// Guts Guard: "When an opponent's monster targets a monster you control for an attack: Target 1 monster you control,
/// except the attack target; change the attack target to the targeted monster. The targeted monster cannot be destroyed by
/// battle this turn." Warwolf attacks one of my Thunder Kid and Kattapillar; the attack goes to the other, which survives
/// it, and neither is destroyed.
#[test]
fn guts_guard_moves_the_attack_to_another_monster_that_survives_it() {
    let guard = card("Guts Guard");
    let Some(mut s) = field(&[], &[set(0, guard), mon(0, THUNDER_KID), mon(0, KATTAPILLAR), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(guard)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", THUNDER_KID), s.count(0, "mzone", KATTAPILLAR)), (1, 1), "{}", s.context());
    assert!(s.lp(0) < 8000, "the battle damage still came: {}", s.context());
}

/// Release Lease: "If you control only 1 monster: Tribute that 1 monster; add 1 Level 3 monster from your Deck to your
/// hand." Dark Blade is Tributed and Sangan comes from the Deck.
#[test]
fn release_lease_tributes_my_only_monster_for_a_level_3_from_the_deck() {
    let lease = card("Release Lease");
    let Some(mut s) = field(&[SANGAN], &[hand(0, lease), mon(0, DARK_BLADE)]) else { return };
    s.run(&[Activate(lease)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", DARK_BLADE), s.count(0, "hand", SANGAN)), (1, 1), "{}", s.context());
}

/// Reservation Reward: "If a monster you control that has been targeted by a Quick-Play Spell attacks a Defense Position
/// monster, inflict piercing battle damage. Once per turn: You can reveal 1 Quick-Play Spell in your hand, then Set it. That
/// card can be activated during the turn it was Set, also the ATK of a monster targeted by that card is doubled during the
/// Battle Phase only." Rush Recklessly is Set by Reservation Reward and used at once on Dark Blade (2500); doubled to 5000
/// it pierces Mystical Elf's 2000 DEF for 3000.
#[test]
fn reservation_reward_sets_a_quick_play_that_doubles_and_pierces() {
    let reward = card("Reservation Reward");
    let spawns = [spell(0, reward), hand(0, RUSH_RECKLESSLY), mon(0, DARK_BLADE), mon_def(1, MYSTICAL_ELF)];
    let Some(mut s) = field(&[], &spawns) else { return };
    s.prefer(&[(0, DARK_BLADE), (0, FILLER), (1, FILLER)]);
    s.run(&[EndTurn, Activate(reward), Activate(RUSH_RECKLESSLY), Attack(DARK_BLADE)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", MYSTICAL_ELF), 1, "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 3000, "{}", s.context());
}

/// Vector Change: "When your opponent's monster declares an attack: Target 1 Defense Position monster your opponent
/// controls; change the attacking monster to Defense Position and the target to Attack Position." Warwolf attacks; it goes
/// to Defense Position and team 1's Mystical Elf to Attack Position.
#[test]
fn vector_change_swaps_the_attacker_and_a_defender_of_the_opponents() {
    let vector = card("Vector Change");
    let Some(mut s) = field(&[], &[set(0, vector), mon(0, DARK_BLADE), mon(1, WARWOLF), mon_def(1, MYSTICAL_ELF)]) else { return };
    s.run_both([&[Chain(vector)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.position_of(1, WARWOLF), s.position_of(1, MYSTICAL_ELF)), (Some(4), Some(1)), "{}", s.context());
}
