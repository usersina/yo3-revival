//! Batch 50, group 1 (rows 7794-7894 of engine/added/cards.tsv: the printed cards that work with one of the game's archetypes
//! without being in it): 18 cards, chosen as the signature cards of their archetype (Sage, Master, Beacon of White, Deep-Eyes,
//! The Black Stone of Legend, Obliterate!!!, Obliterate!!! Blaze, King's Sarcophagus, Erebus, Priestess), a seeded 30% sample
//! (`random.Random(50)`: Majesty with Eyes of Blue, Cards of the Red Stone, Paladin of Dark Dragon, Tessera, Skilled Red
//! Magician) and the cards the per-card fuzz flagged: an effect never activated in the self-played duels (Beacon of White,
//! Deep-Eyes' Special Summon, Cards of the Red Stone, Meteor Black Comet Dragon's two effects, Obliterate!!!'s Quick Effect,
//! Canopic Protector's Quick Effect, Edea's two Summon triggers). Printed cards, anime off (`Scenario::start_field`); each
//! effect goes through the real core with both seats' client models checked after every step.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const BEWD: u16 = 4007; // Blue-Eyes White Dragon: Level 8 Dragon Normal Monster, 3000/2500
const JET: u16 = 10066; // Blue-Eyes Jet Dragon (a Blue-Eyes with another name)
const DMG: u16 = 4766; // Dark Magician Girl: an Effect Monster that sends and returns nothing by itself
const MAIDEN: u16 = 10588; // Maiden with Eyes of Blue: a Level 1 LIGHT Tuner
const RED_EYES: u16 = 4088; // Red-Eyes B. Dragon: Level 7 Normal Monster, 2400/2000
const HORUS4: u16 = 6098; // Horus the Black Flame Dragon LV4: 1600/1000
const HORUS6: u16 = 6099; // Horus the Black Flame Dragon LV6: a Level 6 Dragon, 2300/1600
const GIANT_SOLDIER: u16 = 4080; // Giant Soldier of Stone: 1300/2000, no effect
const LARVAS: u16 = 4161; // Larvas: a Normal Monster of 800 ATK / 1000 DEF
const DARK_HOLE: u16 = 4342;
const MST: u16 = 4909; // Mystical Space Typhoon
const BOOK_OF_MOON: u16 = 5432; // targets 1 face-up monster
const SMASHING_GROUND: u16 = 5905; // destroys the opponent's monster of the highest DEF
const POLYMERIZATION: u16 = 4837;
const MONSTER_REBORN: u16 = 4842;
const POT_OF_GREED: u16 = 4844;
const SKILLED_DARK_MAGICIAN: u16 = 5649; // can hold Spell Counters
const ARCHFIEND_SOLDIER: u16 = 5762;
const MOBIUS: u16 = 6114; // Mobius the Frost Monarch: Level 6, 2400/1000
const ZABORG: u16 = 5965; // Zaborg the Thunder Monarch: Level 5, one Tribute
const REVOLT: u16 = 10531; // The Monarchs Revolt: a "Monarch" Spell
const PANTHEISM: u16 = 12094; // Pantheism of the Monarchs: a "Monarch" Spell with another name
const HEAD: u16 = 4027; // Exodia the Forbidden One
const LEFT_ARM: u16 = 4026;
const RIGHT_ARM: u16 = 4025;
const LEFT_LEG: u16 = 4024;
const RIGHT_LEG: u16 = 4023;
const SPELL_COUNTER: &str = "1";

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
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

/// The Spell Counters on a team's monster.
fn counters(s: &Scenario, team: usize, cid: u16) -> u64 {
    s.monster(team, cid).and_then(|m| m["counters"][SPELL_COUNTER].as_u64()).unwrap_or(0)
}

// ---------------------------------------------------------------------------------------------------------------
// Blue-Eyes
// ---------------------------------------------------------------------------------------------------------------

/// Priestess with Eyes of Blue: "When a card or effect is activated that targets this card (Quick Effect): You can send 1 Effect
/// Monster you control to the GY, and if you do, add up to 2 "Blue-Eyes" monsters with different names from your Deck to your
/// hand." Team 1's Book of Moon targets her; she is the only Effect Monster, so she sends herself, and Blue-Eyes White Dragon and
/// Blue-Eyes Jet Dragon come to the hand.
#[test]
fn priestess_with_eyes_of_blue_answers_a_target_by_adding_two_blue_eyes() {
    let priestess = card("Priestess with Eyes of Blue");
    let Some(mut s) = field(&buried(&[mon(0, priestess), deck(0, BEWD), deck(0, JET), hand(1, BOOK_OF_MOON)])) else { return };
    s.prefer(&[(0, priestess), (0, BEWD), (0, JET)]);
    s.prefer_most(true);
    s.run_both([&[Chain(priestess)], &[Activate(BOOK_OF_MOON)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", priestess), s.count(0, "mzone", priestess)), (1, 0), "she sent herself: {}", s.context());
    assert_eq!((s.count(0, "hand", BEWD), s.count(0, "hand", JET)), (1, 1), "two Blue-Eyes with different names: {}", s.context());
    assert_eq!(s.count(1, "grave", BOOK_OF_MOON), 1, "{}", s.context());
}

/// Priestess with Eyes of Blue: "If this card is in your GY: You can target 1 "Blue-Eyes" monster you control; shuffle it into the
/// Deck, and if you do, Special Summon this card." Blue-Eyes White Dragon goes back to the Deck and she comes out.
#[test]
fn priestess_with_eyes_of_blue_swaps_a_blue_eyes_for_herself_from_the_graveyard() {
    let priestess = card("Priestess with Eyes of Blue");
    let Some(mut s) = field(&[grave(0, priestess), mon(0, BEWD)]) else { return };
    s.run(&[Activate(priestess)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", priestess), s.count(0, "mzone", BEWD)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "grave", BEWD), 0, "shuffled into the Deck, not sent to the Graveyard: {}", s.context());
}

/// Sage with Eyes of Blue: "When this card is Normal Summoned: You can add 1 Level 1 LIGHT Tuner from your Deck to your hand, except
/// "Sage with Eyes of Blue"." Normal Summoned, it adds Maiden with Eyes of Blue.
#[test]
fn sage_with_eyes_of_blue_searches_a_level_1_light_tuner_when_summoned() {
    let sage = card("Sage with Eyes of Blue");
    let Some(mut s) = field(&buried(&[hand(0, sage), deck(0, MAIDEN)])) else { return };
    s.run(&[Summon(sage), Chain(sage)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", sage), s.count(0, "hand", MAIDEN)), (1, 1), "{}", s.context());
}

/// Sage with Eyes of Blue: "You can discard this card, then target 1 Effect Monster you control; send it to the GY, and if you do,
/// Special Summon 1 "Blue-Eyes" monster from your Deck." Sage is discarded, Dark Magician Girl is sent and Blue-Eyes White Dragon
/// comes from the Deck.
#[test]
fn sage_with_eyes_of_blue_trades_an_effect_monster_for_a_blue_eyes() {
    let sage = card("Sage with Eyes of Blue");
    let Some(mut s) = field(&buried(&[hand(0, sage), mon(0, DMG), deck(0, BEWD)])) else { return };
    s.run(&[Activate(sage)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", sage), s.count(0, "grave", DMG)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "mzone", BEWD), 1, "{}", s.context());
}

/// Master with Eyes of Blue: "When this card is Normal Summoned: You can target 1 Level 1 LIGHT Tuner in your GY; add it to your
/// hand." Maiden with Eyes of Blue returns from the Graveyard.
#[test]
fn master_with_eyes_of_blue_returns_a_tuner_when_summoned() {
    let master = card("Master with Eyes of Blue");
    let Some(mut s) = field(&[hand(0, master), grave(0, MAIDEN)]) else { return };
    s.run(&[Summon(master), Chain(master)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", master), s.count(0, "hand", MAIDEN), s.count(0, "grave", MAIDEN)), (1, 1, 0), "{}", s.context());
}

/// Master with Eyes of Blue: "You can shuffle this card from your GY into the Deck, then target 1 Effect Monster you control; send it
/// to the GY, and if you do, Special Summon 1 "Blue-Eyes" monster from your GY, other than the sent monster." Master leaves the
/// Graveyard for the Deck, Dark Magician Girl is sent and Blue-Eyes White Dragon is revived.
#[test]
fn master_with_eyes_of_blue_shuffles_itself_to_revive_a_blue_eyes() {
    let master = card("Master with Eyes of Blue");
    let Some(mut s) = field(&[grave(0, master), grave(0, BEWD), mon(0, DMG)]) else { return };
    s.run(&[Activate(master)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", master), 0, "shuffled into the Deck: {}", s.context());
    assert_eq!((s.count(0, "grave", DMG), s.count(0, "mzone", BEWD), s.count(0, "grave", BEWD)), (1, 1, 0), "{}", s.context());
}

/// Beacon of White: "If you have 3 or more "Blue-Eyes" monsters in your GY: Target 1 of them; Special Summon it, but it has its
/// effects negated, also equip it with this card. ... Other monsters you control cannot attack, also if you have any number of
/// "Blue-Eyes" monster(s) in your GY, the equipped monster can attack up to that number of times during each Battle Phase."
/// Three Blue-Eyes White Dragons in the Graveyard: one is Summoned and equipped (two stay, so it attacks twice), and in turn 3 it
/// destroys both of team 1's Feral Imps in one Battle Phase while team 0's own Imp may not attack.
#[test]
fn beacon_of_white_revives_a_blue_eyes_that_attacks_once_per_blue_eyes_in_the_graveyard() {
    let beacon = card("Beacon of White");
    let Some(mut s) = field(&[hand(0, beacon), grave(0, BEWD), grave(0, BEWD), grave(0, BEWD), mon(0, FILLER), mon(1, FILLER), mon(1, FILLER)])
    else { return };
    s.run(&[Activate(beacon)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", BEWD), s.count(0, "grave", BEWD), s.count(0, "szone", beacon)), (1, 2, 1), "{}", s.context());
    s.run_both([&[EndTurn, Attack(BEWD), Attack(BEWD)], &[EndTurn]]).unwrap();
    clean(&s);
    assert!(s.count(1, "grave", FILLER) >= 2, "both Imps were attacked and destroyed: {}", s.context());
    assert_eq!(s.count(1, "mzone", FILLER), 0, "{}", s.context());
    let r = s.run(&[Attack(FILLER)]);
    assert!(r.is_err_and(|e| e.contains("can't attack")), "the other monsters can't attack: {}", s.context());
}

/// Beacon of White: "When this card leaves the field, banish the equipped monster." Team 1's Mystical Space Typhoon destroys the
/// Beacon: the Blue-Eyes White Dragon it brought back is banished.
#[test]
fn beacon_of_white_banishes_its_monster_when_it_leaves_the_field() {
    let beacon = card("Beacon of White");
    let Some(mut s) = field(&[hand(0, beacon), grave(0, BEWD), grave(0, BEWD), grave(0, BEWD), hand(1, MST)]) else { return };
    s.run_both([&[Activate(beacon), EndTurn], &[Activate(MST)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", beacon), s.count(0, "grave", beacon)), (0, 1), "{}", s.context());
    assert_eq!((s.count(0, "removed", BEWD), s.count(0, "mzone", BEWD), s.count(0, "grave", BEWD)), (1, 0, 2), "{}", s.context());
}

/// Deep-Eyes White Dragon: "When a face-up "Blue-Eyes" monster(s) you control is destroyed by battle or an opponent's card effect,
/// and you have a Dragon-Type monster in your Graveyard: You can Special Summon this card from your hand, and if you do, inflict
/// 600 damage to your opponent for each Dragon-Type monster with different names in your Graveyard. If this card is Normal or
/// Special Summoned: Target 1 Dragon-Type monster in your Graveyard; this card's ATK becomes equal to that monster's." Team 1's Dark
/// Hole destroys Blue-Eyes White Dragon: Deep-Eyes comes from the hand, team 1 takes 600 and Deep-Eyes has 3000 ATK.
#[test]
fn deep_eyes_white_dragon_comes_out_for_a_destroyed_blue_eyes_and_burns() {
    let deep = card("Deep-Eyes White Dragon");
    let Some(mut s) = field(&[hand(0, deep), mon(0, BEWD), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Chain(deep)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", BEWD), s.count(0, "mzone", deep)), (1, 1), "{}", s.context());
    assert_eq!(s.lp(1), 7400, "600 for the one Dragon name in the Graveyard: {}", s.context());
    assert_eq!(s.attack_of(0, deep), Some(3000), "its ATK became Blue-Eyes White Dragon's: {}", s.context());
}

/// Deep-Eyes White Dragon: "If this card on the field is destroyed by a card effect: Destroy all monsters your opponent controls."
/// Team 1's Smashing Ground destroys it (the only monster team 0 has) and Warwolf is destroyed with it.
#[test]
fn deep_eyes_white_dragon_destroys_the_opponents_monsters_when_destroyed_by_an_effect() {
    let deep = card("Deep-Eyes White Dragon");
    let Some(mut s) = field(&[mon(0, deep), mon(1, WARWOLF), hand(1, SMASHING_GROUND)]) else { return };
    s.run_both([&[EndTurn], &[Activate(SMASHING_GROUND)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", deep), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "destroyed by Deep-Eyes' effect: {}", s.context());
}

/// Majesty with Eyes of Blue: "Send 1 "Blue-Eyes" monster from your hand or Deck to the GY, then target 1 face-up monster on the
/// field; it cannot attack while it is face-up on the field." Blue-Eyes White Dragon is sent from the hand and Warwolf may not
/// attack in team 1's turn (without Majesty, the same Warwolf destroys the Imp).
#[test]
fn majesty_with_eyes_of_blue_stops_a_monster_from_attacking() {
    let majesty = card("Majesty with Eyes of Blue");
    let Some(mut s) = field(&[mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!(s.count(0, "grave", FILLER), 1, "the control: Warwolf attacks and destroys the Imp: {}", s.context());

    let Some(mut s) = field(&[hand(0, majesty), hand(0, BEWD), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF)]);
    let r = s.run_both([&[Activate(majesty), EndTurn], &[Attack(WARWOLF)]]);
    assert!(r.is_err(), "Warwolf can't attack: {}", s.context());
    clean(&s);
    assert_eq!((s.count(0, "grave", majesty), s.count(0, "grave", BEWD)), (1, 1), "{}", s.context());
    assert_eq!((s.count(0, "mzone", FILLER), s.count(0, "grave", FILLER)), (1, 0), "the Imp was not attacked: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Red-Eyes
// ---------------------------------------------------------------------------------------------------------------

/// The Black Stone of Legend: "You can Tribute this card; Special Summon 1 Level 7 or lower "Red-Eyes" monster from your Deck."
#[test]
fn the_black_stone_of_legend_is_tributed_for_a_red_eyes_from_the_deck() {
    let stone = card("The Black Stone of Legend");
    let Some(mut s) = field(&buried(&[mon(0, stone), deck(0, RED_EYES)])) else { return };
    s.run(&[Activate(stone)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", stone), s.count(0, "mzone", RED_EYES)), (1, 1), "{}", s.context());
}

/// The Black Stone of Legend: "If this card is in your GY: You can target 1 Level 7 or lower "Red-Eyes" monster in your GY; shuffle
/// it into the Deck, and if you do, add this card to your hand."
#[test]
fn the_black_stone_of_legend_trades_a_red_eyes_in_the_graveyard_for_itself() {
    let stone = card("The Black Stone of Legend");
    let Some(mut s) = field(&[grave(0, stone), grave(0, RED_EYES)]) else { return };
    s.run(&[Activate(stone)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", stone), s.count(0, "grave", stone)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "grave", RED_EYES), 0, "shuffled into the Deck: {}", s.context());
}

/// Cards of the Red Stone: "Send 1 Level 7 "Red-Eyes" monster from your hand to the GY; draw 2 cards, then you can send 1 Level 7
/// "Red-Eyes" monster from your Deck to the GY." Red-Eyes B. Dragon is sent as the cost, the next two cards of the Deck (two more
/// Red-Eyes B. Dragons) are drawn and the third is sent from the Deck.
#[test]
fn cards_of_the_red_stone_draws_two_and_sends_a_level_7_red_eyes_from_the_deck() {
    let stone = card("Cards of the Red Stone");
    let Some(mut s) = field(&buried(&[hand(0, stone), hand(0, RED_EYES), deck(0, RED_EYES), deck(0, RED_EYES), deck(0, RED_EYES)])) else { return };
    s.run(&[Activate(stone)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", RED_EYES), 2, "the two cards drawn: {}", s.context());
    assert_eq!((s.count(0, "grave", stone), s.count(0, "grave", RED_EYES)), (1, 2), "the cost and the one sent from the Deck: {}", s.context());
}

/// Paladin of Dark Dragon: "At the start of the Damage Step, if this card attacks a Defense Position monster: Destroy that
/// monster." Paladin (1900) attacks Giant Soldier of Stone in Defense (2000 DEF, which would beat it): the Soldier is destroyed
/// and team 0 takes no damage.
#[test]
fn paladin_of_dark_dragon_destroys_a_defense_position_monster_it_attacks() {
    let paladin = card("Paladin of Dark Dragon");
    let Some(mut s) = field(&[mon(0, paladin), def(1, GIANT_SOLDIER)]) else { return };
    s.run_both([&[EndTurn, Attack(paladin)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", GIANT_SOLDIER), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", paladin), s.lp(0)), (1, 8000), "{}", s.context());
}

/// Paladin of Dark Dragon: "You can Tribute this card; Special Summon 1 "Red-Eyes" monster from your hand or Deck." Red-Eyes B.
/// Dragon comes from the hand.
#[test]
fn paladin_of_dark_dragon_is_tributed_for_a_red_eyes_from_the_hand() {
    let paladin = card("Paladin of Dark Dragon");
    let Some(mut s) = field(&[mon(0, paladin), hand(0, RED_EYES)]) else { return };
    s.run(&[Activate(paladin)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", paladin), s.count(0, "mzone", RED_EYES), s.count(0, "hand", RED_EYES)), (1, 1, 0), "{}", s.context());
}

/// Meteor Black Comet Dragon: "1 Level 7 "Red-Eyes" monster + 1 Level 6 Dragon monster. If this card is Fusion Summoned: You can send
/// 1 "Red-Eyes" monster from your hand or Deck to the GY, and if you do, inflict damage to your opponent equal to half the original
/// ATK of that monster." Polymerization with Red-Eyes B. Dragon and Horus LV6; a second Red-Eyes B. Dragon in the hand is sent and
/// team 1 takes 1200.
#[test]
fn meteor_black_comet_dragon_burns_half_the_attack_of_the_red_eyes_it_sends() {
    let meteor = card("Meteor Black Comet Dragon");
    let Some(mut s) = field_extra(&[meteor], &[hand(0, POLYMERIZATION), hand(0, RED_EYES), hand(0, RED_EYES), hand(0, HORUS6)]) else { return };
    s.run(&[Activate(POLYMERIZATION), Chain(meteor)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", meteor), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", RED_EYES), 2, "a material and the one sent: {}", s.context());
    assert_eq!(s.lp(1), 6800, "half of 2400: {}", s.context());
}

/// Meteor Black Comet Dragon: "If this card is sent from the Monster Zone to the GY: You can target 1 Normal Monster in your GY;
/// Special Summon it." Team 1's Dark Hole destroys it and Red-Eyes B. Dragon in the Graveyard is Summoned.
#[test]
fn meteor_black_comet_dragon_revives_a_normal_monster_when_it_is_destroyed() {
    let meteor = card("Meteor Black Comet Dragon");
    let Some(mut s) = field(&[mon(0, meteor), grave(0, RED_EYES), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Chain(meteor)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", meteor), s.count(0, "mzone", RED_EYES), s.count(0, "grave", RED_EYES)), (1, 1, 0), "{}", s.context());
}

/// Skilled Red Magician: "Each time a Spell Card is activated, place 1 Spell Counter on this card when that Spell Card resolves (max.
/// 3). You can Tribute this card with 3 Spell Counters on it; Special Summon 1 "Archfiend" monster from your hand, Deck, or GY."
/// Three Pot of Greed give three counters; the Tribute brings Archfiend Soldier from the hand.
#[test]
fn skilled_red_magician_collects_three_spell_counters_and_calls_an_archfiend() {
    let skilled = card("Skilled Red Magician");
    let Some(mut s) = field(&[mon(0, skilled), hand(0, POT_OF_GREED), hand(0, POT_OF_GREED), hand(0, POT_OF_GREED), hand(0, ARCHFIEND_SOLDIER)])
    else { return };
    s.run(&[Activate(POT_OF_GREED), Activate(POT_OF_GREED)]).unwrap();
    assert_eq!(counters(&s, 0, skilled), 2, "{}", s.context());
    s.run(&[Activate(POT_OF_GREED)]).unwrap();
    assert_eq!(counters(&s, 0, skilled), 3, "{}", s.context());
    s.run(&[Activate(skilled)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", skilled), s.count(0, "mzone", ARCHFIEND_SOLDIER)), (1, 1), "{}", s.context());
}

/// Skilled Red Magician: "You can banish this card from your GY, then target 1 card you control that you can place a Spell Counter
/// on; place 1 Spell Counter on it." Skilled Dark Magician gets the counter.
#[test]
fn skilled_red_magician_banishes_itself_to_place_a_spell_counter() {
    let skilled = card("Skilled Red Magician");
    let Some(mut s) = field(&[grave(0, skilled), mon(0, SKILLED_DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(skilled)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", skilled), 1, "{}", s.context());
    assert_eq!(counters(&s, 0, SKILLED_DARK_MAGICIAN), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Exodia
// ---------------------------------------------------------------------------------------------------------------

/// Obliterate!!!: "You can target 1 monster on the field; send 1 "Forbidden One" monster or "Exodia" card from your hand or Deck to
/// the Graveyard, and if you do, return that target to the hand." (Its Quick Effect, with the card face-up.) Exodia the Forbidden
/// One is sent from the hand and team 1's Warwolf returns to its hand.
#[test]
fn obliterate_sends_an_exodia_card_to_return_a_monster_to_the_hand() {
    let obliterate = card("Obliterate!!!");
    let Some(mut s) = field(&[up(0, obliterate), hand(0, HEAD), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF)]);
    s.run(&[Activate(obliterate)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", HEAD), 1, "{}", s.context());
    assert_eq!((s.count(1, "hand", WARWOLF), s.count(1, "mzone", WARWOLF)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "szone", obliterate), 1, "the Quick Effect leaves the card on the field: {}", s.context());
}

/// Obliterate!!!: "If this card is sent from the Spell & Trap Zone to the Graveyard: You can target 1 "Forbidden One" monster or
/// "Exodia" card in your Graveyard; add it to your hand." Team 1's Mystical Space Typhoon destroys it and Exodia the Forbidden One
/// returns from the Graveyard.
#[test]
fn obliterate_adds_an_exodia_card_from_the_graveyard_when_it_leaves_the_field() {
    let obliterate = card("Obliterate!!!");
    let Some(mut s) = field(&[up(0, obliterate), grave(0, HEAD), hand(1, MST)]) else { return };
    s.run_both([&[Chain(obliterate)], &[Activate(MST)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", obliterate), 1, "{}", s.context());
    assert_eq!((s.count(0, "hand", HEAD), s.count(0, "grave", HEAD)), (1, 0), "{}", s.context());
}

/// Obliterate!!! Blaze: "One Level 10 or higher monster on the field with "Exodia" in its original name gains these effects. You can
/// pay half your LP; destroy as many cards in the Spell & Trap Zones as possible, then equip 5 "Forbidden One" monsters from your
/// hand and/or Deck to this card as Equip Spells that each give it 2000 ATK, also you cannot activate other cards' effects for the
/// rest of this turn. If this card attacks a Defense Position monster, inflict piercing battle damage to your opponent." Exodia,
/// the Legendary Defender (Level 10) gets them: half of 20000 LP is paid, team 1's Set card is destroyed, the five Forbidden
/// Ones (two in the Deck) are equipped for +10000 ATK, and in turn 3 it attacks Giant Soldier of Stone in Defense: 10000 - 2000
/// goes through to team 1.
#[test]
fn obliterate_blaze_pays_half_the_lp_to_equip_five_forbidden_ones_and_pierces() {
    let [blaze, defender] = ["Obliterate!!! Blaze", "Exodia, the Legendary Defender"].map(card);
    let spawns = buried(&[mon(0, defender), hand(0, blaze), hand(0, HEAD), hand(0, LEFT_ARM), hand(0, RIGHT_ARM), deck(0, LEFT_LEG), deck(0, RIGHT_LEG),
        Spawn { team: 1, place: SpellSet, cid: MST }, def(1, GIANT_SOLDIER)]);
    let Some(mut s) = duel(20000, [&[], &[]], &spawns) else { return };
    s.run(&[Activate(blaze), Activate(defender)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 10000, "half of the LP paid: {}", s.context());
    assert_eq!(s.count(1, "grave", MST), 1, "the Spell & Trap Zones were cleared: {}", s.context());
    for forbidden in [HEAD, LEFT_ARM, RIGHT_ARM, LEFT_LEG, RIGHT_LEG] {
        assert_eq!(s.count(0, "szone", forbidden), 1, "{forbidden} equipped: {}", s.context());
    }
    assert_eq!(s.attack_of(0, defender), Some(10000), "5 x 2000: {}", s.context());
    s.run_both([&[EndTurn, Attack(defender)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", GIANT_SOLDIER), 1, "{}", s.context());
    assert_eq!(s.lp(1), 12000, "piercing damage: 10000 ATK - 2000 DEF: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Horus
// ---------------------------------------------------------------------------------------------------------------

/// King's Sarcophagus: "You can send 1 card from your hand to the GY; send 1 "Horus" monster from your Deck to the GY."
#[test]
fn kings_sarcophagus_sends_a_card_to_send_a_horus_from_the_deck() {
    let sarcophagus = card("King's Sarcophagus");
    let Some(mut s) = field(&buried(&[up(0, sarcophagus), deck(0, HORUS4)])) else { return };
    let imps = s.count(0, "grave", FILLER);
    s.run(&[Activate(sarcophagus)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", HORUS4), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), imps + 1, "the hand card sent as the cost: {}", s.context());
}

/// King's Sarcophagus: ""Horus" monsters you control cannot be destroyed by card effects that do not target them." Team 1's Dark Hole
/// destroys its own Warwolf but not Horus LV4.
#[test]
fn kings_sarcophagus_protects_horus_from_an_effect_that_does_not_target() {
    let sarcophagus = card("King's Sarcophagus");
    let Some(mut s) = field(&[up(0, sarcophagus), mon(0, HORUS4), mon(1, WARWOLF), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", HORUS4), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
}

/// King's Sarcophagus: "Once per turn, at the start of the Damage Step, if your "Horus" monster battles an opponent's monster: You can
/// send that opponent's monster to the GY." Horus LV4 (1600) attacks Giant Soldier of Stone in Defense (2000 DEF, which it could not
/// destroy): the Soldier is sent to the Graveyard at the start of the Damage Step.
#[test]
fn kings_sarcophagus_sends_the_monster_a_horus_battles_to_the_graveyard() {
    let sarcophagus = card("King's Sarcophagus");
    let Some(mut s) = field(&[up(0, sarcophagus), mon(0, HORUS4), def(1, GIANT_SOLDIER)]) else { return };
    s.run_both([&[EndTurn, Attack(HORUS4), Chain(sarcophagus)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", GIANT_SOLDIER), 1, "{}", s.context());
    assert_eq!(s.lp(0), 8000, "{}", s.context());
}

/// Canopic Protector: "Once per Chain, when your opponent activates a card or effect: You can Special Summon 1 "Horus" monster from
/// your hand or GY." Team 1's Dark Hole is answered with Horus LV4 from the hand (Dark Hole then destroys it).
#[test]
fn canopic_protector_answers_an_activation_with_a_horus_monster() {
    let canopic = card("Canopic Protector");
    let Some(mut s) = field(&[up(0, canopic), hand(0, HORUS4), mon(1, WARWOLF), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Chain(canopic)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", HORUS4), 0, "{}", s.context());
    assert_eq!(s.count(0, "grave", HORUS4), 1, "Summoned in answer, then destroyed by Dark Hole: {}", s.context());
}

/// Canopic Protector: "If this card is sent from the hand or field to the GY: You can Set this card, but banish it when it leaves the
/// field." Team 1's Mystical Space Typhoon destroys it and it is Set again.
#[test]
fn canopic_protector_sets_itself_again_when_it_is_sent_to_the_graveyard() {
    let canopic = card("Canopic Protector");
    let Some(mut s) = field(&[up(0, canopic), hand(1, MST)]) else { return };
    s.run_both([&[Chain(canopic)], &[Activate(MST)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", canopic), s.count(0, "grave", canopic)), (1, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Monarch
// ---------------------------------------------------------------------------------------------------------------

/// Erebus the Underworld Monarch: "You can Tribute Summon this card by Tributing 1 Tribute Summoned monster. If this card is Tribute
/// Summoned: You can send 2 "Monarch" Spell/Trap Cards with different names from your hand and/or Deck to the Graveyard, and if you
/// do, shuffle 1 card from your opponent's hand (at random), Graveyard, or their side of the field into the Deck." Mobius is
/// Tribute Summoned in turn 1; in turn 3 Erebus Tributes it, two Monarch Spells go to the Graveyard and team 1's Warwolf is
/// shuffled away.
#[test]
fn erebus_the_underworld_monarch_tributes_a_tribute_summoned_monster_and_shuffles_a_card_away() {
    let erebus = card("Erebus the Underworld Monarch");
    let Some(mut s) = field(&[hand(0, MOBIUS), hand(0, erebus), mon(0, FILLER), mon(0, FILLER), hand(0, REVOLT), hand(0, PANTHEISM), mon(1, WARWOLF)])
    else { return };
    s.choose_options(&[0, 1]); // an earlier choice (the Summon's) takes the first; the second picks the opponent's side of the field
    s.run_both([&[Summon(MOBIUS), EndTurn, Summon(erebus), Chain(erebus)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", erebus), s.count(0, "grave", MOBIUS)), (1, 1), "Mobius was the Tribute: {}", s.context());
    assert_eq!((s.count(0, "grave", REVOLT), s.count(0, "grave", PANTHEISM)), (1, 1), "{}", s.context());
    assert_eq!((s.count(1, "mzone", WARWOLF), s.count(1, "grave", WARWOLF)), (0, 0), "shuffled into the Deck: {}", s.context());
}

/// Erebus the Underworld Monarch: "Once per turn, during either player's Main Phase, if this card is in your Graveyard: You can discard
/// 1 "Monarch" Spell/Trap Card, then target 1 monster in your Graveyard with 2400 or more ATK and 1000 DEF; add it to your hand."
/// The Monarchs Revolt is discarded and Mobius returns from the Graveyard.
#[test]
fn erebus_the_underworld_monarch_recovers_a_2400_attack_monster_from_the_graveyard() {
    let erebus = card("Erebus the Underworld Monarch");
    let Some(mut s) = field(&[grave(0, erebus), grave(0, MOBIUS), hand(0, REVOLT)]) else { return };
    s.run(&[Activate(erebus)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", MOBIUS), s.count(0, "grave", MOBIUS)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "grave", REVOLT), s.count(0, "grave", erebus)), (1, 1), "{}", s.context());
}

/// Edea the Heavenly Squire: "If this card is Normal or Special Summoned: You can Special Summon 1 monster with 800 ATK/1000 DEF from
/// your Deck in Defense Position, except "Edea the Heavenly Squire"." Normal Summoned, it brings Larvas from the Deck in Defense.
#[test]
fn edea_the_heavenly_squire_summons_an_800_1000_monster_from_the_deck_when_normal_summoned() {
    let edea = card("Edea the Heavenly Squire");
    let Some(mut s) = field(&buried(&[hand(0, edea), deck(0, LARVAS)])) else { return };
    s.run(&[Summon(edea), Chain(edea)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", edea), s.count(0, "mzone", LARVAS)), (1, 1), "{}", s.context());
    assert_eq!(s.position_of(0, LARVAS), Some(4), "in Defense Position: {}", s.context());
}

/// Edea the Heavenly Squire: the same effect when it is Special Summoned. Monster Reborn revives it from the Graveyard and Larvas
/// comes from the Deck.
#[test]
fn edea_the_heavenly_squire_summons_an_800_1000_monster_from_the_deck_when_special_summoned() {
    let edea = card("Edea the Heavenly Squire");
    let Some(mut s) = field(&buried(&[hand(0, MONSTER_REBORN), grave(0, edea), deck(0, LARVAS)])) else { return };
    s.run(&[Activate(MONSTER_REBORN), Chain(edea)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", edea), s.count(0, "mzone", LARVAS)), (1, 1), "{}", s.context());
}

/// Edea the Heavenly Squire: "If this card is sent to the GY: You can target 1 of your banished "Monarch" Spells/Traps; add it to
/// your hand." Team 1's Dark Hole destroys it and The Monarchs Revolt returns from banishment.
#[test]
fn edea_the_heavenly_squire_returns_a_banished_monarch_spell_when_sent_to_the_graveyard() {
    let edea = card("Edea the Heavenly Squire");
    let Some(mut s) = field(&[mon(0, edea), banished(0, REVOLT), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Chain(edea)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", REVOLT), s.count(0, "removed", REVOLT)), (1, 0), "{}", s.context());
}

/// Tessera the Primal Squire: "You can reveal 1 "Monarch" Spell/Trap in your hand; Special Summon this card from your hand."
#[test]
fn tessera_the_primal_squire_is_summoned_by_revealing_a_monarch_spell() {
    let tessera = card("Tessera the Primal Squire");
    let Some(mut s) = field(&[hand(0, tessera), hand(0, REVOLT)]) else { return };
    s.run(&[Activate(tessera)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", tessera), s.count(0, "hand", REVOLT)), (1, 1), "the Spell was only revealed: {}", s.context());
}

/// Tessera the Primal Squire: "During your Main Phase, you can: Immediately after this effect resolves, Tribute Summon 1 monster."
/// After the turn's Normal Summon (a Feral Imp), Tessera's effect Tribute Summons Zaborg (Level 5, one Tribute) as well.
#[test]
fn tessera_the_primal_squire_gives_an_extra_tribute_summon() {
    let tessera = card("Tessera the Primal Squire");
    let Some(mut s) = field(&[mon(0, tessera), hand(0, FILLER), hand(0, ZABORG)]) else { return };
    s.run(&[Summon(FILLER), Activate(tessera)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ZABORG), 1, "Tribute Summoned after the Normal Summon: {}", s.context());
    assert_eq!(s.count(0, "mzone", tessera) + s.count(0, "mzone", FILLER) + s.count(0, "grave", tessera) + s.count(0, "grave", FILLER), 2,
        "one of the two was the Tribute: {}", s.context());
}

/// Tessera the Primal Squire: "If this card is sent to the GY: You can Special Summon 1 monster with 800 ATK/1000 DEF from your Deck."
/// Team 1's Dark Hole destroys it and Larvas comes from the Deck.
#[test]
fn tessera_the_primal_squire_summons_an_800_1000_monster_when_sent_to_the_graveyard() {
    let tessera = card("Tessera the Primal Squire");
    let Some(mut s) = field(&buried(&[mon(0, tessera), deck(0, LARVAS), hand(1, DARK_HOLE)])) else { return };
    s.run_both([&[Chain(tessera)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", tessera), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", LARVAS), 1, "{}", s.context());
}
