//! Tag duels (#97) under the duel check: four seeded decks, each team's partner swapping in at its turns
//! (MSG_TAG_SWAP), the client's view (hand back onto the Deck, the partner's Deck and Extra Deck in the card table with
//! their counts, the partner's hand drawn) compared with the engine after every step. Skipped unless engine/fetch.sh has
//! run. `YO3_CHECK_DUELS=n` plays n duels per test instead of 20 (2 tests); `YO3_CHECK_SEED=s` replays seed s alone.
use std::path::PathBuf;

use yo3_server::duelcheck::selfplay;

fn engine_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    if !dir.join("vendor/cardinfo.json").is_file() {
        eprintln!("engine not fetched; skipping");
        return None;
    }
    Some(dir)
}

/// One seed: four decks of their own, the client on alternating sides, as against a player every third seed.
fn play(dir: &std::path::Path, seed: u64) -> Result<selfplay::Played, String> {
    let [a, b, pa, pb] = [0, 1, 2, 3].map(|k| selfplay::deck(seed * 4 + k + 7_000));
    let decks = [(&a.0[..], &a.1[..]), (&b.0[..], &b.1[..])];
    selfplay::play_tag(dir, seed, decks, [pa, pb], (seed % 2) as usize, seed.is_multiple_of(3))
}

fn run(part: u64) {
    let Some(dir) = engine_dir() else { return };
    let per: u64 = std::env::var("YO3_CHECK_DUELS").ok().and_then(|n| n.parse().ok()).unwrap_or(20);
    let seeds = match std::env::var("YO3_CHECK_SEED").ok().and_then(|n| n.parse::<u64>().ok()) {
        Some(seed) if part == 0 => seed..seed + 1,
        Some(_) => return,
        None => part * per..(part + 1) * per,
    };
    let (mut failures, mut swaps) = (vec![], 0);
    for seed in seeds {
        match play(&dir, seed) {
            Ok(played) => swaps += played.kinds.get(&161).copied().unwrap_or(0),
            Err(e) => failures.push(e),
        }
    }
    assert!(failures.is_empty(), "{} tag duels left the engine:\n{}", failures.len(), failures.join("\n\n"));
    assert!(swaps > 0, "no tag swap was played");
}

#[test]
fn tag_duels_part_0() {
    run(0);
}

#[test]
fn tag_duels_part_1() {
    run(1);
}
