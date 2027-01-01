//! Edit Deck's Import, Export and Problems (#154): what the connection DLL (tools/mod/deck-desk.h) asks of this launcher under
//! the launch cookie, `decks/<what>?<fields>`. The launcher reads and writes the player's `.ydk` files, the server
//! (`yo3_tunnel::Client::decks`, operation 8) turns them into decks and back; the game gets its own deck file to keep.
//!
//! Each has `lang=N` too, the game's number for its language (none: English): the answer's words are in it, and it goes on to
//! the server for its own.
//!
//! - `files?dir=PATH`: a folder of this PC with its folders and `.ydk` files (`browse.rs`).
//! - `preview?player=P&file=PATH` (or `text=`, a `ydke://` link): what the deck holds, before it is imported: how many cards,
//!   then the first ones' names (`cards=`, their rows and copies), then whether it could duel, a line each.
//! - `import?player=P&file=PATH`, or `text=`, `as=` its name if not the file's: `name=`, `file=` the game's deck file in hex, `verdict=` whether it could duel (`verdict`'s three parts),
//!   and the cards left out. Nothing is kept, the game opens it unsaved, but with `keep=1` the server has it then.
//!   `saves=1|0`: whether Import is to save at once from now on (`k` first in the next folder's list). `stop=1`: no use in
//!   asking for another; `later=1`: the server has it, and the game at its next start.
//! - `export?player=P&deck=D&main=&extra=&side=&dir=PATH&name=N&over=ask|yes|new`: saves the open deck as `N.ydk` in the
//!   folder; `exists=` instead when another deck's file has the name.
//! - `check?player=P&main=1,2&extra=&side=`: everything wrong with the open deck (rows of the game's), a line each, its parts
//!   apart by tabs: `c`, the name, the copies, the row, what to take out (`s12,m12`), the problem in short, what to do.
//!   An import that left cards out has a line of the same for each, `x` first.
//!
//! An answer is `ok` or `no`, `key=value` lines, an empty line and the text for the player.
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::{Value, json};
use yo3_proto::{deck_name, said};
use yo3_proto::words::Said;

use crate::browse::{self, Memory};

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

/// Saves a deck's `.ydk` text as `name`: a file there with other cards is only replaced on `over` "yes", and "new" picks a
/// free name beside it. The file, or None when the player has to say.
fn save(folder: &Path, name: &str, ydk: &str, over: &str) -> Result<Option<PathBuf>, Said> {
    let failed = |e: std::io::Error| said!("The deck can't be saved in {0}: {1}", folder.display().to_string(), e.to_string());
    let there = files(folder).map_err(failed)?;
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
    let file = folder.join(format!("{name}.ydk"));
    replace(&file, ydk).map_err(failed)?;
    Ok(Some(file))
}

/// Written beside and moved into place, so a full disk never leaves half a deck.
fn replace(file: &Path, text: &str) -> std::io::Result<()> {
    let stamp = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
    let temp = file.with_extension(format!("{stamp}.tmp"));
    std::fs::write(&temp, text).and_then(|()| std::fs::rename(&temp, file)).inspect_err(|_| { let _ = std::fs::remove_file(&temp); })
}

/// What an answer of the server's (operation 8) says went wrong, as a sentence; its own words are in the language asked for.
fn refused(answer: &Value) -> Option<Said> {
    if answer["ok"] == true { return None }
    Some(match (answer["message"].as_str(), answer["error"].as_str()) {
        (Some(message), _) => message.into(),
        (_, Some("session")) => said!("Your sign-in has ended: close the game and press PLAY again."),
        (_, Some("player")) => said!("The server doesn't know this player yet. Try again in a moment."),
        _ => said!("The server can't do this right now. Try again in a moment."),
    })
}

/// Whether the deck could duel, in three parts with tabs between them: `1` or `0` (the movie shows the one in green), that as
/// a sentence, and in short. Empty when the server didn't say.
fn verdict(done: &Value, lang: u32) -> String {
    let (can, whole, short) = match (done["can_duel"].as_bool(), done["verdict"].as_str()) {
        (_, Some(why)) => (0, said!("Can't duel yet: {0}", why), why.into()),
        (Some(false), _) => (0, said!("It can't duel yet."), said!("It can't duel yet.")),
        (Some(true), _) => (1, said!("Ready to duel"), said!("Ready to duel")),
        _ => return String::new(),
    };
    format!("{can}\t{}\t{}", whole.in_lang(lang), short.in_lang(lang))
}

/// What a deck holds, a line each: the server's dry run (`preview`).
fn previewed(done: &Value, lang: u32) -> String {
    let n = |k: &str| done[k].as_u64().unwrap_or_default();
    let left: u64 = done["unknown"].as_array().into_iter().flatten().filter_map(|c| c["copies"].as_u64()).sum();
    let mut text = said!("Main {0}  ·  Extra {1}  ·  Side {2}", n("main"), n("extra"), n("side")).in_lang(lang);
    let out = if left == 1 { said!("1 card left out") } else { said!("{0} cards left out", left) };
    if left > 0 { text += &format!("  ·  {}", out.in_lang(lang)) }
    let names: Vec<&str> = done["cards"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    format!("{text}\n{}\n{}", names.join(", "), verdict(done, lang))
}

/// The rows of the cards `previewed` names, in its order with their copies, "12x3,15x1": the game has its own names for them.
fn first_rows(done: &Value) -> String {
    let named = done["cards"].as_array().map_or(0, Vec::len);
    let mut rows: Vec<(u64, usize)> = vec![];
    for row in ["main", "extra"].into_iter().flat_map(|k| done["rows"][k].as_array().into_iter().flatten()).filter_map(Value::as_u64) {
        match rows.iter_mut().find(|(r, _)| *r == row) { Some((_, n)) => *n += 1, None => rows.push((row, 1)) }
    }
    rows.iter().take(named).map(|(r, n)| format!("{r}x{n}")).collect::<Vec<_>>().join(",")
}

/// The same from the file alone, for a server without the dry run: its passcodes counted.
fn counted(ydk: &str, lang: u32) -> String {
    let (mut n, mut at) = ([0; 3], 0);
    for line in ydk.lines().map(str::trim) {
        match line { "#main" => at = 0, "#extra" => at = 1, "!side" => at = 2, l if l.parse::<u32>().is_ok() => n[at] += 1, _ => {} }
    }
    if n == [0; 3] { return "\n\n".into() }
    format!("{}\n\n", said!("Main {0}  ·  Extra {1}  ·  Side {2}", n[0], n[1], n[2]).in_lang(lang))
}

/// One part of a line: no tab or line end of its own.
fn part(v: &Value) -> String { v.as_str().map_or_else(|| v.as_u64().map(|n| n.to_string()).unwrap_or_default(), |s| s.replace(['\t', '\r', '\n'], " ")) }

/// The deck's problems (`check`), a line each.
fn problems(done: &Value) -> String {
    let rows = done["problems"].as_array().into_iter().flatten().map(|p| {
        let take: Vec<&str> = p["take"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        ["c", &part(&p["name"]), &part(&p["copies"]), &part(&p["row"]), &take.join(","), &part(&p["short"]), &part(&p["text"])].join("\t")
    });
    rows.collect::<Vec<_>>().join("\n")
}

/// The cards an import left out, as lines of the same kind: once per card, whatever part of the deck it was in.
fn left_out(done: &Value, lang: u32) -> String {
    let mut cards: Vec<(String, u64, String)> = vec![];
    for c in done["unknown"].as_array().into_iter().flatten() {
        let (name, n, why) = (c["name"].as_str().map_or_else(|| said!("Passcode {0}", part(&c["passcode"])).in_lang(lang), |_| part(&c["name"])), c["copies"].as_u64().unwrap_or(1), part(&c["reason"]));
        match cards.iter_mut().find(|(k, _, _)| *k == name) { Some(k) => k.1 += n, None => cards.push((name, n, why)) }
    }
    cards.into_iter().map(|(name, n, why)| format!("x\t{name}\t{n}\t\t\t{}\t{}", said!("Left out").in_lang(lang), said!("It isn't in the deck: {0}.", why).in_lang(lang))).collect::<Vec<_>>().join("\n")
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

/// Disk work off the thread that carries the game's connection: a folder on a network drive can take its time.
async fn aside<T: Send + 'static>(work: impl FnOnce() -> Result<T, Said> + Send + 'static) -> Result<T, Said> {
    tokio::task::spawn_blocking(work).await.unwrap_or_else(|_| Err(said!("This PC couldn't read that.")))
}

/// The deck asked for: the file at the path `file`, else `text` from the clipboard. Its file, name and text.
async fn deck_of(file: &str, text: &str) -> Result<(Option<PathBuf>, String, String), Said> {
    if file.is_empty() { return Ok((None, String::new(), text.to_owned())) }
    let file = file.to_owned();
    aside(move || browse::read(&file)).await.map(|(path, name, text)| (Some(path), name, text))
}

/// The language a request is in: English for a game that names none.
fn lang_of(fields: &[(&str, String)]) -> Option<u32> { fields.iter().find(|(k, _)| *k == "lang")?.1.parse().ok() }

/// The answer while no account is signed in.
pub fn signed_out(path: &str) -> Answer {
    let lang = parse(path).and_then(|(_, fields)| lang_of(&fields)).unwrap_or(1);
    Answer::no(said!("You aren't signed in to a server.").in_lang(lang))
}

/// One request. `ask` sends an operation 8 request.
pub async fn answer<A>(path: &str, memory: &Memory, ask: impl Fn(Value) -> A) -> Answer
where A: Future<Output = anyhow::Result<Value>> {
    let Some((what, fields)) = parse(path) else { return Answer::no(said!("That isn't a deck.").to_string()) };
    let given = lang_of(&fields);
    let lang = given.unwrap_or(1);
    let no = |why: Said| Answer::no(why.in_lang(lang));
    let old = || no(said!("This server is older and can't do this yet. Ask its host to update it."));
    let silent = || no(said!("The server didn't answer. Check your connection and try again."));
    let refusal = |done: &Value| no(refused(done).unwrap_or_else(|| "".into()));
    let ask = |mut request: Value| {
        if let Some(lang) = given { request["lang"] = lang.into() }
        ask(request)
    };
    let get = |key: &str| fields.iter().find(|(k, _)| *k == key).map(|(_, v)| v.as_str()).unwrap_or_default();
    let player = get("player");
    // The open deck's rows, as the game sends them.
    let list = |k: &str| get(k).split(',').filter_map(|r| r.parse().ok()).collect::<Vec<u16>>();
    match what {
        "files" => {
            let (to, memory) = (get("dir").to_owned(), memory.clone());
            let saves = memory.saves();
            match aside(move || browse::list(&to, &memory, lang)).await {
                Ok(list) => Answer::ok(if saves { format!("k\n{list}") } else { list }),
                Err(why) => no(why),
            }
        }
        "preview" => {
            let (_, name, ydk) = match deck_of(get("file"), get("text")).await { Ok(deck) => deck, Err(why) => return no(why) };
            match ask(json!({ "op": "preview", "player": player, "name": deck_name::tidy(&name), "ydk": ydk })).await {
                Ok(done) if done["ok"] == true => { let text = Answer::ok(previewed(&done, lang)); match first_rows(&done) { rows if rows.is_empty() => text, rows => text.with("cards", rows) } }
                Ok(done) if done["error"] == "refused" => refusal(&done),
                _ => Answer::ok(counted(&ydk, lang)),
            }
        }
        "check" => {
            match ask(json!({ "op": "check", "player": player, "main": list("main"), "extra": list("extra"), "side": list("side") })).await {
                Ok(done) if done["ok"] == true => Answer::ok(problems(&done)).with("banlist", part(&done["banlist"])),
                Ok(done) if done["error"] == "bad_request" => old(),
                Ok(done) => refusal(&done),
                Err(_) => silent(),
            }
        }
        // Kept by the server only when asked: else the game opens the deck's file unsaved, and its own Save keeps it.
        "import" => {
            let (from, name, ydk) = match deck_of(get("file"), get("text")).await { Ok(deck) => deck, Err(why) => return no(why) };
            // A name the game has free: it also knows decks only this PC has.
            let name = match get("as") { "" => name, free => free.to_owned() };
            let keep = get("keep") == "1";
            if let "0" | "1" = get("saves") { memory.set_saves(get("saves") == "1") }
            let op = if keep { "import" } else { "preview" };
            let Ok(done) = ask(json!({ "op": op, "player": player, "name": deck_name::tidy(&name), "ydk": ydk })).await else { return silent().with("stop", "1") };
            if done["error"] == "bad_request" { return old() }
            if let Some(why) = refused(&done) {
                let no = no(why);
                return if done["full"] == true || done["error"] == "session" { no.with("stop", "1") } else { no };
            }
            let name = done["deck"].as_str().unwrap_or_default();
            if !done["rows"].is_object() {
                return if keep { no(said!("\"{0}\" is saved on the server. It is in Load Deck the next time you start the game.", name)).with("later", "1") } else { old() }
            }
            if let Some(dir) = from.as_deref().and_then(Path::parent) { memory.remember(dir) }
            Answer::ok(left_out(&done, lang)).with("verdict", verdict(&done, lang)).with("name", name.to_owned()).with("file", hex(&crate::decks::deck_file(name, &done["rows"])))
        }
        "export" => {
            let deck = get("deck");
            let Ok(done) = ask(json!({ "op": "export", "player": player, "deck": deck, "main": list("main"), "extra": list("extra"), "side": list("side") })).await else { return silent() };
            if let Some(why) = refused(&done) { return no(why) }
            let (name, ydk, over) = (get("name").to_owned(), done["ydk"].as_str().unwrap_or_default().to_owned(), get("over").to_owned());
            let (dir, wanted) = (get("dir").to_owned(), deck_name::tidy(&name));
            let saved = aside(move || { let dir = browse::folder(&dir)?; save(&dir, &name, &ydk, &over) }).await;
            match saved {
                Err(why) => no(why),
                Ok(None) => Answer::ok("").with("exists", wanted),
                Ok(Some(file)) => {
                    if let Some(dir) = file.parent() { memory.remember(dir) }
                    let left = done["left_out"].as_array().map(|m| m.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).filter(|m| !m.is_empty());
                    let mut text = said!("Saved as {0}", file.display().to_string()).in_lang(lang);
                    if let Some(left) = left { text += &format!("\n\n{}", said!("Not in the file, as no other game has these cards: {0}", left).in_lang(lang)) }
                    Answer::ok(text)
                }
            }
        }
        _ => no(said!("That isn't a deck.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> (PathBuf, Memory) {
        let path = std::env::temp_dir().join(format!("yo3-desk-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        (path.clone(), Memory(Some(path.join("last.txt"))))
    }

    #[test]
    fn fields_are_decoded() {
        assert_eq!(parse("import?player=Yugi&file=A%20%26%20B%3f"), Some(("import", vec![("player", "Yugi".into()), ("file", "A & B?".into())])));
        assert_eq!(parse("files"), Some(("files", vec![])));
        assert_eq!(parse("import?file=100%"), Some(("import", vec![("file", "100%".into())])));
        assert_eq!(parse("import?file=%ff"), None, "not text");
    }

    #[test]
    fn a_save_knows_every_file_of_a_huge_folder() {
        let (folder, _) = scratch("many");
        for i in 0..4100 { std::fs::write(folder.join(format!("D{i:04}.ydk")), "#main\n1\n").unwrap() }
        // A folder is read in no order, so a few of them stand for all.
        for i in (0..4100).step_by(100) { assert_eq!(save(&folder, &format!("D{i:04}"), "#main\n2\n", "ask"), Ok(None), "D{i:04} would be lost") }
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[tokio::test]
    async fn a_preview_says_what_a_deck_holds_and_why_it_cant_duel() {
        let (folder, memory) = scratch("preview");
        let file = folder.join("Gods.ydk");
        std::fs::write(&file, "#main\n1\n1\n#extra\n2\n!side\n").unwrap();
        let asked = format!("preview?player=Yugi&file={}", file.display());
        let got = answer(&asked, &memory, |r| async move {
            assert_eq!((r["op"].as_str(), r["name"].as_str()), (Some("preview"), Some("Gods")));
            Ok(json!({ "ok": true, "main": 2, "extra": 1, "side": 0, "unknown": [{ "copies": 1 }], "cards": ["Obelisk ×2", "Slifer"], "can_duel": false,
                "verdict": "2 not owned  ·  Main Deck: 2 cards, add 38" }))
        }).await;
        assert_eq!(got, Answer::ok("Main 2  ·  Extra 1  ·  Side 0  ·  1 card left out\nObelisk ×2, Slifer\n0\tCan't duel yet: 2 not owned  ·  Main Deck: 2 cards, add 38\t2 not owned  ·  Main Deck: 2 cards, add 38"));
        // With the rows of the cards it names, for the game's own names: two named here, of three.
        let named = answer(&asked, &memory, |_| async { Ok(json!({ "ok": true, "main": 3, "extra": 1, "side": 0, "cards": ["Obelisk ×2", "Slifer"],
            "rows": { "main": [12, 15, 12], "extra": [30], "side": [] }, "can_duel": true })) }).await;
        assert_eq!(named, Answer::ok("Main 3  ·  Extra 1  ·  Side 0\nObelisk ×2, Slifer\n1\tReady to duel\tReady to duel").with("cards", "12x2,15x1"));
        // A server before the dry run, or a silent one: what the file says itself. One that refuses it: why.
        let old = answer(&asked, &memory, |_| async { Ok(json!({ "ok": false, "error": "bad_request" })) }).await;
        assert_eq!(old, Answer::ok("Main 2  ·  Extra 1  ·  Side 0\n\n"));
        assert!(answer(&asked, &memory, |_| async { anyhow::bail!("timed out") }).await.ok);
        let no = answer(&asked, &memory, |_| async { Ok(json!({ "ok": false, "error": "refused", "message": "That isn't a deck." })) }).await;
        assert_eq!(no, Answer::no("That isn't a deck."));
        assert_eq!(memory.last(), None, "only an import is remembered");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_file_with_other_cards_is_never_replaced_unasked() {
        let (folder, _) = scratch("save");
        let text = |f: &str| std::fs::read_to_string(folder.join(f)).unwrap();
        let mine = "#created by me\n#main\n1\n#extra\n!side\n";
        assert_eq!(save(&folder, "Gods", mine, "ask"), Ok(Some(folder.join("Gods.ydk"))));
        assert_eq!(save(&folder, "gods", &mine.replace("by me", "by you"), "ask"), Ok(Some(folder.join("Gods.ydk"))), "the same cards: nothing to ask");
        let other = "#main\n2\n#extra\n!side\n";
        assert_eq!(save(&folder, "Gods", other, "ask"), Ok(None));
        assert_eq!(text("Gods.ydk"), mine);
        assert_eq!(save(&folder, "Gods", other, "new"), Ok(Some(folder.join("Gods (2).ydk"))));
        assert_eq!((text("Gods.ydk").as_str(), text("Gods (2).ydk").as_str()), (mine, other));
        save(&folder, "Gods", other, "yes").unwrap();
        assert_eq!(text("Gods.ydk"), other);
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2, "nothing else left behind");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[tokio::test]
    async fn an_import_hands_the_game_its_own_file() {
        let (folder, memory) = scratch("import");
        std::fs::write(folder.join("Gods.ydk"), "#main\n1\n").unwrap();
        let ask = |request: Value| async move {
            assert_eq!(request, json!({ "op": "preview", "player": "Yugi", "name": "Gods", "ydk": "#main\n1\n" }));
            Ok(json!({ "ok": true, "deck": "Gods (2)", "main": 40, "extra": 1, "side": 0, "can_duel": false, "rows": { "main": [5], "extra": [], "side": [] },
                "unknown": [{ "name": "Linkuriboh", "copies": 2, "reason": "the game can't show Link Monsters" }, { "passcode": 5, "copies": 1, "reason": "x\ty" }, { "name": "Linkuriboh", "copies": 1 }] }))
        };
        let asked = format!("import?player=Yugi&file={}", folder.join("Gods.ydk").display());
        let got = answer(&asked, &memory, ask).await;
        assert!(got.ok, "{got:?}");
        assert_eq!((got.fields[1].1.as_str(), got.text.as_str()), ("Gods (2)", "x\tLinkuriboh\t3\t\t\tLeft out\tIt isn't in the deck: the game can't show Link Monsters.\nx\tPasscode 5\t1\t\t\tLeft out\tIt isn't in the deck: x y."));
        assert_eq!(got.fields[0].1, "0\tIt can't duel yet.\tIt can't duel yet.");
        assert_eq!(got.fields[2].1, hex(&crate::decks::deck_file("Gods (2)", &json!({ "main": [5], "extra": [], "side": [] }))));
        assert_eq!(memory.last(), Some(folder.clone()), "the window opens there next time");
        // Saved at once: the server keeps it, and the choice is remembered.
        let kept = answer(&format!("{asked}&keep=1&saves=1"), &memory, |r| async move {
            assert_eq!(r["op"], "import");
            Ok(json!({ "ok": true, "deck": "Gods", "can_duel": true, "rows": { "main": [5], "extra": [], "side": [] } }))
        }).await;
        assert_eq!((kept.ok, kept.fields[0].1.as_str()), (true, "1\tReady to duel\tReady to duel"));
        let list = |m: Memory| async move { answer("files?dir=", &m, |_| async { Ok(json!({})) }).await.text };
        assert!(list(memory.clone()).await.starts_with("k\nw\t"));
        assert_eq!(memory.last(), Some(folder.clone()));
        answer(&format!("{asked}&saves=0"), &memory, ask).await;
        assert!(list(memory.clone()).await.starts_with("w\t"));
        // No room for any more: the rest of several isn't asked for.
        let full = answer(&format!("{asked}&keep=1"), &memory, |_| async { Ok(json!({ "ok": false, "error": "refused", "full": true, "message": "Full." })) }).await;
        assert_eq!((full.ok, full.text.as_str(), full.fields[0].0), (false, "Full.", "stop"));
        // The server is silent, or refuses: its words, and no file.
        let silent = answer(&asked, &memory, |_| async { anyhow::bail!("timed out") }).await;
        assert!(!silent.ok && silent.text.contains("didn't answer"));
        let no = answer(&asked, &memory, |_| async { Ok(json!({ "ok": false, "error": "refused", "message": "Taken." })) }).await;
        assert_eq!(no.body(), "no\n\nTaken.");
        let old = answer(&asked, &memory, |_| async { Ok(json!({ "ok": false, "error": "bad_request" })) }).await;
        assert!(!old.ok && old.text.contains("older"), "{old:?}");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[tokio::test]
    async fn a_checked_deck_comes_back_as_lines() {
        let got = answer("check?player=Yugi&main=12,12,7&extra=&side=12", &Memory::default(), |r| async move {
            assert_eq!(r, json!({ "op": "check", "player": "Yugi", "main": [12, 12, 7], "extra": [], "side": [12] }));
            Ok(json!({ "ok": true, "banlist": "Season 16", "problems": [
                { "name": "Main Deck", "row": null, "copies": 0, "short": "3 cards, add 37", "text": "Few.", "take": [] },
                { "name": "Blue-Eyes", "row": 12, "copies": 3, "short": "You have none", "text": "Get it\tfrom A.", "take": ["s12", "m12", "m12"] }] }))
        }).await;
        assert_eq!(got, Answer::ok("c\tMain Deck\t0\t\t\t3 cards, add 37\tFew.\nc\tBlue-Eyes\t3\t12\ts12,m12,m12\tYou have none\tGet it from A.").with("banlist", "Season 16"));
        assert!(!answer("check?player=Yugi", &Memory::default(), |_| async { Ok(json!({ "ok": false, "error": "bad_request" })) }).await.ok, "an older server");
    }

    /// A game in German: the launcher's words and the folders' names are, and the server is asked for its own in it.
    #[tokio::test]
    async fn the_answers_are_in_the_games_language() {
        let (folder, memory) = scratch("lang");
        std::fs::write(folder.join("Gods.ydk"), "#main\n1\n").unwrap();
        let ask = |r: Value| async move {
            assert_eq!(r["lang"], 2);
            Ok(json!({ "ok": true, "main": 1, "extra": 0, "side": 0, "unknown": [{ "passcode": 5, "copies": 2, "reason": "unbekannt" }], "cards": [], "verdict": "1 nicht im Besitz" }))
        };
        let file = folder.join("Gods.ydk");
        let got = answer(&format!("preview?lang=2&player=Yugi&file={}", file.display()), &memory, ask).await;
        assert_eq!(got.text, "Main 1  ·  Extra 0  ·  Side 0  ·  2 Karten ausgelassen\n\n0\tNoch nicht duellbereit: 1 nicht im Besitz\t1 nicht im Besitz");
        assert_eq!(answer("files?lang=2&dir=/no/such/place", &memory, ask).await.text, "Diesen Ordner gibt es nicht.");
        assert_eq!(answer("check?lang=2&player=Yugi", &memory, |_| async { anyhow::bail!("timed out") }).await.text, "Der Server hat nicht geantwortet. Prüfe deine Verbindung und versuche es noch einmal.");
        assert_eq!(signed_out("files?lang=3&dir=").text, "Vous n'êtes connecté à aucun serveur.");
        let kept = answer(&format!("import?lang=2&player=Yugi&keep=1&file={}", file.display()), &memory, |_| async { Ok(json!({ "ok": true, "deck": "Gods" })) }).await;
        assert_eq!((kept.ok, kept.fields[0].0), (false, "later"), "on the server, not on this PC yet");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[tokio::test]
    async fn an_export_goes_where_the_player_says() {
        let (folder, memory) = scratch("export");
        let ask = |r: Value| async move {
            assert_eq!(r, json!({ "op": "export", "player": "Yugi", "deck": "Gods", "main": [4, 4], "extra": [], "side": [9] }), "the open deck's cards, saved or not");
            Ok(json!({ "ok": true, "ydk": "#main\n1\n", "link": "ydke://x!!!", "left_out": ["A Prize"] }))
        };
        let to = |over: &str| format!("export?player=Yugi&deck=Gods&main=4,4&extra=&side=9&dir={}&name=My Gods&over={over}", folder.display());
        let got = answer(&to("ask"), &memory, ask).await;
        assert!(got.ok && got.text.starts_with(&format!("Saved as {}", folder.join("My Gods.ydk").display())) && got.text.contains("A Prize"), "{got:?}");
        assert_eq!(memory.last(), Some(folder.clone()));
        std::fs::write(folder.join("My Gods.ydk"), "#main\n2\n").unwrap();
        assert_eq!(answer(&to("ask"), &memory, ask).await.fields[0], ("exists", "My Gods".to_owned()));
        assert!(!answer("export?player=Yugi&deck=Gods&main=4,4&extra=&side=9&dir=/no/such/place&name=x&over=ask", &memory, ask).await.ok);
        let _ = std::fs::remove_dir_all(&folder);
    }
}
