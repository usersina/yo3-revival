//! Edit Deck's Import, Export and Rename (#154): what the connection DLL (tools/mod/deck-desk.h) asks of this launcher under
//! the launch cookie, `decks/<what>?<fields>`. The launcher reads and writes the player's `.ydk` files, the server
//! (`yo3_tunnel::Client::decks`, operation 8) turns them into decks and back; the game gets its own deck file to keep.
//!
//! - `files`: the `.ydk` files' names. `folder=`, then a name a line.
//! - `import?player=P&file=NAME`, or `text=` a `ydke://` link or a deck's text from the clipboard: `name=`, `file=` the
//!   game's deck file in hex, and what to tell the player.
//! - `rename?player=P&deck=D&name=N`: the same, under the new name.
//! - `export?player=P&deck=D&over=ask|yes|new`: saves `D.ydk`; `exists=` instead when another deck's file has the name.
//!   `link=` is the deck's link.
//!
//! An answer is `ok` or `no`, `key=value` lines, an empty line and the text for the player.
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::{Value, json};
use yo3_proto::deck_name;

use crate::edopro::{self, Folder};

/// The largest `.ydk` file read: a deck is under 2 KB.
const MAX_FILE: u64 = 64 * 1024;
/// The most files listed.
const MAX_FILES: usize = 2000;
/// The most bytes of names listed: the game's buffer for an answer holds 192 KB (`DESK_BODY`), and a name must come whole.
const MAX_LIST: usize = 160 * 1024;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Answer { ok: bool, fields: Vec<(&'static str, String)>, text: String }

impl Answer {
    fn ok(text: impl Into<String>) -> Answer { Answer { ok: true, fields: vec![], text: text.into() } }
    pub fn no(text: impl Into<String>) -> Answer { Answer { ok: false, fields: vec![], text: text.into() } }
    fn with(mut self, key: &'static str, value: impl Into<String>) -> Answer { self.fields.push((key, value.into().replace(['\r', '\n'], " "))); self }
    pub fn body(&self) -> String {
        let fields: String = self.fields.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
        format!("{}\n{fields}\n{}", if self.ok { "ok" } else { "no" }, self.text)
    }
}

/// `decks/<what>?a=b&…`: the request and its fields, percent-decoded. None when a field isn't UTF-8.
pub fn parse(path: &str) -> Option<(&str, Vec<(&str, String)>)> {
    let (what, query) = path.split_once('?').unwrap_or((path, ""));
    let fields = query.split('&').filter(|f| !f.is_empty()).map(|f| {
        let (key, value) = f.split_once('=').unwrap_or((f, ""));
        let (bytes, mut out, mut i) = (value.as_bytes(), vec![], 0);
        while i < bytes.len() {
            let hex = (bytes[i] == b'%').then(|| value.get(i + 1..i + 3)).flatten().and_then(|h| u8::from_str_radix(h, 16).ok());
            out.push(hex.unwrap_or(bytes[i]));
            i += if hex.is_some() { 3 } else { 1 };
        }
        String::from_utf8(out).ok().map(|v| (key, v))
    }).collect::<Option<Vec<_>>>()?;
    Some((what, fields))
}

/// Every `.ydk` file of `folder` by name without the ending, as a player sorts them: a save must know them all.
fn files(folder: &Path) -> std::io::Result<Vec<(String, PathBuf)>> {
    let mut out: Vec<(String, PathBuf)> = std::fs::read_dir(folder)?.filter_map(Result::ok).map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("ydk")) && p.is_file())
        .filter_map(|p| Some((p.file_stem()?.to_str()?.to_owned(), p))).filter(|(n, _)| !n.contains(['\r', '\n'])).collect();
    out.sort_by_cached_key(|(n, _)| (n.to_lowercase(), n.clone()));
    Ok(out)
}

/// The names, one a line: as many whole ones as the game can take.
fn listed(found: Vec<(String, PathBuf)>) -> String {
    let mut out = String::new();
    for (name, _) in found.into_iter().take(MAX_FILES) {
        if out.len() + name.len() + 1 > MAX_LIST { break }
        if !out.is_empty() { out.push('\n') }
        out.push_str(&name);
    }
    out
}

pub fn list(folder: &Folder) -> Answer {
    if !folder.edopro { let _ = std::fs::create_dir_all(&folder.path); }
    match files(&folder.path) {
        Ok(found) => Answer::ok(listed(found)).with("folder", folder.path.display().to_string()),
        Err(error) => Answer::no(format!("The folder {} can't be read: {error}", folder.path.display())),
    }
}

/// The text of the listed file `name`: only a name the folder has, never a path.
fn read(folder: &Folder, name: &str) -> Result<String, String> {
    let path = files(&folder.path).ok().and_then(|f| f.into_iter().find(|(n, _)| n == name)).map(|(_, p)| p)
        .ok_or_else(|| format!("\"{name}\" isn't in the folder any more."))?;
    let size = std::fs::metadata(&path).map_err(|e| format!("\"{name}\" can't be read: {e}"))?.len();
    if size > MAX_FILE { return Err(format!("\"{name}\" is too big to be a deck.")) }
    std::fs::read(&path).map(|b| String::from_utf8_lossy(&b).into_owned()).map_err(|e| format!("\"{name}\" can't be read: {e}"))
}

/// Saves a deck's `.ydk` text as `name`: a file there with other cards is only replaced on `over` "yes", and "new" picks a
/// free name beside it. The file, or None when the player has to say.
fn save(folder: &Folder, name: &str, ydk: &str, over: &str) -> Result<Option<PathBuf>, String> {
    let failed = |e: std::io::Error| format!("The deck can't be saved in {}: {e}", folder.path.display());
    std::fs::create_dir_all(&folder.path).map_err(failed)?;
    let there = files(&folder.path).map_err(failed)?;
    let mut name = deck_name::tidy(name);
    if let Some((_, old)) = there.iter().find(|(n, _)| deck_name::same(n, &name)) {
        let cards = |t: &str| t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("#created")).map(str::to_owned).collect::<Vec<_>>();
        let known = std::fs::read(old).map(|b| cards(&String::from_utf8_lossy(&b)) == cards(ydk)).unwrap_or(false);
        match over {
            _ if known => return Ok(Some(old.clone())),
            "yes" => { replace(old, ydk).map_err(failed)?; return Ok(Some(old.clone())) }
            "new" => name = deck_name::free(&name, there.iter().map(|(n, _)| n.as_str())),
            _ => return Ok(None),
        }
    }
    let file = folder.path.join(format!("{name}.ydk"));
    replace(&file, ydk).map_err(failed)?;
    Ok(Some(file))
}

/// Written beside and moved into place, so a full disk never leaves half a deck.
fn replace(file: &Path, text: &str) -> std::io::Result<()> {
    let stamp = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
    let temp = file.with_extension(format!("{stamp}.tmp"));
    std::fs::write(&temp, text).and_then(|()| std::fs::rename(&temp, file)).inspect_err(|_| { let _ = std::fs::remove_file(&temp); })
}

/// What an answer of the server's (operation 8) says went wrong, as a sentence.
fn refused(answer: &Value) -> Option<String> {
    if answer["ok"] == true { return None }
    Some(match (answer["message"].as_str(), answer["error"].as_str()) {
        (Some(message), _) => message.to_owned(),
        (_, Some("session")) => "Your sign-in has ended: close the game and press PLAY again.".into(),
        (_, Some("player")) => "The server doesn't know this player yet. Try again in a moment.".into(),
        _ => "The server can't do this right now. Try again in a moment.".into(),
    })
}

/// What an import did, in the player's words: how much came, then the server's details.
fn imported(name: &str, done: &Value) -> String {
    let cards = |n: u64| if n == 1 { "1 card".to_owned() } else { format!("{n} cards") };
    let came: u64 = ["main", "extra", "side"].iter().filter_map(|k| done[*k].as_u64()).sum();
    let left: u64 = done["unknown"].as_array().into_iter().flatten().filter_map(|c| c["copies"].as_u64()).sum();
    let mut text = format!("\"{name}\" is open: {}", cards(came));
    if left > 0 { text += &format!(", {left} left out") }
    text += ".";
    if done["can_duel"] == false { text += "\nIt can't duel yet." }
    if let Some(details) = done["details"].as_str() { text += &format!("\n\n{details}") }
    text
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

/// One request. `ask` sends an operation 8 request, `decks` reads the server's deck list (`/web/decks`).
pub async fn answer<A, D>(path: &str, folder: &Folder, ask: impl Fn(Value) -> A, decks: impl Fn() -> D) -> Answer
where A: Future<Output = anyhow::Result<Value>>, D: Future<Output = anyhow::Result<String>> {
    const SILENT: &str = "The server didn't answer. Check your connection and try again.";
    let Some((what, fields)) = parse(path) else { return Answer::no("That isn't a deck.") };
    let get = |key: &str| fields.iter().find(|(k, _)| *k == key).map(|(_, v)| v.as_str()).unwrap_or_default();
    let player = get("player");
    match what {
        "files" => list(folder),
        "import" | "rename" => {
            let request = if what == "rename" { json!({ "op": "rename", "player": player, "deck": get("deck"), "name": deck_name::tidy(get("name")) }) } else {
                let (name, text) = match (get("file"), get("text")) {
                    ("", text) => (String::new(), Ok(text.to_owned())),
                    (file, _) => (file.to_owned(), read(folder, file)),
                };
                match text { Ok(text) => json!({ "op": "import", "player": player, "name": deck_name::tidy(&name), "ydk": text }), Err(why) => return Answer::no(why) }
            };
            let Ok(done) = ask(request.clone()).await else { return Answer::no(SILENT) };
            if let Some(why) = refused(&done) { return Answer::no(why) }
            let name = if what == "rename" { &request["name"] } else { &done["deck"] }.as_str().unwrap_or_default().to_owned();
            let Some(file) = decks().await.ok().and_then(|body| crate::decks::one_file(&body, player, &name)) else {
                return Answer::no(format!("\"{name}\" is on the server, but this PC didn't get it yet. It is in Load Deck the next time you start the game."))
            };
            let text = if what == "import" { imported(&name, &done) } else { String::new() };
            Answer::ok(text).with("name", name).with("file", hex(&file))
        }
        "export" => {
            let deck = get("deck");
            let Ok(done) = ask(json!({ "op": "export", "player": player, "deck": deck })).await else { return Answer::no(SILENT) };
            if let Some(why) = refused(&done) { return Answer::no(why) }
            let link = done["link"].as_str().unwrap_or_default();
            match save(folder, deck, done["ydk"].as_str().unwrap_or_default(), get("over")) {
                Err(why) => Answer::no(why).with("link", link),
                Ok(None) => Answer::ok("").with("exists", deck_name::tidy(deck)).with("link", link),
                Ok(Some(file)) => {
                    let left = done["left_out"].as_array().map(|m| m.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).filter(|m| !m.is_empty());
                    let saved = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                    let mut text = if folder.edopro { format!("\"{saved}\" is in your EDOPro decks now.") } else { format!("Saved as {}", file.display()) };
                    if let Some(left) = left { text += &format!("\n\nLeft out, as EDOPro has no such cards: {left}") }
                    if let Some(old) = edopro::too_old_for(&file, &done) { text += &format!("\n\n{old}") }
                    Answer::ok(text).with("link", link)
                }
            }
        }
        _ => Answer::no("That isn't a deck."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("yo3-desk-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Folder { path, edopro: false }
    }

    #[test]
    fn fields_are_decoded() {
        assert_eq!(parse("import?player=Yugi&file=A%20%26%20B%3f"), Some(("import", vec![("player", "Yugi".into()), ("file", "A & B?".into())])));
        assert_eq!(parse("files"), Some(("files", vec![])));
        assert_eq!(parse("import?file=100%"), Some(("import", vec![("file", "100%".into())])));
        assert_eq!(parse("import?file=%ff"), None, "not text");
    }

    #[test]
    fn only_the_folders_own_deck_files_are_read() {
        let folder = scratch("read");
        for name in ["b.ydk", "A.YDK", "notes.txt"] { std::fs::write(folder.path.join(name), "#main\n1\n").unwrap() }
        std::fs::create_dir(folder.path.join("dir.ydk")).unwrap();
        std::fs::write(folder.path.join("big.ydk"), vec![b'1'; MAX_FILE as usize + 1]).unwrap();
        assert_eq!(list(&folder).text, "A\nb\nbig");
        assert!(read(&folder, "A").is_ok());
        for bad in ["notes", "../A", "/etc/passwd", "", "dir"] { assert!(read(&folder, bad).is_err(), "{bad}") }
        assert_eq!(read(&folder, "big").unwrap_err(), "\"big\" is too big to be a deck.");
        let _ = std::fs::remove_dir_all(&folder.path);
        assert_eq!(list(&folder).body().split('\n').next(), Some("ok"), "ours is made when missing");
        let _ = std::fs::remove_dir_all(&folder.path);
        assert!(!list(&Folder { edopro: true, ..folder }).ok, "an EDOPro's isn't");
    }

    #[test]
    fn a_folder_of_any_size_keeps_its_files_and_lists_whole_names() {
        let folder = scratch("many");
        let long = "x".repeat(200);
        for i in 0..MAX_FILES + 50 { std::fs::write(folder.path.join(format!("{i:04} {long}.ydk")), "#main\n1\n").unwrap() }
        let last = format!("{:04}", MAX_FILES + 49);
        for i in 0..MAX_FILES + 50 { std::fs::write(folder.path.join(format!("D{i:04}.ydk")), "#main\n1\n").unwrap() }
        // A folder is read in no order, so a few of them stand for all.
        for i in (0..MAX_FILES).step_by(MAX_FILES / 40) { assert_eq!(save(&folder, &format!("D{i:04}"), "#main\n2\n", "ask"), Ok(None), "D{i:04} would be lost") }
        let listed = list(&folder);
        assert!(listed.body().len() < MAX_LIST + 1024, "the game reads 192 KB");
        assert!(listed.text.lines().all(|n| n.len() == 205 || n.len() == 5), "no name is cut");
        assert!(read(&folder, &format!("{last} {long}")).is_ok());
        let _ = std::fs::remove_dir_all(&folder.path);
    }

    #[test]
    fn a_file_with_other_cards_is_never_replaced_unasked() {
        let folder = scratch("save");
        let text = |f: &str| std::fs::read_to_string(folder.path.join(f)).unwrap();
        let mine = "#created by me\n#main\n1\n#extra\n!side\n";
        assert_eq!(save(&folder, "Gods", mine, "ask"), Ok(Some(folder.path.join("Gods.ydk"))));
        assert_eq!(save(&folder, "gods", &mine.replace("by me", "by you"), "ask"), Ok(Some(folder.path.join("Gods.ydk"))), "the same cards: nothing to ask");
        let other = "#main\n2\n#extra\n!side\n";
        assert_eq!(save(&folder, "Gods", other, "ask"), Ok(None));
        assert_eq!(text("Gods.ydk"), mine);
        assert_eq!(save(&folder, "Gods", other, "new"), Ok(Some(folder.path.join("Gods (2).ydk"))));
        assert_eq!((text("Gods.ydk").as_str(), text("Gods (2).ydk").as_str()), (mine, other));
        save(&folder, "Gods", other, "yes").unwrap();
        assert_eq!(text("Gods.ydk"), other);
        assert_eq!(std::fs::read_dir(&folder.path).unwrap().count(), 2, "nothing else left behind");
        let _ = std::fs::remove_dir_all(&folder.path);
    }

    #[tokio::test]
    async fn an_import_hands_the_game_its_own_file() {
        let folder = scratch("import");
        std::fs::write(folder.path.join("My: deck?.ydk"), "#main\n1\n").ok();
        std::fs::write(folder.path.join("Gods.ydk"), "#main\n1\n").unwrap();
        let ask = |request: Value| async move {
            assert_eq!(request, json!({ "op": "import", "player": "Yugi", "name": "Gods", "ydk": "#main\n1\n" }));
            Ok(json!({ "ok": true, "deck": "Gods (2)", "main": 40, "extra": 1, "side": 0, "unknown": [{ "copies": 2 }], "can_duel": false, "details": "Left out: 1" }))
        };
        let body = json!({ "players": [{ "name": "Yugi", "decks": [{ "name": "Gods (2)", "protector": 0, "main": [5], "extra": [], "side": [] }] }] }).to_string();
        let got = answer("import?player=Yugi&file=Gods", &folder, ask, || { let b = body.clone(); async move { Ok(b) } }).await;
        assert!(got.ok, "{got:?}");
        assert_eq!((got.fields[0].1.as_str(), got.text.as_str()), ("Gods (2)", "\"Gods (2)\" is open: 41 cards, 2 left out.\nIt can't duel yet.\n\nLeft out: 1"));
        assert_eq!(got.fields[1].1, hex(&crate::decks::one_file(&body, "Yugi", "Gods (2)").unwrap()));
        // The server is silent, or refuses: its words, and no file.
        let silent = answer("import?player=Yugi&file=Gods", &folder, |_| async { anyhow::bail!("timed out") }, || async { Ok(String::new()) }).await;
        assert!(!silent.ok && silent.text.contains("didn't answer"));
        let no = answer("rename?player=Yugi&deck=Gods&name=x", &folder, |_| async { Ok(json!({ "ok": false, "error": "refused", "message": "Taken." })) }, || async { Ok(String::new()) }).await;
        assert_eq!(no.body(), "no\n\nTaken.");
        let _ = std::fs::remove_dir_all(&folder.path);
    }
}
