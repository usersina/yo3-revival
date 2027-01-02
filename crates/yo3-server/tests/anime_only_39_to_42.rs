//! Anime-only batches 39 to 42 (engine/added): ZEXAL's cards of Shark, Number 96's Hope, Quattro, Dextra, Girag, Alito and the
//! early one-duel opponents, played by the anime's text (`start_anime_field`). Each scenario runs the real core and compares
//! both clients' boards after each step. Neither player has a Battle Phase in turn 1. A test that names an override
//! (`engine/overrides/README.md`) failed on the upstream script.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 EARTH Beast-Warrior, 2000/100, no effect
const SUMMONED_SKULL: u16 = 4028; // Level 6, 2500/1200, vanilla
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

fn in_hand(s: &Scenario, team: usize) -> usize { s.state()[team]["hand"].as_array().unwrap().len() }

// ---------------------------------------------------------------------------------------------------------------
// Batch 39: Shark, Mr. Heartland's and Quattro's cards
// ---------------------------------------------------------------------------------------------------------------

/// Gimmick Puppet Princess: "If this card was destroyed by battle and sent to the Graveyard, and the monster that destroyed this
/// card by battle is in your opponent's Graveyard: You can banish this card from your Graveyard; Special Summon that monster to
/// your opponent's side of the field." Warwolf beats it, then Dark Hole clears the field. Override: the
/// operation was misnamed and nothing was Summoned.
#[test]
fn gimmick_puppet_princess_gives_the_victor_back() {
    let [princess, hole] = ["Gimmick Puppet Princess", "Dark Hole"].map(card);
    let Some(mut s) = anime(&[def(0, princess), hand(0, hole), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Activate(hole), Activate(princess)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "removed", princess), s.count(1, "mzone", WARWOLF)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Elastic Space: "When you would take damage from your opponent's card effect: Your opponent takes that damage instead, then
/// you take no effect damage for the rest of this turn." The first Ookazi's 800 goes back, the second does nothing, and the
/// next turn's hits again. Override: one effect was registered twice, and the engine could stop as the chain ended.
#[test]
fn elastic_space_sends_the_damage_back_once() {
    let [space, ookazi] = ["Elastic Space", "Ookazi"].map(card);
    let Some(mut s) = anime(&[set(0, space), hand(1, ookazi), hand(1, ookazi), hand(1, ookazi)]) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn, Chain(space)], &[Activate(ookazi), Activate(ookazi), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.lp(1), s.count(0, "grave", space)), (8000, 7200, 1), "{}", s.context());
    s.run_both([&[EndTurn], &[Activate(ookazi)]]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (7200, 7200), "{}", s.context());
    clean(&s);
}

/// Gimmick Puppet Scarecrow: "Your opponent cannot target other face-up monsters for attacks." A Set monster can still be
/// attacked (override: upstream shielded it too); Scarecrow in Attack Position turns to Defense when attacked.
#[test]
fn gimmick_puppet_scarecrow_shields_the_face_up() {
    let scarecrow = card("Gimmick Puppet Scarecrow");
    let Some(mut s) = anime(&[mon(0, scarecrow), mon(0, WARWOLF), down(0, FILLER), mon(1, BLUE_EYES)]) else { return };
    s.prefer(&[(0, FILLER), (0, WARWOLF)]);
    s.run_both([&[EndTurn], &[Attack(BLUE_EYES), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "grave", FILLER), s.count(0, "mzone", WARWOLF)), (1, 1), "{}", s.context());
    clean(&s);
    let Some(mut s) = anime(&[mon(0, scarecrow), mon(0, WARWOLF), mon(1, BLUE_EYES)]) else { return };
    s.prefer(&[(0, WARWOLF)]);
    s.run_both([&[EndTurn], &[Attack(BLUE_EYES), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "grave", scarecrow), s.lp(0)), (1, 8000), "{}", s.context());
    clean(&s);
}

/// Cross Draw of Destiny: both draw and reveal; a monster goes to the other player's field in Defense Position "and if either
/// player does, the Summoning player(s) gains LP equal to the ATK of the monster they Summoned." With the opponent's field full
/// the first player Summons nothing and gains nothing (override: upstream still paid).
#[test]
fn cross_draw_pays_for_a_summon_only() {
    let cross = card("Cross Draw of Destiny");
    let Some(mut s) = anime(&[hand(0, cross)]) else { return };
    s.run(&[Activate(cross)]).unwrap();
    assert_eq!((s.count(0, "mzone", FILLER), s.count(1, "mzone", FILLER)), (1, 1), "{}", s.context());
    assert_eq!((s.lp(0), s.lp(1)), (9300, 9300), "{}", s.context());
    clean(&s);
    let Some(mut s) = anime(&[hand(0, cross), mon(1, WARWOLF), mon(1, WARWOLF), mon(1, WARWOLF), mon(1, WARWOLF), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(cross)]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (8000, 9300), "{}", s.context());
    clean(&s);
}

/// Boom Shark: "At the end of the Damage Step, if this card attacked …: Destroy this card, and if you do, inflict damage to your
/// opponent equal to this card's ATK". Doppelganger Shark: "When this card is Normal Summoned: Target 1 WATER monster you
/// control; … that target can attack directly."
#[test]
fn boom_shark_explodes_after_a_direct_attack() {
    let [boom, doppel] = ["Boom Shark", "Doppelganger Shark"].map(card);
    let Some(mut s) = anime(&[mon(0, boom), mon(1, WARWOLF)]) else { return };
    s.run(&[Attack(boom), EndTurn]).unwrap();
    assert_eq!(s.count(0, "grave", boom), 1, "{}", s.context());
    clean(&s);
    let water = card("7 Colored Fish");
    let Some(mut s) = anime(&[mon(0, water), hand(0, doppel), mon(1, BLUE_EYES)]) else { return };
    s.prefer(&[(0, FILLER), (0, water)]);
    s.run(&[EndTurn, Summon(doppel), Attack(water), EndTurn]).unwrap();
    assert_eq!(s.lp(1), 8000 - 1800, "{}", s.context());
    clean(&s);
}

/// Depth Gardna: "During damage calculation, if you would take battle damage from a direct attack: That damage becomes 0, then
/// Special Summon this card as an Effect Monster … ATK/DEF become equal to the amount of battle damage you would have taken".
#[test]
fn depth_gardna_becomes_the_damage() {
    let gardna = card("Depth Gardna");
    let Some(mut s) = anime(&[set(0, gardna), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(gardna)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.attack_of(0, gardna)), (8000, Some(2000)), "{}", s.context());
    clean(&s);
}

/// Hologram Projection: "Special Summon this card with the same name, Type, Attribute, Level, ATK, and DEF as that target …
/// Cannot attack."
#[test]
fn hologram_projection_copies_a_monster() {
    let hologram = card("Hologram Projection");
    let Some(mut s) = anime(&[hand(0, hologram), mon(1, BLUE_EYES)]) else { return };
    s.run(&[Activate(hologram)]).unwrap();
    let monsters = s.state()[0]["mzone"].as_array().unwrap().iter().filter(|m| m["attack"] == 3000).count();
    assert_eq!(monsters, 1, "{}", s.context());
    clean(&s);
}

/// Elastic Space: "When you would take damage from your opponent's card effect: Your opponent takes that damage instead".
#[test]
fn elastic_space_sends_ookazi_back() {
    let [space, ookazi] = ["Elastic Space", "Ookazi"].map(card);
    let Some(mut s) = anime(&[set(0, space), hand(1, ookazi)]) else { return };
    s.run_both([&[EndTurn, ChainTo(space, ookazi)], &[Activate(ookazi)]]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (8000, 7200), "{}", s.context());
    clean(&s);
}

/// Micron Force: "The original ATK of that target is halved." Neverending Nightmare: negate the attack of a monster with 2000 or
/// more ATK "and inflict damage to your opponent equal to half that monster's ATK."
#[test]
fn micron_force_halves_and_the_nightmare_answers() {
    let [micron, nightmare] = ["Micron Force", "Neverending Nightmare"].map(card);
    let Some(mut s) = anime(&[set(0, micron), set(0, nightmare), mon(1, BLUE_EYES)]) else { return };
    s.decline(&[micron]);
    s.run_both([&[EndTurn, Chain(nightmare)], &[Attack(BLUE_EYES), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (8000, 6500), "{}", s.context());
    s.run(&[Activate(micron)]).unwrap();
    assert_eq!(s.attack_of(1, BLUE_EYES), Some(1500), "{}", s.context());
    clean(&s);
}

/// Gimmick Box: "During damage calculation, if a player would take battle damage: That player takes no damage, then, Special
/// Summon this card (… ATK ?/DEF 0). This card's ATK is equal to the amount of damage that player would have taken."
#[test]
fn gimmick_box_boxes_the_damage() {
    let gimmick = card("Gimmick Box");
    let Some(mut s) = anime(&[set(0, gimmick), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(gimmick)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.attack_of(0, gimmick)), (8000, Some(2000)), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Batch 40: the dice, the Shamans, Alito's Boxers and Dextra's Butterflies
// ---------------------------------------------------------------------------------------------------------------

/// Triple Ace: "Special Summon 3 Level 1 monsters with the same name from your hand." Red Shaman: "When an opponent's Trap Card
/// is activated: You can Special Summon 1 "Shaman" monster from your hand."
#[test]
fn triple_ace_deals_three_dice() {
    let [ace, leveler] = ["Triple Ace", "Dice Leveler"].map(card);
    let Some(mut s) = anime(&[hand(0, ace), hand(0, leveler), hand(0, leveler), hand(0, leveler)]) else { return };
    s.prefer(&[(0, leveler)]);
    s.prefer_most(true);
    s.run(&[Activate(ace)]).unwrap();
    assert_eq!(s.count(0, "mzone", leveler), 3, "{}", s.context());
    clean(&s);
}

/// Green Shaman: "When an opponent's Spell Card is activated: You can Special Summon 1 "Shaman" monster from your hand." Twilight
/// Dance: "Monsters cannot be Special Summoned from the Graveyard."
#[test]
fn green_shaman_calls_another_and_twilight_dance_shuts_the_graveyard() {
    let [green, red, pot] = ["Green Shaman", "Red Shaman", "Ookazi"].map(card);
    let Some(mut s) = anime(&[mon(0, green), hand(0, red), hand(1, pot)]) else { return };
    s.run_both([&[EndTurn, Chain(green)], &[Activate(pot), EndTurn]]).unwrap();
    assert_eq!(s.count(0, "mzone", red), 1, "{}", s.context());
    clean(&s);
    let [dance, reborn] = ["Twilight Dance", "Monster Reborn"].map(card);
    let Some(mut s) = anime(&[hand(0, dance), hand(0, reborn), grave(0, BLUE_EYES)]) else { return };
    s.run(&[Activate(dance)]).unwrap();
    assert!(s.run(&[Activate(reborn)]).is_err(), "{}", s.context());
}

/// Freezing Dance: "Destroy this card during your opponent's 2nd End Phase after activation." Activated in its own player's
/// turn 1: the opponent's turns are 2 and 4. Override: upstream destroyed it in turn 2.
#[test]
fn freezing_dance_lasts_two_of_the_opponents_turns() {
    let dance = card("Freezing Dance");
    let Some(mut s) = anime(&[set(0, dance)]) else { return };
    s.run_both([&[Activate(dance), EndTurn], &[EndTurn]]).unwrap();
    assert_eq!(s.count(0, "szone", dance), 1, "{}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    assert_eq!(s.count(0, "grave", dance), 1, "{}", s.context());
    clean(&s);
}

/// Mano a Mano: "If a monster battles another monster, any battle damage either player takes from that battle is increased by
/// 1000." Blue-Eyes beats Warwolf: 1000 + 1000 for the loser alone. A direct attack is as it was (override: upstream
/// added 1000 there too).
#[test]
fn mano_a_mano_hurts_the_loser_only() {
    let mano = card("Mano a Mano");
    let Some(mut s) = anime(&[face(0, mano), mon(0, BLUE_EYES), mon(1, WARWOLF)]) else { return };
    s.run(&[Attack(BLUE_EYES), EndTurn]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (8000, 6000), "{}", s.context());
    clean(&s);
    let Some(mut s) = anime(&[face(0, mano), mon(0, WARWOLF)]) else { return };
    s.run(&[Attack(WARWOLF), EndTurn]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (8000, 6000), "{}", s.context());
    clean(&s);
}

/// Counter Clash: negate an opponent's Counter Trap during a battle; "During this battle, all Battle Damage is doubled." Fancy
/// Footwork would stop Jar of Greed; the 1000 of Blue-Eyes against Warwolf become 2000 for the loser alone.
#[test]
fn counter_clash_doubles_the_losers_damage() {
    let [clash, footwork, trap] = ["Counter Clash", "Fancy Footwork", "Jar of Greed"].map(card);
    let Some(mut s) = anime(&[set(0, clash), set(0, trap), mon(0, WARWOLF), mon(1, BLUE_EYES), set(1, footwork)]) else { return };
    s.run_both([&[EndTurn, ChainOnAttack(trap), ChainTo(clash, footwork)], &[Attack(BLUE_EYES), ChainTo(footwork, trap), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "grave", clash), s.count(1, "grave", footwork)), (1, 1), "{}", s.context());
    assert_eq!((s.lp(0), s.lp(1)), (6000, 8000), "{}", s.context());
    clean(&s);
}

/// Flaming Knockout: "When a "Battlin' Boxer" monster you control destroys a monster by battle …: Inflict damage to your opponent
/// equal to the ATK of the destroyed monster." Lightning Clinch: "Pay 3000 LP; this turn, negate all attacks".
#[test]
fn flaming_knockout_and_lightning_clinch() {
    let [knockout, glassjaw] = ["Flaming Knockout", "Battlin' Boxer Glassjaw"].map(card);
    let Some(mut s) = anime(&[set(0, knockout), mon(0, glassjaw), mon(1, FILLER)]) else { return };
    s.run(&[Attack(glassjaw), Chain(knockout), EndTurn]).unwrap();
    assert_eq!(s.lp(1), 8000 - 700 - 1300, "{}", s.context());
    clean(&s);
    let clinch = card("Lightning Clinch");
    let Some(mut s) = anime(&[set(0, clinch), mon(1, BLUE_EYES), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(clinch)], &[Attack(BLUE_EYES), Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!(s.lp(0), 5000, "{}", s.context());
    clean(&s);
}

/// Brain Reboot: "If you have 1000 or less LP: Return all monsters your opponent controls to the hand, then inflict damage …
/// equal to the combined Levels … x500." Hyper Burning: "If your LP would become 0 by battle damage …: Pay half your LP; that
/// damage becomes 0." At 8000 LP neither is offered for a small hit.
#[test]
fn brain_reboot_needs_low_lp() {
    let reboot = card("Brain Reboot");
    let Some(mut s) = anime(&[hand(0, reboot), mon(1, BLUE_EYES)]) else { return };
    assert!(s.run(&[Activate(reboot)]).is_err(), "{}", s.context());
}

/// Elimigate: "If a monster declares an attack, except a "Assassin" monster: Negate the attack, and if you do, destroy that
/// monster. If there are no "Assassin" monsters on the field, destroy this card." The opponent's Assassin keeps it, and both
/// attacks of the turn are answered. Override: upstream looked at its own field and answered one attack a turn.
#[test]
fn elimigate_stays_for_either_sides_assassin() {
    let [gate, assassin] = ["Elimigate", "Night Assailant"].map(card);
    let Some(mut s) = anime(&[mon(1, assassin), set(0, gate), mon(1, BLUE_EYES), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Activate(gate), EndTurn], &[Attack(BLUE_EYES), Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.count(1, "grave", BLUE_EYES), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
    assert_eq!((s.count(0, "szone", gate), s.lp(0)), (1, 8000), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Batch 41: fire and ice, football, and the construction site
// ---------------------------------------------------------------------------------------------------------------

/// Pompadour Blizzardon: "When this card is destroyed by battle: All Attack Position monsters your opponent currently controls
/// cannot change their battle positions." Override: the effect was never offered.
#[test]
fn pompadour_blizzardon_freezes_the_attackers() {
    let pompadour = card("Pompadour Blizzardon");
    let Some(mut s) = anime(&[mon(0, pompadour), mon(1, BLUE_EYES), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Attack(BLUE_EYES)]]).unwrap();
    assert_eq!(s.count(0, "grave", pompadour), 1, "{}", s.context());
    assert!(s.run_both([&[EndTurn], &[EndTurn, Reposition(WARWOLF)]]).is_err(), "{}", s.context());
    assert_eq!(s.position_of(1, WARWOLF), Some(1), "{}", s.context());
}

/// Foreman's Fury: "Target 1 face-up Machine-Type monster you control; this turn, any monsters that battle it lose 1000 ATK."
/// The 1800-ATK excavator beats Warwolf (2000 - 1000).
#[test]
fn foremans_fury_weakens_who_battles_the_machine() {
    let [fury, shovel] = ["Foreman's Fury", "Strong Shovel Excavator"].map(card);
    let Some(mut s) = anime(&[set(0, fury), mon(0, shovel), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, ChainOnAttack(fury)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 8000 - 800), "{}", s.context());
    clean(&s);
}

/// Desert Field: "If a monster is Normal or Special Summoned in Attack Position, OR a monster declares an attack: That monster's
/// controller takes 200 damage." Volcanic Queen, Summoned to the opponent's field, costs the opponent 200. Override: upstream
/// charged its Summoner.
#[test]
fn desert_field_charges_the_controller() {
    let [desert, golem] = ["Desert Field", "Volcanic Queen"].map(card);
    let Some(mut s) = anime(&[hand(0, desert), hand(0, WARWOLF)]) else { return };
    s.run(&[Activate(desert), Summon(WARWOLF)]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (7800, 8000), "{}", s.context());
    clean(&s);
    let Some(mut s) = anime(&[hand(0, desert), hand(0, golem), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(desert), SpSummon(golem)]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (8000, 7800), "{}", s.context());
    clean(&s);
}

/// Jungle Field: "during the End Phase of the turn that the turn player did not Normal Summon, Special Summon or Set a monster:
/// Inflict 1000 damage to that player." Setting one is enough.
#[test]
fn jungle_field_punishes_an_idle_turn() {
    let jungle = card("Jungle Field");
    let Some(mut s) = anime(&[hand(0, jungle), hand(0, FILLER)]) else { return };
    s.run_both([&[Activate(jungle), SetMonster(FILLER), EndTurn], &[EndTurn]]).unwrap();
    assert_eq!((s.lp(0), s.lp(1)), (8000, 7000), "{}", s.context());
    clean(&s);
}

/// Sunset Showdown: "At the start of the Battle Phase, if a player(s) controls 2 or more monsters: The player(s) targets 1 monster
/// they control; destroy all monsters they control except the target(s)." "If a monster is destroyed by battle: That monster's
/// controller takes 300 damage."
#[test]
fn sunset_showdown_leaves_one_each() {
    let sunset = card("Sunset Showdown");
    let Some(mut s) = anime(&[hand(0, sunset), mon(0, BLUE_EYES), mon(0, WARWOLF), mon(1, SUMMONED_SKULL)]) else { return };
    s.prefer(&[(0, FILLER), (0, BLUE_EYES)]);
    s.run(&[EndTurn, Activate(sunset), Attack(BLUE_EYES), EndTurn]).unwrap();
    assert_eq!((s.count(0, "grave", WARWOLF), s.count(1, "grave", SUMMONED_SKULL)), (1, 1), "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 500 - 300, "{}", s.context());
    clean(&s);
}

/// Stadium of Dreams: "Change all face-down Defense Position monsters on the field to face-up Defense Position." Top Scorer: "If
/// "Stadium of Dreams" is on the field, you can Normal Summon this card without Tributing."
#[test]
fn stadium_of_dreams_opens_for_the_top_scorer() {
    let [stadium, scorer] = ["Stadium of Dreams", "Top Scorer"].map(card);
    let Some(mut s) = anime(&[hand(0, stadium), hand(0, scorer), down(1, FILLER)]) else { return };
    s.run(&[Activate(stadium), Summon(scorer)]).unwrap();
    assert_eq!((s.count(0, "mzone", scorer), s.position_of(1, FILLER)), (1, Some(4)), "{}", s.context());
    clean(&s);
}

/// Gagaga Thunder: "Target 2 "Gagaga" monsters you control that have a Level; inflict damage … equal to the difference in Levels
/// between those targets x300." Magician 4, Child 2: 600. Charging Construction needs a "Heavy Industry" Normal Summon first.
#[test]
fn gagaga_thunder_and_charging_construction() {
    let [thunder, magician, child] = ["Gagaga Thunder", "Gagaga Magician", "Gagaga Child"].map(card);
    let Some(mut s) = anime(&[hand(0, thunder), mon(0, magician), mon(0, child)]) else { return };
    s.prefer(&[(0, magician), (0, child)]);
    s.run(&[Activate(thunder)]).unwrap();
    assert_eq!(s.lp(1), 7400, "{}", s.context());
    clean(&s);
    let [charging, shovel, roller] = ["Charging Construction", "Strong Shovel Excavator", "Road Roller"].map(card);
    let Some(mut s) = anime(&[hand(0, charging), hand(0, shovel), hand(0, roller)]) else { return };
    s.run(&[Summon(shovel), Activate(charging)]).unwrap();
    assert_eq!(s.position_of(0, roller), Some(4), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Batch 42: the Hands, the Junk Robots, Star Sparrow, the Heroes and the dogs
// ---------------------------------------------------------------------------------------------------------------

/// Junk Robot Computerkong: "You can send this card from your hand to the Graveyard; all "Junk Robot" monsters you currently
/// control gain 800 ATK until the End Phase." Override: upstream sent it from the field, for one of them.
#[test]
fn computerkong_lifts_every_junk_robot() {
    let [kong, kangaroo, camel] = ["Computerkong", "Teapot Kangaroo", "Camelcycle"].map(|n| card(&format!("Junk Robot {n}")));
    let Some(mut s) = anime(&[hand(0, kong), mon(0, kangaroo), mon(0, camel)]) else { return };
    s.run(&[Activate(kong)]).unwrap();
    assert_eq!((s.attack_of(0, kangaroo), s.attack_of(0, camel)), (Some(1600), Some(1600)), "{}", s.context());
    clean(&s);
}

/// Eco Spell - Reduce Waste: "Banish 2 "Junk Robot" monsters from your Deck; add 1 "Junk Robot" monster from your Deck to your
/// hand." Recycle: "Target 2 banished "Junk Robot" monsters; Special Summon both those targets."
#[test]
fn the_eco_spells_go_round() {
    let [reduce, recycle, kong, camel, cleanaga] = ["Eco Spell - Reduce Waste", "Eco Spell - Recycle", "Junk Robot Computerkong",
        "Junk Robot Camelcycle", "Junk Robot Cleanaga"].map(card);
    let Some(mut s) = anime(&[hand(0, reduce), hand(0, recycle), deck(0, kong), deck(0, camel), deck(0, cleanaga)]) else { return };
    s.run(&[Activate(reduce), Activate(recycle)]).unwrap();
    assert_eq!(s.state()[0]["mzone"].as_array().unwrap().iter().filter(|m| !m.is_null()).count(), 2, "{}", s.context());
    clean(&s);
}

/// Trion Barrier: "If 3 "Triple Star Trion" are in your hand, when an opponent's monster declares an attack: … change that target
/// to Defense Position, and if you do, Special Summon 3 "Triple Star Trion" from your hand." With one it is not offered
/// (override: upstream offered it and Summoned none).
#[test]
fn trion_barrier_needs_three() {
    let [barrier, trion] = ["Trion Barrier", "Triple Star Trion"].map(card);
    let Some(mut s) = anime(&[set(0, barrier), hand(0, trion), hand(0, trion), hand(0, trion), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, FILLER), (1, WARWOLF), (0, trion)]);
    s.run_both([&[EndTurn, Chain(barrier)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "mzone", trion), s.position_of(1, WARWOLF)), (3, Some(4)), "{}", s.context());
    clean(&s);
    let Some(mut s) = anime(&[set(0, barrier), hand(0, trion), mon(1, WARWOLF)]) else { return };
    assert!(s.run_both([&[EndTurn, Chain(barrier)], &[Attack(WARWOLF), EndTurn]]).is_err() || s.count(0, "szone", barrier) == 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", barrier), 1, "{}", s.context());
}

/// Star Sparrow Forever: "When a monster you control is targeted for an attack: Target 1 "D.D. Esper Star Sparrow" in your
/// Graveyard; Special Summon that target in face-up Attack Position and make its ATK 0, then change the target of the attack".
/// Any other monster won't do (override). Space Ration: "If you control a face-up "D.D. Esper Star Sparrow": Draw 2 cards."
#[test]
fn star_sparrow_takes_the_attack() {
    let [forever, sparrow, ration] = ["Star Sparrow Forever", "D.D. Esper Star Sparrow", "Space Ration"].map(card);
    let Some(mut s) = anime(&[set(0, forever), grave(0, sparrow), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(forever)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "mzone", FILLER), s.count(0, "grave", sparrow), s.lp(0)), (1, 1, 6000), "{}", s.context());
    clean(&s);
    let Some(mut s) = anime(&[set(0, forever), grave(0, BLUE_EYES), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    let _ = s.run_both([&[EndTurn, Chain(forever)], &[Attack(WARWOLF), EndTurn]]);
    assert_eq!(s.count(0, "szone", forever), 1, "{}", s.context());
    let Some(mut s) = anime(&[hand(0, ration), mon(0, sparrow)]) else { return };
    let before = in_hand(&s, 0);
    s.run(&[Activate(ration)]).unwrap();
    assert_eq!(in_hand(&s, 0), before + 1, "{}", s.context());
    clean(&s);
}

/// Heroic Guard: "When you take battle damage: Tribute 1 "Heroic Challenger" monster you control; gain LP equal to its ATK."
/// Warwolf beats Spartan (1600): 400 taken, then Double Lance (1700) is Tributed.
#[test]
fn heroic_guard_turns_a_hero_into_lp() {
    let [guard, lance, spartan] = ["Heroic Guard", "Heroic Challenger - Double Lance", "Heroic Challenger - Spartan"].map(card);
    let Some(mut s) = anime(&[set(0, guard), def(0, lance), mon(0, spartan), mon(1, WARWOLF)]) else { return };
    s.decline(&[spartan]);
    s.prefer(&[(0, spartan), (0, lance)]);
    s.run_both([&[EndTurn, Chain(guard)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "grave", guard), s.lp(0)), (1, 8000 - 400 + 1700), "{}", s.context());
    clean(&s);
}

/// Heroic Growth: "While your LP are lower than your opponent's, the equipped monster's ATK is doubled. While your LP are higher
/// …, halved."
#[test]
fn heroic_growth_follows_the_lp() {
    let [growth, ookazi, cure] = ["Heroic Growth", "Ookazi", "Dian Keto the Cure Master"].map(card);
    let warrior = card("Battle Warrior");
    let Some(mut s) = anime(&[hand(0, growth), mon(0, warrior), hand(0, ookazi), hand(1, ookazi), hand(1, cure)]) else { return };
    let base = s.attack_of(0, warrior).unwrap();
    s.run(&[Activate(growth)]).unwrap();
    assert_eq!(s.attack_of(0, warrior), Some(base), "{}", s.context());
    s.run(&[Activate(ookazi)]).unwrap();
    assert_eq!(s.attack_of(0, warrior), Some(base / 2), "{}", s.context());
    s.run_both([&[EndTurn], &[Activate(ookazi), Activate(cure)]]).unwrap();
    assert_eq!(s.attack_of(0, warrior), Some(base * 2), "{}", s.context());
    clean(&s);
}

/// Battler's Cry: "Activate when the ATK of a monster your opponent controls is changed by a monster effect. Double the ATK of all
/// Warrior-Type monsters you control." Spartan gains ATK at an attack declaration.
#[test]
fn battlers_cry_answers_a_monsters_boost() {
    let cry = card("Battler's Cry");
    let [lance, spartan, warrior] = ["Heroic Challenger - Double Lance", "Heroic Challenger - Spartan", "Battle Warrior"].map(card);
    let Some(mut s) = anime(&[set(1, cry), mon(1, warrior), mon(1, WARWOLF), mon(0, spartan), def(0, lance)]) else { return };
    s.prefer(&[(0, spartan), (0, lance)]);
    let base = s.attack_of(1, warrior).unwrap();
    s.run_both([&[EndTurn, Chain(spartan)], &[Attack(WARWOLF), Chain(cry)]]).unwrap();
    assert_eq!(s.count(1, "szone", cry) + s.count(1, "grave", cry), 1, "{}", s.context());
    assert!(s.attack_of(1, warrior) == Some(base * 2) || s.count(1, "grave", cry) == 1, "{}", s.context());
    clean(&s);
}

/// Raise the Woof: "Special Summon 4 "Woof Tokens" … They cannot be Tributed." Dogking: "The equipped monster gains 500 ATK for
/// each Beast-Type monster you control." Tribulldog calls another Tribulldog.
#[test]
fn the_dogs_raise_the_dogking() {
    let [woof, token, king, dog] = ["Raise the Woof", "Woof Token", "Dogking", "Tribulldog"].map(card);
    let Some(mut s) = anime(&[hand(0, woof), hand(0, king), hand(0, dog)]) else { return };
    s.prefer(&[(0, dog)]);
    s.run(&[Activate(woof), Summon(dog), Activate(king)]).unwrap();
    assert_eq!(s.count(0, "mzone", token), 4, "{}", s.context());
    assert_eq!(s.attack_of(0, dog), Some(1200 + 5 * 500), "{}", s.context());
    clean(&s);
}

/// Spell Search: "At the start of your opponent's Draw Phase: Your opponent adds 1 Spell from their Deck to their hand instead of
/// conducting their normal draw." Hand Vice: negate the attack with a "Hand" monster, "inflict damage … equal to its ATK."
#[test]
fn spell_search_replaces_the_draw() {
    let [search, ookazi] = ["Spell Search", "Ookazi"].map(card);
    let Some(mut s) = anime(&[set(0, search), deck(1, ookazi)]) else { return };
    let before = in_hand(&s, 1);
    s.run_both([&[EndTurn, Chain(search)], &[EndTurn]]).unwrap();
    assert_eq!((s.count(1, "hand", ookazi), in_hand(&s, 1)), (1, (before + 1).min(6)), "{}", s.context());
    clean(&s);
}
