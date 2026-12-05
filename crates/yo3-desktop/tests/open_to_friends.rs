//! Open to friends (#111): your own Singleplayer server, with your key account, also takes friends' password accounts
//! made with invite codes, and its owner kicks and bans them from Desktop (`Backend::moderate`).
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
    // The owner's Ban (from the Open to friends panel): the friend's account is refused from now on.
    let b = backend.clone();
    let s = settings.clone();
    let said = tokio::task::spawn_blocking(move || b.moderate(&s, "Joey", true)).await.unwrap().unwrap();
    assert!(said.contains("banned"), "{said}");
    assert!(yo3_desktop::multiplayer::sign_in(&server, "Joey", "LongPassphrase1", false).await.is_err(), "a banned friend can't sign in");
    let b = backend.clone();
    let s = settings.clone();
    assert!(tokio::task::spawn_blocking(move || b.moderate(&s, "Nobody", false)).await.unwrap().is_err(), "an unknown player says so");
    // A key account (yours, or Play as…) can't be banned: the sentence says so in players' words.
    let b = backend.clone();
    let s = settings.clone();
    let refused = tokio::task::spawn_blocking(move || b.moderate(&s, "Owner", true)).await.unwrap().unwrap_err().to_string();
    assert!(refused.contains("Kick them instead"), "{refused}");
    call(Op::Lift { who: "Joey".into() }).await.unwrap();
    let live = admin::running(&data).unwrap();
    tokio::task::spawn_blocking(move || api::stop(&live)).await.unwrap().unwrap();
    running.wait().await;
    let _ = std::fs::remove_dir_all(&root);
}
