//! Batch 50, group 2 (rows 7794-7894 of engine/added/cards.tsv): printed cards that work with one of the game's archetypes
//! without being in it, here the GX ones: HERO (Vision Fusion, Vision Release, Mask Charge, Fusion Destiny, Favorite Hero,
//! Magistery Alchemist), Crystal Beast (Rainbow Bridge, Rainbow Bridge of Salvation, Rainbow Bridge of the Heart), Volcanic
//! (Fire Ejection), Allure Queen (Allure Palace, Allure Dance), Gladiator Beast (Test Bear), Frog (Tradetoad), Silent
//! Swordsman (Silent Sword Slash) and Lightsworn (Twilight Eraser). Printed cards, anime off (`Scenario::start_field`).
//! Why each was chosen: the signature cards of their archetype (Vision Fusion, Fusion Destiny, Rainbow Bridge), the seeded 30%
//! sample (`random.Random(50)`: Favorite Hero, Rainbow Bridge of Salvation, Fire Ejection, Test Bear, Tradetoad, Silent Sword
//! Slash) and the cards the per-card fuzz flagged for effects it never activated in self-played duels (Vision Release's
//! both, Mask Charge, Favorite Hero's second, Magistery Alchemist, Rainbow Bridge of Salvation's both, Rainbow Bridge of the
//! Heart's second and third, Allure Palace's second, Allure Dance's Special Summon, Tradetoad, Twilight Eraser).
//! Covered: every effect of each card, the Vision HERO clause of Vision Fusion and Vision Release's field Summon included, with
//! the refusals that make them real (Fusion Destiny's Special Summon lock, Rainbow Bridge of Salvation's two Types, Twilight
//! Eraser's one Type, Test Bear's Deck Summon, the Bridge of the Heart's extra Summon). Magistery Alchemist, Rainbow Bridge of
//! Salvation and Twilight Eraser are Trap Cards, Set at the start. Not covered: Allure Dance's ATK gain from an equipped
//! monster (it needs an Allure Queen's equip in play for the check), Allure Palace's third effect beyond the Queen LV3 case,
//! and the immunity of Silent Sword Slash (it needs an opponent's effect in the same turn). No override.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 (DARK Fiend, 1300/1400)

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn deck(team: u32, cid: u16) -> Spawn { Spawn { team, place: Deck, cid } }
fn szone(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// `cards` with six Feral Imps on top of team 0's Deck first: the opening hand (5) and turn 1's draw (1) take those.
fn buried(cards: &[Spawn]) -> Vec<Spawn> {
    [deck(0, FILLER); 6].into_iter().chain(cards.iter().copied()).collect()
}

fn duel(extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let decks = [(&[FILLER; 40][..], extra), (&[FILLER; 40][..], &[][..])];
    let mut s = Scenario::start_field(&engine_dir()?, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    Some(s)
}

fn field(spawns: &[Spawn]) -> Option<Scenario> { duel(&[], spawns) }

fn hand_size(s: &Scenario, team: usize) -> usize { s.state()[team]["hand"].as_array().map_or(0, Vec::len) }

fn monsters(s: &Scenario, team: usize) -> usize {
    s.state()[team]["mzone"].as_array().map_or(0, |z| z.iter().filter(|c| c["cid"].as_u64().is_some_and(|c| c != 0)).count())
}

/// Whether the idle prompt now offers a Normal Summon of this card.
fn can_summon(s: &Scenario, cid: u16) -> bool {
    s.prompt()["summons"].as_array().is_some_and(|v| v.iter().any(|c| c["cid"] == cid))
}

// ---------------------------------------------------------------------------------------------------------------
// HERO
// ---------------------------------------------------------------------------------------------------------------

/// Vision Fusion: "Fusion Summon 1 "HERO" Fusion Monster from your Extra Deck, using monsters from your hand or field as Fusion
/// Material." Avian (hand) and Burstinatrix (field) make Elemental HERO Flame Wingman (2100/1200) and go to the Graveyard.
#[test]
fn vision_fusion_fusion_summons_a_hero_from_the_hand_and_field() {
    let [vision, wingman, avian, burst] =
        ["Vision Fusion", "Elemental HERO Flame Wingman", "Elemental HERO Avian", "Elemental HERO Burstinatrix"].map(card);
    let Some(mut s) = duel(&[wingman], &[hand(0, vision), hand(0, avian), mon(0, burst)]) else { return };
    s.prefer(&[(0, avian), (0, burst)]);
    s.run(&[Activate(vision)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, wingman), Some(2100), "{}", s.context());
    assert_eq!((s.count(0, "grave", avian), s.count(0, "grave", burst)), (1, 1), "{}", s.context());
    assert_eq!(s.count(0, "extra", wingman), 0, "{}", s.context());
}

/// Vision Fusion: "You can also use up to 2 monsters in your Spell & Trap Zone that are being treated as Continuous Traps as
/// Fusion Material, by banishing them." Vision HERO Faris is Special Summoned (Sparkman discarded) and places Vision HERO Vyon
/// (DARK) in the Spell & Trap Zone; Vyon and Burstinatrix (an Elemental HERO) then make Elemental HERO Escuridao ("1 Elemental
/// HERO + 1 DARK monster"), and Vyon is banished, not sent to the Graveyard.
#[test]
fn vision_fusion_banishes_a_vision_hero_treated_as_a_continuous_trap_as_material() {
    let [vision, escuridao, faris, vyon, burst, sparkman] = ["Vision Fusion", "Elemental HERO Escuridao", "Vision HERO Faris",
        "Vision HERO Vyon", "Elemental HERO Burstinatrix", "Elemental HERO Sparkman"].map(card);
    let Some(mut s) = duel(&[escuridao], &buried(&[hand(0, vision), hand(0, faris), hand(0, burst), hand(0, sparkman), deck(0, vyon)]))
    else { return };
    s.prefer(&[(0, vyon), (0, burst)]);
    s.prefer_most(true);
    s.run(&[Activate(faris), Chain(faris), Activate(vision)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", escuridao), 1, "{}", s.context());
    assert_eq!(s.count(0, "removed", vyon), 1, "banished as Fusion Material: {}", s.context());
    assert_eq!(s.count(0, "szone", vyon), 0, "{}", s.context());
}

/// Vision Release: "Target 1 "Vision HERO" Monster Card in your Spell & Trap Zone; Special Summon it." Faris places Vision HERO
/// Vyon face-up in the Spell & Trap Zone as a Continuous Trap; Vision Release Special Summons it to the Monster Zone.
#[test]
fn vision_release_special_summons_a_vision_hero_from_the_spell_and_trap_zone() {
    let [release, faris, vyon, sparkman] = ["Vision Release", "Vision HERO Faris", "Vision HERO Vyon", "Elemental HERO Sparkman"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, release), hand(0, faris), hand(0, sparkman), deck(0, vyon)])) else { return };
    s.prefer(&[(0, sparkman), (0, vyon)]);
    s.run(&[Activate(faris), Chain(faris)]).unwrap();
    assert_eq!(s.count(0, "szone", vyon), 1, "Vyon is a Continuous Trap: {}", s.context());
    s.run(&[Activate(release)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", vyon), s.count(0, "szone", vyon)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "grave", release), 1, "{}", s.context());
}

/// Vision Release: "During your Main Phase, except the turn this card was sent to the GY: You can banish this card from your GY,
/// then target 1 "Vision HERO" monster in your GY; add it to your hand." Vision Release and Vyon start in the Graveyard.
#[test]
fn vision_release_banishes_itself_to_add_a_vision_hero_from_the_graveyard() {
    let [release, vyon] = ["Vision Release", "Vision HERO Vyon"].map(card);
    let Some(mut s) = field(&[grave(0, release), grave(0, vyon)]) else { return };
    s.run(&[Activate(release)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", release), s.count(0, "hand", vyon), s.count(0, "grave", vyon)), (1, 1, 0), "{}", s.context());
}

/// Mask Charge: "Target 1 "HERO" monster and 1 "Change" Quick-Play Spell Card in your Graveyard; add them to your hand." Avian and
/// Mask Change come back from the Graveyard.
#[test]
fn mask_charge_adds_a_hero_and_a_change_quick_play_spell_from_the_graveyard() {
    let [charge, avian, change] = ["Mask Charge", "Elemental HERO Avian", "Mask Change"].map(card);
    let Some(mut s) = field(&[hand(0, charge), grave(0, avian), grave(0, change)]) else { return };
    s.run(&[Activate(charge)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", avian), s.count(0, "hand", change)), (1, 1), "{}", s.context());
    assert_eq!((s.count(0, "grave", avian), s.count(0, "grave", change), s.count(0, "grave", charge)), (0, 0, 1), "{}", s.context());
}

/// Fusion Destiny: "Fusion Summon 1 Fusion Monster from your Extra Deck, using monsters from your hand or Deck as Fusion Material,
/// including a "Destiny HERO" monster that it lists as material, but destroy it during the End Phase of the next turn, also for
/// the rest of this turn ... you cannot Special Summon monsters, except DARK "HERO" monsters." Destiny HERO - Defender (hand)
/// and Diamond Dude (Deck) make Destiny HERO - Dystopia (2800/2400) in turn 1; it is destroyed in turn 2's End Phase.
#[test]
fn fusion_destiny_fuses_from_the_deck_and_destroys_the_monster_in_the_next_end_phase() {
    let [destiny, dystopia, defender, dude] =
        ["Fusion Destiny", "Destiny HERO - Dystopia", "Destiny HERO - Defender", "Destiny HERO - Diamond Dude"].map(card);
    let Some(mut s) = duel(&[dystopia], &buried(&[hand(0, destiny), hand(0, defender), deck(0, dude)])) else { return };
    s.prefer(&[(0, defender), (0, dude)]);
    s.run(&[Activate(destiny)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, dystopia), Some(2800), "{}", s.context());
    assert_eq!((s.count(0, "grave", defender), s.count(0, "grave", dude)), (1, 1), "the Deck's Diamond Dude too: {}", s.context());
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", dystopia), 1, "destroyed in the End Phase of the next turn: {}", s.context());
}

/// Fusion Destiny: "also for the rest of this turn after this card resolves, you cannot Special Summon monsters, except DARK
/// "HERO" monsters." After the Fusion Summon, Vision HERO Faris (a DARK HERO; Vyon discarded for it) can still be Special Summoned
/// from the hand, but Chaos Allure Queen (also Special Summoned from the hand, discarding a Feral Imp) is never offered.
#[test]
fn fusion_destiny_forbids_special_summons_except_dark_heroes() {
    let [destiny, dystopia, defender, dude, queen, faris, vyon] = ["Fusion Destiny", "Destiny HERO - Dystopia",
        "Destiny HERO - Defender", "Destiny HERO - Diamond Dude", "Chaos Allure Queen", "Vision HERO Faris", "Vision HERO Vyon"].map(card);
    let spawns = buried(&[hand(0, destiny), hand(0, defender), deck(0, dude), hand(0, faris), hand(0, vyon), hand(0, queen)]);
    let Some(mut s) = duel(&[dystopia], &spawns) else { return };
    s.prefer(&[(0, defender), (0, dude), (0, vyon)]);
    s.run(&[Activate(destiny), Activate(faris)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", dystopia), 1, "{}", s.context());
    assert_eq!(s.count(0, "mzone", faris), 1, "a DARK HERO may still be Special Summoned: {}", s.context());
    let err = s.run(&[Activate(queen)]).expect_err("the Queen is not a DARK HERO");
    assert!(err.contains("never became possible"), "{err}");
    clean(&s);

    // Without Fusion Destiny the same Queen is Special Summoned from the hand.
    let Some(mut s) = duel(&[], &buried(&[hand(0, queen)])) else { return };
    s.run(&[Activate(queen)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", queen), 1, "{}", s.context());
}

/// Favorite Hero: "Equip only to a Level 5 or higher "HERO" monster. If you control a card in your Field Zone, the equipped monster
/// gains ATK equal to its original DEF ... At the start of the Battle Phase: You can activate 1 Field Spell directly from your
/// hand or Deck ... When the equipped monster attacks and destroys an opponent's monster by battle: You can send this card to
/// the GY; the attacking monster can make a second attack in a row." Elemental HERO Neos (2500/2000) is equipped in turn 1; in
/// turn 3 the Battle Phase starts, Skyscraper comes from the Deck (Neos 4500) and Neos destroys one Feral Imp, then the other:
/// 3200 damage (4500 ATK) for the first, 1200 for the second (Favorite Hero left the field as the cost), and it is in the Graveyard.
#[test]
fn favorite_hero_activates_a_field_spell_and_lets_the_hero_attack_again() {
    let [favorite, neos, skyscraper] = ["Favorite Hero", "Elemental HERO Neos", "Skyscraper"].map(card);
    let spawns = buried(&[hand(0, favorite), mon(0, neos), deck(0, skyscraper), mon(1, FILLER), mon(1, FILLER)]);
    let Some(mut s) = field(&spawns) else { return };
    s.run_both([&[Activate(favorite), EndTurn, EndTurn, Attack(neos), Chain(favorite), Attack(neos)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", skyscraper), 1, "Skyscraper came from the Deck at the Battle Phase's start: {}", s.context());
    assert_eq!(s.count(1, "mzone", FILLER), 0, "two attacks, two Imps: {}", s.context());
    assert_eq!(s.lp(1), 8000 - (4500 - 1300) - (2500 - 1300), "4500 for the first attack, 2500 once Favorite Hero is gone: {}", s.context());
    assert_eq!(s.count(0, "grave", favorite), 1, "sent to the GY for the second attack: {}", s.context());
}

/// Favorite Hero: "Equip only to a Level 5 or higher "HERO" monster": Elemental HERO Avian (Level 3) is no target, and with no card
/// in the Field Zone Neos gains nothing.
#[test]
fn favorite_hero_equips_only_to_a_level_5_hero_and_gives_no_atk_without_a_field_spell() {
    let [favorite, neos, avian] = ["Favorite Hero", "Elemental HERO Neos", "Elemental HERO Avian"].map(card);
    let Some(mut s) = field(&[hand(0, favorite), mon(0, avian)]) else { return };
    let err = s.run(&[Activate(favorite)]).expect_err("Avian is Level 3");
    assert!(err.contains("never became possible"), "{err}");
    let Some(mut s) = field(&[hand(0, favorite), mon(0, neos), mon(0, avian)]) else { return };
    s.prefer(&[(0, neos)]);
    s.run(&[Activate(favorite)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, neos), Some(2500), "no Field Zone card: {}", s.context());
    assert_eq!(s.count(0, "szone", favorite), 1, "{}", s.context());
}

/// Magistery Alchemist (a Trap Card, Set at the start of the duel): "Banish 4 "HERO" monsters from your GY and/or face-up field, then target 1 "HERO" monster in your GY;
/// Special Summon it, ignoring its Summoning conditions. If you banished EARTH, WATER, FIRE, and WIND Attributes to activate this
/// effect, the monster's original ATK becomes doubled, also negate the effects of all face-up cards your opponent currently
/// controls." Clayman, Bubbleman, Burstinatrix and Avian are banished, Neos comes back with 5000 ATK and the opponent's Mystic
/// Plasma Zone (+500 ATK to DARK monsters) stops working: the Feral Imp is 1300 again, not 1800.
#[test]
fn magistery_alchemist_banishes_four_attributes_for_a_doubled_hero_and_negation() {
    let [alchemist, neos, clayman, bubble, burst, avian, plasma] = ["Magistery Alchemist", "Elemental HERO Neos",
        "Elemental HERO Clayman", "Elemental HERO Bubbleman", "Elemental HERO Burstinatrix", "Elemental HERO Avian", "Mystic Plasma Zone"].map(card);
    let spawns = [set(0, alchemist), grave(0, neos), grave(0, clayman), grave(0, bubble), grave(0, burst), grave(0, avian),
        szone(1, plasma), mon(1, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, clayman), (0, bubble), (0, burst), (0, avian), (0, neos)]);
    s.prefer_most(true);
    assert_eq!(s.attack_of(1, FILLER), Some(1800), "the Plasma Zone works before: {}", s.context());
    s.run(&[Activate(alchemist)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, neos), Some(5000), "{}", s.context());
    assert_eq!(
        [clayman, bubble, burst, avian].map(|c| s.count(0, "removed", c)), [1, 1, 1, 1], "{}", s.context());
    assert_eq!(s.attack_of(1, FILLER), Some(1300), "{}", s.context());
}

/// Magistery Alchemist: with 4 "HERO" monsters of fewer than all four Attributes (Clayman, Avian, Burstinatrix and Sparkman: no
/// WATER) Neos comes back with its printed 2500 ATK and the opponent's cards keep their effects.
#[test]
fn magistery_alchemist_without_all_four_attributes_neither_doubles_nor_negates() {
    let [alchemist, neos, clayman, sparkman, burst, avian, plasma] = ["Magistery Alchemist", "Elemental HERO Neos",
        "Elemental HERO Clayman", "Elemental HERO Sparkman", "Elemental HERO Burstinatrix", "Elemental HERO Avian", "Mystic Plasma Zone"].map(card);
    let spawns = [set(0, alchemist), grave(0, neos), grave(0, clayman), grave(0, sparkman), grave(0, burst), grave(0, avian),
        szone(1, plasma), mon(1, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, clayman), (0, sparkman), (0, burst), (0, avian), (0, neos)]);
    s.prefer_most(true);
    s.run(&[Activate(alchemist)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, neos), Some(2500), "{}", s.context());
    assert_eq!(s.count(0, "mzone", neos), 1, "{}", s.context());
    assert_eq!(s.attack_of(1, FILLER), Some(1800), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Crystal Beast
// ---------------------------------------------------------------------------------------------------------------

/// Rainbow Bridge: "Add 1 "Crystal" Spell/Trap from your Deck to your hand." Crystal Tree comes from the Deck.
#[test]
fn rainbow_bridge_adds_a_crystal_spell_or_trap_from_the_deck() {
    let [bridge, tree] = ["Rainbow Bridge", "Crystal Tree"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, bridge), deck(0, tree)])) else { return };
    s.prefer(&[(0, tree)]);
    s.run(&[Activate(bridge)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", tree), s.count(0, "deck", tree), s.count(0, "grave", bridge)), (1, 0, 1), "{}", s.context());
}

/// Rainbow Bridge of Salvation (a Trap Card): "If there are 2 or more different Monster Types among the Level 10 or higher
/// monsters on the field: Shuffle all cards except this one from both players' hands, fields, and GYs into the Deck, then each
/// player draws 5 cards." Blue-Eyes Ultimate Dragon (Dragon, Level 12) and Obelisk the Tormentor (Divine-Beast, Level 10) are on
/// the field: both fields and Graveyards are emptied, each player holds 5 new cards.
#[test]
fn rainbow_bridge_of_salvation_shuffles_everything_away_and_both_draw_five() {
    let [salvation, beud, obelisk] = ["Rainbow Bridge of Salvation", "Blue-Eyes Ultimate Dragon", "Obelisk the Tormentor"].map(card);
    let spawns = [set(0, salvation), mon(0, beud), mon(1, obelisk), grave(1, FILLER), grave(0, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    s.run(&[Activate(salvation)]).unwrap();
    clean(&s);
    assert_eq!((monsters(&s, 0), monsters(&s, 1)), (0, 0), "both Level 10+ monsters went into the Decks: {}", s.context());
    assert_eq!((s.count(0, "grave", FILLER), s.count(1, "grave", FILLER)), (0, 0), "{}", s.context());
    assert_eq!((hand_size(&s, 0), hand_size(&s, 1)), (5, 5), "{}", s.context());
    assert_eq!(s.count(0, "grave", salvation), 1, "{}", s.context());
}

/// Rainbow Bridge of Salvation: with only one Dragon on the field (one Monster Type) it cannot be activated.
#[test]
fn rainbow_bridge_of_salvation_needs_two_different_monster_types_among_level_10_or_higher_monsters() {
    let [salvation, beud] = ["Rainbow Bridge of Salvation", "Blue-Eyes Ultimate Dragon"].map(card);
    let Some(mut s) = field(&[set(0, salvation), mon(0, beud), mon(1, beud)]) else { return };
    let err = s.run(&[Activate(salvation)]).expect_err("both are Dragons");
    assert!(err.contains("never became possible"), "{err}");
    clean(&s);
}

/// Rainbow Bridge of Salvation: "You can banish this card from your GY; add 1 "Crystal Beast" monster and 1 Field Spell from your
/// Deck to your hand." Crystal Beast Ruby Carbuncle and Ancient City - Rainbow Ruins come to the hand; the Trap is banished.
#[test]
fn rainbow_bridge_of_salvation_banishes_itself_to_add_a_crystal_beast_and_a_field_spell() {
    let [salvation, ruby, ruins] = ["Rainbow Bridge of Salvation", "Crystal Beast Ruby Carbuncle", "Ancient City - Rainbow Ruins"].map(card);
    let Some(mut s) = field(&buried(&[grave(0, salvation), deck(0, ruby), deck(0, ruins)])) else { return };
    s.prefer(&[(0, ruby), (0, ruins)]);
    s.run(&[Activate(salvation)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", ruby), s.count(0, "hand", ruins), s.count(0, "removed", salvation)), (1, 1, 1), "{}", s.context());
}

/// Rainbow Bridge of the Heart: "During your Main Phase, you can Normal Summon 1 "Crystal Beast" monster, in addition to your
/// Normal Summon/Set." A Feral Imp and Ruby Carbuncle are both Normal Summoned in one turn; without the card the second is refused.
#[test]
fn rainbow_bridge_of_the_heart_gives_an_extra_normal_summon_for_a_crystal_beast() {
    let [heart, ruby] = ["Rainbow Bridge of the Heart", "Crystal Beast Ruby Carbuncle"].map(card);
    let Some(mut s) = field(&[hand(0, heart), hand(0, ruby)]) else { return };
    s.run(&[Activate(heart), Summon(FILLER)]).unwrap();
    assert!(can_summon(&s, ruby), "the extra Normal Summon is on offer: {}", s.context());
    s.run(&[Summon(ruby)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", FILLER), s.count(0, "mzone", ruby)), (1, 1), "{}", s.context());

    let Some(mut s) = field(&[hand(0, ruby)]) else { return };
    s.run(&[Summon(FILLER)]).unwrap();
    assert!(!can_summon(&s, ruby), "one Normal Summon a turn without the Bridge: {}", s.context());
}

/// Rainbow Bridge of the Heart: "During your Main Phase: You can destroy 1 "Crystal Beast" card you control or in your hand, and
/// if you do, add 1 "Crystal" Spell/Trap from your Deck to your hand." and "If a "Crystal Beast" card(s) is placed in your Spell
/// & Trap Zone, even during the Damage Step: You can target 1 card your opponent controls; return both that card and this card to
/// the hand." Ruby Carbuncle is destroyed, Crystal Tree is added, Ruby is placed in the Spell & Trap Zone (its own effect) and
/// the opponent's Feral Imp and the Heart go back to the hands.
#[test]
fn rainbow_bridge_of_the_heart_destroys_a_crystal_beast_searches_and_bounces() {
    let [heart, ruby, tree] = ["Rainbow Bridge of the Heart", "Crystal Beast Ruby Carbuncle", "Crystal Tree"].map(card);
    let Some(mut s) = field(&buried(&[szone(0, heart), mon(0, ruby), deck(0, tree), mon(1, FILLER)])) else { return };
    s.prefer(&[(0, ruby), (0, tree), (1, FILLER)]);
    let imps = hand_size(&s, 1);
    s.run(&[Activate(heart), Chain(ruby), Chain(heart)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", tree), 1, "{}", s.context());
    assert_eq!(s.count(0, "szone", ruby), 1, "Ruby Carbuncle was placed in the Spell & Trap Zone: {}", s.context());
    assert_eq!((s.count(0, "hand", heart), s.count(0, "szone", heart)), (1, 0), "{}", s.context());
    assert_eq!((monsters(&s, 1), hand_size(&s, 1)), (0, imps + 1), "the opponent's Imp returned to the hand: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Volcanic
// ---------------------------------------------------------------------------------------------------------------

/// Fire Ejection: "Send 1 Pyro monster from your Deck to the GY, then, if you sent a "Volcanic" monster to the GY, you can apply 1
/// of these effects. Inflict damage to your opponent equal to its Level x 100." Volcanic Rocket (Level 4) goes to the Graveyard
/// and the opponent takes 400.
#[test]
fn fire_ejection_sends_a_volcanic_pyro_and_inflicts_damage_by_its_level() {
    let [ejection, rocket] = ["Fire Ejection", "Volcanic Rocket"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, ejection), deck(0, rocket)])) else { return };
    s.prefer(&[(0, rocket)]);
    s.choose_options(&[0]);
    s.run(&[Activate(ejection)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", rocket), 1, "{}", s.context());
    assert_eq!(s.lp(1), 8000 - 400, "{}", s.context());
}

/// Fire Ejection: "Special Summon 1 "Bomb Token" (Pyro/FIRE/Level 1/ATK 1000/DEF 1000) to your opponent's field. Each time 1 is
/// destroyed, its controller takes 500 damage." The second option puts a Bomb Token on the opponent's field and no damage is dealt.
#[test]
fn fire_ejection_can_give_the_opponent_a_bomb_token_instead() {
    let [ejection, rocket] = ["Fire Ejection", "Volcanic Rocket"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, ejection), deck(0, rocket)])) else { return };
    s.prefer(&[(0, rocket)]);
    s.choose_options(&[1]);
    s.run(&[Activate(ejection)]).unwrap();
    clean(&s);
    assert_eq!((monsters(&s, 1), monsters(&s, 0), s.lp(1)), (1, 0, 8000), "{}", s.context());
    assert_eq!(s.count(0, "grave", rocket), 1, "{}", s.context());
}

/// Fire Ejection: a Pyro that is not a "Volcanic" monster (Molten Zombie) is only sent to the Graveyard: no damage, no token.
#[test]
fn fire_ejection_only_sends_a_pyro_that_is_not_volcanic() {
    let [ejection, zombie] = ["Fire Ejection", "Molten Zombie"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, ejection), deck(0, zombie)])) else { return };
    s.prefer(&[(0, zombie)]);
    s.choose_options(&[0]);
    s.run(&[Activate(ejection)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", zombie), s.lp(1), monsters(&s, 1)), (1, 8000, 0), "{}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Allure Queen
// ---------------------------------------------------------------------------------------------------------------

/// Allure Palace (a Field Spell): "Spellcaster monsters you control gain 500 ATK/DEF." Lumina, Lightsworn Summoner (Spellcaster,
/// 1000/1000) is 1500; Jain, Lightsworn Paladin (a Warrior) is not.
#[test]
fn allure_palace_gives_spellcasters_500_atk() {
    let [palace, lumina, jain] = ["Allure Palace", "Lumina, Lightsworn Summoner", "Jain, Lightsworn Paladin"].map(card);
    let Some(mut s) = field(&[szone(0, palace), mon(0, lumina), mon(0, jain)]) else { return };
    s.run(&[EndTurn]).unwrap();
    clean(&s);
    assert_eq!((s.attack_of(0, lumina), s.attack_of(0, jain)), (Some(1500), Some(1800)), "{}", s.context());
}

/// Allure Palace: "You can send 1 card from your hand to the GY; add to your hand or Special Summon to your opponent's field, 1
/// "Allure Queen" monster from your Deck." The first time Allure Queen LV3 is added to the hand, the second time it is Special
/// Summoned to the opponent's field.
#[test]
fn allure_palace_adds_an_allure_queen_or_special_summons_it_to_the_opponents_field() {
    let [palace, queen] = ["Allure Palace", "Allure Queen LV3"].map(card);
    let Some(mut s) = field(&buried(&[szone(0, palace), deck(0, queen), deck(0, queen)])) else { return };
    s.prefer(&[(0, FILLER)]);
    s.choose_options(&[0, 1]);
    s.run(&[Activate(palace)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", queen), s.count(0, "grave", FILLER)), (1, 1), "{}", s.context());
    s.run(&[Activate(palace)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "mzone", queen), 1, "Special Summoned to the opponent's field: {}", s.context());
    assert_eq!(s.count(0, "mzone", queen), 0, "{}", s.context());
}

/// Allure Palace: ""Allure Queen" Effect Monsters you control gain this effect. You can send this card equipped with a card(s) by
/// its own effect to the GY; Special Summon 1 Spellcaster monster with 1500 or less ATK from your hand or Deck." Allure Queen LV3
/// equips the opponent's Elemental HERO Avian (Level 3) with its own effect, then is sent to the GY (the equip card goes with it)
/// to Special Summon Lumina from the hand.
#[test]
fn allure_palace_lets_an_allure_queen_with_an_equip_send_itself_to_special_summon_a_spellcaster() {
    let [palace, queen, avian, lumina] =
        ["Allure Palace", "Allure Queen LV3", "Elemental HERO Avian", "Lumina, Lightsworn Summoner"].map(card);
    let Some(mut s) = field(&[szone(0, palace), mon(0, queen), hand(0, lumina), mon(1, avian)]) else { return };
    s.run(&[Activate(queen)]).unwrap();
    assert_eq!(s.count(1, "mzone", avian), 0, "Avian is equipped to the Queen: {}", s.context());
    s.run(&[Activate(queen)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", queen), s.count(0, "mzone", lumina)), (1, 1), "{}", s.context());
    assert_eq!(s.count(1, "grave", avian), 1, "{}", s.context());
}

/// Allure Dance (a Continuous Spell): "When this card is activated: You can add 1 "Allure Queen" monster or 1 "Allure Palace"
/// from your Deck to your hand." Allure Palace comes from a Deck that also holds an Allure Queen.
#[test]
fn allure_dance_adds_an_allure_queen_or_allure_palace_when_activated() {
    let [dance, palace, queen] = ["Allure Dance", "Allure Palace", "Allure Queen LV3"].map(card);
    let Some(mut s) = field(&buried(&[hand(0, dance), deck(0, queen), deck(0, palace)])) else { return };
    s.prefer(&[(0, palace)]);
    s.run(&[Activate(dance)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", palace), s.count(0, "hand", queen), s.count(0, "szone", dance)), (1, 0, 1), "{}", s.context());
}

/// Allure Dance: "You can send 1 other Spell/Trap you control to the GY; Special Summon as many "Allure Queen" monsters with
/// different names as possible from your GY." Allure Queen LV3, Allure Queen LV5 and Chaos Allure Queen (all different names) are in
/// the Graveyard; a Set Dark Hole is sent and all three are Special Summoned.
#[test]
fn allure_dance_special_summons_every_allure_queen_with_a_different_name_from_the_graveyard() {
    let [dance, lv3, lv5, chaos, dark_hole] =
        ["Allure Dance", "Allure Queen LV3", "Allure Queen LV5", "Chaos Allure Queen", "Dark Hole"].map(card);
    let spawns = [szone(0, dance), set(0, dark_hole), grave(0, lv3), grave(0, lv3), grave(0, lv5), grave(0, chaos)];
    let Some(mut s) = field(&spawns) else { return };
    s.run(&[Activate(dance)]).unwrap();
    clean(&s);
    assert_eq!([lv3, lv5, chaos].map(|c| s.count(0, "mzone", c)), [1, 1, 1], "{}", s.context());
    assert_eq!((s.count(0, "grave", lv3), s.count(0, "grave", dark_hole)), (1, 1), "the second LV3 stays: {}", s.context());
}

// ---------------------------------------------------------------------------------------------------------------
// Gladiator Beast, Frog, Silent Swordsman, Lightsworn
// ---------------------------------------------------------------------------------------------------------------

/// Test Bear: "You can Tribute this card, then shuffle 1 "Gladiator Beast" monster from your hand or face-up field into the
/// Deck/Extra Deck; Special Summon up to 2 "Gladiator Beast" monsters from your Deck." Bestiari goes back, Laquari and Dimacari
/// come from the Deck. Then "If you control a "Gladiator Beast" monster Special Summoned from the Deck/Extra Deck, you can Special
/// Summon this card (from your hand)": the second Test Bear in the hand comes (in turn 1, once per turn).
#[test]
fn test_bear_summons_two_gladiator_beasts_and_is_itself_summoned_beside_one() {
    let [bear, bestiari, laquari, dimacari] =
        ["Test Bear", "Gladiator Beast Bestiari", "Gladiator Beast Laquari", "Gladiator Beast Dimacari"].map(card);
    let spawns = buried(&[mon(0, bear), hand(0, bear), hand(0, bestiari), deck(0, laquari), deck(0, dimacari)]);
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, laquari), (0, dimacari), (0, bestiari)]);
    s.prefer_most(true);
    s.run(&[Activate(bear)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", laquari), s.count(0, "mzone", dimacari)), (1, 1), "{}", s.context());
    assert_eq!((s.count(0, "mzone", bear), s.count(0, "hand", bestiari), s.count(0, "grave", bear)), (0, 0, 1), "{}", s.context());
    s.run(&[SpSummon(bear)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", bear), 1, "{}", s.context());
}

/// Test Bear: without a "Gladiator Beast" Special Summoned from the Deck or Extra Deck it cannot be Special Summoned from the hand.
#[test]
fn test_bear_needs_a_gladiator_beast_summoned_from_the_deck() {
    let [bear, bestiari] = ["Test Bear", "Gladiator Beast Bestiari"].map(card);
    let Some(mut s) = field(&[hand(0, bear), mon(0, bestiari)]) else { return };
    let err = s.run(&[SpSummon(bear)]).expect_err("Bestiari was not Special Summoned from the Deck");
    assert!(err.contains("never became possible"), "{err}");
    clean(&s);
}

/// Tradetoad: "Once per turn, you can Tribute 1 Aqua-Type monster to select 1 "Frog" monster in your Graveyard, except "Frog the
/// Jam". Special Summon that monster from your Graveyard." Tradetoad itself is the Aqua monster Tributed (the choice takes the
/// first on offer) and Des Frog returns from the Graveyard.
#[test]
fn tradetoad_tributes_an_aqua_monster_to_special_summon_a_frog_from_the_graveyard() {
    let [toad, frog] = ["Tradetoad", "Des Frog"].map(card);
    let Some(mut s) = field(&[mon(0, toad), grave(0, frog)]) else { return };
    s.run(&[Activate(toad)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", frog), s.count(0, "grave", frog), s.count(0, "grave", toad)), (1, 0, 1), "{}", s.context());
    assert_eq!(s.count(0, "mzone", toad), 0, "{}", s.context());
}

/// Silent Sword Slash: "Target 1 "Silent Swordsman" monster you control; that monster you control gains 1500 ATK and DEF ...".
/// Silent Swordsman LV3 (1000/1000) is 2500: in turn 3 it attacks the opponent's Feral Imp (1300), destroys it and 1200 damage
/// is dealt, which a 1000 ATK monster could not do.
#[test]
fn silent_sword_slash_gives_a_silent_swordsman_1500_atk() {
    let [slash, swordsman] = ["Silent Sword Slash", "Silent Swordsman LV3"].map(card);
    let Some(mut s) = field(&[hand(0, slash), mon(0, swordsman), mon(1, FILLER)]) else { return };
    s.run_both([&[EndTurn, EndTurn, Activate(slash), Attack(swordsman)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, swordsman), Some(2500), "{}", s.context());
    assert_eq!(monsters(&s, 1), 0, "the 2500 ATK Swordsman destroyed the Imp: {}", s.context());
    assert_eq!(s.lp(1), 8000 - (2500 - 1300), "{}", s.context());
}

/// Silent Sword Slash: "You can banish this card from your Graveyard; add 1 "Silent Swordsman" monster from your Deck to your
/// hand." Silent Swordsman LV5 comes from the Deck.
#[test]
fn silent_sword_slash_banishes_itself_to_add_a_silent_swordsman() {
    let [slash, lv5] = ["Silent Sword Slash", "Silent Swordsman LV5"].map(card);
    let Some(mut s) = field(&buried(&[grave(0, slash), deck(0, lv5)])) else { return };
    s.prefer(&[(0, lv5)]);
    s.run(&[Activate(slash)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", lv5), s.count(0, "removed", slash)), (1, 1), "{}", s.context());
}

/// Twilight Eraser (a Trap Card): "If you control 2 or more "Lightsworn" monsters with the same Type but different names: Banish 2
/// "Lightsworn" monsters from your GY, then target 2 cards on the field; banish them." Lyla and Lumina (Spellcasters) are on the
/// field, Jain and Garoth are banished from the Graveyard and both of the opponent's Feral Imps are banished.
#[test]
fn twilight_eraser_banishes_two_lightsworn_from_the_graveyard_and_two_cards_on_the_field() {
    let [eraser, lyla, lumina, jain, garoth] = ["Twilight Eraser", "Lyla, Lightsworn Sorceress", "Lumina, Lightsworn Summoner",
        "Jain, Lightsworn Paladin", "Garoth, Lightsworn Warrior"].map(card);
    let spawns = [set(0, eraser), mon(0, lyla), mon(0, lumina), grave(0, jain), grave(0, garoth), mon(1, FILLER), mon(1, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    s.prefer(&[(0, jain), (0, garoth), (1, FILLER)]);
    s.prefer_most(true);
    s.run(&[Activate(eraser)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", jain), s.count(0, "removed", garoth)), (1, 1), "{}", s.context());
    assert_eq!((monsters(&s, 1), s.count(1, "removed", FILLER)), (0, 2), "{}", s.context());
    assert_eq!((s.count(0, "mzone", lyla), s.count(0, "mzone", lumina)), (1, 1), "{}", s.context());
}

/// Twilight Eraser: needs two "Lightsworn" monsters of the same Type with different names: Lyla (Spellcaster) and Jain (Warrior)
/// do not do.
#[test]
fn twilight_eraser_needs_two_lightsworn_of_one_type() {
    let [eraser, lyla, jain, garoth, wulf] = ["Twilight Eraser", "Lyla, Lightsworn Sorceress", "Jain, Lightsworn Paladin",
        "Garoth, Lightsworn Warrior", "Wulf, Lightsworn Beast"].map(card);
    let spawns = [set(0, eraser), mon(0, lyla), mon(0, wulf), grave(0, jain), grave(0, garoth), mon(1, FILLER), mon(1, FILLER)];
    let Some(mut s) = field(&spawns) else { return };
    let err = s.run(&[Activate(eraser)]).expect_err("a Spellcaster and a Beast-Warrior");
    assert!(err.contains("never became possible"), "{err}");
    clean(&s);
}

/// Twilight Eraser: "If this card is sent from the Deck to the GY by a "Lightsworn" monster's effect: You can Special Summon 1
/// "Lightsworn" monster from your hand." Lumina sends the top 3 cards of the Deck to the Graveyard in the End Phase, the Eraser
/// among them, and Garoth comes from the hand.
#[test]
fn twilight_eraser_special_summons_a_lightsworn_when_a_lightsworn_mills_it() {
    let [eraser, lumina, garoth] = ["Twilight Eraser", "Lumina, Lightsworn Summoner", "Garoth, Lightsworn Warrior"].map(card);
    let Some(mut s) = field(&buried(&[mon(0, lumina), hand(0, garoth), deck(0, eraser)])) else { return };
    s.run_both([&[EndTurn, Chain(eraser)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "grave", eraser), 1, "milled by Lumina: {}", s.context());
    assert_eq!(s.count(0, "mzone", garoth), 1, "{}", s.context());
}

/// Millennium-Eyes Illusionist beside Allure Queen LV3 (a fix, not a batch card): "You can discard this card, then target 1
/// Effect Monster your opponent controls; equip that Effect Monster to 1 "Eyes Restrict" Fusion Monster or "Thousand-Eyes
/// Restrict" you control." Looking for a monster to equip to, the Illusionist asks each of team 0's monsters for its equip effect,
/// Allure Queen LV3's too, whose condition upstream read a player the core doesn't pass there: a Lua error (the per-card fuzz,
/// 2026-12-08, with Allure Palace). Our override (`engine/overrides/c87257460.lua`, LV5 and LV7 alike) reads the card's
/// controller: team 1's Marauding Captain is equipped to Thousand-Eyes Restrict.
#[test]
fn millennium_eyes_illusionist_looks_past_allure_queen_lv3_without_a_lua_error() {
    let [illusionist, restrict, queen, captain] =
        ["Millennium-Eyes Illusionist", "Thousand-Eyes Restrict", "Allure Queen LV3", "Marauding Captain"].map(card);
    let Some(mut s) = field(&[hand(0, illusionist), mon(0, restrict), mon(0, queen), mon(1, captain)]) else { return };
    s.prefer(&[(1, captain), (0, restrict)]);
    s.run(&[Activate(illusionist)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", illusionist), s.count(1, "mzone", captain)), (1, 0), "{}", s.context());
    assert_eq!(s.count(0, "szone", captain), 1, "equipped to Thousand-Eyes Restrict: {}", s.context());
}
