//! Your own banlists on your own server's stopped data folder: imported, listed, exported and deleted; and the EDOPro
//! folder. The banlists' test needs the game's files (YO3_GAME_DIR or the default folder); skips without them.
use std::path::PathBuf;
use yo3_desktop::{Backend, Settings};

/// The EDOPro folder (Settings → Game): the player's choice is kept where the game's helper reads it, and taken back.
#[test]
fn the_edopro_folder_is_chosen_and_found_by_itself_again() {
    let root = std::env::temp_dir().join(format!("yo3-edopro-choice-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("Mine/deck")).unwrap();
    std::fs::create_dir_all(root.join("Plain")).unwrap();
    let backend = Backend::new(root.join("app")).unwrap();
    assert!(!backend.edopro().1, "nothing chosen at first");
    let got = backend.set_edopro(Some(&root.join("Mine"))).unwrap();
    assert_eq!((got.path, got.edopro), (root.join("Mine/deck"), true));
    assert!(backend.edopro().1);
    let got = backend.set_edopro(Some(&root.join("Plain"))).unwrap();
    assert_eq!((got.path, got.edopro), (root.join("Plain"), false), "any folder works");
    backend.set_edopro(None).unwrap();
    backend.set_edopro(None).unwrap();
    assert!(!backend.edopro().1);
    let _ = std::fs::remove_dir_all(&root);
}

/// Banlists (Settings → Singleplayer → Your data, #77) on a stopped server: an EDOPro lflist.conf is kept as one of your
/// own, listed, exported back and deleted.
#[test]
fn a_banlist_is_imported_exported_and_deleted_on_a_stopped_server() {
    let game = std::env::var_os("YO3_GAME_DIR").map(PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    let engine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    if !game.join("yo3.exe").is_file() || !engine.join("vendor/cardinfo.json").is_file() { eprintln!("no game or engine; skipping"); return }
    // SAFETY: nextest runs each test in its own process; nothing else reads the environment here.
    unsafe { std::env::set_var("YO3_ENGINE_DIR", &engine) };
    let root = std::env::temp_dir().join(format!("yo3-banlist-desktop-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    yo3_server::store::initialize(&root.join("data")).unwrap();
    let d = yo3_server::accounts::Directory::open(vec![], &root.join("data/accounts.json")).unwrap();
    let live = yo3_server::settings::Live::open(None, vec![]).unwrap();
    let api = yo3_server::api::Api::new(std::sync::Arc::new(std::sync::Mutex::new(d)), std::sync::Arc::new(live), Some(root.join("data")), game.clone(), "offline");
    api.apply_request(&yo3_server::api::Op::CreateAccount { names: vec!["Kaiba".into()] }, "Desktop", "offline", None, &yo3_server::logins::new_token()).unwrap();
    drop(api);
    let backend = Backend::new(root.join("app")).unwrap();
    // Your player isn't made yet ("Yugi"): your own server's one account keeps it.
    let settings = Settings { game_dir: game.display().to_string(), data_dir: root.join("data").display().to_string(), player_name: "Yugi".into(), ..Settings::default() };
    let file = root.join("lflist.conf");
    std::fs::write(&file, "#[Goat]\n!Goat Format\n55144522 0 --Pot of Greed\n83764718 1 --Monster Reborn\n").unwrap();
    let sentence = backend.import_banlist(&settings, &file).unwrap();
    assert!(sentence.starts_with("Imported \"Goat Format\": 2 cards listed."), "{sentence}");
    assert_eq!(backend.banlists(&settings).unwrap(), ["Goat Format"]);
    let out = root.join("out.conf");
    backend.export_banlist(&settings, "Goat Format", &out).unwrap();
    let written = std::fs::read_to_string(&out).unwrap();
    assert!(written.starts_with("#[Goat Format]\n!Goat Format\n") && written.contains("55144522 0 --") && written.contains(" 1 --Monster Reborn"), "{written}");
    assert!(backend.delete_banlist(&settings, "Goat Format").unwrap().starts_with("Deleted"));
    assert!(backend.banlists(&settings).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(&root);
}
