//! How hard each NPC is: every NPC's deck at every level, played by the duel bot with the character's style (`npc.rs`),
//! against a fixed gauntlet of the client's own preset decks played by the bot with the default style. An NPC's score is
//! its share of wins over the gauntlet (draws and stalls count half), so levels and characters compare on one scale.
//! The gauntlet goes from weak to strong: a starter deck and three Structure Decks of the client.
//!
//!     YO3_BENCH_DUELS=4 YO3_NPC_JOBS=10 cargo nextest run --release -p yo3-server --test npc_difficulty --run-ignored only --no-capture
//!
//! `YO3_BENCH_RIVALS=Name,Name`: those NPCs' level-3 decks join the gauntlet, played with their characters' styles (the
//! Boss decks' top: a Boss deck measured against other Boss decks; an NPC does not play its own). `YO3_BENCH_LEVELS=3`:
//! only those levels. `YO3_BENCH_OFFICIAL=1`: our official decks (`engine/added/decks/`) play the gauntlet too, printed,
//! with the default style (level 0 in the reports), so their duels run under the duel check as well.
//! `YO3_BENCH_DUELS` (default 2) duels per gauntlet deck, half with the NPC first; `YO3_BENCH_MODE` printed (default:
//! the printed cards on), anime (the anime cards on too), both, or 2011 (nothing added: a new server's switches). Each
//! plays the decks `World::npc_deck` picks then; `YO3_NPC_ONLY=Name,Name`
//! only those (an official deck as "Official: NAME"); `YO3_NPC_JOBS=n` duels at once (4). The duels are played under the
//! duel check, as the self-play's.
//! Two reports in Cargo's test temporary directory: `npc-difficulty-duels.tsv` (one line per duel) and
//! `npc-difficulty.tsv` (one line per NPC level and mode: the score, then wins/duels against each gauntlet deck).
//! Ignored by default: the full run takes an hour or more. Skipped without the game or the engine.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::Value as Json;
use yo3_server::duelcheck::selfplay;

/// The gauntlet: client preset ids, weak to strong (`yo3-server recipes` lists them).
const GAUNTLET: [(u32, &str); 4] = [(1, "starter"), (15, "dragons"), (16, "monarchs"), (18, "synchro")];

struct Duel {
    npc: usize,
    gauntlet: usize,
    seed: u64,
    npc_first: bool,
}

/// Which cards are in play: the report's name, the anime cards, the printed ones.
#[derive(Clone, Copy, PartialEq)]
struct Mode {
    name: &'static str,
    anime: bool,
    more: bool,
}

const PRINTED: Mode = Mode { name: "printed", anime: false, more: true };
const ANIME: Mode = Mode { name: "anime", anime: true, more: true };
const CLASSIC: Mode = Mode { name: "2011", anime: false, more: false };

impl Mode {
    fn put_on(self, world: &yo3_server::front::World) {
        world.settings.set("anime-cards", if self.anime { "on" } else { "off" }).unwrap();
        world.settings.set("more-cards", if self.more { "on" } else { "off" }).unwrap();
    }
}

/// A gauntlet deck: a client preset (any mode) or a rival NPC's level 3 (`mode`: the one its deck is for).
struct Rival {
    name: String,
    mode: Option<Mode>,
    deck: [Vec<u16>; 2],
    style: Json,
}

struct Entry {
    name: String,
    id: u32,
    level: usize,
    mode: Mode,
    deck: [Vec<u16>; 2],
    style: Json,
}

#[test]
#[ignore = "an hour or more: run it when NPC decks or the bot change"]
fn every_npc_level_plays_the_gauntlet() {
    let game = std::env::var_os("YO3_GAME_DIR").map(PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    let engine = std::env::var_os("YO3_ENGINE_DIR").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../engine"));
    if !game.join("package/data002.ypk").is_file() || !engine.join("vendor/cardinfo.json").is_file() {
        eprintln!("game not installed or engine not fetched; skipping");
        return;
    }
    // nextest runs each test in its own process
    unsafe { std::env::set_var("YO3_ENGINE_DIR", &engine) };
    let root = std::env::temp_dir().join(format!("yo3-npc-difficulty-{}", std::process::id()));
    let mut cfg = yo3_server::Config::ephemeral(root.clone());
    cfg.game_dir = game.clone();
    let world = yo3_server::game_world(&cfg).unwrap();
    let data = yo3_data::GameData::load(&game).unwrap();
    let per: u64 = std::env::var("YO3_BENCH_DUELS").ok().and_then(|v| v.parse().ok()).unwrap_or(2).max(1);
    let modes: &[Mode] = match std::env::var("YO3_BENCH_MODE").as_deref() {
        Ok("anime") => &[ANIME],
        Ok("both") => &[PRINTED, ANIME],
        Ok("2011") => &[CLASSIC],
        _ => &[PRINTED],
    };
    let only: Vec<String> = std::env::var("YO3_NPC_ONLY").map(|v| v.split(',').map(|s| s.trim().to_string()).collect()).unwrap_or_default();
    let cid = |row: &u16| world.cards.get(row).map_or(0, |c| c.cid);
    let ids = |rows: &[u16]| rows.iter().map(cid).collect::<Vec<u16>>();
    let rivals: Vec<String> = std::env::var("YO3_BENCH_RIVALS").map(|v| v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
    let levels: Vec<usize> = std::env::var("YO3_BENCH_LEVELS").map(|v| v.split(',').filter_map(|s| s.trim().parse().ok()).collect()).unwrap_or_default();
    // The gauntlet per mode: the client's presets, then the rivals' level-3 decks (by mode: their anime deck with anime on).
    let mut gauntlet: Vec<Rival> = GAUNTLET.iter().map(|&(id, name)| {
        let deck = data.decks.iter().find(|d| d.id == id).unwrap_or_else(|| panic!("the client has no preset {id} ({name})"));
        let placed = world.place_deck(&yo3_server::front::Deck { id, main: deck.main.clone(), extra: deck.extra.clone(), ..Default::default() });
        Rival { name: name.to_string(), mode: None, deck: [ids(&placed.main), ids(&placed.extra)], style: Json::Null }
    }).collect();
    for &mode in modes {
        mode.put_on(&world);
        for rival in &rivals {
            let id = world.npcs.iter().copied().filter(|id| world.npc_names.get(id) == Some(rival)).max()
                .unwrap_or_else(|| panic!("no NPC named {rival}"));
            let placed = world.place_deck(&world.npc_deck(id).unwrap());
            gauntlet.push(Rival { name: rival.clone(), mode: Some(mode), deck: [ids(&placed.main), ids(&placed.extra)],
                style: world.npc_styles.get(&id).cloned().unwrap_or(Json::Null) });
        }
    }
    let mut entries = vec![];
    for &mode in modes {
        mode.put_on(&world);
        for &id in &world.npcs {
            let name = world.npc_names.get(&id).cloned().unwrap_or_default();
            if !only.is_empty() && !only.contains(&name) || !levels.is_empty() && !levels.contains(&(((id - 120) % 3) as usize + 1)) {
                continue;
            }
            let Some(deck) = world.npc_deck(id) else { continue };
            let placed = world.place_deck(&deck);
            entries.push(Entry {
                name, id, level: ((id - 120) % 3) as usize + 1, mode, deck: [ids(&placed.main), ids(&placed.extra)],
                style: world.npc_styles.get(&id).cloned().unwrap_or(Json::Null),
            });
        }
    }
    if std::env::var("YO3_BENCH_OFFICIAL").is_ok_and(|v| v == "1") {
        let mode = if modes.contains(&CLASSIC) { CLASSIC } else { PRINTED };
        mode.put_on(&world);
        for d in world.added.official_decks_for(&world.settings.now().cards) {
            // YO3_NPC_ONLY names an official deck as its entry does: "Official: Ra".
            if !only.is_empty() && !only.contains(&format!("Official: {}", d.name)) {
                continue;
            }
            let placed = world.place_deck(&yo3_server::front::Deck { id: d.recipe_id(), main: d.main.clone(), extra: d.extra.clone(), ..Default::default() });
            entries.push(Entry { name: format!("Official: {}", d.name), id: d.recipe_id(), level: 0, mode,
                deck: [ids(&placed.main), ids(&placed.extra)], style: Json::Null });
        }
    }
    let mut duels = vec![];
    for (n, e) in entries.iter().enumerate() {
        for (g, rival) in gauntlet.iter().enumerate() {
            if rival.mode.is_some_and(|m| m != e.mode) || rival.name == e.name {
                continue;
            }
            for k in 0..per {
                duels.push(Duel { npc: n, gauntlet: g, seed: 11_000 + 101 * u64::from(e.id) + 17 * g as u64 + k, npc_first: k % 2 == 0 });
            }
        }
    }
    eprintln!("{} NPC levels, {} duels", entries.len(), duels.len());
    let jobs: usize = std::env::var("YO3_NPC_JOBS").ok().and_then(|v| v.parse().ok()).unwrap_or(4).max(1);
    let queue = Mutex::new(duels.iter().enumerate());
    // Per duel: its index, its line, and the NPC's points (1 a win, 0.5 a draw or stall, 0 a loss), None on an error.
    let results: Mutex<Vec<(usize, String, Option<f64>)>> = Mutex::new(vec![]);
    let started = std::time::Instant::now();
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| loop {
                let Some((index, d)) = queue.lock().unwrap().next() else { break };
                let e = &entries[d.npc];
                let rival = &gauntlet[d.gauntlet];
                let npc_team = usize::from(!d.npc_first);
                let mut decks: [(&[u16], &[u16]); 2] = [(&rival.deck[0], &rival.deck[1]), (&rival.deck[0], &rival.deck[1])];
                decks[npc_team] = (&e.deck[0], &e.deck[1]);
                let mut styles = [rival.style.clone(), rival.style.clone()];
                styles[npc_team] = e.style.clone();
                let head = format!("{}\t{}\t{}\t{}\t{}\t{}\t{}", e.name, e.id, e.level, e.mode.name,
                    rival.name, d.seed, if d.npc_first { "first" } else { "second" });
                let (line, points) = match selfplay::play_bots(&engine, d.seed, decks, e.mode.anime, styles, 1 - npc_team) {
                    Ok(p) => {
                        let (result, points) = match p.winner {
                            Some(w) if w as usize == npc_team => ("win", 1.0),
                            Some(_) => ("loss", 0.0),
                            None if p.ended => ("draw", 0.5),
                            None => ("stall", 0.5),
                        };
                        (format!("{head}\t{result}\t{}\t{}", p.turns, p.longest_thought_ms), Some(points))
                    }
                    Err(err) => (format!("{head}\terror\t\t{}", err.replace(['\n', '\t'], " ")), None),
                };
                let done = results.lock().unwrap().len() + 1;
                eprintln!("[{done}/{} {:.0}s] {line}", duels.len(), started.elapsed().as_secs_f64());
                results.lock().unwrap().push((index, line, points));
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|r| r.0);
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let lines: String = results.iter().map(|r| format!("{}\n", r.1)).collect();
    std::fs::write(dir.join("npc-difficulty-duels.tsv"),
        format!("name\tid\tlevel\tmode\tgauntlet\tseed\tturn\tresult\tturns\tthink_ms\n{lines}")).unwrap();
    // Per NPC level: points and duels against each gauntlet deck, by its name (a rival's two modes share a column).
    let mut columns: Vec<&str> = vec![];
    for r in &gauntlet {
        if !columns.contains(&r.name.as_str()) {
            columns.push(&r.name);
        }
    }
    let mut table: BTreeMap<usize, Vec<(f64, u32)>> = BTreeMap::new();
    for (index, _, points) in &results {
        let d = &duels[*index];
        let column = columns.iter().position(|c| *c == gauntlet[d.gauntlet].name).unwrap();
        let cell = &mut table.entry(d.npc).or_insert_with(|| vec![(0.0, 0); columns.len()])[column];
        if let Some(p) = points {
            cell.0 += p;
            cell.1 += 1;
        }
    }
    let mut summary = format!("name\tid\tlevel\tmode\tscore\t{}\n", columns.join("\t"));
    let mut rows: Vec<(f64, String)> = table.iter().map(|(&n, cells)| {
        let e = &entries[n];
        let (points, played) = cells.iter().fold((0.0, 0), |(p, k), c| (p + c.0, k + c.1));
        let score = if played == 0 { 0.0 } else { points / f64::from(played) };
        let cells: Vec<String> = cells.iter().map(|c| format!("{}/{}", c.0, c.1)).collect();
        (score, format!("{}\t{}\t{}\t{}\t{:.2}\t{}", e.name, e.id, e.level, e.mode.name, score, cells.join("\t")))
    }).collect();
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, row) in &rows {
        summary += row;
        summary.push('\n');
    }
    std::fs::write(dir.join("npc-difficulty.tsv"), &summary).unwrap();
    eprintln!("{summary}reports in {}", dir.display());
    let _ = std::fs::remove_dir_all(root);
    let errors: Vec<&str> = results.iter().filter(|r| r.2.is_none()).map(|r| r.1.as_str()).collect();
    assert!(errors.is_empty(), "{} duels failed:\n{}", errors.len(), errors.join("\n"));
}
