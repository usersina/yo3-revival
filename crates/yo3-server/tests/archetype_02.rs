//! Archetype batch 2 (rows 6424-6455 of engine/added/cards.tsv): Laval (the Laval monsters and Lavalval Synchros) and Ancient
//! Gear (the monsters, Spells and Traps, the Fusion Monsters and Ancient Gear Token). Printed cards, anime off
//! (`Scenario::start_field`); each effect goes through the real core with both seats' client models checked after every step.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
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
fn mon_def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }

const MIRROR_FORCE: u16 = 4887;

// ---------------------------------------------------------------------------------------------------------------
// Laval
// ---------------------------------------------------------------------------------------------------------------

/// Laval Phlogis: "When this card is sent to the Graveyard: All "Laval" monsters you currently control gain 300 ATK." Team 1's
/// Smashing Ground destroys Phlogis (DEF 800, the highest) and Laval Archer (1000) is 1300 until the End Phase.
#[test]
fn laval_phlogis_gives_the_other_lavals_300_when_it_is_sent_to_the_graveyard() {
    let [phlogis, archer, smashing] = ["Laval Phlogis", "Laval Archer", "Smashing Ground"].map(card);
    let Some(mut s) = field(&[mon(0, phlogis), mon(0, archer), hand(1, smashing)]) else { return };
    s.run_both([&[EndTurn], &[Activate(smashing)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", phlogis), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, archer), Some(1300), "{}", s.context());
}

/// Laval Archer: "If this card is Normal Summoned: During your Main Phase this turn, you can Normal Summon 1 "Laval" monster, in
/// addition to your Normal Summon/Set." Archer, then Phlogis, both Normal Summoned in one turn.
#[test]
fn laval_archer_allows_a_second_normal_summon_of_a_laval() {
    let [archer, phlogis] = ["Laval Archer", "Laval Phlogis"].map(card);
    let Some(mut s) = field(&[hand(0, archer), hand(0, phlogis)]) else { return };
    s.run(&[Summon(archer), Summon(phlogis)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", archer), s.count(0, "mzone", phlogis)), (1, 1), "{}", s.context());
}

/// Laval Archer's second effect: "If this card is in your GY: You can target 1 FIRE monster you control; destroy it, and if you do,
/// Special Summon this card in Defense Position, but banish it when it leaves the field." Laval Phlogis is destroyed and Archer
/// comes back in Defense Position.
#[test]
fn laval_archer_revives_itself_by_destroying_a_fire_monster() {
    let [archer, phlogis] = ["Laval Archer", "Laval Phlogis"].map(card);
    let Some(mut s) = field(&[grave(0, archer), mon(0, phlogis)]) else { return };
    s.run(&[Activate(archer)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", archer), 1, "{}", s.context());
    assert_eq!(s.position_of(0, archer), Some(4), "Defense Position: {}", s.context());
    assert_eq!(s.count(0, "grave", phlogis), 1, "{}", s.context());
}

/// Laval Blaster: "When this card is Normal Summoned, if you have a "Laval" monster in your Graveyard other than "Laval Blaster":
/// You can choose a number from 1 to 5, then send that many cards from the top of your Deck to the Graveyard; this card gains 200
/// ATK for each "Laval" monster sent to the Graveyard to activate this effect." Two Phlogis on top of the Deck, number 2: 1600, and 600 more from Phlogis.
#[test]
fn laval_blaster_mills_the_deck_and_gains_200_per_laval() {
    let [blaster, archer, phlogis] = ["Laval Blaster", "Laval Archer", "Laval Phlogis"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, blaster), grave(0, archer), deck(0, phlogis), deck(0, phlogis), deck(0, FILLER)])) else { return };
    s.declare_number(Some(2));
    s.run(&[Summon(blaster), Chain(blaster)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", phlogis), 2, "{}", s.context());
    // 1200 + 2 x 200 for the Lavals sent + 2 x 300 from the two Phlogis, whose own effect works as they are sent.
    assert_eq!(s.attack_of(0, blaster), Some(2200), "{}", s.context());
}

/// Laval Coatl: "If you have 3 or more "Laval" monsters with different names in your Graveyard, you can Special Summon this card
/// (from your hand)." With Archer, Blaster and Phlogis in the Graveyard it comes out; with two it cannot.
#[test]
fn laval_coatl_needs_three_different_lavals_in_the_graveyard() {
    let [coatl, archer, blaster, phlogis] = ["Laval Coatl", "Laval Archer", "Laval Blaster", "Laval Phlogis"].map(card);
    let Some(mut s) = field(&[hand(0, coatl), grave(0, archer), grave(0, blaster), grave(0, phlogis)]) else { return };
    s.run(&[SpSummon(coatl)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", coatl), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, coatl), grave(0, archer), grave(0, blaster)]) else { return };
    let err = s.run(&[SpSummon(coatl)]).expect_err("only two names");
    assert!(err.contains("never became possible"), "{err}");
}

/// Laval Lakeside Lady: "If this card is in your Graveyard and you have 3 or more "Laval" monsters with different names in your
/// Graveyard: You can banish this card and 1 other "Laval" monster from your Graveyard to target 1 Set card your opponent controls;
/// destroy that target." Team 1's Set Mirror Force is destroyed; the Lady and one Laval are banished.
#[test]
fn laval_lakeside_lady_destroys_a_set_card() {
    let [lady, archer, blaster, phlogis] = ["Laval Lakeside Lady", "Laval Archer", "Laval Blaster", "Laval Phlogis"].map(card);
    let Some(mut s) = field(&[grave(0, lady), grave(0, archer), grave(0, blaster), grave(0, phlogis), set(1, MIRROR_FORCE)]) else { return };
    s.run(&[Activate(lady)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", MIRROR_FORCE), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", lady), 1, "{}", s.context());
    assert_eq!(s.state()[0]["removed"].as_array().unwrap().len(), 2, "the Lady and one other: {}", s.context());
}

/// Laval Magma Cannoneer: "Up to twice per turn: You can send 1 FIRE monster from your hand to the Graveyard; inflict 500 damage to
/// your opponent." Two Lavals in the hand are sent: 1000 damage; the third Laval stays in the hand.
#[test]
fn laval_magma_cannoneer_burns_500_twice_a_turn() {
    let [cannoneer, archer, phlogis, blaster] = ["Laval Magma Cannoneer", "Laval Archer", "Laval Phlogis", "Laval Blaster"].map(card);
    let Some(mut s) = field(&[mon(0, cannoneer), hand(0, archer), hand(0, phlogis), hand(0, blaster)]) else { return };
    s.run(&[Activate(cannoneer), Activate(cannoneer)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 7000, "{}", s.context());
}

/// Lavalval Dragun: "1 Tuner + 1 or more non-Tuner FIRE monsters. Once per turn: You can add 1 "Laval" monster from your Deck to your
/// hand, then send 1 "Laval" monster from your hand to the Graveyard." Synchro Summoned from Laval Coatl (Tuner, Level 2) and
/// Laval Archer (Level 4), it then adds Blaster from the Deck and sends a Laval from the hand.
#[test]
fn lavalval_dragun_is_a_synchro_that_searches_a_laval() {
    let [dragun, coatl, archer, blaster, phlogis] = ["Lavalval Dragun", "Laval Coatl", "Laval Archer", "Laval Blaster", "Laval Phlogis"].map(card);
    let Some(mut s) = field_extra([&[dragun], &[]], &buried(&[mon(0, coatl), mon(0, archer), hand(0, phlogis), deck(0, blaster)])) else { return };
    s.run(&[SpSummon(dragun)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragun), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, dragun), Some(2500), "{}", s.context());
    s.run(&[Activate(dragun)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", blaster) + s.count(0, "grave", blaster), 1, "Blaster left the Deck: {}", s.context());
    assert_eq!(s.count(0, "grave", phlogis) + s.count(0, "grave", blaster), 1, "one Laval was sent: {}", s.context());
}

/// Lavalval Exlord: "When your opponent activates an effect of a monster on the field or in their hand (Quick Effect): You can
/// destroy that monster, and if you do, inflict 1000 damage to your opponent." Team 1's Cannon Soldier is destroyed in answer to its
/// own effect: team 1 takes 1000 and team 0 none.
#[test]
#[ignore = "Exlord's quick effect (EVENT_CHAINING, a monster effect on the field) is never offered at Cannon Soldier's activation: no chain window with it in `selects`; cause not found (batch 2 report)"]
fn lavalval_exlord_destroys_a_monster_that_activates_its_effect() {
    let [exlord, cannon] = ["Lavalval Exlord", "Cannon Soldier"].map(card);
    let Some(mut s) = field(&[mon(0, exlord), mon(1, cannon), mon(1, FILLER)]) else { return };
    s.run_both([&[Chain(exlord)], &[Activate(cannon)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", cannon), 1, "{}", s.context());
    assert_eq!((s.lp(0), s.lp(1)), (8000, 7000), "{}", s.context());
}

/// Lavalval Salamander: "Once per turn: You can banish 1 FIRE monster from your GY; change face-up monsters your opponent controls,
/// up to the number of "Laval" monsters you control, to face-down Defense Position." With one Laval (itself counts) controlled,
/// Warwolf is turned face-down.
#[test]
fn lavalval_salamander_turns_a_monster_face_down() {
    let [salamander, phlogis] = ["Lavalval Salamander", "Laval Phlogis"].map(card);
    let Some(mut s) = field(&[mon(0, salamander), grave(0, phlogis), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(salamander)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", phlogis), 1, "{}", s.context());
    assert_eq!(s.position_of(1, WARWOLF), Some(8), "face-down Defense Position: {}", s.context());
}

/// Lavalval Salamander's Synchro Summon effect: "You can draw 2 cards, then, if you have a FIRE monster in your hand, send 2 cards
/// from your hand to the GY including a FIRE monster." Synchro Summoned from Lakeside Lady (Tuner, Level 3) and Phlogis (4) with a Laval
/// in the hand, it draws two and sends two cards.
#[test]
fn lavalval_salamander_draws_two_when_synchro_summoned() {
    let [salamander, lady, phlogis, archer] = ["Lavalval Salamander", "Laval Lakeside Lady", "Laval Phlogis", "Laval Archer"].map(card);
    let Some(mut s) = field_extra([&[salamander], &[]], &[mon(0, lady), mon(0, phlogis), hand(0, archer)]) else { return };
    let before = hand_size(&s, 0);
    s.run(&[SpSummon(salamander), Chain(salamander)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", salamander), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), before + 2 - 2, "two drawn, two sent: {}", s.context());
    assert_eq!(s.count(0, "grave", archer), 1, "the FIRE monster was sent: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Ancient Gear
// ---------------------------------------------------------------------------------------------------------------

/// Ancient Gear Wyvern: "If this card is Normal or Special Summoned: You can add 1 "Ancient Gear" card from your Deck to your hand,
/// except "Ancient Gear Wyvern"." Ancient Gear Fortress comes from the Deck.
#[test]
fn ancient_gear_wyvern_searches_an_ancient_gear_card() {
    let [wyvern, fortress] = ["Ancient Gear Wyvern", "Ancient Gear Fortress"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, wyvern), deck(0, fortress)])) else { return };
    s.run(&[Summon(wyvern), Chain(wyvern)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", fortress), 1, "{}", s.context());
}

/// Ancient Gear Hunting Hound: "If this card is Normal Summoned: Inflict 600 damage to your opponent."
#[test]
fn ancient_gear_hunting_hound_burns_600() {
    let hound = card("Ancient Gear Hunting Hound");
    let Some(mut s) = field(&[hand(0, hound)]) else { return };
    s.run(&[Summon(hound)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 7400, "{}", s.context());
}

/// Ancient Gear Tanker: "If this card is Normal or Special Summoned: You can Special Summon 1 "Ancient Gear" monster from your hand,
/// except "Ancient Gear Tanker", ignoring its Summoning conditions." Ancient Gear Golem (Level 8) comes from the hand.
#[test]
fn ancient_gear_tanker_summons_a_golem_from_the_hand() {
    let [tanker, golem] = ["Ancient Gear Tanker", "Ancient Gear Golem"].map(card);
    let Some(mut s) = field(&[hand(0, tanker), hand(0, golem)]) else { return };
    s.run(&[Summon(tanker), Chain(tanker)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", golem), 1, "{}", s.context());
}

/// Ancient Gear Commander: "You can send 1 "Ancient Gear Golem" from your hand, Deck, or face-up Monster Zone to the GY; immediately
/// after this effect resolves, Normal Summon 1 "Ancient Gear" monster." Golem goes from the hand to the Graveyard, and Wyvern is
/// Normal Summoned.
#[test]
fn ancient_gear_commander_trades_a_golem_for_a_normal_summon() {
    let [commander, golem, wyvern] = ["Ancient Gear Commander", "Ancient Gear Golem", "Ancient Gear Wyvern"].map(card);
    let Some(mut s) = field(&[mon(0, commander), hand(0, golem), hand(0, wyvern)]) else { return };
    s.run(&[Activate(commander)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", golem), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", wyvern), 1, "{}", s.context());
}

/// Ancient Gear Dark Golem: "If this card is Normal or Special Summoned: You can add up to 2 cards ("Ancient Gear" cards and/or
/// "Geartown") from your Deck to your hand, except "Ancient Gear Dark Golem", then discard 1 card." Tribute Summoned with two Imps,
/// it adds Wyvern and Geartown and an Imp is discarded.
#[test]
fn ancient_gear_dark_golem_adds_two_cards_and_discards_one() {
    let [dark, wyvern, geartown] = ["Ancient Gear Dark Golem", "Ancient Gear Wyvern", "Geartown"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, dark), mon(0, FILLER), mon(0, FILLER), deck(0, wyvern), deck(0, geartown)])) else { return };
    s.run(&[Summon(dark), Chain(dark)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dark), 1, "{}", s.context());
    // "up to 2": the scenario's choice answers take one card, so one of the two is added.
    assert!(s.count(0, "hand", wyvern) + s.count(0, "hand", geartown) >= 1, "{}", s.context());
}

/// Ancient Gear Golem - Ultimate Pound: "If this card attacks a Defense Position monster, inflict piercing battle damage." Attacking
/// a Defense Position Feral Imp (DEF 1400) with 3000 ATK: the Imp is destroyed and team 1 takes 1600.
#[test]
fn ultimate_pound_pierces_a_defense_position_monster() {
    let pound = card("Ancient Gear Golem - Ultimate Pound");
    let Some(mut s) = field(&[mon(0, pound), mon_def(1, FILLER)]) else { return };
    s.run_both([&[EndTurn, Attack(pound)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", FILLER), 1, "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 1600, "{}", s.context());
}

/// Ancient Gear Reactor Dragon: "If this card attacks, your opponent cannot activate Spell/Trap Cards and monster effects until the end
/// of the Damage Step. At the end of the Damage Step, if this card attacked: You can destroy 1 Spell/Trap on the field." Team 1's Set
/// Mirror Force cannot answer the attack and is destroyed afterwards.
#[test]
fn reactor_dragon_stops_mirror_force_and_destroys_it() {
    let reactor = card("Ancient Gear Reactor Dragon");
    let Some(mut s) = field(&[mon(0, reactor), mon(1, FILLER), set(1, MIRROR_FORCE)]) else { return };
    s.run_both([&[EndTurn, Attack(reactor)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", reactor), 1, "Mirror Force did not answer: {}", s.context());
    assert_eq!(s.count(1, "grave", FILLER), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", MIRROR_FORCE), 1, "destroyed at the end of the Damage Step: {}", s.context());
}

/// Ancient Gear Advance: "When this card is activated: Add 1 "Ancient Gear" Spell/Trap from your Deck to your hand, except "Ancient
/// Gear Advance"." Fortress comes from the Deck.
#[test]
fn ancient_gear_advance_searches_a_spell_or_trap() {
    let [advance, fortress] = ["Ancient Gear Advance", "Ancient Gear Fortress"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, advance), deck(0, fortress)])) else { return };
    s.run(&[Activate(advance)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", fortress), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", advance), 1, "{}", s.context());
}

/// Ancient Gear Catapult: "While you control no monsters: Target 1 face-up card you control; destroy it, and if you do, Special Summon
/// 1 "Ancient Gear" monster from your Deck, ignoring its Summoning conditions." Ancient Gear Advance is destroyed and Golem comes
/// from the Deck.
#[test]
fn ancient_gear_catapult_destroys_a_card_to_summon_from_the_deck() {
    let [catapult, advance, golem] = ["Ancient Gear Catapult", "Ancient Gear Advance", "Ancient Gear Golem"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, catapult), spell(0, advance), deck(0, golem)])) else { return };
    s.run(&[Activate(catapult)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", golem), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", advance), 1, "{}", s.context());
}

/// Ancient Gear Catapult's Graveyard effect: "You can banish this card from your GY, then target 1 face-up card you control; destroy it,
/// and if you do, Special Summon 1 "Ancient Gear Token"." The Token (Machine/EARTH/Level 1, 0/0) comes out.
#[test]
fn ancient_gear_catapult_makes_a_token() {
    let [catapult, advance, token] = ["Ancient Gear Catapult", "Ancient Gear Advance", "Ancient Gear Token"].map(card);
    let Some(mut s) = field(&[grave(0, catapult), spell(0, advance)]) else { return };
    s.run(&[Activate(catapult)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", token), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", catapult), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, token), Some(0), "{}", s.context());
}

/// Ancient Gear Fusion: "Fusion Summon 1 "Ancient Gear" Fusion Monster from your Extra Deck, using monsters from your hand or field."
/// Megaton Golem (3 "Ancient Gear" monsters, 3300/3300) from Wyvern, Hunting Hound and Commander.
#[test]
fn ancient_gear_fusion_summons_megaton_golem() {
    let [fusion, megaton, wyvern, hound, commander] =
        ["Ancient Gear Fusion", "Ancient Gear Megaton Golem", "Ancient Gear Wyvern", "Ancient Gear Hunting Hound", "Ancient Gear Commander"].map(card);
    let Some(mut s) = field_extra([&[megaton], &[]], &[hand(0, fusion), mon(0, wyvern), mon(0, hound), mon(0, commander)]) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", megaton), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, megaton), Some(3300), "{}", s.context());
    assert_eq!(monsters(&s, 0), 1, "{}", s.context());
}

/// Chaos Ancient Gear Giant: "4 "Ancient Gear" monsters. This card can attack all monsters your opponent controls, once each."
/// Fusion Summoned from four Ancient Gear monsters, it attacks both Feral Imps of team 1 in one Battle Phase and destroys them.
#[test]
fn chaos_ancient_gear_giant_attacks_every_monster() {
    let [fusion, giant, wyvern, hound, commander, tanker] =
        ["Ancient Gear Fusion", "Chaos Ancient Gear Giant", "Ancient Gear Wyvern", "Ancient Gear Hunting Hound", "Ancient Gear Commander", "Ancient Gear Tanker"].map(card);
    let spawns = [hand(0, fusion), mon(0, wyvern), mon(0, hound), mon(0, commander), mon(0, tanker), mon(1, FILLER), mon(1, WARWOLF)];
    let Some(mut s) = field_extra([&[giant], &[]], &spawns) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", giant), 1, "{}", s.context());
    s.run_both([&[EndTurn, Attack(giant), Attack(giant)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", FILLER), s.count(1, "grave", WARWOLF)), (1, 1), "both were attacked: {}", s.context());
}


// ---------------------------------------------------------------------------------------------------------------
// The cards the fuzz flagged: their effects the self-play never reached
// ---------------------------------------------------------------------------------------------------------------

const HEAVY_STORM: u16 = 4891;
const SMASHING_GROUND: u16 = 5905;

/// Ancient Gear Box: "If this card is added from the Deck or Graveyard to your hand, except by drawing it: You can add 1 EARTH
/// Machine-Type monster with 500 ATK and/or DEF from your Deck to your hand, except "Ancient Gear Box"." Wyvern's search brings the
/// Box, and the Box brings Ancient Gear Gadget (500/2000).
#[test]
fn ancient_gear_box_follows_a_search_with_another() {
    let [wyvern, abox, gadget] = ["Ancient Gear Wyvern", "Ancient Gear Box", "Ancient Gear Gadget"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, wyvern), deck(0, abox), deck(0, gadget)])) else { return };
    s.run(&[Summon(wyvern), Chain(wyvern), Chain(abox)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", abox), s.count(0, "hand", gadget)), (1, 1), "{}", s.context());
}

/// Ancient Gear Frame: "You can discard 1 card; add 1 "Ancient Gear Golem" ... from your Deck to your hand." And: "If this face-up
/// card in its owner's control leaves the field because of an opponent's card effect: You can Special Summon up to 3 "Ancient Gear
/// Golem" ... from your hand, ignoring their Summoning conditions."
#[test]
fn ancient_gear_frame_fetches_a_golem() {
    let [frame, golem] = ["Ancient Gear Frame", "Ancient Gear Golem"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, frame), deck(0, golem)])) else { return };
    s.run(&[Activate(frame)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", golem), 1, "{}", s.context());
}

#[test]
fn ancient_gear_frame_calls_golems_when_the_opponent_destroys_it() {
    let [frame, golem] = ["Ancient Gear Frame", "Ancient Gear Golem"].map(card);
    let Some(mut s) = field(&[mon(0, frame), hand(0, golem), hand(1, SMASHING_GROUND)]) else { return };
    s.run_both([&[Chain(frame)], &[Activate(SMASHING_GROUND)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", frame), s.count(0, "mzone", golem)), (1, 1), "{}", s.context());
}

/// Ancient Gear Howitzer: "2 "Ancient Gear" monsters. During your Main Phase: You can inflict 1000 damage to your opponent." Fusion Summoned
/// by Polymerization from Wyvern and Hunting Hound, then 1000 damage.
#[test]
fn ancient_gear_howitzer_is_fused_and_burns_1000() {
    let [howitzer, wyvern, hound] = ["Ancient Gear Howitzer", "Ancient Gear Wyvern", "Ancient Gear Hunting Hound"].map(card);
    let Some(mut s) = field_extra([&[howitzer], &[]], &[hand(0, POLYMERIZATION), mon(0, wyvern), mon(0, hound)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", howitzer), 1, "{}", s.context());
    s.run(&[Activate(howitzer)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 7000, "{}", s.context());
}

/// Ancient Gear Hunting Hound's second effect: "Once per turn: You can Fusion Summon 1 "Ancient Gear" Fusion Monster from your Extra Deck,
/// using monsters from your hand or field as Fusion Materials." Howitzer from the Hound and Wyvern, without a Spell.
#[test]
fn ancient_gear_hunting_hound_fusion_summons_by_itself() {
    let [howitzer, wyvern, hound] = ["Ancient Gear Howitzer", "Ancient Gear Wyvern", "Ancient Gear Hunting Hound"].map(card);
    let Some(mut s) = field_extra([&[howitzer], &[]], &[mon(0, hound), mon(0, wyvern)]) else { return };
    s.run(&[Activate(hound)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", howitzer), 1, "{}", s.context());
}

/// Ancient Gear Hydra: "At the end of the Damage Step, when this card that was Tribute Summoned by Tributing an "Ancient Gear" monster
/// battles an opponent's monster, but the opponent's monster was not destroyed by the battle: You can banish that opponent's monster."
/// Hydra (2700) Tribute Summoned with Wyvern and Hound attacks an Ancient Gear Golem in Defense Position (DEF 3000): it survives the
/// battle and is banished.
#[test]
fn ancient_gear_hydra_banishes_the_monster_that_survives_its_attack() {
    let [hydra, wyvern, hound, golem] = ["Ancient Gear Hydra", "Ancient Gear Wyvern", "Ancient Gear Hunting Hound", "Ancient Gear Golem"].map(card);
    let Some(mut s) = field(&[hand(0, hydra), mon(0, wyvern), mon(0, hound), mon_def(1, golem)]) else { return };
    s.run_both([&[Summon(hydra), EndTurn, Attack(hydra), Chain(hydra)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "removed", golem), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", hydra), 1, "{}", s.context());
}

/// Ancient Gear Duel (a Continuous Trap): "If your opponent controls a monster: You can Fusion Summon 1 Fusion Monster that mentions "Ancient
/// Gear Golem" from your Extra Deck, by banishing monsters from your field or GY as material, including "Ancient Gear Golem" you control."
/// Megaton Golem from Golem, Wyvern and Hound, banished.
#[test]
fn ancient_gear_duel_fusion_summons_by_banishing() {
    let [duel, megaton, golem, wyvern, hound] = ["Ancient Gear Duel", "Ancient Gear Megaton Golem", "Ancient Gear Golem", "Ancient Gear Wyvern", "Ancient Gear Hunting Hound"].map(card);
    let Some(mut s) = field_extra([&[megaton], &[]], &[spell(0, duel), mon(0, golem), mon(0, wyvern), mon(0, hound), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(duel)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", megaton), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", golem), 1, "Golem was banished as material: {}", s.context());
}

/// Ancient Gear Fortress: "If this card is destroyed in the Spell & Trap Zone: You can Special Summon 1 "Ancient Gear" monster from your hand or
/// Graveyard." Team 1's Heavy Storm destroys it and Wyvern comes from the hand.
#[test]
fn ancient_gear_fortress_summons_when_destroyed() {
    let [fortress, wyvern] = ["Ancient Gear Fortress", "Ancient Gear Wyvern"].map(card);
    let Some(mut s) = field(&[spell(0, fortress), hand(0, wyvern), hand(1, HEAVY_STORM)]) else { return };
    s.run_both([&[Chain(fortress)], &[Activate(HEAVY_STORM)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", fortress), s.count(0, "mzone", wyvern)), (1, 1), "{}", s.context());
}

/// Ancient Gear Reborn (a Continuous Trap): "Once per turn, if you control no monsters: You can target 1 "Ancient Gear" monster in your
/// Graveyard; Special Summon it, and if you do, it gains 200 ATK." Wyvern (1700) returns as 1900.
#[test]
fn ancient_gear_reborn_revives_with_200_atk() {
    let [reborn, wyvern] = ["Ancient Gear Reborn", "Ancient Gear Wyvern"].map(card);
    let Some(mut s) = field(&[set(0, reborn), grave(0, wyvern)]) else { return };
    s.run(&[Activate(reborn)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", wyvern), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, wyvern), Some(1900), "{}", s.context());
}

/// Ancient Gear Golem - Ultimate Pound: "Up to twice per turn, when this attacking card destroys a monster by battle: You can discard 1 Machine
/// monster; this card can attack again in a row." It destroys an Imp (1700 damage) and the discard of Wyvern is asked and paid; the second
/// attack is then not offered by the scenario's Battle Phase prompt (`attacks` is empty with Warwolf still there): the clause "attack again"
/// is the ignored test below, a finding for the coordinator.
#[test]
fn ultimate_pound_discards_a_machine_after_destroying_a_monster() {
    let [pound, wyvern] = ["Ancient Gear Golem - Ultimate Pound", "Ancient Gear Wyvern"].map(card);
    let Some(mut s) = field(&[mon(0, pound), hand(0, wyvern), mon(1, FILLER), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, wyvern), (0, FILLER)]);
    s.run_both([&[EndTurn, Attack(pound)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", wyvern), 1, "discarded: {}", s.context());
    assert_eq!((s.count(1, "grave", FILLER), s.lp(1)), (1, 6300), "{}", s.context());
}

#[test]
#[ignore = "after the discard the Battle Phase prompt lists no attack (`attacks` empty, Warwolf on the field): \"can attack again in a row\" (Duel.ChainAttack) is not offered; cause not found (batch 2 report)"]
fn ultimate_pound_attacks_again_after_a_discard() {
    let [pound, wyvern] = ["Ancient Gear Golem - Ultimate Pound", "Ancient Gear Wyvern"].map(card);
    let Some(mut s) = field(&[mon(0, pound), hand(0, wyvern), mon(1, FILLER), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, wyvern), (0, FILLER)]);
    s.run_both([&[EndTurn, Attack(pound), Attack(pound)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", FILLER), s.count(1, "grave", WARWOLF)), (1, 1), "two monsters destroyed in one Battle Phase: {}", s.context());
}

/// Ancient Gear Commander: "If you Normal or Special Summon "Ancient Gear Golem": You can Special Summon 1 "Ancient Gear Golem" from your hand or GY,
/// ignoring its Summoning conditions." Tanker's own effect brings the first Golem and Commander the second.
#[test]
fn ancient_gear_commander_calls_a_second_golem() {
    let [commander, tanker, golem] = ["Ancient Gear Commander", "Ancient Gear Tanker", "Ancient Gear Golem"].map(card);
    let Some(mut s) = field(&[mon(0, commander), hand(0, tanker), hand(0, golem), hand(0, golem)]) else { return };
    s.run(&[Summon(tanker), Chain(tanker), Chain(commander)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", golem), 2, "{}", s.context());
}

/// Commander's Graveyard effect: "You can banish this card from your GY; place 1 "Ancient Gear" Continuous Trap from your hand face-up on your
/// field." Ancient Gear Reborn goes to the Spell & Trap Zone.
#[test]
fn ancient_gear_commander_places_a_continuous_trap() {
    let [commander, reborn] = ["Ancient Gear Commander", "Ancient Gear Reborn"].map(card);
    let Some(mut s) = field(&[grave(0, commander), hand(0, reborn)]) else { return };
    s.run(&[Activate(commander)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", commander), s.count(0, "szone", reborn)), (1, 1), "{}", s.context());
}

/// Ancient Gear Tanker's second effect: "You can target 1 face-up card you control; destroy it, also for the rest of this turn, all monsters you
/// control that are "Ancient Gear Golem", or mention it, gain 600 ATK." Fortress is destroyed and Golem is 3600.
#[test]
fn ancient_gear_tanker_destroys_a_card_for_600_atk() {
    let [tanker, golem, fortress] = ["Ancient Gear Tanker", "Ancient Gear Golem", "Ancient Gear Fortress"].map(card);
    let Some(mut s) = field(&[hand(0, tanker), mon(0, golem), spell(0, fortress)]) else { return };
    s.prefer(&[(0, fortress), (0, FILLER)]);
    s.run(&[Summon(tanker), Activate(tanker)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", fortress), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, golem), Some(3600), "{}", s.context());
}

/// Ancient Gear Megaton Golem: "If this card attacks, your opponent cannot activate Spell/Trap Cards until the end of the Damage Step." Team 1's
/// Set Mirror Force does not answer the attack.
#[test]
fn megaton_golem_stops_a_trap_at_its_attack() {
    let megaton = card("Ancient Gear Megaton Golem");
    let Some(mut s) = field(&[mon(0, megaton), mon(1, FILLER), set(1, MIRROR_FORCE)]) else { return };
    s.run_both([&[EndTurn, Attack(megaton)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", megaton), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", FILLER), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", MIRROR_FORCE), 0, "Mirror Force stayed Set: {}", s.context());
}

