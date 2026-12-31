//! Staff renaming and deleting one player of an account (the dashboard's account page): the new name reaches everything
//! that keeps one, and a deleted player leaves nothing behind that points at them.
mod common;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use common::{Client, Server, one, req, req_with};
use yo3_proto::Value;
use yo3_server::accounts::Directory;
use yo3_server::api::{Actor, Api, MutationErrorCode, Op, player_deletion::DeletePlayerRequest, profiles::AccountEditRequest};
use yo3_server::front::{Hub, World};
use yo3_server::logins::{Login, Registration, Role};
use yo3_server::store::{self, EffectState};
use yo3_server::{auth::Sessions, settings};

const ID: &str = "player-admin-request-0001";
const HOST: Actor<'static> = Actor::Host { by: "host" };

/// Yugi's account has the players Yugi and Yami; Kaiba's has Kaiba.
struct Fixture { dir: PathBuf, api: Api, server: Server, yugi: u32, kaiba: u32, yp: u32, yami: u32, kp: u32 }

fn hub_of(dir: &std::path::Path) -> Hub {
    let mut hub = Hub::with_records(&dir.join("records.json"));
    hub.keep_social(&dir.join("friends.json"));
    hub.keep_mail(&dir.join("mail.json"));
    hub.keep_teams(&dir.join("teams.json"));
    hub.keep_events(&dir.join("events.json"));
    hub.keep_rentals(&dir.join("rentals.json"));
    hub.keep_official(dir);
    hub.keep_championships(dir);
    hub
}

impl Fixture {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("yo3-player-admin-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        store::initialize(&dir).unwrap();
        let mut d = Directory::open(vec![], &dir.join("accounts.json")).unwrap();
        let mut make = |user: &str, players: &[&str]| {
            let id = d.register(Login::new(user, "HASH".into(), "RECOVERY".into()), None, Registration::Open).unwrap();
            for p in players { d.add_player_to(id, p).unwrap() }
            id
        };
        let (yugi, kaiba) = (make("Yugi", &["Yugi", "Yami"]), make("Kaiba", &["Kaiba"]));
        let id = |n: &str| d.player_id_named(n).unwrap();
        let (yp, yami, kp) = (id("Yugi"), id("Yami"), id("Kaiba"));
        let accounts = Arc::new(Mutex::new(d));
        let mut hub = hub_of(&dir);
        hub.set_directory(accounts.clone());
        let server = Server { world: Arc::new(World::new((1..=20).collect())), hub: Arc::new(Mutex::new(hub)) };
        let mut api = Api::new(accounts, Arc::new(settings::Live::open(None, vec![]).unwrap()), Some(dir.clone()), PathBuf::new(), "server");
        api.hub = Some(server.hub.clone());
        api.sessions = Some(Arc::new(Mutex::new(Sessions::default())));
        Self { dir, api, server, yugi, kaiba, yp, yami, kp }
    }
    fn join(&self, user: u32) -> Client { self.server.join_saved(&self.api.accounts, user) }
    fn sign_in(&self, user: u32) { self.api.sessions.as_ref().unwrap().lock().unwrap().login(user, Instant::now()).unwrap(); }
    fn signed_in(&self, user: u32) -> bool { self.api.sessions.as_ref().unwrap().lock().unwrap().signed_in(user) }
    fn sql(&self, sql: &str) { rusqlite::Connection::open(self.dir.join("server.db")).unwrap().execute_batch(sql).unwrap(); }
    fn saved(&self, name: &str) -> String { store::read(&self.dir.join(name)).unwrap().unwrap_or_default().to_string() }
    fn players(&self, user: u32) -> Vec<String> { self.api.accounts.lock().unwrap().player_names(user) }
    fn delete(&self, user_id: u32, player_id: u32) -> DeletePlayerRequest { DeletePlayerRequest { user_id, player_id, confirm_player_id: player_id } }
    fn rename(&self, player_id: u32, name: &str) -> AccountEditRequest { AccountEditRequest::RenamePlayer { user_id: self.yugi, player_id, name: name.into() } }

    /// Yugi and Kaiba are friends, wrote each other, and are in the team Yugi leads; both have a duel record.
    fn entangle(&self, a: &mut Client, b: &mut Client) -> u32 {
        let u = Value::U32;
        one(a.send(req_with(0x24B9, &[("to_id", u(self.kp))])));
        one(b.send(req_with(0x24BB, &[("to_id", u(self.yp)), ("answer", u(2))])));
        for (c, to) in [(&mut *a, self.kp), (&mut *b, self.yp)] {
            one(c.send(req_with(0x2580, &[("mail_type", u(0)), ("title", Value::text("Hi")), ("body", Value::text("Hello")), ("to_id", u(to))])));
        }
        one(a.send(req_with(0x2AF9, &[("team_name", Value::text("Millennium"))])));
        let team = one(a.send(req(0x2AFB))).get("team_id").and_then(Value::as_u32).unwrap();
        a.send(req_with(0x2AFE, &[("to_id", u(self.kp))]));
        b.send(req_with(0x2B00, &[("to_id", u(self.yp)), ("team_id", u(team)), ("answer", u(2))]));
        let mut hub = self.server.hub.lock().unwrap();
        hub.record_result(self.yp, self.kp, 1);
        hub.record_result(self.kp, self.yp, 2);
        drop(hub);
        a.pushed();
        b.pushed();
        team
    }
    /// A finished Championship and an official event with Yugi in them, as the database keeps them.
    fn compete(&self) {
        let (y, k) = (self.yp, self.kp);
        self.sql(&format!("INSERT INTO official_events (id,kind,name,start,finish) VALUES (10000,'gunslinger','Streak',1,2);
            INSERT INTO official_scores (event_id,player_id,name) VALUES (10000,{y},'Yugi'),(10000,{k},'Kaiba');
            INSERT INTO championships (id,name,year,season,entry_open,entry_close,start,state,finished,winner_id,winner_name,second_id,second_name,bracket)
                VALUES (1,'Final',2026,1,1,2,3,'finished',4,{y},'Yugi',{k},'Kaiba',
                '{{\"id\":20001,\"host\":[0,\"\"],\"fields\":[],\"status\":14,\"entrants\":[[{y},\"Yugi\"],[{k},\"Kaiba\"]],\"alive\":[{y}],\"slots\":[[{y},\"Yugi\"],[{k},\"Kaiba\"]],\"wins\":[]}}');
            INSERT INTO championship_entries VALUES (1,{y},'Yugi',0),(1,{k},'Kaiba',1);"));
        let mut hub = self.server.hub.lock().unwrap();
        hub.keep_official(&self.dir);
        hub.keep_championships(&self.dir);
    }
    /// Every name the two competitions keep.
    fn competitors(&self) -> String {
        rusqlite::Connection::open(self.dir.join("server.db")).unwrap().query_row("SELECT (SELECT group_concat(name) FROM official_scores) || (SELECT group_concat(name) FROM championship_entries)
            || (SELECT coalesce(winner_name,'') || coalesce(second_name,'') || bracket FROM championships)", [], |r| r.get(0)).unwrap()
    }
}
impl Drop for Fixture { fn drop(&mut self) { store::close(&self.dir); let _ = std::fs::remove_dir_all(&self.dir); } }

const DOMAINS: [&str; 3] = ["friends.json", "mail.json", "teams.json"];

#[test]
fn a_rename_reaches_everything_that_keeps_the_players_name() {
    let f = Fixture::new("rename");
    let (mut a, mut b) = (f.join(f.yugi), f.join(f.kaiba));
    f.entangle(&mut a, &mut b);
    f.compete();
    for d in DOMAINS { assert!(f.saved(d).contains("\"Yugi\""), "{d} keeps the name") }
    f.api.edit_account(&f.rename(f.yp, "Atem"), ID, HOST, "server").unwrap();
    for d in DOMAINS { assert!(!f.saved(d).contains("\"Yugi\"") && f.saved(d).contains("Atem"), "{d}: {}", f.saved(d)) }
    let names = f.competitors();
    assert!(!names.contains("Yugi") && names.contains("Atem") && names.contains("Kaiba"), "{names}");
    // The running server says the new name at once, to people who are playing.
    assert_eq!(f.server.hub.lock().unwrap().friends_of(f.kp), vec![(f.yp, "Atem".to_string())]);
    assert_eq!(one(b.send(req(0x2AFB))).get("leader_name").and_then(Value::as_str).as_deref(), Some("Atem"));
}

#[test]
fn a_rename_on_a_stopped_server_reaches_the_saved_names_too() {
    let mut f = Fixture::new("rename-stopped");
    let (mut a, mut b) = (f.join(f.yugi), f.join(f.kaiba));
    f.entangle(&mut a, &mut b);
    f.compete();
    f.api.hub = None;
    f.api.apply(&Op::Rename { old: "yugi".into(), new: "Atem".into() }, "host").unwrap();
    for d in DOMAINS { assert!(!f.saved(d).contains("\"Yugi\""), "{d}: {}", f.saved(d)) }
    assert!(!f.competitors().contains("Yugi"));
}

#[test]
fn a_rename_that_cannot_be_saved_everywhere_changes_no_name() {
    for domain in ["accounts.json", "friends.json", "mail.json", "teams.json"] {
        let f = Fixture::new(&format!("rename-fails-{domain}"));
        let (mut a, mut b) = (f.join(f.yugi), f.join(f.kaiba));
        f.entangle(&mut a, &mut b);
        let before = DOMAINS.map(|d| f.saved(d));
        store::fail_domain(&f.dir, domain, true).unwrap();
        assert_eq!(f.api.edit_account(&f.rename(f.yp, "Atem"), ID, HOST, "server").unwrap_err().code, MutationErrorCode::PersistenceFailed, "{domain}");
        store::fail_domain(&f.dir, domain, false).unwrap();
        assert_eq!(DOMAINS.map(|d| f.saved(d)), before, "{domain}");
        assert_eq!(f.server.hub.lock().unwrap().friends_of(f.kp), vec![(f.yp, "Yugi".to_string())], "{domain}");
        assert_eq!(f.players(f.yugi), ["Yugi", "Yami"], "{domain}");
        f.api.edit_account(&f.rename(f.yp, "Atem"), ID, HOST, "server").unwrap();
        assert!(!f.saved("teams.json").contains("\"Yugi\""), "{domain}");
    }
}

/// A game still running keeps its old name until it signs in again, and may found a team under it meanwhile.
#[test]
fn signing_in_after_a_rename_corrects_a_name_the_old_session_wrote() {
    let f = Fixture::new("rename-online");
    let mut a = f.join(f.yugi);
    f.api.edit_account(&f.rename(f.yp, "Atem"), ID, HOST, "server").unwrap();
    one(a.send(req_with(0x2AF9, &[("team_name", Value::text("Millennium"))])));
    drop(a);
    let mut a = f.join(f.yugi);
    assert_eq!(one(a.send(req(0x2AFB))).get("leader_name").and_then(Value::as_str).as_deref(), Some("Atem"));
    assert!(!f.saved("teams.json").contains("\"Yugi\""), "{}", f.saved("teams.json"));
}

#[test]
fn a_taken_or_reserved_name_is_refused_in_plain_words() {
    let f = Fixture::new("rename-refused");
    let refused = |name: &str, id: &str| f.api.edit_account(&f.rename(f.yp, name), id, HOST, "server").unwrap_err();
    let taken = refused("kaiba", "rename-refused-000001");
    assert_eq!((taken.code, taken.message.as_str()), (MutationErrorCode::AlreadyExists, "That player name is already taken."));
    assert_eq!(refused("Server", "rename-refused-000002").message, "That player name is reserved.");
    f.api.edit_account(&f.rename(f.yp, "YUGI"), ID, HOST, "server").expect("another spelling of their own name");
}

/// The game's own rule for a new player's name (0x531910): letters and digits. It keeps a player in `players/NAME`, so
/// "Who: me?" had no folder and no decks, and "$14047" is one of the game's texts wherever it shows a name.
#[test]
fn a_name_the_game_cannot_use_is_refused_wherever_one_is_given() {
    let f = Fixture::new("names");
    let bad = ["Who: me?", "$14047", "..", "a/b", "Joey Wheeler", "Joey_", "Zo\u{e9}", "\u{200b}Joey", "CON", "nul", "Com1", "x23456789012345678"];
    for (i, name) in bad.iter().enumerate() {
        let id = format!("bad-name-request-{i:06}");
        assert_eq!(f.api.edit_account(&f.rename(f.yp, name), &id, HOST, "server").unwrap_err().code, MutationErrorCode::InvalidRequest, "{name:?}");
        let mut d = f.api.accounts.lock().unwrap();
        assert!(d.add_player_to(f.kaiba, name).is_err() && d.create_player(f.kaiba, 1, name).is_err() && d.add_account(&[name.to_string()]).is_err(), "{name:?}");
    }
    let why = f.api.edit_account(&f.rename(f.yp, "Who: me?"), "bad-name-request-words", HOST, "server").unwrap_err().message;
    assert_eq!(why, "A player name is 1 to 16 letters (A to Z) and digits, without spaces or symbols.");
    assert_eq!(f.players(f.yugi), ["Yugi", "Yami"]);
    // A name of before stays: its player signs in, and can be renamed.
    f.api.accounts.lock().unwrap().update_player(f.yp, |p| p.name = "Who: me?".into()).unwrap();
    drop(f.join(f.yugi));
    f.api.edit_account(&f.rename(f.yp, "Atem"), ID, HOST, "server").unwrap();
    assert_eq!(f.players(f.yugi), ["Atem", "Yami"]);
}

/// Select Player's own delete (0x1F4B) leaves no more behind than staff's.
#[test]
fn deleting_a_player_in_the_game_removes_everything_kept_for_them() {
    let f = Fixture::new("delete-in-game");
    let (mut a, mut b) = (f.join(f.yugi), f.join(f.kaiba));
    // Yugi leads the team, whom the game doesn't delete: Kaiba, its member, goes.
    f.api.accounts.lock().unwrap().add_player_to(f.kaiba, "Mokuba").unwrap();
    f.entangle(&mut a, &mut b);
    f.compete();
    f.sql(&format!("INSERT INTO duel_logs VALUES('example-{}.dlog',X'01',1);INSERT INTO card_tags VALUES({},1,1);", f.kp, f.kp));
    let count = |table: &str| rusqlite::Connection::open(f.dir.join("server.db")).unwrap()
        .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get::<_, u32>(0)).unwrap();
    let kept = || (count("duel_logs"), count("card_tags"), count("official_scores"), count("championship_entries"));
    assert_eq!(kept(), (1, 1, 2, 2));
    let delete = |c: &mut Client, id: u32| one(c.send(req_with(0x1F4B, &[("player_id", Value::U32(id))]))).request();
    assert_eq!(delete(&mut a, f.yp), Some(0x2265), "a team's leader");
    assert_eq!(kept(), (1, 1, 2, 2), "a refusal removes nothing");

    // What can't be saved everywhere deletes nothing.
    store::fail_domain(&f.dir, "teams.json", true).unwrap();
    assert_eq!(delete(&mut b, f.kp), Some(0x2265));
    store::fail_domain(&f.dir, "teams.json", false).unwrap();
    assert_eq!((f.players(f.kaiba), kept()), (vec!["Kaiba".to_string(), "Mokuba".into()], (1, 1, 2, 2)));

    assert_eq!(delete(&mut b, f.kp), Some(0x2264));
    assert_eq!((f.players(f.kaiba), kept()), (vec!["Mokuba".to_string()], (0, 0, 1, 1)));
    let hub = f.server.hub.lock().unwrap();
    assert_eq!((hub.record_totals(f.kp), hub.friends_of(f.yp)), ([0; 3], vec![]));
    assert_eq!(hub.record_totals(f.yp), [1, 0, 0], "Yugi keeps their own results");
    drop(hub);
    assert!(a.pushed().iter().any(|m| m.request() == Some(0x2B09)), "their team is told");
}

#[test]
fn deleting_a_player_removes_what_was_kept_for_them_and_leaves_the_rest_of_the_account() {
    let f = Fixture::new("delete");
    let (a, mut b) = (&mut f.join(f.yugi), f.join(f.kaiba));
    f.sign_in(f.yugi);
    f.entangle(a, &mut b);
    f.compete();
    f.api.apply(&Op::Mute { who: "Yugi".into(), reason: "spam".into(), minutes: None }, "host").unwrap();
    f.sql(&format!("INSERT INTO duel_logs VALUES('example-{}.dlog',X'01',1);INSERT INTO card_tags VALUES({},1,1);", f.yp, f.yp));
    let done = f.api.delete_player(&f.delete(f.yugi, f.yp), ID, HOST, "server").unwrap();
    assert_eq!((done.result.user_id, done.result.player_id, done.disconnect), (f.yugi, f.yp, Some(EffectState::Completed)));
    assert!(!f.signed_in(f.yugi), "the deleted player was playing: their game ends");

    assert_eq!(f.players(f.yugi), ["Yami"]);
    assert_eq!(Directory::open(vec![], &f.dir.join("accounts.json")).unwrap().player_names(f.yugi), ["Yami"]);
    let hub = f.server.hub.lock().unwrap();
    assert!(hub.friends_of(f.kp).is_empty());
    assert_eq!(hub.record_totals(f.yp), [0; 3]);
    assert_eq!(hub.record_totals(f.kp), [0, 1, 0], "Kaiba keeps their own results");
    drop(hub);
    assert!(b.pushed().iter().any(|m| m.request() == Some(0x2B07)), "the team they led is disbanded, and its members told");
    assert_eq!(one(b.send(req(0x2AFB))).request(), Some(0x2B14));
    assert_eq!(one(b.send(req(0x2583))).get("count"), Some(&Value::U32(0)));
    let conn = rusqlite::Connection::open(f.dir.join("server.db")).unwrap();
    for table in ["official_scores", "championship_entries", "card_tags"] {
        let left: u32 = conn.query_row(&format!("SELECT count(*) FROM {table} WHERE player_id=?1"), [f.yp], |r| r.get(0)).unwrap();
        assert_eq!(left, 0, "{table}");
    }
    assert_eq!(conn.query_row("SELECT count(*) FROM duel_logs", [], |r| r.get::<_, u32>(0)).unwrap(), 0);
    // The account stays, and so does what staff did about it: its User ID is also the deleted player's name.
    let audit = f.api.audit(100).unwrap();
    assert_eq!((audit[0].op.as_str(), audit[0].before.as_ref().unwrap().as_str()), ("delete-player", Some("Yugi")));
    assert!(audit.iter().any(|r| r.op == "mute"), "{audit:?}");
    let receipt: String = conn.query_row("SELECT result FROM operation_receipts WHERE request_id=?1", [ID], |r| r.get(0)).unwrap();
    assert!(!receipt.contains("Yugi"), "{receipt}");
    // The name is free again, for a player with an id of their own.
    f.api.accounts.lock().unwrap().add_player_to(f.kaiba, "Yugi").unwrap();
    assert!(f.api.accounts.lock().unwrap().player_id_named("Yugi").unwrap() > f.kp);
}

#[test]
fn a_duel_that_ends_after_its_player_was_deleted_keeps_nothing_for_them() {
    let f = Fixture::new("delete-dueling");
    f.api.delete_player(&f.delete(f.yugi, f.yp), ID, HOST, "server").unwrap();
    let mut hub = f.server.hub.lock().unwrap();
    let ended = |player_id, opponent, result| yo3_server::front::Ended { duel_id: 5, player_id, opponent, result, npc: false, match_type: 0, replay: None, stats: None, start_lp: 8000 };
    hub.finish_duel(&ended(f.yp, f.kp, 2));
    hub.finish_duel(&ended(f.kp, f.yp, 1));
    assert_eq!(hub.record_totals(f.yp), [0; 3]);
    assert_eq!(hub.record_totals(f.kp), [1, 0, 0], "the win counts for the one who stays");
}

#[test]
fn another_player_of_the_account_plays_on_and_a_deleted_one_cannot_be_picked() {
    let f = Fixture::new("delete-sibling");
    let mut a = f.join(f.yugi);
    f.sign_in(f.yugi);
    let done = f.api.delete_player(&f.delete(f.yugi, f.yami), ID, HOST, "server").unwrap();
    assert_eq!(done.disconnect, None, "Yugi is playing; Yami was not");
    assert!(f.signed_in(f.yugi));
    assert!(a.send(req_with(0x1F4C, &[("player_id", Value::U32(f.yami))])).is_empty(), "the game's list still had Yami");
    assert!(f.server.hub.lock().unwrap().front_of(f.yami).is_none());
}

#[test]
fn an_accounts_last_player_a_stranger_and_an_unconfirmed_one_are_refused() {
    let f = Fixture::new("delete-refused");
    let err = |r: &DeletePlayerRequest, actor| f.api.delete_player(r, ID, actor, "server").unwrap_err();
    let last = err(&f.delete(f.kaiba, f.kp), HOST);
    assert_eq!(last.code, MutationErrorCode::InvalidRequest);
    assert!(last.message.contains("last player"), "{}", last.message);
    assert_eq!(err(&f.delete(f.yugi, f.kp), HOST).code, MutationErrorCode::NotFound, "Kaiba is not on Yugi's account");
    assert_eq!(err(&DeletePlayerRequest { confirm_player_id: f.yami, ..f.delete(f.yugi, f.yp) }, HOST).code, MutationErrorCode::InvalidRequest);
    let moderator = f.api.accounts.lock().unwrap().register(Login::new("Croquet", "HASH".into(), "R".into()), None, Registration::Open).unwrap();
    f.api.accounts.lock().unwrap().set_role("Croquet", Role::Moderator).unwrap();
    assert_eq!(err(&f.delete(f.yugi, f.yp), Actor::Staff { user_id: moderator }).code, MutationErrorCode::Forbidden);
    assert_eq!(f.players(f.yugi), ["Yugi", "Yami"]);
    assert!(f.api.audit(100).unwrap().is_empty());
}

#[test]
fn a_deletion_that_cannot_be_saved_deletes_nothing_and_a_retry_deletes_once() {
    for failure in ["accounts.json", "teams.json", "audit", "operation_receipts"] {
        let f = Fixture::new(&format!("delete-fails-{failure}"));
        let (mut a, mut b) = (f.join(f.yugi), f.join(f.kaiba));
        f.entangle(&mut a, &mut b);
        let before = DOMAINS.map(|d| f.saved(d));
        if failure.ends_with(".json") { store::fail_domain(&f.dir, failure, true).unwrap() }
        else { f.sql(&format!("CREATE TRIGGER refuse BEFORE INSERT ON {failure} BEGIN SELECT RAISE(FAIL,'no'); END;")) }
        assert_eq!(f.api.delete_player(&f.delete(f.yugi, f.yp), ID, HOST, "server").unwrap_err().code, MutationErrorCode::PersistenceFailed, "{failure}");
        assert_eq!(f.players(f.yugi), ["Yugi", "Yami"], "{failure}");
        assert_eq!(DOMAINS.map(|d| f.saved(d)), before, "{failure}");
        assert!(b.pushed().is_empty(), "{failure}: nobody is told of what did not happen");
        if failure.ends_with(".json") { store::fail_domain(&f.dir, failure, false).unwrap() } else { f.sql("DROP TRIGGER refuse;") }
        let first = f.api.delete_player(&f.delete(f.yugi, f.yp), ID, HOST, "server").unwrap();
        assert_eq!(f.api.delete_player(&f.delete(f.yugi, f.yp), ID, HOST, "server").unwrap().result, first.result, "{failure}");
        assert_eq!(f.players(f.yugi), ["Yami"]);
        assert_eq!(f.api.audit(100).unwrap().iter().filter(|r| r.op == "delete-player").count(), 1);
    }
}

#[test]
fn the_cli_deletes_a_player_of_a_stopped_server_only_when_told_yes() {
    let dir = std::env::temp_dir().join(format!("yo3-player-admin-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let cli = |args: &[&str]| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_yo3-server")).args(args).arg("--data-dir").arg(&dir).output().unwrap();
        (out.status.success(), String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr))
    };
    assert!(cli(&["add-account", "Yugi", "--also", "Yami"]).0);
    let (ok, out) = cli(&["delete-player", "Yami"]);
    assert!(!ok && out.contains("--yes"), "{out}");
    let (ok, out) = cli(&["delete-player", "yami", "--yes"]);
    assert!(ok, "{out}");
    let (_, accounts) = cli(&["accounts"]);
    assert!(accounts.contains("Yugi") && !accounts.contains("Yami"), "{accounts}");
    let (ok, out) = cli(&["delete-player", "Yugi", "--yes"]);
    assert!(!ok && out.contains("last player"), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}
