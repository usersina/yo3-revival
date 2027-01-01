//! Presents between players (#136): cards of their own and BP, through the chat's `gift` command. The receiver sees the
//! game's own present window (0x2774, 0x2775), the bell's mail (0x2581), their cards (9000) and BP.
mod common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use common::{Client, Server, one, req, req_with};
use yo3_proto::{Message, Value};
use yo3_server::accounts::{Directory, START_BP};
use yo3_server::front::{Deck, World, presents::{self, Offer}};
use yo3_server::translate::CardStats;

struct Pair { server: Server, dir: Arc<Mutex<Directory>>, world: Arc<World>, a: Client, b: Option<Client>, a_id: u32, b_id: u32, b_name: String }

fn world() -> World {
    let stats = |row: u16| CardStats { cid: 1000 + row, atk: 0, def: 0, level: 4, attribute: 1, race: 1 };
    let mut names: HashMap<u16, String> = (1..=50).map(|r| (1000 + r, format!("Card {r}"))).collect();
    names.insert(1010, "Kuriboh".into());
    names.insert(1011, "Number 39: Utopia".into());
    World { card_rows: 50, cards: (1..=50).map(|r| (r, stats(r))).collect(), card_names: names,
        starter_deck: Some(Deck { id: 1, name: "Starter Deck".into(), main: (1..=5).collect(), extra: vec![], side: vec![], protector: 0 }), ..World::new(vec![]) }
}

/// Two accounts; the first owns three Kuriboh and an Utopia beyond the starter cards. The second is online or not.
fn pair(online: bool) -> Pair {
    let dir = Arc::new(Mutex::new(Directory::new(vec!["Duelist".into()])));
    let (x, y) = ("10.0.0.1".parse().unwrap(), "10.0.0.2".parse().unwrap());
    let a_id = dir.lock().unwrap().account_for(x).players[0].player_id;
    let b = dir.lock().unwrap().account_for(y).players[0].clone();
    dir.lock().unwrap().update_player(a_id, |p| { p.cards.insert(10, 3); p.cards.insert(11, 1); }).unwrap();
    let server = Server::with_world(world());
    server.hub.lock().unwrap().set_directory(dir.clone());
    let a = server.join_from(&dir, x);
    let theirs = online.then(|| server.join_from(&dir, y));
    Pair { world: Arc::new(world()), server, dir, a, b: theirs, a_id, b_id: b.player_id, b_name: b.name }
}

fn whisper(c: &mut Client, text: &str) -> Vec<String> {
    c.send(req_with(0x2134, &[("chat_type", Value::U32(0)), ("to_name", Value::text("Server")), ("chat_str", Value::text(text))])).iter()
        .filter(|m| m.request() == Some(0x2455)).filter_map(|m| m.items.first()?.get("chat_str")?.as_str()).collect()
}

fn cards(p: &Pair, id: u32, row: u16) -> u32 { p.dir.lock().unwrap().player(id).unwrap().cards.get(&row).copied().unwrap_or(0) }
fn bp(p: &Pair, id: u32) -> u32 { p.dir.lock().unwrap().player_bp(id).unwrap() }
fn ids(m: &[Message]) -> Vec<u32> { m.iter().filter_map(Message::request).collect() }

#[test]
fn a_gift_is_asked_about_then_moves_cards_and_bp_and_shows_as_the_games_present_and_mail() {
    let mut p = pair(true);
    p.b.as_mut().unwrap().pushed();
    let name = p.b_name.clone();
    let asked = whisper(&mut p.a, &format!("gift {name} kuriboh x2 500bp : for your deck: enjoy"));
    assert_eq!(asked[0], format!("A present for {name}: 2 × Kuriboh and 500 BP."));
    assert_eq!(asked[1], "Message: \"for your deck: enjoy\"");
    assert!(asked.last().unwrap().contains("gift yes"));
    assert_eq!((cards(&p, p.a_id, 10), cards(&p, p.b_id, 10)), (3, 0), "nothing moves before the yes");

    let sent = whisper(&mut p.a, "gift yes");
    assert_eq!(sent, [format!("Sent to {name}: 2 × Kuriboh and 500 BP. You have {} BP left.", START_BP - 500)]);
    assert_eq!((cards(&p, p.a_id, 10), cards(&p, p.b_id, 10)), (1, 2));
    assert_eq!((bp(&p, p.a_id), bp(&p, p.b_id)), (START_BP - 500, START_BP + 500));

    let b = p.b.as_mut().unwrap();
    let pushed = b.pushed();
    for id in [0x2581, 0x2774, 9000, 0x2455] { assert!(ids(&pushed).contains(&id), "{id:#x} in {:x?}", ids(&pushed)); }
    let line = pushed.iter().find(|m| m.request() == Some(0x2455)).unwrap().items[0].get("chat_str").and_then(Value::as_str).unwrap();
    assert!(line.contains("sent you a present: 2 × Kuriboh and 500 BP.") && line.contains("enjoy"), "{line}");
    let present = one(b.send(req(0x2775)));
    assert_eq!(present.get("type").and_then(Value::as_u32), Some(0), "{present:?}");
    assert_eq!(present.get("item"), Some(&Value::u16_be_array(&[10, 10])));
    let mail = one(b.send(req_with(0x2582, &[("count", Value::U32(1))])));
    assert_eq!(mail.items[0].get("from_id").and_then(Value::as_u32), Some(p.a_id), "from the sender, so Reply goes to them");
    assert!(mail.items[0].get("body").and_then(Value::as_str).unwrap().contains("for your deck: enjoy"));
    assert_eq!(whisper(&mut p.a, "gift yes"), ["No present is waiting to be sent (you have a minute to say yes). Type it again."], "once");
}

#[test]
fn a_present_waits_for_a_player_who_is_away() {
    let mut p = pair(false);
    let name = p.b_name.clone();
    whisper(&mut p.a, &format!("gift {name} number 39: utopia"));
    assert_eq!(whisper(&mut p.a, "gift yes"), [format!("Sent to {name}: Number 39: Utopia.")], "a colon in the card's name is no message");
    assert_eq!(cards(&p, p.b_id, 11), 1);
    let mut b = p.server.join_from(&p.dir, "10.0.0.2".parse().unwrap());
    assert_eq!(one(b.send(req(0x2775))).get("item"), Some(&Value::u16_be_array(&[11])));
}

#[test]
fn a_gift_nobody_can_give_is_refused_in_words() {
    let mut p = pair(true);
    let name = p.b_name.clone();
    let mut say = |text: &str| whisper(&mut p.a, text).remove(0);
    assert_eq!(say(&format!("gift {name} kuriboh x4")), "You have 3 × Kuriboh to give.");
    assert_eq!(say(&format!("gift {name} blue-eyes")), "You own no card named like \"blue-eyes\".");
    assert_eq!(say("gift Nobody kuriboh"), "No player is named \"Nobody\".");
    assert!(say(&format!("gift {name}")).starts_with("Usage: gift PLAYER CARD"));
    assert_eq!(say(&format!("gift {name} 2001bp")), "You can give 2000 BP a day: 2000 left today.");
    assert!(say(&format!("gift {name} card")).contains("of your cards match"));
    whisper(&mut p.a, &format!("gift {name} 100bp"));
    assert_eq!(whisper(&mut p.a, "gift no"), ["Your present was not sent."]);
    assert_eq!(bp(&p, p.a_id), START_BP);
}

fn send(p: &Pair, offer: &Offer) -> Result<u32, String> { p.server.hub.lock().unwrap().send_present(&p.world, p.a_id, offer).map_err(|e| e.to_string()) }
fn offer(p: &Pair, cards: &[(u16, u32)], bp: u32) -> Offer { Offer { to: (p.b_id, p.b_name.clone()), cards: cards.to_vec(), bp, message: String::new() } }

#[test]
fn the_daily_limits_count_an_accounts_presents_and_a_new_day_starts_over() {
    let p = pair(false);
    p.dir.lock().unwrap().update_player(p.a_id, |a| { a.cards.insert(12, 40); }).unwrap();
    send(&p, &offer(&p, &[(12, 20)], 2000)).unwrap();
    assert!(send(&p, &offer(&p, &[(12, 1)], 0)).unwrap_err().contains("0 left today"));
    assert!(send(&p, &offer(&p, &[], 1)).unwrap_err().contains("0 left today"));
    let given = p.dir.lock().unwrap().given_by(p.a_id);
    assert_eq!((given.cards, given.bp), (20, 2000));
    assert_eq!(given.on(given.day + 1), presents::Given { day: given.day + 1, cards: 0, bp: 0 });
}

#[test]
fn presents_keep_the_rules_of_trades() {
    let mut p = pair(true);
    assert!(send(&p, &Offer { to: (p.a_id, "me".into()), cards: vec![(10, 1)], ..Offer::default() }).unwrap_err().contains("yourself"));
    p.b.as_mut().unwrap().send(req_with(0x24C2, &[("to_id", Value::U32(p.a_id))]));
    assert!(send(&p, &offer(&p, &[(10, 1)], 0)).unwrap_err().contains("takes no presents from you"));

    let p = pair(false);
    p.dir.lock().unwrap().update_player(p.b_id, |b| { b.cards.insert(10, 254); }).unwrap();
    assert!(send(&p, &offer(&p, &[(10, 2)], 0)).unwrap_err().contains("can't hold more copies"));
    send(&p, &offer(&p, &[(10, 1)], 0)).unwrap();

    let p = pair(false);
    { let mut d = p.dir.lock().unwrap(); let now = yo3_server::logins::now();
      for id in [p.a_id, p.b_id] { let user = d.user_of_player(id).unwrap(); d.note_seen(user, Some("one-pc"), None, now); } }
    assert!(send(&p, &offer(&p, &[(10, 1)], 0)).unwrap_err().contains("from one place"), "linked accounts (#64)");
    assert_eq!((cards(&p, p.a_id, 10), cards(&p, p.b_id, 10)), (3, 0));
}

#[test]
fn a_host_can_turn_presents_off() {
    let p = pair(false);
    p.world.settings.set("presents", "off").unwrap();
    assert!(send(&p, &offer(&p, &[(10, 1)], 0)).unwrap_err().contains("turned off"));
}

#[test]
fn two_presents_of_one_last_copy_give_it_once() {
    let p = pair(false);
    let results: Vec<_> = std::thread::scope(|s| {
        let runs: Vec<_> = (0..8).map(|_| s.spawn(|| send(&p, &offer(&p, &[(11, 1)], 0)).is_ok())).collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    assert_eq!(results.iter().filter(|ok| **ok).count(), 1);
    assert_eq!((cards(&p, p.a_id, 11), cards(&p, p.b_id, 11)), (0, 1));
}

#[test]
fn a_starter_deck_card_given_leaves_the_collection_too() {
    let mut p = pair(true);
    let trunk = |c: &mut Client| c.pushed().into_iter().rfind(|m| m.request() == Some(9000)).unwrap().items[0].get("cards").and_then(Value::as_bytes).unwrap()[0];
    send(&p, &offer(&p, &[(1, 1)], 0)).unwrap();
    assert_eq!((trunk(&mut p.a), trunk(p.b.as_mut().unwrap())), (0, 2), "both screens' trunks");
    assert!(send(&p, &offer(&p, &[(1, 1)], 0)).unwrap_err().contains("don't have those cards"));
}

#[test]
fn a_present_is_saved_whole_with_its_mail_and_audit_or_not_at_all() {
    let folder = std::env::temp_dir().join(format!("yo3-presents-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    yo3_server::store::initialize(&folder).unwrap();
    let file = folder.join("accounts.json");
    let mut d = Directory::open(vec!["Duelist".into()], &file).unwrap();
    let a = d.account_for("10.0.0.1".parse().unwrap()).players[0].player_id;
    let b = d.account_for("10.0.0.2".parse().unwrap()).players[0].clone();
    d.update_player(a, |p| { p.cards.insert(10, 2); }).unwrap();
    let world = world();
    let mut hub = yo3_server::front::Hub::with_records(&folder.join("records.json"));
    hub.set_directory(Arc::new(Mutex::new(d)));
    let offer = Offer { to: (b.player_id, b.name.clone()), cards: vec![(10, 1)], bp: 100, message: String::new() };
    let saved = |id: u32| { let d = Directory::open(vec![], &file).unwrap(); (d.player(id).unwrap().cards.get(&10).copied().unwrap_or(0), d.player_bp(id).unwrap()) };

    yo3_server::store::fail_saves(&folder, true).unwrap();
    assert!(hub.send_present(&world, a, &offer).unwrap_err().to_string().contains("nothing was sent"));
    yo3_server::store::fail_saves(&folder, false).unwrap();
    assert_eq!((saved(a), saved(b.player_id)), ((2, START_BP), (0, START_BP)));

    hub.send_present(&world, a, &offer).unwrap();
    assert_eq!((saved(a), saved(b.player_id)), ((1, START_BP - 100), (1, START_BP + 100)));
    assert_eq!(Directory::open(vec![], &file).unwrap().given_by(a), presents::Given { day: presents::today(), cards: 1, bp: 100 }, "a restart keeps the day's count");
    let audit = yo3_server::store::audit_rows(&folder, 10).unwrap();
    assert_eq!(audit.iter().filter(|r| r.op == "player-present").count(), 1);
    std::fs::remove_dir_all(&folder).unwrap();
}

/// The present screen (tools/mod/present-send.h) asks through the relay.
fn asked(p: &Pair, route: &str, query: &str) -> String {
    let (status, body) = presents::answer(&p.world, &p.server.hub, &p.dir, p.a_id, route, query);
    assert_eq!(status, "200 OK", "{route}?{query}");
    body
}

#[test]
fn the_screen_lists_the_players_cards_a_page_at_a_time() {
    let p = pair(true);
    let all = asked(&p, "cards", "p=0&q=");
    let lines: Vec<&str> = all.lines().collect();
    assert_eq!(lines[0], format!("me|{START_BP}|20|2000"));
    assert!(lines[1].starts_with("page|0|1|"), "{all}");
    assert!(lines.contains(&"card|10|1010|1|3|3|Kuriboh"), "{all}");
    let found = asked(&p, "cards", "p=9&q=utopia");
    assert_eq!(found.lines().skip(1).collect::<Vec<_>>(), ["page|0|1|1", "card|11|1011|1|1|1|Number 39: Utopia"], "a page past the end is the last");
    p.dir.lock().unwrap().update_player(p.a_id, |a| for r in 1..=40 { a.cards.insert(r, 1); }).unwrap();
    let last = asked(&p, "cards", "p=2&q=");
    assert_eq!((last.lines().nth(1), last.lines().filter(|l| l.starts_with("card|")).count()), (Some("page|2|3|40"), 10), "{last}");
}

#[test]
fn the_screens_present_is_asked_about_then_sent_once_however_often_it_asks() {
    let mut p = pair(true);
    p.b.as_mut().unwrap().pushed();
    let goods = format!("id=77&to={}&c=10:2&bp=300&m=for%20you%21", p.b_name);
    let ask = asked(&p, "send", &format!("check=1&{goods}"));
    assert_eq!(ask, format!("?Give 2 × Kuriboh and 300 BP to {}? A present can't be taken back.", p.b_name));
    assert_eq!(cards(&p, p.b_id, 10), 0, "nothing moves before the yes");
    let sent = asked(&p, "send", &format!("check=0&{goods}"));
    assert_eq!(sent, format!("=Sent to {}: 2 × Kuriboh and 300 BP.", p.b_name));
    assert_eq!(asked(&p, "send", &format!("check=0&{goods}")), sent, "an answer that got lost is given again");
    assert_eq!((cards(&p, p.a_id, 10), cards(&p, p.b_id, 10), bp(&p, p.b_id)), (1, 2, START_BP + 300), "and nothing moves twice");
    assert!(ids(&p.b.as_mut().unwrap().pushed()).contains(&0x2774));
    let refused = asked(&p, "send", &format!("check=0&id=78&to={}&c=10:9&bp=0&m=", p.b_name));
    assert!(refused.starts_with("!You don't have those cards"), "{refused}");
    assert_eq!(asked(&p, "send", "check=1&id=79&to=Nobody&c=&bp=5&m="), "!There is no player of that name.");
    for bad in ["check=0&id=1&to=X&c=10&bp=0", "check=0&to=X&c=&bp=1"] {
        assert_eq!(presents::answer(&p.world, &p.server.hub, &p.dir, p.a_id, "send", bad).0, "400 Bad Request", "{bad}");
    }
}

/// The player's language is the login's (0x1F48 `lang`): what the screen shows comes in it, and what the receiver is told in
/// theirs.
#[test]
fn the_screen_answers_in_the_players_language() {
    let mut p = pair(true);
    p.a.send(req_with(0x1F48, &[("lang", Value::U32(2))]));
    p.a.send(req_with(0x1F4C, &[("player_id", Value::U32(p.a_id))]));
    let ask = asked(&p, "send", &format!("check=1&id=5&to={}&c=10:2&bp=300&m=", p.b_name));
    assert_eq!(ask, format!("?{} Folgendes schenken: 2 × Kuriboh und 300 BP? Ein Geschenk kann nicht zurückgenommen werden.", p.b_name));
    assert_eq!(asked(&p, "send", "check=1&id=6&to=Nobody&c=&bp=5&m="), "!Es gibt keinen Spieler mit diesem Namen.");
}
