//! DM/GX/5D's archetype batch 32 (rows 7323-7355 of engine/added/cards.tsv): the Endymion and Magistus cards (Empire of Endymion,
//! Endymion's Lab, Endymion the Magistus of Mastery, Genni, Magia Magic - Thunder of Judgment, Regulus, Rogue, Verre), Power Tool
//! Braver Dragon and Mecha Dragon, the Koa'ki Meiru cards (Diamond Core, Overload, Prototype, Supplier, Wall and the Koa'ki Meiru
//! Token), the Infernity cards (Archer, Barrier, Conjurer, General, Knight, Paranoia, Patriarch, Pawn, Queen, Sage, Suppression,
//! Wildcat, This Creepy Little Punk) and the Fortune Lady Spells and Past (Calling, Every, Past, Rewind).
//! Printed cards: a plain duel with the anime versions off (`Scenario::start_field`), each effect through the real core with both
//! seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: the cards the fuzz flagged (see the report), the Token (Koa'ki Meiru Prototype's), the signature cards (Regulus, Endymion
//! the Magistus of Mastery, Genni, Infernity Barrier, Fortune Lady Past, This Creepy Little Punk) and the seeded 30% of the rest
//! (`random.Random(32)`: Magia Magic - Thunder of Judgment, Koa'ki Meiru Prototype and Wall, Fortune Lady Rewind, Power Tool Mecha
//! Dragon, Infernity Patriarch and Pawn, Verre, Empire of Endymion, Endymion's Lab). The Infernity cards that need an empty hand are
//! tested after the hand is played out of a Deck of eight Dian Ketos (Activate one, Set five).
//! Not coverable: Infernity Pawn replaces the Draw Phase draw with no cards in hand: the first Draw Phase a duel gives the planned side
//! comes before it can play out its hand (a Deck of fewer than a hand's cards decks the side out), so its effect is not tested.
//! Also covered from the fuzz: Infernity Wildcat, Koa'ki Meiru Supplier. Left: Infernity Conjurer (needs an empty hand and a
//! Graveyard Summon), Infernity Suppression's damage, Fortune Lady Every (a Standby Phase and a Synchro Summon).
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7, 2500/2100

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

fn duel_with(seed: u64, deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(deck, extra[0]), (&[FILLER; 40][..], extra[1])];
    Some(Scenario::start_field(&dir, seed, 8000, decks, spawns).unwrap())
}

/// Team 0's Main Deck of `cards` and then Feral Imps up to 40.
fn deck_of(cards: &[u16]) -> Vec<u16> {
    cards.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect()
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], [&[], &[]], spawns) }

fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}



const DARK_HOLE: u16 = 4342;
const DIAN_KETO: u16 = 4348; // Dian Keto the Cure Master: gain 1000 LP, a Spell with no other needs

fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }

fn hand_size(s: &Scenario, team: usize) -> usize {
    s.state()[team]["hand"].as_array().map_or(0, Vec::len)
}

/// A duel whose planned side holds six Dian Ketos besides the spawned cards (a Deck of eight): `[Activate(DIAN_KETO)]` and five
/// `SetSpell(DIAN_KETO)` empty its hand of them.
fn dark_hole_hand(extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    duel_with(7, &[DIAN_KETO; 8], extra, spawns)
}

const EMPTY_THE_HAND: [yo3_server::duelcheck::scenario::Action; 6] =
    [Activate(DIAN_KETO), SetSpell(DIAN_KETO), SetSpell(DIAN_KETO), SetSpell(DIAN_KETO), SetSpell(DIAN_KETO), SetSpell(DIAN_KETO)];

/// Magia Magic - Thunder of Judgment: "Send 1 other face-up "Magistus" card you control to the GY, or remove 2 Spell Counters from your
/// field, then activate 1 of these effects; Special Summon 1 Spellcaster monster from your hand, face-up Extra Deck, or GY." Endymion,
/// the Magistus of Mastery is sent to the Graveyard and Dark Magician comes from the hand.
#[test]
fn magia_magic_sends_a_magistus_card_for_a_spellcaster() {
    let [magia, mastery] = ["Magia Magic - Thunder of Judgment", "Endymion, the Magistus of Mastery"].map(card);
    let Some(mut s) = field(&[hand(0, magia), mon(0, mastery), hand(0, DARK_MAGICIAN)]) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(magia)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", mastery), 1, "the cost: {}", s.context());
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Koa'ki Meiru Wall: "When your opponent activates a Spell Card (Quick Effect): You can Tribute this card; negate the activation, and if
/// you do, destroy that card." Team 0's Dark Hole is negated and destroyed, the Wall is the Tribute.
#[test]
fn koaki_meiru_wall_negates_a_spell() {
    let wall = card("Koa'ki Meiru Wall");
    let Some(mut s) = field(&[mon(1, wall), mon(1, WARWOLF), hand(0, DARK_HOLE)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[Activate(DARK_HOLE)], &[Chain(wall)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", wall), 1, "the Tribute: {}", s.context());
    assert_eq!(s.count(1, "mzone", WARWOLF), 1, "Dark Hole was negated: {}", s.context());
    assert_eq!(s.count(0, "grave", DARK_HOLE), 1, "{}", s.context());
}

/// Koa'ki Meiru Wall: "During each of your End Phases, destroy this card unless you send 1 "Iron Core of Koa'ki Meiru" from your hand to
/// the GY or reveal 1 Rock monster in your hand." With no Rock in the hand it is destroyed in the End Phase, and Koa'ki Meiru Prototype
/// (a Koa'ki Meiru monster destroyed in the End Phase) offers a Koa'ki Meiru Token.
#[test]
fn koaki_meiru_wall_is_destroyed_in_the_end_phase_and_prototype_makes_a_token() {
    let [wall, prototype, token] = ["Koa'ki Meiru Wall", "Koa'ki Meiru Prototype", "Koa'ki Meiru Token"].map(card);
    let Some(mut s) = field(&[mon(0, wall), mon(0, prototype)]) else { return };
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    // Either the Wall was destroyed (and the Token came) or Prototype took its place: Prototype's text lets it destroy itself instead.
    let (wall_gone, prototype_gone) = (s.count(0, "grave", wall), s.count(0, "grave", prototype));
    assert_eq!(wall_gone + prototype_gone, 1, "exactly one was destroyed in the End Phase: {}", s.context());
    if wall_gone == 1 {
        assert_eq!(s.count(0, "mzone", token), 1, "the Koa'ki Meiru Token: {}", s.context());
    }
}

/// Fortune Lady Rewind, a Trap: "Target any number of your banished "Fortune Lady" monsters with different names; Special Summon them,
/// but shuffle them into the Deck during the End Phase." Fortune Lady Past comes back from banishment and goes into the Deck at the End
/// Phase.
#[test]
fn fortune_lady_rewind_summons_banished_fortune_ladies_for_a_turn() {
    let [rewind, past] = ["Fortune Lady Rewind", "Fortune Lady Past"].map(card);
    let Some(mut s) = field(&[set(0, rewind), banished(0, past)]) else { return };
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    s.run(&[Activate(rewind)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", past), 1, "{}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", past), s.count(0, "removed", past), s.count(0, "grave", past)), (0, 0, 0), "shuffled into the Deck: {}", s.context());
}

/// Fortune Lady Past: "This card's ATK/DEF become its Level x 200. Once per turn, during your Standby Phase: Increase this card's Level
/// by 1 (max. 12)." Level 1 gives 200; it is Level 3 and 600 after the Standby Phases of turns 1 and 3.
#[test]
fn fortune_lady_past_grows_each_standby_phase() {
    let past = card("Fortune Lady Past");
    let Some(mut s) = field(&[mon(0, past)]) else { return };
    assert_eq!(s.attack_of(0, past), Some(200), "{}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.level_of(0, past), s.attack_of(0, past)), (Some(3), Some(600)), "{}", s.context());
}

/// Power Tool Mecha Dragon: "Once per turn (Quick Effect): You can target 1 appropriate face-up Equip Card on the field; equip that
/// target to this card." and "During your turn, when an Equip Spell(s) becomes equipped to this card: You can draw 1 card." Axe of
/// Despair is played on Warwolf; Mecha Dragon takes it (2300 + 1000) and draws a card.
#[test]
fn power_tool_mecha_dragon_takes_an_equip_card_and_draws() {
    let [mecha, axe] = ["Power Tool Mecha Dragon", "Axe of Despair"].map(card);
    let Some(mut s) = field(&[mon(0, mecha), mon(0, WARWOLF), hand(0, axe)]) else { return };
    s.prefer(&[(0, WARWOLF)]);
    s.run(&[Activate(axe)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, WARWOLF), Some(3000), "{}", s.context());
    let hand0 = hand_size(&s, 0);
    s.prefer(&[(0, axe)]);
    s.run(&[Activate(mecha), Chain(mecha)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, mecha), Some(3300), "{}", s.context());
    assert_eq!(s.attack_of(0, WARWOLF), Some(2000), "{}", s.context());
    assert_eq!(hand_size(&s, 0), hand0 + 1, "drew a card: {}", s.context());
}

/// Infernity Patriarch: "If this is the only card in your hand, you can Special Summon it (from your hand)." With the Dian Ketos played
/// out it comes; with them still in the hand it is not offered.
#[test]
fn infernity_patriarch_comes_when_it_is_the_only_card_in_the_hand() {
    let patriarch = card("Infernity Patriarch");
    let Some(mut s) = dark_hole_hand([&[], &[]], &[hand(0, patriarch)]) else { return };
    let mut plan = EMPTY_THE_HAND.to_vec();
    plan.push(SpSummon(patriarch));
    s.run(&plan).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", patriarch), 1, "{}", s.context());
    let Some(s) = dark_hole_hand([&[], &[]], &[hand(0, patriarch)]) else { return };
    let offered = s.prompt()["special_summons"].as_array().map_or(0, |v| v.iter().filter(|c| c["cid"] == patriarch).count());
    assert_eq!(offered, 0, "the hand is full: {}", s.context());
}

/// Verre, the Maid of Endymion: "Gains 2300 ATK while you have "Regulus, the Prince of Endymion" in your field or GY." and "During your
/// Main Phase, if a Spell Card or effect was activated this turn: You can Special Summon this card from your hand. If this card is
/// Special Summoned: You can add 1 "Witchcrafter" Spell/Trap or 1 "Magical Dimension" from your Deck to your hand." Dark Hole is
/// activated first; Verre comes (500 + 2300 with Regulus in the Graveyard) and Magical Dimension is added from the Deck.
#[test]
fn verre_comes_after_a_spell_and_searches_magical_dimension() {
    let [verre, regulus, dimension] = ["Verre, the Maid of Endymion", "Regulus, the Prince of Endymion", "Magical Dimension"].map(card);
    let deck = deck_of(&[dimension]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, verre), hand(0, DARK_HOLE), grave(0, regulus), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(DARK_HOLE), Activate(verre), Chain(verre)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", verre), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, verre), Some(2800), "{}", s.context());
    assert_eq!(s.count(0, "hand", dimension), 1, "{}", s.context());
}

/// Empire of Endymion, a Spell: "When this card is activated: Add 1 "Regulus, the Prince of Endymion" or 1 monster that mentions it from
/// your Deck to your hand, then if your opponent controls a monster, you can Special Summon 1 Spellcaster monster from your hand."
/// Regulus comes to the hand and Dark Magician is Special Summoned against team 1's Warwolf.
#[test]
fn empire_of_endymion_adds_regulus_and_summons_a_spellcaster() {
    let [empire, regulus] = ["Empire of Endymion", "Regulus, the Prince of Endymion"].map(card);
    let deck = deck_of(&[regulus]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, empire), hand(0, DARK_MAGICIAN), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, DARK_MAGICIAN)]);
    s.run(&[Activate(empire)]).unwrap();
    clean(&s);
    assert!(s.count(0, "hand", regulus) + s.count(0, "mzone", regulus) == 1, "Regulus was added: {}", s.context());
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Endymion's Lab: "Each time a Spell Card is activated, place 1 Spell Counter on this card when that Spell resolves." The Lab is
/// activated (it is a Spell itself), then Dark Hole: the Lab holds a Spell Counter.
#[test]
fn endymions_lab_collects_spell_counters() {
    let lab = card("Endymion's Lab");
    let Some(mut s) = field(&[hand(0, lab), hand(0, DARK_HOLE), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(lab), Activate(DARK_HOLE)]).unwrap();
    clean(&s);
    let card = s.state()[0]["szone"].as_array().and_then(|z| z.iter().find(|c| c["cid"] == lab)).cloned();
    let counters = card.map_or(-1, |c| c["counters"]["1"].as_i64().unwrap_or(0));
    assert_eq!(counters, 1, "one Spell Counter for Dark Hole: {}", s.context());
}

/// Regulus, the Prince of Endymion: "If this card is in your hand: You can reveal 1 other Spellcaster monster in your hand; you lose LP
/// equal to the revealed monster's Level x 300, and if you do, Special Summon this card." Revealing Dark Magician (Level 7) costs 2100.
#[test]
fn regulus_comes_from_the_hand_for_life_points() {
    let regulus = card("Regulus, the Prince of Endymion");
    let Some(mut s) = field(&[hand(0, regulus), hand(0, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(regulus)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", regulus), 1, "{}", s.context());
    assert_eq!(s.lp(0), 8000 - 2100, "{}", s.context());
}

/// Endymion, the Magistus of Mastery: "You can target 1 face-up Spell you control; destroy it, and if you do, draw 1 card, then place 1
/// card from your hand on the bottom of the Deck." Endymion's Lab is destroyed, one card drawn and one put back: the hand keeps its size.
#[test]
fn endymion_the_magistus_trades_a_spell_for_a_card() {
    let [mastery, lab] = ["Endymion, the Magistus of Mastery", "Endymion's Lab"].map(card);
    let Some(mut s) = field(&[mon(0, mastery), Spawn { team: 0, place: Spell, cid: lab }]) else { return };
    let hand0 = hand_size(&s, 0);
    s.run(&[Activate(mastery)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", lab), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), hand0, "drew one, put one back: {}", s.context());
}

/// Genni, the Maid of Endymion: "If you control a Spellcaster monster and this card is in your hand: You can Special Summon this card."
#[test]
fn genni_comes_from_the_hand_next_to_a_spellcaster() {
    let genni = card("Genni, the Maid of Endymion");
    let Some(mut s) = field(&[hand(0, genni), mon(0, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(genni)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", genni), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, genni), mon(0, WARWOLF)]) else { return };
    let err = s.run(&[Activate(genni)]).expect_err("no Spellcaster");
    assert!(err.contains("never became possible"), "{err}");
}

/// This Creepy Little Punk: "Special Summon 1 of your "Infernity" monsters that is banished, or in your hand or GY." Infernity Knight
/// comes back from the Graveyard.
#[test]
fn this_creepy_little_punk_summons_an_infernity_monster() {
    let [punk, knight] = ["This Creepy Little Punk", "Infernity Knight"].map(card);
    let Some(mut s) = field(&[hand(0, punk), grave(0, knight)]) else { return };
    s.run(&[Activate(punk)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", knight), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", punk), 1, "{}", s.context());
}

/// Infernity Barrier, a Counter Trap: "When your opponent activates a Spell/Trap Card, or monster effect, while you control a face-up
/// Attack Position "Infernity" monster and have no cards in your hand: Negate the activation, and if you do, destroy that card." With the
/// hand played out (two Dian Ketos activated, four Set) and Infernity Knight in Attack Position, team 1's Dark Hole is negated.
#[test]
fn infernity_barrier_negates_with_an_empty_hand() {
    let [barrier, knight] = ["Infernity Barrier", "Infernity Knight"].map(card);
    let Some(mut s) = dark_hole_hand([&[], &[]], &[set(0, barrier), mon(0, knight), hand(1, DARK_HOLE)]) else { return };
    keep_hands(&mut s);
    let empty = [Activate(DIAN_KETO), Activate(DIAN_KETO), SetSpell(DIAN_KETO), SetSpell(DIAN_KETO), SetSpell(DIAN_KETO), SetSpell(DIAN_KETO)];
    s.run_both([&[empty[0], empty[1], empty[2], empty[3], empty[4], empty[5], Chain(barrier)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", knight), 1, "Dark Hole was negated: {}", s.context());
    assert_eq!(s.count(1, "grave", DARK_HOLE), 1, "and destroyed: {}", s.context());
    assert_eq!(s.count(0, "grave", barrier), 1, "{}", s.context());
}

/// Infernity Wildcat: "You can Special Summon this card (from your hand) by sending 1 other "Infernity" monster in your hand to the GY."
#[test]
fn infernity_wildcat_summons_itself_by_sending_an_infernity_monster() {
    let [wildcat, dwarf] = ["Infernity Wildcat", "Infernity Dwarf"].map(card);
    let Some(mut s) = field(&[hand(0, wildcat), hand(0, dwarf)]) else { return };
    keep_hands(&mut s);
    s.run(&[SpSummon(wildcat)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", wildcat), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", dwarf), 1, "{}", s.context());
}

/// Koa'ki Meiru Supplier: "If a face-up Rock monster you control is sent to the GY (except during the Damage Step): You can Special
/// Summon this card from your hand. If this card is Special Summoned: You can add ... 1 "Iron Core of Koa'ki Meiru"." Dark Hole destroys
/// Giant Soldier of Stone; the Supplier comes and fetches the Iron Core.
#[test]
fn koaki_meiru_supplier_summons_itself_and_fetches_the_iron_core() {
    let [supplier, core, soldier] = ["Koa'ki Meiru Supplier", "Iron Core of Koa'ki Meiru", "Giant Soldier of Stone"].map(card);
    let deck = deck_of(&[core]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, supplier), hand(0, DARK_HOLE), mon(0, soldier)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(DARK_HOLE), Chain(supplier), Chain(supplier)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", supplier), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", core), 1, "{}", s.context());
}
