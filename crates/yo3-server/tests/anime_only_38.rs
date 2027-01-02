//! Anime-only cards, group 38 (rows 8951-8976 of engine/added): ZEXAL's fourth, Cathy Katherine's cats, Trey's and
//! Mizar's. These cards exist only in the anime, so every duel plays with anime cards on (`Scenario::start_anime_field`).
//! Each effect goes through the real core with both seats' client models checked after every step (`duelcheck::scenario`).
//! Every Trap is Set first, and neither player has a Battle Phase in turn 1, so team 0's attacks wait for turn 3. A Trap
//! given to a team's plan with `Chain` is used at the first chance it is offered.
//! Three overrides (`engine/overrides/`): Ergosphere wants its dragon face-up, Dragon King's Demise counts the ATK the
//! Dragons had on the field, and Catnip Turbine goes only on a monster of its player's.
//! Left out of the batch, having nothing to work with here: Chronomaly Resonance, Palenque Sarcophagus, Heart of Stone,
//! Thunder Pot and Orichalcum Mirage (no "Chronomaly" monster), Number Lifter, Atlandis Invitation, Tachyon Drive, Tachyon
//! Cannon and Tachyon Unit (all Xyz Monsters' support) and Galaxy Rebirth (no "Galaxy" monster).
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

// The game's own cards.
const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 Beast-Warrior, 2000/100, no effect
const DARK_BLADE: u16 = 5581; // Level 4 Warrior, 1800/1500, vanilla
const KATTAPILLAR: u16 = 4505; // 250/300, vanilla
const SUMMONED_SKULL: u16 = 4028; // Level 6, 2500/1200, vanilla
const BLUE_EYES: u16 = 4007; // a Level 8 Dragon, 3000/2500
const OOKAZI: u16 = 4352; // 800 damage to the opponent
const AXE_OF_DESPAIR: u16 = 4310; // +1000 ATK
const MST: u16 = 4909; // Mystical Space Typhoon
const MIRROR_FORCE: u16 = 4887;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn mon_set(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterSet, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }

/// An anime-cards duel at 8000 LP, each Deck of 40 filler cards.
fn field(spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_anime_field(&dir, 7, 8000, decks, spawns).unwrap();
    // Hand-size discards take Feral Imps and no other card, for both players.
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    Some(s)
}

/// The same with one more card in team 0's Deck, under the fillers the first turns draw: an effect finds it there.
fn field_with(in_deck: u16, spawns: &[Spawn]) -> Option<Scenario> {
    let mut spawns = spawns.to_vec();
    spawns.extend([FILLER; 10].into_iter().chain([in_deck]).map(|cid| Spawn { team: 0, place: Deck, cid }));
    field(&spawns)
}

fn deck(s: &Scenario, team: usize) -> u64 {
    s.state()[team]["deck"].as_u64().unwrap()
}

// ---------------------------------------------------------------------------------------------------------------
// Cathy Katherine's cats
// ---------------------------------------------------------------------------------------------------------------

/// Stray Cat: "When this card is Normal Summoned: You can Special Summon 1 "Stray Cat" from your hand."
#[test]
fn stray_cat_brings_another_from_the_hand() {
    let cat = card("Stray Cat");
    let Some(mut s) = field(&[hand(0, cat), hand(0, cat)]) else { return };
    s.run(&[Summon(cat), Chain(cat)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", cat), s.count(0, "hand", cat)), (2, 0), "{}", s.context());
}

/// Stray Cat: "When this card is destroyed by battle and sent to the Graveyard: You can Special Summon 1 "Monster Cat" from
/// your hand, Deck or Graveyard." Monster Cat: "If this card is Special Summoned by the effect of "Stray Cat": Destroy all
/// Level 4 or lower monsters your opponent controls, and if you do, inflict 800 damage to your opponent for each". Two
/// Level 4 monsters fall for 1600; Summoned Skull (Level 6) stays.
#[test]
fn stray_cat_falls_and_monster_cat_clears_the_low_levels() {
    let [stray, monster] = ["Stray Cat", "Monster Cat"].map(card);
    let spawns = [mon(0, stray), mon(1, WARWOLF), mon(1, DARK_BLADE), mon(1, SUMMONED_SKULL)];
    let Some(mut s) = field_with(monster, &spawns) else { return };
    s.run_both([&[Chain(stray)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", monster), s.count(1, "mzone", SUMMONED_SKULL)), (1, 1), "{}", s.context());
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(1, "grave", DARK_BLADE), s.lp(1)), (1, 1, 8000 - 1600), "{}", s.context());
}

/// Monster Cat: "Once per turn: You can target 1 "Stray Cat" or "Stray Cat Girl" in your Graveyard; add that target to your
/// hand."
#[test]
fn monster_cat_takes_a_stray_cat_back() {
    let [monster, girl] = ["Monster Cat", "Stray Cat Girl"].map(card);
    let Some(mut s) = field(&[mon(0, monster), grave(0, girl)]) else { return };
    s.run(&[Activate(monster)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", girl), s.count(0, "grave", girl)), (1, 0), "{}", s.context());
}

/// Cat Girl: "When this card is Normal Summoned: You can Special Summon 1 "Stray Cat Girl" from your hand or Graveyard."
#[test]
fn cat_girl_brings_stray_cat_girl_from_the_graveyard() {
    let [girl, stray] = ["Cat Girl", "Stray Cat Girl"].map(card);
    let Some(mut s) = field(&[hand(0, girl), grave(0, stray)]) else { return };
    s.run(&[Summon(girl), Chain(girl)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", stray), 1, "{}", s.context());
}

/// Cat Girl: "Your opponent cannot change the battle positions of their monsters."
#[test]
fn cat_girl_keeps_the_opponents_positions() {
    let girl = card("Cat Girl");
    let Some(mut s) = field(&[mon(0, girl), mon(1, DARK_BLADE)]) else { return };
    assert!(s.run_both([&[], &[Reposition(DARK_BLADE)]]).is_err(), "team 1 changed a position: {}", s.context());
    clean(&s);
}

/// Stray Cat Girl: "When an opponent's monster declares an attack: You can Tribute 1 Level 1 Beast-Type monster; Special
/// Summon this card from your hand. This Attack Position card cannot be destroyed by battle."
#[test]
fn stray_cat_girl_comes_for_a_tributed_cat() {
    let [stray, girl] = ["Stray Cat", "Stray Cat Girl"].map(card);
    let Some(mut s) = field(&[mon(0, stray), hand(0, girl), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(girl)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", girl), s.count(0, "grave", stray)), (1, 1), "{}", s.context());
}

/// Inviting Cat: "Add 1 "Cat Girl" or "Stray Cat" monster from your Deck to your hand."
#[test]
fn inviting_cat_finds_cat_girl() {
    let [inviting, girl] = ["Inviting Cat", "Cat Girl"].map(card);
    let Some(mut s) = field_with(girl, &[hand(0, inviting)]) else { return };
    s.run(&[Activate(inviting)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", girl), 1, "{}", s.context());
}

/// Cat Meeting: "When a "Neko" or "Cat" monster is Normal Summoned: You can Special Summon 1 Level 3 or lower "Neko" or
/// "Cat" monster from your hand." Cat Girl's Normal Summon brings Monster Cat (Level 1), whose own effect needs Stray Cat's.
#[test]
fn cat_meeting_brings_a_low_level_cat() {
    let [meeting, girl, monster] = ["Cat Meeting", "Cat Girl", "Monster Cat"].map(card);
    let Some(mut s) = field(&[hand(0, meeting), hand(0, girl), hand(0, monster), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(meeting), Summon(girl), Chain(meeting)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", monster), s.count(1, "mzone", WARWOLF)), (1, 1), "{}", s.context());
}

/// Mysterious Cat Transformation: "If a "Stray Cat" you control is destroyed by battle: Special Summon 1 "Monster Cat" from
/// your hand, Deck, or Graveyard." Not by Stray Cat's effect, so nothing of team 1's is destroyed.
#[test]
fn mysterious_cat_transformation_brings_monster_cat() {
    let [change, stray, monster] = ["Mysterious Cat Transformation", "Stray Cat", "Monster Cat"].map(card);
    let Some(mut s) = field(&[set(0, change), mon(0, stray), grave(0, monster), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(change)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", monster), s.count(0, "grave", change)), (1, 1), "{}", s.context());
}

/// Cat World: "All "Cat Girl" and "Stray Cat" monsters on the field gain ATK equal to their original ATK." Monster Cat is
/// neither.
#[test]
fn cat_world_doubles_the_cats() {
    let [world, girl, stray] = ["Cat World", "Cat Girl", "Stray Cat Girl"].map(card);
    let Some(mut s) = field(&[hand(0, world), mon(0, girl), mon(0, stray), mon(0, DARK_BLADE)]) else { return };
    s.run(&[Activate(world)]).unwrap();
    clean(&s);
    assert_eq!((s.attack_of(0, girl), s.attack_of(0, stray), s.attack_of(0, DARK_BLADE)), (Some(2400), Some(1200), Some(1800)), "{}", s.context());
}

/// Counter Meowsure: "When a Trap Card you control is destroyed: Target 1 Spell/Trap your opponent controls; destroy it, then
/// the ATK of 1 "Neko" or "Cat" monster you control is doubled, until the End Phase." Team 1's Mystical Space Typhoon
/// destroys my Mirror Force; their other Set card goes.
#[test]
fn counter_meowsure_answers_a_destroyed_trap() {
    let [meowsure, girl] = ["Counter Meowsure", "Cat Girl"].map(card);
    let spawns = [set(0, MIRROR_FORCE), set(0, meowsure), mon(0, girl), hand(1, MST), set(1, AXE_OF_DESPAIR)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, MIRROR_FORCE), (0, girl), (1, AXE_OF_DESPAIR), (0, FILLER), (1, FILLER)]);
    s.run_both([&[Chain(meowsure)], &[Activate(MST)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", MIRROR_FORCE), s.count(1, "grave", AXE_OF_DESPAIR)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, girl), Some(2400), "{}", s.context());
}

/// Cat Food: "Tribute 1 "Stray Cat"; Special Summon 1 "Stray Cat Girl" from your hand, Deck, or Graveyard in face-up Attack
/// Position."
#[test]
fn cat_food_turns_stray_cat_into_stray_cat_girl() {
    let [food, stray, girl] = ["Cat Food", "Stray Cat", "Stray Cat Girl"].map(card);
    let Some(mut s) = field_with(girl, &[hand(0, food), mon(0, stray)]) else { return };
    s.run(&[Activate(food)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", girl), s.count(0, "grave", stray)), (1, 1), "{}", s.context());
}

/// Catnip Turbine: "Equip only to a "Neko" or "Cat" monster you control. It gains 1200 ATK, but it cannot target monsters
/// your opponent controls for attacks."
#[test]
fn catnip_turbine_strengthens_a_cat_that_attacks_no_monster() {
    let [turbine, girl] = ["Catnip Turbine", "Cat Girl"].map(card);
    let Some(mut s) = field(&[hand(0, turbine), mon(0, girl), mon(1, KATTAPILLAR)]) else { return };
    s.run(&[Activate(turbine)]).unwrap();
    assert_eq!(s.attack_of(0, girl), Some(2400), "{}", s.context());
    assert!(s.run(&[EndTurn, Attack(girl)]).is_err(), "Cat Girl attacked a monster: {}", s.context());
    clean(&s);
}

/// Catnip Turbine: "a "Neko" or "Cat" monster you control", not the opponent's (`engine/overrides/c100000183.lua`).
#[test]
fn catnip_turbine_stays_off_the_opponents_cat() {
    let [turbine, girl] = ["Catnip Turbine", "Cat Girl"].map(card);
    let Some(mut s) = field(&[hand(0, turbine), mon(1, girl)]) else { return };
    assert!(s.run(&[Activate(turbine)]).is_err(), "equipped to team 1's Cat Girl: {}", s.context());
}

/// Gold Coins for Cats: "During damage calculation, if a Beast-Type monster you control battles an opponent's monster: Your
/// monster gains ATK equal to half the ATK of the opponent's monster". Cat Girl (1200 + 1000) beats Warwolf (2000).
#[test]
fn gold_coins_for_cats_adds_half_the_opponents_atk() {
    let [coins, girl] = ["Gold Coins for Cats", "Cat Girl"].map(card);
    let Some(mut s) = field(&[set(0, coins), mon(0, girl), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(coins)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 8000 - 200), "{}", s.context());
}

/// Cat Confusion: "When an opponent's monster declares an attack, if you control a Beast-Type monster: Return the attacking
/// monster to the hand."
#[test]
fn cat_confusion_returns_the_attacker() {
    let [confusion, girl] = ["Cat Confusion", "Cat Girl"].map(card);
    let Some(mut s) = field(&[set(0, confusion), mon(0, girl), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(confusion)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "hand", WARWOLF), s.count(1, "mzone", WARWOLF), s.lp(0)), (1, 0, 8000), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Trey's cards
// ---------------------------------------------------------------------------------------------------------------

/// Sunken Kingdom: "All WATER monsters gain 300 ATK." (Its "Chronomaly" half has no monster here.)
#[test]
fn sunken_kingdom_strengthens_water_monsters() {
    let [kingdom, fisherman] = ["Sunken Kingdom", "The Legendary Fisherman"].map(card);
    let Some(mut s) = field(&[hand(0, kingdom), mon(0, fisherman), mon(0, DARK_BLADE)]) else { return };
    s.run(&[Activate(kingdom)]).unwrap();
    clean(&s);
    assert_eq!((s.attack_of(0, fisherman), s.attack_of(0, DARK_BLADE)), (Some(1850 + 300), Some(1800)), "{}", s.context());
}

/// Antikythira Gear: "When an opponent's monster declares a direct attack, if your opponent controls 2 or more face-up
/// monsters: Target 1 Attack Position monster your opponent controls, except the attacking monster; take control of that
/// target, and if you do, change it to Defense Position." I take Aqua Madoor, whose 2000 DEF holds when Warwolf attacks it.
#[test]
fn antikythira_gear_takes_the_monster_that_is_not_attacking() {
    let [gear, madoor] = ["Antikythira Gear", "Aqua Madoor"].map(card);
    let Some(mut s) = field(&[set(0, gear), mon(1, WARWOLF), mon(1, madoor)]) else { return };
    s.run_both([&[Chain(gear)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", madoor), s.count(1, "mzone", WARWOLF)), (1, 1), "{}", s.context());
}

/// Chronomaly Ley Line Power: "When a monster Special Summoned during this Battle Phase battles another monster: Switch the
/// battling monsters' ATK during the Damage Step only." Stray Cat Girl comes at Warwolf's first attack by tributing my Cat;
/// the replayed attack finds her, and she (600) hits back with 2000.
#[test]
fn chronomaly_ley_line_power_switches_the_atk() {
    let [ley, stray, girl] = ["Chronomaly Ley Line Power", "Stray Cat", "Stray Cat Girl"].map(card);
    let Some(mut s) = field(&[set(0, ley), mon(0, stray), hand(0, girl), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(girl), Chain(ley)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 8000 - 1400), "{}", s.context());
}

/// Stonehenge Shield: "Activate this card by targeting 1 monster on the field whose original ATK is 3000 or more. That
/// target's ATK becomes 0, it cannot attack and its effects are negated."
#[test]
fn stonehenge_shield_stops_a_3000_atk_monster() {
    let shield = card("Stonehenge Shield");
    let Some(mut s) = field(&[set(0, shield), mon(1, BLUE_EYES)]) else { return };
    s.run(&[EndTurn, Activate(shield)]).unwrap();
    assert_eq!(s.attack_of(1, BLUE_EYES), Some(0), "{}", s.context());
    assert!(s.run_both([&[], &[Attack(BLUE_EYES)]]).is_err(), "Blue-Eyes attacked: {}", s.context());
    clean(&s);
}

/// Stone Bola: "When an opponent's monster declares an attack: Target that monster; negate the attack, and if you do, that
/// target cannot attack during your opponent's next Battle Phase."
#[test]
fn stone_bola_stops_this_attack_and_the_next_turns() {
    let bola = card("Stone Bola");
    let Some(mut s) = field(&[set(0, bola), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(bola)], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!(s.lp(0), 8000, "{}", s.context());
    assert!(s.run_both([&[], &[EndTurn, Attack(WARWOLF)]]).is_err(), "Warwolf attacked in its next turn: {}", s.context());
    clean(&s);
    assert_eq!(s.lp(0), 8000, "{}", s.context());
}

/// Final Prophecy: "When an opponent's Trap Card is activated: You can flip this card face-up and destroy 1 Equip Card you
/// control; negate the effect of that Trap Card, and if you do, destroy it. During your next Standby Phase: Inflict damage
/// to both players equal to the change in ATK of the equipped monster". Mirror Force is negated for Axe of Despair (1000).
#[test]
fn final_prophecy_negates_a_trap_and_burns_both_later() {
    let prophecy = card("Final Prophecy");
    let spawns = [set(0, prophecy), hand(0, AXE_OF_DESPAIR), mon(0, DARK_BLADE), set(1, MIRROR_FORCE)];
    let Some(mut s) = field(&spawns) else { return };
    s.run_both([&[Activate(AXE_OF_DESPAIR), EndTurn, Attack(DARK_BLADE), Chain(prophecy), EndTurn, EndTurn], &[ChainOnAttack(MIRROR_FORCE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", DARK_BLADE), s.count(1, "grave", MIRROR_FORCE)), (1, 1), "{}", s.context());
    assert_eq!((s.lp(0), s.count(0, "grave", prophecy)), (8000 - 1000, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Mizar's cards
// ---------------------------------------------------------------------------------------------------------------

/// Ergosphere: "If you control "Schwarzschild Limit Dragon": Add 1 "Schwarzschild Limit Dragon" from your Deck to your
/// hand."
#[test]
fn ergosphere_finds_a_second_schwarzschild_limit_dragon() {
    let [sphere, dragon] = ["Ergosphere", "Schwarzschild Limit Dragon"].map(card);
    let Some(mut s) = field_with(dragon, &[hand(0, sphere), mon(0, dragon)]) else { return };
    s.run(&[Activate(sphere)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", dragon), 1, "{}", s.context());
}

/// A Set dragon shows nobody it is there: Ergosphere waits for a face-up one (`engine/overrides/c511002875.lua`).
#[test]
fn ergosphere_wants_its_dragon_face_up() {
    let [sphere, dragon] = ["Ergosphere", "Schwarzschild Limit Dragon"].map(card);
    let Some(mut s) = field_with(dragon, &[hand(0, sphere), mon_set(0, dragon)]) else { return };
    assert!(s.run(&[Activate(sphere)]).is_err(), "activated with a Set dragon: {}", s.context());
}

/// Tachyon Refresh: "Target 1 monster you control; banish it, then return it to the field." Dark Blade loses Axe of Despair.
#[test]
fn tachyon_refresh_gives_a_fresh_monster_back() {
    let refresh = card("Tachyon Refresh");
    let Some(mut s) = field(&[set(0, refresh), hand(0, AXE_OF_DESPAIR), mon(0, DARK_BLADE)]) else { return };
    s.run(&[Activate(AXE_OF_DESPAIR), EndTurn, Activate(refresh)]).unwrap();
    clean(&s);
    assert_eq!((s.attack_of(0, DARK_BLADE), s.count(0, "grave", AXE_OF_DESPAIR)), (Some(1800), 1), "{}", s.context());
}

/// Galaxy Wrath: "During your Main Phase 1: Special Summon 1 Level 4 or lower Dragon-Type monster from your hand. You cannot
/// conduct your Battle Phase the turn you activate this card."
#[test]
fn galaxy_wrath_summons_a_low_level_dragon_and_ends_the_attacks() {
    let [wrath, dragon] = ["Galaxy Wrath", "Alexandrite Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, wrath), hand(0, dragon)]) else { return };
    s.run_to(&[EndTurn, EndTurn], |p| p["to_bp"] == true).unwrap(); // turn 3, whose Battle Phase is open
    s.run(&[Activate(wrath)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 1, "{}", s.context());
    assert_eq!(s.prompt()["to_bp"], false, "a Battle Phase after Galaxy Wrath: {}", s.context());
}

/// Dragon King's Demise: "Tribute all monsters you control, and if you do, inflict damage to both players equal to the
/// combined ATK of all Dragon-Type monsters Tributed this way." Blue-Eyes with Axe of Despair counts 4000, not its
/// printed 3000 (`engine/overrides/c511001100.lua`), Dark Blade nothing.
#[test]
fn dragon_kings_demise_burns_both_by_the_dragons_atk() {
    let demise = card("Dragon King's Demise");
    let spawns = [hand(0, demise), hand(0, AXE_OF_DESPAIR), mon(0, BLUE_EYES), mon(0, DARK_BLADE)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, BLUE_EYES), (0, FILLER), (1, FILLER)]);
    s.run(&[Activate(AXE_OF_DESPAIR), Activate(demise)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", BLUE_EYES), s.count(0, "grave", DARK_BLADE)), (1, 1), "{}", s.context());
    assert_eq!((s.lp(0), s.lp(1)), (4000, 4000), "{}", s.context());
}

/// With no monster there is nothing to Tribute.
#[test]
fn dragon_kings_demise_needs_a_monster() {
    let demise = card("Dragon King's Demise");
    let Some(mut s) = field(&[hand(0, demise)]) else { return };
    assert!(s.run(&[Activate(demise)]).is_err(), "activated with no monster: {}", s.context());
}

/// Card of the Dragon King: "Tribute all Dragon-Type monsters you control, and if you do, you take damage equal to the
/// combined ATK of those monsters, also draw 1 card for each monster Tributed this way."
#[test]
fn card_of_the_dragon_king_draws_for_each_dragon() {
    let cards = card("Card of the Dragon King");
    let Some(mut s) = field(&[hand(0, cards), mon(0, BLUE_EYES), mon(0, card("Alexandrite Dragon")), mon(0, DARK_BLADE)]) else { return };
    let before = deck(&s, 0);
    s.run(&[Activate(cards)]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), deck(&s, 0), s.count(0, "mzone", DARK_BLADE)), (8000 - 5000, before - 2, 1), "{}", s.context());
}

/// Damage Rebound: "When an effect that would inflict damage to a player(s) is activated: That damage becomes 0, and if it
/// does, your opponent shuffles 1 face-up card they control into the Deck, then, if that card was a monster on the field,
/// inflict damage to your opponent equal to its ATK on the field." Ookazi costs team 1 Warwolf and 2000.
#[test]
fn damage_rebound_turns_the_damage_on_a_monsters_atk() {
    let rebound = card("Damage Rebound");
    let Some(mut s) = field(&[set(0, rebound), mon(1, WARWOLF), hand(1, OOKAZI)]) else { return };
    s.prefer(&[(1, WARWOLF), (0, FILLER), (1, FILLER)]);
    s.run_both([&[Chain(rebound)], &[Activate(OOKAZI)]]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), s.lp(1), s.count(1, "mzone", WARWOLF)), (8000, 8000 - 2000, 0), "{}", s.context());
}

/// Damage Alteration: "If you would take damage from a card effect: Activate this card; that damage becomes 0, then Special
/// Summon 1 monster from your Deck with ATK equal to the damage you would have taken." Ookazi's 800 brings an 800 ATK
/// monster: Mystical Elf.
#[test]
fn damage_alteration_summons_a_monster_of_the_damages_atk() {
    let [alteration, elf] = ["Damage Alteration", "Mystical Elf"].map(card);
    let Some(mut s) = field_with(elf, &[set(0, alteration), hand(1, OOKAZI)]) else { return };
    s.run_both([&[Chain(alteration)], &[Activate(OOKAZI)]]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), s.count(0, "mzone", elf)), (8000, 1), "{}", s.context());
}
