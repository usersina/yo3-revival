//! DM/GX/5D's archetype batch 10 (rows 6652-6683 of engine/added/cards.tsv): the printed cards of the Monarchs (Tribute
//! Summon support), Karakuri and Jinzo. They are printed cards, so every duel plays with the anime versions off
//! (`Scenario::start_field`). Each effect goes through the real core with both seats' client models checked after every step
//! (`duelcheck::scenario`).
//! Covered: the signature cards (Eidos the Underworld Monarch, The Prime Monarch, Thestalos the Shadowfire Monarch, Karakuri
//! Super Shogun mdl 00N "Bureibu", Karakuri Ninja mdl 7749 "Nanashick", Jinzo - Jector, Jinzo the Machine Menace) and the seeded
//! 30% of the rest (Escalation, Erupt, Revolt, Domain, Pantheism, Masterplan, Return of the Monarchs, Runaway Karakuri, Bonze),
//! and the cards the fuzz flagged (Restoration, Awaken, Karakuri Barrel and Cash Shed, Super Shogun, Nanashick, Jector).
//! Quirks the tests work around: a Set Trap can't be activated the turn it was Set (spawned ones too), The Monarchs Erupt sends
//! itself to the Graveyard in an End Phase with no Tribute Summoned monster, and Mobius's own trigger destroys Spells/Traps,
//! so Summoned Skull (Level 6, no effect) is the Tribute Summoned monster where the Monarch's trigger would get in the way.
//! Jinzo the Machine Menace's swap finds only cards named "Jinzo" (Jinzo - Jector in the Graveyard counts; a Menace in the
//! hand does not): the card's own script.
//! No batch-10 card makes a Token; the scripts carry no Xyz/Link/Pendulum line. For `infinite_lp.rs` (the coordinator's): Thestalos
//! the Shadowfire Monarch inflicts damage (1000, and 200 x a Level).
//! Not coverable: nothing a card says needs a mechanic the game never had.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const DARK_MAGICIAN: u16 = 4041; // Level 7 Spellcaster, 2500/2100, vanilla

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn up(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }

/// A duel with team 0's Main Deck `deck` (padded with Feral Imps to 40), team 1's 40 Feral Imps, and the Extra Decks given.
fn duel_with(seed: u64, deck: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let main: Vec<u16> = deck.iter().copied().chain(std::iter::repeat(FILLER)).take(40).collect();
    let decks = [(&main[..], extra[0]), (&[FILLER; 40][..], extra[1])];
    Some(Scenario::start_field(&dir, seed, 8000, decks, spawns).unwrap())
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel_with(7, &[], [&[], &[]], spawns) }

fn keep_hands(s: &mut Scenario) { s.prefer(&[(0, FILLER), (1, FILLER)]); }

fn hand_size(s: &Scenario, team: usize) -> usize { s.state()[team]["hand"].as_array().map_or(0, Vec::len) }
fn removed(s: &Scenario, team: usize) -> usize { s.state()[team]["removed"].as_array().map_or(0, Vec::len) }

// ---------------------------------------------------------------------------------------------------------------
// The Monarchs
// ---------------------------------------------------------------------------------------------------------------

/// Eidos the Underworld Monarch: "If this card is Normal or Special Summoned: You can add 1 "Monarch" Spell/Trap or 1 monster
/// with 2800 ATK/1000 DEF from your Deck or GY to your hand." Eidos (Level 6, no Tribute) Normal Summoned with March of the
/// Monarchs in the Deck: March is added to the hand.
#[test]
fn eidos_adds_a_monarch_spell_trap_when_summoned() {
    let [eidos, march] = ["Eidos the Underworld Monarch", "March of the Monarchs"].map(card);
    let Some(mut s) = duel_with(7, &[march], [&[], &[]], &[hand(0, eidos), mon(0, FILLER)]) else { return };
    assert_eq!(s.count(0, "hand", march), 0, "March starts in the Deck: {}", s.context());
    s.run(&[Summon(eidos), Chain(eidos)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", eidos), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", march), 1, "March of the Monarchs was added: {}", s.context());
}

/// Eidos: "If you Tribute Summon a monster with 2400 or more ATK and 1000 DEF, while this card is in your GY: You can add this
/// card to your hand or Special Summon it." With Eidos in the Graveyard, Tribute Summoning Mobius the Frost Monarch (2400/1000,
/// Level 6, one Tribute) offers it: Eidos leaves the Graveyard.
#[test]
fn eidos_returns_from_the_graveyard_after_a_monarch_tribute_summon() {
    let [eidos, mobius] = ["Eidos the Underworld Monarch", "Mobius the Frost Monarch"].map(card);
    let spawns = [grave(0, eidos), hand(0, mobius), mon(0, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    s.run(&[Summon(mobius), Chain(eidos)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", eidos), 0, "Eidos left the Graveyard: {}", s.context());
    assert_eq!(s.count(0, "hand", eidos) + s.count(0, "mzone", eidos), 1, "{}", s.context());
}

/// The Prime Monarch: "If this card is in your GY: You can banish 1 other "Monarch" Spell/Trap from your GY; Special Summon this
/// card in Defense Position as a Normal Monster (Fairy/LIGHT/Level 5/ATK 1000/DEF 2400)."
#[test]
fn the_prime_monarch_comes_back_from_the_graveyard_for_a_monarch_spell_trap() {
    let [prime, march] = ["The Prime Monarch", "March of the Monarchs"].map(card);
    let Some(mut s) = field(&[grave(0, prime), grave(0, march)]) else { return };
    s.run(&[Activate(prime)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", prime), 1, "{}", s.context());
    assert_eq!(s.position_of(0, prime), Some(4), "face-up Defense Position: {}", s.context());
    assert_eq!(s.count(0, "removed", march), 1, "March was the cost: {}", s.context());
    assert_eq!(s.level_of(0, prime), Some(5), "a Level 5 Normal Monster: {}", s.context());
    // Without another Monarch Spell/Trap in the Graveyard it cannot.
    let Some(mut s) = field(&[grave(0, prime)]) else { return };
    let err = s.run(&[Activate(prime)]).expect_err("no cost to pay");
    assert!(err.contains("never became possible"), "{err}");
}

/// The Prime Monarch: "Once per turn: You can target 2 "Monarch" Spells/Traps in your GY; shuffle them into the Deck, then draw
/// 1 card." The Trap is Set, activated the next turn and its effect used: the two Graveyard cards go back, one card is drawn.
#[test]
fn the_prime_monarch_shuffles_two_monarch_cards_back_and_draws() {
    let [prime, march, ret] = ["The Prime Monarch", "March of the Monarchs", "Return of the Monarchs"].map(card);
    let Some(mut s) = field(&[set(0, prime), grave(0, march), grave(0, ret)]) else { return };
    keep_hands(&mut s);
    let hand0 = hand_size(&s, 0);
    s.run_both([&[EndTurn, Activate(prime)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", march), s.count(0, "grave", ret)), (0, 0), "both went back to the Deck: {}", s.context());
    assert!(hand_size(&s, 0) > hand0, "a card was drawn: {}", s.context());
}

/// Thestalos the Shadowfire Monarch: "If this card is Tribute Summoned: You can banish 1 random card from your opponent's hand,
/// and if you do, inflict 1000 damage to your opponent." Two Tributes (Level 10), Dark Magician and Warwolf: team 1 loses a
/// card from its hand to the banishment and 1000 Life Points.
#[test]
fn thestalos_shadowfire_banishes_a_card_from_the_hand_and_burns() {
    let thestalos = card("Thestalos the Shadowfire Monarch");
    let spawns = [hand(0, thestalos), mon(0, DARK_MAGICIAN), mon(0, WARWOLF)];
    let Some(mut s) = field(&spawns) else { return };
    let opp_hand = hand_size(&s, 1);
    s.run(&[Summon(thestalos), Chain(thestalos)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", thestalos), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", DARK_MAGICIAN) + s.count(0, "grave", WARWOLF), 2, "the Tributes: {}", s.context());
    assert_eq!(hand_size(&s, 1), opp_hand - 1, "a random card left team 1's hand: {}", s.context());
    assert_eq!(removed(&s, 1), 1, "{}", s.context());
    assert_eq!(s.lp(1), 7000, "{}", s.context());
}

/// Escalation of the Monarchs: "Once per turn, during your opponent's Main Phase or your opponent's Battle Phase, you can:
/// Immediately after this effect resolves, Tribute Summon 1 monster." Team 0 activates it, and answers team 1's Normal Summon by Tribute Summoning
/// Summoned Skull (Level 6, one Tribute) from its hand on team 1's turn.
#[test]
fn escalation_tribute_summons_in_the_opponents_turn() {
    let [escalation, skull] = ["Escalation of the Monarchs", "Summoned Skull"].map(card);
    let spawns = [set(0, escalation), hand(0, skull), mon(0, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, skull), (1, FILLER)]);
    s.run_both([&[SetMonster(FILLER), EndTurn, Activate(escalation), SetMonster(FILLER), Chain(escalation)], &[EndTurn, Summon(FILLER)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", skull), 1, "Summoned Skull was Tribute Summoned in team 1's turn: {}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "its Tribute: {}", s.context());
}

/// The Monarchs Erupt: "Activate this card only if you have no cards in your Extra Deck and control a Tribute Summoned monster.
/// Negate the effects of all face-up monsters on the field, except Tribute Summoned monsters'." It can't be activated without a
/// Tribute Summoned monster.
#[test]
fn the_monarchs_erupt_needs_a_tribute_summoned_monster() {
    let [erupt, skull] = ["The Monarchs Erupt", "Summoned Skull"].map(card);
    let Some(mut s) = field(&[set(0, erupt), mon(0, FILLER)]) else { return };
    keep_hands(&mut s);
    let err = s.run_both([&[EndTurn, Activate(erupt)], &[EndTurn]]).expect_err("no Tribute Summoned monster");
    assert!(err.contains("never became possible"), "{err}");
    // With a Tribute Summoned monster it is played.
    let Some(mut s) = field(&[set(0, erupt), hand(0, skull), mon(0, FILLER)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[Summon(skull), EndTurn, Activate(erupt)], &[]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", erupt), 1, "the Continuous Trap is on the field: {}", s.context());
}

/// The Monarchs Revolt: "Discard 1 card; reveal 3 monsters from your Deck, with 2400 or more ATK and 1000 DEF, and/or 800
/// ATK/1000 DEF, your opponent chooses 1 for you to add to your hand, and you send the rest to the GY."
#[test]
fn the_monarchs_revolt_adds_one_of_three_revealed_monsters_and_sends_the_rest() {
    let [revolt, eidos, mobius, caius] =
        ["The Monarchs Revolt", "Eidos the Underworld Monarch", "Mobius the Frost Monarch", "Caius the Shadow Monarch"].map(card);
    let Some(mut s) = duel_with(7, &[eidos, mobius, caius], [&[], &[]], &[hand(0, revolt)]) else { return };
    keep_hands(&mut s);
    let monarchs = |s: &Scenario, place| [eidos, mobius, caius].iter().map(|&c| s.count(0, place, c)).sum::<usize>();
    s.run(&[Activate(revolt)]).unwrap();
    clean(&s);
    assert_eq!(monarchs(&s, "hand"), 1, "one was added: {}", s.context());
    assert_eq!(monarchs(&s, "grave"), 2, "the other two were sent to the Graveyard: {}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "the discard: {}", s.context());
}

/// Domain of the True Monarchs: "Once per turn: You can reduce the Level of 1 monster with 2800 ATK/1000 DEF in your hand by 2
/// until the end of this turn." Gaia Plate the Earth Giant (Level 8, 2800/1000) becomes Level 6 and can be Summoned with one Tribute (it takes two at Level 8).
#[test]
fn domain_of_the_true_monarchs_lowers_a_mega_monarch_by_two_levels() {
    let [domain, caius] = ["Domain of the True Monarchs", "Gaia Plate the Earth Giant"].map(card);
    let Some(mut s) = field(&[hand(0, domain), hand(0, caius), mon(0, FILLER)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(domain), Activate(domain), Summon(caius)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", caius), 1, "a Level 6 monster takes one Tribute: {}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "one Tribute: {}", s.context());
}

/// Pantheism of the Monarchs: "Send 1 "Monarch" Spell/Trap Card from your hand to the Graveyard; draw 2 cards."
#[test]
fn pantheism_of_the_monarchs_sends_a_monarch_card_and_draws_two() {
    let [pantheism, march] = ["Pantheism of the Monarchs", "March of the Monarchs"].map(card);
    let Some(mut s) = field(&[hand(0, pantheism), hand(0, march)]) else { return };
    keep_hands(&mut s);
    let hand0 = hand_size(&s, 0);
    s.run(&[Activate(pantheism)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", march), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), hand0 - 2 + 2, "two cards left the hand, two were drawn: {}", s.context());
}

/// The Monarchs Masterplan: "Send 1 "Monarch" Spell/Trap from your Deck to the GY, except "The Monarchs Masterplan"."
#[test]
fn the_monarchs_masterplan_sends_a_monarch_spell_trap_from_the_deck() {
    let [plan, march] = ["The Monarchs Masterplan", "March of the Monarchs"].map(card);
    let Some(mut s) = duel_with(7, &[march], [&[], &[]], &[hand(0, plan)]) else { return };
    s.run(&[Activate(plan)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", march), 1, "March went from the Deck to the Graveyard: {}", s.context());
    assert_eq!(s.count(0, "grave", plan), 1, "{}", s.context());
}

/// Return of the Monarchs: "When you Tribute Summon a monster: You can ... Add, from your Deck to your hand, 1 monster with 2400
/// ATK and 1000 DEF with a different name from that Tribute Summoned monster." Mobius Tribute Summoned with Caius in the Deck.
#[test]
fn return_of_the_monarchs_adds_a_different_monarch_after_a_tribute_summon() {
    let [ret, mobius, caius] = ["Return of the Monarchs", "Mobius the Frost Monarch", "Caius the Shadow Monarch"].map(card);
    let spawns = [up(0, ret), hand(0, mobius), mon(0, FILLER)];
    let Some(mut s) = duel_with(7, &[caius], [&[], &[]], &spawns) else { return };
    s.run(&[Summon(mobius), Chain(ret)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", caius), 1, "Caius was added: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The Karakuri
// ---------------------------------------------------------------------------------------------------------------

/// Karakuri Ninja mdl 7749 "Nanashick": "When this card is Normal Summoned, you can draw a number of cards equal to the number
/// of face-up Defense Position "Karakuri" monsters you control." Komachi (Defense Position) is on the field: one card is drawn.
#[test]
fn karakuri_nanashick_draws_for_each_karakuri_in_defense_position() {
    let [ninja, komachi] = ["Karakuri Ninja mdl 7749 \"Nanashick\"", "Karakuri Komachi mdl 224 \"Ninishi\""].map(card);
    let Some(mut s) = field(&[hand(0, ninja), mon(0, komachi), mon(0, FILLER)]) else { return };
    keep_hands(&mut s);
    let hand0 = hand_size(&s, 0);
    s.run(&[Reposition(komachi), Summon(ninja), Chain(ninja)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", ninja), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), hand0 - 1 + 1, "Nanashick left the hand and one card was drawn: {}", s.context());
}

/// Karakuri Bonze mdl 9763 "Kunamzan": "If this card is in your hand: You can target 1 "Karakuri" monster you control; change
/// its battle position, and if you do, Special Summon this card as a Tuner."
#[test]
fn karakuri_bonze_special_summons_itself_by_changing_a_karakuri_position() {
    let [bonze, komachi] = ["Karakuri Bonze mdl 9763 \"Kunamzan\"", "Karakuri Komachi mdl 224 \"Ninishi\""].map(card);
    let Some(mut s) = field(&[hand(0, bonze), mon(0, komachi)]) else { return };
    let before = s.position_of(0, komachi);
    s.run(&[Activate(bonze)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", bonze), 1, "Bonze was Special Summoned: {}", s.context());
    assert_ne!(s.position_of(0, komachi), before, "Komachi changed position: {}", s.context());
}

/// Karakuri Super Shogun mdl 00N "Bureibu": "If this card is Synchro Summoned: You can Special Summon 1 "Karakuri" monster from
/// your Deck." Karakuri Watchdog (Level 4 Tuner) and Nanashick (Level 5): Level 9; a Karakuri comes from the Deck.
#[test]
fn karakuri_super_shogun_calls_a_karakuri_from_the_deck_when_synchro_summoned() {
    let [shogun, watchdog, ninja, komachi] = [
        "Karakuri Super Shogun mdl 00N \"Bureibu\"",
        "Karakuri Watchdog mdl 313 \"Saizan\"",
        "Karakuri Ninja mdl 7749 \"Nanashick\"",
        "Karakuri Komachi mdl 224 \"Ninishi\"",
    ]
    .map(card);
    let Some(mut s) = duel_with(7, &[komachi], [&[shogun], &[]], &[mon(0, watchdog), mon(0, ninja)]) else { return };
    s.run(&[SpSummon(shogun), Chain(shogun)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", shogun), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", komachi), 1, "Komachi came from the Deck: {}", s.context());
}

/// Runaway Karakuri: "Select 1 face-up "Karakuri" monster on the field. Until the End Phase, it gains 1000 ATK but its effect(s)
/// is negated." Komachi (0 ATK) has 1000 until the End Phase.
#[test]
fn runaway_karakuri_gives_1000_attack_until_the_end_phase() {
    let [runaway, komachi] = ["Runaway Karakuri", "Karakuri Komachi mdl 224 \"Ninishi\""].map(card);
    let Some(mut s) = field(&[hand(0, runaway), mon(0, komachi)]) else { return };
    assert_eq!(s.attack_of(0, komachi), Some(0), "{}", s.context());
    s.run(&[Activate(runaway)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, komachi), Some(1000), "{}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    assert_eq!(s.attack_of(0, komachi), Some(0), "until the End Phase: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Jinzo
// ---------------------------------------------------------------------------------------------------------------

/// Jinzo the Machine Menace: "If a Trap is face-up on the field or in either GY: You can Special Summon this card from your
/// hand, and if you do, it becomes Level 6 until the end of this turn."
#[test]
fn jinzo_the_machine_menace_comes_from_the_hand_while_a_trap_is_face_up() {
    let menace = card("Jinzo the Machine Menace");
    let raigeki_break = 5544; // a Trap
    let Some(mut s) = field(&[hand(0, menace), grave(1, raigeki_break)]) else { return };
    s.run(&[Activate(menace)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", menace), 1, "{}", s.context());
    assert_eq!(s.level_of(0, menace), Some(6), "Level 6 until the end of the turn: {}", s.context());
    // No Trap in a Graveyard or face-up: it cannot.
    let Some(mut s) = field(&[hand(0, menace)]) else { return };
    let err = s.run(&[Activate(menace)]).expect_err("no Trap");
    assert!(err.contains("never became possible"), "{err}");
}

/// Jinzo - Jector: "You can Tribute this card; add 1 "Jinzo" monster from your Deck to your hand, except "Jinzo - Jector"."
#[test]
fn jinzo_jector_tributes_itself_to_add_a_jinzo() {
    let [jector, menace] = ["Jinzo - Jector", "Jinzo the Machine Menace"].map(card);
    let Some(mut s) = duel_with(7, &[menace], [&[], &[]], &[mon(0, jector)]) else { return };
    s.run(&[Activate(jector)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", jector), 1, "Jector was Tributed: {}", s.context());
    assert_eq!(s.count(0, "hand", menace), 1, "Jinzo the Machine Menace was added: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The cards the per-card fuzz flagged: effects it never activated (a board the self-play never builds)
// ---------------------------------------------------------------------------------------------------------------

/// Restoration of the Monarchs: "Activate this card by targeting 1 monster in your GY with 2400 ATK/1000 DEF, or 2800 ATK/1000
/// DEF; Special Summon it in Defense Position, but negate its effects, also equip it with this card. When this card leaves the
/// field, destroy that monster." Mobius comes back in Defense Position, equipped.
#[test]
fn restoration_of_the_monarchs_revives_a_monarch_in_defense_and_equips_it() {
    let [restoration, mobius] = ["Restoration of the Monarchs", "Mobius the Frost Monarch"].map(card);
    let Some(mut s) = field(&[hand(0, restoration), grave(0, mobius)]) else { return };
    s.run(&[Activate(restoration)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", mobius), 1, "{}", s.context());
    assert_eq!(s.position_of(0, mobius), Some(4), "Defense Position: {}", s.context());
    assert_eq!(s.count(0, "szone", restoration), 1, "the Equip Spell stays on the field: {}", s.context());
}

/// The Monarchs Awaken: "If you have no cards in your Extra Deck: Target 1 face-up Tribute Summoned monster you control; its
/// effects are negated, also it is unaffected by the effects of cards other than this card." Team 0 Tribute Summons Summoned
/// Skull, Awaken (Set from the start) targets it the next turn, and team 1's Dark Hole then destroys nothing of Skull's.
#[test]
fn the_monarchs_awaken_makes_a_tribute_summoned_monster_unaffected() {
    let [awaken, skull, dark_hole] = ["The Monarchs Awaken", "Summoned Skull", "Dark Hole"].map(card);
    let spawns = [set(0, awaken), hand(0, skull), mon(0, FILLER), hand(1, dark_hole), mon(1, WARWOLF)];
    let Some(mut s) = field(&spawns) else { return };
    keep_hands(&mut s);
    s.run_both([&[Summon(skull), EndTurn, Activate(awaken)], &[EndTurn, Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", awaken), 1, "the Trap resolved: {}", s.context());
    assert_eq!(s.count(0, "mzone", skull), 1, "Skull is unaffected by Dark Hole: {}", s.context());
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "while team 1's own monster is destroyed: {}", s.context());
}

/// Karakuri Barrel mdl 96 "Shinkuro": "When this face-up Attack Position card is selected as an attack target, change it to
/// Defense Position. Once per turn, this card cannot be destroyed by battle." Warwolf (2000) attacks the Barrel (400/400): it
/// becomes Defense Position and survives, and nobody loses Life Points.
#[test]
fn karakuri_barrel_turns_to_defense_and_survives_the_battle() {
    let barrel = card("Karakuri Barrel mdl 96 \"Shinkuro\"");
    let Some(mut s) = field(&[mon(0, barrel), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", barrel), 1, "the Barrel was not destroyed by battle: {}", s.context());
    assert_eq!(s.position_of(0, barrel), Some(4), "face-up Defense Position: {}", s.context());
    assert_eq!(s.lp(0), 8000, "{}", s.context());
}

/// Karakuri Cash Shed: "Activate only if you control a "Karakuri" monster in face-up Defense Position. Negate the activation of
/// an opponent's Spell/Trap Card and destroy it." Komachi in Defense Position, team 1 plays Dark Hole: negated and destroyed,
/// Warwolf stays. With Komachi in Attack Position the Counter Trap cannot be activated.
#[test]
fn karakuri_cash_shed_negates_a_spell_while_a_karakuri_is_in_defense() {
    let [shed, komachi, dark_hole] = ["Karakuri Cash Shed", "Karakuri Komachi mdl 224 \"Ninishi\"", "Dark Hole"].map(card);
    let spawns = [set(0, shed), Spawn { team: 0, place: MonsterDefense, cid: komachi }, mon(0, WARWOLF), hand(1, dark_hole)];
    let Some(mut s) = field(&spawns) else { return };
    keep_hands(&mut s);
    s.run_both([&[Chain(shed)], &[Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", dark_hole), 1, "Dark Hole was negated and destroyed: {}", s.context());
    assert_eq!((s.count(0, "mzone", komachi), s.count(0, "mzone", WARWOLF)), (1, 1), "nothing else was destroyed: {}", s.context());
    assert_eq!(s.count(0, "grave", shed), 1, "{}", s.context());
    // Komachi in Attack Position: not offered.
    let spawns = [set(0, shed), mon(0, komachi), mon(0, WARWOLF), hand(1, dark_hole)];
    let Some(mut s) = field(&spawns) else { return };
    keep_hands(&mut s);
    let err = s.run_both([&[Chain(shed)], &[Activate(dark_hole)]]).expect_err("no Karakuri in Defense Position");
    assert!(err.contains("never became possible"), "{err}");
}

/// Jinzo - Jector: "...then reveal all Set cards in your opponent's Spell & Trap Zones, and if there are Traps among them, you
/// can Special Summon "Jinzo" monsters from your hand, up to the number of Traps revealed." Team 1 has one Set Trap: of the two
/// Jinzo the Machine Menace in hand (one spawned, one added from the Deck) one is Special Summoned.
#[test]
fn jinzo_jector_summons_a_jinzo_for_each_revealed_trap() {
    let [jector, menace] = ["Jinzo - Jector", "Jinzo the Machine Menace"].map(card);
    let raigeki_break = 5544;
    let spawns = [mon(0, jector), hand(0, menace), set(1, raigeki_break)];
    let Some(mut s) = duel_with(7, &[menace], [&[], &[]], &spawns) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(jector)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", jector), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", menace), 1, "one Jinzo was Special Summoned for the one Trap: {}", s.context());
    assert_eq!(s.count(0, "hand", menace), 1, "and one is left in the hand: {}", s.context());
}

/// Jinzo the Machine Menace: "During the Main Phase (Quick Effect): You can Tribute this card; Special Summon 1 "Jinzo" from
/// your hand or GY, then you can destroy all Traps your opponent controls." Menace on the field, Jinzo - Jector in the Graveyard
/// (whose name is "Jinzo" there) and team 1's Set Trap: Jector takes its place and the Trap is destroyed.
#[test]
fn jinzo_the_machine_menace_swaps_itself_and_destroys_the_opponents_traps() {
    let [menace, jector] = ["Jinzo the Machine Menace", "Jinzo - Jector"].map(card);
    let raigeki_break = 5544;
    let Some(mut s) = field(&[mon(0, menace), grave(0, jector), set(1, raigeki_break)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(menace)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", jector), s.count(0, "grave", menace)), (1, 1), "Jector took the Tributed Menace's place: {}", s.context());
    assert_eq!(s.count(1, "grave", raigeki_break), 1, "the Trap was destroyed: {}", s.context());
}
