//! Putting a tag duel among people together (#97): the chat's `tagduel` command, everyone waiting in Auto Duel (0x1798,
//! 0x4A1380), and one match push (0x1978, read by 0x4A2D30) each with the same duel.
mod common;

use std::time::{Duration, Instant};

use common::{Client, Server, one, req, req_with};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use yo3_proto::{Message, Value};
use yo3_server::duel::DuelSession;
use yo3_server::front::{Deck, DuelEntry, World};
use yo3_server::tag_table::TagSeat;

fn say(c: &mut Client, text: &str) -> Vec<String> {
    lines(&c.send(req_with(0x2134, &[("chat_type", Value::U32(0)), ("to_name", Value::text("Server")), ("chat_str", Value::text(text))])))
}

fn lines(messages: &[Message]) -> Vec<String> {
    messages.iter().filter(|m| m.request() == Some(0x2455)).filter_map(|m| m.items.first()?.get("chat_str")?.as_str()).collect()
}

fn told(c: &mut Client) -> Vec<String> { lines(&c.pushed()) }

/// Auto Duel until its waiting window (0x1799).
fn wait(c: &mut Client) {
    let join = one(c.send(req_with(0x1784, &[("event_id", Value::U32(2))]))).get("join_id").cloned().unwrap();
    let out = c.send(req_with(0x1798, &[("event_id", Value::U32(2)), ("join_id", join), ("match_type", Value::U32(1)), ("level", Value::U32(0))]));
    assert_eq!(out.iter().map(|m| m.request().unwrap()).collect::<Vec<_>>(), [0x1799], "nobody is matched right away");
}

fn four() -> (Server, Vec<Client>) {
    let server = Server::new();
    let clients = (0..4).map(|i| server.join(1001 + i, &format!("Duelist {i}"))).collect();
    (server, clients)
}

/// Player 0 with 1 against 2 and 3, all joined.
fn full_room() -> (Server, Vec<Client>) {
    let (server, mut c) = four();
    say(&mut c[0], "tagduel with Duelist 1");
    say(&mut c[0], "tagduel against Duelist 2");
    say(&mut c[0], "tagduel against Duelist 3");
    for x in &mut c[1..] { assert_eq!(say(x, "tagduel yes"), ["You joined the tag duel."]); }
    (server, c)
}

/// The server's tick once everyone has waited long enough.
fn start(server: &Server) { start_after(server, 3000) }

fn start_after(server: &Server, ms: u64) {
    server.hub.lock().unwrap().start_tag_duels(Instant::now() + Duration::from_millis(ms))
}

/// The match push: (duel id, the opponent shown).
fn matched(c: &mut Client) -> Option<(u32, String)> {
    let m = c.pushed().into_iter().find(|m| m.request() == Some(0x1978))?;
    let part = |name: &str| m.items.iter().find(|i| i.get("name") == Some(&Value::text(name))).cloned().unwrap();
    Some((part("duelData").get("duel_id").and_then(Value::as_u32).unwrap(), part("vsPlayerData").get("pname").and_then(|v| v.as_str()).unwrap_or_default()))
}

#[test]
fn a_room_fills_by_invitations_and_becomes_one_duel_once_everyone_waits() {
    let (server, mut c) = full_room();
    assert!(told(&mut c[0]).iter().any(|l| l == "Tag duel: Duelist 0 and Duelist 1 against Duelist 2 and Duelist 3."));
    for x in &mut c[..3] { wait(x); }
    start(&server);
    assert!(c.iter_mut().all(|x| matched(x).is_none()), "one isn't ready");
    wait(&mut c[3]);
    // A game that got its match before its waiting window was made stayed on it.
    start_after(&server, 500);
    assert!(c.iter_mut().all(|x| matched(x).is_none()), "the last one's window isn't up yet");
    start(&server);
    let got: Vec<_> = c.iter_mut().map(|x| matched(x).expect("a match")).collect();
    assert!(got.iter().all(|(id, _)| *id == got[0].0), "one duel: {got:?}");
    assert_eq!(server.hub.lock().unwrap().tag_plan(got[0].0).unwrap().players(), [1001, 1002, 1003, 1004]);
}

#[test]
fn start_gives_the_empty_seats_to_the_computer() {
    let (server, mut c) = four();
    assert_eq!(say(&mut c[0], "tagduel start").len(), 1, "no room yet");
    say(&mut c[0], "tagduel with Duelist 1");
    assert_eq!(say(&mut c[0], "tagduel start"), ["Nobody has joined yet. To play a tag duel alone, visit the Tag Duel Hall."]);
    say(&mut c[1], "tagduel yes");
    say(&mut c[0], "tagduel start");
    wait(&mut c[0]);
    wait(&mut c[1]);
    start(&server);
    let (id, _) = matched(&mut c[0]).expect("a match");
    assert_eq!(matched(&mut c[1]).unwrap().0, id);
    let plan = server.hub.lock().unwrap().tag_plan(id).unwrap();
    assert_eq!(plan.players(), [1001, 1002]);
    assert_eq!(plan.opponents(1001), Vec::<u32>::new());
}

#[test]
fn cancelling_auto_duel_and_leaving_hold_the_duel() {
    let (server, mut c) = full_room();
    for x in &mut c { wait(x); }
    one(c[2].send(req(0x17A2)));
    start(&server);
    assert!(matched(&mut c[0]).is_none(), "someone cancelled");
    wait(&mut c[2]);
    assert_eq!(say(&mut c[3], "tagduel leave"), ["You left the tag duel."]);
    start(&server);
    assert!(matched(&mut c[0]).is_none(), "a seat is empty");
    assert_eq!(say(&mut c[0], "tagduel leave"), ["You left the tag duel."]);
    assert!(told(&mut c[1]).iter().any(|l| l.starts_with("Duelist 0 left. Duelist 1 leads the tag duel now.")));
    assert_eq!(say(&mut c[1], "tagduel leave"), ["You left the tag duel."]);
    // The two still in Auto Duel wait there for an ordinary duel, and get one: before, they waited for nothing.
    server.hub.lock().unwrap().match_waiting();
    assert!(matched(&mut c[1]).is_some() && matched(&mut c[2]).is_some());
}

#[test]
fn someone_who_signs_out_leaves_the_room() {
    let (server, mut c) = full_room();
    for x in &mut c { wait(x); }
    c.remove(1);
    start(&server);
    assert!(matched(&mut c[0]).is_none());
    assert!(say(&mut c[0], "tagduel")[0].contains("Duelist 0 and (empty)"));
}

#[test]
fn invitations_are_refused_politely() {
    let (_server, mut c) = four();
    assert_eq!(say(&mut c[0], "tagduel with Nobody"), ["No player or character is named \"Nobody\"."]);
    assert_eq!(say(&mut c[0], "tagduel with Duelist 0"), ["You are in your own tag duel already."]);
    assert_eq!(say(&mut c[1], "tagduel yes").len(), 1);
    say(&mut c[0], "tagduel with Duelist 1");
    assert!(told(&mut c[1])[0].starts_with("Duelist 0 asks you to a tag duel, as their partner."));
    assert_eq!(say(&mut c[0], "tagduel with Duelist 2"), ["You have a partner, or asked one already."]);
    assert_eq!(say(&mut c[2], "tagduel against Duelist 1"), ["Duelist 1 is in a tag duel, or was already asked to one."]);
    assert_eq!(say(&mut c[1], "tagduel no"), ["You don't join the tag duel."]);
    assert!(told(&mut c[0]).contains(&"Duelist 1 doesn't join your tag duel.".to_string()));
}

#[test]
fn the_duels_tabs_reach_the_partner_or_the_opponents() {
    let (server, mut c) = full_room();
    for x in &mut c { wait(x); }
    start(&server);
    for x in &mut c { x.pushed(); }
    let tab = |c: &mut Client, kind: u32, text: &str| { c.send(req_with(0x2134, &[("chat_type", Value::U32(kind)), ("to_id", Value::U32(0)), ("chat_str", Value::text(text))])); };
    tab(&mut c[0], 5, "for my partner");
    tab(&mut c[0], 4, "for you two");
    let heard: Vec<Vec<String>> = c[1..].iter_mut().map(told).collect();
    assert_eq!(heard, [vec!["for my partner"], vec!["for you two"], vec!["for you two"]]);
}

/// Characters 120 to 122 (Kaiba, three levels), 123 (Joey) and 126 (Mokuba Kaiba), each with a deck.
fn with_characters() -> (Server, Vec<Client>) {
    let ids = [120, 121, 122, 123, 126, 129];
    let names = ["Seto Kaiba", "Seto Kaiba", "Seto Kaiba", "Joey Wheeler", "Mokuba Kaiba", "Bakura"];
    let world = World {
        npcs: ids.to_vec(),
        npc_decks: ids.iter().map(|&id| (id, Deck { main: vec![1; 40], ..Deck::default() })).collect(),
        npc_names: ids.iter().zip(names).map(|(&id, n)| (id, n.to_string())).collect(),
        ..World::new((1..=20).collect())
    };
    let server = Server::with_world(world);
    let clients = (0..4).map(|i| server.join(1001 + i, &format!("Duelist {i}"))).collect();
    (server, clients)
}

fn seats(server: &Server, id: u32) -> Vec<(Option<u32>, String)> {
    server.hub.lock().unwrap().tag_plan(id).unwrap().seats.iter().map(|s| (s.player(), s.name().to_string())).collect()
}

#[test]
fn two_people_choose_the_characters_they_play_against() {
    let (server, mut c) = with_characters();
    say(&mut c[0], "tagduel with Duelist 1");
    say(&mut c[1], "tagduel yes");
    assert_eq!(say(&mut c[0], "tagduel against kaiba"), ["Which one: Seto Kaiba, Mokuba Kaiba?"]);
    say(&mut c[0], "tagduel against Seto Kaiba 3");
    assert_eq!(say(&mut c[0], "tagduel against seto"), ["Seto Kaiba is in this tag duel already."]);
    say(&mut c[0], "tagduel against joey");
    assert!(told(&mut c[1]).iter().any(|l| l == "Tag duel: Duelist 0 and Duelist 1 against Seto Kaiba (computer) and Joey Wheeler (computer)."));
    assert_eq!(say(&mut c[0], "tagduel against bakura"), ["The other team is full, or asked already."]);
    for x in &mut c[..2] { wait(x); }
    start(&server);
    // The leader is a character to the client (0x51BF90 reads npc_id), with its own portrait and cut-ins.
    let push = c[0].pushed().into_iter().find(|m| m.request() == Some(0x1978)).expect("a match");
    let vs = push.items.iter().find(|i| i.get("name") == Some(&Value::text("vsPlayerData"))).unwrap();
    assert_eq!((vs.get("npc_id"), vs.get("npc_name")), (Some(&Value::U32(122)), Some(&Value::text("Seto Kaiba"))));
    assert_eq!(vs.get("npc_type"), Some(&Value::U32(0)), "its series' mark (0x501FBC)");
    let (id, shown) = matched(&mut c[1]).unwrap();
    assert_eq!(shown, "Seto Kaiba");
    assert_eq!(seats(&server, id), [(Some(1001), "Duelist 0".into()), (Some(1002), "Duelist 1".into()), (None, "Seto Kaiba".into()), (None, "Joey Wheeler".into())]);
    assert!(matches!(server.hub.lock().unwrap().tag_plan(id).unwrap().seats[2], TagSeat::Computer { npc: 122, .. }), "level 3");
}

#[test]
fn a_person_leads_a_team_shared_with_a_character_and_the_rest_are_four_different_ones() {
    let (server, mut c) = with_characters();
    say(&mut c[0], "tagduel against joey");
    say(&mut c[0], "tagduel against Duelist 1");
    say(&mut c[1], "tagduel yes");
    say(&mut c[0], "tagduel start");
    for x in &mut c[..2] { wait(x); }
    start(&server);
    let (id, _) = matched(&mut c[1]).unwrap();
    let seats = seats(&server, id);
    assert_eq!(seats[2..], [(Some(1002), "Duelist 1".into()), (None, "Joey Wheeler".into())]);
    assert!(seats[1].0.is_none() && seats[1].1 != "Joey Wheeler", "{seats:?}");
}

#[test]
fn someone_already_in_auto_duel_joins_ready_and_is_matched_with_nobody_else() {
    let (server, mut c) = four();
    wait(&mut c[1]);
    say(&mut c[0], "tagduel with Duelist 1");
    say(&mut c[1], "tagduel yes");
    say(&mut c[0], "tagduel start");
    wait(&mut c[2]);
    server.hub.lock().unwrap().match_waiting();
    assert!(matched(&mut c[2]).is_none() && matched(&mut c[1]).is_none(), "Duelist 1 waits for the tag duel");
    wait(&mut c[0]);
    start(&server);
    assert_eq!(matched(&mut c[0]).unwrap().0, matched(&mut c[1]).unwrap().0);
    assert!(matched(&mut c[2]).is_none());
}

#[test]
fn a_room_nobody_joined_goes_away_and_the_host_hears_why() {
    let (server, mut c) = four();
    let off = "Nobody else is in your tag duel any more, so it is off.";
    say(&mut c[0], "tagduel with Duelist 1");
    say(&mut c[1], "tagduel no");
    assert_eq!(told(&mut c[0]), ["Duelist 1 doesn't join your tag duel.", off]);
    say(&mut c[0], "tagduel with Duelist 1");
    start_after(&server, 121_000);
    assert_eq!(told(&mut c[0]), ["Duelist 1 didn't answer your tag duel in time.", off]);
    assert!(say(&mut c[1], "tagduel yes")[0].starts_with("Nobody waits for your answer"));
    say(&mut c[0], "tagduel with Duelist 3");
    c.pop();
    assert_eq!(told(&mut c[0]), ["Duelist 3 signed out before answering your tag duel.", off]);
    // Their Auto Duel is an ordinary one again.
    wait(&mut c[0]);
    let out = c[1].send(req_with(0x1784, &[("event_id", Value::U32(2))]));
    let join = one(out).get("join_id").cloned().unwrap();
    c[1].send(req_with(0x1798, &[("event_id", Value::U32(2)), ("join_id", join), ("match_type", Value::U32(1)), ("level", Value::U32(0))]));
    assert!(matched(&mut c[0]).is_some());
}

fn duelling(server: &Server) -> u32 { server.hub.lock().unwrap().match_ids().len() as u32 }

/// A duel connection of `player`.
fn connect(server: &Server, player: u32) -> (DuelSession, UnboundedReceiver<Message>, Vec<Message>) {
    let (tx, rx) = unbounded_channel();
    let mut s = DuelSession::new(server.world.clone(), server.hub.clone(), u64::from(player)).with_outbox(tx);
    let out = s.handle(&req_with(0x200A, &[("player_id", Value::U32(player)), ("autoSet", Value::U32(1))]));
    (s, rx, out)
}

/// Everyone matched, with their decks picked.
fn matched_four() -> (Server, Vec<Client>, u32) {
    let (server, mut c) = with_characters();
    say(&mut c[0], "tagduel with Duelist 1");
    say(&mut c[0], "tagduel against Duelist 2");
    say(&mut c[0], "tagduel against Duelist 3");
    for x in &mut c[1..] { say(x, "tagduel yes"); }
    for x in &mut c { wait(x); }
    start(&server);
    let id = matched(&mut c[0]).unwrap().0;
    for (i, x) in c.iter_mut().enumerate() {
        x.pushed();
        server.hub.lock().unwrap().enter_duel(1001 + i as u32, DuelEntry { deck: Deck { main: vec![1; 40], ..Deck::default() }, duel_id: Some(id), ..DuelEntry::default() });
    }
    for x in &mut c { x.pushed(); }
    (server, c, id)
}

fn asked_janken(rx: &mut UnboundedReceiver<Message>) -> bool {
    std::iter::from_fn(|| rx.try_recv().ok()).any(|m| m.get("id") == Some(&Value::U32(1500)))
}

fn sent_out(c: &mut Client) -> bool { c.pushed().iter().any(|m| m.request() == Some(0x2009)) }

#[test]
fn a_game_that_comes_too_late_goes_back_to_the_map_and_may_duel_again() {
    let (server, mut c, id) = matched_four();
    let mut here: Vec<_> = [1001, 1002, 1003].map(|p| connect(&server, p)).into();
    assert!(here.iter().all(|(_, _, out)| out.is_empty()));
    yo3_server::duel::tick_tables(&server.hub, Instant::now() + Duration::from_secs(91));
    assert!(asked_janken(&mut here[0].1), "the duel goes on without them");
    assert!(sent_out(&mut c[3]));
    let (late, _, out) = connect(&server, 1004);
    assert_eq!(out.len(), 1, "its duel screen ends too");
    assert!(sent_out(&mut c[3]));
    drop(late);
    assert_eq!(server.hub.lock().unwrap().tag_plan(id).unwrap().players(), [1001, 1002, 1003]);
    // A new Auto Duel of theirs is an ordinary one.
    c[3].pushed();
    wait(&mut c[3]);
}

#[test]
fn someone_who_left_hears_nothing_more_of_the_duel() {
    let (server, mut c, id) = matched_four();
    let mut here: Vec<_> = [1001, 1002, 1003, 1004].map(|p| connect(&server, p)).into();
    drop(here.remove(1));
    c.iter_mut().for_each(|x| { x.pushed(); });
    let tab = |c: &mut Client, kind: u32| c.send(req_with(0x2134, &[("chat_type", Value::U32(kind)), ("to_id", Value::U32(0)), ("chat_str", Value::text("hello"))]));
    tab(&mut c[2], 4);
    assert_eq!((told(&mut c[0]).len(), told(&mut c[1]).len()), (1, 0), "only the opponent still there");
    tab(&mut c[1], 4);
    assert!(told(&mut c[2]).is_empty() && told(&mut c[3]).is_empty(), "nor does the leaver reach them");
    assert_eq!(server.hub.lock().unwrap().tag_plan(id).unwrap().players(), [1001, 1003, 1004]);
}

#[test]
fn signing_out_in_select_deck_leaves_the_seat_to_the_computer_and_a_whole_team_ends_the_duel() {
    let (server, mut c, id) = matched_four();
    drop(c.remove(3));
    assert_eq!(server.hub.lock().unwrap().tag_plan(id).unwrap().players(), [1001, 1002, 1003]);
    assert!(told(&mut c[0]).iter().any(|l| l == "Duelist 3 left the duel: the computer plays for them."));
    let mut here: Vec<_> = [1001, 1002, 1003].map(|p| connect(&server, p)).into();
    assert!(asked_janken(&mut here[0].1), "nobody else is waited for");
    let (server, mut c, _) = matched_four();
    drop(c.remove(3));
    drop(c.remove(2));
    assert!(c.iter_mut().all(sent_out), "nobody is left to play against");
    assert_eq!(duelling(&server), 0);
}

#[test]
fn a_person_signed_out_while_the_others_sit_is_replaced_soon() {
    let (server, mut c, _) = matched_four();
    let mut here: Vec<_> = [1001, 1002, 1003].map(|p| connect(&server, p)).into();
    drop(c.remove(3));
    yo3_server::duel::tick_tables(&server.hub, Instant::now() + Duration::from_secs(5));
    assert!(!asked_janken(&mut here[0].1));
    yo3_server::duel::tick_tables(&server.hub, Instant::now() + Duration::from_secs(11));
    assert!(asked_janken(&mut here[0].1));
}

#[test]
fn a_refused_deck_ends_the_duel_for_everyone_quietly() {
    let (server, mut c, id) = matched_four();
    let here: Vec<_> = [1001, 1002].map(|p| connect(&server, p)).into();
    server.hub.lock().unwrap().refuse_deck(id, 1004);
    assert!(c[..3].iter_mut().all(|x| { let got = x.pushed(); got.iter().any(|m| m.request() == Some(0x2009)) && lines(&got).iter().any(|l| l.contains("Duelist 3's deck")) }));
    // One who was still on their way in is sent back too, and nobody hears that the computer plays for those who go.
    let (late, _, out) = connect(&server, 1003);
    assert_eq!(out.len(), 1);
    c[2].pushed();
    drop(late);
    drop(here);
    assert!(c.iter_mut().all(|x| x.pushed().is_empty()));
    assert_eq!(duelling(&server), 0);
    assert!(!server.hub.lock().unwrap().tag_tables_left(), "no table stays behind");
}
