//! The player's own EDOPro, when a deck is saved into its `deck` folder: which of the deck's cards it is too old to have.
//! EDOPro opens a deck without the passcodes its card databases lack and says nothing of them, so a deck with cards
//! printed since the last update looked like one we had cut (a player's report, 2026-12-29). Its files are only read.
use std::path::{Path, PathBuf};

use serde_json::Value;

/// The card databases of the EDOPro whose `deck` folder holds `file`: beside it, in `expansions` and in each update
/// repository. Empty when the file is saved anywhere else.
fn databases(file: &Path) -> Vec<PathBuf> {
    let Some(root) = file.parent().filter(|p| p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("deck"))).and_then(Path::parent) else { return vec![] };
    let mut folders = vec![root.to_path_buf(), root.join("expansions")];
    folders.extend(std::fs::read_dir(root.join("repositories")).into_iter().flatten().filter_map(Result::ok).map(|e| e.path()));
    let files = folders.iter().filter_map(|f| std::fs::read_dir(f).ok()).flatten().filter_map(Result::ok).map(|e| e.path());
    files.filter(|f| f.extension().is_some_and(|e| e.eq_ignore_ascii_case("cdb"))).collect()
}

/// Which of `codes` no database has; an error when one can't be read (it may be the one that has them).
fn lacking(databases: &[PathBuf], codes: &[u32]) -> rusqlite::Result<Vec<u32>> {
    let mut left = codes.to_vec();
    for file in databases {
        let db = rusqlite::Connection::open_with_flags(file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let mut has = db.prepare("SELECT 1 FROM datas WHERE id = ?1")?;
        let mut still = vec![];
        for code in left { if !has.exists([code])? { still.push(code) } }
        left = still;
    }
    Ok(left)
}

/// The sentence after an export (`answer`: the server's, with `ydk` and `names`) saved as `file`, when that EDOPro lacks some
/// of its cards. None when it has them all, or the file isn't in an EDOPro's deck folder.
pub fn too_old_for(file: &Path, answer: &Value) -> Option<String> {
    let deck = yo3_server::ydk::Ydk::parse(answer["ydk"].as_str()?).ok()?;
    let databases = databases(file);
    if databases.is_empty() { return None }
    let codes: Vec<u32> = [deck.main, deck.extra, deck.side].concat();
    let mut distinct: Vec<u32> = vec![];
    for &code in &codes { if !distinct.contains(&code) { distinct.push(code) } }
    let lacking = lacking(&databases, &distinct).ok()?;
    if lacking.is_empty() { return None }
    let copies = |code: u32| codes.iter().filter(|&&c| c == code).count();
    let names: Vec<String> = lacking.iter().map(|&code| {
        let name = answer["names"][code.to_string()].as_str().map_or_else(|| code.to_string(), str::to_owned);
        if copies(code) > 1 { format!("{name} ×{}", copies(code)) } else { name }
    }).collect();
    let n: usize = lacking.iter().map(|&code| copies(code)).sum();
    let cards = if n == 1 { "1 card".to_owned() } else { format!("{n} cards") };
    Some(format!("Your EDOPro doesn't know {cards} of it yet and opens the deck without {}: {}. Update EDOPro to get {}.",
        if n == 1 { "it" } else { "them" }, names.join(", "), if n == 1 { "it" } else { "them" }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edopro_too_old_for_a_decks_cards_is_told_of() {
        let root = std::env::temp_dir().join(format!("yo3-edopro-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for folder in ["deck", "expansions", "repositories/delta"] { std::fs::create_dir_all(root.join(folder)).unwrap() }
        let database = |file: &str, codes: &[u32]| {
            let db = rusqlite::Connection::open(root.join(file)).unwrap();
            db.execute("CREATE TABLE datas (id INTEGER PRIMARY KEY)", []).unwrap();
            for c in codes { db.execute("INSERT INTO datas VALUES (?1)", [c]).unwrap(); }
        };
        database("expansions/cards.cdb", &[1, 2]);
        let answer = serde_json::json!({ "ydk": "#main\n1\n2\n3\n3\n#extra\n!side\n4\n", "names": { "3": "Northern Crossfire" } });
        let told = too_old_for(&root.join("deck/Gods.ydk"), &answer);
        assert_eq!(told.as_deref(), Some("Your EDOPro doesn't know 3 cards of it yet and opens the deck without them: Northern Crossfire ×2, 4. Update EDOPro to get them."));
        // Saved anywhere else, nobody knows which EDOPro it is for.
        assert_eq!(too_old_for(&root.join("Gods.ydk"), &answer), None);
        // An updated one, by a repository's database.
        database("repositories/delta/new.cdb", &[3, 4]);
        assert_eq!(too_old_for(&root.join("deck/Gods.ydk"), &answer), None);
        // A database that can't be read may have them.
        std::fs::remove_file(root.join("repositories/delta/new.cdb")).unwrap();
        std::fs::write(root.join("expansions/broken.cdb"), b"not a database, only words in a file").unwrap();
        assert_eq!(too_old_for(&root.join("deck/Gods.ydk"), &answer), None);
        let _ = std::fs::remove_dir_all(&root);
    }
}
