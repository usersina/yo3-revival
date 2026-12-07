//! DM/GX/5D's archetype batch 21 (rows 6971-7006 of engine/added/cards.tsv): Contrast HERO, Destiny HERO, Elemental HERO
//! (the Neos Fusion Monsters, Core, the Wingmen and the support) and Evil HERO. These are printed cards: anime versions off.
//! Each effect goes through the real core with both seats' client models checked after every step (`duelcheck::scenario`);
//! neither player has a Battle Phase in turn 1, so team 0's attacks wait for turn 3. Fusion Monsters are made as the players
//! make them: Polymerization or Dark Fusion with the materials on the field, or the contact Summon of Cosmo and Nebula Neos.
//! Covered: the fuzz's flagged cards (Decider, Destroyer Phoenix Enforcer, Dominance, Dystopia, Brave Neos, Core, Flame
//! Wingman - Infernal Rage, Grandmerge, Liquid Soldier, Nebula Neos, Neos Kluger, Shadow Mist, Shining Neos Wingman, Solid
//! Soldier, Spirit of Neos, Thunder Giant - Voltic Thunder, Darkest Knight, Inferno Wing - Backfire; no duel failed), the signature
//! cards (Contrast HERO Chaos, Dystopia, Dusktopia, Dominance, Dangerous, Core, Cosmo and Nebula Neos, Shining Neos Wingman,
//! Honest Neos, Malicious Bane, Darkest Knight) and a seeded sample of the rest (Dreamer, Escuridao, Dead-End Prison). There are
//! no Tokens. No override. Not covered by a scenario: Elemental HERO Clay Guardian (only its anime version was flagged), Blazeman,
//! Evil HERO Adusted Gold and Infernal Rider, Sunrise, Destiny HERO - Denier, Drawhand, Drilldark and Dynatag (smoke test and
//! self-play only). Not coverable: the searches for "Favorite" cards (Flame Wingman - Infernal Rage) and for a "Change" Quick-Play
//! Spell (Shadow Mist, Anki) find no card in this game for "Favorite", and Contrast HERO Chaos' Masked HEROs need "Mask Change".
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

// The game's own cards.
const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
const DARK_BLADE: u16 = 5581; // Level 4 Warrior, 1800/1500, vanilla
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
const CLAYMAN: u16 = 6312; // Level 4 EARTH, 800/2000
const FLAME_WINGMAN: u16 = 6344; // Fusion, Level 6, 2100/1200
const AQUA_DOLPHIN: u16 = 6768; // Neo-Spacian, WATER
const DARK_PANTHER: u16 = 6772; // Neo-Spacian, DARK
const GRAND_MOLE: u16 = 6770; // Neo-Spacian, EARTH
const YUBEL: u16 = 7409;
const DIAMOND_DUDE: u16 = 6660; // Destiny HERO, Level 4, 1400/1600
const MALICIOUS: u16 = 6949; // Destiny HERO, Level 6, 800/800
const DASHER: u16 = 6753; // Destiny HERO, Level 6, 2100/1000
const DEFENDER: u16 = 6755; // Destiny HERO, Level 4, 100/2700
const MALICIOUS_EDGE: u16 = 7258; // Evil HERO, Level 7, 2600/1800

/// A Fusion Summon by Polymerization: team 0 has `hand_cards` and `field_cards` and the Extra Deck `extra`, and the plan
/// Activates Polymerization first.
fn fuse(extra: &[u16], hand_cards: &[u16], field_cards: &[u16], more: &[Spawn]) -> Option<Scenario> {
    let mut spawns: Vec<Spawn> = vec![hand(0, POLYMERIZATION)];
    spawns.extend(hand_cards.iter().map(|&c| hand(0, c)));
    spawns.extend(field_cards.iter().map(|&c| mon(0, c)));
    spawns.extend_from_slice(more);
    duel(&[], [extra, &[]], &spawns)
}

// ---------------------------------------------------------------------------------------------------------------
// Fusion Monsters of the Elemental HERO
// ---------------------------------------------------------------------------------------------------------------

/// Elemental HERO Core: "3 "Elemental HERO" monsters. Must be Fusion Summoned." Avian, Burstinatrix and Clayman (Polymerization)
/// make Core, 2700/2200, Level 9; the materials go to the Graveyard.
#[test]
fn core_is_fusion_summoned_from_three_elemental_heroes() {
    let core = card("Elemental HERO Core");
    let Some(mut s) = fuse(&[core], &[], &[AVIAN, BURSTINATRIX, CLAYMAN], &[]) else { return };
    s.prefer(&[(0, AVIAN), (0, BURSTINATRIX), (0, CLAYMAN)]);
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", core), 1, "{}", s.context());
    assert_eq!((s.attack_of(0, core), s.level_of(0, core)), (Some(2700), Some(9)), "{}", s.context());
    assert_eq!(s.count(0, "grave", CLAYMAN), 1, "{}", s.context());
}

/// Elemental HERO Core: "At the end of the Battle Phase, if this card battled: You can target 1 monster on the field; destroy
/// it." Core attacks the opponent's Dark Blade in turn 3 (2700 against 1800), and at the end of the Battle Phase destroys the
/// opponent's Warwolf.
#[test]
fn core_destroys_a_monster_at_the_end_of_a_battle_phase_it_fought_in() {
    let core = card("Elemental HERO Core");
    let Some(mut s) = duel(&[], [&[], &[]], &[mon(0, core), mon(1, DARK_BLADE), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF), (1, DARK_BLADE)]);
    s.run_both([&[EndTurn, EndTurn, Attack(core), Chain(core)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", DARK_BLADE) + s.count(1, "mzone", WARWOLF), 0, "both of the opponent's monsters are gone: {}", s.context());
}

/// Elemental HERO Shining Neos Wingman: ""Elemental HERO Neos" + 1 "Wingman" Fusion Monster ... Gains 300 ATK for each monster
/// in your GY ... If this card is Special Summoned: You can destroy cards your opponent controls up to the number of different
/// Attributes among the monsters on the field." Neos and Flame Wingman go to the Graveyard (3100 + 600) and the opponent's Dark
/// Blade (the field's second Attribute) is destroyed.
#[test]
fn shining_neos_wingman_gains_atk_per_graveyard_monster_and_destroys_a_card() {
    let shining = card("Elemental HERO Shining Neos Wingman");
    let Some(mut s) = fuse(&[shining, FLAME_WINGMAN], &[], &[NEOS, FLAME_WINGMAN], &[mon(1, DARK_BLADE)]) else { return };
    s.prefer(&[(1, DARK_BLADE)]);
    s.run(&[Activate(POLYMERIZATION), Chain(shining)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", shining), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, shining), Some(3100 + 300 * 2), "{}", s.context());
    assert_eq!(s.count(1, "grave", DARK_BLADE), 1, "{}", s.context());
}

/// Elemental HERO Cosmo Neos: ""Elemental HERO Neos" + 3 "Neo-Spacian" monsters with different Attributes. Must first be
/// Special Summoned (from your Extra Deck) by shuffling the above cards you control into the Deck. ... If this card is Special
/// Summoned from the Extra Deck: You can activate this effect; for the rest of this turn, your opponent cannot activate cards ...
/// Once per turn, during the End Phase: Shuffle this card into the Extra Deck, and if you do, destroy all cards your opponent
/// controls." Neos, Aqua Dolphin, Dark Panther and Grand Mole are shuffled in; the End Phase takes Cosmo Neos back and
/// destroys the opponent's Dark Blade.
#[test]
fn cosmo_neos_is_summoned_by_shuffling_its_materials_and_destroys_all_at_the_end_phase() {
    let cosmo = card("Elemental HERO Cosmo Neos");
    let spawns = [mon(0, NEOS), mon(0, AQUA_DOLPHIN), mon(0, DARK_PANTHER), mon(0, GRAND_MOLE), mon(1, DARK_BLADE)];
    let Some(mut s) = duel(&[], [&[cosmo], &[]], &spawns) else { return };
    let deck = deck_size(&s, 0);
    s.run(&[SpSummon(cosmo)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", cosmo), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, cosmo), Some(3500), "{}", s.context());
    assert_eq!(deck_size(&s, 0), deck + 4, "the four materials went back into the Deck: {}", s.context());
    s.run_both([&[EndTurn], &[]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", cosmo), 0, "shuffled into the Extra Deck: {}", s.context());
    assert_eq!(s.count(1, "mzone", DARK_BLADE), 0, "{}", s.context());
}

/// Elemental HERO Nebula Neos: ""Elemental HERO Neos" + "Neo-Spacian Grand Mole" + "Neo-Spacian Dark Panther" ... If this card
/// is Special Summoned from the Extra Deck: Draw cards equal to the number of cards your opponent controls, then negate the
/// effects of 1 face-up card on the field until the end of this turn. Once per turn, during the End Phase: Shuffle this card
/// into the Extra Deck, and if you do, banish all cards on the field face-down."
#[test]
fn nebula_neos_draws_for_each_opposing_card_and_banishes_everything_at_the_end_phase() {
    let nebula = card("Elemental HERO Nebula Neos");
    let captain = card(CAPTAIN); // an Effect Monster: the effects of a vanilla monster cannot be negated
    let spawns = [mon(0, NEOS), mon(0, GRAND_MOLE), mon(0, DARK_PANTHER), mon(1, captain), mon(1, WARWOLF)];
    let Some(mut s) = duel(&[], [&[nebula], &[]], &spawns) else { return };
    let hand = hand_size(&s, 0);
    keep_hands(&mut s);
    s.prefer(&[(1, captain), (0, FILLER)]); // the card whose effects it negates: not Nebula Neos itself (it would lose its End Phase effect)
    s.prefer_most(true);
    s.run(&[SpSummon(nebula)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", nebula), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), hand + 2, "two cards for the opponent's two monsters: {}", s.context());
    s.run_both([&[EndTurn, Chain(nebula)], &[]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", captain) + s.count(1, "mzone", WARWOLF), 0, "{}", s.context());
    assert_eq!(s.count(0, "mzone", nebula), 0, "{}", s.context());
}

/// Elemental HERO Neos Kluger: ""Elemental HERO Neos" + "Yubel" ... Before damage calculation, if this card battles an opponent's
/// monster: You can inflict damage to your opponent equal to that opponent's monster's ATK." Fusion Summoned in turn 1, it
/// attacks Dark Blade in turn 3: 1800 effect damage and (3000 - 1800) battle damage.
#[test]
fn neos_kluger_inflicts_the_attack_of_the_monster_it_battles() {
    let kluger = card("Elemental HERO Neos Kluger");
    let Some(mut s) = fuse(&[kluger], &[], &[NEOS, YUBEL], &[mon(1, DARK_BLADE)]) else { return };
    s.run_both([&[Activate(POLYMERIZATION), EndTurn, EndTurn, Attack(kluger), Chain(kluger)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_BLADE), 1, "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 1800 - 1200, "{}", s.context());
}

/// Elemental HERO Honest Neos: "(Quick Effect): You can discard this card, then target 1 "HERO" monster on the field; it gains
/// 2500 ATK until the end of this turn." Neos gains 2500 (5000).
#[test]
fn honest_neos_gives_a_hero_2500_atk() {
    let honest = card("Elemental HERO Honest Neos");
    let Some(mut s) = field(&[hand(0, honest), mon(0, NEOS)]) else { return };
    s.prefer(&[(0, NEOS)]);
    s.run(&[Activate(honest)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", honest), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, NEOS), Some(5000), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Destiny HERO
// ---------------------------------------------------------------------------------------------------------------

/// Destiny HERO - Dystopia: "2 "Destiny HERO" monsters. If this card is Special Summoned: You can target 1 Level 4 or lower
/// "Destiny HERO" monster in your GY; inflict damage to your opponent equal to that target's ATK." Malicious and Dasher make
/// it (2800/2400); Diamond Dude in the Graveyard (1400) costs the opponent 1400 LP.
#[test]
fn destiny_hero_dystopia_burns_for_a_destiny_hero_in_the_graveyard() {
    let dystopia = card("Destiny HERO - Dystopia");
    let Some(mut s) = fuse(&[dystopia], &[], &[MALICIOUS, DASHER], &[grave(0, DIAMOND_DUDE)]) else { return };
    s.prefer(&[(0, MALICIOUS), (0, DASHER), (0, DIAMOND_DUDE)]);
    s.run(&[Activate(POLYMERIZATION), Chain(dystopia)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, dystopia), Some(2800), "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 1400, "{}", s.context());
}

/// Destiny HERO - Dangerous: "1 "Destiny HERO" monster + 1 DARK Effect Monster (Quick Effect): You can discard 1 card; send 1
/// "Destiny HERO" monster from your hand or Deck to the GY, and if you do, "Destiny HERO" monsters you control gain 200 ATK for
/// each "Destiny HERO" monster in your GY until the end of this turn." Malicious (the Destiny HERO) and Gaia... a DARK Effect
/// Monster (Feral Imp is a vanilla: Destiny HERO - Defender is DARK Effect) make it; Diamond Dude from the Deck is sent, and
/// Dangerous (2000) gains 200 for each Destiny HERO in the Graveyard.
#[test]
fn destiny_hero_dangerous_sends_a_destiny_hero_and_grows() {
    let dangerous = card("Destiny HERO - Dangerous");
    let Some(mut s) = duel(&[DIAMOND_DUDE, DIAMOND_DUDE, DIAMOND_DUDE], [&[dangerous], &[]], &[hand(0, POLYMERIZATION), mon(0, MALICIOUS), mon(0, DEFENDER), hand(0, FILLER)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, MALICIOUS), (0, DEFENDER), (0, DIAMOND_DUDE), (0, FILLER)]);
    s.run(&[Activate(POLYMERIZATION), Activate(dangerous)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dangerous), 1, "{}", s.context());
    let destiny = [MALICIOUS, DEFENDER, DIAMOND_DUDE].iter().map(|&c| s.count(0, "grave", c)).sum::<usize>() as i64;
    assert_eq!(s.attack_of(0, dangerous), Some(2000 + 200 * destiny), "{} Destiny HERO in the Graveyard: {}", destiny, s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Evil HERO
// ---------------------------------------------------------------------------------------------------------------

/// Evil HERO Malicious Bane: "1 "Evil HERO" monster + 1 Level 5 or higher monster. Must be Special Summoned with "Dark Fusion".
/// Cannot be destroyed by battle or card effects. During your Main Phase: You can destroy all monsters your opponent controls
/// with ATK less than or equal to this card's, also this card gains 200 ATK for each monster destroyed this way..." Dark Fusion
/// with Malicious Edge and Dark Magician makes it (3000/3000); its effect destroys the opponent's Dark Blade and Warwolf
/// (3000 + 2 x 200).
#[test]
fn evil_hero_malicious_bane_destroys_the_weaker_monsters_and_grows() {
    let bane = card("Evil HERO Malicious Bane");
    let spawns = [hand(0, DARK_FUSION), mon(0, MALICIOUS_EDGE), mon(0, DARK_MAGICIAN), mon(1, DARK_BLADE), mon(1, WARWOLF)];
    let Some(mut s) = duel(&[], [&[bane], &[]], &spawns) else { return };
    s.prefer(&[(0, MALICIOUS_EDGE), (0, DARK_MAGICIAN)]);
    s.run(&[Activate(DARK_FUSION), Activate(bane)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", bane), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", DARK_BLADE) + s.count(1, "grave", WARWOLF), 2, "{}", s.context());
    assert_eq!(s.attack_of(0, bane), Some(3400), "{}", s.context());
}

/// Evil HERO Darkest Knight: "1 Fiend monster + 1 Warrior monster. Must be Special Summoned with "Dark Fusion". Monsters your
/// opponent controls lose ATK equal to the total original ATK of the materials used for this card's Fusion Summon." Feral Imp
/// (1300) and Dark Blade (1800): the opponent's Dark Magician (2500) falls to 0.
#[test]
fn evil_hero_darkest_knight_weakens_the_opponents_monsters() {
    let knight = card("Evil HERO Darkest Knight");
    let spawns = [hand(0, DARK_FUSION), mon(0, FILLER), mon(0, DARK_BLADE), mon(1, DARK_MAGICIAN)];
    let Some(mut s) = duel(&[], [&[knight], &[]], &spawns) else { return };
    s.prefer(&[(0, FILLER), (0, DARK_BLADE)]);
    s.run(&[Activate(DARK_FUSION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", knight), 1, "{}", s.context());
    assert_eq!(s.attack_of(1, DARK_MAGICIAN), Some(0), "2500 - 3100, not below 0: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The cards the fuzz flagged, the rest of the signature cards and the sample
// ---------------------------------------------------------------------------------------------------------------

const CAPTAIN: &str = "Marauding Captain"; // Level 3 Warrior Effect Monster, 1200/400
const SPARKMAN: u16 = 6313; // Level 4 LIGHT, 1600/1400 (Normal)
const NEO_SPACE: u16 = 6775;

/// Contrast HERO Chaos: "2 "Masked HERO" monsters ... Once per turn, during either player's turn: You can target 1 face-up card
/// on the field; negate that target's effects until the end of this turn." Masked HERO Dian and Koga (on the field) make it
/// (3000/2600), and the Effect it negates is the opponent's Marauding Captain's.
#[test]
fn contrast_hero_chaos_is_fused_from_two_masked_heroes_and_negates_a_card() {
    let [chaos, dian, koga, captain] = ["Contrast HERO Chaos", "Masked HERO Dian", "Masked HERO Koga", CAPTAIN].map(card);
    let Some(mut s) = fuse(&[chaos], &[], &[dian, koga], &[mon(1, captain)]) else { return };
    s.prefer(&[(0, dian), (0, koga)]);
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", chaos), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, chaos), Some(3000), "{}", s.context());
    s.prefer(&[(1, captain)]);
    s.run(&[Activate(chaos)]).unwrap();
    clean(&s);
}

/// Destiny HERO - Decider: "If this card is Normal or Special Summoned: You can add 1 "HERO" monster from your GY to your
/// hand during the End Phase of this turn." Summoned with Elemental HERO Avian in the Graveyard: Avian is in the hand after
/// the End Phase.
#[test]
fn destiny_hero_decider_adds_a_hero_from_the_graveyard_in_the_end_phase() {
    let decider = card("Destiny HERO - Decider");
    let Some(mut s) = field(&[hand(0, decider), grave(0, AVIAN)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(decider), Chain(decider)]).unwrap();
    clean(&s);
    s.run_both([&[EndTurn], &[]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", AVIAN), 1, "{}", s.context());
}

/// Destiny HERO - Destroyer Phoenix Enforcer: "1 Level 6 or higher "HERO" monster + 1 "Destiny HERO" monster. Monsters your
/// opponent controls lose 200 ATK for each "HERO" card in your GY. ... (Quick Effect): You can destroy both 1 card you control
/// and 1 card on the field." Dasher (Level 6) and Defender make it (2500/2100) and go to the Graveyard: the opponent's Dark
/// Blade falls to 1800 - 400; then the Quick Effect destroys our Feral Imp and the Dark Blade.
#[test]
fn destiny_hero_destroyer_phoenix_enforcer_weakens_and_destroys() {
    let enforcer = card("Destiny HERO - Destroyer Phoenix Enforcer");
    let Some(mut s) = fuse(&[enforcer], &[], &[DASHER, DEFENDER], &[mon(0, FILLER), mon(1, DARK_BLADE)]) else { return };
    s.prefer(&[(0, DASHER), (0, DEFENDER), (1, DARK_BLADE), (0, FILLER)]);
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", enforcer), 1, "{}", s.context());
    assert_eq!(s.attack_of(1, DARK_BLADE), Some(1800 - 400), "two HERO cards in the Graveyard: {}", s.context());
    s.prefer_most(true);
    s.run(&[Activate(enforcer)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", FILLER), s.count(1, "grave", DARK_BLADE), s.count(0, "mzone", enforcer)), (1, 1, 1), "{}", s.context());
}

/// Destiny HERO - Dominance: "3 "Destiny HERO" monsters. During your Main Phase: You can look at the top 5 cards of your Deck
/// or your opponent's Deck, then place them on the top of the Deck in any order." Malicious, Defender and Diamond Dude make it
/// (2900/2600, Level 10); its Main Phase effect rearranges a Deck (the Decks' sizes do not change).
#[test]
fn destiny_hero_dominance_is_fused_from_three_destiny_heroes_and_sorts_a_deck() {
    let dominance = card("Destiny HERO - Dominance");
    let Some(mut s) = fuse(&[dominance], &[], &[MALICIOUS, DEFENDER, DIAMOND_DUDE], &[]) else { return };
    s.prefer(&[(0, MALICIOUS), (0, DEFENDER), (0, DIAMOND_DUDE)]);
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!((s.attack_of(0, dominance), s.level_of(0, dominance)), (Some(2900), Some(10)), "{}", s.context());
    let (a, b) = (deck_size(&s, 0), deck_size(&s, 1));
    s.run(&[Activate(dominance)]).unwrap();
    clean(&s);
    assert_eq!((deck_size(&s, 0), deck_size(&s, 1)), (a, b), "{}", s.context());
}

/// Destiny HERO - Dusktopia: "1 "Destiny HERO" Fusion Monster + 1 "Destiny HERO" monster. ... Once per turn (Quick Effect): You
/// can target 1 monster on the field; make it unable to be destroyed by battle or card effects, and if you do, neither player
/// takes any battle damage from attacks involving that monster (these effects last until the end of this turn)." Destiny HERO
/// – Dangerous (on the field) and Defender make it (3000/3000); it protects a Feral Imp, then Dark Hole destroys every other
/// monster, Dusktopia too.
#[test]
fn destiny_hero_dusktopia_protects_a_monster_from_destruction() {
    let [dusktopia, dangerous] = ["Destiny HERO - Dusktopia", "Destiny HERO - Dangerous"].map(card);
    let spawns = [hand(0, POLYMERIZATION), hand(0, DARK_HOLE), mon(0, dangerous), mon(0, DEFENDER), mon(0, FILLER)];
    let Some(mut s) = duel(&[], [&[dusktopia], &[]], &spawns) else { return };
    s.prefer(&[(0, dangerous), (0, DEFENDER), (0, FILLER)]);
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dusktopia), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, dusktopia), Some(3000), "{}", s.context());
    s.run(&[Activate(dusktopia), Activate(DARK_HOLE)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", FILLER), 1, "the protected Feral Imp survived Dark Hole: {}", s.context());
    assert_eq!(s.count(0, "grave", dusktopia), 1, "{}", s.context());
}

/// Elemental HERO Brave Neos: ""Elemental HERO Neos" + 1 Level 4 or lower Effect Monster ... Gains 100 ATK for each "Neo-Spacian"
/// and "HERO" monster in your GY. When this card destroys an opponent's monster by battle: You can add 1 Spell/Trap from your
/// Deck to your hand that specifically lists the card "Elemental HERO Neos" in its text." Neos and Marauding Captain (a
/// Warrior, no HERO) make it: 2500 + 100 for Neos in the Graveyard; it destroys Warwolf in turn 3 and fetches Neo Space.
#[test]
fn brave_neos_gains_atk_and_adds_a_neos_spell_when_it_destroys_a_monster() {
    let [brave, captain] = ["Elemental HERO Brave Neos", CAPTAIN].map(card);
    let Some(mut s) = duel(&[NEO_SPACE], [&[brave], &[]], &[hand(0, POLYMERIZATION), mon(0, NEOS), mon(0, captain), mon(1, DARK_BLADE)]) else { return };
    s.run_both([&[Activate(POLYMERIZATION), EndTurn, EndTurn, Attack(brave), Chain(brave)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, brave), Some(2600), "{}", s.context());
    assert_eq!(s.count(1, "grave", DARK_BLADE), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", NEO_SPACE), 1, "{}", s.context());
}

/// Elemental HERO Flame Wingman - Infernal Rage: "2 "Elemental HERO" monsters with different Attributes ... You can Tribute this
/// card that was Fusion Summoned using a Normal Monster(s) as material; Special Summon 1 Level 7 or lower "Elemental HERO"
/// monster from your Deck or Extra Deck that cannot be Normal Summoned/Set, ignoring its Summoning conditions." Sparkman
/// (LIGHT) and Clayman (EARTH), Normal Monsters, make it; Tributing it brings Elemental HERO Flame Wingman from the Extra Deck.
#[test]
fn flame_wingman_infernal_rage_tributes_itself_for_a_level_7_or_lower_hero() {
    let rage = card("Elemental HERO Flame Wingman - Infernal Rage");
    let Some(mut s) = fuse(&[rage, FLAME_WINGMAN], &[], &[SPARKMAN, CLAYMAN], &[]) else { return };
    s.prefer(&[(0, SPARKMAN), (0, CLAYMAN)]);
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", rage), 1, "{}", s.context());
    s.run(&[Activate(rage)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", rage), s.count(0, "mzone", FLAME_WINGMAN)), (0, 1), "{}", s.context());
}

/// Elemental HERO Grandmerge: "2 "HERO" Normal Monsters. Gains ATK/DEF equal to the combined original Levels of the materials
/// used for its Fusion Summon x 300. When this card destroys an opponent's monster by battle: You can Tribute this card;
/// Special Summon 1 "Elemental HERO" Fusion Monster from your Extra Deck, ignoring its Summoning conditions..." Sparkman and
/// Clayman (4 + 4): 2400/2400; it destroys the Marauding Captain in turn 3 and Flame Wingman comes in its place.
#[test]
fn grandmerge_gains_300_per_material_level_and_brings_a_fusion_monster() {
    let [grandmerge, captain] = ["Elemental HERO Grandmerge", CAPTAIN].map(card);
    let Some(mut s) = duel(&[], [&[grandmerge, FLAME_WINGMAN], &[]], &[hand(0, POLYMERIZATION), mon(0, SPARKMAN), mon(0, CLAYMAN), mon(1, captain)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, grandmerge), Some(2400), "{}", s.context());
    s.run_both([&[EndTurn, EndTurn, Attack(grandmerge), Chain(grandmerge)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", captain), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", grandmerge), s.count(0, "mzone", FLAME_WINGMAN)), (0, 1), "{}", s.context());
}

/// Elemental HERO Liquid Soldier: "When this card is Normal Summoned: You can target 1 Level 4 or lower "HERO" monster in your
/// GY, except "Elemental HERO Liquid Soldier"; Special Summon it."
#[test]
fn liquid_soldier_summons_a_hero_from_the_graveyard() {
    let liquid = card("Elemental HERO Liquid Soldier");
    let Some(mut s) = field(&[hand(0, liquid), grave(0, AVIAN)]) else { return };
    s.run(&[Summon(liquid), Chain(liquid)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", liquid), s.count(0, "mzone", AVIAN)), (1, 1), "{}", s.context());
}

/// Elemental HERO Shadow Mist: "If this card is sent to the GY: You can add 1 "HERO" monster from your Deck to your hand,
/// except "Elemental HERO Shadow Mist"." Dark Hole sends it; Avian comes from the Deck.
#[test]
fn shadow_mist_adds_a_hero_when_it_is_sent_to_the_graveyard() {
    let mist = card("Elemental HERO Shadow Mist");
    let Some(mut s) = duel(&[AVIAN], [&[], &[]], &[mon(0, mist), hand(1, DARK_HOLE)]) else { return };
    s.prefer(&[(0, AVIAN)]);
    s.run_both([&[Chain(mist)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", mist), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", AVIAN), 1, "{}", s.context());
}

/// Elemental HERO Solid Soldier: "When this card is Normal Summoned: You can Special Summon 1 Level 4 or lower "HERO" monster
/// from your hand." Burstinatrix (Level 3) comes from the hand.
#[test]
fn solid_soldier_summons_a_hero_from_the_hand() {
    let solid = card("Elemental HERO Solid Soldier");
    let Some(mut s) = field(&[hand(0, solid), hand(0, BURSTINATRIX)]) else { return };
    s.run(&[Summon(solid), Chain(solid)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", solid), s.count(0, "mzone", BURSTINATRIX)), (1, 1), "{}", s.context());
}

/// Elemental HERO Spirit of Neos: "When an opponent's monster declares an attack: You can Special Summon this card from your
/// hand in Defense Position, and if you do, it cannot be destroyed by battle. If this card is Special Summoned: You can add
/// from your Deck to your hand 1 "Polymerization" or 1 Spell/Trap that mentions an "Elemental HERO" monster's card name."
/// Team 1's Feral Imp attacks team 0 in turn 2: Spirit of Neos comes in Defense and fetches Polymerization.
#[test]
fn spirit_of_neos_answers_an_attack_and_searches_polymerization() {
    let spirit = card("Elemental HERO Spirit of Neos");
    let Some(mut s) = duel(&[POLYMERIZATION], [&[], &[]], &[hand(0, spirit), mon(1, FILLER)]) else { return };
    keep_hands(&mut s); // the hand-size discard of team 0's first turn takes Feral Imps, not the Spirit
    s.run_both([&[Chain(spirit)], &[EndTurn, Attack(FILLER)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", spirit), 1, "{}", s.context());
    assert_eq!(s.position_of(0, spirit), Some(4), "{}", s.context());
    assert_eq!(s.count(0, "hand", POLYMERIZATION), 1, "{}", s.context());
}

/// Elemental HERO Thunder Giant - Voltic Thunder: "2 "Elemental HERO" monsters with different Attributes ... If this card is
/// Special Summoned and your opponent controls more cards than you do: You can destroy all other cards on the field." Sparkman
/// and Clayman make it; the opponent's three monsters against its one are all destroyed.
#[test]
fn voltic_thunder_destroys_the_other_cards_when_the_opponent_has_more() {
    let giant = card("Elemental HERO Thunder Giant - Voltic Thunder");
    let spawns = [mon(1, DARK_BLADE), mon(1, WARWOLF), mon(1, FILLER)];
    let Some(mut s) = fuse(&[giant], &[], &[SPARKMAN, CLAYMAN], &spawns) else { return };
    s.prefer(&[(0, SPARKMAN), (0, CLAYMAN)]);
    s.run(&[Activate(POLYMERIZATION), Chain(giant)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", giant), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", DARK_BLADE) + s.count(1, "grave", WARWOLF) + s.count(1, "grave", FILLER), 3, "{}", s.context());
}

/// Evil HERO Inferno Wing - Backfire: ""Elemental HERO Avian" or "Elemental HERO Burstinatrix" + 1 "HERO" monster. Must be
/// Special Summoned with "Dark Fusion". If this card is Special Summoned: You can add 1 "Dark Fusion" or 1 card that mentions it
/// from your Deck or GY to your hand, except Fusion Monsters." Dark Fusion with Avian and Burstinatrix makes it (2100/1200); a
/// second Dark Fusion comes from the Deck.
#[test]
fn inferno_wing_backfire_adds_a_dark_fusion_when_summoned() {
    let backfire = card("Evil HERO Inferno Wing - Backfire");
    let Some(mut s) = duel(&[DARK_FUSION], [&[backfire], &[]], &[hand(0, DARK_FUSION), mon(0, AVIAN), mon(0, BURSTINATRIX)]) else { return };
    s.prefer(&[(0, AVIAN), (0, BURSTINATRIX)]);
    s.run(&[Activate(DARK_FUSION), Chain(backfire)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", backfire), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", DARK_FUSION), 1, "the second Dark Fusion: {}", s.context());
}

/// Elemental HERO Escuridao: "1 "Elemental HERO" monster + 1 DARK monster. Must be Fusion Summoned. Gains 100 ATK for each
/// "Elemental HERO" monster in your GY." Avian and Dark Magician make it (2500, +100 for Avian in the Graveyard).
#[test]
fn escuridao_gains_100_atk_per_elemental_hero_in_the_graveyard() {
    let escuridao = card("Elemental HERO Escuridao");
    let Some(mut s) = fuse(&[escuridao], &[], &[AVIAN, DARK_MAGICIAN], &[]) else { return };
    s.prefer(&[(0, AVIAN), (0, DARK_MAGICIAN)]);
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, escuridao), Some(2600), "{}", s.context());
}

/// Evil HERO Dead-End Prison: "If you control a Fusion Monster that must be Special Summoned with "Dark Fusion", you can
/// Special Summon this card (from your hand)." Darkest Knight comes by Dark Fusion first; then Dead-End Prison (1700/1100).
/// Without it, it is not offered.
#[test]
fn dead_end_prison_comes_when_a_dark_fusion_monster_is_controlled() {
    let [prison, knight] = ["Evil HERO Dead-End Prison", "Evil HERO Darkest Knight"].map(card);
    let spawns = [hand(0, DARK_FUSION), hand(0, prison), mon(0, FILLER), mon(0, DARK_BLADE)];
    let Some(mut s) = duel(&[], [&[knight], &[]], &spawns) else { return };
    s.prefer(&[(0, FILLER), (0, DARK_BLADE)]);
    s.run(&[Activate(DARK_FUSION), SpSummon(prison)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", knight), s.count(0, "mzone", prison)), (1, 1), "{}", s.context());
    let Some(mut s) = field(&[hand(0, prison)]) else { return };
    never_possible(&mut s, &[SpSummon(prison)], "no Dark Fusion monster");
    clean(&s);
}

/// Destiny HERO - Dreamer: "During damage calculation, if your "Destiny HERO" monster battles and this card is in your GY: You
/// can Special Summon this card, and if you do, your monster cannot be destroyed by that battle, also you take no battle damage
/// from that battle." Team 1's Dark Blade (1800) attacks Malicious (800): with Dreamer in the Graveyard, Malicious stays and
/// no damage is dealt.
#[test]
fn destiny_hero_dreamer_protects_a_destiny_hero_in_battle() {
    let dreamer = card("Destiny HERO - Dreamer");
    let Some(mut s) = field(&[mon(0, MALICIOUS), grave(0, dreamer), mon(1, DARK_BLADE)]) else { return };
    s.run_both([&[Chain(dreamer)], &[EndTurn, Attack(DARK_BLADE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", MALICIOUS), 1, "Malicious was not destroyed: {}", s.context());
    assert_eq!(s.lp(0), 8000, "no battle damage: {}", s.context());
}
