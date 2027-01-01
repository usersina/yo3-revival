//! The folders of this PC as Edit Deck's Import and Export show them (#154, `desk.rs`): a folder's own folders and its `.ydk` files,
//! the way up, and the places a deck is likely in. Only names are told and only `.ydk` files are read.
use std::path::{Component, Path, PathBuf};

/// Where the game's file windows open: the folder the last deck came from or went to, kept in a file beside the helper's
/// profile. None: not kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Memory(pub Option<PathBuf>);

impl Memory {
    pub fn beside(profile: Option<&Path>) -> Memory { Memory(profile.and_then(Path::parent).map(|dir| dir.join("deck-folder.txt"))) }

    pub fn last(&self) -> Option<PathBuf> {
        let said = std::fs::read_to_string(self.0.as_deref()?).ok()?;
        Some(PathBuf::from(said.trim())).filter(|p| p.is_absolute())
    }

    /// The windows open in `dir` next time. Nothing lost when it can't be kept.
    pub fn remember(&self, dir: &Path) {
        if let Some(file) = &self.0 { let _ = std::fs::write(file, dir.display().to_string()); }
    }
}

/// Above the drives of a Windows PC.
const DRIVES: &str = "This PC";
/// The largest `.ydk` file read: a deck is under 2 KB.
const MAX_FILE: u64 = 64 * 1024;
/// The most names listed.
const MAX_NAMES: usize = 2000;
/// The most bytes of them: the game's buffer for an answer holds 192 KB (`DESK_BODY`), and a name must come whole.
const MAX_LIST: usize = 160 * 1024;

/// A folder's list, a line each, its parts apart by tabs: `w` the folder, `u` the one above, `s` the file to choose (the path
/// given was a file's), `p` a place's name and path, `d` a folder, `f` a `.ydk` file without its ending, `m` how many more.
fn lines(at: &str, up: Option<String>, chosen: Option<&str>, places: &[(&str, PathBuf)], folders: Vec<String>, files: Vec<String>) -> String {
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
    Ok((sorted(folders), sorted(files)))
}

fn is_deck(path: &Path) -> bool { path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ydk")) }

/// A path as typed or pasted: quotes around it, `~`, a Linux path to a helper under Wine, `..` taken out. None when it
/// doesn't start at a root.
fn typed(text: &str) -> Option<PathBuf> {
    let text = text.trim().trim_matches('"').trim_matches('\'').trim();
    let text = text.strip_prefix("file://").unwrap_or(text);
    let path = match text.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with(['/', '\\']) => home()?.join(rest.trim_start_matches(['/', '\\'])),
        _ if cfg!(windows) && text.starts_with('/') && !text.starts_with("//") => PathBuf::from(format!("Z:{text}")),
        // A drive alone is its root, not where a program last was on it.
        _ if cfg!(windows) && text.len() == 2 && text.ends_with(':') => PathBuf::from(format!("{text}\\")),
        _ => PathBuf::from(text),
    };
    if !path.is_absolute() { return None }
    let mut out = PathBuf::new();
    for part in path.components() {
        match part { Component::ParentDir => { out.pop(); } Component::CurDir => {} part => out.push(part) }
    }
    Some(out)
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

fn places() -> Vec<(&'static str, PathBuf)> { ["Documents", "Downloads", "Desktop"].into_iter().filter_map(|n| Some((n, own(n)?))).collect() }

fn drives() -> String {
    let found = ('C'..='Z').map(|d| format!("{d}:\\")).filter(|d| Path::new(d).is_dir()).collect();
    lines(DRIVES, None, None, &places(), found, vec![])
}

fn open(dir: &Path, chosen: Option<&str>) -> Result<String, String> {
    let (folders, files) = inside(dir).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => "You have no access to that folder.".to_owned(),
        _ => format!("That folder can't be opened: {e}"),
    })?;
    let up = dir.parent().map(|p| p.display().to_string()).or_else(|| cfg!(windows).then(|| DRIVES.to_owned()));
    Ok(lines(&dir.display().to_string(), up, chosen, &places(), folders, files))
}

/// What is at `to`: a folder, or a `.ydk` file, whose folder it is then with the file chosen. Empty: where the player last
/// took a deck from or saved one, at first Documents.
pub fn list(to: &str, memory: &Memory) -> Result<String, String> {
    if to.trim().is_empty() {
        let starts = [memory.last(), own("Documents"), home()];
        return starts.into_iter().flatten().filter(|d| d.is_dir()).find_map(|d| open(&d, None).ok())
            .or_else(|| cfg!(windows).then(drives)).ok_or_else(|| "No folder of this PC can be opened.".into());
    }
    if cfg!(windows) && to.trim() == DRIVES { return Ok(drives()) }
    let Some(path) = typed(to) else { return Err("Type a whole path, from the drive or the root on.".into()) };
    if path.is_dir() { return open(&path, None) }
    if !path.is_file() { return Err("There is no such folder.".into()) }
    if !is_deck(&path) { return Err("That file is no deck: a deck's ends in .ydk.".into()) }
    let Some(folder) = path.parent() else { return Err("There is no such folder.".into()) };
    open(folder, path.file_stem().and_then(|n| n.to_str()))
}

/// The folder at `path`, to save in.
pub fn folder(path: &str) -> Result<PathBuf, String> { typed(path).filter(|p| p.is_dir()).ok_or_else(|| "Choose a folder to save in.".into()) }

/// The `.ydk` file at `path`: its name and its text.
pub fn read(path: &str) -> Result<(PathBuf, String, String), String> {
    let path = typed(path).filter(|p| is_deck(p)).ok_or("That isn't a deck's file.")?;
    let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    if !path.is_file() { return Err(format!("\"{name}\" isn't in the folder any more.")) }
    let size = std::fs::metadata(&path).map_err(|e| format!("\"{name}\" can't be read: {e}"))?.len();
    if size > MAX_FILE { return Err(format!("\"{name}\" is too big to be a deck.")) }
    let text = std::fs::read(&path).map_err(|e| format!("\"{name}\" can't be read: {e}"))?;
    Ok((path, name, String::from_utf8_lossy(&text).into_owned()))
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
        let got = list(root.to_str().unwrap(), &memory).unwrap();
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
        let at = |text: String| list(&text, &memory).map(|l| of(&l, "w")[0].clone());
        for text in [format!("{}", here.display()), format!("  \"{}\" ", here.display()), format!("{}/", here.display()), format!("{}/../My decks/.", here.display())] {
            assert_eq!(at(text.clone()), Ok(here.display().to_string()), "{text}");
        }
        // A deck's file: its folder, and the deck chosen.
        let got = list(here.join("Gods.ydk").to_str().unwrap(), &memory).unwrap();
        assert_eq!((of(&got, "w"), of(&got, "s")), (vec![here.display().to_string()], vec!["Gods".to_owned()]));
        std::fs::write(root.join("notes.txt"), "x").unwrap();
        assert!(at(root.join("notes.txt").display().to_string()).unwrap_err().contains(".ydk"));
        assert_eq!(at(root.join("gone").display().to_string()).unwrap_err(), "There is no such folder.");
        assert!(at("decks".into()).unwrap_err().contains("whole path"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn it_opens_where_the_last_deck_came_from_while_that_is_there() {
        let (root, memory) = scratch("last");
        memory.remember(&root.join("deck"));
        assert_eq!(of(&list("", &memory).unwrap(), "w"), [root.join("deck").display().to_string()]);
        memory.remember(&root.join("gone"));
        assert_ne!(of(&list("", &memory).unwrap(), "w"), [root.join("gone").display().to_string()]);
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
