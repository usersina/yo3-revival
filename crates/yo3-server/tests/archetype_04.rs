//! Archetype batch 4 (rows 6478-6513 of engine/added/cards.tsv): the Archfiend monsters, Spells and Traps (Hot Red Dragon
//! Archfiend and its Synchro line, Archfiend Emperor, Black Skull Dragon, the "Summoned Skull" cards). Printed cards, so every
//! duel plays with anime cards off (`Scenario::start_field`); each effect goes through the real core with both seats' client
//! models checked after every step. Traps are Set by a spawn and activated in turn 1.
//! Not covered: Archfiend's Fervor/Strategy (Extra Monster Zone clauses), Advent's Shining Sarcophagus clause (not in the game),
//! No overrides were needed.
#![allow(dead_code, reason = "shared helper set; not every batch uses each")]
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
const THUNDER_KID: u16 = 4217; // Level 3 Thunder, 700/600 vanilla
const DARK_HOLE: u16 = 4342;
const OOKAZI: u16 = 4352;
const MONSTER_REBORN: u16 = 4842;
const POLYMERIZATION: u16 = 4837;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn defense(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }

/// `cards` with six Feral Imps on top of team 0's Deck first: a Deck spawn lies on top, and the opening hand (5) and turn 1's
/// draw (1) would take a card a test means to find in the Deck.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

/// A duel of printed cards (anime off), 8000 LP, both Decks of Feral Imps.
fn duel_with(seed: u64, deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(deck, extra[0]), (&[FILLER; 40][..], extra[1])];
    let mut s = Scenario::start_field(&dir, seed, 8000, decks, spawns).unwrap();
    keep_hands(&mut s); // the hand-size discard at the end of turn 1 takes Feral Imps, not the card under test
    Some(s)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], [&[], &[]], spawns) }

fn field_extra(extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], extra, spawns) }

fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}

fn hand_size(s: &Scenario, team: usize) -> usize {
    s.state()[team]["hand"].as_array().map_or(0, Vec::len)
}

fn monsters(s: &Scenario, team: usize) -> usize {
    s.state()[team]["mzone"].as_array().map_or(0, |z| z.iter().filter(|c| c["cid"].as_u64().is_some_and(|c| c != 0)).count())
}

// ---------------------------------------------------------------------------------------------------------------
// The Archfiend monsters
// ---------------------------------------------------------------------------------------------------------------

/// Annihilator Archfiend: "You can target 1 card you control and 1 card your opponent controls; destroy them, and if you
/// destroyed a face-up Fiend monster(s) by this effect, this card gains ATK equal to half the Fiend monster(s)'s original ATK."
/// Feral Imp (a Fiend, 1300) and Warwolf are destroyed, and Annihilator goes from 2000 to 2650.
#[test]
fn annihilator_archfiend_destroys_two_cards_and_grows_on_a_fiend() {
    let ann = card("Annihilator Archfiend");
    let Some(mut s) = field(&[mon(0, ann), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, FILLER), (1, WARWOLF)]);
    s.run(&[Activate(ann)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", FILLER), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, ann), Some(2650), "{}", s.context());
}

/// Archfiend Cavalry: "If this card on the field is destroyed by card effect and sent to the GY: You can target 1 "Archfiend"
/// monster in your GY, except "Archfiend Cavalry"; Special Summon it, but it cannot attack this turn." Raigeki destroys it, and
/// Archfiend Heiress comes back from the Graveyard.
#[test]
fn archfiend_cavalry_revives_an_archfiend_when_destroyed_by_an_effect() {
    let [cavalry, heiress, raigeki] = ["Archfiend Cavalry", "Archfiend Heiress", "Raigeki"].map(card);
    let Some(mut s) = field(&[mon(0, cavalry), grave(0, heiress), hand(1, raigeki)]) else { return };
    s.run_both([&[Chain(cavalry)], &[Activate(raigeki)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", cavalry), s.count(0, "mzone", heiress)), (1, 1), "{}", s.context());
}

/// Archfiend Commander: "If you control an "Archfiend" card, you can Special Summon this card (from your hand), but it cannot
/// attack this turn. When Special Summoned this way: Target 1 "Archfiend" card you control; destroy that target." With Archfiend
/// Cavalry on the field the Commander comes out and the Cavalry is destroyed; with nothing it cannot be Special Summoned.
#[test]
fn archfiend_commander_comes_out_beside_an_archfiend_and_destroys_it() {
    let [commander, cavalry] = ["Archfiend Commander", "Archfiend Cavalry"].map(card);
    let Some(mut s) = field(&[hand(0, commander), mon(0, cavalry)]) else { return };
    s.run(&[SpSummon(commander)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", commander), s.count(0, "grave", cavalry)), (1, 1), "{}", s.context());
    let Some(mut s) = field(&[hand(0, commander), mon(0, FILLER)]) else { return };
    let err = s.run(&[SpSummon(commander)]).expect_err("no Archfiend card");
    assert!(err.contains("never became possible"), "{err}");
}

/// Archfiend Emperor, the First Lord of Horror: "You can Normal Summon this card without Tributing, but its original ATK/DEF
/// become halved. If Summoned this way, this card is destroyed during the End Phase." Summoned without Tribute it is 1500, and
/// the End Phase destroys it. "Once per turn: You can banish 1 "Archfiend" card from your hand or GY, then target 1 card on the
/// field; destroy it." Heiress is banished and Warwolf destroyed.
#[test]
fn archfiend_emperor_summons_without_tribute_and_destroys_a_card() {
    let [emperor, heiress] = ["Archfiend Emperor, the First Lord of Horror", "Archfiend Heiress"].map(card);
    let Some(mut s) = field(&[hand(0, emperor)]) else { return };
    s.run(&[Summon(emperor)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, emperor), Some(1500), "{}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    assert_eq!(s.count(0, "grave", emperor), 1, "destroyed in the End Phase: {}", s.context());
    let Some(mut s) = field(&[mon(0, emperor), hand(0, heiress), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF), (0, FILLER)]);
    s.run(&[Activate(emperor)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", heiress), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
}

/// Archfiend Giant: "If this face-up card on the field would be destroyed by a card effect, you can pay 500 LP instead." Team
/// 1's Raigeki leaves it on the field and costs 500 Life Points.
#[test]
fn archfiend_giant_pays_500_instead_of_being_destroyed() {
    let [giant, raigeki] = ["Archfiend Giant", "Raigeki"].map(card);
    let Some(mut s) = field(&[mon(0, giant), hand(1, raigeki)]) else { return };
    s.run_both([&[Chain(giant)], &[Activate(raigeki)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", giant), s.lp(0)), (1, 7500), "{}", s.context());
}

/// Archfiend Heiress: "If this card is sent to the Graveyard because of a card effect or being destroyed by battle: You can add 1
/// "Archfiend" card from your Deck to your hand, except "Archfiend Heiress"." Raigeki sends it, and Archfiend Cavalry comes from
/// the Deck.
#[test]
fn archfiend_heiress_searches_an_archfiend_when_destroyed() {
    let [heiress, cavalry, raigeki] = ["Archfiend Heiress", "Archfiend Cavalry", "Raigeki"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, heiress), deck(0, cavalry), hand(1, raigeki)])) else { return };
    s.run_both([&[Chain(heiress)], &[Activate(raigeki)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", heiress), s.count(0, "hand", cavalry)), (1, 1), "{}", s.context());
}

/// Archfiend Palabyrinth (Field Spell): "All Fiend-Type monsters you control gain 500 ATK. You can target 1 "Archfiend" monster
/// you control; banish 1 other Fiend-Type monster you control, and if you do, Special Summon from your hand, Deck, or Graveyard, 1
/// "Archfiend" monster with same Level as the targeted monster." Feral Imp is 1800; Heiress (Level 3) is the target, the Imp is
/// banished and Highness Archfiend (Level 3) comes from the hand.
#[test]
fn archfiend_palabyrinth_boosts_fiends_and_swaps_for_a_same_level_archfiend() {
    let [pala, heiress, highness] = ["Archfiend Palabyrinth", "Archfiend Heiress", "Highness Archfiend"].map(card);
    let Some(mut s) = field(&[spell(0, pala), mon(0, heiress), mon(0, FILLER), hand(0, highness)]) else { return };
    assert_eq!(s.attack_of(0, FILLER), Some(1800), "{}", s.context());
    s.prefer(&[(0, heiress), (0, FILLER)]);
    s.run(&[Activate(pala)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", FILLER), s.count(0, "mzone", highness)), (1, 1), "{}", s.context());
}

/// Archfiend Playtime (a Trap): "Special Summon 1 Level 7 or lower "Archfiend" monster from your hand or Deck." Set, it brings
/// Archfiend Heiress from the hand.
#[test]
fn archfiend_playtime_summons_an_archfiend_from_the_hand() {
    let [playtime, heiress] = ["Archfiend Playtime", "Archfiend Heiress"].map(card);
    let Some(mut s) = field(&[set(0, playtime), hand(0, heiress)]) else { return };
    s.run(&[Activate(playtime)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", heiress), s.count(0, "grave", playtime)), (1, 1), "{}", s.context());
}

/// Archfiend's Advent: "If this card is Normal or Special Summoned: You can target 1 monster your opponent controls; take
/// control of it until the End Phase, but that monster cannot attack unless you controlled "Shining Sarcophagus"." Tribute
/// Summoned over a Feral Imp it takes Warwolf, which goes home in the End Phase. (Shining Sarcophagus, which the game never
/// had, cannot be covered.)
#[test]
fn archfiends_advent_takes_a_monster_until_the_end_phase() {
    let advent = card("Archfiend's Advent");
    let Some(mut s) = field(&[hand(0, advent), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.run(&[Summon(advent), Chain(advent)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", WARWOLF), s.count(1, "mzone", WARWOLF)), (1, 0), "{}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    assert_eq!(s.count(1, "mzone", WARWOLF), 1, "back in the End Phase: {}", s.context());
}

/// Archfiend's Ghastly Glitch (a Trap): "If you control a Fiend monster: Target 1 card on the field; destroy it, then, you can
/// send 1 Fiend monster from your Deck to the GY." Warwolf is destroyed and a Feral Imp goes from the Deck to the Graveyard.
#[test]
fn archfiends_ghastly_glitch_destroys_a_card_and_sends_a_fiend() {
    let glitch = card("Archfiend's Ghastly Glitch");
    let Some(mut s) = field(&[set(0, glitch), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF)]);
    s.run(&[Activate(glitch)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "an Imp from the Deck: {}", s.context());
}

/// Archfiend's Origin: "If this card is in your hand: You can Tribute 1 other "Archfiend" monster from your hand or field;
/// Special Summon this card. If this card is Normal or Special Summoned: You can Special Summon 1 Level 6 Fiend monster with 2500
/// ATK from your hand, Deck, or GY." Heiress is Tributed, and Summoned Skull comes from the Deck.
#[test]
fn archfiends_origin_tributes_an_archfiend_and_calls_a_summoned_skull() {
    let [origin, heiress, skull] = ["Archfiend's Origin", "Archfiend Heiress", "Summoned Skull"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, origin), mon(0, heiress), deck(0, skull)])) else { return };
    s.run(&[Activate(origin), Chain(origin)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", origin), s.count(0, "grave", heiress), s.count(0, "mzone", skull)), (1, 1, 1), "{}", s.context());
}

/// Archfiend's Usurpation (a Quick-Play Spell), first effect: "Set 1 "Archfiend" Trap from your Deck or GY. It can be activated this
/// turn." Archfiend Playtime is Set from the Deck.
#[test]
fn archfiends_usurpation_sets_an_archfiend_trap() {
    let [usurp, playtime] = ["Archfiend's Usurpation", "Archfiend Playtime"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, usurp), deck(0, playtime)])) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(usurp)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", playtime), s.count(0, "grave", usurp)), (1, 1), "{}", s.context());
}

/// Hot Red Dragon Archfiend (Synchro, Junk Synchron 3 + Armed Dragon LV5): "Once per turn, during your Main Phase 1: You can
/// destroy all other face-up Attack Position monsters on the field. Other monsters cannot attack the turn you activate this
/// effect." Warwolf and Feral Imp are destroyed, the Dragon stays.
#[test]
fn hot_red_dragon_archfiend_destroys_every_other_attack_position_monster() {
    let [hrda, junk, armed] = ["Hot Red Dragon Archfiend", "Junk Synchron", "Armed Dragon LV5"].map(card);
    let Some(mut s) = field_extra([&[hrda], &[]], &[hand(0, junk), mon(0, armed), mon(1, WARWOLF), mon(1, FILLER)]) else { return };
    s.run(&[Summon(junk), SpSummon(hrda), Activate(hrda)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", hrda), monsters(&s, 0), monsters(&s, 1)), (1, 1, 0), "{}", s.context());
}

/// Hot Red Dragon Archfiend Abyss: "(Quick Effect): You can target 1 face-up card your opponent controls; negate its effects until
/// the end of this turn." Cannon Soldier's effect is negated and it is no Tribute for 500 damage. "When this card inflicts battle
/// damage to your opponent: You can target 1 Tuner in your GY; Special Summon it in Defense Position."
#[test]
fn hot_red_dragon_archfiend_abyss_negates_and_calls_a_tuner() {
    let [abyss, cannon, tuner] = ["Hot Red Dragon Archfiend Abyss", "Cannon Soldier", "Quickdraw Synchron"].map(card);
    let Some(mut s) = field(&[mon(0, abyss), mon(1, cannon), mon(1, FILLER)]) else { return };
    s.run(&[Activate(abyss)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", abyss), 1, "{}", s.context());
    // The battle damage clause: a direct attack of team 1's empty side.
    let Some(mut s) = field(&[mon(0, abyss), grave(0, tuner)]) else { return };
    s.run_both([&[EndTurn, Attack(abyss), Chain(abyss)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 8000 - 3200, "{}", s.context());
    assert_eq!(s.count(0, "mzone", tuner), 1, "the Tuner came back: {}", s.context());
}

/// Hot Red Dragon Archfiend King Calamity: "If this card destroys a monster by battle: Inflict damage to your opponent equal to
/// that monster's original ATK." 4000 attacks Warwolf (2000): 2000 battle damage and 2000 more.
#[test]
fn king_calamity_burns_the_attack_of_what_it_destroys() {
    let king = card("Hot Red Dragon Archfiend King Calamity");
    let Some(mut s) = field(&[mon(0, king), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Attack(king)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 2000 - 2000, "{}", s.context());
}

/// Hot Red Dragon Archfiend Bane: "You can Tribute 1 monster, then target 1 "Red Dragon Archfiend" monster in your GY; Special
/// Summon it." Red Dragon Archfiend is Synchro Summoned (Junk Synchron 3 + Armed Dragon LV5; a Synchro Monster must have been
/// summoned properly before it can come back) and destroyed by the player's own Set Raigeki Break; Bane Tributes a Feral Imp
/// and brings it back.
#[test]
fn hot_red_dragon_archfiend_bane_calls_a_red_dragon_archfiend() {
    let [bane, rda, junk_sync, raigeki] = ["Hot Red Dragon Archfiend Bane", "Red Dragon Archfiend", "Junk Synchron", "Raigeki Break"].map(card);
    let armed = card("Armed Dragon LV5");
    let Some(mut s) = field_extra([&[rda], &[]], &[mon(0, bane), mon(0, FILLER), hand(0, junk_sync), mon(0, armed), set(0, raigeki)]) else { return };
    s.prefer(&[(0, junk_sync), (0, armed)]);
    s.run(&[Summon(junk_sync), SpSummon(rda)]).unwrap();
    assert_eq!((s.count(0, "mzone", rda), s.count(0, "mzone", bane)), (1, 1), "{}", s.context());
    s.prefer(&[(0, rda), (0, FILLER)]);
    s.run(&[Activate(raigeki)]).unwrap();
    assert_eq!(s.count(0, "grave", rda), 1, "Raigeki Break took the Dragon: {}", s.context());
    s.prefer(&[(0, FILLER), (0, rda)]);
    s.run(&[Activate(bane)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", rda), s.count(0, "grave", FILLER)), (1, 1), "{}", s.context());
}

/// Chaos Archfiend: "This card can attack all monsters your opponent controls, once each, also banish any monster destroyed by
/// battle with this card." It attacks Warwolf and Feral Imp in turn, both are banished.
#[test]
fn chaos_archfiend_attacks_every_monster_and_banishes_them() {
    let chaos = card("Chaos Archfiend");
    let Some(mut s) = field(&[mon(0, chaos), mon(1, WARWOLF), mon(1, FILLER)]) else { return };
    s.run_both([&[EndTurn, Attack(chaos), Attack(chaos)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "removed", WARWOLF), s.count(1, "removed", FILLER)), (1, 1), "{}", s.context());
}

/// Berserk Archfiend: "You can target up to 2 face-up monsters you control, including a Fiend monster; Special Summon this card
/// from your hand, and if you do, destroy those monsters." Feral Imp is destroyed for it.
#[test]
fn berserk_archfiend_summons_itself_by_destroying_a_fiend() {
    let berserk = card("Berserk Archfiend");
    let Some(mut s) = field(&[hand(0, berserk), mon(0, FILLER)]) else { return };
    s.run(&[Activate(berserk)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", berserk), s.count(0, "grave", FILLER)), (1, 1), "{}", s.context());
}

/// Bone Archfiend: "If this card is in your hand or GY: You can send 1 other card from your hand or field to the GY; Special
/// Summon this card." A Feral Imp from the hand is sent.
#[test]
fn bone_archfiend_summons_itself_by_sending_a_card() {
    let bone = card("Bone Archfiend");
    let Some(mut s) = field(&[hand(0, bone)]) else { return };
    let imps = s.count(0, "hand", FILLER);
    s.run(&[Activate(bone)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", bone), s.count(0, "grave", FILLER), s.count(0, "hand", FILLER)), (1, 1, imps - 1), "{}", s.context());
}

/// Call of the Archfiend (a Continuous Trap): "You can target 1 Level 5 or higher Fiend monster in your GY; discard 1 Fiend monster,
/// and if you do, Special Summon the targeted monster." Summoned Skull comes back for a discarded Imp.
#[test]
fn call_of_the_archfiend_revives_a_fiend_for_a_discard() {
    let [call, skull] = ["Call of the Archfiend", "Summoned Skull"].map(card);
    let Some(mut s) = field(&[set(0, call), grave(0, skull)]) else { return };
    s.run(&[Activate(call)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", skull), s.count(0, "grave", FILLER)), (1, 1), "{}", s.context());
}

/// Highness Archfiend: "If this card is Normal Summoned: You can banish 1 "Archfiend" card from your GY; add 2 "Archfiend" cards
/// from your Deck to your hand, except "Highness Archfiend"." Two Archfiends come from the Deck for the banished Heiress.
#[test]
fn highness_archfiend_banishes_one_to_add_two() {
    let [highness, heiress, cavalry, commander] = ["Highness Archfiend", "Archfiend Heiress", "Archfiend Cavalry", "Archfiend Commander"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, highness), grave(0, heiress), deck(0, cavalry), deck(0, commander)])) else { return };
    s.run(&[Summon(highness), Chain(highness)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", heiress), s.count(0, "hand", cavalry), s.count(0, "hand", commander)), (1, 1, 1), "{}", s.context());
}

/// Labrynth Archfiend: "If a Trap Card is activated (except during the Damage Step): You can Special Summon this card from your
/// hand." Activating Call of the Archfiend brings it out.
#[test]
fn labrynth_archfiend_comes_out_when_a_trap_is_activated() {
    let [lab, call, skull] = ["Labrynth Archfiend", "Call of the Archfiend", "Summoned Skull"].map(card);
    let Some(mut s) = field(&[hand(0, lab), set(0, call), grave(0, skull)]) else { return };
    s.run(&[Activate(call), Chain(lab)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", lab), 1, "{}", s.context());
}

/// Makourai, the Lightning Strike (a Quick-Play Spell): "Target 1 "Archfiend" monster you control; it gains 600 ATK, then you can
/// destroy all monsters your opponent controls with lower original ATK than that monster's ATK." Cavalry (1900) is 2500 and
/// destroys Warwolf (2000), not Dark Magician (2500).
#[test]
fn makourai_boosts_an_archfiend_and_destroys_weaker_monsters() {
    let [makourai, cavalry] = ["Makourai, the Lightning Strike", "Archfiend Cavalry"].map(card);
    let Some(mut s) = field(&[hand(0, makourai), mon(0, cavalry), mon(1, WARWOLF), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(makourai)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(1, "mzone", DARK_MAGICIAN)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, cavalry), Some(2500), "{}", s.context());
}

/// Beast of Talwar - The Sword Summit: "If you control no monsters, you can Special Summon this card (from your hand). The first time
/// this card would be destroyed by an opponent's card effect each turn, it is not destroyed." It comes out with no monsters and
/// survives Raigeki.
#[test]
fn beast_of_talwar_comes_out_and_survives_the_first_destruction() {
    let [talwar, raigeki] = ["Beast of Talwar - The Sword Summit", "Raigeki"].map(card);
    let Some(mut s) = field(&[hand(0, talwar), hand(1, raigeki)]) else { return };
    s.run_both([&[SpSummon(talwar)], &[Activate(raigeki)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", talwar), 1, "{}", s.context());
}

/// Archfiend Black Skull Dragon: "1 Level 6 "Archfiend" Normal Monster + 1 "Red-Eyes" Normal Monster": Polymerization with Summoned
/// Skull and Red-Eyes B. Dragon.
#[test]
fn archfiend_black_skull_dragon_is_fusion_summoned() {
    let [bsd, skull, reb] = ["Archfiend Black Skull Dragon", "Summoned Skull", "Red-Eyes B. Dragon"].map(card);
    let Some(mut s) = field_extra([&[bsd], &[]], &[hand(0, POLYMERIZATION), hand(0, skull), hand(0, reb)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", bsd), s.attack_of(0, bsd)), (1, Some(3200)), "{}", s.context());
}

/// Archfiend's Manifestation: "Summoned Skull" + 1 DARK monster, Fusion Summoned with Polymerization; Archfiend's Call: Synchro
/// Summoned from a Tuner and a non-Tuner (Junk Synchron 3 + Sangan 3).
#[test]
fn archfiends_manifestation_and_call_are_summoned_by_their_materials() {
    let [manifestation, call, skull, junk] = ["Archfiend's Manifestation", "Archfiend's Call", "Summoned Skull", "Junk Synchron"].map(card);
    let Some(mut s) = field_extra([&[manifestation], &[]], &[hand(0, POLYMERIZATION), hand(0, skull)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", manifestation), 1, "{}", s.context());
    let Some(mut s) = field_extra([&[call], &[]], &[hand(0, junk), mon(0, card("Sangan"))]) else { return };
    s.run(&[Summon(junk), SpSummon(call)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", call), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The fuzz-flagged cards left from the first pass
// ---------------------------------------------------------------------------------------------------------------

/// Archfiend Empress: "If this card is destroyed and sent to the GY: You can target 1 Level 6 or higher DARK Fiend monster in your
/// GY, except "Archfiend Empress"; Special Summon it." Raigeki destroys it and Summoned Skull comes back.
#[test]
fn archfiend_empress_revives_a_high_level_fiend_when_destroyed() {
    let [empress, skull, raigeki] = ["Archfiend Empress", "Summoned Skull", "Raigeki"].map(card);
    let Some(mut s) = field(&[mon(0, empress), grave(0, skull), hand(1, raigeki)]) else { return };
    s.run_both([&[Chain(empress)], &[Activate(raigeki)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", empress), s.count(0, "mzone", skull)), (1, 1), "{}", s.context());
}

/// Duke Archfiend: "Gains 200 ATK x its Level. Once per turn: send 1 "Archfiend" monster from your Deck to the GY, and if you do,
/// the targeted monster's Level is increased by the sent monster's." Archfiend Cavalry goes from the Deck to the Graveyard and the
/// Duke's Level rises by the Cavalry's.
#[test]
fn duke_archfiend_sends_an_archfiend_from_the_deck_and_gains_its_level() {
    let [duke, cavalry] = ["Duke Archfiend", "Archfiend Cavalry"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, duke), deck(0, cavalry)])) else { return };
    let before = s.level_of(0, duke).unwrap();
    s.run(&[Activate(duke)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", cavalry), 1, "{}", s.context());
    assert!(s.level_of(0, duke).unwrap() > before, "{}", s.context());
}

/// Archfiend's Staff of Despair: equipped to a monster; "If this card leaves the field while equipped...: pay 1000 LP; add it to
/// your hand" (the script's second effect). Mystical Space Typhoon destroys the equipped Staff and it returns to the hand.
#[test]
fn archfiends_staff_of_despair_returns_to_the_hand_when_it_leaves_the_field() {
    let [staff, mst] = ["Archfiend's Staff of Despair", "Mystical Space Typhoon"].map(card);
    let Some(mut s) = field(&[hand(0, staff), mon(0, FILLER), hand(1, mst)]) else { return };
    s.run_both([&[Activate(staff), Chain(staff)], &[Activate(mst)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", staff), s.lp(0)), (1, 7000), "{}", s.context());
}

/// Crossmind Archfiend: "Once per turn, during the Main Phase (Quick Effect): target 1 of your banished Level 7 or lower Psychic
/// monsters; Special Summon it." Synchro Summoned with Mind Master (Psychic Tuner 1) + Mind Protector (3) + Psychic Snail (4).
/// Its second effect (Battle Phase Quick Effect: Tribute a monster to gain its LP) needs the opponent's battle prompts.
#[test]
fn crossmind_archfiend_calls_a_banished_psychic_monster() {
    let [cross, master, protector, snail] =
        ["Crossmind Archfiend", "Mind Master", "Mind Protector", "Psychic Snail"].map(card);
    let spawns = [hand(0, master), mon(0, protector), mon(0, snail), Spawn { team: 0, place: Banished, cid: snail }];
    let Some(mut s) = field_extra([&[cross], &[]], &spawns) else { return };
    s.run(&[Summon(master), SpSummon(cross), Activate(cross)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", cross), s.count(0, "mzone", snail)), (1, 1), "{}", s.context());
}

/// Crossmind Archfiend's second effect: "During the Battle Phase (Quick Effect): You can Tribute 1 other monster; gain LP equal to its
/// original ATK, and if you do, this card gains that much ATK until the end of this turn." Warwolf (2000) is Tributed in turn 3's
/// Battle Phase: 10000 LP and Crossmind 2000 ATK higher.
#[test]
fn crossmind_archfiend_tributes_for_lp_in_the_battle_phase() {
    let cross = card("Crossmind Archfiend");
    let Some(mut s) = field_extra([&[], &[]], &[mon(0, cross), mon(0, WARWOLF)]) else { return };
    let atk = s.attack_of(0, cross).unwrap();
    s.run_both([&[EndTurn, BattleActivate(cross, "")], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", WARWOLF), 1, "{}", s.context());
    assert_eq!((s.lp(0), s.attack_of(0, cross)), (10000, Some(atk + 2000)), "{}", s.context());
}
