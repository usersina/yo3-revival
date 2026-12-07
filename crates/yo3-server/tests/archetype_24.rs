//! Batch 24 (rows 7073-7104): the Simorgh, Alien Stealthbuster and I.A.S., the Machine Angels (Cyber Angel support), Chaos
//! Allure Queen and the Six Samurai: the newer printed cards of the DM/GX/5D's archetypes. Covered: every card the fuzz
//! flagged except the ones listed below, the signature cards (the Simorgh birds, Lord of the Storm, Simorgh of Darkness) and
//! the seeded 30% sample (Genba, Hatsume, Legendary Secret of the Six Samurai, Magnificent and Merciful Machine Angel). Each
//! test checks what the card's text does. No override was needed.
//!
//! The game has few Six Samurai: "The Six Samurai - Irou" and this batch's own cards, so those stand in for the others.
//! A test that sets `prefer` after `keep_hands` must list the Feral Imps again: `prefer` replaces the list.
//!
//! Not covered: Legendary Lord Six Samurai - Kizan's Graveyard Summon (a Synchro Monster placed in the Graveyard was never
//! Synchro Summoned, so the core refuses the revival) and its "Six Strike" destruction (no "Six Strike" card in the game),
//! Enishi and Shi En (Synchro), Secret Six Samurai - Doji and Fuma, Anarchist Monk and Tactical Trainer, Machine Angel
//! Absolute Ritual (the Ritual Summon), the Graveyard effects of Simorgh Onslaught and Repulsion, Simorgh Sky Battle's
//! protection and Elborz's Tribute reduction.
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
fn bird(name: &str) -> u16 { card(&format!("Simorgh, Bird of {name}")) }

/// A Simorgh bird in the Graveyard, "If this card is in your GY and your opponent controls no cards in their Spell & Trap
/// Zone: You can Special Summon this card in Defense Position, but banish it when it leaves the field".
fn revives_from_the_graveyard(name: &str) {
    let bird = bird(name);
    let Some(mut s) = field(&[grave(0, bird)]) else { return };
    s.run(&[Activate(bird)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", bird), s.position_of(0, bird)), (1, Some(4)), "Defense Position: {}", s.context());
}

/// Simorgh, Bird of Beginning: "If this card is in your GY and your opponent controls no cards in their Spell & Trap Zone:
/// You can Special Summon this card in Defense Position, but banish it when it leaves the field."
#[test]
fn simorgh_bird_of_beginning_returns_from_the_graveyard() { revives_from_the_graveyard("Beginning"); }

/// Simorgh, Bird of Bringing, Calamity and Protection: the same revival from the Graveyard.
#[test]
fn the_other_simorgh_birds_return_from_the_graveyard_too() {
    for name in ["Bringing", "Calamity", "Protection"] {
        revives_from_the_graveyard(name);
    }
}

/// Simorgh, Bird of Beginning: "When this card is Normal Summoned: You can activate this effect; during your Main Phase this
/// turn, you can Normal Summon 1 "Simorgh" monster in addition to your Normal Summon/Set." Bringing (Level 2) is Summoned
/// as the second Normal Summon.
#[test]
fn simorgh_bird_of_beginning_grants_an_extra_normal_summon() {
    let [beginning, bringing] = [bird("Beginning"), bird("Bringing")];
    let Some(mut s) = field(&[hand(0, beginning), hand(0, bringing)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(beginning), Chain(beginning), Summon(bringing)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", beginning), s.count(0, "mzone", bringing)), (1, 1), "{}", s.context());
}

/// Simorgh, Bird of Bringing: "When this card is Normal Summoned: You can add 1 "Simorgh" card from your Deck to your hand,
/// except "Simorgh, Bird of Bringing"." Calamity comes from the Deck.
#[test]
fn simorgh_bird_of_bringing_adds_a_simorgh_card() {
    let [bringing, calamity] = [bird("Bringing"), bird("Calamity")];
    let Some(mut s) = duel(&[calamity], [&[], &[]], &[hand(0, bringing)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(bringing), Chain(bringing)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", calamity), 1, "{}", s.context());
}

/// Simorgh, Bird of Calamity: "When this card is Normal Summoned: You can send 1 "Simorgh" card from your Deck to the GY,
/// except "Simorgh, Bird of Calamity"." Protection goes to the Graveyard.
#[test]
fn simorgh_bird_of_calamity_sends_a_simorgh_card_to_the_graveyard() {
    let [calamity, protection] = [bird("Calamity"), bird("Protection")];
    let Some(mut s) = duel(&[protection], [&[], &[]], &[hand(0, calamity)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(calamity), Chain(calamity)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", protection), 1, "{}", s.context());
}

/// Simorgh, Bird of Protection: "When this card is Normal Summoned: You can target 1 card in your opponent's Spell & Trap
/// Zone; return it to the hand." Their Set Dark Hole returns.
#[test]
fn simorgh_bird_of_protection_returns_a_spell_or_trap() {
    let protection = bird("Protection");
    let Some(mut s) = field(&[hand(0, protection), set(1, DARK_HOLE)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(protection), Chain(protection)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "hand", DARK_HOLE), 1, "{}", s.context());
}

/// Simorgh, Bird of Perfection: "While face-up on the field, this card is also WIND-Attribute ... If this card is Normal
/// Summoned: You can send 1 "Simorgh" monster from your Deck to the GY; add 1 "Simorgh" Spell/Trap from your Deck to your
/// hand." Calamity goes to the Graveyard and Simorgh Onslaught comes to the hand.
#[test]
fn simorgh_bird_of_perfection_sends_a_simorgh_and_adds_a_simorgh_spell() {
    let [perfection, calamity, onslaught] = [bird("Perfection"), bird("Calamity"), card("Simorgh Onslaught")];
    let Some(mut s) = duel(&[calamity, onslaught], [&[], &[]], &[hand(0, perfection)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(perfection), Chain(perfection)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", calamity), s.count(0, "hand", onslaught)), (1, 1), "{}", s.context());
}

/// Simorgh Onslaught: "Discard 1 Winged Beast monster; add 2 "Simorgh" monsters with different Attributes from your Deck to
/// your hand." Bringing is discarded, and two of the three Simorgh in the Deck with different Attributes are added.
#[test]
fn simorgh_onslaught_adds_two_simorgh_monsters() {
    let onslaught = card("Simorgh Onslaught");
    let [bringing, calamity, protection, beginning] = [bird("Bringing"), bird("Calamity"), bird("Protection"), bird("Beginning")];
    let Some(mut s) = duel(&[calamity, protection, beginning], [&[], &[]], &[hand(0, onslaught), hand(0, bringing)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, bringing)]);
    s.run(&[Activate(onslaught)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", bringing), 1, "{}", s.context());
    let added = [calamity, protection, beginning].iter().map(|&c| s.count(0, "hand", c)).sum::<usize>();
    assert_eq!(added, 2, "{}", s.context());
}

/// Simorgh Repulsion: "Discard 1 Winged Beast monster; return all cards in your opponent's Spell & Trap Zones to the hand."
#[test]
fn simorgh_repulsion_returns_the_opponents_spells_and_traps() {
    let [repulsion, bringing] = [card("Simorgh Repulsion"), bird("Bringing")];
    let Some(mut s) = field(&[hand(0, repulsion), hand(0, bringing), set(1, DARK_HOLE), set(1, RAIGEKI_BREAK)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, bringing)]);
    s.run(&[Activate(repulsion)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "hand", DARK_HOLE), s.count(1, "hand", RAIGEKI_BREAK)), (1, 1), "{}", s.context());
}

/// Simorgh, Lord of the Storm: "When a Spell/Trap Card or effect is activated (Quick Effect): You can Tribute 1 WIND Winged
/// Beast monster, then target 1 card your opponent controls; shuffle it into the Deck." The opponent's Dark Hole is the
/// activation; Simorgh, Bird of Perfection (WIND on the field) is Tributed and Dark Magician goes into the Deck.
#[test]
fn simorgh_lord_of_the_storm_shuffles_a_card_into_the_deck() {
    let [lord, perfection] = [card("Simorgh, Lord of the Storm"), bird("Perfection")];
    let Some(mut s) = field(&[mon(0, lord), mon(0, perfection), mon(1, DARK_MAGICIAN), hand(1, DARK_HOLE)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, perfection), (1, DARK_MAGICIAN)]);
    s.run_both([&[EndTurn, Chain(lord)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", perfection), 1, "Tributed: {}", s.context());
    assert_eq!(s.count(1, "mzone", DARK_MAGICIAN) + s.count(1, "grave", DARK_MAGICIAN), 0, "shuffled into the Deck: {}", s.context());
}

/// Simorgh, Lord of the Storm: "When a Winged Beast monster you control is destroyed by battle while this card is in your GY:
/// You can add this card to your hand." Calamity is destroyed by Dark Magician.
#[test]
fn simorgh_lord_of_the_storm_returns_to_the_hand_after_a_winged_beast_dies() {
    let [lord, calamity] = [card("Simorgh, Lord of the Storm"), bird("Calamity")];
    let Some(mut s) = field(&[grave(0, lord), mon(0, calamity), mon(1, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Chain(lord)], &[Attack(DARK_MAGICIAN)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", lord), s.count(0, "grave", calamity)), (1, 1), "{}", s.context());
}

/// Elborz, the Sacred Lands of Simorgh: "All WIND Winged Beast monsters on the field gain 300 ATK/DEF." Simorgh, Bird of
/// Perfection (WIND on the field, 1800) is 2100.
#[test]
fn elborz_the_sacred_lands_of_simorgh_gives_wind_winged_beasts_300_attack() {
    let [elborz, perfection] = [card("Elborz, the Sacred Lands of Simorgh"), bird("Perfection")];
    let Some(s) = field(&[spell(0, elborz), mon(0, perfection)]) else { return };
    assert_eq!(s.attack_of(0, perfection), Some(2100), "{}", s.context());
}

/// Elborz: "If you control a WIND Winged Beast monster, you can: Immediately after this effect resolves, Normal Summon 1
/// Winged Beast monster." Perfection is on the field, Calamity is Normal Summoned (besides the turn's Normal Summon).
#[test]
fn elborz_the_sacred_lands_of_simorgh_summons_a_winged_beast_immediately() {
    let [elborz, perfection, calamity] = [card("Elborz, the Sacred Lands of Simorgh"), bird("Perfection"), bird("Calamity")];
    let Some(mut s) = field(&[spell(0, elborz), mon(0, perfection), hand(0, calamity), hand(0, FILLER)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(elborz)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", calamity), 1, "{}", s.context());
}

/// Simorgh Sky Battle: "You can send to the GY, this card and 2 "Simorgh" monsters you control with different original
/// Attributes whose original Levels are 7 or higher; return as many cards on the field to the hand as possible, and if you do,
/// take 500 damage for each card returned to the hand, then inflict damage to your opponent equal to the damage you took."
/// Lord of the Storm and Simorgh of Darkness leave with the Trap; the three cards left on the field (those two and the
/// opponent's Dark Magician are sent, so only the opponent's card and any other returns) cost 500 each.
#[test]
fn simorgh_sky_battle_returns_cards_and_deals_the_damage_back() {
    let [sky, lord, darkness] = [card("Simorgh Sky Battle"), card("Simorgh, Lord of the Storm"), card("Simorgh of Darkness")];
    let Some(mut s) = field(&[set(1, sky), mon(1, lord), mon(1, darkness), mon(0, DARK_MAGICIAN), mon(0, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(1, lord), (1, darkness)]);
    s.prefer_most(true);
    s.run_both([&[EndTurn], &[Activate(sky)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", lord), s.count(1, "grave", darkness)), (1, 1), "sent as the cost: {}", s.context());
    assert_eq!((s.count(0, "hand", DARK_MAGICIAN), s.count(0, "hand", WARWOLF)), (1, 1), "{}", s.context());
    assert_eq!((s.lp(1), s.lp(0)), (7000, 7000), "500 each for the two cards returned: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Six Samurai. The game has only a few of them ("The Six Samurai - Irou" and the cards of this batch), so the tests use those.
// ---------------------------------------------------------------------------------------------------------------

/// Three "Six Samurai" monsters of different Attributes, found by looking at each candidate's Attribute on a field.
fn six_samurai_of_three_attributes() -> Option<[u16; 3]> {
    let mut found: Vec<(i64, u16)> = Vec::new();
    for name in ["The Six Samurai - Irou", "Secret Six Samurai - Doji", "Secret Six Samurai - Fuma", "Secret Six Samurai - Genba",
        "Secret Six Samurai - Hatsume", "Secret Six Samurai - Kizaru", "Legendary Six Samurai - Kageki", "Legendary Six Samurai - Mizuho"] {
        let c = card(name);
        let attribute = field(&[mon(0, c)])?.monster(0, c)?["attribute"].as_i64()?;
        if !found.iter().any(|&(a, _)| a == attribute) {
            found.push((attribute, c));
        }
    }
    (found.len() >= 3).then(|| [found[0].1, found[1].1, found[2].1])
}

/// Secret Six Samurai - Kizaru: "When this card is Special Summoned: You can add from your Deck to your hand, 1 "Six Samurai"
/// monster with a different Attribute from every monster you control." Monster Reborn brings it back; a Six Samurai of
/// another Attribute comes from the Deck.
#[test]
fn secret_six_samurai_kizaru_adds_a_six_samurai_of_another_attribute() {
    let [kizaru, reborn, genba, doji] = ["Secret Six Samurai - Kizaru", "Monster Reborn", "Secret Six Samurai - Genba", "Secret Six Samurai - Doji"].map(card);
    let Some(mut s) = duel(&[genba, doji], [&[], &[]], &[hand(0, reborn), grave(0, kizaru)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, kizaru)]);
    s.run(&[Activate(reborn), Chain(kizaru)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", kizaru), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", genba) + s.count(0, "hand", doji), 1, "{}", s.context());
}

/// Secret Six Samurai - Rihan: "3 "Six Samurai" monsters with different Attributes. Must first be Special Summoned (from your
/// Extra Deck) by sending the above cards you control to the GY." Three Six Samurai of different Attributes go and Rihan comes.
#[test]
fn secret_six_samurai_rihan_is_summoned_by_sending_three_six_samurai() {
    let rihan = card("Secret Six Samurai - Rihan");
    let Some(three) = six_samurai_of_three_attributes() else { return };
    let spawns: Vec<Spawn> = three.iter().map(|&c| mon(0, c)).collect();
    let Some(mut s) = duel(&[], [&[rihan], &[]], &spawns) else { return };
    s.run(&[SpSummon(rihan)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", rihan), 1, "{}", s.context());
    assert_eq!(three.iter().map(|&c| s.count(0, "grave", c)).sum::<usize>(), 3, "{}", s.context());
}

/// Secret Six Samurai - Genba: "When this card is Normal Summoned: You can target 1 of your banished "Six Samurai" monsters;
/// add it to your hand." Doji is added.
#[test]
fn secret_six_samurai_genba_adds_a_banished_six_samurai() {
    let [genba, kamon] = ["Secret Six Samurai - Genba", "Secret Six Samurai - Doji"].map(card);
    let Some(mut s) = field(&[hand(0, genba), banished(0, kamon)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(genba), Chain(genba)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", kamon), 1, "{}", s.context());
}

/// Secret Six Samurai - Hatsume: "You can banish 2 "Six Samurai" monsters from your GY and/or face-up from your field, then
/// target 1 "Six Samurai" monster in your GY, except "Secret Six Samurai - Hatsume"; Special Summon it." Doji and Fuma
/// are banished and Irou returns.
#[test]
fn secret_six_samurai_hatsume_banishes_two_to_summon_one() {
    let [hatsume, kamon, zanji, yaichi] = ["Secret Six Samurai - Hatsume", "Secret Six Samurai - Doji", "Secret Six Samurai - Fuma", "The Six Samurai - Irou"].map(card);
    let Some(mut s) = field(&[mon(0, hatsume), grave(0, kamon), grave(0, zanji), grave(0, yaichi)]) else { return };
    s.prefer(&[(0, kamon), (0, zanji), (0, yaichi)]);
    s.prefer_most(true);
    s.run(&[Activate(hatsume)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", kamon) + s.count(0, "removed", zanji) + s.count(0, "removed", yaichi), 2, "{}", s.context());
    assert_eq!(s.count(0, "mzone", kamon) + s.count(0, "mzone", zanji) + s.count(0, "mzone", yaichi), 1, "{}", s.context());
}

/// Legendary Secret of the Six Samurai: "When you Normal or Special Summon a "Secret Six Samurai" monster(s): You can Special
/// Summon this card from your hand." Genba is Normal Summoned.
#[test]
fn legendary_secret_of_the_six_samurai_comes_after_a_secret_six_samurai() {
    let [legendary, genba] = ["Legendary Secret of the Six Samurai", "Secret Six Samurai - Genba"].map(card);
    let Some(mut s) = field(&[hand(0, legendary), hand(0, genba)]) else { return };
    keep_hands(&mut s);
    s.run(&[Summon(genba), Chain(legendary)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", genba), s.count(0, "mzone", legendary)), (1, 1), "{}", s.context());
}

/// Elder of the Six Samurai: "If your opponent controls a monster and you control no monsters, you can Special Summon this
/// card (from your hand)."
#[test]
fn elder_of_the_six_samurai_summons_itself_against_a_monster() {
    let elder = card("Elder of the Six Samurai");
    let Some(mut s) = field(&[hand(0, elder), mon(1, WARWOLF)]) else { return };
    keep_hands(&mut s);
    s.run(&[SpSummon(elder)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", elder), 1, "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The rest: I.A.S., the Machine Angels, Chaos Allure Queen and Alien Stealthbuster
// ---------------------------------------------------------------------------------------------------------------

/// I.A.S. -Invasive Alien Species-: "If your opponent has a face-up card in their Field Zone: You can target 1 monster they
/// control; destroy it, and if you do, this card gains 1000 ATK." The opponent's Yami is the Field Spell.
#[test]
fn ias_destroys_a_monster_while_the_opponent_has_a_field_spell() {
    let [ias, yami] = [card("I.A.S. -Invasive Alien Species-"), card("Yami")];
    let Some(mut s) = field(&[mon(0, ias), spell(1, yami), mon(1, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.run(&[Activate(ias)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, ias), Some(2600), "{}", s.context());
}

/// Incarnated Machine Angel: "When you take damage by battle or an opponent's card effect: You can Tribute 1 "Cyber Angel"
/// Ritual Monster from your hand or field; Special Summon 1 "Cyber Angel" Ritual Monster from your hand." The opponent's
/// Hinotama costs 500 Life Points; Cyber Angel Dakini is Tributed for Cyber Angel Benten.
#[test]
fn incarnated_machine_angel_swaps_a_cyber_angel_after_damage() {
    let [angel, dakini, benten, hinotama] = ["Incarnated Machine Angel", "Cyber Angel Dakini", "Cyber Angel Benten", "Hinotama"].map(card);
    let Some(mut s) = field(&[spell(0, angel), mon(0, dakini), hand(0, benten), hand(1, hinotama)]) else { return };
    s.prefer(&[(0, dakini), (0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn, Chain(angel)], &[Activate(hinotama)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 7500, "{}", s.context());
    assert_eq!((s.count(0, "grave", dakini), s.count(0, "mzone", benten)), (1, 1), "{}", s.context());
}

/// Merciful Machine Angel: "Tribute 1 "Cyber Angel" Ritual Monster from your hand or field; draw 2 cards, then place 1 card
/// from your hand on the bottom of the Deck."
#[test]
fn merciful_machine_angel_draws_two_and_returns_one() {
    let [merciful, dakini] = ["Merciful Machine Angel", "Cyber Angel Dakini"].map(card);
    let Some(mut s) = field(&[hand(0, merciful), mon(0, dakini)]) else { return };
    keep_hands(&mut s);
    let (hand_before, deck_before) = (hand_size(&s, 0), deck_size(&s, 0));
    s.run(&[Activate(merciful)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", dakini), 1, "{}", s.context());
    assert_eq!(hand_size(&s, 0), hand_before - 1 + 2 - 1, "{}", s.context());
    assert_eq!(deck_size(&s, 0), deck_before - 2 + 1, "{}", s.context());
}

/// Magnificent Machine Angel: "Tribute 1 "Cyber Angel" Ritual Monster from your hand or field, then target 1 LIGHT Fairy
/// monster you control; it gains ATK/DEF equal to the Level the monster had when Tributed x 200, until the end of this turn."
/// Dakini (Level 8) is Tributed; Cyber Angel Benten (LIGHT Fairy, 1800 ATK) gains 1200.
#[test]
fn magnificent_machine_angel_boosts_a_light_fairy() {
    let [magnificent, dakini, benten] = ["Magnificent Machine Angel", "Cyber Angel Dakini", "Cyber Angel Benten"].map(card);
    let Some(mut s) = field(&[hand(0, magnificent), hand(0, dakini), mon(0, benten)]) else { return };
    keep_hands(&mut s);
    let before = s.attack_of(0, benten).unwrap();
    let level = 200 * field(&[mon(0, dakini)]).and_then(|p| p.level_of(0, dakini)).unwrap() as i64;
    s.run(&[Activate(magnificent)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", dakini), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, benten), Some(before + level), "{}", s.context());
}

/// Chaos Allure Queen: "You can discard 1 other LIGHT or DARK monster; Special Summon this card from your hand."
#[test]
fn chaos_allure_queen_summons_itself_for_a_discard() {
    let queen = card("Chaos Allure Queen");
    let Some(mut s) = field(&[hand(0, queen), hand(0, DARK_BLADE)]) else { return };
    keep_hands(&mut s);
    s.prefer(&[(0, DARK_BLADE)]);
    s.run(&[Activate(queen)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", queen), s.count(0, "grave", DARK_BLADE)), (1, 1), "{}", s.context());
}

/// Alien Stealthbuster: "If this card is sent to the GY: You can target 1 face-up monster on the field; place 2 A-Counters on
/// it. During your Main Phase, except the turn this card was sent to the GY: You can banish this card from your GY, then
/// target 1 card with an A-Counter; destroy it." Dark Magician destroys it in battle in turn 2 and takes the counters; in turn
/// 3 it is banished and the marked Dark Magician is destroyed.
#[test]
fn alien_stealthbuster_marks_a_monster_and_later_destroys_it() {
    let buster = card("Alien Stealthbuster");
    let Some(mut s) = field(&[mon(0, buster), mon(1, DARK_MAGICIAN)]) else { return };
    keep_hands(&mut s);
    s.run_both([&[EndTurn, Chain(buster), EndTurn, Activate(buster)], &[Attack(DARK_MAGICIAN)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", buster), 1, "{}", s.context());
    assert_eq!(s.count(1, "grave", DARK_MAGICIAN), 1, "{}", s.context());
}

/// Simorgh of Darkness: "When a Spell/Trap Card or effect is activated (Quick Effect): You can Tribute 1 WIND Winged Beast
/// monster; negate the activation, and if you do, destroy that card." A WIND Winged Beast is Tributed; the opponent's Dark Hole
/// is negated and destroyed, so Dark Magician stays.
#[test]
fn simorgh_of_darkness_negates_a_spell() {
    let [darkness, perfection] = [card("Simorgh of Darkness"), bird("Perfection")];
    let Some(mut s) = field(&[mon(0, darkness), mon(0, perfection), mon(0, DARK_MAGICIAN), hand(1, DARK_HOLE)]) else { return };
    s.prefer(&[(0, perfection), (0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn, Chain(darkness)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    // Either WIND Winged Beast may pay (Simorgh of Darkness is one itself).
    assert_eq!(s.count(0, "grave", perfection) + s.count(0, "grave", darkness), 1, "Tributed: {}", s.context());
    assert_eq!(s.count(0, "mzone", DARK_MAGICIAN), 1, "Dark Hole was negated: {}", s.context());
}
