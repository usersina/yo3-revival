//! Post-5D's batch 14 (engine/added, "Post-5D's batch 14: Trey's Chronomaly (ZEXAL)"): Trey's Chronomaly monsters without
//! the Xyz Monsters the game can't show, and the anime-only support they bring back (Chronomaly Resonance, Palenque
//! Sarcophagus, Heart of Stone, Thunder Pot, Orichalcum Mirage). Printed cards play with anime off
//! (`Scenario::start_field`), the anime versions and the anime-only cards with it on (`start_anime_field`). Each scenario
//! runs the real core and compares both clients' boards after each step. Neither player has a Battle Phase in turn 1.
//! Two overrides (`engine/overrides/`): Chronomaly Resonance does nothing when the hand no longer has a monster to bring (its
//! script stopped on a Lua error), and Heart of Stone answers only its player's own attacks.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 EARTH, 2000/100, no effect
const SUMMONED_SKULL: u16 = 4028; // Level 6, 2500/1200, vanilla
const BLUE_EYES: u16 = 4007; // Level 8, 3000/2500

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}\n{}", s.problems, s.context());
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(cid: u16) -> Spawn { Spawn { team: 0, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

fn duel(anime: bool, spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    // Ten fillers on top of the cards given for the Deck, so the opening and turn draws leave them in it.
    let (below, rest): (Vec<Spawn>, Vec<Spawn>) = spawns.iter().partition(|s| matches!(s.place, Deck));
    let all: Vec<Spawn> = rest.into_iter().chain([deck(FILLER); 10]).chain(below).collect();
    let start = if anime { Scenario::start_anime_field } else { Scenario::start_field };
    let mut s = start(&dir, 7, 8000, decks, &all).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard takes Feral Imps, not the card under test
    Some(s)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(false, spawns) }
fn anime(spawns: &[Spawn]) -> Option<Scenario> { duel(true, spawns) }
fn ch(name: &str) -> u16 { card(&format!("Chronomaly {name}")) }

// ---------------------------------------------------------------------------------------------------------------
// Summons from the hand and Graveyard
// ---------------------------------------------------------------------------------------------------------------

/// Crystal Bones: "If your opponent controls a monster and you control no monsters, you can Special Summon this card (from
/// your hand). When Summoned this way: You can Special Summon 1 "Chronomaly" monster from your hand or Graveyard". Moai:
/// "If you control a "Chronomaly" monster, you can Special Summon this card (from your hand) in Defense Position."
#[test]
fn crystal_bones_opens_and_the_moai_follow() {
    let [bones, golem, moai] = ["Crystal Bones", "Mud Golem", "Moai"].map(ch);
    let Some(mut s) = field(&[hand(0, bones), grave(0, golem), hand(0, moai), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, golem)]);
    s.run(&[SpSummon(bones), Chain(bones), SpSummon(moai)]).unwrap();
    assert_eq!([bones, golem, moai].map(|c| s.count(0, "mzone", c)), [1, 1, 1], "{}", s.context());
    assert_eq!(s.position_of(0, moai), Some(4), "{}", s.context());
    clean(&s);
}

/// Moai Carrier: "If your opponent controls a card and you control no cards, you can Special Summon this card (from your
/// hand)." Tula Guardian: "If there is a face-up Field Spell Card on the field, you can Special Summon this card".
#[test]
fn moai_carrier_and_tula_guardian_special_summon_themselves() {
    let [carrier, tula] = ["Moai Carrier", "Tula Guardian"].map(ch);
    let Some(mut s) = field(&[hand(0, carrier), mon(1, WARWOLF)]) else { return };
    s.run(&[SpSummon(carrier)]).unwrap();
    assert_eq!(s.count(0, "mzone", carrier), 1, "{}", s.context());
    clean(&s);
    let sogen = card("Sogen");
    let Some(mut s) = field(&[hand(0, tula), hand(0, sogen)]) else { return };
    s.run(&[Activate(sogen), SpSummon(tula)]).unwrap();
    assert_eq!(s.count(0, "mzone", tula), 1, "{}", s.context());
    clean(&s);
}

/// Winged Sphinx: "When this card is Normal Summoned: You can target 1 Level 5 "Chronomaly" monster in your Graveyard; Special
/// Summon that target."
#[test]
fn winged_sphinx_revives_a_level_5() {
    let [sphinx, moai] = ["Winged Sphinx", "Moai"].map(ch);
    let Some(mut s) = field(&[hand(0, sphinx), mon(0, FILLER), grave(0, moai)]) else { return };
    s.run(&[Summon(sphinx), Chain(sphinx)]).unwrap();
    assert_eq!((s.count(0, "mzone", sphinx), s.count(0, "mzone", moai)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Winged Sphinx's anime version: "If you control a "Chronomaly" monster, you can Special Summon this card (from your hand)."
#[test]
fn the_anime_winged_sphinx_joins_a_chronomaly() {
    let [sphinx, golem] = ["Winged Sphinx", "Mud Golem"].map(ch);
    let Some(mut s) = anime(&[hand(0, sphinx), mon(0, golem)]) else { return };
    s.run(&[SpSummon(sphinx)]).unwrap();
    assert_eq!(s.count(0, "mzone", sphinx), 1, "{}", s.context());
    clean(&s);
}

/// Gordian Knot: "When this card is Normal Summoned: You can Special Summon 1 "Chronomaly" monster from your hand, and if you
/// do, this card's Level becomes the current Level of that Special Summoned monster." Sol Monolith: "You can target 1
/// "Chronomaly" monster you control; its Level becomes 6."
#[test]
fn gordian_knot_and_sol_monolith_change_levels() {
    let [knot, monolith] = ["Gordian Knot", "Sol Monolith"].map(ch);
    let Some(mut s) = field(&[hand(0, knot), hand(0, monolith)]) else { return };
    s.run(&[Summon(knot), Chain(knot)]).unwrap();
    assert_eq!((s.count(0, "mzone", monolith), s.level_of(0, knot)), (1, Some(6)), "{}", s.context());
    clean(&s);
    let golem = ch("Mud Golem");
    let Some(mut s) = field(&[mon(0, monolith), mon(0, golem)]) else { return };
    s.run(&[Activate(monolith)]).unwrap();
    assert_eq!(s.level_of(0, golem), Some(6), "{}", s.context());
    clean(&s);
}

/// Acambaro Figures: "If this card is in your GY: You can pay 1000 LP; Special Summon this card, but return it to the hand
/// during the End Phase."
#[test]
fn acambaro_figures_come_back_for_a_turn() {
    let figures = ch("Acambaro Figures");
    let Some(mut s) = field(&[grave(0, figures)]) else { return };
    s.run(&[Activate(figures)]).unwrap();
    assert_eq!((s.count(0, "mzone", figures), s.lp(0)), (1, 7000), "{}", s.context());
    s.run(&[EndTurn]).unwrap();
    assert_eq!(s.count(0, "mzone", figures), 0, "{}", s.context());
    clean(&s);
}

/// Acambaro Figures: "If a "Chronomaly" monster(s) you control would be destroyed by battle …, you can discard this card
/// instead."
#[test]
fn acambaro_figures_are_discarded_for_another() {
    let [figures, golem] = ["Acambaro Figures", "Mud Golem"].map(ch);
    let Some(mut s) = field(&[hand(0, figures), mon(0, golem), mon(1, BLUE_EYES)]) else { return };
    s.run_both([&[EndTurn], &[Attack(BLUE_EYES), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "mzone", golem), s.count(0, "grave", figures)), (1, 1), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Searches
// ---------------------------------------------------------------------------------------------------------------

/// Nebra Disk: "When this card is Normal Summoned: You can add 1 "Chronomaly" card from your Deck to your hand". Crystal
/// Skull: "If you control a "Chronomaly" monster: You can discard this card to the Graveyard; add 1 "Chronomaly" monster
/// from your Deck or Graveyard to your hand".
#[test]
fn nebra_disk_and_crystal_skull_search() {
    let [disk, skull, golem] = ["Nebra Disk", "Crystal Skull", "Mud Golem"].map(ch);
    let Some(mut s) = field(&[hand(0, disk), deck(skull), deck(golem)]) else { return };
    s.prefer(&[(0, skull), (0, golem)]);
    s.run(&[Summon(disk), Chain(disk)]).unwrap();
    assert_eq!(s.count(0, "hand", skull), 1, "{}", s.context());
    s.run(&[Activate(skull)]).unwrap();
    assert_eq!((s.count(0, "grave", skull), s.count(0, "hand", golem)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Nebra Disk: "If this card is in the Graveyard and all monsters you control are "Chronomaly" monsters (min. 1): You can
/// Special Summon this card in Defense Position."
#[test]
fn nebra_disk_returns_from_the_graveyard() {
    let [disk, golem] = ["Nebra Disk", "Mud Golem"].map(ch);
    let Some(mut s) = field(&[grave(0, disk), mon(0, golem)]) else { return };
    s.run(&[Activate(disk)]).unwrap();
    assert_eq!(s.position_of(0, disk), Some(4), "{}", s.context());
    clean(&s);
}

/// Magella Globe: "You can Tribute this card; Special Summon 1 "Chronomaly" monster from your Deck … If this card is in your
/// GY, except the turn it was sent there: You can banish 1 "Chronomaly" card from your GY …; add this card to your hand."
#[test]
fn magella_globe_brings_one_from_the_deck_and_comes_back() {
    let [globe, golem, moai] = ["Magella Globe", "Mud Golem", "Moai"].map(ch);
    let Some(mut s) = field(&[mon(0, globe), deck(golem), grave(0, moai)]) else { return };
    s.run(&[Activate(globe)]).unwrap();
    assert_eq!(s.count(0, "mzone", golem), 1, "{}", s.context());
    s.run(&[EndTurn, Activate(globe)]).unwrap();
    assert_eq!((s.count(0, "hand", globe), s.count(0, "removed", moai)), (1, 1), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Strength and position
// ---------------------------------------------------------------------------------------------------------------

/// Tuspa Rocket: "You can send 1 "Chronomaly" monster from your Deck or Extra Deck to the GY, then target 1 face-up monster on
/// the field; it loses ATK equal to the Level/Rank of the monster sent to the GY x 200". Moai is Level 5.
#[test]
fn tuspa_rocket_weakens_by_the_level_sent() {
    let [rocket, moai] = ["Tuspa Rocket", "Moai"].map(ch);
    let Some(mut s) = field(&[hand(0, rocket), deck(moai), mon(1, BLUE_EYES)]) else { return };
    s.prefer(&[(1, BLUE_EYES)]);
    s.run(&[Summon(rocket), Chain(rocket)]).unwrap();
    assert_eq!((s.attack_of(1, BLUE_EYES), s.count(0, "grave", moai)), (Some(2000), 1), "{}", s.context());
    clean(&s);
}

/// Cabrera Trebuchet: "You can Tribute 1 other "Chronomaly" monster, then target 1 face-up monster your opponent controls; its
/// ATK becomes 0 until the End Phase." The anime version Tributes any other monster and turns to Defense Position.
#[test]
fn cabrera_trebuchet_takes_all_the_attack() {
    let [trebuchet, golem] = ["Cabrera Trebuchet", "Mud Golem"].map(ch);
    for (start, tribute, position) in [(field as fn(&[Spawn]) -> Option<Scenario>, golem, 1), (anime, WARWOLF, 4)] {
        let Some(mut s) = start(&[mon(0, trebuchet), mon(0, tribute), mon(1, BLUE_EYES)]) else { return };
        s.prefer(&[(1, BLUE_EYES), (0, tribute)]);
        s.run(&[Activate(trebuchet)]).unwrap();
        assert_eq!((s.attack_of(1, BLUE_EYES), s.count(0, "grave", tribute)), (Some(0), 1), "{}", s.context());
        assert_eq!(s.position_of(0, trebuchet), Some(position), "{}", s.context());
        clean(&s);
    }
}

/// Colossal Head: "You can banish this card from your Graveyard to target 1 Level 3 or higher Attack Position monster on the
/// field; change it to face-up or face-down Defense Position." Golden Jet: "You can increase the Levels of all "Chronomaly"
/// monsters you currently control by 1."
#[test]
fn colossal_head_turns_a_monster_and_golden_jet_raises_levels() {
    let [head, jet, golem] = ["Colossal Head", "Golden Jet", "Mud Golem"].map(ch);
    let Some(mut s) = field(&[grave(0, head), mon(0, jet), mon(0, golem), mon(1, BLUE_EYES)]) else { return };
    s.prefer(&[(1, BLUE_EYES)]);
    s.run(&[Activate(head), Activate(jet)]).unwrap();
    assert!(matches!(s.position_of(1, BLUE_EYES), Some(4 | 8)), "{}", s.context());
    assert_eq!((s.count(0, "removed", head), s.level_of(0, jet), s.level_of(0, golem)), (1, Some(5), Some(5)), "{}", s.context());
    clean(&s);
}

/// Mud Golem: "If a "Chronomaly" monster you control attacks a Defense Position monster, inflict piercing battle damage".
#[test]
fn mud_golem_pierces() {
    let golem = ch("Mud Golem");
    let Some(mut s) = field(&[mon(0, golem), def(1, WARWOLF)]) else { return };
    s.run(&[Attack(golem), EndTurn]).unwrap();
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 8000 - 1600), "{}", s.context());
    clean(&s);
}

/// Mayan Machine: "This card can be treated as 2 Tributes for the Tribute Summon of a Machine-Type monster."
#[test]
fn mayan_machine_is_two_tributes() {
    let machine = ch("Mayan Machine");
    let gear = card("Ancient Gear Golem");
    let Some(mut s) = field(&[mon(0, machine), hand(0, gear)]) else { return };
    s.run(&[Summon(gear)]).unwrap();
    assert_eq!((s.count(0, "mzone", gear), s.count(0, "grave", machine)), (1, 1), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// The anime-only support
// ---------------------------------------------------------------------------------------------------------------

/// Chronomaly Resonance: "Target 1 face-up "Chronomaly" monster you control; Special Summon 1 "Chronomaly" monster from your
/// hand whose Level is equal to the target's Level +1." Aztec Mask Golem: "During your turn, if you have activated a
/// "Chronomaly" Spell Card previously this turn, you can Special Summon this card (from your hand)."
#[test]
fn resonance_brings_the_next_level_and_the_mask_golem_follows() {
    let [golem, moai, mask] = ["Mud Golem", "Moai", "Aztec Mask Golem"].map(ch);
    let resonance = ch("Resonance");
    let Some(mut s) = anime(&[hand(0, resonance), mon(0, golem), hand(0, moai), hand(0, mask)]) else { return };
    s.run(&[Activate(resonance), SpSummon(mask)]).unwrap();
    assert_eq!((s.count(0, "mzone", moai), s.count(0, "mzone", mask)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Resonance with its monster gone from the hand before it resolves (Trap Dustshoot shuffles it into the Deck): nothing
/// comes, and the duel goes on. The upstream script stopped on a Lua error.
#[test]
fn resonance_without_a_monster_left_does_nothing() {
    let [golem, moai] = ["Mud Golem", "Moai"].map(ch);
    let [resonance, dustshoot] = ["Chronomaly Resonance", "Trap Dustshoot"].map(card);
    let Some(mut s) = anime(&[hand(0, resonance), mon(0, golem), hand(0, moai), set(1, dustshoot)]) else { return };
    s.prefer(&[(0, golem), (0, moai)]);
    s.run_both([&[Activate(resonance)], &[ChainTo(dustshoot, resonance)]]).unwrap();
    assert_eq!((s.count(0, "mzone", moai), s.count(0, "hand", moai)), (0, 0), "{}", s.context());
    assert_eq!((s.count(0, "grave", resonance), s.count(1, "grave", dustshoot)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Palenque Sarcophagus: "If you control a "Chronomaly" monster: Draw 2 cards."
#[test]
fn palenque_sarcophagus_draws_two() {
    let [sarcophagus, golem] = ["Palenque Sarcophagus", "Chronomaly Mud Golem"].map(card);
    let Some(mut s) = anime(&[hand(0, sarcophagus), mon(0, golem)]) else { return };
    let before = s.state()[0]["hand"].as_array().unwrap().len();
    s.run(&[Activate(sarcophagus)]).unwrap();
    assert_eq!(s.state()[0]["hand"].as_array().unwrap().len(), before - 1 + 2, "{}", s.context());
    clean(&s);
}

/// Heart of Stone: "At the end of the Damage Step, if a "Chronomaly" monster you control attacked an opponent's monster and
/// that monster was not destroyed by the battle: Target your monster that attacked; it can attack once again in a row".
/// Mud Golem (1700, piercing) against Blue-Eyes in Defense (2500): 800 damage to its player, twice.
#[test]
fn heart_of_stone_attacks_again() {
    let [heart, golem] = ["Heart of Stone", "Chronomaly Mud Golem"].map(card);
    let Some(mut s) = anime(&[set(0, heart), mon(0, golem), def(1, BLUE_EYES)]) else { return };
    s.run(&[Attack(golem), Chain(heart), Attack(golem), EndTurn]).unwrap();
    assert_eq!((s.count(0, "grave", heart), s.lp(0)), (1, 8000 - 2 * 800), "{}", s.context());
    clean(&s);
}

/// Heart of Stone is for its player's own attacks: an opponent's Chronomaly attack gives no chance to use it. The upstream
/// script took any Chronomaly monster's attack.
#[test]
fn heart_of_stone_ignores_the_opponents_attack() {
    let [heart, golem] = ["Heart of Stone", "Chronomaly Mud Golem"].map(card);
    let Some(mut s) = anime(&[set(0, heart), def(0, BLUE_EYES), mon(1, golem)]) else { return };
    let used = s.run_both([&[Chain(heart)], &[Attack(golem)]]).is_ok();
    assert!(!used && s.count(0, "szone", heart) == 1, "{}", s.context());
    clean(&s);
}

/// Thunder Pot: "When a "Chronomaly" monster you control is targeted for an attack: Negate that attack, then end the Battle
/// Phase." Blue-Eyes and Summoned Skull wait behind it: neither attacks.
#[test]
fn thunder_pot_ends_the_battle_phase() {
    let [pot, golem] = ["Thunder Pot", "Chronomaly Mud Golem"].map(card);
    let Some(mut s) = anime(&[set(0, pot), mon(0, golem), mon(1, BLUE_EYES), mon(1, SUMMONED_SKULL)]) else { return };
    s.run_both([&[Chain(pot)], &[Attack(BLUE_EYES)]]).unwrap();
    assert_eq!((s.count(0, "mzone", golem), s.count(0, "grave", pot), s.lp(0)), (1, 1, 8000), "{}", s.context());
    assert_ne!(s.prompt()["to_bp"], true, "{}", s.context());
    clean(&s);
}

/// Orichalcum Mirage: "When an opponent's monster declares an attack: Change the attack target to another "Chronomaly" monster
/// you control." Summoned Skull goes for Mud Golem and meets Moai in Defense Position (1600) instead, which falls with no
/// damage.
#[test]
fn orichalcum_mirage_moves_the_attack() {
    let [mirage, golem, moai] = ["Orichalcum Mirage", "Chronomaly Mud Golem", "Chronomaly Moai"].map(card);
    let Some(mut s) = anime(&[set(0, mirage), mon(0, golem), def(0, moai), mon(1, SUMMONED_SKULL)]) else { return };
    s.prefer(&[(0, golem)]);
    s.run_both([&[Chain(mirage), EndTurn], &[Attack(SUMMONED_SKULL)]]).unwrap();
    assert_eq!((s.count(0, "mzone", golem), s.count(0, "grave", moai), s.lp(0)), (1, 1, 8000), "{}", s.context());
    clean(&s);
}
