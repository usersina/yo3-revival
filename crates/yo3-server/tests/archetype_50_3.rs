//! Batch 50 (rows 7794-7894 of engine/added/cards.tsv), group 3: the cards that work with 5D's Synchro archetypes without being
//! in them: Synchron (Righty Driver, Synchro Emergency, On Your Mark, Get Set, DUEL!), Junk (Catapult Warrior, Scrap-Iron
//! Statue), Scrap (Guts of Steel), T.G. (TGX1-HL, TGX3-DX2, TG-SX1), Resonator (Red Warg, Red Rising Dragon, Time to Stand Up),
//! Stardust (Cosmic Flare), the Warrior/Synchron/Stardust trio (Satellite Warrior, Synchro Chase, Final Cross) and Blackwing
//! (Glowing Crossbow). Printed cards, anime off (`Scenario::start_field`), every effect through the real core with both seats'
//! client models checked after each step. Team 1 plays its first turn as turn 2 and may attack in it; team 0 waits for turn 3.
//! Covered: every card of the group, each by its main effect (Synchro Emergency and Red Rising Dragon, Satellite Warrior and
//! Glowing Crossbow by two). The signature cards (Red Warg, Cosmic Flare, Synchro Emergency), the seeded 30% sample (`random.Random(50)`: Scrap-Iron
//! Statue, TGX1-HL, Satellite Warrior, On Your Mark, Get Set, DUEL!, Time to Stand Up) and the cards the per-card fuzz flagged
//! (it never activated their effects or never saw a promised Special Summon: Righty Driver, Catapult Warrior, Guts of Steel,
//! TGX3-DX2, TG-SX1, Red Rising Dragon, Synchro Chase, Final Cross, Glowing Crossbow), the effect the fuzz missed first.
//! Lefty Driver, which Righty Driver's Normal Summon effect summons, was added with it as its partner: both are played.
//! Not covered: Synchro Chase's "cannot respond" clause, Time to Stand
//! Up's Graveyard negation (it needs a Level 10 DARK Dragon Synchro Monster) and Cosmic Flare's cost replacement. No override.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const GILASAURUS: u16 = 5256; // Dinosaur, Level 3, 1400/400

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// A duel (8000 LP) with each team's Main Deck being `decks[team].0` (then Feral Imps up to 40) and its Extra Deck `.1`.
fn duel2(seed: u64, decks: [(&[u16], &[u16]); 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let fill = |deck: &[u16]| -> Vec<u16> { deck.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect() };
    let (a, b) = (fill(decks[0].0), fill(decks[1].0));
    Some(Scenario::start_field(&dir, seed, 8000, [(&a[..], decks[0].1), (&b[..], decks[1].1)], spawns).unwrap())
}

/// Team 0's Main Deck being `deck` (then Feral Imps up to 40) and its Extra Deck `extra_deck`; team 1 plain Imps.
fn duel(seed: u64, deck: &[u16], extra_deck: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    duel2(seed, [(deck, extra_deck), (&[], &[])], spawns)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(7, &[], &[], spawns) }

/// `n` copies of a card for a Deck: the opening hand draws some of them, so a test that needs one still in the Deck holds
/// several and counts the change, not the total.
fn copies(cid: u16, n: usize) -> Vec<u16> { vec![cid; n] }

/// `cards` with six Feral Imps on top of team 0's Deck first: the opening hand (5) and turn 1's draw (1) take those.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

fn hand_size(s: &Scenario, team: usize) -> usize { s.state()[team]["hand"].as_array().map_or(0, Vec::len) }

fn deck_size(s: &Scenario, team: usize) -> i64 { s.state()[team]["deck"].as_i64().unwrap() }

/// "Not offered": the plan's activation never becomes possible.
fn not_offered(s: &mut Scenario, plan: &[yo3_server::duelcheck::scenario::Action]) {
    let err = s.run(plan).expect_err("the effect must not be offered");
    assert!(err.contains("never became possible"), "{err}");
    clean(s);
}

// ---------------------------------------------------------------------------------------------------------------
// Synchron
// ---------------------------------------------------------------------------------------------------------------

/// Righty Driver (Level 1 Tuner): "For a Synchro Summon, you can substitute this card for any 1 'Synchron' Tuner." Junk Warrior
/// asks for "Junk Synchron" by name: Righty Driver (Level 1) and a Feral Imp (Level 4) make its Level 5. A Nitro Synchron
/// (Level 2 Synchron Tuner) and a Gilasaurus (Level 3) make the same Level but are not Junk Synchron: Junk Warrior is not offered.
#[test]
fn righty_driver_stands_in_for_junk_synchron_in_a_synchro_summon() {
    let [righty, warrior, nitro] = ["Righty Driver", "Junk Warrior", "Nitro Synchron"].map(card);
    let Some(mut s) = duel(7, &[], &[warrior], &[mon(0, righty), mon(0, FILLER)]) else { return };
    s.run(&[SpSummon(warrior)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", warrior), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", righty), s.count(0, "grave", FILLER)), (1, 1), "both were the materials: {}", s.context());

    let Some(mut s) = duel(7, &[], &[warrior], &[mon(0, nitro), mon(0, GILASAURUS)]) else { return };
    not_offered(&mut s, &[SpSummon(warrior)]);
}

/// Righty Driver: "If this card is Normal Summoned: You can Special Summon 1 "Lefty Driver" from your hand, Deck, or GY." Lefty
/// Driver (added with it as its partner): "If this card is Special Summoned: You can make this card become Level 3 until the end
/// of this turn." Righty Driver is Normal Summoned, Lefty Driver comes from the Deck and becomes Level 3.
#[test]
fn righty_driver_summons_lefty_driver_from_the_deck_which_becomes_level_3() {
    let [righty, lefty] = ["Righty Driver", "Lefty Driver"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, righty), deck(0, lefty)])) else { return };
    s.prefer(&[(0, lefty), (1, FILLER)]);
    s.run(&[Summon(righty), Chain(righty), Chain(lefty)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", righty), s.count(0, "mzone", lefty)), (1, 1), "{}", s.context());
    assert_eq!(s.level_of(0, lefty), Some(3), "Level 1 made Level 3: {}", s.context());
}

/// Lefty Driver: "During your Main Phase, except the turn this card was sent to the GY: You can banish this card from your GY; add
/// 1 "Righty Driver" from your Deck to your hand." In turn 3 Lefty Driver is banished from the Graveyard and Righty Driver comes
/// from the Deck to the hand.
#[test]
fn lefty_driver_banishes_itself_to_add_righty_driver() {
    let [righty, lefty] = ["Righty Driver", "Lefty Driver"].map(card);
    let Some(mut s) = field(&buried(&[grave(0, lefty), deck(0, FILLER), deck(0, righty)])) else { return }; // turn 3 draws the Imp
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    s.run(&[Activate(lefty)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", lefty), s.count(0, "hand", righty)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Junk
// ---------------------------------------------------------------------------------------------------------------

/// Catapult Warrior (Synchro): "Once per turn: You can Tribute 1 'Junk' monster; inflict damage to your opponent equal to the
/// original ATK of the Tributed monster." Junk Servant (1500) is Tributed and team 1 goes from 8000 to 6500. With no Junk
/// monster the effect cannot be activated.
#[test]
fn catapult_warrior_tributes_a_junk_monster_for_damage_equal_to_its_atk() {
    let [catapult, servant] = ["Catapult Warrior", "Junk Servant"].map(card);
    let Some(mut s) = field(&[mon(0, catapult), mon(0, servant)]) else { return };
    s.run(&[Activate(catapult)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", servant), 1, "{}", s.context());
    assert_eq!(s.lp(1), 6500, "{}", s.context());

    let Some(mut s) = field(&[mon(0, catapult), mon(0, FILLER)]) else { return };
    not_offered(&mut s, &[Activate(catapult)]);
}

/// Scrap-Iron Statue (Trap): "When a Spell/Trap Card that is already face-up on your opponent's field activates its effect:
/// Destroy that card, also, after that, Set this card face-down instead of sending it to the GY." Team 1's face-up Card Shuffle
/// pays 300 LP to use its effect in turn 2; the Statue is chained, Card Shuffle is destroyed and the Statue stays on the field
/// (not in the Graveyard). Card Shuffle's own effect never resolves (no shuffle is asked for).
#[test]
fn scrap_iron_statue_destroys_the_face_up_card_whose_effect_activated_and_sets_itself() {
    let [statue, shuffle] = ["Scrap-Iron Statue", "Card Shuffle"].map(card);
    let Some(mut s) = field(&[set(0, statue), spell(1, shuffle)]) else { return };
    s.run_both([&[Chain(statue)], &[Activate(shuffle)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", shuffle), 1, "Card Shuffle destroyed: {}", s.context());
    assert_eq!(s.lp(1), 7700, "the cost was paid: {}", s.context());
    assert_eq!((s.count(0, "szone", statue), s.count(0, "grave", statue)), (1, 0), "Set again, not sent: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Scrap
// ---------------------------------------------------------------------------------------------------------------

/// Guts of Steel: "Select 3 'Scrap' monsters in your Graveyard. Your opponent picks 1 of them, you Special Summon it to either
/// player's side of the field, and remove the rest from play." Scrap Golem, Scrap Soldier and Scrap Beast are in the Graveyard,
/// the opponent picks Scrap Golem: it comes to team 0's field (the first side offered), the other two are banished.
#[test]
fn guts_of_steel_summons_the_opponents_pick_of_three_scrap_monsters_and_banishes_the_rest() {
    let [guts, golem, soldier, beast] = ["Guts of Steel", "Scrap Golem", "Scrap Soldier", "Scrap Beast"].map(card);
    let Some(mut s) = field(&[hand(0, guts), grave(0, golem), grave(0, soldier), grave(0, beast)]) else { return };
    s.prefer(&[(0, golem)]); // the opponent's pick of the three, by the cards' controller
    s.run(&[Activate(guts)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", golem), 1, "the opponent's pick is Special Summoned: {}", s.context());
    assert_eq!((s.count(0, "removed", soldier), s.count(0, "removed", beast)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "grave", golem) + s.count(0, "grave", soldier) + s.count(0, "grave", beast), 0, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// T.G.
// ---------------------------------------------------------------------------------------------------------------

/// TGX1-HL (Quick-Play Spell): "Target 1 'T.G.' monster you control; its ATK/DEF each become half its current ATK/DEF, and if
/// they do, destroy 1 other Spell/Trap on the field." T.G. Rush Rhino (1600/800) becomes 800 ATK and team 1's Set Dark Hole is
/// destroyed.
#[test]
fn tgx1_hl_halves_a_tg_monsters_atk_and_destroys_another_spell_or_trap() {
    let [tgx, rhino, dark_hole] = ["TGX1-HL", "T.G. Rush Rhino", "Dark Hole"].map(card);
    let Some(mut s) = field(&[hand(0, tgx), mon(0, rhino), set(1, dark_hole)]) else { return };
    assert_eq!(s.attack_of(0, rhino), Some(1600));
    s.run(&[Activate(tgx)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, rhino), Some(800), "{}", s.context());
    assert_eq!((s.count(1, "szone", dark_hole), s.count(1, "grave", dark_hole)), (0, 1), "{}", s.context());
}

/// TGX3-DX2 (Trap): "Target 3 'T.G.' monsters in your Graveyard; shuffle all 3 into your Deck, then draw 2 cards." T.G. Striker, Warwolf
/// and Rush Rhino return to the Deck (it grows by 3) and two cards are drawn (the hand loses the Spell and gains 2).
#[test]
fn tgx3_dx2_shuffles_three_tg_monsters_into_the_deck_and_draws_two() {
    let [tgx, striker, warwolf, rhino] = ["TGX3-DX2", "T.G. Striker", "T.G. Warwolf", "T.G. Rush Rhino"].map(card);
    let Some(mut s) = field(&[set(0, tgx), grave(0, striker), grave(0, warwolf), grave(0, rhino)]) else { return };
    let (hand_before, deck_before) = (hand_size(&s, 0), deck_size(&s, 0));
    s.run(&[Activate(tgx)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", striker) + s.count(0, "grave", warwolf) + s.count(0, "grave", rhino), 0, "{}", s.context());
    assert_eq!(deck_size(&s, 0), deck_before + 3 - 2, "{}", s.context());
    assert_eq!(hand_size(&s, 0), hand_before + 2, "{}", s.context());
}

/// TG-SX1 (Trap): "When a 'T.G.' monster you control destroys an opponent's monster by battle and sends it to the Graveyard:
/// Target 1 'T.G.' Synchro Monster in your Graveyard; Special Summon that target." T.G. Hyper Librarian is Synchro Summoned and
/// used as a material of Stardust Dragon (a Synchro the scenario puts in the Graveyard was never summoned and cannot be
/// revived); Rush Rhino (1600) destroys team 1's Feral Imp (1300) and the Librarian comes back from the Graveyard.
#[test]
fn tg_sx1_summons_a_tg_synchro_from_the_graveyard_after_a_battle_win() {
    let [sx1, rhino, librarian, striker, warwolf, synchron, stardust] = ["TG-SX1", "T.G. Rush Rhino", "T.G. Hyper Librarian",
        "T.G. Striker", "T.G. Warwolf", "Junk Synchron", "Stardust Dragon"].map(card);
    let spawns = [set(0, sx1), mon(0, rhino), mon(0, striker), mon(0, warwolf), mon(0, synchron), mon(1, FILLER)];
    let Some(mut s) = duel(7, &[], &[librarian, stardust], &spawns) else { return };
    // The Librarian is Synchro Summoned and then used as a material of Stardust Dragon: a Synchro placed in the Graveyard
    // by the scenario was never summoned, and cannot be revived.
    s.prefer(&[(0, librarian)]);
    s.run(&[SpSummon(librarian), SpSummon(stardust)]).unwrap();
    assert_eq!(s.count(0, "grave", librarian), 1, "{}", s.context());
    s.run(&[Attack(rhino), Chain(sx1)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", FILLER), 1, "the Imp was destroyed in battle: {}", s.context());
    assert_eq!((s.count(0, "mzone", librarian), s.count(0, "grave", librarian)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "grave", sx1), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Resonator
// ---------------------------------------------------------------------------------------------------------------

/// Red Warg: "When you Normal Summon a 'Resonator' monster: You can Special Summon this card from your hand, but its ATK becomes
/// halved." Dark Resonator is Normal Summoned, Red Warg comes from the hand with 1400 / 2 = 700 ATK.
#[test]
fn red_warg_summons_itself_with_half_atk_when_a_resonator_is_normal_summoned() {
    let [warg, resonator] = ["Red Warg", "Dark Resonator"].map(card);
    let Some(mut s) = field(&[hand(0, warg), hand(0, resonator)]) else { return };
    s.run(&[Summon(resonator), Chain(warg)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", warg), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, warg), Some(700), "{}", s.context());
}

/// Red Rising Dragon (Synchro, Fiend Tuner + non-Tuners): "When this card is Synchro Summoned: You can target 1 'Resonator'
/// monster in your GY; Special Summon it." Dark Resonator (Fiend Tuner) and Gilasaurus make the Level 6 Synchro and Chain
/// Resonator comes back from the Graveyard.
#[test]
fn red_rising_dragon_revives_a_resonator_when_synchro_summoned() {
    let [rising, dark, chain] = ["Red Rising Dragon", "Dark Resonator", "Chain Resonator"].map(card);
    let Some(mut s) = duel(7, &[], &[rising], &[mon(0, dark), mon(0, GILASAURUS), grave(0, chain)]) else { return };
    s.prefer(&[(0, chain)]); // not Dark Resonator, which is a Resonator in the Graveyard too once it is a material
    s.run(&[SpSummon(rising), Chain(rising)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", rising), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", chain), s.count(0, "grave", chain)), (1, 0), "{}", s.context());
}

/// Red Rising Dragon: "During your Main Phase, except the turn this card was sent to the GY: You can banish this card from your
/// GY, then target 2 Level 1 'Resonator' monsters in your GY; Special Summon both." It is in the Graveyard from the start with
/// Chain Resonator and Mirror Resonator (both Level 1): it is banished and both come to the field.
#[test]
fn red_rising_dragon_banishes_itself_to_revive_two_level_1_resonators() {
    let [rising, chain, mirror] = ["Red Rising Dragon", "Chain Resonator", "Mirror Resonator"].map(card);
    let Some(mut s) = field(&[grave(0, rising), grave(0, chain), grave(0, mirror)]) else { return };
    s.run(&[Activate(rising)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", rising), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", chain), s.count(0, "mzone", mirror)), (1, 1), "{}", s.context());
}

/// Time to Stand Up (Trap): "If a Dragon Synchro Monster is on the field: Special Summon up to 2 monsters, that are 'Resonator'
/// monsters and/or Level 1 Dragon monsters, from your Deck." Stardust Dragon is on the field; Dark Resonator and Stardust
/// Xiaolong (Level 1 Dragon) are both Special Summoned from the Deck. Without a Dragon Synchro it can't be activated.
#[test]
fn time_to_stand_up_summons_a_resonator_and_a_level_1_dragon_from_the_deck() {
    let [stand, stardust, dark, xiaolong] = ["Time to Stand Up", "Stardust Dragon", "Dark Resonator", "Stardust Xiaolong"].map(card);
    let Some(mut s) = field(&buried(&[set(0, stand), mon(0, stardust), deck(0, dark), deck(0, xiaolong)])) else { return };
    s.prefer(&[(0, dark), (0, xiaolong)]);
    s.prefer_most(true);
    s.run(&[Activate(stand)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", dark), s.count(0, "mzone", xiaolong)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "mzone", stardust), 1, "{}", s.context());

    let Some(mut s) = field(&buried(&[set(0, stand), mon(0, FILLER), deck(0, dark)])) else { return };
    not_offered(&mut s, &[Activate(stand)]);
}

// ---------------------------------------------------------------------------------------------------------------
// Stardust, Warrior and Synchron
// ---------------------------------------------------------------------------------------------------------------

/// Cosmic Flare (Quick-Play Spell): "Target 1 'Stardust' Synchro Monster you control; this turn, if that Synchro Monster you
/// control battles an opponent's monster, shuffle that opponent's monster into the Deck at the start of the Damage Step." Team 1's
/// Stardust Dragon attacks team 0's Feral Imp in turn 2: the Imp is shuffled into the Deck (not destroyed) and no damage is dealt.
#[test]
fn cosmic_flare_shuffles_the_monster_a_stardust_battles_into_the_deck() {
    let [flare, stardust] = ["Cosmic Flare", "Stardust Dragon"].map(card);
    let Some(mut s) = field(&[hand(1, flare), mon(1, stardust), mon(0, FILLER)]) else { return };
    let deck_before = deck_size(&s, 0);
    s.run_both([&[], &[Activate(flare), Attack(stardust)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", FILLER), 0, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 0, "shuffled, not destroyed: {}", s.context());
    assert_eq!(deck_size(&s, 0), deck_before + 1, "{}", s.context());
    assert_eq!(s.lp(0), 8000, "the battle never reached damage calculation: {}", s.context());
}

/// Satellite Warrior (Synchro, Tuner + non-Tuner Synchro Monsters): "If this card is Synchro Summoned: You can target cards your
/// opponent controls, up to the number of Synchro Monsters in your GY; destroy them, and if you do, this card gains 1000 ATK for
/// each card destroyed." Junk Synchron and Blackwing Armor Master make it; with Stardust Dragon already in the Graveyard and
/// the Armor Master as a material that is 2 Synchro Monsters: both of team 1's Feral Imps are destroyed and it has 2500 + 2000 ATK.
#[test]
fn satellite_warrior_destroys_as_many_cards_as_synchro_monsters_in_the_graveyard() {
    let [satellite, synchron, armor, stardust] =
        ["Satellite Warrior", "Junk Synchron", "Blackwing Armor Master", "Stardust Dragon"].map(card);
    let spawns = [mon(0, synchron), mon(0, armor), grave(0, stardust), mon(1, FILLER), mon(1, FILLER)];
    let Some(mut s) = duel(7, &[], &[satellite], &spawns) else { return };
    s.prefer(&[(1, FILLER)]);
    s.prefer_most(true);
    s.run(&[SpSummon(satellite), Chain(satellite)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", FILLER), 0, "{}", s.context());
    assert_eq!(s.count(1, "grave", FILLER), 2, "{}", s.context());
    assert_eq!(s.attack_of(0, satellite), Some(4500), "{}", s.context());
}

/// Satellite Warrior: "If this Synchro Summoned card is destroyed: You can Special Summon up to 3 Level 8 or lower 'Warrior',
/// 'Synchron', and/or 'Stardust' Synchro Monsters with different names from your GY." Nitro Synchron and the Stardust Dragon
/// Synchro Summoned from Junk Synchron and Turret Warrior make it, so Stardust Dragon is in the Graveyard having been properly
/// summoned (a Synchro placed there never was cannot be revived); team 1's Dark Hole in turn 2 destroys Satellite Warrior and
/// Stardust Dragon comes back.
#[test]
fn satellite_warrior_revives_warrior_and_stardust_synchros_when_destroyed() {
    let [satellite, synchron, turret, nitro, stardust, dark_hole] =
        ["Satellite Warrior", "Junk Synchron", "Turret Warrior", "Nitro Synchron", "Stardust Dragon", "Dark Hole"].map(card);
    let spawns = [mon(0, synchron), mon(0, turret), mon(0, nitro), hand(1, dark_hole)];
    let Some(mut s) = duel(7, &[], &[stardust, satellite], &spawns) else { return };
    s.run_both([&[SpSummon(stardust), SpSummon(satellite), EndTurn, Chain(satellite)], &[Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", satellite), 1, "destroyed by Dark Hole: {}", s.context());
    assert_eq!((s.count(0, "mzone", stardust), s.count(0, "grave", stardust)), (1, 0), "{}", s.context());
}

/// Synchro Chase (Continuous Spell): "If you Synchro Summon a 'Warrior', 'Synchron', or 'Stardust' Synchro Monster: You can
/// target 1 monster in your GY used as its material; Special Summon it in Defense Position." Junk Synchron and Turret Warrior
/// make Stardust Dragon; Turret Warrior comes back in Defense Position and Junk Synchron stays in the Graveyard.
#[test]
fn synchro_chase_revives_a_synchro_material_in_defense_position() {
    let [chase, synchron, turret, stardust] = ["Synchro Chase", "Junk Synchron", "Turret Warrior", "Stardust Dragon"].map(card);
    let Some(mut s) = duel(7, &[], &[stardust], &[hand(0, chase), mon(0, synchron), mon(0, turret)]) else { return };
    s.prefer(&[(0, turret)]);
    s.run(&[Activate(chase), SpSummon(stardust), Chain(chase)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", stardust), 1, "{}", s.context());
    assert_eq!((s.count(0, "mzone", turret), s.count(0, "grave", synchron)), (1, 1), "{}", s.context());
    assert_eq!(s.position_of(0, turret), Some(4), "{}", s.context());
}

/// Synchro Emergency (Trap): "You can banish this card from your GY; immediately after this effect resolves, Synchro Summon 1
/// Synchro Monster." It is in the Graveyard with Junk Synchron and Turret Warrior on the field: it is banished and Stardust
/// Dragon is Synchro Summoned from the Extra Deck.
#[test]
fn synchro_emergency_banishes_itself_from_the_graveyard_to_synchro_summon() {
    let [emergency, synchron, turret, stardust] = ["Synchro Emergency", "Junk Synchron", "Turret Warrior", "Stardust Dragon"].map(card);
    let Some(mut s) = duel(7, &[], &[stardust], &[grave(0, emergency), mon(0, synchron), mon(0, turret)]) else { return };
    s.run(&[Activate(emergency)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", emergency), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", stardust), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", synchron), s.count(0, "grave", turret)), (1, 1), "the materials: {}", s.context());
}

/// Synchro Emergency (Trap): "If only your opponent controls a monster, you can activate this card from your hand. Special Summon 1
/// monster from your hand (but negate its effects), then if your opponent controls a monster Special Summoned from the Extra Deck,
/// you can Special Summon 1 'Synchron' monster from your Deck." Team 1 Synchro Summons Stardust Dragon in turn 2; in turn 3 team 0
/// has no monster and activates it from the hand: a Feral Imp is Special Summoned and Junk Synchron comes from the Deck (a
/// second one is drawn for the turn).
#[test]
fn synchro_emergency_activates_from_the_hand_and_adds_a_synchron_against_an_extra_deck_monster() {
    let [emergency, synchron, stardust, turret] = ["Synchro Emergency", "Junk Synchron", "Stardust Dragon", "Turret Warrior"].map(card);
    let decks = [(&[][..], &[][..]), (&[][..], &[stardust][..])];
    let spawns = buried(&[hand(0, emergency), hand(0, FILLER), mon(1, synchron), mon(1, turret), deck(0, synchron), deck(0, synchron)]);
    let Some(mut s) = duel2(7, decks, &spawns) else { return };
    s.prefer(&[(0, FILLER)]); // the hand-size discard of turn 1 takes Feral Imps, not the Trap
    s.run_both([&[EndTurn, Activate(emergency)], &[SpSummon(stardust)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", stardust), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", FILLER), 1, "the hand's monster: {}", s.context());
    assert_eq!(s.count(0, "mzone", synchron), 1, "{}", s.context());
}

/// On Your Mark, Get Set, DUEL! (Continuous Spell): "When this card is activated: If you control no other cards, you can add 1
/// 'Synchron' monster from your Deck to your hand. Once per turn, during your Standby Phase: Place 1 Signal Counter on this card.
/// You can remove 2 Signal Counters from your field and send this face-up card to the GY; draw 2 cards, then send 1 card from your
/// hand to the GY." Activated on an empty field it adds Junk Synchron; two of team 0's Standby Phases later it is spent: it is in
/// the Graveyard with one card discarded after the draw.
#[test]
fn on_your_mark_get_set_duel_searches_a_synchron_then_draws_two_with_two_signal_counters() {
    let [mark, synchron] = ["On Your Mark, Get Set, DUEL!", "Junk Synchron"].map(card);
    let Some(mut s) = duel(7, &copies(synchron, 10), &[], &[hand(0, mark)]) else { return };
    let held = s.count(0, "hand", synchron);
    s.run(&[Activate(mark)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", synchron) - held, 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", mark), 1, "{}", s.context());

    s.prefer(&[(0, FILLER)]);
    s.run(&[Activate(mark)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", mark), 1, "sent to the Graveyard for the draw: {}", s.context());
    assert!(s.state()[0]["grave"].as_array().unwrap().len() >= 2, "one card was discarded after drawing: {}", s.context());
}

/// Final Cross (Quick-Play Spell): "During your turn, if a Synchro Monster(s) was sent to your GY this turn: Target 1 Synchro
/// Monster you control; it can make a second attack during each Battle Phase this turn, also, if you activated this card by
/// targeting a Synchro Monster with 'Warrior', 'Synchron', or 'Stardust' in its original name, you can make it gain ATK equal to
/// the ATK of 1 Synchro Monster in your GY." Team 1 Synchro Summons Stardust Dragon from Ruddy Rose Witch and Blackwing Armor
/// Master (a Synchro Monster sent to the GY), plays Final Cross on it and attacks twice: both of team 0's Feral Imps are destroyed
/// by the one monster and it gained the Armor Master's 2500 ATK.
#[test]
fn final_cross_gives_a_stardust_a_second_attack_and_the_atk_of_a_synchro_in_the_graveyard() {
    let [cross, stardust, witch, armor] = ["Final Cross", "Stardust Dragon", "Ruddy Rose Witch", "Blackwing Armor Master"].map(card);
    let decks = [(&[][..], &[][..]), (&[][..], &[stardust][..])];
    let spawns = [hand(1, cross), mon(1, witch), mon(1, armor), mon(0, FILLER), mon(0, FILLER)];
    let Some(mut s) = duel2(7, decks, &spawns) else { return };
    s.run_both([&[], &[SpSummon(stardust), Activate(cross), Attack(stardust), Attack(stardust)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", FILLER), 2, "two attacks, two Imps: {}", s.context());
    assert_eq!(s.lp(0), 8000 - 2 * (5000 - 1300), "5000 ATK with the Armor Master's 2500 added: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Blackwing
// ---------------------------------------------------------------------------------------------------------------

/// Glowing Crossbow (Equip Spell): "Equip only to a 'Blackwing' monster. It gains 500 ATK/DEF. If the equipped monster destroys
/// an opponent's monster by battle: You can discard 1 random card from your opponent's hand." Bora the Spear (1700) is equipped
/// (2200 ATK), destroys team 1's Feral Imp (1300) in turn 3 and a card of team 1's hand is discarded.
#[test]
fn glowing_crossbow_adds_500_atk_and_discards_a_random_card_after_a_battle_win() {
    let [crossbow, bora] = ["Glowing Crossbow", "Blackwing - Bora the Spear"].map(card);
    let Some(mut s) = field(&[hand(0, crossbow), mon(0, bora), mon(1, FILLER)]) else { return };
    s.run(&[Activate(crossbow)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, bora), Some(2200), "{}", s.context());
    let hand_before = hand_size(&s, 1);
    s.run(&[Attack(bora), Chain(crossbow)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 8000 - 900, "{}", s.context());
    // The Imp on the field and the discarded one are in the Graveyard; team 1's hand is back at 5 after its turn-2 draw.
    assert_eq!(s.count(1, "grave", FILLER), 2, "{}", s.context());
    assert_eq!(hand_size(&s, 1), hand_before, "drew one in turn 2, discarded one: {}", s.context());
}

/// Glowing Crossbow: "If this card is sent to the GY because the equipped monster was used as a Synchro Material: You can add
/// this card from the GY to your hand." It is equipped to Blackwing - Gale the Whirlwind, which with Bora the Spear is the
/// material of Blackwing Armor Master: the Crossbow returns to the hand.
#[test]
fn glowing_crossbow_returns_to_the_hand_when_its_monster_is_a_synchro_material() {
    let [crossbow, gale, bora, armor] =
        ["Glowing Crossbow", "Blackwing - Gale the Whirlwind", "Blackwing - Bora the Spear", "Blackwing Armor Master"].map(card);
    let Some(mut s) = duel(7, &[], &[armor], &[hand(0, crossbow), mon(0, gale), mon(0, bora)]) else { return };
    s.prefer(&[(0, gale)]);
    s.run(&[Activate(crossbow), SpSummon(armor), Chain(crossbow)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", armor), 1, "{}", s.context());
    assert_eq!((s.count(0, "hand", crossbow), s.count(0, "grave", crossbow)), (1, 0), "{}", s.context());
}
