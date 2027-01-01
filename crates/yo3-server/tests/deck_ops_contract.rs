//! TLS operation 8, a player's EDOPro decks (deck_ops.rs): Desktop's Multiplayer tab lists, imports, exports, renames and deletes the
//! signed-in account's decks on a friend's server, under its session.
use serde_json::json;
use yo3_server::{Config, admin, api::{self, Op}, logins, start};
use yo3_tunnel::Endpoint;

async fn server(test: &str) -> (Endpoint, std::path::PathBuf, yo3_server::Running) {
    logins::use_fast_hashing();
    let dir = std::env::temp_dir().join(format!("yo3-decks-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut cfg = Config::ephemeral(dir);
    cfg.settings.push(("registration".into(), "open".into()));
    let (certificate, data) = (cfg.tls.certificate.clone(), cfg.data_dir.clone().unwrap());
    let running = start(cfg).await.unwrap();
    (Endpoint::new(running.auth.to_string(), "localhost".into(), &certificate).unwrap(), data, running)
}

async fn signed_in(endpoint: &Endpoint) -> yo3_tunnel::Token {
    let pass = "CorrectHorse42";
    endpoint.account(&json!({ "op": "register", "user": "Yugi", "password": pass, "rules": true })).await.unwrap();
    let reply = endpoint.account(&json!({ "op": "login", "user": "Yugi", "password": pass })).await.unwrap();
    let hex = reply["session"].as_str().unwrap();
    std::array::from_fn(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap())
}

#[tokio::test]
async fn a_signed_in_player_imports_lists_and_exports_an_edopro_deck() {
    let engine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    let game = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    if !engine.join("vendor/cardinfo.json").is_file() || !game.join("package/data002.ypk").is_file() {
        return;
    }
    // SAFETY: nextest runs each test in its own process, and the server reads it only once it has started.
    unsafe { std::env::set_var("YO3_ENGINE_DIR", &engine) };
    let (endpoint, data, _running) = server("import").await;
    let session = signed_in(&endpoint).await;
    // A new account's player comes from the game's Select Player; until then there is none to keep decks for.
    assert_eq!(endpoint.decks(&session, &json!({ "op": "decks" })).await.unwrap()["error"], "player");
    let live = admin::running(&data).unwrap();
    tokio::task::spawn_blocking(move || api::call(&live, &Op::AddPlayer { who: "Yugi".into(), name: "Yugi".into() })).await.unwrap().unwrap();
    let listed = endpoint.decks(&session, &json!({ "op": "decks" })).await.unwrap();
    assert_eq!(listed["ok"], true, "{listed}");
    let before = listed["decks"].as_array().map_or(0, Vec::len);
    // Three Blue-Eyes and a Dark Magician by an alternate artwork's passcode, one unknown passcode, two Nibirus
    // (a staple printed after the game, never added) and Linkuriboh (a Link Monster): each left out by name,
    // with why.
    let ydk = "#main\n89631139\n89631139\n89631139\n46986414\n12345678\n27204311\n27204311\n#extra\n41999284\n!side\n";
    let got = endpoint.decks(&session, &json!({ "op": "import", "name": "Dragons", "ydk": ydk })).await.unwrap();
    assert_eq!((got["ok"].as_bool(), got["deck"].as_str(), got["main"].as_u64()), (Some(true), Some("Dragons"), Some(4)), "{got}");
    assert_eq!(got["unknown"], json!([
        { "passcode": 12345678, "part": "main", "copies": 1, "reason": "passcodes no card data here knows" },
        { "passcode": 27204311, "part": "main", "copies": 2, "name": "Nibiru, the Primal Being", "reason": "printed after the game and not added to this server" },
        { "passcode": 41999284, "part": "extra", "copies": 1, "name": "Linkuriboh", "reason": "the game can't show Link Monsters" },
    ]), "{got}");
    // A short sentence for the launcher's notification, the list behind it by reason and part of the deck.
    assert_eq!(got["summary"], "Imported \"Dragons\" for Yugi: 4 + 0 + 0 cards. 4 cards left out. It can't duel yet.", "{got}");
    let details = got["details"].as_str().unwrap_or_default();
    assert!(details.contains("Link Monsters, which the game can't show: 1 card\n  Extra Deck: Linkuriboh") && details.contains("Main Deck: Nibiru, the Primal Being ×2"), "{details}");
    // Cards the player doesn't hold, by their own names (they were looked up by row in a table of Konami ids).
    assert_eq!(got["unowned"], json!([{ "name": "Blue-Eyes White Dragon", "copies": 3 }]), "{got}");
    let listed = endpoint.decks(&session, &json!({ "op": "decks" })).await.unwrap();
    assert_eq!(listed["decks"].as_array().map_or(0, Vec::len), before + 1, "{listed}");
    let out = endpoint.decks(&session, &json!({ "op": "export", "deck": "Dragons" })).await.unwrap();
    let file = out["ydk"].as_str().unwrap_or_default();
    assert_eq!(file.lines().filter(|l| *l == "89631139").count(), 3, "{out}");
    assert!(out["link"].as_str().unwrap_or_default().starts_with("ydke://"));
    // Any file name becomes a name the game can keep. The same long one again: until v0.1.87 the number was cut off with
    // the end of the name, and the search for a free one never ended, holding every account.
    let long = "A deck: with a name \"longer\" than the sixty-four bytes the server keeps of it?";
    let mut names = vec![];
    for _ in 0..3 {
        let got = tokio::time::timeout(std::time::Duration::from_secs(20), endpoint.decks(&session, &json!({ "op": "import", "name": long, "ydk": ydk }))).await.unwrap().unwrap();
        names.push(got["deck"].as_str().unwrap().to_owned());
    }
    assert_eq!(names, ["A deck with a name longer than t", "A deck with a name longer th (2)", "A deck with a name longer th (3)"]);
    let clash = endpoint.decks(&session, &json!({ "op": "import", "name": "DRAGONS", "ydk": ydk })).await.unwrap();
    assert_eq!(clash["deck"], "DRAGONS (2)", "one file with \"Dragons\" on Windows");
    for name in names.iter().map(String::as_str).chain(["DRAGONS (2)"]) {
        assert_eq!(endpoint.decks(&session, &json!({ "op": "delete", "deck": name })).await.unwrap()["ok"], true, "{name}");
    }
    // Three cards can't duel: said, with why. More cards than Edit Deck has places for: refused, and nothing kept.
    let words = |v: &serde_json::Value, k: &str| v[k].as_str().unwrap_or_default().to_owned();
    assert!(words(&clash, "summary").ends_with("It can't duel yet."), "{clash}");
    assert!(words(&clash, "details").starts_with("Why it can't duel yet\n  The Main Deck has 4 cards: it needs 40 to 60."), "{clash}");
    assert_eq!(clash["verdict"], "3 not owned  ·  Main Deck: 4 cards, add 36", "{clash}");
    // A preview says the same of the deck and keeps nothing.
    let count = |v: &serde_json::Value| v["decks"].as_array().map_or(0, Vec::len);
    let kept = count(&endpoint.decks(&session, &json!({ "op": "decks" })).await.unwrap());
    let seen = endpoint.decks(&session, &json!({ "op": "preview", "name": "DRAGONS", "ydk": ydk })).await.unwrap();
    assert_eq!(seen["cards"], json!(["Blue-Eyes White Dragon ×3", "Dark Magician"]), "{seen}");
    for k in ["main", "extra", "side", "unknown", "verdict", "can_duel"] { assert_eq!(seen[k], clash[k], "{k}: {seen}") }
    assert_eq!(count(&endpoint.decks(&session, &json!({ "op": "decks" })).await.unwrap()), kept);
    for (section, n, says) in [("#main", 61, "The deck has 61 cards in its Main Deck, and the game has room for 60."), ("!side", 16, "The deck has 16 cards in its Side Deck, and the game has room for 15.")] {
        let big = format!("#main\n89631139\n{section}\n{}", "89631139\n".repeat(n - usize::from(section == "#main")));
        let got = endpoint.decks(&session, &json!({ "op": "import", "name": "Big", "ydk": big })).await.unwrap();
        assert_eq!((got["ok"].as_bool(), got["message"].as_str()), (Some(false), Some(says)), "{got}");
    }
    // Edit Deck opens the preview's rows, and exports the open deck by its rows, saved or not.
    let out = endpoint.decks(&session, &json!({ "op": "export", "deck": "Not saved", "main": seen["rows"]["main"], "extra": seen["rows"]["extra"], "side": seen["rows"]["side"] })).await.unwrap();
    assert_eq!((out["deck"].as_str(), out["ydk"].as_str().unwrap_or_default().lines().filter(|l| *l == "89631139").count()), (Some("Not saved"), 3), "{out}");
    let none = endpoint.decks(&session, &json!({ "op": "export", "deck": "x", "main": [], "extra": [], "side": [] })).await.unwrap();
    assert_eq!(none["message"], "The deck has no cards.");
    assert_eq!(endpoint.decks(&session, &json!({ "op": "export", "deck": "x", "main": [70000], "extra": [], "side": [] })).await.unwrap()["error"], "bad_request");
    // Rename and delete, the session's own player's decks only.
    let renamed = endpoint.decks(&session, &json!({ "op": "rename", "deck": "Dragons", "name": "Blue-Eyes Chaos MAX Dragon Deck" })).await.unwrap();
    assert_eq!((renamed["ok"].as_bool(), renamed["message"].as_str()), (Some(true), Some("\"Dragons\" is now \"Blue-Eyes Chaos MAX Dragon Deck\".")), "{renamed}");
    let bad = endpoint.decks(&session, &json!({ "op": "rename", "deck": "Blue-Eyes Chaos MAX Dragon Deck", "name": "a?" })).await.unwrap();
    assert_eq!((bad["ok"].as_bool(), bad["error"].as_str(), bad["message"].as_str()), (Some(false), Some("refused"), Some("A deck's name can't hold ?")), "{bad}");
    let gone = endpoint.decks(&session, &json!({ "op": "delete", "deck": "Blue-Eyes Chaos MAX Dragon Deck" })).await.unwrap();
    assert_eq!(gone["ok"], true, "{gone}");
    let listed = endpoint.decks(&session, &json!({ "op": "decks" })).await.unwrap();
    assert_eq!(listed["decks"].as_array().map_or(0, Vec::len), before, "{listed}");
}

#[tokio::test]
async fn a_deck_request_needs_a_live_session() {
    let (endpoint, _, _running) = server("session").await;
    let refused = endpoint.decks(&[7; 32], &json!({ "op": "decks" })).await.unwrap();
    assert_eq!((refused["ok"].as_bool(), refused["error"].as_str()), (Some(false), Some("session")));
    let session = signed_in(&endpoint).await;
    assert_eq!(endpoint.decks(&session, &json!({ "op": "drop-table" })).await.unwrap()["error"], "bad_request");
    endpoint.logout(&session).await.unwrap();
    assert_eq!(endpoint.decks(&session, &json!({ "op": "decks" })).await.unwrap()["error"], "session", "signed out");
}

/// A server with the game's cards and one signed-in player, None without the game or the engine's files.
async fn with_cards(test: &str) -> Option<(Endpoint, yo3_tunnel::Token, yo3_server::Running)> {
    let engine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    let game = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(yo3_data::default_game_dir);
    if !engine.join("vendor/cardinfo.json").is_file() || !game.join("package/data002.ypk").is_file() { return None }
    // SAFETY: nextest runs each test in its own process, and the server reads it only once it has started.
    unsafe { std::env::set_var("YO3_ENGINE_DIR", &engine) };
    let (endpoint, data, running) = server(test).await;
    let session = signed_in(&endpoint).await;
    let live = admin::running(&data).unwrap();
    tokio::task::spawn_blocking(move || api::call(&live, &Op::AddPlayer { who: "Yugi".into(), name: "Yugi".into() })).await.unwrap().unwrap();
    Some((endpoint, session, running))
}

#[tokio::test]
async fn whatever_an_imported_file_holds_the_answer_comes_and_says_what_happened() {
    let Some((endpoint, session, _running)) = with_cards("hostile").await else { return };
    let mut count = endpoint.decks(&session, &json!({ "op": "decks" })).await.unwrap()["decks"].as_array().unwrap().len();
    let junk = |n: u32| (0..n).map(|i| format!("{}\n", 900_000_000 + i)).collect::<String>();
    // The launcher reads files up to 64 KB, a changed one may send four times that.
    let files = [
        ("empty", String::new()), ("binary", "\0\u{1}\u{fffd}\u{202e}PK\u{3}\u{4}".repeat(500)), ("no cards", "#main\n#extra\n!side\n".into()),
        ("a broken link", "ydke://!!!!AAAA!%%%!".into()), ("a long link", format!("ydke://{}!!!", "AAAA".repeat(20_000))), ("a bare link", "ydke://".into()),
        ("numbers too big", "#main\n99999999999999999999\n-1\n89631139x\n4294967296\n".into()), ("no section", "89631139\n".into()),
        ("as much junk as is read", format!("#main\n89631139\n{}", junk(269))), ("one card among junk", format!("#main\n89631139\n{}", junk(6000))), ("only junk", format!("#main\n{}", junk(6000))),
        ("all it can hold", format!("#main\n89631139\n{}", junk(25_000))), ("one line", "8".repeat(200_000)),
    ];
    for (what, ydk) in &files {
        for name in [*what, "../../../etc/passwd", "CON", "$12", "\u{202e}\0\n"] {
            let started = std::time::Instant::now();
            let got = endpoint.decks(&session, &json!({ "op": "import", "name": name, "ydk": ydk })).await;
            let listed = endpoint.decks(&session, &json!({ "op": "decks" })).await.unwrap();
            let now = listed["decks"].as_array().unwrap().len();
            let got = got.unwrap_or_else(|e| panic!("{what}: no answer ({e}), {} deck(s) kept", now - count));
            assert_eq!(now > count, got["ok"] == true, "{what}: what it says is what it did: {}", got["message"]);
            // Past the protocol's own limit, which no launcher sends, there is only the code.
            assert!(got["ok"] == true || got["error"] == "bad_request" || got["message"].as_str().is_some_and(|m| !m.is_empty() && m.len() < 400), "{what}: {}", got["message"]);
            assert!(got["details"].as_str().unwrap_or_default().len() < 64 * 1024, "{what}: the game reads 192 KB with the deck");
            assert!(started.elapsed().as_secs() < 10, "{what}: {:?}", started.elapsed());
            if let Some(deck) = got["deck"].as_str().filter(|_| got["ok"] == true) {
                assert!(yo3_proto::deck_name::problem(deck).is_none(), "{what}: {deck:?}");
                assert_eq!(endpoint.decks(&session, &json!({ "op": "delete", "deck": deck })).await.unwrap()["ok"], true);
            }
            count = endpoint.decks(&session, &json!({ "op": "decks" })).await.unwrap()["decks"].as_array().unwrap().len();
        }
    }
}

/// Several files at once: when the player's fifty are there, the answer says so apart from its words (`full`), and the launcher
/// asks for no more. A file that is no deck says nothing about room.
#[tokio::test]
async fn an_import_past_the_last_place_says_that_none_is_left() {
    let Some((endpoint, session, _running)) = with_cards("full").await else { return };
    let import = |ydk: &'static str| { let (e, s) = (&endpoint, &session); async move { e.decks(s, &json!({ "op": "import", "name": "One", "ydk": ydk })).await.unwrap() } };
    let mut kept = 0;
    let last = loop {
        let got = import("#main\n89631139\n").await;
        if got["ok"] != true { break got }
        kept += 1;
        assert!(kept <= 50, "never full");
    };
    assert_eq!(last["full"], true, "{last}");
    assert!(last["message"].as_str().unwrap().contains("Delete one first"), "{last}");
    assert_eq!(import("no deck").await["full"], false);
}

/// Edit Deck's problem list (`check`): the open deck's rows, saved or not, each card once with what to do about it.
#[tokio::test]
async fn a_deck_is_checked_card_by_card_as_it_is_edited() {
    let Some((endpoint, session, _running)) = with_cards("check").await else { return };
    let data = yo3_data::GameData::load(&std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(yo3_data::default_game_dir)).unwrap();
    let check = async |main: &[u16], side: &[u16]| endpoint.decks(&session, &json!({ "op": "check", "player": "Yugi", "main": main, "extra": [], "side": side })).await.unwrap();
    // The player's own starter deck: nothing wrong.
    let starter = data.starter_deck(yo3_server::front::STARTER_REGULATION).unwrap().clone();
    let fine = check(&starter.main, &starter.side).await;
    assert_eq!((fine["ok"].as_bool(), fine["problems"].as_array().map(Vec::len)), (Some(true), Some(0)), "{fine}");
    assert!(fine["banlist"].as_str().is_some_and(|b| !b.is_empty() && b != "this banlist"), "{fine}");
    // Three Blue-Eyes it doesn't hold, one of them in the Side Deck, and too few cards.
    let dragon = yo3_server::gifts::Gifts::from_game(&data).card("Blue-Eyes White Dragon", None).unwrap().row;
    let got = check(&[dragon, dragon], &[dragon]).await;
    let rows = got["problems"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "{got}");
    assert_eq!((rows[0]["name"].as_str(), rows[0]["short"].as_str(), rows[0]["row"].is_null()), (Some("Main Deck"), Some("2 cards, add 38"), true), "{got}");
    assert_eq!((rows[1]["name"].as_str(), rows[1]["copies"].as_u64(), rows[1]["short"].as_str()), (Some("Blue-Eyes White Dragon"), Some(3), Some("You have none")), "{got}");
    assert_eq!(rows[1]["take"], json!([format!("s{dragon}"), format!("m{dragon}"), format!("m{dragon}")]), "the Side Deck's copy first: {got}");
    assert!(rows[1]["text"].as_str().unwrap().starts_with("Get it from "), "{got}");
    // What isn't a deck is refused, and another account's player isn't looked at.
    for bad in [json!({ "op": "check", "player": "Yugi" }), json!({ "op": "check", "player": "Yugi", "main": [70000], "extra": [], "side": [] }),
        json!({ "op": "check", "player": "Yugi", "main": vec![1; 5000], "extra": [], "side": [] })] {
        assert_eq!(endpoint.decks(&session, &bad).await.unwrap()["error"], "bad_request");
    }
    assert_eq!(endpoint.decks(&session, &json!({ "op": "check", "player": "Kaiba", "main": [], "extra": [], "side": [] })).await.unwrap()["error"], "player");
}
