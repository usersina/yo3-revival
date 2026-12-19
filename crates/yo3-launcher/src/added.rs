//! The cards the game never had (#75): before the game is released, the launcher asks the server for its added cards
//! (`/web/added-cards`, through its own relay), builds the game's card files with them from the player's own game
//! (`yo3_data::added::extend_files`) and tells the connection DLL where they are. The DLL hands the game those files in place
//! of its own when it loads its card data (`tools/mod/added-cards.h`).
//!
//! The DLL learns the folder from a small file named before the game starts ([`ENV`]): the launcher writes the folder
//! into it once it has signed in (the game is still suspended then), or leaves it empty when the server adds nothing.
//! Each list's files are kept in `<base>/<hash>/` and reused by the next start; older lists' folders are removed.
use std::path::{Path, PathBuf};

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
/// would otherwise play with blank cards. The answer the DLL asks for (`Proxy::content`).
pub async fn for_direct_start(proxy: &crate::Proxy, base: &Path, game_dir: &Path, art: Option<&Path>, signed_in: bool) -> crate::Content {
    let say = |line: &str| yo3_tunnel::diagnostics::event(line);
    let native = |path: &Path| crate::runtime::native_path(path).map(|p| p.display().to_string()).ok();
    let mut content = crate::Content::default();
    if let Some(dir) = art && crate::art::ready(dir, Some(game_dir), &say, &say) { content.art = native(dir) }
    if !signed_in { return content }
    const PLAY: &str = "Close the game and press PLAY in YO3 Revival, or export logs for help.";
    match fetch(proxy.ports.http, &crate::hex(&proxy.cookie)).await {
        Ok(added) if added.is_empty() => {}
        Ok(added) => {
            let pictures = art.map(Path::to_path_buf).unwrap_or_else(|| game_dir.join(crate::art::FOLDER));
            match prepare(base, game_dir, &added, Some(&pictures)) {
                Ok(Prepared { folder: Some(folder), written }) => {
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
    content
}

/// Where the extended files go for the launcher whose profile is in `profile_dir`.
pub fn base_for(profile_dir: &Path) -> PathBuf {
    profile_dir.join("added-cards")
}

/// What [`prepare`] did.
#[derive(Debug, PartialEq)]
pub struct Prepared {
    /// The folder of files the DLL serves (`<base>/<hash>`), none when nothing is added.
    pub folder: Option<PathBuf>,
    /// Files written now (0 when the folder was there from an earlier start).
    pub written: usize,
}

/// Builds `added`'s card files from the game in `game_dir` into `base/<hash>/` (kept when complete already) and removes
/// other lists' folders. Nothing to do when nothing is added.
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
        return Ok(Prepared { folder: None, written: 0 });
    }
    let folder = base.join(added.hash());
    let done = folder.join("complete");
    if done.is_file() {
        clean(base, &folder);
        copy_pictures(&folder, added, pictures);
        return Ok(Prepared { folder: Some(folder), written: 0 });
    }
    let ypk = yo3_data::Ypk::open(game_dir.join("package/data002.ypk"))?;
    let build = yo3_data::added::Build { npc_cache: Some(npc_cache_for(base)), progress: progress.clone() };
    let files = yo3_data::added::extend_files_with(|name| ypk.read(name).ok().flatten(), added, &build).map_err(anyhow::Error::msg)?;
    if let Some(p) = &progress { p.files_total.store(files.len(), std::sync::atomic::Ordering::Relaxed) }
    let staging = base.join(format!("{}.part", added.hash()));
    let _ = std::fs::remove_dir_all(&staging);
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
            None => staging.clone(),
        };
        let at = if sub.is_empty() { at } else { at.join(sub) };
        std::fs::create_dir_all(&at)?;
        let to = at.join(leaf);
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
    }
    std::fs::write(staging.join("complete"), format!("{} file(s)\n", files.len()))?;
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::rename(&staging, &folder)?;
    clean(base, &folder);
    copy_pictures(&folder, added, pictures);
    Ok(Prepared { folder: Some(folder), written: files.len() })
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
    // The placeholder written once beside the cards' folders, every card without a picture a hard link to it.
    let shared_face = shared(&folder.join(NO_PICTURE_FILE), NO_PICTURE);
    let shared_mini = no_picture_mini().and_then(|bytes| shared(&folder.join(NO_PICTURE_MINI_FILE), bytes).map(|p| (p, bytes)));
    for card in &added.cards {
        let have = |kind: &str| pictures.map(|p| p.join(kind).join(format!("{}.png", card.cid))).filter(|p| p.is_file());
        let (face, mini) = (have("card"), have("mini"));
        let at = |kind: &str| folder.join(kind).join(format!("{}.png", card.cid));
        match &face {
            Some(from) => copy_if_changed(from, &at("card")),
            None => place(shared_face.as_deref(), &at("card"), NO_PICTURE),
        }
        match (&face, &mini) {
            (Some(_), Some(from)) => copy_if_changed(from, &at("mini")),
            // A downloaded face without its thumbnail: the game's own folder thumbnail is made from the face it shows.
            (Some(face), None) => if !newer(&at("mini"), face) { let _ = write_mini(Some(face), &at("mini")); },
            (None, _) => if let Some((master, bytes)) = &shared_mini { place(Some(master), &at("mini"), bytes) },
        }
    }
}

/// Whether `to` was written after `from` changed last.
fn newer(to: &Path, from: &Path) -> bool {
    let changed = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    matches!((changed(to), changed(from)), (Some(to), Some(from)) if to >= from)
}

/// `from` copied to `to`, unless `to` is already a copy of it (as long, and written since `from` changed). `to` is removed
/// first: it may be a hard link to the shared placeholder, which must not be written through.
fn copy_if_changed(from: &Path, to: &Path) {
    let len = |p: &Path| std::fs::metadata(p).map(|m| m.len()).ok();
    if len(to).is_some() && len(to) == len(from) && newer(to, from) { return }
    let _ = std::fs::remove_file(to);
    let _ = std::fs::copy(from, to);
}

/// The shared placeholder files beside `card/` and `mini/` (the DLL asks only for `<id>.png` there).
const NO_PICTURE_FILE: &str = "no-picture.png";
const NO_PICTURE_MINI_FILE: &str = "no-picture-mini.png";

/// `master` holding `bytes` (written when it doesn't), or None when it can't be.
fn shared(master: &Path, bytes: &[u8]) -> Option<PathBuf> {
    if !std::fs::read(master).is_ok_and(|b| b == bytes) {
        let _ = std::fs::remove_file(master);
        std::fs::write(master, bytes).ok()?;
    }
    Some(master.to_path_buf())
}

/// `to` as a hard link to `master` (`bytes`): left alone when it is one already (a link shares its time and size) or holds
/// the bytes, else replaced, a copy of the bytes where links can't be made.
fn place(master: Option<&Path>, to: &Path, bytes: &[u8]) {
    let meta = |p: &Path| std::fs::metadata(p).ok().map(|m| (m.len(), m.modified().ok()));
    if master.is_some_and(|m| meta(m).is_some() && meta(m) == meta(to)) { return }
    if std::fs::metadata(to).is_ok_and(|m| m.len() == bytes.len() as u64) && std::fs::read(to).is_ok_and(|b| b == bytes) { return }
    let _ = std::fs::remove_file(to);
    if !master.is_some_and(|m| std::fs::hard_link(m, to).is_ok()) { let _ = std::fs::write(to, bytes); }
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

/// Removes every list's folder in `base` but `keep`.
fn clean(base: &Path, keep: &Path) {
    let Ok(entries) = std::fs::read_dir(base) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path != keep && path.is_dir() { let _ = std::fs::remove_dir_all(path); }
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
        #[cfg(unix)] {
            use std::os::unix::fs::MetadataExt;
            assert!(std::fs::metadata(folder.join(format!("card/{other}.png"))).unwrap().nlink() > 1000, "the placeholders are one file");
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
        assert_eq!(prepare(&dir, Path::new("/nonexistent"), &Default::default(), None).unwrap(), Prepared { folder: None, written: 0 });
        let pointer = pointer_for(&dir, "a1");
        point(&pointer, None).unwrap();
        assert_eq!(std::fs::read_to_string(&pointer).unwrap(), "");
        point(&pointer, Some(r"C:\x\added-cards\abc")).unwrap();
        assert_eq!(std::fs::read_to_string(&pointer).unwrap(), r"C:\x\added-cards\abc");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
