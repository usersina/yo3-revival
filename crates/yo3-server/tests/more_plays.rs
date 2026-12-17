//! Cards that give the older decks more to do (rows 8150-8193 of engine/added/cards.tsv, 2026-12-17): tribute and God plays,
//! Normal Summons that bring a partner, Chaos and Dragon revivals, Synchro Monsters any deck can make, and answers from the
//! hand or the field. Each effect goes through the real core with both seats' client models checked after every step.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::ocg::{Response, resp};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const MUMMY: u16 = 5420; // Giant Axe Mummy: Level 5, 1700/2000
const NITRO: u16 = 7700; // Nitro Synchron: a Level 2 Tuner
const ENVOY: u16 = 5835; // Black Luster Soldier - Envoy of the Beginning: Level 8, 3000 ATK, banishes a monster once a turn
const POT_OF_GREED: u16 = 4844;
const TRIBUTE_TO_THE_DOOMED: u16 = 4856; // discard 1 card; target 1 monster on the field; destroy it
const BANNER_OF_COURAGE: u16 = 5538; // a Continuous Spell

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }
fn spell(team: u32, cid: u16) -> Spawn { Spawn { team, place: Spell, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

/// Team 0's Deck has `bottom` at its very bottom (out of the opening hand and the first draws).
fn duel(anime: bool, bottom: &[u16], extra: &[u16], spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let mine: Vec<u16> = bottom.iter().copied().chain(std::iter::repeat_n(FILLER, 40 - bottom.len())).collect();
    let decks = [(&mine[..], extra), (&[FILLER; 40][..], &[][..])];
    let start = if anime { Scenario::start_anime_field } else { Scenario::start_field };
    let mut s = start(&dir, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]); // the hand-size discard takes Feral Imps
    Some(s)
}
fn printed(spawns: &[Spawn]) -> Option<Scenario> { duel(false, &[], &[], spawns) }
fn anime(spawns: &[Spawn]) -> Option<Scenario> { duel(true, &[], &[], spawns) }

/// Whether the idle prompt now offers this card in that list.
fn offers(s: &Scenario, list: &str, cid: u16) -> bool {
    s.prompt()[list].as_array().is_some_and(|v| v.iter().any(|c| c["cid"] == cid))
}


/// The True Name: "Declare 1 card name; excavate the top card of your Deck, and if it is the declared card, add it to your
/// hand, then you can add to your hand, or Special Summon, 1 DIVINE monster from your Deck. Otherwise, send it to the GY."
#[test]
fn the_true_name_brings_a_god_for_the_right_name() {
    let (name, obelisk) = (card("The True Name"), card("Obelisk the Tormentor"));
    for (declared, right) in [(FILLER, true), (WARWOLF, false)] {
        let Some(mut s) = duel(false, &[obelisk], &[], &[hand(0, name)]) else { return };
        s.declare_card(Some(declared));
        s.run_to(&[Activate(name)], |p| p["type"] == 13).unwrap();
        if right {
            assert_eq!(s.prompt()["type"], 13, "asked whether to take a DIVINE monster: {}", s.context());
            s.respond(Response::yes(resp::YESNO, true).json()).unwrap();
            s.run(&[]).unwrap();
        }
        clean(&s);
        let got = s.count(0, "hand", obelisk) + s.count(0, "mzone", obelisk);
        assert_eq!((got, s.count(0, "grave", FILLER)), (right as usize, !right as usize), "{}", s.context());
    }
}

/// Card Advance: "You can Tribute Summon 1 monster in addition to your Normal Summon/Set this turn."
#[test]
fn card_advance_gives_a_tribute_summon_beside_the_normal_one() {
    let advance = card("Card Advance");
    let Some(mut s) = printed(&[hand(0, advance), hand(0, WARWOLF), hand(0, MUMMY)]) else { return };
    s.prefer(&[(0, WARWOLF), (0, FILLER)]);
    s.run(&[Activate(advance), Summon(WARWOLF), Summon(MUMMY)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", MUMMY), s.count(0, "grave", WARWOLF)), (1, 1), "{}", s.context());
}

/// Illusory Snatcher: "When you Tribute Summon a monster: You can Special Summon this card from your hand, and if you do, the
/// Type, Attribute, and Level of this card become the same as that face-up Tribute Summoned monster."
#[test]
fn illusory_snatcher_follows_a_tribute_summon() {
    let snatcher = card("Illusory Snatcher");
    let Some(mut s) = printed(&[hand(0, snatcher), hand(0, MUMMY), mon(0, WARWOLF)]) else { return };
    s.run(&[Summon(MUMMY), Chain(snatcher)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", snatcher), s.level_of(0, snatcher)), (1, Some(5)), "{}", s.context());
}

/// Eidos the Underworld Squire: "If this card is Normal or Special Summoned: During your Main Phase this turn, you can Tribute
/// Summon 1 monster, in addition to your Normal Summon/Set."
#[test]
fn eidos_is_tributed_the_turn_it_is_summoned() {
    let eidos = card("Eidos the Underworld Squire");
    let Some(mut s) = printed(&[hand(0, eidos), hand(0, MUMMY)]) else { return };
    s.prefer(&[(0, eidos)]);
    s.run(&[Summon(eidos), Summon(MUMMY)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", MUMMY), s.count(0, "grave", eidos)), (1, 1), "{}", s.context());
}

/// Back to the Front: "Target 1 monster in your GY; Special Summon it in Defense Position." Return of the Dragon Lords:
/// "Target 1 Level 7 or 8 Dragon monster in your GY; Special Summon it"; Divine Dragon Lord Felgrand, from the Graveyard:
/// "You can target 1 monster your opponent controls or in their Graveyard; banish it".
#[test]
fn revivals_bring_their_monsters_back() {
    let front = card("Back to the Front");
    let Some(mut s) = printed(&[set(0, front), grave(0, WARWOLF)]) else { return };
    s.run(&[Activate(front)]).unwrap();
    clean(&s);
    assert_eq!(s.position_of(0, WARWOLF), Some(4), "face-up Defense: {}", s.context());

    let (lords, felgrand) = (card("Return of the Dragon Lords"), card("Divine Dragon Lord Felgrand"));
    let Some(mut s) = printed(&[hand(0, lords), grave(0, felgrand), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(lords)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", felgrand), s.count(1, "removed", WARWOLF)), (1, 1), "{}", s.context());
    assert_eq!(s.attack_of(0, felgrand), Some(2800 + 400), "100 a Level of the banished one: {}", s.context());
}

/// Swords of Burning Light: "While you control no monsters, monsters your opponent controls cannot declare attacks. If you
/// control a monster, or if your opponent has 5 or more cards in their hand, destroy this card." Both sides of it: with a
/// full opening hand across the table the card goes at once; with four cards there it holds the attack.
#[test]
fn swords_of_burning_light_holds_against_a_small_hand() {
    let swords = card("Swords of Burning Light");
    let Some(mut s) = printed(&[hand(0, swords), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(swords)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "hand", FILLER), s.count(0, "grave", swords)), (5, 1), "{}", s.context());

    // The opponent Sets four of its cards first: with two left in its hand the card stays, and its monster can't attack.
    let Some(dir) = engine_dir() else { return };
    let mut s = Scenario::start_field(&dir, 7, 8000, [(&[FILLER; 40], &[]), (&[BANNER_OF_COURAGE; 40], &[])], &[hand(0, swords), mon(1, WARWOLF)]).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    let banner = SetSpell(BANNER_OF_COURAGE);
    s.run_both([&[EndTurn, Activate(swords)], &[banner, banner, banner, banner, EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "szone", swords), 1, "{}", s.context());
    let refused = s.run_both([&[EndTurn], &[Attack(WARWOLF)]]).unwrap_err();
    assert!(refused.contains("can't attack") || refused.contains("never became possible"), "{refused}");
    clean(&s);
    assert_eq!((s.lp(0), s.count(0, "szone", swords)), (8000, 1), "{}", s.context());
}

/// Normal Summons that bring a partner. Tour Guide From the Underworld: "Special Summon 1 Level 3 Fiend monster from your hand
/// or Deck"; Goblindbergh: "1 Level 4 or lower monster from your hand, also, after that, change this card to Defense
/// Position"; Tin Goldfish: "1 Level 4 monster from your hand".
#[test]
fn normal_summons_bring_a_partner() {
    let guide = card("Tour Guide From the Underworld");
    let Some(mut s) = duel(false, &[guide], &[], &[hand(0, guide)]) else { return };
    s.run(&[Summon(guide), Chain(guide)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", guide), 2, "another one from the Deck: {}", s.context());

    for (name, position) in [("Goblindbergh", 4), ("Tin Goldfish", 1)] {
        let caller = card(name);
        let Some(mut s) = printed(&[hand(0, caller), hand(0, WARWOLF)]) else { return };
        s.prefer(&[(0, WARWOLF)]);
        s.run(&[Summon(caller), Chain(caller)]).unwrap();
        clean(&s);
        assert_eq!((s.count(0, "mzone", WARWOLF), s.position_of(0, caller)), (1, Some(position)), "{name}: {}", s.context());
    }
}

/// Kagetokage: "When you Normal Summon a Level 4 monster: You can Special Summon this card from your hand." Photon Thrasher:
/// "Must first be Special Summoned (from your hand) while you control no monsters." Printed and anime.
#[test]
fn free_bodies_join_from_the_hand() {
    let (kage, thrasher) = (card("Kagetokage"), card("Photon Thrasher"));
    for start in [printed, anime] {
        let Some(mut s) = start(&[hand(0, kage), hand(0, WARWOLF)]) else { return };
        s.run(&[Summon(WARWOLF), Chain(kage)]).unwrap();
        clean(&s);
        assert_eq!(s.count(0, "mzone", kage), 1, "{}", s.context());

        let Some(mut s) = start(&[hand(0, thrasher)]) else { return };
        s.run(&[SpSummon(thrasher)]).unwrap();
        clean(&s);
        assert_eq!(s.count(0, "mzone", thrasher), 1, "{}", s.context());
        let Some(s) = start(&[hand(0, thrasher), mon(0, WARWOLF)]) else { return };
        assert!(!offers(&s, "special_summons", thrasher), "not beside a monster: {}", s.context());
    }
}

/// Fire Hand: "destroyed by your opponent's card and sent to your GY: You can target 1 monster they control; destroy that
/// target, then you can Special Summon 1 "Ice Hand" from your Deck." Ice Hand does the same to a Spell or Trap.
#[test]
fn the_hands_take_a_card_each_and_call_each_other() {
    let (fire, ice) = (card("Fire Hand"), card("Ice Hand"));
    let Some(mut s) = duel(false, &[ice], &[], &[mon(0, fire), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(fire)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(0, "mzone", ice)), (1, 1), "{}", s.context());

    let Some(mut s) = duel(false, &[fire], &[], &[mon(0, ice), mon(1, WARWOLF), spell(1, BANNER_OF_COURAGE)]) else { return };
    s.run_both([&[EndTurn, Chain(ice)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", BANNER_OF_COURAGE), s.count(0, "mzone", fire)), (1, 1), "{}", s.context());
}

/// Black Dragon Collapserpent and White Dragon Wyverburster: "Special Summoned (from your hand) by banishing 1 LIGHT (DARK)
/// monster from your GY". Lightpulsar Dragon and Darkflare Dragon banish one of each.
#[test]
fn chaos_dragons_come_by_banishing() {
    let (black, white) = (card("Black Dragon Collapserpent"), card("White Dragon Wyverburster"));
    for (dragon, cost) in [(black, white), (white, black)] {
        let Some(mut s) = printed(&[hand(0, dragon), grave(0, cost)]) else { return };
        s.run(&[SpSummon(dragon)]).unwrap();
        clean(&s);
        assert_eq!((s.count(0, "mzone", dragon), s.count(0, "removed", cost)), (1, 1), "{}", s.context());
    }
    for name in ["Lightpulsar Dragon", "Darkflare Dragon"] {
        let dragon = card(name);
        let Some(mut s) = printed(&[hand(0, dragon), grave(0, black), grave(0, white)]) else { return };
        s.run(&[SpSummon(dragon)]).unwrap();
        clean(&s);
        assert_eq!((s.count(0, "mzone", dragon), s.count(0, "removed", black), s.count(0, "removed", white)), (1, 1, 1), "{name}: {}", s.context());
    }
}

/// Dragon Shrine: "Send 1 Dragon monster from your Deck to the GY". Eclipse Wyvern: "If this card is sent to the Graveyard:
/// Banish 1 Level 7 or higher LIGHT or DARK Dragon-Type monster from your Deck."
#[test]
fn dragon_shrine_sends_eclipse_wyvern() {
    let (shrine, wyvern, felgrand) = (card("Dragon Shrine"), card("Eclipse Wyvern"), card("Divine Dragon Lord Felgrand"));
    let Some(mut s) = duel(false, &[wyvern, felgrand], &[], &[hand(0, shrine)]) else { return };
    s.prefer(&[(0, wyvern), (0, felgrand)]);
    s.run(&[Activate(shrine)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", wyvern), s.count(0, "removed", felgrand)), (1, 1), "{}", s.context());
}

/// Pre-Preparation of Rites: "Add 1 Ritual Spell from your Deck to your hand, and add 1 Ritual Monster from your Deck or GY
/// ... whose name is mentioned on that Ritual Spell": Black Magic Ritual and Magician of Black Chaos, not Sprite's Blessing,
/// which names no monster.
#[test]
fn pre_preparation_of_rites_finds_a_ritual_spell_and_the_monster_it_names() {
    const BLACK_MAGIC_RITUAL: u16 = 4727;
    const BLACK_CHAOS: u16 = 4728;
    let (prep, blessing, sauravis) = (card("Pre-Preparation of Rites"), card("Sprite's Blessing"), card("Sauravis, the Ancient and Ascended"));
    let Some(mut s) = duel(false, &[BLACK_MAGIC_RITUAL, BLACK_CHAOS], &[], &[hand(0, prep)]) else { return };
    s.run(&[Activate(prep)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", BLACK_MAGIC_RITUAL), s.count(0, "hand", BLACK_CHAOS)), (1, 1), "{}", s.context());
    let Some(s) = duel(false, &[blessing, sauravis], &[], &[hand(0, prep)]) else { return };
    assert!(!offers(&s, "activates", prep), "{}", s.context());
}

/// Sprite's Blessing: "Ritual Summon any LIGHT Ritual Monster ... whose total Levels exactly equal": Sauravis, the Ancient and
/// Ascended (Level 7) for a Level 5 and a Level 2. Sauravis: "When your opponent activates a card or effect that targets a
/// monster you control (Quick Effect): You can discard this card; negate the activation."
#[test]
fn sauravis_is_ritual_summoned_and_protects_from_the_hand() {
    let (blessing, sauravis) = (card("Sprite's Blessing"), card("Sauravis, the Ancient and Ascended"));
    let Some(mut s) = printed(&[hand(0, blessing), hand(0, sauravis), mon(0, MUMMY), mon(0, NITRO)]) else { return };
    s.run(&[Activate(blessing)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", sauravis), s.count(0, "grave", MUMMY), s.count(0, "grave", NITRO)), (1, 1, 1), "{}", s.context());

    let Some(mut s) = printed(&[hand(0, sauravis), mon(0, WARWOLF), hand(1, TRIBUTE_TO_THE_DOOMED)]) else { return };
    s.prefer(&[(0, WARWOLF), (0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn, ChainTo(sauravis, TRIBUTE_TO_THE_DOOMED)], &[Activate(TRIBUTE_TO_THE_DOOMED)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", WARWOLF), s.count(0, "grave", sauravis)), (1, 1), "{}", s.context());
}

/// Vulcan the Divine: "If this card is Synchro Summoned: Target 1 face-up card you control and 1 face-up card your opponent
/// controls; return those targets to the hand".
#[test]
fn vulcan_the_divine_returns_a_card_of_each_side() {
    let vulcan = card("Vulcan the Divine");
    let Some(mut s) = duel(false, &[], &[vulcan], &[mon(0, NITRO), mon(0, WARWOLF), spell(0, BANNER_OF_COURAGE), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, BANNER_OF_COURAGE), (1, WARWOLF)]);
    s.run(&[SpSummon(vulcan)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", BANNER_OF_COURAGE), s.count(1, "hand", WARWOLF)), (1, 1), "{}", s.context());
}

/// Coral Dragon: "Once per turn: You can discard 1 card, then target 1 card your opponent controls; destroy it." Mist Bird
/// Clausolas: "target 1 face-up monster your opponent controls; its ATK becomes 0". Beelzeus of the Diabolic Dragons: "change
/// that monster's ATK to 0, and if you do, gain LP equal to its original ATK."
#[test]
fn synchro_monsters_deal_with_a_monster() {
    let (coral, bird, beelzeus) = (card("Coral Dragon"), card("Mist Bird Clausolas"), card("Beelzeus of the Diabolic Dragons"));
    let Some(mut s) = printed(&[mon(0, coral), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(1, WARWOLF), (0, FILLER)]);
    s.run(&[Activate(coral)]).unwrap();
    clean(&s);
    assert_eq!(s.count(1, "grave", WARWOLF), 1, "{}", s.context());

    let Some(mut s) = printed(&[mon(0, bird), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(bird)]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(1, WARWOLF), Some(0), "{}", s.context());

    let Some(mut s) = printed(&[mon(0, beelzeus), mon(1, WARWOLF)]) else { return };
    s.run(&[Activate(beelzeus)]).unwrap();
    clean(&s);
    assert_eq!((s.attack_of(1, WARWOLF), s.lp(0)), (Some(0), 10000), "{}", s.context());
}

/// Beelze of the Diabolic Dragons: "Cannot be destroyed by battle or card effects." Armades, Keeper of Boundaries: "If this card attacks ...
/// your opponent cannot activate cards or effects until the end of the Damage Step."
#[test]
fn beelze_stays_and_armades_silences() {
    let (beelze, armades) = (card("Beelze of the Diabolic Dragons"), card("Armades, Keeper of Boundaries"));
    let Some(mut s) = printed(&[hand(0, TRIBUTE_TO_THE_DOOMED), mon(0, beelze)]) else { return };
    s.prefer(&[(0, beelze), (0, FILLER)]);
    s.run(&[Activate(TRIBUTE_TO_THE_DOOMED)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", beelze), 1, "{}", s.context());

    let mirror = 4887; // Mirror Force
    let Some(mut s) = printed(&[mon(0, armades), mon(1, WARWOLF), set(1, mirror)]) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run(&[EndTurn, Attack(armades), EndTurn]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(1, "szone", mirror)), (1, 1), "{}", s.context());
}

/// Azure-Eyes Silver Dragon: "during your Standby Phase: You can target 1 Normal Monster in your GY; Special Summon it."
#[test]
fn azure_eyes_silver_dragon_revives_in_the_standby_phase() {
    let azure = card("Azure-Eyes Silver Dragon");
    let Some(mut s) = printed(&[mon(0, azure), grave(0, WARWOLF)]) else { return };
    s.prefer(&[(0, WARWOLF), (0, FILLER), (1, FILLER)]);
    s.run(&[EndTurn, Chain(azure)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", WARWOLF), 1, "{}", s.context());
}

/// Spells and Traps that remove: Twin Twisters "Discard 1 card, then target up to 2 Spells/Traps on the field; destroy them";
/// Cosmic Cyclone "Pay 1000 LP, then target 1 Spell/Trap on the field; banish it."
#[test]
fn twisters_clear_spells_and_traps() {
    let (twin, cosmic) = (card("Twin Twisters"), card("Cosmic Cyclone"));
    let Some(mut s) = printed(&[hand(0, twin), spell(1, BANNER_OF_COURAGE), set(1, POT_OF_GREED)]) else { return };
    s.prefer_most(true);
    s.prefer(&[(1, BANNER_OF_COURAGE), (1, POT_OF_GREED), (0, FILLER)]);
    s.run(&[Activate(twin)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", BANNER_OF_COURAGE), s.count(1, "grave", POT_OF_GREED), s.count(0, "grave", FILLER)), (1, 1, 1), "{}", s.context());

    let Some(mut s) = printed(&[hand(0, cosmic), spell(1, BANNER_OF_COURAGE)]) else { return };
    s.run(&[Activate(cosmic)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "removed", BANNER_OF_COURAGE), s.lp(0)), (1, 7000), "{}", s.context());
}

/// True Light, destroyed by Twin Twisters' kind of answer, takes its owner's monsters: "If this face-up card is sent from the
/// Spell & Trap Zone to the GY: Destroy all monsters you control."
#[test]
fn true_light_destroyed_takes_its_owners_monsters() {
    let (light, mst) = (card("True Light"), 4909);
    let Some(mut s) = printed(&[hand(0, mst), spell(1, light), mon(1, WARWOLF), mon(1, MUMMY)]) else { return };
    s.prefer(&[(1, light)]);
    s.run(&[Activate(mst)]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", light), s.count(1, "grave", WARWOLF), s.count(1, "grave", MUMMY)), (1, 1, 1), "{}", s.context());
}

/// Answers to a monster effect. Breakthrough Skill, Infinite Impermanence (from the hand, controlling no cards) and Lost Wind
/// negate it; Ghost Ogre & Snow Rabbit and Solemn Strike destroy the monster (Strike for 1500 LP).
#[test]
fn answers_stop_a_monster_effect() {
    let target = |s: &mut Scenario, answer: u16| {
        s.run_both([&[EndTurn, ChainTo(answer, ENVOY)], &[Activate(ENVOY)]]).unwrap();
        clean(s);
    };
    for (name, from_hand) in [("Breakthrough Skill", false), ("Infinite Impermanence", true)] {
        let answer = card(name);
        let spawns = if from_hand { vec![hand(0, answer), mon(1, ENVOY)] } else { vec![set(0, answer), mon(0, WARWOLF), mon(1, ENVOY)] };
        // Impermanence needs an empty field, so the Envoy's target is its own side's other monster.
        let mut spawns = spawns;
        if from_hand { spawns.push(mon(1, WARWOLF)); }
        let Some(mut s) = printed(&spawns) else { return };
        target(&mut s, answer);
        assert_eq!((s.count(0, "grave", answer), s.count(1, "mzone", ENVOY)), (1, 1), "{name}: {}", s.context());
        assert_eq!(s.count(0, "removed", WARWOLF) + s.count(1, "removed", WARWOLF), 0, "{name}, negated: {}", s.context());
    }
    for (name, lp) in [("Ghost Ogre & Snow Rabbit", 8000), ("Solemn Strike", 6500)] {
        let answer = card(name);
        let held = if lp == 8000 { hand(0, answer) } else { set(0, answer) };
        let Some(mut s) = printed(&[held, mon(0, WARWOLF), mon(1, ENVOY)]) else { return };
        target(&mut s, answer);
        assert_eq!((s.count(1, "grave", ENVOY), s.lp(0)), (1, lp), "{name}: {}", s.context());
    }
}

/// Ghost Belle & Haunted Mansion: "When a card or effect is activated that ... Special Summon a Monster Card(s) from the GY:
/// You can discard this card; negate that activation."
#[test]
fn ghost_belle_stops_a_revival() {
    let (belle, reborn) = (card("Ghost Belle & Haunted Mansion"), 4842);
    let Some(mut s) = printed(&[hand(0, belle), hand(1, reborn), grave(1, WARWOLF)]) else { return };
    s.prefer(&[(0, FILLER), (1, WARWOLF), (1, FILLER)]);
    s.run_both([&[EndTurn, ChainTo(belle, reborn)], &[Activate(reborn)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(1, "grave", WARWOLF), s.count(0, "grave", belle)), (1, 1), "{}", s.context());
}

/// Pot of Desires: "Banish 10 cards from the top of your Deck, face-down; draw 2 cards." One Day of Peace: "Each player draws 1
/// card, and neither player takes damage until the end of the opponent's next turn."
#[test]
fn draws_and_their_prices() {
    let (desires, peace) = (card("Pot of Desires"), card("One Day of Peace"));
    let Some(mut s) = printed(&[hand(0, desires)]) else { return };
    let before = s.state()[0]["deck"].as_u64().unwrap();
    let held = s.count(0, "hand", FILLER);
    s.run(&[Activate(desires)]).unwrap();
    clean(&s);
    assert_eq!((s.state()[0]["deck"].as_u64().unwrap(), s.count(0, "hand", FILLER)), (before - 12, held + 2), "{}", s.context());

    let Some(mut s) = printed(&[hand(0, peace), mon(1, WARWOLF)]) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run_both([&[Activate(peace), EndTurn], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!(s.lp(0), 8000, "{}", s.context());
}

/// Thunder Short: "Inflict 400 damage to your opponent for each monster they control." The anime
/// version inflicts 500 for each.
#[test]
fn thunder_short_counts_the_opponents_monsters() {
    let short = card("Thunder Short");
    for (start, lp) in [(printed as fn(&[Spawn]) -> Option<Scenario>, 7200), (anime, 7000)] {
        let Some(mut s) = start(&[hand(0, short), mon(1, WARWOLF), mon(1, MUMMY)]) else { return };
        s.run(&[Activate(short)]).unwrap();
        clean(&s);
        assert_eq!(s.lp(1), lp, "{}", s.context());
    }
}

/// Lightpulsar Dragon: "When this card is sent from the field to the GY: You can target 1 Level 5 or higher DARK Dragon
/// monster in your GY; Special Summon that target."
#[test]
fn lightpulsar_dragon_leaves_a_dark_dragon_behind() {
    let (pulsar, red_eyes) = (card("Lightpulsar Dragon"), card("Red-Eyes B. Dragon"));
    let Some(mut s) = printed(&[mon(0, pulsar), grave(0, red_eyes), hand(0, TRIBUTE_TO_THE_DOOMED)]) else { return };
    s.prefer(&[(0, pulsar), (0, red_eyes), (0, FILLER)]);
    s.run(&[Activate(TRIBUTE_TO_THE_DOOMED), Chain(pulsar)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", pulsar), s.count(0, "mzone", red_eyes)), (1, 1), "{}", s.context());
}

/// Eclipse Wyvern: "If this card is banished from your Graveyard: You can add the monster banished by this card's effect to
/// your hand." Black Dragon Collapserpent banishes it.
#[test]
fn eclipse_wyvern_hands_its_dragon_over() {
    let (shrine, wyvern, felgrand, serpent) =
        (card("Dragon Shrine"), card("Eclipse Wyvern"), card("Divine Dragon Lord Felgrand"), card("Black Dragon Collapserpent"));
    let Some(mut s) = duel(false, &[wyvern, felgrand], &[], &[hand(0, shrine), hand(0, serpent)]) else { return };
    s.prefer(&[(0, wyvern), (0, felgrand)]);
    s.run(&[Activate(shrine), SpSummon(serpent), Chain(wyvern)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "removed", wyvern), s.count(0, "hand", felgrand)), (1, 1), "{}", s.context());
}

/// Sauravis, the Ancient and Ascended, on the field: "When your opponent would Special Summon a monster(s) (Quick Effect): You
/// can return this card to the hand; negate the Special Summon, and if you do, banish that monster(s)."
#[test]
fn sauravis_stops_a_special_summon() {
    let (sauravis, thrasher) = (card("Sauravis, the Ancient and Ascended"), card("Photon Thrasher"));
    let Some(mut s) = printed(&[mon(0, sauravis), hand(1, thrasher)]) else { return };
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    s.run_both([&[EndTurn, Chain(sauravis)], &[SpSummon(thrasher)]]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", sauravis), s.count(1, "removed", thrasher)), (1, 1), "{}", s.context());
}

/// Coral Dragon: "If this Synchro Summoned card is sent from the field to the GY: You can draw 1 card."
#[test]
fn coral_dragon_draws_when_it_leaves() {
    let coral = card("Coral Dragon");
    let Some(mut s) = duel(false, &[], &[coral], &[mon(0, NITRO), mon(0, WARWOLF), hand(0, TRIBUTE_TO_THE_DOOMED)]) else { return };
    s.prefer(&[(0, coral), (0, FILLER)]);
    s.run(&[SpSummon(coral)]).unwrap();
    let deck = s.state()[0]["deck"].as_u64().unwrap();
    s.run(&[Activate(TRIBUTE_TO_THE_DOOMED), Chain(coral)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "grave", coral), s.state()[0]["deck"].as_u64().unwrap()), (1, deck - 1), "{}", s.context());
}

/// Beelze of the Diabolic Dragons: "If you take damage from an attack involving this card ...: This card gains ATK equal to the
/// damage you took." A 4000 ATK attacker: 1000 damage, 4000 ATK. Printed and anime.
#[test]
fn beelze_grows_by_the_damage_taken() {
    let (beelze, beelzeus) = (card("Beelze of the Diabolic Dragons"), card("Beelzeus of the Diabolic Dragons"));
    for start in [printed, anime] {
        let Some(mut s) = start(&[mon(0, beelze), mon(1, beelzeus)]) else { return };
        s.prefer(&[(0, FILLER), (1, FILLER)]);
        s.run_both([&[EndTurn], &[Attack(beelzeus)]]).unwrap();
        clean(&s);
        assert_eq!((s.lp(0), s.count(0, "mzone", beelze), s.attack_of(0, beelze)), (7000, 1, Some(4000)), "{}", s.context());
    }
}
