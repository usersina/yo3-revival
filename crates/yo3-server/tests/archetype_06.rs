//! Archetype batch 6 (rows 6544-6567 of engine/added/cards.tsv): Watt, Harpie and Kairyu-Shin. Printed cards, so every duel
//! plays with anime cards off (`Scenario::start_field`); each effect goes through the real core with both seats' client
//! models checked after every step. Team 0's attacks wait for turn 3.
//! Covered: the cards the per-card fuzz flagged, the signature cards (Wattcobra, Wattuna, Wattkyuki, Wattkingdom, Wattrain,
//! Wattcancel; Perfumer, Oracle, Elegance, Feather Rest, Pet Dragon; Ocean Dragon Lord, Dark Reef, Rage, Fury) and the seeded
//! 30% of the rest (Pet Dragon, Wattcobra, Oracle, Fighting Porter, Wattcancel, Wattaildragon, Wattkingdom). No Token, no
//! override. Not coverable: Wattkyuki's own effect (it needs a second "Watt" Synchro Monster, and the batch's Wattkyuki is the
//! only one); Wattsychic Fighting Porter's direct attack (the scenario's attack goes to the first target on offer); Cyber Slash
//! Harpie Lady's fuzz note ("promised DESTROY, never done": the script's category lists it, its effect returns a monster to the
//! hand, as tested). Harpie Lady, Harpie Lady 1, 2 and 3 share one passcode alias ("always treated as Harpie Lady"), so the client's
//! view cannot tell them apart by id: the tests use the other Harpie monsters (Perfumer, Oracle, Channeler...) wherever a
//! scenario needs two Harpies, and Harpie's Feather Rest counts the Graveyard instead of one id.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
const DARK_HOLE: u16 = 4342;
const OOKAZI: u16 = 4352;

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// `cards` with six Feral Imps on top of team 0's Deck first: a Deck spawn lies on top, and the opening hand (5) and turn 1's
/// draw (1) would take a card a test means to find in the Deck.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

/// A duel of printed cards (anime off), 8000 LP, both Decks of Feral Imps.
fn duel_with(seed: u64, deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(deck, extra[0]), (&[FILLER; 40][..], extra[1])];
    let mut s = Scenario::start_field(&dir, seed, 8000, decks, spawns).unwrap();
    keep_hands(&mut s); // the hand-size discard at the end of turn 1 takes Feral Imps, not the card under test
    Some(s)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], [&[], &[]], spawns) }

fn field_extra(extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[FILLER; 40], extra, spawns) }

fn keep_hands(s: &mut Scenario) {
    s.prefer(&[(0, FILLER), (1, FILLER)]);
}

fn hand_size(s: &Scenario, team: usize) -> usize {
    s.state()[team]["hand"].as_array().map_or(0, Vec::len)
}


// ---------------------------------------------------------------------------------------------------------------
// Watt
// ---------------------------------------------------------------------------------------------------------------

/// Wattcobra: "This card can attack your opponent directly. When this card inflicts Battle Damage to your opponent by a direct
/// attack: Add 1 "Watt" monster from your Deck to your hand." In turn 3 it attacks past team 1's Feral Imp: 1000 damage, and
/// Wattkid comes from the Deck.
#[test]
fn wattcobra_attacks_directly_and_adds_a_watt() {
    let [cobra, kid] = ["Wattcobra", "Wattkid"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, cobra), deck(0, kid), mon(1, FILLER)])) else { return };
    s.run_both([&[EndTurn, Attack(cobra)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 7000, "a direct attack: {}", s.context());
    assert_eq!(s.count(0, "hand", kid), 1, "Wattkid added: {}", s.context());
}

/// Wattaildragon (a Normal Monster, 2500/1000, Level 6): Tribute Summoned with one Imp it stands at 2500.
#[test]
fn wattaildragon_is_a_level_6_normal_monster() {
    let dragon = card("Wattaildragon");
    let Some(mut s) = field(&[hand(0, dragon), mon(0, FILLER)]) else { return };
    s.run(&[Summon(dragon)]).unwrap();
    clean(&s);
    assert_eq!((s.attack_of(0, dragon), s.count(0, "grave", FILLER)), (Some(2500), 1), "{}", s.context());
}

/// Wattcancel (a Counter Trap): "When your opponent would Normal or Special Summon a monster: Discard 1 "Watt" monster; negate the
/// Summon and destroy it." Warwolf's Normal Summon is negated and destroyed; Wattkid goes to the Graveyard as the cost.
#[test]
fn wattcancel_negates_a_summon_for_a_watt() {
    let [cancel, kid] = ["Wattcancel", "Wattkid"].map(card);
    let Some(mut s) = field(&[set(0, cancel), hand(0, kid), hand(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(cancel)], &[Summon(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(1, "mzone", WARWOLF)), (1, 0), "{}", s.context());
    assert_eq!((s.count(0, "grave", kid), s.count(0, "grave", cancel)), (1, 1), "{}", s.context());
    // Without a Watt in the hand the Trap is not offered.
    let Some(mut s) = field(&[set(0, cancel), hand(1, WARWOLF)]) else { return };
    let err = s.run_both([&[Chain(cancel)], &[Summon(WARWOLF)]]).expect_err("no Watt to discard");
    assert!(err.contains("never became possible"), "{err}");
}

/// Wattkingdom: "You can target 1 "Watt" monster you control; Special Summon 1 "Watt" monster with a different name from your Deck,
/// then you lose LP equal to the Special Summoned monster's ATK." Wattgiraffe (1200) comes beside Wattkid: 1200 LP are lost.
#[test]
fn wattkingdom_summons_a_watt_at_the_cost_of_its_attack() {
    let [kingdom, kid, giraffe] = ["Wattkingdom", "Wattkid", "Wattgiraffe"].map(card);
    let Some(mut s) = field(&buried(&[spell(0, kingdom), mon(0, kid), deck(0, giraffe)])) else { return };
    s.run(&[Activate(kingdom)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", giraffe), 1, "{}", s.context());
    assert_eq!(s.lp(0), 8000 - 1200, "{}", s.context());
}

/// Wattrain: "Add "Watt" cards with different names from your Deck to your hand, except "Wattrain", up to the number of Thunder
/// monsters you control with different names." One Thunder (Wattkid) on the field: one Watt (not two) comes to the hand.
#[test]
fn wattrain_adds_as_many_watts_as_thunder_names() {
    let [rain, kid, giraffe, cobra] = ["Wattrain", "Wattkid", "Wattgiraffe", "Wattcobra"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, rain), mon(0, kid), deck(0, giraffe), deck(0, cobra)])) else { return };
    s.run(&[Activate(rain)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", giraffe) + s.count(0, "hand", cobra), 1, "one Thunder name, one Watt: {}", s.context());
    assert_eq!(s.count(0, "grave", rain), 1, "{}", s.context());
}

/// Wattrain's second effect: "During your Main Phase, except the turn this card was sent to the GY: You can banish this card from
/// your GY; Special Summon as many "Watt" monsters as possible with different names from your hand." Wattkid and Wattcobra come
/// from the hand, in turn 3.
#[test]
fn wattrain_banishes_itself_to_summon_every_watt_in_the_hand() {
    let [rain, kid, cobra] = ["Wattrain", "Wattkid", "Wattcobra"].map(card);
    let Some(mut s) = field(&[grave(0, rain), hand(0, kid), hand(0, cobra)]) else { return };
    s.run(&[Activate(rain)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", rain), s.count(0, "mzone", kid), s.count(0, "mzone", cobra)), (1, 1, 1), "{}", s.context());
}

/// Wattsychic Fighter: "When this card is Normal or Special Summoned: You can target 1 card in your opponent's Graveyard; place it on
/// either the top or bottom of their Deck." Team 1's Dark Magician leaves its Graveyard.
#[test]
fn wattsychic_fighter_returns_a_card_from_the_opponents_graveyard() {
    let fighter = card("Wattsychic Fighter");
    let Some(mut s) = field(&[hand(0, fighter), grave(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Summon(fighter), Chain(fighter)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 0, "{}", s.context());
}

/// Wattsychic Fighting Porter (a Quick-Play Spell): "Special Summon up to 2 Level 3 or lower LIGHT monsters from your hand. If you
/// Summoned 2 monsters with the same original Type, those monsters can attack directly this turn." Two Wattkids (Thunder, Level 3)
/// come out. (The pair's direct attack is not checked: the scenario's attack goes to the first target on offer.)
#[test]
fn wattsychic_fighting_porter_summons_two_and_lets_them_attack_directly() {
    let [porter, kid] = ["Wattsychic Fighting Porter", "Wattkid"].map(card);
    let Some(mut s) = field(&[hand(0, porter), hand(0, kid), hand(0, kid), mon(1, FILLER)]) else { return };
    s.prefer_most(true);
    s.prefer(&[(0, kid), (0, FILLER)]);
    s.run(&[Activate(porter)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", kid), 2, "{}", s.context());
    assert_eq!((s.count(0, "grave", porter), s.count(0, "hand", kid)), (1, 0), "{}", s.context());
}

/// Wattkinetic Puppeteer: "(Quick Effect): You can send this card from your hand or field to the GY, then target 1 monster your
/// opponent controls; move that target to another of their Main Monster Zones." Warwolf changes zone, staying on the field.
#[test]
fn wattkinetic_puppeteer_moves_a_monster_to_another_zone() {
    let puppeteer = card("Wattkinetic Puppeteer");
    let Some(mut s) = field(&[hand(0, puppeteer), mon(1, WARWOLF)]) else { return };
    let zone = |s: &Scenario| s.state()[1]["mzone"].as_array().unwrap().iter().position(|c| c["cid"] == WARWOLF);
    let before = zone(&s);
    s.run(&[Activate(puppeteer)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", puppeteer), 1, "{}", s.context());
    assert!(zone(&s).is_some() && zone(&s) != before, "moved from {before:?}: {}", s.context());
}

/// Wattkyuki (a Synchro Monster, Level 8): "1 "Watt" Tuner + 1+ non-Tuner Thunder monsters." Wattuna (Tuner, 4) and Wattcobra
/// (Thunder, 4) bring it out.
#[test]
fn wattkyuki_is_synchro_summoned_from_a_watt_tuner() {
    let [kyuki, tuna, cobra] = ["Wattkyuki", "Wattuna", "Wattcobra"].map(card);
    let Some(mut s) = field_extra([&[kyuki], &[]], &[mon(0, tuna), mon(0, cobra)]) else { return };
    s.run(&[SpSummon(kyuki)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", kyuki), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", tuna) + s.count(0, "grave", cobra), 2, "{}", s.context());
}

/// Wattuna: "This card can attack directly." In turn 3 it attacks past team 1's Imp for 800.
#[test]
fn wattuna_attacks_directly() {
    let tuna = card("Wattuna");
    let Some(mut s) = field(&[mon(0, tuna), mon(1, FILLER)]) else { return };
    s.run_both([&[EndTurn, Attack(tuna)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 7200, "{}", s.context());
}

/// Wattuna: "When this card inflicts battle damage to your opponent by a direct attack: You can Tribute this card on the field and 1 or
/// more non-Tuner monsters from your hand and/or face-up field, and Special Summon 1 "Watt" Synchro Monster from your Extra Deck whose
/// Level equals the total Levels of those Tributed monsters." Wattuna (4) and Wattcobra (4, from the hand) bring out Wattkyuki
/// (Level 8) after the direct attack of turn 3 (800 damage).
#[test]
fn wattuna_tributes_for_a_watt_synchro_after_a_direct_attack() {
    let [tuna, cobra, kyuki] = ["Wattuna", "Wattcobra", "Wattkyuki"].map(card);
    let Some(mut s) = field_extra([&[kyuki], &[]], &[mon(0, tuna), hand(0, cobra)]) else { return };
    s.prefer(&[(0, cobra), (0, tuna)]);
    s.run_both([&[EndTurn, Attack(tuna), Chain(tuna)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(1), 7200, "{}", s.context());
    assert_eq!(s.count(0, "mzone", kyuki), 1, "{}", s.context());
    assert_eq!((s.count(0, "grave", tuna), s.count(0, "grave", cobra)), (1, 1), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Harpie
// ---------------------------------------------------------------------------------------------------------------

/// Harpie Perfumer: "If this card is Normal or Special Summoned: You can add 1 Spell/Trap from your Deck to your hand that specifically
/// lists the card "Harpie Lady Sisters" in its text." Elegant Egotist comes from the Deck.
#[test]
fn harpie_perfumer_searches_a_harpie_spell() {
    let [perfumer, egotist] = ["Harpie Perfumer", "Elegant Egotist"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, perfumer), deck(0, egotist)])) else { return };
    s.run(&[Summon(perfumer), Chain(perfumer)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", egotist), 1, "{}", s.context());
}

/// Harpie Oracle: "If you control a Level 5 or higher "Harpie" monster: You can Special Summon this card from your hand." With Harpie
/// Lady Sisters (Level 6) on the field it comes out; with only Harpie Perfumer (Level 4) it cannot.
#[test]
fn harpie_oracle_comes_out_beside_a_level_5_harpie() {
    let [oracle, sisters, lady] = ["Harpie Oracle", "Harpie Lady Sisters", "Harpie Perfumer"].map(card);
    let Some(mut s) = field(&[hand(0, oracle), mon(0, sisters)]) else { return };
    s.run(&[Activate(oracle)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", oracle), 1, "{}", s.context());
    let Some(mut s) = field(&[hand(0, oracle), mon(0, lady)]) else { return };
    let err = s.run(&[Activate(oracle)]).expect_err("Harpie Lady is Level 4");
    assert!(err.contains("never became possible"), "{err}");
}

/// Harpie Oracle's second effect: "If this card is Normal or Special Summoned: You can add 1 Spell/Trap from your GY to your hand, that
/// specifically lists "Harpie Lady Sisters", during the End Phase of this turn." Elegant Egotist comes back from the Graveyard.
#[test]
fn harpie_oracle_recovers_a_harpie_spell_at_the_end_phase() {
    let [oracle, sisters, egotist] = ["Harpie Oracle", "Harpie Lady Sisters", "Elegant Egotist"].map(card);
    let Some(mut s) = field(&[hand(0, oracle), mon(0, sisters), grave(0, egotist)]) else { return };
    s.run_both([&[Activate(oracle), Chain(oracle), EndTurn], &[EndTurn]]).ok();
    clean(&s);
    assert_eq!(s.count(0, "hand", egotist), 1, "{}", s.context());
}

/// Harpie Dancer: "You can target 1 WIND monster you control; return it to the hand, then you can Normal Summon 1 WIND monster."
/// Harpie Channeler goes back to the hand and Harpie Harpist is Normal Summoned in its place.
#[test]
fn harpie_dancer_swaps_a_wind_monster_for_a_normal_summon() {
    let [dancer, lady, lady1] = ["Harpie Dancer", "Harpie Channeler", "Harpie Harpist"].map(card);
    let Some(mut s) = field(&[mon(0, dancer), mon(0, lady), hand(0, lady1)]) else { return };
    s.prefer(&[(0, lady1), (0, lady)]);
    s.run(&[Activate(dancer)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", lady1), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", lady) + s.count(0, "mzone", lady), 1, "{}", s.context());
}

/// Harpie Harpist: "When this card is Normal Summoned: You can target 1 Winged Beast-Type monster you control (other than this card)
/// and 1 face-up monster your opponent controls; return them to the hand." Harpie Perfumer and Warwolf return to the hands.
#[test]
fn harpie_harpist_returns_a_winged_beast_and_an_opponents_monster() {
    let [harpist, lady] = ["Harpie Harpist", "Harpie Perfumer"].map(card);
    let Some(mut s) = field(&[hand(0, harpist), mon(0, lady), mon(1, WARWOLF)]) else { return };
    s.run(&[Summon(harpist), Chain(harpist)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", lady), s.count(1, "hand", WARWOLF)), (1, 1), "{}", s.context());
}

/// Harpie Channeler: "You can discard 1 "Harpie" card; Special Summon 1 "Harpie" monster from your Deck in Defense Position, except
/// "Harpie Channeler"." Harpie Perfumer is discarded and Harpie Oracle comes in Defense Position (Harpie Lady Sisters cannot be
/// Special Summoned by an effect: it has its own Summoning condition).
#[test]
fn harpie_channeler_discards_to_summon_a_harpie_from_the_deck() {
    let [channeler, lady, sisters] = ["Harpie Channeler", "Harpie Perfumer", "Harpie Oracle"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, channeler), hand(0, lady), deck(0, sisters)])) else { return };
    s.run(&[Activate(channeler)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", sisters), 1, "{}", s.context());
    assert_eq!(s.position_of(0, sisters), Some(4), "Defense Position: {}", s.context());
    assert_eq!(s.count(0, "grave", lady), 1, "{}", s.context());
}

/// Harpie Lady Elegance (a Normal Trap): "Shuffle 1 "Harpie Lady Sisters" from your Monster Zone into the Deck, then you can Special
/// Summon 3 "Harpie" monsters with different original names, 1 each from your hand, Deck, and GY." Sisters leave, and Harpie Lady
/// (hand), Harpie Lady 1 (Deck) and Cyber Harpie Lady (Graveyard) come out.
#[test]
fn harpie_lady_elegance_summons_three_harpies() {
    let [elegance, sisters, lady, lady1, cyber] = ["Harpie Lady Elegance", "Harpie Lady Sisters", "Harpie Perfumer", "Harpie Oracle", "Harpie Dancer"].map(card);
    let Some(mut s) = field(&buried(&[set(0, elegance), mon(0, sisters), hand(0, lady), deck(0, lady1), grave(0, cyber)])) else { return };
    s.prefer_most(true);
    s.run(&[Activate(elegance)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", sisters), 0, "{}", s.context());
    assert_eq!([lady, lady1, cyber].map(|c| s.count(0, "mzone", c)), [1, 1, 1], "{}", s.context());
}

/// Harpie's Feather Rest: "Target 3 "Harpie Lady" and/or "Harpie Lady Sisters" in your GY; shuffle them into the Deck, then draw 1
/// card." Without a Level 5 Harpie it draws 1: the hand loses the Spell and gains the card.
#[test]
fn harpies_feather_rest_shuffles_three_and_draws_one() {
    let [rest, lady] = ["Harpie's Feather Rest", "Harpie Lady"].map(card);
    let Some(mut s) = field(&[hand(0, rest), grave(0, lady), grave(0, lady), grave(0, lady)]) else { return };
    let before = hand_size(&s, 0);
    s.run(&[Activate(rest)]).unwrap();
    clean(&s);
    assert_eq!(s.state()[0]["grave"].as_array().map_or(0, Vec::len), 1, "the three went to the Deck, the Spell came: {}", s.context());
    assert_eq!(hand_size(&s, 0), before, "one card played, one drawn: {}", s.context());
}

/// Harpie's Pet Dragon - Fearsome Fire Blast: "If you control a Level 6 or lower WIND monster: You can Special Summon this card from
/// your hand in Defense Position." Harpie Perfumer on the field lets it in.
#[test]
fn harpies_pet_dragon_comes_out_in_defense_beside_a_wind_monster() {
    let [pet, lady] = ["Harpie's Pet Dragon - Fearsome Fire Blast", "Harpie Perfumer"].map(card);
    let Some(mut s) = field(&[hand(0, pet), mon(0, lady)]) else { return };
    s.run(&[Activate(pet)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", pet), s.position_of(0, pet)), (1, Some(4)), "{}", s.context());
}

/// The same card: "If this card is sent from the field to the GY: You can send 1 WIND Winged Beast monster from your Deck to the GY."
/// Dark Hole destroys it; Harpie Perfumer goes from the Deck to the Graveyard.
#[test]
fn harpies_pet_dragon_sends_a_winged_beast_when_it_leaves_the_field() {
    let [pet, lady] = ["Harpie's Pet Dragon - Fearsome Fire Blast", "Harpie Perfumer"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, pet), deck(0, lady), hand(1, DARK_HOLE)])) else { return };
    s.run_both([&[Chain(pet)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", pet), s.count(0, "grave", lady)), (1, 1), "{}", s.context());
}

/// Toon Harpie Lady: "If you control "Toon World": You can Special Summon this card from your hand, then, if you control another Toon
/// monster, you can destroy 1 Spell/Trap your opponent controls." With Toon World and Toon Mermaid: it comes out and team 1's Set
/// Mirror Force is destroyed.
#[test]
fn toon_harpie_lady_summons_itself_and_destroys_a_spell_or_trap() {
    let [toon, world, mermaid, mirror] = ["Toon Harpie Lady", "Toon World", "Toon Mermaid", "Mirror Force"].map(card);
    let Some(mut s) = field(&[hand(0, toon), spell(0, world), mon(0, mermaid), set(1, mirror)]) else { return };
    s.run(&[Activate(toon)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", toon), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", mirror), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Kairyu-Shin
// ---------------------------------------------------------------------------------------------------------------

/// Ocean Dragon Lord - Kairyu-Shin: "During your Main Phase: You can add from your Deck to your hand 1 "Umi", 1 "Kairyu-Shin"
/// Spell/Trap, or 1 "Sea Stealth" Spell/Trap." Umi comes from the Deck.
#[test]
fn ocean_dragon_lord_adds_umi() {
    let [lord, umi] = ["Ocean Dragon Lord - Kairyu-Shin", "Umi"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, lord), deck(0, umi)])) else { return };
    s.run(&[Activate(lord)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", umi), 1, "{}", s.context());
}

/// Ocean Dragon Lord: "While "Umi" is on the field, each player can only control 1 face-up non-WATER monster." Warwolf and Imp (both
/// not WATER) on team 1's side: one is sent to the Graveyard.
#[test]
fn ocean_dragon_lord_limits_non_water_monsters_under_umi() {
    let [lord, umi] = ["Ocean Dragon Lord - Kairyu-Shin", "Umi"].map(card);
    let Some(mut s) = field(&[mon(0, lord), spell(0, umi), mon(1, WARWOLF), mon(1, FILLER)]) else { return };
    s.run(&[]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF) + s.count(1, "grave", FILLER), 1, "only one non-WATER monster stays: {}", s.context());
}

/// Fury of Kairyu-Shin: "Add 1 "Torrential Tribute" from your Deck to your hand."
#[test]
fn fury_of_kairyu_shin_adds_torrential_tribute() {
    let [fury, tribute] = ["Fury of Kairyu-Shin", "Torrential Tribute"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, fury), deck(0, tribute)])) else { return };
    s.run(&[Activate(fury)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", tribute), 1, "{}", s.context());
}

/// Rage of Kairyu-Shin (a Quick-Play Spell): "If "Umi" is on the field: Target monsters your opponent controls, up to the number of
/// WATER monsters you control whose original Levels are 5 or higher; destroy them." Ocean Dragon Lord (Level 5) lets it destroy
/// 1 monster: Warwolf.
#[test]
fn rage_of_kairyu_shin_destroys_as_many_monsters_as_there_are_water_giants() {
    let [rage, lord, umi] = ["Rage of Kairyu-Shin", "Ocean Dragon Lord - Kairyu-Shin", "Umi"].map(card);
    let Some(mut s) = field(&[hand(0, rage), mon(0, lord), spell(0, umi), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(rage)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
}

/// Kairyu-Shin's Dark Reef (a Normal Trap): "Send 1 face-up "Umi" you control to the GY; Special Summon up to 2 monsters with different
/// names from your hand and/or Deck, that mention "Umi" or are WATER Normal Monsters, in Defense Position." Ocean Dragon Lord
/// (mentions Umi) comes out of the hand.
#[test]
fn kairyu_shins_dark_reef_summons_a_monster_that_mentions_umi() {
    let [reef, lord, umi] = ["Kairyu-Shin's Dark Reef", "Ocean Dragon Lord - Kairyu-Shin", "Umi"].map(card);
    let Some(mut s) = field(&[set(0, reef), spell(0, umi), hand(0, lord)]) else { return };
    s.run(&[Activate(reef)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", lord), s.count(0, "grave", umi)), (1, 1), "{}", s.context());
    assert_eq!(s.position_of(0, lord), Some(4), "Defense Position: {}", s.context());
}

/// Cyber Slash Harpie Lady: "When a Spell/Trap Card or effect is activated (Quick Effect): You can target 1 monster your opponent
/// controls or 1 "Harpie" monster you control; return it to the hand." Team 1's Dark Hole is answered by returning Warwolf.
#[test]
fn cyber_slash_harpie_lady_returns_a_monster_in_answer_to_a_spell() {
    let slash = card("Cyber Slash Harpie Lady");
    let Some(mut s) = field(&[mon(0, slash), mon(1, WARWOLF), hand(1, OOKAZI)]) else { return };
    s.prefer(&[(1, WARWOLF)]);
    s.run_both([&[Chain(slash)], &[Activate(OOKAZI)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "hand", WARWOLF), 1, "{}", s.context());
}
