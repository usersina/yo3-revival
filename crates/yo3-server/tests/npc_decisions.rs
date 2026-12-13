//! What an NPC decides and sees (#119, `decision.rs`) on known positions through the real engine: the Main Phase,
//! battle, target and chain decisions named by the client's card names, the view with and without Pegasus' sight, and the
//! bot's look-ahead values (`think` with `"explain": true`) matched to the options. Skipped without `engine/fetch.sh`.
use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{Value as Json, json};
use yo3_server::decision::{Decision, Kind, Track, View};
use yo3_server::duelcheck::scenario::{Scenario, card, card_names, engine_dir};
use yo3_server::engine::{Spawn, SpawnPlace};
use yo3_server::ocg::{Response, idle, msg};

fn spawn(team: u32, place: SpawnPlace, name: &str) -> Spawn {
    Spawn { team, place, cid: card(name) }
}

/// A duel of Gene-Warped Warwolf decks with `field` in place, team 0 asked first; the tracker has seen the opening.
type Names = Arc<HashMap<u16, String>>;

fn start(field: &[Spawn]) -> Option<(Scenario, Track, Names)> {
    let dir = engine_dir()?;
    let deck = [card("Gene-Warped Warwolf"); 40];
    let mut s = Scenario::start_field(&dir, 7, 8000, [(&deck, &[]), (&deck, &[])], field).expect("the duel starts");
    let mut track = Track::default();
    track.observe(s.messages());
    // The opening's empty chain window first: on to team 0's Main Phase.
    until(&mut s, &mut track, 0, msg::SELECT_IDLECMD, |_| true);
    Some((s, track, Arc::new(card_names())))
}

fn pass(s: &mut Scenario, track: &mut Track) {
    s.pass().unwrap();
    track.observe(s.messages());
}

/// The decision at the engine's prompt, as the seat it is for sees the duel.
fn decision(s: &Scenario, track: &Track, names: &Names, sees: bool) -> (View, Option<Decision>) {
    let prompt = s.prompt();
    let view = View::of(s.state(), prompt["player"].as_u64().unwrap() as usize, sees, track, names);
    let d = Decision::of(prompt, &view);
    (view, d)
}

fn named(d: &Decision) -> Vec<&str> {
    d.options.iter().map(|o| o.name.as_str()).collect()
}

fn has(d: &Decision, name: &str) -> bool {
    d.options.iter().any(|o| o.name == name)
}

/// Passes until the engine asks `team` a prompt of `kind` with `ok`, within a few dozen steps.
fn until(s: &mut Scenario, track: &mut Track, team: u64, kind: u64, ok: impl Fn(&Json) -> bool) {
    for _ in 0..60 {
        let p = s.prompt();
        if p["player"] == team && p["type"] == kind && ok(p) {
            return;
        }
        pass(s, track);
    }
    panic!("no such prompt: {}", s.prompt());
}

#[test]
fn the_first_main_phase_is_named_by_the_clients_card_names() {
    let field = [spawn(0, SpawnPlace::Hand, "Mirror Force"), spawn(0, SpawnPlace::Hand, "Pot of Greed"), spawn(0, SpawnPlace::Hand, "Summoned Skull"),
        spawn(0, SpawnPlace::Monster, "Gene-Warped Warwolf")];
    let Some((s, track, names)) = start(&field) else { return };
    let (view, d) = decision(&s, &track, &names, false);
    let d = d.expect("a Main Phase decision");
    assert_eq!(d.kind, Kind::MainPhase);
    for wanted in ["Normal Summon Gene-Warped Warwolf", "Set Gene-Warped Warwolf face-down", "Set Mirror Force", "Set Pot of Greed",
        "Activate Pot of Greed", "Tribute Summon Summoned Skull", "End the turn"] {
        assert!(has(&d, wanted), "{wanted} among {:?}", named(&d));
    }
    // The first turn has no Battle Phase, and an unsummonable Mirror Force isn't offered as an activation.
    assert!(!has(&d, "Go to the Battle Phase") && !has(&d, "Activate Mirror Force"), "{:?}", named(&d));
    // Each name's answer is the engine's own: the summon of the first monster in the hand.
    let summon = d.options.iter().find(|o| o.name == "Normal Summon Gene-Warped Warwolf").unwrap();
    assert!(matches!(summon.response, Response::IdleCmd { action: idle::SUMMON, index: Some(_) }));
    // The view: the hand the seat holds, the opponent's as a count.
    let json = view.json();
    assert_eq!((json["turn"].clone(), json["turn_player"].clone(), json["lp"].clone()), (json!(1), json!("you"), json!({ "you": 8000, "opponent": 8000 })));
    assert!(json["your_hand"].as_array().unwrap().iter().any(|c| c == "Mirror Force"), "{json}");
    assert_eq!(json["opponent_hand"].as_u64(), Some(s.state()[1]["hand"].as_array().unwrap().len() as u64));
}

#[test]
fn an_attack_and_its_target_are_named_and_a_set_card_is_hidden_from_the_seat_that_cannot_see() {
    let field = [spawn(0, SpawnPlace::Monster, "Blue-Eyes White Dragon"), spawn(0, SpawnPlace::SpellSet, "Mirror Force"),
        spawn(1, SpawnPlace::Monster, "Gene-Warped Warwolf"), spawn(1, SpawnPlace::MonsterSet, "Summoned Skull")];
    let Some((mut s, mut track, names)) = start(&field) else { return };
    // Team 0's turn passes; team 1's Main Phase: Battle Phase offered.
    until(&mut s, &mut track, 1, msg::SELECT_IDLECMD, |p| p["to_bp"] == true);
    let (_, d) = decision(&s, &track, &names, false);
    let d = d.unwrap();
    assert!(has(&d, "Go to the Battle Phase"), "{:?}", named(&d));
    // Team 1's view of team 0's Set card: hidden; with Pegasus' sight: named. Its own Set monster is named either way.
    let json = decision(&s, &track, &names, false).0.json();
    assert_eq!((json["turn"].clone(), json["turn_player"].clone(), json["phase"].clone()), (json!(2), json!("you"), json!("Main Phase 1")));
    assert_eq!(json["opponent"]["spells_traps"], json!([{ "zone": 1, "face_down": true }]));
    assert_eq!(json["you"]["monsters"][1]["card"], "Summoned Skull");
    assert!(json.get("opponent_hand_cards").is_none());
    let seen = decision(&s, &track, &names, true).0.json();
    assert_eq!(seen["opponent"]["spells_traps"], json!([{ "zone": 1, "card": "Mirror Force", "face_down": true }]));
    assert_eq!(seen["opponent_hand_cards"].as_array().unwrap().len() as u64, json["opponent_hand"].as_u64().unwrap());
    // Into the Battle Phase: the attackers.
    let to_bp = d.options.iter().find(|o| o.name == "Go to the Battle Phase").unwrap().response.json();
    s.respond(to_bp).unwrap();
    track.observe(s.messages());
    until(&mut s, &mut track, 1, msg::SELECT_BATTLECMD, |_| true);
    let (view, d) = decision(&s, &track, &names, false);
    let d = d.unwrap();
    assert_eq!(d.kind, Kind::Battle);
    assert_eq!(view.json()["phase"], "Battle Phase");
    let attack = d.options.iter().find(|o| o.name == "Attack with Gene-Warped Warwolf (2000 ATK)").unwrap_or_else(|| panic!("{:?}", named(&d)));
    assert!(has(&d, "End the turn"));
    // The attack's target comes next: Blue-Eyes, named with the attacker; only Blue-Eyes is on the other side.
    let prompt = s.prompt().clone();
    track.answered(&prompt, &attack.response);
    s.respond(attack.response.json()).unwrap();
    track.observe(s.messages());
    until(&mut s, &mut track, 1, msg::SELECT_CARD, |_| true);
    let (_, d) = decision(&s, &track, &names, false);
    let d = d.expect("a target decision: the Blue-Eyes, or cancel");
    assert_eq!(d.kind, Kind::Target);
    assert_eq!(named(&d), vec!["Attack Blue-Eyes White Dragon (3000 ATK) with Gene-Warped Warwolf", "Cancel the attack"]);
}

#[test]
fn a_set_trap_gets_a_chain_decision_with_a_way_to_decline() {
    let field = [spawn(0, SpawnPlace::Monster, "Blue-Eyes White Dragon"), spawn(1, SpawnPlace::SpellSet, "Mirror Force")];
    let Some((mut s, mut track, names)) = start(&field) else { return };
    // Team 0 attacks directly on its second turn; team 1's Mirror Force may chain to the attack.
    for _ in 0..60 {
        let p = s.prompt();
        if p["player"] == 0 && p["type"] == msg::SELECT_BATTLECMD {
            break;
        }
        if p["player"] == 0 && p["type"] == msg::SELECT_IDLECMD && p["to_bp"] == true && track.turn >= 3 {
            s.respond(Response::IdleCmd { action: idle::TO_BP, index: None }.json()).unwrap();
            track.observe(s.messages());
        } else {
            pass(&mut s, &mut track);
        }
    }
    let (_, d) = decision(&s, &track, &names, false);
    let direct = d.unwrap().options.into_iter().find(|o| o.name == "Attack directly with Blue-Eyes White Dragon (3000 ATK)").expect("a direct attack");
    s.respond(direct.response.json()).unwrap();
    track.observe(s.messages());
    until(&mut s, &mut track, 1, msg::SELECT_CHAIN, |p| p["selects"].as_array().is_some_and(|a| !a.is_empty()));
    let (view, d) = decision(&s, &track, &names, false);
    let d = d.unwrap();
    assert_eq!((d.kind, named(&d)), (Kind::Chain, vec!["Don't chain", "Activate Mirror Force"]));
    assert_eq!(d.options[0].response, Response::Chain(None));
    assert_eq!(view.json()["turn"], 3);
}

#[test]
fn the_bots_look_ahead_values_match_the_options_and_leave_its_answer_as_it_was() {
    // Two decisions compared: time for each look-ahead to finish, even with the whole suite running (it failed under load
    // when one was cut short at the 700 ms budget). SAFETY: nextest runs each test in its own process, before the engine starts.
    unsafe { std::env::set_var("YO3_BOT_BUDGET_MS", "30000") };
    let field = [spawn(0, SpawnPlace::Hand, "Blue-Eyes White Dragon"), spawn(0, SpawnPlace::Hand, "Pot of Greed"), spawn(0, SpawnPlace::Hand, "Mirror Force"),
        spawn(1, SpawnPlace::Monster, "Gene-Warped Warwolf")];
    let Some((mut s, track, names)) = start(&field) else { return };
    let Some((mut plain, ..)) = start(&field) else { return };
    let style = json!({ "aggression": 0.0, "caution": 0.0 });
    let (answer, explained) = s.think_explained(style.clone()).unwrap();
    // Asking to explain doesn't change what the bot answers.
    assert_eq!(answer, plain.think(style).unwrap());
    assert!(explained.now.is_some() && explained.options.len() > 1, "{explained:?}");
    let (_, d) = decision(&s, &track, &names, false);
    let d = d.unwrap().explained(&explained, &answer);
    // Every option the look-ahead tried is one the Decision names, and the bot's answer is one of them.
    for (response, _) in &explained.options {
        assert!(d.index_of(response).is_some(), "{response} tried but not named in {:?}", named(&d));
    }
    let bot = d.bot.expect("the bot's answer is a named option");
    // At the idle prompt the last option tried is doing nothing more (a value too), and each action has one.
    let valued = d.options.iter().filter(|o| o.value.is_some()).count();
    assert!(valued >= 2, "{:?}", d.options);
    assert!(d.options[bot].value.is_some(), "the chosen option has its value: {:?}", d.options[bot]);
    let json = d.json();
    assert_eq!(json["bot"], bot + 1);
    assert!(json["options"][bot].get("value").is_some());
    // The bot's answer is the highest value among the actions it weighed (or doing nothing more).
    let best = d.options.iter().filter_map(|o| o.value).fold(f64::NEG_INFINITY, f64::max);
    let stay = d.options.iter().filter(|o| matches!(o.response, Response::IdleCmd { action: idle::TO_BP | idle::TO_EP, .. })).filter_map(|o| o.value).fold(f64::NEG_INFINITY, f64::max);
    assert!(d.options[bot].value.unwrap() >= stay.min(best), "{:?}", d.options);
}

#[test]
fn a_prompt_the_rules_answer_has_nothing_explained_and_no_decision() {
    let Some(dir) = engine_dir() else { return };
    let deck = [card("Gene-Warped Warwolf"); 40];
    let mut s = Scenario::start(&dir, 7, 8000, [(&deck, &[]), (&deck, &[])]).unwrap();
    // The duel opens on an empty chain window: nothing to chain, so the rules answer, and there is nothing to decide.
    assert_eq!(s.prompt()["type"], msg::SELECT_CHAIN);
    let (answer, explained) = s.think_explained(json!({})).unwrap();
    assert_eq!(answer, Response::Chain(None).json());
    assert!(explained.now.is_none() && explained.options.is_empty(), "{explained:?}");
    let names = Arc::new(card_names());
    let view = View::of(s.state(), 0, false, &Track::default(), &names);
    assert!(Decision::of(s.prompt(), &view).is_none());
}
