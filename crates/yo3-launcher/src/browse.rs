//! The folders of this PC as Edit Deck's Import and Export show them (#154, `desk.rs`): a folder's own folders and its `.ydk` files,
//! the way up, and the places a deck is likely in. Only names are told and only `.ydk` files are read.
use std::path::{Component, Path, PathBuf};
use yo3_proto::deck_name::composed;
use yo3_proto::said;
use yo3_proto::words::Said;

/// What the game's file windows remember, in a file beside the helper's profile: the folder the last deck came from or went
/// to, and on a second line `save` when Import saves decks at once. None: not kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Memory(pub Option<PathBuf>);

impl Memory {
    pub fn beside(profile: Option<&Path>) -> Memory { Memory(profile.and_then(Path::parent).map(|dir| dir.join("deck-folder.txt"))) }

    pub fn last(&self) -> Option<PathBuf> {
        Some(PathBuf::from(self.said()?.lines().next()?.trim())).filter(|p| p.is_absolute())
    }
    fn said(&self) -> Option<String> { std::fs::read_to_string(self.0.as_deref()?).ok() }

    /// The windows open in `dir` next time. Nothing lost when it can't be kept.
    pub fn remember(&self, dir: &Path) { self.keep(&dir.display().to_string(), self.saves()) }

    /// Whether Import saves decks at once.
    pub fn saves(&self) -> bool { self.said().is_some_and(|s| s.lines().nth(1) == Some("save")) }
    pub fn set_saves(&self, on: bool) {
        if on != self.saves() { self.keep(self.said().as_deref().and_then(|s| s.lines().next()).unwrap_or_default(), on) }
    }
    fn keep(&self, dir: &str, saves: bool) {
        if let Some(file) = &self.0 { let _ = std::fs::write(file, format!("{dir}{}", if saves { "\nsave" } else { "" })); }
    }
}

/// Above the drives of a Windows PC, in the game's language: the window shows it as the path, and asks for it.
fn drives_name(lang: u32) -> String { said!("This PC").in_lang(lang) }
/// The largest `.ydk` file read: a deck is under 2 KB.
const MAX_FILE: u64 = 64 * 1024;
/// The most names listed.
const MAX_NAMES: usize = 2000;
/// The most bytes of them: the game's buffer for an answer holds 192 KB (`DESK_BODY`), and a name must come whole.
const MAX_LIST: usize = 160 * 1024;

/// A folder's list, a line each, its parts apart by tabs: `w` the folder, `u` the one above, `s` the file to choose (the path
/// given was a file's), `p` a place's name and path, `d` a folder, `f` a `.ydk` file without its ending, `m` how many more.
fn lines(at: &str, up: Option<String>, chosen: Option<&str>, places: &[(String, PathBuf)], folders: Vec<String>, files: Vec<String>) -> String {
    let mut out = format!("w\t{at}\n");
    if let Some(up) = up { out.push_str(&format!("u\t{up}\n")) }
    if let Some(name) = chosen { out.push_str(&format!("s\t{name}\n")) }
    for (name, path) in places { out.push_str(&format!("p\t{name}\t{}\n", path.display())) }
    let all = folders.len() + files.len();
    let mut told = 0;
    for (kind, name) in folders.iter().map(|n| ('d', n)).chain(files.iter().map(|n| ('f', n))) {
        if told == MAX_NAMES || out.len() + name.len() + 3 > MAX_LIST { break }
        out.push_str(&format!("{kind}\t{name}\n"));
        told += 1;
    }
    if told < all { out.push_str(&format!("m\t{}\n", all - told)) }
    out.pop();
    out
}

/// The names as the game can draw them, accents in their letters (a Mac's files have them apart, and the game shows a box for
/// each): [`there`] finds the file again. One whose drawn name another has keeps its own.
fn shown(names: Vec<String>) -> Vec<String> {
    let all: std::collections::HashSet<String> = names.iter().cloned().collect();
    let mut told = std::collections::HashSet::new();
    names.into_iter().map(|n| {
        let one = composed(&n);
        if one == n || all.contains(&one) || !told.insert(one.clone()) { n } else { one }
    }).collect()
}

/// A name as the list tells it: accents in their letters, and a deck file's ending in small letters (a Mac or Linux has `A.YDK`).
fn spelled(name: &str) -> String {
    let name = composed(name);
    match name.len().checked_sub(4).and_then(|at| name.split_at_checked(at)) { Some((stem, end)) if end.eq_ignore_ascii_case(".ydk") => format!("{stem}.ydk"), _ => name }
}

/// `path` as the disk has it: a part that isn't there, but is as the list would tell it, is that one.
fn there(path: PathBuf) -> PathBuf {
    if path.exists() { return path }
    let mut out = PathBuf::new();
    for part in path.components() {
        let next = out.join(part);
        let other = || {
            let want = spelled(part.as_os_str().to_str()?);
            std::fs::read_dir(&out).ok()?.filter_map(Result::ok).map(|e| e.file_name()).find(|n| n.to_str().is_some_and(|n| spelled(n) == want))
        };
        out = if next.exists() { next } else { match other() { Some(name) => out.join(name), None => next } };
    }
    out
}

fn named(name: &str) -> bool { !name.contains(['\t', '\r', '\n']) }

/// Whether the system hides it: a leading dot, or Windows' hidden and system marks.
fn hidden(entry: &std::fs::DirEntry) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if entry.metadata().is_ok_and(|m| m.file_attributes() & 0x6 != 0) { return true }
    }
    entry.file_name().to_string_lossy().starts_with('.')
}

fn sorted(mut names: Vec<String>) -> Vec<String> { names.sort_by_cached_key(|n| (n.to_lowercase(), n.clone())); names }

/// The folders and the `.ydk` files in `dir`.
fn inside(dir: &Path) -> std::io::Result<(Vec<String>, Vec<String>)> {
    let (mut folders, mut files) = (vec![], vec![]);
    for entry in std::fs::read_dir(dir)?.filter_map(Result::ok) {
        let path = entry.path();
        // `is_dir` and `is_file` follow a link, as the player expects of one.
        if path.is_dir() {
            if !hidden(&entry) && let Some(n) = path.file_name().and_then(|n| n.to_str()).filter(|n| named(n)) { folders.push(n.to_owned()) }
        } else if is_deck(&path) && path.is_file() && let Some(n) = path.file_stem().and_then(|n| n.to_str()).filter(|n| named(n)) { files.push(n.to_owned()) }
    }
    Ok((sorted(shown(folders)), sorted(shown(files))))
}

fn is_deck(path: &Path) -> bool { path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ydk")) }

/// A path as typed or pasted: quotes around it, `~`, a Linux path to a helper under Wine, `..` taken out. None when it
/// doesn't start at a root.
fn typed(text: &str) -> Option<PathBuf> {
    // As it is when that is there: a folder's name may end in a space or a quote.
    let exact = Path::new(text);
    if exact.is_absolute() && exact.exists() && !(cfg!(windows) && text.starts_with('/')) { return Some(plain(exact)) }
    let text = text.trim().trim_matches('"').trim_matches('\'').trim();
    let link = text.strip_prefix("file://").map(unescaped);
    let text = link.as_deref().unwrap_or(text);
    // Windows' own are file:///C:/...
    let text = text.strip_prefix('/').filter(|t| cfg!(windows) && t.as_bytes().get(1) == Some(&b':')).unwrap_or(text);
    let path = match text.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with(['/', '\\']) => home()?.join(rest.trim_start_matches(['/', '\\'])),
        _ if cfg!(windows) && text.starts_with('/') && !text.starts_with("//") => PathBuf::from(format!("Z:{text}")),
        // A drive alone is its root, not where a program last was on it.
        _ if cfg!(windows) && text.len() == 2 && text.ends_with(':') => PathBuf::from(format!("{text}\\")),
        _ => PathBuf::from(text),
    };
    path.is_absolute().then(|| there(plain(&path)))
}

/// `path` without its `.` and `..`.
fn plain(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part { Component::ParentDir => { out.pop(); } Component::CurDir => {} part => out.push(part) }
    }
    out
}

/// A file link's path: `%20` is a space.
fn unescaped(text: &str) -> String {
    let (b, mut out, mut i) = (text.as_bytes(), vec![], 0);
    while i < b.len() {
        let hex = text.get(i + 1..i + 3).filter(|h| b[i] == b'%' && h.bytes().all(|c| c.is_ascii_hexdigit()));
        match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) { Some(c) => { out.push(c); i += 3 } None => { out.push(b[i]); i += 1 } }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A file's text whatever program wrote it: Notepad's "Unicode" (UTF-16) too, and an old Mac's line ends.
fn text_of(bytes: &[u8]) -> String {
    let wide = |of: fn([u8; 2]) -> u16| String::from_utf16_lossy(&bytes[2..].as_chunks::<2>().0.iter().map(|&c| of(c)).collect::<Vec<_>>());
    let text = match bytes { [0xFF, 0xFE, ..] => wide(u16::from_le_bytes), [0xFE, 0xFF, ..] => wide(u16::from_be_bytes), _ => String::from_utf8_lossy(bytes).into_owned() };
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn home() -> Option<PathBuf> { std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).filter(|h| !h.is_empty()).map(PathBuf::from) }

/// The player's own folder `name` (Documents, Downloads, Desktop), wherever the system keeps it and in its language.
#[cfg(windows)]
fn own(name: &str) -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, SHGetKnownFolderPath};
    let id = match name { "Documents" => FOLDERID_Documents, "Downloads" => FOLDERID_Downloads, _ => FOLDERID_Desktop };
    let mut raw: *mut u16 = std::ptr::null_mut();
    // SAFETY: the call fills `raw` with a NUL-ended string that is ours to free, also when it fails (then NULL).
    let found = unsafe {
        let ok = SHGetKnownFolderPath(&id, 0, std::ptr::null_mut(), &mut raw) == 0 && !raw.is_null();
        let path = ok.then(|| { let n = (0..).take_while(|&i| *raw.add(i) != 0).count(); PathBuf::from(std::ffi::OsString::from_wide(std::slice::from_raw_parts(raw, n))) });
        windows_sys::Win32::System::Com::CoTaskMemFree(raw.cast());
        path
    };
    found.or_else(|| Some(home()?.join(name))).filter(|d| d.is_dir())
}
#[cfg(not(windows))]
fn own(name: &str) -> Option<PathBuf> {
    let home = home()?;
    // XDG's user-dirs.dirs: `XDG_DOCUMENTS_DIR="$HOME/Dokumente"`.
    let key = format!("XDG_{}_DIR=", match name { "Documents" => "DOCUMENTS", "Downloads" => "DOWNLOAD", _ => "DESKTOP" });
    let dirs = std::fs::read_to_string(home.join(".config/user-dirs.dirs")).unwrap_or_default();
    let said = dirs.lines().find_map(|l| l.trim().strip_prefix(&key)).map(|v| v.trim_matches('"'))
        .map(|v| v.strip_prefix("$HOME").map_or_else(|| PathBuf::from(v), |rest| home.join(rest.trim_start_matches('/'))));
    said.filter(|d| *d != home && d.is_dir()).or_else(|| Some(home.join(name)).filter(|d| d.is_dir()))
}

/// Each by its name in the game's language.
fn places(lang: u32) -> Vec<(String, PathBuf)> {
    let all = [("Documents", said!("Documents")), ("Downloads", said!("Downloads")), ("Desktop", said!("Desktop"))];
    all.into_iter().filter_map(|(n, said)| Some((said.in_lang(lang), own(n)?))).collect()
}

fn drives(lang: u32) -> String {
    let found = ('C'..='Z').map(|d| format!("{d}:\\")).filter(|d| Path::new(d).is_dir()).collect();
    lines(&drives_name(lang), None, None, &places(lang), found, vec![])
}

fn open(dir: &Path, chosen: Option<&str>, lang: u32) -> Result<String, Said> {
    let (folders, files) = inside(dir).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => said!("You have no access to that folder."),
        _ => said!("That folder can't be opened: {0}", e.to_string()),
    })?;
    let up = dir.parent().map(|p| p.display().to_string()).or_else(|| cfg!(windows).then(|| drives_name(lang)));
    Ok(lines(&dir.display().to_string(), up, chosen, &places(lang), folders, files))
}

/// What is at `to`: a folder, or a `.ydk` file, whose folder it is then with the file chosen. Empty: where the player last
/// took a deck from or saved one, at first Documents. `lang`: the game's language, for the names that are ours.
pub fn list(to: &str, memory: &Memory, lang: u32) -> Result<String, Said> {
    if to.trim().is_empty() {
        let starts = [memory.last(), own("Documents"), home()];
        return starts.into_iter().flatten().filter(|d| d.is_dir()).find_map(|d| open(&d, None, lang).ok())
            .or_else(|| cfg!(windows).then(|| drives(lang))).ok_or_else(|| said!("No folder of this PC can be opened."));
    }
    if cfg!(windows) && to.trim() == drives_name(lang) { return Ok(drives(lang)) }
    let Some(path) = typed(to) else { return Err(said!("Type a whole path, from the drive or the root on.")) };
    if path.is_dir() { return open(&path, None, lang) }
    if !path.is_file() { return Err(said!("There is no such folder.")) }
    if !is_deck(&path) { return Err(said!("That file is no deck: a deck's ends in .ydk.")) }
    let Some(folder) = path.parent() else { return Err(said!("There is no such folder.")) };
    // Its name as the list has it.
    let name = path.file_stem().and_then(|n| n.to_str());
    let one = name.map(composed).filter(|n| !folder.join(format!("{n}.ydk")).exists());
    open(folder, one.as_deref().or(name), lang)
}

/// The folder at `path`, to save in.
pub fn folder(path: &str) -> Result<PathBuf, Said> { typed(path).filter(|p| p.is_dir()).ok_or_else(|| said!("Choose a folder to save in.")) }

/// The `.ydk` file at `path`: its name and its text.
pub fn read(path: &str) -> Result<(PathBuf, String, String), Said> {
    let path = typed(path).filter(|p| is_deck(p)).ok_or_else(|| said!("That isn't a deck's file."))?;
    let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    if !path.is_file() { return Err(said!("\"{0}\" isn't in the folder any more.", name)) }
    let size = std::fs::metadata(&path).map_err(|e| said!("\"{0}\" can't be read: {1}", &name, e.to_string()))?.len();
    if size > MAX_FILE { return Err(said!("\"{0}\" is too big to be a deck.", name)) }
    let text = std::fs::read(&path).map_err(|e| said!("\"{0}\" can't be read: {1}", &name, e.to_string()))?;
    Ok((path, name, text_of(&text)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> (PathBuf, Memory) {
        let path = std::env::temp_dir().join(format!("yo3-browse-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(path.join("deck")).unwrap();
        (path.clone(), Memory(Some(path.join("last.txt"))))
    }
    fn of(list: &str, kind: &str) -> Vec<String> { list.lines().filter_map(|l| l.strip_prefix(kind)?.strip_prefix('\t')).map(str::to_owned).collect() }

    #[test]
    fn a_folder_shows_its_folders_and_decks_and_nothing_else() {
        let (root, memory) = scratch("shows");
        for d in ["Old decks", "art", ".hidden", "dir.ydk"] { std::fs::create_dir(root.join(d)).unwrap() }
        for f in ["b.ydk", "A.YDK", "notes.txt", ".secret.ydk"] { std::fs::write(root.join(f), "#main\n1\n").unwrap() }
        let got = list(root.to_str().unwrap(), &memory, 1).unwrap();
        assert_eq!(of(&got, "d"), ["art", "deck", "dir.ydk", "Old decks"]);
        assert_eq!(of(&got, "f"), [".secret", "A", "b"]);
        assert_eq!(of(&got, "w"), [root.display().to_string()]);
        assert_eq!(of(&got, "u"), [root.parent().unwrap().display().to_string()]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_path_is_taken_as_people_type_and_paste_it() {
        let (root, memory) = scratch("typed");
        std::fs::create_dir(root.join("My decks")).unwrap();
        std::fs::write(root.join("My decks/Gods.ydk"), "#main\n1\n").unwrap();
        let here = root.join("My decks");
        let at = |text: String| list(&text, &memory, 1).map(|l| of(&l, "w")[0].clone()).map_err(|e| e.to_string());
        for text in [format!("{}", here.display()), format!("  \"{}\" ", here.display()), format!("{}/", here.display()), format!("{}/../My decks/.", here.display())] {
            assert_eq!(at(text.clone()), Ok(here.display().to_string()), "{text}");
        }
        assert_eq!(at(format!("file://{}", here.display().to_string().replace(' ', "%20"))), Ok(here.display().to_string()));
        // Names that end in what is trimmed off a pasted path.
        #[cfg(unix)]
        for odd in ["ends in a space ", "the boys'", "100%20"] {
            let odd = root.join(odd);
            std::fs::create_dir(&odd).unwrap();
            assert_eq!(at(odd.display().to_string()), Ok(odd.display().to_string()));
            std::fs::write(odd.join(" a .ydk"), "#main\n1\n").unwrap();
            assert_eq!(read(odd.join(" a .ydk").to_str().unwrap()).unwrap().1, " a ");
        }
        // A deck's file: its folder, and the deck chosen.
        let got = list(here.join("Gods.ydk").to_str().unwrap(), &memory, 1).unwrap();
        assert_eq!((of(&got, "w"), of(&got, "s")), (vec![here.display().to_string()], vec!["Gods".to_owned()]));
        std::fs::write(root.join("notes.txt"), "x").unwrap();
        assert!(at(root.join("notes.txt").display().to_string()).unwrap_err().contains(".ydk"));
        assert_eq!(at(root.join("gone").display().to_string()).unwrap_err(), "There is no such folder.");
        assert!(at("decks".into()).unwrap_err().contains("whole path"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A Mac's files have accents apart from their letters, which the game can't draw.
    #[cfg(target_os = "linux")]
    #[test]
    fn split_accents_are_shown_as_one_letter_and_found_again() {
        let (root, memory) = scratch("accents");
        let dir = root.join("Poke\u{301}mon");
        std::fs::create_dir(&dir).unwrap();
        for n in ["Cafe\u{301}", "E\u{301}lan", "Élan"] { std::fs::write(dir.join(format!("{n}.ydk")), format!("#main\n1\n#{n}\n")).unwrap() }
        assert_eq!(of(&list(root.to_str().unwrap(), &memory, 1).unwrap(), "d"), ["deck", "Pokémon"]);
        let here = root.join("Pokémon");
        let got = list(here.to_str().unwrap(), &memory, 1).unwrap();
        // Two that look the same keep their own names: each can be had.
        assert_eq!(of(&got, "f"), ["Café", "E\u{301}lan", "Élan"]);
        for (n, real) in [("Café", "Cafe\u{301}"), ("E\u{301}lan", "E\u{301}lan"), ("Élan", "Élan")] {
            assert!(read(here.join(format!("{n}.ydk")).to_str().unwrap()).unwrap().2.contains(&format!("#{real}\n")), "{n}");
        }
        assert_eq!(of(&list(here.join("Café.ydk").to_str().unwrap(), &memory, 1).unwrap(), "s"), ["Café"]);
        assert_eq!(folder(here.to_str().unwrap()), Ok(dir));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The list leaves the ending out, so the game asks for `A.ydk`.
    #[test]
    fn a_file_whose_ending_is_in_capitals_is_read() {
        let (root, memory) = scratch("capitals");
        std::fs::write(root.join("A.YDK"), "#main\n7\n").unwrap();
        assert_eq!(of(&list(root.to_str().unwrap(), &memory, 1).unwrap(), "f"), ["A"]);
        assert_eq!(read(root.join("A.ydk").to_str().unwrap()).unwrap().2, "#main\n7\n");
        assert!(read(root.join("B.ydk").to_str().unwrap()).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn it_opens_where_the_last_deck_came_from_while_that_is_there() {
        let (root, memory) = scratch("last");
        memory.remember(&root.join("deck"));
        assert_eq!(of(&list("", &memory, 1).unwrap(), "w"), [root.join("deck").display().to_string()]);
        memory.remember(&root.join("gone"));
        assert_ne!(of(&list("", &memory, 1).unwrap(), "w"), [root.join("gone").display().to_string()]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_huge_folder_gives_whole_names_and_says_how_many_are_left() {
        let names: Vec<String> = (0..MAX_NAMES + 50).map(|i| format!("{i:04} {}", "x".repeat(200))).collect();
        let got = lines("/x", None, None, &[], vec!["folder".into()], names.clone());
        assert!(got.len() <= MAX_LIST, "the game reads 192 KB");
        assert!(of(&got, "f").iter().all(|n| n.len() == 205));
        assert_eq!(of(&got, "m"), [(names.len() - of(&got, "f").len()).to_string()]);
    }

    #[test]
    fn a_file_reads_the_same_whatever_wrote_it() {
        let text = "#main\n89631139\n";
        let wide = |mark: [u8; 2], of: fn(u16) -> [u8; 2]| mark.into_iter().chain(text.encode_utf16().flat_map(of)).collect::<Vec<u8>>();
        for bytes in [text.into(), text.replace('\n', "\r\n").into(), text.replace('\n', "\r").into(), wide([0xFF, 0xFE], u16::to_le_bytes), wide([0xFE, 0xFF], u16::to_be_bytes)] {
            assert_eq!(text_of(&bytes), text, "{bytes:?}");
        }
        assert_eq!(text_of(&[0xFF, 0xFE, 1]), "");
    }

    #[test]
    fn only_a_decks_file_is_read() {
        let (root, _) = scratch("read");
        std::fs::write(root.join("A.YDK"), "#main\n1\n").unwrap();
        std::fs::write(root.join("notes.txt"), "secret").unwrap();
        std::fs::write(root.join("big.ydk"), vec![b'1'; MAX_FILE as usize + 1]).unwrap();
        let at = |n: &str| read(root.join(n).to_str().unwrap());
        assert_eq!(at("A.YDK").unwrap().1, "A");
        for bad in ["notes.txt", "gone.ydk", "deck", "big.ydk"] { assert!(at(bad).is_err(), "{bad}") }
        assert!(read("A.YDK").is_err() && read("").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
