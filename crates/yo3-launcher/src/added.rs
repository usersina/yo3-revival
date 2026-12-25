//! The cards the game never had (#75): before the game is released, the launcher asks the server for its added cards
//! (`/web/added-cards`, through its own relay), builds the game's card files with them from the player's own game
//! (`yo3_data::added::extend_files`) and tells the connection DLL where they are. The DLL hands the game those files in place
//! of its own when it loads its card data (`tools/mod/added-cards.h`).
//!
//! The DLL learns the folder from a small file named before the game starts ([`ENV`]): the launcher writes the folder
//! into it once it has signed in (the game is still suspended then), or leaves it empty when the server adds nothing.
//! Each list's files are kept in `<base>/<list>-<game archive>/` and reused by the next start. Several games can run at once, on
//! servers with different lists: each game's helper holds its folder ([`Hold`]) until the game ends, and only folders no
//! game holds are removed. A folder is reused only when every file written into it is still there at its full size
//! ([`intact`]); otherwise it is made again.
use std::path::{Path, PathBuf};
use anyhow::Context;

/// The variable naming the pointer file for the DLL (a Windows path).
pub const ENV: &str = "YO3_ADDED_CARDS";

/// The added cards as the game will need them, asked of the launcher's own relay (`port`, under the launch cookie).
pub async fn fetch(port: u16, cookie: &str) -> anyhow::Result<yo3_data::added::Added> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut stream = tokio::time::timeout(std::time::Duration::from_secs(5), tokio::net::TcpStream::connect(("127.0.0.1", port))).await??;
    stream.write_all(format!("GET /session/{cookie}/web/added-cards HTTP/1.0\r\nHost: localhost\r\n\r\n").as_bytes()).await?;
    let mut reply = vec![];
    // As long as the relay waits for the server (`RELAY_HTTP_WAIT`): the game is closed when this fails.
    tokio::time::timeout(std::time::Duration::from_secs(30), stream.take(crate::ADDED_CARDS_MAX).read_to_end(&mut reply)).await??;
    let text = String::from_utf8_lossy(&reply).into_owned();
    let (head, body) = text.split_once("\r\n\r\n").ok_or_else(|| anyhow::anyhow!("no answer"))?;
    // A server from before #75 has no such page: it adds nothing.
    if head.starts_with("HTTP/1.1 404") || head.starts_with("HTTP/1.0 404") { return Ok(Default::default()) }
    anyhow::ensure!(head.starts_with("HTTP/1.1 200") || head.starts_with("HTTP/1.0 200"), "the server answered: {}", head.lines().next().unwrap_or(""));
    yo3_data::added::Added::parse(body).map_err(anyhow::Error::msg)
}

/// What a game opened directly is given (#133), prepared as Play prepares it before the game starts: the anime artwork
/// folder (`art`, Desktop's), and once signed in (`signed_in`) the server's added cards built from the game in
/// `game_dir` into `base`. A server whose added cards can't be read or built gets a problem the DLL shows, since the game
/// would otherwise play with blank cards. The answer the DLL asks for (`Proxy::content`), and the hold on the cards' folder,
/// kept until the game ends.
pub async fn for_direct_start(proxy: &crate::Proxy, base: &Path, game_dir: &Path, art: Option<&Path>, signed_in: bool) -> (crate::Content, Option<Hold>) {
    let say = |line: &str| yo3_tunnel::diagnostics::event(line);
    let native = |path: &Path| crate::runtime::native_path(path).map(|p| p.display().to_string()).ok();
    let (mut content, mut hold) = (crate::Content::default(), None);
    if let Some(dir) = art && crate::art::ready(dir, Some(game_dir), &say, &say) { content.art = native(dir) }
    if !signed_in { return (content, None) }
    const PLAY: &str = "Close the game and press PLAY in YO3 Revival, or export logs for help.";
    match fetch(proxy.ports.http, &crate::hex(&proxy.cookie)).await {
        Ok(added) if added.is_empty() => {}
        Ok(added) => {
            let pictures = art.map(Path::to_path_buf).unwrap_or_else(|| game_dir.join(crate::art::FOLDER));
            match prepare(base, game_dir, &added, Some(&pictures)) {
                Ok(Prepared { folder: Some(folder), written, hold: held }) => {
                    hold = held;
                    say(&format!("Added cards: {} card(s), files {} ({written} written now)", added.cards.len(), folder.display()));
                    content.added = native(&folder);
                }
                Ok(Prepared { folder: None, .. }) => {}
                Err(error) => {
                    say(&format!("Added cards: the game's card files could not be extended: {error:#}"));
                    content.problem = Some(format!("This server has cards your game doesn't have yet, and YO3 Revival could not add them ({error:#}). {PLAY}"));
                }
            }
        }
        Err(error) => {
            say(&format!("Added cards: the server's list could not be read: {error:#}"));
            content.problem = Some(format!("The server's added cards could not be read ({error:#}), so some cards would show blank. {PLAY}"));
        }
    }
    (content, hold)
}

/// Where the extended files go for the launcher whose profile is in `profile_dir`.
pub fn base_for(profile_dir: &Path) -> PathBuf {
    profile_dir.join("added-cards")
}

/// What [`prepare`] did.
#[derive(Debug)]
pub struct Prepared {
    /// The folder of files the DLL serves (`<base>/<list>-<game archive>`), none when nothing is added.
    pub folder: Option<PathBuf>,
    /// Files written now (0 when the folder was there from an earlier start).
    pub written: usize,
    /// Keeps the folder from being removed or replaced by another start: whoever runs the game keeps it until the game ends.
    pub hold: Option<Hold>,
}

/// A folder in use: a shared lock on `<folder>.lock`, let go when dropped or when the process ends however it ends.
/// (On Linux a helper under Wine and a native one don't see each other's locks.)
#[derive(Debug)]
pub struct Hold { _lock: std::fs::File }

fn lock_file(folder: &Path) -> PathBuf {
    folder.with_file_name(format!("{}.lock", folder.file_name().unwrap_or_default().to_string_lossy()))
}

fn open_lock(path: &Path) -> std::io::Result<std::fs::File> {
    std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path)
}

/// Holds `folder` (none on a disk without file locks: the game still plays, as before there were holds).
fn hold(folder: &Path) -> Option<Hold> {
    let lock = open_lock(&lock_file(folder)).ok()?;
    lock.try_lock_shared().ok()?;
    Some(Hold { _lock: lock })
}

/// Whether a running game holds `folder`.
fn held(folder: &Path) -> bool {
    std::fs::File::open(lock_file(folder)).is_ok_and(|lock| matches!(lock.try_lock(), Err(std::fs::TryLockError::WouldBlock)))
}

/// The list of the files a folder was made with, written last: `<size> <path>` a line.
const COMPLETE: &str = "complete";

/// The files `folder` was made with, when its list is there and readable.
fn listed(folder: &Path) -> Option<Vec<(u64, String)>> {
    let text = std::fs::read_to_string(folder.join(COMPLETE)).ok()?;
    let files = text.lines().map(|line| line.split_once(' ').and_then(|(size, path)| Some((size.parse().ok()?, path.to_string())))).collect::<Option<Vec<_>>>()?;
    (!files.is_empty()).then_some(files)
}

fn is_whole(folder: &Path, size: u64, path: &str) -> bool {
    std::fs::metadata(folder.join(path)).is_ok_and(|m| m.is_file() && m.len() == size)
}

/// Whether every file `folder` was made with is there at its full size. The card pictures are not in the list: each
/// start copies those again ([`prepare`]).
pub fn intact(folder: &Path) -> bool {
    listed(folder).is_some_and(|files| files.iter().all(|(size, path)| is_whole(folder, *size, path)))
}

/// Puts the finished `staging` in `folder`'s place. When a running game holds `folder`, only what is missing or cut short
/// there is put back.
fn publish(staging: &Path, folder: &Path) -> anyhow::Result<()> {
    if !held(folder) {
        if folder.exists() { std::fs::remove_dir_all(folder)? }
        std::fs::rename(staging, folder)?;
        return Ok(());
    }
    for (size, path) in listed(staging).unwrap_or_default() {
        if is_whole(folder, size, &path) { continue }
        let to = folder.join(&path);
        if let Some(parent) = to.parent() { std::fs::create_dir_all(parent)? }
        std::fs::rename(staging.join(&path), to)?;
    }
    std::fs::rename(staging.join(COMPLETE), folder.join(COMPLETE))?;
    let _ = std::fs::remove_dir_all(staging);
    Ok(())
}

/// The game archive the files are made from, for the folder's name: its size and time.
fn archive_id(archive: &Path) -> std::io::Result<String> {
    let meta = std::fs::metadata(archive)?;
    let time = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |t| t.as_secs());
    Ok(format!("{:x}-{time:x}", meta.len()))
}

/// Builds `added`'s card files from the game in `game_dir` into its folder in `base` (kept when [`intact`]) and removes
/// the other lists' folders no running game holds. Nothing to do when nothing is added.
pub fn prepare(base: &Path, game_dir: &Path, added: &yo3_data::added::Added, pictures: Option<&Path>) -> anyhow::Result<Prepared> {
    prepare_with(base, game_dir, added, pictures, None)
}

/// Where the custom NPCs' drawn files are kept between lists (`yo3_data::added::Build::npc_cache`): beside `base`, so a new
/// list's folder replacing the old one keeps them, and Desktop and the helper share them.
pub fn npc_cache_for(base: &Path) -> PathBuf {
    base.with_file_name("added-cards-npcs")
}

/// [`prepare`], saying how far it is in `progress` (Desktop's PREPARING… line).
pub fn prepare_with(base: &Path, game_dir: &Path, added: &yo3_data::added::Added, pictures: Option<&Path>,
    progress: Option<std::sync::Arc<yo3_data::added::Progress>>) -> anyhow::Result<Prepared> {
    if added.is_empty() {
        return Ok(Prepared { folder: None, written: 0, hold: None });
    }
    let archive = game_dir.join("package/data002.ypk");
    let folder = base.join(format!("{}-{}", added.hash(), archive_id(&archive).with_context(|| archive.display().to_string())?));
    std::fs::create_dir_all(base)?;
    // One start at a time (Desktop and each game's helper prepare here): the next finds the folder made, or its own left alone.
    let turn = open_lock(&base.join("prepare.lock"))?;
    let _ = turn.lock();
    let mut written = 0;
    if !intact(&folder) {
        let staging = base.join(format!("{}.part", folder.file_name().unwrap_or_default().to_string_lossy()));
        written = build_into(&staging, base, &archive, added, progress)?;
        publish(&staging, &folder)?;
    }
    let hold = hold(&folder);
    clean(base, &folder);
    copy_pictures(&folder, added, pictures);
    Ok(Prepared { folder: Some(folder), written, hold })
}

/// Makes `added`'s files from the game's `archive` in `staging`, with their list; how many.
fn build_into(staging: &Path, base: &Path, archive: &Path, added: &yo3_data::added::Added,
    progress: Option<std::sync::Arc<yo3_data::added::Progress>>) -> anyhow::Result<usize> {
    let ypk = yo3_data::Ypk::open(archive)?;
    let build = yo3_data::added::Build { npc_cache: Some(npc_cache_for(base)), progress: progress.clone() };
    let files = yo3_data::added::extend_files_with(|name| ypk.read(name).ok().flatten(), added, &build).map_err(anyhow::Error::msg)?;
    if let Some(p) = &progress { p.files_total.store(files.len(), std::sync::atomic::Ordering::Relaxed) }
    let _ = std::fs::remove_dir_all(staging);
    let mut list: std::collections::BTreeMap<String, usize> = Default::default();
    // Two thirds of the bytes are the same file again (NPCs borrowing one body share its textures): each content is written
    // once and its other names are hard links to it, which on Windows costs no data written and no antivirus scan.
    let mut written: std::collections::HashMap<u64, Vec<(usize, PathBuf)>> = std::collections::HashMap::new();
    for (i, (name, bytes)) in files.iter().enumerate() {
        // `data/bin#/CARD_Prop.bin` -> `CARD_Prop.bin`, `data/regulation/20.y3r` (a banlist with the anime-only cards
        // Forbidden) -> `regulation/20.y3r`: the DLL looks a file up by its last part (tools/mod/added-cards-logic.h).
        // The Anime Collection pack's file and the UI text tables likewise: `pack/300.y3a`, `text/txttbl_E.bin`.
        // A custom NPC's body keeps its own folder: `data/model/np025/np0050.png` -> `model/np025/np0050.png`.
        // Its portrait and faces likewise: `npc/npcsel025.png`, `face/np025f0.png`. A new avatar item's files, its manifest and
        // the item catalogue: `avatar/mh900.mdl`, `avatar/items.txt`, `extra/yo3pbininfo.bin`. Revival's screens made from
        // the game's movies (#97): `gfx/yo3_tag_team.swf`. Our official decks' recipes: `recipe/901.y3d`.
        let (sub, leaf) = match name.strip_prefix("data/model/").and_then(|rest| rest.split_once('/')) {
            Some((folder, leaf)) => (folder, leaf),
            None => ("", name.rsplit('/').next().unwrap_or(name)),
        };
        let at = match ["regulation", "pack", "recipe", "text", "model", "npc", "face", "avatar", "extra", "gfx"].into_iter().find(|kind| name.starts_with(&format!("data/{kind}/"))) {
            Some(kind) => staging.join(kind),
            None => staging.to_path_buf(),
        };
        let at = if sub.is_empty() { at } else { at.join(sub) };
        std::fs::create_dir_all(&at)?;
        let to = at.join(leaf);
        // A figure's parts can bring a picture of the same name twice (a duel disk's `0000.png`): the first is the one. Written
        // over it, the second would change every file linked to it.
        let std::collections::btree_map::Entry::Vacant(entry) = list.entry(relative(staging, &to)) else { continue };
        entry.insert(bytes.len());
        let key = { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); bytes.hash(&mut h); h.finish() };
        let same = written.get(&key).and_then(|seen| seen.iter().find(|(j, _)| files[*j].1 == *bytes)).map(|(_, path)| path.clone());
        if !same.is_some_and(|from| std::fs::hard_link(from, &to).is_ok()) {
            std::fs::write(&to, bytes)?;
            written.entry(key).or_default().push((i, to));
        }
        if let Some(p) = &progress { p.files.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
    }
    // Each pack's picture (data/img/pack/, 145x290), with its file.
    for (_, image, _, _) in yo3_data::added::added_packs(added) {
        std::fs::create_dir_all(staging.join("img/pack"))?;
        std::fs::write(staging.join("img/pack").join(image), pack_picture(image))?;
        list.insert(format!("img/pack/{image}"), pack_picture(image).len());
    }
    std::fs::write(staging.join(COMPLETE), list.iter().map(|(path, size)| format!("{size} {path}\n")).collect::<String>())?;
    if let Some(p) = &progress { p.files.store(files.len(), std::sync::atomic::Ordering::Relaxed) }
    Ok(list.len())
}

/// `path` inside `staging`, with `/` between folders.
fn relative(staging: &Path, path: &Path) -> String {
    path.strip_prefix(staging).unwrap_or(path).components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

/// The Anime Collection pack's picture (the owner's art, 145x290).
pub const ANIME_PACK_PICTURE: &[u8] = include_bytes!("../assets/packs/YO3_ANIME_1.png");

/// A pack's picture by its name (`yo3_data::added::added_packs`): the owner's art. A pack of printed cards shows the
/// Anime Collection's until the owner draws its own.
pub fn pack_picture(_image: &str) -> &'static [u8] {
    ANIME_PACK_PICTURE
}

/// The face an added card shows while it has no picture of its own (`tools/engine/no-picture.py` makes it, 200x290).
pub const NO_PICTURE: &[u8] = include_bytes!("../assets/no-picture.png");

/// Each added card's picture from the picture folder (`card/<id>.png`, `mini/<id>.png`: Desktop's Get pictures fetches
/// them with the anime ones, by the card's official passcode) into `folder`, at every start, so a picture fetched since the
/// last one shows. A card without one shows [`NO_PICTURE`] (and its thumbnail), never an empty frame.
///
/// Only what changed is written: every start goes through all the added cards (1560), and on Windows each file written is
/// scanned by the antivirus, which made rewriting them all take minutes before the game could start.
fn copy_pictures(folder: &Path, added: &yo3_data::added::Added, pictures: Option<&Path>) {
    // Nothing to do when the picture folder is as the last start left it (its files' names, sizes and times): going
    // through all 1560 cards took seconds on Windows at every Play.
    let stamp_file = folder.join("pictures-stamp");
    let stamp = pictures_stamp(pictures);
    if std::fs::read_to_string(&stamp_file).is_ok_and(|s| s == stamp) && folder.join(NO_PICTURE_FILE).is_file() { return }
    copy_every_picture(folder, added, pictures);
    let _ = std::fs::write(stamp_file, stamp);
}

/// The picture folder's state as [`copy_pictures`] compares it: each file of its `card`, `mini` and `field` folders by name,
/// size and time.
fn pictures_stamp(pictures: Option<&Path>) -> String {
    let mut files = vec![];
    for kind in ["card", "mini", "field"] {
        let Some(dir) = pictures.map(|p| p.join(kind)) else { continue };
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let meta = entry.metadata().ok();
            files.push(format!("{kind}/{} {} {:?}", entry.file_name().to_string_lossy(), meta.as_ref().map_or(0, |m| m.len()),
                meta.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_nanos())));
        }
    }
    files.sort();
    let hash = files.iter().flat_map(|f| f.bytes()).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    format!("{} {hash:016x}\n", files.len())
}

/// Every added card's picture into `folder` (see [`copy_pictures`]).
fn copy_every_picture(folder: &Path, added: &yo3_data::added::Added, pictures: Option<&Path>) {
    copy_fields(folder, added, pictures);
    for kind in ["card", "mini"] {
        if std::fs::create_dir_all(folder.join(kind)).is_err() { return }
    }
    // The placeholder written beside the cards' folders, every card without a picture a hard link to it: one file for each
    // LINKS cards.
    let (mut shared_face, mut shared_mini) = (None, None);
    for (n, card) in added.cards.iter().enumerate() {
        if n % LINKS == 0 {
            shared_face = Some(Shared::new(folder, NO_PICTURE_FILE, n / LINKS, NO_PICTURE));
            shared_mini = no_picture_mini().map(|bytes| Shared::new(folder, NO_PICTURE_MINI_FILE, n / LINKS, bytes));
        }
        let have = |kind: &str| pictures.map(|p| p.join(kind).join(format!("{}.png", card.cid))).filter(|p| p.is_file());
        let (face, mini) = (have("card"), have("mini"));
        let at = |kind: &str| folder.join(kind).join(format!("{}.png", card.cid));
        match &face {
            Some(from) => copy_if_changed(from, &at("card")),
            None => if let Some(shared) = &shared_face { shared.place(&at("card")) },
        }
        match (&face, &mini) {
            (Some(_), Some(from)) => copy_if_changed(from, &at("mini")),
            // A downloaded face without its thumbnail: the game's own folder thumbnail is made from the face it shows.
            (Some(face), None) => if !newer(&at("mini"), face) { let _ = write_mini(Some(face), &at("mini")); },
            (None, _) => if let Some(shared) = &shared_mini { shared.place(&at("mini")) },
        }
    }
}

/// Whether `to` was written after `from` changed last.
fn newer(to: &Path, from: &Path) -> bool {
    let changed = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    matches!((changed(to), changed(from)), (Some(to), Some(from)) if to >= from)
}

/// `to` as a hard link to `from`, or a copy where links can't be made, unless it is one already (as long, and written since
/// `from` changed). A link has nothing for an antivirus to read again: copying a first evening's 2,000 new pictures held Play up
/// for two and a half minutes (Windows 10). Pictures are replaced, never written into (`write_png`), so a running game keeps what
/// it has. `to` is removed first: it may be a hard link to the shared placeholder.
fn copy_if_changed(from: &Path, to: &Path) {
    let len = |p: &Path| std::fs::metadata(p).map(|m| m.len()).ok();
    if len(to).is_some() && len(to) == len(from) && newer(to, from) { return }
    let _ = std::fs::remove_file(to);
    if std::fs::hard_link(from, to).is_err() { let _ = std::fs::copy(from, to); }
}

/// The shared placeholder files beside `card/` and `mini/` (the DLL asks only for `<id>.png` there).
const NO_PICTURE_FILE: &str = "no-picture.png";
const NO_PICTURE_MINI_FILE: &str = "no-picture-mini.png";

/// How many cards share one placeholder file. Windows' disks (NTFS) take 1,023 names for a file: with one for all 4,117
/// cards, 3,000 were copies (280 MB), and reading them back at the first new picture held Play up for almost three minutes.
const LINKS: usize = 1000;

/// A placeholder file the cards without a picture are hard links to.
struct Shared<'a> {
    file: PathBuf,
    bytes: &'a [u8],
    /// The file's size and time, which its links share. None when the file or a link to it can't be made (a disk without
    /// hard links): the cards then get copies.
    linked: Option<(u64, Option<std::time::SystemTime>)>,
}

impl<'a> Shared<'a> {
    /// The `n`th file named `name` in `folder` (`no-picture.png`, `no-picture-1.png`…) holding `bytes`, written when it doesn't.
    fn new(folder: &Path, name: &str, n: usize, bytes: &'a [u8]) -> Self {
        let file = if n == 0 { folder.join(name) } else { folder.join(name.replace(".png", &format!("-{n}.png"))) };
        if !std::fs::read(&file).is_ok_and(|b| b == bytes) {
            let _ = std::fs::remove_file(&file);
            let _ = std::fs::write(&file, bytes);
        }
        let probe = file.with_extension("link");
        let _ = std::fs::remove_file(&probe);
        let linked = std::fs::hard_link(&file, &probe).ok().and_then(|()| size_and_time(&file));
        let _ = std::fs::remove_file(&probe);
        Shared { file, bytes, linked }
    }

    /// `to` as a hard link to the file, left alone when it is one already (its size and time say so, without reading it), or
    /// a copy of the bytes where links can't be made.
    fn place(&self, to: &Path) {
        if self.linked.is_some() {
            if size_and_time(to) == self.linked { return }
        } else if std::fs::read(to).is_ok_and(|b| b == self.bytes) {
            return;
        }
        let _ = std::fs::remove_file(to);
        if self.linked.is_none() || std::fs::hard_link(&self.file, to).is_err() { let _ = std::fs::write(to, self.bytes); }
    }
}

fn size_and_time(path: &Path) -> Option<(u64, Option<std::time::SystemTime>)> {
    std::fs::metadata(path).ok().map(|m| (m.len(), m.modified().ok()))
}

/// [`NO_PICTURE`]'s thumbnail, made once.
fn no_picture_mini() -> Option<&'static [u8]> {
    static MINI: std::sync::OnceLock<Option<Vec<u8>>> = std::sync::OnceLock::new();
    MINI.get_or_init(|| {
        let (w, h, rgba) = crate::art::decode_png(std::io::Cursor::new(NO_PICTURE)).ok()?;
        crate::art::encode_png(crate::art::MINI, &crate::art::downscale(&rgba, (w, h), crate::art::MINI)).ok()
    }).as_deref()
}

/// Each added Field Spell's duel field (`field/<id>.png`, 512x512: Desktop's Get pictures fetches EDOPro's) into `folder`,
/// where the DLL finds the game's `data/field/<id>_1.png`. Without one it gets `field/<id>.none` instead: the DLL then shows
/// the plain board for it (the game has no field picture for a card it never had, and a missing one drew the field white).
fn copy_fields(folder: &Path, added: &yo3_data::added::Added, pictures: Option<&Path>) {
    let dir = folder.join("field");
    for card in added.cards.iter().filter(|c| c.field_spell()) {
        if std::fs::create_dir_all(&dir).is_err() { return }
        let (to, none) = (dir.join(format!("{}.png", card.cid)), dir.join(format!("{}.none", card.cid)));
        match pictures.map(|p| p.join("field").join(format!("{}.png", card.cid))).filter(|p| p.is_file()) {
            Some(from) => { copy_if_changed(&from, &to); if to.is_file() { let _ = std::fs::remove_file(&none); } }
            None => { let _ = std::fs::remove_file(&to); if !none.is_file() { let _ = std::fs::write(&none, b""); } }
        }
    }
}

/// The 50x72 thumbnail of `face` written to `to`.
fn write_mini(face: Option<&Path>, to: &Path) -> Result<(), String> {
    let (w, h, rgba) = match face {
        Some(face) => crate::art::decode_png(std::io::BufReader::new(std::fs::File::open(face).map_err(|e| e.to_string())?))?,
        None => crate::art::decode_png(std::io::Cursor::new(NO_PICTURE))?,
    };
    if rgba.is_empty() { return Err("the face is too large".into()) }
    crate::art::write_png(to, crate::art::MINI, &crate::art::downscale(&rgba, (w, h), crate::art::MINI)).map_err(|e| e.to_string())
}

/// Removes every list's folder in `base` but `keep` and those a running game holds.
fn clean(base: &Path, keep: &Path) {
    let Ok(entries) = std::fs::read_dir(base) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path == keep || !path.is_dir() || held(&path) { continue }
        let _ = std::fs::remove_dir_all(&path);
        let _ = std::fs::remove_file(lock_file(&path));
    }
}

/// The pointer file the DLL reads (`base/pointer-<id>.txt`, one per start): written empty before the game starts, then
/// with the folder (a Windows path) by [`point`].
pub fn pointer_for(base: &Path, id: &str) -> PathBuf {
    base.join(format!("pointer-{id}.txt"))
}

/// Writes the folder the DLL serves (its Windows path, or nothing) into the pointer file.
pub fn point(pointer: &Path, folder: Option<&str>) -> std::io::Result<()> {
    if let Some(parent) = pointer.parent() { std::fs::create_dir_all(parent)? }
    std::fs::write(pointer, folder.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quasar() -> yo3_data::added::Added {
        yo3_data::added::Added::parse(include_str!("../../../engine/added-cards.json")).unwrap()
    }

    /// Every start goes through the pictures again (`prepare` on a kept folder): what is already there is not written
    /// again, since each file written on Windows is scanned (rewriting all 1560 cards' took minutes there).
    #[test]
    fn a_later_start_writes_no_picture_that_did_not_change() {
        let dir = std::env::temp_dir().join(format!("yo3-added-again-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (folder, pictures) = (dir.join("list"), dir.join("art"));
        let added = quasar();
        let quasar = added.cards.iter().find(|c| c.name == "Shooting Quasar Dragon").unwrap().cid;
        std::fs::create_dir_all(pictures.join("card")).unwrap();
        std::fs::write(pictures.join(format!("card/{quasar}.png")), NO_PICTURE).unwrap();
        copy_pictures(&folder, &added, Some(&pictures));
        let written = |dir: &Path| -> Vec<(PathBuf, std::time::SystemTime)> {
            ["card", "mini", "field"].iter().flat_map(|k| std::fs::read_dir(dir.join(k)).unwrap().flatten())
                .map(|e| (e.path(), e.metadata().unwrap().modified().unwrap())).collect()
        };
        let before = written(&folder);
        assert_eq!(before.iter().filter(|(p, _)| p.parent().unwrap().ends_with("card")).count(), added.cards.len());
        std::thread::sleep(std::time::Duration::from_millis(20));
        copy_pictures(&folder, &added, Some(&pictures));
        assert_eq!(written(&folder), before, "nothing rewritten");
        // A picture fetched since is copied.
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(pictures.join(format!("card/{quasar}.png")), b"newer").unwrap();
        copy_pictures(&folder, &added, Some(&pictures));
        assert_eq!(std::fs::read(folder.join(format!("card/{quasar}.png"))).unwrap(), b"newer");
        // Every other card still shows the placeholder: the new picture replaced its own name, not the shared file.
        let other = added.cards.iter().find(|c| c.cid != quasar).unwrap().cid;
        assert_eq!(std::fs::read(folder.join(format!("card/{other}.png"))).unwrap(), NO_PICTURE);
        assert_eq!(std::fs::read(folder.join(NO_PICTURE_FILE)).unwrap(), NO_PICTURE);
        {
            // How many names a file has (Windows asks its own tool: one a line).
            #[cfg(unix)] let names = |path: &Path| std::os::unix::fs::MetadataExt::nlink(&std::fs::metadata(path).unwrap());
            #[cfg(windows)] let names = |path: &Path| {
                let list = std::process::Command::new("fsutil").args(["hardlink", "list"]).arg(path).output().unwrap();
                String::from_utf8_lossy(&list.stdout).lines().filter(|l| l.contains(".png")).count() as u64
            };
            // Shared, but never by more names than Windows' disks take for a file (1,023): the cards past that were copies.
            assert!(added.cards.len() > 2 * LINKS, "enough cards to need several files");
            // Every card where asking is quick; Windows starts a program for each.
            for card in added.cards.iter().filter(|c| c.cid != quasar).step_by(if cfg!(windows) { 400 } else { 1 }) {
                for kind in ["card", "mini"] {
                    let names = names(&folder.join(format!("{kind}/{}.png", card.cid)));
                    assert!((2..=1023).contains(&names), "{kind} {}: {names} names", card.cid);
                }
            }
            // The copies an earlier version left past Windows' limit become links, and a picture of the same size isn't mistaken for one.
            let last = folder.join(format!("card/{}.png", added.cards.iter().rev().find(|c| c.cid != quasar).unwrap().cid));
            std::fs::remove_file(&last).unwrap();
            std::fs::write(&last, NO_PICTURE).unwrap();
            copy_every_picture(&folder, &added, Some(&pictures));
            assert!(names(&last) > 1, "linked again");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_added_field_spell_gets_its_field_picture_or_the_plain_board_mark() {
        let dir = std::env::temp_dir().join(format!("yo3-added-fields-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (folder, pictures) = (dir.join("list"), dir.join("art"));
        let added = quasar();
        let seal = added.cards.iter().find(|c| c.name == "The Seal of Orichalcos").unwrap().cid;
        assert!(added.cards.iter().filter(|c| c.field_spell()).count() >= 14, "the added Field Spells");
        // Nothing downloaded: a mark for each, no picture (the DLL shows the plain board).
        copy_fields(&folder, &added, Some(&pictures));
        assert!(folder.join(format!("field/{seal}.none")).is_file() && !folder.join(format!("field/{seal}.png")).exists());
        // Downloaded since: the picture, and the mark goes.
        std::fs::create_dir_all(pictures.join("field")).unwrap();
        std::fs::write(pictures.join(format!("field/{seal}.png")), b"png").unwrap();
        copy_fields(&folder, &added, Some(&pictures));
        assert_eq!(std::fs::read(folder.join(format!("field/{seal}.png"))).unwrap(), b"png");
        assert!(!folder.join(format!("field/{seal}.none")).exists());
        assert!(!folder.join("field/9709.none").exists(), "Shooting Quasar Dragon is no Field Spell");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_card_without_a_picture_shows_the_shipped_one_until_its_own_arrives() {
        let dir = std::env::temp_dir().join(format!("yo3-added-pics-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (folder, pictures) = (dir.join("list"), dir.join("art"));
        let added = quasar();
        let cid = added.cards[0].cid;
        copy_pictures(&folder, &added, None);
        assert_eq!(std::fs::read(folder.join(format!("card/{cid}.png"))).unwrap(), NO_PICTURE);
        let (w, h, _) = crate::art::decode_png(std::io::BufReader::new(std::fs::File::open(folder.join(format!("mini/{cid}.png"))).unwrap())).unwrap();
        assert_eq!((w, h), crate::art::MINI);
        let (fw, fh, _) = crate::art::decode_png(std::io::Cursor::new(NO_PICTURE)).unwrap();
        assert_eq!((fw, fh), crate::art::FACE, "the shipped face is a card face");
        // Its own face arrives (Get pictures): it replaces the stand-in at the next start, thumbnail included.
        std::fs::create_dir_all(pictures.join("card")).unwrap();
        let own = vec![200u8; (crate::art::FACE.0 * crate::art::FACE.1 * 4) as usize];
        crate::art::write_png(&pictures.join(format!("card/{cid}.png")), crate::art::FACE, &own).unwrap();
        copy_pictures(&folder, &added, Some(&pictures));
        assert_ne!(std::fs::read(folder.join(format!("card/{cid}.png"))).unwrap(), NO_PICTURE);
        let (_, _, mini) = crate::art::decode_png(std::io::BufReader::new(std::fs::File::open(folder.join(format!("mini/{cid}.png"))).unwrap())).unwrap();
        assert_eq!(mini[0], 200, "the thumbnail is made from its own face");
        // A newer picture replaces it: the game's folder follows at the next start, and the shared stand-in is never written to.
        let newer = vec![90u8; own.len()];
        crate::art::write_png(&pictures.join(format!("card/{cid}.png")), crate::art::FACE, &newer).unwrap();
        copy_pictures(&folder, &added, Some(&pictures));
        let shown = |f: &str| crate::art::decode_png(std::io::BufReader::new(std::fs::File::open(folder.join(f)).unwrap())).unwrap().2;
        assert_eq!(shown(&format!("card/{cid}.png"))[0], 90);
        assert_eq!(std::fs::read(folder.join(NO_PICTURE_FILE)).unwrap(), NO_PICTURE);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_anime_collection_pack_is_written_with_its_picture_and_texts() {
        // The launcher's folder holds what the DLL serves for pack 300: `pack/300.y3a`, `img/pack/YO3_ANIME_1.png` (145x290)
        // and the UI text tables. Needs the game's files.
        let game = std::env::var_os("YO3_GAME_DIR").map(PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
        if !game.join("package/data002.ypk").is_file() { return }
        let dir = std::env::temp_dir().join(format!("yo3-added-pack-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let done = prepare(&dir, &game, &quasar(), None).unwrap();
        let folder = done.folder.unwrap();
        assert!(folder.join("pack/300.y3a").is_file() && folder.join("text/txttbl_E.bin").is_file());
        // The official decks' recipes where the DLL opens them (added-cards-logic.h: `recipe/<id>.y3d`), and the catalogue.
        assert!(folder.join("recipe/901.y3d").is_file() && !folder.join("901.y3d").exists() && folder.join("extra/yo3pbininfo.bin").is_file());
        let (w, h, _) = crate::art::decode_png(std::io::Cursor::new(std::fs::read(folder.join("img/pack/YO3_ANIME_1.png")).unwrap())).unwrap();
        assert_eq!((w, h), (145, 290), "the size of the game's pack pictures");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn nothing_added_prepares_nothing_and_a_pointer_can_be_empty() {
        let dir = std::env::temp_dir().join(format!("yo3-added-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let done = prepare(&dir, Path::new("/nonexistent"), &Default::default(), None).unwrap();
        assert!(done.folder.is_none() && done.written == 0 && done.hold.is_none());
        let pointer = pointer_for(&dir, "a1");
        point(&pointer, None).unwrap();
        assert_eq!(std::fs::read_to_string(&pointer).unwrap(), "");
        point(&pointer, Some(r"C:\x\added-cards\abc")).unwrap();
        assert_eq!(std::fs::read_to_string(&pointer).unwrap(), r"C:\x\added-cards\abc");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A folder as a build leaves it: `files` and their list.
    fn made(folder: &Path, files: &[(&str, &str)]) {
        for (path, text) in files {
            std::fs::create_dir_all(folder.join(path).parent().unwrap()).unwrap();
            std::fs::write(folder.join(path), text).unwrap();
        }
        std::fs::write(folder.join(COMPLETE), files.iter().map(|(p, t)| format!("{} {p}\n", t.len())).collect::<String>()).unwrap();
    }

    #[test]
    fn a_folder_a_running_game_holds_is_kept_until_the_game_ends() {
        let base = std::env::temp_dir().join(format!("yo3-added-held-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (first, second, old) = (base.join("first"), base.join("second"), base.join("old"));
        for folder in [&first, &second, &old] { made(folder, &[("CARD_Prop.bin", "cards")]) }
        let (one, two) = (hold(&first).unwrap(), hold(&first).unwrap());
        clean(&base, &second);
        assert!(first.is_dir() && second.is_dir(), "a second server's Play keeps the first game's cards");
        assert!(!old.exists(), "a folder no game uses goes");
        drop(one);
        clean(&base, &second);
        assert!(first.is_dir(), "two games of one server: the other still plays");
        drop(two);
        clean(&base, &second);
        assert!(!first.exists() && !lock_file(&first).exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_folder_with_a_file_missing_or_cut_short_is_not_reused() {
        let base = std::env::temp_dir().join(format!("yo3-added-intact-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (folder, staging) = (base.join("list"), base.join("list.part"));
        let files = [("CARD_Prop.bin", "cards"), ("model/np025/a b.png", "picture")];
        assert!(!intact(&folder), "nothing there");
        made(&folder, &files);
        assert!(intact(&folder));
        std::fs::remove_file(folder.join("CARD_Prop.bin")).unwrap();
        assert!(!intact(&folder), "a file gone (an antivirus)");
        // Held by a running game: only what is missing comes back.
        let held_by_game = hold(&folder).unwrap();
        std::fs::write(folder.join("card.png"), "a picture copied since").unwrap();
        made(&staging, &files);
        publish(&staging, &folder).unwrap();
        assert!(intact(&folder) && folder.join("card.png").is_file() && !staging.exists());
        drop(held_by_game);
        std::fs::write(folder.join("model/np025/a b.png"), "pic").unwrap();
        assert!(!intact(&folder), "a file cut short");
        made(&staging, &files);
        publish(&staging, &folder).unwrap();
        assert!(intact(&folder) && !staging.exists());
        // The list of a launcher from before the check.
        std::fs::write(folder.join(COMPLETE), "2 file(s)\n").unwrap();
        assert!(!intact(&folder));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn two_servers_lists_live_side_by_side_and_a_damaged_one_is_made_again() {
        // The same from the game's own files.
        let game = std::env::var_os("YO3_GAME_DIR").map(PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
        if !game.join("package/data002.ypk").is_file() { return }
        let base = std::env::temp_dir().join(format!("yo3-added-two-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let mut fewer = quasar();
        fewer.cards.truncate(50);
        let first = prepare(&base, &game, &quasar(), None).unwrap();
        let second = prepare(&base, &game, &fewer, None).unwrap();
        let (a, b) = (first.folder.clone().unwrap(), second.folder.clone().unwrap());
        // Each file as it was built: none changed by a later one written over a file it is linked to.
        let bad = |f: &Path| listed(f).map(|l| l.into_iter().filter(|(n, p)| !is_whole(f, *n, p)).take(5).collect::<Vec<_>>());
        assert_eq!((bad(&a), bad(&b)), (Some(vec![]), Some(vec![])), "both games have their cards");
        assert!(a != b);
        assert_eq!(prepare(&base, &game, &fewer, None).unwrap().written, 0, "an intact folder is reused");
        std::fs::remove_file(b.join("CARD_Prop.bin")).unwrap();
        assert!(prepare(&base, &game, &fewer, None).unwrap().written > 0 && intact(&b));
        drop(first);
        prepare(&base, &game, &fewer, None).unwrap();
        assert!(!a.exists(), "the first game has ended");
        let _ = std::fs::remove_dir_all(&base);
    }
}
