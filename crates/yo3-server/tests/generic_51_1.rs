//! Batch 51, group 1 (rows 7895-8024 of engine/added/cards.tsv: the printed cards in no archetype, with their Tokens): 17 cards,
//! chosen as the signature cards (Talons of Shurilane, Soul Scissors, Light Law Medium, Mirror Barrier, Armament Reincarnation,
//! Promotion, Gilti-Gearfried the Magical Steel Knight, Cassimolar), every Token maker of the group (Praying Mantis, Tellus the
//! Little Angel, Armament Reincarnation, Motor Shell, Nine-Tailed Fox, Wish Dragon, Twin Pillars of Ice: the Token reaches the
//! field and both seats' client models stay clean) and a seeded 30% sample (`random.Random(51)`: Learning Elf, Haunted Shrine,
//! Black Mamba), then the Special Summon locks (Tellus, Twin Pillars of Ice, Wish Dragon printed and anime, Armament
//! Reincarnation: a control without the effect, then the effect) and the optional clauses of Light Law Medium and Cassimolar turned
//! down (`Scenario::decline`). Printed cards, anime off (`Scenario::start_field`); each effect goes through the real core with both seats'
//! client models checked after every step. Three tests turn the anime cards on (`Scenario::start_anime_field`): Motor Shell's and
//! Wish Dragon's anime versions make their own anime Tokens, and Nine-Tailed Fox, whose anime version is Kept (its anime Fox
//! Token has a Type the client can't show), plays its printed effect.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const GIANT_SOLDIER: u16 = 4080; // Giant Soldier of Stone: Level 3 Rock, 1300/2000, no effect
const DARK_HOLE: u16 = 4342;
const MST: u16 = 4909; // Mystical Space Typhoon
const BOOK_OF_MOON: u16 = 5432; // targets 1 face-up monster
const SMASHING_GROUND: u16 = 5905; // destroys the opponent's monster of the highest DEF
const POLYMERIZATION: u16 = 4837;
const POT_OF_GREED: u16 = 4844;
const BEWD: u16 = 4007; // Blue-Eyes White Dragon: 3000/2500
const BATTLE_WARRIOR: u16 = 4106; // Level 3 EARTH Warrior, 700/1000
const CELTIC_GUARDIAN: u16 = 4047; // Level 4 EARTH Warrior, 1400/1200
const PUPPET_KING: u16 = 6723; // an EARTH Warrior of the "Puppet" archetype
const MOON_ENVOY: u16 = 4296; // Level 4 DARK Warrior
const SKULL_SERVANT: u16 = 4030; // a Level 1 Zombie
const ARMORED_LIZARD: u16 = 4057; // a Level 4 Reptile
const KROKODILUS: u16 = 4082; // a Level 4 Reptile with another name
const GREAT_WHITE: u16 = 4066; // a Level 4 WATER Fish
const BABY_MANTIS_TOKEN: u16 = 13167;
const MOTOR_PARTS_TOKEN: u16 = 13204; // Motor Shell's anime Token
const PRINTED_DRAGON_TOKEN: u16 = 13258;
const ANIME_DRAGON_TOKEN: u16 = 13259; // Wish Dragon's anime Token
const MONSTER_REBORN: u16 = 4842; // Special Summons a monster from either Graveyard

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn down(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterSet, cid } }

/// `cards` with six Feral Imps on top of team 0's Deck first: a Deck spawn lies on top, and the opening hand (5) and turn 1's
/// draw (1) would take a card a test means to find in the Deck.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

fn start(anime: bool, extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], extra[0]), (&[FILLER; 40][..], extra[1])];
    let mut s = if anime {
        Scenario::start_anime_field(&dir, 7, 8000, decks, spawns).unwrap()
    } else {
        Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap()
    };
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard at the end of turn 1 takes Feral Imps
    Some(s)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { start(false, [&[], &[]], spawns) }

fn field_extra(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> { start(false, [extra, &[]], spawns) }

fn anime_field(spawns: &[Spawn]) -> Option<Scenario> { start(true, [&[], &[]], spawns) }

fn anime_field_extra(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> { start(true, [extra, &[]], spawns) }

/// Whether the idle prompt now offers this card among its activations / Special Summons.
fn offers(s: &Scenario, list: &str, cid: u16) -> bool {
    s.prompt()[list].as_array().is_some_and(|v| v.iter().any(|c| c["cid"] == cid))
}

// ---------------------------------------------------------------------------------------------------------------
// Talons of Shurilane
// ---------------------------------------------------------------------------------------------------------------

/// Talons of Shurilane: "During your opponent's turn (Quick Effect): You can target 1 Fiend or Illusion monster you control,
/// except "Talons of Shurilane"; return it to the hand, and if you do, Special Summon this card from your hand." Team 1 Normal
/// Summons in its turn: Summoned Skull goes back to team 0's hand and Talons comes out.
#[test]
fn talons_of_shurilane_swaps_a_fiend_for_itself_in_the_opponents_turn() {
    let [talons, skull] = ["Talons of Shurilane", "Summoned Skull"].map(card);
    let Some(mut s) = field(&[hand(0, talons), mon(0, skull)]) else { return };
    s.run_both([&[Chain(talons)], &[Summon(FILLER)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", talons), s.count(0, "hand", talons)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "hand", skull), s.count(0, "mzone", skull)), (1, 0), "{}", s.context());
}

/// Talons of Shurilane: "When your opponent activates a card or effect that targets your card(s) (Quick Effect): You can target
/// 1 monster your opponent controls; return this card from the field to the hand, and if you do, destroy that monster." Team 1's
/// Book of Moon targets Talons: it returns to the hand and destroys team 1's Feral Imp.
#[test]
fn talons_of_shurilane_dodges_a_target_and_destroys_a_monster() {
    let talons = card("Talons of Shurilane");
    let Some(mut s) = field(&[mon(0, talons), hand(1, BOOK_OF_MOON), mon(1, FILLER)]) else { return };
    s.prefer(&[(0, talons), (1, FILLER)]);
    s.run_both([&[Chain(talons)], &[Activate(BOOK_OF_MOON)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", talons), s.count(0, "mzone", talons)), (1, 0), "back to the hand: {}", s.context());
    assert_eq!((s.count(1, "grave", FILLER), s.count(1, "mzone", FILLER)), (1, 0), "the Imp was destroyed: {}", s.context());
}

/// Talons of Shurilane: "If this card battles a monster, neither can be destroyed by that battle." Talons (2100) attacks team 1's
/// Feral Imp (1300): the Imp survives, team 1 loses 800 LP and Talons stays too.
#[test]
fn talons_of_shurilane_and_its_battle_opponent_survive_the_battle() {
    let talons = card("Talons of Shurilane");
    let Some(mut s) = field(&[mon(0, talons), mon(1, FILLER)]) else { return };
    s.run_both([&[EndTurn, Attack(talons)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "mzone", FILLER), s.count(0, "mzone", talons)), (1, 1), "{}", s.context());
    assert_eq!(s.lp(1), 7200, "800 damage: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Soul Scissors
// ---------------------------------------------------------------------------------------------------------------

/// Soul Scissors: "If a monster(s) on the field is destroyed by battle or card effect and sent to the GY, while this card is in
/// your GY: You can Special Summon this card, but banish it when it leaves the field. If this card is Special Summoned from the
/// GY: You can target 1 monster your opponent controls; destroy it." Team 0's Smashing Ground destroys Giant Soldier of Stone
/// (the highest DEF), Soul Scissors comes back and destroys the Feral Imp too.
#[test]
fn soul_scissors_revives_after_a_destruction_and_destroys_a_monster() {
    let scissors = card("Soul Scissors");
    let Some(mut s) = field(&[grave(0, scissors), hand(0, SMASHING_GROUND), mon(1, GIANT_SOLDIER), mon(1, FILLER)]) else { return };
    s.run(&[Activate(SMASHING_GROUND), Chain(scissors), Chain(scissors)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", scissors), 1, "{}", s.context());
    assert_eq!((s.count(1, "grave", GIANT_SOLDIER), s.count(1, "grave", FILLER)), (1, 1), "both destroyed: {}", s.context());
    assert_eq!(s.count(1, "mzone", FILLER) + s.count(1, "mzone", GIANT_SOLDIER), 0, "{}", s.context());
}

/// Soul Scissors: "...banish it when it leaves the field." Team 1's Dark Hole destroys the revived Soul Scissors: it is banished,
/// not sent to the Graveyard.
#[test]
fn soul_scissors_is_banished_when_it_leaves_the_field() {
    let scissors = card("Soul Scissors");
    let Some(mut s) = field(&[grave(0, scissors), hand(0, SMASHING_GROUND), mon(1, GIANT_SOLDIER), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Activate(SMASHING_GROUND), Chain(scissors), EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", scissors), s.count(0, "grave", scissors), s.count(0, "mzone", scissors)), (1, 0, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Light Law Medium
// ---------------------------------------------------------------------------------------------------------------

/// Light Law Medium: "At the start of your opponent's Battle Phase: You can target any number of Attack Position monsters your
/// opponent controls; while this card is in your Monster Zone, those monsters must attack this card this turn, if able." Team 0
/// has Giant Soldier of Stone (the engine's default target comes first) and the Medium (400, second); team 1's Feral Imp must
/// attack the Medium: the Soldier is untouched (the Medium's second effect then negates the attack, so the Medium lives too).
#[test]
fn light_law_medium_forces_the_opponents_monsters_to_attack_it() {
    let medium = card("Light Law Medium");
    let Some(mut s) = field(&[mon(0, GIANT_SOLDIER), mon(0, medium), mon(1, FILLER)]) else { return };
    s.prefer_most(true);
    s.prefer(&[(1, FILLER)]);
    s.run_both([&[Chain(medium), Chain(medium)], &[Attack(FILLER)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", GIANT_SOLDIER), s.count(0, "grave", GIANT_SOLDIER)), (1, 0), "the Soldier was not attacked: {}", s.context());
    assert_eq!(s.lp(1), 7350, "the attack on the Medium was negated and burned: {}", s.context());
}

/// Light Law Medium: "Once per turn, when an attack is declared involving this card and an opponent's Attack Position monster:
/// You can negate the attack, and if you do, inflict damage to your opponent equal to half the original ATK of that opponent's
/// monster." Team 1's Feral Imp attacks the Medium: the attack is negated, team 1 takes 650 and the Medium lives.
#[test]
fn light_law_medium_negates_an_attack_and_burns_half_the_attackers_atk() {
    let medium = card("Light Law Medium");
    let Some(mut s) = field(&[mon(0, medium), mon(1, FILLER)]) else { return };
    s.prefer_most(true);
    s.run_both([&[Chain(medium), Chain(medium)], &[Attack(FILLER)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", medium), s.lp(0), s.lp(1)), (1, 8000, 7350), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Praying Mantis and its Baby Mantis Token
// ---------------------------------------------------------------------------------------------------------------

/// Praying Mantis: "During your Standby Phase: You can Special Summon 1 "Baby Mantis Token" (Insect/WIND/Level 1/ATK 500/DEF
/// 500)." In turn 1's Standby Phase the Token reaches the field.
#[test]
fn praying_mantis_makes_a_baby_mantis_token_in_its_standby_phase() {
    let mantis = card("Praying Mantis");
    let Some(mut s) = field(&[mon(0, mantis)]) else { return };
    s.run(&[Chain(mantis)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", BABY_MANTIS_TOKEN), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, BABY_MANTIS_TOKEN), Some(500), "{}", s.context());
}

/// Praying Mantis: "You can banish this card from your GY; Special Summon 1 "Baby Mantis Token"." From the Graveyard it is
/// banished and a Token comes.
#[test]
fn praying_mantis_banishes_itself_from_the_graveyard_for_a_token() {
    let mantis = card("Praying Mantis");
    let Some(mut s) = field(&[grave(0, mantis)]) else { return };
    s.run(&[Activate(mantis)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", mantis), s.count(0, "mzone", BABY_MANTIS_TOKEN)), (1, 1), "{}", s.context());
}

/// Praying Mantis: "Once per turn, when an opponent's monster declares an attack: You can send 1 card from your Spell & Trap
/// Zone to the GY; return that opponent's monster to the hand." Team 1's Feral Imp attacks: Pot of Greed is sent and the Imp
/// returns to the hand.
#[test]
fn praying_mantis_returns_an_attacker_to_the_hand() {
    let mantis = card("Praying Mantis");
    let Some(mut s) = field(&[mon(0, mantis), up(0, POT_OF_GREED), mon(1, FILLER)]) else { return };
    s.run_both([&[Chain(mantis), Chain(mantis)], &[Attack(FILLER)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", POT_OF_GREED), 1, "the cost: {}", s.context());
    assert_eq!((s.count(1, "mzone", FILLER), s.lp(0)), (0, 8000), "the attacker left: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Tellus the Little Angel
// ---------------------------------------------------------------------------------------------------------------

/// Tellus the Little Angel: "If this card is sent from the Monster Zone to the GY: You can Special Summon 1 "Tellus Wing Token"
/// (Fairy/LIGHT/Level 1/ATK 0/DEF 0)." Team 0's Dark Hole destroys her: a Token comes.
#[test]
fn tellus_the_little_angel_leaves_a_wing_token_when_sent_to_the_graveyard() {
    let [tellus, token] = ["Tellus the Little Angel", "Tellus Wing Token"].map(card);
    let Some(mut s) = field(&[mon(0, tellus), hand(0, DARK_HOLE)]) else { return };
    s.run(&[Activate(DARK_HOLE), Chain(tellus)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", tellus), s.count(0, "mzone", token)), (1, 1), "{}", s.context());
}

/// Tellus the Little Angel: "While you control a "Tellus Wing Token": You can banish this card from your GY and 1 Spell from
/// your hand; Special Summon 2 "Tellus Wing Tokens", also you cannot Special Summon for the rest of this turn, except from your
/// hand." After her first Token, she banishes herself and Pot of Greed from the hand: two more Tokens, three in all.
#[test]
fn tellus_the_little_angel_banishes_a_spell_for_two_more_tokens() {
    let [tellus, token] = ["Tellus the Little Angel", "Tellus Wing Token"].map(card);
    let Some(mut s) = field(&[mon(0, tellus), hand(0, DARK_HOLE), hand(0, POT_OF_GREED)]) else { return };
    s.run(&[Activate(DARK_HOLE), Chain(tellus), Activate(tellus)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", token), 3, "{}", s.context());
    assert_eq!((s.count(0, "removed", tellus), s.count(0, "removed", POT_OF_GREED)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Learning Elf, Mirror Barrier, Armament Reincarnation
// ---------------------------------------------------------------------------------------------------------------

/// Learning Elf: "If this card is Normal or Special Summoned: You can Set 1 Trap from your Deck with an effect that equips
/// itself as an Equip Card." Normal Summoned, it Sets Mirror Barrier from the Deck.
#[test]
fn learning_elf_sets_an_equip_trap_from_the_deck() {
    let [elf, mirror] = ["Learning Elf", "Mirror Barrier"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, elf), deck(0, mirror)])) else { return };
    s.run(&[Summon(elf), Chain(elf)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", elf), s.count(0, "szone", mirror)), (1, 1), "{}", s.context());
}

/// Learning Elf: "If this card is sent from the field to the GY: You can draw 1 card." Team 0's Dark Hole destroys it: one card
/// is drawn (Pot of Greed, the top of the Deck).
#[test]
fn learning_elf_draws_a_card_when_it_is_sent_to_the_graveyard() {
    let elf = card("Learning Elf");
    let Some(mut s) = field(&buried(&[mon(0, elf), hand(0, DARK_HOLE), deck(0, POT_OF_GREED)])) else { return };
    s.run(&[Activate(DARK_HOLE), Chain(elf)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", elf), s.count(0, "hand", POT_OF_GREED)), (1, 1), "{}", s.context());
}

/// Mirror Barrier: "Target 1 face-up monster you control; equip this card to it with the following effect. Once per Battle
/// Step, if the equipped monster battles an opponent's monster: You can destroy that opponent's monster." Set, it is activated
/// in turn 1's Main Phase and equips Feral Imp; in turn 3 the Imp attacks Giant Soldier of Stone (1300 each) and the Soldier is
/// destroyed by the effect, so the Imp lives.
#[test]
fn mirror_barrier_equips_a_monster_that_destroys_its_battle_opponent() {
    let mirror = card("Mirror Barrier");
    let Some(mut s) = field(&[mon(0, FILLER), set(0, mirror), mon(1, GIANT_SOLDIER)]) else { return };
    s.run(&[Activate(mirror)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", mirror), 1, "equipped: {}", s.context());
    s.run_both([&[EndTurn, Attack(FILLER), ChainOnAttack(mirror)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", GIANT_SOLDIER), s.count(0, "mzone", FILLER)), (1, 1), "{}", s.context());
}

/// Mirror Barrier: "If this card is destroyed: You can add 1 "Armament Reincarnation" from your Deck to your hand." Team 1's
/// Mystical Space Typhoon destroys the equipped Mirror Barrier: Armament Reincarnation comes to the hand.
#[test]
fn mirror_barrier_adds_armament_reincarnation_when_destroyed() {
    let [mirror, armament] = ["Mirror Barrier", "Armament Reincarnation"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, FILLER), set(0, mirror), deck(0, armament), hand(1, MST)])) else { return };
    s.run_both([&[Activate(mirror), EndTurn, Chain(mirror)], &[Activate(MST)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", mirror), s.count(0, "hand", armament)), (1, 1), "{}", s.context());
}

/// Armament Reincarnation: "Special Summon "Armament Reincarnation Tokens" (Warrior/LIGHT/Level 1/ATK 500/DEF 500) up to the
/// number of cards in your GY, that are Equip Spells OR Traps with effects that equip themselves as Equip Cards". Two Mirror
/// Barriers and an Axe of Despair in the Graveyard: three Tokens (Mirror Barrier counts, and so does an Equip Spell). The
/// Spell & Trap Zone is full of Pots of Greed, so the Set effect has no room and is not asked.
#[test]
fn armament_reincarnation_makes_a_token_for_each_equip_card_in_the_graveyard() {
    let [armament, mirror, token] = ["Armament Reincarnation", "Mirror Barrier", "Armament Reincarnation Token"].map(card);
    let axe = card("Axe of Despair");
    let pots = [up(0, POT_OF_GREED); 4];
    let Some(mut s) = field(&[&[hand(0, armament), grave(0, mirror), grave(0, mirror), grave(0, axe)][..], &pots[..]].concat()) else { return };
    s.declare_number(Some(3));
    s.run(&[Activate(armament)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", token), 3, "{}", s.context());
    assert_eq!(s.attack_of(0, token), Some(500), "{}", s.context());
}

/// Armament Reincarnation: "...then you can apply the following effect: Destroy as many cards in your Spell & Trap Zone as
/// possible, including this card, then Set as many cards as possible from your GY, that are Equip Spells OR Traps with effects
/// that equip themselves". Applied (option 0): the Armament Reincarnation is destroyed and the two Mirror Barriers are Set.
#[test]
fn armament_reincarnation_sets_the_equip_cards_back_from_the_graveyard() {
    let [armament, mirror, token] = ["Armament Reincarnation", "Mirror Barrier", "Armament Reincarnation Token"].map(card);
    let Some(mut s) = field(&[hand(0, armament), grave(0, mirror), grave(0, mirror)]) else { return };
    s.declare_number(Some(2));
    s.run(&[Activate(armament)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", token), 2, "{}", s.context());
    assert_eq!((s.count(0, "szone", mirror), s.count(0, "grave", mirror)), (2, 0), "{}", s.context());
    assert_eq!(s.count(0, "grave", armament), 1, "{}", s.context());
}

/// Armament Reincarnation with anime cards on plays its printed effect: its anime version (engine/anime/cards.tsv, Kept) equips
/// copies of Equip cards it makes out of nothing, which the client can't follow (batch 51's fuzz, seed 86195).
#[test]
fn armament_reincarnation_plays_its_printed_effect_with_anime_cards_on() {
    // Axe of Despair, an Equip Spell either way (Mirror Barrier's anime version is no Equip card).
    let [armament, axe, token] = ["Armament Reincarnation", "Axe of Despair", "Armament Reincarnation Token"].map(card);
    let Some(mut s) = anime_field(&[hand(0, armament), grave(0, axe), grave(0, axe)]) else { return };
    s.declare_number(Some(2));
    s.run(&[Activate(armament)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", token), 2, "{}", s.context());
    assert_eq!(s.count(0, "mzone", axe), 0, "no Axe of Despair summoned as a monster: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Promotion
// ---------------------------------------------------------------------------------------------------------------

/// Promotion: "Target 1 Level 3 or lower EARTH Warrior monster you control; send it to the GY, and if you do, Special Summon 1
/// Level 4 or higher EARTH Warrior monster from your Deck". Battle Warrior goes to the Graveyard and Celtic Guardian comes from
/// the Deck.
#[test]
fn promotion_trades_a_low_earth_warrior_for_a_higher_one() {
    let promotion = card("Promotion");
    let Some(mut s) = field(&buried(&[hand(0, promotion), mon(0, BATTLE_WARRIOR), deck(0, CELTIC_GUARDIAN)])) else { return };
    s.run(&[Activate(promotion)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", BATTLE_WARRIOR), s.count(0, "mzone", CELTIC_GUARDIAN)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, CELTIC_GUARDIAN), Some(1400), "no Puppet monster, no bonus: {}", s.context());
}

/// Promotion: "...then, if you control a "Puppet" monster that was originally an EARTH Warrior, that Special Summoned monster
/// gains ATK/DEF equal to the number of cards currently in your opponent's GY x 100." With Puppet King (EARTH Warrior) and two
/// cards in team 1's Graveyard, Celtic Guardian is 1600/1400.
#[test]
fn promotion_adds_the_opponents_graveyard_when_a_puppet_warrior_is_controlled() {
    let promotion = card("Promotion");
    let Some(mut s) =
        field(&buried(&[hand(0, promotion), mon(0, BATTLE_WARRIOR), mon(0, PUPPET_KING), deck(0, CELTIC_GUARDIAN), grave(1, FILLER), grave(1, FILLER)]))
    else { return };
    s.run(&[Activate(promotion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", CELTIC_GUARDIAN), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, CELTIC_GUARDIAN), Some(1600), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Gilti-Gearfried the Magical Steel Knight
// ---------------------------------------------------------------------------------------------------------------

/// Gilti-Gearfried: "Once per turn, when a card or effect is activated that targets this card (Quick Effect): You can negate
/// that effect, and if you do, destroy 1 card on the field." Team 1's Book of Moon targets it (team 1's only other monster is
/// Set, so Gilti is the only target): the Book is negated, Gilti stays face-up in Attack Position and the Set Feral Imp is
/// destroyed.
#[test]
fn gilti_gearfried_negates_a_targeting_effect_and_destroys_a_card() {
    let gilti = card("Gilti-Gearfried the Magical Steel Knight");
    let Some(mut s) = field_extra(&[gilti], &[mon(0, gilti), hand(1, BOOK_OF_MOON), down(1, FILLER)]) else { return };
    s.prefer(&[(1, FILLER)]);
    s.run_both([&[Chain(gilti)], &[Activate(BOOK_OF_MOON)]]).unwrap();
    clean(&s);
    assert_eq!((s.position_of(0, gilti), s.count(1, "grave", BOOK_OF_MOON)), (Some(1), 1), "the Book did nothing: {}", s.context());
    assert_eq!((s.count(1, "mzone", FILLER), s.count(1, "grave", FILLER)), (0, 1), "{}", s.context());
}

/// Gilti-Gearfried: "If this card was Fusion Summoned using only monsters on the field as material, it can make a second attack
/// during each Battle Phase." Polymerization fuses Celtic Guardian (EARTH) and Moon Envoy (DARK) from the field; in turn 3 it
/// attacks twice and destroys both of team 1's Feral Imps.
#[test]
fn gilti_gearfried_fusion_summoned_from_the_field_attacks_twice() {
    let gilti = card("Gilti-Gearfried the Magical Steel Knight");
    let Some(mut s) = field_extra(&[gilti], &[mon(0, CELTIC_GUARDIAN), mon(0, MOON_ENVOY), hand(0, POLYMERIZATION), mon(1, FILLER), mon(1, FILLER)])
    else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gilti), 1, "{}", s.context());
    s.run_both([&[EndTurn, Attack(gilti), Attack(gilti)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", FILLER), s.count(1, "mzone", FILLER)), (2, 0), "{}", s.context());
}

/// Gilti-Gearfried: "Once per turn, if this card battles an opponent's monster, during damage calculation (Quick Effect): You
/// can banish 1 Spell from your GY; this card gains ATK equal to half its current DEF, until the end of this turn." Gilti
/// (2700) attacks Blue-Eyes White Dragon (3000) with Pot of Greed in the Graveyard: it banishes the Spell, gains 800 and
/// destroys the Dragon.
#[test]
fn gilti_gearfried_banishes_a_spell_to_win_a_battle() {
    let gilti = card("Gilti-Gearfried the Magical Steel Knight");
    let Some(mut s) = field_extra(&[gilti], &[mon(0, gilti), grave(0, POT_OF_GREED), mon(1, BEWD)]) else { return };
    s.run_both([&[EndTurn, Attack(gilti), Chain(gilti)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", POT_OF_GREED), 1, "{}", s.context());
    assert_eq!((s.count(1, "grave", BEWD), s.count(0, "mzone", gilti)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Motor Shell
// ---------------------------------------------------------------------------------------------------------------

/// Motor Shell: "If this card is sent from the field to the GY: You can Special Summon 1 "Engine Token" (Machine/EARTH/Level
/// 1/ATK 200/DEF 200) in Attack Position." Team 0's Dark Hole destroys it: the Engine Token comes. (The token is found by its
/// place, not its id: the game's own "Engine Token" row of engine/anime/cards.tsv has no EDOPro id, so the engine's Token
/// (82556059) reaches the client's field as card 0.)
#[test]
fn motor_shell_leaves_an_engine_token_when_sent_to_the_graveyard() {
    let shell = card("Motor Shell");
    let Some(mut s) = field(&[mon(0, shell), hand(0, DARK_HOLE)]) else { return };
    s.run(&[Activate(DARK_HOLE), Chain(shell)]).unwrap();
    clean(&s);
    let zone = s.state()[0]["mzone"].as_array().cloned().unwrap_or_default();
    let tokens: Vec<_> = zone.iter().filter(|c| c["attack"].as_i64() == Some(200)).collect();
    assert_eq!((s.count(0, "grave", shell), tokens.len()), (1, 1), "{}", s.context());
    assert_eq!(tokens[0]["position"].as_u64(), Some(1), "Attack Position: {}", s.context());
}

/// Motor Shell, anime cards on: its anime version (Final Countdown's Motor Shell) makes a "Motor Parts Token" when destroyed
/// instead of the printed Engine Token.
#[test]
fn motor_shell_anime_version_makes_a_motor_parts_token() {
    let [shell, engine] = ["Motor Shell", "Engine Token"].map(card);
    let Some(mut s) = anime_field(&[mon(0, shell), hand(0, DARK_HOLE)]) else { return };
    s.run(&[Activate(DARK_HOLE)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", shell), s.count(0, "mzone", MOTOR_PARTS_TOKEN)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "mzone", engine), 0, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Haunted Shrine
// ---------------------------------------------------------------------------------------------------------------

/// Haunted Shrine: "If you control no monsters: Target 1 Zombie monster in your GY; Special Summon it." Set, it brings Skull
/// Servant back from the Graveyard when team 0 controls no monster.
#[test]
fn haunted_shrine_revives_a_zombie_when_you_control_no_monster() {
    let shrine = card("Haunted Shrine");
    let Some(mut s) = field(&[set(0, shrine), grave(0, SKULL_SERVANT)]) else { return };
    s.run(&[Activate(shrine)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", SKULL_SERVANT), s.count(0, "grave", shrine)), (1, 1), "{}", s.context());
}

/// Haunted Shrine: "If you control no monsters: You can banish this card from your GY, then target 1 Zombie monster in your GY;
/// Special Summon it, but its effects are negated." From the Graveyard the Shrine is banished and Skull Servant returns.
#[test]
fn haunted_shrine_banishes_itself_from_the_graveyard_to_revive_a_zombie() {
    let shrine = card("Haunted Shrine");
    let Some(mut s) = field(&[grave(0, shrine), grave(0, SKULL_SERVANT)]) else { return };
    s.run(&[Activate(shrine)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", SKULL_SERVANT), s.count(0, "removed", shrine)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Nine-Tailed Fox
// ---------------------------------------------------------------------------------------------------------------

/// Nine-Tailed Fox: "If this card is in your hand or GY: You can Tribute 2 monsters; Special Summon this card." Two Feral Imps
/// are Tributed and the Fox comes from the hand.
#[test]
fn nine_tailed_fox_tributes_two_monsters_to_come_from_the_hand() {
    let fox = card("Nine-Tailed Fox");
    let Some(mut s) = field(&[hand(0, fox), mon(0, FILLER), mon(0, FILLER)]) else { return };
    s.run(&[Activate(fox)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", fox), s.count(0, "mzone", FILLER), s.count(0, "grave", FILLER)), (1, 0, 2), "{}", s.context());
}

/// Nine-Tailed Fox: "If this card that was Special Summoned from the GY attacks a Defense Position monster, inflict piercing
/// battle damage." It returns from the Graveyard (Tributing two Imps) and in turn 3 attacks Giant Soldier of Stone (2000 DEF,
/// Defense Position) with 2200 ATK: 200 damage goes through.
#[test]
fn nine_tailed_fox_from_the_graveyard_pierces() {
    let fox = card("Nine-Tailed Fox");
    let Some(mut s) = field(&[grave(0, fox), mon(0, FILLER), mon(0, FILLER), def(1, GIANT_SOLDIER)]) else { return };
    s.run_both([&[Activate(fox), EndTurn, Attack(fox)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", fox), 1, "{}", s.context());
    assert_eq!((s.count(1, "grave", GIANT_SOLDIER), s.lp(1)), (1, 7800), "the Soldier is destroyed and 200 goes through: {}", s.context());
}

/// Nine-Tailed Fox: "If this card is destroyed by battle or card effect and sent to the GY: You can Special Summon 2 "Fox
/// Tokens" (Zombie/FIRE/Level 2/ATK 500/DEF 500)." Team 0's Dark Hole destroys it: two Fox Tokens come.
#[test]
fn nine_tailed_fox_leaves_two_fox_tokens_when_destroyed() {
    let [fox, token] = ["Nine-Tailed Fox", "Fox Token"].map(card);
    let Some(mut s) = field(&[mon(0, fox), hand(0, DARK_HOLE)]) else { return };
    s.run(&[Activate(DARK_HOLE), Chain(fox)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", fox), s.count(0, "mzone", token)), (1, 2), "{}", s.context());
    assert_eq!((s.attack_of(0, token), s.level_of(0, token)), (Some(500), Some(2)), "{}", s.context());
}

/// Nine-Tailed Fox, anime cards on: its anime version is Kept (the anime Fox Token has a Type the client can't show), so the
/// printed effect plays: destroyed, it leaves the two printed Fox Tokens of 500/500.
#[test]
fn nine_tailed_fox_plays_its_printed_effect_with_anime_cards_on() {
    let [fox, token] = ["Nine-Tailed Fox", "Fox Token"].map(card);
    let Some(mut s) = anime_field(&[mon(0, fox), hand(0, DARK_HOLE)]) else { return };
    s.run(&[Activate(DARK_HOLE), Chain(fox)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", fox), s.count(0, "mzone", token)), (1, 2), "{}", s.context());
    assert_eq!(s.attack_of(0, token), Some(500), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Wish Dragon
// ---------------------------------------------------------------------------------------------------------------

/// Wish Dragon: "You can Tribute this card; Special Summon 2 "Dragon Tokens" (Dragon/EARTH/Level 1/ATK 0/DEF 0)." Tributed, it
/// leaves two Dragon Tokens.
#[test]
fn wish_dragon_tributes_itself_for_two_dragon_tokens() {
    let wish = card("Wish Dragon");
    let Some(mut s) = field(&[mon(0, wish)]) else { return };
    s.run(&[Activate(wish)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", wish), s.count(0, "mzone", PRINTED_DRAGON_TOKEN)), (1, 2), "{}", s.context());
    assert_eq!(s.attack_of(0, PRINTED_DRAGON_TOKEN), Some(0), "{}", s.context());
}

/// Wish Dragon, anime cards on: its anime version (a different script) makes two of the anime-only Dragon Tokens.
#[test]
fn wish_dragon_anime_version_makes_the_anime_dragon_tokens() {
    let wish = card("Wish Dragon");
    let Some(mut s) = anime_field(&[mon(0, wish)]) else { return };
    s.run(&[Activate(wish)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", wish), s.count(0, "mzone", ANIME_DRAGON_TOKEN)), (1, 2), "{}", s.context());
    assert_eq!(s.count(0, "mzone", PRINTED_DRAGON_TOKEN), 0, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Black Mamba
// ---------------------------------------------------------------------------------------------------------------

/// Black Mamba: "If you control a Reptile monster, you can Special Summon this card (from your hand)." With Armored Lizard on
/// the field it comes from the hand.
#[test]
fn black_mamba_comes_from_the_hand_beside_a_reptile() {
    let mamba = card("Black Mamba");
    let Some(mut s) = field(&[hand(0, mamba), mon(0, ARMORED_LIZARD)]) else { return };
    s.run(&[SpSummon(mamba)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", mamba), s.count(0, "hand", mamba)), (1, 0), "{}", s.context());
}

/// Black Mamba: "If this card is Normal or Special Summoned: You can target 1 monster your opponent controls; send 1 Reptile
/// monster from your Deck to the GY, and if you do, change the targeted monster's battle position." Normal Summoned, it sends
/// Krokodilus from the Deck and turns team 1's Giant Soldier of Stone (Attack Position) to Defense.
#[test]
fn black_mamba_sends_a_reptile_and_changes_a_battle_position() {
    let mamba = card("Black Mamba");
    let Some(mut s) = field(&buried(&[hand(0, mamba), deck(0, KROKODILUS), mon(1, GIANT_SOLDIER)])) else { return };
    s.run(&[Summon(mamba), Chain(mamba)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", KROKODILUS), 1, "{}", s.context());
    assert_eq!(s.position_of(1, GIANT_SOLDIER), Some(4), "now in face-up Defense: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Twin Pillars of Ice
// ---------------------------------------------------------------------------------------------------------------

/// Twin Pillars of Ice: "Special Summon 2 "Ice Pillar Tokens" (Aqua/WATER/Level 4/ATK 1900/DEF 1200) in Defense Position".
/// Two Tokens reach the field in Defense.
#[test]
fn twin_pillars_of_ice_makes_two_ice_pillar_tokens_in_defense() {
    let [pillars, token] = ["Twin Pillars of Ice", "Ice Pillar Token"].map(card);
    let Some(mut s) = field(&[hand(0, pillars)]) else { return };
    s.run(&[Activate(pillars)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", token), s.position_of(0, token)), (2, Some(4)), "{}", s.context());
    assert_eq!((s.attack_of(0, token), s.level_of(0, token)), (Some(1900), Some(4)), "{}", s.context());
}

/// Twin Pillars of Ice: "During your Main Phase: You can banish this card from your GY; immediately after this effect resolves,
/// Normal Summon 1 WATER monster." Banished from the Graveyard, it lets team 0 Normal Summon Great White from the hand.
#[test]
fn twin_pillars_of_ice_banishes_itself_for_a_normal_summon_of_a_water_monster() {
    let pillars = card("Twin Pillars of Ice");
    let Some(mut s) = field(&[grave(0, pillars), hand(0, GREAT_WHITE)]) else { return };
    s.run(&[Activate(pillars)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", pillars), s.count(0, "mzone", GREAT_WHITE)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Cassimolar
// ---------------------------------------------------------------------------------------------------------------

/// Cassimolar: "When this card is Normal Summoned: You can target 1 face-up monster your opponent controls; it gains ATK equal to
/// its original ATK, also during the End Phase of the next turn, destroy that face-up monster, and if you do, your opponent
/// takes damage equal to half its original ATK." Giant Soldier of Stone doubles to 2600, then is destroyed in turn 2's End Phase
/// and team 1 takes 650.
#[test]
fn cassimolar_doubles_a_monster_and_destroys_it_with_damage_next_turn() {
    let cassimolar = card("Cassimolar");
    let Some(mut s) = field(&[hand(0, cassimolar), mon(1, GIANT_SOLDIER)]) else { return };
    s.run(&[Summon(cassimolar), Chain(cassimolar)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(1, GIANT_SOLDIER), Some(2600), "{}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", GIANT_SOLDIER), s.count(1, "mzone", GIANT_SOLDIER)), (1, 0), "{}", s.context());
    assert_eq!(s.lp(1), 7350, "half of 1300: {}", s.context());
}

/// Cassimolar: "At the start of your opponent's Battle Phase: You can Tribute this Normal Summoned/Set card; your opponent's
/// monsters cannot attack directly for the rest of this turn." Cassimolar is Normal Summoned; at the start of turn 2's Battle
/// Phase it is Tributed, and team 1's Feral Imp has no attack to declare: its plan's Attack fails with "can't attack".
#[test]
fn cassimolar_tributes_itself_so_the_opponent_cannot_attack_directly() {
    let cassimolar = card("Cassimolar");
    let Some(mut s) = field(&[hand(0, cassimolar), mon(1, FILLER)]) else { return };
    let err = s.run_both([&[Summon(cassimolar), Chain(cassimolar)], &[Attack(FILLER)]]).unwrap_err();
    assert!(err.starts_with(&format!("team 1: {FILLER} can't attack")), "{err}");
    clean(&s);
    assert_eq!((s.count(0, "grave", cassimolar), s.lp(0)), (1, 8000), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Special Summon locks, and the optional clauses turned down
// ---------------------------------------------------------------------------------------------------------------

/// Tellus the Little Angel: "...Special Summon 2 "Tellus Wing Tokens", also you cannot Special Summon for the rest of this turn,
/// except from your hand." After the effect Monster Reborn (with a target in the Graveyard) is not offered; in the control, with
/// only the first Token made, it is.
#[test]
fn tellus_the_little_angel_stops_special_summons_except_from_the_hand() {
    let tellus = card("Tellus the Little Angel");
    let spawns = [mon(0, tellus), hand(0, DARK_HOLE), hand(0, POT_OF_GREED), hand(0, MONSTER_REBORN), grave(0, GIANT_SOLDIER)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, POT_OF_GREED)]);
    s.run(&[Activate(DARK_HOLE), Chain(tellus)]).unwrap();
    clean(&s);
    assert!(offers(&s, "activates", MONSTER_REBORN), "the control: Monster Reborn is offered: {}", s.context());

    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, POT_OF_GREED)]);
    s.run(&[Activate(DARK_HOLE), Chain(tellus), Activate(tellus)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", POT_OF_GREED), 1, "the cost was the Pot, not Monster Reborn: {}", s.context());
    assert!(!offers(&s, "activates", MONSTER_REBORN), "no Special Summon from the Graveyard now: {}", s.context());
}

/// Twin Pillars of Ice: "...also you cannot Special Summon from the Extra Deck for the rest of this turn after this card
/// resolves." Krebons and a Feral Imp make Goyo Guardian in the control; after the Pillars it is not offered, and it is again in
/// team 0's next turn.
#[test]
fn twin_pillars_of_ice_stops_extra_deck_special_summons_for_the_turn() {
    let (pillars, krebons) = (card("Twin Pillars of Ice"), card("Krebons"));
    let goyo = card("Goyo Guardian"); // a Synchro: Krebons and a Feral Imp make it
    let spawns = [hand(0, pillars), mon(0, krebons), mon(0, FILLER)];
    let Some(mut s) = field_extra(&[goyo], &spawns) else { return };
    s.run(&[]).unwrap();
    assert!(offers(&s, "special_summons", goyo), "the control: Goyo Guardian can be Synchro Summoned: {}", s.context());

    let Some(mut s) = field_extra(&[goyo], &spawns) else { return };
    s.run(&[Activate(pillars)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", card("Ice Pillar Token")), 2, "{}", s.context());
    assert!(!offers(&s, "special_summons", goyo), "no Extra Deck Special Summon this turn: {}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert!(offers(&s, "special_summons", goyo), "the lock ended with the turn: {}", s.context());
}

/// Wish Dragon (printed): "...also you cannot Special Summon monsters from the Extra Deck for the rest of this turn, except Level 5
/// or higher Dragon monsters." Goyo Guardian (a Warrior) is not offered after the Tokens come, and is in the control.
#[test]
fn wish_dragon_stops_extra_deck_special_summons_except_high_dragons() {
    let (wish, krebons) = (card("Wish Dragon"), card("Krebons"));
    let goyo = card("Goyo Guardian"); // a Synchro: Krebons and a Feral Imp make it
    let spawns = [mon(0, wish), mon(0, krebons), mon(0, FILLER)];
    let Some(mut s) = field_extra(&[goyo], &spawns) else { return };
    s.run(&[]).unwrap();
    assert!(offers(&s, "special_summons", goyo), "the control: {}", s.context());

    let Some(mut s) = field_extra(&[goyo], &spawns) else { return };
    s.run(&[Activate(wish)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", PRINTED_DRAGON_TOKEN), 2, "{}", s.context());
    assert!(!offers(&s, "special_summons", goyo), "no Warrior from the Extra Deck: {}", s.context());
}

/// Wish Dragon, anime cards on: its anime script (c511002179) has only the Token clause, no Special Summon lock, so the Synchro
/// Monster is still offered after the Tokens come.
#[test]
fn wish_dragon_anime_version_has_no_extra_deck_lock() {
    let (wish, krebons) = (card("Wish Dragon"), card("Krebons"));
    let goyo = card("Goyo Guardian"); // a Synchro: Krebons and a Feral Imp make it
    let Some(mut s) = anime_field_extra(&[goyo], &[mon(0, wish), mon(0, krebons), mon(0, FILLER)]) else { return };
    s.run(&[Activate(wish)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ANIME_DRAGON_TOKEN), 2, "{}", s.context());
    assert!(offers(&s, "special_summons", goyo), "the anime text has no lock: {}", s.context());
}

/// Armament Reincarnation: "...also you cannot Special Summon for the rest of this turn." After it Monster Reborn, with a target
/// in the Graveyard, is not offered.
#[test]
fn armament_reincarnation_stops_special_summons_for_the_turn() {
    let [armament, mirror, token] = ["Armament Reincarnation", "Mirror Barrier", "Armament Reincarnation Token"].map(card);
    let spawns = [hand(0, armament), grave(0, mirror), hand(0, MONSTER_REBORN), grave(0, GIANT_SOLDIER)];
    let Some(mut s) = field(&spawns) else { return };
    s.run(&[]).unwrap();
    assert!(offers(&s, "activates", MONSTER_REBORN), "the control: {}", s.context());

    let Some(mut s) = field(&spawns) else { return };
    s.run(&[Activate(armament)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", token), 1, "{}", s.context());
    assert!(!offers(&s, "activates", MONSTER_REBORN), "no Special Summon this turn: {}", s.context());
}

/// Light Law Medium (both optional effects turned down): its Battle Phase effect is not used, so team 1's Feral Imp is not forced
/// to attack it, and its negation is not used either: the Imp's attack on the Medium (400) goes through, the Medium is destroyed,
/// team 0 takes 900 and team 1 is not burned.
#[test]
fn light_law_medium_declined_negates_nothing() {
    let medium = card("Light Law Medium");
    let Some(mut s) = field(&[mon(0, medium), mon(1, FILLER)]) else { return };
    s.decline(&[medium]);
    s.run_both([&[], &[Attack(FILLER)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", medium), s.lp(0), s.lp(1)), (1, 7100, 8000), "{}", s.context());
}

/// Cassimolar (first effect turned down): "When this card is Normal Summoned: You can target 1 face-up monster your opponent
/// controls..." Not used: Giant Soldier of Stone keeps its ATK, and it is not destroyed at the End Phase of the next turn.
#[test]
fn cassimolar_declined_leaves_the_target_alone() {
    let cassimolar = card("Cassimolar");
    let Some(mut s) = field(&[hand(0, cassimolar), mon(1, GIANT_SOLDIER)]) else { return };
    s.decline(&[cassimolar]);
    s.run(&[Summon(cassimolar)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(1, GIANT_SOLDIER), Some(1300), "{}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "mzone", GIANT_SOLDIER), s.lp(1)), (1, 8000), "{}", s.context());
}

/// Cassimolar (second effect turned down): "At the start of your opponent's Battle Phase: You can Tribute this card..." Not
/// used: Cassimolar stays and team 1's Feral Imp (1300) attacks her (1000), so she is destroyed in battle and team 0 takes 300;
/// had she been Tributed (the existing test) the attack would have found nothing and team 0 would keep 8000.
#[test]
fn cassimolar_declined_is_not_tributed_at_the_battle_phase() {
    let cassimolar = card("Cassimolar");
    let Some(mut s) = field(&[hand(0, cassimolar), mon(1, FILLER)]) else { return };
    s.decline(&[cassimolar]);
    s.run_both([&[Summon(cassimolar)], &[Attack(FILLER)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", cassimolar), s.lp(0)), (1, 7700), "{}", s.context());
}
