//! The NPC minds benchmark (#117): a real language model plays Seto Kaiba through the model's brain (`llm_brain`) on one
//! seat of self-played duels, the duel bot plays the other with the same style and the same deck, Kaiba's NPC deck from
//! the client (the duel check's seeded deck without the game), seats alternating, under the duel check. Skipped unless `YO3_BENCH_MODEL` names a model:
//!
//! - `YO3_BENCH_URL` the provider's base address, `YO3_BENCH_MODEL` its model, `YO3_BENCH_TOKEN` its key (optional);
//! - `YO3_BENCH_DUELS=n` duels (4), played side by side; `YO3_BENCH_SEED=s` the first seed (0);
//! - `YO3_BENCH_PLAY=guided|free|own` (guided), `YO3_BENCH_SECONDS` per call (20) and `YO3_BENCH_TURN_SECONDS` (90): the live
//!   defaults;
//! - `YO3_BENCH_OUT=FILE` appends one JSON line per duel (the model, the seat, the winner, the brain's tally with each
//!   call's time, what it said).
//!
//! `tools/engine/minds-bench.py` runs it for several models and makes the table. Set `YO3_SLOW_ANSWER_SECS` higher when
//! many run at once: the duel check fails an engine answer slower than 5 s.
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use yo3_server::duelcheck::selfplay;
use yo3_server::llm_brain::Plan;
use yo3_server::model::{self, Endpoint, Secret};
use yo3_server::settings::LlmPlay;

fn engine_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    if !dir.join("vendor/cardinfo.json").is_file() {
        eprintln!("engine not fetched; skipping");
        return None;
    }
    Some(dir)
}

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn number(name: &str, default: u64) -> u64 {
    var(name).and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// The game's data, when it is installed.
fn game() -> Option<yo3_data::GameData> {
    let game_dir = std::env::var_os("YO3_GAME_DIR").map(PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    if !game_dir.join("package/data002.ypk").is_file() {
        return None;
    }
    yo3_data::GameData::load(&game_dir).ok()
}

/// Kaiba Corporation's NPC deck by Konami id.
fn kaiba_deck(game: &yo3_data::GameData) -> Option<(Vec<u16>, Vec<u16>)> {
    let id = game.npc_ids().into_iter().find(|id| game.npc_name(*id).is_some_and(|n| n.trim() == "Seto Kaiba"))?;
    let d = game.npc_deck(id)?;
    let cid = |rows: &[u16]| -> Vec<u16> { rows.iter().filter_map(|r| game.cards.by_row(*r)).map(|c| c.cid).collect() };
    Some((cid(&d.main), cid(&d.extra)))
}

/// Each card's text by name, as the client shows it (what a model playing on its own judgement reads, #129).
fn card_texts(game: &yo3_data::GameData) -> std::collections::HashMap<String, String> {
    let mut texts = std::collections::HashMap::new();
    for c in game.cards.iter().filter(|c| !c.desc.is_empty()) {
        texts.entry(c.name.clone()).or_insert_with(|| c.desc.clone());
    }
    texts
}

#[test]
fn a_model_plays_kaiba_against_the_duel_bot() {
    let Some(model_name) = var("YO3_BENCH_MODEL") else {
        eprintln!("YO3_BENCH_MODEL not set; skipping");
        return;
    };
    let Some(dir) = engine_dir() else { return };
    // Why a call failed (`llm_brain`'s debug lines), on stderr.
    let _ = tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::new("yo3_server::llm_brain=debug,yo3_server::model=debug")).with_writer(std::io::stderr).try_init();
    let url = var("YO3_BENCH_URL").expect("YO3_BENCH_URL: the provider's base address");
    let endpoint = Endpoint { service: model::Service::of_url(&url), base: model::base_url(&url).unwrap(), model: model_name.clone(), token: var("YO3_BENCH_TOKEN").map(Secret),
        json_mode: Default::default() };
    let plays = match var("YO3_BENCH_PLAY").as_deref() {
        Some("free") => LlmPlay::Free,
        Some("own") => LlmPlay::Own,
        _ => LlmPlay::Guided,
    };
    let mode = match plays { LlmPlay::Free => "free", LlmPlay::Own => "own", _ => "guided" };
    let (duels, first) = (number("YO3_BENCH_DUELS", 4), number("YO3_BENCH_SEED", 0));
    let (wait, turn_wait) = (Duration::from_secs(number("YO3_BENCH_SECONDS", 20)), Duration::from_secs(number("YO3_BENCH_TURN_SECONDS", 90)));
    let kaiba = yo3_server::npc::style("Seto Kaiba");
    let game = game();
    let deck = game.as_ref().and_then(kaiba_deck);
    let texts = Arc::new(game.as_ref().map(card_texts).unwrap_or_default());
    let out = var("YO3_BENCH_OUT").map(|f| Arc::new(std::sync::Mutex::new(std::fs::OpenOptions::new().create(true).append(true).open(f).unwrap())));
    let handles: Vec<_> = (first..first + duels).map(|seed| {
        let (dir, endpoint, kaiba, out, model_name, texts) = (dir.clone(), endpoint.clone(), kaiba.clone(), out.clone(), model_name.clone(), texts.clone());
        let deck = deck.clone().unwrap_or_else(|| selfplay::deck(seed * 2));
        std::thread::spawn(move || {
            // The same deck on both seats, the model on alternate seats: the deck and going first even out.
            let decks = [(&deck.0[..], &deck.1[..]), (&deck.0[..], &deck.1[..])];
            let team = (seed % 2) as usize;
            let stats = Arc::new(yo3_server::llm_voice::Stats::default());
            let mut teams = [false; 2];
            teams[team] = true;
            let plan = Plan { endpoint, plays, speaks: true, calls: 200, wait, turn_wait, blend: 100, stats: stats.clone(), teams, texts: texts.clone() };
            let started = std::time::Instant::now();
            let result = selfplay::play_llm_brains(&dir, seed, decks, false, [kaiba.clone(), kaiba], team, plan);
            let line = match &result {
                Ok(p) => serde_json::json!({
                    "model": model_name, "play_mode": mode, "seed": seed, "team": team, "winner": p.winner, "turns": p.turns, "ended": p.ended,
                    "secs": started.elapsed().as_secs(), "play": stats.play_report(), "says": p.says,
                }),
                Err(e) => serde_json::json!({ "model": model_name, "play_mode": mode, "seed": seed, "team": team, "error": e, "play": stats.play_report() }),
            };
            eprintln!("{line}");
            if let Some(out) = out {
                writeln!(out.lock().unwrap(), "{line}").unwrap();
            }
            result.map(|_| ())
        })
    }).collect();
    let failures: Vec<String> = handles.into_iter().filter_map(|h| h.join().unwrap().err()).collect();
    assert!(failures.is_empty(), "{} duel(s) failed:\n{}", failures.len(), failures.join("\n\n"));
}
