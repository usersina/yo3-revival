//! The player's own EDOPro: where its decks are ([`Folder`]), and, when a deck is saved there, which of the deck's cards it
//! is too old to have.
//!
//! EDOPro opens a deck without the passcodes its card databases lack and says nothing of them, so a deck with cards
//! printed since the last update looked like one we had cut (a player's report, 2026-12-29). Its databases are only read.
use std::path::{Path, PathBuf};

use serde_json::Value;

/// A file beside the helper's profile naming the EDOPro folder the player chose (Settings → Game): read by every helper,
/// the launcher's and direct start's.
pub const FOLDER_FILE: &str = "edopro-folder.txt";
/// The same for one run, before the file: for checks, which must never touch the player's own EDOPro.
pub const FOLDER_ENV: &str = "YO3_EDOPRO_DIR";

/// Where `.ydk` files are read from and written to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder {
    pub path: PathBuf,
    /// Whether it is an EDOPro's: else a folder of ours, for a player without one.
    pub edopro: bool,
}

/// The deck folder of the EDOPro at `dir`: `dir` itself when it is one's `deck` folder already.
fn decks_of(dir: &Path) -> Option<PathBuf> {
    if dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case("deck")) && dir.is_dir() { return Some(dir.to_path_buf()) }
    Some(dir.join("deck")).filter(|d| d.is_dir())
}

/// The usual places of an EDOPro, best first.
fn usual(home: Option<&Path>) -> Vec<PathBuf> {
    let mut out = vec![];
    if let Some(home) = home {
        for under in ["", ".local/share", ".local/opt", "Games", "Documents", "Desktop", "Downloads", "AppData/Local", "AppData/Local/Programs"] {
            for name in ["ProjectIgnis", "EDOPro", "edopro"] { out.push(home.join(under).join(name)); out.push(home.join(under).join(name).join("app")) }
        }
    }
    if cfg!(windows) {
        for drive in ["C:", "D:", "E:"] {
            for under in ["", "Games\\", "Program Files\\", "Program Files (x86)\\"] {
                for name in ["ProjectIgnis", "EDOPro"] { out.push(PathBuf::from(format!("{drive}\\{under}{name}"))) }
            }
        }
    }
    out
}

fn home() -> Option<PathBuf> { std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).filter(|h| !h.is_empty()).map(PathBuf::from) }

/// The EDOPro found in one of its usual places.
pub fn detect() -> Option<PathBuf> { usual(home().as_deref()).into_iter().find(|dir| decks_of(dir).is_some()) }

/// The folder for the helper whose profile is `profile`: the one named for this run, the player's choice, an EDOPro found by
/// itself, else ours in Documents (made when it is first used).
pub fn folder(profile: Option<&Path>) -> Folder {
    let chosen = std::env::var(FOLDER_ENV).ok()
        .or_else(|| std::fs::read_to_string(profile?.parent()?.join(FOLDER_FILE)).ok()).map(|t| t.trim().to_owned()).filter(|t| !t.is_empty())
        // The Linux launcher's choice, read by direct start's helper, which runs under Wine.
        .map(|t| PathBuf::from(if cfg!(windows) && t.starts_with('/') { format!("Z:{t}") } else { t }));
    match chosen {
        Some(dir) => match decks_of(&dir) {
            Some(path) => { let edopro = path != dir || dir.parent().is_some_and(|root| root.join("expansions").is_dir()); Folder { path, edopro } }
            None => Folder { path: dir, edopro: false },
        },
        None => detect().and_then(|dir| decks_of(&dir)).map_or_else(
            || Folder { path: home().unwrap_or_else(std::env::temp_dir).join("Documents/YO3 Revival/EDOPro decks"), edopro: false },
            |path| Folder { path, edopro: true }),
    }
}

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
    let databases = databases(file);
    if databases.is_empty() { return None }
    let codes: Vec<u32> = answer["ydk"].as_str()?.lines().filter_map(|l| l.trim().parse().ok()).collect();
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
    fn an_edopro_is_found_by_its_deck_folder() {
        let root = std::env::temp_dir().join(format!("yo3-edopro-find-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("EDOPro")).unwrap();
        assert!(usual(Some(&root)).iter().all(|d| decks_of(d).is_none()), "a folder of the name without decks is no EDOPro");
        std::fs::create_dir_all(root.join("Games/ProjectIgnis/deck")).unwrap();
        let found = usual(Some(&root)).into_iter().find_map(|d| decks_of(&d)).unwrap();
        assert_eq!(found, root.join("Games/ProjectIgnis/deck"));
        assert_eq!(decks_of(&found), Some(found.clone()), "its deck folder named itself");
        let _ = std::fs::remove_dir_all(&root);
    }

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
