//! Choices picked by clicks where the cards lie (`translate/field_picks.rs`), through the real core with both seats'
//! client models checked after every step: a Ritual Summon's Tributes from the hand and the field under the Ritual
//! banner (Chaos Form, a player's blind pick in the card list, 2026-12-10), and the attack Obelisk the Tormentor's Soul
//! Energy Max makes, aimed from Obelisk on the field.
use serde_json::Value as Json;
use yo3_server::duelcheck::scenario::{Action::*, Scenario, card, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace::*};
use yo3_server::ocg::msg;

const FILLER: u16 = 4012; // Feral Imp: both Decks' filler, a vanilla Level 4 Fiend (1300/1400)
const BEWD: u16 = 4007; // Blue-Eyes White Dragon: Level 8
const KURIBOH: u16 = 4103;
const WARWOLF: u16 = 6960; // Gene-Warped Warwolf: Level 4, 2000/100, no effect
const OBELISK: u16 = 4998; // the anime one: Soul Energy Max

fn clean(s: &Scenario) {
    assert!(s.problems.is_empty(), "the client's view left the engine's: {:#?}", s.problems);
}

fn hand(team: u32, cid: u16) -> Spawn { Spawn { team, place: Hand, cid } }
fn mon(team: u32, cid: u16) -> Spawn { Spawn { team, place: Monster, cid } }
fn grave(team: u32, cid: u16) -> Spawn { Spawn { team, place: Grave, cid } }

fn int(m: &yo3_proto::Message, k: &str) -> u32 {
    m.get(k).and_then(yo3_proto::Value::as_u32).unwrap_or(0)
}

/// The commands (duelRequestName 0x11) among a window's messages, as (id, params).
fn commands(out: &[yo3_proto::Message]) -> Vec<(u32, [u32; 4])> {
    out.iter()
        .filter(|m| m.get("duelRequestName") == Some(&yo3_proto::Value::U32(0x11)))
        .map(|m| (int(m, "id"), [int(m, "param1"), int(m, "param2"), int(m, "param3"), int(m, "param4")]))
        .collect()
}

/// The first of a sum's candidates at `location` (2 the hand, 4 a monster zone): its index in `selects` and sequence.
fn candidate(p: &Json, location: u64, cid: u16) -> (usize, u32) {
    let selects = p["selects"].as_array().expect("a sum's cards");
    let i = selects.iter().position(|c| c["location"] == location && c["cid"] == cid).expect("the candidate");
    (i, selects[i]["sequence"].as_u64().unwrap() as u32)
}

#[test]
fn chaos_forms_tributes_are_clicked_in_the_hand_and_on_the_field() {
    // Chaos Form for Blue-Eyes Chaos MAX Dragon (Level 8): a Feral Imp in the hand and one on the field make 8. The sum
    // opens as the Ritual banner (8 stars) over clicks on the hand, the field and the Graveyard (its Blue-Eyes may be
    // banished instead); the first click marks the hand's Imp and lights 4, the second answers, and the Imps go.
    let [form, max] = ["Chaos Form", "Blue-Eyes Chaos MAX Dragon"].map(card);
    let Some(dir) = engine_dir() else { return };
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let field = [hand(0, form), hand(0, max), mon(0, FILLER), grave(0, BEWD)];
    let mut s = Scenario::start_field(&dir, 7, 8000, decks, &field).unwrap();
    s.run_to(&[Activate(form)], |p| p["type"] == msg::SELECT_SUM).unwrap();
    let p = s.prompt().clone();
    let out = s.windows(0).expect("the player's sum");
    let shown = commands(&out);
    assert!(shown.contains(&(0x36, [14, 1, 8, 0])), "the Ritual banner of 8 stars: {shown:?}");
    assert!(shown.contains(&(1014, [8, 0, 0, 0])), "8 to go: {shown:?}");
    let (_, in_hand) = candidate(&p, 2, FILLER);
    let (_, on_field) = candidate(&p, 4, FILLER);
    let picked = s.click(0, 0, 11, in_hand).unwrap().expect("one more to pick");
    let picked = commands(&picked);
    assert!(picked.iter().any(|&(id, [_, zone, ..])| id == 0x2A && zone == 11), "the hand's Imp marked: {picked:?}");
    assert!(picked.contains(&(1014, [4, 0, 0, 0])), "4 to go: {picked:?}");
    assert_eq!(s.click(0, 0, on_field, 0).unwrap(), None, "the second Imp answers");
    s.run(&[]).unwrap();
    clean(&s);
    assert_eq!(s.count(0, "mzone", max), 1, "{}", s.context());
    assert_eq!(s.count(0, "grave", FILLER), 2, "both Imps were Tributed: {}", s.context());
    assert_eq!(s.count(0, "grave", BEWD), 1, "the Blue-Eyes stays: {}", s.context());
}

#[test]
fn chaos_form_can_banish_the_blue_eyes_clicked_on_the_graveyard() {
    // The same Ritual, the Blue-Eyes White Dragon in the Graveyard clicked on its pile (Confirm at index 0): it counts 8.
    let [form, max] = ["Chaos Form", "Blue-Eyes Chaos MAX Dragon"].map(card);
    let Some(dir) = engine_dir() else { return };
    let decks = [(&[FILLER; 40][..], &[][..]), (&[FILLER; 40][..], &[][..])];
    let field = [hand(0, form), hand(0, max), grave(0, BEWD)];
    let mut s = Scenario::start_field(&dir, 7, 8000, decks, &field).unwrap();
    s.run_to(&[Activate(form)], |p| p["type"] == msg::SELECT_SUM).unwrap();
    s.windows(0).expect("the player's sum");
    assert_eq!(s.click(0, 0, 14, 0).unwrap(), None, "the Blue-Eyes alone answers");
    s.run(&[]).unwrap();
    clean(&s);
    assert_eq!((s.count(0, "mzone", max), s.count(0, "removed", BEWD)), (1, 1), "{}", s.context());
}

#[test]
fn soul_energy_maxs_attack_is_aimed_from_obelisk_on_the_field() {
    // Obelisk's Soul Energy Max asks its target inside its own resolution (hint 549, no attack command before it): the
    // target is aimed from Obelisk on the field, as an attack of its own is (#51), and the click attacks.
    let Some(dir) = engine_dir() else { return };
    let decks = [(&[KURIBOH; 40][..], &[][..]), (&[KURIBOH; 40][..], &[][..])];
    let field = [mon(0, OBELISK), mon(0, WARWOLF), mon(0, WARWOLF), mon(1, FILLER), mon(1, FILLER)];
    let mut s = Scenario::start_anime_field(&dir, 7, 8000, decks, &field).unwrap();
    s.prefer(&[(0, WARWOLF)]);
    let target = |p: &Json| p["type"] == msg::SELECT_CARD && p["player"] == 0 && p["selects"][0]["controller"] == 1;
    s.run_to(&[BattleActivate(OBELISK, "Soul Energy Max")], target).unwrap();
    let zone = s.state()[0]["mzone"].as_array().unwrap().iter().position(|c| c["cid"] == OBELISK).expect("Obelisk") as u32;
    let p = s.prompt().clone();
    let out = s.windows(0).expect("the player aims");
    assert_eq!(commands(&out)[..3], [(0xA, [0; 4]), (0xC, [zone << 8, 1, u32::MAX, 0]), (0xB, [0; 4])], "aimed from Obelisk");
    let aimed = p["selects"][0]["sequence"].as_u64().unwrap() as u32;
    let r = s.click(0, 1, aimed, 0);
    assert!(matches!(&r, Ok(None)) || matches!(&r, Err(e) if e.contains("the duel is over")), "the ∞ attack ends the duel: {r:?} {}", s.context());
    assert_eq!(s.lp(1), 0, "{}", s.context());
    clean(&s);
}
