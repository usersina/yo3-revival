//! Post-5D's batch 5 (engine/added/cards.tsv, "Post-5D's batch 5: Superheavy Samurai (Gong, ARC-V)"): Gong's Superheavy
//! Samurai, the Soul monsters that equip themselves, and their Synchro Monsters. Printed cards: anime off
//! (`Scenario::start_field`). Each scenario runs the real core and compares both clients' boards after each step. The deck
//! wants no Spell or Trap in its Graveyard; every scenario keeps it so unless it says otherwise.
//! Covered: the summons from the hand (Big Waraji, Trumpeter, Stealthy, Thief), the summons and searches (Magnet, Motorbike,
//! Scales, Flutist, Security, Wagon, Drum), the Soul monsters as equips (Soulclaw, Soulhorns, Soulpiercer), attacking in
//! Defense Position (Big Benkei), each Synchro Monster's summon with its effect (Swordmaster Musashi, Ogre Shutendoji,
//! Warlord Susanowo, Beast Kyubi, Steam Train King) and Thief's destruction. Not covered here: the Quick Effects and
//! damage-step effects (Blowtorch, Helper, Fist, Flutist's negation, Soulbang Cannon, Soulbeads, Soulbuster Gauntlet,
//! Soulshield Wall, Soulfire Suit, Kabuto, Prepped Defense, Gigagloves, Brave Masurawo, Battleball, Transporter, Soulgaia
//! Booster, Soulpeacemaker, Soulbreaker Armor); the self-play and fuzz of `task check:added` play them.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 EARTH, 2000/100, no effect
const POLYMERIZATION: u16 = 4837; // a Spell for the opponent's field and Graveyard

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}\n{}", s.problems, s.context());
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// Six filler cards on top of the Deck, so the opening and turn draws leave these cards in it.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

fn duel(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], extra), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard takes Feral Imps, not the card under test
    Some(s)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(&[], spawns) }

fn sh(name: &str) -> u16 { card(&format!("Superheavy Samurai {name}")) }

// ---------------------------------------------------------------------------------------------------------------
// Summons from the hand
// ---------------------------------------------------------------------------------------------------------------

/// Big Waraji, Trumpeter and Stealthy: "If you have no Spell/Trap Cards in your Graveyard, you can Special Summon this card
/// (from your hand)."
#[test]
fn waraji_trumpeter_and_stealthy_special_summon_themselves() {
    let [waraji, trumpeter, stealthy] = ["Big Waraji", "Trumpeter", "Stealthy"].map(sh);
    let Some(mut s) = field(&buried(&[hand(0, waraji), hand(0, trumpeter), hand(0, stealthy)])) else { return };
    s.run(&[SpSummon(waraji), SpSummon(trumpeter), SpSummon(stealthy)]).unwrap();
    assert_eq!([waraji, trumpeter, stealthy].map(|c| s.count(0, "mzone", c)), [1, 1, 1], "{}", s.context());
    clean(&s);
}

/// The same with a Spell in the Graveyard: Big Waraji is not offered.
#[test]
fn big_waraji_needs_no_spell_or_trap_in_the_graveyard() {
    let waraji = sh("Big Waraji");
    let Some(mut s) = field(&buried(&[hand(0, waraji), grave(0, POLYMERIZATION)])) else { return };
    let err = s.run(&[SpSummon(waraji)]).expect_err("a Spell in the Graveyard");
    assert!(err.contains("never became possible"), "{err}");
}

// ---------------------------------------------------------------------------------------------------------------
// Summons and searches
// ---------------------------------------------------------------------------------------------------------------

/// Magnet: "When this card is Normal Summoned: You can Special Summon 1 Level 4 or lower "Superheavy Samurai" monster from
/// your hand, then change this card to Defense Position."
#[test]
fn magnet_special_summons_a_samurai_and_goes_to_defense() {
    let [magnet, brawler] = ["Magnet", "Blue Brawler"].map(sh);
    let Some(mut s) = field(&buried(&[hand(0, magnet), hand(0, brawler)])) else { return };
    s.decline(&[brawler]);
    s.run(&[Summon(magnet), Chain(magnet)]).unwrap();
    assert_eq!((s.count(0, "mzone", brawler), s.position_of(0, magnet)), (1, Some(4)), "{}", s.context());
    clean(&s);
}

/// Motorbike: "If you have no Spells/Traps in your GY: You can discard this card; add 1 "Superheavy Samurai" monster from
/// your Deck to your hand, except "Superheavy Samurai Motorbike"."
#[test]
fn motorbike_discards_itself_to_search_a_samurai() {
    let [motorbike, kabuto] = ["Motorbike", "Kabuto"].map(sh);
    let Some(mut s) = field(&buried(&[hand(0, motorbike), deck(0, kabuto)])) else { return };
    s.run(&[Activate(motorbike)]).unwrap();
    assert_eq!((s.count(0, "grave", motorbike), s.count(0, "hand", kabuto)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Scales: "If this card is Normal or Special Summoned: You can target 1 Level 4 or lower "Superheavy Samurai" monster in
/// your Graveyard, except "Superheavy Samurai Scales"; Special Summon it in Defense Position."
#[test]
fn scales_revives_a_samurai_in_defense() {
    let [scales, kabuto] = ["Scales", "Kabuto"].map(sh);
    let Some(mut s) = field(&buried(&[hand(0, scales), grave(0, kabuto)])) else { return };
    s.run(&[Summon(scales), Chain(scales)]).unwrap();
    assert_eq!((s.count(0, "mzone", kabuto), s.position_of(0, kabuto)), (1, Some(4)), "{}", s.context());
    clean(&s);
}

/// Flutist: "You can Tribute this card; Special Summon 1 "Superheavy Samurai" monster from your hand." Big Benkei, Level 8.
#[test]
fn flutist_tributes_itself_for_big_benkei() {
    let [flutist, benkei] = ["Flutist", "Big Benkei"].map(sh);
    let Some(mut s) = field(&buried(&[mon(0, flutist), hand(0, benkei)])) else { return };
    s.decline(&[benkei]);
    s.run(&[Activate(flutist)]).unwrap();
    assert_eq!((s.count(0, "grave", flutist), s.count(0, "mzone", benkei)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Security: "If you have no Spells/Traps in your GY: You can Tribute this card; Special Summon 1 EARTH Machine monster
/// with 1500 or less ATK from your hand or GY, except "Superheavy Samurai Security"." Kabuto (1000) from the Graveyard.
#[test]
fn security_tributes_itself_for_an_earth_machine() {
    let [security, kabuto] = ["Security", "Kabuto"].map(sh);
    let Some(mut s) = field(&buried(&[mon(0, security), grave(0, kabuto)])) else { return };
    s.run(&[Activate(security)]).unwrap();
    assert_eq!((s.count(0, "grave", security), s.count(0, "mzone", kabuto)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Wagon: "If you have no Spells/Traps in your GY: You can change this face-up Defense Position card you control to Attack
/// Position, and if you do, add 1 "Superheavy Samurai Soul" monster from your Deck to your hand."
#[test]
fn wagon_changes_to_attack_and_searches_a_soul() {
    let [wagon, soulclaw] = ["Wagon", "Soulclaw"].map(sh);
    let Some(mut s) = field(&buried(&[def(0, wagon), deck(0, soulclaw)])) else { return };
    s.run(&[Activate(wagon)]).unwrap();
    assert_eq!((s.position_of(0, wagon), s.count(0, "hand", soulclaw)), (Some(1), 1), "{}", s.context());
    clean(&s);
}

/// Drum: "If this card on the field is destroyed and sent to the Graveyard: You can target 1 "Superheavy Samurai" monster in
/// your Graveyard, except "Superheavy Samurai Drum"; Special Summon it." Warwolf destroys it in battle; Kabuto comes back.
#[test]
fn drum_destroyed_in_battle_revives_a_samurai() {
    let [drum, kabuto] = ["Drum", "Kabuto"].map(sh);
    let Some(mut s) = field(&buried(&[mon(0, drum), grave(0, kabuto), mon(1, WARWOLF)])) else { return };
    s.run_both([&[EndTurn, Chain(drum)], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!((s.count(0, "grave", drum), s.count(0, "mzone", kabuto)), (1, 1), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// The Soul monsters as equips, and battle
// ---------------------------------------------------------------------------------------------------------------

/// Soulclaw: "You can target 1 "Superheavy Samurai" monster you control; equip this monster from your hand or your side of
/// the field to that target. It gains 500 ATK and DEF." Kabuto, 1000/2000: 1500/2500.
#[test]
fn soulclaw_equips_itself_for_500_atk_and_def() {
    let [soulclaw, kabuto] = ["Soulclaw", "Kabuto"].map(sh);
    let Some(mut s) = field(&buried(&[hand(0, soulclaw), mon(0, kabuto)])) else { return };
    s.run(&[Activate(soulclaw)]).unwrap();
    assert_eq!((s.count(0, "szone", soulclaw), s.attack_of(0, kabuto)), (1, Some(1500)), "{}", s.context());
    clean(&s);
}

/// Soulhorns: equipped, "It can make a second attack during each Battle Phase." Wagon (1200) attacks directly twice.
#[test]
fn soulhorns_gives_a_second_attack() {
    let [soulhorns, wagon] = ["Soulhorns", "Wagon"].map(sh);
    let Some(mut s) = field(&buried(&[hand(0, soulhorns), mon(0, wagon)])) else { return };
    s.run(&[Activate(soulhorns), Attack(wagon), Attack(wagon)]).unwrap();
    assert_eq!(s.lp(1), 8000 - 1200 * 2, "{}", s.context());
    clean(&s);
}

/// Soulpiercer: equipped, "If it attacks a Defense Position monster, inflict piercing battle damage to your opponent." Wagon
/// (1200) on Warwolf in Defense (100): 1100.
#[test]
fn soulpiercer_gives_piercing_damage() {
    let [soulpiercer, wagon] = ["Soulpiercer", "Wagon"].map(sh);
    let Some(mut s) = field(&buried(&[hand(0, soulpiercer), mon(0, wagon), def(1, WARWOLF)])) else { return };
    s.run(&[Activate(soulpiercer), Attack(wagon)]).unwrap();
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 8000 - 1100), "{}", s.context());
    clean(&s);
}

/// Big Benkei: ""Superheavy Samurai" monsters you control can attack while in face-up Defense Position. If they do, apply
/// their DEF for damage calculation." Big Benkei in Defense (3500) attacks Warwolf (2000): 1500.
#[test]
fn big_benkei_attacks_in_defense_with_its_def() {
    let benkei = sh("Big Benkei");
    let Some(mut s) = field(&buried(&[def(0, benkei), mon(1, WARWOLF)])) else { return };
    s.run(&[Attack(benkei)]).unwrap();
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 8000 - 1500), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Synchro Summons
// ---------------------------------------------------------------------------------------------------------------

/// Swordmaster Musashi: "When this card is Synchro Summoned: You can target 1 Machine monster in your GY; add it to your
/// hand." Trumpeter (2, Tuner) and Swordsman (3); Kabuto comes back to the hand.
#[test]
fn swordmaster_musashi_is_synchro_summoned_and_returns_a_machine() {
    let [musashi, trumpeter, swordsman, kabuto] = ["Swordmaster Musashi", "Trumpeter", "Swordsman", "Kabuto"].map(sh);
    let Some(mut s) = duel(&[musashi], &buried(&[mon(0, trumpeter), mon(0, swordsman), grave(0, kabuto)])) else { return };
    s.prefer(&[(0, kabuto)]);
    s.run(&[SpSummon(musashi), Chain(musashi)]).unwrap();
    assert_eq!((s.count(0, "mzone", musashi), s.count(0, "hand", kabuto)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Ogre Shutendoji: "When this card is Synchro Summoned, while you have no Spell/Trap Cards in your Graveyard: You can
/// destroy all Spell and Trap Cards your opponent controls." Motorbike (2, a Machine Tuner) and Kabuto (4).
#[test]
fn ogre_shutendoji_is_synchro_summoned_and_destroys_the_opponents_spells_and_traps() {
    let [ogre, motorbike, kabuto] = ["Ogre Shutendoji", "Motorbike", "Kabuto"].map(sh);
    let Some(mut s) = duel(&[ogre], &buried(&[mon(0, motorbike), mon(0, kabuto), set(1, POLYMERIZATION)])) else { return };
    s.run(&[SpSummon(ogre), Chain(ogre)]).unwrap();
    assert_eq!((s.count(0, "mzone", ogre), s.count(1, "szone", POLYMERIZATION), s.count(1, "grave", POLYMERIZATION)), (1, 0, 1), "{}", s.context());
    clean(&s);
}

/// Warlord Susanowo: "if you have no Spell/Trap Cards in your Graveyard: You can target 1 Spell/Trap Card in your
/// opponent's Graveyard; Set it to your side of the field." Trumpeter (2, a Machine Tuner) and Big Benkei (8).
#[test]
fn warlord_susanowo_is_synchro_summoned_and_sets_the_opponents_spell() {
    let [susanowo, trumpeter, benkei] = ["Warlord Susanowo", "Trumpeter", "Big Benkei"].map(sh);
    let Some(mut s) = duel(&[susanowo], &buried(&[mon(0, trumpeter), mon(0, benkei), grave(1, POLYMERIZATION)])) else { return };
    s.run(&[SpSummon(susanowo), Activate(susanowo)]).unwrap();
    assert_eq!((s.count(0, "mzone", susanowo), s.count(0, "szone", POLYMERIZATION)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Beast Kyubi: "1 Tuner + 1 or more non-Tuner "Superheavy Samurai" monsters", Level 9: Drum (1) and Big Benkei (8).
#[test]
fn beast_kyubi_is_synchro_summoned() {
    let [kyubi, drum, benkei] = ["Beast Kyubi", "Drum", "Big Benkei"].map(sh);
    let Some(mut s) = duel(&[kyubi], &buried(&[mon(0, drum), mon(0, benkei)])) else { return };
    s.run(&[SpSummon(kyubi)]).unwrap();
    assert_eq!(s.count(0, "mzone", kyubi), 1, "{}", s.context());
    clean(&s);
}

/// Steam Train King: "1 "Superheavy Samurai" Tuner + 2+ non-Tuner "Superheavy Samurai" monsters", Level 12: Battleball (2),
/// Big Waraji (5) and Transporter (5).
#[test]
fn steam_train_king_is_synchro_summoned_from_three_samurai() {
    let [king, battleball, waraji, transporter] = ["Steam Train King", "Battleball", "Big Waraji", "Transporter"].map(sh);
    let Some(mut s) = duel(&[king], &buried(&[mon(0, battleball), mon(0, waraji), mon(0, transporter)])) else { return };
    s.prefer_most(true);
    s.run(&[SpSummon(king)]).unwrap();
    assert_eq!((s.count(0, "mzone", king), s.count(0, "grave", waraji), s.count(0, "grave", transporter)), (1, 1, 1), "{}", s.context());
    clean(&s);
}

/// Thief: "If you have no Spell/Trap Cards in your Graveyard, you can Special Summon this card (from your hand). You can
/// Tribute this card, then activate 1 of these effects; ● Destroy 1 card in your opponent's Spell & Trap Zone, then you
/// can Set the destroyed Spell/Trap Card on your side of the field."
#[test]
fn thief_special_summons_itself_and_destroys_a_set_spell() {
    let thief = sh("Thief");
    let Some(mut s) = field(&buried(&[hand(0, thief), set(1, POLYMERIZATION)])) else { return };
    s.run(&[SpSummon(thief), Activate(thief)]).unwrap();
    assert_eq!((s.count(0, "grave", thief), s.count(1, "szone", POLYMERIZATION)), (1, 0), "{}", s.context());
    clean(&s);
}
