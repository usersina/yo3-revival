//! Batch 51, group 4 (rows 7997-8024 of engine/added/cards.tsv: printed cards in no archetype): 14 cards. The signature
//! cards of this slice (Serene Psychic Witch, Hushed Psychic Cleric, ESP Amplifier, Brain Hazard, Safe Zone, The Suppression
//! Pluto, The Supremacy Sun, Debunk), a seeded 30% sample (`random.Random(51)`: Soundproofed, Sealing Ceremony of Mokuton,
//! Feedback Warrior, Key Man the Key Warrior, Tenshin, Harmonic Waves) and the Level-changing cards, whose result is a
//! number the duel must show the client. Printed cards, anime off (`Scenario::start_field`); each effect goes through the
//! real core with both seats' client models checked after every step. Counter Traps and Traps of the opponent's turn are
//! chained by the other team's plan (`run_both`).
//! Later additions: Safe Zone ending with its monster's leaving by a Tribute, The Suppression Pluto's Set (the default yes: the
//! destroyed Spell lies Set on its side) and Sealing Ceremony of Mokuton's Set-then-activate steps, once-per-turn effect and
//! up-to-2 targets.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const BEWD: u16 = 4007; // Blue-Eyes White Dragon: Level 8 Dragon Normal Monster, 3000/2500
const GIANT_SOLDIER: u16 = 4080; // Giant Soldier of Stone: an EARTH monster, 1300/2000, no effect
const LARVAS: u16 = 4161; // Larvas: a Normal Monster of 800 ATK / 1000 DEF
const DARK_HOLE: u16 = 4342;
const MST: u16 = 4909; // Mystical Space Typhoon
const SMASHING_GROUND: u16 = 5905; // destroys the opponent's monster of the highest DEF
const MONSTER_REBORN: u16 = 4842;
const GOYO: u16 = 7736; // Goyo Guardian: a Level 6 Synchro (the override lets it take any Tuner)


fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }

/// `cards` with six Feral Imps on top of team 0's Deck first: a Deck spawn lies on top, and the opening hand (5) and turn 1's
/// draw (1) would take a card a test means to find in the Deck.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

fn duel(lp: u32, extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let decks = [(&[FILLER; 40][..], extra[0]), (&[FILLER; 40][..], extra[1])];
    let mut s = Scenario::start_field(&engine_dir()?, 7, lp, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard at the end of turn 1 takes Feral Imps
    Some(s)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(8000, [&[], &[]], spawns) }

fn field_extra(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> { duel(8000, [extra, &[]], spawns) }

fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

// ---------------------------------------------------------------------------------------------------------------
// Psychic
// ---------------------------------------------------------------------------------------------------------------

/// Serene Psychic Witch: "When this card on the field is destroyed and sent to the Graveyard: You can banish 1 Psychic-Type
/// monster with 2000 or less ATK from your Deck. During the next Standby Phase, if this card stays in the Graveyard: Special
/// Summon the monster banished by this card's effect." Team 1's Dark Hole destroys her; Psychic Snail leaves the Deck for the
/// banished zone, and in team 0's next Standby Phase it is Special Summoned.
#[test]
fn serene_psychic_witch_banishes_a_psychic_and_brings_it_back_in_the_next_standby_phase() {
    let (witch, snail) = (card("Serene Psychic Witch"), card("Psychic Snail"));
    let Some(mut s) = field(&buried(&[mon(0, witch), deck(0, snail), hand(1, DARK_HOLE)])) else { return };
    s.prefer(&[(0, snail)]);
    s.run_both([&[Chain(witch)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", witch), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", snail), s.count(0, "mzone", snail)), (1, 0), "banished from the Deck: {}", s.context());
    s.run_both([&[Summon(FILLER)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", snail), s.count(0, "removed", snail)), (1, 0), "back at the Standby Phase: {}", s.context());
}

/// Hushed Psychic Cleric: "If this card is Normal or Flip Summoned: Change it to Defense Position." Normal Summoned, it is in
/// face-up Defense Position.
#[test]
fn hushed_psychic_cleric_turns_to_defense_when_summoned() {
    let cleric = card("Hushed Psychic Cleric");
    let Some(mut s) = field(&[hand(0, cleric)]) else { return };
    s.run(&[Summon(cleric)]).unwrap();
    clean(&s);
    assert_eq!(s.position_of(0, cleric), Some(4), "face-up Defense: {}", s.context());
}

/// Hushed Psychic Cleric: "Once per turn: You can send 1 card from your hand to the Graveyard, then target 1 Psychic-Type monster
/// in your Graveyard; banish that target." A card is sent from the hand and Psychic Snail leaves the Graveyard for the banished zone.
#[test]
fn hushed_psychic_cleric_discards_to_banish_a_psychic_from_the_graveyard() {
    let (cleric, snail) = (card("Hushed Psychic Cleric"), card("Psychic Snail"));
    let Some(mut s) = field(&[mon(0, cleric), grave(0, snail)]) else { return };
    let imps = s.count(0, "hand", FILLER);
    s.run(&[Activate(cleric)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", snail), s.count(0, "grave", snail)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "hand", FILLER), s.count(0, "grave", FILLER)), (imps - 1, 1), "one card sent from the hand: {}", s.context());
}

/// Hushed Psychic Cleric: "If this card is sent from the field to the Graveyard: Target 1 monster banished by this card's effect;
/// Special Summon that target." After banishing Psychic Snail, team 1's Dark Hole destroys the Cleric and the Snail is Special Summoned.
#[test]
fn hushed_psychic_cleric_summons_what_it_banished_when_it_is_sent_to_the_graveyard() {
    let (cleric, snail) = (card("Hushed Psychic Cleric"), card("Psychic Snail"));
    let Some(mut s) = field(&[mon(0, cleric), grave(0, snail), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Activate(cleric), EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", cleric), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", snail), s.count(0, "removed", snail)), (1, 0), "{}", s.context());
}

/// ESP Amplifier: "All face-up Psychic-Type monsters you controlled when this card was activated gain 300 ATK for each of your
/// Psychic-Type monsters that is removed from play when this card resolves. During the End Phase, remove from play all monsters
/// that were affected by this effect." With two Psychic monsters banished, both Psychic monsters on the field gain 600 ATK, and at
/// the End Phase they are banished.
#[test]
fn esp_amplifier_raises_psychic_monsters_by_300_per_banished_psychic_and_banishes_them_at_the_end_phase() {
    let (esp, snail, protector) = (card("ESP Amplifier"), card("Psychic Snail"), card("Mind Protector"));
    let Some(mut s) = field(&[hand(0, esp), mon(0, snail), mon(0, protector), banished(0, snail), banished(0, protector)]) else { return };
    s.run(&[Activate(esp)]).unwrap();
    clean(&s);
    assert_eq!((s.attack_of(0, snail), s.attack_of(0, protector)), (Some(1900 + 600), Some(600)), "{}", s.context());
    s.run(&[EndTurn]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", snail), s.count(0, "mzone", protector)), (0, 0), "{}", s.context());
    assert_eq!((s.count(0, "removed", snail), s.count(0, "removed", protector)), (2, 2), "{}", s.context());
}

/// Brain Hazard: "Select 1 of your removed from play Psychic-Type monsters, and Special Summon it." Set at the start, it is
/// activated and Psychic Snail comes back from the banished zone.
#[test]
fn brain_hazard_summons_a_banished_psychic() {
    let (hazard, snail) = (card("Brain Hazard"), card("Psychic Snail"));
    let Some(mut s) = field(&[set(0, hazard), banished(0, snail)]) else { return };
    s.run(&[Activate(hazard)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", snail), s.count(0, "removed", snail), s.count(0, "szone", hazard)), (1, 0, 1), "{}", s.context());
}

/// Brain Hazard: "When this card is removed from the field, destroy that monster." Team 1's Mystical Space Typhoon destroys
/// Brain Hazard and the Snail it brought back is destroyed.
#[test]
fn brain_hazard_destroys_its_monster_when_it_leaves_the_field() {
    let (hazard, snail) = (card("Brain Hazard"), card("Psychic Snail"));
    let Some(mut s) = field(&[set(0, hazard), banished(0, snail), hand(1, MST)]) else { return };
    s.run_both([&[Activate(hazard), EndTurn], &[Activate(MST)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", hazard), s.count(0, "grave", snail), s.count(0, "mzone", snail)), (1, 1, 0), "{}", s.context());
}

/// Brain Hazard: "When that monster is destroyed, destroy this card." Team 1's Smashing Ground destroys the Snail and Brain
/// Hazard goes with it.
#[test]
fn brain_hazard_is_destroyed_with_its_monster() {
    let (hazard, snail) = (card("Brain Hazard"), card("Psychic Snail"));
    let Some(mut s) = field(&[set(0, hazard), banished(0, snail), hand(1, SMASHING_GROUND), mon(1, FILLER)]) else { return };
    s.run_both([&[Activate(hazard), EndTurn], &[Activate(SMASHING_GROUND)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", snail), s.count(0, "grave", hazard), s.count(0, "szone", hazard)), (1, 1, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Traps and Spells
// ---------------------------------------------------------------------------------------------------------------

/// Soundproofed: "This card can only be activated at the start of Main Phase 1, and only if you control no face-up Synchro
/// Monsters. Neither player can Special Summon a Synchro Monster until your opponent's next End Phase." Without it Krebons and a
/// Feral Imp make Goyo Guardian; after it Goyo Guardian is not offered in the turn, and it is again in the turn after the opponent's.
#[test]
fn soundproofed_stops_synchro_summons_until_the_opponents_next_end_phase() {
    let (krebons, soundproofed) = (card("Krebons"), card("Soundproofed"));
    let spawns = [hand(0, soundproofed), mon(0, krebons), mon(0, FILLER)];
    let offered = |s: &Scenario| s.prompt()["special_summons"].as_array().is_some_and(|l| l.iter().any(|c| c["cid"] == GOYO));
    let Some(mut s) = field_extra(&[GOYO], &spawns) else { return };
    s.run(&[]).unwrap();
    assert!(offered(&s), "the control: Goyo Guardian can be Synchro Summoned: {}", s.context());

    let Some(mut s) = field_extra(&[GOYO], &spawns) else { return };
    s.run(&[Activate(soundproofed)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", soundproofed), 1, "{}", s.context());
    assert!(!offered(&s), "no Synchro Summon this turn: {}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert!(offered(&s), "in team 0's next turn the lock is over: {}", s.context());
}

/// Soundproofed: "...only if you control no face-up Synchro Monsters." With Goyo Guardian face-up on the field it can't be activated.
#[test]
fn soundproofed_cannot_be_activated_with_a_synchro_monster() {
    let soundproofed = card("Soundproofed");
    let Some(mut s) = field(&[hand(0, soundproofed), mon(0, GOYO)]) else { return };
    let r = s.run(&[Activate(soundproofed)]);
    assert!(r.is_err_and(|e| e.contains("never became possible")), "{}", s.context());
    assert_eq!(s.count(0, "hand", soundproofed), 1, "{}", s.context());
}

/// Debunk: "When a monster effect is activated in the hand or GY: Negate the activation, and if you do, banish it." Team 1 activates
/// Priestess with Eyes of Blue's Graveyard effect against team 0's Set Debunk: the effect is negated (Blue-Eyes White Dragon stays on
/// the field) and Priestess is banished.
#[test]
fn debunk_negates_a_graveyard_effect_and_banishes_the_monster() {
    let (debunk, priestess) = (card("Debunk"), card("Priestess with Eyes of Blue"));
    let Some(mut s) = field(&[set(0, debunk), grave(1, priestess), mon(1, BEWD)]) else { return };
    s.run_both([&[EndTurn, Chain(debunk)], &[Activate(priestess)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "removed", priestess), s.count(1, "grave", priestess), s.count(1, "mzone", priestess)), (1, 0, 0), "{}", s.context());
    assert_eq!((s.count(1, "mzone", BEWD), s.count(0, "grave", debunk)), (1, 1), "the effect did not resolve: {}", s.context());
}

/// Debunk: the same, for an effect activated from the hand. Team 1's Sage with Eyes of Blue is discarded for its cost and its
/// effect is negated: Dark Magician Girl is not sent and Blue-Eyes White Dragon stays in the Deck.
#[test]
fn debunk_negates_an_effect_activated_from_the_hand() {
    let (debunk, sage) = (card("Debunk"), card("Sage with Eyes of Blue"));
    let dmg = 4766;
    let Some(mut s) = field(&[set(0, debunk), hand(1, sage), mon(1, dmg), deck(1, FILLER), deck(1, FILLER), deck(1, FILLER), deck(1, FILLER), deck(1, FILLER), deck(1, FILLER), deck(1, BEWD)]) else { return };
    s.run_both([&[EndTurn, Chain(debunk)], &[Activate(sage)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", debunk), 1, "{}", s.context());
    assert_eq!((s.count(1, "mzone", dmg), s.count(1, "grave", dmg), s.count(1, "mzone", BEWD)), (1, 0, 0), "negated: {}", s.context());
}

/// Sealing Ceremony of Mokuton: "Once per turn: You can Tribute 1 face-up EARTH monster, then target up to 2 cards in the
/// opponent's GY; banish those targets." Giant Soldier of Stone is Tributed and Warwolf and Larvas leave team 1's Graveyard.
#[test]
fn sealing_ceremony_of_mokuton_tributes_an_earth_monster_to_banish_two_cards() {
    let seal = card("Sealing Ceremony of Mokuton");
    let Some(mut s) = field(&[set(0, seal), mon(0, GIANT_SOLDIER), grave(1, WARWOLF), grave(1, LARVAS)]) else { return };
    s.prefer(&[(1, WARWOLF), (1, LARVAS)]);
    s.prefer_most(true);
    s.run(&[Activate(seal)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", seal), s.count(0, "grave", GIANT_SOLDIER)), (1, 1), "{}", s.context());
    assert_eq!((s.count(1, "removed", WARWOLF), s.count(1, "removed", LARVAS)), (1, 1), "{}", s.context());
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(1, "grave", LARVAS)), (0, 0), "{}", s.context());
}

/// Sealing Ceremony of Mokuton: its cost is a face-up EARTH monster. With only a DARK Feral Imp it has nothing to Tribute and
/// the Graveyard stays as it is.
#[test]
fn sealing_ceremony_of_mokuton_needs_an_earth_monster() {
    let seal = card("Sealing Ceremony of Mokuton");
    let Some(mut s) = field(&[set(0, seal), mon(0, FILLER), grave(1, WARWOLF)]) else { return };
    let r = s.run(&[Activate(seal), Activate(seal)]);
    assert!(r.is_err_and(|e| e.contains("never became possible")), "{}", s.context());
    assert_eq!((s.count(0, "mzone", FILLER), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
}

/// Safe Zone: "...that face-up monster cannot be destroyed by battle or your opponent's card effects..." Team 1's Dark Hole
/// destroys Warwolf, its own, but not the Imp Safe Zone protects; then Warwolf (2000) of its own can't destroy it in battle either.
#[test]
fn safe_zone_protects_its_monster_from_battle_and_effects() {
    let zone = card("Safe Zone");
    let Some(mut s) = field(&[set(0, zone), mon(0, FILLER), mon(1, WARWOLF), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Activate(zone), EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", FILLER), 1, "not destroyed by Dark Hole: {}", s.context());
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());

    let Some(mut s) = field(&[set(0, zone), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Activate(zone), EndTurn], &[EndTurn, Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", FILLER), 1, "not destroyed by battle: {}", s.context());
    assert_eq!(s.lp(0), 8000 - 700, "the battle happened, with damage: {}", s.context());
}

/// Safe Zone: "... also it cannot attack your opponent directly." Without the Trap the Imp attacks directly in its owner's turn
/// and team 1 loses 1300 Life Points; with it the attack is not offered.
#[test]
fn safe_zone_stops_its_monster_from_attacking_directly() {
    let zone = card("Safe Zone");
    let Some(mut s) = field(&[mon(0, FILLER)]) else { return };
    s.run_both([&[EndTurn, EndTurn, Attack(FILLER)], &[EndTurn]]).unwrap();
    s.run(&[]).unwrap();
    assert_eq!(s.lp(1), 8000 - 1300, "the control: a direct attack: {}", s.context());

    let Some(mut s) = field(&[set(0, zone), mon(0, FILLER)]) else { return };
    let r = s.run_both([&[Activate(zone), EndTurn, Attack(FILLER)], &[EndTurn]]);
    assert!(r.is_err_and(|e| e.contains("can't attack")), "no direct attack: {}", s.context());
    assert_eq!(s.lp(1), 8000, "{}", s.context());
}

/// Safe Zone: "When this card leaves the field, destroy that monster." Team 1's Mystical Space Typhoon destroys Safe Zone and the
/// protected Imp is destroyed with it.
#[test]
fn safe_zone_destroys_its_monster_when_it_leaves_the_field() {
    let zone = card("Safe Zone");
    let Some(mut s) = field(&[set(0, zone), mon(0, FILLER), hand(1, MST)]) else { return };
    s.run_both([&[Activate(zone), EndTurn], &[Activate(MST)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", zone), s.count(0, "grave", FILLER), s.count(0, "mzone", FILLER)), (1, 1, 0), "{}", s.context());
}

/// Harmonic Waves: "Target 1 face-up monster on the field; it becomes Level 4 until the End Phase." Blue-Eyes White Dragon
/// (Level 8) becomes Level 4 and is Level 8 again after the End Phase.
#[test]
fn harmonic_waves_makes_a_monster_level_4_until_the_end_phase() {
    let waves = card("Harmonic Waves");
    let Some(mut s) = field(&[hand(0, waves), mon(0, BEWD)]) else { return };
    s.run(&[Activate(waves)]).unwrap();
    clean(&s);
    assert_eq!(s.level_of(0, BEWD), Some(4), "{}", s.context());
    s.run(&[EndTurn]).unwrap();
    clean(&s);
    assert_eq!(s.level_of(0, BEWD), Some(8), "back after the End Phase: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Monsters
// ---------------------------------------------------------------------------------------------------------------

/// The Suppression Pluto: "Once per turn: You can declare 1 card name; look at your opponent's hand, then if they have the
/// declared card in their hand, apply 1 of these effects. ● Take control of 1 monster your opponent controls." Dark Hole is
/// declared and in team 1's hand: Warwolf comes over.
#[test]
fn the_suppression_pluto_takes_control_of_a_monster_when_the_declared_card_is_in_hand() {
    let pluto = card("The Suppression Pluto");
    let Some(mut s) = field(&[mon(0, pluto), mon(1, WARWOLF), hand(1, DARK_HOLE)]) else { return };
    s.declare_card(Some(DARK_HOLE));
    s.choose_options(&[0]);
    s.run(&[Activate(pluto)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", WARWOLF), s.count(1, "mzone", WARWOLF)), (1, 0), "{}", s.context());
}

/// The Suppression Pluto: "● Destroy 1 Spell/Trap your opponent controls, then you can Set the destroyed Spell/Trap on your
/// field." Dark Hole is declared; the second effect destroys team 1's Mystical Space Typhoon.
#[test]
fn the_suppression_pluto_destroys_a_spell_or_trap_when_the_declared_card_is_in_hand() {
    let pluto = card("The Suppression Pluto");
    let Some(mut s) = field(&[mon(0, pluto), mon(1, WARWOLF), set(1, MST), hand(1, DARK_HOLE)]) else { return };
    s.declare_card(Some(DARK_HOLE));
    s.choose_options(&[1]);
    s.run(&[Activate(pluto)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "szone", MST), s.count(1, "mzone", WARWOLF), s.count(0, "mzone", WARWOLF)), (0, 1, 0), "{}", s.context());
    assert_eq!(s.count(1, "grave", MST) + s.count(0, "szone", MST), 1, "destroyed, and maybe Set on its side: {}", s.context());
}

/// The Suppression Pluto: a wrong guess does nothing. Team 1 holds no Pot of Greed, so Warwolf stays.
#[test]
fn the_suppression_pluto_does_nothing_when_the_declared_card_is_not_in_hand() {
    let pluto = card("The Suppression Pluto");
    let Some(mut s) = field(&[mon(0, pluto), mon(1, WARWOLF), hand(1, DARK_HOLE)]) else { return };
    s.declare_card(Some(4844)); // Pot of Greed
    s.run(&[Activate(pluto)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", WARWOLF), s.count(1, "mzone", WARWOLF), s.count(1, "hand", DARK_HOLE)), (0, 1, 1), "{}", s.context());
}

/// The Supremacy Sun: "Cannot be Special Summoned, except by its own effect." Monster Reborn, which is the only card here that
/// could revive it, is offered and resolves (a Feral Imp the hand-size discard put in the Graveyard is its other target) but
/// the Sun, preferred as its target, stays in the Graveyard.
#[test]
fn the_supremacy_sun_cannot_be_special_summoned_by_another_card() {
    let sun = card("The Supremacy Sun");
    let Some(mut s) = field(&[grave(0, sun), hand(0, MONSTER_REBORN)]) else { return };
    s.prefer(&[(0, sun), (0, FILLER)]);
    s.run(&[Activate(MONSTER_REBORN)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", sun), s.count(0, "mzone", sun)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "grave", MONSTER_REBORN), s.count(0, "mzone", FILLER)), (1, 1), "it revived the Imp instead: {}", s.context());
}

/// The Supremacy Sun: "After this face-up card on the field is destroyed and sent to the Graveyard, during the Standby Phase of
/// the next turn: You can discard 1 card; Special Summon this card from the Graveyard." Team 1's Dark Hole destroys it; in team
/// 0's next Standby Phase it is discarded for and summoned again.
#[test]
fn the_supremacy_sun_comes_back_in_the_next_standby_phase_for_a_discard() {
    let sun = card("The Supremacy Sun");
    let Some(mut s) = field(&[mon(0, sun), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Chain(sun)], &[Activate(DARK_HOLE), EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", sun), s.count(0, "grave", sun)), (1, 0), "{}", s.context());
    assert_eq!(s.attack_of(0, sun), Some(3000), "{}", s.context());
    assert!(s.count(0, "grave", FILLER) >= 1, "the discard: {}", s.context());
}

/// Feedback Warrior: "When this card is Normal or Special Summoned: You can target 1 face-up monster you control; it becomes
/// Level 3." Normal Summoned next to a Level 4 Feral Imp, it makes the Imp Level 3.
#[test]
fn feedback_warrior_makes_a_monster_level_3_when_normal_summoned() {
    let warrior = card("Feedback Warrior");
    let Some(mut s) = field(&[hand(0, warrior), mon(0, FILLER)]) else { return };
    s.run(&[Summon(warrior), Chain(warrior)]).unwrap();
    clean(&s);
    assert_eq!((s.level_of(0, FILLER), s.level_of(0, warrior)), (Some(3), Some(3)), "{}", s.context());
}

/// Feedback Warrior: the same when Special Summoned: Monster Reborn brings it from the Graveyard and the Imp becomes Level 3.
#[test]
fn feedback_warrior_makes_a_monster_level_3_when_special_summoned() {
    let warrior = card("Feedback Warrior");
    let Some(mut s) = field(&[hand(0, MONSTER_REBORN), grave(0, warrior), mon(0, FILLER)]) else { return };
    s.prefer(&[(0, warrior), (0, FILLER)]);
    s.run(&[Activate(MONSTER_REBORN), Chain(warrior)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", warrior), s.level_of(0, FILLER)), (1, Some(3)), "{}", s.context());
}

/// Key Man the Key Warrior: "Once per turn, during your Main Phase: You can make this card Level 3 until the End Phase." The Level
/// 2 Warrior becomes Level 3, and is Level 2 again after the End Phase.
#[test]
fn key_man_the_key_warrior_becomes_level_3_until_the_end_phase() {
    let key = card("Key Man the Key Warrior");
    let Some(mut s) = field(&[mon(0, key)]) else { return };
    assert_eq!(s.level_of(0, key), Some(2), "{}", s.context());
    s.run(&[Activate(key)]).unwrap();
    clean(&s);
    assert_eq!(s.level_of(0, key), Some(3), "{}", s.context());
    s.run(&[EndTurn]).unwrap();
    clean(&s);
    assert_eq!(s.level_of(0, key), Some(2), "back after the End Phase: {}", s.context());
}

/// Tenshin: "This card gains 400 ATK for each face-up Level 2 monster you control." Alone it counts itself (800 + 400); with
/// Key Man the Key Warrior (Level 2) it is 800 + 800, and when Key Man becomes Level 3 only Tenshin counts and it drops to 1200.
#[test]
fn tenshin_gains_400_attack_for_each_face_up_level_2_monster() {
    let (tenshin, key) = (card("Tenshin"), card("Key Man the Key Warrior"));
    let Some(s) = field(&[mon(0, tenshin)]) else { return };
    assert_eq!(s.attack_of(0, tenshin), Some(1200), "itself: {}", s.context());

    let Some(mut s) = field(&[mon(0, tenshin), mon(0, key)]) else { return };
    assert_eq!(s.attack_of(0, tenshin), Some(1600), "two Level 2 monsters: {}", s.context());
    s.run(&[Activate(key)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, tenshin), Some(1200), "Key Man is Level 3: {}", s.context());
}

/// The Suppression Pluto: "...then you can Set the destroyed Spell/Trap on your field." The "Set it?" question's default answer is
/// yes: team 1's Mystical Space Typhoon is destroyed and lies Set on Pluto's side, not in team 1's Graveyard.
#[test]
fn the_suppression_pluto_sets_the_destroyed_spell_on_its_own_field() {
    let pluto = card("The Suppression Pluto");
    let Some(mut s) = field(&[mon(0, pluto), set(1, MST), hand(1, DARK_HOLE)]) else { return };
    s.declare_card(Some(DARK_HOLE));
    s.run(&[Activate(pluto)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", MST), s.count(1, "szone", MST), s.count(1, "grave", MST)), (1, 0, 0), "{}", s.context());
    assert_eq!(s.count(1, "hand", DARK_HOLE), 1, "the hand was only looked at: {}", s.context());
}

/// Safe Zone: "When that monster leaves the field, destroy this card." A Tribute is no destruction: the protected Imp is Tributed
/// for Orion the Battle King's Tribute Summon and Safe Zone goes to the Graveyard with it.
#[test]
fn safe_zone_is_destroyed_when_its_monster_leaves_the_field_other_than_by_destruction() {
    let (zone, orion) = (card("Safe Zone"), card("Orion the Battle King")); // Level 5: one Tribute
    let Some(mut s) = field(&[set(0, zone), mon(0, FILLER), hand(0, orion)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run(&[Activate(zone), Summon(orion)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", orion), s.count(0, "grave", FILLER)), (1, 1), "the Imp was Tributed: {}", s.context());
    assert_eq!((s.count(0, "grave", zone), s.count(0, "szone", zone)), (1, 0), "Safe Zone went with it: {}", s.context());
}

/// Sealing Ceremony of Mokuton (a Continuous Trap, Set and activated in the next turn): the Activation stays on the field and its
/// effect, "Once per turn", Tributes one Giant Soldier of Stone and banishes one card of team 1's Graveyard; with a second Soldier
/// the effect is not on offer again in that turn, and is in the next one.
#[test]
fn sealing_ceremony_of_mokuton_is_activated_and_its_effect_used_once_each_turn() {
    let seal = card("Sealing Ceremony of Mokuton");
    let Some(mut s) = field(&[hand(0, seal), mon(0, GIANT_SOLDIER), mon(0, GIANT_SOLDIER), grave(1, WARWOLF), grave(1, LARVAS)]) else { return };
    s.prefer(&[(1, WARWOLF)]);
    let banished = |s: &Scenario| s.state()[1]["removed"].as_array().map_or(0, Vec::len);
    s.run(&[SetSpell(seal), Activate(seal)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", seal), 1, "the Trap stays on the field: {}", s.context());
    assert_eq!((s.count(0, "mzone", GIANT_SOLDIER), s.count(0, "grave", GIANT_SOLDIER), banished(&s)), (1, 1, 1), "{}", s.context());
    assert_eq!(s.count(1, "removed", WARWOLF), 1, "{}", s.context());
    assert!(!offers(&s, "activates", seal), "once per turn: the second Soldier is not Tributed: {}", s.context());

    s.run(&[Activate(seal)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", GIANT_SOLDIER), s.count(0, "grave", GIANT_SOLDIER), banished(&s)), (0, 2, 2), "the next turn's use: {}", s.context());
}

/// Sealing Ceremony of Mokuton: "target up to 2 cards": one is enough, and only the opponent's Graveyard counts. With Warwolf and
/// Larvas in team 1's and Larvas in team 0's, choosing just team 1's Warwolf banishes it alone.
#[test]
fn sealing_ceremony_of_mokuton_may_banish_just_one_card_of_the_opponents_graveyard() {
    let seal = card("Sealing Ceremony of Mokuton");
    let Some(mut s) = field(&[set(0, seal), mon(0, GIANT_SOLDIER), grave(1, WARWOLF), grave(1, LARVAS), grave(0, LARVAS)]) else { return };
    s.prefer(&[(1, WARWOLF)]);
    s.run(&[Activate(seal)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "removed", WARWOLF), s.count(1, "grave", LARVAS), s.count(0, "grave", LARVAS)), (1, 1, 1), "{}", s.context());
}

fn offers(s: &Scenario, list: &str, cid: u16) -> bool {
    s.prompt()[list].as_array().is_some_and(|v| v.iter().any(|c| c["cid"] == cid))
}

/// Safe Zone: its "cannot attack directly" condition reads its target. Book of Moon turns the protected Imp face-down: the
/// target is lost while both stay on the field, and the upstream condition indexed the missing target whenever the core
/// checked who may attack directly: a Lua error the fuzz found (seed 74951). Our override checks that the target is there.
#[test]
fn safe_zone_survives_losing_its_target() {
    let [zone, moon] = ["Safe Zone", "Book of Moon"].map(card);
    let Some(mut s) = field(&[set(0, zone), mon(0, FILLER), mon(0, WARWOLF), hand(0, moon)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run_both([&[Activate(zone), Activate(moon), EndTurn, Attack(WARWOLF)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 8000 - 2000, "Warwolf attacks directly: {}", s.context());
}
