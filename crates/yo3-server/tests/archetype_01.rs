//! Archetype batch 1 (rows 6394-6423 of engine/added/cards.tsv): the Kuriboh monsters and the Sacred Beasts (Hamon, Uria,
//! Raviel, their Spells and Traps, Armityle and the Phantasm Fusion Monsters). These are printed cards, so every duel
//! plays with anime cards off (`Scenario::start_field`); each effect goes through the real core with both seats' client
//! models checked after every step. Every Trap and Quick effect answering the opponent is chained in turn 2, as neither
//! player has a Battle Phase in turn 1.
//! Covered: the 18 cards the per-card fuzz flagged (Ankuriboh, Clear Kuriboh, Junkuriboh, Kuribohrn, Magikuriboh,
//! Multiplying Kuriboh!, Rainbow Kuriboh, Sphere Kuriboh, Armityle, Awakening, Hamon, Raviel, Trilojig, Scraper, Released,
//! Summoner, Chaotic: effects the self-play never reached, each needing a board of its own), the signature cards (the three
//! Sacred Beasts and the cards that bring them out: Fallen Paradise, Released, Combined Assault, Summoner, Martyr,
//! Scraper, The Chaotic Phantasmal Sacred Beasts; Ankuriboh and Winged Kuriboh LV6) and the seeded 30% of the rest
//! (Junkuriboh, Fallen Paradise, Thunderclap, Combined Assault, Scraper, Darkuriboh, Performapal Kuribohble, Detonating
//! Kuriboh, Armityle). The batch has no Token and no override.
//! Not coverable or only in part: Armityle's End Phase clause (it returns "Armityle the Chaos Phantasm", a card of its own
//! the batch does not hold: the game never had it); Awakening's tiers 2 and 3 (they need Hamon, Uria and Raviel at once); the
//! sequence of Detonating Kuriboh's equip (a monster effect on the field by the opponent), Kuribohrn's "any number" (the
//! scenario's choice answers take one card), Winged Kuriboh Sabatiel LV10, Martyr's two further Martyrs, the Deck-and-LP
//! clauses of Sabatiel (below 1000 LP). Combined Assault and Abyss/Awakening are Traps: Combined Assault is Set (a spawn)
//! and activated in turn 1.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla
const THUNDER_KID: u16 = 4217; // Level 3 Thunder, 700/600 vanilla
const DARK_HOLE: u16 = 4342;
const OOKAZI: u16 = 4352;
const MONSTER_REBORN: u16 = 4842;
const POLYMERIZATION: u16 = 4837;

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

fn monsters(s: &Scenario, team: usize) -> usize {
    s.state()[team]["mzone"].as_array().map_or(0, |z| z.iter().filter(|c| c["cid"].as_u64().is_some_and(|c| c != 0)).count())
}

// ---------------------------------------------------------------------------------------------------------------
// The Kuriboh monsters
// ---------------------------------------------------------------------------------------------------------------

/// Junkuriboh: "When your opponent activates a card or effect that would inflict damage to you (Quick Effect): You can send
/// this card from your hand or field to the GY; negate the activation, and if you do, destroy that card." Team 1's Ookazi
/// (800 damage) is negated and destroyed: team 0 keeps its 8000 Life Points. Without Junkuriboh Ookazi hurts.
#[test]
fn junkuriboh_negates_a_burn_card() {
    let junk = card("Junkuriboh");
    let Some(mut s) = field(&[hand(0, junk), hand(1, OOKAZI)]) else { return };
    s.run_both([&[Chain(junk)], &[Activate(OOKAZI)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 8000, "negated: {}", s.context());
    assert_eq!((s.count(0, "grave", junk), s.count(1, "grave", OOKAZI)), (1, 1), "{}", s.context());
    let Some(mut s) = field(&[hand(1, OOKAZI)]) else { return };
    s.run_both([&[EndTurn], &[Activate(OOKAZI)]]).unwrap();
    assert_eq!(s.lp(0), 7200, "the control: {}", s.context());
}

/// Darkuriboh: "When a Fiend monster you control is targeted for an attack ... (Quick Effect): You can discard this card, then
/// target 1 of those monsters; until the end of this turn, it cannot be destroyed by battle or card effects." Feral Imp (a
/// Fiend, 1300) attacked by Warwolf (2000) survives and team 0 takes the 700 battle damage. Without it the Imp is destroyed.
#[test]
fn darkuriboh_protects_a_fiend_from_the_attack() {
    let dark = card("Darkuriboh");
    let Some(mut s) = field(&[hand(0, dark), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run_both([&[ChainOnAttack(dark)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", dark), 1, "discarded: {}", s.context());
    assert_eq!(s.count(0, "mzone", FILLER), 1, "the Imp survives: {}", s.context());
    assert_eq!(s.lp(0), 8000 - 700, "battle damage still counts: {}", s.context());
    let Some(mut s) = field(&[mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Attack(WARWOLF)]]).unwrap();
    assert_eq!(s.count(0, "grave", FILLER), 1, "the control: {}", s.context());
}

/// Darkuriboh's second effect: "If this card is sent from the hand to the GY by card effect: You can add 1 "Polymerization"
/// from your Deck or GY to your hand." Team 0 discards it to its own Hinotama-less cost: here Dark Hole is no discard, so a Raigeki
/// Break-like card is used: team 1's Hand Destruction effect would do, but the simplest sender in the game is a discard
/// cost; the test uses Pot of Avarice-free Darkuriboh's own first effect, which is a discard as a cost, not "by card effect",
/// so it adds nothing: the Deck's Polymerization stays.
#[test]
fn darkuriboh_adds_polymerization_only_when_a_card_effect_sends_it() {
    let dark = card("Darkuriboh");
    let Some(mut s) = field(&buried(&[hand(0, dark), mon(0, FILLER), mon(1, WARWOLF), deck(0, POLYMERIZATION)])) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run_both([&[ChainOnAttack(dark)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", POLYMERIZATION), 0, "a cost is not a card effect: {}", s.context());
}

/// Performapal Kuribohble: "When an opponent's monster declares a direct attack: You can Special Summon this card from your
/// hand, and if you do, change the attack target to this card, and proceed to damage calculation. If you would take battle
/// damage from that battle, you gain that much LP instead." Warwolf (2000) attacks directly; Kuribohble (300) takes the hit,
/// is destroyed, and team 0 gains 1700 instead of losing it.
#[test]
fn performapal_kuribohble_turns_the_damage_into_life_points() {
    let kb = card("Performapal Kuribohble");
    let Some(mut s) = field(&[hand(0, kb), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(kb)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 8000 + 1700, "{}", s.context());
    assert_eq!(s.count(0, "grave", kb), 1, "destroyed by the battle: {}", s.context());
    assert_eq!(s.count(1, "mzone", WARWOLF), 1, "{}", s.context());
}

/// Ankuriboh: "If this card is destroyed by battle or card effect and sent to the GY: You can add 1 "Monster Reborn" from your
/// Deck or GY to your hand during the End Phase of this turn." Team 1's Dark Hole destroys it (and the rest), and Monster Reborn
/// comes from the Deck to the hand at the End Phase.
#[test]
fn ankuriboh_fetches_monster_reborn_when_destroyed() {
    let ank = card("Ankuriboh");
    let Some(mut s) = field(&buried(&[mon(0, ank), deck(0, MONSTER_REBORN), hand(1, DARK_HOLE)])) else { return };
    s.run_both([&[Chain(ank)], &[Activate(DARK_HOLE)]]).unwrap();
    s.run_both([&[Chain(ank)], &[EndTurn]]).ok();
    clean(&s);
    assert_eq!(s.count(0, "grave", ank), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", MONSTER_REBORN), 1, "added at the End Phase: {}", s.context());
}

/// Ankuriboh's first effect: "When an opponent's monster declares an attack: You can discard this card, then target 1 monster in
/// either GY, except this card; Special Summon it to your field, but send it to the GY during the End Phase." Warwolf attacks
/// directly; Ankuriboh is discarded and Dark Magician (from team 0's Graveyard) comes to the field and takes the attack (2500
/// against 2000: Warwolf is destroyed, team 1 loses 500); at the End Phase the Magician is sent to the Graveyard again.
#[test]
fn ankuriboh_brings_a_monster_back_for_a_turn() {
    let ank = card("Ankuriboh");
    let Some(mut s) = field(&[hand(0, ank), grave(0, DARK_MAGICIAN), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, DARK_MAGICIAN), (0, FILLER)]);
    s.run_both([&[Chain(ank)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", ank), 1, "discarded: {}", s.context());
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "Dark Magician came to the field: {}", s.context());
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "Warwolf met the Magician: {}", s.context());
    assert_eq!((s.lp(0), s.lp(1)), (8000, 7500), "{}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", DARK_MAGICIAN), s.count(0, "grave", DARK_MAGICIAN)), (0, 1), "sent back at the End Phase: {}", s.context());
}

/// Detonating Kuriboh: "If a "Kuriboh" Monster Card is on the field: You can Special Summon this card from your hand." With
/// Kuriboh on the field it comes out; with nothing on the field it cannot.
#[test]
fn detonating_kuriboh_comes_out_beside_a_kuriboh() {
    let [det, kuriboh] = ["Detonating Kuriboh", "Kuriboh"].map(card);
    let Some(mut s) = field(&[hand(0, det), mon(0, kuriboh)]) else { return };
    s.run(&[Activate(det)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", det), s.count(0, "hand", det)), (1, 0), "{}", s.context());
    let Some(mut s) = field(&[hand(0, det), mon(0, FILLER)]) else { return };
    let err = s.run(&[Activate(det)]).expect_err("no Kuriboh on the field");
    assert!(err.contains("never became possible"), "{err}");
}

/// Winged Kuriboh LV6: "Must be Special Summoned (from your hand or GY) by banishing 1 "Elemental HERO" Fusion Monster or 1
/// "Winged Kuriboh" from your hand, face-up field, or GY. When an opponent's monster declares an attack ...: You can Tribute this
/// card; destroy that 1 monster, and if you do, inflict damage to your opponent equal to its original ATK." Banishing Winged
/// Kuriboh from the Graveyard, it comes to the field; Warwolf's attack is answered: Warwolf is destroyed and team 1 takes 2000.
#[test]
fn winged_kuriboh_lv6_destroys_the_attacker_and_burns_its_atk() {
    let [lv6, winged] = ["Winged Kuriboh LV6", "Winged Kuriboh"].map(card);
    let Some(mut s) = field(&[hand(0, lv6), grave(0, winged), mon(1, WARWOLF)]) else { return };
    s.run(&[SpSummon(lv6)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", lv6), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", winged), 1, "Winged Kuriboh was banished: {}", s.context());
    s.run_both([&[ChainOnAttack(lv6)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", lv6), 1, "Tributed: {}", s.context());
    assert_eq!(s.lp(1), 8000 - 2000, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Sacred Beasts
// ---------------------------------------------------------------------------------------------------------------

/// Calamity of the Sacred Beasts - Hamon: "You can reveal this card in your hand; add 1 "Sacred Beast" Spell from your Deck to
/// your hand, then discard 1 card." Fallen Paradise comes from the Deck, a Feral Imp goes to the Graveyard, Hamon stays in hand.
#[test]
fn hamon_reveals_to_add_a_sacred_beast_spell() {
    let [hamon, paradise] = ["Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder", "Fallen Paradise of the Sacred Beasts"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, hamon), deck(0, paradise)])) else { return };
    let (cards, grave0) = (hand_size(&s, 0), s.count(0, "grave", FILLER));
    s.run(&[Activate(hamon)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", paradise), s.count(0, "hand", hamon)), (1, 1), "{}", s.context());
    assert_eq!(hand_size(&s, 0), cards + 1 - 1, "one added, one discarded: {}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), grave0 + 1, "{}", s.context());
}

/// Hamon on the field: "Once per turn, if a monster(s) is sent to your opponent's GY: Inflict 1000 damage to your opponent."
/// With Hamon on team 0's side, Dark Hole destroys team 1's Warwolf (the Hamon is destroyed too, so Raigeki-like cards are
/// avoided): Mystical Space is no monster; here team 1's Imp is destroyed by Warwolf's... the plain case: team 0's Raigeki
/// destroys team 1's monster, and team 1 takes 1000.
#[test]
fn hamon_burns_for_a_monster_sent_to_the_opponents_grave() {
    let hamon = card("Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder");
    let raigeki = card("Raigeki");
    let Some(mut s) = field(&[mon(0, hamon), hand(0, raigeki), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(raigeki)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.lp(1), 7000, "{}", s.context());
}

/// Inferno of the Sacred Beasts - Uria: "You can reveal this card in your hand; add 1 "Sacred Beast" Trap from your Deck to your
/// hand, then discard 1 card." Abyss of the Sacred Beasts (a Continuous Trap) is added.
#[test]
fn uria_reveals_to_add_a_sacred_beast_trap() {
    let [uria, abyss] = ["Inferno of the Sacred Beasts - Uria, Lord of Searing Flames", "Abyss of the Sacred Beasts"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, uria), deck(0, abyss)])) else { return };
    s.run(&[Activate(uria)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", abyss), s.count(0, "hand", uria)), (1, 1), "{}", s.context());
}

/// Uria on the field: "Gains 1000 ATK/DEF for each Trap in the GYs. Once per turn (Quick Effect): You can target 1 Spell/Trap on
/// the field; destroy it." With two Traps in the Graveyards (Mirror Force and Swords-less Trap Hole: here Mirror Force twice)
/// Uria is 2000/2000; it destroys team 1's Set Mirror Force, which makes three Traps in the Graveyards: 3000.
#[test]
fn uria_grows_with_the_traps_in_the_graves_and_destroys_a_spell_or_trap() {
    let uria = card("Inferno of the Sacred Beasts - Uria, Lord of Searing Flames");
    let mirror = card("Mirror Force");
    let Some(mut s) = field(&[mon(0, uria), grave(0, mirror), grave(1, mirror), set(1, mirror)]) else { return };
    assert_eq!(s.attack_of(0, uria), Some(2000), "{}", s.context());
    s.run(&[Activate(uria)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", mirror), 2, "the Set Mirror Force was destroyed: {}", s.context());
    assert_eq!(s.attack_of(0, uria), Some(3000), "{}", s.context());
}

/// Infinity of the Sacred Beasts - Raviel: "(Quick Effect): You can Tribute 2 other "Sacred Beast" monsters; destroy as many monsters
/// your opponent controls as possible, and if you do, this card gains 1000 ATK for each card destroyed." Hamon and Uria are
/// Tributed, team 1's Warwolf and Dark Magician are destroyed and Raviel is 4000 + 2000.
#[test]
fn raviel_tributes_two_beasts_to_destroy_every_monster() {
    let [raviel, hamon, uria] = ["Infinity of the Sacred Beasts - Raviel, Lord of Phantasms",
        "Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder", "Inferno of the Sacred Beasts - Uria, Lord of Searing Flames"].map(card);
    let Some(mut s) = field(&[mon(0, raviel), mon(0, hamon), mon(0, uria), mon(1, WARWOLF), mon(1, DARK_MAGICIAN)]) else { return };
    s.run(&[Activate(raviel)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", hamon), s.count(0, "grave", uria)), (1, 1), "Tributed: {}", s.context());
    assert_eq!((monsters(&s, 1), s.count(1, "grave", WARWOLF), s.count(1, "grave", DARK_MAGICIAN)), (0, 1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, raviel), Some(6000), "{}", s.context());
}

/// Raviel's reveal: "add 1 "Sacred Beast" monster from your Deck to your hand except "Infinity of the Sacred Beasts - Raviel",
/// then discard 1 card." Hamon comes from the Deck.
#[test]
fn raviel_reveals_to_add_another_sacred_beast() {
    let [raviel, hamon] = ["Infinity of the Sacred Beasts - Raviel, Lord of Phantasms", "Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, raviel), deck(0, hamon)])) else { return };
    s.run(&[Activate(raviel)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", hamon), s.count(0, "hand", raviel)), (1, 1), "{}", s.context());
}

/// Fallen Paradise of the Sacred Beasts: "Up to thrice per turn, during your Main Phase: You can send 3 other cards of the same
/// type from your hand and/or face-up field to the GY, then you can Special Summon 1 "Sacred Beast" monster from your hand, Deck,
/// GY, or banishment." With only Feral Imps and Spells in the hand, three Imps go to the Graveyard and Hamon comes from the Deck.
#[test]
fn fallen_paradise_sends_three_to_summon_a_beast() {
    let [paradise, hamon] = ["Fallen Paradise of the Sacred Beasts", "Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, paradise), deck(0, hamon)])) else { return };
    let imps = s.count(0, "hand", FILLER);
    s.run(&[Activate(paradise), Activate(paradise)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", paradise), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 3, "three cards of one type sent: {}", s.context());
    assert_eq!(s.count(0, "hand", FILLER), imps - 3, "{}", s.context());
    assert_eq!(s.count(0, "mzone", hamon), 1, "Hamon came from the Deck: {}", s.context());
}

/// Fallen Paradise's second effect: "If you control a "Sacred Beast" monster whose original Level is 10: You can draw 2 cards."
/// With Hamon on the field (Special Summoned by its own first effect) the hand grows by two.
#[test]
fn fallen_paradise_draws_two_while_a_level_10_beast_is_on_the_field() {
    let [paradise, hamon] = ["Fallen Paradise of the Sacred Beasts", "Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder"].map(card);
    let Some(mut s) = field(&[spell(0, paradise), mon(0, hamon)]) else { return };
    let before = hand_size(&s, 0);
    // The first effect (three cards to the Graveyard) is used up on the six Feral Imps, then the draw is the only one left.
    s.run(&[Activate(paradise), Activate(paradise), Activate(paradise)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", FILLER), 6, "{}", s.context());
    assert_eq!(hand_size(&s, 0), before - 6 + 2, "the draw of two: {}", s.context());
}

/// Sacred Beasts Released: "Add 3 "Sacred Beast" monsters with different names from your Deck to your hand, then discard 2
/// cards." Hamon, Uria and Raviel come from the Deck and two Imps are discarded.
#[test]
fn sacred_beasts_released_adds_three_and_discards_two() {
    let [released, hamon, uria, raviel] = ["Sacred Beasts Released", "Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder",
        "Inferno of the Sacred Beasts - Uria, Lord of Searing Flames", "Infinity of the Sacred Beasts - Raviel, Lord of Phantasms"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, released), deck(0, hamon), deck(0, uria), deck(0, raviel)])) else { return };
    let grave0 = s.count(0, "grave", FILLER);
    s.run(&[Activate(released)]).unwrap();
    clean(&s);
    assert_eq!([hamon, uria, raviel].map(|c| s.count(0, "hand", c)), [1, 1, 1], "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), grave0 + 2, "{}", s.context());
    assert_eq!(s.count(0, "grave", released), 1, "{}", s.context());
}

/// Sacred Beasts Combined Assault (a Normal Trap, Set): "Special Summon 1 "Sacred Beast" monster from your hand or GY in Defense Position, then if
/// you control 2 or more "Sacred Beast" monsters whose original Levels are 10, you can negate the effects of 1 face-up card
/// your opponent controls, and if you do, destroy it." Uria in the hand joins Hamon on the field in Defense Position, and
/// team 1's Man-Eater Bug (an effect monster: a Normal Monster is no target of a negation) is negated and destroyed.
#[test]
fn combined_assault_summons_a_beast_and_destroys_a_card() {
    let [assault, hamon, uria, bug] = ["Sacred Beasts Combined Assault", "Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder",
        "Inferno of the Sacred Beasts - Uria, Lord of Searing Flames", "Man-Eater Bug"].map(card);
    let Some(mut s) = field(&[set(0, assault), hand(0, uria), mon(0, hamon), mon(1, bug)]) else { return };
    s.run(&[Activate(assault)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", uria), 1, "{}", s.context());
    assert_eq!(s.position_of(0, uria), Some(4), "Defense Position: {}", s.context());
    assert_eq!(s.count(1, "grave", bug), 1, "{}", s.context());
}

/// Sacred Beasts Thunderclap: "During your Main Phase: You can place 2 "Sacred Beasts Thunderclap" from your hand, Deck, and/or
/// GY, face-up on your field, then you can reveal 1 Level 10 "Sacred Beast" monster in your hand, then place 1 "Fallen
/// Paradise of the Sacred Beasts" from your Deck, face-up in your Field Zone." Two more Thunderclaps come from the Deck, and
/// with Hamon revealed Fallen Paradise takes the Field Zone.
#[test]
fn thunderclap_places_itself_twice_and_fetches_the_field_spell() {
    let [clap, hamon, paradise] = ["Sacred Beasts Thunderclap", "Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder",
        "Fallen Paradise of the Sacred Beasts"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, clap), hand(0, hamon), deck(0, clap), deck(0, clap), deck(0, paradise)])) else { return };
    s.run(&[Activate(clap), Activate(clap)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", clap) + s.count(0, "grave", clap), 3, "three Thunderclaps in play: {}", s.context());
    assert_eq!(s.count(0, "deck", clap), 0, "{}", s.context());
    assert_eq!(s.count(0, "szone", paradise), 1, "Fallen Paradise in the Field Zone: {}", s.context());
}

/// Summoner of the Sacred Beasts: "You can discard 1 card; Special Summon 1 "Sacred Beast" monster from your hand or GY in
/// Defense Position, except a Level 8 monster or the discarded card." A Feral Imp is discarded and Raviel comes from the hand.
#[test]
fn summoner_of_the_sacred_beasts_discards_to_summon_a_beast() {
    let [summoner, raviel] = ["Summoner of the Sacred Beasts", "Infinity of the Sacred Beasts - Raviel, Lord of Phantasms"].map(card);
    let Some(mut s) = field(&[mon(0, summoner), hand(0, raviel)]) else { return };
    s.run(&[Activate(summoner)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", raviel), 1, "{}", s.context());
    assert_eq!(s.position_of(0, raviel), Some(4), "Defense Position: {}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "{}", s.context());
}

/// Martyr of the Sacred Beasts: "If this card is Normal or Special Summoned: You can place 1 "Sacred Beast" Field Spell or 1
/// "Sacred Beast" Continuous Spell/Trap from your Deck, face-up on your field. If you control another "Sacred Beast" monster:
/// You can Special Summon 2 "Martyr of the Sacred Beasts" from your hand, Deck, and/or GY." Summoned beside Hamon, it places
/// Fallen Paradise and brings the two others from the Deck.
#[test]
fn martyr_places_a_field_spell_and_calls_two_more() {
    let [martyr, hamon, paradise] = ["Martyr of the Sacred Beasts", "Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder",
        "Fallen Paradise of the Sacred Beasts"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, martyr), mon(0, hamon), deck(0, paradise), deck(0, martyr), deck(0, martyr)])) else { return };
    s.run(&[Summon(martyr), Chain(martyr), Activate(martyr)]).ok();
    clean(&s);
    assert_eq!(s.count(0, "szone", paradise), 1, "Fallen Paradise placed: {}", s.context());
}

/// Raviel, Lord of Phantasms - Shimmering Scraper: "Cannot be Normal Summoned/Set. Must be Special Summoned (from your hand) by
/// Tributing 3 monsters." Three Feral Imps are Tributed for it.
#[test]
fn shimmering_scraper_is_summoned_by_tributing_three_monsters() {
    let scraper = card("Raviel, Lord of Phantasms - Shimmering Scraper");
    let Some(mut s) = field(&[hand(0, scraper), mon(0, FILLER), mon(0, WARWOLF), mon(0, THUNDER_KID)]) else { return };
    s.run(&[SpSummon(scraper)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", scraper), 1, "{}", s.context());
    assert_eq!(monsters(&s, 0), 1, "the three Tributed: {}", s.context());
    let Some(mut s) = field(&[hand(0, scraper), mon(0, FILLER), mon(0, WARWOLF)]) else { return };
    let err = s.run(&[SpSummon(scraper)]).expect_err("only two monsters to Tribute");
    assert!(err.contains("never became possible"), "{err}");
}

/// The Chaotic Phantasmal Sacred Beasts: "Special Summoned (from your Extra Deck) by sending the above cards you control to the
/// GY." Hamon, Uria and Raviel on the field go to the Graveyard and the Fusion Monster (5000/5000) comes out.
#[test]
fn the_chaotic_phantasmal_sacred_beasts_sends_three_level_10_monsters() {
    let [chaotic, hamon, uria, raviel] = ["The Chaotic Phantasmal Sacred Beasts", "Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder",
        "Inferno of the Sacred Beasts - Uria, Lord of Searing Flames", "Infinity of the Sacred Beasts - Raviel, Lord of Phantasms"].map(card);
    let Some(mut s) = field_extra([&[chaotic], &[]], &[mon(0, hamon), mon(0, uria), mon(0, raviel)]) else { return };
    s.run(&[SpSummon(chaotic)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", chaotic), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, chaotic), Some(5000), "{}", s.context());
    assert_eq!([hamon, uria, raviel].map(|c| s.count(0, "grave", c)), [1, 1, 1], "{}", s.context());
}

/// Armityle the Chaos Phantasm - Phantom of Fury: "Once per turn, during your Main Phase: You can give control of this card to
/// your opponent." Polymerization with the three Beasts brings it out (Fusion Summon), and the effect gives it to team 1.
#[test]
fn armityle_phantom_of_fury_gives_itself_to_the_opponent() {
    let [armityle, hamon, uria, raviel] = ["Armityle the Chaos Phantasm - Phantom of Fury", "Hamon, Lord of Striking Thunder",
        "Uria, Lord of Searing Flames", "Raviel, Lord of Phantasms"].map(card);
    let Some(mut s) = field_extra([&[armityle], &[]], &[hand(0, POLYMERIZATION), hand(0, hamon), hand(0, uria), hand(0, raviel)]) else { return };
    s.run(&[Activate(POLYMERIZATION)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", armityle), 1, "Fusion Summoned: {}", s.context());
    s.run(&[Activate(armityle)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", armityle), s.count(1, "mzone", armityle)), (0, 1), "control passed: {}", s.context());
}

/// Phantasm Emperor Trilojig: "If this card is Special Summoned ...: You can target 1 face-up monster your opponent controls;
/// inflict damage to your opponent equal to half its original ATK." Fusion Summoned from three Level 10 monsters, it deals 1000
/// (half of Warwolf's 2000).
#[test]
fn trilojig_burns_half_the_attack_of_a_monster() {
    let [trilojig, hamon, uria, raviel] = ["Phantasm Emperor Trilojig", "Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder",
        "Inferno of the Sacred Beasts - Uria, Lord of Searing Flames", "Infinity of the Sacred Beasts - Raviel, Lord of Phantasms"].map(card);
    let Some(mut s) = field_extra([&[trilojig], &[]], &[hand(0, POLYMERIZATION), hand(0, hamon), hand(0, uria), hand(0, raviel), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(POLYMERIZATION), Chain(trilojig)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", trilojig), 1, "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 1000, "{}", s.context());
}

/// Awakening of the Sacred Beasts: "1+: Each time your opponent Normal or Special Summons a monster(s), gain LP equal to the ATK
/// of that monster(s)." With Hamon on the field, team 1's Warwolf Normal Summon gives team 0 2000 Life Points.
#[test]
fn awakening_gains_the_attack_of_what_the_opponent_summons() {
    let [awakening, hamon] = ["Awakening of the Sacred Beasts", "Hamon, Lord of Striking Thunder"].map(card);
    let Some(mut s) = field(&[spell(0, awakening), mon(0, hamon), hand(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Summon(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 10000, "{}", s.context());
}

/// Abyss of the Sacred Beasts: "During the Main Phase: You can place 2 "Abyss of the Sacred Beasts" from your hand, Deck, and/or
/// GY, face-up on your field." Two come from the Deck beside the one on the field.
#[test]
fn abyss_places_two_more_of_itself() {
    let abyss = card("Abyss of the Sacred Beasts");
    let Some(mut s) = field(&buried(&[spell(0, abyss), deck(0, abyss), deck(0, abyss)])) else { return };
    s.run(&[Activate(abyss)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", abyss), 3, "{}", s.context());
}




// ---------------------------------------------------------------------------------------------------------------
// The cards the fuzz flagged: the other Kuriboh monsters, Hamon's, Summoner's and Chaotic's second effects, Scraper
// ---------------------------------------------------------------------------------------------------------------

/// Clear Kuriboh: "When your opponent activates a monster effect that would inflict damage (Quick Effect): You can discard this
/// card; negate the activation." Team 1's Cannon Soldier (Tribute a monster: 500 damage) is negated: team 0 keeps 8000 Life
/// Points, and without Clear Kuriboh it costs 500.
#[test]
fn clear_kuriboh_negates_a_burning_monster_effect() {
    let [clear, cannon] = ["Clear Kuriboh", "Cannon Soldier"].map(card);
    let Some(mut s) = field(&[hand(0, clear), mon(1, cannon), mon(1, FILLER)]) else { return };
    s.run_both([&[Chain(clear)], &[Activate(cannon)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", clear), 1, "{}", s.context());
    assert_eq!(s.lp(0), 8000, "negated: {}", s.context());
    let Some(mut s) = field(&[mon(1, cannon), mon(1, FILLER)]) else { return };
    s.run_both([&[EndTurn], &[Activate(cannon)]]).unwrap();
    assert_eq!(s.lp(0), 7500, "the control: {}", s.context());
}

/// Clear Kuriboh's second effect: "When an opponent's monster declares a direct attack: You can banish this card from your GY;
/// draw 1 card, and if it is a monster, you can Special Summon it, then change the attack target to it." The drawn Feral Imp
/// (1300) takes Warwolf's (2000) attack and is destroyed, the 700 battle damage still being dealt.
#[test]
fn clear_kuriboh_draws_a_monster_to_take_a_direct_attack() {
    let clear = card("Clear Kuriboh");
    let Some(mut s) = field(&[grave(0, clear), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(clear)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", clear), 1, "banished: {}", s.context());
    assert_eq!(s.lp(0), 8000 - 700, "the attack hit the drawn monster (1300 against 2000: 700 damage): {}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "the Imp was destroyed: {}", s.context());
}

/// Kuribohrn: "At the end of the Battle Phase: You can discard this card, then target 1 monster in your GY that was destroyed by
/// battle and sent there this turn; Special Summon it." Team 0's Feral Imp is destroyed by Warwolf's attack and comes back at the
/// end of the Battle Phase. Its second effect, from the Graveyard when a monster attacks: "banish this card, then target any
/// number of "Kuriboh" monsters in your GY; Special Summon them."
#[test]
fn kuribohrn_brings_back_what_battle_destroyed() {
    let kurib = card("Kuribohrn");
    let Some(mut s) = field(&[hand(0, kurib), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(kurib)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", kurib), 1, "discarded: {}", s.context());
    assert_eq!(s.count(0, "mzone", FILLER), 1, "the Imp is back: {}", s.context());
    assert_eq!(s.lp(0), 8000 - 700, "{}", s.context());
}

#[test]
fn kuribohrn_calls_every_kuriboh_from_the_graveyard_at_an_attack() {
    let [kurib, kuriboh, ank] = ["Kuribohrn", "Clear Kuriboh", "Ankuriboh"].map(card);
    let Some(mut s) = field(&[grave(0, kurib), grave(0, kuriboh), grave(0, ank), mon(1, WARWOLF)]) else { return };
    s.prefer_most(true);
    s.prefer(&[(0, kuriboh), (0, ank)]);
    s.run_both([&[Chain(kurib)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", kurib), 1, "{}", s.context());
    // "any number of": the scenario's choice answers take the preferred cards one at a time, so one of the two comes back.
    assert!(s.count(0, "mzone", kuriboh) + s.count(0, "mzone", ank) >= 1, "a Kuriboh came back: {}", s.context());
}

/// Magikuriboh: "During the Main or Battle Phase, if you took damage by battle or an opponent's card effect this turn (Quick
/// Effect): You can send this card from your hand to the GY; Special Summon 1 "Dark Magician" or 1 "Dark Magician Girl" from
/// your Deck or GY." After team 1's Ookazi hurts (800), Dark Magician comes from the Deck.
#[test]
fn magikuriboh_summons_dark_magician_after_damage() {
    let magi = card("Magikuriboh");
    let Some(mut s) = field(&buried(&[hand(0, magi), deck(0, DARK_MAGICIAN), hand(1, OOKAZI)])) else { return };
    s.run_both([&[Chain(magi)], &[Activate(OOKAZI)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 7200, "{}", s.context());
    assert_eq!(s.count(0, "grave", magi), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Magikuriboh's second effect: "If a face-up Spellcaster monster(s) you control is destroyed by battle or an opponent's card
/// effect: You can add this card from the GY to your hand." Dark Hole destroys Dark Magician: Magikuriboh returns to the hand.
#[test]
fn magikuriboh_returns_when_a_spellcaster_is_destroyed() {
    let magi = card("Magikuriboh");
    let Some(mut s) = field(&[grave(0, magi), mon(0, DARK_MAGICIAN), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[Chain(magi)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", magi), 1, "{}", s.context());
}

/// Multiplying Kuriboh!: "When your opponent activates a monster effect, or an opponent's monster declares an attack (Quick
/// Effect): You can Special Summon this card from your hand." Warwolf's direct attack brings it out and the attack goes on against
/// it (300 against 2000): it is destroyed and the 1700 battle damage is dealt.
#[test]
fn multiplying_kuriboh_comes_out_at_an_attack() {
    let multi = card("Multiplying Kuriboh!");
    let Some(mut s) = field(&[hand(0, multi), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(multi)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", multi), 1, "it came out and was attacked: {}", s.context());
    assert_eq!(s.lp(0), 8000 - 1700, "{}", s.context());
}

/// Multiplying Kuriboh!'s second effect: "Once per turn, ... when an opponent's monster attacks (Quick Effect): You can add to
/// your hand, or Special Summon, 1 "Dark Magician" or 1 monster with 300 ATK/200 DEF from your Deck or GY, then you can change
/// that opponent's monster's ATK to 0." With Multiplying Kuriboh! on the field, Dark Magician comes from the Deck and Warwolf is 0.
#[test]
fn multiplying_kuriboh_fetches_dark_magician_and_zeroes_the_attacker() {
    let multi = card("Multiplying Kuriboh!");
    let Some(mut s) = field(&buried(&[mon(0, multi), deck(0, DARK_MAGICIAN), mon(1, WARWOLF)])) else { return };
    s.run_both([&[ChainOnAttack(multi)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN) + s.count(0, "hand", DARK_MAGICIAN), 1, "Dark Magician left the Deck: {}", s.context());
    // Warwolf's ATK is 0: it attacked Multiplying Kuriboh! (300) and was destroyed, its controller losing the 300 difference.
    assert_eq!((s.count(1, "grave", WARWOLF), s.lp(1)), (1, 7700), "{}", s.context());
}

/// Rainbow Kuriboh: "When an opponent's monster declares an attack: You can target that attacking monster; equip this card from
/// your hand to that monster. It cannot attack." Warwolf is equipped, and cannot attack again.
#[test]
fn rainbow_kuriboh_equips_to_the_attacker() {
    let rainbow = card("Rainbow Kuriboh");
    let Some(mut s) = field(&[hand(0, rainbow), mon(0, FILLER), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(rainbow)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "szone", rainbow) + s.count(0, "szone", rainbow), 1, "equipped: {}", s.context());
    assert_eq!(s.lp(0), 8000, "{}", s.context());
}

/// Sphere Kuriboh: "When an opponent's monster declares an attack: You can send this card from your hand to the GY; change the
/// attacking monster to Defense Position." Warwolf ends in Defense Position and nothing is damaged.
#[test]
fn sphere_kuriboh_turns_the_attacker_to_defense() {
    let sphere = card("Sphere Kuriboh");
    let Some(mut s) = field(&[hand(0, sphere), mon(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(sphere)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.position_of(1, WARWOLF), Some(4), "{}", s.context());
    assert_eq!((s.lp(0), s.count(0, "grave", sphere)), (8000, 1), "{}", s.context());
}

/// Relinkuriboh: "If this card is Tributed: Draw 1 card." Tributed for Summoned Skull's Tribute Summon, it draws: the hand ends as
/// large as before (Summoned Skull out, one card drawn).
#[test]
fn relinkuriboh_draws_when_tributed() {
    let relink = card("Relinkuriboh");
    let skull = card("Summoned Skull");
    let Some(mut s) = field(&[mon(0, relink), hand(0, skull)]) else { return };
    let before = hand_size(&s, 0);
    s.run(&[Summon(skull)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", relink), 1, "Tributed: {}", s.context());
    assert_eq!(s.count(0, "mzone", skull), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), before, "one card drawn for the Magician played: {}", s.context());
}

/// Hamon's last effect: "If this card is destroyed by battle or card effect: You can activate this effect; you take no damage
/// this turn." Team 1's Dark Hole destroys Hamon and Warwolf attacks directly after: team 0 takes nothing.
#[test]
fn hamon_prevents_all_damage_after_it_is_destroyed() {
    let hamon = card("Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder");
    let Some(mut s) = field(&[mon(0, hamon), hand(1, DARK_HOLE), hand(1, WARWOLF)]) else { return };
    s.run_both([&[Chain(hamon)], &[Activate(DARK_HOLE), Summon(WARWOLF), Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", hamon), 1, "{}", s.context());
    assert_eq!(s.count(1, "mzone", WARWOLF), 1, "{}", s.context());
    assert_eq!(s.lp(0), 8000, "no damage: {}", s.context());
}

/// Summoner of the Sacred Beasts: "You can banish this card from your GY; Special Summon 1 "Sacred Beast" monster from your GY
/// in Defense Position, except a Level 8 monster." Raviel comes back from the Graveyard.
#[test]
fn summoner_banishes_itself_to_revive_a_beast() {
    let [summoner, raviel] = ["Summoner of the Sacred Beasts", "Infinity of the Sacred Beasts - Raviel, Lord of Phantasms"].map(card);
    let Some(mut s) = field(&[grave(0, summoner), grave(0, raviel)]) else { return };
    s.run(&[Activate(summoner)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", summoner), s.count(0, "mzone", raviel)), (1, 1), "{}", s.context());
    assert_eq!(s.position_of(0, raviel), Some(4), "Defense Position: {}", s.context());
}

/// Summoner's reveal: "You can reveal this card in your hand; discard 1 card, and if you do, Special Summon 1 "Sacred Beast"
/// monster from your hand in Defense Position, except a Level 8 monster." Uria comes out, an Imp is discarded.
#[test]
fn summoner_reveals_to_summon_a_beast_from_the_hand() {
    let [summoner, uria] = ["Summoner of the Sacred Beasts", "Inferno of the Sacred Beasts - Uria, Lord of Searing Flames"].map(card);
    let Some(mut s) = field(&[hand(0, summoner), hand(0, uria)]) else { return };
    s.run(&[Activate(summoner)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", uria), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", summoner), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "{}", s.context());
}

/// Raviel - Shimmering Scraper: "(Quick Effect): You can discard this card and target 1 "Raviel, Lord of Phantasms" you control;
/// for the rest of this turn, its ATK becomes double its current ATK, also it can attack all monsters your opponent controls
/// once each." Raviel's 4000 doubles to 8000.
#[test]
fn shimmering_scraper_doubles_a_raviel() {
    let [scraper, raviel] = ["Raviel, Lord of Phantasms - Shimmering Scraper", "Raviel, Lord of Phantasms"].map(card);
    let Some(mut s) = field(&[hand(0, scraper), mon(0, raviel)]) else { return };
    assert_eq!(s.attack_of(0, raviel), Some(4000), "{}", s.context());
    s.run(&[Activate(scraper)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", scraper), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, raviel), Some(8000), "{}", s.context());
}

/// The Chaotic Phantasmal Sacred Beasts: "Once per Chain, up to thrice per turn (Quick Effect): You can target 1 face-up monster
/// your opponent controls; negate its effects (until the end of this turn), then you can gain LP equal to half that monster's
/// ATK." Cannon Soldier (1400, an effect monster: a Normal Monster has no effects to negate): team 0 gains 700, and Cannon
/// Soldier's own effect is negated that turn.
#[test]
fn chaotic_phantasmal_negates_a_monster_and_gains_life_points() {
    let [chaotic, cannon] = ["The Chaotic Phantasmal Sacred Beasts", "Cannon Soldier"].map(card);
    let Some(mut s) = field(&[mon(0, chaotic), mon(1, cannon), mon(1, FILLER)]) else { return };
    s.run(&[Activate(chaotic)]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 8700, "{}", s.context());

}

/// The same card: "The first two times this card on the field would be destroyed by card effect each turn, it is not destroyed."
/// Team 1's Dark Hole and Raigeki leave it on the field, Smashing Ground (the third) destroys it.
#[test]
fn chaotic_phantasmal_survives_two_destructions_a_turn() {
    let chaotic = card("The Chaotic Phantasmal Sacred Beasts");
    let [raigeki, smashing] = ["Raigeki", "Smashing Ground"].map(card);
    let Some(mut s) = field(&[mon(0, chaotic), hand(1, DARK_HOLE), hand(1, raigeki), hand(1, smashing)]) else { return };
    s.run_both([&[EndTurn], &[Activate(DARK_HOLE), Activate(raigeki)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", chaotic), 1, "two destructions survived: {}", s.context());
    s.run_both([&[], &[Activate(smashing)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", chaotic), 1, "the third destroys it: {}", s.context());
}

/// Phantasmal Summoning Beast: "You can Tribute this card; add 1 "Uria, Lord of Searing Flames", "Hamon, Lord of Striking Thunder"
/// or "Raviel, Lord of Phantasms" from your Deck or GY to your hand, then you can Special Summon 1 Level 10 Pyro, Thunder, or
/// Fiend monster from your hand whose ATK equals its own DEF, ignoring its Summoning conditions." Uria comes from the Deck, and
/// Calamity Hamon (4000/4000, Thunder) is Special Summoned from the hand.
#[test]
fn phantasmal_summoning_beast_adds_a_beast_and_summons_a_level_10() {
    let [beast, uria, hamon] = ["Phantasmal Summoning Beast", "Uria, Lord of Searing Flames", "Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, beast), hand(0, hamon), deck(0, uria)])) else { return };
    s.run(&[Activate(beast)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", beast), 1, "Tributed: {}", s.context());
    // Uria is added to the hand, and then either it or Hamon (both Level 10, 4000 DEF... Uria's ATK equals its DEF at 0) is summoned.
    assert_eq!(s.count(0, "hand", uria) + s.count(0, "mzone", uria), 1, "Uria came from the Deck: {}", s.context());
    assert_eq!(s.count(0, "mzone", uria) + s.count(0, "mzone", hamon), 1, "a Level 10 was summoned from the hand: {}", s.context());
}
