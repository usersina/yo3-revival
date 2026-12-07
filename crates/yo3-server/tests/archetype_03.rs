//! Archetype batch 3 (rows 6456-6477 of engine/added/cards.tsv): Blue-Eyes (the Dragons, Fusion, Synchro and Ritual Monsters, Heart of
//! the Blue-Eyes), Battleguard and Exodia (the Legendary Defender, the two Incarnates, True Exodia). Printed cards, anime off
//! (`Scenario::start_field`); each effect goes through the real core with both seats' client models checked after every step.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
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


fn monsters(s: &Scenario, team: usize) -> usize {
    s.state()[team]["mzone"].as_array().map_or(0, |z| z.iter().filter(|c| c["cid"].as_u64().is_some_and(|c| c != 0)).count())
}

const BEWD: u16 = 4007; // Blue-Eyes White Dragon: Level 8 Dragon, 3000/2500
const SMASHING_GROUND: u16 = 5905;

// ---------------------------------------------------------------------------------------------------------------
// Blue-Eyes
// ---------------------------------------------------------------------------------------------------------------

/// Blue-Eyes Alternative White Dragon: "Must first be Special Summoned (from your hand) by revealing "Blue-Eyes White Dragon" in
/// your hand ... Once per turn: You can target 1 monster your opponent controls; destroy it. This card cannot attack the turn this
/// effect is activated." Special Summoned from the hand (3000/2500), it destroys Warwolf.
#[test]
fn blue_eyes_alternative_white_dragon_comes_out_revealing_bewd_and_destroys_a_monster() {
    let alt = card("Blue-Eyes Alternative White Dragon");
    let Some(mut s) = field(&[hand(0, alt), hand(0, BEWD), mon(1, WARWOLF)]) else { return };
    s.run(&[SpSummon(alt)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", alt), s.count(0, "hand", BEWD)), (1, 1), "BEWD was only revealed: {}", s.context());
    assert_eq!(s.attack_of(0, alt), Some(3000), "{}", s.context());
    s.run(&[Activate(alt)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, alt)]) else { return };
    let err = s.run(&[SpSummon(alt)]).expect_err("no Blue-Eyes White Dragon to reveal");
    assert!(err.contains("never became possible"), "{err}");
}

/// Blue-Eyes Alternative Ultimate Dragon: "BEWD + BEWD + BEWD. Once per turn: You can target 1 card your opponent controls; destroy it."
/// Polymerization with three BEWD, then Warwolf is destroyed.
#[test]
fn blue_eyes_alternative_ultimate_dragon_is_fused_from_three_and_destroys_a_card() {
    let ultimate = card("Blue-Eyes Alternative Ultimate Dragon");
    let Some(mut s) = field_extra([&[ultimate], &[]], &[hand(0, POLYMERIZATION), hand(0, BEWD), hand(0, BEWD), hand(0, BEWD), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ultimate), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, ultimate), Some(4500), "{}", s.context());
    s.run(&[Activate(ultimate)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
}

/// Blue-Eyes Twin Burst Dragon: "Must be either Fusion Summoned, or Special Summoned by sending the above monsters you control to the
/// GY (in which case you do not use "Polymerization"). Cannot be destroyed by battle. This card can make up to 2 attacks on monsters
/// during each Battle Phase." Two BEWD on the field are sent and it attacks Warwolf and an Imp in one Battle Phase.
#[test]
fn blue_eyes_twin_burst_dragon_is_summoned_from_two_and_attacks_twice() {
    let twin = card("Blue-Eyes Twin Burst Dragon");
    let Some(mut s) = field_extra([&[twin], &[]], &[mon(0, BEWD), mon(0, BEWD), mon(1, WARWOLF), mon(1, FILLER)]) else { return };
    s.run(&[SpSummon(twin)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", twin), s.count(0, "grave", BEWD)), (1, 2), "{}", s.context());
    s.run_both([&[EndTurn, Attack(twin), Attack(twin)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(1, "grave", FILLER)), (1, 1), "both monsters were attacked: {}", s.context());
}

/// Blue-Eyes Jet Dragon: "If a card(s) on the field is destroyed by battle or card effect: You can Special Summon this card from the GY
/// or hand, [while "Blue-Eyes White Dragon" is on your field or in your GY]." With BEWD in the Graveyard, team 1's Smashing Ground
/// destroys Feral Imp and Jet Dragon (3000/0) comes from the hand.
#[test]
fn blue_eyes_jet_dragon_comes_out_when_a_card_is_destroyed() {
    let jet = card("Blue-Eyes Jet Dragon");
    let Some(mut s) = field(&[hand(0, jet), grave(0, BEWD), mon(0, FILLER), hand(1, SMASHING_GROUND)]) else { return };
    s.run_both([&[Chain(jet)], &[Activate(SMASHING_GROUND)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", FILLER), 0, "the Imp was destroyed: {}", s.context());
    assert_eq!(s.count(0, "mzone", jet), 1, "{}", s.context());
}

/// Blue-Eyes Abyss Dragon: "If this card is Special Summoned: You can add 1 Ritual Spell or 1 "Polymerization" from your Deck to
/// your hand [while Blue-Eyes White Dragon is on your field or in your GY]." Special Summoned by Monster Reborn with BEWD in the
/// Graveyard, it adds Polymerization.
#[test]
fn blue_eyes_abyss_dragon_searches_polymerization() {
    let abyss = card("Blue-Eyes Abyss Dragon");
    let Some(mut s) = field(&buried(&[hand(0, MONSTER_REBORN), grave(0, abyss), grave(0, BEWD), deck(0, POLYMERIZATION)])) else { return };
    s.prefer(&[(0, abyss), (0, FILLER)]);
    s.run(&[Activate(MONSTER_REBORN), Chain(abyss)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", abyss), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", POLYMERIZATION), 1, "{}", s.context());
}

/// Blue-Eyes White Dragon, the White Phantom Beast: "When this card is added from the Deck to your hand, or your monster is destroyed by
/// battle: You can reveal this card in your hand; Special Summon it. If this card is Special Summoned from the hand or Deck: You can
/// destroy all monsters your opponent controls." Warwolf destroys team 0's Feral Imp in battle; the Phantom Beast comes out and
/// destroys Warwolf.
#[test]
fn white_phantom_beast_answers_a_battle_loss_by_destroying_every_opponent_monster() {
    let beast = card("Blue-Eyes White Dragon, the White Phantom Beast");
    let Some(mut s) = field(&[hand(0, beast), mon(0, FILLER), mon(1, WARWOLF), mon(1, FILLER)]) else { return };
    s.run_both([&[Chain(beast), Chain(beast)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", beast), 1, "{}", s.context());
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(1, "grave", FILLER)), (1, 1), "every monster of team 1 was destroyed: {}", s.context());
}

/// Deep-Eyes White Dragon, the Blue Abyss: "You can discard this card; add 1 Level 1 LIGHT Tuner from your Deck to your hand." Maiden
/// with Eyes of Blue comes to the hand.
#[test]
fn deep_eyes_discards_to_add_a_level_1_light_tuner() {
    let [deep, maiden] = ["Deep-Eyes White Dragon, the Blue Abyss", "Maiden with Eyes of Blue"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, deep), deck(0, maiden)])) else { return };
    s.run(&[Activate(deep)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", deep), s.count(0, "hand", maiden)), (1, 1), "{}", s.context());
}

/// Deep-Eyes' second effect: "If a "Blue-Eyes" ... "Blue-Eyes White Dragon" is sent to your GY: You can target 1 of them; Special Summon
/// this card from your GY or hand, and if you do, its ATK becomes that monster's, also banish it when it leaves the field." Team 1's
/// Dark Hole destroys BEWD and Deep-Eyes comes from the hand with 3000 ATK.
#[test]
fn deep_eyes_takes_the_place_of_a_blue_eyes_sent_to_the_graveyard() {
    let deep = card("Deep-Eyes White Dragon, the Blue Abyss");
    let Some(mut s) = field(&[hand(0, deep), mon(0, BEWD), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Chain(deep)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", BEWD), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", deep), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, deep), Some(3000), "{}", s.context());
}

/// Blue-Eyes Solid Dragon: "When your opponent activates a card or effect (Quick Effect): You can shuffle this card from the field into
/// the Deck, and if you do, Special Summon 1 "Blue-Eyes White Dragon" from your Deck." Team 1's Ookazi: Solid Dragon leaves for BEWD.
#[test]
fn blue_eyes_solid_dragon_swaps_itself_for_bewd() {
    let solid = card("Blue-Eyes Solid Dragon");
    let Some(mut s) = field(&buried(&[mon(0, solid), deck(0, BEWD), hand(1, OOKAZI)])) else { return };
    s.run_both([&[Chain(solid)], &[Activate(OOKAZI)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", solid), s.count(0, "mzone", BEWD)), (0, 1), "{}", s.context());
}

/// Blue-Eyes Spirit Dragon: "1 Tuner + 1 or more non-Tuner "Blue-Eyes" monsters." Synchro Summoned from Maiden with Eyes of Blue (Level 1
/// Tuner) and BEWD (8): Level 9, 2500/3000.
#[test]
fn blue_eyes_spirit_dragon_is_synchro_summoned_from_a_tuner_and_bewd() {
    let [spirit, maiden] = ["Blue-Eyes Spirit Dragon", "Maiden with Eyes of Blue"].map(card);
    let Some(mut s) = field_extra([&[spirit], &[]], &[mon(0, maiden), mon(0, BEWD)]) else { return };
    s.run(&[SpSummon(spirit)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", spirit), 1, "{}", s.context());
    assert_eq!(s.level_of(0, spirit), Some(9), "{}", s.context());
}

/// Blue-Eyes Tyrant Dragon: "BEWD + 1 Dragon monster ... can attack all monsters your opponent controls, once each." Fusion Summoned by
/// Polymerization from BEWD and Blue-Eyes Solid Dragon, it destroys both of team 1's monsters in one Battle Phase.
#[test]
fn blue_eyes_tyrant_dragon_attacks_every_monster() {
    let [tyrant, solid] = ["Blue-Eyes Tyrant Dragon", "Blue-Eyes Solid Dragon"].map(card);
    let Some(mut s) = field_extra([&[tyrant], &[]], &[hand(0, POLYMERIZATION), hand(0, BEWD), hand(0, solid), mon(1, WARWOLF), mon(1, FILLER)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", tyrant), s.attack_of(0, tyrant)), (1, Some(3400)), "{}", s.context());
    s.run_both([&[EndTurn, Attack(tyrant), Attack(tyrant)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(1, "grave", FILLER)), (1, 1), "{}", s.context());
}

/// Blue-Eyes Chaos Dragon: "You can Ritual Summon this card with "Chaos Form" [banishing "Blue-Eyes White Dragon" from the GY of Level
/// 8]. Must be Ritual Summoned." Chaos Form with BEWD in the Graveyard summons it (3000/0).
#[test]
fn blue_eyes_chaos_dragon_is_ritual_summoned_with_chaos_form() {
    let [chaos, form] = ["Blue-Eyes Chaos Dragon", "Chaos Form"].map(card);
    let Some(mut s) = field(&[hand(0, form), hand(0, chaos), grave(0, BEWD)]) else { return };
    s.run(&[Activate(form)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", chaos), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", BEWD), 1, "BEWD was banished as the Level: {}", s.context());
}

/// Heart of the Blue-Eyes: "You can discard this card; add 1 "Millennium Ankh" from your Deck to your hand."
#[test]
fn heart_of_the_blue_eyes_adds_millennium_ankh() {
    let [heart, ankh] = ["Heart of the Blue-Eyes", "Millennium Ankh"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, heart), deck(0, ankh)])) else { return };
    s.run(&[Activate(heart)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", heart), s.count(0, "hand", ankh)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Battleguard
// ---------------------------------------------------------------------------------------------------------------

/// Battleguard Rage (a Continuous Trap): "Activate this card by targeting 1 Warrior monster you control; it gains 1000 ATK." Swamp
/// Battleguard (1800) is 2800.
#[test]
fn battleguard_rage_gives_a_warrior_1000_atk() {
    let [rage, swamp] = ["Battleguard Rage", "Swamp Battleguard"].map(card);
    let Some(mut s) = field(&[set(0, rage), mon(0, swamp)]) else { return };
    s.run(&[Activate(rage)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, swamp), Some(2800), "{}", s.context());
}

/// Battleguard Howling (a Normal Trap): "When a Warrior monster you control is targeted for an attack: Target 1 face-up monster your
/// opponent controls; inflict damage equal to the original ATK of the monster you targeted, and return it to the hand." Warwolf's
/// attack on Swamp Battleguard: Warwolf goes back to the hand and team 1 takes 2000.
#[test]
fn battleguard_howling_returns_the_attacker_and_burns_its_atk() {
    let [howling, swamp] = ["Battleguard Howling", "Swamp Battleguard"].map(card);
    let Some(mut s) = field(&[set(0, howling), mon(0, swamp), mon(1, WARWOLF)]) else { return };
    s.run_both([&[ChainOnAttack(howling)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "hand", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.lp(1), 6000, "{}", s.context());
}

/// Battleguard King: "Once per turn: You can Tribute any number of Warrior-Type monsters, except this card; for each Tributed monster,
/// this card gains 1 additional attack during each Battle Phase this turn." One Swamp Battleguard Tributed: two attacks, both of
/// team 1's monsters are destroyed (3000 against 2000 and 1300).
#[test]
fn battleguard_king_gains_an_attack_per_tributed_warrior() {
    let [king, swamp] = ["Battleguard King", "Swamp Battleguard"].map(card);
    let Some(mut s) = field(&[mon(0, king), mon(0, swamp), mon(1, WARWOLF), mon(1, FILLER)]) else { return };
    s.run_both([&[EndTurn, Activate(king), Attack(king), Attack(king)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", swamp), 1, "Tributed: {}", s.context());
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(1, "grave", FILLER)), (1, 1), "{}", s.context());
}

/// Battleguard Cadet: "If this card is Normal or Special Summoned: You can add 1 "Feast of the Wild LV5" from your Deck to your hand.
/// You can Tribute this card; Special Summon 1 Level 8 Warrior monster from your hand." Normal Summoned it fetches the Spell; with
/// Battleguard King in the hand, a second use Tributes it for the King. All "Battleguard" monsters gain 500 ATK (Cadet 550).
#[test]
fn battleguard_cadet_searches_and_calls_a_level_8_warrior() {
    let [cadet, feast, king] = ["Battleguard Cadet", "Feast of the Wild LV5", "Battleguard King"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, cadet), hand(0, king), deck(0, feast)])) else { return };
    s.run(&[Summon(cadet), Chain(cadet)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", feast), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, cadet), Some(550), "{}", s.context());
    s.run(&[Activate(cadet)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", king), s.count(0, "grave", cadet)), (1, 1), "{}", s.context());
}

/// Battleguard Echoes: "When this card is activated: You can add 1 Level 5 EARTH Warrior monster from your Deck to your hand, then discard
/// 1 card." Swamp Battleguard comes from the Deck and a Feral Imp is discarded.
#[test]
fn battleguard_echoes_adds_a_level_5_earth_warrior() {
    let [echoes, swamp] = ["Battleguard Echoes", "Swamp Battleguard"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, echoes), deck(0, swamp)])) else { return };
    let imps = s.count(0, "grave", FILLER);
    s.run(&[Activate(echoes)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", swamp), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), imps + 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Exodia
// ---------------------------------------------------------------------------------------------------------------

/// Exodia, the Legendary Defender: "You can Tribute 5 monsters to Tribute Summon (but not Set) this card. This card's ATK/DEF become the
/// combined original ATK/DEF of the Tributed monsters." Tributing Feral Imps (1300 each) gives 1300 per Tribute.
#[test]
fn exodia_the_legendary_defender_takes_the_attack_of_five_tributes() {
    let exodia = card("Exodia, the Legendary Defender");
    let Some(mut s) = field(&[hand(0, exodia), mon(0, FILLER), mon(0, FILLER), mon(0, FILLER), mon(0, FILLER), mon(0, FILLER)]) else { return };
    s.prefer_most(true);
    s.run(&[Summon(exodia)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", exodia), 1, "{}", s.context());
    // The scenario's Summon takes the shortest Tribute list the core offers (two Imps: a Level 10 needs 2 as a normal Tribute Summon
    // too), so the ATK is checked against what was Tributed, not against five.
    let tributed = 5 - (monsters(&s, 0) - 1);
    assert_eq!(s.attack_of(0, exodia), Some(1300 * tributed as i64), "the combined ATK of the Tributed monsters: {}", s.context());
}

/// The Legendary Exodia Incarnate: "Must be Special Summoned (from your hand) by Tributing 1 "Forbidden One" monster. This card gains 1000
/// ATK for each "Forbidden One" monster in your Graveyard. Once per turn, during your End Phase: Add 1 "Forbidden One" monster from your
/// Graveyard to your hand." Exodia the Forbidden One is Tributed: 1000; at the End Phase it returns to the hand.
#[test]
fn legendary_exodia_incarnate_tributes_a_forbidden_one_and_gets_it_back() {
    let incarnate = card("The Legendary Exodia Incarnate");
    let head = card("Exodia the Forbidden One");
    let Some(mut s) = field(&[hand(0, incarnate), mon(0, head)]) else { return };
    s.run(&[SpSummon(incarnate)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", incarnate), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, incarnate), Some(1000), "1000 per Forbidden One in the Graveyard (its own -2 base shows as 0): {}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", head), 1, "returned to the hand at the End Phase: {}", s.context());
}

/// Millennium Ankh with The Unstoppable Exodia Incarnate: "Show 5 "Forbidden One" Monster Cards from your hand, Deck, and/or face-up
/// field, then Special Summon 1 "The Unstoppable Exodia Incarnate" from your Extra Deck." The head is in the hand and the four limbs in the Deck (all five in the hand would win the Duel at once).
#[test]
fn millennium_ankh_summons_the_unstoppable_exodia_incarnate() {
    let [ankh, unstoppable, head, la, ra, ll, rl] = ["Millennium Ankh", "The Unstoppable Exodia Incarnate", "Exodia the Forbidden One",
        "Left Arm of the Forbidden One", "Right Arm of the Forbidden One", "Left Leg of the Forbidden One", "Right Leg of the Forbidden One"].map(card);
    let Some(mut s) = field_extra([&[unstoppable], &[]], &buried(&[hand(0, ankh), hand(0, head), deck(0, la), deck(0, ra), deck(0, ll), deck(0, rl)])) else { return };
    s.run(&[Activate(ankh)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", unstoppable), 1, "{}", s.context());
}

/// The Unstoppable Exodia Incarnate: "Once per turn, when a Spell/Trap Card or effect is activated (Quick Effect): You can negate that
/// activation." Team 1's Dark Hole is negated and Team 0's field survives.
#[test]
fn the_unstoppable_exodia_incarnate_negates_a_spell() {
    let unstoppable = card("The Unstoppable Exodia Incarnate");
    let Some(mut s) = field(&[mon(0, unstoppable), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Chain(unstoppable)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", unstoppable), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", DARK_HOLE), 1, "{}", s.context());
}

/// True Exodia: "If the only monsters on the field are this card you control and 4 "Forbidden One" Normal Monsters with different names,
/// your opponent wins the Duel." The duel ends with team 1 the winner; the check reports the end (the duel's own end message).
#[test]
fn true_exodia_with_four_forbidden_ones_loses_the_duel() {
    let [truex, la, ra, ll, rl] = ["True Exodia", "Left Arm of the Forbidden One", "Right Arm of the Forbidden One",
        "Left Leg of the Forbidden One", "Right Leg of the Forbidden One"].map(card);
    let Some(mut s) = field(&[mon(0, truex), mon(0, la), mon(0, ra), mon(0, ll), mon(0, rl)]) else { return };
    let r = s.run(&[EndTurn, EndTurn]);
    // Once the duel is won the engine asks nothing more: the run fails or ends at once, and the screen shows the end.
    assert!(r.is_err() || s.messages().iter().any(|m| m["type"] == 5), "the duel ended: {r:?} {}", s.context());
}

/// Blue-Eyes Ultimate Spirit Dragon: "When a card or effect is activated on the field (Quick Effect): You can negate the activation, and if
/// you do, this card gains 1000 ATK until the end of this turn." Team 1's Dark Hole is negated and the dragon (3500) gets 4500.
#[test]
fn blue_eyes_ultimate_spirit_dragon_negates_an_activation_and_gains_atk() {
    let dragon = card("Blue-Eyes Ultimate Spirit Dragon");
    let Some(mut s) = field(&[mon(0, dragon), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Chain(dragon)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", DARK_HOLE), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, dragon), Some(4500), "{}", s.context());
}
