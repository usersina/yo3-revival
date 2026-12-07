//! DM/GX/5D's archetype batch 31 (rows 7288-7322 of engine/added/cards.tsv): the Assault Blackwing monsters (Chidori, Kunai,
//! Kusanagi, Onimaru, Raikiri, Sayo, Sohaya), the other Blackwing cards the game never had (Auster, Boreastorm, Chinook,
//! Damascus, Decay, Gladius, Gofu and its Vague Shadow Token, Gram, Harmattan, Hillen, Kris, Nothung, Pinaki, Shamal, Sharnga,
//! Simoon, Tornado, Twin Shadow, Vata, Zonda, Full Armor Master, Obsidian Hawk Joe) and the Jurrac cards (Astero, Impact, Megalo,
//! Stego, Volcano).
//! Printed cards: a plain duel with the anime versions off (`Scenario::start_field`), each effect through the real core with both
//! seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: the cards the fuzz flagged (see the report), the Token (Gofu's two Vague Shadow Tokens), the signature cards
//! (Raikiri, Nothung, Gram, Twin Shadow, Full Armor Master, Jurrac Astero, Jurrac Impact, Blackwing - Gofu) and the seeded 30% of the
//! rest (`random.Random(31)`: Assault Blackwing - Chidori, Kunai, Raikiri, Onimaru, Blackwing - Auster, Twin Shadow, Shamal, Hillen,
//! Jurrac Astero, Jurrac Stego).
//! Not coverable: Onimaru's 3000 ATK for a Synchro Monster Synchro Summoned using only Synchro Monsters (Level 12 needs a board no
//! scenario builds: the Level-setting effect is covered), Hawk Joe's and Full Armor Master's Wedge Counter effects need an
//! opposing monster effect over several steps (Full Armor Master's immunity is covered).
//! Also covered from the fuzz: Blackwing - Sharnga. Left: Sohaya, Boreastorm, Obsidian Hawk Joe (Synchro chains and Tuner
//! conditions), Jurrac Volcano's Dinosaur-destroying ignition.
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



fn field_extra(extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], extra, spawns) }

fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }

/// Blackwing - Auster the South Wind: "When this card is Normal Summoned: You can target 1 of your banished Level 4 or lower
/// "Blackwing" monsters; Special Summon it in Defense Position." Kalut (Level 3) comes back from banishment in Defense Position.
#[test]
fn auster_brings_back_a_banished_blackwing_monster_in_defense_position() {
    let [auster, kalut] = ["Blackwing - Auster the South Wind", "Blackwing - Kalut the Moon Shadow"].map(card);
    let Some(mut s) = field(&[hand(0, auster), banished(0, kalut)]) else { return };
    s.run(&[Summon(auster), Chain(auster)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", kalut), 1, "{}", s.context());
    assert_eq!(s.position_of(0, kalut), Some(4), "Defense Position: {}", s.context());
}

/// Blackwing - Twin Shadow, a Trap: "Shuffle 2 of your "Blackwing" monsters (1 Tuner and 1 non-Tuner) that are banished and/or in your
/// GY into the Deck/Extra Deck; Special Summon 1 "Blackwing" Synchro Monster or "Black-Winged Dragon" from your Extra Deck whose Level
/// equals the total Levels of those 2 monsters." Gale (Tuner, Level 3) and Bora (Level 4) make Level 7: Blackwing Armor Master.
#[test]
fn twin_shadow_shuffles_two_blackwing_monsters_for_a_synchro_monster() {
    let [twin, gale, bora, armor] = ["Blackwing - Twin Shadow", "Blackwing - Gale the Whirlwind", "Blackwing - Bora the Spear", "Blackwing Armor Master"].map(card);
    let spawns = [set(0, twin), grave(0, gale), banished(0, bora)];
    let Some(mut s) = field_extra([&[armor], &[]], &spawns) else { return };
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    s.run(&[Activate(twin)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", armor), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", gale), s.count(0, "removed", bora)), (0, 0), "both went back: {}", s.context());
}

/// Assault Blackwing - Chidori the Rain Sprinkling: "This card gains 300 ATK for each "Blackwing" monster in your Graveyard." Gale and
/// Bora in the Graveyard make 2600 + 600.
#[test]
fn chidori_gains_attack_for_each_blackwing_monster_in_the_graveyard() {
    let [chidori, gale, bora] = ["Assault Blackwing - Chidori the Rain Sprinkling", "Blackwing - Gale the Whirlwind", "Blackwing - Bora the Spear"].map(card);
    let Some(s) = field(&[mon(0, chidori), grave(0, gale), grave(0, bora)]) else { return };
    assert_eq!(s.attack_of(0, chidori), Some(3200), "{}", s.context());
}

/// Assault Blackwing - Raikiri the Rain Shower: "Once per turn: You can target cards your opponent controls, up to the number of other
/// "Blackwing" monsters you control; destroy them." With one other Blackwing monster (Gale) it destroys one: Dark Magician, not Warwolf.
#[test]
fn raikiri_destroys_as_many_cards_as_it_has_blackwing_companions() {
    let [raikiri, gale] = ["Assault Blackwing - Raikiri the Rain Shower", "Blackwing - Gale the Whirlwind"].map(card);
    let Some(mut s) = field(&[mon(0, raikiri), mon(0, gale), mon(1, DARK_MAGICIAN), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, DARK_MAGICIAN)]);
    s.run(&[Activate(raikiri)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", DARK_MAGICIAN), s.count(1, "mzone", WARWOLF)), (1, 1), "{}", s.context());
}

/// Blackwing - Shamal the Sandstorm: "You can send this card from your hand or field to the GY; place 1 "Black Feather Whirlwind" from
/// your Deck face-up in your Spell & Trap Zone." Black Feather Whirlwind comes from the Deck.
#[test]
fn shamal_places_black_feather_whirlwind() {
    let [shamal, whirlwind] = ["Blackwing - Shamal the Sandstorm", "Black Feather Whirlwind"].map(card);
    let deck = deck_of(&[whirlwind]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[mon(0, shamal)]) else { return };
    s.run(&[Activate(shamal)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", shamal), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", whirlwind), 1, "{}", s.context());
}

/// Assault Blackwing - Kunai the Drizzle: "You can Special Summon this card (from your hand) by Tributing 1 "Blackwing" monster." Gale
/// is Tributed and Kunai comes from the hand (a Tuner then).
#[test]
fn kunai_comes_from_the_hand_by_tributing_a_blackwing_monster() {
    let [kunai, gale] = ["Assault Blackwing - Kunai the Drizzle", "Blackwing - Gale the Whirlwind"].map(card);
    let Some(mut s) = field(&[hand(0, kunai), mon(0, gale)]) else { return };
    s.run(&[SpSummon(kunai)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", kunai), s.count(0, "grave", gale)), (1, 1), "{}", s.context());
    let Some(mut s) = field(&[hand(0, kunai), mon(0, WARWOLF)]) else { return };
    let err = s.run(&[SpSummon(kunai)]).expect_err("no Blackwing monster to Tribute");
    assert!(err.contains("never became possible"), "{err}");
}

/// Assault Blackwing - Onimaru the Divine Thunder: "You can target 1 "Blackwing" monster in your Graveyard; this card's Level becomes
/// the same as that monster's. You can only use this effect once per Duel." Gale in the Graveyard turns Level 12 into Level 3.
#[test]
fn onimaru_takes_the_level_of_a_blackwing_monster_in_the_graveyard() {
    let [onimaru, gale] = ["Assault Blackwing - Onimaru the Divine Thunder", "Blackwing - Gale the Whirlwind"].map(card);
    let Some(mut s) = field(&[mon(0, onimaru), grave(0, gale)]) else { return };
    assert_eq!(s.level_of(0, onimaru), Some(12), "{}", s.context());
    s.run(&[Activate(onimaru)]).unwrap();
    clean(&s);
    assert_eq!(s.level_of(0, onimaru), Some(3), "{}", s.context());
}

/// Blackwing - Hillen the Tengu-wind: "If you take 2000 or more battle damage from your opponent's monster's direct attack while this
/// card is in your GY: Target 1 Level 3 or lower "Blackwing" monster in your GY; Special Summon both that monster and this card from
/// the GY, but negate their effects." Dark Magician (2500) attacks directly: Hillen and Gale come back.
#[test]
fn hillen_returns_after_a_big_direct_attack() {
    let [hillen, gale] = ["Blackwing - Hillen the Tengu-wind", "Blackwing - Gale the Whirlwind"].map(card);
    let Some(mut s) = field(&[grave(0, hillen), grave(0, gale), mon(1, DARK_MAGICIAN)]) else { return };
    s.run_both([&[], &[Attack(DARK_MAGICIAN)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 5500, "{}", s.context());
    assert_eq!((s.count(0, "mzone", hillen), s.count(0, "mzone", gale)), (1, 1), "{}", s.context());
}

/// Blackwing Full Armor Master: "Unaffected by other cards' effects." Team 1's Dark Hole destroys the other monsters and leaves it.
#[test]
fn full_armor_master_is_unaffected_by_dark_hole() {
    let [master, dark_hole] = ["Blackwing Full Armor Master", "Dark Hole"].map(card);
    let spawns = [mon(0, master), mon(0, WARWOLF), hand(1, dark_hole)];
    let Some(mut s) = field(&spawns) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn], &[Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", master), s.count(0, "grave", WARWOLF)), (1, 1), "{}", s.context());
}

/// Blackwing - Gram the Shining Star: "When this card is Synchro Summoned: You can Special Summon 1 Level 4 or lower non-Tuner
/// "Blackwing" monster from your hand, but its effects are negated." Blizzard (Level 2 Tuner) and Kalut (Level 3) make Gram (Level 5)
/// and Bora comes from the hand.
#[test]
fn gram_summons_a_blackwing_monster_from_the_hand_when_synchro_summoned() {
    let [gram, blizzard, kalut, bora] = ["Blackwing - Gram the Shining Star", "Blackwing - Blizzard the Far North", "Blackwing - Kalut the Moon Shadow", "Blackwing - Bora the Spear"].map(card);
    let Some(mut s) = field_extra([&[gram], &[]], &[mon(0, blizzard), mon(0, kalut), hand(0, bora)]) else { return };
    s.run(&[SpSummon(gram), Chain(gram)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", gram), s.count(0, "mzone", bora)), (1, 1), "{}", s.context());
}

/// Blackwing - Nothung the Starlight: "If this card is Special Summoned: Inflict 800 damage to your opponent, then 1 face-up monster
/// your opponent controls loses 800 ATK and DEF." Gale and Kalut (Level 3 and 3) make Level 6; Dark Magician falls to 1700 and team 1
/// to 7200.
#[test]
fn nothung_burns_and_weakens() {
    let [nothung, gale, kalut] = ["Blackwing - Nothung the Starlight", "Blackwing - Gale the Whirlwind", "Blackwing - Kalut the Moon Shadow"].map(card);
    let Some(mut s) = field_extra([&[nothung], &[]], &[mon(0, gale), mon(0, kalut), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[SpSummon(nothung)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 7200, "{}", s.context());
    assert_eq!(s.attack_of(1, DARK_MAGICIAN), Some(1700), "{}", s.context());
}

/// Blackwing - Vata the Emblem of Wandering: "If you control a "Blackwing" monster other than "Blackwing - Vata the Emblem of
/// Wandering", you can Special Summon this card (from your hand)." With Gale on the field it comes; with Warwolf it cannot.
#[test]
fn vata_comes_from_the_hand_next_to_a_blackwing_monster() {
    let [vata, gale] = ["Blackwing - Vata the Emblem of Wandering", "Blackwing - Gale the Whirlwind"].map(card);
    let Some(mut s) = field(&[hand(0, vata), mon(0, gale)]) else { return };
    s.run(&[SpSummon(vata)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", vata), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, vata), mon(0, WARWOLF)]) else { return };
    let err = s.run(&[SpSummon(vata)]).expect_err("no Blackwing monster");
    assert!(err.contains("never became possible"), "{err}");
}

/// Blackwing - Gofu the Vague Shadow: "Must first be Special Summoned (from your hand) while you control no monsters. When this card is
/// Special Summoned from the hand: You can Special Summon 2 "Vague Shadow Tokens" (Winged Beast-Type/DARK/Level 1/ATK 0/DEF 0)."
/// Gofu comes with two Vague Shadow Tokens; with a monster on the field it cannot be Special Summoned.
#[test]
fn gofu_comes_with_two_vague_shadow_tokens() {
    let [gofu, token] = ["Blackwing - Gofu the Vague Shadow", "Vague Shadow Token"].map(card);
    let Some(mut s) = field(&[hand(0, gofu)]) else { return };
    s.run(&[SpSummon(gofu), Chain(gofu)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gofu), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", token), 2, "two Vague Shadow Tokens: {}", s.context());
    assert_eq!(s.attack_of(0, token), Some(0), "{}", s.context());
    let Some(mut s) = field(&[hand(0, gofu), mon(0, WARWOLF)]) else { return };
    let err = s.run(&[SpSummon(gofu)]).expect_err("a monster is on the field");
    assert!(err.contains("never became possible"), "{err}");
}

/// Jurrac Impact, a Trap: "If you control a Dinosaur-Type monster with 2500 or more ATK: Destroy all cards on the field." Jurrac Astero
/// (2500) makes it possible and everything, Astero too, is destroyed; with a Dinosaur of 1700 ATK it cannot be activated.
#[test]
fn jurrac_impact_destroys_all_cards_with_a_strong_dinosaur() {
    let [impact, astero, guaiba] = ["Jurrac Impact", "Jurrac Astero", "Jurrac Guaiba"].map(card);
    let Some(mut s) = field(&[set(0, impact), mon(0, astero), mon(1, DARK_MAGICIAN)]) else { return };
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    s.run(&[Activate(impact)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", astero), s.count(1, "grave", DARK_MAGICIAN), s.count(0, "grave", impact)), (1, 1, 1), "{}", s.context());
    let Some(mut s) = field(&[set(0, impact), mon(0, guaiba)]) else { return };
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    let err = s.run(&[Activate(impact)]).expect_err("no Dinosaur with 2500 ATK");
    assert!(err.contains("never became possible"), "{err}");
}

/// Jurrac Astero: "Once per turn, when your opponent would Special Summon a monster(s) (Quick Effect): You can banish 2 Dinosaur
/// monsters from your GY; negate the Summon, and if you do, destroy that monster(s)." (Only a Summon outside a Chain: a Special Summon
/// by a procedure, not by an effect.) Team 1's Junk Giant, Special Summoned from its hand because Astero is a Level 5 or higher monster,
/// is negated and destroyed after Astero banishes Protops and Guaiba.
#[test]
fn jurrac_astero_negates_a_special_summon() {
    let [astero, protops, guaiba, giant] = ["Jurrac Astero", "Jurrac Protops", "Jurrac Guaiba", "Junk Giant"].map(card);
    let spawns = [mon(0, astero), grave(0, protops), grave(0, guaiba), hand(1, giant)];
    let Some(mut s) = field(&spawns) else { return };
    keep_hands(&mut s);
    s.run_both([&[Chain(astero)], &[SpSummon(giant)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", protops) + s.count(0, "removed", guaiba), 2, "{}", s.context());
    assert_eq!((s.count(1, "mzone", giant), s.count(1, "grave", giant)), (0, 1), "negated and destroyed: {}", s.context());
}

/// Jurrac Stego: "During your Main Phase: You can destroy 1 card you control, and if you do, send 1 Dinosaur monster from your Deck to
/// the GY, then you can Special Summon "Jurrac" monster(s) from your hand and/or Deck, except "Jurrac Stego", whose total Levels equal
/// the sent monster's Level." Warwolf is destroyed, Jurrac Guaiba (Level 4) is sent and Jurrac Velo (Level 4) comes from the hand.
#[test]
fn jurrac_stego_trades_a_card_for_a_dinosaur_and_a_jurrac_monster() {
    let [stego, guaiba, velo] = ["Jurrac Stego", "Jurrac Guaiba", "Jurrac Velo"].map(card);
    let deck = deck_of(&[guaiba]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[mon(0, stego), mon(0, WARWOLF), hand(0, velo)]) else { return };
    s.prefer(&[(0, WARWOLF), (0, guaiba), (0, velo)]);
    s.run(&[Activate(stego)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", guaiba), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", velo), 1, "{}", s.context());
}

/// Blackwing - Sharnga the Waning Moon: "If a monster with 2000 or more ATK is on the field, you can Special Summon this card (from
/// your hand)." Warwolf (2000) is on the field.
#[test]
fn blackwing_sharnga_summons_itself_beside_a_strong_monster() {
    let sharnga = card("Blackwing - Sharnga the Waning Moon");
    let Some(mut s) = field(&[hand(0, sharnga), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run(&[SpSummon(sharnga)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", sharnga), 1, "{}", s.context());
}
