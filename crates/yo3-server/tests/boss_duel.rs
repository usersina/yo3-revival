//! EDOPro's Boss Duel cards and the cards added with them (rows 8213-8257 of engine/added/cards.tsv, 2026-12-18): Monster
//! Replace, Silent Swordsman LV0, Fit of Rage (an Equip Trap the client shows as a Continuous Trap), Quick Summon's anime
//! version, and the boss monsters whose ATK is beyond the client's rows (Don Thousand's, "?" in a list, the engine's number
//! on the field). Each goes through the real core with both seats' client models checked after every step.
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: a Level 4 Beast-Warrior, 2000/100, no effect
const MUMMY: u16 = 5420; // Giant Axe Mummy: Level 5, 1700/2000

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn set(team: u32, cid: u16) -> Spawn { Spawn { team, place: SpellSet, cid } }

fn field(anime: bool, spawns: &[Spawn]) -> Option<Scenario> {
    let dir = engine_dir()?;
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let start = if anime { Scenario::start_anime_field } else { Scenario::start_field };
    let mut s = start(&dir, 7, 8000, decks, spawns).unwrap();
    s.prefer(&[(0, FILLER), (1, FILLER)]);
    Some(s)
}

/// Fit of Rage (the manga's Equip Trap): "During your opponent's Battle Phase, if you took battle damage from a direct
/// attack: target 1 face-up monster; equip it with this card, it gains ATK equal to that damage". The client holds it as a
/// Continuous Trap, the engine as an Equip Card: the duel check follows it onto the monster.
#[test]
fn fit_of_rage_equips_the_damage_taken_as_atk() {
    let rage = card("Fit of Rage");
    let Some(mut s) = field(true, &[set(0, rage), mon(1, WARWOLF)]) else { return };
    s.run_both([&[EndTurn, Chain(rage)], &[Attack(WARWOLF)]]).unwrap();
    clean(&s);
    assert_eq!((s.lp(0), s.attack_of(1, WARWOLF), s.count(0, "szone", rage)), (6000, Some(4000), 1), "{}", s.context());
}

/// Monster Replace (anime): "return [a monster you control] to the hand, then Special Summon 1 other monster in your hand
/// with the highest ATK in the same position".
#[test]
fn monster_replace_swaps_a_monster_for_the_strongest_in_the_hand() {
    let replace = card("Monster Replace");
    let Some(mut s) = field(true, &[hand(0, replace), mon(0, WARWOLF), hand(0, MUMMY)]) else { return };
    s.run(&[Activate(replace)]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "hand", WARWOLF), s.count(0, "mzone", MUMMY)), (1, 1), "{}", s.context());
}

/// Silent Swordsman LV0 (anime): "during your Standby Phase, if this card is in Attack Position: ... ATK by 500". The field
/// is placed before the first turn's Standby Phase, so turns 1 and 3 each give it 500.
#[test]
fn silent_swordsman_lv0_grows_in_each_standby_phase() {
    let swordsman = card("Silent Swordsman LV0");
    let Some(mut s) = field(true, &[mon(0, swordsman)]) else { return };
    s.run_both([&[EndTurn], &[EndTurn]]).unwrap();
    clean(&s);
    assert_eq!(s.attack_of(0, swordsman), Some(1000 + 2 * 500), "{}", s.context());
}

/// Quick Summon: a Normal Summon at once, printed and (with anime cards on) anime.
#[test]
fn quick_summon_gives_another_normal_summon() {
    let quick = card("Quick Summon");
    for anime in [false, true] {
        let Some(mut s) = field(anime, &[hand(0, quick), hand(0, WARWOLF)]) else { return };
        s.prefer(&[(0, WARWOLF), (0, FILLER), (1, FILLER)]);
        s.run(&[Summon(FILLER), Activate(quick)]).unwrap();
        clean(&s);
        assert_eq!(s.count(0, "mzone", WARWOLF), 1, "anime {anime}: {}", s.context());
    }
}

/// Don Thousand's Numerronius (10,000) and Numerronia (100,000): the client's row has "?" (nine bits of tens hold 5110),
/// the field the engine's numbers, which both seats' views follow.
#[test]
fn the_boss_monsters_beyond_the_rows_keep_their_atk_on_the_field() {
    let (b, c) = (card("Don Thousand/Monster B"), card("Don Thousand/Monster C"));
    let Some(mut s) = field(true, &[mon(0, b), mon(0, c), mon(1, WARWOLF)]) else { return };
    s.run(&[EndTurn]).unwrap();
    clean(&s);
    assert_eq!((s.attack_of(0, b), s.attack_of(0, c)), (Some(10000), Some(100000)), "{}", s.context());
}

/// The boss scripts take away their monsters' Level, Type and Attribute (the Boss Duel's rule: STATUS_NO_LEVEL and a
/// change to none); the client shows them as their records have them (Numerronius a Level 12 LIGHT Fiend), so the guards
/// (crates/yo3-engine/src/guards.lua) keep those: a "Level 4 or lower" or "Fiend" effect meets what the card panel says.
#[test]
fn the_boss_monsters_keep_the_level_type_and_attribute_they_show() {
    let (b, c) = (card("Don Thousand/Monster B"), card("Don Thousand/Monster C"));
    let Some(mut s) = field(true, &[mon(0, b), mon(0, c)]) else { return };
    s.run(&[EndTurn]).unwrap();
    clean(&s);
    for cid in [b, c] {
        let monster = s.monster(0, cid).unwrap_or_else(|| panic!("{cid} on the field: {}", s.context())).clone();
        assert_eq!(s.level_of(0, cid), Some(12), "{monster}");
        assert_ne!(monster["race"].as_u64().unwrap_or(0), 0, "a Type: {monster}");
        assert_ne!(monster["attribute"].as_u64().unwrap_or(0), 0, "an Attribute: {monster}");
    }
}

/// Pegasus/Spell B (Doppleganger): "activate 1 Spell in your opponent's Graveyard as your own". Its script asked each
/// player's "cannot activate" effects about every card in that Graveyard, a monster too, whose activation is none:
/// White Night Fort's ("Trap Cards cannot be activated during the opponent of their controller's turn") then indexed
/// nothing and the engine stopped the duel (card_fuzz, Climax Hour's seed 61721). engine/overrides/c95000015.lua looks at
/// Spells only, as its text says. Pot of Greed is played from beside a monster, and draws for Spell B's player.
#[test]
fn pegasus_spell_b_passes_over_the_monsters_in_the_graveyard_beside_white_night_fort() {
    let [spell_b, fort, pot] = ["Pegasus/Spell B", "White Night Fort", "Pot of Greed"].map(card);
    let grave = |team, cid| Spawn { team, place: Grave, cid };
    let spell = |team, cid| Spawn { team, place: Spell, cid };
    let Some(mut s) = field(true, &[hand(0, spell_b), spell(0, fort), grave(1, WARWOLF), grave(1, pot)]) else { return };
    let before = s.count(0, "hand", FILLER);
    s.run(&[Activate(spell_b)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", FILLER), before + 2, "Pot of Greed drew for Spell B's player: {}", s.context());
}

/// Copycat (anime): "Target 1 Spell or Trap in your opponent's Graveyard; this card's effect becomes that card's". Its
/// target asks each one whether it could be activated, and the core runs that card's own check with Copycat's effect, as
/// copies do. Cubic Mandala (anime) read its group from that effect, which has none: the engine stopped the duel (the
/// anime self-play's seed 785). engine/overrides/c511004440.lua reads the script's own group; with no monster destroyed
/// under a counter there is nothing to bring back, so Copycat takes the Pot of Greed beside it.
#[test]
fn copycat_asks_about_a_destroyed_cubic_mandala() {
    let [copycat, mandala, typhoon, pot] = ["Copycat", "Cubic Mandala", "Mystical Space Typhoon", "Pot of Greed"].map(card);
    let grave = |team, cid| Spawn { team, place: Grave, cid };
    let Some(mut s) = field(true, &[set(0, copycat), hand(0, typhoon), set(1, mandala), grave(1, pot)]) else { return };
    s.prefer(&[(1, mandala), (0, FILLER), (1, FILLER)]);
    s.run(&[Activate(typhoon), EndTurn]).unwrap();
    assert_eq!(s.count(1, "grave", mandala), 1, "{}", s.context());
    s.run_both([&[], &[EndTurn]]).unwrap();
    let before = s.count(0, "hand", FILLER);
    s.prefer(&[(1, pot)]);
    s.run(&[Activate(copycat)]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "hand", FILLER), before + 2, "Copycat played Pot of Greed: {}", s.context());
}

/// Copycat (anime) asks every Spell and Trap in the opponent's Graveyard whether it could be activated, running each one's
/// check with its own effect. The cards whose activation reads its effect's label (`tools/engine/script-risks.py`, "label
/// read by a copy") are each put beside a Pot of Greed: Copycat must still take the Pot without the engine stopping.
#[test]
fn copycat_asks_about_every_card_whose_activation_reads_its_label() {
    let [copycat, pot] = ["Copycat", "Pot of Greed"].map(card);
    let grave = |team, cid| Spawn { team, place: Grave, cid };
    let names = ["Cubic Mandala", "Cubic Wave", "Mirror Tablet", "Data Brain", "Space Jump", "Contact", "Fake Feather",
                 "Trap of Darkness", "Bark of Dark Ruler", "Joker's Wild", "Wave Rebound", "Assault Armor",
                 "Transaction Rollback"];
    let mut broken = Vec::new();
    for name in names {
        let asked = card(name);
        let Some(mut s) = field(true, &[set(0, copycat), grave(1, asked), grave(1, pot)]) else { return };
        s.run(&[EndTurn]).unwrap();
        s.run_both([&[], &[EndTurn]]).unwrap();
        let before = s.count(0, "hand", FILLER);
        s.prefer(&[(1, pot)]);
        match s.run(&[Activate(copycat)]) {
            Err(e) => broken.push(format!("{name}: {e}")),
            Ok(_) if s.count(0, "hand", FILLER) != before + 2 => broken.push(format!("{name}: no Pot of Greed: {}", s.context())),
            Ok(_) => {}
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n\n"));
}
