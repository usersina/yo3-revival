//! DM/GX/5D's archetype batch 34 (rows 7390-7422 of engine/added/cards.tsv): the Malefic cards (Divide, Force, Paradigm Dragon,
//! Paradigm Shift, Paradox Gear, Selector, Territory, Tune), Brilliant Rose, the Gem-Knight cards (Amber, Amethyst, Dispersion,
//! Hollowcore, Iolite, Lady Brilliant Diamond, Lady Lapis Lazuli, Lady Rose Diamond, Lapis, Lazuli, Master Diamond, Master Diamond
//! Dispersion, Nepyrim, Obsidian, Quartz, Sardonyx, Seraphinite, Zirconia) and the Vylon cards (Filament, Pentachloro, Polytope,
//! Segment, Stigma, Tesseract).
//! Printed cards: a plain duel with the anime versions off (`Scenario::start_field`), each effect through the real core with both
//! seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: the cards the fuzz flagged (see the report), the signature cards (Malefic Paradigm Shift, Selector, Divide, Territory,
//! Paradox Gear, Paradigm Dragon; Gem-Knight Master Diamond, Lady Brilliant Diamond, Seraphinite, Nepyrim, Brilliant Rose; Vylon
//! Filament, Segment) and the seeded 30% of the rest (`random.Random(34)`: Obsidian, Malefic Force, Zirconia, Malefic Tune, Vylon
//! Pentachloro, Malefic Divide, Hollowcore, Dispersion, Malefic Paradigm Dragon, Iolite).
//! Not coverable: Gem-Knight Master Diamond's name-and-effect copy and Hollowcore's Quick Effect negation (they need a Fusion
//! Monster of the right name on the board and a chain from the opponent that the plan steering cannot build reliably).
//! Also covered from the fuzz: Gem-Knight Lazuli and Amber. Left: Amethyst, Lady Lapis Lazuli, Lady Rose Diamond and Master
//! Diamond Dispersion (Fusion boards and Quick Effects the plan steering cannot build).
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const POLYMERIZATION: u16 = 4837;
const DARK_HOLE: u16 = 4342;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }
fn up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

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

fn hand_size(s: &Scenario, team: usize) -> usize {
    s.state()[team]["hand"].as_array().map_or(0, Vec::len)
}

/// Gem-Knight Obsidian: "If this card is sent from the hand to your Graveyard: You can target 1 Level 4 or lower Normal Monster in
/// your Graveyard; Special Summon that target." Brilliant Rose's cost discards it; Gem-Knight Garnet comes back from the Graveyard.
#[test]
fn gem_knight_obsidian_revives_a_normal_monster_when_discarded() {
    let [obsidian, rose, garnet] = ["Gem-Knight Obsidian", "Brilliant Rose", "Gem-Knight Garnet"].map(card);
    let Some(mut s) = field(&[hand(0, rose), hand(0, obsidian), grave(0, garnet)]) else { return };
    s.prefer(&[(0, obsidian)]);
    s.run(&[Activate(rose)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", rose), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", garnet), 1, "Garnet came back: {}", s.context());
    assert_eq!(s.count(0, "grave", obsidian), 1, "{}", s.context());
}

/// Brilliant Rose: "You can discard 1 "Gem-Knight" or "Melodious" card; Special Summon this card from your hand."
#[test]
fn brilliant_rose_summons_itself_by_discarding_a_gem_knight() {
    let [rose, garnet] = ["Brilliant Rose", "Gem-Knight Garnet"].map(card);
    let Some(mut s) = field(&[hand(0, rose), hand(0, garnet)]) else { return };
    s.run(&[Activate(rose)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", rose), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", garnet), 1, "Garnet was the cost: {}", s.context());
}

/// Gem-Knight Hollowcore: "You can send 1 "Gem-Knight" Normal Monster or 1 "Gem-Knight Fusion" from your Deck to the GY; Special Summon
/// this card from your hand in Defense Position." Garnet goes from the Deck to the Graveyard.
#[test]
fn gem_knight_hollowcore_summons_itself_sending_a_normal_monster() {
    let [hollowcore, garnet] = ["Gem-Knight Hollowcore", "Gem-Knight Garnet"].map(card);
    let deck = deck_of(&[garnet]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, hollowcore)]) else { return };
    s.run(&[Activate(hollowcore)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", hollowcore), 1, "{}", s.context());
    assert_eq!(s.position_of(0, hollowcore), Some(4), "{}", s.context());
    assert_eq!(s.count(0, "grave", garnet), 1, "{}", s.context());
}

/// Gem-Knight Dispersion's second effect: "Add 1 "Gem-" monster from your Deck or banishment to your hand."
#[test]
fn gem_knight_dispersion_adds_a_gem_monster() {
    let [dispersion, garnet] = ["Gem-Knight Dispersion", "Gem-Knight Garnet"].map(card);
    let deck = deck_of(&[garnet]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, dispersion)]) else { return };
    keep_hands(&mut s);
    s.choose_options(&[1]);
    s.run(&[Activate(dispersion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", garnet), 1, "{}", s.context());
}

/// Gem-Knight Nepyrim: "If this card is Normal or Special Summoned: You can add 1 "Gem-Knight" card from your Deck to your hand,
/// except "Gem-Knight Nepyrim"."
#[test]
fn gem_knight_nepyrim_adds_a_gem_knight_card_when_summoned() {
    let [nepyrim, garnet] = ["Gem-Knight Nepyrim", "Gem-Knight Garnet"].map(card);
    let deck = deck_of(&[garnet]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, nepyrim)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(nepyrim), Chain(nepyrim)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", garnet), 1, "{}", s.context());
}

/// Gem-Knight Zirconia: "1 "Gem-Knight" monster + 1 Rock-Type monster." Garnet and Giant Soldier of Stone make it (2900).
#[test]
fn gem_knight_zirconia_is_fused_from_a_gem_knight_and_a_rock() {
    let [zirconia, garnet, soldier] = ["Gem-Knight Zirconia", "Gem-Knight Garnet", "Giant Soldier of Stone"].map(card);
    let spawns = [hand(0, POLYMERIZATION), mon(0, garnet), mon(0, soldier)];
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[zirconia], &[]], &spawns) else { return };
    s.prefer(&[(0, garnet), (0, soldier)]);
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", zirconia), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, zirconia), Some(2900), "{}", s.context());
}

/// Gem-Knight Master Diamond: "3 "Gem-Knight" monsters ... This card gains 100 ATK for each "Gem-" monster in your Graveyard." Three
/// Gem-Knights make it with Polymerization; Ruby in the Graveyard adds 100 (the three materials are in the Graveyard too: 2900 + 400).
#[test]
fn gem_knight_master_diamond_gains_atk_for_gem_monsters_in_the_graveyard() {
    let [master, garnet, sapphire, tourmaline, ruby] =
        ["Gem-Knight Master Diamond", "Gem-Knight Garnet", "Gem-Knight Sapphire", "Gem-Knight Tourmaline", "Gem-Knight Ruby"].map(card);
    let spawns = [hand(0, POLYMERIZATION), mon(0, garnet), mon(0, sapphire), mon(0, tourmaline), grave(0, ruby)];
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[master], &[]], &spawns) else { return };
    s.prefer(&[(0, garnet), (0, sapphire), (0, tourmaline)]);
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", master), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, master), Some(2900 + 400), "{}", s.context());
}

/// Gem-Knight Lady Brilliant Diamond: "Once per turn: You can send 1 face-up "Gem-Knight" monster you control to the Graveyard, and if
/// you do, Special Summon 1 "Gem-Knight" Fusion Monster from your Extra Deck, ignoring its Summoning conditions." Garnet goes, Zirconia
/// comes without its materials.
#[test]
fn gem_knight_lady_brilliant_diamond_summons_a_fusion_monster() {
    let [lady, garnet, zirconia] = ["Gem-Knight Lady Brilliant Diamond", "Gem-Knight Garnet", "Gem-Knight Zirconia"].map(card);
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[zirconia], &[]], &[mon(0, lady), mon(0, garnet)]) else { return };
    s.prefer(&[(0, garnet), (0, zirconia)]);
    s.run(&[Activate(lady)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", garnet), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", zirconia), 1, "{}", s.context());
}

/// Gem-Knight Seraphinite: "During your Main Phase, you can Normal Summon/Set 1 monster in addition to your Normal Summon/Set." Two
/// Level 4 monsters are Normal Summoned in one turn.
#[test]
fn gem_knight_seraphinite_gives_an_extra_normal_summon() {
    let [seraphinite, garnet] = ["Gem-Knight Seraphinite", "Gem-Knight Garnet"].map(card);
    let Some(mut s) = field(&[mon(0, seraphinite), hand(0, garnet), hand(0, WARWOLF)]) else { return };
    s.run(&[Summon(garnet), Summon(WARWOLF)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", garnet), s.count(0, "mzone", WARWOLF)), (1, 1), "{}", s.context());
}

/// Gem-Knight Iolite: "Once per turn: You can banish 1 "Gem-" monster from your Graveyard to target 1 "Gem-Knight" card in your
/// Graveyard; add that target to your hand." Normal Summoned again face-up on the field it becomes an Effect Monster first.
#[test]
fn gem_knight_iolite_adds_a_gem_knight_card_from_the_graveyard() {
    let [iolite, garnet, sapphire] = ["Gem-Knight Iolite", "Gem-Knight Garnet", "Gem-Knight Sapphire"].map(card);
    let Some(mut s) = field(&[mon(0, iolite), grave(0, garnet), grave(0, sapphire)]) else { return };
    s.prefer(&[(0, garnet), (0, sapphire)]);
    s.run(&[Summon(iolite), Activate(iolite)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", garnet) + s.count(0, "removed", sapphire), 1, "one was the cost: {}", s.context());
    assert_eq!(s.count(0, "hand", garnet) + s.count(0, "hand", sapphire), 1, "the other came to the hand: {}", s.context());
}

/// Malefic Paradigm Shift: "You can activate this card from your hand by paying half your LP. Add to your hand, or place face-up in
/// your Field Zone, 1 "Malefic World" from your Deck or GY, then Special Summon 1 "Malefic" monster from your Deck or Extra Deck in
/// Defense Position, ignoring its Summoning conditions."
#[test]
fn malefic_paradigm_shift_places_the_world_and_summons_a_malefic_monster() {
    let [shift, world, stardust] = ["Malefic Paradigm Shift", "Malefic World", "Malefic Stardust Dragon"].map(card);
    let deck = deck_of(&[world, stardust]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, shift)]) else { return };
    keep_hands(&mut s);
    s.choose_options(&[1]);
    s.run(&[Activate(shift)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 4000, "half the LP was paid: {}", s.context());
    assert_eq!(s.count(0, "mzone", stardust), 1, "{}", s.context());
}

/// Malefic Selector: "Banish 2 "Malefic" cards from your GY; add 2 "Malefic" cards from your Deck to your hand, except "Malefic
/// Selector", with different names from each other and from the banished cards."
#[test]
fn malefic_selector_trades_two_graveyard_cards_for_two_from_the_deck() {
    let [selector, stardust, blue_eyes, red_eyes, cyber_end] =
        ["Malefic Selector", "Malefic Stardust Dragon", "Malefic Blue-Eyes White Dragon", "Malefic Red-Eyes B. Dragon", "Malefic Cyber End Dragon"].map(card);
    let deck = deck_of(&[red_eyes, cyber_end]);
    let spawns = [hand(0, selector), grave(0, stardust), grave(0, blue_eyes)];
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &spawns) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(selector)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", stardust) + s.count(0, "removed", blue_eyes), 2, "{}", s.context());
    assert_eq!(s.count(0, "hand", red_eyes) + s.count(0, "hand", cyber_end), 2, "{}", s.context());
}

/// Malefic Divide: "Target 1 "Malefic" monster in your GY; Special Summon it, ignoring its Summoning conditions, but its effects are
/// negated, also banish it during the End Phase." Malefic Parallel Gear comes (the big Malefic monsters, set into the Graveyard
/// without a proper Summon, cannot be revived by it as the card's own Summon forbids it).
#[test]
fn malefic_divide_summons_a_malefic_monster_from_the_graveyard() {
    let [divide, gear] = ["Malefic Divide", "Malefic Parallel Gear"].map(card);
    let Some(mut s) = field(&[hand(0, divide), grave(0, gear)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(divide)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", gear), 1, "{}", s.context());
    s.run(&[EndTurn]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", gear), 1, "banished in the End Phase: {}", s.context());
}

/// Malefic Force: "Target 1 face-up monster on the field; equip this card to it ... Once per turn: You can destroy this card, and if
/// you do, add 1 "Malefic" card from your Deck to your hand."
#[test]
fn malefic_force_equips_then_adds_a_malefic_card() {
    let [force, red_eyes] = ["Malefic Force", "Malefic Red-Eyes B. Dragon"].map(card);
    let deck = deck_of(&[red_eyes]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[set(0, force), mon(0, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(force)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", force), 1, "equipped: {}", s.context());
    s.run(&[Activate(force)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", force), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", red_eyes), 1, "{}", s.context());
}

/// Malefic Tune: "If a face-up "Malefic" monster(s) you control is destroyed by battle or an opponent's card effect: Draw 2 cards."
/// The opponent's Dark Hole destroys Malefic Stardust Dragon (Malefic World is on the field to keep it alive).
#[test]
fn malefic_tune_draws_two_when_a_malefic_monster_is_destroyed() {
    let [tune, stardust, world] = ["Malefic Tune", "Malefic Stardust Dragon", "Malefic World"].map(card);
    let spawns = [set(0, tune), up(0, world), mon(0, stardust), hand(1, DARK_HOLE)];
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[], &[]], &spawns) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Chain(tune)][..], &[Activate(DARK_HOLE)][..]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", stardust), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), 6 + 2, "six cards at the start of the duel, two drawn: {}", s.context());
}

/// Malefic Paradox Gear: "If a face-up Field Spell is on the field: You can Tribute this card; Special Summon 1 "Malefic Parallel Gear"
/// from your Deck, then, add 1 "Malefic" monster from your Deck to your hand."
#[test]
fn malefic_paradox_gear_fetches_the_parallel_gear_and_a_malefic_monster() {
    let [gear, parallel, world, red_eyes] = ["Malefic Paradox Gear", "Malefic Parallel Gear", "Malefic World", "Malefic Red-Eyes B. Dragon"].map(card);
    let deck = deck_of(&[parallel, red_eyes]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, world), mon(0, gear)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(world), Activate(gear)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", parallel), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", red_eyes), 1, "{}", s.context());
}

/// Malefic Paradigm Dragon: "Must be Special Summoned (from your hand) by banishing 1 "Malefic" monster from your Extra Deck while
/// "Malefic Paradigm Dragon" is not on the field." The game's one Extra Deck Malefic monster, Malefic Paradox Dragon, pays it.
#[test]
fn malefic_paradigm_dragon_is_summoned_by_banishing_a_malefic_monster() {
    let [dragon, paradox, world] = ["Malefic Paradigm Dragon", "Malefic Paradox Dragon", "Malefic World"].map(card);
    let Some(mut s) = duel_with(7, &[FILLER; 40], [&[paradox], &[]], &[hand(0, dragon), hand(0, world)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(world), SpSummon(dragon)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dragon), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", paradox), 1, "{}", s.context());
}

/// Malefic Territory: "When this card is activated: You can activate 1 "Malefic World" from your Deck."
#[test]
fn malefic_territory_activates_the_world_from_the_deck() {
    let [territory, world] = ["Malefic Territory", "Malefic World"].map(card);
    let deck = deck_of(&[world]);
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &[hand(0, territory)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(territory)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", world) + s.count(0, "fzone", world), 1, "{}", s.context());
}

/// Vylon Pentachloro: "Once per turn, you can either: Target 1 face-up "Vylon" monster you control; equip this card to that target ..."
#[test]
fn vylon_pentachloro_equips_itself_to_a_vylon_monster() {
    let [pentachloro, cube] = ["Vylon Pentachloro", "Vylon Cube"].map(card);
    let Some(mut s) = field(&[hand(0, pentachloro), mon(0, cube)]) else { return };
    s.run(&[Summon(pentachloro), Activate(pentachloro)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", pentachloro), 1, "equipped as a Union: {}", s.context());
    assert_eq!(s.count(0, "mzone", pentachloro), 0, "{}", s.context());
}

/// Vylon Filament: "Equip only to a "Vylon" monster ... If this face-up card on the field is sent to the Graveyard: You can add 1 "Vylon"
/// Spell Card from your Deck to your hand." Dark Hole destroys the equipped monster; Filament goes with it and Vylon Material is added.
#[test]
fn vylon_filament_adds_a_vylon_spell_when_it_goes_to_the_graveyard() {
    let [filament, cube, material] = ["Vylon Filament", "Vylon Cube", "Vylon Material"].map(card);
    let deck = deck_of(&[material]);
    let spawns = [hand(0, filament), hand(0, DARK_HOLE), mon(0, cube)];
    let Some(mut s) = duel_with(7, &deck, [&[], &[]], &spawns) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(filament), Activate(DARK_HOLE), Chain(filament)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", filament), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", material), 1, "{}", s.context());
}

/// Vylon Segment: "Equip only to a "Vylon" monster. It cannot be targeted by the opponent's monster effects or Trap effects." Equipped.
#[test]
fn vylon_segment_equips_to_a_vylon_monster() {
    let [segment, cube] = ["Vylon Segment", "Vylon Cube"].map(card);
    let Some(mut s) = field(&[hand(0, segment), mon(0, cube)]) else { return };
    s.run(&[Activate(segment)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", segment), 1, "{}", s.context());
}

/// Gem-Knight Lazuli: "If this card is sent to the Graveyard by a card effect: You can target 1 Normal Monster in your Graveyard; add that
/// target to your hand." Dark Hole destroys it; Gem-Knight Garnet comes back to the hand.
#[test]
fn gem_knight_lazuli_adds_a_normal_monster_when_destroyed() {
    let [lazuli, garnet] = ["Gem-Knight Lazuli", "Gem-Knight Garnet"].map(card);
    let Some(mut s) = field(&[mon(0, lazuli), hand(0, DARK_HOLE), grave(0, garnet)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(DARK_HOLE), Chain(lazuli)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", lazuli), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", garnet), 1, "{}", s.context());
}

/// Gem-Knight Amber: "Once per turn: You can send 1 "Gem-Knight" card from your hand to the Graveyard to target 1 of your banished
/// monsters; add that target to your hand." Normal Summoned again on the field it becomes an Effect Monster; Garnet is the cost and
/// the banished Warwolf returns.
#[test]
fn gem_knight_amber_trades_a_gem_knight_card_for_a_banished_monster() {
    let [amber, garnet] = ["Gem-Knight Amber", "Gem-Knight Garnet"].map(card);
    let Some(mut s) = field(&[mon(0, amber), hand(0, garnet), banished(0, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(amber), Activate(amber)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", garnet), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", WARWOLF), 1, "{}", s.context());
}
