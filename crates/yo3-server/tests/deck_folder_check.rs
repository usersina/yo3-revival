//! A folder of EDOPro decks through the real importer, for a person to read: what each deck would leave out, and over
//! all of them which cards are missing and why. `YO3_DECKS=FOLDER` (its subfolders too) runs it, else it passes at once:
//!
//! ```bash
//! YO3_DECKS=~/.local/opt/edopro/app/deck cargo nextest run --release -p yo3-server --test deck_folder_check --no-capture
//! ```
//!
//! `YO3_DECKS_SHOWN=1` counts only the kinds of cards the client can show (no Xyz, Link or Pendulum Monsters).
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use yo3_server::ydk::{Passcodes, Why, Ydk, import};

fn decks(folder: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() { decks(&path, out) } else if path.extension().is_some_and(|e| e == "ydk") { out.push(path) }
    }
}

#[test]
fn every_deck_of_a_folder() {
    let Some(folder) = std::env::var_os("YO3_DECKS").map(PathBuf::from) else { return };
    let shown_only = std::env::var_os("YO3_DECKS_SHOWN").is_some();
    let engine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    let passcodes = Passcodes::load(&engine).unwrap();
    // The rows this server lists: the game's cards and the added ones, by Konami id or stand-in.
    let names = yo3_server::duelcheck::scenario::card_names();
    let mut files = vec![];
    decks(&folder, &mut files);
    assert!(!files.is_empty(), "no .ydk file in {}", folder.display());
    // Each missing card: how many decks want it, in which of them.
    let mut missing: BTreeMap<(Why, String), Vec<String>> = BTreeMap::new();
    let (mut whole, mut bad) = (0, 0);
    for file in &files {
        let name = file.strip_prefix(&folder).unwrap_or(file).display().to_string();
        let ydk = match std::fs::read(file).map_err(|e| e.to_string()).and_then(|t| Ydk::parse(&String::from_utf8_lossy(&t)).map_err(|e| e.to_string())) {
            Ok(ydk) => ydk,
            Err(e) => { bad += 1; println!("{name}: {e}"); continue }
        };
        let mut got = import(&ydk, &passcodes, |cid| names.contains_key(&cid).then_some(cid));
        if shown_only { got.unknown.retain(|l| !matches!(l.why, Why::CantShow(_) | Why::Token)) }
        if got.unknown.is_empty() { whole += 1; continue }
        let copies: usize = got.unknown.iter().map(|l| l.copies).sum();
        println!("{name}: {copies} left out");
        for l in got.unknown {
            let decks = missing.entry((l.why, l.name.map_or_else(|| l.passcode.to_string(), |n| format!("{n} [{}]", l.passcode)))).or_default();
            if !decks.contains(&name) { decks.push(name.clone()) }
        }
    }
    println!("\n{} deck(s): {whole} whole, {} with cards left out, {bad} unreadable", files.len(), files.len() - whole - bad);
    let mut whys: Vec<Why> = missing.keys().map(|k| k.0).collect();
    whys.dedup();
    for why in whys {
        let mut of: Vec<(&String, usize)> = missing.iter().filter(|(k, _)| k.0 == why).map(|(k, d)| (&k.1, d.len())).collect();
        of.sort_by_key(|(name, n)| (std::cmp::Reverse(*n), name.to_string()));
        println!("\n## {} ({} cards)", why.text(), of.len());
        for (name, n) in of { println!("{n}\t{name}") }
    }
}
