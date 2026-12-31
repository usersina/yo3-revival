//! Open to LAN (#111): your own Singleplayer server, with your key account, also takes friends' password accounts
//! made with invite codes, and its owner can ban them.
use yo3_server::{Config, admin, api::{self, Op}};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn your_own_server_takes_friends_accounts_beside_yours_and_bans_them() {
    yo3_server::logins::use_fast_hashing();
    let root = std::env::temp_dir().join(format!("yo3-desktop-open-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let backend = yo3_desktop::Backend::new(root.join("app")).unwrap();
    let settings = yo3_desktop::Settings { data_dir: root.join("singleplayer").to_string_lossy().into_owned(), ..Default::default() };
    let data = backend.data_dir(&settings);
    // Your own server's first start makes your key account, as Play does.
    yo3_server::store::initialize(&data).unwrap();
    yo3_server::accounts::Directory::open(vec![], &data.join("accounts.json")).unwrap().add_account(&["Owner".to_string()]).unwrap();
    let mut cfg = Config::ephemeral(root.join("logs"));
    cfg.data_dir = Some(data.clone());
    let running = yo3_server::start(cfg).await.unwrap();
    let call = |op: Op| { let data = data.clone(); async move { tokio::task::spawn_blocking(move || api::call(&admin::running(&data).unwrap(), &op)).await.unwrap() } };
    let code = call(Op::Invite { uses: Some(1), days: Some(7) }).await.unwrap()["code"].as_str().unwrap().to_string();
    let server = yo3_desktop::multiplayer::first_contact(&format!("127.0.0.1:{}", running.auth.port())).await.unwrap();
    yo3_desktop::multiplayer::register(&server, "Joey", "LongPassphrase1", "LongPassphrase1", &code, true).await.unwrap();
    let accounts = call(Op::Accounts).await.unwrap();
    let kinds: Vec<bool> = accounts.as_array().unwrap().iter().map(|a| a["login"].is_string()).collect();
    assert_eq!(kinds, vec![false, true], "your key account and the friend's password account side by side: {accounts}");
    assert!(yo3_desktop::multiplayer::sign_in(&server, "Joey", "LongPassphrase1", false).await.is_ok());
    // Your player renamed in the server's page is still yours: PLAY, your banlists and "friends online" go by your account.
    call(Op::Rename { old: "Owner".into(), new: "Atem".into() }).await.unwrap();
    tokio::task::block_in_place(|| {
        yo3_server::auth::maintain_identity(&data, vec!["localhost".into()]).unwrap();
        assert_eq!(backend.own_players(&settings).unwrap(), ["Atem"]);
        backend.local_connection(&settings, "Owner").expect("saved under the old name");
        backend.local_connection(&settings, "").unwrap();
        let answer = backend.player_banlist(&settings, serde_json::json!({ "op": "banlists" }));
        assert!(!answer.as_ref().is_err_and(|e| e.to_string().contains("No such player")), "{answer:?}");
    });
    // The owner bans in the server's page: the friend's account is refused from now on.
    call(Op::Ban { who: "Joey".into(), reason: "Banned by the host".into(), days: None }).await.unwrap();
    assert!(yo3_desktop::multiplayer::sign_in(&server, "Joey", "LongPassphrase1", false).await.is_err(), "a banned friend can't sign in");
    call(Op::Lift { who: "Joey".into() }).await.unwrap();
    let live = admin::running(&data).unwrap();
    tokio::task::spawn_blocking(move || api::stop(&live)).await.unwrap().unwrap();
    running.wait().await;
    let _ = std::fs::remove_dir_all(&root);
}
