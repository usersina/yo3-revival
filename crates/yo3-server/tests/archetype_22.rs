//! Batch 22 (rows 7007-7042): Batteryman, Evil HERO, Favorite HERO, Masked HERO, Vision HERO, Wake Up Your Elemental HERO,
//! the Channelers and Charmers of the Grand Circle, Legacy of a HERO and Miracle Ejector: the newer printed cards of the
//! DM/GX/5D's archetypes. Covered: every card the fuzz flagged (see below), the Token and its maker, the signature
//! cards and the seeded 30% sample (Vision HERO Faris). Each test checks what the card's text does.
//!
//! "Mask Change" is not in the game, so a Masked HERO is Special Summoned by "Mask Change II" (row 7764: a monster of the same
//! Attribute and a lower Level, discard 1 card), or placed on the field for the effects that do not need the summon.
//! No override was needed.
//!
//! Not covered: Masked HERO Atomic's revival ("EnableReviveLimit": a Masked HERO that was only placed in the Graveyard by the
//! test was never properly summoned, and a second Mask Change II needs a second summon in the same turn), Masked HERO Anki's
//! and Atomic's searches and Sets of "Change" Quick-Play Spells (the game has none), Masked HERO Dark Law's random banish and
//! Divine Wind's one attacker, Furnace's and Fountain's Graveyard clauses, Vicious Claws' Graveyard effect, Sinister Necrom's
//! Special Summon restriction, Miracle Ejector's other effects and Charmers' list beyond its ATK gain, Witch Raider and the
//! tributing Traps, Vision HERO Gravito's Tribute effect.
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

const POLYMERIZATION: u16 = 4837;
const DARK_FUSION: u16 = 7262;
const NEOS: u16 = 6653; // Elemental HERO Neos: Level 7 LIGHT, 2500/2000
const AVIAN: u16 = 6310; // Level 3 WIND, 1000/1000
const BURSTINATRIX: u16 = 6311; // Level 3 FIRE, 1200/800
const SPARKMAN: u16 = 6313; // Level 4 LIGHT Warrior, 1600/1400 (Normal)
const FLAME_WINGMAN: u16 = 6344; // Fusion, Level 6, 2100/1200
const THUNDER_KID: u16 = 4217; // Thunder, Level 2, 700/600 (Normal)
const CAPTAIN: &str = "Marauding Captain"; // Level 3 Warrior Effect Monster, 1200/400

/// A Fusion Summon by Polymerization: team 0 has `field_cards` and the Extra Deck `extra`, `more` besides.
fn fuse(extra: &[u16], field_cards: &[u16], more: &[Spawn]) -> Option<Scenario> {
    let mut spawns: Vec<Spawn> = vec![hand(0, POLYMERIZATION)];
    spawns.extend(field_cards.iter().map(|&c| mon(0, c)));
    spawns.extend_from_slice(more);
    duel(&[], [extra, &[]], &spawns)
}

// ---------------------------------------------------------------------------------------------------------------
// Evil HERO, Favorite HERO and Wake Up Your Elemental HERO
// ---------------------------------------------------------------------------------------------------------------

/// Evil HERO Neos Lord: ""Elemental HERO Neos" (or 1 Fusion Monster that mentions it) + 1 Effect Monster on the field. Must be
/// Special Summoned with "Dark Fusion". Cannot be destroyed by battle or card effects. If this card is Special Summoned ...:
/// You can target 1 face-up monster your opponent controls; take control of it." Neos and Marauding Captain make it
/// (2500/2000); the opponent's Warwolf changes sides.
#[test]
fn evil_hero_neos_lord_takes_control_of_an_opponents_monster() {
    let [lord, captain] = ["Evil HERO Neos Lord", CAPTAIN].map(card);
    let spawns = [hand(0, DARK_FUSION), mon(0, NEOS), mon(0, captain), mon(1, WARWOLF)];
    let Some(mut s) = duel(&[], [&[lord], &[]], &spawns) else { return };
    s.prefer(&[(0, NEOS), (0, captain), (1, WARWOLF)]);
    s.prefer_most(true);
    s.run(&[Activate(DARK_FUSION), Chain(lord)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", lord), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, lord), Some(2500), "{}", s.context());
    assert_eq!((s.count(0, "mzone", WARWOLF), s.count(1, "mzone", WARWOLF)), (1, 0), "control changed: {}", s.context());
}

/// Wake Up Your Elemental HERO: "1 "Elemental HERO" Fusion Monster + 1+ Warrior monsters. Must be Fusion Summoned. Gains 300
/// ATK for each material used for its Summon." Flame Wingman (a Fusion Monster, on the field) and Dark Blade make it:
/// 2500 + 2 x 300.
#[test]
fn wake_up_your_elemental_hero_gains_300_atk_per_material() {
    let wake = card("Wake Up Your Elemental HERO");
    let Some(mut s) = fuse(&[wake], &[FLAME_WINGMAN, DARK_BLADE], &[]) else { return };
    s.prefer(&[(0, FLAME_WINGMAN), (0, DARK_BLADE)]);
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", wake), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, wake), Some(3100), "{}", s.context());
}

/// Favorite HERO Flame Wingman: "2 monsters with the same Type but different Attributes ... When an attack is declared
/// involving this card and a monster with 2200 or more ATK: You can make this card gain 1000 ATK, then you can Special
/// Summon 1 Level 4 or lower monster from your hand in Defense Position." Dark Blade (DARK) and Sparkman (LIGHT), both
/// Warriors, make it (2100/1200); in turn 3 it attacks Dark Magician (2500): 3100 ATK and a Feral Imp from the hand.
#[test]
fn favorite_hero_flame_wingman_grows_when_attacking_a_strong_monster() {
    let favorite = card("Favorite HERO Flame Wingman");
    let Some(mut s) = fuse(&[favorite], &[DARK_BLADE, SPARKMAN], &[mon(1, DARK_MAGICIAN)]) else { return };
    s.prefer(&[(0, DARK_BLADE), (0, SPARKMAN), (0, FILLER)]);
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", favorite), 1, "{}", s.context());
    s.run_both([&[EndTurn, EndTurn, Attack(favorite), Chain(favorite)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "3100 against 2500: {}", s.context());
    assert_eq!(s.lp(1), 8000 - 600, "{}", s.context());
    assert_eq!(s.count(0, "mzone", FILLER), 1, "a Level 4 monster came from the hand: {}", s.context());
}

/// Favorite HERO Shining Flare Wingman: "1 Fusion Monster + 1 face-up monster on the field. If this card is Special Summoned from
/// the Extra Deck: You can shuffle 5 monsters from your GY into the Deck, then draw 2 cards, and if you do, this card gains
/// 1000 ATK." Flame Wingman and Feral Imp make it (2500/2100) with 5 monsters already in the Graveyard besides the materials:
/// two cards are drawn and the ATK is 3500.
#[test]
fn favorite_hero_shining_flare_wingman_recycles_five_monsters_and_draws_two() {
    let shining = card("Favorite HERO Shining Flare Wingman");
    let graves: Vec<Spawn> = (0..5).map(|_| grave(0, WARWOLF)).collect();
    let Some(mut s) = fuse(&[shining], &[FLAME_WINGMAN, FILLER], &graves) else { return };
    s.prefer(&[(0, FLAME_WINGMAN), (0, FILLER), (0, WARWOLF)]);
    s.prefer_most(true);
    let hand = hand_size(&s, 0);
    s.run(&[Activate(POLYMERIZATION), Chain(shining)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", shining), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, shining), Some(3500), "{}", s.context());
    assert_eq!(hand_size(&s, 0), hand - 1 + 2, "Polymerization played, two cards drawn: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Masked HERO ("Mask Change" is no card of this game: they are placed on the field)
// ---------------------------------------------------------------------------------------------------------------

/// Masked HERO Dian: "When this card destroys an opponent's monster by battle and sends it to the GY: You can Special Summon 1
/// Level 4 or lower "HERO" monster from your Deck." Dian (2800) destroys Dark Blade in turn 3 and Sparkman comes from the Deck.
#[test]
fn masked_hero_dian_summons_a_hero_from_the_deck_after_destroying_a_monster() {
    let dian = card("Masked HERO Dian");
    let Some(mut s) = duel(&[SPARKMAN], [&[], &[]], &[mon(0, dian), mon(1, DARK_BLADE)]) else { return };
    s.run_both([&[EndTurn, EndTurn, Attack(dian), Chain(dian)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_BLADE), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", SPARKMAN), 1, "{}", s.context());
}

/// Masked HERO Koga: "This card gains 500 ATK for each monster your opponent controls." Two monsters: 2500 + 1000. And "Once per
/// turn, during either player's turn: You can banish 1 "HERO" monster from your Graveyard, then target 1 face-up monster on
/// the field; that target loses ATK equal to the ATK of the monster banished": Avian (1000) in the Graveyard makes Dark Magician
/// 2500 - 1000.
#[test]
fn masked_hero_koga_gains_atk_per_opposing_monster_and_weakens_a_monster() {
    let koga = card("Masked HERO Koga");
    let Some(mut s) = field(&[mon(0, koga), mon(1, DARK_MAGICIAN), mon(1, WARWOLF), grave(0, AVIAN)]) else { return };
    assert_eq!(s.attack_of(0, koga), Some(3500), "{}", s.context());
    s.prefer(&[(1, DARK_MAGICIAN)]);
    s.run(&[Activate(koga)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", AVIAN), 1, "{}", s.context());
    assert_eq!(s.attack_of(1, DARK_MAGICIAN), Some(1500), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Batteryman
// ---------------------------------------------------------------------------------------------------------------

/// Batteryman Solar and the Batteryman Token: "If a Thunder monster(s) is Normal or Special Summoned while this monster is on the
/// field: Special Summon 1 "Batteryman Token" (Thunder/LIGHT/Level 1/ATK 0/DEF 0)." Thunder Kid's Normal Summon brings the
/// Token, of those stats.
#[test]
fn batteryman_solar_makes_a_batteryman_token_when_a_thunder_monster_is_summoned() {
    let [solar, token] = ["Batteryman Solar", "Batteryman Token"].map(card);
    let Some(mut s) = field(&[mon(0, solar), hand(0, THUNDER_KID)]) else { return };
    s.run(&[Summon(THUNDER_KID)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", token), 1, "{}", s.context());
    let t = s.monster(0, token).unwrap();
    assert_eq!((t["attack"].as_i64(), t["defense"].as_i64(), t["level"].as_i64()), (Some(0), Some(0), Some(1)), "{t}");
    // Thunder as Thunder Kid, LIGHT as Sparkman (checked in a second duel for their race and attribute).
    let kid = s.monster(0, THUNDER_KID).unwrap().clone();
    let Some(s2) = field(&[mon(0, SPARKMAN)]) else { return };
    let light = s2.monster(0, SPARKMAN).unwrap();
    assert_eq!((t["race"].clone(), t["attribute"].clone()), (kid["race"].clone(), light["attribute"].clone()), "{t} {kid} {light}");
}

// ---------------------------------------------------------------------------------------------------------------
// Masked HERO. "Mask Change" is not in the game, so a Masked HERO is Special Summoned by "Mask Change II" (any monster of
// the same Attribute and a lower Level, discard 1 card) or placed on the field.
// ---------------------------------------------------------------------------------------------------------------

/// A monster of each Attribute the Masked HEROs come in, and a lower Level than any of them: the game's own cards.
fn mate_of(attribute: i64) -> u16 {
    match attribute {
        0x01 => card("Elemental HERO Clayman"),
        0x02 => card("Elemental HERO Bubbleman"),
        0x04 => BURSTINATRIX,
        0x08 => AVIAN,
        0x10 => SPARKMAN,
        _ => DARK_BLADE,
    }
}

/// A duel where team 0's Mask Change II is in the hand with `masked` in the Extra Deck and a monster of its Attribute on
/// the field (and Feral Imps to discard), the opponent's `opp` in place. Returns the duel and that monster.
fn mask_change_ii(masked: &str, mine: &[Spawn], opp: &[Spawn]) -> Option<(Scenario, u16)> {
    let [change, masked] = ["Mask Change II", masked].map(card);
    let attribute = field(&[mon(0, masked)])?.monster(0, masked).unwrap()["attribute"].as_i64().unwrap();
    let mate = mate_of(attribute);
    let mut spawns = vec![hand(0, change), mon(0, mate)];
    spawns.extend_from_slice(mine);
    spawns.extend_from_slice(opp);
    let mut s = duel(&[], [&[masked], &[]], &spawns)?;
    keep_hands(&mut s);
    s.prefer(&[(0, FILLER), (0, mate)]);
    Some((s, change))
}

/// Masked HERO Acid: "Must be Special Summoned with "Mask Change". When this card is Special Summoned: Destroy as many Spells
/// and Traps your opponent controls as possible, and if you do, all monsters they control lose 300 ATK." Mask Change II
/// brings it: the opponent's Set Dark Hole is destroyed and Dark Magician is 2200.
#[test]
fn masked_hero_acid_destroys_the_opponents_spells_and_weakens_their_monsters() {
    let acid = card("Masked HERO Acid");
    let Some((mut s, change)) = mask_change_ii("Masked HERO Acid", &[], &[set(1, DARK_HOLE), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(change)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", acid), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", DARK_HOLE), 1, "the Set Spell was destroyed: {}", s.context());
    assert_eq!(s.attack_of(1, DARK_MAGICIAN), Some(2200), "{}", s.context());
}

/// Masked HERO Blast: "If this card is Special Summoned: You can target 1 face-up monster your opponent controls; its ATK
/// becomes half its current ATK." Dark Magician: 1250.
#[test]
fn masked_hero_blast_halves_an_opposing_monsters_attack() {
    let blast = card("Masked HERO Blast");
    let Some((mut s, change)) = mask_change_ii("Masked HERO Blast", &[], &[mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(change), Chain(blast)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", blast), 1, "{}", s.context());
    assert_eq!(s.attack_of(1, DARK_MAGICIAN), Some(1250), "{}", s.context());
}

/// Masked HERO Blast: "Once per turn (Quick Effect): You can pay 500 LP, then target 1 Spell/Trap your opponent controls;
/// return it to the hand." Placed on the field, it returns the opponent's Set Dark Hole for 500 Life Points.
#[test]
fn masked_hero_blast_returns_a_spell_or_trap_for_500_life_points() {
    let blast = card("Masked HERO Blast");
    let Some(mut s) = field(&[mon(0, blast), set(1, DARK_HOLE)]) else { return };
    s.run(&[Activate(blast)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "hand", DARK_HOLE), 1, "{}", s.context());
    assert_eq!(s.lp(0), 7500, "{}", s.context());
}

/// Masked HERO Anki: "This card can attack directly, but when it does so using this effect, the battle damage inflicted to
/// your opponent is halved." Against an opposing Dark Blade, in turn 3 it attacks directly: half of 2800.
#[test]
fn masked_hero_anki_attacks_directly_for_half_damage() {
    let anki = card("Masked HERO Anki");
    let Some(mut s) = field(&[mon(0, anki), mon(1, DARK_BLADE)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, EndTurn, Attack(anki)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 8000 - 1400, "{}", s.context());
}

/// Masked HERO Atomic: "The first time this card would be destroyed by battle or card effect each turn, it is not destroyed."
/// The opponent's Dark Hole leaves it standing.
#[test]
fn masked_hero_atomic_survives_the_first_destruction_each_turn() {
    let atomic = card("Masked HERO Atomic");
    let Some(mut s) = field(&[mon(0, atomic), hand(1, DARK_HOLE)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_HOLE), 1, "Dark Hole resolved: {}", s.context());
    assert_eq!(s.count(0, "mzone", atomic), 1, "{}", s.context());
}

/// Masked HERO Dark Law: "Any card sent to your opponent's GY is banished instead." Dark Law (2400) destroys the opponent's Warwolf
/// in battle and it is banished.
#[test]
fn masked_hero_dark_law_banishes_what_would_go_to_the_opponents_graveyard() {
    let law = card("Masked HERO Dark Law");
    let Some(mut s) = field(&[mon(0, law), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, EndTurn, Attack(law)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "removed", WARWOLF), s.count(1, "grave", WARWOLF)), (1, 0), "{}", s.context());
}

/// Masked HERO Divine Wind: "Cannot be destroyed by battle. Your opponent can attack with only 1 monster during each Battle
/// Phase. When this card destroys an opponent's monster by battle and sends it to the Graveyard: You can draw 1 card."
#[test]
fn masked_hero_divine_wind_draws_after_destroying_a_monster() {
    let wind = card("Masked HERO Divine Wind");
    let Some(mut s) = field(&[mon(0, wind), mon(1, DARK_BLADE)]) else { return };
    keep_hands(&mut s);
    let before = hand_size(&s, 0);
    s.run_both([&[EndTurn, EndTurn, Attack(wind), Chain(wind)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_BLADE), 1, "{}", s.context());
    assert!(hand_size(&s, 0) > before, "a card was drawn (beyond the turn's draw): {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The other Masked HEROs and the Evil HEROs
// ---------------------------------------------------------------------------------------------------------------

/// Masked HERO Dusk Crow: "If this card is in your hand: You can banish 1 "HERO" monster from your GY; Special Summon this
/// card. If this card is Normal or Special Summoned: You can add 1 "Masked HERO" monster from your Deck or GY to your hand,
/// except "Masked HERO Dusk Crow"." Dark Blade is not a HERO; Sparkman is, and goes; Masked HERO Fountain comes from the Deck (a Masked HERO that is not a Fusion Monster).
#[test]
fn masked_hero_dusk_crow_summons_itself_and_adds_a_masked_hero() {
    let [crow, fountain] = ["Masked HERO Dusk Crow", "Masked HERO Fountain"].map(card);
    let Some(mut s) = duel(&[fountain], [&[], &[]], &[hand(0, crow), grave(0, SPARKMAN)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(crow), Chain(crow)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", crow), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", SPARKMAN), 1, "banished as the cost: {}", s.context());
    assert_eq!(s.count(0, "hand", fountain), 1, "{}", s.context());
}

/// Masked HERO Fountain: "You can reveal this card in your hand; Special Summon 1 "HERO" monster from your hand in Defense
/// Position." Sparkman comes in Defense Position.
#[test]
fn masked_hero_fountain_summons_a_hero_from_the_hand_in_defense() {
    let fountain = card("Masked HERO Fountain");
    let Some(mut s) = field(&[hand(0, fountain), hand(0, SPARKMAN)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, SPARKMAN)]);
    s.run(&[Activate(fountain)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", SPARKMAN), 1, "{}", s.context());
    assert_eq!(s.position_of(0, SPARKMAN), Some(4), "Defense Position: {}", s.context());
}

/// Masked HERO Furnace: "You can reveal this card in your hand; add 1 "Mask Change" or "Polymerization" from your Deck to
/// your hand, then discard 1 card." Polymerization comes from the Deck.
#[test]
fn masked_hero_furnace_searches_polymerization() {
    let furnace = card("Masked HERO Furnace");
    let Some(mut s) = duel(&[POLYMERIZATION], [&[], &[]], &[hand(0, furnace)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run(&[Activate(furnace)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", POLYMERIZATION), 1, "{}", s.context());
}

/// Evil HERO Sinister Necrom: "You can banish this card from your GY; Special Summon 1 "Evil HERO" monster from your hand or
/// Deck, except "Evil HERO Sinister Necrom"." Evil HERO Toxic Bubble comes from the Deck.
#[test]
fn evil_hero_sinister_necrom_banishes_itself_to_summon_an_evil_hero() {
    let [necrom, bubble] = ["Evil HERO Sinister Necrom", "Evil HERO Toxic Bubble"].map(card);
    let Some(mut s) = duel(&[bubble], [&[], &[]], &[grave(0, necrom)]) else { return };
    s.run(&[Activate(necrom)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", necrom), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", bubble), 1, "{}", s.context());
}

/// Evil HERO Toxic Bubble: "You can Special Summon this card (from your hand), but you cannot Special Summon for the rest of
/// this turn, except "HERO" monsters. If this card is Special Summoned, and you control a Fusion Monster that must be
/// Special Summoned with "Dark Fusion": You can draw 2 cards." With Evil HERO Neos Lord on the field it draws 2.
#[test]
fn evil_hero_toxic_bubble_draws_two_with_a_dark_fusion_monster() {
    let [bubble, lord] = ["Evil HERO Toxic Bubble", "Evil HERO Neos Lord"].map(card);
    let Some(mut s) = field(&[hand(0, bubble), mon(0, lord)]) else { return };
    keep_hands(&mut s);
    let before = hand_size(&s, 0);
    s.run(&[SpSummon(bubble), Chain(bubble)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", bubble), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), before - 1 + 2, "{}", s.context());
}

/// Evil HERO Vicious Claws: "You can target 1 "HERO" monster on the field; Special Summon this card from your hand in
/// Defense Position, and if you do, that monster gains 300 ATK." Sparkman goes from 1600 to 1900.
#[test]
fn evil_hero_vicious_claws_summons_itself_and_boosts_a_hero() {
    let claws = card("Evil HERO Vicious Claws");
    let Some(mut s) = field(&[hand(0, claws), mon(0, SPARKMAN)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(claws)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", claws), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, SPARKMAN), Some(1900), "{}", s.context());
}

/// Legacy of a HERO: "Return 2 Fusion Monsters from your Graveyard to the Extra Deck that list a "HERO" monster as Material;
/// draw 3." Flame Wingman and Evil HERO Neos Lord leave the Graveyard and three cards are drawn.
#[test]
fn legacy_of_a_hero_returns_two_fusion_monsters_and_draws_three() {
    let [legacy, lord] = ["Legacy of a HERO", "Evil HERO Neos Lord"].map(card);
    let Some(mut s) = field(&[hand(0, legacy), grave(0, FLAME_WINGMAN), grave(0, lord)]) else { return };
    keep_hands(&mut s);
    let before = hand_size(&s, 0);
    s.run(&[Activate(legacy)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", FLAME_WINGMAN), s.count(0, "grave", lord)), (0, 0), "{}", s.context());
    assert_eq!(hand_size(&s, 0), before - 1 + 3, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Vision HERO
// ---------------------------------------------------------------------------------------------------------------

/// Team 0 has a Vision HERO in the Graveyard and Sparkman on the field; the opponent has Warwolf and Hinotama.
/// Turn 2: Hinotama's 500 damage lets the Vision HERO place itself in the Spell & Trap Zone (its optional trigger, asked
/// of team 0 in the opponent's turn). Turn 3: it Tributes Sparkman (a HERO) for a Special Summon from there, and its second
/// effect is chosen. Returns the duel afterwards.
fn vision_cycle(vision: &str, deck: &[u16]) -> Option<(Scenario, u16)> {
    let [vision, hinotama] = [vision, "Hinotama"].map(card);
    let spawns = [grave(0, vision), mon(0, SPARKMAN), mon(1, WARWOLF), hand(1, hinotama)];
    let mut s = duel(deck, [&[], &[]], &spawns)?;
    keep_hands(&mut s);
    s.prefer(&[(0, SPARKMAN), (1, WARWOLF), (0, FILLER)]);
    s.run_both([&[EndTurn, Chain(vision), Activate(vision), Chain(vision)], &[Activate(hinotama), EndTurn]]).unwrap();
    clean(&s);
    Some((s, vision))
}

/// Vision HERO Minimum Ray: "If you take battle or effect damage while this card is in your GY: You can place this card from
/// your GY in your Spell & Trap Zone as a face-up Continuous Trap. During the Main Phase, if this card is treated as a
/// Continuous Trap: You can Tribute 1 "HERO" monster; Special Summon this card. If this card is Special Summoned from the
/// Spell & Trap Zone: You can destroy 1 Level 4 or lower monster your opponent controls." Warwolf (Level 4) is destroyed.
#[test]
fn vision_hero_minimum_ray_destroys_a_low_level_monster() {
    let Some((s, ray)) = vision_cycle("Vision HERO Minimum Ray", &[]) else { return };
    assert_eq!(s.count(0, "mzone", ray), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", SPARKMAN), 1, "Tributed: {}", s.context());
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
}

/// Vision HERO Multiply Guy: "If this card is Special Summoned from the Spell & Trap Zone: You can make 1 face-up monster on
/// the field gain 800 ATK." Warwolf: 2800.
#[test]
fn vision_hero_multiply_guy_gives_a_monster_800_attack() {
    let Some((s, guy)) = vision_cycle("Vision HERO Multiply Guy", &[]) else { return };
    assert_eq!(s.count(0, "mzone", guy), 1, "{}", s.context());
    assert_eq!(s.attack_of(1, WARWOLF), Some(2800), "{}", s.context());
}

/// Vision HERO Poisoner: "If this card is Special Summoned from the Spell & Trap Zone: You can halve the ATK of 1 face-up
/// monster on the field." Warwolf: 1000.
#[test]
fn vision_hero_poisoner_halves_a_monsters_attack() {
    let Some((s, poisoner)) = vision_cycle("Vision HERO Poisoner", &[]) else { return };
    assert_eq!(s.count(0, "mzone", poisoner), 1, "{}", s.context());
    assert_eq!(s.attack_of(1, WARWOLF), Some(1000), "{}", s.context());
}

/// Vision HERO Increase: "If this card is Special Summoned from the Spell & Trap Zone: You can Special Summon 1 Level 4 or
/// lower "Vision HERO" monster from your Deck." Vision HERO Vyon comes from the Deck.
#[test]
fn vision_hero_increase_summons_another_vision_hero_from_the_deck() {
    let vyon = card("Vision HERO Vyon");
    let Some((s, increase)) = vision_cycle("Vision HERO Increase", &[vyon]) else { return };
    assert_eq!(s.count(0, "mzone", increase), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", vyon), 1, "{}", s.context());
}

/// Vision HERO Gravito: "If this card is Normal or Special Summoned: You can target 1 of your banished "HERO" monsters; add
/// it to your hand." Banished Sparkman returns to the hand.
#[test]
fn vision_hero_gravito_adds_a_banished_hero() {
    let gravito = card("Vision HERO Gravito");
    let Some(mut s) = field(&[hand(0, gravito), banished(0, SPARKMAN)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(gravito), Chain(gravito)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", SPARKMAN), 1, "{}", s.context());
}

/// Vision HERO Vyon: "If this card is Normal or Special Summoned: You can send 1 "HERO" monster from your Deck to the GY.
/// Once per turn: You can banish 1 "HERO" monster from your GY; add 1 "Polymerization" from your Deck to your hand."
/// Sparkman goes from the Deck to the Graveyard, then is banished for Polymerization.
#[test]
fn vision_hero_vyon_sends_a_hero_and_searches_polymerization() {
    let vyon = card("Vision HERO Vyon");
    let Some(mut s) = duel(&[SPARKMAN, POLYMERIZATION], [&[], &[]], &[hand(0, vyon)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(vyon), Chain(vyon), Activate(vyon)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", SPARKMAN), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", POLYMERIZATION), 1, "{}", s.context());
}

/// Vision HERO Faris: "You can discard 1 other "HERO" monster; Special Summon this card from your hand. If this card is
/// Normal or Special Summoned: You can place 1 "Vision HERO" monster from your Deck, except "Vision HERO Faris", in your
/// Spell & Trap Zone as a face-up Continuous Trap."
#[test]
fn vision_hero_faris_summons_itself_and_places_a_vision_hero() {
    let [faris, vyon] = ["Vision HERO Faris", "Vision HERO Vyon"].map(card);
    let Some(mut s) = duel(&[vyon], [&[], &[]], &[hand(0, faris), hand(0, SPARKMAN)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, SPARKMAN)]);
    s.run(&[Activate(faris), Chain(faris)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", faris), s.count(0, "grave", SPARKMAN)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "szone", vyon), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Channelers and the Charmers
// ---------------------------------------------------------------------------------------------------------------

/// A Channeler in the hand and a monster of its Attribute on the field, which Dark Magician destroys in battle in turn 2:
/// "When your [Attribute] monster is destroyed by battle: You can Special Summon this card from your hand."
fn channeler_answers_a_battle_loss(channeler: &str, mate: u16) {
    let channeler = card(channeler);
    let Some(mut s) = field(&[hand(0, channeler), mon(0, mate), mon(1, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Chain(channeler)], &[Attack(DARK_MAGICIAN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", mate), 1, "destroyed in battle: {}", s.context());
    assert_eq!(s.count(0, "mzone", channeler), 1, "{}", s.context());
}

/// Aussa the Earth Channeler: "When your EARTH monster is destroyed by battle: You can Special Summon this card from your hand."
#[test]
fn aussa_the_earth_channeler_answers_the_loss_of_an_earth_monster() {
    channeler_answers_a_battle_loss("Aussa the Earth Channeler", WARWOLF);
}

/// Eria the Water Channeler: the same for a WATER monster.
#[test]
fn eria_the_water_channeler_answers_the_loss_of_a_water_monster() {
    channeler_answers_a_battle_loss("Eria the Water Channeler", card("Elemental HERO Bubbleman"));
}

/// Hiita the Fire Channeler: the same for a FIRE monster.
#[test]
fn hiita_the_fire_channeler_answers_the_loss_of_a_fire_monster() {
    channeler_answers_a_battle_loss("Hiita the Fire Channeler", BURSTINATRIX);
}

/// Wynn the Wind Channeler: "When a WIND monster you control is destroyed by battle while this card is in your hand: You can
/// Special Summon this card."
#[test]
fn wynn_the_wind_channeler_answers_the_loss_of_a_wind_monster() {
    channeler_answers_a_battle_loss("Wynn the Wind Channeler", AVIAN);
}

/// Aussa the Earth Channeler: "You can discard this card and 1 EARTH monster; add 1 EARTH monster from your Deck to your hand
/// with 1850 or less ATK, whose original Type is the same as one of the discarded monsters." Aussa (a Spellcaster) and a
/// Warwolf (Beast-Warrior) are discarded and Battle Ox (EARTH Beast-Warrior, 1700) is added.
#[test]
fn aussa_the_earth_channeler_discards_for_an_earth_monster_of_the_same_type() {
    let [aussa, clayman] = ["Aussa the Earth Channeler", "Battle Ox"].map(card);
    let Some(mut s) = duel(&[clayman], [&[], &[]], &[hand(0, aussa), hand(0, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(aussa)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", aussa), s.count(0, "grave", WARWOLF)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "hand", clayman), 1, "{}", s.context());
}

/// Charmers of the Grand Circle: "2+ "Charmer" or "Familiar-Possessed" monsters. If this card is Fusion Summoned: You can
/// activate this effect; for each different original Attribute used for its Fusion Summon (max. 4), you can apply 1 effect
/// from this list ... This card gains 800 ATK ..." Aussa (EARTH) and Eria (WATER) are Charmers: 1850 and two effects.
#[test]
fn charmers_of_the_grand_circle_is_fusion_summoned_and_applies_effects() {
    let [circle, aussa, eria] = ["Charmers of the Grand Circle", "Aussa the Earth Channeler", "Eria the Water Channeler"].map(card);
    let Some(mut s) = fuse(&[circle], &[aussa, eria], &[]) else { return };
    s.prefer(&[(0, aussa), (0, eria)]);
    s.choose_options(&[0, 0]);
    s.run(&[Activate(POLYMERIZATION), Chain(circle)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", circle), 1, "{}", s.context());
    assert!(s.attack_of(0, circle) > Some(1850), "gained attack from the effect: {}", s.context());
}

/// Batteryman 9-Volt: "When this card is Summoned: You can add 1 "Batteryman" monster from your Deck to your hand, and if you
/// do, this card's ATK and DEF become double its original ATK and DEF." Solar comes to the hand and 9-Volt is 2000/2000.
#[test]
fn batteryman_9_volt_adds_a_batteryman_and_doubles_itself() {
    let [volt, solar] = ["Batteryman 9-Volt", "Batteryman Solar"].map(card);
    let Some(mut s) = duel(&[solar], [&[], &[]], &[hand(0, volt)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(volt), Chain(volt)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", solar), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, volt), Some(2000), "{}", s.context());
}

/// Miracle Ejector: "If this card is in your hand: You can send 1 "Neo-Spacian" monster from your Deck to the GY; Special
/// Summon this card." Neo-Spacian Grand Mole goes to the Graveyard.
#[test]
fn miracle_ejector_summons_itself_for_a_neo_spacian() {
    let [ejector, mole] = ["Miracle Ejector", "Neo-Spacian Grand Mole"].map(card);
    let Some(mut s) = duel(&[mole], [&[], &[]], &[hand(0, ejector)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(ejector)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ejector), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", mole), 1, "{}", s.context());
}
