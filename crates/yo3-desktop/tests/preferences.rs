use yo3_desktop::{Settings, LauncherDb, preferences::Section};
fn root() -> std::path::PathBuf { std::env::temp_dir().join(format!("yo3-preferences-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos())) }
#[test]
fn saving_one_section_cannot_apply_unrelated_drafts_or_change_the_play_identity() {
    let saved=Settings{game_dir:"saved game".into(),host_address:"saved.example".into(),local_account:"MyPlayer".into(),..Default::default()};
    let draft=Settings{game_dir:"new game".into(),host_address:"unfinished.example".into(),local_account:"SomeoneElse".into(),listen_port:0,..saved.clone()};
    let game=Section::Game.merge(&saved,&draft);
    assert_eq!(game.game_dir,"new game"); assert_eq!(game.host_address,saved.host_address); assert_eq!(game.listen_port,7443); assert_eq!(game.local_account,"MyPlayer");
}
#[test]
fn local_and_listening_addresses_are_never_offered_as_addresses_to_share() {
    for address in ["localhost", "LOCALHOST:7443", "127.0.0.1", "127.1.2.3", "0.0.0.0", "::1", "[::]:7443", "255.255.255.255"] {
        let s=Settings{host_address:address.into(),..Default::default()}; assert!(yo3_desktop::network::share_address(&s).unwrap().is_none(),"{address}");
    }
    let s=Settings{host_address:"192.168.1.50".into(),listen_port:17443,..Default::default()};
    assert_eq!(yo3_desktop::network::share_address(&s).unwrap().unwrap().0,"192.168.1.50:17443");
}

#[test]
fn normal_mode_is_the_default_and_switching_modes_preserves_saved_setup() {
    let root=root(); let db=LauncherDb::open(&root).unwrap();
    assert!(!db.settings().unwrap().advanced_mode);
    let mut saved=Settings{game_dir:"my game".into(),local_account:"Mine".into(),..Default::default()};
    saved.server_options.insert("duel-check".into(),"true".into()); db.save_settings(&saved).unwrap();
    db.save_mode(true).unwrap(); let advanced=db.settings().unwrap();
    assert!(advanced.advanced_mode); assert_eq!(advanced.game_dir,saved.game_dir); assert_eq!(advanced.server_options,saved.server_options);
    db.save_mode(false).unwrap(); assert_eq!(db.settings().unwrap(),saved);
    drop(db); std::fs::remove_dir_all(root).unwrap();
}
