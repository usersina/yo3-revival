//! Post-5D's batches 15 to 20 (engine/added): the monsters ZEXAL's anime-only support calls for, without the Xyz Monsters
//! the game can't show. Quattro's Gimmick Puppets, Alito's Battlin' Boxers, Nistro's Heroic Challengers, Yuma's Gagaga,
//! Trey and Quinton's Heraldic Beasts, D.D. Jet Iron and Coach Captain Bearman. Printed cards play with anime off
//! (`Scenario::start_field`). Each scenario runs the real core and compares both clients' boards after each step. Neither
//! player has a Battle Phase in turn 1.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 DARK Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4 EARTH Beast-Warrior, 2000/100, no effect
const BLUE_EYES: u16 = 4007; // Level 8, 3000/2500

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}\n{}", s.problems, s.context());
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(cid: u16) -> Spawn { Spawn { team: 0, place: Deck, cid } }

fn field(spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    // Ten fillers on top of the cards given for the Deck, so the opening and turn draws leave them in it.
    let (below, rest): (Vec<Spawn>, Vec<Spawn>) = spawns.iter().partition(|s| matches!(s.place, Deck));
    let all: Vec<Spawn> = rest.into_iter().chain([deck(FILLER); 10]).chain(below).collect();
    let mut s = Scenario::start_field(&dir, 7, 8000, decks, &all).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard takes Feral Imps, not the card under test
    Some(s)
}

fn gp(name: &str) -> u16 { card(&format!("Gimmick Puppet {name}")) }
fn bb(name: &str) -> u16 { card(&format!("Battlin' Boxer {name}")) }
fn hc(name: &str) -> u16 { card(&format!("Heroic Challenger - {name}")) }
fn hb(name: &str) -> u16 { card(&format!("Heraldic Beast {name}")) }

// ---------------------------------------------------------------------------------------------------------------
// Gimmick Puppets
// ---------------------------------------------------------------------------------------------------------------

/// Humpty Dumpty: "When this card is Normal or Special Summoned: You can Special Summon 1 "Gimmick Puppet" monster from your
/// hand." Magnet Doll: "If your opponent controls a monster, and all monsters you control are face-up "Gimmick Puppet"
/// monsters (min. 1), you can Special Summon this card (from your hand)."
#[test]
fn humpty_dumpty_and_magnet_doll_fill_the_field() {
    let [humpty, egg, magnet] = ["Humpty Dumpty", "Egg Head", "Magnet Doll"].map(gp);
    let Some(mut s) = field(&[hand(0, humpty), hand(0, egg), hand(0, magnet), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, egg)]);
    s.run(&[Summon(humpty), Chain(humpty), SpSummon(magnet)]).unwrap();
    assert_eq!([humpty, egg, magnet].map(|c| s.count(0, "mzone", c)), [1, 1, 1], "{}", s.context());
    clean(&s);
}

/// Scissor Arms: "When this card is Normal Summoned: You can send 1 "Gimmick Puppet" monster from your Deck to the Graveyard."
/// Dreary Doll: "If this card is in your GY: You can banish 1 other "Gimmick Puppet" monster from your GY; Special Summon this
/// card."
#[test]
fn scissor_arms_sends_dreary_doll_which_returns() {
    let [scissor, dreary, egg] = ["Scissor Arms", "Dreary Doll", "Egg Head"].map(gp);
    let Some(mut s) = field(&[hand(0, scissor), deck(dreary), grave(0, egg)]) else { return };
    s.run(&[Summon(scissor), Chain(scissor), Activate(dreary)]).unwrap();
    assert_eq!((s.count(0, "mzone", dreary), s.count(0, "removed", egg)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Gear Changer: "Once per turn: You can target 1 "Gimmick Puppet" monster you control, except this card; this card's Level
/// becomes the current Level of that monster." Terror Baby: "When this card is Normal Summoned: You can target 1 "Gimmick
/// Puppet" monster in your GY …; Special Summon it in Defense Position."
#[test]
fn terror_baby_revives_and_gear_changer_copies_the_level() {
    let [baby, magnet, gear] = ["Terror Baby", "Magnet Doll", "Gear Changer"].map(gp);
    let Some(mut s) = field(&[hand(0, baby), grave(0, magnet), mon(0, gear)]) else { return };
    s.prefer(&[(0, magnet)]);
    s.run(&[Summon(baby), Chain(baby), Activate(gear)]).unwrap();
    assert_eq!((s.position_of(0, magnet), s.level_of(0, gear)), (Some(4), Some(8)), "{}", s.context());
    clean(&s);
}

/// Des Troy: "Once while face-up on the field: You can target 1 "Gimmick Puppet" monster on the field; destroy it. When this
/// card is sent from the field to the GY: You can Special Summon 1 or 2 "Gimmick Puppet" monsters from your hand."
#[test]
fn des_troy_trades_itself_for_two() {
    let [troy, egg, humpty] = ["Des Troy", "Egg Head", "Scissor Arms"].map(gp);
    let Some(mut s) = field(&[mon(0, troy), hand(0, egg), hand(0, humpty)]) else { return };
    s.prefer(&[(0, troy), (0, egg), (0, humpty)]);
    s.prefer_most(true);
    s.run(&[Activate(troy), Chain(troy)]).unwrap();
    assert_eq!([egg, humpty].map(|c| s.count(0, "mzone", c)), [1, 1], "{}", s.context());
    clean(&s);
}

/// Twilight Joker: "When a "Gimmick Puppet" monster you control is destroyed by battle and sent to your Graveyard: You can
/// banish that monster; Special Summon this card from your hand." Egg Head (1600) falls to Blue-Eyes.
#[test]
fn twilight_joker_replaces_the_fallen() {
    let [joker, egg] = ["Twilight Joker", "Egg Head"].map(gp);
    let Some(mut s) = field(&[hand(0, joker), mon(0, egg), mon(1, BLUE_EYES)]) else { return };
    s.run_both([&[EndTurn, Chain(joker)], &[Attack(BLUE_EYES), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "mzone", joker), s.count(0, "removed", egg)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Shadow Feeler: "When you take battle damage from an opponent's direct attack while this card is in your Graveyard: You can
/// Special Summon this card from your Graveyard in face-up Attack Position, and if you do, take 1000 damage."
#[test]
fn shadow_feeler_rises_after_a_direct_attack() {
    let feeler = gp("Shadow Feeler");
    let Some(mut s) = field(&[grave(0, feeler), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(feeler)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "mzone", feeler), s.lp(0)), (1, 8000 - 2000 - 1000), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Battlin' Boxers
// ---------------------------------------------------------------------------------------------------------------

/// Headgeared: "When this card is Normal Summoned: You can send 1 "Battlin' Boxer" monster from your Deck to the GY. The first
/// time this Attack Position card would be destroyed by battle each turn, it is not destroyed." Glassjaw: "When this card is
/// sent to the GY by card effect: You can target 1 "Battlin' Boxer" monster in your GY …; add it to your hand."
#[test]
fn headgeared_sends_glassjaw_for_another_boxer() {
    let [headgeared, glassjaw, sparrer] = ["Headgeared", "Glassjaw", "Sparrer"].map(bb);
    let Some(mut s) = field(&[hand(0, headgeared), deck(glassjaw), grave(0, sparrer), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Summon(headgeared), Chain(headgeared), Chain(glassjaw), EndTurn], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "hand", sparrer), s.count(0, "mzone", headgeared)), (1, 1), "{}", s.context());
    assert_eq!(s.lp(0), 8000 - 1000, "{}", s.context());
    clean(&s);
}

/// Switchitter: "When this card is Normal Summoned: You can target 1 "Battlin' Boxer" monster in your GY; Special Summon it."
/// Big Bandage: "Once per turn: You can target 1 of your "Battlin' Boxer" monsters that is banished or in your GY, that has a
/// Level; all "Battlin' Boxer" monsters you currently control become that monster's current Level."
#[test]
fn switchitter_revives_and_big_bandage_levels() {
    let [switchitter, bandage, rabbit] = ["Switchitter", "Big Bandage", "Rabbit Puncher"].map(bb);
    let Some(mut s) = field(&[hand(0, switchitter), grave(0, bandage), grave(0, rabbit)]) else { return };
    s.prefer(&[(0, bandage)]);
    s.run(&[Summon(switchitter), Chain(switchitter), Activate(bandage)]).unwrap();
    assert_eq!((s.level_of(0, switchitter), s.level_of(0, bandage)), (Some(3), Some(3)), "{}", s.context());
    clean(&s);
}

/// Counterpunch: "During the Damage Step of either player's turn, when a "Battlin' Boxer" monster you control is attacking …:
/// You can banish this card from your hand or Graveyard; that monster gains 1000 ATK". Glassjaw (2000) beats Blue-Eyes at
/// 3000? No: both fall at 3000, so Uppercutter (1600) goes at Warwolf (2000) and wins by 600.
#[test]
fn counterpunch_turns_the_battle() {
    let [counterpunch, upper] = ["Counterpunch", "Uppercutter"].map(bb);
    let Some(mut s) = field(&[grave(0, counterpunch), mon(0, upper), mon(1, WARWOLF)]) else { return };
    s.run(&[Attack(upper), Chain(counterpunch), EndTurn]).unwrap();
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 8000 - 600), "{}", s.context());
    assert_eq!(s.count(0, "removed", counterpunch), 1, "{}", s.context());
    clean(&s);
}

/// Veil: "When you take battle damage: You can Special Summon this card from your hand, and if you do, gain Life Points equal
/// to the damage you took." Rabbit Puncher: "At the start of the Damage Step, if this card attacks a Defense Position
/// monster: Destroy that monster."
#[test]
fn veil_gives_the_damage_back_and_rabbit_puncher_breaks_defense() {
    let [veil, rabbit] = ["Veil", "Rabbit Puncher"].map(bb);
    let Some(mut s) = field(&[hand(0, veil), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(veil)], &[Attack(WARWOLF), EndTurn]]).unwrap();
    assert_eq!((s.count(0, "mzone", veil), s.lp(0)), (1, 8000), "{}", s.context());
    clean(&s);
    let Some(mut s) = field(&[mon(0, rabbit), def(1, BLUE_EYES)]) else { return };
    s.run(&[Attack(rabbit), EndTurn]).unwrap();
    assert_eq!((s.count(1, "grave", BLUE_EYES), s.lp(0)), (1, 8000), "{}", s.context());
    clean(&s);
}

/// Promoter: "You can Tribute this card; Special Summon up to 2 "Battlin' Boxer" monsters with different names from your Deck".
/// Sparrer: "If you control a "Battlin' Boxer" monster, you can Special Summon this card (from your hand)."
#[test]
fn promoter_brings_two_and_sparrer_joins() {
    let [promoter, upper, rabbit, sparrer] = ["Promoter", "Uppercutter", "Rabbit Puncher", "Sparrer"].map(bb);
    let Some(mut s) = field(&[mon(0, promoter), deck(upper), deck(rabbit)]) else { return };
    s.prefer(&[(0, upper), (0, rabbit)]);
    s.prefer_most(true);
    s.run(&[Activate(promoter)]).unwrap();
    assert_eq!([upper, rabbit].map(|c| s.count(0, "mzone", c)), [1, 1], "{}", s.context());
    clean(&s);
    let Some(mut s) = field(&[mon(0, upper), hand(0, sparrer)]) else { return };
    s.run(&[SpSummon(sparrer)]).unwrap();
    assert_eq!(s.count(0, "mzone", sparrer), 1, "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Heroic Challengers
// ---------------------------------------------------------------------------------------------------------------

/// Assault Halberd: "If your opponent controls a monster and you control no monsters, you can Special Summon this card (from
/// your hand) … inflict piercing battle damage … When this card inflicts battle damage to your opponent: You can add 1
/// "Heroic" card from your Deck to your hand." Warwolf in Defense has 100: 1700 damage.
#[test]
fn assault_halberd_pierces_and_searches() {
    let [halberd, spartan] = ["Assault Halberd", "Spartan"].map(hc);
    let Some(mut s) = field(&[hand(0, halberd), deck(spartan), def(1, WARWOLF)]) else { return };
    s.run(&[SpSummon(halberd), Attack(halberd), Chain(halberd), EndTurn]).unwrap();
    assert_eq!((s.lp(1), s.count(0, "hand", spartan)), (8000 - 1700, 1), "{}", s.context());
    clean(&s);
}

/// Thousand Blades: "if this card is in Attack Position: You can discard 1 "Heroic" card; Special Summon 1 "Heroic" monster
/// from your Deck, and if you do, change this card to Defense Position". Clasp Sword: "When this card is Special Summoned by
/// the effect of a "Heroic Challenger" monster: You can add 1 "Heroic Challenger" monster from your Deck to your hand."
#[test]
fn thousand_blades_brings_clasp_sword_which_searches() {
    let [blades, spartan, clasp, double] = ["Thousand Blades", "Spartan", "Clasp Sword", "Double Lance"].map(hc);
    let Some(mut s) = field(&[mon(0, blades), hand(0, spartan), deck(clasp), deck(double)]) else { return };
    s.prefer(&[(0, spartan), (0, clasp), (0, double)]);
    s.run(&[Activate(blades), Chain(clasp)]).unwrap();
    assert_eq!((s.count(0, "mzone", clasp), s.count(0, "hand", double)), (1, 1), "{}", s.context());
    assert_eq!(s.position_of(0, blades), Some(4), "{}", s.context());
    clean(&s);
}

/// War Hammer: "When this card destroys an opponent's monster by battle and sends it to the Graveyard: You can equip the
/// destroyed monster to this card … gains ATK equal to that equipped monster's ATK."
#[test]
fn war_hammer_wields_the_loser() {
    let hammer = hc("War Hammer");
    let Some(mut s) = field(&[mon(0, hammer), mon(1, WARWOLF)]) else { return };
    s.run(&[Attack(hammer), Chain(hammer), EndTurn]).unwrap();
    assert_eq!(s.attack_of(0, hammer), Some(2100 + 2000), "{}", s.context());
    clean(&s);
}

/// Double Lance: "When this card is Normal Summoned: You can Special Summon 1 "Heroic Challenger - Double Lance" from your hand
/// or Graveyard in Defense Position." Ambush Soldier: "During your Standby Phase: You can Tribute this card; Special Summon up
/// to 2 "Heroic Challenger" monsters from your hand and/or Graveyard", in turn 1's here.
#[test]
fn double_lance_doubles_and_ambush_soldier_ambushes() {
    let [double, ambush, spartan, sword] = ["Double Lance", "Ambush Soldier", "Spartan", "Swordshield"].map(hc);
    let Some(mut s) = field(&[hand(0, double), grave(0, double)]) else { return };
    s.run(&[Summon(double), Chain(double)]).unwrap();
    assert_eq!(s.count(0, "mzone", double), 2, "{}", s.context());
    clean(&s);
    let Some(mut s) = field(&[mon(0, ambush), grave(0, spartan), grave(0, sword)]) else { return };
    s.prefer(&[(0, spartan), (0, sword)]);
    s.prefer_most(true);
    s.run(&[Chain(ambush)]).unwrap();
    assert_eq!([ambush, spartan, sword].map(|c| s.count(0, "mzone", c)), [0, 1, 1], "{}", s.context());
    clean(&s);
}

/// Spartan: "when an opponent's monster declares an attack: You can target 1 other "Heroic" monster you control; this card
/// gains ATK equal to that face-up monster's original ATK, until the end of the Battle Phase." 1600 + 1700 against 3000.
#[test]
fn spartan_borrows_double_lances_attack() {
    let [spartan, double] = ["Spartan", "Double Lance"].map(hc);
    let Some(mut s) = field(&[mon(0, spartan), def(0, double), mon(1, BLUE_EYES)]) else { return };
    s.prefer(&[(0, spartan), (0, double)]);
    s.run_both([&[EndTurn, Chain(spartan)], &[Attack(BLUE_EYES), EndTurn]]).unwrap();
    assert_eq!((s.count(1, "grave", BLUE_EYES), s.lp(1)), (1, 8000 - 300), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Gagaga
// ---------------------------------------------------------------------------------------------------------------

/// Gagaga Magician: "Once per turn: You can declare a Level from 1 to 8; this card becomes that Level". Gagaga Girl: "You can
/// target 1 "Gagaga Magician" you control; this card's Level becomes the current Level of that monster." Gagaga Clerk: "If you
/// control a "Gagaga" monster …, you can Special Summon this card (from your hand)."
#[test]
fn the_gagaga_pair_changes_levels_and_the_clerk_joins() {
    let [magician, girl, clerk] = ["Gagaga Magician", "Gagaga Girl", "Gagaga Clerk"].map(card);
    let Some(mut s) = field(&[mon(0, magician), mon(0, girl), hand(0, clerk)]) else { return };
    s.declare_number(Some(8));
    s.run(&[Activate(magician), Activate(girl), SpSummon(clerk)]).unwrap();
    assert_eq!((s.level_of(0, magician), s.level_of(0, girl)), (Some(8), Some(8)), "{}", s.context());
    assert_eq!(s.count(0, "mzone", clerk), 1, "{}", s.context());
    clean(&s);
}

/// Gagaga Head: "If only your opponent controls a monster, you can Normal Summon this card without Tributing as a Level 4
/// monster. When this card is Normal Summoned: You can target up to 2 "Gagaga" monsters in your GY …; Special Summon them".
#[test]
fn gagaga_head_comes_down_with_two() {
    let [head, girl, child] = ["Gagaga Head", "Gagaga Girl", "Gagaga Child"].map(card);
    let Some(mut s) = field(&[hand(0, head), grave(0, girl), grave(0, child), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, girl), (0, child)]);
    s.prefer_most(true);
    s.run(&[Summon(head), Chain(head)]).unwrap();
    assert_eq!([head, girl, child].map(|c| s.count(0, "mzone", c)), [1, 1, 1], "{}", s.context());
    assert_eq!(s.level_of(0, head), Some(4), "{}", s.context());
    clean(&s);
}

/// Gagaga Gardna: "When an opponent's monster declares a direct attack: You can Special Summon this card from your hand."
/// Gagaga Mancer: "You can target 1 "Gagaga" monster in your Graveyard …; Special Summon it".
#[test]
fn gagaga_gardna_steps_in_and_mancer_revives() {
    let [gardna, mancer, girl] = ["Gagaga Gardna", "Gagaga Mancer", "Gagaga Girl"].map(card);
    let Some(mut s) = field(&[hand(0, gardna), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(gardna)], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!(s.count(0, "mzone", gardna), 1, "{}", s.context());
    clean(&s);
    let Some(mut s) = field(&[mon(0, mancer), grave(0, girl)]) else { return };
    s.run(&[Activate(mancer)]).unwrap();
    assert_eq!(s.count(0, "mzone", girl), 1, "{}", s.context());
    clean(&s);
}

/// Onomatokage: "If you control a "Zubaba", "Gagaga", "Gogogo", or "Dododo" monster and this card is in your hand or GY: You can
/// Special Summon this card". Gagaga Sister: "You can target 1 other "Gagaga" monster you control; the Levels of that monster
/// and this card become their combined current Levels". 2 + 4 = 6.
#[test]
fn onomatokage_returns_and_sister_adds_levels() {
    let [lizard, sister] = ["Onomatokage", "Gagaga Sister"].map(card);
    let Some(mut s) = field(&[grave(0, lizard), mon(0, sister)]) else { return };
    s.run(&[Activate(lizard), Activate(sister)]).unwrap();
    assert_eq!((s.level_of(0, lizard), s.level_of(0, sister)), (Some(6), Some(6)), "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// Heraldic Beasts
// ---------------------------------------------------------------------------------------------------------------

/// Leo: "During the End Phase of the turn this card was Normal Summoned: Destroy this card. When this card is sent to the
/// Graveyard: Add 1 "Heraldic Beast" monster from your Deck to your hand".
#[test]
fn leo_leaves_and_finds_another() {
    let [leo, eale] = ["Leo", "Eale"].map(hb);
    let Some(mut s) = field(&[hand(0, leo), deck(eale)]) else { return };
    s.run(&[Summon(leo), EndTurn]).unwrap();
    assert_eq!((s.count(0, "grave", leo), s.count(0, "hand", eale)), (1, 1), "{}", s.context());
    clean(&s);
}

/// Basilisk: "After damage calculation: Destroy any opponent's monster that battles this card." Eale: "If you control 2 or more
/// "Heraldic Beast" monsters, you can Special Summon this card (from your hand)."
#[test]
fn basilisk_takes_its_opponent_along_and_eale_joins() {
    let [basilisk, falcon, eale] = ["Basilisk", "Berners Falcon", "Eale"].map(hb);
    let Some(mut s) = field(&[mon(0, basilisk), mon(1, BLUE_EYES)]) else { return };
    s.run(&[Attack(basilisk), EndTurn]).unwrap();
    assert_eq!((s.count(0, "grave", basilisk), s.count(1, "grave", BLUE_EYES)), (1, 1), "{}", s.context());
    clean(&s);
    let Some(mut s) = field(&[mon(0, basilisk), mon(0, falcon), hand(0, eale)]) else { return };
    s.run(&[SpSummon(eale)]).unwrap();
    assert_eq!(s.count(0, "mzone", eale), 1, "{}", s.context());
    clean(&s);
}

/// Aberconway: "If this card is in the Graveyard: You can banish another "Heraldic Beast Aberconway" from your Graveyard to
/// target 1 "Heraldic Beast" monster in your Graveyard; add that target to your hand." Amphisbaena: "You can discard 1 other
/// "Heraldic Beast" monster; Special Summon this card from your hand."
#[test]
fn aberconway_recovers_and_amphisbaena_comes_for_a_discard() {
    let [aberconway, leo, amphisbaena] = ["Aberconway", "Leo", "Amphisbaena"].map(hb);
    let Some(mut s) = field(&[grave(0, aberconway), grave(0, aberconway), grave(0, leo), hand(0, amphisbaena)]) else { return };
    s.prefer(&[(0, leo)]);
    s.run(&[Activate(aberconway), Activate(amphisbaena)]).unwrap();
    assert_eq!((s.count(0, "removed", aberconway), s.count(0, "mzone", amphisbaena)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "grave", leo), 1, "{}", s.context());
    clean(&s);
}

// ---------------------------------------------------------------------------------------------------------------
// D.D. Jet Iron and Coach Captain Bearman
// ---------------------------------------------------------------------------------------------------------------

/// D.D. Jet Iron: "Must first be Special Summoned (from your hand) by sending 1 "D.D. Esper Star Sparrow", "Beast-Warrior Puma",
/// "Phoenix Beast Gairuda", and "Ironhammer the Giant" from your hand and/or face-up from your side of the field … You can
/// Tribute this card to target 1 [of each] in your Graveyard; Special Summon those targets."
#[test]
fn jet_iron_combines_and_parts() {
    let jet = card("D.D. Jet Iron");
    let parts = ["D.D. Esper Star Sparrow", "Beast-Warrior Puma", "Phoenix Beast Gairuda", "Ironhammer the Giant"].map(card);
    let Some(mut s) = field(&[hand(0, jet), mon(0, parts[0]), mon(0, parts[1]), hand(0, parts[2]), mon(0, parts[3])]) else { return };
    s.run(&[SpSummon(jet)]).unwrap();
    assert_eq!((s.attack_of(0, jet), parts.map(|c| s.count(0, "grave", c))), (Some(4000), [1; 4]), "{}", s.context());
    s.run(&[Activate(jet)]).unwrap();
    assert_eq!(parts.map(|c| s.count(0, "mzone", c)), [1; 4], "{}", s.context());
    clean(&s);
}

/// Coach Captain Bearman: "You can Normal Summon this card without Tributing, but its original ATK becomes 1300. Once per turn:
/// You can make all Level 4 Beast-Warrior monsters you currently control become Level 8".
#[test]
fn bearman_trains_the_beast_warriors() {
    let bearman = card("Coach Captain Bearman");
    let Some(mut s) = field(&[hand(0, bearman), mon(0, WARWOLF)]) else { return };
    s.run(&[Summon(bearman), Activate(bearman)]).unwrap();
    assert_eq!((s.attack_of(0, bearman), s.level_of(0, WARWOLF)), (Some(1300), Some(8)), "{}", s.context());
    clean(&s);
}
