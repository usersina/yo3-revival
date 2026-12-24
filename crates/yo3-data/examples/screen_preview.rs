//! Revival's screens for previewing outside the game (#97, `tools/mod/preview-flash.sh`): makes each screen as the
//! launcher does (`yo3_data::added::screen_files`, from this machine's game files) and copies what it loads beside it,
//! in the game's own layout so its relative paths resolve: `OUT/data/gfx/` (the screen and every game movie, as screens
//! import libraries) and `OUT/data/npc/` (Kaiba Corporation's portraits). Output stays on this machine (logs/ is ignored).
//!
//! Usage: cargo run -p yo3-data --example screen_preview -- OUT [GAME_DIR]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        println!("usage: screen_preview OUT [GAME_DIR]  (the game folder defaults to yo3_data::default_game_dir)");
        return Ok(());
    }
    let out = std::path::PathBuf::from(&args[0]);
    let game = args.get(1).map(std::path::PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    let ypk = yo3_data::Ypk::open(game.join("package/data002.ypk"))?;
    let read = |name: &str| ypk.read(name).ok().flatten();
    let mut written = 0;
    for (name, bytes) in yo3_data::added::screen_files(&read)? {
        let at = out.join(&name);
        std::fs::create_dir_all(at.parent().unwrap())?;
        std::fs::write(&at, bytes)?;
        written += 1;
    }
    // Every game movie of every archive (a screen imports libraries: the font, the flags, the languages, the dialogs) and
    // Kaiba Corporation's portraits and the cards' thumbnails (Select Deck).
    let mut archives = vec![];
    for entry in std::fs::read_dir(game.join("package"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ypk")) {
            archives.push(yo3_data::Ypk::open(&path)?);
        }
    }
    // The game plays with the later language archive (lang001: more titles and buttons than the startup's lang000).
    archives.sort_by_key(|a| std::cmp::Reverse(a.entries().len()));
    let read_any = |name: &str| archives.iter().find_map(|a| a.read(name).ok().flatten());
    let mut extra: Vec<String> = archives.iter().flat_map(|a| a.entries().iter().map(|e| e.name.clone()))
        .filter(|n| (n.starts_with("data/gfx/") && n.ends_with(".swf")) || n.starts_with("data/mini/")).collect();
    extra.extend((0..100).map(|slot| format!("data/npc/npcsel{slot:03}.png")));
    // The duel's faces the team screen's boxes show (and the generic one for the player).
    extra.extend((0..100).map(|slot| format!("data/face/np{slot:03}f0.png")));
    extra.push("data/face/av0000.png".into());
    for name in extra {
        if let Some(bytes) = read_any(&name) {
            let at = out.join(&name);
            std::fs::create_dir_all(at.parent().unwrap())?;
            std::fs::write(&at, bytes)?;
            written += 1;
        }
    }
    // The doll's portrait where the game's is "coming soon", as the launcher writes it.
    for (name, bytes) in yo3_data::added::placeholder_portraits(&read_any) {
        std::fs::write(out.join(&name), bytes)?;
    }
    println!("{written} file(s) in {}", out.display());
    Ok(())
}
