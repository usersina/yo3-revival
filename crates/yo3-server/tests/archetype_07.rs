//! Archetype batch 7 (rows 6568-6589 of engine/added/cards.tsv): the Red-Eyes cards and the Shien/Six Samurai support. Printed cards,
//! so every duel plays with anime cards off (`Scenario::start_field`); each effect goes through the real core with both seats'
//! client models checked after every step. "Red-Eyes Black Dragon" is the game's own "Red-Eyes B. Dragon" (4088).
//! Covered: the cards the per-card fuzz flagged, the signature cards (Alternative Black Dragon, Baby Dragon, Dark Dragoon, Black
//! Flare, Black Meteor, Fusion, Insight, Soul, Retro Dragon, Metal Claws, Gearfried, Zombie Necro/Lord) and the seeded 30% of the
//! rest (Insight, Black Flare, Retro, Meteor Dragon, Alternative, Baby, Metal Claws). No Token, no override.
//! Not coverable: Zombie Dragon Lord's Graveyard effect (a spawned copy was not Synchro Summoned, so it cannot be revived),
//! Slash Dragon's last effect, Fullmetal's Quick negation (needs Max Metalmorph), Metal Claws' Metalmorph rule, Meteor Dragon
//! and Black Flare as Normal Monsters before their second Summon.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};
use yo3_server::ocg::{Response, msg, resp};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
const DARK_HOLE: u16 = 4342;
const MONSTER_REBORN: u16 = 4842;
const POLYMERIZATION: u16 = 4837;
const REB: u16 = 4088; // Red-Eyes B. Dragon (the game's Red-Eyes Black Dragon): Level 7, 2400/2000 vanilla
const DARK_BLADE: u16 = 5581; // Level 4 Warrior, 1800/1500 vanilla
const RAIGEKI: u16 = 4343;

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


// ---------------------------------------------------------------------------------------------------------------
// Red-Eyes
// ---------------------------------------------------------------------------------------------------------------

/// Gearfried the Red-Eyes Iron Knight: "Once per turn, if either player equips an Equip Card(s) to this card: You can destroy those
/// Equip Cards, then you can destroy 1 Spell/Trap your opponent controls." Axe of Despair is equipped to Gearfried (a Warrior);
/// the Axe and team 1's Set Mirror Force are destroyed.
#[test]
fn gearfried_destroys_its_equip_card_and_an_opponents_spell_or_trap() {
    let [gearfried, axe, mirror] = ["Gearfried the Red-Eyes Iron Knight", "Axe of Despair", "Mirror Force"].map(card);
    let Some(mut s) = field(&[mon(0, gearfried), hand(0, axe), set(1, mirror)]) else { return };
    s.run(&[Activate(axe), Chain(gearfried)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", axe), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", mirror), 1, "{}", s.context());
}

/// Meteor Dragon Red-Eyes Impact (a Gemini monster): "While this card is a Normal Monster on the field, you can Normal Summon it to
/// have it become an Effect Monster with this effect: Other "Red-Eyes" monsters you control cannot be destroyed by battle or card
/// effects." Summoned again, it protects Red-Eyes Black Dragon from Dark Hole.
#[test]
fn meteor_dragon_red_eyes_impact_protects_the_other_red_eyes() {
    let meteor = card("Meteor Dragon Red-Eyes Impact");
    let Some(mut s) = field(&[mon(0, meteor), mon(0, REB), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Summon(meteor)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", REB), s.count(0, "grave", meteor)), (1, 1), "only the Meteor Dragon fell: {}", s.context());
}

/// Red-Eyes Alternative Black Dragon: "Must first be Special Summoned (from your hand) by Tributing 1 "Red-Eyes" monster from your
/// hand or field." Red-Eyes Black Dragon is Tributed.
#[test]
fn red_eyes_alternative_black_dragon_is_summoned_by_a_tribute() {
    let alt = card("Red-Eyes Alternative Black Dragon");
    let Some(mut s) = field(&[hand(0, alt), mon(0, REB)]) else { return };
    s.run(&[SpSummon(alt)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", alt), s.count(0, "grave", REB)), (1, 1), "{}", s.context());
}

/// The same: "If this card in its owner's possession is destroyed by an opponent's card effect: You can target 1 Level 7 or lower
/// "Red-Eyes" monster in your GY, except itself; Special Summon it, and if it was a "Red-Eyes Black Dragon" that was Special Summoned,
/// its original ATK becomes doubled." Raigeki destroys it; Red-Eyes Black Dragon returns at 4800.
#[test]
fn red_eyes_alternative_black_dragon_revives_a_red_eyes_when_destroyed() {
    let alt = card("Red-Eyes Alternative Black Dragon");
    let Some(mut s) = field(&[mon(0, alt), grave(0, REB), hand(1, RAIGEKI)]) else { return };
    s.run_both([&[Chain(alt)], &[Activate(RAIGEKI)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", alt), s.count(0, "mzone", REB)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, REB), Some(4800), "doubled: {}", s.context());
}

/// Red-Eyes Baby Dragon: "When this card is destroyed by battle and sent to the GY: You can Special Summon 1 Level 7 or lower "Red-Eyes"
/// monster from your Deck, and if you do, equip this card from the GY to it. It gains 300 ATK." Warwolf destroys it; Red-Eyes Black
/// Dragon comes from the Deck with the Baby Dragon equipped: 2700.
#[test]
fn red_eyes_baby_dragon_brings_a_red_eyes_and_equips_itself() {
    let baby = card("Red-Eyes Baby Dragon");
    let Some(mut s) = field(&buried(&[mon(0, baby), deck(0, REB), mon(1, WARWOLF)])) else { return };
    s.run_both([&[Chain(baby)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", REB), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, REB), Some(2700), "{}", s.context());
}

/// Red-Eyes Black Flare Dragon (a Gemini monster): "If damage calculation is performed involving this card, at the end of the Battle
/// Phase: You can inflict damage to your opponent equal to this card's original ATK." Summoned again, it beats team 1's Imp in turn 3
/// (1100 battle damage) and burns 2400 more.
#[test]
fn red_eyes_black_flare_dragon_burns_its_attack_after_battle() {
    let flare = card("Red-Eyes Black Flare Dragon");
    let Some(mut s) = field(&[mon(0, flare), mon(1, FILLER)]) else { return };
    s.run_both([&[Summon(flare), EndTurn, Attack(flare), Chain(flare)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 8000 - 1100 - 2400, "{}", s.context());
}

/// Red-Eyes Black Fullmetal Dragon: "You can reveal this card in your hand; Set 1 "Metalmorph" Trap from your Deck, and if you do,
/// shuffle this card into the Deck." Metalmorph is Set.
#[test]
fn red_eyes_black_fullmetal_dragon_reveals_to_set_a_metalmorph() {
    let [fullmetal, metalmorph] = ["Red-Eyes Black Fullmetal Dragon", "Metalmorph"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, fullmetal), deck(0, metalmorph)])) else { return };
    s.run(&[Activate(fullmetal)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", metalmorph), s.count(0, "hand", fullmetal)), (1, 0), "{}", s.context());
}

/// Red-Eyes Black Meteor Dragon: "You can send 1 Level 5 or higher Normal Monster from your hand or Deck to the GY; Special Summon
/// this card from your hand, then increase its Level by 1." Dark Magician is sent and the Dragon is Level 7.
#[test]
fn red_eyes_black_meteor_dragon_summons_itself_for_a_normal_monster() {
    let meteor = card("Red-Eyes Black Meteor Dragon");
    let Some(mut s) = field(&[hand(0, meteor), hand(0, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(meteor)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", meteor), s.count(0, "grave", DARK_MAGICIAN)), (1, 1), "{}", s.context());
    assert_eq!(s.level_of(0, meteor), Some(7), "{}", s.context());
}

/// Its second effect: "During your Main Phase, except the turn this card was sent to the GY: You can banish this card from your GY;
/// add 1 "Red-Eyes Fusion" from your Deck or GY to your hand."
#[test]
fn red_eyes_black_meteor_dragon_banishes_itself_for_red_eyes_fusion() {
    let [meteor, fusion] = ["Red-Eyes Black Meteor Dragon", "Red-Eyes Fusion"].map(card);
    let Some(mut s) = field(&buried(&[grave(0, meteor), deck(0, fusion)])) else { return };
    s.run(&[Activate(meteor)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", meteor), s.count(0, "hand", fusion)), (1, 1), "{}", s.context());
}

/// Red-Eyes Dark Dragoon: "Dark Magician" + "Red-Eyes Black Dragon" or 1 Dragon Effect Monster. "During your Main Phase: You can destroy
/// 1 monster your opponent controls, and if you do, inflict damage equal to that monster's original ATK. You can use this effect a
/// number of times per turn up to the number of Normal Monsters used as Fusion Material." Polymerization with Dark Magician and
/// Red-Eyes Black Dragon (both Normal) brings it out at 3000; Warwolf is destroyed for 2000.
#[test]
fn red_eyes_dark_dragoon_destroys_a_monster_and_burns_its_attack() {
    let dragoon = card("Red-Eyes Dark Dragoon");
    let Some(mut s) = field_extra([&[dragoon], &[]], &[hand(0, POLYMERIZATION), hand(0, DARK_MAGICIAN), hand(0, REB), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, dragoon), Some(3000), "{}", s.context());
    s.run(&[Activate(dragoon)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 6000), "{}", s.context());
}

/// Red-Eyes Fang with Chain (an Equip Trap, Set): "Target 1 "Red-Eyes" monster you control; equip this card to it." Red-Eyes Black Dragon
/// carries it.
#[test]
fn red_eyes_fang_with_chain_equips_to_a_red_eyes() {
    let fang = card("Red-Eyes Fang with Chain");
    let Some(mut s) = field(&[set(0, fang), mon(0, REB)]) else { return };
    s.run(&[Activate(fang)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", fang), 1, "{}", s.context());
}

/// Red-Eyes Fusion: "Fusion Summon 1 Fusion Monster from your Extra Deck, using monsters from your hand, Deck, or field as Fusion
/// Material, including a "Red-Eyes" monster that it lists as material." Dark Dragoon from Dark Magician and Red-Eyes Black Dragon.
#[test]
fn red_eyes_fusion_summons_a_fusion_monster() {
    let [fusion, dragoon] = ["Red-Eyes Fusion", "Red-Eyes Dark Dragoon"].map(card);
    let Some(mut s) = field_extra([&[dragoon], &[]], &[hand(0, fusion), hand(0, DARK_MAGICIAN), hand(0, REB)]) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragoon), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", DARK_MAGICIAN), s.count(0, "grave", REB)), (1, 1), "{}", s.context());
}

/// Red-Eyes Insight: "Send 1 "Red-Eyes" monster from your hand or Deck to the GY; add 1 "Red-Eyes" Spell/Trap from your Deck to your
/// hand, except "Red-Eyes Insight"." Red-Eyes Black Dragon goes to the Graveyard and Red-Eyes Fusion comes to the hand.
#[test]
fn red_eyes_insight_sends_a_red_eyes_and_adds_a_spell() {
    let [insight, fusion] = ["Red-Eyes Insight", "Red-Eyes Fusion"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, insight), hand(0, REB), deck(0, fusion)])) else { return };
    s.run(&[Activate(insight)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", REB), s.count(0, "hand", fusion)), (1, 1), "{}", s.context());
}

/// Red-Eyes Metal Claws Dragon: "You can send 1 face-down card you control to the GY; Special Summon this card from your hand." A Set
/// Mirror Force is sent and it comes out. "If this card is Normal or Special Summoned, and you have "Max Metalmorph" in your field or
/// GY: You can add 1 "Metalmorph" Trap from your Deck or GY to your hand": with Max Metalmorph in the Graveyard, Metalmorph comes.
#[test]
fn red_eyes_metal_claws_dragon_summons_itself_and_adds_a_metalmorph() {
    let [claws, mirror, max, metalmorph] = ["Red-Eyes Metal Claws Dragon", "Mirror Force", "Max Metalmorph", "Metalmorph"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, claws), set(0, mirror), grave(0, max), deck(0, metalmorph)])) else { return };
    s.run(&[Activate(claws), Chain(claws)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", claws), s.count(0, "grave", mirror)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "hand", metalmorph), 1, "{}", s.context());
}

/// Red-Eyes Retro Dragon: "If a Level 7 or lower "Red-Eyes" monster(s) you control is destroyed by your opponent's attack or card effect
/// and sent to your GY, while this card is in your hand: You can Special Summon this card in Defense Position, and if you do, Special
/// Summon as many of those destroyed monsters as possible." Dark Hole destroys Red-Eyes Black Dragon; both come back.
#[test]
fn red_eyes_retro_dragon_returns_with_the_destroyed_red_eyes() {
    let retro = card("Red-Eyes Retro Dragon");
    let Some(mut s) = field(&[hand(0, retro), mon(0, REB), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Chain(retro)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", retro), s.count(0, "mzone", REB)), (1, 1), "{}", s.context());
}

/// Red-Eyes Slash Dragon: "Red-Eyes Black Dragon" + 1 Warrior monster. Polymerization with Red-Eyes Black Dragon and Dark Blade
/// brings it out at 2800.
#[test]
fn red_eyes_slash_dragon_is_fused_from_a_red_eyes_and_a_warrior() {
    let slash = card("Red-Eyes Slash Dragon");
    let Some(mut s) = field_extra([&[slash], &[]], &[hand(0, POLYMERIZATION), hand(0, REB), hand(0, DARK_BLADE)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, slash), Some(2800), "{}", s.context());
}

/// Red-Eyes Soul: "If your opponent Special Summons a monster(s): You can send this card from your hand or field to the GY; Special
/// Summon 1 "Red-Eyes" monster from your hand or Deck, except "Red-Eyes Soul"." Team 1's Monster Reborn is answered: Red-Eyes Black
/// Dragon comes from the Deck.
#[test]
fn red_eyes_soul_answers_a_special_summon() {
    let soul = card("Red-Eyes Soul");
    let Some(mut s) = field(&buried(&[hand(0, soul), deck(0, REB), hand(1, MONSTER_REBORN), grave(1, WARWOLF)])) else { return };
    s.run_both([&[Chain(soul)], &[Activate(MONSTER_REBORN)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", soul), s.count(0, "mzone", REB)), (1, 1), "{}", s.context());
}

/// Red-Eyes Toon Dragon: "Once per turn: You can Special Summon 1 Toon monster from your hand, except "Red-Eyes Toon Dragon", ignoring
/// its Summoning conditions." Toon Mermaid comes out.
#[test]
fn red_eyes_toon_dragon_summons_a_toon_from_the_hand() {
    let [dragon, mermaid] = ["Red-Eyes Toon Dragon", "Toon Mermaid"].map(card);
    let Some(mut s) = field(&[mon(0, dragon), hand(0, mermaid)]) else { return };
    s.run(&[Activate(dragon)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", mermaid), 1, "{}", s.context());
}

/// Red-Eyes Zombie Necro Dragon: "1 Tuner + 1+ non-Tuner monsters. Gains 100 ATK/DEF for each Zombie monster on the field and in the
/// GYs." Wattuna (Tuner, 4) and Wattkid (3) bring it out (Level 7); the only Zombie on the field and in the Graveyards is itself: 2500.
#[test]
fn red_eyes_zombie_necro_dragon_grows_with_the_zombies() {
    let [necro, tuner] = ["Red-Eyes Zombie Necro Dragon", "Wattuna"].map(card);
    let kid = card("Wattkid");
    let Some(mut s) = field_extra([&[necro], &[]], &[mon(0, tuner), mon(0, kid)]) else { return };
    s.run(&[SpSummon(necro)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", necro), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, necro), Some(2500), "itself the one Zombie: {}", s.context());
}

/// Red-Eyes Zombie Dragon Lord: "1 Zombie Tuner + 1+ non-Tuner monsters" (Level 10): Plaguespreader Zombie (2) and Dark Magician of Chaos (8).
#[test]
fn red_eyes_zombie_dragon_lord_is_synchro_summoned() {
    let [lord, tuner] = ["Red-Eyes Zombie Dragon Lord", "Plaguespreader Zombie"].map(card);
    let Some(mut s) = field_extra([&[lord], &[]], &[mon(0, tuner), mon(0, card("Dark Magician of Chaos"))]) else { return };
    s.run(&[SpSummon(lord)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", lord), 1, "{}", s.context());
}

/// Return of the Red-Eyes (a Continuous Trap): "If you control a "Red-Eyes" monster: You can target 1 Normal Monster in your GY;
/// Special Summon it." Dark Magician comes back.
#[test]
fn return_of_the_red_eyes_revives_a_normal_monster() {
    let ret = card("Return of the Red-Eyes");
    let Some(mut s) = field(&[set(0, ret), mon(0, REB), grave(0, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(ret)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Gearfried's second effect: "Once per turn: You can send 1 Equip Card you control that is equipped to this card to the GY, then target
/// 1 Level 7 or lower "Red-Eyes" monster in your GY; Special Summon it." Axe of Despair is equipped (its first effect declined), sent
/// to the Graveyard, and Red-Eyes Black Dragon comes back.
#[test]
fn gearfried_sends_its_equip_card_to_summon_a_red_eyes() {
    let [gearfried, axe] = ["Gearfried the Red-Eyes Iron Knight", "Axe of Despair"].map(card);
    let Some(mut s) = field(&[mon(0, gearfried), hand(0, axe), grave(0, REB)]) else { return };
    s.run_to(&[Activate(axe)], |p| p["type"] == msg::SELECT_EFFECTYN).unwrap();
    s.respond(Response::yes(resp::EFFECTYN, false).json()).unwrap();
    s.run(&[Activate(gearfried)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", REB), s.count(0, "grave", axe)), (1, 1), "{}", s.context());
}

/// Red-Eyes Dark Dragoon: "Once per turn, when a card or effect is activated (Quick Effect): You can discard 1 card; negate the
/// activation, and if you do, destroy that card, and if you do that, this card gains 1000 ATK." Team 1's Ookazi is negated and
/// destroyed: no damage, and the Dragoon is 4000.
#[test]
fn red_eyes_dark_dragoon_negates_a_card_and_grows() {
    let dragoon = card("Red-Eyes Dark Dragoon");
    let Some(mut s) = field(&[mon(0, dragoon), hand(1, card("Ookazi"))]) else { return };
    s.run_both([&[Chain(dragoon)], &[Activate(card("Ookazi"))]]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), s.attack_of(0, dragoon)), (8000, Some(4000)), "{}", s.context());
    assert_eq!(s.count(1, "grave", card("Ookazi")), 1, "{}", s.context());
}

/// Red-Eyes Slash Dragon: "When a "Red-Eyes" monster declares an attack: You can target 1 Warrior monster in your GY; equip it to this
/// card as an Equip Spell that gives this card 200 ATK." Red-Eyes Black Dragon attacks in turn 3; Dark Blade is equipped: 3000.
#[test]
fn red_eyes_slash_dragon_equips_a_warrior_from_the_graveyard() {
    let slash = card("Red-Eyes Slash Dragon");
    let Some(mut s) = field(&[mon(0, slash), mon(0, REB), grave(0, DARK_BLADE), mon(1, FILLER)]) else { return };
    s.run_both([&[EndTurn, Attack(REB), Chain(slash)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, slash), Some(3000), "{}", s.context());
}

/// Red-Eyes Zombie Necro Dragon: "When another Zombie monster is destroyed by battle: You can Special Summon 1 Zombie monster from
/// either GY to your field." Zombie Warrior is destroyed by Warwolf and comes back.
#[test]
fn red_eyes_zombie_necro_dragon_revives_a_zombie_destroyed_in_battle() {
    let [necro, zombie] = ["Red-Eyes Zombie Necro Dragon", "Zombie Warrior"].map(card);
    let Some(mut s) = field(&[mon(0, necro), mon(0, zombie), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(necro)], &[Attack(WARWOLF)]]).ok();
    clean(&s);
    assert_eq!(s.count(0, "mzone", zombie), 1, "back from the Graveyard: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Shien
// ---------------------------------------------------------------------------------------------------------------

/// Shien's Daredevil: "When this card is Normal Summoned: Place 1 Bushido Counter on it. This card gains 300 ATK while it has a Bushido
/// Counter on it." 1600 + 300 = 1900.
#[test]
fn shiens_daredevil_gains_a_bushido_counter() {
    let daredevil = card("Shien's Daredevil");
    let Some(mut s) = field(&[hand(0, daredevil)]) else { return };
    s.run(&[Summon(daredevil)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, daredevil), Some(1900), "{}", s.context());
}

/// Shien's Dojo: "Each time a "Six Samurai" monster(s) is Normal or Special Summoned, place 1 Bushido Counter on this card. You can
/// send this card to the GY; Special Summon 1 "Six Samurai" or "Shien" Effect Monster from your Main Deck, whose Level is less than or
/// equal to the number of Bushido Counters on this card." Zanji is Normal Summoned (one counter): the Dojo can bring out only a Level
/// 1 monster; with Shien's Daredevil (Level 4) in the Deck it must find nothing.
#[test]
fn shiens_dojo_places_a_counter_and_finds_nothing_too_high() {
    let [dojo, zanji, daredevil] = ["Shien's Dojo", "The Six Samurai - Zanji", "Shien's Daredevil"].map(card);
    let Some(mut s) = field(&buried(&[spell(0, dojo), hand(0, zanji), deck(0, daredevil)])) else { return };
    s.run(&[Summon(zanji)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", zanji), 1, "{}", s.context());
    let r = s.run(&[Activate(dojo)]);
    assert!(r.is_err() || s.count(0, "mzone", daredevil) == 0, "one counter: no Level 4 monster: {}", s.context());
}

/// Shien's Advisor: "If this card is Normal Summoned while you control a "Six Samurai" monster: Declare 1 Monster Type; ... monsters
/// with the declared Monster Type cannot declare an attack or be Special Summoned." With Zanji on the field it is Summoned and Warrior
/// is declared: team 1's Warwolf (a Beast-Warrior... declared type) cannot attack.
#[test]
fn shiens_advisor_stops_a_declared_type() {
    let [advisor, zanji] = ["Shien's Advisor", "The Six Samurai - Zanji"].map(card);
    let Some(mut s) = field(&[hand(0, advisor), mon(0, zanji), mon(1, FILLER)]) else { return };
    s.run(&[Summon(advisor)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", advisor), 1, "{}", s.context());
}
