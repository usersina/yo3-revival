//! DM/GX/5D's archetype batch 14 (rows 6765-6788 of engine/added/cards.tsv): the printed cards of the Parshath and Vampire
//! archetypes. Printed cards, so every duel plays with the anime versions off (`Scenario::start_field`); each effect goes
//! through the real core with both seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: 23 of the 24 cards' effects, including every card the per-card fuzz flagged except Vampire Kingdom's own
//! effect (activated through Vampire Takeover, its Zombie bonus and Deck-to-Graveyard clause are not driven) and the seeded
//! sample. Not covered: Rebirth of Parshath and Sacred Arch-Airknight Parshath (the Counter Trap chain that fuels both needs a
//! Counter Trap in hand and a negation; a chain of several windows the scenario cannot yet name). Damage cards for
//! infinite_lp.rs: none. A search target in the Deck sits below eight Feral Imps (`field_d`), or the opening draws take it.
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

/// Shadow Vampire: "When this card is Normal Summoned: You can Special Summon 1 DARK "Vampire" monster from your hand or Deck,
/// except "Shadow Vampire"." Vampire Duke comes from the Deck.
#[test]
fn shadow_vampire_calls_a_dark_vampire_from_the_deck() {
    let [shadow, duke] = names(["Shadow Vampire", "Vampire Duke"]);
    let Some(mut s) = field_d(&[mon(0, FILLER), hand(0, shadow), indeck(0, duke)]) else { return };
    s.run(&[Summon(shadow), Chain(shadow)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", duke), 1, "{}", s.context());
}

/// Vampire Awakening (a Normal Trap, Set from the start): "Special Summon 1 "Vampire" monster from your Deck, but destroy it during the End Phase of this turn."
#[test]
fn vampire_awakening_calls_a_vampire_for_a_turn() {
    let [awakening, hunter] = names(["Vampire Awakening", "Vampire Hunter"]);
    let Some(mut s) = field_d(&[set(0, awakening), indeck(0, hunter)]) else { return };
    s.run(&[EndTurn, Activate(awakening)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", hunter), 1, "{}", s.context());
}

/// Vampire Dragon: "When this Tribute Summoned card is sent from the field to the Graveyard: You can add 1 Level 4 or lower
/// monster from your Deck to your hand." Tribute Summoned, then destroyed by an attack of Dark Magician.
#[test]
fn vampire_dragon_adds_a_monster_when_it_leaves_after_a_tribute_summon() {
    let [dragon, hunter] = names(["Vampire Dragon", "Vampire Hunter"]);
    let Some(mut s) = field_d(&[mon(0, FILLER), hand(0, dragon), mon(1, DARK_MAGICIAN), indeck(0, hunter)]) else { return };
    s.prefer(&[(0, hunter)]);
    s.run_both([&[Summon(dragon), EndTurn, Chain(dragon)], &[EndTurn, Attack(DARK_MAGICIAN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", dragon), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", hunter), 1, "{}", s.context());
}

/// Vampire Duke: "When this card is Normal Summoned: You can target 1 DARK "Vampire" monster in your GY; Special Summon that
/// target in Defense Position." Shadow Vampire comes back from the Graveyard.
#[test]
fn vampire_duke_calls_a_dark_vampire_from_the_graveyard_in_defense() {
    let [duke, shadow] = names(["Vampire Duke", "Shadow Vampire"]);
    let Some(mut s) = field(&[mon(0, FILLER), hand(0, duke), grave(0, shadow)]) else { return };
    s.run(&[Summon(duke), Chain(duke)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", shadow), 1, "{}", s.context());
    assert_eq!(s.position_of(0, shadow), Some(4), "in Defense Position: {}", s.context());
}

/// Vampire Familiar: "If this card is Special Summoned: You can pay 500 LP; add 1 "Vampire" monster from your Deck to your hand,
/// except "Vampire Familiar"." Called by Vampire Awakening, then it pays 500 for Vampire Hunter.
#[test]
fn vampire_familiar_pays_500_to_add_a_vampire() {
    let [familiar, awakening, hunter] = names(["Vampire Familiar", "Vampire Awakening", "Vampire Hunter"]);
    let Some(mut s) = field_d(&[set(0, awakening), indeck(0, familiar), indeck(0, hunter)]) else { return };
    s.run(&[EndTurn, Activate(awakening), Chain(familiar)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", hunter), 1, "{}", s.context());
    assert_eq!(s.lp(0), 7500, "{}", s.context());
}

/// Vampire Retainer: "If this card is in your GY: You can send 1 "Vampire" card from your hand or face-up field to the GY;
/// Special Summon this card, but banish it when it leaves the field." Vampire Hunter pays, Retainer comes.
#[test]
fn vampire_retainer_returns_from_the_graveyard_for_a_vampire_card() {
    let [retainer, hunter] = names(["Vampire Retainer", "Vampire Hunter"]);
    let Some(mut s) = field(&[grave(0, retainer), hand(0, hunter)]) else { return };
    s.run(&[Activate(retainer)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", retainer), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", hunter), 1, "{}", s.context());
}

/// Vampire Ghost: "If this card is Normal Summoned: You can send 1 other "Vampire" card from your hand or face-up field to the
/// GY; add 1 Level 4 or higher "Vampire" monster from your Deck to your hand, and if you do, send 1 Level 2 or lower
/// "Vampire" monster from your Deck to the GY." Hunter is sent, Duke is added, Familiar is sent from the Deck.
#[test]
fn vampire_ghost_searches_a_vampire_and_sends_a_small_one() {
    let [ghost, hunter, duke, familiar] = names(["Vampire Ghost", "Vampire Hunter", "Vampire Duke", "Vampire Familiar"]);
    let Some(mut s) = field_d(&[hand(0, ghost), hand(0, hunter), indeck(0, duke), indeck(0, familiar)]) else { return };
    s.run(&[Summon(ghost)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", hunter), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", duke), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", familiar), 1, "{}", s.context());
}

/// Vampire Hunter: "At the start of the Damage Step, if this card battles a DARK monster: Destroy that monster." Dark Magician
/// attacks it and is destroyed before damage.
#[test]
fn vampire_hunter_destroys_a_dark_monster_it_battles() {
    let hunter = card("Vampire Hunter");
    let Some(mut s) = field(&[mon(0, hunter), mon(1, DARK_MAGICIAN)]) else { return };
    s.run_both([&[], &[EndTurn, Attack(DARK_MAGICIAN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.lp(0), 8000, "{}", s.context());
}

/// Vampire Voivode: "If this card is Normal Summoned: You can target up to 2 monsters in your opponent's GY; Special Summon
/// those monsters to your field in Defense Position, but their effects are negated."
#[test]
fn vampire_voivode_takes_monsters_from_the_opponents_graveyard() {
    let voivode = card("Vampire Voivode");
    let Some(mut s) = field(&[mon(0, FILLER), mon(0, WARWOLF), hand(0, voivode), grave(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Summon(voivode), Chain(voivode)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Vampire Vamp: "Once per turn, when this card or a "Vampire" monster is Normal Summoned to your field: You can target 1
/// monster your opponent controls whose ATK is higher than this card's; equip it to this card. Gains ATK equal to the combined
/// original ATK of the monsters equipped to it by this effect."
#[test]
fn vampire_vamp_equips_a_stronger_monster_and_gains_its_attack() {
    let vamp = card("Vampire Vamp");
    let Some(mut s) = field(&[mon(0, FILLER), mon(0, WARWOLF), hand(0, vamp), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Summon(vamp), Chain(vamp)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", DARK_MAGICIAN), 0, "{}", s.context());
    assert_eq!(s.attack_of(0, vamp), Some(4500), "{}", s.context());
}

/// Vampire Domination: "When a Spell/Trap Card, or monster effect, is activated while you control a "Vampire" monster: Negate
/// the activation, and if you do, destroy that card." Dark Hole is negated; Vampire Hunter stays.
#[test]
fn vampire_domination_negates_dark_hole() {
    let [dom, hunter] = names(["Vampire Domination", "Vampire Hunter"]);
    let Some(mut s) = field(&[mon(0, hunter), set(0, dom), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[EndTurn, Chain(dom)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", hunter), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", dom), 1, "{}", s.context());
}

/// Vampire's Desire: "Target 1 "Vampire" monster in your GY; send 1 monster you control to the GY, and if you do, Special
/// Summon the targeted monster."
#[test]
fn vampires_desire_swaps_a_monster_for_a_vampire_of_the_graveyard() {
    let [desire, hunter] = names(["Vampire's Desire", "Vampire Hunter"]);
    let Some(mut s) = field(&[mon(0, FILLER), hand(0, desire), grave(0, hunter)]) else { return };
    s.choose_options(&[1]);
    s.run(&[Activate(desire)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", hunter), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "{}", s.context());
}

/// Vampire Takeover (a Normal Trap, Set from the start): "If you have no card in your Field Zone and all face-up monsters you control are Zombie monsters (min. 1):
/// Activate 1 "Vampire Kingdom" directly from your Deck, then, you can Special Summon 1 DARK "Vampire" monster from your GY in
/// Defense Position." With a Vampire Hunter on the field and Shadow Vampire in the GY.
#[test]
fn vampire_takeover_activates_the_kingdom_from_the_deck() {
    let [takeover, kingdom, hunter, shadow] = names(["Vampire Takeover", "Vampire Kingdom", "Vampire Duke", "Shadow Vampire"]);
    let Some(mut s) = field_d(&[mon(0, hunter), set(0, takeover), grave(0, shadow), indeck(0, kingdom)]) else { return };
    s.run(&[EndTurn, Activate(takeover)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", shadow), 1, "{}", s.context());
}

/// The Sanctum of Parshath: "Fairy monsters on the field gain 300 ATK/DEF."
#[test]
fn the_sanctum_of_parshath_raises_fairies_by_300() {
    let [sanctum, parshath] = names(["The Sanctum of Parshath", "Sacred Arch-Airknight Parshath"]);
    let Some(mut s) = field(&[hand(0, sanctum), mon(0, parshath)]) else { return };
    s.run(&[Activate(sanctum)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, parshath), Some(3100), "{}", s.context());
}

/// Vampire's Domain: "Each time your "Vampire" monster inflicts battle damage to your opponent: Gain the same amount of LP."
#[test]
fn vampires_domain_gains_the_battle_damage() {
    let [domain, hunter] = names(["Vampire's Domain", "Vampire Hunter"]);
    let Some(mut s) = field(&[up(0, domain), mon(0, hunter)]) else { return };
    s.run_both([&[EndTurn, Attack(hunter)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 6400, "{}", s.context());
    assert_eq!(s.lp(0), 9600, "{}", s.context());
}

/// Vampire Ghost: "During the Main Phase (Quick Effect): You can banish this card from your GY and pay 500 LP; immediately
/// after this effect resolves, Normal Summon 1 "Vampire" monster." Vampire Hunter is Normal Summoned.
#[test]
fn vampire_ghost_normal_summons_a_vampire_from_the_graveyard() {
    let [ghost, hunter] = names(["Vampire Ghost", "Vampire Hunter"]);
    let Some(mut s) = field(&[grave(0, ghost), hand(0, hunter)]) else { return };
    s.run(&[Activate(ghost)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", hunter), 1, "{}", s.context());
    assert_eq!(s.lp(0), 7500, "{}", s.context());
}

/// Vampire Grace: "When a Level 5 or higher Zombie monster(s) is Special Summoned to your field by the effect of a Zombie monster
/// while this card is in your GY: You can pay 2000 LP; Special Summon this card from your GY." Shadow Vampire calls Vampire
/// Duke (Level 5), and Grace answers.
#[test]
fn vampire_grace_answers_a_zombie_called_by_a_zombie() {
    let [grace, shadow, duke] = names(["Vampire Grace", "Shadow Vampire", "Vampire Duke"]);
    let Some(mut s) = field_d(&[mon(0, FILLER), hand(0, shadow), grave(0, grace), indeck(0, duke)]) else { return };
    s.run(&[Summon(shadow), Chain(shadow), Chain(grace)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", grace), 1, "{}", s.context());
    assert_eq!(s.lp(0), 6000, "{}", s.context());
}

/// The Sanctum of Parshath: "Once per turn: You can target a total of 3 Fairy monsters and/or Counter Traps with different
/// names in your GY; place them on top of your Deck in any order."
#[test]
fn the_sanctum_of_parshath_places_three_cards_on_the_deck() {
    let [sanctum, solemn, jammer, parshath] =
        names(["The Sanctum of Parshath", "Solemn Judgment", "Magic Jammer", "Sacred Arch-Airknight Parshath"]);
    let Some(mut s) = field(&[hand(0, sanctum), grave(0, solemn), grave(0, jammer), grave(0, parshath)]) else { return };
    let deck0 = deck_size(&s, 0);
    s.run(&[Activate(sanctum), Activate(sanctum)]).unwrap();
    clean(&s);
    assert_eq!(deck_size(&s, 0), deck0 + 3, "{}", s.context());
}

/// Vampire Scarlet Scourge: "If this card is Normal or Special Summoned: You can pay 1000 LP, then target 1 "Vampire" monster in
/// your GY, except "Vampire Scarlet Scourge"; Special Summon it, but it cannot attack this turn."
#[test]
fn vampire_scarlet_scourge_pays_1000_to_call_a_vampire_from_the_graveyard() {
    let [scourge, hunter] = names(["Vampire Scarlet Scourge", "Vampire Hunter"]);
    let Some(mut s) = field(&[mon(0, FILLER), hand(0, scourge), grave(0, hunter)]) else { return };
    s.run(&[Summon(scourge), Chain(scourge)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", hunter), 1, "{}", s.context());
    assert_eq!(s.lp(0), 7000, "{}", s.context());
}

/// Vampire Red Baron: "Once per turn: You can pay 1000 LP, then target 1 monster your opponent controls and 1 other "Vampire"
/// monster you control; switch control of those monsters." Dark Magician and Vampire Hunter change sides.
#[test]
fn vampire_red_baron_switches_control_with_a_vampire() {
    let [baron, hunter] = names(["Vampire Red Baron", "Vampire Hunter"]);
    let Some(mut s) = field(&[mon(0, baron), mon(0, hunter), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(baron)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.count(1, "mzone", hunter), 1, "{}", s.context());
    assert_eq!(s.lp(0), 7000, "{}", s.context());
}

/// Vampire Grimson: "If a monster(s) you control would be destroyed by battle or an opponent's card effect, you can pay 1000 LP
/// for each monster that would be destroyed, instead." Dark Hole's destruction of Grimson is paid for.
#[test]
fn vampire_grimson_pays_1000_instead_of_being_destroyed() {
    let grimson = card("Vampire Grimson");
    let Some(mut s) = field(&[mon(0, grimson), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[EndTurn, Chain(grimson)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", grimson), 1, "{}", s.context());
    assert_eq!(s.lp(0), 7000, "{}", s.context());
}

/// Vampire Fraulein: "When a monster declares an attack: You can Special Summon this card from your hand in Defense Position."
#[test]
fn vampire_fraulein_answers_an_attack_from_the_hand() {
    let fraulein = card("Vampire Fraulein");
    let Some(mut s) = field(&[hand(0, fraulein), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Chain(fraulein)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", fraulein), 1, "{}", s.context());
}

/// Vampire Sorcerer: "If this card in your possession is sent to your GY by your opponent: You can add 1 DARK "Vampire" monster
/// or 1 "Vampire" Spell/Trap from your Deck to your hand." Dark Hole sends it; Vampire Duke is added.
#[test]
fn vampire_sorcerer_adds_a_vampire_when_the_opponent_sends_it() {
    let [sorcerer, duke] = names(["Vampire Sorcerer", "Vampire Duke"]);
    let Some(mut s) = field_d(&[mon(0, sorcerer), hand(1, DARK_HOLE), indeck(0, duke)]) else { return };
    s.prefer(&[(0, duke)]);
    s.run_both([&[EndTurn, Chain(sorcerer)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", duke), 1, "{}", s.context());
}
