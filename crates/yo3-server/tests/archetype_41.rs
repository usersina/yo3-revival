//! DM/GX/5D's support cards that name one of the game's cards, batch 41 (rows 7607-7638 of engine/added/cards.tsv): the cards
//! of Buster Blader (Wizard and Robot Buster Destruction Sword, Buster Dragon, Destruction Swordsman Fusion, Karma, Flash,
//! Memories, Prologue), Obelisk the Tormentor (Fist of Fate, Soul Energy MAX!!!, The Breaking Ruin God), Slifer the Sky Dragon
//! (Thunderforce Attack, The Revived Sky God), The Winged Dragon of Ra (Guardian Slime, Ancient Chant, Sun God Unification, The
//! True Sun God, Dangers of the Divine), Valkyrion and Berserkion (Imperion Magnum), Ring of Destruction (Destruction Dragon, Loop of
//! Destruction), The Legendary Fisherman, Magic Cylinder, Destiny Board (Dark Spirit's Mastery, Sentence of Doom), Temple of the
//! Kings (The Man with the Mark, Anubis the Last Judge, Treasures of the Kings, Defense of the Temple, Verdict of Anubis) and the
//! Knights (Arcana Triumph Joker, Joker's Knight).
//! These are printed cards, so every duel plays with anime cards off (`Scenario::start_field`); each effect goes through the real
//! core with both seats' client models checked after every step (`duelcheck::scenario`). A Trap or Quick-Play Spell answering the
//! opponent is Set first, and neither player has a Battle Phase in turn 1.
//! Covered: the signature cards (Destruction Swordsman Fusion, Robot Buster Destruction Sword, Prologue, Fist of Fate, Soul
//! Energy MAX!!!, The Breaking Ruin God, Thunderforce Attack, The Revived Sky God, Dangers of the Divine, Fisherman III, Verdict
//! of Anubis, Arcana Triumph Joker, Joker's Knight) and the seeded 30% of the rest (`random.Random(41)`: Sentence of Doom, The
//! Breaking Ruin God, Prologue, Destruction Sword Flash, The Revived Sky God, Imperion Magnum, Magical Cylinders, Soul Energy
//! MAX!!!, Dangers of the Divine, Fist of Fate), with The Man with the Mark for the Temple of the Kings.
//! The per-card fuzz flagged Robot Buster Destruction Sword, Destruction Swordsman Fusion, Destruction Sword Flash, Fist of Fate, Soul
//! Energy MAX!!!, The Breaking Ruin God, The Revived Sky God, Guardian Slime, Imperion Magnum, Anubis the Last Judge, Defense of the Temple
//! and Verdict of Anubis: each has a test below. Karma, Wizard Buster, Buster Dragon (by Prologue) and the Ra cards besides Dangers rest on
//! the fuzz alone.
//! The batch has no Tokens. One override: `engine/overrides/c511001489.lua`, the anime version of The Legendary Fisherman III (the
//! fuzz's failing duel, seed 83287: its double-damage cost indexed the banished group when the banish never resolved). Not covered: Sun God Unification at infinite LP (the coordinator's: `infinite_lp.rs`),
//! Magical Cylinders' doubling of Magic Cylinder's damage (it needs an attack at turn 3 of a Set Trap Set that turn), and the
//! once-a-game boards of Anubis the Last Judge, Destruction Dragon and Loop of Destruction. The batch has no Xyz, Link or
//! Pendulum clause (Buster Dragon is a Synchro Monster; Prologue summons it).
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
const RAIGEKI: u16 = 4343;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn face_up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// A duel with the given seed, team 0's Main Deck being `deck` and team 1's 40 Feral Imps; printed cards (anime off).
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

fn field_extra(extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], extra, spawns) }

fn removed(s: &Scenario, team: usize) -> usize {
    s.state()[team]["removed"].as_array().map_or(0, Vec::len)
}

fn mzone(s: &Scenario, team: usize) -> usize {
    s.state()[team]["mzone"].as_array().map_or(0, |z| z.iter().filter(|c| c["cid"].as_u64().is_some_and(|c| c != 0)).count())
}

fn never(err: String) {
    assert!(err.contains("never became possible"), "{err}");
}

// ---------------------------------------------------------------------------------------------------------------
// Buster Blader
// ---------------------------------------------------------------------------------------------------------------

/// Robot Buster Destruction Sword: "You can target 1 "Buster Blader" you control; equip this monster from your hand or field to that
/// monster. ... You can send this Equip Card to the GY; the monster that was equipped with this card gains 1000 ATK until the end of
/// this turn." Equipped to Buster Blader (2600), then sent to the Graveyard: 3600 ATK.
#[test]
fn robot_buster_destruction_sword_equips_and_adds_1000_atk() {
    let [sword, blader] = ["Robot Buster Destruction Sword", "Buster Blader"].map(card);
    let Some(mut s) = field(&[hand(0, sword), mon(0, blader)]) else { return };
    s.run(&[Activate(sword)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", sword), 1, "equipped: {}", s.context());
    s.run(&[Activate(sword)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", sword), 1, "sent to the Graveyard: {}", s.context());
    assert_eq!(s.attack_of(0, blader), Some(2600 + 1000), "{}", s.context());
}

/// Destruction Swordsman Fusion: "Fusion Summon 1 Fusion Monster from your Extra Deck, using monsters from your hand or either field as
/// Fusion Material, including a "Buster Blader" that it lists as material." Buster Blader and Curse of Dragon make Buster Blader, the
/// Dragon Destroyer Swordsman.
#[test]
fn destruction_swordsman_fusion_summons_the_dragon_destroyer() {
    let [fusion, blader, dragon, destroyer] =
        ["Destruction Swordsman Fusion", "Buster Blader", "Curse of Dragon", "Buster Blader, the Dragon Destroyer Swordsman"].map(card);
    let Some(mut s) = field_extra([&[destroyer], &[]], &[hand(0, fusion), hand(0, blader), hand(0, dragon)]) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", destroyer), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", blader), s.count(0, "grave", dragon)), (1, 1), "the materials: {}", s.context());
}

/// Prologue of the Destruction Swordsman: "Send 1 "Destruction Sword" card and 1 "Buster Blader" monster from your Deck to the
/// Graveyard...; Special Summon 1 "Buster Dragon" from your Extra Deck or Graveyard, but destroy it during the End Phase of the next
/// turn." Dragon Buster Destruction Sword and Buster Blader go from the Deck and Buster Dragon comes from the Extra Deck.
#[test]
fn prologue_of_the_destruction_swordsman_summons_buster_dragon() {
    let [prologue, sword, blader, dragon] =
        ["Prologue of the Destruction Swordsman", "Dragon Buster Destruction Sword", "Buster Blader", "Buster Dragon"].map(card);
    let Some(mut s) = duel_with(7, &deck_of(&[sword, blader]), [&[dragon], &[]], &[set(0, prologue)]) else { return };
    s.run(&[Activate(prologue)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", sword), s.count(0, "grave", blader)), (1, 1), "sent from the Deck: {}", s.context());
}

/// Destruction Sword Flash: "If you control a Fusion Monster that lists "Buster Blader" as Material: Banish all monsters your opponent
/// controls." With the Dragon Destroyer on the field both of the opponent's monsters are banished; without it the Trap is not offered.
#[test]
fn destruction_sword_flash_banishes_every_opposing_monster() {
    let [flash, destroyer] = ["Destruction Sword Flash", "Buster Blader, the Dragon Destroyer Swordsman"].map(card);
    let spawns = [set(0, flash), mon(0, destroyer), mon(1, DARK_MAGICIAN), mon(1, WARWOLF)];
    let Some(mut s) = field_extra([&[destroyer], &[]], &spawns) else { return };
    s.run(&[Activate(flash)]).unwrap();
    clean(&s);
    assert_eq!((mzone(&s, 1), removed(&s, 1)), (0, 2), "{}", s.context());
    assert_eq!(mzone(&s, 0), 1, "{}", s.context());
    let Some(mut s) = field(&[set(0, flash), mon(0, WARWOLF), mon(1, DARK_MAGICIAN)]) else { return };
    never(s.run(&[Activate(flash)]).expect_err("no Fusion Monster listing Buster Blader"));
}

// ---------------------------------------------------------------------------------------------------------------
// Obelisk the Tormentor and Slifer the Sky Dragon
// ---------------------------------------------------------------------------------------------------------------

/// Fist of Fate: "If you control a monster whose original name is "Obelisk the Tormentor": Negate the effects of 1 Effect Monster your
/// opponent controls, and if you do, destroy it, ... then, if you activated this card during your Main Phase, you can apply this effect.
/// Destroy all Spells and Traps your opponent controls." Magician of Faith and the opponent's Set Trap Hole are destroyed.
#[test]
fn fist_of_fate_destroys_an_effect_monster_and_the_opponents_spells_and_traps() {
    let [fist, obelisk, faith, hole] = ["Fist of Fate", "Obelisk the Tormentor", "Magician of Faith", "Trap Hole"].map(card);
    let Some(mut s) = field(&[hand(0, fist), mon(0, obelisk), mon(1, faith), set(1, hole)]) else { return };
    s.run(&[Activate(fist)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", faith), s.count(1, "grave", hole)), (1, 1), "both destroyed: {}", s.context());
    assert_eq!(s.count(0, "mzone", obelisk), 1, "{}", s.context());
    // Without Obelisk it is not offered.
    let Some(mut s) = field(&[hand(0, fist), mon(0, WARWOLF), mon(1, faith)]) else { return };
    never(s.run(&[Activate(fist)]).expect_err("no Obelisk"));
}

/// Soul Energy MAX!!!: "If you control "Obelisk the Tormentor" ...: Tribute 2 other face-up monsters; destroy as many monsters your
/// opponent controls as possible, and if you do, inflict 4000 damage to your opponent." Warwolf and Dark Blade are Tributed, the two
/// opposing monsters are destroyed and the opponent loses 4000 LP.
#[test]
fn soul_energy_max_tributes_two_monsters_for_4000_damage() {
    let [soul, obelisk, blade] = ["Soul Energy MAX!!!", "Obelisk the Tormentor", "Dark Blade"].map(card);
    let spawns = [set(0, soul), mon(0, obelisk), mon(0, WARWOLF), mon(0, blade), mon(1, DARK_MAGICIAN), mon(1, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, WARWOLF), (0, blade)]);
    s.run(&[Activate(soul)]).unwrap();
    clean(&s);
    assert_eq!(mzone(&s, 1), 0, "the opponent's monsters are destroyed: {}", s.context());
    assert_eq!((s.count(0, "mzone", obelisk), mzone(&s, 0)), (1, 1), "only Obelisk is left: {}", s.context());
    assert_eq!(s.lp(1), 4000, "{}", s.context());
}

/// The Breaking Ruin God: "Special Summon 1 "Obelisk the Tormentor" from your hand or GY, and if you do, it is unaffected by your
/// opponent's card effects this turn."
#[test]
fn the_breaking_ruin_god_summons_obelisk() {
    let [ruin, obelisk] = ["The Breaking Ruin God", "Obelisk the Tormentor"].map(card);
    let Some(mut s) = field(&[hand(0, ruin), hand(0, obelisk)]) else { return };
    s.run(&[Activate(ruin)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", obelisk), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", ruin), 1, "{}", s.context());
}

/// Thunderforce Attack: "If you control a monster whose original name is "Slifer the Sky Dragon": Destroy as many face-up monsters your
/// opponent controls as possible, then, if you activated this card during your Main Phase, you can apply the following effect. Draw
/// cards equal to the number of monsters destroyed ..., also you can only attack with 1 monster this turn." Two destroyed, two drawn.
#[test]
fn thunderforce_attack_destroys_the_opposing_monsters_and_draws_for_each() {
    let [attack, slifer] = ["Thunderforce Attack", "Slifer the Sky Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, attack), mon(0, slifer), mon(1, DARK_MAGICIAN), mon(1, WARWOLF)]) else { return };
    let hand_size = |s: &Scenario| s.state()[0]["hand"].as_array().map_or(0, Vec::len);
    let before = hand_size(&s);
    s.run(&[Activate(attack)]).unwrap();
    clean(&s);
    assert_eq!(mzone(&s, 1), 0, "{}", s.context());
    assert_eq!(hand_size(&s), before - 1 + 2, "Thunderforce Attack left the hand, two cards were drawn: {}", s.context());
}

/// The Revived Sky God: "Special Summon 1 "Slifer the Sky Dragon" from your GY, then each player draws until they have 6 cards in their
/// hand." (The Trap needs both hands below six cards: team 0 Normal Summons first.)
#[test]
fn the_revived_sky_god_summons_slifer_and_both_players_draw_to_six() {
    let [revived, slifer] = ["The Revived Sky God", "Slifer the Sky Dragon"].map(card);
    let Some(mut s) = field(&[set(0, revived), grave(0, slifer)]) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run(&[Summon(FILLER), Activate(revived)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", slifer), 1, "{}", s.context());
    let sizes = [0, 1].map(|t| s.state()[t]["hand"].as_array().map_or(0, Vec::len));
    assert_eq!(sizes, [6, 6], "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Winged Dragon of Ra
// ---------------------------------------------------------------------------------------------------------------

/// Dangers of the Divine: "Pay half your LP, then Tribute 1 monster; Special Summon 1 "The Winged Dragon of Ra" from your hand or
/// banishment, ignoring its Summoning conditions, and make its ATK/DEF 4000, but it cannot attack, also during the End Phase of the
/// next turn, return it to the hand." Warwolf is Tributed, 4000 LP are paid and Ra has 4000 ATK.
#[test]
fn dangers_of_the_divine_pays_half_the_lp_for_ra_at_4000() {
    let [danger, ra] = ["Dangers of the Divine", "The Winged Dragon of Ra"].map(card);
    let Some(mut s) = field(&[hand(0, danger), hand(0, ra), mon(0, WARWOLF)]) else { return };
    s.run(&[Activate(danger)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 4000, "{}", s.context());
    assert_eq!((s.count(0, "mzone", ra), s.count(0, "grave", WARWOLF)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, ra), Some(4000), "{}", s.context());
}

/// Imperion Magnum the Superconductive Battlebot: "Once per turn, during either player's turn, when your opponent activates a Spell/Trap
/// Card, or monster effect: You can negate the activation, and if you do, destroy that card." Team 1's Raigeki is negated and destroyed.
#[test]
fn imperion_magnum_negates_the_opponents_raigeki() {
    let magnum = card("Imperion Magnum the Superconductive Battlebot");
    let Some(mut s) = field_extra([&[magnum], &[]], &[mon(0, magnum), mon(0, WARWOLF), hand(1, RAIGEKI)]) else { return };
    s.run_both([&[Chain(magnum)], &[Activate(RAIGEKI)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", magnum), s.count(0, "mzone", WARWOLF)), (1, 1), "{}", s.context());
    assert_eq!(s.count(1, "grave", RAIGEKI), 1, "{}", s.context());
}

/// The Legendary Fisherman III: "Must be Special Summoned (from your hand) by Tributing 1 "The Legendary Fisherman". When this card is
/// Special Summoned: You can banish all monsters your opponent controls."
#[test]
fn the_legendary_fisherman_iii_banishes_the_opponents_monsters() {
    let [third, first] = ["The Legendary Fisherman III", "The Legendary Fisherman"].map(card);
    let Some(mut s) = field(&[hand(0, third), mon(0, first), mon(1, DARK_MAGICIAN), mon(1, WARWOLF)]) else { return };
    s.run(&[SpSummon(third), Chain(third)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", third), s.count(0, "grave", first)), (1, 1), "{}", s.context());
    assert_eq!((mzone(&s, 1), removed(&s, 1)), (0, 2), "{}", s.context());
}

/// The Legendary Fisherman III, anime version (override `c511001489.lua`): the double-damage effect's cost read the banished group even
/// when nothing was banished (no opposing monster): the engine reported a Lua error at the next damaging chain. Summoned against an
/// empty field, then Ookazi (800 damage to the opponent) is played: the chain goes on with no error and the damage is dealt.
#[test]
fn the_legendary_fisherman_iii_anime_version_survives_a_damage_chain_with_nothing_banished() {
    let [third, first, ookazi] = ["The Legendary Fisherman III", "The Legendary Fisherman", "Ookazi"].map(card);
    let dir = engine_dir();
    let Some(dir) = dir else { return };
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let spawns = [hand(0, third), mon(0, first), hand(0, ookazi)];
    let mut s = Scenario::start_anime_field(&dir, 7, 8000, decks, &spawns).unwrap();
    s.run(&[SpSummon(third), Activate(ookazi)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", third), 1, "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 800, "{}", s.context());
}

/// Magical Cylinders: "Set 1 "Magic Cylinder" directly from your Deck or GY."
#[test]
fn magical_cylinders_sets_magic_cylinder_from_the_deck() {
    let [cylinders, cylinder] = ["Magical Cylinders", "Magic Cylinder"].map(card);
    let Some(mut s) = duel_with(7, &deck_of(&[cylinder]), [&[], &[]], &[set(0, cylinders)]) else { return };
    s.run(&[Activate(cylinders)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", cylinder), 1, "{}", s.context());
}

/// Sentence of Doom: "You can target any number of your Fiend monsters that are banished or in your GY, up to the number of "Destiny
/// Board" and/or "Spirit Message" cards you control; add them to your hand." With one Destiny Board, one Fiend comes back.
#[test]
fn sentence_of_doom_returns_one_fiend_per_destiny_board() {
    let [sentence, board, skull] = ["Sentence of Doom", "Destiny Board", "Summoned Skull"].map(card);
    let spawns = [face_up(0, sentence), face_up(0, board), grave(0, skull), grave(0, skull)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, skull)]);
    s.run(&[Activate(sentence)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", skull), s.count(0, "grave", skull)), (1, 1), "one for the one Destiny Board: {}", s.context());
}

/// The Man with the Mark: "If this card is Normal or Special Summoned: You can take 1 "Temple of the Kings", or 1 Spell/Trap that
/// mentions it, from your Deck and either add it to your hand or send it to the GY." Temple of the Kings comes from the Deck.
#[test]
fn the_man_with_the_mark_takes_temple_of_the_kings() {
    let [man, temple] = ["The Man with the Mark", "Temple of the Kings"].map(card);
    let Some(mut s) = duel_with(7, &deck_of(&[temple]), [&[], &[]], &[hand(0, man)]) else { return };
    s.run(&[Summon(man), Chain(man)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", temple) + s.count(0, "grave", temple), 1, "in hand or Graveyard: {}", s.context());
}

/// Verdict of Anubis: "When your opponent activates a Spell/Trap Card, while you control 3 or more other Spells/Traps: Negate the
/// activation, and if you do, destroy that card." With three other Set cards Raigeki is negated; with two it is not.
#[test]
fn verdict_of_anubis_negates_a_spell_with_three_other_spells_and_traps() {
    let [verdict, hole] = ["Verdict of Anubis", "Trap Hole"].map(card);
    let Some(mut s) = field(&[set(0, verdict), set(0, hole), set(0, hole), set(0, hole), mon(0, WARWOLF), hand(1, RAIGEKI)]) else { return };
    s.run_both([&[ChainTo(verdict, RAIGEKI)], &[Activate(RAIGEKI)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", WARWOLF), 1, "Raigeki was negated: {}", s.context());
    assert_eq!((s.count(1, "grave", RAIGEKI), s.count(0, "grave", verdict)), (1, 1), "{}", s.context());
    let Some(mut s) = field(&[set(0, verdict), set(0, hole), set(0, hole), mon(0, WARWOLF), hand(1, RAIGEKI)]) else { return };
    never(s.run_both([&[ChainTo(verdict, RAIGEKI)], &[Activate(RAIGEKI)]]).expect_err("only two other cards"));
}

// ---------------------------------------------------------------------------------------------------------------
// The Knights
// ---------------------------------------------------------------------------------------------------------------

/// Arcana Triumph Joker: "If this card is in your hand or GY: You can send 1 "Queen's Knight", "King's Knight", and "Jack's Knight" from
/// your hand and/or face-up Monster Zone to the GY; Special Summon this card. This card gains 500 ATK x the combined number of cards in
/// both players' hands."
#[test]
fn arcana_triumph_joker_is_summoned_by_the_three_knights_and_grows_with_the_hands() {
    let [joker, queen, king, jack] = ["Arcana Triumph Joker", "Queen's Knight", "King's Knight", "Jack's Knight"].map(card);
    let Some(mut s) = field(&[hand(0, joker), hand(0, queen), hand(0, king), hand(0, jack)]) else { return };
    s.run(&[Activate(joker)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", joker), 1, "{}", s.context());
    assert_eq!([queen, king, jack].map(|c| s.count(0, "grave", c)), [1, 1, 1], "{}", s.context());
    let cards: usize = [0, 1].map(|t| s.state()[t]["hand"].as_array().map_or(0, Vec::len)).iter().sum();
    assert_eq!(s.attack_of(0, joker), Some(500 * cards as i64), "{} cards in the hands: {}", cards, s.context());
}

/// Joker's Knight: "You can send 1 "Queen's Knight", "King's Knight", or "Jack's Knight" from your Deck to the GY; Special Summon this card
/// from your hand."
#[test]
fn jokers_knight_sends_a_knight_from_the_deck_and_comes_from_the_hand() {
    let [joker, queen] = ["Joker's Knight", "Queen's Knight"].map(card);
    let Some(mut s) = duel_with(7, &deck_of(&[queen]), [&[], &[]], &[hand(0, joker)]) else { return };
    s.run(&[Activate(joker)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", joker), s.count(0, "grave", queen)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// What the fuzz flagged
// ---------------------------------------------------------------------------------------------------------------

/// Guardian Slime: "If you take battle or effect damage: You can Special Summon this card from your hand." Team 1's Ookazi hurts team 0
/// (the fuzz never chose it with a damaging effect): Guardian Slime comes from the hand.
#[test]
fn guardian_slime_comes_out_when_its_owner_takes_effect_damage() {
    let [slime, ookazi] = ["Guardian Slime", "Ookazi"].map(card);
    let Some(mut s) = field(&[hand(0, slime), hand(1, ookazi)]) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run_both([&[Chain(slime)], &[Activate(ookazi)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", slime), s.lp(0)), (1, 7200), "{}", s.context());
}

/// Defense of the Temple: "If you control "Temple of the Kings": You can banish this card from your GY; add 1 "Dangers of the Divine" from
/// your Deck to your hand."
#[test]
fn defense_of_the_temple_adds_dangers_of_the_divine_with_temple_of_the_kings() {
    let [defense, temple, danger] = ["Defense of the Temple", "Temple of the Kings", "Dangers of the Divine"].map(card);
    let Some(mut s) = duel_with(7, &deck_of(&[danger]), [&[], &[]], &[grave(0, defense), face_up(0, temple)]) else { return };
    s.run(&[Activate(defense)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", danger), removed(&s, 0)), (1, 1), "{}", s.context());
}

/// Verdict of Anubis: "...then if you control "Temple of the Kings", you can destroy as many monsters your opponent controls as possible,
/// then inflict damage to your opponent equal to half the total original ATK of those destroyed monsters." With Temple of the Kings and
/// two Set cards, Raigeki is negated and Dark Magician (2500) is destroyed: 1250 damage.
#[test]
fn verdict_of_anubis_with_temple_of_the_kings_destroys_monsters_and_burns() {
    let [verdict, hole, temple] = ["Verdict of Anubis", "Trap Hole", "Temple of the Kings"].map(card);
    let spawns = [set(0, verdict), set(0, hole), set(0, hole), face_up(0, temple), mon(0, WARWOLF), mon(1, DARK_MAGICIAN), hand(1, RAIGEKI)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run_both([&[Chain(verdict)], &[Activate(RAIGEKI)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", WARWOLF), 1, "Raigeki was negated: {}", s.context());
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 1250, "{}", s.context());
}

/// Anubis the Last Judge: "If a Spell/Trap(s) you control is destroyed by card effect: You can target 1 card your opponent controls;
/// destroy it." Team 1's Mystical Space Typhoon destroys my Set Trap Hole and Anubis destroys Dark Magician.
#[test]
fn anubis_the_last_judge_destroys_a_card_when_my_spell_or_trap_is_destroyed() {
    let [anubis, hole, mst] = ["Anubis the Last Judge", "Trap Hole", "Mystical Space Typhoon"].map(card);
    let Some(mut s) = field(&[mon(0, anubis), set(0, hole), mon(1, DARK_MAGICIAN), hand(1, mst)]) else { return };
    s.prefer(&[(0, hole), (1, DARK_MAGICIAN)]);
    s.run_both([&[Chain(anubis)], &[Activate(mst)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", hole), s.count(1, "grave", DARK_MAGICIAN)), (1, 1), "{}", s.context());
}
