//! Contract of the front server, as established by reverse-engineering the client.
//! Each assertion names the client code that depends on it; most of these were crashes.
use std::sync::{Arc, Mutex};

use yo3_proto::{Message, Packet, Value};
use yo3_server::front::{Account, FrontSession, Hub, World};

fn world() -> Arc<World> {
    Arc::new(World::new((1..=20).collect()))
}

fn req(id: u32) -> Packet {
    Packet::Message(Message::reply(id))
}

fn req_with(id: u32, name: &str, value: u32) -> Packet {
    Packet::Message(Message::reply(id).with(name, Value::U32(value)))
}

fn one(replies: Vec<Message>) -> Message {
    assert_eq!(replies.len(), 1, "expected exactly one reply, got {replies:?}");
    replies.into_iter().next().unwrap()
}

/// The login's replies: 0x2201, then the 0x23F0 push that fills premium_expire, then the player's own banlist for the
/// connection DLL (REVIVAL_BANLIST 0x7A15, #77), after them so no game reads it as the login's answer.
fn login(replies: Vec<Message>) -> Message {
    assert_eq!(replies.iter().map(Message::request).collect::<Vec<_>>(), [Some(0x2201), Some(0x23F0), Some(0x7A15)], "{replies:?}");
    replies.into_iter().next().unwrap()
}

fn fresh() -> FrontSession {
    fresh_in(world())
}

fn fresh_in(world: Arc<World>) -> FrontSession {
    let (outbox, _) = tokio::sync::mpsc::unbounded_channel();
    let mut s = FrontSession::new(Account::test(), world, Arc::new(Mutex::new(Hub::default())), outbox);
    assert_eq!(one(s.handle(&Packet::Version("2010.03.23 skelton".into()))).request(), Some(0x219F));
    s
}

fn in_world() -> FrontSession {
    let mut s = fresh();
    s.handle(&req(0x1F47));
    s.handle(&req(0x1F48));
    s.handle(&req(0x1F49));
    s.handle(&req_with(0x1F4C, "player_id", 1001));
    s.handle(&req_with(0x1FA4, "player_id", 1001));
    s
}

#[test]
fn first_packet_gets_version_valid() {
    fresh();
}

#[test]
fn auth_returns_the_account() {
    let r = one(fresh().handle(&req(0x1F47)));
    assert_eq!(r.request(), Some(0x219A));
    assert_eq!(r.get("user_id"), Some(&Value::U32(1001)));
    assert_eq!(r.get("uname"), Some(&Value::text("test")));
}

#[test]
fn login_puts_the_account_in_the_first_item() {
    // LoginWindow 0x469C00 reads user_id/uname/dpoint from item[0], regulation_id from the top.
    let r = login(fresh().handle(&req(0x1F48)));
    assert_eq!(r.request(), Some(0x2201));
    assert!(r.get("regulation_id").is_some());
    assert_eq!(r.items[0].get("user_id"), Some(&Value::U32(1001)));
}

#[test]
fn player_records_carry_everything_the_loader_reads() {
    let r = one(fresh().handle(&req(0x1F49)));
    assert_eq!(r.request(), Some(0x2260));
    let p = &r.items[0];
    // avatar1 must be binary: tags 7/9 stop at the first NUL and the client crashes (0x46C750). The
    // loader copies it into a u16 array; character settings read entries 17..=40 through a checked
    // index (0x429210, failing at 0x42923F), so it needs at least 41 entries.
    assert!(matches!(p.get("avatar1"), Some(Value::Bin(b)) if b.len() == 41 * 2));
    // pbin is dereferenced by the main screen at 0x4727DE; missing => NULL => crash.
    assert!(matches!(p.get("pbin"), Some(Value::Bin(b)) if b.len() == 512));
    for name in ["pname", "pindex", "player_id", "dlv", "title", "n_win", "n_lose", "n_draw", "speech00", "speech22", "comment01"] {
        assert!(p.get(name).is_some(), "{name} missing");
    }
}

#[test]
fn the_login_unlocks_every_npc() {
    // SelectNpcScene enables an NPC (0x4BF520) when UserData's premium (item[0] of 0x2201, copied by 0x51B570) isn't 0,
    // or its first id is one of the nine free ones. premium also opens Form Team and Create Event.
    let r = login(fresh().handle(&req(0x1F48)));
    assert_eq!(r.items[0].get("premium"), Some(&Value::U32(1)));
}

#[test]
fn the_record_lets_the_gated_npcs_duel() {
    // Seto Kaiba, Yami Marik, Alexis Rhodes and Jack Atlas (first ids 123, 141, 153, 174) refuse a duel (speech kind
    // 36) unless pbin bits 0x250-0x253 are set (0x4BDAB0 state 2): pbin[74] bits 0-3.
    let r = one(fresh().handle(&req(0x1F49)));
    let Some(Value::Bin(pbin)) = r.items[0].get("pbin") else { panic!("pbin") };
    assert_eq!(pbin[74] & 0x0F, 0x0F);
}

#[test]
fn the_online_2_takeover_is_done_already() {
    // The main screen's first startup step (0x472780) is Yu-Gi-Oh! Online 2's takeover: while pbin[0x4B] bit 0 is clear
    // it reads the player's friend and ignore lists the client keeps locally and, if either has anyone, sends 0x24C4
    // {friend_list, black_list} and waits for 0x2530/0x2531 before the next step (the unlock is the last). Unanswered,
    // a player with a friend could click nothing but the chat (live, a player's report). With the bit set, the step
    // is skipped; and 0x24C4 gets 0x2530 anyway, whose fields the step doesn't read (it notes yo2_takeover itself).
    let r = one(fresh().handle(&req(0x1F49)));
    let Some(Value::Bin(pbin)) = r.items[0].get("pbin") else { panic!("pbin") };
    assert_eq!(pbin[0x4B] & 1, 1);
    let mut s = fresh();
    s.handle(&req(0x1F49));
    s.handle(&req_with(0x1F4C, "player_id", 1001));
    let lists = Message::reply(0x24C4).with("friend_list", Value::Bin(vec![0, 0, 3, 0xF8])).with("black_list", Value::Bin(vec![]));
    assert_eq!(one(s.handle(&Packet::Message(lists))).request(), Some(0x2530));
}

#[test]
fn the_login_says_when_duelist_premium_ends() {
    // The eagle at the top left (and the BOOSTERPASS window) parse premium_expire from the client's own store
    // ("%4d-%2d-%2d %2d:%2d:%2d", 0x485B50, then localtime at 0x485C00); only 0x23F0 with dpauth_result 0 fills it
    // (global case 0x4F5349). Empty, the eagle showed "valid for -20767 day(s)" and the client crashed at 0x485CA1. So
    // the login pushes one 0x23F0 (no BP got) after 0x2201.
    let out = fresh().handle(&req(0x1F48));
    assert_eq!(out[0].request(), Some(0x2201));
    let push = out.iter().find(|m| m.request() == Some(0x23F0)).expect("a 0x23F0 at login");
    assert_eq!(push.get("dpauth_result"), Some(&Value::U32(0)));
    assert_eq!(push.get("dpGetPoints"), Some(&Value::U32(0)));
    assert_eq!(push.get("premium"), Some(&Value::U32(1)));
    assert!(matches!(push.get("premium_expire"), Some(Value::Text(_))), "{push:?}");
}

#[test]
fn the_record_carries_the_experience_with_each_npc() {
    // npcbin (0x51C680): per NPC level id, u16 little-endian at 8 * (id - 1) + 2k: k 0 wins, 1 losses, 2 draws, 3
    // experience (compared with the roster's need_ex). The client reads it up to id 256 (0x51C68F refuses a u16 index
    // `4 * (id - 1)` of 0x400 or more), which the connection DLL raises to id 512 (4096 bytes): custom NPCs to slot 99
    // (ids 417-419).
    // The server keeps each result against the NPC's id and counts experience 100 a win, 50 a draw, 10 a loss
    // (**guess**); the client sees it at its next refresh (0x2CEE -> 0x2CF3).
    let hub = Arc::new(Mutex::new(Hub::default()));
    let (outbox, _) = tokio::sync::mpsc::unbounded_channel();
    let mut s = FrontSession::new(Account::test(), world(), hub.clone(), outbox);
    s.handle(&Packet::Version("2010.03.23 skelton".into()));
    for r in [0x1F47, 0x1F48, 0x1F49] {
        s.handle(&req(r));
    }
    s.handle(&req_with(0x1F4C, "player_id", 1001));
    for result in [1, 1, 2, 3] {
        hub.lock().unwrap().record_result(1001, 121, result);
    }
    hub.lock().unwrap().record_result(1001, 248, 1);
    hub.lock().unwrap().record_result(1001, 419, 1);
    let r = one(s.handle(&req(0x2CEE)));
    let Some(Value::Bin(npcbin)) = r.items[0].get("npcbin") else { panic!("npcbin") };
    assert_eq!(npcbin.len(), 8 * 512);
    let at = |id: usize, k: usize| u16::from_le_bytes([npcbin[8 * (id - 1) + 2 * k], npcbin[8 * (id - 1) + 2 * k + 1]]);
    assert_eq!([at(121, 0), at(121, 1), at(121, 2), at(121, 3)], [2, 1, 1, 260]);
    assert_eq!(at(120, 3), 0);
    assert_eq!([at(248, 0), at(248, 3)], [1, 100], "slot 42's last level, a custom NPC's");
    assert_eq!([at(419, 0), at(419, 3)], [1, 100], "slot 99's last level, past the game's bound");
}

#[test]
fn selecting_a_player() {
    let mut s = fresh();
    assert_eq!(one(s.handle(&req_with(0x1F4C, "player_id", 1001))).request(), Some(0x2266));
    assert!(s.handle(&req_with(0x1F4C, "player_id", 4242)).is_empty());
}

#[test]
fn world_entry_sends_exactly_one_trunk_record() {
    // The 9000 handler copies item[0] into UserData+0x8C8 without a NULL check.
    let mut s = fresh();
    s.handle(&req_with(0x1F4C, "player_id", 1001));
    let replies = s.handle(&req_with(0x1FA4, "player_id", 1001));
    let r = &replies[0];
    assert_eq!(r.request(), Some(9000));
    assert_eq!(r.items.len(), 1);
    assert_eq!(r.items[0].tag, 3);
}

#[test]
fn trunk_has_a_byte_per_card_row_for_owned_and_untradeable_cards() {
    // 0x410DB0 reads "cards" / "noTrade" (binary) as one byte per card at index row - 1, bounds
    // checked; rows are CARD_Prop rows, row 0 a dummy. The collection 0x4F6340 builds for the NPC
    // duel zeroes three special cards in both arrays without a NULL check (crash at 0x4F6A82). Edit Deck lists rows
    // 1 .. len - 1 (0x4125D8): one byte more than the highest row, or the last card (Blue Rose Dragon, row 4833) is never listed.
    // And at least 0x2000 bytes: 0x465210 (after a duel, the cards new to the trunk) compares two collections' `cards`
    // 0x2000 bytes each, unchecked: a shorter array was read past its end (a Windows player's crash at 0x4652F3,
    // 2026-12-08, opening Edit Deck after an NPC duel). Edit Deck stops at the client's own card table, so the padding is
    // never listed.
    for (rows, len) in [(4833, 0x2000), (0x2000, 0x2001), (9000, 9001)] {
        let mut s = fresh_in(Arc::new(World { card_rows: rows, ..World::new((1..=20).collect()) }));
        s.handle(&req_with(0x1F4C, "player_id", 1001));
        let replies = s.handle(&req_with(0x1FA4, "player_id", 1001));
        let trunk = &replies[0].items[0];
        for k in ["cards", "noTrade"] {
            assert_eq!(trunk.get(k), Some(&Value::Bin(vec![0; len])), "{k}, {rows} rows");
        }
    }
}

#[test]
fn world_entry_pushes_the_lists_the_client_never_asks_for() {
    // The global dispatcher 0x4F4A00 stores 0x251C in dataset slot 6, 0x252A in slot 7 and 0x2D6C
    // in slot 8. 0x45E6D0 / 0x45E810 (run for every listed player) read slots 6 and 7 without a
    // NULL check (crash at 0x45E734), and so does the shop's open routine 0x48F080 for slot 8
    // (crash at 0x48F0F6). Empty lists are fine.
    let mut s = fresh();
    s.handle(&req_with(0x1F4C, "player_id", 1001));
    let ids: Vec<_> = s.handle(&req_with(0x1FA4, "player_id", 1001)).iter().map(Message::request).collect();
    assert_eq!(ids, [Some(9000), Some(0x251C), Some(0x252A), Some(0x2D6C)]);
}

#[test]
fn regulation_list_is_present_and_big_endian() {
    // Global dispatcher 0x4F4A00 reads "regulations" for 0x2398 without a NULL check.
    let r = one(in_world().handle(&req(0x2072)));
    assert_eq!(r.request(), Some(0x2398));
    assert_eq!(r.get("regulations"), Some(&Value::u16_be_array(&(1..=20).collect::<Vec<_>>())));
}

#[test]
fn reply_27d9_carries_one_record() {
    // 0x4F5BE9 dereferences item[0] unchecked.
    let r = one(in_world().handle(&req(0x27D8)));
    assert_eq!(r.request(), Some(0x27D9));
    assert_eq!(r.items.len(), 1);
}

#[test]
fn player_refresh_matches_the_selected_player() {
    // 0x4F5FC2 compares item[0].player_id with the client's own player id.
    let r = one(in_world().handle(&req(0x2CEE)));
    assert_eq!(r.request(), Some(0x2CF3));
    assert_eq!(r.items[0].get("player_id"), Some(&Value::U32(1001)));
    assert!(matches!(r.items[0].get("pbin"), Some(Value::Bin(_))));
}

#[test]
fn main_screen_polls_are_answered() {
    let mut s = in_world();
    // Without a team, 0x2AFB and 0x2AFD get their error twins (see team_contract.rs).
    for (req_id, reply) in [(0x271A, 0x271B), (0x2AFB, 0x2B14), (0x2AFD, 0x2B18)] {
        assert_eq!(one(s.handle(&req(req_id))).request(), Some(reply), "{req_id:#x}");
    }
    // The roster, then for the connection DLL the player's own banlist (#77), which finds the player's saved settings now,
    // and why no deck can duel (0x7A1A: this world has no deck).
    assert_eq!(s.handle(&req(0x2710)).iter().map(Message::request).collect::<Vec<_>>(), [Some(0x2711), Some(0x7A15), Some(0x7A1A)]);
    assert_eq!(one(s.handle(&req(0x2583))).get("count"), Some(&Value::U32(0)));
}

#[test]
fn news_list_is_nested_under_a_lang_record() {
    // InfoWindow 0x458A64: item[0] {lang} whose own items are {starttime, title, body}.
    let r = one(in_world().handle(&req(0x1F41)));
    assert_eq!(r.request(), Some(0x21FC));
    assert!(r.items[0].get("lang").is_some());
    let entry = &r.items[0].items[0];
    let start = entry.get("starttime").and_then(Value::as_str).unwrap();
    let parsed = chrono::NaiveDateTime::parse_from_str(&start, "%Y-%m-%d %H:%M:%S").expect(&start);
    // The client treats server times as JST (UTC+9) and converts them to local time.
    let jst_now = chrono::Utc::now().naive_utc() + chrono::Duration::hours(9);
    assert!((jst_now - parsed).num_seconds().abs() < 60, "{start} is not JST");
    assert!(entry.get("title").is_some() && entry.get("body").is_some());
}

#[test]
fn the_news_setting_reaches_the_next_request() {
    // A live setting (#24): the host's news shows the next time the game asks (Information, 0x1F41), no relogin.
    let world = Arc::new(World::new((1..=20).collect()));
    let mut s = fresh_in(world.clone());
    for id in [0x1F47, 0x1F48, 0x1F49] {
        s.handle(&req(id));
    }
    s.handle(&req_with(0x1F4C, "player_id", 1001));
    s.handle(&req_with(0x1FA4, "player_id", 1001));
    let titles = |s: &mut FrontSession| -> Vec<String> {
        one(s.handle(&req(0x1F41))).items[0].items.iter().map(|e| e.get("title").and_then(Value::as_str).unwrap().to_string()).collect()
    };
    assert_eq!(titles(&mut s), ["Welcome back to Yu-Gi-Oh! ONLINE"]);
    world.settings.set("news", r#"[{"title": "Maintenance", "body": "Sunday at 10:00"}, {"title": "Season 16", "body": "The new banlist"}]"#).unwrap();
    assert_eq!(titles(&mut s), ["Maintenance", "Season 16"]);
}

#[test]
fn the_games_news_is_the_markdowns_words_while_the_launcher_gets_it_as_written() {
    // The news is Markdown for the launcher's Information panel; the game's InfoWindow (0x458A64) shows text as given, so
    // it gets the words: no `**`, a list item after "•", a link's address in brackets, a progress block as one line.
    let world = Arc::new(World::new((1..=20).collect()));
    let md = "Welcome **back**!\n\n- [Guide](https://example.org)\n\n```progress\nlabel: Server costs\nraised: 120\ngoal: 300\nunit: €\n```";
    world.settings.set("news", &serde_json::json!([{ "title": "**Beta** news", "body": md }]).to_string()).unwrap();
    let info = yo3_server::front::information(&world.settings.now(), false, yo3_server::logins::now());
    let entry = &info.items[0].items[0];
    assert_eq!(entry.get("title").and_then(Value::as_str).as_deref(), Some("Beta news"));
    assert_eq!(entry.get("body").and_then(Value::as_str).as_deref(), Some("Welcome back!\n\n• Guide (https://example.org)\n\nServer costs: €120 of €300"));
    assert_eq!(world.settings.now().news[0].1, md, "kept as written, for the launcher");
}

#[test]
fn login_news_omits_the_starting_deck_onboarding_notice() {
    let r = one(in_world().handle(&req(0x1F41)));
    let entries = &r.items[0].items;
    assert!(!entries.iter().any(|entry| entry.get("title") == Some(&Value::text("New here?"))), "{entries:?}");
    assert!(!entries.iter().any(|entry| entry.get("body").and_then(Value::as_str)
        .is_some_and(|body| body.starts_with("Your first starting deck is prepared automatically."))), "{entries:?}");
}

#[test]
fn news_says_duels_are_unavailable_only_when_the_engine_can_not_run() {
    let titles = |world: World| -> Vec<String> {
        let mut s = fresh_in(Arc::new(world));
        for id in [0x1F47, 0x1F48, 0x1F49] {
            s.handle(&req(id));
        }
        s.handle(&req_with(0x1F4C, "player_id", 1001));
        s.handle(&req_with(0x1FA4, "player_id", 1001));
        let r = one(s.handle(&req(0x1F41)));
        r.items[0].items.iter().map(|e| e.get("title").and_then(Value::as_str).unwrap().to_string()).collect()
    };
    let base = || World::new((1..=20).collect());
    assert!(!titles(base()).iter().any(|t| t.contains("unavailable")));
    let broken = titles(World { engine_problem: Some("the rules engine program does not run".into()), ..base() });
    assert!(broken.iter().any(|t| t.contains("Duels are unavailable")), "{broken:?}");
}

#[test]
fn player_search_succeeds_with_a_result_count() {
    // InfoWindow 0x4591CA reads result_number (field trace); it matches the items sent.
    let r = one(in_world().handle(&req_with(0x2CF0, "search_type", 1)));
    assert_eq!(r.request(), Some(0x2CF7));
    assert_eq!(r.get("result_number"), Some(&Value::U32(r.items.len() as u32)));
}

#[test]
fn asking_for_a_present_when_there_is_none_closes_the_present_window() {
    // 0x2775 (bare, 0x4F3A00) asks for the next present. PresentWindow 0x476DE0 takes 0x2777/0x2779
    // (a present) or 0x2778/0x277A (none): only the latter closes the window (0x4783C9), and the main
    // screen keeps its facilities and menu locked until it closes (startup step 0x473AE0).
    let r = one(in_world().handle(&req(0x2775)));
    assert_eq!(r.request(), Some(0x2778));
    assert!(r.fields.iter().all(|(k, _)| k == "request"), "0x2778 carries nothing: {r:?}");
}

#[test]
fn heartbeat_and_unknown_requests_get_no_reply() {
    let mut s = in_world();
    assert!(s.handle(&req(0x2724)).is_empty());
    assert!(s.handle(&req(0x7777)).is_empty());
}

#[test]
fn the_login_carries_the_servers_banlist() {
    // Auto Duel's and the NPC duel's deck check (0x51AB00) uses the login's regulation_id (0x219A, and 0x2201's top
    // level, read by 0x469C00): the server's login-regulation setting, e.g. 3 "unlimited".
    let world = Arc::new(World::new((1..=20).collect()));
    world.settings.set("login-regulation", "3").unwrap();
    let auth = one(fresh_in(world.clone()).handle(&req(0x1F47)));
    assert_eq!(auth.get("regulation_id"), Some(&Value::U32(3)));
    let login = login(fresh_in(world).handle(&req(0x1F48)));
    assert_eq!(login.get("regulation_id"), Some(&Value::U32(3)));
}

#[test]
fn a_banlist_change_reaches_each_player_at_their_next_login() {
    // A live setting (#24): a player already online keeps the banlist they logged in with, so Edit Deck and the deck
    // check don't change under them; a new login gets the new one.
    let world = Arc::new(World::new((1..=20).collect()));
    let mut online = fresh_in(world.clone());
    assert_eq!(login(online.handle(&req(0x1F48))).get("regulation_id"), Some(&Value::U32(20)));
    world.settings.set("login-regulation", "3").unwrap();
    assert_eq!(login(online.handle(&req(0x1F48))).get("regulation_id"), Some(&Value::U32(20)), "kept until they log in again");
    assert_eq!(login(fresh_in(world).handle(&req(0x1F48))).get("regulation_id"), Some(&Value::U32(3)), "the next login");
}

#[test]
fn players_log_in_with_season_16_unless_the_host_chooses() {
    // Konami's server sent its current list as the login banlist (Edit Deck's "Latest Regulation"); this client's newest
    // is 20, "Season 16" (issue #15: "unlimited" left nothing Forbidden or Limited).
    let world = Arc::new(World::new((1..=20).collect()));
    assert_eq!(world.settings.now().login_regulation, 20);
    let login = login(fresh_in(world).handle(&req(0x1F48)));
    assert_eq!(login.get("regulation_id"), Some(&Value::U32(20)));
    // The starter deck is still picked by the first list (the Beta list), so new players get one either way.
    assert_eq!(yo3_server::front::STARTER_REGULATION, 1);
}

#[test]
fn a_banlist_is_named_by_id_or_name() {
    // The login-regulation setting takes a regulation id or its name in the client's text table, ignoring case.
    let known = [(1, "Beta Forbidden/Limited".to_string()), (3, "unlimited".to_string()), (20, "Season 16".to_string())];
    assert_eq!(yo3_server::regulation_by("unlimited", &known), Ok(3));
    assert_eq!(yo3_server::regulation_by("UNLIMITED", &known), Ok(3));
    assert_eq!(yo3_server::regulation_by("season 16", &known), Ok(20));
    assert_eq!(yo3_server::regulation_by("1", &known), Ok(1));
    let err = yo3_server::regulation_by("no such list", &known).unwrap_err();
    assert!(err.contains("unlimited") && err.contains("Season 16"), "lists the choices: {err}");
    assert!(yo3_server::regulation_by("7", &known).is_err(), "an id the client lacks");
}
