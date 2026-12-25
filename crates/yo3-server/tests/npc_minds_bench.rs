//! The NPC minds benchmark (#117): a real language model plays Seto Kaiba through the model's brain (`llm_brain`) on one
//! seat of self-played duels, the duel bot plays the other with the same style and the same deck, Kaiba's NPC deck from
//! the client (the duel check's seeded deck without the game), seats alternating, under the duel check. Skipped unless `YO3_BENCH_MODEL` names a model
//! or `YO3_BENCH_DATA` a data folder, or `YO3_BENCH_PLAY` is `bot`:
//!
//! - `YO3_BENCH_URL` the provider's base address, `YO3_BENCH_MODEL` its model, `YO3_BENCH_TOKEN` its key (optional);
//! - `YO3_BENCH_DUELS=n` duels (4), played side by side; `YO3_BENCH_SEED=s` the first seed (0);
//! - `YO3_BENCH_PLAY=guided|free|own` (guided), `YO3_BENCH_SECONDS` per call (20) and `YO3_BENCH_TURN_SECONDS` (90): the live
//!   defaults;
//! - `YO3_BENCH_OUT=FILE` appends one JSON line per duel (the model, the seat, the winner, the brain's tally with each
//!   call's time, what it said).
//!
//! - `YO3_BENCH_DATA=DIR` instead of the address, model and key: the provider in use in that data folder (its key opened
//!   from its seal, never shown); `YO3_BENCH_MODEL` then names another of its models;
//! - `YO3_BENCH_NPCS=Name:level,Name:level` those characters' decks and styles in turn instead of Kaiba's, each deal played
//!   twice with the sides swapped (the same seed, so luck evens out); `YO3_BENCH_JOBS=n` duels at once (all);
//! - `YO3_BENCH_FORECAST=1` with `own`: the model also sees the bot's look-ahead value of each option;
//! - `YO3_BENCH_PLAY=bot` plays no model: the bot against itself, `YO3_BENCH_STYLE` and `YO3_BENCH_RIVAL_STYLE` (JSON)
//!   added to each side's style, to measure a change to the bot on the same deals.
//!
//! `tools/engine/minds-bench.py` runs it for several models and makes the table. Set `YO3_SLOW_ANSWER_SECS` higher when
//! many run at once: the duel check fails an engine answer slower than 5 s.
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value as Json;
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

/// The provider to ask: the one in use in `YO3_BENCH_DATA`'s data folder, else `YO3_BENCH_URL`'s with its model and key.
fn endpoint() -> Option<Endpoint> {
    if let Some(dir) = var("YO3_BENCH_DATA").map(PathBuf::from) {
        let providers = model::load(&dir).expect("the data folder's providers");
        let stored = providers.used().expect("a provider in use");
        let key = yo3_server::staff_mfa::load_key_file(&dir, model::KEY_FILE).expect("the key file");
        let token = stored.token.as_ref().map(|t| Secret(model::open_token(&key, t).expect("the token opens")));
        let mut endpoint = Endpoint::of(stored, token).expect("a complete provider");
        if let Some(name) = var("YO3_BENCH_MODEL") {
            endpoint.model = name;
        }
        return Some(endpoint);
    }
    let model = var("YO3_BENCH_MODEL")?;
    let url = var("YO3_BENCH_URL").expect("YO3_BENCH_URL: the provider's base address");
    Some(Endpoint { service: model::Service::of_url(&url), base: model::base_url(&url).unwrap(), model, token: var("YO3_BENCH_TOKEN").map(Secret), json_mode: Default::default() })
}

/// A character to play: its name, deck by Konami id and style.
#[derive(Clone)]
struct Seat {
    npc: String,
    level: usize,
    deck: (Vec<u16>, Vec<u16>),
    style: Json,
}

/// `YO3_BENCH_NPCS`' characters with the decks they play on a new server with the printed cards on.
fn characters(list: &str) -> Vec<Seat> {
    let mut cfg = yo3_server::Config::ephemeral(std::env::temp_dir().join(format!("yo3-minds-bench-{}", std::process::id())));
    cfg.game_dir = std::env::var_os("YO3_GAME_DIR").map(PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    let world = yo3_server::game_world(&cfg).unwrap();
    world.settings.set("more-cards", "on").unwrap();
    let ids = |rows: &[u16]| rows.iter().map(|r| world.cards.get(r).map_or(0, |c| c.cid)).collect::<Vec<u16>>();
    list.split(',').map(|entry| {
        let (name, level) = entry.trim().split_once(':').unwrap_or((entry.trim(), "3"));
        let level: usize = level.parse().expect("a level");
        let id = world.npcs.iter().copied().find(|id| world.npc_names.get(id).is_some_and(|n| n == name) && (id - 120) % 3 + 1 == level as u32)
            .unwrap_or_else(|| panic!("no NPC {name} at level {level}"));
        let placed = world.place_deck(&world.npc_deck(id).unwrap());
        Seat { npc: name.into(), level, deck: (ids(&placed.main), ids(&placed.extra)), style: world.npc_styles.get(&id).cloned().unwrap_or(Json::Null) }
    }).collect()
}

/// `style` with the JSON object in the environment variable `name` added.
fn with(style: &Json, name: &str) -> Json {
    let mut style = if style.is_object() { style.clone() } else { serde_json::json!({}) };
    if let Some(Json::Object(more)) = var(name).map(|v| serde_json::from_str(&v).expect("a style as JSON")) {
        for (k, v) in more {
            style[k] = v;
        }
    }
    style
}

#[test]
fn a_model_plays_kaiba_against_the_duel_bot() {
    let play = var("YO3_BENCH_PLAY").unwrap_or_else(|| "guided".into());
    let endpoint = if play == "bot" { None } else { endpoint() };
    if endpoint.is_none() && play != "bot" {
        eprintln!("YO3_BENCH_MODEL not set; skipping");
        return;
    }
    let Some(dir) = engine_dir() else { return };
    // Why a call failed and what the model and the bot each wanted (`llm_brain`'s debug lines), on stderr.
    let _ = tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::new("yo3_server::llm_brain=debug,yo3_server::model=debug"))
        .with_ansi(false).with_thread_names(true).with_writer(std::io::stderr).try_init();
    let plays = match play.as_str() {
        "free" => LlmPlay::Free,
        "own" => LlmPlay::Own,
        _ => LlmPlay::Guided,
    };
    let model_name = endpoint.as_ref().map_or_else(|| "bot".to_string(), |e| e.model.clone());
    let (duels, first) = (number("YO3_BENCH_DUELS", 4), number("YO3_BENCH_SEED", 0));
    let (wait, turn_wait) = (Duration::from_secs(number("YO3_BENCH_SECONDS", 20)), Duration::from_secs(number("YO3_BENCH_TURN_SECONDS", 90)));
    let game = game();
    let texts = Arc::new(game.as_ref().map(card_texts).unwrap_or_default());
    let named = var("YO3_BENCH_NPCS").map(|list| characters(&list));
    let kaiba = Seat { npc: "Seto Kaiba".into(), level: 1, deck: game.as_ref().and_then(kaiba_deck).unwrap_or_default(), style: yo3_server::npc::style("Seto Kaiba") };
    let mut out = var("YO3_BENCH_OUT").map(|f| std::fs::OpenOptions::new().create(true).append(true).open(f).unwrap());
    let next = std::sync::atomic::AtomicU64::new(first);
    let results: Mutex<(Option<std::fs::File>, Vec<String>)> = Mutex::new((out.take(), vec![]));
    std::thread::scope(|scope| {
        for _ in 0..number("YO3_BENCH_JOBS", duels).clamp(1, duels.max(1)) {
            scope.spawn(|| loop {
                let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if n >= first + duels { break }
                // With named characters: one deal, both sides of it, then the next character.
                let (seat, seed) = match &named {
                    Some(list) => (list[(n / 2) as usize % list.len()].clone(), 20_000 + n / 2),
                    None => (Seat { deck: if kaiba.deck.0.is_empty() { selfplay::deck(n * 2) } else { kaiba.deck.clone() }, ..kaiba.clone() }, n),
                };
                // The same deck on both seats, the model on alternate seats: the deck and going first even out.
                let decks = [(&seat.deck.0[..], &seat.deck.1[..]), (&seat.deck.0[..], &seat.deck.1[..])];
                let team = (n % 2) as usize;
                let stats = Arc::new(yo3_server::llm_voice::Stats::default());
                let mut styles = [with(&seat.style, "YO3_BENCH_RIVAL_STYLE"), with(&seat.style, "YO3_BENCH_RIVAL_STYLE")];
                styles[team] = with(&seat.style, "YO3_BENCH_STYLE");
                let started = std::time::Instant::now();
                let result = match &endpoint {
                    None => selfplay::play_bots(&dir, seed, decks, false, styles, team),
                    Some(endpoint) => {
                        let mut teams = [false; 2];
                        teams[team] = true;
                        let plan = Plan { endpoint: endpoint.clone(), plays, speaks: var("YO3_BENCH_QUIET").is_none(), calls: 200, wait, turn_wait, blend: number("YO3_BENCH_BLEND", 100) as u32,
                            stats: stats.clone(), teams, texts: texts.clone(), npc: seat.npc.clone(),
                            forecast: var("YO3_BENCH_FORECAST").is_some() };
                        let _duel = tracing::debug_span!("duel", n).entered();
                        selfplay::play_llm_brains(&dir, seed, decks, false, styles, team, plan)
                    }
                };
                let mut line = serde_json::json!({ "model": model_name, "play_mode": play, "seed": n, "npc": seat.npc, "level": seat.level, "team": team,
                    "secs": started.elapsed().as_secs(), "play": stats.play_report() });
                match &result {
                    Ok(p) => {
                        line["winner"] = serde_json::json!(p.winner);
                        line["turns"] = serde_json::json!(p.turns);
                        line["ended"] = serde_json::json!(p.ended);
                        line["lp"] = serde_json::json!(p.lp);
                        line["thought_ms"] = serde_json::json!(p.longest_thought_ms);
                        line["says"] = serde_json::json!(p.says);
                    }
                    Err(e) => line["error"] = serde_json::json!(e),
                }
                eprintln!("{line}");
                let mut results = results.lock().unwrap();
                if let Some(out) = &mut results.0 {
                    writeln!(out, "{line}").unwrap();
                }
                results.1.extend(result.err());
            });
        }
    });
    let failures = results.into_inner().unwrap().1;
    assert!(failures.is_empty(), "{} duel(s) failed:\n{}", failures.len(), failures.join("\n\n"));
}
