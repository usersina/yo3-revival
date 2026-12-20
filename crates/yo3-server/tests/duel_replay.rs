//! `--duel-replay` (the testing aid): a recorded duel's start and answers, given back to a new engine, play the same
//! duel, message for message; an answer that differs ends the replay and the bot thinks again.
use serde_json::{Value as Json, json};
use yo3_server::duelcheck::scenario::{card, engine_dir};
use yo3_server::engine::{Engine, Spawn};
use yo3_server::recordings::{Recorded, Recordings, Seat};

/// A duel the bot plays on both sides, recorded: its engine messages and the recording's file.
fn recorded_duel(dir: &std::path::Path, data: &std::path::Path) -> (Vec<Json>, std::path::PathBuf) {
    let deck: Vec<u16> = ["Sangan", "Gene-Warped Warwolf", "Mystical Space Typhoon", "Dark Hole", "Mirror Force", "D.D. Crow", "Card Trooper", "Jar of Greed"]
        .iter().map(|n| card(n)).cycle().take(40).collect();
    let recordings = Recordings::at(data);
    let seats = [Seat { player_id: Some(1001), name: "Yugi".into() }, Seat { player_id: None, name: "Kaiba".into() }];
    let mut engine = Engine::start(dir).expect("the engine program runs");
    let recorder = recordings.start_with("npc", &seats, Some([1, 0]), yo3_server::recordings::Pools::new(false, true), None).unwrap();
    let path = recordings.find(recorder.id()).unwrap();
    engine.record_to(recorder);
    engine.spawn_at_start(Spawn::parse_list(&format!("1:grave:{},0:hand:{}", card("Kuriboh"), card("Dark Hole"))).unwrap());
    let mut answer = engine.new_duel_with(41, 8000, [(&deck, &[]), (&deck, &[])], &Default::default(), &[]).unwrap();
    let mut messages = answer.messages.clone();
    for _ in 0..400 {
        if answer.status != "await" { break }
        let response = engine.think(json!({ "policy": "simple" })).expect("an answer");
        answer = engine.respond(response).expect("the engine answers");
        messages.extend(answer.messages.iter().cloned());
    }
    (messages, path)
}

#[test]
fn a_replayed_duel_plays_message_for_message_as_recorded() {
    let Some(dir) = engine_dir() else { return };
    let data = std::env::temp_dir().join(format!("yo3-duel-replay-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);
    let (original, path) = recorded_duel(&dir, &data);
    let replay = Recorded::load(&path).unwrap();
    assert_eq!(replay.player_team, Some(1));
    assert!(replay.answers.len() > 20, "a duel of some length: {}", replay.answers.len());

    let mut engine = Engine::start(&dir).unwrap();
    engine.replay(replay.answers.clone());
    let mut answer = engine.new_duel_replayed(&replay, &Default::default()).unwrap();
    let mut messages = answer.messages.clone();
    while engine.replay_next().is_some() && answer.status == "await" {
        // Whatever the bot would say, a replay's thinking is the recording's answer.
        let response = engine.think(json!({ "policy": "simple" })).unwrap();
        answer = engine.respond(response).unwrap();
        messages.extend(answer.messages.iter().cloned());
    }
    assert_eq!(messages.len(), original.len(), "as many messages");
    assert!(messages == original, "the same duel, message for message");

    // An answer that differs from the recording's ends the replay.
    let mut engine = Engine::start(&dir).unwrap();
    engine.replay(replay.answers.clone());
    let answer = engine.new_duel_replayed(&replay, &Default::default()).unwrap();
    assert_eq!(answer.status, "await");
    let recorded = engine.replay_next().cloned().unwrap();
    let other = engine.think(json!({ "policy": "simple" })).unwrap();
    assert_eq!(other, recorded, "the replay's thought");
    let _ = engine.respond(json!({ "type": 99, "index": 12345 }));
    assert!(engine.replay_next().is_none(), "the replay ended at the answer that differed");
    let _ = std::fs::remove_dir_all(&data);
}
