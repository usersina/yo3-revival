//! DM/GX/5D's support batch 39 (rows 7543-7574 of engine/added/cards.tsv): the printed cards that name the game's "Gaia the
//! Dragon Champion" (Galloping Gaia, the Spiral cards, Curse of Dragon the Magical Knight Dragon), "Black Luster Soldier"
//! and "Gaia The Fierce Knight" (Gateway to Chaos, Envoy of Chaos, Beginning of Heaven and Earth, Artillery Catapult Turtle,
//! the Super Soldier cards and the Beginning and Evening Twilight Knights), "Umi" (Abyss-strom, the Phantasm Spiral Spells,
//! The Legendary Fisherman II, Sea Stealth Attack and II, Mega Fortress Whale, Doom Kraken, Electric Jellyfish, Fish Sonar,
//! Yorishiro of the Aqua, Amphibious Bugroth MK-11), the Skilled Blue and Brown Magicians, Generation Next and the Harpie
//! cards Alluring Mirror Split and Hysteric Sign.
//! These are printed cards: a plain duel with the anime versions off (`Scenario::start_field`), each effect through the real
//! core with both seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: the signature cards (Galloping Gaia, Spiral Fusion, Spiral Discharge, Spiral Reborn, Curse of Dragon the Magical
//! Knight Dragon, Super Soldier Ritual, Rebirth and Soul, Skilled Blue Magician, Artillery Catapult Turtle, Generation Next,
//! Doom Kraken, Electric Jellyfish, Mega Fortress Whale, Abyss-strom, Phantasm Spiral Battle, Amphibious Bugroth) and the
//! seeded 30% of the rest (`random.Random(39)`: Hysteric Sign, Beginning of Heaven and Earth, Alluring Mirror Split,
//! Galloping Gaia, Gateway to Chaos, Envoy of Chaos, Evening Twilight Knight, Fish Sonar, The Legendary Fisherman II,
//! Beginning Knight).
//! Not coverable: the clauses about a Phantasm Spiral Dragon and its Equip Spells (Phantasm Spiral Assault's win, Battle's and
//! Power's banish clause: the game has neither the Dragon nor the Equips), Sea Stealth II's Battle Phase start trigger (a
//! window the scenario's plan cannot open) and Skilled Brown Magician's effects beyond the Spell Counter.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 DARK Spellcaster, 2500/2100, vanilla

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn top(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }

fn duel_with(seed: u64, deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(deck, extra[0]), (&[FILLER; 40][..], extra[1])];
    // Cards spawned onto the Deck lie on top and the opening hand and the first draw would take them: seven Feral Imps go
    // on top of them first.
    let mut all: Vec<Spawn> = vec![];
    if spawns.iter().any(|s| s.team == 0 && matches!(s.place, Deck)) {
        all.extend((0..7).map(|_| top(0, FILLER)));
    }
    all.extend_from_slice(spawns);
    Some(Scenario::start_field(&dir, seed, 8000, decks, &all).unwrap())
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], [&[], &[]], spawns) }

fn field_extra(extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], extra, spawns) }

fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}

fn deck_size(s: &Scenario, team: usize) -> i64 {
    s.state()[team]["deck"].as_i64().unwrap()
}

fn not_offered(s: &mut Scenario, plan: &[yo3_server::duelcheck::scenario::Action]) {
    let err = s.run(plan).expect_err("the card is not offered");
    assert!(err.contains("never became possible"), "{err}");
    clean(s);
}


const POLYMERIZATION: u16 = 4837;
const DARK_BLADE: u16 = 5581; // Level 4 Warrior, 1800/1500
const SUIJIN: u16 = 4379; // Level 7 WATER
const TERROR: u16 = 4066; // Great White: Level 4 WATER Normal, 1600/800

// ---------------------------------------------------------------------------------------------------------------
// The Gaia the Dragon Champion cards
// ---------------------------------------------------------------------------------------------------------------

/// Galloping Gaia: "You can reveal 1 "Gaia The Fierce Knight" monster in your hand; add 1 Level 5 Dragon monster from your Deck to
/// your hand." Gaia The Fierce Knight is shown and Curse of Dragon (Level 5) comes from the Deck.
#[test]
fn galloping_gaia_trades_a_revealed_knight_for_a_level_5_dragon() {
    let [gallop, knight, dragon] = ["Galloping Gaia", "Gaia The Fierce Knight", "Curse of Dragon"].map(card);
    let Some(mut s) = field(&[hand(0, gallop), hand(0, knight), top(0, dragon)]) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(gallop), Activate(gallop)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", dragon), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", knight), 1, "revealed, not discarded: {}", s.context());
}

/// Spiral Fusion: "Fusion Summon 1 Dragon Fusion Monster from your Extra Deck, using monsters from your hand or field as Fusion
/// Material. If you Special Summoned "Gaia the Dragon Champion" by this effect, it gains 2600 ATK". Gaia The Fierce Knight and Curse
/// of Dragon make Gaia the Dragon Champion, 2600 + 2600 = 5200.
#[test]
fn spiral_fusion_makes_gaia_the_dragon_champion_stronger() {
    let [fusion, knight, dragon, champion] = ["Spiral Fusion", "Gaia The Fierce Knight", "Curse of Dragon", "Gaia the Dragon Champion"].map(card);
    let spawns = [hand(0, fusion), hand(0, knight), hand(0, dragon)];
    let Some(mut s) = field_extra([&[champion], &[]], &spawns) else { return };
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, champion), Some(5200), "{}", s.context());
    assert_eq!((s.count(0, "grave", knight), s.count(0, "grave", dragon)), (1, 1), "the materials: {}", s.context());
    let Some(mut s) = field_extra([&[champion], &[]], &[hand(0, fusion), hand(0, knight)]) else { return };
    not_offered(&mut s, &[Activate(fusion)]);
}

/// Spiral Discharge: "When an attack is declared involving your "Gaia the Dragon Champion": You can target 1 card on the field;
/// destroy it." The Champion attacks in turn 3 and the Discharge (face-up, Continuous) destroys team 1's Dark Magician before damage.
#[test]
fn spiral_discharge_destroys_a_card_when_the_champion_attacks() {
    let [discharge, champion] = ["Spiral Discharge", "Gaia the Dragon Champion"].map(card);
    let spawns = [up(0, discharge), mon(0, champion), mon(1, DARK_MAGICIAN)];
    let Some(mut s) = field_extra([&[champion], &[]], &spawns) else { return };
    s.prefer(&[(1, DARK_MAGICIAN)]);
    s.run_both([&[EndTurn, Attack(champion), Chain(discharge)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", discharge), 1, "a Continuous Trap stays: {}", s.context());
}

/// Spiral Reborn: "Target 1 Level 7 or lower Dragon monster in your GY; Special Summon it." Curse of Dragon returns from the
/// Graveyard; with no Dragon there it is not offered.
#[test]
fn spiral_reborn_brings_a_dragon_back() {
    let [reborn, dragon] = ["Spiral Reborn", "Curse of Dragon"].map(card);
    let Some(mut s) = field(&[set(0, reborn), grave(0, dragon)]) else { return };
    s.run(&[Activate(reborn)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", dragon), s.count(0, "grave", reborn)), (1, 1), "{}", s.context());
    let Some(mut s) = field(&[set(0, reborn), grave(0, DARK_BLADE)]) else { return };
    not_offered(&mut s, &[Activate(reborn)]);
}

/// Curse of Dragon, the Magical Knight Dragon: "If this card is Fusion Summoned: You can target 1 Spell/Trap in your GY that mentions
/// "Gaia the Dragon Champion"; add it to your hand." Polymerization with Dark Blade (Warrior) and Curse of Dragon (Level 5
/// Dragon) fuses it, and Spiral Reborn comes back from the Graveyard.
#[test]
fn curse_of_dragon_the_magical_knight_dragon_fetches_a_gaia_spell_from_the_graveyard() {
    let [magical, dragon, reborn] = ["Curse of Dragon, the Magical Knight Dragon", "Curse of Dragon", "Spiral Reborn"].map(card);
    let spawns = [hand(0, POLYMERIZATION), hand(0, DARK_BLADE), hand(0, dragon), grave(0, reborn)];
    let Some(mut s) = field_extra([&[magical], &[]], &spawns) else { return };
    s.run(&[Activate(POLYMERIZATION), Chain(magical)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", magical), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", reborn), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Skilled Blue Magician, Gateway to Chaos, Envoy of Chaos, the Chaos Soldier cards
// ---------------------------------------------------------------------------------------------------------------

/// Skilled Blue Magician: "Each time a Spell Card is activated, place 1 Spell Counter on this card when that Spell resolves (max 3).
/// You can Tribute this card with 3 Spell Counters on it; Special Summon 1 "Gaia The Fierce Knight" monster from your hand, Deck,
/// or GY." Three Pots of Greed give it three counters and it Tributes itself for Gaia from the Deck; with two it is not offered.
#[test]
fn skilled_blue_magician_collects_three_counters_for_gaia() {
    let [blue, pot, knight] = ["Skilled Blue Magician", "Pot of Greed", "Gaia The Fierce Knight"].map(card);
    let spawns = [mon(0, blue), hand(0, pot), hand(0, pot), hand(0, pot), top(0, knight)];
    let Some(mut s) = field(&spawns) else { return };
    s.run(&[Activate(pot), Activate(pot), Activate(pot), Activate(blue)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", knight), s.count(0, "grave", blue)), (1, 1), "{}", s.context());
    let Some(mut s) = field(&[mon(0, blue), hand(0, pot), hand(0, pot), top(0, knight)]) else { return };
    not_offered(&mut s, &[Activate(pot), Activate(pot), Activate(blue)]);
}

/// Gateway to Chaos: "When this card is activated: Add 1 "Black Luster Soldier" Ritual Monster or 1 "Gaia The Fierce Knight"
/// monster from your Deck to your hand." Gaia The Fierce Knight comes from the Deck.
#[test]
fn gateway_to_chaos_adds_a_knight_or_a_soldier() {
    let [gateway, knight] = ["Gateway to Chaos", "Gaia The Fierce Knight"].map(card);
    let Some(mut s) = field(&[hand(0, gateway), top(0, knight)]) else { return };
    s.run(&[Activate(gateway)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", knight), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", gateway), 1, "{}", s.context());
}

/// Envoy of Chaos: "During the Battle Phase (Quick Effect): You can discard this card, then target 1 "Black Luster Soldier" monster or
/// "Gaia The Fierce Knight" monster you control; it gains 1500 ATK until the end of this turn". Gaia The Fierce Knight (2300) is
/// 3800 after it and the Envoy is in the Graveyard.
#[test]
fn envoy_of_chaos_gives_a_knight_1500_attack_in_the_battle_phase() {
    let [envoy, knight] = ["Envoy of Chaos", "Gaia The Fierce Knight"].map(card);
    let Some(mut s) = field(&[hand(0, envoy), mon(0, knight), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, BattleActivate(envoy, ""), Attack(knight)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", envoy), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, knight), Some(3800), "{}", s.context());
    assert_eq!(s.lp(1), 8000 - (3800 - 2000), "the boosted Knight beat Warwolf: {}", s.context());
}

/// Beginning of Heaven and Earth: "Reveal 3 Warrior-Type monsters from your Deck, including at least 1 "Black Luster Soldier"
/// monster or "Gaia The Fierce Knight" monster, and have your opponent randomly pick 1. If they picked one of those, add it to your
/// hand and send the rest to the Graveyard. Otherwise, send them all to the Graveyard." Three revealed cards leave the Deck either way,
/// and the outcome matches the rule: the Knight is in the hand with the two Dark Blades in the Graveyard, or all three are in it.
#[test]
fn beginning_of_heaven_and_earth_reveals_three_warriors() {
    let [beginning, knight] = ["Beginning of Heaven and Earth", "Gaia The Fierce Knight"].map(card);
    let Some(mut s) = field(&[set(0, beginning), top(0, knight), top(0, DARK_BLADE), top(0, DARK_BLADE)]) else { return };
    let before = deck_size(&s, 0);
    s.run(&[Activate(beginning)]).unwrap();
    clean(&s);
    assert_eq!(deck_size(&s, 0), before - 3, "{}", s.context());
    let (in_hand, blades) = (s.count(0, "hand", knight), s.count(0, "grave", DARK_BLADE));
    let all_sent = s.count(0, "grave", knight) == 1 && blades == 2;
    assert!(all_sent || (in_hand == 1 && blades == 2), "added with the rest sent, or all three sent: {}", s.context());
}

/// Artillery Catapult Turtle: "You can Tribute 1 monster; Special Summon 1 "Gaia The Fierce Knight" monster, or 1 Level 5 Dragon
/// monster, from your hand or Deck." A Feral Imp is Tributed and the Knight comes from the hand.
#[test]
fn artillery_catapult_turtle_tributes_for_a_knight() {
    let [turtle, knight] = ["Artillery Catapult Turtle", "Gaia The Fierce Knight"].map(card);
    let Some(mut s) = field(&[mon(0, turtle), mon(0, FILLER), hand(0, knight)]) else { return };
    s.prefer(&[(0, FILLER), (0, knight)]);
    s.run(&[Activate(turtle)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", knight), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER) + s.count(0, "grave", turtle), 1, "one monster was Tributed: {}", s.context());
}

/// Super Soldier Ritual: "This card can be used to Ritual Summon any "Black Luster Soldier" Ritual Monster. You must also Tribute
/// monsters from your hand or field whose total Levels exactly equal 8." Two Level 4 Feral Imps on the field are Tributed for Black
/// Luster Soldier in the hand.
#[test]
fn super_soldier_ritual_summons_black_luster_soldier_for_level_8() {
    let [ritual, soldier] = ["Super Soldier Ritual", "Black Luster Soldier"].map(card);
    let Some(mut s) = field(&[hand(0, ritual), hand(0, soldier), mon(0, FILLER), mon(0, FILLER)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run(&[Activate(ritual)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", soldier), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 2, "{}", s.context());
    // Feral Imps in the hand count as well: Tributes may come from the hand.
}

/// Beginning Knight and Evening Twilight Knight: "A "Black Luster Soldier" monster Ritual Summoned using this card gains these
/// effects ... Once per turn: You can target 1 monster your opponent controls; banish it." Super Soldier Ritual with both Knights
/// (4 + 4 = 8) brings Black Luster Soldier, which banishes team 1's Dark Magician.
#[test]
fn the_beginning_and_twilight_knights_give_the_soldier_a_banishing_effect() {
    let [ritual, soldier, beginning, evening] = ["Super Soldier Ritual", "Black Luster Soldier", "Beginning Knight", "Evening Twilight Knight"].map(card);
    let spawns = [hand(0, ritual), hand(0, soldier), mon(0, beginning), mon(0, evening), mon(1, DARK_MAGICIAN)];
    // Team 0's Deck is all Dark Magicians (Level 7), so no Tribute of Levels 8 exists but the two Knights'.
    let Some(mut s) = duel_with(7, &[DARK_MAGICIAN; 40], [&[], &[]], &spawns) else { return };
    s.prefer(&[(0, beginning), (0, evening), (1, DARK_MAGICIAN)]);
    s.run(&[Activate(ritual)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", soldier), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", beginning), s.count(0, "grave", evening)), (1, 1), "the Knights were Tributed: {}", s.context());
    s.run(&[Activate(soldier)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "removed", DARK_MAGICIAN), 1, "banished by the gained effect: {}", s.context());
}

/// Beginning Knight and Evening Twilight Knight, in the Graveyard: "If this card is banished from the Graveyard: You can add 1 Ritual
/// Spell Card (the Evening Twilight Knight: 1 Ritual Monster) from your Deck to your hand." Soul Release banishes both: Black Luster
/// Ritual and Black Luster Soldier come from the Deck.
#[test]
fn the_knights_fetch_a_ritual_when_banished_from_the_graveyard() {
    let [beginning, evening, release, ritual, soldier] =
        ["Beginning Knight", "Evening Twilight Knight", "Soul Release", "Black Luster Ritual", "Black Luster Soldier"].map(card);
    let spawns = [hand(0, release), grave(0, beginning), grave(0, evening), top(0, ritual), top(0, soldier)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, beginning), (0, evening), (0, ritual), (0, soldier)]);
    s.prefer_most(true);
    s.run(&[Activate(release), Chain(beginning), Chain(evening)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", beginning), s.count(0, "removed", evening)), (1, 1), "{}", s.context());
    assert_eq!((s.count(0, "hand", ritual), s.count(0, "hand", soldier)), (1, 1), "{}", s.context());
}

/// Super Soldier Rebirth: "Target 1 "Black Luster Soldier" monster you control; send it to the Graveyard, and if you do, Special Summon
/// 1 "Black Luster Soldier" monster from your hand with a different name from that monster, ignoring its Summoning conditions."
/// Black Luster Soldier goes to the Graveyard and Envoy of the Beginning comes from the hand.
#[test]
fn super_soldier_rebirth_swaps_one_soldier_for_another() {
    let [rebirth, soldier, envoy] = ["Super Soldier Rebirth", "Black Luster Soldier", "Black Luster Soldier - Envoy of the Beginning"].map(card);
    let Some(mut s) = field(&[set(0, rebirth), mon(0, soldier), hand(0, envoy)]) else { return };
    s.run(&[Activate(rebirth)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", soldier), s.count(0, "mzone", envoy)), (1, 1), "{}", s.context());
}

/// Super Soldier Soul: "You can send 1 "Black Luster Soldier" monster from your hand to the Graveyard; until your opponent's next
/// End Phase, this card's ATK becomes 3000". Black Luster Soldier is sent and the Soul (0 ATK) has 3000. From the Graveyard it
/// banishes itself to add Beginning Knight from the Deck.
#[test]
fn super_soldier_soul_becomes_3000_and_fetches_a_knight() {
    let [soul, soldier, beginning] = ["Super Soldier Soul", "Black Luster Soldier", "Beginning Knight"].map(card);
    let Some(mut s) = field(&[mon(0, soul), hand(0, soldier)]) else { return };
    assert_eq!(s.attack_of(0, soul), Some(0), "{}", s.context());
    s.run(&[Activate(soul)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, soul), Some(3000), "{}", s.context());
    assert_eq!(s.count(0, "grave", soldier), 1, "{}", s.context());
    let Some(mut s) = field(&[grave(0, soul), top(0, beginning)]) else { return };
    s.run(&[Activate(soul)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", soul), s.count(0, "hand", beginning)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Generation Next and the Harpie cards
// ---------------------------------------------------------------------------------------------------------------

/// Generation Next: "If your LP are lower than your opponent's: Add to your hand, or Special Summon, 1 "Elemental HERO" monster,
/// "Kuriboh" monster, or "Neo-Spacian" monster from your Deck or GY, with ATK less than or equal to the difference in LPs". Team 1's
/// Warwolf attacks directly (team 0 has 6000 against 8000: a difference of 2000) and Elemental HERO Avian (1000) is added or
/// Special Summoned; at equal Life Points the Spell is not offered.
#[test]
fn generation_next_fetches_a_hero_up_to_the_life_point_difference() {
    let [next, avian] = ["Generation Next", "Elemental HERO Avian"].map(card);
    let Some(mut s) = field(&[hand(0, next), top(0, avian), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Activate(next)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 6000, "{}", s.context());
    assert_eq!(s.count(0, "hand", avian) + s.count(0, "mzone", avian), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, next), top(0, avian)]) else { return };
    not_offered(&mut s, &[Activate(next)]);
}

/// Alluring Mirror Split: "When a "Harpie Lady" or "Harpie Lady Sisters" you control is destroyed by battle: You can Special Summon 1
/// "Harpie" monster from your Deck with a different original name than the destroyed monster." Harpie Lady Sisters (1950) is
/// destroyed by team 1's Warwolf (2000) and Harpie Lady comes from the Deck. (Harpie Lady itself is not on the field in this test:
/// "Harpie Lady 1", whose name is always "Harpie Lady", is found by that name when a duel is set up.)
#[test]
fn alluring_mirror_split_calls_another_harpie_when_one_is_destroyed() {
    let [split, sisters, lady] = ["Alluring Mirror Split", "Harpie Lady Sisters", "Harpie Lady"].map(card);
    let Some(mut s) = field(&[up(0, split), mon(0, sisters), top(0, lady), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(split)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", sisters), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", lady), 1, "{}", s.context());
}

/// Hysteric Sign: "When this card is activated: Add 1 "Elegant Egotist" from your Deck or GY to your hand." Elegant Egotist
/// comes from the Deck.
#[test]
fn hysteric_sign_adds_elegant_egotist() {
    let [sign, egotist] = ["Hysteric Sign", "Elegant Egotist"].map(card);
    let Some(mut s) = field(&[hand(0, sign), top(0, egotist)]) else { return };
    s.run(&[Activate(sign)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", egotist), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", sign), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Umi cards
// ---------------------------------------------------------------------------------------------------------------

/// Doom Kraken: "If "Umi" is on the field (Quick Effect): You can target 1 WATER monster you control, except "Doom Kraken", and 1
/// monster your opponent controls; Special Summon this card from your hand, and if you do, return that monster you control to the
/// hand, and if you do that, destroy that opponent's monster." Umi is activated, Great White goes back to the hand, Warwolf is
/// destroyed and the Kraken is on the field.
#[test]
fn doom_kraken_swaps_a_water_monster_for_a_destruction() {
    let [kraken, umi] = ["Doom Kraken", "Umi"].map(card);
    let Some(mut s) = field(&[hand(0, umi), hand(0, kraken), mon(0, TERROR), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, TERROR), (1, WARWOLF)]);
    s.run(&[Activate(umi), Activate(kraken)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", kraken), 1, "{}", s.context());
    assert_eq!((s.count(0, "hand", TERROR), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
    let Some(mut s) = field(&[hand(0, kraken), mon(0, TERROR), mon(1, WARWOLF)]) else { return };
    not_offered(&mut s, &[Activate(kraken)]);
}

/// Electric Jellyfish: "You can send 1 "Umi" from your hand, Deck, or face-up field to the GY; Special Summon 1 WATER monster from your
/// hand." Umi goes to the Graveyard and Great White comes from the hand.
#[test]
fn electric_jellyfish_trades_umi_for_a_water_monster() {
    let [jelly, umi] = ["Electric Jellyfish", "Umi"].map(card);
    let Some(mut s) = field(&[mon(0, jelly), hand(0, umi), hand(0, TERROR)]) else { return };
    s.run(&[Activate(jelly)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", umi), s.count(0, "mzone", TERROR)), (1, 1), "{}", s.context());
}

/// Mega Fortress Whale: "If "Umi" is on the field: You can activate this effect; your WATER monsters can attack directly this turn."
/// With Umi, the Whale (2550) attacks directly in turn 3 despite team 1's Warwolf standing.
#[test]
fn mega_fortress_whale_lets_water_monsters_attack_directly() {
    let [whale, umi] = ["Mega Fortress Whale", "Umi"].map(card);
    let Some(mut s) = field(&[hand(0, umi), mon(0, whale), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[Activate(umi), EndTurn, Activate(whale), Attack(whale)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 8000 - 2750, "a direct attack past Warwolf (2550, +200 for a Fish under Umi): {}", s.context());
}

/// Amphibious Bugroth MK-11: "While "Umi" is not on the field, this card gains 700 ATK, also it cannot attack directly. While "Umi" is
/// on the field: You can target 1 face-up non-WATER monster on the field; destroy it." Its ATK is 1850 + 700 = 2550 without Umi and
/// 1850 - 200 (Umi lowers a Machine) = 1650 with it, and then it destroys team 1's Warwolf.
#[test]
fn amphibious_bugroth_gains_attack_without_umi_and_destroys_with_it() {
    let [bugroth, umi] = ["Amphibious Bugroth MK-11", "Umi"].map(card);
    let Some(mut s) = field(&[hand(0, umi), mon(0, bugroth), mon(1, WARWOLF)]) else { return };
    assert_eq!(s.attack_of(0, bugroth), Some(2550), "{}", s.context());
    s.prefer(&[(1, WARWOLF)]);
    s.run(&[Activate(umi), Activate(bugroth)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, bugroth), Some(1650), "no more bonus, and Umi takes 200 from a Machine: {}", s.context());
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
}

/// Abyss-strom: "Send 1 face-up "Umi" you control to the Graveyard; send all Spell and Trap Cards on the field to the Graveyard."
/// With Umi activated, Abyss-strom clears both players' Spells and Traps (team 1's Set Swords of Revealing Light included).
#[test]
fn abyss_strom_sends_umi_and_every_spell_and_trap_to_the_graveyard() {
    let [strom, umi, swords] = ["Abyss-strom", "Umi", "Swords of Revealing Light"].map(card);
    let Some(mut s) = field(&[hand(0, umi), set(0, strom), set(1, swords)]) else { return };
    s.run(&[Activate(umi), Activate(strom)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", umi), s.count(0, "grave", strom), s.count(1, "grave", swords)), (1, 1, 1), "{}", s.context());
}

/// Phantasm Spiral Battle: "If all monsters you control are Normal Monsters (min. 1): Target 1 card your opponent controls; destroy
/// it." With Warwolf (Normal) alone it destroys team 1's Dark Magician; with an Effect Monster beside it (Skilled Blue Magician)
/// it is not offered.
#[test]
fn phantasm_spiral_battle_destroys_a_card_while_only_normal_monsters_are_controlled() {
    let [battle, effect] = ["Phantasm Spiral Battle", "Skilled Blue Magician"].map(card);
    let Some(mut s) = field(&[set(0, battle), mon(0, WARWOLF), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(battle)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "{}", s.context());
    let Some(mut s) = field(&[set(0, battle), mon(0, WARWOLF), mon(0, effect), mon(1, DARK_MAGICIAN)]) else { return };
    not_offered(&mut s, &[Activate(battle)]);
}

/// The Legendary Fisherman II: "If this face-up card is destroyed by battle, or leaves the field because of an opponent's card effect
/// while its owner controls it: You can add 1 Level 7 WATER monster from your Deck to your hand." Team 1's Dark Magician (2500)
/// destroys it (2200) in battle and Suijin comes from the Deck.
#[test]
fn the_legendary_fisherman_ii_adds_a_level_7_water_monster() {
    let fisherman = card("The Legendary Fisherman II");
    let Some(mut s) = field(&[mon(0, fisherman), top(0, SUIJIN), mon(1, DARK_MAGICIAN)]) else { return };
    s.run_both([&[EndTurn, Chain(fisherman)], &[Attack(DARK_MAGICIAN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", fisherman), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", SUIJIN), 1, "{}", s.context());
}

/// Fish Sonar: "Add 1 Level 7 or lower monster from your Deck to your hand, that mentions "Umi", or is a WATER Normal Monster, then if
/// "Umi" is on the field, you can Special Summon 1 WATER Normal Monster from your Deck." Great White is added; with Umi on the
/// field a second WATER Normal Monster (Giant Red Seasnake) is Special Summoned as well.
#[test]
fn fish_sonar_adds_a_water_normal_monster_and_with_umi_summons_another() {
    let [sonar, umi] = ["Fish Sonar", "Umi"].map(card);
    let seasnake = 4453; // Giant Red Seasnake: Level 4 WATER Normal
    let Some(mut s) = field(&[hand(0, sonar), top(0, TERROR)]) else { return };
    s.run(&[Activate(sonar)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", TERROR), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, sonar), hand(0, umi), top(0, TERROR), top(0, seasnake)]) else { return };
    s.prefer(&[(0, TERROR), (0, seasnake)]);
    s.run(&[Activate(umi), Activate(sonar)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", TERROR), s.count(0, "mzone", seasnake)), (1, 1), "{}", s.context());
}

/// Sea Stealth Attack: "When this card is activated: You can activate 1 "Umi" from your hand or GY." Set and activated, it activates
/// the Umi in the hand: Umi stands face-up beside the Trap.
#[test]
fn sea_stealth_attack_activates_umi_from_the_hand() {
    let [attack, umi] = ["Sea Stealth Attack", "Umi"].map(card);
    let Some(mut s) = field(&[set(0, attack), hand(0, umi)]) else { return };
    s.run(&[Activate(attack)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "szone", umi), s.count(0, "szone", attack)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "hand", umi), 0, "{}", s.context());
}

/// Yorishiro of the Aqua: "You can banish this card from your GY, then target 1 "Umi" in your GY; add it to your hand." Umi comes
/// back to the hand and the Yorishiro is banished.
#[test]
fn yorishiro_of_the_aqua_returns_umi_from_the_graveyard() {
    let [yorishiro, umi] = ["Yorishiro of the Aqua", "Umi"].map(card);
    let Some(mut s) = field(&[grave(0, yorishiro), grave(0, umi)]) else { return };
    s.run(&[Activate(yorishiro)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", umi), s.count(0, "removed", yorishiro)), (1, 1), "{}", s.context());
}

/// Skilled Brown Magician: "Each time a Spell Card is activated, place 1 Spell Counter on this card when that Spell resolves (max. 3).
/// You can remove 1 Spell Counter from this card, then activate 1 of these effects; This card gains 1500 ATK, and its Level is
/// increased by 1. / Add 1 "Kuriboh" monster or 1 "Multiply" from your Deck or GY to your hand." Pot of Greed gives it a counter, and
/// its first effect makes it 300 + 1500 = 1800 ATK at Level 5; without a Spell it has no counter to remove.
#[test]
fn skilled_brown_magician_spends_a_spell_counter_for_attack() {
    let [brown, pot] = ["Skilled Brown Magician", "Pot of Greed"].map(card);
    let Some(mut s) = field(&[mon(0, brown), hand(0, pot)]) else { return };
    s.choose_options(&[0]);
    s.run(&[Activate(pot), Activate(brown)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, brown), Some(1800), "{}", s.context());
    assert_eq!(s.level_of(0, brown), Some(5), "{}", s.context());
    let Some(mut s) = field(&[mon(0, brown)]) else { return };
    not_offered(&mut s, &[Activate(brown)]);
}

/// Phantasm Spiral Power: "If all monsters you control are Normal Monsters (min. 1): Target 1 Effect Monster your opponent controls;
/// until the end of this turn, it loses 1000 ATK and DEF". Skilled Blue Magician (1800) falls to 800.
#[test]
fn phantasm_spiral_power_weakens_an_effect_monster() {
    let [power, blue] = ["Phantasm Spiral Power", "Skilled Blue Magician"].map(card);
    let Some(mut s) = field(&[set(0, power), mon(0, WARWOLF), mon(1, blue)]) else { return };
    s.run(&[Activate(power)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(1, blue), Some(800), "{}", s.context());
}

/// Phantasm Spiral Assault: "Target 1 "Phantasm Spiral Dragon" you control; when it destroys 3 Effect Monsters ... you win the Duel."
/// The game has no Phantasm Spiral Dragon (nor the Equip Spells), so the win clause cannot be played: the test shows the Trap is not
/// offered with a Normal Monster only.
#[test]
fn phantasm_spiral_assault_needs_a_phantasm_spiral_dragon() {
    let assault = card("Phantasm Spiral Assault");
    let Some(mut s) = field(&[set(0, assault), mon(0, WARWOLF)]) else { return };
    not_offered(&mut s, &[Activate(assault)]);
}

/// Sea Stealth II: "This card's name becomes "Umi" while on the field or in the GY." Face-up it stands for Umi: Doom Kraken ("If "Umi"
/// is on the field") is Special Summoned, bouncing Great White and destroying Warwolf, with no Umi in the duel.
#[test]
fn sea_stealth_ii_counts_as_umi() {
    let [stealth, kraken] = ["Sea Stealth II", "Doom Kraken"].map(card);
    let Some(mut s) = field(&[up(0, stealth), hand(0, kraken), mon(0, TERROR), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, TERROR), (1, WARWOLF)]);
    s.run(&[Activate(kraken)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", kraken), s.count(1, "grave", WARWOLF)), (1, 1), "{}", s.context());
}
