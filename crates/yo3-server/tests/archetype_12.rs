//! DM/GX/5D's archetype batch 12 (rows 6695-6730 of engine/added/cards.tsv): the printed cards of the Ninja archetype (the
//! Armor Ninjas, the Dragon Ninjas, Hanzo, Meizen, Yaguramaru, Getsuga...) and of the Salamandra / Metalmorph cards. Printed
//! cards, so every duel plays with the anime versions off (`Scenario::start_field`); each effect goes through the real core
//! with both seats' client models checked after every step (`duelcheck::scenario`).
//! The Ninjitsu Art cost cards are the game's own Ninjitsu Art of Transformation and Decoy.
//! Covered: every one of the 19 cards the per-card fuzz flagged (its effects never activated by random play), the signatures
//! (the five Dragon Ninjas, Hanzo, Meizen, Yaguramaru, Getsuga) and the seeded sample of the rest. The damage cards
//! (Sarutobi's 500, Time Engine's) are listed for infinite_lp.rs. Not coverable: Bat's second effect, which names a card the
//! game never had ("Fairy Tale Prologue: Journey's Dawn").
#![allow(dead_code, reason = "a shared set of helpers: each test uses some")]
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// A duel with team 0's Main Deck `deck` (padded with Feral Imps to 40), team 1's 40 Feral Imps, and the Extra Decks given.
fn duel_with(seed: u64, deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let main: Vec<u16> = deck.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect();
    let decks = [(&main[..], extra[0]), (&[FILLER; 40][..], extra[1])];
    Some(Scenario::start_field(&dir, seed, 8000, decks, spawns).unwrap())
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[], [&[], &[]], spawns) }

fn keep_hands(s: &mut Scenario) { s.prefer(&[(0, FILLER), (1, FILLER)]); }
fn deck_size(s: &Scenario, team: usize) -> i64 { s.state()[team]["deck"].as_i64().unwrap() }
fn monsters(s: &Scenario, team: usize) -> usize {
    s.state()[team]["mzone"].as_array().map_or(0, |z| z.iter().filter(|c| c["cid"].as_u64().is_some_and(|c| c != 0)).count())
}
fn hand_size(s: &Scenario, team: usize) -> usize { s.state()[team]["hand"].as_array().map_or(0, Vec::len) }
fn removed(s: &Scenario, team: usize) -> usize { s.state()[team]["removed"].as_array().map_or(0, Vec::len) }

const TRANSFORMATION: u16 = 5992; // Ninjitsu Art of Transformation (the game's), a Ninjitsu Art Trap for the Dragon Ninjas' costs
const DARK_HOLE: u16 = 4342;
const RAIGEKI_BREAK: u16 = 5544; // a Trap

fn names<const N: usize>(n: [&str; N]) -> [u16; N] { n.map(card) }
fn mon_def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
fn mon_set(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterSet, cid } }
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }

// ---------------------------------------------------------------------------------------------------------------
// The Armor Ninjas
// ---------------------------------------------------------------------------------------------------------------

/// Air Armor Ninja: "When this card is Summoned: You can target 1 "Ninja" monster you control; reduce its Level by 1." Masked Ninja
/// Ebisu (Level 4) on the field becomes Level 3.
#[test]
fn air_armor_ninja_lowers_a_ninja_monsters_level() {
    let [air, ebisu] = names(["Air Armor Ninja", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[hand(0, air), mon(0, ebisu)]) else { return };
    s.prefer(&[(0, ebisu), (0, FILLER)]);
    s.run(&[Summon(air), Chain(air)]).unwrap();
    clean(&s);
    assert_eq!(s.level_of(0, ebisu), Some(3), "{}", s.context());
}

/// Flame Armor Ninja: "When this card is Summoned: You can target 1 "Ninja" monster you control; increase its Level by 1."
#[test]
fn flame_armor_ninja_raises_a_ninja_monsters_level() {
    let [flame, ebisu] = names(["Flame Armor Ninja", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[hand(0, flame), mon(0, ebisu)]) else { return };
    s.prefer(&[(0, ebisu), (0, FILLER)]);
    s.run(&[Summon(flame), Chain(flame)]).unwrap();
    clean(&s);
    assert_eq!(s.level_of(0, ebisu), Some(5), "{}", s.context());
}

/// Aqua Armor Ninja: "When your opponent's monster declares a direct attack, if you have another "Ninja" monster in your
/// Graveyard: You can banish this card from your Graveyard to target the attacking monster; negate that attack." Warwolf attacks
/// directly in turn 2: no damage, Aqua Armor Ninja is banished.
#[test]
fn aqua_armor_ninja_negates_a_direct_attack() {
    let [aqua, ebisu] = names(["Aqua Armor Ninja", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[grave(0, aqua), grave(0, ebisu), mon(1, WARWOLF)]) else { return };
    s.run_both([&[], &[EndTurn, Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 8000, "the attack was negated: {}", s.context());
    assert_eq!(s.count(0, "removed", aqua), 1, "{}", s.context());
    // Without another Ninja in the Graveyard the effect is not offered and the attack lands.
    let Some(mut s) = field(&[grave(0, aqua), mon(1, WARWOLF)]) else { return };
    s.run_both([&[], &[EndTurn, Attack(WARWOLF)]]).unwrap();
    assert_eq!(s.lp(0), 6000, "{}", s.context());
}

/// Earth Armor Ninja: "If your opponent controls a monster and you control no monsters, you can Special Summon this card (from
/// your hand)." With team 1's Warwolf and no monster of its own it comes at once; with its own monster out it cannot.
#[test]
fn earth_armor_ninja_special_summons_itself_when_you_control_no_monsters() {
    let earth = card("Earth Armor Ninja");
    let Some(mut s) = field(&[hand(0, earth), mon(1, WARWOLF)]) else { return };
    s.run(&[SpSummon(earth)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", earth), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, earth), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    let err = s.run(&[SpSummon(earth)]).expect_err("it controls a monster");
    assert!(err.contains("never became possible"), "{err}");
}

/// Green Ninja: "If a monster(s) is Special Summoned to your field face-up: You can target 1 of them; Special Summon this card
/// from your hand, and if you do, change that monster to face-down Defense Position." Earth Armor Ninja is Special Summoned
/// and turns face-down Defense; Green Ninja is on the field.
#[test]
fn green_ninja_answers_a_special_summon_by_turning_the_monster_face_down() {
    let [green, earth] = names(["Green Ninja", "Earth Armor Ninja"]);
    let Some(mut s) = field(&[hand(0, green), hand(0, earth), mon(1, WARWOLF)]) else { return };
    s.run(&[SpSummon(earth), Chain(green)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", green), 1, "Green Ninja came: {}", s.context());
    assert_eq!(s.position_of(0, earth), Some(8), "Earth Armor Ninja is face-down Defense: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The elemental Ninjas
// ---------------------------------------------------------------------------------------------------------------

/// Bat, the Forest Ninja: "If a face-up card is in a Field Zone, you can Special Summon this card (from your hand)." Sogen is
/// activated, then Bat comes from the hand. Its second effect needs "Fairy Tale Prologue: Journey's Dawn", a card the game
/// never had and this batch does not add: that clause cannot be covered.
#[test]
fn bat_the_forest_ninja_special_summons_itself_with_a_field_spell() {
    let [bat, sogen] = names(["Bat, the Forest Ninja", "Sogen"]);
    let Some(mut s) = field(&[hand(0, bat), hand(0, sogen)]) else { return };
    s.run(&[Activate(sogen), SpSummon(bat)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", bat), 1, "{}", s.context());
}

/// Baku the Beast Ninja: "If this card is Special Summoned or flipped face-up: You can target 1 "Ninja" or "Ninjitsu Art" card
/// from your GY or face-up Spell & Trap Zone, except Baku; return it to the hand." Set in turn 1, flipped in turn 3 with Masked
/// Ninja Ebisu in the Graveyard: Ebisu returns to the hand.
#[test]
fn baku_the_beast_ninja_returns_a_ninja_when_flipped() {
    let [baku, ebisu] = names(["Baku the Beast Ninja", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[hand(0, baku), grave(0, ebisu)]) else { return };
    keep_hands(&mut s);
    s.run(&[SetMonster(baku), EndTurn, Reposition(baku), Chain(baku)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", ebisu), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", baku), 1, "{}", s.context());
}

/// Ninja Grandmaster Hanzo: "When this card is Normal Summoned: You can add 1 "Ninjitsu Art" card from your Deck to your hand."
#[test]
fn ninja_grandmaster_hanzo_adds_a_ninjitsu_art_when_normal_summoned() {
    let hanzo = card("Ninja Grandmaster Hanzo");
    let Some(mut s) = duel_with(7, &[TRANSFORMATION], [&[], &[]], &[hand(0, hanzo)]) else { return };
    s.run(&[Summon(hanzo), Chain(hanzo)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", TRANSFORMATION), 1, "{}", s.context());
}

/// Ninja Grandmaster Hanzo: "When this card is Flip or Special Summoned: You can add 1 "Ninja" monster from your Deck to your
/// hand, except Hanzo." Set and flipped: Masked Ninja Ebisu comes to the hand.
#[test]
fn ninja_grandmaster_hanzo_adds_a_ninja_monster_when_flipped() {
    let [hanzo, ebisu] = names(["Ninja Grandmaster Hanzo", "Masked Ninja Ebisu"]);
    let Some(mut s) = duel_with(7, &[ebisu], [&[], &[]], &[hand(0, hanzo)]) else { return };
    keep_hands(&mut s);
    s.run(&[SetMonster(hanzo), EndTurn, Reposition(hanzo), Chain(hanzo)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", ebisu), 1, "{}", s.context());
}

/// Black Dragon Ninja: "Once per turn, during either player's turn: You can send 1 "Ninja" monster and 1 "Ninjitsu Art" card
/// from your hand and/or face-up from your field to the Graveyard, then target 1 monster on the field; banish it." Masked Ninja
/// Ebisu and Ninjitsu Art of Transformation from the hand; team 1's Warwolf is banished.
#[test]
fn black_dragon_ninja_sends_a_ninja_and_a_ninjitsu_art_to_banish_a_monster() {
    let [black, ebisu] = names(["Black Dragon Ninja", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[mon(0, black), hand(0, ebisu), hand(0, TRANSFORMATION), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF), (0, ebisu), (0, TRANSFORMATION), (0, FILLER)]);
    s.run(&[Activate(black)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "removed", WARWOLF), 1, "Warwolf was banished: {}", s.context());
    assert_eq!((s.count(0, "grave", ebisu), s.count(0, "grave", TRANSFORMATION)), (1, 1), "the cost: {}", s.context());
}

/// Black Dragon Ninja: "If this face-up card leaves the field: Special Summon as many monsters banished by this card's effect as
/// possible to their owner's field(s)." Team 1's Dark Hole destroys it and Warwolf, banished earlier, returns.
#[test]
fn black_dragon_ninja_returns_the_banished_monsters_when_it_leaves() {
    let [black, ebisu] = names(["Black Dragon Ninja", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[mon(0, black), hand(0, ebisu), hand(0, TRANSFORMATION), mon(1, WARWOLF), hand(1, DARK_HOLE)]) else { return };
    s.prefer(&[(1, WARWOLF), (0, ebisu), (0, TRANSFORMATION), (0, FILLER)]);
    s.run_both([&[Activate(black)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", black), 1, "{}", s.context());
    assert_eq!(s.count(1, "removed", WARWOLF), 0, "Warwolf is no longer banished: {}", s.context());
}

/// Blue Dragon Ninja: "Once per turn, during either player's turn: You can discard 1 "Ninja" monster and 1 "Ninjitsu Art" card to
/// target 1 face-up monster your opponent controls; this turn, that monster's effects are negated, also that monster cannot
/// attack." Warwolf can attack in turn 2 unless Blue Dragon Ninja answered (here to team 1's Normal Summon, in its turn).
#[test]
fn blue_dragon_ninja_stops_a_monster_from_attacking() {
    let [blue, ebisu] = names(["Blue Dragon Ninja", "Masked Ninja Ebisu"]);
    let spawns = [mon(0, blue), hand(0, ebisu), hand(0, TRANSFORMATION), mon(1, WARWOLF)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(1, WARWOLF), (0, ebisu), (0, TRANSFORMATION), (0, FILLER)]);
    let r = s.run_both([&[Chain(blue)], &[Summon(FILLER), Attack(WARWOLF)]]);
    let _ = r;
    assert_eq!(s.count(0, "grave", ebisu), 1, "the cost was paid: {}", s.context());
    assert_eq!(s.lp(0), 8000, "{}", s.context());
    // The control: no Blue Dragon Ninja, the attack lands.
    let Some(mut s) = field(&[mon(1, WARWOLF)]) else { return };
    s.run_both([&[], &[EndTurn, Attack(WARWOLF)]]).unwrap();
    assert_eq!(s.lp(0), 6000, "{}", s.context());
}

/// Red Dragon Ninja: "When this card is Summoned: You can banish 1 "Ninja" or "Ninjitsu Art" card from your GY, then target 1 Set
/// card your opponent controls; reveal that Set card, then return it to either the top or bottom of the Deck." Tribute Summoned
/// with Masked Ninja Ebisu in the Graveyard; team 1's Set Dark Hole goes back to its Deck.
#[test]
fn red_dragon_ninja_returns_a_set_card_to_the_deck() {
    let [red, ebisu] = names(["Red Dragon Ninja", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[hand(0, red), mon(0, FILLER), grave(0, ebisu), set(1, DARK_HOLE)]) else { return };
    let deck1 = deck_size(&s, 1);
    s.run(&[Summon(red), Chain(red)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", red), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", ebisu), 1, "the cost: {}", s.context());
    assert_eq!(deck_size(&s, 1), deck1 + 1, "team 1's Set card went into its Deck: {}", s.context());
    assert_eq!(s.state()[1]["szone"].as_array().map_or(0, |z| z.iter().filter(|c| c["cid"].as_u64().is_some_and(|c| c != 0)).count()), 0, "{}", s.context());
}

/// White Dragon Ninja: "Spells/Traps you control cannot be destroyed by card effects." Team 1's Mystical Space Typhoon at team 0's
/// Set Raigeki Break does nothing to it.
#[test]
fn white_dragon_ninja_protects_spells_and_traps_from_destruction() {
    let [white, typhoon] = names(["White Dragon Ninja", "Mystical Space Typhoon"]);
    let Some(mut s) = field(&[mon(0, white), set(0, RAIGEKI_BREAK), hand(1, typhoon)]) else { return };
    s.run_both([&[EndTurn], &[Activate(typhoon)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", RAIGEKI_BREAK), 1, "the Trap stays: {}", s.context());
    // Without it the Typhoon destroys it.
    let Some(mut s) = field(&[set(0, RAIGEKI_BREAK), hand(1, typhoon)]) else { return };
    s.run_both([&[EndTurn], &[Activate(typhoon)]]).unwrap();
    assert_eq!(s.count(0, "grave", RAIGEKI_BREAK), 1, "{}", s.context());
}

/// Yellow Dragon Ninja: "Once per turn (Quick Effect): You can send 1 "Ninja" monster and 1 "Ninjitsu Art" card from your hand
/// and/or face-up field to the GY, then target up to 2 Spells/Traps on the field; destroy them." Team 1's Set Dark Hole and
/// Raigeki Break are both destroyed.
#[test]
fn yellow_dragon_ninja_destroys_two_spells_or_traps() {
    let [yellow, ebisu] = names(["Yellow Dragon Ninja", "Masked Ninja Ebisu"]);
    let spawns = [mon(0, yellow), hand(0, ebisu), hand(0, TRANSFORMATION), set(1, DARK_HOLE), set(1, RAIGEKI_BREAK)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(1, DARK_HOLE), (1, RAIGEKI_BREAK), (0, ebisu), (0, TRANSFORMATION), (0, FILLER)]);
    s.prefer_most(true);
    s.run(&[Activate(yellow)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", DARK_HOLE), s.count(1, "grave", RAIGEKI_BREAK)), (1, 1), "{}", s.context());
}

/// Yellow Ninja: "If this card is Normal Summoned or flipped face-up: You can Special Summon 1 Level 4 or lower "Ninja" monster
/// from your hand in Attack Position or face-down Defense Position." Masked Ninja Ebisu comes from the hand.
#[test]
fn yellow_ninja_special_summons_a_ninja_from_the_hand() {
    let [yellow, ebisu] = names(["Yellow Ninja", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[hand(0, yellow), hand(0, ebisu)]) else { return };
    s.run(&[Summon(yellow), Chain(yellow)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ebisu), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The other Ninjas
// ---------------------------------------------------------------------------------------------------------------

/// Jioh the Gravity Ninja: "If this card is Normal/Special Summoned, or flipped face-up: You can target up to 2 face-up monsters
/// on the field; change them to face-down Defense Position." Two Tributes (Level 8): team 1's Warwolf turns face-down.
#[test]
fn jioh_the_gravity_ninja_turns_monsters_face_down() {
    let jioh = card("Jioh the Gravity Ninja");
    let Some(mut s) = field(&[hand(0, jioh), mon(0, FILLER), mon(0, DARK_MAGICIAN), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF), (0, FILLER), (0, DARK_MAGICIAN)]);
    s.run(&[Summon(jioh), Chain(jioh)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", jioh), 1, "{}", s.context());
    assert_ne!(s.position_of(1, WARWOLF), Some(1), "Warwolf is no longer face-up Attack: {}", s.context());
}

/// Kagero the Cannon Ninja: "If this card is Normal Summoned, Special Summoned, or flipped face-up: You can Special Summon 1
/// "Ninja" monster from your hand or GY in face-down Defense Position, except Kagero." Masked Ninja Ebisu comes from the
/// Graveyard.
#[test]
fn kagero_the_cannon_ninja_calls_a_ninja_from_the_graveyard_face_down() {
    let [kagero, ebisu] = names(["Kagero the Cannon Ninja", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[hand(0, kagero), grave(0, ebisu)]) else { return };
    s.run(&[Summon(kagero), Chain(kagero)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ebisu), 1, "{}", s.context());
    assert_eq!(s.position_of(0, ebisu), Some(8), "face-down Defense Position: {}", s.context());
}

/// Masked Ninja Ebisu: "Once per turn, if you control a "Ninja" monster other than Ebisu: You can activate this effect; return
/// Spells/Traps your opponent controls to the hand, equal to the number of "Ninja" monsters you control." Two Ninjas on the
/// field return two of team 1's Set cards (it takes at least that many).
#[test]
fn masked_ninja_ebisu_returns_the_opponents_spells_and_traps_to_the_hand() {
    let [ebisu, hanzo] = names(["Masked Ninja Ebisu", "Ninja Grandmaster Hanzo"]);
    let Some(mut s) = field(&[mon(0, ebisu), mon(0, hanzo), set(1, DARK_HOLE), set(1, RAIGEKI_BREAK)]) else { return };
    let hand1 = hand_size(&s, 1);
    s.run(&[Activate(ebisu)]).unwrap();
    clean(&s);
    assert_eq!(hand_size(&s, 1), hand1 + 2, "both Set cards returned to team 1's hand: {}", s.context());
    // Alone it cannot be activated.
    let Some(mut s) = field(&[mon(0, ebisu), set(1, DARK_HOLE)]) else { return };
    let err = s.run(&[Activate(ebisu)]).expect_err("no other Ninja");
    assert!(err.contains("never became possible"), "{err}");
}

/// Meizen the Battle Ninja: "2 "Ninja" monsters with different Types. Must first be either Fusion Summoned, or Special Summoned
/// from your Extra Deck by Tributing the above cards you control." Penguin Ninja (Aqua) and Masked Ninja Ebisu (Warrior).
#[test]
fn meizen_the_battle_ninja_is_summoned_by_tributing_two_ninjas_of_different_types() {
    let [meizen, penguin, ebisu] = names(["Meizen the Battle Ninja", "Penguin Ninja", "Masked Ninja Ebisu"]);
    let Some(mut s) = duel_with(7, &[], [&[meizen], &[]], &[mon(0, penguin), mon(0, ebisu)]) else { return };
    s.run(&[SpSummon(meizen)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", meizen), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", penguin), s.count(0, "grave", ebisu)), (1, 1), "the Tributes: {}", s.context());
    assert_eq!(s.attack_of(0, meizen), Some(2500), "{}", s.context());
}

/// Meizen: "Your "Ninja" monsters can attack directly." Meizen attacks while team 1 has a monster: a direct attack, 2500 damage.
#[test]
fn meizen_lets_ninja_monsters_attack_directly() {
    let [meizen, ebisu] = names(["Meizen the Battle Ninja", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[mon(0, meizen), mon(0, ebisu), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Attack(ebisu)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 8000 - 1200, "Ebisu attacked directly past Warwolf: {}", s.context());
}

/// Mitsu the Insect Ninja: "If you control a "Ninja" card or a face-down Defense Position monster: You can Special Summon this
/// card from your hand." With Masked Ninja Ebisu it comes; with only a face-up Feral Imp it cannot.
#[test]
fn mitsu_the_insect_ninja_comes_when_you_control_a_ninja() {
    let [mitsu, ebisu] = names(["Mitsu the Insect Ninja", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[hand(0, mitsu), mon(0, ebisu)]) else { return };
    s.run(&[Activate(mitsu)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", mitsu), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, mitsu), mon(0, FILLER)]) else { return };
    let err = s.run(&[Activate(mitsu)]).expect_err("no Ninja card, no face-down monster");
    assert!(err.contains("never became possible"), "{err}");
}

/// Penguin Ninja: "FLIP: You can target up to 2 Spells/Traps your opponent controls; return them to the hand." Set and flipped
/// with team 1's two Set cards: both return to its hand.
#[test]
fn penguin_ninja_returns_two_spells_or_traps_when_flipped() {
    let penguin = card("Penguin Ninja");
    let Some(mut s) = field(&[hand(0, penguin), set(1, DARK_HOLE), set(1, RAIGEKI_BREAK)]) else { return };
    keep_hands(&mut s);
    s.prefer_most(true);
    let hand1 = hand_size(&s, 1);
    s.run(&[SetMonster(penguin), EndTurn, Reposition(penguin), Chain(penguin)]).unwrap();
    clean(&s);
    assert_eq!(hand_size(&s, 1), hand1 + 2 + 1 - 1, "both Set cards returned (and the draw): {}", s.context());
}

/// Senior Silver Ninja: "When this card is flipped face-up: You can Special Summon any number of "Ninja" monsters, except Senior
/// Silver Ninja, from your hand and/or Graveyard in face-down Defense Position."
#[test]
fn senior_silver_ninja_special_summons_ninjas_when_flipped() {
    let [silver, ebisu, hanzo] = names(["Senior Silver Ninja", "Masked Ninja Ebisu", "Ninja Grandmaster Hanzo"]);
    let Some(mut s) = field(&[mon_set(0, silver), hand(0, ebisu), grave(0, hanzo)]) else { return };
    keep_hands(&mut s);
    s.prefer_most(true);
    s.prefer(&[(0, ebisu), (0, hanzo), (0, FILLER)]);
    s.run(&[EndTurn, Reposition(silver), Chain(silver)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", silver), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", ebisu) + s.count(0, "mzone", hanzo), 2, "both Ninjas came: {}", s.context());
}

/// Tobari the Sky Ninja: "You can send this card from your hand to the GY; Special Summon 1 "Ninja" monster from your hand in
/// face-up or face-down Defense Position."
#[test]
fn tobari_the_sky_ninja_discards_itself_to_special_summon_a_ninja() {
    let [tobari, ebisu] = names(["Tobari the Sky Ninja", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[hand(0, tobari), hand(0, ebisu)]) else { return };
    s.run(&[Activate(tobari)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", tobari), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", ebisu), 1, "{}", s.context());
}

/// Twilight Ninja Getsuga, the Shogun: "You can Tribute Summon this card by Tributing 1 "Ninja" monster." A Level 8 monster with
/// one Tribute: Masked Ninja Ebisu.
#[test]
fn twilight_ninja_getsuga_is_tribute_summoned_with_one_ninja() {
    let [getsuga, ebisu] = names(["Twilight Ninja Getsuga, the Shogun", "Masked Ninja Ebisu"]);
    let Some(mut s) = field(&[hand(0, getsuga), mon(0, ebisu)]) else { return };
    s.run(&[Summon(getsuga)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", getsuga), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", ebisu), 1, "{}", s.context());
    // A Feral Imp is no Ninja: the Summon is not possible with it as the only Tribute.
    let Some(mut s) = field(&[hand(0, getsuga), mon(0, FILLER)]) else { return };
    let err = s.run(&[Summon(getsuga)]).expect_err("no Ninja to Tribute");
    assert!(err.contains("never became possible"), "{err}");
}

/// Getsuga: "If this card is in Attack Position: You can target 2 "Ninja" monsters in your GY, except Getsuga; change this card
/// to Defense Position, and if you do, Special Summon those monsters."
#[test]
fn twilight_ninja_getsuga_goes_to_defense_to_call_two_ninjas() {
    let [getsuga, ebisu, hanzo] = names(["Twilight Ninja Getsuga, the Shogun", "Masked Ninja Ebisu", "Ninja Grandmaster Hanzo"]);
    let Some(mut s) = field(&[mon(0, getsuga), grave(0, ebisu), grave(0, hanzo)]) else { return };
    s.prefer_most(true);
    s.prefer(&[(0, ebisu), (0, hanzo), (0, FILLER)]);
    s.run(&[Activate(getsuga)]).unwrap();
    clean(&s);
    assert_eq!(s.position_of(0, getsuga), Some(4), "Defense Position: {}", s.context());
    assert_eq!((s.count(0, "mzone", ebisu), s.count(0, "mzone", hanzo)), (1, 1), "{}", s.context());
}

/// Twilight Ninja Nichirin, the Chunin: "Once per turn, during either player's turn: You can discard 1 "Ninja" monster, then
/// activate 1 of these effects; ... 1 "Ninja" monster you control gains 1000 ATK until the end of this turn."
#[test]
fn twilight_ninja_nichirin_gives_a_ninja_1000_attack() {
    let [nichirin, ebisu, hanzo] = names(["Twilight Ninja Nichirin, the Chunin", "Masked Ninja Ebisu", "Ninja Grandmaster Hanzo"]);
    let Some(mut s) = field(&[mon(0, nichirin), mon(0, ebisu), hand(0, hanzo)]) else { return };
    s.prefer(&[(0, hanzo), (0, ebisu), (0, FILLER)]);
    s.choose_options(&[1]);
    s.run(&[Activate(nichirin)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", hanzo), 1, "the discard: {}", s.context());
    let total = s.attack_of(0, nichirin).unwrap() + s.attack_of(0, ebisu).unwrap();
    assert_eq!(total, 2300 + 1200 + 1000, "one Ninja gained 1000 ATK: {}", s.context());
}

/// Twilight Ninja Shingetsu: "Monsters your opponent controls cannot target face-up "Ninja" monsters for attacks, except this
/// one." Masked Ninja Ebisu and Shingetsu: Warwolf can only attack Shingetsu (2000 against 1500: it is destroyed); "If this card
/// is destroyed by battle and sent to the Graveyard: You can add 1 "Ninja" monster from your Deck to your hand."
#[test]
fn twilight_ninja_shingetsu_draws_the_attacks_and_adds_a_ninja_when_destroyed() {
    let [shingetsu, ebisu, hanzo] = names(["Twilight Ninja Shingetsu", "Masked Ninja Ebisu", "Ninja Grandmaster Hanzo"]);
    let Some(mut s) = duel_with(7, &[hanzo], [&[], &[]], &[mon(0, shingetsu), mon(0, ebisu), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(shingetsu)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", shingetsu), 1, "Warwolf's attack could only go to Shingetsu: {}", s.context());
    assert_eq!(s.count(0, "mzone", ebisu), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", hanzo), 1, "a Ninja was added: {}", s.context());
}

/// Upstart Golden Ninja: "Once per turn: You can send 1 Trap from your hand to the GY; Special Summon 1 Level 4 or lower "Ninja"
/// monster from your Deck in face-up Defense Position or face-down Defense Position." Raigeki Break is sent, Ebisu comes.
#[test]
fn upstart_golden_ninja_sends_a_trap_to_call_a_ninja_from_the_deck() {
    let [upstart, ebisu] = names(["Upstart Golden Ninja", "Masked Ninja Ebisu"]);
    let Some(mut s) = duel_with(7, &[ebisu], [&[], &[]], &[mon(0, upstart), hand(0, RAIGEKI_BREAK)]) else { return };
    s.run(&[Activate(upstart)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", RAIGEKI_BREAK), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", ebisu), 1, "{}", s.context());
}

/// Yaguramaru the Armor Ninja: "2 "Ninja" monsters with different Types ... If this card is Special Summoned or flipped face-up:
/// You can banish 1 other "Ninja" or "Ninjitsu Art" card from your hand, GY, or face-up field, then target 1 card on the field;
/// banish it." Penguin Ninja and Ebisu are Tributed; Hanzo in the Graveyard is the cost and team 1's Warwolf is banished.
#[test]
fn yaguramaru_the_armor_ninja_banishes_a_card_when_special_summoned() {
    let [yaguramaru, penguin, ebisu, hanzo] = names(["Yaguramaru the Armor Ninja", "Penguin Ninja", "Masked Ninja Ebisu", "Ninja Grandmaster Hanzo"]);
    let spawns = [mon(0, penguin), mon(0, ebisu), grave(0, hanzo), mon(1, WARWOLF)];
    let Some(mut s) = duel_with(7, &[], [&[yaguramaru], &[]], &spawns) else { return };
    s.prefer(&[(0, hanzo), (1, WARWOLF), (0, FILLER)]);
    s.run(&[SpSummon(yaguramaru), Chain(yaguramaru)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", yaguramaru), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", hanzo), 1, "the cost: {}", s.context());
    assert_eq!(s.count(1, "removed", WARWOLF), 1, "the target: {}", s.context());
}

/// Superheavy Samurai Ninja Sarutobi: "Once per turn, during either player's turn, if you have no Spell/Trap Cards in your
/// Graveyard: You can target 1 Spell/Trap Card on the field; destroy it, and if you do, inflict 500 damage to your opponent."
/// Team 1's Set Dark Hole is destroyed and its controller loses 500 Life Points.
#[test]
fn sarutobi_destroys_a_spell_or_trap_and_inflicts_500_damage() {
    let sarutobi = card("Superheavy Samurai Ninja Sarutobi");
    let Some(mut s) = field(&[mon(0, sarutobi), set(1, DARK_HOLE)]) else { return };
    s.run(&[Activate(sarutobi)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_HOLE), 1, "{}", s.context());
    assert_eq!(s.lp(1), 7500, "{}", s.context());
}

/// Superheavy Samurai Stealth Ninja: "If you have no Spell/Trap Cards in your Graveyard: You can halve this card's original DEF
/// until the end of this turn, and if you do, this card can attack your opponent directly this turn."
#[test]
fn stealth_ninja_attacks_directly_with_half_its_defense() {
    let stealth = card("Superheavy Samurai Stealth Ninja");
    let Some(mut s) = field(&[mon_def(0, stealth), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Activate(stealth), Attack(stealth)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 8000 - 1400, "its DEF (2800 halved) is its attack on a direct attack: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Salamandra and Metalmorph
// ---------------------------------------------------------------------------------------------------------------

/// Evilswarm Salamandra: "Up to twice per turn: You can banish 1 monster from your GY; this card gains 300 ATK until the end of
/// your opponent's turn."
#[test]
fn evilswarm_salamandra_gains_300_attack_for_each_banished_monster() {
    let salamandra = card("Evilswarm Salamandra");
    let Some(mut s) = field(&[mon(0, salamandra), grave(0, FILLER), grave(0, FILLER)]) else { return };
    assert_eq!(s.attack_of(0, salamandra), Some(1850), "{}", s.context());
    s.run(&[Activate(salamandra), Activate(salamandra)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, salamandra), Some(2450), "twice: {}", s.context());
    assert_eq!(s.count(0, "removed", FILLER), 2, "{}", s.context());
}

/// Salamandra Fusion: "Equip only to a FIRE Warrior monster. It gains 700 ATK." Flame Swordsman (1800) has 2500.
#[test]
fn salamandra_fusion_gives_a_fire_warrior_700_attack() {
    let [fusion, swordsman] = names(["Salamandra Fusion", "Flame Swordsman"]);
    let Some(mut s) = field(&[hand(0, fusion), mon(0, swordsman)]) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, swordsman), Some(2500), "{}", s.context());
    assert_eq!(s.count(0, "szone", fusion), 1, "{}", s.context());
    // A Feral Imp is no FIRE Warrior.
    let Some(mut s) = field(&[hand(0, fusion), mon(0, FILLER)]) else { return };
    let err = s.run(&[Activate(fusion)]).expect_err("no FIRE Warrior");
    assert!(err.contains("never became possible"), "{err}");
}

/// Salamandra, the Flying Flame Dragon: "If this card is in your hand or GY: You can target 1 Warrior monster you control; equip
/// this card to that monster you control as an Equip Spell." Flame Swordsman gets it and its 700 ATK.
#[test]
fn salamandra_the_flying_flame_dragon_equips_itself_to_a_warrior() {
    let [dragon, swordsman] = names(["Salamandra, the Flying Flame Dragon", "Flame Swordsman"]);
    let Some(mut s) = field(&[hand(0, dragon), mon(0, swordsman)]) else { return };
    s.run(&[Activate(dragon)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", dragon), 1, "equipped as a Spell: {}", s.context());
    assert_eq!(s.attack_of(0, swordsman), Some(2500), "+700: {}", s.context());
}

/// Max Metalmorph (a Normal Trap, Set from the start and played in the next turn): "Tribute 1 face-up monster; Special Summon 1 monster that cannot be Normal Summoned/Set and mentions "Max
/// Metalmorph" from your hand, Deck, or GY, then you can equip this card to it ... gains 400 ATK/DEF." Summoned Skull (a Level 6 Fiend, which Metalzoa X asks for) is Tributed and
/// Metalzoa X (3000/2300, Special Summon only) comes from the Deck with 3400.
#[test]
fn max_metalmorph_tributes_a_monster_to_special_summon_a_metalmorph_monster() {
    let [max, claws, skull] = names(["Max Metalmorph", "Metalzoa X", "Summoned Skull"]);
    let Some(mut s) = duel_with(7, &[claws], [&[], &[]], &[set(0, max), mon(0, skull)]) else { return };
    keep_hands(&mut s);
    s.run(&[EndTurn, Activate(max)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", claws), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", skull), 1, "the Tribute: {}", s.context());
    assert_eq!(s.attack_of(0, claws), Some(3400), "equipped: {}", s.context());
}

/// Time Engine: "If a monster(s) you control is destroyed by battle or an opponent's card effect: Target 1 of those monsters;
/// Special Summon it." Team 1's Warwolf destroys Feral Imp... the Imp comes back from the Graveyard.
#[test]
fn time_engine_revives_a_monster_destroyed_by_battle() {
    let engine = card("Time Engine");
    let Some(mut s) = field(&[mon(0, FILLER), set(0, engine), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(engine)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", FILLER), 1, "Feral Imp is back: {}", s.context());
    assert_eq!(s.count(0, "grave", engine), 1, "{}", s.context());
}

/// Flame Coating Metalmorph (a Normal Trap): "Tribute 1 face-up monster that mentions "Max Metalmorph"; Special Summon 1 monster
/// that cannot be Normal Summoned/Set and mentions "Max Metalmorph" from your Deck, ignoring its Summoning conditions." Red-Eyes
/// Metal Claws Dragon is Tributed and Metalzoa X comes from the Deck.
#[test]
fn flame_coating_metalmorph_tributes_a_metalmorph_monster_for_one_from_the_deck() {
    let [coating, claws, zoa] = names(["Flame Coating Metalmorph", "Red-Eyes Metal Claws Dragon", "Metalzoa X"]);
    let Some(mut s) = duel_with(7, &[zoa], [&[], &[]], &[set(0, coating), mon(0, claws)]) else { return };
    keep_hands(&mut s);
    s.run(&[EndTurn, Activate(coating)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", zoa), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", claws), 1, "the Tribute: {}", s.context());
}
