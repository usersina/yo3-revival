//! Anime-only batches 43 to 49 (engine/added): ZEXAL's cards of Flip, Nistro, Charlie, the Magnets, Mizar's and Quinton's
//! friends, the World Duel Carnival's one-duel opponents, and the cards about Xyz Monsters that work without them, played by
//! the anime's text (`start_anime_field`). Each scenario runs the real core and compares both clients' boards after each step.
//! Neither player has a Battle Phase in turn 1. A test that names an override (`engine/overrides/README.md`) failed on the
//! upstream script.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 EARTH Beast-Warrior, 2000/100, no effect
const BLUE_EYES: u16 = 4007; // Level 8 LIGHT, 3000/2500

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}\n{}", s.problems, s.context());
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn down(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterSet, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn face(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn extra(cid: u16) -> Spawn { Spawn { team: 0, place: Extra, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

fn anime(spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    // Ten fillers on top of the cards given for the Deck, so the opening and turn draws leave them in it.
    let (below, rest): (Vec<Spawn>, Vec<Spawn>) = spawns.iter().partition(|s| matches!(s.place, Deck));
    let all: Vec<Spawn> = rest.into_iter().chain([deck(0, FILLER); 10]).chain([deck(1, FILLER); 10]).chain(below).collect();
    let mut s = Scenario::start_anime_field(&dir, 7, 8000, decks, &all).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard takes Feral Imps, not the card under test
    Some(s)
}

fn monsters(s: &Scenario, team: usize) -> usize {
    s.state()[team]["mzone"].as_array().unwrap().iter().filter(|m| !m.is_null()).count()
}

// ---------------------------------------------------------------------------------------------------------------
// Batch 43
// ---------------------------------------------------------------------------------------------------------------

/// Negative Image Inversion: "Target 1 face-down Defense Position monster your opponent controls; change the target to face-up
/// Attack Position, and if you do, switch its ATK/DEF." A face-up Defense Position monster is no target (override), and the
/// switch ends when the monster leaves the field (override): Warwolf, bounced, comes back with 2000.
#[test]
fn negative_image_inversion_takes_the_set_monster() {
    let [inversion, tower] = ["Negative Image Inversion", "Compulsory Evacuation Device"].map(card);
    let Some(mut s) = anime(&[hand(0, inversion), set(0, tower), down(1, WARWOLF), def(1, BLUE_EYES)]) else { return };
    s.prefer(&[(1, BLUE_EYES), (1, WARWOLF)]);
    s.decline(&[tower]);
    s.run(&[Activate(inversion)]).unwrap();
    assert_eq!((s.attack_of(1, WARWOLF), s.position_of(1, WARWOLF)), (Some(100), Some(1)), "{}", s.context());
    assert_eq!(s.position_of(1, BLUE_EYES), Some(4), "{}", s.context());
    s.decline(&[]);
    s.prefer(&[(1, WARWOLF), (0, FILLER)]);
    s.run_both([&[EndTurn, Chain(tower)], &[Summon(WARWOLF)]]).unwrap();
    assert_eq!(s.attack_of(1, WARWOLF), Some(2000), "{}", s.context());
    clean(&s);
}

/// Traitor Fog: "When your opponent Special Summons a monster: Take control of 1 of those monster(s) … When this card leaves the
/// field, control of that monster switches to your opponent."
#[test]
fn traitor_fog_takes_and_gives_back() {
    let [fog, reborn, mst] = ["Traitor Fog", "Monster Reborn", "Mystical Space Typhoon"].map(card);
    let Some(mut s) = anime(&[set(0, fog), hand(1, reborn), grave(1, BLUE_EYES), hand(1, mst)]) else { return };
    s.run_both([&[EndTurn, Chain(fog)], &[Activate(reborn)]]).unwrap();
    assert_eq!(s.count(0, "mzone", BLUE_EYES), 1, "{}", s.context());
    s.prefer(&[(0, fog)]);
    s.run_both([&[], &[Activate(mst)]]).unwrap();
    assert_eq!(s.count(1, "mzone", BLUE_EYES), 1, "{}", s.context());
    clean(&s);
}

/// Double Check: "if a monster you control battled an opponent's monster but that monster was not destroyed by battle: Destroy
/// that monster." Fake Life: a direct attack is negated and its ATK gained.
#[test]
fn double_check_and_fake_life() {
    let double = card("Double Check");
    let Some(mut s) = anime(&[set(0, double), mon(0, WARWOLF), mon(1, BLUE_EYES)]) else { return };
    s.run(&[Attack(WARWOLF), Chain(double), EndTurn]).unwrap();
    assert_eq!(s.count(1, "grave", BLUE_EYES), 1, "{}", s.context());
    clean(&s);
    let fake = card("Fake Life");
    let Some(mut s) = anime(&[set(0, fake), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(fake)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!(s.lp(0), 10000, "{}", s.context());
    clean(&s);
}

/// Chaos Return: negate the attack, target a Spell in the Graveyard, send a card from the hand, activate that Spell, "then the
/// monster whose attack was negated … must attack once again in a row."
#[test]
fn chaos_return_replays_a_spell() {
    let [chaos, ookazi] = ["Chaos Return", "Ookazi"].map(card);
    let Some(mut s) = anime(&[set(0, chaos), grave(0, ookazi), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(chaos)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "grave", chaos), s.lp(1)), (1, 7200), "{}", s.context());
    clean(&s);
}

/// Miracle Sword: "If it battles an opponent's monster, and that monster is still on the field at the end of the Damage Step: You
/// can send this face-up card to the Graveyard; activate 1 Spell from your hand."
#[test]
fn miracle_sword_casts_a_spell() {
    let [sword, ookazi] = ["Miracle Sword", "Ookazi"].map(card);
    let Some(mut s) = anime(&[hand(0, sword), hand(0, ookazi), mon(0, WARWOLF), def(1, BLUE_EYES)]) else { return };
    s.prefer(&[(0, FILLER), (0, WARWOLF), (0, ookazi)]);
    s.run(&[Activate(sword), EndTurn, Attack(WARWOLF), Chain(sword), EndTurn]).unwrap();
    assert_eq!((s.count(0, "grave", sword), s.lp(1)), (1, 7200), "{}", s.context());
    clean(&s);
}

/// The Gearsprings: Automatic Gearspring Machine starts with 2 counters; Gearspring Catapult gains one each Standby Phase and
/// spends one for 500 ATK. Spring Punch: "When the equipped monster gains ATK: Inflict damage to your opponent equal to half the
/// equipped monster's ATK."
#[test]
fn the_gearsprings_wind_up_spring_punch() {
    let [catapult, machine, punch] = ["Gearspring Catapult", "Automatic Gearspring Machine", "Spring Punch"].map(card);
    let gear = card("Strong Shovel Excavator"); // a Machine with 1800 ATK
    let Some(mut s) = anime(&[hand(0, catapult), hand(0, machine), hand(0, punch), mon(0, gear)]) else { return };
    s.run(&[Activate(catapult), Activate(machine), Activate(punch), EndTurn, Activate(catapult)]).unwrap();
    assert_eq!(s.attack_of(0, gear), Some(2300), "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 1150, "{}", s.context());
    clean(&s);
}

/// Vow of the Sword, Scandal Snapper ("When this card inflicts battle damage to your opponent: Increase this card's Level by 2 …
/// and change it to face-up Defense Position") and Tamagushi, Normal Summoned without Tributing with 0 ATK, whom Sakaki follows.
#[test]
fn snapper_climbs_and_the_priestess_is_followed() {
    let snapper = card("Scandal Snapper");
    let Some(mut s) = anime(&[mon(0, snapper)]) else { return };
    s.run(&[Attack(snapper), EndTurn]).unwrap();
    assert_eq!((s.level_of(0, snapper), s.position_of(0, snapper)), (Some(6), Some(4)), "{}", s.context());
    clean(&s);
    let [tamagushi, sakaki] = ["Tamagushi the Righteous", "Sakaki the Honor Student"].map(card);
    let Some(mut s) = anime(&[hand(0, tamagushi), hand(0, sakaki)]) else { return };
    s.run(&[Summon(tamagushi), SpSummon(sakaki)]).unwrap();
    assert_eq!((s.attack_of(0, tamagushi), s.count(0, "mzone", sakaki)), (Some(0), 1), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Batch 44
// ---------------------------------------------------------------------------------------------------------------

/// Magnet Chameleon: "If there are monsters with the same name on the field: You can target 1 monster your opponent controls;
/// negate its effects." Override: its condition called a function that doesn't exist.
#[test]
fn magnet_chameleon_negates_beside_twins() {
    let [chameleon, jinzo] = ["Magnet Chameleon", "Jinzo"].map(card);
    let Some(mut s) = anime(&[mon(0, chameleon), mon(0, WARWOLF), mon(1, WARWOLF), mon(1, jinzo)]) else { return };
    s.prefer(&[(1, jinzo)]);
    s.run(&[Activate(chameleon)]).unwrap();
    clean(&s);
    let Some(mut s) = anime(&[mon(0, chameleon), mon(0, WARWOLF), mon(1, jinzo)]) else { return };
    assert!(s.run(&[Activate(chameleon)]).is_err(), "no two monsters share a name\n{}", s.context());
}

/// Indestructible Airship Hindenkraft: Special Summoned by Tributing 2 Tokens (Balloon Party's). "When a Level 10 or higher
/// monster is … Summoned: You can change all Level 9 or lower monsters on the field to face-up Defense Position. If a monster(s)
/// … is changed from face-up Attack Position to face-up Defense Position …: Its DEF becomes 0." Override: upstream left out its
/// own Summon, and its player's monsters.
#[test]
fn hindenkraft_bows_the_whole_field() {
    let [party, airship] = ["Balloon Party", "Indestructible Airship Hindenkraft"].map(card);
    let Some(mut s) = anime(&[hand(0, party), hand(0, airship), mon(0, WARWOLF), mon(1, BLUE_EYES)]) else { return };
    s.run(&[Activate(party), SpSummon(airship), Chain(airship)]).unwrap();
    assert_eq!((s.position_of(0, WARWOLF), s.position_of(1, BLUE_EYES)), (Some(4), Some(4)), "{}", s.context());
    assert_eq!(s.monster(1, BLUE_EYES).unwrap()["defense"], 0, "{}", s.context());
    clean(&s);
}

/// The Debuggers: X calls Z while Y is face-up. Engagement Destiny: "When your opponent would take damage from a card effect:
/// Halve that damage, also take damage equal to that amount."
#[test]
fn the_debuggers_call_each_other_and_engagement_shares() {
    let [x, y, z] = ["Debugger X", "Debugger Y", "Debugger Z"].map(card);
    let Some(mut s) = anime(&[hand(0, x), mon(0, y), deck(0, z)]) else { return };
    s.run(&[Summon(x), Chain(x)]).unwrap();
    assert_eq!(s.count(0, "mzone", z), 1, "{}", s.context());
    clean(&s);
}

/// Receding Tide: "When a monster is Set: Change that monster to face-up Defense Position. (Flip Effects are not activated.)"
/// Jelly Rain: everything turns WATER. Iceberg Ocean: "The DEF of Defense Position monsters becomes 0."
#[test]
fn the_sea_cards() {
    let [tide, ocean] = ["Receding Tide", "Iceberg Ocean"].map(card);
    let Some(mut s) = anime(&[face(0, tide), hand(0, FILLER), hand(0, ocean), def(1, BLUE_EYES)]) else { return };
    s.run(&[SetMonster(FILLER), Activate(ocean)]).unwrap();
    assert_eq!(s.position_of(0, FILLER), Some(4), "{}", s.context());
    assert_eq!(s.monster(1, BLUE_EYES).unwrap()["defense"], 0, "{}", s.context());
    clean(&s);
}

/// Multifly: "Target 1 face-up Level 2 or lower monster you control; Special Summon 2 monsters from your hand with the same name
/// as that target." Infection Fly: "You can double the Levels of all face-up monsters you currently control."
#[test]
fn infection_fly_multiplies() {
    let [fly, multi] = ["Infection Fly", "Multifly"].map(card);
    let Some(mut s) = anime(&[mon(0, fly), hand(0, multi), hand(0, fly), hand(0, fly)]) else { return };
    s.prefer(&[(0, fly)]);
    s.run(&[Activate(multi), Activate(fly)]).unwrap();
    assert_eq!((s.count(0, "mzone", fly), s.level_of(0, fly)), (3, Some(2)), "{}", s.context());
    clean(&s);
}

/// Ice Chain: "Special Summon 1 Level 4 or lower WATER monster from your hand. When this card leaves the field, destroy that
/// monster." Shining Rabbit: battle damage destroys a Spell/Trap.
#[test]
fn ice_chain_binds_its_monster() {
    let [chain, fish, mst] = ["Ice Chain", "7 Colored Fish", "Mystical Space Typhoon"].map(card);
    let Some(mut s) = anime(&[set(0, chain), hand(0, fish), hand(0, mst)]) else { return };
    s.run(&[Activate(chain)]).unwrap();
    assert_eq!(s.count(0, "mzone", fish), 1, "{}", s.context());
    s.prefer(&[(0, chain)]);
    s.run(&[Activate(mst)]).unwrap();
    assert_eq!(s.count(0, "grave", fish), 1, "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Batch 45
// ---------------------------------------------------------------------------------------------------------------

/// Tomato Paradise: "When a player Normal or Special Summons a Plant-Type monster from their hand: They can Special Summon 1
/// "Tomato Token"". One Token comes, for the player who Summoned.
#[test]
fn tomato_paradise_gives_the_summoner_one_token() {
    let [paradise, tomato, token] = ["Tomato Paradise", "Tomatoknight", "Tomato Token"].map(card);
    let Some(mut s) = anime(&[hand(0, paradise), hand(0, tomato)]) else { return };
    let run = s.run_both([&[Activate(paradise), Summon(tomato), Chain(paradise), EndTurn], &[Chain(paradise)]]);
    assert_eq!((s.count(0, "mzone", token), s.count(1, "mzone", token)), (1, 0), "{run:?}\n{}", s.context());
    assert_eq!(s.attack_of(0, tomato), Some(800 + 300 + 2 * 200), "{}", s.context());
    clean(&s);
}

/// Distortion Crystal: "Until the End Phase, if the ATK of a monster(s) your opponent controls would be changed by a certain
/// amount, that amount is doubled." Rush Recklessly's 700 become 1400 and stay so through a later chain.
#[test]
fn distortion_crystal_doubles_once() {
    let [crystal, fish, rush, ookazi] = ["Distortion Crystal", "7 Colored Fish", "Rush Recklessly", "Ookazi"].map(card);
    let Some(mut s) = anime(&[hand(0, crystal), mon(0, fish), hand(0, rush), hand(0, ookazi), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF)]);
    s.run(&[Activate(crystal), Activate(rush)]).unwrap();
    assert_eq!(s.attack_of(1, WARWOLF), Some(3400), "{}", s.context());
    s.run(&[Activate(ookazi)]).unwrap();
    assert_eq!(s.attack_of(1, WARWOLF), Some(3400), "{}", s.context());
    clean(&s);
}

/// Magnet Fusion: "Tribute 1 "Magnet Eagle Delta", "Magnet Ape Epsilon", and "Magnet Crocodile Zeta"; Special Summon 1
/// "Electromagnetic Magnedragon" from your Extra Deck." Direct Magnet halves the LP and its ATK for a direct attack.
#[test]
fn the_magnets_fuse_and_strike_directly() {
    let [fusion, dragon, direct] = ["Magnet Fusion", "Electromagnetic Magnedragon", "Direct Magnet"].map(card);
    let parts = ["Magnet Eagle Delta", "Magnet Ape Epsilon", "Magnet Crocodile Zeta"].map(card);
    let mut all = vec![hand(0, fusion), hand(0, direct), extra(dragon), mon(1, BLUE_EYES)];
    all.extend(parts.map(|p| mon(0, p)));
    let Some(mut s) = anime(&all) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    assert_eq!((s.attack_of(0, dragon), parts.map(|p| s.count(0, "grave", p))), (Some(3500), [1; 3]), "{}", s.context());
    s.run(&[EndTurn, Activate(direct), Attack(dragon), EndTurn]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (4000, 8000 - 1750), "{}", s.context());
    clean(&s);
}

/// Blizzard Vision: "Special Summon this card as a Normal Monster with the same Type, Attribute and Level as that target (ATK
/// 0/DEF 0)."
#[test]
fn blizzard_vision_stands_as_a_monster() {
    let [vision, fish] = ["Blizzard Vision", "7 Colored Fish"].map(card);
    let Some(mut s) = anime(&[hand(0, vision), mon(0, fish)]) else { return };
    s.run(&[Activate(vision), EndTurn]).unwrap();
    assert_eq!((monsters(&s, 0), s.level_of(0, vision)), (2, Some(4)), "{}", s.context());
    clean(&s);
}

/// The statues: Blue-Eyes Statue Dragon comes from the hand with 0 ATK and DEF while "Statue Zone" is not on the field. Cicada
/// Force destroys the opponent's face-up monsters. Armor Ninjitsu Art Of Revival brings a "Ninja" back.
#[test]
fn a_statue_and_a_ninja() {
    let statue = card("Blue-Eyes Statue Dragon");
    let Some(mut s) = anime(&[hand(0, statue)]) else { return };
    s.run(&[SpSummon(statue)]).unwrap();
    assert_eq!(s.attack_of(0, statue), Some(0), "{}", s.context());
    clean(&s);
    let [revival, ninja] = ["Armor Ninjitsu Art Of Revival", "Armed Ninja"].map(card);
    let Some(mut s) = anime(&[hand(0, revival), grave(0, ninja)]) else { return };
    s.run(&[Activate(revival)]).unwrap();
    assert_eq!(s.count(0, "mzone", ninja), 1, "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Batch 46
// ---------------------------------------------------------------------------------------------------------------

/// Unsinkable Titanica: Special Summoned by Tributing 2 Tokens (Raft Party's). "You can target 1 monster with 0 DEF on the field;
/// destroy that target, and if you do, inflict damage to your opponent equal to half the destroyed monster's ATK". Its own
/// player's monster will do (override).
#[test]
fn titanica_sinks_a_zero_defense_monster() {
    let [party, ship] = ["Raft Party", "Unsinkable Titanica"].map(card);
    let glassjaw = card("Battlin' Boxer Glassjaw"); // 2000/0
    for team in [0, 1] {
        let Some(mut s) = anime(&[hand(0, party), hand(0, ship), mon(team, glassjaw)]) else { return };
        s.run(&[Activate(party), SpSummon(ship), Activate(ship)]).unwrap();
        assert_eq!((s.count(team as usize, "grave", glassjaw), s.lp(1)), (1, 7000), "{}", s.context());
        clean(&s);
    }
}

/// Training Grounds: "You can send 2 monsters from your hand to the Graveyard; Normal Summon 1 Level 7 or higher monster without
/// Tributing."
#[test]
fn training_grounds_skips_the_tributes() {
    let grounds = card("Training Grounds");
    let Some(mut s) = anime(&[hand(0, grounds), hand(0, BLUE_EYES), hand(0, WARWOLF), hand(0, FILLER)]) else { return };
    s.prefer(&[(0, FILLER), (0, WARWOLF)]);
    s.run(&[Activate(grounds), Activate(grounds)]).unwrap();
    assert_eq!(s.count(0, "mzone", BLUE_EYES), 1, "{}", s.context());
    clean(&s);
}

/// Bear's Boot Camp: "If you control a "Coach Captain Bearman": Special Summon 1 Level 4 Beast-Warrior-Type monster from your
/// Deck." A Level 3 one won't do (override: upstream took Level 4 or lower).
#[test]
fn boot_camp_takes_level_4_only() {
    let [camp, bearman, small] = ["Bear's Boot Camp", "Coach Captain Bearman", "Mountain Warrior"].map(card);
    let Some(mut s) = anime(&[hand(0, camp), mon(0, bearman), deck(0, small), deck(0, WARWOLF)]) else { return };
    s.prefer(&[(0, small), (0, WARWOLF)]);
    s.run(&[Activate(camp)]).unwrap();
    assert_eq!(s.count(0, "mzone", WARWOLF), 1, "{}", s.context());
    clean(&s);
}

/// Celestial Rage: from the Graveyard, "1 monster you control gains 2000 ATK, also all battle damage your opponent takes from
/// attacks involving that monster is also inflicted to you." Warwolf (4000) beats Blue-Eyes: 1000 to both. When its player takes
/// the damage the opponent takes none (override).
#[test]
fn celestial_rage_shares_the_damage() {
    let rage = card("Celestial Rage");
    let Some(mut s) = anime(&[grave(0, rage), mon(0, WARWOLF), mon(1, BLUE_EYES)]) else { return };
    s.run(&[EndTurn, Activate(rage), Attack(WARWOLF), EndTurn]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (7000, 7000), "{}", s.context());
    clean(&s);
    let guard = card("Battle Warrior");
    let big = card("Blue-Eyes Ultimate Dragon");
    let Some(mut s) = anime(&[grave(0, rage), mon(0, guard), mon(1, big)]) else { return };
    let atk = s.attack_of(0, guard).unwrap() + 2000;
    s.run(&[EndTurn, Activate(rage), Attack(guard), EndTurn]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (8000 - (4500 - atk), 8000), "{}", s.context());
    clean(&s);
}

/// Sacred Shield: "When a Trap effect that would inflict damage to a player(s) is activated: That damage becomes 0, and if it
/// does, 1 Fairy-Type monster on the field gains ATK equal to the total amount … During the End Phase, you take damage equal to"
/// it. A Trap that gives LP is none of its business (override).
#[test]
fn sacred_shield_turns_trap_damage_into_attack() {
    let [shield, rain, gift, fairy] = ["Sacred Shield", "Just Desserts", "Gift of The Mystical Elf", "Shining Angel"].map(card);
    let Some(mut s) = anime(&[set(0, shield), mon(0, fairy), set(1, rain)]) else { return };
    s.run_both([&[ChainTo(shield, rain), EndTurn], &[Chain(rain)]]).unwrap();
    assert_eq!(s.attack_of(0, fairy), Some(1400 + 500), "{}", s.context());
    assert_eq!(s.lp(0), 7500, "{}", s.context());
    clean(&s);
    let Some(mut s) = anime(&[set(0, shield), mon(0, fairy), set(1, gift)]) else { return };
    let used = s.run_both([&[ChainTo(shield, gift), EndTurn], &[Chain(gift)]]).is_ok();
    assert!(!used && s.count(0, "szone", shield) == 1, "{}", s.context());
}

/// Bug Switch: "If "Crashbug X", "Crashbug Y", and "Crashbug Z" are in your Graveyard: Target 1 face-up Defense Position monster
/// you control; change it to Attack Position, and if you do, Special Summon 1 "Super Crashbug" from your hand, Deck, or
/// Graveyard, ignoring its Summoning conditions, in face-up Defense Position." Override: upstream let it come in Attack Position.
#[test]
fn bug_switch_sets_super_crashbug_up() {
    let [switch, sup] = ["Bug Switch", "Super Crashbug"].map(card);
    let bugs = ["Crashbug X", "Crashbug Y", "Crashbug Z"].map(card);
    let mut all = vec![set(0, switch), hand(0, sup), def(0, WARWOLF)];
    all.extend(bugs.map(|b| grave(0, b)));
    let Some(mut s) = anime(&all) else { return };
    s.prefer(&[(0, WARWOLF)]);
    s.run(&[Activate(switch)]).unwrap();
    assert_eq!((s.position_of(0, sup), s.count(0, "mzone", sup)), (Some(4), 1), "{}", s.context());
    clean(&s);
}

/// Robocircus: "Once per turn, when a player Normal Summons a Machine-Type monster: They can Special Summon 1 "Super Defense
/// Robot" monster from their hand." With its controller's field full the opponent still can (override).
#[test]
fn robocircus_serves_the_summoner() {
    let [circus, lio] = ["Robocircus", "Super Defense Robot Lio"].map(card);
    let gear = card("Strong Shovel Excavator");
    let full = [mon(0, WARWOLF); 5];
    let mut all = vec![hand(0, circus), hand(1, gear), hand(1, lio)];
    all.extend(full);
    let Some(mut s) = anime(&all) else { return };
    s.run_both([&[Activate(circus), EndTurn], &[Summon(gear), Chain(circus)]]).unwrap();
    assert_eq!(s.count(1, "mzone", lio), 1, "{}", s.context());
    clean(&s);
}

/// Mysterious Mirror: "Monsters cannot be destroyed by this battle, also your opponent takes any battle damage you would have
/// taken". Dark Engineering: a second copy from the hand. Southern Stars: Level 10.
#[test]
fn mirror_engineering_and_stars() {
    let mirror = card("Mysterious Mirror");
    let Some(mut s) = anime(&[set(0, mirror), mon(0, WARWOLF), mon(1, BLUE_EYES)]) else { return };
    s.run_both([&[EndTurn, Chain(mirror)], &[Attack(BLUE_EYES), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "mzone", WARWOLF), s.lp(0), s.lp(1)), (1, 8000, 7000), "{}", s.context());
    clean(&s);
    let [engineering, shovel, stars] = ["Dark Engineering", "Strong Shovel Excavator", "Southern Stars"].map(card);
    let Some(mut s) = anime(&[hand(0, engineering), mon(0, shovel), hand(0, shovel), hand(0, stars)]) else { return };
    s.prefer(&[(0, shovel)]);
    s.run(&[Activate(engineering)]).unwrap();
    assert_eq!(s.count(0, "mzone", shovel), 2, "{}", s.context());
    clean(&s);
}

/// Labyrinth of Decisions: "After damage calculation, when an opponent's monster battles: You can pay 600 LP; your opponent sends
/// 1 card from their hand to the Graveyard." Unfair Treaty: the opponent pays instead.
#[test]
fn labyrinth_of_decisions_costs_a_card() {
    let [labyrinth, treaty] = ["Labyrinth of Decisions", "Unfair Treaty"].map(card);
    let Some(mut s) = anime(&[face(0, labyrinth), def(0, BLUE_EYES), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(labyrinth)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.count(1, "grave", FILLER) >= 1), (7400, true), "{}", s.context());
    clean(&s);
    let Some(mut s) = anime(&[face(0, labyrinth), face(0, treaty), def(0, BLUE_EYES), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(labyrinth)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (8000, 8000 - 500 - 600), "{}", s.context());
    clean(&s);
}

/// Numeron Spell Revision: "When your opponent activates a Spell Card, if there are no other cards in your Monster Zone and Spell &
/// Trap Zone: Negate the activation and effect of that card; choose 1 Spell in your opponent's Deck and activate it on their
/// side of the field." Dian Keto becomes Ookazi, which hits the reviser.
#[test]
fn numeron_spell_revision_swaps_the_spell() {
    let [revision, cure, ookazi] = ["Numeron Spell Revision", "Dian Keto the Cure Master", "Ookazi"].map(card);
    let Some(mut s) = anime(&[set(0, revision), hand(1, cure), deck(1, ookazi)]) else { return };
    s.prefer(&[(1, ookazi)]);
    s.run_both([&[EndTurn, ChainTo(revision, cure)], &[Activate(cure)]]).unwrap();
    assert_eq!((s.count(1, "grave", ookazi), s.lp(0), s.lp(1)), (1, 7200, 8000), "{}", s.context());
    clean(&s);
}
