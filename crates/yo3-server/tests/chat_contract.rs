//! Chat rooms and messages (ChatWindow dispatcher 0x435950), with several players online.
mod common;

use common::{Client, Server, one, req, req_with};
use yo3_proto::{Message, Packet, Value};

fn enter(c: &mut Client, room: u32) -> Message {
    one(c.send(req_with(0x2136, &[("room_id", Value::U32(room))])))
}

/// The real client's shape (captured): fields in one tag-10 item; room chat is chat_type 1 with
/// to_id = the room id.
fn chat_request(fields: &[(&str, Value)]) -> Packet {
    let body = Message { tag: 10, fields: fields.iter().map(|(k, v)| (k.to_string(), v.clone())).collect(), items: vec![] };
    Packet::Message(Message::reply(0x2134).item(body))
}

fn say(room: u32, text: &str) -> Packet {
    chat_request(&[("chat_str", Value::text(text)), ("chat_type", Value::U32(1)), ("to_id", Value::U32(room))])
}

fn room_num(list: &Message, room: u32) -> u32 {
    let r = list.items.iter().find(|i| i.get("id") == Some(&Value::U32(room))).expect("room listed");
    r.get("num").and_then(Value::as_u32).unwrap()
}

#[test]
fn room_list_carries_what_the_client_reads() {
    // 0x2458: top-level lang; each item read by 0x434D20 (id, name, capacity, num, region, status, type).
    let s = Server::new();
    let mut a = s.join(1001, "Yugi");
    let list = one(a.send(req(0x2135)));
    assert_eq!(list.request(), Some(0x2458));
    assert!(list.get("lang").is_some());
    assert!(!list.items.is_empty());
    for room in &list.items {
        for f in ["id", "name", "capacity", "num", "region", "status", "type"] {
            assert!(room.get(f).is_some(), "room field {f} missing");
        }
        assert!(room.get("id").and_then(Value::as_u32).unwrap() >= 1, "0x245A ignores room ids below 1");
    }
}

#[test]
fn entering_and_leaving_rooms() {
    let s = Server::new();
    let mut a = s.join(1001, "Yugi");
    let entered = enter(&mut a, 1);
    assert_eq!(entered.request(), Some(0x245A));
    assert_eq!(entered.get("room_id"), Some(&Value::U32(1)));
    let refused = enter(&mut a, 999);
    assert_eq!(refused.request(), Some(0x245B));
    assert!(refused.get("error_code").is_some());
    assert_eq!(one(a.send(req(0x2137))).request(), Some(0x245C));
}

#[test]
fn room_occupancy_follows_players() {
    let s = Server::new();
    let mut a = s.join(1001, "Yugi");
    let mut b = s.join(1002, "Kaiba");
    enter(&mut a, 1);
    assert_eq!(room_num(&one(b.send(req(0x2135))), 1), 1);
    drop(a); // disconnect
    assert_eq!(room_num(&one(b.send(req(0x2135))), 1), 0);
}

#[test]
fn room_chat_reaches_the_room_and_echoes_to_the_sender() {
    let s = Server::new();
    let (mut a, mut b, mut c) = (s.join(1001, "Yugi"), s.join(1002, "Kaiba"), s.join(1003, "Joey"));
    enter(&mut a, 1);
    enter(&mut b, 1);
    enter(&mut c, 2);
    let replies = a.send(say(1, "hello duelists"));
    assert_eq!(replies[0].request(), Some(0x2456), "send success first");
    // The client shows nothing on 0x2456; the sender sees its line through the 0x2455 echo.
    let echo = &replies[1];
    assert_eq!(echo.request(), Some(0x2455));
    let line = &echo.items[0];
    assert_eq!(line.get("from_id"), Some(&Value::U32(1001)));
    assert_eq!(line.get("pname"), Some(&Value::text("Yugi")));
    assert_eq!(line.get("chat_str"), Some(&Value::text("hello duelists")));
    assert!(line.get("chat_type").is_some());
    let got = b.pushed();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].items[0].get("chat_str"), Some(&Value::text("hello duelists")));
    assert!(c.pushed().is_empty(), "other rooms don't hear it");
}

#[test]
fn a_chat_line_is_cut_to_a_line_and_loses_control_characters() {
    // Security review (#39): one 1 MiB line would otherwise be copied to everyone in the room (and to every queue of a
    // player who isn't reading); control characters never reach another player's chat window.
    let s = Server::new();
    let (mut a, mut b) = (s.join(1001, "Yugi"), s.join(1002, "Kaiba"));
    enter(&mut a, 1);
    enter(&mut b, 1);
    a.send(say(1, &format!("hi\r\nthere\u{7}{}", "x".repeat(500_000))));
    let got = b.pushed();
    let Some(Value::Text(line)) = got[0].items[0].get("chat_str") else { panic!("a text line: {got:?}") };
    assert!(line.len() <= 200, "{} bytes", line.len());
    assert!(line.starts_with(b"hi  there") && !line.iter().any(|c| *c < 0x20), "{:?}", String::from_utf8_lossy(&line[..20]));
}

#[test]
fn leaving_a_room_stops_its_chat() {
    let s = Server::new();
    let (mut a, mut b) = (s.join(1001, "Yugi"), s.join(1002, "Kaiba"));
    enter(&mut a, 1);
    enter(&mut b, 1);
    b.send(req(0x2137));
    a.send(say(1, "anyone?"));
    assert!(b.pushed().is_empty());
}

#[test]
fn chat_to_a_room_the_sender_is_not_in_fails() {
    let s = Server::new();
    let mut a = s.join(1001, "Yugi");
    enter(&mut a, 1);
    assert_eq!(one(a.send(say(2, "wrong room"))).request(), Some(0x2457));
}

#[test]
fn whispers_by_name_go_to_one_player() {
    let s = Server::new();
    let (mut a, mut b, mut c) = (s.join(1001, "Yugi"), s.join(1002, "Kaiba"), s.join(1003, "Joey"));
    enter(&mut c, 1);
    let replies = a.send(chat_request(&[
        ("chat_str", Value::text("psst")),
        ("chat_type", Value::U32(2)),
        ("to_name", Value::text("Kaiba")),
    ]));
    assert_eq!(replies[0].request(), Some(0x2456));
    assert_eq!(b.pushed()[0].items[0].get("chat_str"), Some(&Value::text("psst")));
    assert!(c.pushed().is_empty());
}

#[test]
fn a_lines_chat_type_is_its_routes_never_one_the_client_picked() {
    // #112: the pushed chat_type picks the tab and the name's colour (0x435FD0, 0x435DAF). A whisper is 0 whatever the
    // client sent (every tab sends 0 with to_name); a type no tab sends, or a room line with another type, is refused.
    let s = Server::new();
    let (mut a, mut b) = (s.join(1001, "Yugi"), s.join(1002, "Kaiba"));
    enter(&mut a, 1);
    enter(&mut b, 1);
    b.pushed();
    a.send(chat_request(&[("chat_str", Value::text("psst")), ("chat_type", Value::U32(5)), ("to_name", Value::text("Kaiba"))]));
    assert_eq!(b.pushed()[0].items[0].get("chat_type"), Some(&Value::U32(0)), "a whisper is shown as a whisper");
    for (chat_type, to_id) in [(0, 1), (5, 1), (7, 1002), (0, 1002)] {
        let r = a.send(chat_request(&[("chat_str", Value::text("hi")), ("chat_type", Value::U32(chat_type)), ("to_id", Value::U32(to_id))]));
        assert_eq!(r.iter().map(Message::request).collect::<Vec<_>>(), [Some(0x2457)], "type {chat_type} to {to_id}");
    }
    assert!(b.pushed().is_empty(), "nothing reached anyone");
}

#[test]
fn an_npcs_line_is_a_chat_push_the_duel_screens_window_shows() {
    // An NPC's lines are the Opponent tab's, chat_type 4 (ChatWindow 0x435FD0: tab 2), which the connection DLL opens in
    // an NPC duel as a duel between players has it (tools/mod/npc-chat.h); before, they were chat_type 0, which every tab
    // shows. The NPC's npc_id is its from_id: never a player's (1001 and up), so never drawn as the player's own line.
    let push = yo3_server::banter::chat_line(135, "Maximillion Pegasus", "I see your cards!");
    assert_eq!(push.request(), Some(0x2455));
    let line = &push.items[0];
    let text = |k| line.get(k).and_then(Value::as_str);
    assert_eq!(text("pname").as_deref(), Some("Maximillion Pegasus"));
    assert_eq!(text("chat_str").as_deref(), Some("I see your cards!"));
    assert_eq!(line.get("chat_type"), Some(&Value::U32(4)));
    assert_eq!(line.get("from_id"), Some(&Value::U32(135)));
}

/// A room's TRADE tab sends `chat_type` 2 with `to_id` = the room (live, 2026-11-22: the tab exists only in a room, and
/// the game answered "That command is not available." to the 0x2457 it got). The line goes to that room as chat type 2,
/// which the game shows on everyone's TRADE tab (`0x435FD0`: 2 -> tab 1); other rooms and players outside don't hear it.
#[test]
fn a_rooms_trade_tab_reaches_the_room() {
    let s = Server::new();
    let (mut a, mut b, mut c) = (s.join(1001, "Yugi"), s.join(1002, "Kaiba"), s.join(1003, "Joey"));
    enter(&mut a, 1);
    enter(&mut b, 1);
    enter(&mut c, 2);
    let trade = |room: u32, text: &str| chat_request(&[("chat_str", Value::text(text)), ("chat_type", Value::U32(2)), ("to_id", Value::U32(room))]);
    let replies = a.send(trade(1, "WTS Blue-Eyes"));
    assert_eq!(replies[0].request(), Some(0x2456));
    let got = b.pushed();
    assert_eq!(got.len(), 1);
    assert_eq!((got[0].items[0].get("chat_str"), got[0].items[0].get("chat_type")), (Some(&Value::text("WTS Blue-Eyes")), Some(&Value::U32(2))));
    assert!(c.pushed().is_empty(), "other rooms don't hear it");
    assert_eq!(a.send(trade(2, "not my room"))[0].request(), Some(0x2457));
}

/// Matched for a duel, the chat's Opponent tab sends `chat_type` 4 with `to_id` 0, as the trade scene's Trade Partner tab
/// (one tab, `0x435FD0` tab 2; live, 2026-11-22, Select Deck after Auto Duel): the line goes to the opponent alone.
#[test]
fn the_opponent_tab_reaches_the_matched_opponent() {
    let s = Server::new();
    let (mut a, mut b, mut c) = (s.join(1001, "Yugi"), s.join(1002, "Kaiba"), s.join(1003, "Joey"));
    let partner = |text: &str| chat_request(&[("chat_str", Value::text(text)), ("chat_type", Value::U32(4)), ("to_id", Value::U32(0))]);
    assert_eq!(a.send(partner("hello?"))[0].request(), Some(0x2457), "not matched: no opponent");
    s.hub.lock().unwrap().set_watchable(7, [1001, 1002], false);
    assert_eq!(a.send(partner("gl hf"))[0].request(), Some(0x2456));
    let got = b.pushed();
    assert_eq!((got.len(), got[0].items[0].get("chat_str"), got[0].items[0].get("chat_type")), (1, Some(&Value::text("gl hf")), Some(&Value::U32(4))));
    assert!(c.pushed().is_empty());
    assert_eq!(b.send(partner("you too"))[0].request(), Some(0x2456));
    assert_eq!(a.pushed()[0].items[0].get("chat_str"), Some(&Value::text("you too")));
}

/// What the duel's chat window sends in an NPC duel: as in a duel between players, the connection DLL opens the Opponent
/// tab beside the Lobby (tools/mod/npc-chat.h), whose lines are `chat_type` 4 with `to_id` 0. The server echoes such a
/// line (`0x2456` and the `0x2455` of chat type 4) though no player is matched, and when the NPC speaks with the language
/// model (#124) it is the player's words to it; the answer comes later as a `0x2455` of chat type 4 from the NPC's id, in
/// that tab. The Lobby's lines (`chat_type` 1) are room chat, as in a duel between players: not the NPC's. Nor are
/// commands (`!`) and whispers. A second line within the reply gap gets none.
#[test]
fn the_duel_chat_window_line_is_echoed_and_the_npc_answers_it() {
    use std::io::{Read, Write};
    use std::sync::Arc;
    use std::time::{Duration, Instant};
    use yo3_server::llm_voice::{Llm, NpcChat};
    use yo3_server::model::{self, Endpoint, Secret};

    // A provider that answers every chat completion with one line, and keeps what it was asked.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let asked = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let log = asked.clone();
    std::thread::spawn(move || {
        for mut conn in listener.incoming().flatten() {
            let mut buf = vec![0u8; 65536];
            let mut got = 0;
            while let Ok(n) = conn.read(&mut buf[got..]) {
                got += n;
                let text = String::from_utf8_lossy(&buf[..got]).to_string();
                let Some((head, body)) = text.split_once("\r\n\r\n") else { continue };
                let want = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok())).unwrap_or(0);
                if body.len() >= want {
                    log.lock().unwrap().push(body.to_string());
                    break;
                }
                if n == 0 { break }
            }
            let content = serde_json::json!({ "line": "Your move, Yugi." }).to_string();
            let reply = serde_json::json!({ "choices": [{ "message": { "content": content } }], "usage": { "prompt_tokens": 1, "completion_tokens": 1 } }).to_string();
            let _ = write!(conn, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len());
        }
    });

    let s = Server::new();
    let mut a = s.join(1001, "Yugi");
    enter(&mut a, 1);
    let live = yo3_server::settings::Live::open(None, vec![]).unwrap();
    live.set("npc-llm-chat", "on").unwrap();
    let endpoint = Endpoint { service: model::Service::Compatible, base: model::base_url(&base).unwrap(), model: "m".into(), token: Some(Secret("sk-test".into())), json_mode: Default::default() };
    let provider: yo3_server::llm_voice::Provider = Arc::new(move || Some(endpoint.clone()));
    let llm = Llm::of(&live.now(), Some(&provider), "Seto Kaiba").unwrap();
    // The session's outbox is the front connection's: the push reaches the client `a` through it.
    let outbox = s.hub.lock().unwrap().front_of(1001).expect("online").1;
    s.hub.lock().unwrap().lend_npc_chat(1001, Arc::new(NpcChat::new(llm, 7, "Yugi", outbox)));

    let opponent = |text: &str| chat_request(&[("chat_str", Value::text(text)), ("chat_type", Value::U32(4)), ("to_id", Value::U32(0))]);
    // The Lobby's line is room chat alone.
    assert_eq!(a.send(say(1, "hi lobby"))[0].request(), Some(0x2456));
    std::thread::sleep(Duration::from_millis(200));
    assert!(asked.lock().unwrap().is_empty(), "the Lobby's lines are not the NPC's");
    // The Opponent tab's line is echoed there.
    let got = a.send(opponent("hello Kaiba"));
    assert_eq!(got[0].request(), Some(0x2456));
    assert_eq!((got[1].items[0].get("chat_str"), got[1].items[0].get("chat_type")), (Some(&Value::text("hello Kaiba")), Some(&Value::U32(4))));
    // And answered by the NPC, in its own name.
    let until = Instant::now() + Duration::from_secs(5);
    let mut reply = None;
    while reply.is_none() && Instant::now() < until {
        reply = a.pushed().into_iter().find(|m| m.items.first().and_then(|l| l.get("from_id")) == Some(&Value::U32(7)));
        std::thread::sleep(Duration::from_millis(20));
    }
    let line = &reply.expect("the NPC's answer").items[0];
    assert_eq!((line.get("chat_str"), line.get("chat_type"), line.get("pname")), (Some(&Value::text("Your move, Yugi.")), Some(&Value::U32(4)), Some(&Value::text("Seto Kaiba"))));
    let sent = asked.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].contains("hello Kaiba"), "the player's words are in the model's question");
    // Commands and whispers stay out of it; the reply gap (five seconds) holds a second line back.
    a.send(opponent("!draw5"));
    a.send(chat_request(&[("chat_str", Value::text("psst")), ("chat_type", Value::U32(0)), ("to_name", Value::text("Nobody"))]));
    a.send(opponent("again so soon"));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(asked.lock().unwrap().len(), 1);
}

/// An NPC duel's tabs (tools/mod/npc-chat.h opens them as a duel between players has its Opponent tab): the Opponent tab
/// (`chat_type` 4, `to_id` 0) and, in a tag duel, the partners' tab (`chat_type` 5, the window's fifth slot, named
/// "Partner") show the player's line though no player hears it; the NPC does when it speaks with the language model (the
/// test above). Outside an NPC duel the Opponent tab needs a matched opponent and the fifth slot's type no route takes.
#[test]
fn an_npc_duels_opponent_and_partner_tabs_show_the_players_line() {
    use yo3_server::front::DuelEntry;
    let s = Server::new();
    let mut a = s.join(1001, "Yugi");
    let tab = |kind: u32, text: &str| chat_request(&[("chat_str", Value::text(text)), ("chat_type", Value::U32(kind)), ("to_id", Value::U32(0))]);
    assert_eq!(a.send(tab(4, "anyone?"))[0].request(), Some(0x2457), "no duel: no opponent");
    assert_eq!(a.send(tab(5, "partner?"))[0].request(), Some(0x2457), "no duel: no partner");
    s.hub.lock().unwrap().enter_duel(1001, DuelEntry { npc_id: Some(124), ..DuelEntry::default() });
    for kind in [4, 5] {
        let got = a.send(tab(kind, "let's go"));
        assert_eq!(got[0].request(), Some(0x2456), "chat type {kind}");
        assert_eq!((got[1].items[0].get("chat_str"), got[1].items[0].get("chat_type")), (Some(&Value::text("let's go")), Some(&Value::U32(kind))));
    }
}
