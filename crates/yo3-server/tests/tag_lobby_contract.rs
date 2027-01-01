//! The tag duel lobby (#97): what its screens (tools/mod/flash/tag-team, tag-hall) ask and are told in REVIVAL_TAG
//! (0x7A19) messages, the lines tools/mod/tag-lobby.h passes on.
mod common;

use std::time::{Duration, Instant};

use common::{Client, Server, one, req_with};
use yo3_proto::{Message, Value};
use yo3_server::front::{Deck, REVIVAL_TAG, World};
use yo3_server::table::TagSeat;

fn texts(messages: &[Message]) -> Vec<String> {
    messages.iter().filter(|m| m.request() == Some(REVIVAL_TAG)).filter_map(|m| m.get("tag")?.as_str()).collect()
}

/// Sends one word and gives everything of the lobby's told since: the answers, then the pushes.
fn ask(c: &mut Client, words: &str) -> Vec<String> {
    let mut out = texts(&c.send(req_with(REVIVAL_TAG, &[("tag", Value::text(words))])));
    out.extend(texts(&c.pushed()));
    out
}

fn note(told: &[String]) -> String {
    told.iter().find_map(|t| t.strip_prefix("note|")).unwrap_or_default().to_string()
}

/// The lobby as a client sees it now.
struct Lobby { room: Vec<String>, can: bool, status: String, seats: Vec<Vec<String>> }

impl Lobby {
    fn read(text: &str) -> Lobby {
        let lines: Vec<Vec<String>> = text.lines().map(|l| l.split('|').map(str::to_string).collect()).collect();
        assert_eq!((lines[0][0].as_str(), lines[1][0].as_str(), lines.len()), ("room", "status", 6), "{text}");
        Lobby { room: lines[0].clone(), can: lines[1][1] == "1", status: lines[1][2].clone(), seats: lines[2..].to_vec() }
    }
    fn id(&self) -> &str { &self.room[1] }
    fn phase(&self) -> &str { &self.room[2] }
    fn host(&self) -> usize { self.room[3].parse().unwrap() }
    fn mine(&self) -> usize { self.room[4].parse().unwrap() }
    fn lp(&self) -> [&str; 2] { [&self.room[7], &self.room[8]] }
    /// Each seat in a word: a name, "Name*" ready, "Name?" away, "(Kaiba)", "[invited]" or "-".
    fn line_up(&self) -> String {
        self.seats.iter().map(|s| match s[3].as_str() {
            "person" => format!("{}{}", s[4].trim_start_matches("Duelist "), match s[6].as_str() { "ready" => "*", "away" => "?", _ => "" }),
            "npc" => format!("({})", s[5].split(' ').next().unwrap()),
            "invited" => format!("[{}]", s[4].trim_start_matches("Duelist ")),
            _ => "-".into(),
        }).collect::<Vec<_>>().join(" ")
    }
}

fn lobby(c: &mut Client) -> Lobby {
    let told = ask(c, "hello");
    Lobby::read(told.iter().rfind(|t| t.starts_with("room|")).expect("in a lobby"))
}

fn line_up(c: &mut Client) -> String { lobby(c).line_up() }

fn table() -> (Server, Vec<Client>) {
    let ids = [120, 121, 122, 123, 126, 129];
    let names = ["Seto Kaiba", "Seto Kaiba", "Seto Kaiba", "Joey Wheeler", "Mokuba Kaiba", "Bakura"];
    let mut world = World {
        npcs: ids.to_vec(),
        npc_decks: ids.iter().map(|&id| (id, Deck { main: vec![1; 40], ..Deck::default() })).collect(),
        npc_names: ids.iter().zip(names).map(|(&id, n)| (id, n.to_string())).collect(),
        ..World::new((1..=20).collect())
    };
    world.banlists = vec![(3, "Unlimited".into()), (20, "Season 16".into())];
    let server = Server::with_world(world);
    let mut clients: Vec<Client> = (0..5).map(|i| server.join(1001 + i, &format!("Duelist {i}"))).collect();
    for c in &mut clients { assert_eq!(ask(c, "hello"), ["none"]); }
    (server, clients)
}

/// Player 0's lobby, open to all, with the next `n` in it.
fn open_lobby(n: usize) -> (Server, Vec<Client>) {
    let (server, mut c) = table();
    ask(&mut c[0], "new|1");
    let id = lobby(&mut c[0]).id().to_string();
    for x in &mut c[1..=n] { ask(x, &format!("join|{id}")); }
    (server, c)
}

fn tick(server: &Server, secs: u64) { server.hub.lock().unwrap().start_tag_duels(Instant::now() + Duration::from_secs(secs)) }

fn matched(c: &mut Client) -> Option<u32> {
    let m = c.pushed().into_iter().find(|m| m.request() == Some(0x1978))?;
    m.items.iter().find(|i| i.get("name") == Some(&Value::text("duelData")))?.get("duel_id")?.as_u32()
}

#[test]
fn people_join_the_emptier_team_and_the_status_says_what_the_start_waits_for() {
    let (_server, mut c) = open_lobby(0);
    let l = lobby(&mut c[0]);
    assert_eq!((l.line_up().as_str(), l.can, l.status.as_str()), ("0 - - -", false, "The Red team needs a duelist or a computer."));
    let id = l.id().to_string();
    ask(&mut c[1], &format!("join|{id}"));
    let l = lobby(&mut c[1]);
    assert_eq!((l.line_up().as_str(), l.mine(), l.host()), ("0 - 1 -", 2, 0));
    assert_eq!(l.status, "Fill one more seat: a tag duel takes three or four.");
    ask(&mut c[2], &format!("join|{id}"));
    assert_eq!(line_up(&mut c[2]), "0 - 1 2");
    ask(&mut c[3], &format!("join|{id}"));
    assert_eq!(line_up(&mut c[3]), "0 3 1 2");
    assert!(note(&ask(&mut c[4], &format!("join|{id}"))).contains("full"));
    assert_eq!(lobby(&mut c[0]).status, "Waiting for Duelist 3, Duelist 1 and Duelist 2 to press Ready.");
}

/// The login's `lang` (0x1F48): one lobby, its words in each person's own language.
#[test]
fn each_person_reads_the_lobby_in_their_games_language() {
    let (_server, mut c) = open_lobby(0);
    let id = lobby(&mut c[0]).id().to_string();
    let speaks = |c: &mut Client, id: u32, lang: u32| {
        c.send(req_with(0x1F48, &[("lang", Value::U32(lang))]));
        c.send(req_with(0x1F4C, &[("player_id", Value::U32(id))]));
    };
    speaks(&mut c[1], 1002, 2);
    speaks(&mut c[2], 1003, 0);
    speaks(&mut c[3], 1004, 7);
    for x in &mut c[1..=3] { ask(x, &format!("join|{id}")); }
    let waits: Vec<String> = c[..4].iter_mut().map(|x| lobby(x).status).collect();
    assert_eq!(waits[0], "Waiting for Duelist 3, Duelist 1 and Duelist 2 to press Ready.");
    assert_eq!(waits[1], "Warten auf „Bereit“ von Duelist 3, Duelist 1 und Duelist 2.");
    assert!(waits[2].contains("Duelist 2") && waits[2].chars().any(|c| ('ぁ'..='ん').contains(&c)), "{waits:?}");
    assert_eq!(waits[3], waits[0], "a language we have no words in reads English");
    // What one does is told to the other in the other's words.
    let refused = note(&ask(&mut c[1], "npc|1|120"));
    assert!(refused.starts_with("Das kann nur Duelist 0"), "{refused}");
}

/// The connection DLL has the game render each person's faces from it (tools/mod/tag-faces.h).
#[test]
fn each_person_comes_with_their_avatar() {
    let (server, mut c) = open_lobby(1);
    let want = [1001, 1002].map(|id| server.hub.lock().unwrap().avatar_of(id).expect("an avatar"));
    let l = lobby(&mut c[1]);
    for (seat, avatar) in [(0, &want[0]), (2, &want[1])] {
        let hex: String = avatar.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(l.seats[seat][10], hex);
        assert!(avatar.len() >= 82, "all 41 slots: {}", avatar.len());
    }
}

#[test]
fn a_seat_is_taken_by_clicking_it_and_the_computer_there_changes_places() {
    let (_server, mut c) = open_lobby(1);
    ask(&mut c[1], "sit|1");
    assert_eq!(line_up(&mut c[0]), "0 1 - -");
    ask(&mut c[0], "npc|2|122");
    ask(&mut c[1], "ready|1|My Deck");
    assert_eq!(line_up(&mut c[0]), "0 1* (Seto) -");
    // Your partner and the computer change places; whoever moved is not ready any more.
    ask(&mut c[1], "sit|2");
    let l = lobby(&mut c[0]);
    assert_eq!(l.line_up(), "0 (Seto) 1 -");
    assert_eq!(l.seats[1][4], "122", "with its deck");
    assert_eq!(l.seats[2][7], "-", "an opponent's deck stays theirs");
    assert_eq!(lobby(&mut c[1]).seats[2][7], "My Deck");
}

#[test]
fn people_swap_places_only_when_both_agree() {
    let (_server, mut c) = open_lobby(2);
    assert_eq!(line_up(&mut c[0]), "0 - 1 2");
    ask(&mut c[2], "ready|1|Deck");
    assert_eq!(note(&ask(&mut c[0], "sit|3")), "You asked Duelist 2 to swap places.");
    assert_eq!(lobby(&mut c[2]).seats[0][8], "in");
    assert_eq!(lobby(&mut c[0]).seats[3][8], "out");
    assert_eq!(lobby(&mut c[1]).seats[0][8], "-", "nobody else's business");
    ask(&mut c[2], "swap|no");
    assert_eq!(note(&texts(&c[0].pushed())), "Duelist 2 stays on their seat.");
    assert_eq!(line_up(&mut c[0]), "0 - 1 2*");
    ask(&mut c[0], "sit|3");
    ask(&mut c[2], "swap|yes");
    assert_eq!(line_up(&mut c[0]), "2 - 1 0");
    assert_eq!(lobby(&mut c[2]).host(), 3, "the host's place goes with the host");
    // Asking each other is agreeing, and asking again takes it back.
    ask(&mut c[0], "sit|2");
    ask(&mut c[0], "sit|2");
    assert_eq!(lobby(&mut c[1]).seats[3][8], "-");
    ask(&mut c[0], "sit|2");
    ask(&mut c[1], "sit|3");
    assert_eq!(line_up(&mut c[0]), "2 - 0 1");
}

#[test]
fn only_the_host_seats_computers_and_someone_new_takes_the_last_ones_place() {
    let (_server, mut c) = open_lobby(1);
    assert!(note(&ask(&mut c[1], "npc|1|120")).contains("Only Duelist 0"));
    ask(&mut c[0], "npc|1|120");
    ask(&mut c[0], "npc|3|123");
    assert_eq!(note(&ask(&mut c[0], "npc|2|126")), "That seat is taken.");
    assert_eq!(line_up(&mut c[1]), "0 (Seto) 1 (Joey)");
    ask(&mut c[0], "npc|3|129");
    assert_eq!(line_up(&mut c[1]), "0 (Seto) 1 (Bakura)", "another character");
    let id = lobby(&mut c[0]).id().to_string();
    ask(&mut c[2], &format!("join|{id}"));
    assert_eq!(line_up(&mut c[1]), "0 (Seto) 1 2");
    ask(&mut c[0], "clear|1");
    assert_eq!(line_up(&mut c[1]), "0 - 1 2");
    ask(&mut c[0], "clear|3");
    assert!(texts(&c[2].pushed()).iter().any(|t| t == "none"));
    assert_eq!(line_up(&mut c[1]), "0 - 1 -");
    ask(&mut c[0], "clear|0");
    assert_eq!(line_up(&mut c[1]), "0 - 1 -", "not the host");
}

#[test]
fn an_invited_players_seat_is_kept_for_them_and_their_game_shows_the_invitation() {
    let (_server, mut c) = open_lobby(1);
    ask(&mut c[0], "invite|1|Duelist 2");
    assert_eq!(line_up(&mut c[0]), "0 [2] 1 -");
    let told = texts(&c[2].pushed());
    assert_eq!(told.len(), 1);
    assert!(told[0].starts_with("invite|") && told[0].ends_with("|Duelist 0|1"), "{told:?}");
    assert!(note(&ask(&mut c[1], "sit|1")).contains("kept for Duelist 2"));
    assert!(ask(&mut c[2], "hello").iter().any(|t| t.starts_with("invite|")), "a map opened later shows it too");
    ask(&mut c[2], "answer|yes");
    assert_eq!(line_up(&mut c[2]), "0 2 1 -");
    ask(&mut c[0], "invite|3|Duelist 3");
    ask(&mut c[0], "clear|3");
    assert!(texts(&c[3].pushed()).contains(&"noinvite".to_string()));
    assert!(note(&ask(&mut c[3], "answer|yes")).contains("Nobody waits"));
    assert!(note(&ask(&mut c[0], "invite|3|Duelist 1")).contains("is in a tag duel"));
}

#[test]
fn a_start_waits_for_an_invitations_answer() {
    let (_server, mut c) = open_lobby(1);
    ask(&mut c[0], "npc|1|120");
    ask(&mut c[1], "ready|1|Deck");
    assert!(lobby(&mut c[0]).can, "one against two");
    ask(&mut c[0], "invite|-|Duelist 2");
    assert!(!lobby(&mut c[0]).can);
    assert!(note(&ask(&mut c[0], "start|Deck")).contains("Waiting for Duelist 2 to answer"));
    ask(&mut c[2], "answer|no");
    assert_eq!(note(&texts(&c[0].pushed())), "Duelist 2 doesn't join your tag duel.", "said in the lobby: the chat is folded");
    assert!(lobby(&mut c[0]).can, "declined: the seat is free again");
}

#[test]
fn player_information_invites_to_a_free_seat_or_a_new_lobby() {
    let (_server, mut c) = open_lobby(1);
    ask(&mut c[0], "invite|-|Duelist 2");
    assert_eq!(line_up(&mut c[0]), "0 - 1 [2]");
    ask(&mut c[0], "invite|-|Duelist 3");
    assert_eq!(line_up(&mut c[0]), "0 [3] 1 [2]");
    assert!(note(&ask(&mut c[1], "invite|-|Duelist 3")).contains("Only Duelist 0"));
    ask(&mut c[3], "answer|no");
    // In no tag duel: a lobby of one's own, only for whom one asks, without the hall's saved team.
    ask(&mut c[2], "answer|no");
    assert!(note(&ask(&mut c[2], "invite|-|Duelist 1")).contains("is in a tag duel"));
    assert!(ask(&mut c[2], "hello").iter().any(|t| t == "none"), "no lobby is made for nothing");
    ask(&mut c[2], "invite|-|Duelist 3");
    assert_eq!(line_up(&mut c[2]), "2 - [3] -");
}

#[test]
fn the_list_shows_open_lobbies_and_invitations_only() {
    let (_server, mut c) = open_lobby(1);
    let list = |c: &mut Client| ask(c, "list")[0].lines().skip(1).map(str::to_string).collect::<Vec<_>>();
    let id = lobby(&mut c[0]).id().to_string();
    assert_eq!(list(&mut c[2]), [format!("table|{id}|Duelist 0|2|join|20|Duelist 0|Duelist 1|180|Season 16|pDuelist 0|-|pDuelist 1|-")]);
    ask(&mut c[0], "open|0");
    assert!(list(&mut c[2]).is_empty());
    assert!(note(&ask(&mut c[2], &format!("join|{id}"))).contains("isn't open"));
    ask(&mut c[0], "invite|3|Duelist 2");
    assert!(list(&mut c[2])[0].contains("|invited|"));
    assert!(list(&mut c[3]).is_empty());
    let menu = one(c[2].send(req_with(0x17FC, &[])));
    assert_eq!(menu.get("tag_open"), Some(&Value::U32(1)));
}

#[test]
fn an_open_lobby_stays_listed_while_its_host_edits_a_deck() {
    // A player's report (2026-12-28): their open lobby was gone for others whenever they went to Edit Deck.
    let (server, mut c) = open_lobby(0);
    let id = lobby(&mut c[0]).id().to_string();
    tick(&server, 20);
    assert!(texts(&c[0].pushed()).last().unwrap().contains("|away|"), "their lobby screen is closed");
    assert!(ask(&mut c[2], "list")[0].contains(&format!("table|{id}|Duelist 0|1|join|")));
    assert_eq!(one(c[2].send(req_with(0x17FC, &[]))).get("tag_open"), Some(&Value::U32(1)));
    ask(&mut c[2], &format!("join|{id}"));
    assert_eq!(line_up(&mut c[2]), "0? - 2 -");
}

/// Players' reports (2026-12-31): a friend in a lobby of their own (the hall's tile, or back from a duel with the computer)
/// found no way to an open tag duel, and "New tag duel" gave a host their old lobby still closed.
#[test]
fn someone_in_a_lobby_of_their_own_finds_and_joins_an_open_one() {
    let (_server, mut c) = open_lobby(0);
    let id = lobby(&mut c[0]).id().to_string();
    ask(&mut c[2], "new|0");
    assert!(ask(&mut c[2], "list")[0].contains(&format!("table|{id}|Duelist 0|1|join|")));
    let told = ask(&mut c[2], &format!("join|{id}"));
    assert_eq!(Lobby::read(told.last().unwrap()).id(), id, "the room is the last they hear, after their own one's end");
    assert_eq!(line_up(&mut c[0]), "0 - 2 -");
}

#[test]
fn a_new_open_tag_duel_opens_the_lobby_one_leads_already() {
    let (_server, mut c) = table();
    ask(&mut c[0], "new|0");
    assert_eq!(ask(&mut c[2], "list")[0].lines().count(), 1);
    ask(&mut c[0], "new|1");
    assert_eq!(ask(&mut c[2], "list")[0].lines().count(), 2);
    // The other way round it stays as it is: the hall's tile only goes back to it.
    ask(&mut c[0], "new|0");
    assert_eq!(ask(&mut c[2], "list")[0].lines().count(), 2);
}

/// Live 2026-12-24: two strangers joined while the host duelled the computers, took their seats and led the lobby.
#[test]
fn nobody_joins_a_lobby_whose_people_duel_its_computers() {
    let (_server, mut c) = open_lobby(0);
    for (seat, npc) in [(1, 120), (2, 123), (3, 126)] { ask(&mut c[0], &format!("npc|{seat}|{npc}")); }
    let l = lobby(&mut c[0]);
    let (id, line_up) = (l.id().to_string(), l.line_up());
    ask(&mut c[0], "gone");
    assert_eq!(ask(&mut c[2], "list")[0].lines().count(), 1);
    assert_eq!(one(c[2].send(req_with(0x17FC, &[]))).get("tag_open"), Some(&Value::U32(0)));
    assert!(note(&ask(&mut c[2], &format!("join|{id}"))).contains("full, or isn't open"));
    // Back in the lobby, it is as it was, and open again.
    let l = lobby(&mut c[0]);
    assert_eq!((l.host(), l.line_up()), (0, line_up));
    assert_eq!(ask(&mut c[2], "list")[0].lines().count(), 2);
}

#[test]
fn a_start_waits_for_everyones_game_and_makes_one_duel_and_the_lobby_stays() {
    let (server, mut c) = open_lobby(2);
    ask(&mut c[0], "npc|1|120");
    assert!(!note(&ask(&mut c[0], "start|Deck")).is_empty(), "nobody is ready");
    ask(&mut c[1], "ready|1|Deck");
    ask(&mut c[2], "ready|1|Deck");
    assert!(note(&ask(&mut c[1], "start|Deck")).contains("Only Duelist 0"));
    assert!(lobby(&mut c[0]).can);
    ask(&mut c[0], "start|Deck");
    assert_eq!(lobby(&mut c[1]).phase(), "starting");
    ask(&mut c[0], "arrived");
    ask(&mut c[1], "arrived");
    assert!(server.hub.lock().unwrap().tag_plan(1).is_none(), "one game isn't there");
    ask(&mut c[2], "arrived");
    let plan = (1..9).find_map(|d| server.hub.lock().unwrap().tag_plan(d)).expect("a duel");
    assert_eq!(plan.players(), [1001, 1002, 1003]);
    assert!(matches!(plan.seats[1], TagSeat::Computer { npc: 120, .. }));
    let l = lobby(&mut c[0]);
    assert_eq!((l.phase(), l.can), ("duel", false));
    // Everyone is back for the next one once it is over.
    let duel = (1..9).find(|d| server.hub.lock().unwrap().tag_plan(*d).is_some()).unwrap();
    server.hub.lock().unwrap().end_match(duel, None);
    tick(&server, 0);
    let l = lobby(&mut c[1]);
    assert_eq!((l.phase(), l.line_up().as_str()), ("open", "0? (Seto) 1 2?"));
}

#[test]
fn a_game_that_does_not_answer_the_start_stops_it_and_says_who() {
    let (server, mut c) = open_lobby(2);
    ask(&mut c[1], "ready|1|Deck");
    ask(&mut c[2], "ready|1|Deck");
    ask(&mut c[0], "start|Deck");
    ask(&mut c[0], "arrived");
    ask(&mut c[1], "arrived");
    c[0].pushed();
    // They are still heard of while their game is stuck.
    tick(&server, 16);
    let said: Vec<String> = c[0].pushed().iter().filter(|m| m.request() == Some(0x2455)).filter_map(|m| m.items[0].get("chat_str")?.as_str()).collect();
    assert_eq!(said, ["The tag duel didn't start: Duelist 2's game didn't answer."]);
    let l = lobby(&mut c[0]);
    assert_eq!(l.phase(), "open");
    assert!(matched(&mut c[0]).is_none());
    // Its late answer starts nothing.
    ask(&mut c[2], "arrived");
    assert!(matched(&mut c[2]).is_none());
}

#[test]
fn one_against_two_has_twice_the_lp_whichever_seat_they_took() {
    let (server, mut c) = open_lobby(2);
    ask(&mut c[0], "sit|1");
    let l = lobby(&mut c[0]);
    assert_eq!((l.line_up().as_str(), l.lp()), ("- 0 1 2", ["16000", "8000"]));
    assert_eq!(l.seats[1][2], "1", "they lead");
    for i in [1, 2] { ask(&mut c[i], "ready|1|Deck"); }
    assert_eq!(lobby(&mut c[0]).status, "Ready: Blue duels alone, with 16000 LP.");
    ask(&mut c[0], "start|Deck");
    for x in &mut c[..3] { ask(x, "arrived"); }
    let plan = (1..9).find_map(|d| server.hub.lock().unwrap().tag_plan(d)).expect("a duel");
    assert_eq!((plan.seats[0].player(), &plan.seats[1]), (Some(1001), &TagSeat::Nobody));
}

#[test]
fn the_hosts_place_passes_on_when_they_leave_sign_out_or_stay_away() {
    let (server, mut c) = open_lobby(3);
    ask(&mut c[0], "leave");
    assert_eq!(ask(&mut c[0], "hello"), ["none"]);
    let l = lobby(&mut c[1]);
    assert_eq!((l.host(), l.line_up().as_str()), (1, "- 3 1 2"));
    c.remove(3);
    let l = lobby(&mut c[1]);
    assert_eq!((l.host(), l.line_up().as_str()), (2, "- - 1 2"));
    // A lobby screen says it is there every five seconds: nobody here does, so all are away after a while.
    tick(&server, 20);
    let told = texts(&c[1].pushed());
    assert_eq!(Lobby::read(told.last().unwrap()).line_up(), "- - 1? 2?");
    // Hours later nobody came back: the lobby is gone.
    tick(&server, 7200);
    tick(&server, 14400);
    assert_eq!(ask(&mut c[2], "hello").last().unwrap(), "none");
}

#[test]
fn partners_see_each_others_cards_unless_the_host_says_no() {
    let (_server, mut c) = open_lobby(1);
    assert_eq!(lobby(&mut c[1]).room[9], "1", "by default");
    ask(&mut c[1], "ready|1|Deck");
    assert!(note(&ask(&mut c[1], "cards|0")).starts_with("Only Duelist 0"), "the host's to choose");
    // The same again changes nothing; a change is about everyone's own cards, so they say they are ready again.
    ask(&mut c[0], "cards|1");
    assert_eq!(line_up(&mut c[0]), "0 - 1* -");
    ask(&mut c[0], "cards|0");
    let l = lobby(&mut c[1]);
    assert_eq!((l.room[9].as_str(), l.line_up().as_str()), ("0", "0 - 1 -"));
}

#[test]
fn another_banlist_or_another_deck_asks_for_ready_again() {
    let (_server, mut c) = open_lobby(1);
    ask(&mut c[1], "ready|1|Deck");
    ask(&mut c[0], "banlist|3");
    let l = lobby(&mut c[1]);
    assert_eq!((l.room[6].as_str(), l.line_up().as_str()), ("3", "0 - 1 -"));
    ask(&mut c[0], "banlist|99");
    assert_eq!(lobby(&mut c[0]).room[6], "3", "an unknown one");
    ask(&mut c[1], "ready|1|Deck");
    ask(&mut c[1], "deck|Deck");
    assert_eq!(line_up(&mut c[0]), "0 - 1* -");
    ask(&mut c[1], "deck|Other");
    assert_eq!(line_up(&mut c[0]), "0 - 1 -");
    assert_eq!(note(&ask(&mut c[1], "ready|1|")), "Choose your deck first.");
}

#[test]
fn a_lobby_of_ones_own_never_holds_an_auto_duel_or_an_invitation() {
    let (server, mut c) = open_lobby(0);
    ask(&mut c[1], "new|1");
    ask(&mut c[1], "invite|1|Duelist 0");
    ask(&mut c[0], "answer|yes");
    assert_eq!(line_up(&mut c[0]), "1 0 - -", "their own lobby is over");
    ask(&mut c[2], "new|0");
    for i in [2, 3] {
        let join = one(c[i].send(req_with(0x1784, &[("event_id", Value::U32(2))]))).get("join_id").cloned().unwrap();
        c[i].send(req_with(0x1798, &[("event_id", Value::U32(2)), ("join_id", join), ("match_type", Value::U32(1)), ("level", Value::U32(0))]));
    }
    server.settled();
    assert!(matched(&mut c[2]).is_some(), "an ordinary Auto Duel");
}

#[test]
fn nonsense_is_answered_with_nothing_worse_than_a_note() {
    let (_server, mut c) = open_lobby(1);
    for words in ["", "|", "sit|9", "sit|-1", "sit", "npc|1|999999", "npc|x|y", "clear|7", "invite|1|", "invite|9|Duelist 2", "join|", "swap|yes", "arrived",
        "banlist|x", "start", "ready|1", "answer|", "deck", "what|is|this|now", "new|1", "invite|1|Duelist 0"] {
        for x in &mut c[..3] { ask(x, words); }
    }
    assert!(line_up(&mut c[0]).contains('0'));
}

#[test]
fn the_lobby_of_a_duel_against_the_computers_waits_however_long_it_takes() {
    let (server, mut c) = open_lobby(0);
    for (seat, npc) in [(1, 120), (2, 123), (3, 126)] { ask(&mut c[0], &format!("npc|{seat}|{npc}")); }
    ask(&mut c[0], "gone");
    tick(&server, 7200);
    tick(&server, 14400);
    assert_eq!(line_up(&mut c[0]), "0 (Seto) (Joey) (Mokuba)");
    // Back in it: from then on it is forgotten as any other.
    tick(&server, 21600);
    tick(&server, 28800);
    assert_eq!(ask(&mut c[0], "hello").last().unwrap(), "none");
}

#[test]
fn someone_taken_out_is_told_so_on_the_map() {
    let (_server, mut c) = open_lobby(1);
    ask(&mut c[0], "clear|2");
    let told = texts(&c[1].pushed());
    assert!(told.contains(&"none".to_string()), "{told:?}");
    assert_eq!(told.last().unwrap(), "out|Duelist 0 took you out of the tag duel.");
}

/// The duel's flags (the cockpit's countryFlag, 0x501F40): a country's place in the client's table, a character's series.
#[test]
fn the_lobby_tells_each_duelists_flag() {
    let mut world = World { npcs: vec![120], npc_names: [(120, "Seto Kaiba".to_string())].into(), ..World::new((1..=20).collect()) };
    world.npc_decks = [(120, Deck { main: vec![1; 40], ..Deck::default() })].into();
    world.countries = vec!["AL".into(), "FR".into(), "GB".into()];
    world.npc_series = [(120, 2)].into();
    let server = Server::with_world(world);
    let mut c = server.join(1001, "Duelist 0"); // an English client's flag: GB
    ask(&mut c, "new|1");
    ask(&mut c, "npc|2|120");
    let l = lobby(&mut c);
    assert_eq!((l.seats[0][9].as_str(), l.seats[2][6].as_str()), ("3", "203"));
}

/// A tag duel made in the chat (`tagduel`) becomes a lobby once its screen is open: it named no banlist there, and its
/// duel had the server's all the same.
#[test]
fn a_tag_duel_from_the_chat_names_its_banlist_in_the_lobby() {
    let (server, mut c) = table();
    server.hub.lock().unwrap().set_settings(server.world.settings.clone());
    let say = |c: &mut Client, text: &str| c.send(req_with(0x2134, &[("chat_type", Value::U32(0)), ("to_name", Value::text("Server")), ("chat_str", Value::text(text))]));
    ask(&mut c[1], "new|1");
    let usual = lobby(&mut c[1]).room[6].clone();
    assert_ne!(usual, "0");
    say(&mut c[0], "tagduel against Seto Kaiba");
    assert_eq!(lobby(&mut c[0]).room[6], usual);
    // One chosen there stays when the screen opens again.
    ask(&mut c[0], "banlist|3");
    assert_eq!(lobby(&mut c[0]).room[6], "3");
}
