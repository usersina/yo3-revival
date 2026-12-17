//! More plays for the older decks, second part (rows 8194-8212 of engine/added/cards.tsv, 2026-12-17): the Magician Girls, the
//! Dinosaurs' and Insects' newer cards, and ten staples. Each effect goes through the real core with both seats' client
//! models checked after every step.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: a Level 4 Beast-Warrior, 2000/100, no effect
const MUMMY: u16 = 5420; // Giant Axe Mummy: Level 5, 1700/2000
const NITRO: u16 = 7700; // Nitro Synchron: a Level 2 Tuner
const ENVOY: u16 = 5835; // Black Luster Soldier - Envoy of the Beginning: banishes a monster once a turn
const TRIBUTE_TO_THE_DOOMED: u16 = 4856; // discard 1 card; target 1 monster on the field; destroy it
const DARK_MAGICIAN: u16 = 4041;
const DARK_HOLE: u16 = 4342;
const CYBER_DRAGON: u16 = 6390; // Level 5, 2100: Special Summons itself from the hand against a monster
const FROSTOSAURUS: u16 = 6961; // a vanilla Level 6 Dinosaur
const GILASAURUS: u16 = 5256; // a Level 3 Dinosaur
const URABY: u16 = 4086; // a vanilla Level 4 Dinosaur
const BASIC_INSECT: u16 = 4056; // a vanilla Level 2 Insect
const SOGEN: u16 = 4339; // a Field Spell

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// Team 0's Deck has `bottom` at its very bottom (out of the opening hand and the first draws); `extra` is each team's.
fn duel(anime: bool, bottom: &[u16], extra: [&[u16]; 2], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let mine: Vec<u16> = bottom.iter().copied().chain(std::iter::repeat_n(FILLER, 40 - bottom.len())).collect();
    let decks = [(&mine[..], extra[0]), (&[FILLER; 40][..], extra[1])];
    let start = if anime { Scenario::start_anime_field } else { Scenario::start_field };
    let mut s = start(&dir, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard takes Feral Imps
    Some(s)
}
fn printed(spawns: &[Spawn]) -> Option<Scenario> { duel(false, &[], [&[], &[]], spawns) }
fn field(anime: bool, spawns: &[Spawn]) -> Option<Scenario> { duel(anime, &[], [&[], &[]], spawns) }

fn offers(s: &Scenario, list: &str, cid: u16) -> bool {
    s.prompt()[list].as_array().is_some_and(|v| v.iter().any(|c| c["cid"] == cid))
}
fn deck(s: &Scenario, team: usize) -> u64 { s.state()[team]["deck"].as_u64().unwrap() }

/// Apple, Lemon and Chocolate Magician Girl: "if this card is targeted for an attack: You can Special Summon [a Spellcaster]
/// ..., then change the attack target to it, and if you do, the attacking monster's ATK becomes half its current ATK". Apple: a
/// Level 5 or lower one from the hand; Lemon: any from the hand; Chocolate: from the Graveyard. Printed and anime.
#[test]
fn magician_girls_call_a_spellcaster_into_the_attack() {
    let (dark_magician, skilled) = (DARK_MAGICIAN, card("Skilled Dark Magician"));
    for anime in [false, true] {
        for (girl, helper, lp) in [
            (card("Apple Magician Girl"), hand(0, skilled), 7100),       // 1900 over 1000
            (card("Lemon Magician Girl"), hand(0, dark_magician), 6500), // 2500 over 1000
            (card("Chocolate Magician Girl"), grave(0, dark_magician), 6500),
        ] {
            let caster = helper.cid;
            let Some(mut s) = field(anime, &[mon(0, girl), helper, mon(1, WARWOLF)]) else { return };
            s.prefer(&[(0, FILLER), (0, caster), (1, FILLER)]);
            s.run_both([&[EndTurn, Chain(girl)], &[Attack(WARWOLF)]]).unwrap();
            clean(&s);
            assert_eq!((s.lp(1), s.count(0, "mzone", girl), s.count(0, "mzone", caster), s.count(1, "grave", WARWOLF)), (lp, 1, 1, 1), "anime {anime} {girl}: {}", s.context());
        }
    }
}

/// Berry Magician Girl: "If this card is Normal Summoned: You can add 1 "Magician Girl" monster from your Deck to your hand";
/// targeted for an attack: "change this card's battle position, and if you do, Special Summon 1 "Magician Girl" monster".
#[test]
fn berry_magician_girl_searches_and_calls_another() {
    let (berry, girl) = (card("Berry Magician Girl"), card("Dark Magician Girl"));
    let Some(mut s) = duel(false, &[girl], [&[], &[]], &[hand(0, berry)]) else { return };
    s.run(&[Summon(berry), Chain(berry)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", girl), 1, "{}", s.context());
    let Some(mut s) = duel(false, &[girl], [&[], &[]], &[mon(0, berry), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(berry)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", girl), s.lp(0)), (1, 8000), "{}", s.context());
}

/// Apple Magician Girl destroyed: "target up to 3 other "Magician Girl" monsters with different names in your Graveyard; add
/// them to your hand". Lemon: "Tribute 1 "Magician Girl" monster ...; add 1 Spellcaster-Type monster from your Deck".
/// Chocolate: "discard 1 Spellcaster-Type monster; draw 1 card".
#[test]
fn magician_girls_refill_the_hand() {
    let (apple, lemon, chocolate) = (card("Apple Magician Girl"), card("Lemon Magician Girl"), card("Chocolate Magician Girl"));
    let (girl, dark_magician) = (card("Dark Magician Girl"), DARK_MAGICIAN);
    let Some(mut s) = printed(&[mon(0, apple), grave(0, girl), grave(0, chocolate), hand(0, DARK_HOLE)]) else { return };
    s.run(&[Activate(DARK_HOLE), Chain(apple)]).unwrap();
    clean(&s);
    assert!(s.count(0, "hand", girl) + s.count(0, "hand", chocolate) >= 1, "{}", s.context());

    let Some(mut s) = duel(false, &[dark_magician], [&[], &[]], &[mon(0, lemon), mon(0, girl)]) else { return };
    s.run(&[Activate(lemon)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", girl), s.count(0, "hand", dark_magician)), (1, 1), "{}", s.context());

    let Some(mut s) = printed(&[mon(0, chocolate), hand(0, dark_magician)]) else { return };
    let before = deck(&s, 0);
    s.run(&[Activate(chocolate)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", dark_magician), deck(&s, 0)), (1, before - 1), "{}", s.context());
}

/// Kiwi Magician Girl: discard it, and Magician Girls gain 300 for each differently named one on the field and in the
/// Graveyards (Dark Magician Girl and Kiwi itself: 600). On the field, the opponent can't target your Spellcasters.
#[test]
fn kiwi_magician_girl_strengthens_and_protects() {
    let (kiwi, girl) = (card("Kiwi Magician Girl"), card("Dark Magician Girl"));
    let Some(mut s) = printed(&[mon(0, girl), hand(0, kiwi)]) else { return };
    s.run(&[Activate(kiwi)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", kiwi), s.attack_of(0, girl)), (1, Some(2600)), "{}", s.context());
    for (monster, targeted) in [(kiwi, false), (MUMMY, true)] {
        let Some(mut s) = printed(&[mon(0, monster), hand(1, TRIBUTE_TO_THE_DOOMED)]) else { return };
        s.run_both_to([&[EndTurn], &[]], |p| p["type"] == 11 && p["player"] == 1).unwrap();
        assert_eq!(offers(&s, "activates", TRIBUTE_TO_THE_DOOMED), targeted, "{monster}: {}", s.context());
    }
}

/// Miscellaneousaurus: sent from the hand, "during this Main Phase, Dinosaur monsters you control are unaffected by your
/// opponent's activated effects"; from the Graveyard, "banish any number of Dinosaur monsters ...; Special Summon 1 Dinosaur
/// monster from your Deck with a Level equal to the total ..., but destroy it during the End Phase".
#[test]
fn miscellaneousaurus_protects_and_brings_a_dinosaur() {
    let misc = card("Miscellaneousaurus");
    let Some(mut s) = printed(&[mon(0, FROSTOSAURUS), hand(0, misc), hand(1, DARK_HOLE)]) else { return };
    s.run_both([&[EndTurn, Chain(misc)], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", FROSTOSAURUS), s.count(0, "grave", misc), s.count(1, "grave", DARK_HOLE)), (1, 1, 1), "{}", s.context());

    let fodder = [grave(0, misc), grave(0, URABY), grave(0, FROSTOSAURUS)];
    let Some(mut s) = duel(false, &[GILASAURUS], [&[], &[]], &fodder) else { return };
    s.run(&[Activate(misc)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", misc), s.count(0, "mzone", GILASAURUS)), (1, 1), "{}", s.context());
    s.run_both_to([&[EndTurn], &[]], |p| p["type"] == 11 && p["player"] == 1).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", GILASAURUS), 0, "{}", s.context());
}

/// Souleating Oviraptor: summoned, "take 1 Dinosaur monster from your Deck, and either add it to your hand or send it to the
/// GY"; "target 1 other Level 4 or lower Dinosaur monster on the field; destroy it, then Special Summon 1 Dinosaur monster
/// from your GY in Defense Position".
#[test]
fn souleating_oviraptor_fetches_and_revives_dinosaurs() {
    let ovi = card("Souleating Oviraptor");
    let Some(mut s) = duel(false, &[FROSTOSAURUS], [&[], &[]], &[hand(0, ovi)]) else { return };
    s.run(&[Summon(ovi), Chain(ovi)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", FROSTOSAURUS) + s.count(0, "grave", FROSTOSAURUS), 1, "{}", s.context());
    let Some(mut s) = printed(&[mon(0, ovi), mon(0, URABY), grave(0, FROSTOSAURUS)]) else { return };
    s.prefer(&[(0, FROSTOSAURUS), (0, URABY), (0, FILLER)]);
    s.run(&[Activate(ovi)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", URABY), s.count(0, "mzone", FROSTOSAURUS)), (1, 1), "{}", s.context());
}

/// Parasite Paranoid: "equip this card from your hand to that target"; sent to the Graveyard: "You can Special Summon 1 Level 7
/// or higher Insect monster from your hand, ignoring its Summoning conditions". Metamorphosed Insect Queen then makes a Token
/// in the End Phase.
#[test]
fn parasite_paranoid_hatches_the_insect_queen() {
    let (parasite, queen) = (card("Parasite Paranoid"), card("Metamorphosed Insect Queen"));
    let Some(mut s) = printed(&[hand(0, parasite), hand(0, queen), hand(0, DARK_HOLE), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(parasite)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", parasite), 1, "{}", s.context());
    s.run(&[Activate(DARK_HOLE), Chain(parasite)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(0, "mzone", queen)), (1, 1), "{}", s.context());
    s.run_both_to([&[EndTurn, Chain(queen)], &[]], |p| p["type"] == 11 && p["player"] == 1).unwrap();
    clean(&s);
    assert_eq!(s.state()[0]["mzone"].as_array().map(|v| v.iter().filter(|c| c["cid"].is_number() || c["code"].is_number()).count()), Some(2), "a Token beside the queen: {}", s.context());
}

/// Metamorphosed Insect Queen: with another Insect on the field yours can't be targeted or destroyed by the opponent's card
/// effects; after its attack, "You can Tribute 1 monster; this card can attack an opponent's monster again in a row".
#[test]
fn metamorphosed_insect_queen_guards_insects_and_attacks_again() {
    let queen = card("Metamorphosed Insect Queen");
    let Some(mut s) = printed(&[mon(0, queen), mon(0, BASIC_INSECT), hand(1, DARK_HOLE), hand(1, TRIBUTE_TO_THE_DOOMED)]) else { return };
    s.run_both([&[EndTurn], &[Activate(DARK_HOLE)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", queen), s.count(0, "mzone", BASIC_INSECT), s.count(1, "grave", DARK_HOLE)), (1, 1, 1), "{}", s.context());
    assert!(!offers(&s, "activates", TRIBUTE_TO_THE_DOOMED), "{}", s.context());

    let Some(mut s) = printed(&[mon(0, queen), mon(0, BASIC_INSECT), mon(1, WARWOLF), mon(1, MUMMY)]) else { return };
    s.run_both([&[EndTurn, Attack(queen), Chain(queen), Attack(queen)], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "mzone", WARWOLF) + s.count(1, "mzone", MUMMY), s.count(0, "grave", BASIC_INSECT)), (0, 1), "{}", s.context());
}

/// Kuribandit: "During the End Phase, if this card was Normal Summoned this turn: You can Tribute this card; excavate the top 5
/// cards of your Deck, you can add 1 excavated Spell/Trap to your hand, also send the remaining cards to the GY." Five
/// monsters: all to the Graveyard. Printed and anime.
#[test]
fn kuribandit_digs_five_cards() {
    let bandit = card("Kuribandit");
    for anime in [false, true] {
        let Some(mut s) = field(anime, &[hand(0, bandit)]) else { return };
        let before = deck(&s, 0);
        s.run_both_to([&[Summon(bandit), EndTurn, Chain(bandit)], &[]], |p| p["type"] == 11 && p["player"] == 1).unwrap();
        clean(&s);
        assert_eq!((s.count(0, "grave", bandit), deck(&s, 0)), (1, before - 5), "anime {anime}: {}", s.context());
    }
}

/// Fencing Fire Ferret: destroyed and sent to the Graveyard, it destroys a face-up monster of the opponent's and deals 500.
#[test]
fn fencing_fire_ferret_takes_one_with_it() {
    let ferret = card("Fencing Fire Ferret");
    let Some(mut s) = printed(&[mon(0, ferret), hand(0, TRIBUTE_TO_THE_DOOMED), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, ferret), (1, WARWOLF), (0, FILLER)]);
    s.run(&[Activate(TRIBUTE_TO_THE_DOOMED)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", ferret), s.count(1, "grave", WARWOLF), s.lp(1)), (1, 1, 7500), "{}", s.context());
}

/// Fire Formation - Tenki: a Level 4 or lower Beast-Warrior from the Deck, and 100 ATK for yours while it stays.
#[test]
fn tenki_searches_and_strengthens_beast_warriors() {
    let (tenki, ferret) = (card("Fire Formation - Tenki"), card("Fencing Fire Ferret"));
    let Some(mut s) = duel(false, &[DARK_MAGICIAN, WARWOLF], [&[], &[]], &[hand(0, tenki), mon(0, WARWOLF), hand(0, ferret)]) else { return };
    s.run(&[Activate(tenki)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", WARWOLF), s.attack_of(0, WARWOLF), s.count(0, "szone", tenki)), (1, Some(2100), 1), "{}", s.context());
}

/// Leo, the Keeper of the Sacred Tree: "Your opponent cannot target this card with card effects, except during your Main Phase 2."
#[test]
fn leo_is_out_of_reach() {
    let leo = card("Leo, the Keeper of the Sacred Tree");
    for (monster, targeted) in [(leo, false), (MUMMY, true)] {
        let Some(mut s) = printed(&[mon(0, monster), hand(1, TRIBUTE_TO_THE_DOOMED)]) else { return };
        s.run_both_to([&[EndTurn], &[]], |p| p["type"] == 11 && p["player"] == 1).unwrap();
        clean(&s);
        assert_eq!(offers(&s, "activates", TRIBUTE_TO_THE_DOOMED), targeted, "{monster}: {}", s.context());
    }
}

/// Star Eater (Level 11: 2 + 3 + 6): "If this card attacks, it is unaffected by other card effects until the end of the Damage
/// Step": Mirror Force resolves and it stays.
#[test]
fn star_eater_attacks_through_mirror_force() {
    let (eater, mirror) = (card("Star Eater"), card("Mirror Force"));
    let board = [mon(0, NITRO), mon(0, GILASAURUS), mon(0, FROSTOSAURUS), set(1, mirror)];
    let Some(mut s) = duel(false, &[], [&[eater], &[]], &board) else { return };
    s.run_both([&[SpSummon(eater), EndTurn, Attack(eater)], &[EndTurn, ChainOnAttack(mirror)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", eater), s.count(1, "grave", mirror), s.lp(1)), (1, 1, 4800), "{}", s.context());
}

/// Black Rose Moonlight Dragon: "a Level 5 or higher monster(s) is Special Summoned to your opponent's side of the field: Target
/// 1 Special Summoned monster your opponent controls; return that target to the hand." Printed and anime.
#[test]
fn black_rose_moonlight_dragon_sends_back_a_special_summon() {
    let moon = card("Black Rose Moonlight Dragon");
    for anime in [false, true] {
        let Some(mut s) = field(anime, &[mon(0, moon), hand(1, CYBER_DRAGON)]) else { return };
        s.run_both([&[EndTurn], &[SpSummon(CYBER_DRAGON)]]).unwrap();
        clean(&s);
        assert_eq!((s.count(1, "mzone", CYBER_DRAGON), s.count(1, "hand", CYBER_DRAGON)), (0, 1), "anime {anime}: {}", s.context());
    }
}

/// Ancient Pixie Dragon: "After resolving a Field Spell Card that was activated during your turn: Draw 1 card", and with a
/// Field Spell face-up, "target 1 face-up Attack Position monster on the field; destroy that target". Printed and anime.
#[test]
fn ancient_pixie_dragon_lives_on_field_spells() {
    let pixie = card("Ancient Pixie Dragon");
    for anime in [false, true] {
        let Some(mut s) = field(anime, &[mon(0, pixie), hand(0, SOGEN), mon(1, WARWOLF)]) else { return };
        s.prefer(&[(1, WARWOLF), (0, FILLER)]);
        assert!(!offers(&s, "activates", pixie), "{}", s.context());
        let before = deck(&s, 0);
        s.run(&[Activate(SOGEN)]).unwrap();
        clean(&s);
        assert_eq!(deck(&s, 0), before - 1, "anime {anime}: {}", s.context());
        s.run(&[Activate(pixie)]).unwrap();
        clean(&s);
        assert_eq!((s.count(1, "grave", WARWOLF), s.count(0, "mzone", pixie)), (1, 1), "anime {anime}: {}", s.context());
    }
}

/// Angel of Zera: "During the Standby Phase of the next turn after this card was banished: Special Summon this banished card."
/// The opponent's Envoy of the Beginning banishes it; it is back on the next turn.
#[test]
fn angel_of_zera_returns_from_banishment() {
    let zera = card("Angel of Zera");
    let Some(mut s) = duel(false, &[], [&[zera], &[]], &[mon(0, NITRO), mon(0, FROSTOSAURUS), mon(1, ENVOY)]) else { return };
    s.prefer(&[(0, zera), (0, FILLER), (1, FILLER)]);
    s.run_both([&[SpSummon(zera), EndTurn], &[Activate(ENVOY)]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "removed", zera), 1, "{}", s.context());
    s.run_both_to([&[], &[EndTurn]], |p| p["type"] == 11 && p["player"] == 0).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", zera), 1, "{}", s.context());
}

/// Lost Wind: "Target 1 face-up Special Summoned monster on the field; negate its effects, also its original ATK is halved", and
/// from the Graveyard, a Special Summon from the opponent's Extra Deck Sets it again. Printed and anime.
#[test]
fn lost_wind_weakens_and_comes_back() {
    let (wind, coral) = (card("Lost Wind"), card("Coral Dragon"));
    for anime in [false, true] {
        let Some(mut s) = field(anime, &[mon(0, MUMMY), set(0, wind), hand(1, CYBER_DRAGON)]) else { return };
        s.run_both([&[EndTurn, Chain(wind)], &[SpSummon(CYBER_DRAGON)]]).unwrap();
        clean(&s);
        assert_eq!((s.attack_of(1, CYBER_DRAGON), s.count(0, "grave", wind)), (Some(1050), 1), "anime {anime}: {}", s.context());
    }
    let Some(mut s) = duel(false, &[], [&[], &[coral]], &[grave(0, wind), mon(1, NITRO), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(wind)], &[SpSummon(coral)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "mzone", coral), s.count(0, "szone", wind)), (1, 1), "{}", s.context());
}

/// Backup Squad: "Each time you take 1000 or more damage by your opponent's card effect or their monster's attack: Draw 1 card
/// for every 1000 damage you took." 2000 damage, 2 cards.
#[test]
fn backup_squad_draws_for_the_damage() {
    let squad = card("Backup Squad");
    let Some(mut s) = printed(&[spell(0, squad), mon(1, WARWOLF)]) else { return };
    let before = deck(&s, 0);
    s.run_both([&[EndTurn], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), deck(&s, 0)), (6000, before - 2), "{}", s.context());
}
