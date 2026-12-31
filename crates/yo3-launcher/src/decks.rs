//! The player's local deck files follow the card profile (issue #60).
//!
//! The game keeps each player's decks as `players/<name>/decks/*.y3d` in its Documents folder, and its deck editor files a card
//! in the Main or Extra list by the card's kind. When a card profile makes a card another kind (Flame Swordsman is a Fusion
//! Monster in the game and a Normal Monster as the anime's), a deck saved under the other profile holds it in the wrong list.
//! Before the game is released, the launcher moves the cards the profile covers to the list the profile puts them in, with the
//! rule the server uses for its own decks (`yo3_proto::placement::place`): cards and quantities stay, nothing else changes, a
//! deck is never deleted. Each file is copied once to `<name>.y3d.pre-profile` before its first change, and the profile it
//! was adapted to is recorded in `players/<name>/revival-profile.txt`, so a start with the same profile does nothing.
//!
//! The folder is the game's own for this server: the original `Yu-Gi-Oh! ONLINE 3` folder for the first server played on,
//! `YO3 Revival/servers/<id>/Yu-Gi-Oh! ONLINE 3` beside it for every other (tools/mod/documents.h; [`folder_for`]).
//! The profile is the file the game itself will fetch (`GET /web/card-profile`), taken from the launcher's own relay.
use std::collections::{BTreeMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};

use yo3_proto::{Message, Value, decode_file, frame};

/// The suffix of the copy kept of a deck before its first change.
pub const BACKUP: &str = ".pre-profile";
/// The marker file in each player's folder.
pub const MARKER: &str = "revival-profile.txt";

/// The profile as far as deck placement is concerned: its hash and, for each card it covers, where it belongs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wanted {
    /// The profile's hash ("official" for none).
    pub hash: String,
    /// Each covered CARD_Prop row: whether the profile puts it in the Extra Deck.
    pub rows: BTreeMap<u16, bool>,
}

impl Wanted {
    /// The client profile file (`yo3-card-profile 1`, profile.rs): each `card` line's row and its `b` word, whose kind
    /// (bits 3-7) says the list: Fusion and Synchro Monsters (2, 3, 17-19) are Extra Deck cards. An empty or unreadable
    /// body is the game's own profile, which covers nothing.
    pub fn parse(file: &str) -> Wanted {
        let mut out = Wanted { hash: "official".into(), rows: BTreeMap::new() };
        let mut lines = file.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
        if lines.next() != Some("yo3-card-profile 1") { return out }
        for line in lines {
            let word: Vec<&str> = line.split_whitespace().collect();
            match word.as_slice() {
                ["hash", hash] => out.hash = (*hash).to_string(),
                ["card", row, _cid, _a, b, ..] => {
                    if let (Ok(row), Ok(b)) = (row.parse::<u16>(), u32::from_str_radix(b, 16)) {
                        out.rows.insert(row, matches!(b >> 3 & 0x1F, 2 | 3 | 17..=19));
                    }
                }
                _ => {}
            }
        }
        if out.rows.is_empty() { out.hash = "official".into() }
        out
    }
}

/// The file beside a game's ready file that exists while the server pins another card profile than the game loaded: the
/// Desktop offers to restart the game then.
pub const STALE: &str = ".profile-stale";

/// The ready file's stale marker.
pub fn stale_file(ready: &Path) -> PathBuf {
    PathBuf::from(format!("{}{STALE}", ready.display()))
}

impl Wanted {
    /// The hash discovery announces for this profile (`ServerInfo::card_profile`): empty for the game's own.
    pub fn announced(&self) -> String {
        if self.hash == "official" { String::new() } else { self.hash.clone() }
    }
}

/// Notes whether the game still runs the profile the server pins: the marker file exists exactly when `announced` (what
/// discovery says now) is not what the game loaded. Returns whether it is stale.
pub fn note_staleness(ready: &Path, loaded: &str, announced: &str) -> bool {
    let (file, stale) = (stale_file(ready), loaded != announced);
    if stale { let _ = std::fs::write(&file, announced); } else { let _ = std::fs::remove_file(&file); }
    stale
}

/// What a run did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Players whose decks were looked at.
    pub players: usize,
    /// Deck files written.
    pub adapted: usize,
    /// Cards moved between lists, over all decks.
    pub moved: usize,
    /// Files left alone, with why (not a deck the game wrote, or not writable).
    pub skipped: Vec<(PathBuf, String)>,
}

/// Where the cards the profile moved were before it did (the game's own list): `true` the Extra Deck.
type Moved = BTreeMap<u16, bool>;

fn read_marker(path: &Path) -> Option<(String, Moved)> {
    let text = std::fs::read_to_string(path).ok()?;
    let (mut hash, mut moved) = (None, Moved::new());
    for line in text.lines() {
        match line.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["hash", h] => hash = Some((*h).to_string()),
            ["moved", row, list @ ("main" | "extra")] => { moved.insert(row.parse().ok()?, *list == "extra"); }
            _ => {}
        }
    }
    Some((hash?, moved))
}

fn write_marker(path: &Path, hash: &str, moved: &Moved) -> io::Result<()> {
    let mut text = format!("hash {hash}\n");
    for (row, extra) in moved { text += &format!("moved {row} {}\n", if *extra { "extra" } else { "main" }) }
    write_atomic(path, text.as_bytes())
}

fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = path.with_extension("tmp-profile");
    std::fs::write(&temp, bytes)?;
    std::fs::rename(&temp, path).inspect_err(|_| { let _ = std::fs::remove_file(&temp); })
}

fn rows(message: &Message, name: &str) -> Option<Vec<u16>> {
    match message.get(name)? {
        Value::Bin(bytes) if bytes.len() % 2 == 0 => Some(bytes.chunks(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect()),
        _ => None,
    }
}

fn set_rows(message: &mut Message, name: &str, rows: &[u16]) {
    if let Some(field) = message.fields.iter_mut().find(|(n, _)| n == name) { field.1 = Value::u16_be_array(rows) }
}

/// One deck's lists placed as `wanted` says, remembering in `moved` where each card that moved was before.
fn place(main: &[u16], extra: &[u16], wanted: &Wanted, moved: &mut Moved) -> (Vec<u16>, Vec<u16>) {
    let before = moved.clone();
    let want = |row: u16| wanted.rows.get(&row).copied().or_else(|| before.get(&row).copied());
    let (new_main, new_extra) = yo3_proto::placement::place(main, extra, want);
    for &row in main { if wanted.rows.get(&row) == Some(&true) { moved.entry(row).or_insert(false); } }
    for &row in extra { if wanted.rows.get(&row) == Some(&false) { moved.entry(row).or_insert(true); } }
    (new_main, new_extra)
}

/// The decks of every player in `folder` (the game's `Yu-Gi-Oh! ONLINE 3` folder), placed as `wanted` says. A player already
/// adapted to this profile is skipped; a file that is not a readable deck (or cannot be written) is left untouched and named
/// in the report.
pub fn adapt(folder: &Path, wanted: &Wanted) -> io::Result<Report> {
    let mut report = Report::default();
    let players = folder.join("players");
    let Ok(entries) = std::fs::read_dir(&players) else { return Ok(report) };
    let mut names: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.is_dir()).collect();
    names.sort();
    for player in names {
        let marker = player.join(MARKER);
        let previous = read_marker(&marker);
        if previous.as_ref().is_some_and(|(hash, _)| *hash == wanted.hash) { continue }
        // A player with no marker was last at the game's own profile, unless nothing is covered: then there is nothing to undo.
        let mut moved = previous.map(|(_, moved)| moved).unwrap_or_default();
        // A card the new profile no longer covers goes back where the game has it; those leave `moved` after this run.
        let covered: HashSet<u16> = wanted.rows.keys().copied().collect();
        let undo: Vec<u16> = moved.keys().copied().filter(|r| !covered.contains(r)).collect();
        let Ok(decks) = std::fs::read_dir(player.join("decks")) else { continue };
        report.players += 1;
        let mut files: Vec<PathBuf> = decks.filter_map(Result::ok).map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("y3d"))).collect();
        files.sort();
        let mut failed = false;
        for file in files {
            match adapt_file(&file, wanted, &mut moved) {
                Ok(0) => {}
                Ok(n) => { report.adapted += 1; report.moved += n }
                Err(why) => { failed = true; report.skipped.push((file, why)) }
            }
        }
        // Where the cards the profile does not cover now stand is the game's own again: forget them.
        for row in undo { moved.remove(&row); }
        // A run that could not finish leaves the marker as it was, so the next start tries again.
        if !failed { write_marker(&marker, &wanted.hash, &moved)? }
    }
    Ok(report)
}

/// One deck file placed; the number of cards moved (0: the file is not touched).
fn adapt_file(file: &Path, wanted: &Wanted, moved: &mut Moved) -> Result<usize, String> {
    let bytes = std::fs::read(file).map_err(|e| format!("cannot be read: {e}"))?;
    let mut deck = decode_file(&bytes).map_err(|e| format!("is not a deck the game wrote: {e}"))?;
    let (Some(main), Some(extra)) = (rows(&deck, "main"), rows(&deck, "extra")) else { return Err("has no Main and Extra lists".into()) };
    let (new_main, new_extra) = place(&main, &extra, wanted, moved);
    if (new_main.as_slice(), new_extra.as_slice()) == (main.as_slice(), extra.as_slice()) { return Ok(0) }
    let count = new_extra.iter().filter(|r| !extra.contains(r)).count() + new_main.iter().filter(|r| !main.contains(r)).count();
    set_rows(&mut deck, "main", &new_main);
    set_rows(&mut deck, "extra", &new_extra);
    let backup = PathBuf::from(format!("{}{BACKUP}", file.display()));
    if !backup.exists() { std::fs::copy(file, &backup).map_err(|e| format!("could not be backed up: {e}"))?; }
    write_atomic(file, &frame(&deck.encode())).map_err(|e| format!("could not be written: {e}"))?;
    Ok(count.max(1))
}

/// What [`write_missing`] did: deck files written and removed, and each deck it could not write or remove with why.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub written: usize,
    pub removed: usize,
    /// Files whose deck was changed on another PC, brought up to date.
    pub updated: usize,
    /// Decks that differ from the server's and were changed here since, or that nothing says who changed: left alone.
    pub kept: Vec<String>,
    pub failed: Vec<String>,
}

/// In each player's folder, the cards of each deck when this PC and the server last had the same ones ([`contents`] by the
/// deck's name in lower case): a file that still holds them was not changed here since, so the server's newer copy may
/// take its place.
pub const AGREED: &str = "revival-decks.json";
type Agreed = BTreeMap<String, String>;

fn read_agreed(home: &Path) -> Agreed {
    std::fs::read(home.join(AGREED)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// A deck's cards whatever their order, and whichever of the Main and Extra lists a card profile files one in.
fn contents(main: &[u16], extra: &[u16], side: &[u16]) -> String {
    let sorted = |lists: &[&[u16]]| {
        let mut rows = lists.concat();
        rows.sort_unstable();
        rows.iter().map(u16::to_string).collect::<Vec<_>>().join(",")
    };
    format!("{}/{}", sorted(&[main, extra]), sorted(&[side]))
}

fn file_contents(file: &Path) -> Option<String> {
    let deck = decode_file(&std::fs::read(file).ok()?).ok()?;
    let list = |name| rows(&deck, name).unwrap_or_default();
    Some(contents(&rows(&deck, "main")?, &list("extra"), &list("side")))
}

fn server_rows(deck: &serde_json::Value, key: &str) -> Vec<u16> {
    deck[key].as_array().map(|a| a.iter().filter_map(|v| v.as_u64()).filter_map(|v| u16::try_from(v).ok()).collect()).unwrap_or_default()
}

/// The deck files in `decks` by name in lower case (case aside, as Windows names files).
fn files_in(decks: &Path) -> BTreeMap<String, PathBuf> {
    std::fs::read_dir(decks).into_iter().flatten().filter_map(Result::ok)
        .filter_map(|e| Some((e.file_name().to_str()?.strip_suffix(".y3d")?.to_lowercase(), e.path()))).collect()
}

/// Notes the decks that are the same here and on the server (`body`, `/web/decks`), as the game ends: those saved in it.
/// A later change on another PC is then told from one made here ([`write_missing`]).
pub fn note_agreed(folder: &Path, body: &str) {
    let json: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
    for player in json["players"].as_array().into_iter().flatten() {
        let Some(name) = player["name"].as_str().filter(|n| safe_name(n)) else { continue };
        let home = folder.join("players").join(name);
        let files = files_in(&home.join("decks"));
        let mut agreed = read_agreed(&home);
        let before = agreed.clone();
        for deck in player["decks"].as_array().into_iter().flatten() {
            let Some(key) = deck["name"].as_str().map(str::to_lowercase) else { continue };
            let theirs = contents(&server_rows(deck, "main"), &server_rows(deck, "extra"), &server_rows(deck, "side"));
            if files.get(&key).and_then(|f| file_contents(f)).is_some_and(|ours| ours == theirs) { agreed.insert(key, theirs); }
        }
        // Without it a deck is only left alone longer than it need be.
        if agreed != before { let _ = write_atomic(&home.join(AGREED), &serde_json::to_vec(&agreed).unwrap_or_default()); }
    }
}

/// Whether the game can keep `name` as a file name (a deck's or a player's), the connection DLL's rule
/// (`yo3_starter_safe_name`, tools/mod/starter-policy.h): 1 to 64 bytes, no control or `\/:*?"<>|`, no trailing dot or
/// space, not a device name.
pub fn safe_name(name: &str) -> bool { yo3_proto::deck_name::fits_a_file(name) }

/// A deck of the server's list (`/web/decks`) as the game's own file, with the fields the game writes.
fn deck_file(name: &str, deck: &serde_json::Value) -> Vec<u8> {
    let protector = deck["protector"].as_u64().and_then(|p| u32::try_from(p).ok()).unwrap_or(0);
    let message = Message::deck().with("deck_name", Value::text(name)).with("discription", Value::text(""))
        .with("card_protector", Value::U32(protector)).with("main", Value::u16_be_array(&server_rows(deck, "main")))
        .with("extra", Value::u16_be_array(&server_rows(deck, "extra"))).with("side", Value::u16_be_array(&server_rows(deck, "side")));
    frame(&message.encode())
}

/// The game's file of `player`'s deck `name`, from the server's list `body`.
pub fn one_file(body: &str, player: &str, name: &str) -> Option<Vec<u8>> {
    let json: serde_json::Value = serde_json::from_str(body).ok()?;
    let player = json["players"].as_array()?.iter().find(|p| p["name"] == player)?;
    let deck = player["decks"].as_array()?.iter().find(|d| d["name"] == name)?;
    Some(deck_file(name, deck))
}

/// Writes, in `folder` (the game's `Yu-Gi-Oh! ONLINE 3` folder), each deck the server keeps (`body`, `/web/decks`:
/// `{players: [{name, decks: [{name, protector, main, extra, side}]}]}`) that its player's `decks` folder lacks by name
/// (case aside, as Windows names files). Edit Deck takes only ten decks of the game's own deck list (0x43FC60) and
/// writes those it lacks, so the others would never reach a new PC. Written as the game writes them (`deck_name`,
/// `discription`, `card_protector`, `main`, `extra`, `side`), also for a player who hasn't played here yet: their decks
/// used to come at the second start only. A file whose cards differ from the server's takes the server's when it still
/// holds what both had last ([`AGREED`]: changed on another PC, where the game's Select Deck would send the old one back
/// over it), its old copy kept in `replaced-decks`; any other is never touched. A player's `removed` names (decks renamed
/// or deleted elsewhere, in Desktop or on another PC) lose their file here first, unless the server still lists a deck of
/// that name: the file moves to the player's `removed-decks` folder beside `decks`, where the game doesn't look.
pub fn write_missing(folder: &Path, body: &str) -> Written {
    let mut out = Written::default();
    let Ok(json) = serde_json::from_str::<serde_json::Value>(body) else {
        out.failed.push("the server's deck list could not be read".into());
        return out;
    };
    for player in json["players"].as_array().into_iter().flatten() {
        let Some(name) = player["name"].as_str().filter(|n| safe_name(n)) else { continue };
        let home = folder.join("players").join(name);
        let decks = home.join("decks");
        let listed: HashSet<String> = player["decks"].as_array().into_iter().flatten().filter_map(|d| d["name"].as_str()).map(str::to_lowercase).collect();
        let gone: HashSet<String> = player["removed"].as_array().into_iter().flatten().filter_map(|n| n.as_str())
            .filter(|n| safe_name(n) && !listed.contains(&n.to_lowercase())).map(str::to_lowercase).collect();
        for entry in std::fs::read_dir(&decks).into_iter().flatten().filter_map(Result::ok) {
            let file = entry.file_name();
            let Some(stem) = file.to_str().and_then(|f| f.strip_suffix(".y3d")) else { continue };
            if !gone.contains(&stem.to_lowercase()) { continue }
            let aside = home.join("removed-decks");
            match std::fs::create_dir_all(&aside).and_then(|()| std::fs::rename(entry.path(), aside.join(&file))) {
                Ok(()) => out.removed += 1,
                Err(error) => out.failed.push(format!("{name}'s deck \"{stem}\" could not be removed: {error}")),
            }
        }
        let have = files_in(&decks);
        let agreed = read_agreed(&home);
        for deck in player["decks"].as_array().into_iter().flatten() {
            let Some(deck_name) = deck["name"].as_str() else { continue };
            let (main, extra, side) = (server_rows(deck, "main"), server_rows(deck, "extra"), server_rows(deck, "side"));
            let mut target = decks.join(format!("{deck_name}.y3d"));
            let mut newer = false;
            if let Some(file) = have.get(&deck_name.to_lowercase()) {
                let Some(ours) = file_contents(file) else { continue };
                if ours == contents(&main, &extra, &side) { continue }
                if agreed.get(&deck_name.to_lowercase()) != Some(&ours) {
                    out.kept.push(format!("{name}'s deck \"{deck_name}\""));
                    continue;
                }
                let aside = home.join("replaced-decks");
                if let Err(error) = std::fs::create_dir_all(&aside).and_then(|()| std::fs::copy(file, aside.join(format!("{deck_name}.y3d")))) {
                    out.failed.push(format!("{name}'s deck \"{deck_name}\" could not be set aside: {error}"));
                    continue;
                }
                target.clone_from(file);
                newer = true;
            }
            if !safe_name(deck_name) {
                out.failed.push(format!("{name}'s deck \"{deck_name}\": not a name the game can keep as a file"));
                continue;
            }
            let written = std::fs::create_dir_all(&decks).and_then(|()| write_atomic(&target, &deck_file(deck_name, deck)));
            match written {
                Ok(()) if newer => out.updated += 1,
                Ok(()) => out.written += 1,
                Err(error) => out.failed.push(format!("{name}'s deck \"{deck_name}\": {error}")),
            }
        }
    }
    note_agreed(folder, body);
    out
}

/// Moves each deck file the game could not read out of every player's `decks` folder, into `damaged-decks` beside it: the
/// game reads the deck list as a player is chosen and dies on a file cut short (0x52C71A), so one such file kept its player
/// out for good. Run before [`write_missing`], which then writes the server's copy of that deck again. Nothing is deleted,
/// and a file that can't be opened at all is left alone. The names moved, as "player's deck".
pub fn set_aside_damaged(folder: &Path) -> Vec<String> {
    let mut moved = vec![];
    for home in std::fs::read_dir(folder.join("players")).into_iter().flatten().filter_map(Result::ok).map(|e| e.path()) {
        for entry in std::fs::read_dir(home.join("decks")).into_iter().flatten().filter_map(Result::ok) {
            let file = entry.path();
            if file.extension().is_none_or(|e| !e.eq_ignore_ascii_case("y3d")) { continue }
            let Ok(bytes) = std::fs::read(&file) else { continue };
            if decode_file(&bytes).is_ok_and(|deck| rows(&deck, "main").is_some()) { continue }
            let aside = home.join("damaged-decks");
            let stem = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let free = (1..).map(|n| aside.join(if n == 1 { format!("{stem}.y3d") } else { format!("{stem} ({n}).y3d") })).find(|p| !p.exists());
            let Some(to) = free else { continue };
            if std::fs::create_dir_all(&aside).and_then(|()| std::fs::rename(&file, to)).is_ok() {
                moved.push(format!("{}'s deck \"{stem}\"", home.file_name().unwrap_or_default().to_string_lossy()));
            }
        }
    }
    moved
}

/// The game's `Yu-Gi-Oh! ONLINE 3` folder for the server with this game data id, given the original one: the original
/// folder when it is unclaimed or claimed by this id (`revival-server.txt`, tools/mod/documents.h), else
/// `<Documents>/YO3 Revival/servers/<id>/Yu-Gi-Oh! ONLINE 3`.
pub fn folder_for(original: &Path, server_id: &str) -> PathBuf {
    let owner = std::fs::read_to_string(original.join("revival-server.txt")).map(|t| t.trim().to_string()).unwrap_or_default();
    if owner.is_empty() || owner == server_id { return original.to_path_buf() }
    let documents = original.parent().unwrap_or(original);
    documents.join("YO3 Revival").join("servers").join(server_id).join("Yu-Gi-Oh! ONLINE 3")
}

/// The profile file as the game will get it, asked of the launcher's own local relay (`port`, under the launch cookie).
pub async fn fetch(port: u16, cookie: &str) -> anyhow::Result<String> {
    get(port, cookie, "card-profile?for=decks").await
}

/// The account's decks the server keeps (`/web/decks`), for [`write_missing`].
pub async fn fetch_decks(port: u16, cookie: &str) -> anyhow::Result<String> {
    get(port, cookie, "decks").await
}

/// `GET /web/<page>` of the launcher's own local relay (`port`, under the launch cookie): the body of a 200 answer.
async fn get(port: u16, cookie: &str, page: &str) -> anyhow::Result<String> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut stream = tokio::time::timeout(std::time::Duration::from_secs(5), tokio::net::TcpStream::connect(("127.0.0.1", port))).await??;
    stream.write_all(format!("GET /session/{cookie}/web/{page} HTTP/1.0\r\nHost: localhost\r\n\r\n").as_bytes()).await?;
    let mut reply = vec![];
    tokio::time::timeout(std::time::Duration::from_secs(10), stream.take(4 << 20).read_to_end(&mut reply)).await??;
    let text = String::from_utf8_lossy(&reply).into_owned();
    let (head, body) = text.split_once("\r\n\r\n").ok_or_else(|| anyhow::anyhow!("no answer"))?;
    anyhow::ensure!(head.starts_with("HTTP/1.1 200") || head.starts_with("HTTP/1.0 200"), "the server answered: {}", head.lines().next().unwrap_or(""));
    Ok(body.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deck(main: &[u16], extra: &[u16]) -> Vec<u8> {
        let message = Message::deck().with("deck_id", Value::U32(1)).with("deck_name", Value::text("Test"))
            .with("main", Value::u16_be_array(main)).with("extra", Value::u16_be_array(extra)).with("side", Value::u16_be_array(&[]));
        frame(&message.encode())
    }

    fn lists(file: &Path) -> (Vec<u16>, Vec<u16>) {
        let message = decode_file(&std::fs::read(file).unwrap()).unwrap();
        (rows(&message, "main").unwrap(), rows(&message, "extra").unwrap())
    }

    fn profile(rows: &[(u16, u32)], hash: &str) -> String {
        let mut text = format!("yo3-card-profile 1\nprofile anime\nhash {hash}\n");
        for (row, kind) in rows { text += &format!("card {row} 4021 00000000 {:08x} 0000000000000000 - -\n", kind << 3) }
        text
    }

    /// A Documents folder with one player and these decks.
    fn fixture(decks: &[(&str, Vec<u8>)]) -> tempdir::Dir {
        let dir = tempdir::Dir::new();
        let folder = dir.path().join("players/Duelist/decks");
        std::fs::create_dir_all(&folder).unwrap();
        for (name, bytes) in decks { std::fs::write(folder.join(name), bytes).unwrap() }
        dir
    }

    mod tempdir {
        pub struct Dir(std::path::PathBuf);
        impl Dir {
            pub fn new() -> Dir {
                static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                let path = std::env::temp_dir().join(format!("yo3-decks-test-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
                std::fs::create_dir_all(&path).unwrap();
                Dir(path)
            }
            pub fn path(&self) -> &std::path::Path { &self.0 }
        }
        impl Drop for Dir { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    }

    /// The decks the game's list of ten left out reach this PC: written as the game writes them, also for a player who
    /// hasn't played here yet, never over a file of that name (case aside), and never under a name Windows can't keep.
    #[test]
    fn the_decks_the_pc_lacks_are_written_as_the_game_writes_them() {
        let dir = fixture(&[("Deck A.y3d", deck(&[1], &[]))]);
        let before = std::fs::read(dir.path().join("players/Duelist/decks/Deck A.y3d")).unwrap();
        let body = serde_json::json!({ "players": [
            { "name": "Duelist", "decks": [
                { "name": "deck a", "protector": 0, "main": [9], "extra": [], "side": [] },
                { "name": "Deck B", "protector": 3, "main": [10, 10, 20], "extra": [30], "side": [40] },
                { "name": "a/b", "protector": 0, "main": [10], "extra": [], "side": [] } ] },
            { "name": "Ghost", "decks": [{ "name": "Haunt", "protector": 0, "main": [10], "extra": [], "side": [] }] },
            { "name": "../x", "decks": [{ "name": "Out", "protector": 0, "main": [10], "extra": [], "side": [] }] } ] }).to_string();
        let done = write_missing(dir.path(), &body);
        assert_eq!((done.written, done.updated, done.kept.len()), (2, 0, 1), "{done:?}");
        assert_eq!(done.failed.len(), 1, "{done:?}");
        assert!(done.failed[0].contains("a/b"), "{done:?}");
        assert_eq!(std::fs::read(dir.path().join("players/Duelist/decks/Deck A.y3d")).unwrap(), before, "a file of that name stays");
        assert!(dir.path().join("players/Ghost/decks/Haunt.y3d").exists(), "a player's first start on this PC");
        assert!(!dir.path().join("x").exists());
        let written = decode_file(&std::fs::read(dir.path().join("players/Duelist/decks/Deck B.y3d")).unwrap()).unwrap();
        let fields: Vec<&str> = written.fields.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(fields, ["deck_name", "discription", "card_protector", "main", "extra", "side"], "the game's own fields");
        assert_eq!((written.get("deck_name"), written.get("card_protector")), (Some(&Value::text("Deck B")), Some(&Value::U32(3))));
        assert_eq!((rows(&written, "main"), rows(&written, "extra"), rows(&written, "side")), (Some(vec![10, 10, 20]), Some(vec![30]), Some(vec![40])));
        assert_eq!(write_missing(dir.path(), &body).written, 0, "nothing again");
        assert_eq!(write_missing(dir.path(), "not json").failed.len(), 1);
    }

    /// A deck changed on another PC replaces this PC's old copy, which the game's Select Deck would send back over it; one
    /// changed here since both had the same is left alone, as is one nothing is known of.
    #[test]
    fn a_deck_changed_on_another_pc_replaces_the_copy_this_pc_never_changed() {
        let dir = fixture(&[("Gods.y3d", deck(&[1, 2], &[7])), ("Mine.y3d", deck(&[3], &[])), ("Old.y3d", deck(&[5], &[]))]);
        let decks = dir.path().join("players/Duelist/decks");
        let body = |gods: &[u16], mine: &[u16]| serde_json::json!({ "players": [{ "name": "Duelist", "decks": [
            { "name": "gods", "protector": 0, "main": gods, "extra": [], "side": [] },
            { "name": "Mine", "protector": 0, "main": mine, "extra": [], "side": [] },
            { "name": "Old", "protector": 0, "main": [6], "extra": [], "side": [] } ] }] }).to_string();
        // The same cards, another order and the Extra Deck's card in the main list (a card profile's doing): nothing to do.
        let first = write_missing(dir.path(), &body(&[7, 2, 1], &[3]));
        assert_eq!((first.written, first.updated, first.kept.len()), (0, 0, 1), "{first:?}");
        // "Mine" is changed here, both change elsewhere.
        std::fs::write(decks.join("Mine.y3d"), deck(&[3, 3], &[])).unwrap();
        let done = write_missing(dir.path(), &body(&[1, 2, 7, 8], &[4]));
        assert_eq!((done.written, done.updated), (0, 1), "{done:?}");
        assert_eq!(done.kept, ["Duelist's deck \"Mine\"", "Duelist's deck \"Old\""]);
        assert_eq!(lists(&decks.join("Gods.y3d")).0, [1, 2, 7, 8]);
        assert_eq!(lists(&dir.path().join("players/Duelist/replaced-decks/gods.y3d")), (vec![1, 2], vec![7]), "the old copy is kept");
        assert_eq!(lists(&decks.join("Mine.y3d")).0, [3, 3]);
        // The change made here reached the server and the game ended: a later one elsewhere is newer.
        note_agreed(dir.path(), &body(&[1, 2, 7, 8], &[3, 3]));
        let later = write_missing(dir.path(), &body(&[1, 2, 7, 8], &[9]));
        assert_eq!((later.updated, later.kept.len()), (1, 1), "{later:?}");
        assert_eq!(lists(&decks.join("Mine.y3d")).0, [9]);
    }

    #[test]
    fn a_deck_file_cut_short_is_set_aside_and_the_others_stay() {
        let whole = deck(&[1149, 1449], &[]);
        let dir = fixture(&[("Whole.y3d", whole.clone()), ("Cut.y3d", whole[..whole.len() / 2].to_vec()), ("Empty.y3d", vec![])]);
        let mut moved = set_aside_damaged(dir.path());
        moved.sort();
        assert_eq!(moved, ["Duelist's deck \"Cut\"", "Duelist's deck \"Empty\""]);
        let home = dir.path().join("players/Duelist");
        assert!(home.join("decks/Whole.y3d").exists() && !home.join("decks/Cut.y3d").exists());
        assert!(home.join("damaged-decks/Cut.y3d").exists());
        // Again: nothing left to move, and a second damaged file of the same name keeps the first.
        assert!(set_aside_damaged(dir.path()).is_empty());
        std::fs::write(home.join("decks/Cut.y3d"), b"x").unwrap();
        assert_eq!(set_aside_damaged(dir.path()).len(), 1);
        assert!(home.join("damaged-decks/Cut (2).y3d").exists());
    }

    #[test]
    fn decks_renamed_or_deleted_elsewhere_leave_this_pc_too() {
        // "Old" was renamed to "New" in Desktop, "Gone" deleted; "Kept" was deleted once, then a deck took its name again.
        let dir = fixture(&[("Old.y3d", deck(&[1], &[])), ("gone.y3d", deck(&[2], &[])), ("Kept.y3d", deck(&[3], &[])), ("Other.y3d", deck(&[4], &[]))]);
        let body = serde_json::json!({ "players": [{ "name": "Duelist", "removed": ["Old", "Gone", "Kept", "../x"], "decks": [
            { "name": "New", "protector": 0, "main": [1], "extra": [], "side": [] },
            { "name": "Kept", "protector": 0, "main": [3], "extra": [], "side": [] } ] }] }).to_string();
        let done = write_missing(dir.path(), &body);
        assert_eq!((done.written, done.removed), (1, 2), "{done:?}");
        let decks = dir.path().join("players/Duelist/decks");
        let mut left: Vec<String> = std::fs::read_dir(&decks).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        left.sort();
        assert_eq!(left, ["Kept.y3d", "New.y3d", "Other.y3d"]);
        assert!(dir.path().join("players/Duelist/removed-decks/gone.y3d").exists(), "set aside, not lost");
    }

    #[test]
    fn deck_names_follow_the_games_file_name_rule() {
        for ok in ["Deck A", "Blue-Eyes (2)", "Dark.Magic", "デッキ"] { assert!(safe_name(ok), "{ok}") }
        for bad in ["", "a/b", "a\\b", "x:y", "end.", "end ", "CON", "nul.txt", "tab\tname", &"x".repeat(65)] { assert!(!safe_name(bad), "{bad:?}") }
    }

    #[test]
    fn the_profile_file_says_which_cards_belong_where() {
        // Row 101 is a Normal Monster (kind 0) and row 7 a Fusion Monster (kind 3) in the profile.
        let wanted = Wanted::parse(&profile(&[(101, 0), (7, 3), (8, 18)], "abc"));
        assert_eq!(wanted.hash, "abc");
        assert_eq!(wanted.rows, BTreeMap::from([(7, true), (8, true), (101, false)]));
        assert_eq!(Wanted::parse(""), Wanted { hash: "official".into(), rows: BTreeMap::new() });
        assert_eq!(Wanted::parse("not a profile\ncard 1 2 3 4 5"), Wanted { hash: "official".into(), rows: BTreeMap::new() });
    }

    #[test]
    fn flame_swordsman_moves_to_the_main_deck_under_the_profile_and_back_under_the_games_own() {
        let original = deck(&[10, 20, 20], &[101, 101, 50]);
        let dir = fixture(&[("Flame.y3d", original.clone()), ("Plain.y3d", deck(&[10, 11], &[50]))]);
        let file = dir.path().join("players/Duelist/decks/Flame.y3d");
        // The anime profile: row 101 (Flame Swordsman) is a Normal Monster.
        let anime = Wanted::parse(&profile(&[(101, 0)], "anime1"));
        let report = adapt(dir.path(), &anime).unwrap();
        assert_eq!((report.players, report.adapted, report.moved), (1, 1, 2), "{report:?}");
        assert_eq!(lists(&file), (vec![10, 20, 20, 101, 101], vec![50]), "quantities stay, the Fusion Monster's copies join the main list");
        assert_eq!(lists(&dir.path().join("players/Duelist/decks/Plain.y3d")), (vec![10, 11], vec![50]), "an untouched deck stays byte for byte");
        let backup = dir.path().join("players/Duelist/decks/Flame.y3d.pre-profile");
        assert_eq!(std::fs::read(&backup).unwrap(), original, "the game's own file is kept once");
        assert!(!dir.path().join("players/Duelist/decks/Plain.y3d.pre-profile").exists(), "no backup of a file that did not change");
        let marker = std::fs::read_to_string(dir.path().join("players/Duelist").join(MARKER)).unwrap();
        assert_eq!(marker, "hash anime1\nmoved 101 extra\n");
        // The same profile again: nothing happens.
        let again = adapt(dir.path(), &anime).unwrap();
        assert_eq!((again.players, again.adapted), (0, 0));
        // The game's own profile (covers nothing): the cards the profile moved go back to where the game has them.
        let report = adapt(dir.path(), &Wanted::parse("")).unwrap();
        assert_eq!((report.adapted, report.moved), (1, 2), "{report:?}");
        assert_eq!(lists(&file), (vec![10, 20, 20], vec![50, 101, 101]));
        assert_eq!(std::fs::read(&backup).unwrap(), original, "the backup is never overwritten");
        assert_eq!(std::fs::read_to_string(dir.path().join("players/Duelist").join(MARKER)).unwrap(), "hash official\n");
    }

    #[test]
    fn switching_the_profile_off_and_on_again_keeps_every_card_and_quantity_of_every_deck() {
        // Rows: 101 and 102 are Flame Swordsman-like cards the profile moves (Extra in the game, Main in the profile),
        // 10-12 and 50 are cards it never touches. Three decks, copies of each, and a side deck that is never touched.
        let decks = [
            ("A.y3d", (vec![10, 11, 11, 12], vec![101, 101, 101, 50])),
            ("B.y3d", (vec![101, 10], vec![102, 50, 50])),
            ("C.y3d", (vec![10, 10, 10], vec![])),
        ];
        let dir = fixture(&decks.iter().map(|(n, (m, e))| (*n, deck(m, e))).collect::<Vec<_>>());
        let folder = dir.path().join("players/Duelist/decks");
        let counts = |file: &str| {
            let (main, extra) = lists(&folder.join(file));
            let mut all: BTreeMap<u16, usize> = BTreeMap::new();
            for row in main.iter().chain(&extra) { *all.entry(*row).or_default() += 1 }
            all
        };
        let originals: Vec<_> = decks.iter().map(|(n, _)| counts(n)).collect();
        let anime = |hash: &str| Wanted::parse(&profile(&[(101, 0), (102, 0)], hash));
        for round in 0..3 {
            adapt(dir.path(), &anime(&format!("on{round}"))).unwrap();
            for (i, (name, _)) in decks.iter().enumerate() {
                assert_eq!(counts(name), originals[i], "{name}: on, round {round}: every card and quantity is still there");
                let (_, extra) = lists(&folder.join(name));
                assert!(!extra.contains(&101) && !extra.contains(&102), "{name}: the profile's cards are in the main list");
            }
            adapt(dir.path(), &Wanted::parse("")).unwrap();
            for (i, (name, (main, extra))) in decks.iter().enumerate() {
                assert_eq!(counts(name), originals[i], "{name}: off, round {round}");
                let (mut m, mut e) = lists(&folder.join(name));
                assert!(!m.contains(&101) && !m.contains(&102), "{name}: off, round {round}: the game keeps them in the Extra Deck");
                if *name == "B.y3d" { continue } // its Main Deck copy of 101 was the player's own and is a game's Extra Deck card again
                let (mut main, mut extra) = (main.clone(), extra.clone());
                for v in [&mut m, &mut e, &mut main, &mut extra] { v.sort() }
                assert_eq!((m, e), (main, extra), "{name}: off, round {round}: exactly as the game had it");
            }
        }
    }

    #[test]
    fn a_card_the_player_put_where_the_profile_wants_it_is_not_recorded_as_moved() {
        let dir = fixture(&[("Mine.y3d", deck(&[101, 1], &[]))]);
        adapt(dir.path(), &Wanted::parse(&profile(&[(101, 0)], "h"))).unwrap();
        assert_eq!(std::fs::read_to_string(dir.path().join("players/Duelist").join(MARKER)).unwrap(), "hash h\n");
        assert!(!dir.path().join("players/Duelist/decks/Mine.y3d.pre-profile").exists());
        // Going back to the game's own profile leaves it in the Main Deck: nothing was moved for it.
        adapt(dir.path(), &Wanted::parse("")).unwrap();
        assert_eq!(lists(&dir.path().join("players/Duelist/decks/Mine.y3d")), (vec![101, 1], vec![]));
    }

    #[test]
    fn files_that_are_not_decks_are_left_alone_and_named() {
        let garbage = b"this is not a deck at all".to_vec();
        let dir = fixture(&[("Broken.y3d", garbage.clone()), ("Flame.y3d", deck(&[], &[101])), ("notes.txt", b"hi".to_vec())]);
        let report = adapt(dir.path(), &Wanted::parse(&profile(&[(101, 0)], "h"))).unwrap();
        assert_eq!((report.adapted, report.moved, report.skipped.len()), (1, 1, 1), "{report:?}");
        assert!(report.skipped[0].0.ends_with("Broken.y3d"));
        let decks = dir.path().join("players/Duelist/decks");
        assert_eq!(std::fs::read(decks.join("Broken.y3d")).unwrap(), garbage);
        assert!(!decks.join("Broken.y3d.pre-profile").exists());
        assert_eq!(std::fs::read(decks.join("notes.txt")).unwrap(), b"hi");
        assert_eq!(lists(&decks.join("Flame.y3d")), (vec![101], vec![]));
        // The marker is not written after a file failed, so the next start tries again.
        assert!(!dir.path().join("players/Duelist").join(MARKER).exists());
    }

    #[test]
    fn the_stale_marker_follows_what_the_server_pins_against_what_the_game_loaded() {
        let dir = tempdir::Dir::new();
        let ready = dir.path().join("game-ready.json");
        let anime = Wanted::parse(&profile(&[(101, 0)], "anime1"));
        assert_eq!((anime.announced(), Wanted::parse("").announced()), ("anime1".to_string(), String::new()));
        assert!(!note_staleness(&ready, &anime.announced(), "anime1") && !stale_file(&ready).exists(), "the same profile");
        assert!(note_staleness(&ready, &anime.announced(), ""), "the host turned the profile off");
        assert!(stale_file(&ready).exists());
        assert!(note_staleness(&ready, "", "anime2") && stale_file(&ready).exists(), "or turned another on");
        assert!(!note_staleness(&ready, "", "") && !stale_file(&ready).exists(), "and back: the game is current again");
    }

    /// The profile is asked of the launcher's own relay under the launch cookie, as the game asks it.
    #[tokio::test]
    async fn the_profile_is_fetched_from_the_relay_under_the_launch_cookie() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let body = profile(&[(101, 0)], "anime1");
        let served = body.clone();
        let relay = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = vec![0; 512];
            let n = stream.read(&mut request).await.unwrap();
            let line = String::from_utf8_lossy(&request[..n]).lines().next().unwrap().to_string();
            stream.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{served}", served.len()).as_bytes()).await.unwrap();
            line
        });
        let fetched = fetch(port, "c00kie").await.unwrap();
        assert_eq!(relay.await.unwrap(), "GET /session/c00kie/web/card-profile?for=decks HTTP/1.0");
        assert_eq!(fetched, body);
        assert_eq!(Wanted::parse(&fetched).rows, BTreeMap::from([(101, false)]));
    }

    #[test]
    fn the_folder_is_the_originals_unless_another_server_claimed_it() {
        let dir = tempdir::Dir::new();
        let original = dir.path().join("Documents/Yu-Gi-Oh! ONLINE 3");
        std::fs::create_dir_all(&original).unwrap();
        assert_eq!(folder_for(&original, "aaaa"), original, "unclaimed");
        std::fs::write(original.join("revival-server.txt"), "aaaa\n").unwrap();
        assert_eq!(folder_for(&original, "aaaa"), original, "claimed by this server");
        assert_eq!(folder_for(&original, "bbbb"), dir.path().join("Documents/YO3 Revival/servers/bbbb/Yu-Gi-Oh! ONLINE 3"));
    }
}
