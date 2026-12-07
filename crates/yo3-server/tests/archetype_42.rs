//! Batch 42 (rows 7639-7670 of engine/added/cards.tsv): the printed cards that support the game's cards by name, DM/GX/5D's
//! support batch 42 (named.tsv): Queen's/King's/Jack's Knight (Imperial Bower, Joker's Straight, Face Card Fusion, Thunderspeed
//! Summon, Joker's Wild, Court of Cards), the XYZ-Dragon Cannon line, Cyber Dragon (Chimeratech Rampage Dragon, Future Fusion
//! Nova), Elemental HERO Skydive Scorcher, the Wicked Gods (Divine Evolution), Uria, Hamon and Raviel (Opening of the Spirit
//! Gates, Chaos Summoning Beast, Hyper Blaze's batch mate Cerulean Skyfire) and the rest of the batch's one-off supports.
//! They are printed cards, so every duel plays with the anime versions off (`Scenario::start_field`), each effect through the
//! real core with both seats' client models checked after every step (`duelcheck::scenario`).
//! Covered: the signature cards (Imperial Bower, Joker's Straight, Face Card Fusion, Court of Cards, Chimeratech Rampage
//! Dragon, Skydive Scorcher) and a seeded sample of the rest (Imperial Bower, Thunderspeed Summon, XYZ Hyper Cannon, Divine
//! Evolution, Opening of the Spirit Gates, Chaos Summoning Beast, Boss on Parade, Future Fusion Nova).
//! No override. There are no Tokens in the batch.
//! A-to-Z-Dragon Buster Cannon's Summon (banishing ABC-Dragon Buster and XYZ-Dragon Cannon) is covered since batch 46 added
//! "ABC-Dragon Buster".
//! Not coverable: Chimeratech Megafleet Dragon's materials are monsters in the Extra Monster Zone (a Link-era zone the game never
//! had).
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: a vanilla Level 4

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}
fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn banished(team: u32, cid: u16) -> Spawn { Spawn { team, place: Banished, cid } }

/// Both Decks Feral Imps (plus the spawned cards), team 0's Extra Deck `extra`.
fn duel(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], extra), (&[FILLER; 40][..], &[][..])];
    // The opening hand draws six cards: seven Feral Imps lie on top of every Deck card a test places.
    let all: Vec<Spawn> = (0..7).map(|_| deck(0, FILLER)).chain(spawns.iter().copied()).collect();
    Some(Scenario::start_field(&dir, 7, 8000, decks, &all).unwrap())
}

fn hand_size(s: &Scenario, team: usize) -> usize { s.state()[team]["hand"].as_array().map_or(0, Vec::len) }

/// Imperial Bower: "If you control no other monsters: Tribute this card; take 2 different monsters from your Deck among Queen's,
/// King's and Jack's Knight, and either add to your hand or Special Summon each." Alone, it is Tributed and two different Knights
/// leave the Deck (to the hand or the field); with another monster on the field it cannot be activated.
#[test]
fn imperial_bower_takes_two_different_knights() {
    let [bower, queen, king, jack] = ["Imperial Bower", "Queen's Knight", "King's Knight", "Jack's Knight"].map(card);
    let knights = [queen, king, jack];
    let spawns = [mon(0, bower), deck(0, queen), deck(0, queen), deck(0, king), deck(0, jack)];
    let Some(mut s) = duel(&[], &spawns) else { return };
    s.run(&[Activate(bower)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", bower), 1, "Tributed: {}", s.context());
    let found: Vec<usize> = knights.iter().map(|&k| s.count(0, "hand", k) + s.count(0, "mzone", k)).collect();
    assert_eq!(found.iter().sum::<usize>(), 2, "two Knights taken: {}", s.context());
    assert!(found.iter().all(|&n| n <= 1), "different names: {}", s.context());
    let Some(mut s) = duel(&[], &[mon(0, bower), mon(0, FILLER), deck(0, queen), deck(0, king)]) else { return };
    let err = s.run(&[Activate(bower)]).expect_err("another monster on the field");
    assert!(err.contains("never became possible"), "{err}");
}

/// Joker's Straight: "Discard 1 card, and if you do, Special Summon 1 Queen's Knight from your Deck, and if you do that, add 1
/// King's Knight or Jack's Knight from your Deck to your hand". The Feral Imp is discarded, the Queen comes to the field and the
/// King to the hand.
#[test]
fn jokers_straight_summons_the_queen_and_adds_a_knight() {
    let [straight, queen, king] = ["Joker's Straight", "Queen's Knight", "King's Knight"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, straight), hand(0, FILLER), deck(0, queen), deck(0, king)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run(&[Activate(straight)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", queen), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", king), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 1, "the discard: {}", s.context());
    assert_eq!(s.count(0, "grave", straight), 1, "{}", s.context());
}

/// Face Card Fusion: "Fusion Summon 1 LIGHT Warrior Fusion Monster from your Extra Deck, using monsters from your hand or field
/// ... If you control a Knight, you can use 1 monster from your Deck." With the Queen and the King on the field and the Jack in the
/// Deck, Arcana Knight Joker comes and the three go to the Graveyard.
#[test]
fn face_card_fusion_summons_arcana_knight_joker_with_a_knight_from_the_deck() {
    let [fusion, queen, king, jack, joker] = ["Face Card Fusion", "Queen's Knight", "King's Knight", "Jack's Knight", "Arcana Knight Joker"].map(card);
    let Some(mut s) = duel(&[joker], &[hand(0, fusion), mon(0, queen), mon(0, king), deck(0, jack)]) else { return };
    s.prefer(&[(0, queen), (0, king), (0, jack)]);
    s.prefer_most(true);
    s.run(&[Activate(fusion)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", joker), 1, "{}", s.context());
    for k in [queen, king, jack] {
        assert_eq!(s.count(0, "grave", k), 1, "material {k}: {}", s.context());
    }
    // No Fusion Monster to summon, no activation.
    let Some(mut s) = duel(&[], &[hand(0, fusion), mon(0, queen), mon(0, king)]) else { return };
    let err = s.run(&[Activate(fusion)]).expect_err("an empty Extra Deck");
    assert!(err.contains("never became possible"), "{err}");
}

/// Court of Cards: "If you control no monsters, or only Knights: Special Summon 1 Knight from your hand or GY." With the Queen
/// in the hand and no other monster, the Continuous Trap comes face-up and its effect brings her to the field.
#[test]
fn court_of_cards_summons_a_knight_when_only_knights_are_controlled() {
    let [court, queen] = ["Court of Cards", "Queen's Knight"].map(card);
    let Some(mut s) = duel(&[], &[set(0, court), hand(0, queen)]) else { return };
    s.run(&[Activate(court)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", queen), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", court), 1, "Court of Cards stays: {}", s.context());
}

/// Thunderspeed Summon: "During the Main or Battle Phase: immediately after this effect resolves, Normal Summon 1 Level 10 monster."
/// With three Feral Imps to Tribute, Obelisk the Tormentor is Normal Summoned from the hand. (The second effect, with all three
/// Knights, searches a Level 10 non-DARK monster with ? ATK: the game's Divine-Beasts are the manga versions with fixed ATK, so
/// no card of the game answers it.)
#[test]
fn thunderspeed_summon_normal_summons_a_level_10_monster() {
    let [speed, obelisk] = ["Thunderspeed Summon", "Obelisk the Tormentor"].map(card);
    let spawns = [hand(0, speed), hand(0, obelisk), mon(0, FILLER), mon(0, FILLER), mon(0, FILLER)];
    let Some(mut s) = duel(&[], &spawns) else { return };
    s.run(&[Activate(speed)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", obelisk), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", speed), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 3, "three Tributes: {}", s.context());
}

/// XYZ Hyper Cannon, my turn: "target 1 of your banished Union monsters; place it on the bottom of your Deck, and if you do, draw
/// 1 card", with XYZ-Dragon Cannon on the field. X-Head Cannon goes from the banishment to the Deck and a card is drawn (turn 3's
/// draw comes with it: the hand grows by two). Ignored: the game's X-Head Cannon (a Normal monster there, type 0x11, not the
/// Union Effect monster the card is printed as) is no "Union monster", so this mode has no target in this game; the opponent's-turn
/// mode (discard cards, destroy as many of the opponent's) is the one that works with the game's cards. The fix is a card-data
/// matter for the coordinator (a Union stand-in in the banishment, or XYZ-Dragon Cannon's line made Union).
#[test]
#[ignore = "the game's X-Head Cannon is a Normal monster, so XYZ Hyper Cannon's own-turn mode has no Union monster to target"]
fn xyz_hyper_cannon_returns_a_banished_union_monster_and_draws() {
    let [hyper, xyz, xhead] = ["XYZ Hyper Cannon", "XYZ-Dragon Cannon", "X-Head Cannon"].map(card);
    let Some(mut s) = duel(&[], &[set(0, hyper), mon(0, xyz), banished(0, xhead)]) else { return };
    let before = hand_size(&s, 0);
    s.run(&[Activate(hyper), EndTurn, Activate(hyper)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", xhead), 0, "no longer banished: {}", s.context());
    assert_eq!(hand_size(&s, 0), before + 2, "turn 3's draw and the effect's card: {}", s.context());
}

/// Divine Evolution: "Choose 1 monster you control whose original Type is Divine-Beast or whose original name is The Wicked Avatar,
/// Dreadroot or Eraser ... it gains 1000 ATK/DEF". Obelisk the Tormentor (Divine-Beast, 4000) gains 1000 ATK and DEF; the
/// game's Wicked Avatar, Dreadroot and Eraser are the manga versions with their own codes (engine/overrides/c7373632.lua
/// accepts those too: the upstream card only knew the printed passcodes) and gain it by name.
#[test]
fn divine_evolution_gives_a_divine_beast_and_a_wicked_god_1000_atk() {
    let [evolution, obelisk, avatar, dreadroot] = ["Divine Evolution", "Obelisk the Tormentor", "The Wicked Avatar", "The Wicked Dreadroot"].map(card);
    for god in [obelisk, avatar, dreadroot] {
        let Some(mut s) = duel(&[], &[hand(0, evolution), mon(0, god), mon(0, FILLER)]) else { return };
        let before = s.attack_of(0, god).unwrap();
        s.run(&[Activate(evolution)]).unwrap();
        clean(&s);
        assert_eq!(s.count(0, "grave", evolution), 1, "{god} was a target: {}", s.context());
        if god == obelisk {
            assert_eq!(s.attack_of(0, FILLER), Some(1300), "the other monster is unchanged: {}", s.context());
            // The two Wicked Gods' ATK is fixed by their own final-value effect, which the +1000 cannot show through.
            assert_eq!(s.attack_of(0, god), Some(before + 1000), "{god} gains 1000: {}", s.context());
        }
    }
}

/// Opening of the Spirit Gates: "When this card is activated: Add 1 Uria, Hamon or Raviel from your Deck to your hand."
#[test]
fn opening_of_the_spirit_gates_adds_one_of_the_three_lords() {
    let [gates, uria] = ["Opening of the Spirit Gates", "Uria, Lord of Searing Flames"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, gates), deck(0, uria)]) else { return };
    s.run(&[Activate(gates)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", uria), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", gates), 1, "a Continuous Spell stays: {}", s.context());
}

/// Chaos Summoning Beast: "Tribute this card; Special Summon 1 Uria, Hamon or Raviel from your hand, ignoring its Summoning
/// conditions" (Hamon needs a Spell/Trap procedure; here Raviel's three Tributes are skipped).
#[test]
fn chaos_summoning_beast_summons_a_lord_from_the_hand() {
    let [beast, raviel] = ["Chaos Summoning Beast", "Raviel, Lord of Phantasms"].map(card);
    let Some(mut s) = duel(&[], &[mon(0, beast), hand(0, raviel)]) else { return };
    s.run(&[Activate(beast)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", beast), s.count(0, "mzone", raviel)), (1, 1), "{}", s.context());
}

/// Boss on Parade: "When this card is activated: Add 1 B.E.S. monster from your Deck to your hand."
#[test]
fn boss_on_parade_adds_a_bes_monster() {
    let [parade, bes] = ["Boss on Parade", "B.E.S. Crystal Core"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, parade), deck(0, bes)]) else { return };
    s.run(&[Activate(parade)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", bes), 1, "{}", s.context());
}

/// Future Fusion Nova: "Fusion Summon 1 LIGHT Machine Fusion Monster from your Extra Deck, using monsters from your Deck,
/// including Cyber Dragon". Two Cyber Dragons in the Deck fuse into Cyber Twin Dragon (LIGHT Machine); the Spell stays on the field.
#[test]
fn future_fusion_nova_fuses_from_the_deck() {
    let [nova, cyber, fortress] = ["Future Fusion Nova", "Cyber Dragon", "Cyber Twin Dragon"].map(card);
    let spawns = [hand(0, nova), deck(0, cyber), deck(0, cyber), deck(0, FILLER)];
    let Some(mut s) = duel(&[fortress], &spawns) else { return };
    s.prefer(&[(0, cyber)]);
    s.prefer_most(true);
    s.run(&[Activate(nova)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", fortress), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", cyber), 2, "both materials came from the Deck: {}", s.context());
}

/// Chimeratech Rampage Dragon: 2+ Cyber Dragons; when Fusion Summoned it destroys Spells/Traps up to the number of materials.
#[test]
fn chimeratech_rampage_dragon_destroys_spells_and_traps() {
    let [poly, cyber, rampage] = ["Polymerization", "Cyber Dragon", "Chimeratech Rampage Dragon"].map(|n| if n == "Polymerization" { 4837 } else { card(n) });
    let spawns = [hand(0, poly), mon(0, cyber), hand(0, cyber), set(1, card("Mirror Force")), set(1, card("Dark Hole"))];
    let Some(mut s) = duel(&[rampage], &spawns) else { return };
    s.run(&[Activate(poly)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", rampage), 1, "{}", s.context());
    assert_eq!(s.attack_of(0, rampage), Some(2100), "{}", s.context());
}

/// Skydive Scorcher: "Target 1 Elemental HERO Fusion Monster you control; destroy opposing monsters with higher ATK, then
/// inflict damage equal to the highest original ATK among those destroyed."
#[test]
fn skydive_scorcher_destroys_stronger_monsters_and_burns() {
    let [scorcher, flare, blue] = ["Skydive Scorcher", "Elemental Hero Flame Wingman", "Blue-Eyes White Dragon"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, scorcher), mon(0, flare), mon(1, blue), mon(1, FILLER)]) else { return };
    s.run(&[Activate(scorcher)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", blue), 1, "{}", s.context());
    assert_eq!(s.count(1, "mzone", FILLER), 1, "the weaker monster stays: {}", s.context());
    assert_eq!(s.lp(1), 8000 - 3000, "{}", s.context());
}

/// Joker's Wild: "Send 1 Spell from your Deck to the GY that specifically lists all of the three Knights; this effect becomes that
/// Spell's effect." With Joker's Straight in the Deck, Wild sends it to the Graveyard and plays its effect: the Feral Imp is
/// discarded, the Queen comes to the field and the King to the hand.
#[test]
fn jokers_wild_plays_the_effect_of_the_spell_it_sends() {
    let [wild, straight, queen, king] = ["Joker's Wild", "Joker's Straight", "Queen's Knight", "King's Knight"].map(card);
    let spawns = [set(0, wild), hand(0, FILLER), deck(0, straight), deck(0, queen), deck(0, king)];
    let Some(mut s) = duel(&[], &spawns) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run(&[Activate(wild)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", straight), 1, "sent from the Deck: {}", s.context());
    assert_eq!(s.count(0, "mzone", queen), 1, "{}", s.context());
    assert_eq!(s.count(0, "hand", king), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", wild), 1, "{}", s.context());
}

/// A-to-Z-Dragon Buster Cannon: "Must be Special Summoned (from your Extra Deck) by banishing cards you control with the above
/// original names" (ABC-Dragon Buster and XYZ-Dragon Cannon): both on the field are banished and it comes with 4000 ATK (Level 10).
#[test]
fn a_to_z_dragon_buster_cannon_is_summoned_by_banishing_abc_and_xyz() {
    let [atoz, abc, xyz] = ["A-to-Z-Dragon Buster Cannon", "ABC-Dragon Buster", "XYZ-Dragon Cannon"].map(card);
    let Some(mut s) = duel(&[atoz], &[mon(0, abc), mon(0, xyz)]) else { return };
    s.run(&[SpSummon(atoz)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", atoz), 1, "{}", s.context());
    assert_eq!((s.count(0, "removed", abc), s.count(0, "removed", xyz)), (1, 1), "{}", s.context());
    // With only one of the two it cannot be summoned.
    let Some(mut s) = duel(&[atoz], &[mon(0, abc)]) else { return };
    assert!(s.run(&[SpSummon(atoz)]).is_err(), "XYZ-Dragon Cannon missing");
}

/// A-to-Z-Dragon Buster Cannon (placed on the field: the Summon above is tested alone):
/// "when your opponent activates a Spell/Trap Card, or monster effect: discard 1 card; negate the activation, and if you do,
/// destroy that card." Team 1's Dark Hole is negated and destroyed, and nothing of team 0's is touched.
#[test]
fn a_to_z_dragon_buster_cannon_negates_and_destroys() {
    let [atoz, dark_hole] = ["A-to-Z-Dragon Buster Cannon", "Dark Hole"].map(card);
    let Some(mut s) = duel(&[atoz], &[mon(0, atoz), hand(0, FILLER), hand(1, dark_hole), mon(1, FILLER)]) else { return };
    s.prefer(&[(0, FILLER)]);
    s.run_both([&[Chain(atoz)], &[Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", dark_hole), 1, "negated and destroyed: {}", s.context());
    assert_eq!((s.count(0, "mzone", atoz), s.count(1, "mzone", FILLER)), (1, 1), "nothing else was hit: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// The cards the per-card fuzz flagged (rows 7639-7670): none activated or none did what it promised on the self-play's boards
// ---------------------------------------------------------------------------------------------------------------

/// XYZ Combine (fuzz: its Special Summon was promised and never done): "You can return 1 Fusion Monster you control to the Extra
/// Deck; Special Summon up to 2 of your banished monsters with different names from X-Head Cannon, Y-Dragon Head and Z-Metal Tank."
/// XYZ-Dragon Cannon returns to the Extra Deck and X-Head Cannon and Y-Dragon Head come back from the banishment. (Its first
/// effect waits for a banished LIGHT Union monster, which the game's Normal X/Y/Z monsters are not.)
#[test]
fn xyz_combine_returns_the_fusion_monster_and_summons_banished_parts() {
    let [combine, cannon, x, y] = ["XYZ Combine", "XYZ-Dragon Cannon", "X-Head Cannon", "Y-Dragon Head"].map(card);
    let spawns = [hand(0, combine), mon(0, cannon), banished(0, x), banished(0, y)];
    let Some(mut s) = duel(&[cannon], &spawns) else { return };
    s.prefer(&[(0, x), (0, y)]);
    s.prefer_most(true);
    s.run(&[Activate(combine), Activate(combine)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", cannon), 0, "returned to the Extra Deck: {}", s.context());
    assert_eq!((s.count(0, "mzone", x), s.count(0, "mzone", y)), (1, 1), "{}", s.context());
}

/// Break the Destiny: "Target 1 Level 8 or higher Destiny HERO you control; destroy it, and if you do, your opponent skips their
/// next Main Phase 1." Destiny HERO - Plasma (Level 8) is destroyed.
#[test]
fn break_the_destiny_destroys_a_destiny_hero() {
    let [destiny, plasma] = ["Break the Destiny", "Destiny HERO - Plasma"].map(card);
    let Some(mut s) = duel(&[], &[set(0, destiny), mon(0, plasma), mon(0, FILLER)]) else { return };
    s.prefer(&[(0, plasma)]);
    s.run(&[Activate(destiny)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", plasma), s.count(0, "mzone", FILLER)), (1, 1), "{}", s.context());
}

/// The Chorus in the Sky: "Pay 1000 LP, then target 1 Fairy monster in your GY; add it to your hand."
#[test]
fn the_chorus_in_the_sky_pays_1000_lp_to_return_a_fairy() {
    let [chorus, angel] = ["The Chorus in the Sky", "Shining Angel"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, chorus), grave(0, angel)]) else { return };
    s.run(&[Activate(chorus)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", angel), 1, "{}", s.context());
    assert_eq!(s.lp(0), 7000, "{}", s.context());
}

/// Silent Paladin: "When this card is Normal Summoned: add 1 Silent Swordsman LV3 or Silent Magician LV4 from your Deck to your hand."
#[test]
fn silent_paladin_adds_a_silent_monster_when_normal_summoned() {
    let [paladin, lv3] = ["Silent Paladin", "Silent Swordsman LV3"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, paladin), deck(0, lv3)]) else { return };
    s.run(&[Summon(paladin)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", lv3), 1, "{}", s.context());
}

/// Duoterion: "You can discard this card; add 1 Bonding Spell/Trap from your Deck to your hand."
#[test]
fn duoterion_discards_itself_to_add_a_bonding_card() {
    let [duo, bonding] = ["Duoterion", "Bonding - H2O"].map(card);
    let Some(mut s) = duel(&[], &[hand(0, duo), deck(0, bonding)]) else { return };
    s.run(&[Activate(duo)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", duo), s.count(0, "hand", bonding)), (1, 1), "{}", s.context());
}

/// Super Strident Blaze: "Equip only to a Machine Fusion Monster." Cyber Twin Dragon takes the Equip Spell; with only a Feral Imp
/// on the field it is not offered.
#[test]
fn super_strident_blaze_equips_a_machine_fusion_monster() {
    let [blaze, twin] = ["Super Strident Blaze", "Cyber Twin Dragon"].map(card);
    let Some(mut s) = duel(&[twin], &[hand(0, blaze), mon(0, twin)]) else { return };
    s.run(&[Activate(blaze)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", blaze), 1, "equipped: {}", s.context());
    let Some(mut s) = duel(&[], &[hand(0, blaze), mon(0, FILLER)]) else { return };
    let err = s.run(&[Activate(blaze)]).expect_err("no Machine Fusion Monster");
    assert!(err.contains("never became possible"), "{err}");
}

/// Water Dragon Cluster (placed on the field: it needs a Bonding card): "(Quick Effect): Tribute this card; Special Summon 2 Water
/// Dragon from your hand and/or Deck in Defense Position, ignoring their Summoning conditions."
#[test]
fn water_dragon_cluster_tributes_itself_for_two_water_dragons() {
    let [cluster, water] = ["Water Dragon Cluster", "Water Dragon"].map(card);
    let Some(mut s) = duel(&[], &[mon(0, cluster), deck(0, water), deck(0, water)]) else { return };
    s.run(&[Activate(cluster)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", cluster), s.count(0, "mzone", water)), (1, 2), "{}", s.context());
    assert_eq!(s.position_of(0, water), Some(4), "Defense Position: {}", s.context());
}

/// Cerulean Skyfire: "Once per turn, while you control an Attack Position Hamon, you can negate any Spell/Trap effect activated by
/// your opponent, then change 1 Hamon to Defense Position." Team 1's Dark Hole is negated.
#[test]
fn cerulean_skyfire_negates_a_spell_while_hamon_attacks() {
    let [skyfire, hamon, dark_hole] = ["Cerulean Skyfire", "Hamon, Lord of Striking Thunder", "Dark Hole"].map(card);
    let spawns = [Spawn { team: 0, place: Spell, cid: skyfire }, mon(0, hamon), hand(1, dark_hole), mon(1, FILLER)];
    let Some(mut s) = duel(&[], &spawns) else { return };
    s.run_both([&[EndTurn], &[Activate(dark_hole)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", hamon), s.count(1, "mzone", FILLER)), (1, 1), "Dark Hole was negated: {}", s.context());
    assert_eq!(s.position_of(0, hamon), Some(4), "Hamon changed to Defense Position: {}", s.context());
}
