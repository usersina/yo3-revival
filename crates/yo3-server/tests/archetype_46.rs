//! Batch 46 (rows 7767-7774 of engine/added/cards.tsv): the eight cards earlier batches' tests found they could not summon
//! without them: the ABC-Dragon Buster line (A-Assault Core, B-Buster Drake, C-Crush Wyvern, ABC-Dragon Buster), Punishment
//! Dragon (the partner of Judgment Dragon: Twilight Twin Dragons and Enlightenment Dragon name it), and the Ritual Spells and
//! partner of two Ritual lines (Light and Darkness Ritual of Black Luster Soldier - Soldier of Light and Darkness and Skull
//! Archfiend of Chaos, Prayers of the Voiceless Voice and Lo, the Prayers of the Voiceless Voice of Skull Guardian).
//! They are printed cards, so every duel plays with the anime versions off (`Scenario::start_field`), each effect through the
//! real core with both seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: every card: the three Union monsters' equip, their protection and their Graveyard effects, ABC-Dragon Buster's
//! Summon, its discard-and-banish effect and its opponent's-turn revival, Punishment Dragon's Summon and both effects, the two
//! Ritual Spells' Ritual Summons and Light and Darkness Ritual's Graveyard effect, Lo's Tribute, Summon trigger and Graveyard
//! Summon. The partner cards' own tests (archetypes 5, 9, 42, 43) now run through these cards.
//! No override. There are no Tokens in the batch.
//! Not coverable: Magician of Dark Chaos - Black Chaos (not a card of the game's, nor in the batches).
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: a vanilla Level 4
const DARK_HOLE: u16 = 4342;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}
fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }

/// Both Decks Feral Imps (plus the spawned cards), team 0's Extra Deck `extra`.
fn duel(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], extra), (&[FILLER; 40][..], &[][..])];
    // The opening hand draws six cards: seven Feral Imps lie on top of every Deck card a test places.
    let all: Vec<Spawn> = (0..7).map(|_| deck(0, FILLER)).chain(spawns.iter().copied()).collect();
    Some(Scenario::start_field(&dir, 7, 8000, decks, &all).unwrap())
}

const CYBER: &str = "Cyber Dragon"; // a LIGHT Machine (2100/1600): the Union monsters' host

// ---------------------------------------------------------------------------------------------------------------
// The Union monsters
// ---------------------------------------------------------------------------------------------------------------

/// A-Assault Core: "Once per turn: target 1 LIGHT Machine monster you control; equip this card to that target". It leaves the
/// monster zone for the Spell & Trap Zone as an Equip card on Cyber Dragon.
#[test]
fn a_assault_core_equips_itself_to_a_light_machine() {
    let [a, cyber] = ["A-Assault Core", CYBER].map(card);
    let Some(mut s) = duel(&[], &[mon(0, a), mon(0, cyber)]) else { return };
    s.run(&[Activate(a)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", a), s.count(0, "mzone", a)), (1, 0), "equipped: {}", s.context());
    // Without a LIGHT Machine to equip to (a Feral Imp is DARK) the effect is not offered.
    let Some(mut s) = duel(&[], &[mon(0, a), mon(0, FILLER)]) else { return };
    let err = s.run(&[Activate(a)]).expect_err("no LIGHT Machine monster");
    assert!(err.contains("never became possible"), "{err}");
}

/// A-Assault Core's equipped monster: "if the equipped monster would be destroyed by battle or card effect, destroy this card
/// instead", and "If this card is sent from the field to the GY: add 1 other Union monster from your GY to your hand". Equipped to
/// Cyber Dragon, A is destroyed in its place by Dark Hole, and B-Buster Drake comes from the Graveyard to the hand.
#[test]
fn a_assault_core_is_destroyed_instead_and_adds_a_union_monster_from_the_graveyard() {
    let [a, b, cyber] = ["A-Assault Core", "B-Buster Drake", CYBER].map(card);
    let Some(mut s) = duel(&[], &[mon(0, a), mon(0, cyber), hand(0, DARK_HOLE), grave(0, b)]) else { return };
    s.run(&[Activate(a), Activate(DARK_HOLE), Chain(a)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", cyber), 1, "Cyber Dragon was spared: {}", s.context());
    assert_eq!(s.count(0, "grave", a), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", b), 1, "{}", s.context());
}

/// A-Assault Core: "A monster equipped with this card is unaffected by your opponent's monster effects (except its own)". Team 1's
/// Man-Eater Bug flips ("target 1 monster on the field; destroy it") and Cyber Dragon cannot be its target: only the Bug goes.
#[test]
fn a_assault_core_protects_its_host_from_monster_effects() {
    let [a, cyber, bug] = ["A-Assault Core", CYBER, "Man-Eater Bug"].map(card);
    let Some(mut s) = duel(&[], &[mon(0, a), mon(0, cyber), Spawn { team: 1, place: MonsterSet, cid: bug }]) else { return };
    s.run_both([&[Activate(a), EndTurn], &[Reposition(bug)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", cyber), s.count(0, "szone", a)), (1, 1), "the host and the Union stay: {}", s.context());
    assert_eq!(s.count(1, "grave", bug), 1, "the Bug had only itself to destroy: {}", s.context());
}

/// B-Buster Drake: "If this card is sent from the field to the GY: You can add 1 Union monster from your Deck to your hand" (A-Assault
/// Core). Equipped to Cyber Dragon it is destroyed instead of the host by Dark Hole.
#[test]
fn b_buster_drake_adds_a_union_monster_from_the_deck() {
    let [b, a, cyber] = ["B-Buster Drake", "A-Assault Core", CYBER].map(card);
    let Some(mut s) = duel(&[], &[mon(0, b), mon(0, cyber), hand(0, DARK_HOLE), deck(0, a)]) else { return };
    s.run(&[Activate(b), Activate(DARK_HOLE), Chain(b)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", cyber), s.count(0, "grave", b)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "hand", a), 1, "{}", s.context());
}

/// B-Buster Drake: a monster equipped with it "is unaffected by your opponent's Spell effects". Team 1's Dark Hole leaves Cyber
/// Dragon on the field (nothing is destroyed by it).
#[test]
fn b_buster_drake_protects_its_host_from_spells() {
    let [b, cyber] = ["B-Buster Drake", CYBER].map(card);
    let Some(mut s) = duel(&[], &[mon(0, b), mon(0, cyber), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Activate(b), EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", cyber), s.count(0, "szone", b)), (1, 1), "{}", s.context());
}

/// C-Crush Wyvern: "If this card is sent from the field to the GY: You can Special Summon 1 Union monster from your hand".
#[test]
fn c_crush_wyvern_summons_a_union_monster_from_the_hand() {
    let [c, a, cyber] = ["C-Crush Wyvern", "A-Assault Core", CYBER].map(card);
    let Some(mut s) = duel(&[], &[mon(0, c), mon(0, cyber), hand(0, DARK_HOLE), hand(0, a)]) else { return };
    s.run(&[Activate(c), Activate(DARK_HOLE), Chain(c)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", cyber), s.count(0, "grave", c)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "mzone", a), 1, "{}", s.context());
}

/// C-Crush Wyvern: "Unequip this card and Special Summon it" and the equipped monster "is unaffected by your opponent's Trap
/// effects". Equipped, then unequipped by its second use the next turn it is on the field again.
#[test]
fn c_crush_wyvern_unequips_and_summons_itself() {
    let [c, cyber] = ["C-Crush Wyvern", CYBER].map(card);
    let Some(mut s) = duel(&[], &[mon(0, c), mon(0, cyber)]) else { return };
    s.run(&[Activate(c), EndTurn, Activate(c)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", c), s.count(0, "szone", c)), (1, 0), "summoned from the equip: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// ABC-Dragon Buster
// ---------------------------------------------------------------------------------------------------------------

fn abc_field(extra: &[Spawn]) -> Vec<Spawn> {
    let [a, b, c] = ["A-Assault Core", "B-Buster Drake", "C-Crush Wyvern"].map(card);
    [mon(0, a), mon(0, b), mon(0, c)].into_iter().chain(extra.iter().copied()).collect()
}

/// ABC-Dragon Buster: "Must first be Special Summoned (from your Extra Deck) by banishing the above cards you control and/or from
/// your GY." A, B and C on the field are banished and it comes with 3000 ATK; A on the field with B and C in the Graveyard works too.
#[test]
fn abc_dragon_buster_is_summoned_by_banishing_a_b_and_c() {
    let [abc, a, b, c] = ["ABC-Dragon Buster", "A-Assault Core", "B-Buster Drake", "C-Crush Wyvern"].map(card);
    let Some(mut s) = duel(&[abc], &abc_field(&[])) else { return };
    s.run(&[SpSummon(abc)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", abc), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, abc), Some(3000), "{}", s.context());
    for u in [a, b, c] {
        assert_eq!(s.count(0, "removed", u), 1, "banished {u}: {}", s.context());
    }
    let Some(mut s) = duel(&[abc], &[mon(0, a), grave(0, b), grave(0, c)]) else { return };
    s.run(&[SpSummon(abc)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", abc), 1, "from the Graveyard too: {}", s.context());
    assert_eq!((s.count(0, "removed", b), s.count(0, "removed", c)), (1, 1), "{}", s.context());
    // With C missing it cannot be summoned.
    let Some(mut s) = duel(&[abc], &[mon(0, a), mon(0, b)]) else { return };
    assert!(s.run(&[SpSummon(abc)]).is_err(), "C-Crush Wyvern missing");
}

/// ABC-Dragon Buster: "Once per turn (Quick Effect): You can discard 1 card, then target 1 card on the field; banish it." The
/// Feral Imp is discarded and team 1's Blue-Eyes White Dragon is banished.
#[test]
fn abc_dragon_buster_discards_a_card_to_banish_one_on_the_field() {
    let [abc, blue] = ["ABC-Dragon Buster", "Blue-Eyes White Dragon"].map(card);
    let Some(mut s) = duel(&[abc], &abc_field(&[mon(1, blue), hand(0, FILLER)])) else { return };
    s.prefer(&[(1, blue), (0, FILLER)]);
    s.run(&[SpSummon(abc), Activate(abc)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "removed", blue), 1, "{}", s.context());
    assert!(s.count(0, "grave", FILLER) >= 1, "the discard: {}", s.context());
}

/// ABC-Dragon Buster: "During your opponent's turn (Quick Effect): You can Tribute this card, then target 3 of your banished LIGHT
/// Machine Union monsters with different names; Special Summon them." In team 1's turn its first effect is used on team 1's
/// Normal Summoned monster (banished, a Feral Imp discarded), then, at Monster Reborn's activation, the revival is the only effect
/// left: ABC is Tributed (to the Graveyard) and A, B and C come back from the banishment.
#[test]
fn abc_dragon_buster_returns_the_three_union_monsters_in_the_opponents_turn() {
    let [abc, a, b, c] = ["ABC-Dragon Buster", "A-Assault Core", "B-Buster Drake", "C-Crush Wyvern"].map(card);
    let Some(mut s) = duel(&[abc], &abc_field(&[hand(1, 4842), grave(1, FILLER), mon(1, FILLER)])) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run_both([&[SpSummon(abc), EndTurn, Chain(abc), Chain(abc)], &[Summon(FILLER), Activate(4842)]]).unwrap();
    clean(&s);
    assert!(s.count(1, "removed", FILLER) >= 1, "its first effect banished team 1's monster: {}", s.context());
    assert_eq!(s.count(0, "grave", abc), 1, "{}", s.context());
    for u in [a, b, c] {
        assert_eq!(s.count(0, "mzone", u), 1, "{u} came back: {}", s.context());
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Punishment Dragon
// ---------------------------------------------------------------------------------------------------------------

const LIGHTSWORN: [&str; 4] = ["Lumina, Lightsworn Summoner", "Jain, Lightsworn Paladin", "Garoth, Lightsworn Warrior", "Lyla, Lightsworn Sorceress"];

/// Punishment Dragon: "Must be Special Summoned (from your hand) by possessing 4 or more banished "Lightsworn" monsters with
/// different names." Four different banished Lightsworn let it come (3000/2600); three do not, nor can it be Normal Summoned.
#[test]
fn punishment_dragon_is_summoned_with_four_banished_lightsworn() {
    let punishment = card("Punishment Dragon");
    let ls = LIGHTSWORN.map(card);
    let spawns: Vec<Spawn> = ls.iter().map(|&l| banished(0, l)).chain([hand(0, punishment)]).collect();
    let Some(mut s) = duel(&[], &spawns) else { return };
    s.run(&[SpSummon(punishment)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", punishment), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, punishment), Some(3000), "{}", s.context());
    let spawns: Vec<Spawn> = ls[..3].iter().map(|&l| banished(0, l)).chain([hand(0, punishment)]).collect();
    let Some(mut s) = duel(&[], &spawns) else { return };
    assert!(s.run(&[SpSummon(punishment)]).is_err(), "three names are too few");
    let spawns: Vec<Spawn> = ls.iter().map(|&l| banished(0, l)).chain([hand(0, punishment)]).collect();
    let Some(mut s) = duel(&[], &spawns) else { return };
    assert!(s.run(&[Summon(punishment)]).is_err(), "cannot be Normal Summoned");
}

/// Punishment Dragon: "Once per turn (Quick Effect): You can pay 1000 LP; shuffle into the Decks, all cards in the GYs and all
/// face-up banished cards, except "Lightsworn" monsters." Both Graveyards' Feral Imps and the banished Blue-Eyes go back, the
/// Lightsworn monster in the Graveyard stays.
#[test]
fn punishment_dragon_shuffles_the_graveyards_and_banishments_except_lightsworn() {
    let [punishment, lumina, blue] = ["Punishment Dragon", "Lumina, Lightsworn Summoner", "Blue-Eyes White Dragon"].map(card);
    let spawns = [mon(0, punishment), grave(0, FILLER), grave(1, FILLER), grave(0, lumina), banished(1, blue), banished(0, lumina)];
    let Some(mut s) = duel(&[], &spawns) else { return };
    s.run(&[Activate(punishment)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 7000, "{}", s.context());
    assert_eq!((s.count(0, "grave", FILLER), s.count(1, "grave", FILLER), s.count(1, "removed", blue)), (0, 0, 0), "{}", s.context());
    assert_eq!((s.count(0, "grave", lumina), s.count(0, "removed", lumina)), (1, 1), "Lightsworn stay: {}", s.context());
}

/// Punishment Dragon: "Once per turn, if your "Lightsworn" monster's effect is activated: Send the top 4 cards of your Deck to the
/// GY." Lumina's effect (discard 1, Special Summon Garoth from the Graveyard) sends four cards from the Deck.
#[test]
fn punishment_dragon_mills_four_when_a_lightsworn_effect_is_activated() {
    let [punishment, lumina, jain] = ["Punishment Dragon", "Lumina, Lightsworn Summoner", "Jain, Lightsworn Paladin"].map(card);
    let spawns = [mon(0, punishment), mon(0, lumina), grave(0, jain), hand(0, FILLER)];
    let Some(mut s) = duel(&[], &spawns) else { return };
    let before = s.state()[0]["deck"].as_i64().unwrap();
    s.prefer(&[(0, FILLER), (0, jain)]);
    s.run(&[Activate(lumina)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", jain), 1, "Lumina's effect resolved: {}", s.context());
    assert_eq!(s.state()[0]["deck"].as_i64().unwrap(), before - 4, "four cards milled: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The partners of Judgment Dragon: Enlightenment Dragon and Twilight Twin Dragons
// ---------------------------------------------------------------------------------------------------------------

/// Twilight Twin Dragons: "If you control "Punishment Dragon": target 1 "Judgment Dragon" in your GY; add it to your hand, then
/// send the top 4 cards of your Deck to the GY."
#[test]
fn twilight_twin_dragons_adds_judgment_dragon_and_mills_four_with_punishment_dragon() {
    let [twin, punishment, judgment] = ["Twilight Twin Dragons", "Punishment Dragon", "Judgment Dragon"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, twin), mon(0, punishment), grave(0, judgment)]) else { return };
    let before = s.state()[0]["deck"].as_i64().unwrap();
    s.run(&[Activate(twin)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", judgment), 1, "{}", s.context());
    assert_eq!(s.state()[0]["deck"].as_i64().unwrap(), before - 4, "four cards milled: {}", s.context());
}

/// Enlightenment Dragon: "Must be Special Summoned (from your Extra Deck) by banishing the above monsters, 1 each from your field and
/// GY." Judgment Dragon on the field and Punishment Dragon in the Graveyard are banished.
#[test]
fn enlightenment_dragon_is_summoned_by_banishing_judgment_and_punishment_dragon() {
    let [enlightenment, judgment, punishment] = ["Enlightenment Dragon", "Judgment Dragon", "Punishment Dragon"].map(card);
    let Some(mut s) = duel(&[enlightenment], &[mon(0, judgment), grave(0, punishment)]) else { return };
    s.run(&[SpSummon(enlightenment)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", enlightenment), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", judgment), s.count(0, "removed", punishment)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Light and Darkness Ritual
// ---------------------------------------------------------------------------------------------------------------

/// Light and Darkness Ritual: "Ritual Summon "Black Luster Soldier - Soldier of Light and Darkness" ... Tribute monsters from your
/// hand or field, and/or banish monsters from your GY, whose total Levels equal or exceed its Level." Two Level 4 Feral Imps
/// are the Level 8, and the Soldier's summon trigger banishes team 1's monster.
#[test]
fn light_and_darkness_ritual_summons_the_soldier_of_light_and_darkness() {
    let [ritual, soldier] = ["Light and Darkness Ritual", "Black Luster Soldier - Soldier of Light and Darkness"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, ritual), hand(0, soldier), hand(0, FILLER), grave(0, FILLER), mon(1, FILLER)]) else { return };
    s.run(&[Activate(ritual), Chain(soldier)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", soldier), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", ritual), 1, "{}", s.context());
    assert_eq!(s.count(1, "removed", FILLER), 1, "the opponent's monster was banished by the Soldier: {}", s.context());
}

/// Light and Darkness Ritual: "If this card is in your GY: You can add this card and 1 card that mentions "Light and Darkness
/// Ritual" from your GY to your hand." With Skull Archfiend of Chaos in the Graveyard both come to the hand.
#[test]
fn light_and_darkness_ritual_returns_with_a_card_that_names_it() {
    let [ritual, skull] = ["Light and Darkness Ritual", "Skull Archfiend of Chaos"].map(card);
    let Some(mut s) = duel(&[], &[grave(0, ritual), grave(0, skull)]) else { return };
    s.run(&[Activate(ritual)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", ritual), s.count(0, "hand", skull)), (1, 1), "{}", s.context());
}

/// Skull Archfiend of Chaos: "If this card is in your hand or GY: You can target 3 other cards in the GYs and/or face-up banishment,
/// including a card that mentions "Light and Darkness Ritual"; place them on the bottom of the Deck in any order, and if you do,
/// Special Summon this card." From the hand, with the Ritual Spell and two Feral Imps in the Graveyard.
#[test]
fn skull_archfiend_of_chaos_shuffles_three_cards_and_summons_itself() {
    let [ritual, skull] = ["Light and Darkness Ritual", "Skull Archfiend of Chaos"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, skull), grave(0, ritual), grave(0, FILLER), grave(1, FILLER)]) else { return };
    s.prefer(&[(0, ritual), (0, FILLER), (1, FILLER)]);
    s.prefer_most(true);
    s.run(&[Activate(skull)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", skull), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", ritual), s.count(0, "grave", FILLER), s.count(1, "grave", FILLER)), (0, 0, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Prayers of the Voiceless Voice and Lo
// ---------------------------------------------------------------------------------------------------------------

const SKULL_GUARDIAN: &str = "Skull Guardian, Protector of the Voiceless Voice";

/// Prayers of the Voiceless Voice: "Ritual Summon any LIGHT Ritual Monster. You must also Tribute LIGHT monsters from your hand or
/// field whose total Levels equal or exceed the Level of the Ritual Monster." A-Assault Core and B-Buster Drake (LIGHT, 4 and 4)
/// are the Level 7 Skull Guardian's Tribute; a DARK Feral Imp does not count.
#[test]
fn prayers_of_the_voiceless_voice_ritual_summons_with_light_monsters() {
    let [prayers, skull, a, b] = ["Prayers of the Voiceless Voice", SKULL_GUARDIAN, "A-Assault Core", "B-Buster Drake"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, prayers), hand(0, skull), mon(0, a), mon(0, b)]) else { return };
    s.run(&[Activate(prayers)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", skull), 1, "{}", s.context());
    // Both were Tributed (A-Assault Core's own effect then took B-Buster Drake back to the hand from the Graveyard).
    assert_eq!((s.count(0, "grave", a), s.count(0, "grave", b) + s.count(0, "hand", b)), (1, 1), "{}", s.context());
    let Some(mut s) = duel(&[], &[hand(0, prayers), hand(0, skull), mon(0, FILLER), mon(0, FILLER)]) else { return };
    let err = s.run(&[Activate(prayers)]).expect_err("DARK monsters are no Tribute");
    assert!(err.contains("never became possible"), "{err}");
}

/// Skull Guardian, Protector of the Voiceless Voice: "If this card is Ritual Summoned: You can add 1 "Voiceless Voice" monster, or 1
/// Ritual Monster (Warrior or Dragon), from your Deck to your hand." Summoned by Prayers, it adds Lo (a "Voiceless Voice" monster)
/// from the Deck.
#[test]
fn skull_guardian_adds_a_voiceless_voice_monster_when_ritual_summoned() {
    let [prayers, skull, a, b, lo] =
        ["Prayers of the Voiceless Voice", SKULL_GUARDIAN, "A-Assault Core", "B-Buster Drake", "Lo, the Prayers of the Voiceless Voice"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, prayers), hand(0, skull), mon(0, a), mon(0, b), deck(0, lo)]) else { return };
    s.run(&[Activate(prayers), Chain(skull)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", skull), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", lo), 1, "{}", s.context());
}

/// Lo, the Prayers of the Voiceless Voice: "If you Ritual Summon exactly 1 LIGHT Ritual Monster (Warrior or Dragon) with a card
/// effect that requires use of monsters, this card can be used as the entire Tribute." Lo alone (Level 1) is the whole Tribute of
/// the Level 7 Skull Guardian; and Skull Guardian gains 2050 ATK while Lo is on the field or in the Graveyard (Lo, Tributed, may
/// also Special Summon itself back: either way it is one card of those two places).
#[test]
fn lo_is_the_entire_tribute_of_a_voiceless_voice_ritual_monster() {
    let [prayers, skull, lo] = ["Prayers of the Voiceless Voice", SKULL_GUARDIAN, "Lo, the Prayers of the Voiceless Voice"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, prayers), hand(0, skull), mon(0, lo)]) else { return };
    let base = {
        let Some(t) = duel(&[], &[mon(0, skull)]) else { return };
        t.attack_of(0, skull).unwrap()
    };
    s.run(&[Activate(prayers)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", skull), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", lo) + s.count(0, "grave", lo), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", prayers), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, skull), Some(base + 2050), "2050 ATK with Lo: {}", s.context());
}

/// Lo: "If a LIGHT Ritual Monster (Warrior or Dragon) is Special Summoned to your field, while this card is in your GY: You can
/// Special Summon this card." Prayers' Ritual Summon of Skull Guardian (Tributing A and B) brings Lo from the Graveyard.
#[test]
fn lo_summons_itself_from_the_graveyard_when_a_light_ritual_monster_arrives() {
    let [prayers, skull, a, b, lo] =
        ["Prayers of the Voiceless Voice", SKULL_GUARDIAN, "A-Assault Core", "B-Buster Drake", "Lo, the Prayers of the Voiceless Voice"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, prayers), hand(0, skull), mon(0, a), mon(0, b), grave(0, lo)]) else { return };
    s.run(&[Activate(prayers), Chain(lo)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", skull), s.count(0, "mzone", lo)), (1, 1), "{}", s.context());
}

/// Lo: "If this card is Normal or Special Summoned: You can place 1 "Voiceless Voice" Continuous Spell/Trap from your Deck face-up in
/// your Spell & Trap Zone." Normal Summoned, it places Barrier of the Voiceless Voice from the Deck.
#[test]
fn lo_places_a_voiceless_voice_continuous_card_when_summoned() {
    let [lo, barrier] = ["Lo, the Prayers of the Voiceless Voice", "Barrier of the Voiceless Voice"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, lo), deck(0, barrier)]) else { return };
    s.run(&[Summon(lo), Chain(lo)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", barrier), 1, "{}", s.context());
}

/// Prayers of the Voiceless Voice: "If a face-up LIGHT Ritual Monster(s) you control leaves the field by an opponent's card effect:
/// You can banish this card from your GY; Special Summon 1 "Sauravis ...", "Saffira ...", or "Skull Guardian ..." from your hand or
/// Deck, ignoring its Summoning conditions." (The game has only Skull Guardian of the three.) Team 1's Dark Hole destroys Skull
/// Guardian, and the second Skull Guardian comes from the Deck.
#[test]
fn prayers_banishes_itself_to_summon_a_ritual_monster_when_one_is_destroyed() {
    let [prayers, skull] = ["Prayers of the Voiceless Voice", SKULL_GUARDIAN].map(card);
    let Some(mut s) = duel(&[], &[mon(0, skull), grave(0, prayers), deck(0, skull), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[EndTurn, Chain(prayers)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", skull), s.count(0, "mzone", skull)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "removed", prayers), 1, "{}", s.context());
}
