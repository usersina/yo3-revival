//! How balanced our official decks (`engine/added/decks/`) are: each plays every other, the duel bot with its default style on
//! both sides, half the duels with each deck first. A deck's score is its share of wins (draws and stalls count half).
//!
//!     YO3_ROBIN_DUELS=10 YO3_NPC_JOBS=11 cargo nextest run --release -p yo3-server --test deck_round_robin --run-ignored only --no-capture
//!
//! `YO3_ROBIN_DUELS` (default 4) duels per pair; `YO3_ROBIN_ONLY=Name,Name`: only the pairs with one of those decks;
//! `YO3_ROBIN_DECKS=FILE`: more decks, a JSON list of `{"name", "main", "extra"}` (Konami ids), each playing the official decks
//! (only these duels); `YO3_ROBIN_SEED=n`: only the duel with that seed (a report's third column); `YO3_ROBIN_MODE=anime`: anime cards on; `YO3_NPC_JOBS=n` duels at once (4). The bot plays long combos badly: read the large
//! gaps, not the small ones. The duels run under the duel check. Reports in Cargo's test temporary directory:
//! `deck-round-robin-duels.tsv` (a line per duel) and `deck-round-robin.tsv` (a line per deck: its score, its score going first
//! and second, then its points against each other deck). Ignored by default; skipped without the game or the engine.
use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::Value as Json;
use yo3_server::duelcheck::selfplay;

struct Deck {
    name: String,
    cards: [Vec<u16>; 2],
}

#[test]
#[ignore = "half an hour: run it when the banlist, the official decks or the bot change"]
fn every_official_deck_plays_every_other() {
    let game = std::env::var_os("YO3_GAME_DIR").map(PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    let engine = std::env::var_os("YO3_ENGINE_DIR").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../engine"));
    if !game.join("package/data002.ypk").is_file() || !engine.join("vendor/cardinfo.json").is_file() {
        eprintln!("game not installed or engine not fetched; skipping");
        return;
    }
    // nextest runs each test in its own process
    unsafe { std::env::set_var("YO3_ENGINE_DIR", &engine) };
    let number = |name: &str, default: usize| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default).max(1);
    let (per, jobs) = (number("YO3_ROBIN_DUELS", 4), number("YO3_NPC_JOBS", 4));
    let anime = std::env::var("YO3_ROBIN_MODE").is_ok_and(|v| v == "anime");
    let only: Vec<String> = std::env::var("YO3_ROBIN_ONLY").map(|v| v.split(',').map(|s| s.trim().to_string()).collect()).unwrap_or_default();
    let root = std::env::temp_dir().join(format!("yo3-round-robin-{}", std::process::id()));
    let mut cfg = yo3_server::Config::ephemeral(root.clone());
    cfg.game_dir = game;
    let world = yo3_server::game_world(&cfg).unwrap();
    world.settings.set("anime-cards", if anime { "on" } else { "off" }).unwrap();
    // The decks as written: with the printed cards off they would play stand-ins, or not at all.
    world.settings.set("more-cards", "on").unwrap();
    let ids = |rows: &[u16]| rows.iter().map(|row| world.cards.get(row).map_or(0, |c| c.cid)).collect::<Vec<u16>>();
    let mut decks: Vec<Deck> = world.added.official_decks_for(&world.settings.now().cards).iter().map(|d| {
        let placed = world.place_deck(&yo3_server::front::Deck { id: d.recipe_id(), main: d.main.clone(), extra: d.extra.clone(), ..Default::default() });
        Deck { name: d.name.clone(), cards: [ids(&placed.main), ids(&placed.extra)] }
    }).collect();
    let official = decks.len();
    if let Some(file) = std::env::var_os("YO3_ROBIN_DECKS") {
        let more: Vec<Json> = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        let ids = |list: &Json| list.as_array().unwrap().iter().map(|id| id.as_u64().unwrap() as u16).collect::<Vec<u16>>();
        decks.extend(more.iter().map(|d| Deck { name: d["name"].as_str().unwrap().into(), cards: [ids(&d["main"]), ids(&d["extra"])] }));
    }
    // A duel: who goes first, who second, the seed.
    let mut duels: Vec<(usize, usize, u64)> = vec![];
    for k in 0..per {
        for a in 0..decks.len() {
            for b in a + 1..decks.len() {
                if !only.is_empty() && !only.contains(&decks[a].name) && !only.contains(&decks[b].name) { continue }
                if decks.len() > official && (a >= official || b < official) { continue }
                let seed = 50_000 + 1_000 * a as u64 + 37 * b as u64 + 100_000 * k as u64;
                duels.push(if k % 2 == 0 { (a, b, seed) } else { (b, a, seed) });
            }
        }
    }
    eprintln!("{} decks, {} duels", decks.len(), duels.len());
    if let Some(seed) = std::env::var("YO3_ROBIN_SEED").ok().and_then(|v| v.parse::<u64>().ok()) { duels.retain(|d| d.2 == seed) }
    let queue = Mutex::new(duels.iter().enumerate());
    // Per duel: its index, its line and the first player's points, None on an error.
    let results: Mutex<Vec<(usize, String, Option<f64>)>> = Mutex::new(vec![]);
    let started = std::time::Instant::now();
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| loop {
                let Some((index, &(first, second, seed))) = queue.lock().unwrap().next() else { break };
                let (a, b) = (&decks[first], &decks[second]);
                let pair = [(&a.cards[0][..], &a.cards[1][..]), (&b.cards[0][..], &b.cards[1][..])];
                let head = format!("{}\t{}\t{seed}", a.name, b.name);
                let (line, points) = match selfplay::play_bots(&engine, seed, pair, anime, [Json::Null, Json::Null], 0) {
                    Ok(p) => {
                        let (result, points) = match p.winner {
                            Some(0) => ("first", 1.0),
                            Some(_) => ("second", 0.0),
                            None if p.ended => ("draw", 0.5),
                            None => ("stall", 0.5),
                        };
                        (format!("{head}\t{result}\t{}", p.turns), Some(points))
                    }
                    Err(err) => (format!("{head}\terror\t{}", err.replace(['\n', '\t'], " ")), None),
                };
                let mut results = results.lock().unwrap();
                results.push((index, line, points));
                eprintln!("[{}/{} {:.0}s] {}", results.len(), duels.len(), started.elapsed().as_secs_f64(), results.last().unwrap().1);
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|r| r.0);
    // points[deck][other] and as first / second: (points, duels).
    let mut points = vec![vec![(0.0, 0u32); decks.len()]; decks.len()];
    let mut turn = vec![[(0.0, 0u32); 2]; decks.len()];
    for (index, _, won) in &results {
        let (first, second, _) = duels[*index];
        let Some(won) = *won else { continue };
        for (me, other, seat, got) in [(first, second, 0, won), (second, first, 1, 1.0 - won)] {
            for cell in [&mut points[me][other], &mut turn[me][seat]] {
                cell.0 += got;
                cell.1 += 1;
            }
        }
    }
    let share = |cells: &[(f64, u32)]| {
        let (p, n) = cells.iter().fold((0.0, 0), |(p, n), c| (p + c.0, n + c.1));
        if n == 0 { 0.0 } else { p / f64::from(n) }
    };
    let mut order: Vec<usize> = (0..decks.len()).collect();
    order.sort_by(|&a, &b| share(&points[b]).total_cmp(&share(&points[a])));
    let mut summary = format!("deck\tscore\tfirst\tsecond\t{}\n", order.iter().map(|&d| decks[d].name.as_str()).collect::<Vec<_>>().join("\t"));
    for &d in &order {
        let cells: Vec<String> = order.iter().map(|&o| if o == d { "-".into() } else { format!("{}/{}", points[d][o].0, points[d][o].1) }).collect();
        summary += &format!("{}\t{:.2}\t{:.2}\t{:.2}\t{}\n", decks[d].name, share(&points[d]), share(&turn[d][..1]), share(&turn[d][1..]), cells.join("\t"));
    }
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let lines: String = results.iter().map(|r| format!("{}\n", r.1)).collect();
    std::fs::write(dir.join("deck-round-robin-duels.tsv"), format!("first\tsecond\tseed\twinner\tturns\n{lines}")).unwrap();
    std::fs::write(dir.join("deck-round-robin.tsv"), &summary).unwrap();
    eprintln!("{summary}reports in {}", dir.display());
    let _ = std::fs::remove_dir_all(root);
    let errors: Vec<&str> = results.iter().filter(|r| r.2.is_none()).map(|r| r.1.as_str()).collect();
    assert!(errors.is_empty(), "{} duels failed:\n{}", errors.len(), errors.join("\n"));
}
