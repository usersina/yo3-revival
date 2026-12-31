//! The admin API (#25): the desktop's and the CLI's operations change the running server itself, never a second copy
//! of its database; each change is audited; and no player connection reaches it.
use yo3_server::{Config, start, admin, logins, api::{self, Op}};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn accounts_can_be_created_and_exported_while_the_tls_server_stays_online() {
    let dir = std::env::temp_dir().join(format!("yo3-manager-contract-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let cfg = Config::ephemeral(dir.clone());
    let certificate = cfg.tls.certificate.clone();
    let data = cfg.data_dir.clone().unwrap();
    let server = start(cfg).await.unwrap();
    let live = admin::running(&data).unwrap();
    let worker = live.clone();
    let (key, accounts) = tokio::task::spawn_blocking(move || {
        api::call(&worker, &Op::CreateAccount { names: vec!["Alice".into()] }).unwrap();
        api::call(&worker, &Op::AddPlayer { who: "Alice".into(), name: "Bob".into() }).unwrap();
        let key = api::call(&worker, &Op::Key { who: "Alice".into() }).unwrap()["key"].as_str().unwrap().to_string();
        let accounts = api::call(&worker, &Op::Accounts).unwrap();
        assert!(api::call(&admin::Live { token: "wrong".into(), ..worker.clone() }, &Op::Accounts).is_err());
        // BP and BOOSTERPASS codes from the Desktop app: a random code, its claims (none yet), removal.
        assert_eq!(api::call(&worker, &Op::GiveBp { who: "Alice".into(), amount: 250 }).unwrap()["bp"], yo3_server::accounts::START_BP + 250);
        let made = api::call(&worker, &Op::AddCode { code: String::new(), bp: 500, uses: Some(3) }).unwrap()["code"].as_str().unwrap().to_string();
        let codes = api::call(&worker, &Op::Codes).unwrap();
        assert_eq!((codes[0]["code"].as_str(), codes[0]["bp"].as_u64(), codes[0]["uses"].as_u64()), (Some(made.as_str()), Some(500), Some(3)));
        assert_eq!(codes[0]["claims"].as_array().map(Vec::len), Some(0));
        assert!(api::call(&worker, &Op::AddCode { code: "short".into(), bp: 1, uses: None }).is_err());
        api::call(&worker, &Op::RemoveCode { code: made }).unwrap();
        assert_eq!(api::call(&worker, &Op::Codes).unwrap().as_array().map(Vec::len), Some(0));
        // Each change has its audit row, newest first, with the values before and after where there are some; reads
        // have none, and a password's hash or a key is never in one.
        let rows = api::call(&worker, &Op::Audit { limit: None }).unwrap()["rows"].clone();
        let ops: Vec<&str> = rows.as_array().unwrap().iter().map(|r| r["op"].as_str().unwrap()).collect();
        assert_eq!(ops, ["remove-code", "add-code", "give-bp", "key", "add-player", "create-account"]);
        assert_eq!((rows[2]["target"].as_str(), rows[2]["before"].as_u64(), rows[2]["after"].as_u64()),
            (Some("Alice"), Some(yo3_server::accounts::START_BP as u64), Some(yo3_server::accounts::START_BP as u64 + 250)));
        assert_eq!((rows[2]["actor"].as_str(), rows[2]["origin"].as_str()), (Some("host"), Some("server")));
        (key, accounts)
    }).await.unwrap();
    assert!(accounts.to_string().contains("Alice") && accounts.to_string().contains("Bob"));
    assert!(!accounts.to_string().contains(&key), "account listings never reveal credentials");
    let endpoint = yo3_tunnel::Endpoint::new(server.auth.to_string(), "localhost".into(), &certificate).unwrap();
    endpoint.login(&key).await.unwrap();
    let fresh = yo3_server::accounts::Directory::open(vec![], &data.join("accounts.json")).unwrap();
    assert!(fresh.has_key(&key), "live mutation committed to SQLite");
    assert_eq!(fresh.entries().find(|(_, k, _)| *k == Some(key.as_str())).unwrap().2.players.len(), 2);
    // Duel logs are served from server.db; only plain .dlog names are looked up.
    yo3_server::store::put_duel_log(&data, "20261112-9-1001.dlog", b"log bytes").unwrap();
    let get = |path: &'static str| { let port = server.http.port(); async move {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let mut s = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        s.write_all(format!("GET {path} HTTP/1.1\r\nHost: x\r\n\r\n").as_bytes()).await.unwrap();
        let mut out = Vec::new(); s.read_to_end(&mut out).await.unwrap(); String::from_utf8_lossy(&out).into_owned()
    } };
    let found = get("/duellogs/20261112-9-1001.dlog").await;
    assert!(found.starts_with("HTTP/1.1 200") && found.ends_with("log bytes"), "{found}");
    assert!(get("/duellogs/..%2Fserver.key").await.starts_with("HTTP/1.1 404"));
    assert!(get("/duellogs/missing.dlog").await.starts_with("HTTP/1.1 404"));
    // The game's links to Konami's old website, sent here by the connection DLL (tools/mod/web-links.h): a page each.
    let leaderboard = get("/web/v3/events/rank_info?country=GB").await;
    assert!(leaderboard.starts_with("HTTP/1.1 200") && leaderboard.to_ascii_lowercase().contains("content-type: text/html"), "{leaderboard}");
    assert!(leaderboard.contains("<title>Leaderboard - ") && leaderboard.contains("<nav>"), "{leaderboard}");
    // The old routes are gone, and the API takes only POST with the token.
    for old in ["/admin?op=codes", "/manager"] { assert!(get(old).await.starts_with("HTTP/1.1 404"), "{old}") }
    assert!(get("/api/admin/v1/status").await.starts_with("HTTP/1.1 403"), "no token");
    // A player's launcher can't reach it through its TLS HTTP role, even with this PC's token.
    let session = endpoint.login(&key).await.unwrap();
    let ticket = endpoint.ticket(&session, yo3_tunnel::Role::Http).await.unwrap();
    let mut tunnel = endpoint.connect(&ticket, yo3_tunnel::Role::Http, 0).await.unwrap();
    {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let body = r#"{"op":"status"}"#;
        tunnel.write_all(format!("POST /api/admin/v1/status HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {}\r\nContent-Length: {}\r\n\r\n{body}", live.token, body.len()).as_bytes()).await.unwrap();
        let mut out = Vec::new(); let _ = tunnel.read_to_end(&mut out).await;
        assert!(String::from_utf8_lossy(&out).starts_with("HTTP/1.1 403"), "{}", String::from_utf8_lossy(&out));
    }
    tokio::task::spawn_blocking(move || api::stop(&live)).await.unwrap().unwrap();
    tokio::time::timeout(std::time::Duration::from_secs(3), server.wait()).await.unwrap();
}

/// Giving cards, an alternate artwork or a deck recipe (#19): stored in the player (CARD_Prop rows in its collection, the
/// recipe's item among its items), audited with the count before and after, an admin's only.
#[test]
fn unlock_cards_tops_every_artwork_up_to_three_for_every_player_once() {
    // Desktop's Unlock all cards (Settings → Singleplayer → Your data): every artwork of every catalogue card, topped up
    // to three copies beyond the starting cards, for every player of every account; a letter to each; a second time
    // adds nothing. A named player gets them alone; a moderator can't.
    use yo3_server::gifts::{Card, Gifts};
    let settings = std::sync::Arc::new(yo3_server::settings::Live::open(None, vec![]).unwrap());
    let mut d = yo3_server::accounts::Directory::new(vec![]);
    d.add_account(&["Yugi".into(), "Joey".into()]).unwrap();
    d.add_account(&["Kaiba".into()]).unwrap();
    let accounts = std::sync::Arc::new(std::sync::Mutex::new(d));
    let card = |row, cid, art, name: &str| Card { row, cid, art, name: name.into(), description: String::new() };
    let gifts = Gifts { cards: vec![card(816, 4007, 1, "Blue-Eyes White Dragon"), card(817, 4007, 2, "Blue-Eyes White Dragon"), card(1199, 5017, 1, "Command Knight")], recipes: vec![] };
    let a = api::Api::new(accounts.clone(), settings, None, std::path::PathBuf::new(), "server").with_gifts(gifts);
    let cards = |name: &str| { let d = accounts.lock().unwrap(); d.player(d.player_id_named(name).unwrap()).unwrap().cards.clone() };
    // Yugi has one extra Blue-Eyes and five Command Knights already: the Blue-Eyes is topped up, the Knights kept.
    a.apply(&Op::GiveCards { player: "Yugi".into(), card: "4007".into(), art: Some(1), count: Some(1) }, "host").unwrap();
    a.apply(&Op::GiveCards { player: "Yugi".into(), card: "5017".into(), art: None, count: Some(5) }, "host").unwrap();
    let one = a.apply(&Op::UnlockCards { player: Some("Joey".into()) }, "host").unwrap();
    assert_eq!((one["players"].as_u64(), one["added"].as_u64()), (Some(1), Some(9)));
    assert!(cards("Kaiba").is_empty(), "a named player gets them alone");
    let all = a.apply(&Op::UnlockCards { player: None }, "host").unwrap();
    assert_eq!((all["players"].as_u64(), all["added"].as_u64()), (Some(2), Some(2 + 3 + 9)), "Yugi's two Blue-Eyes and art 2, Kaiba's nine; Joey had them");
    assert_eq!(cards("Yugi").into_iter().collect::<Vec<_>>(), [(816, 3), (817, 3), (1199, 5)]);
    for name in ["Joey", "Kaiba"] { assert_eq!(cards(name).into_iter().collect::<Vec<_>>(), [(816, 3), (817, 3), (1199, 3)], "{name}") }
    assert_eq!(a.apply(&Op::UnlockCards { player: None }, "host").unwrap()["message"], "Every card was already unlocked.");
    assert!(a.apply(&Op::UnlockCards { player: Some("Nobody".into()) }, "host").is_err());
    assert!(!Op::UnlockCards { player: None }.for_moderators());
    let rows = a.audit(10).unwrap();
    assert_eq!((rows[0].op.as_str(), rows[0].target.as_str()), ("unlock-cards", "every player"));
}

#[test]
fn unlock_cards_for_every_player_happens_once_and_then_only_for_new_cards() {
    // Desktop's Unlock all cards, once: the server keeps which cards it unlocked (in the accounts' document), a player
    // made later starts with them, a second unlock gives nothing, and after an update adds a card only that one. `collection`
    // says what Desktop shows: the player's cards (starting cards included) out of all, and how many an unlock would give.
    use yo3_server::gifts::{Card, Gifts};
    let dir = std::env::temp_dir().join(format!("yo3-unlock-once-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    yo3_server::store::initialize(&dir).unwrap();
    let open = || yo3_server::accounts::Directory::open(vec![], &dir.join("accounts.json")).unwrap();
    let mut d = open();
    d.add_account(&["Yugi".into()]).unwrap();
    let accounts = std::sync::Arc::new(std::sync::Mutex::new(d));
    let settings = std::sync::Arc::new(yo3_server::settings::Live::open(None, vec![]).unwrap());
    let card = |row, cid, art, name: &str| Card { row, cid, art, name: name.into(), description: String::new() };
    let three = vec![card(816, 4007, 1, "Blue-Eyes White Dragon"), card(817, 4007, 2, "Blue-Eyes White Dragon"), card(1199, 5017, 1, "Command Knight")];
    let api_with = |cards: Vec<Card>| api::Api::new(accounts.clone(), settings.clone(), Some(dir.clone()), std::path::PathBuf::new(), "server")
        .with_gifts(Gifts { cards, recipes: vec![] });
    let a = api_with(three.clone());
    let seen = |a: &api::Api| { let v = a.apply(&Op::Collection { player: None }, "host").unwrap(); (v["owned"].as_u64(), v["total"].as_u64(), v["new"].as_u64()) };
    assert_eq!(seen(&a), (Some(0), Some(3), Some(3)), "nothing held (no game data: no starting cards), everything to unlock");
    a.apply(&Op::GiveCards { player: "Yugi".into(), card: "5017".into(), art: None, count: Some(1) }, "host").unwrap();
    assert_eq!(seen(&a), (Some(1), Some(3), Some(3)), "a card given counts");
    assert_eq!(a.apply(&Op::UnlockCards { player: None }, "host").unwrap()["added"], 8);
    assert_eq!(seen(&a), (Some(3), Some(3), Some(0)));
    assert_eq!(open().unlocked_cards(), [816, 817, 1199], "kept with the accounts");
    assert_eq!(a.apply(&Op::UnlockCards { player: None }, "host").unwrap()["message"], "Every card was already unlocked.");
    // A player made after the unlock starts with every unlocked card.
    let user = accounts.lock().unwrap().entries().next().map(|(_, _, acc)| acc.user_id).unwrap();
    accounts.lock().unwrap().create_player(user, 1, "Joey").unwrap();
    let cards = |name: &str| { let d = accounts.lock().unwrap(); d.player(d.player_id_named(name).unwrap()).unwrap().cards.clone() };
    assert_eq!(cards("Joey").into_iter().collect::<Vec<_>>(), [(816, 3), (817, 3), (1199, 3)]);
    // An update adds a card: only it is new, and the next unlock gives only it.
    let mut four = three.clone();
    four.push(card(5217, 5183, 1, "Necro Wall"));
    let b = api_with(four);
    assert_eq!(seen(&b), (Some(3), Some(4), Some(1)));
    let more = b.apply(&Op::UnlockCards { player: None }, "host").unwrap();
    assert_eq!((more["players"].as_u64(), more["added"].as_u64()), (Some(2), Some(6)), "three Necro Walls for each of the two players");
    assert_eq!(seen(&b), (Some(4), Some(4), Some(0)));
    assert!(!Op::Collection { player: None }.changes());
    let _ = std::fs::remove_dir_all(&dir);
}

/// The dashboard's Unlock all cards (#141): the counts it shows, and a retry of the same request gives nothing twice.
#[test]
fn the_dashboard_unlock_counts_players_and_a_retry_repeats_its_answer() {
    use yo3_server::gifts::{Card, Gifts};
    let settings = std::sync::Arc::new(yo3_server::settings::Live::open(None, vec![]).unwrap());
    let mut d = yo3_server::accounts::Directory::new(vec![]);
    d.add_account(&["Yugi".into(), "Joey".into()]).unwrap();
    let card = |row, cid, name: &str| Card { row, cid, art: 1, name: name.into(), description: String::new() };
    let a = api::Api::new(std::sync::Arc::new(std::sync::Mutex::new(d)), settings, None, std::path::PathBuf::new(), "server")
        .with_gifts(Gifts { cards: vec![card(816, 4007, "Blue-Eyes White Dragon"), card(1199, 5017, "Command Knight")], recipes: vec![] });
    let owner = api::Actor::Owner { user_id: 0 };
    let before = a.card_unlock(owner).unwrap();
    assert_eq!((before.cards, before.new, before.unlocked, before.players), (2, 2, false, 2));
    let id = "dashboard-unlock-0001";
    let done = a.unlock_all_cards(id, owner, "dashboard").unwrap();
    assert_eq!((done.request_id.as_str(), done.players, done.added), (id, 2, 12));
    let again = a.unlock_all_cards(id, owner, "dashboard").unwrap();
    assert_eq!((again.players, again.added), (2, 12), "the retry repeats the answer");
    assert_eq!(a.unlock_all_cards("dashboard-unlock-0002", owner, "dashboard").unwrap().added, 0);
    let after = a.card_unlock(owner).unwrap();
    assert_eq!((after.cards, after.new, after.unlocked), (2, 0, true));
    assert_eq!(a.audit(10).unwrap().iter().filter(|r| r.op == "unlock-cards" && r.actor == "Owner").count(), 2);
}

#[test]
fn card_tags_lists_a_players_tagged_cards_they_still_own() {
    // The tags a player set in the chat (`card_tags.rs`), read by the host: only cards the player owns, by name.
    use yo3_server::gifts::{Card, Gifts};
    let dir = std::env::temp_dir().join(format!("yo3-card-tags-op-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    yo3_server::store::initialize(&dir).unwrap();
    let mut d = yo3_server::accounts::Directory::open(vec![], &dir.join("accounts.json")).unwrap();
    d.add_account(&["Yugi".into()]).unwrap();
    let id = d.player_id_named("Yugi").unwrap();
    let accounts = std::sync::Arc::new(std::sync::Mutex::new(d));
    let settings = std::sync::Arc::new(yo3_server::settings::Live::open(None, vec![]).unwrap());
    let card = |row, cid, name: &str| Card { row, cid, art: 1, name: name.into(), description: String::new() };
    let a = api::Api::new(accounts.clone(), settings, Some(dir.clone()), std::path::PathBuf::new(), "server")
        .with_gifts(Gifts { cards: vec![card(816, 4007, "Blue-Eyes White Dragon"), card(1199, 5017, "Command Knight")], recipes: vec![] });
    assert_eq!(a.apply(&Op::CardTags { player: None }, "host").unwrap()["message"], "Yugi has no tagged cards.");
    a.apply(&Op::GiveCards { player: "Yugi".into(), card: "4007".into(), art: None, count: Some(1) }, "host").unwrap();
    yo3_server::card_tags::CardTags::at(&dir).write(id, &[(816, 32 | 16), (1199, 1)].into()).unwrap();
    let v = a.apply(&Op::CardTags { player: Some("Yugi".into()) }, "host").unwrap();
    assert_eq!(v["message"], "Blue-Eyes White Dragon: Destiny, Ace", "Command Knight isn't owned: its tag isn't shown");
    assert_eq!(v["cards"][0]["tags"], serde_json::json!(["Destiny", "Ace"]));
    assert!(!Op::CardTags { player: None }.changes());
    yo3_server::store::close(&dir);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn tag_card_tags_a_players_owned_card_as_the_chat_does_and_ace_moves() {
    // The host's `tag-card` (api/tags.rs), on the data folder: every owned artwork, Ace on a monster only and one card,
    // `off` takes a tag off, the retry of a request ID answers from its receipt.
    use yo3_server::gifts::{Card, Gifts};
    let dir = std::env::temp_dir().join(format!("yo3-tag-card-op-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    yo3_server::store::initialize(&dir).unwrap();
    let mut d = yo3_server::accounts::Directory::open(vec![], &dir.join("accounts.json")).unwrap();
    d.add_account(&["Yugi".into()]).unwrap();
    let id = d.player_id_named("Yugi").unwrap();
    let accounts = std::sync::Arc::new(std::sync::Mutex::new(d));
    let settings = std::sync::Arc::new(yo3_server::settings::Live::open(None, vec![]).unwrap());
    let card = |row, cid, art, name: &str| Card { row, cid, art, name: name.into(), description: String::new() };
    let mut world = yo3_server::front::World::new(vec![]);
    world.card_kinds.extend([(4007, 0), (4041, 0), (4844, 13)]);
    let mut a = api::Api::new(accounts.clone(), settings, Some(dir.clone()), std::path::PathBuf::new(), "server").with_gifts(Gifts { cards: vec![
        card(816, 4007, 1, "Blue-Eyes White Dragon"), card(817, 4007, 2, "Blue-Eyes White Dragon"),
        card(900, 4041, 1, "Dark Magician"), card(950, 4844, 1, "Pot of Greed"), card(960, 5017, 1, "Command Knight"),
    ], recipes: vec![] });
    a.world = Some(std::sync::Arc::new(world));
    for (cid, art) in [("4007", 1), ("4007", 2), ("4041", 1), ("4844", 1)] {
        a.apply(&Op::GiveCards { player: "Yugi".into(), card: cid.into(), art: Some(art), count: Some(1) }, "host").unwrap();
    }
    let tag = |card: &str, tag: &str, off: bool| Op::TagCard { player: Some("Yugi".into()), card: card.into(), tag: tag.into(), off };
    let v = a.apply(&tag("blue-eyes white dragon", "ace", false), "host").unwrap();
    assert_eq!(v["message"], "Blue-Eyes White Dragon now has Ace.", "{v}");
    let kept = yo3_server::card_tags::CardTags::at(&dir).of(id).unwrap();
    assert_eq!((kept.get(&816), kept.get(&817)), (Some(&32), Some(&32)), "every artwork the player owns");
    let v = a.apply(&tag("Dark Magician", "ace", false), "host").unwrap();
    assert_eq!(v["message"], "Dark Magician now has Ace. Ace moved from Blue-Eyes White Dragon: a player has one.", "{v}");
    a.apply(&tag("dark magician", "destiny", false), "host").unwrap();
    a.apply(&tag("4844", "trump", false), "host").unwrap();
    let e = a.apply(&tag("Pot of Greed", "ace", false), "host").unwrap_err();
    assert!(e.contains("Ace is a monster, and Pot of Greed isn't one"), "{e}");
    let e = a.apply(&tag("Command Knight", "destiny", false), "host").unwrap_err();
    assert!(e.contains("Yugi doesn't own Command Knight"), "{e}");
    let e = a.apply(&tag("Pot", "joker", false), "host").unwrap_err();
    assert!(e.contains("isn't a tag"), "{e}");
    let v = a.apply(&tag("dark magician", "ace", true), "host").unwrap();
    assert_eq!(v["message"], "Dark Magician now has Destiny.", "{v}");
    let listed = a.apply(&Op::CardTags { player: Some("Yugi".into()) }, "host").unwrap();
    assert_eq!(listed["message"], "Dark Magician: Destiny\nPot of Greed: Trump", "{listed}");
    assert!(tag("x", "a", false).changes());
    yo3_server::store::close(&dir);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_admin_gives_cards_artworks_and_recipes_and_a_moderator_cannot() {
    use yo3_server::gifts::{Card, Gifts, Recipe};
    let settings = std::sync::Arc::new(yo3_server::settings::Live::open(None, vec![]).unwrap());
    let mut d = yo3_server::accounts::Directory::new(vec![]);
    d.add_account(&["Yugi".into()]).unwrap();
    d.register(logins::Login::new("Pegasus", "HASH".into(), "RECOVERY".into()), None, logins::Registration::Open).unwrap();
    d.set_role("Pegasus", logins::Role::Admin).unwrap();
    let accounts = std::sync::Arc::new(std::sync::Mutex::new(d));
    let card = |row, cid, art, name: &str| Card { row, cid, art, name: name.into(), description: String::new() };
    let gifts = Gifts {
        cards: vec![card(816, 4007, 1, "Blue-Eyes White Dragon"), card(817, 4007, 2, "Blue-Eyes White Dragon")],
        recipes: vec![Recipe { id: 7, title: "E-HERO EVOLUTION DECK".into(), item: 769, cards: vec![816, 816, 816] }],
    };
    let a = api::Api::new(accounts.clone(), settings, None, std::path::PathBuf::new(), "server").with_gifts(gifts);
    let player = |f: &dyn Fn(&yo3_server::front::Player)| {
        let d = accounts.lock().unwrap();
        f(d.player(d.player_id_named("Yugi").unwrap()).unwrap())
    };
    let give = |card: &str, art, count| Op::GiveCards { player: "Yugi".into(), card: card.into(), art, count };
    let admin = Some(logins::Role::Admin);
    assert_eq!(a.apply_as(&give("blue-eyes white dragon", Some(2), Some(3)), "Pegasus", "panel", admin).unwrap()["count"], 3);
    assert_eq!(a.apply(&give("4007", Some(2), None), "host").unwrap()["count"], 4, "by Konami id, one copy");
    player(&|p| assert_eq!(p.cards.get(&817), Some(&4), "art 2's row"));
    for wrong in [give("Blue-Eyes White Dragon", Some(5), None), give("Nobody", None, None), give("4007", None, Some(0)), give("4007", None, Some(256)),
        Op::GiveCards { player: "Nobody".into(), card: "4007".into(), art: None, count: None }] {
        assert!(a.apply(&wrong, "host").is_err(), "{wrong:?}");
    }
    let recipe = |cards| Op::GiveRecipe { player: "Yugi".into(), deck: "e-hero evolution deck".into(), cards };
    a.apply(&recipe(false), "host").unwrap();
    player(&|p| assert!(p.items.contains(&769) && !p.cards.contains_key(&816), "the recipe alone"));
    assert!(a.apply(&recipe(false), "host").unwrap_err().contains("already has"));
    a.apply(&recipe(true), "host").unwrap();
    player(&|p| assert_eq!(p.cards.get(&816), Some(&3), "with its cards"));
    assert!(a.apply(&Op::Recipes, "host").unwrap()["message"].as_str().unwrap().contains("E-HERO EVOLUTION DECK"));
    // A moderator can't give anything, not even to their own players.
    let moderator = Some(logins::Role::Moderator);
    for op in [give("4007", None, None), recipe(true)] {
        assert!(!op.for_moderators());
        assert!(a.apply_as(&op, "Yugi", "panel", moderator).unwrap_err().starts_with("only an admin"), "{op:?}");
    }
    // Audited: who, what, and the count before and after.
    let rows = a.audit(10).unwrap();
    let ops: Vec<&str> = rows.iter().map(|r| r.op.as_str()).collect();
    assert_eq!(ops, ["give-recipe", "give-recipe", "give-cards", "give-cards"], "refusals and reads write no row");
    assert_eq!((rows[3].actor.as_str(), rows[3].target.as_str(), rows[3].before.clone(), rows[3].after.clone()),
        ("Pegasus", "Yugi", Some(serde_json::json!({ "card": "Blue-Eyes White Dragon", "art": 2, "count": 0 })),
            Some(serde_json::json!({ "card": "Blue-Eyes White Dragon", "art": 2, "count": 3 }))));
    assert_eq!(rows[3].detail.as_ref().unwrap()["card"], "blue-eyes white dragon");
}

#[test]
fn an_edopro_deck_is_imported_for_a_player_and_exported_back() {
    // Desktop's Import and Export on your own server: a .ydk file's passcodes become the game's rows (an artwork the
    // player holds first), the deck is kept with the player's decks under a free name, unknown passcodes are left out and
    // cards not held are named; export writes the deck back as a .ydk file and a ydke:// link.
    use yo3_server::gifts::{Card, Gifts};
    let engine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine");
    if !engine.join("vendor/cardinfo.json").is_file() {
        return;
    }
    // SAFETY: nextest runs each test in its own process; nothing else reads the environment here.
    unsafe { std::env::set_var("YO3_ENGINE_DIR", &engine) };
    let dir = std::env::temp_dir().join(format!("yo3-ydk-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    yo3_server::store::initialize(&dir).unwrap();
    let mut d = yo3_server::accounts::Directory::open(vec![], &dir.join("accounts.json")).unwrap();
    d.add_account(&["Yugi".into()]).unwrap();
    let accounts = std::sync::Arc::new(std::sync::Mutex::new(d));
    let settings = std::sync::Arc::new(yo3_server::settings::Live::open(None, vec![]).unwrap());
    let card = |row, cid, art, name: &str| Card { row, cid, art, name: name.into(), description: String::new() };
    let cards = vec![card(816, 4007, 1, "Blue-Eyes White Dragon"), card(817, 4007, 2, "Blue-Eyes White Dragon"), card(1199, 5017, 1, "Command Knight")];
    let a = api::Api::new(accounts.clone(), settings, Some(dir.clone()), std::path::PathBuf::new(), "server").with_gifts(Gifts { cards, recipes: vec![] });
    // Yugi holds the second Blue-Eyes artwork: the import picks it.
    a.apply(&Op::GiveCards { player: "Yugi".into(), card: "4007".into(), art: Some(2), count: Some(1) }, "host").unwrap();
    // Blue-Eyes by an alternate artwork's passcode, Command Knight, and a passcode no card has.
    let ydk = "#created by Player\n#main\n89631139\n89631140\n89631139\n10375182\n12345678\n#extra\n!side\n10375182\n";
    let got = a.apply(&Op::ImportDeck { player: None, name: "Dragons".into(), ydk: ydk.into() }, "host").unwrap();
    assert_eq!((got["deck"].as_str(), got["main"].as_u64(), got["side"].as_u64()), (Some("Dragons"), Some(4), Some(1)), "{got}");
    assert_eq!(got["unknown"], serde_json::json!([{ "passcode": 12345678, "part": "main", "copies": 1, "reason": "passcodes no card data here knows" }]));
    assert_eq!(got["unowned"], serde_json::json!([{ "name": "Blue-Eyes White Dragon", "copies": 2 }, { "name": "Command Knight", "copies": 2 }]), "{got}");
    let kept = { let d = accounts.lock().unwrap(); d.player(d.player_id_named("Yugi").unwrap()).unwrap().uploaded.clone() };
    assert_eq!(kept.len(), 1);
    assert_eq!((kept[0].main.clone(), kept[0].side.clone()), (vec![817, 817, 817, 1199], vec![1199]));
    // The same name again: a free one.
    let again = a.apply(&Op::ImportDeck { player: Some("Yugi".into()), name: "Dragons".into(), ydk: ydk.into() }, "host").unwrap();
    assert_eq!(again["deck"], "Dragons (2)");
    let listed = a.apply(&Op::Decks { player: None }, "host").unwrap();
    assert_eq!(listed["decks"].as_array().map(Vec::len), Some(2), "{listed}");
    // Export: the card's passcode (its first artwork's), as EDOPro reads it, and the same deck from the link.
    let out = a.apply(&Op::ExportDeck { player: None, deck: "Dragons".into() }, "host").unwrap();
    let file = out["ydk"].as_str().unwrap();
    assert_eq!(file, "#created by yo3-revival\n#main\n89631139\n89631139\n89631139\n10375182\n#extra\n!side\n10375182\n");
    let back = a.apply(&Op::ImportDeck { player: None, name: "Linked".into(), ydk: out["link"].as_str().unwrap().into() }, "host").unwrap();
    assert_eq!((back["main"].as_u64(), back["side"].as_u64()), (Some(4), Some(1)), "{back}");
    // Imports go up to the fifty decks the server keeps (front::MAX_KEPT_DECKS), then are refused rather than dropping
    // the oldest: through v0.1.60 they stopped at ten while Edit Deck's saves went on to fifty.
    for i in 4..=yo3_server::front::MAX_KEPT_DECKS {
        a.apply(&Op::ImportDeck { player: None, name: format!("More {i}"), ydk: ydk.into() }, "host").unwrap_or_else(|e| panic!("deck {i}: {e}"));
    }
    let full = a.apply(&Op::ImportDeck { player: None, name: "One too many".into(), ydk: ydk.into() }, "host").unwrap_err();
    assert!(full.contains("There are 50 decks already"), "{full}");
    // A deck of nothing the server has, and a deck name that isn't there, are refused.
    assert!(a.apply(&Op::ImportDeck { player: None, name: "x".into(), ydk: "#main\n12345678\n".into() }, "host").is_err());
    assert!(a.apply(&Op::ExportDeck { player: None, deck: "Nope".into() }, "host").is_err());
    assert!(Op::ImportDeck { player: None, name: String::new(), ydk: String::new() }.changes() && !Op::ExportDeck { player: None, deck: String::new() }.changes());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_players_deck_is_renamed_and_deleted_on_your_own_server() {
    // Desktop's rename (the pencil) and delete (the bin) on your own server's EDOPro decks: audited, and the old names
    // noted so every PC's launcher removes those files before the game starts.
    let dir = std::env::temp_dir().join(format!("yo3-deck-rename-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    yo3_server::store::initialize(&dir).unwrap();
    let mut d = yo3_server::accounts::Directory::open(vec![], &dir.join("accounts.json")).unwrap();
    d.add_account(&["Yugi".into()]).unwrap();
    let id = d.player_id_named("Yugi").unwrap();
    let deck = |name: &str| yo3_server::front::Deck { id: 0, name: name.into(), main: vec![816; 40], extra: vec![], side: vec![], protector: 0 };
    d.update_player(id, |p| p.uploaded = vec![deck("Dragons"), deck("Spells")]).unwrap();
    let accounts = std::sync::Arc::new(std::sync::Mutex::new(d));
    let settings = std::sync::Arc::new(yo3_server::settings::Live::open(None, vec![]).unwrap());
    let a = api::Api::new(accounts.clone(), settings, Some(dir.clone()), std::path::PathBuf::new(), "server");
    let renamed = a.apply(&Op::RenameDeck { player: None, deck: "Dragons".into(), name: "Blue-Eyes Chaos MAX Dragon Deck".into() }, "host").unwrap();
    assert_eq!(renamed["message"], "\"Dragons\" is now \"Blue-Eyes Chaos MAX Dragon Deck\".", "{renamed}");
    let taken = a.apply(&Op::RenameDeck { player: None, deck: "Spells".into(), name: "blue-eyes chaos max dragon deck".into() }, "host").unwrap_err();
    assert!(taken.contains("already a deck named"), "{taken}");
    assert!(a.apply(&Op::RenameDeck { player: None, deck: "Spells".into(), name: "a:b".into() }, "host").unwrap_err().contains("can't hold :"));
    a.apply(&Op::DeleteDeck { player: Some("Yugi".into()), deck: "Spells".into() }, "host").unwrap();
    assert!(a.apply(&Op::DeleteDeck { player: None, deck: "Spells".into() }, "host").unwrap_err().contains("no deck named"));
    let listed = a.apply(&Op::Decks { player: None }, "host").unwrap();
    assert_eq!(listed["decks"], serde_json::json!([{ "name": "Blue-Eyes Chaos MAX Dragon Deck", "main": 40, "extra": 0, "side": 0 }]));
    let p = { let d = accounts.lock().unwrap(); d.player(id).unwrap().clone() };
    assert_eq!(p.removed_decks, ["Dragons", "Spells"]);
    // Kept across a restart, and both changes in the audit log.
    let reopened = yo3_server::accounts::Directory::open(vec![], &dir.join("accounts.json")).unwrap();
    assert_eq!(reopened.player(id).unwrap().removed_decks, ["Dragons", "Spells"]);
    let ops: Vec<String> = yo3_server::store::audit_rows(&dir, 10).unwrap().into_iter().map(|r| r.op).collect();
    assert!(ops.contains(&"rename-deck".to_owned()) && ops.contains(&"delete-deck".to_owned()), "{ops:?}");
    assert!(Op::RenameDeck { player: None, deck: String::new(), name: String::new() }.changes() && Op::DeleteDeck { player: None, deck: String::new() }.changes());
    let _ = std::fs::remove_dir_all(&dir);
}
