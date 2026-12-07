//! DM/GX/5D's archetype batch 15 (rows 6789-6805 of engine/added/cards.tsv): the printed cards of the Amazoness archetype.
//! Printed cards, so every duel plays with the anime versions off (`Scenario::start_field`); each effect goes through the
//! real core with both seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: all 17 cards, among them the 17 the per-card fuzz flagged (its random play seldom drew the Fusion Summons, the Set
//! cards or the hand effects), each by the effect a player would use; the second effects of Amazoness Onslaught (banish after
//! battle, return from the GY) and Amazoness Secret Arts (from the GY), and Amazoness Hall's Lifegain on a Special Summon,
//! are not driven. Damage cards for infinite_lp.rs: none. A search target in the Deck sits below eight Feral Imps (`field_d`),
//! or the opening draws take it.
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

const DARK_HOLE: u16 = 4342;
const POLYMERIZATION: u16 = 4837;

fn names<const N: usize>(n: [&str; N]) -> [u16; N] { n.map(card) }
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }
fn mon_set(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterSet, cid } }
/// A Deck card below the opening draws (eight Feral Imps are given on top of it).
fn indeck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn field_d(spawns: &[Spawn]) -> Option<Scenario> {
    let mut all: Vec<Spawn> = std::iter::repeat_with(|| indeck(0, FILLER)).take(8).collect();
    all.extend_from_slice(spawns);
    field(&all)
}
fn deck_of(cards: &[u16]) -> Vec<u16> { cards.to_vec() }


/// Amazoness Call: "Take 1 "Amazoness" card from your Deck, except "Amazoness Call", and either add it to your hand or send it to
/// the GY." The card leaves the Deck for the hand or the Graveyard.
#[test]
fn amazoness_call_takes_an_amazoness_card_from_the_deck() {
    let [call, spy] = names(["Amazoness Call", "Amazoness Spy"]);
    let Some(mut s) = field_d(&[hand(0, call), indeck(0, spy)]) else { return };
    s.run(&[Activate(call)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", spy) + s.count(0, "grave", spy), 1, "{}", s.context());
}

/// Amazoness Princess: "If this card is Normal or Special Summoned: You can add 1 "Amazoness" Spell/Trap from your Deck to your
/// hand." Amazoness Hot Spring comes to the hand.
#[test]
fn amazoness_princess_adds_an_amazoness_spell_or_trap() {
    let [princess, spring] = names(["Amazoness Princess", "Amazoness Hot Spring"]);
    let Some(mut s) = field_d(&[hand(0, princess), indeck(0, spring)]) else { return };
    s.run(&[Summon(princess), Chain(princess)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", spring), 1, "{}", s.context());
}

/// Amazoness Baby Tiger: "If an "Amazoness" monster is Normal or Special Summoned to your field while this card is in your hand
/// or GY: You can Special Summon this card." Amazoness Scouts is Summoned; Baby Tiger comes from the hand.
#[test]
fn amazoness_baby_tiger_answers_an_amazoness_summon() {
    let [tiger, scouts] = names(["Amazoness Baby Tiger", "Amazoness Scouts"]);
    let Some(mut s) = field(&[hand(0, tiger), hand(0, scouts)]) else { return };
    s.run(&[Summon(scouts), Chain(tiger)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", tiger), 1, "{}", s.context());
}

/// Amazoness Spy: "You can reveal 1 other "Amazoness" monster in your hand; Special Summon this card from your hand."
#[test]
fn amazoness_spy_calls_itself_by_showing_an_amazoness_monster() {
    let [spy, scouts] = names(["Amazoness Spy", "Amazoness Scouts"]);
    let Some(mut s) = field(&[hand(0, spy), hand(0, scouts)]) else { return };
    s.run(&[Activate(spy)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", spy), 1, "{}", s.context());
}

/// Amazoness War Chief: "If you control no monsters, or only "Amazoness" monsters: You can Special Summon this card from your
/// hand. If this card is Normal or Special Summoned: You can Set 1 "Amazoness" Spell/Trap or 1 "Polymerization" directly from your
/// Deck." Polymerization is Set.
#[test]
fn amazoness_war_chief_sets_polymerization_from_the_deck() {
    let chief = card("Amazoness War Chief");
    let Some(mut s) = field_d(&[hand(0, chief), indeck(0, POLYMERIZATION)]) else { return };
    s.run(&[Activate(chief), Chain(chief)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", chief), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", POLYMERIZATION), 1, "{}", s.context());
}

/// Amazoness Spiritualist: "If this card is in your hand or GY: You can target 1 "Amazoness" card you control; return it to the
/// hand, and if you do, Special Summon this card. If this card is Special Summoned: You can add 1 "Polymerization" from your Deck."
#[test]
fn amazoness_spiritualist_swaps_with_a_card_and_adds_polymerization() {
    let [spiritualist, scouts] = names(["Amazoness Spiritualist", "Amazoness Scouts"]);
    let Some(mut s) = field_d(&[hand(0, spiritualist), mon(0, scouts), indeck(0, POLYMERIZATION)]) else { return };
    s.run(&[Activate(spiritualist), Chain(spiritualist)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", spiritualist), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", scouts), 1, "returned: {}", s.context());
    assert_eq!(s.count(0, "hand", POLYMERIZATION), 1, "{}", s.context());
}

/// Amazoness Scouts: "(Quick Effect): You can Tribute this card; this turn, neither player can target "Amazoness" monsters you
/// currently control with monster effects, also they cannot be destroyed by card effects."
#[test]
fn amazoness_scouts_tributes_itself_to_protect_the_others() {
    let [scouts, spy] = names(["Amazoness Scouts", "Amazoness Spy"]);
    let Some(mut s) = field(&[mon(0, scouts), mon(0, spy)]) else { return };
    s.run(&[Activate(scouts)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", scouts), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", spy), 1, "{}", s.context());
}

/// Amazoness Secret Arts: "Fusion Summon 1 "Amazoness" Fusion Monster from your Extra Deck, using monsters from your hand or
/// field." Baby Tiger (named Amazoness Tiger on the field) and Scouts make Amazoness Pet Liger.
#[test]
fn amazoness_secret_arts_fusion_summons_a_pet_liger() {
    let [arts, tiger, scouts, liger] = names(["Amazoness Secret Arts", "Amazoness Baby Tiger", "Amazoness Scouts", "Amazoness Pet Liger"]);
    let Some(mut s) = duel_with(7, &[], [&[liger], &[]], &[hand(0, arts), mon(0, tiger), mon(0, scouts)]) else { return };
    s.run(&[Activate(arts)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", liger), 1, "{}", s.context());
}

/// Amazoness Heirloom: "Equip only to an "Amazoness" monster. The first time the equipped monster would be destroyed by battle
/// each turn, it is not destroyed. After damage calculation, if the equipped monster attacked a monster: Destroy the attacked
/// monster." Scouts (500) attacks Warwolf (2000): Warwolf is destroyed, Scouts survives.
#[test]
fn amazoness_heirloom_destroys_the_attacked_monster_and_protects_its_bearer() {
    let [heirloom, scouts] = names(["Amazoness Heirloom", "Amazoness Scouts"]);
    let Some(mut s) = field(&[hand(0, heirloom), mon(0, scouts), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[Activate(heirloom), EndTurn, Attack(scouts)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", scouts), 1, "{}", s.context());
}

/// Amazoness Shamanism (a Normal Trap): "Destroy all "Amazoness" monsters you control, then, you can Special Summon Level 4 or
/// lower "Amazoness" monsters from your GY in face-up Defense Position, up to the number of monsters destroyed."
#[test]
fn amazoness_shamanism_destroys_the_amazoness_to_call_from_the_graveyard() {
    let [shamanism, scouts, tiger] = names(["Amazoness Shamanism", "Amazoness Scouts", "Amazoness Baby Tiger"]);
    let Some(mut s) = field(&[set(0, shamanism), mon(0, scouts), grave(0, tiger)]) else { return };
    s.prefer(&[(0, tiger)]);
    s.run(&[EndTurn, Activate(shamanism)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", scouts), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", tiger), 1, "{}", s.context());
}

/// Amazoness Hot Spring (a Continuous Trap): "When this card is activated: You can take 1 "Amazoness" monster from your Deck, and
/// either add it to your hand or (if it is a Pendulum Monster) place it in your Pendulum Zone."
#[test]
fn amazoness_hot_spring_adds_an_amazoness_monster_when_activated() {
    let [spring, spy] = names(["Amazoness Hot Spring", "Amazoness Spy"]);
    let Some(mut s) = field_d(&[set(0, spring), indeck(0, spy)]) else { return };
    s.prefer(&[(0, spy)]);
    s.run(&[EndTurn, Activate(spring)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", spy), 1, "{}", s.context());
}

/// Amazoness Hall (a Continuous Trap): "When this card is activated: You can take 1 "Amazoness" monster from your GY or your
/// face-up Extra Deck, and either add it to your hand or (if it is a Pendulum Monster) place it in your Pendulum Zone."
#[test]
fn amazoness_hall_adds_an_amazoness_monster_of_the_graveyard() {
    let [hall, spy] = names(["Amazoness Hall", "Amazoness Spy"]);
    let Some(mut s) = field(&[set(0, hall), grave(0, spy)]) else { return };
    s.run(&[EndTurn, Activate(hall)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", spy), 1, "{}", s.context());
}

/// Amazoness Onslaught (a Continuous Trap): "Once per turn, during the Battle Phase: You can Special Summon 1 "Amazoness"
/// monster from your hand, and if you do, it gains 500 ATK until the end of this turn."
#[test]
fn amazoness_onslaught_calls_an_amazoness_in_the_battle_phase() {
    let [onslaught, spy, scouts] = names(["Amazoness Onslaught", "Amazoness Spy", "Amazoness Scouts"]);
    let Some(mut s) = field(&[up(0, onslaught), hand(0, spy), mon(0, scouts)]) else { return };
    keep_hands(&mut s);
    s.run(&[BattleActivate(onslaught, "")]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", spy), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, spy), Some(1300), "800 + 500: {}", s.context());
}

/// Amazoness Empress: "Amazoness Queen" + 1 "Amazoness" monster. Princess is named Amazoness Queen on the field; Polymerization.
#[test]
fn amazoness_empress_is_fusion_summoned_with_a_princess_as_the_queen() {
    let [empress, princess, scouts] = names(["Amazoness Empress", "Amazoness Princess", "Amazoness Scouts"]);
    let Some(mut s) = duel_with(7, &[], [&[empress], &[]], &[hand(0, POLYMERIZATION), mon(0, princess), mon(0, scouts)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", empress), 1, "{}", s.context());
}

/// Amazoness Pet Liger King: "1 Level 5 or higher "Amazoness" monster + 1 "Amazoness" monster." War Chief (Level 5) and Scouts.
#[test]
fn amazoness_pet_liger_king_is_fusion_summoned_with_a_level_five_amazoness() {
    let [king, chief, scouts] = names(["Amazoness Pet Liger King", "Amazoness War Chief", "Amazoness Scouts"]);
    let Some(mut s) = duel_with(7, &[], [&[king], &[]], &[hand(0, POLYMERIZATION), mon(0, chief), mon(0, scouts)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", king), 1, "{}", s.context());
}

/// Amazoness Augusta: "1 "Amazoness" Fusion Monster + 1 "Amazoness" monster; if Fusion Summoned: You can Special Summon 1
/// "Amazoness" monster from your Deck." Pet Liger and Scouts by Polymerization; Spy comes from the Deck.
#[test]
fn amazoness_augusta_calls_an_amazoness_when_fusion_summoned() {
    let [augusta, liger, scouts, spy] = names(["Amazoness Augusta", "Amazoness Pet Liger", "Amazoness Scouts", "Amazoness Spy"]);
    let Some(mut s) = augusta_duel(augusta, liger, scouts, spy) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", augusta), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", spy), 1, "Spy came from the Deck: {}", s.context());
}

/// A duel with Augusta in the Extra Deck, Polymerization in hand, Pet Liger and Scouts on the field, Spy below the opening draws.
fn augusta_duel(augusta: u16, liger: u16, scouts: u16, spy: u16) -> Option<Scenario> {
    let mut sp: Vec<Spawn> = std::iter::repeat_with(|| indeck(0, FILLER)).take(8).collect();
    sp.extend([hand(0, POLYMERIZATION), mon(0, liger), mon(0, scouts), indeck(0, spy)]);
    duel_with(7, &[], [&[augusta], &[]], &sp)
}

/// Amazoness Spy: "When this card is destroyed by battle and sent to the GY: You can target 1 "Amazoness" monster in your GY,
/// except "Amazoness Spy"; return it to the hand, or shuffle it into the Deck." Warwolf destroys Spy; Scouts returns.
#[test]
fn amazoness_spy_returns_an_amazoness_when_destroyed_by_battle() {
    let [spy, scouts] = names(["Amazoness Spy", "Amazoness Scouts"]);
    let Some(mut s) = field(&[mon(0, spy), grave(0, scouts), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Chain(spy)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", spy), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", scouts) + s.count(0, "deck", scouts), 1, "{}", s.context());
}
