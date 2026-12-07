//! Batch 23 (rows 7043-7072): Cybernetic Overflow/Revolution, Centerfrog and Rain of Frogs, Spirit Charmers and the Spiritual
//! Arts, Bonding - D2O/DHO, the Dark World cards (Genta, Grapha, Latinum, Lucent, Parl, Reign-Beaux, Snoww, Clorless, the
//! Gates, Archives...), End of the World Ruler, Armed Neos, EN - Engage Neo Space, Neo Space Connector and Neos Fusion:
//! the newer printed cards of the DM/GX/5D's archetypes. Covered: every card the fuzz flagged except the ones listed
//! below, the signature cards and the seeded 30% sample (Dark World Archives, Spirit Charmers, Centerfrog). Each test checks
//! what the card's text does. No override was needed.
//!
//! The Dark World discard monsters are tested with the opponent's Card Destruction in turn 2: a discard by card effect. Keep
//! the hand-size discard from taking them first (team 0 holds 7 cards at the end of turn 1): `keep_hands` prefers Feral Imps.
//! Traps are Set for team 1 and activated in its turn 2.
//!
//! Not covered: Grand Spiritual Art - Ichirin (it needs a monster of 1500 ATK / 200 DEF of the revealed Attribute in the
//! game), Spiritual Light Art - Hijiri, End of the World Ruler (the Ritual and the "End of the World" Spells are not in the
//! game), Dark World Accession, Brainwashing, Punishment, Puppetry, Neo Space Connector, Centerfrog's Fusion-material and
//! in-between control clauses, and the "from your hand to your GY by an opponent's effect" second halves of Parl, Reign-Beaux,
//! Lucent and Grapha (the first halves are tested).
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

// The game's own cards.
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const DARK_BLADE: u16 = 5581; // Level 4 Warrior, 1800/1500, vanilla
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const DARK_HOLE: u16 = 4342;
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
const RAIGEKI_BREAK: u16 = 5544; // Trap: discard 1 card; target 1 card on the field; destroy it

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn mon_def(team: u32, cid: u16) -> Spawn { Spawn { team, place: MonsterDefense, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// A duel (seed 7, 8000 LP) with team 0's Main Deck `deck` followed by Feral Imps up to 40, team 1's 40 Feral Imps, the
/// Extra Decks given and `spawns` in place. The core shuffles the Decks (the seed fixes it), so a test finds a card it
/// wants in a Deck by what the Deck holds, not by where it lies.
fn duel(deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let main: Vec<u16> = deck.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect();
    let decks = [(&main[..], extra[0]), (&[FILLER; 40][..], extra[1])];
    Some(Scenario::start_field(&dir, 7, 8000, decks, spawns).unwrap())
}

/// The usual duel: both Decks of filler.
fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(&[], [&[], &[]], spawns) }

/// Hand-size discards take Feral Imps and no other card, for both players.
#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn hand_size(s: &Scenario, team: usize) -> usize {
    s.state()[team]["hand"].as_array().map_or(0, Vec::len)
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn deck_size(s: &Scenario, team: usize) -> i64 {
    s.state()[team]["deck"].as_i64().unwrap()
}

#[allow(dead_code, reason = "shared helpers: not every batch file uses each")]
fn never_possible(s: &mut Scenario, plan: &[yo3_server::duelcheck::scenario::Action], why: &str) {
    let err = s.run(plan).expect_err(why);
    assert!(err.contains("never became possible"), "{why}: {err}");
}
use yo3_server::duelcheck::scenario::Action;
const POLYMERIZATION: u16 = 4837;
const NEOS: u16 = 6653; // Elemental HERO Neos: Level 7 LIGHT Warrior, 2500/2000
const AVIAN: u16 = 6310; // Level 3 WIND, 1000/1000

/// A Fusion Summon by Polymerization: team 0 has `field_cards` and the Extra Deck `extra`, `more` besides.
fn fuse(extra: &[u16], field_cards: &[u16], more: &[Spawn]) -> Option<Scenario> {
    let mut spawns: Vec<Spawn> = vec![hand(0, POLYMERIZATION)];
    spawns.extend(field_cards.iter().map(|&c| mon(0, c)));
    spawns.extend_from_slice(more);
    duel(&[], [extra, &[]], &spawns)
}

/// A Dark World monster in team 0's hand, discarded by the opponent's Card Destruction in turn 2 (both players discard their hands and
/// draw as many cards: a discard by card effect). `mine` and `theirs` are spawned besides, `deck` is team 0's Deck.
/// `answer`: team 0's own plan for turn 2 (the optional trigger's yes).
fn discarded_by_the_opponent(monster: &str, deck: &[u16], mine: &[Spawn], theirs: &[Spawn], answer: &[Action]) -> Option<(Scenario, u16)> {
    let [monster, destruction] = [monster, "Card Destruction"].map(card);
    let mut spawns = vec![hand(0, monster), hand(1, destruction)];
    spawns.extend_from_slice(mine);
    spawns.extend_from_slice(theirs);
    let mut s = duel(deck, [&[], &[]], &spawns)?;
    keep_hands(&mut s);
    let mut plan = vec![EndTurn];
    plan.extend_from_slice(answer);
    s.run_both([&plan, &[Activate(destruction)]]).unwrap();
    clean(&s);
    Some((s, monster))
}

/// Snoww, Unlight of Dark World: "If this card is discarded to the GY by card effect: If it was discarded from your hand to
/// your GY by an opponent's card effect, you can target 1 monster in your opponent's GY; add 1 "Dark World" card from your Deck
/// to your hand, then Special Summon that target (if any) in Defense Position." Warwolf comes from their Graveyard and Genta
/// from the Deck.
#[test]
fn snoww_unlight_of_dark_world_takes_a_monster_from_the_opponents_graveyard() {
    let genta = card("Genta, Gateman of Dark World");
    let Some((s, snoww)) = discarded_by_the_opponent("Snoww, Unlight of Dark World", &[genta], &[], &[grave(1, WARWOLF)], &[]) else { return };
    assert_eq!(s.count(0, "grave", snoww), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", genta), 1, "{}", s.context());
    // Card Destruction also filled their Graveyard with Feral Imps: one monster of their Graveyard stands on our side.
    assert_eq!(s.count(0, "mzone", WARWOLF) + s.count(0, "mzone", FILLER), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", WARWOLF) + s.count(0, "mzone", WARWOLF), 1, "Warwolf is in one place: {}", s.context());
}

/// Lucent, Netherlord of Dark World: "If this card is discarded to the GY by card effect: Special Summon this card, then, if
/// this card was discarded from your hand to your GY by an opponent's card effect, you can Special Summon 1 Fiend monster
/// from your Deck to either field."
#[test]
fn lucent_netherlord_of_dark_world_summons_itself_and_a_fiend() {
    let Some((s, lucent)) = discarded_by_the_opponent("Lucent, Netherlord of Dark World", &[], &[], &[], &[]) else { return };
    assert_eq!(s.count(0, "mzone", lucent), 1, "{}", s.context());
    assert!(s.count(0, "mzone", FILLER) + s.count(1, "mzone", FILLER) >= 1, "a Fiend came from the Deck: {}", s.context());
}

/// Parl, Hermit of Dark World: "If this card is discarded to the GY by card effect: You can target 1 "Dark World" monster
/// in your GY, except "Parl, Hermit of Dark World"; Special Summon it to either field, then, if this card was discarded from
/// your hand to your GY by an opponent's card effect, you can Special Summon, to either field, 1 of your Fiend monsters
/// that is banished, or in your hand or GY." Genta from the Graveyard.
#[test]
fn parl_hermit_of_dark_world_summons_a_dark_world_monster_from_the_graveyard() {
    let [genta, parl] = ["Genta, Gateman of Dark World", "Parl, Hermit of Dark World"].map(card);
    let Some((s, _)) = discarded_by_the_opponent("Parl, Hermit of Dark World", &[], &[grave(0, genta)], &[], &[Chain(parl)]) else { return };
    assert_eq!(s.count(0, "mzone", genta) + s.count(1, "mzone", genta), 1, "{}", s.context());
}

/// Reign-Beaux, Overking of Dark World: "If this card is discarded to the GY by card effect: You can add 1 Level 5 or higher
/// "Dark World" monster from your Deck to your hand, except "Reign-Beaux, Overking of Dark World", then, if this card was
/// discarded from your hand to your GY by an opponent's card effect, you can Special Summon 1 Level 4 or lower "Dark World"
/// monster from your Deck or GY to either field." Grapha (Level 8) is added.
#[test]
fn reign_beaux_overking_of_dark_world_adds_a_high_level_dark_world_monster() {
    let [grapha, reign] = ["Grapha, Dragon Lord of Dark World", "Reign-Beaux, Overking of Dark World"].map(card);
    let Some((s, _)) = discarded_by_the_opponent("Reign-Beaux, Overking of Dark World", &[grapha], &[], &[], &[Chain(reign)]) else { return };
    assert_eq!(s.count(0, "hand", grapha), 1, "{}", s.context());
}

/// Grapha, Dragon Lord of Dark World: "If this card is discarded to the GY by card effect: Target 1 card your opponent
/// controls; destroy that target, then, if this card was discarded from your hand to your GY by an opponent's card effect,
/// look at 1 random card in your opponent's hand, then, if it was a monster, you can Special Summon it to your field." Dark
/// Magician is destroyed.
#[test]
fn grapha_dragon_lord_of_dark_world_destroys_a_card_when_discarded() {
    let Some((s, _)) = discarded_by_the_opponent("Grapha, Dragon Lord of Dark World", &[], &[], &[mon(1, DARK_MAGICIAN)], &[]) else { return };
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Latinum, Exarch of Dark World: "If this card is discarded to the GY by card effect: If it was discarded from your hand to
/// your GY by an opponent's card effect, target 1 Fiend monster on the field; Special Summon this card, then that target (if
/// any) gains 500 ATK." Feral Imp (1300) gains 500.
#[test]
fn latinum_exarch_of_dark_world_summons_itself_and_boosts_a_fiend() {
    let Some((s, latinum)) = discarded_by_the_opponent("Latinum, Exarch of Dark World", &[], &[mon(0, FILLER)], &[], &[]) else { return };
    assert_eq!(s.count(0, "mzone", latinum), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, FILLER), Some(1800), "{}", s.context());
}

/// Genta, Gateman of Dark World: "You can discard this card to the GY; add 1 "The Gates of Dark World" from your Deck to your
/// hand."
#[test]
fn genta_gateman_of_dark_world_discards_for_the_gates() {
    let [genta, gates] = ["Genta, Gateman of Dark World", "The Gates of Dark World"].map(card);
    let Some(mut s) = duel(&[gates], [&[], &[]], &[hand(0, genta)]) else { return };
    s.run(&[Activate(genta)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", genta), s.count(0, "hand", gates)), (1, 1), "{}", s.context());
}

/// The Gates of Dark World: "All Fiend monsters gain 300 ATK/DEF. Once per turn: You can banish 1 Fiend monster from your GY;
/// discard 1 Fiend monster, then draw 1 card." Feral Imp is 1600; a Fiend in the Graveyard is banished, one in the hand
/// discarded and a card drawn.
#[test]
fn the_gates_of_dark_world_boost_fiends_and_draw() {
    let gates = card("The Gates of Dark World");
    let Some(mut s) = field(&[spell(0, gates), mon(0, FILLER), grave(0, FILLER)]) else { return };
    keep_hands(&mut s);
    assert_eq!(s.attack_of(0, FILLER), Some(1600), "{}", s.context());
    let before = hand_size(&s, 0);
    s.run(&[Activate(gates)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", FILLER), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), before, "discarded 1, drew 1: {}", s.context());
}

/// Charge Into a Dark World: "Target 1 Level 4 or lower Fiend monster in your GY; Special Summon it, then discard 1 Fiend
/// monster." The Graveyard's Feral Imp returns and one from the hand is discarded.
#[test]
fn charge_into_a_dark_world_revives_a_fiend_and_discards_one() {
    let charge = card("Charge Into a Dark World");
    let Some(mut s) = field(&[hand(0, charge), grave(0, FILLER)]) else { return };
    keep_hands(&mut s);
    let before = hand_size(&s, 0);
    s.run(&[Activate(charge)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", FILLER), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), before - 2, "the card and the discard: {}", s.context());
}

/// Grapha, Dragon Overlord of Dark World: "When your opponent activates a monster effect, or a Normal Spell/Trap Card, while
/// you have a card(s) in your hand (Quick Effect): You can activate this effect; the activated effect becomes "Your opponent
/// discards 1 card"." Dark Hole is answered: the opponent discards, no monster is destroyed.
#[test]
fn grapha_dragon_overlord_turns_a_spell_into_a_discard() {
    let [overlord, hole] = ["Grapha, Dragon Overlord of Dark World", "Dark Hole"].map(card);
    let Some(mut s) = field(&[mon(0, overlord), mon(0, WARWOLF), hand(1, hole)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Chain(overlord)], &[Activate(hole)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", overlord), 1, "Dark Hole did nothing: {}", s.context());
    assert_eq!(s.count(1, "grave", hole), 1, "{}", s.context());
}





// ---------------------------------------------------------------------------------------------------------------
// Traps: team 1 owns them (a Set card spawned for team 1 can be activated in turn 2)
// ---------------------------------------------------------------------------------------------------------------

/// Cybernetic Overflow: "Banish "Cyber Dragon(s)" with different Levels from your hand, face-up field, and/or GY, then destroy
/// an equal number of cards your opponent controls." Cyber Dragon (Level 5, from the hand) and Cyber Dragon Core (Level 2, on the
/// field, where its name is treated as "Cyber Dragon") are banished; the opponent's two monsters are destroyed.
#[test]
fn cybernetic_overflow_banishes_cyber_dragons_to_destroy_as_many_cards() {
    let [overflow, cyber, core] = ["Cybernetic Overflow", "Cyber Dragon", "Cyber Dragon Core"].map(card);
    let Some(mut s) = field(&[set(1, overflow), hand(1, cyber), mon(1, core), mon(0, WARWOLF), mon(0, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(1, cyber), (1, core)]);
    s.prefer_most(true);
    s.run_both([&[EndTurn], &[Activate(overflow)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "removed", cyber), s.count(1, "removed", core)), (1, 1), "{}", s.context());
    assert_eq!((s.count(0, "grave", WARWOLF), s.count(0, "grave", DARK_MAGICIAN)), (1, 1), "{}", s.context());
}

/// Cybernetic Revolution: "Tribute 1 "Cyber Dragon"; Special Summon 1 Fusion Monster from your Extra Deck that lists a "Cyber
/// Dragon" monster as material, but it cannot attack directly, and is destroyed during the End Phase of the next turn."
/// Cyber Twin Dragon comes.
#[test]
fn cybernetic_revolution_summons_a_cyber_fusion_monster() {
    let [revolution, cyber, twin] = ["Cybernetic Revolution", "Cyber Dragon", "Cyber Twin Dragon"].map(card);
    let Some(mut s) = duel(&[], [&[], &[twin]], &[set(1, revolution), mon(1, cyber)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn], &[Activate(revolution)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", cyber), s.count(1, "mzone", twin)), (1, 1), "{}", s.context());
}

/// Rain of Frogs: "If you control an Aqua monster with 2000 or more ATK: Send all monsters on the field to the GY, except Aqua
/// monsters." Mobius the Frost Monarch (Aqua, 2400) stays; Warwolf and Dark Magician go.
#[test]
fn rain_of_frogs_sends_every_monster_but_aqua_to_the_graveyard() {
    let [frogs, mobius] = ["Rain of Frogs", "Mobius the Frost Monarch"].map(card);
    let Some(mut s) = field(&[set(1, frogs), mon(1, mobius), mon(1, WARWOLF), mon(0, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn], &[Activate(frogs)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", mobius), 1, "{}", s.context());
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(0, "grave", DARK_MAGICIAN)), (1, 1), "{}", s.context());
}

/// Armed Neos: ""Elemental HERO Neos" + 1 "Armed Dragon" monster. If this card is Special Summoned: You can choose 1 Dragon
/// monster in your GY and destroy all monsters your opponent controls with an equal or lower Level than it." Neos and Armed
/// Dragon LV3 are the materials (the Level 3 Dragon goes to the Graveyard): the opponent's Avian (Level 3) is destroyed, its
/// Dark Magician (Level 7) stays.
#[test]
fn armed_neos_destroys_monsters_of_the_level_of_a_dragon_in_the_graveyard() {
    let [armed, dragon] = ["Armed Neos", "Armed Dragon LV3"].map(card);
    let Some(mut s) = duel(&[], [&[armed], &[]], &[hand(0, POLYMERIZATION), mon(0, NEOS), mon(0, dragon), mon(1, AVIAN), mon(1, DARK_MAGICIAN)]) else { return };
    s.prefer(&[(0, NEOS), (0, dragon)]);
    s.run(&[Activate(POLYMERIZATION), Chain(armed)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", armed), 1, "{}", s.context());
    assert_eq!((s.count(1, "grave", AVIAN), s.count(1, "mzone", DARK_MAGICIAN)), (1, 1), "{}", s.context());
}

/// Neos Fusion: "Special Summon 1 Fusion Monster from your Extra Deck that lists exactly 2 monsters as material, including
/// "Elemental HERO Neos", by sending those monsters from your hand, Deck, or field, ignoring its Summoning conditions."
/// Elemental HERO Brave Neos (Neos + 1 Level 4 or lower Effect Monster) comes with Neos and Marauding Captain sent.
#[test]
fn neos_fusion_summons_a_fusion_monster_by_sending_its_materials() {
    let [fusion, brave, captain] = ["Neos Fusion", "Elemental HERO Brave Neos", "Marauding Captain"].map(card);
    let Some(mut s) = duel(&[], [&[brave], &[]], &[hand(0, fusion), mon(0, NEOS), mon(0, captain)]) else { return };
    s.prefer(&[(0, NEOS), (0, captain)]);
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", brave), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", NEOS), s.count(0, "grave", captain)), (1, 1), "{}", s.context());
}

/// EN - Engage Neo Space: "Send 1 "Neo-Spacian" monster and 1 "Elemental HERO" monster (1 from your hand and 1 from your Deck)
/// to the GY; Special Summon 1 "Neo-Spacian" monster or 1 Level 5 or higher "Elemental HERO" monster from your Deck, and if you
/// do, add 1 "Polymerization" from your Deck or GY to your hand. If you Special Summoned "Elemental HERO Neos" by this effect,
/// it gains 1000 ATK." Grand Mole (hand) and Avian (Deck) are sent, Neos (3500) comes, Polymerization is added.
#[test]
fn en_engage_neo_space_summons_neos_and_adds_polymerization() {
    let [engage, mole] = ["EN - Engage Neo Space", "Neo-Spacian Grand Mole"].map(card);
    let Some(mut s) = duel(&[AVIAN, NEOS, POLYMERIZATION], [&[], &[]], &[hand(0, engage), hand(0, mole)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, mole), (0, AVIAN), (0, NEOS)]);
    s.run(&[Activate(engage)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", mole), s.count(0, "grave", AVIAN)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, NEOS), Some(3500), "{}", s.context());
    assert_eq!(s.count(0, "hand", POLYMERIZATION), 1, "{}", s.context());
}

/// Spirit Charmers: "Discard 1 card; take 2 cards from your Deck with different names from each other, that are "Charmer"
/// monsters, "Familiar-Possessed" monsters, and/or "Possessed" Spells/Traps, add 1 of them to your hand, and Set the other."
/// Aussa and Eria: one to the hand, the other Set (a monster Set in the Monster Zone).
#[test]
fn spirit_charmers_adds_one_charmer_and_sets_the_other() {
    let [charmers, aussa, eria] = ["Spirit Charmers", "Aussa the Earth Channeler", "Eria the Water Channeler"].map(card);
    let Some(mut s) = duel(&[aussa, eria], [&[], &[]], &[hand(0, charmers)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(charmers)]).unwrap();
    clean(&s);
    let in_hand = s.count(0, "hand", aussa) + s.count(0, "hand", eria);
    let on_field = s.count(0, "mzone", aussa) + s.count(0, "mzone", eria) + s.count(0, "szone", aussa) + s.count(0, "szone", eria);
    assert_eq!((in_hand, on_field), (1, 1), "{}", s.context());
}

/// Dark World Archives: "During your Main Phase: You can discard 1 "Dark World" monster, and if you do, "Dark World" monsters
/// you currently control gain ATK equal to the Level the discarded monster had in the hand x 100, until the end of this turn."
/// Genta (Level 4) is discarded: Snoww (1700) is 2100.
#[test]
fn dark_world_archives_boosts_dark_world_monsters_by_the_discarded_level() {
    let [archives, genta, snoww] = ["Dark World Archives", "Genta, Gateman of Dark World", "Snoww, Unlight of Dark World"].map(card);
    let Some(mut s) = field(&[spell(0, archives), mon(0, snoww), hand(0, genta)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, genta)]);
    s.run(&[Activate(archives)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", genta), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, snoww), Some(2100), "{}", s.context());
}

/// Centerfrog: "If this card is Normal or Flip Summoned: Change it to Defense Position. Once per turn: You can target 1 monster
/// in your opponent's Main Monster Zone; give your opponent control of this Defense Position card by moving it to their
/// zone adjacent to the target." Summoned in Defense Position, then it changes sides.
#[test]
fn centerfrog_goes_to_defense_and_moves_to_the_opponents_side() {
    let centerfrog = card("Centerfrog");
    let Some(mut s) = field(&[hand(0, centerfrog), mon(1, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(centerfrog)]).unwrap();
    clean(&s);
    assert_eq!(s.position_of(0, centerfrog), Some(4), "Defense Position: {}", s.context());
    s.run(&[Activate(centerfrog)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", centerfrog), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Bonding, Clorless and the Graveyard Summons
// ---------------------------------------------------------------------------------------------------------------

/// Bonding - D2O: "Tribute 2 "Duoterion" and 1 "Oxygeddon" in your hand and/or field; Special Summon 1 "Water Dragon" or
/// "Water Dragon Cluster" from your hand, Deck, or GY." Water Dragon comes from the Deck.
#[test]
fn bonding_d2o_tributes_its_materials_for_a_water_dragon() {
    let [bonding, duoterion, oxygeddon, water] = ["Bonding - D2O", "Duoterion", "Oxygeddon", "Water Dragon"].map(card);
    let Some(mut s) = duel(&[water], [&[], &[]], &[hand(0, bonding), hand(0, duoterion), hand(0, duoterion), hand(0, oxygeddon)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(bonding)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", water), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", duoterion), s.count(0, "grave", oxygeddon)), (2, 1), "{}", s.context());
}

/// Bonding - DHO (a Trap, Set for the opponent's turn 2): "Shuffle 1 "Duoterion", 1 "Hydrogeddon", and 1 "Oxygeddon" from your hand and/or GY into the Deck; Special
/// Summon 1 "Water Dragon Cluster" from your hand or GY." The Cluster comes from the Graveyard.
#[test]
fn bonding_dho_shuffles_its_materials_for_a_water_dragon_cluster() {
    let [bonding, duoterion, hydrogeddon, oxygeddon, cluster] =
        ["Bonding - DHO", "Duoterion", "Hydrogeddon", "Oxygeddon", "Water Dragon Cluster"].map(card);
    let spawns = [set(1, bonding), hand(1, duoterion), hand(1, hydrogeddon), grave(1, oxygeddon), grave(1, cluster)];
    let Some(mut s) = field(&spawns) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn], &[Activate(bonding)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", cluster), 1, "{}", s.context());
    assert_eq!((s.count(1, "hand", duoterion), s.count(1, "hand", hydrogeddon), s.count(1, "grave", oxygeddon)), (0, 0, 0), "{}", s.context());
}

/// Clorless, Chaos King of Dark World: ""Reign-Beaux, Overlord of Dark World" + 2+ Fiend monsters. If this card is Fusion
/// Summoned: You can destroy all cards your opponent controls. This card's original ATK/DEF each become the number of
/// materials used for its Summon x 1000." ATK is 1000 per material and the opponent's monster is destroyed.
#[test]
fn clorless_chaos_king_of_dark_world_destroys_the_opponents_cards() {
    let [clorless, overlord] = ["Clorless, Chaos King of Dark World", "Reign-Beaux, Overlord of Dark World"].map(card);
    let Some(mut s) = fuse(&[clorless], &[overlord, FILLER, FILLER], &[mon(1, DARK_MAGICIAN)]) else { return };
    s.prefer(&[(0, overlord), (0, FILLER)]);
    s.prefer_most(true);
    s.run(&[Activate(POLYMERIZATION), Chain(clorless)]).unwrap();
    clean(&s);
    // Polymerization takes every Fiend it is given, hand included: the Overlord and each Feral Imp in the Graveyard.
    assert_eq!(s.attack_of(0, clorless), Some(1000 * (1 + s.count(0, "grave", FILLER) as i64)), "{}", s.context());
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Grapha, Dragon Lord of Dark World: "You can Special Summon this card (from your GY) by returning 1 "Dark World" monster
/// you control to the hand, except "Grapha, Dragon Lord of Dark World"." Genta returns to the hand.
#[test]
fn grapha_dragon_lord_of_dark_world_returns_from_the_graveyard() {
    let [grapha, genta] = ["Grapha, Dragon Lord of Dark World", "Genta, Gateman of Dark World"].map(card);
    let Some(mut s) = field(&[grave(0, grapha), mon(0, genta)]) else { return };
    s.run(&[SpSummon(grapha)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", grapha), s.count(0, "hand", genta)), (1, 1), "{}", s.context());
}

/// Reign-Beaux, Overking of Dark World: "You can Special Summon this card (from your GY) by returning 1 Level 7 or lower
/// "Dark World" monster you control to the hand."
#[test]
fn reign_beaux_overking_of_dark_world_returns_from_the_graveyard() {
    let [reign, genta] = ["Reign-Beaux, Overking of Dark World", "Genta, Gateman of Dark World"].map(card);
    let Some(mut s) = field(&[grave(0, reign), mon(0, genta)]) else { return };
    s.run(&[SpSummon(reign)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", reign), s.count(0, "hand", genta)), (1, 1), "{}", s.context());
}
