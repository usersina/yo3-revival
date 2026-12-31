//! Chat commands (#63 banlist, #58 draw, #55 where, #73 pack, #44 report). The game keeps its own `/` commands and answers an
//! unknown one itself ("That command is not available."), but `/p NAME MESSAGE` goes to the server as a whisper
//! (`chat_type` 0, `to_name`, `chat_str`; seen live): the server is the player "Server". A chat room line that starts
//! with `!` and a command's name is one too. Each is answered to the sender alone, as lines in their chat window.
mod common;

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::{Arc, Mutex};

use common::{Client, Server, one, req, req_with};
use yo3_data::Regulation;
use yo3_proto::{Message, Packet, Value};
use yo3_server::accounts::Directory;
use yo3_server::api::{Api, Op};
use yo3_server::front::{Deck, World};
use yo3_server::logins::{self, Login, Registration, Role};
use yo3_server::reports::{Reports, Status};
use yo3_server::shop::PackList;
use yo3_server::sources::{CardSource, Kind};
use yo3_server::translate::CardStats;

/// Rows 1-100 are cards with Konami ids 1001-1100 named "Card 1001"...; banlist 3 "Unlimited" is open, 5 "Season 16"
/// forbids 1003 (the starter deck's third card), 20 "Season 17" forbids 1004. The server's login banlist is Season 16.
fn world() -> World {
    let stats = |row: u16| CardStats { cid: 1000 + row, atk: 0, def: 0, level: 4, attribute: 1, race: 1 };
    let reg = |id, lists: [Vec<u16>; 4]| Regulation { id, kind: 0, status: 0, name_id: 0, lists, default_limit: 3, record: Message::record() };
    let banlists: Vec<(u32, String)> = vec![(3, "Unlimited".into()), (5, "Season 16".into()), (20, "Season 17".into())];
    let settings = yo3_server::settings::Live::open(None, banlists.clone()).unwrap();
    settings.set("login-regulation", "Season 16").unwrap();
    let starter = Deck { id: 1, name: "Starter Deck".into(), main: (1..=20).chain(1..=20).collect(), extra: vec![], side: vec![], protector: 0 };
    World {
        card_rows: 100,
        starter_deck: Some(starter),
        cards: (1..=100).map(|row| (row, stats(row))).collect::<HashMap<_, _>>(),
        card_names: (1..=100).map(|row| (1000 + row, format!("Card {}", 1000 + row))).collect(),
        regulations: [reg(3, Default::default()), reg(5, [vec![1003], vec![], vec![], vec![]]), reg(20, [vec![1004], vec![], vec![], vec![]])]
            .into_iter().map(|r| (r.id, r)).collect(),
        banlists,
        settings: Arc::new(settings),
        card_sources: vec![
            CardSource { kind: Kind::Pack, name: "Booster Pack 3".into(), cards: [1007, 1008].into() },
            CardSource { kind: Kind::TradePool, name: "Blister's Trade Card (cards from Booster Packs 1-14)".into(), cards: [1007].into() },
            CardSource { kind: Kind::Rental, name: "Blister's Rental".into(), cards: [1008].into() },
        ],
        pack_lists: vec![
            PackList::new(3, "Booster Pack 3".into(), String::new(), &[vec![1, 2], vec![7], vec![8]], |row| Some(format!("Card {}", 1000 + row))),
            PackList::new(4, "Booster Pack 4".into(), String::new(), &[vec![9]], |row| Some(format!("Card {}", 1000 + row))),
        ],
        npcs: vec![124],
        ..World::new(vec![3, 5, 20])
    }
}

fn directory() -> Arc<Mutex<Directory>> {
    Arc::new(Mutex::new(Directory::new(vec!["Yugi".into()])))
}

fn addr(n: u8) -> IpAddr {
    IpAddr::V4(Ipv4Addr::new(10, 0, 0, n))
}

/// A line the real client sends for `/p Server TEXT` (seen live): a whisper in one tag-10 item.
fn whisper(to: &str, text: &str) -> Packet {
    let body = Message { tag: 10, fields: vec![("chat_str".into(), Value::text(text)), ("chat_type".into(), Value::U32(0)), ("to_name".into(), Value::text(to))], items: vec![] };
    Packet::Message(Message::reply(0x2134).item(body))
}

fn say(room: u32, text: &str) -> Packet {
    let body = Message { tag: 10, fields: vec![("chat_str".into(), Value::text(text)), ("chat_type".into(), Value::U32(1)), ("to_id".into(), Value::U32(room))], items: vec![] };
    Packet::Message(Message::reply(0x2134).item(body))
}

/// What the server answered: the lines of its notes, after the 0x2456 success.
fn answer(replies: &[Message]) -> Vec<String> {
    assert_eq!(replies[0].request(), Some(0x2456), "send success first: {replies:?}");
    replies[1..].iter().map(|m| {
        assert_eq!(m.request(), Some(0x2455));
        assert_eq!(m.items[0].get("pname").and_then(Value::as_str).as_deref(), Some("Server"));
        m.items[0].get("chat_str").and_then(Value::as_str).unwrap()
    }).collect()
}

fn ask(c: &mut Client, text: &str) -> String {
    answer(&c.send(whisper("Server", text))).join("\n")
}

fn login_regulation(c: &mut Client) -> u32 {
    let r = c.send(req_with(0x1F48, &[("lang", Value::U32(1))])).remove(0);
    assert_eq!(r.request(), Some(0x2201));
    r.get("regulation_id").and_then(Value::as_u32).unwrap()
}

#[test]
fn a_whisper_to_the_server_is_answered_to_the_sender_alone() {
    let s = Server::with_world(world());
    let d = directory();
    let (mut a, mut b) = (s.join_from(&d, addr(1)), s.join_from(&d, addr(2)));
    let text = ask(&mut a, "help");
    for command in ["banlist", "draw", "where", "pack", "report"] {
        assert!(text.contains(command), "{command} in the help: {text}");
    }
    assert!(ask(&mut a, "nonsense").contains("banlist"), "an unknown command gets the help");
    assert!(ask(&mut a, "/help").contains("report"), "a leading / is allowed");
    assert!(b.pushed().is_empty(), "nobody else hears");
    // A line in a chat room starting with ! and a command's name is a command too; the room hears nothing.
    a.send(req_with(0x2136, &[("room_id", Value::U32(1))]));
    b.send(req_with(0x2136, &[("room_id", Value::U32(1))]));
    b.pushed();
    assert!(answer(&a.send(say(1, "!help"))).join(" ").contains("banlist"));
    assert!(b.pushed().is_empty());
    // Anything else is ordinary chat: "!" alone doesn't make a command.
    let r = a.send(say(1, "!lol that was close"));
    assert_eq!((r[0].request(), r[1].request()), (Some(0x2456), Some(0x2455)));
    assert_eq!(r[1].items[0].get("pname").and_then(Value::as_str).as_deref(), Some("Yugi"));
    assert_eq!(b.pushed().len(), 1);
}

/// The `REVIVAL_BANLIST` pushes (0x7A15) the connection DLL got: their `revival_regulation`.
fn banlist_pushes(c: &mut Client) -> Vec<u32> {
    c.pushed().iter().filter(|m| m.request() == Some(0x7A15)).filter_map(|m| m.get("revival_regulation").and_then(Value::as_u32)).collect()
}

#[test]
fn a_players_banlist_is_for_their_npc_duels_and_changes_at_once() {
    // #77: the login banlist (0x219A/0x2201 regulation_id) is always the server's: Auto Duel and "Latest Regulation"
    // use it. A player's own choice (`banlist NAME`, or Edit Deck's Change Regulations through the DLL) is for their NPC
    // duels: kept for the account and pushed to the DLL at once (REVIVAL_BANLIST {revival_regulation}, 0 the server's),
    // and at every login after 0x2201. No log-in again.
    let s = Server::with_world(world());
    let d = directory();
    let mut c = s.join_from(&d, addr(1));
    let user = d.lock().unwrap().account_for(addr(1)).user_id;
    let login = c.send(req_with(0x1F48, &[("lang", Value::U32(1))]));
    assert_eq!(login[0].get("regulation_id"), Some(&Value::U32(5)));
    assert_eq!(login.iter().filter(|m| m.request() == Some(0x7A15)).filter_map(|m| m.get("revival_regulation").cloned()).collect::<Vec<_>>(),
        [Value::U32(0)], "the DLL told, after the login's replies: none of its own");
    assert_eq!(login.last().and_then(Message::request), Some(0x7A15));
    let shown = ask(&mut c, "banlist");
    assert!(shown.contains("Season 16 (the server's)") && shown.contains("Unlimited") && shown.contains("Season 17"), "{shown}");

    let done = ask(&mut c, "banlist unlimited");
    assert!(done.contains("computer is now Unlimited") && done.contains("Auto Duel always uses the server's, Season 16"), "{done}");
    let pushed = c.pushed();
    assert_eq!(pushed.iter().filter(|m| m.request() == Some(0x7A15)).filter_map(|m| m.get("revival_regulation").cloned()).collect::<Vec<_>>(),
        [Value::U32(3)], "the DLL told at once");
    // The NPC roster again, each NPC with it: the game's deck check before an NPC duel reads it there (0x4A0E90).
    let roster = pushed.iter().find(|m| m.request() == Some(0x2711)).expect("the roster pushed");
    assert!(roster.items.iter().all(|i| i.get("regulation_id") == Some(&Value::U32(3))), "{roster:?}");
    let polled = c.send(req(0x2710));
    assert!(polled[0].items.iter().all(|i| i.get("regulation_id") == Some(&Value::U32(3))));
    assert_eq!(polled.iter().map(Message::request).collect::<Vec<_>>(), [Some(0x2711), Some(0x7A15), Some(0x7A1A)], "the banlist again once the player is in");
    assert_eq!(d.lock().unwrap().account_of(user).unwrap().banlist, Some(3));
    assert!(ask(&mut c, "banlist").contains("Unlimited (your choice; Auto Duel uses Season 16)"));
    // Names the way login-regulation reads them: any case, or an id; the server's own is no choice of one's own.
    assert!(ask(&mut c, "banlist SEASON 17").contains("now Season 17"));
    assert_eq!(d.lock().unwrap().account_of(user).unwrap().banlist, Some(20));
    ask(&mut c, "banlist season 16");
    assert_eq!(d.lock().unwrap().account_of(user).unwrap().banlist, None);
    ask(&mut c, "banlist 3");
    banlist_pushes(&mut c);
    // An unknown name is refused, and what was kept stays.
    let refused = ask(&mut c, "banlist season 99");
    assert!(refused.contains("no banlist") && refused.contains("Unlimited"), "{refused}");
    assert_eq!(d.lock().unwrap().account_of(user).unwrap().banlist, Some(3));

    // Edit Deck's Change Regulations, confirmed (the DLL's REVIVAL_BANLIST {regulation_id}): kept, pushed back, said.
    let r = c.send(req_with(0x7A15, &[("regulation_id", Value::U32(20))]));
    assert!(r.is_empty(), "no reply: {r:?}");
    assert_eq!(d.lock().unwrap().account_of(user).unwrap().banlist, Some(20));
    let pushed = c.pushed();
    assert!(pushed.iter().any(|m| m.request() == Some(0x7A15) && m.get("revival_regulation") == Some(&Value::U32(20))));
    assert!(pushed.iter().any(|m| m.items.iter().any(|i| i.get("chat_str").and_then(Value::as_str).is_some_and(|t| t.contains("now Season 17")))));
    // An unknown id is ignored.
    c.send(req_with(0x7A15, &[("regulation_id", Value::U32(99))]));
    assert_eq!(d.lock().unwrap().account_of(user).unwrap().banlist, Some(20));

    // The next login: the server's banlist, and the player's own pushed after it.
    let mut again = s.join_saved(&d, user);
    let auth = one(again.send(req(0x1F47)));
    assert_eq!((auth.request(), auth.get("regulation_id")), (Some(0x219A), Some(&Value::U32(5))));
    let login = again.send(req_with(0x1F48, &[("lang", Value::U32(1))]));
    assert_eq!(login[0].get("regulation_id"), Some(&Value::U32(5)));
    assert!(login.iter().any(|m| m.request() == Some(0x7A15) && m.get("revival_regulation") == Some(&Value::U32(20))));
    // `default` goes back to the server's.
    assert!(ask(&mut again, "banlist default").contains("computer is now Season 16"));
    assert_eq!(d.lock().unwrap().account_of(user).unwrap().banlist, None);
    // Another account is unaffected.
    assert_eq!(login_regulation(&mut s.join_from(&d, addr(2))), 5);
}

#[test]
fn a_banlist_the_client_no_longer_has_falls_back_to_the_servers() {
    let s = Server::with_world(world());
    let d = directory();
    let user = d.lock().unwrap().account_for(addr(1)).user_id;
    d.lock().unwrap().set_banlist_of(user, Some(99)).unwrap();
    assert_eq!(login_regulation(&mut s.join_saved(&d, user)), 5);
}

fn npc_duel(c: &mut Client) -> u32 {
    let rule = Message::record().with("cpu_id", Value::U32(124)).with("match_type", Value::U32(4));
    let duel = Message::reply(0x17AC).with("event_id", Value::U32(1)).with("join_id", Value::U32(1)).item(rule);
    one(c.send(Packet::Message(duel))).get("duel_id").and_then(Value::as_u32).unwrap()
}

fn pick(c: &mut Client, duel_id: u32, name: &str, main: &[u16]) -> u32 {
    let deck = Message::deck().with("deck_name", Value::text(name)).with("main", Value::u16_be_array(main))
        .with("extra", Value::u16_be_array(&[])).with("side", Value::u16_be_array(&[]));
    let Packet::Message(m) = req_with(0x1F4F, &[("duel_id", Value::U32(duel_id)), ("event_id", Value::U32(0)), ("update_type", Value::U32(1))]) else { unreachable!() };
    // The answer, then perhaps the duel's banlist in the chat (0x2455).
    let replies = c.send(Packet::Message(m.item(deck)));
    assert!(replies[1..].iter().all(|r| r.request() == Some(0x2455)), "{replies:?}");
    replies[0].request().unwrap()
}

#[test]
fn select_deck_follows_the_banlist_the_npc_duel_names() {
    // An NPC duel's request (0x17AC) names its banlist: the connection DLL makes the game's NPC screen put the player's
    // own there (#77), and the server checks the deck against it. A request with none (a game without the DLL's change)
    // is checked against the server's.
    let s = Server::with_world(world());
    let d = directory();
    let starter: Vec<u16> = (1..=20).chain(1..=20).collect();
    // Under Season 16 the starter deck's third card is forbidden: refused (0x22CB). Under Unlimited it is accepted.
    let mut c = s.join_from(&d, addr(1));
    let id = npc_duel(&mut c);
    assert_eq!(pick(&mut c, id, "Mine", &starter), 0x22CB);
    ask(&mut c, "banlist unlimited");
    let id = npc_duel_under(&mut c, 3);
    assert_eq!(pick(&mut c, id, "Mine", &starter), 0x22CA, "at once, no log-in again");
}

#[test]
fn each_character_duels_to_its_own_music() {
    // The client plays an NPC duel's opening track by its duel_id: BGM 0x14 + duel_id % 8 (`0x4A1C89`, DUEL_NPC4 to
    // DUEL_NPC11). The server picks the id so a character always duels to the same track: its slot's, slot % 8.
    let s = Server::with_world(world());
    let d = directory();
    let mut c = s.join_from(&d, addr(1));
    let duel = |c: &mut Client, cpu_id: u32| {
        let rule = Message::record().with("cpu_id", Value::U32(cpu_id)).with("match_type", Value::U32(4));
        let m = Message::reply(0x17AC).with("event_id", Value::U32(1)).with("join_id", Value::U32(1)).item(rule);
        one(c.send(Packet::Message(m))).get("duel_id").and_then(Value::as_u32).unwrap()
    };
    // cpu_id = 120 + slot * 3 + level: Seto Kaiba (slot 1) at each level, Dartz (slot 25), slot 10.
    let kaiba = [duel(&mut c, 123), duel(&mut c, 124), duel(&mut c, 125), duel(&mut c, 123)];
    assert!(kaiba.iter().all(|id| id % 8 == 1), "{kaiba:?}");
    assert!(kaiba.windows(2).all(|w| w[1] > w[0]), "new ids each time: {kaiba:?}");
    assert_eq!(duel(&mut c, 120 + 25 * 3) % 8, 25 % 8);
    assert_eq!(duel(&mut c, 120 + 10 * 3 + 2) % 8, 10 % 8);
    // A duel with no computer (Create Duel) keeps the next id.
    let next = duel(&mut c, 120 + 10 * 3) + 1;
    let create = Message::record().with("status", Value::U32(0)).with("match_type", Value::U32(1));
    let m = Message::reply(0x17AC).with("event_id", Value::U32(0)).with("join_id", Value::U32(1)).item(create);
    assert_eq!(one(c.send(Packet::Message(m))).get("duel_id").and_then(Value::as_u32), Some(next));
}

fn npc_duel_under(c: &mut Client, regulation: u32) -> u32 {
    let rule = Message::record().with("cpu_id", Value::U32(124)).with("match_type", Value::U32(4)).with("regulation_id", Value::U32(regulation));
    let duel = Message::reply(0x17AC).with("event_id", Value::U32(1)).with("join_id", Value::U32(1)).item(rule);
    one(c.send(Packet::Message(duel))).get("duel_id").and_then(Value::as_u32).unwrap()
}

fn auto_match(c: &mut Client) -> Vec<Message> {
    let join = one(c.send(req_with(0x1784, &[("event_id", Value::U32(2))])));
    let join_id = join.get("join_id").and_then(Value::as_u32).unwrap();
    c.send(req_with(0x1798, &[("event_id", Value::U32(2)), ("join_id", Value::U32(join_id)), ("match_type", Value::U32(1)), ("level", Value::U32(0))]))
}

#[test]
fn auto_duel_pairs_players_whatever_their_own_banlists() {
    // #77: everyone logs in with the server's banlist, which the game checks Auto Duel decks against, so the queue is one:
    // a player's own banlist (for NPC duels) doesn't split it.
    let s = Server::with_world(World { duel_server: ("10.0.0.5".into(), 4321), ..world() });
    let d = directory();
    let ua = d.lock().unwrap().account_for(addr(1)).user_id;
    let ub = d.lock().unwrap().account_for(addr(2)).user_id;
    d.lock().unwrap().set_banlist_of(ua, Some(3)).unwrap();
    let (mut a, mut b) = (s.join_saved(&d, ua), s.join_saved(&d, ub));
    auto_match(&mut a);
    auto_match(&mut b);
    s.settled();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    let (mut got_a, mut got_b) = (false, false);
    while std::time::Instant::now() < deadline && !(got_a && got_b) {
        got_a |= a.pushed().iter().any(|m| m.request() == Some(0x1978));
        got_b |= b.pushed().iter().any(|m| m.request() == Some(0x1978));
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(got_a && got_b, "an Unlimited chooser and a Season 16 player are matched");
}

#[test]
fn draw_deals_cards_from_the_newest_deck() {
    let s = Server::with_world(world());
    let d = directory();
    let mut c = s.join_from(&d, addr(1));
    // Before any upload it draws from the starter deck (rows 1-20: "Card 1001"-"Card 1020").
    let starter = ask(&mut c, "draw5");
    assert!(starter.starts_with("Draw 5 from \"Starter Deck\" (40 cards): "), "{starter}");
    let names = |text: &str, from: &str| -> Vec<String> {
        text.split_once(from).unwrap().1.split(',').map(|n| n.trim().to_string()).collect()
    };
    let hand = names(&starter, "): ");
    assert_eq!(hand.len(), 5);
    assert!(hand.iter().all(|n| n.strip_prefix("Card 10").and_then(|r| r.parse::<u32>().ok()).is_some_and(|r| (1..=20).contains(&r))), "{hand:?}");

    // A deck the player picked is the newest (the cards it holds must be owned, and legal: Unlimited here).
    s.world.settings.set("login-regulation", "Unlimited").unwrap();
    let user = d.lock().unwrap().account_for(addr(1)).user_id;
    let mut c = s.join_saved(&d, user);
    let mine: Vec<u16> = (1..=20).rev().chain((1..=20).rev()).collect();
    let id = npc_duel(&mut c);
    assert_eq!(pick(&mut c, id, "Mine", &mine), 0x22CA);
    let seven = ask(&mut c, "draw 7");
    assert!(seven.starts_with("Draw 7 from \"Mine\" (40 cards): "), "{seven}");
    let hand = names(&seven, "): ");
    assert_eq!(hand.len(), 7);
    assert!(hand.iter().all(|n| (1001..=1020).contains(&n.strip_prefix("Card ").and_then(|r| r.parse::<u32>().ok()).unwrap())), "{hand:?}");
    // By (part of) a name, even an older deck, and `!draw5` from a chat room; a number is capped.
    assert!(ask(&mut c, "draw 5 starter").contains("\"Starter Deck\""));
    assert!(ask(&mut c, "draw 99").starts_with("Draw 10 from"));
    assert!(ask(&mut c, "draw5 nothing like it").contains("no deck named like"));
    // Random: ten draws are not all the same hand.
    let hands: std::collections::HashSet<String> = (0..10).map(|_| ask(&mut c, "draw5")).collect();
    assert!(hands.len() > 1);
}

#[test]
fn where_lists_the_places_a_card_comes_from() {
    let s = Server::with_world(world());
    let mut c = s.join(1001, "Yugi");
    let two = ask(&mut c, "where card 1007");
    assert_eq!(two, "Card 1007: Booster Pack 3; Blister's Trade Card (cards from Booster Packs 1-14)", "any case, a part of the name");
    assert_eq!(ask(&mut c, "where CARD 1008"), "Card 1008: Booster Pack 3; Blister's Rental");
    assert!(ask(&mut c, "where card 1009").contains("no normal route"));
    assert!(ask(&mut c, "where card 10").contains("Be more specific"), "many cards match: a few are named");
    assert!(ask(&mut c, "where zzz").contains("No card is named like"));
    assert!(ask(&mut c, "where").starts_with("Usage"));
}

/// Card tags (`card_tags.rs`): `tag CARD TAG` on a card the player owns, several per card, Ace (a monster) and Trump one
/// card each, `untag`, and `tags` listing them; the starter deck's rows 1-20 are owned, Card 1013 is a Spell.
#[test]
fn tag_puts_several_tags_on_owned_cards_and_ace_and_trump_move() {
    let s = Server::with_world(World { card_kinds: [(1013, 13)].into(), ..world() });
    let mut c = s.join(1001, "Yugi");
    assert_eq!(ask(&mut c, "tags"), "You have no tagged cards. Tag one: tag CARD destiny (or ace, trump, a-d).");
    assert_eq!(ask(&mut c, "tag card 1001 destiny"), "Card 1001 now has Destiny.");
    assert_eq!(ask(&mut c, "tag Card 1001 b"), "Card 1001 now has Destiny, Tag B.", "several tags on one card");
    assert_eq!(ask(&mut c, "tag card 1001"), "Card 1001: Destiny, Tag B.");
    assert_eq!(ask(&mut c, "tag card 1001 destiny"), "Card 1001 already has Destiny, Tag B.");
    assert_eq!(ask(&mut c, "tag card 1002 ace"), "Card 1002 now has Ace.");
    assert_eq!(ask(&mut c, "tag card 1005 ace"), "Card 1005 now has Ace.\nAce moved from Card 1002: a player has one.");
    assert_eq!(ask(&mut c, "tag card 1013 ace"), "Ace is a monster, and Card 1013 isn't one. Trump can be any card.");
    assert_eq!(ask(&mut c, "tag card 1013 trump"), "Card 1013 now has Trump.");
    assert!(ask(&mut c, "tag card 1050 destiny").starts_with("You don't own"), "not in the collection");
    assert!(ask(&mut c, "tag zzz destiny").starts_with("No card is named"));
    assert!(ask(&mut c, "tag card 10 destiny").contains("Be more specific"));
    assert!(ask(&mut c, "tag destiny").starts_with("Usage"));
    assert_eq!(ask(&mut c, "tags"), "Destiny (1): Card 1001\nAce (1): Card 1005\nTrump (1): Card 1013\nTag B (1): Card 1001");
    assert_eq!(ask(&mut c, "untag card 1001 destiny"), "Card 1001 now has Tag B.");
    assert_eq!(ask(&mut c, "untag card 1001"), "Card 1001 now has no tags.");
    assert_eq!(ask(&mut c, "!tags"), "Ace (1): Card 1005\nTrump (1): Card 1013", "a ! line in a room works too");
}

/// Ace and Trump in duels: the player's record carries them as `ace_monster` and `trump_card`, the card's first CARD_Prop
/// row (0x409020 reads them from each side's PlayerData; 0x514E5C plays the ace's own summon effect 0x21, 0x514A15 the
/// surprise when either leaves). Their own record (0x2CEE -> 0x2CF3, copied into the duel's side 0) and the opponent's
/// vsPlayerData (0x1978, 0x4A2D30) both have them, and a change reaches both without signing in again.
#[test]
fn ace_and_trump_go_into_the_players_record_and_the_opponents() {
    let s = Server::with_world(World { card_kinds: [(1013, 13)].into(), ..world() });
    let mut c = s.join(1001, "Yugi");
    let own = |c: &mut Client| one(c.send(req(0x2CEE))).items[0].clone();
    let sig = |m: &Message| (m.get("ace_monster").and_then(Value::as_u32), m.get("trump_card").and_then(Value::as_u32));
    assert_eq!(sig(&own(&mut c)), (None, None), "nothing tagged: absent (the client reads 0)");
    ask(&mut c, "tag card 1005 ace");
    ask(&mut c, "tag card 1013 trump");
    assert_eq!(sig(&own(&mut c)), (Some(5), Some(13)));
    ask(&mut c, "untag card 1005 ace");
    assert_eq!(sig(&own(&mut c)), (None, Some(13)), "an Ace taken off leaves the record");
    ask(&mut c, "tag card 1002 ace");
    let mut k = s.join(1002, "Kaiba");
    let auto = |c: &mut Client| {
        let join = one(c.send(req_with(0x1784, &[("event_id", Value::U32(2))])));
        let join_id = join.get("join_id").cloned().expect("join_id");
        c.send(req_with(0x1798, &[("event_id", Value::U32(2)), ("join_id", join_id), ("match_type", Value::U32(1)), ("level", Value::U32(0))]))
    };
    auto(&mut c);
    auto(&mut k);
    s.settled();
    let start = std::time::Instant::now();
    let mut pushed = k.pushed();
    while !pushed.iter().any(|m| m.request() == Some(0x1978)) && start.elapsed() < std::time::Duration::from_secs(3) {
        std::thread::sleep(std::time::Duration::from_millis(20));
        pushed.extend(k.pushed());
    }
    let push = pushed.iter().find(|m| m.request() == Some(0x1978)).expect("the match");
    let vs = push.items.iter().find(|i| i.get("name").and_then(Value::as_str).as_deref() == Some("vsPlayerData")).expect("vsPlayerData");
    assert_eq!(sig(vs), (Some(2), Some(13)), "Kaiba's opponent's Ace and Trump");
}

/// #73: before buying, `pack NAME` lists every card of a pack, rarest first, at the shop's price; `pack` lists the packs.
#[test]
fn pack_lists_a_packs_cards_by_rarity() {
    let s = Server::with_world(world());
    let mut c = s.join(1001, "Yugi");
    let three = ask(&mut c, "pack booster pack 3");
    assert_eq!(three, "Booster Pack 3 (100 BP for 5 cards):\nSuper Rare: Card 1008\nRare: Card 1007\nCommon: Card 1001, Card 1002\n\
        Every card is on the Packs page: Main Menu, Leaderboard, then Packs in the bar.", "an exact name, any case");
    assert!(ask(&mut c, "pack").starts_with("Packs: Booster Pack 3, Booster Pack 4"), "the list");
    assert!(ask(&mut c, "pack booster").contains("2 packs match"), "a part of two names");
    assert!(ask(&mut c, "!pack 4").contains("Common: Card 1009"), "one match");
    assert!(ask(&mut c, "pack zzz").contains("No pack is named like"));
    // A tier too long for the chat window is counted, and the page lists it.
    let mut big = world();
    big.pack_lists = vec![PackList::new(9, "Beginner's Pack".into(), String::new(), &[(1..=40).collect(), vec![50]], |row| Some(format!("Card {}", 1000 + row)))];
    let s = Server::with_world(big);
    let mut c = s.join(1001, "Yugi");
    let beginner = ask(&mut c, "pack beginner");
    assert!(beginner.contains("Rare: Card 1050\nCommon: 40 cards (see the Packs page)") && !beginner.contains("Card 1001"), "{beginner}");
}

fn report_world() -> (Server, Arc<Mutex<Directory>>) {
    let s = Server::with_world(world());
    let d = Arc::new(Mutex::new(Directory::new(vec!["Yugi".into()])));
    (s, d)
}

#[test]
fn a_report_reaches_the_staff_with_a_limit_per_sender() {
    let (s, d) = report_world();
    let (mut a, mut b) = (s.join_from(&d, addr(1)), s.join_from(&d, addr(2)));
    // A player is found by name wherever they are, even offline, ignoring case.
    let other = d.lock().unwrap().account_for(addr(2)).user_id;
    d.lock().unwrap().create_player(other, 1, "Joey").unwrap();
    // A name with a space, as the dashboard could give one before names were letters and digits only.
    let joey = d.lock().unwrap().player_id_named("Joey").unwrap();
    d.lock().unwrap().update_player(joey, |p| p.name = "Joey Wheeler".into()).unwrap();
    let said = ask(&mut a, "report kaiba swears at everyone");
    // Both accounts' first player is "Yugi" in this fixture: the second one is renamed by the directory ("Yugi2").
    assert!(said.contains("No player is named"), "{said}");
    let names: Vec<String> = d.lock().unwrap().entries().flat_map(|(_, _, a)| a.players.iter().map(|p| p.name.clone()).collect::<Vec<_>>()).collect();
    assert!(names.contains(&"Yugi".to_string()) && names.contains(&"Joey Wheeler".to_string()), "{names:?}");

    assert!(ask(&mut a, "report \"joey wheeler\" cheats in duels").contains("sent to the staff (#1)"));
    assert!(ask(&mut a, "report Joey Wheeler spams the chat").contains("sent to the staff (#2)"), "the longest name that is a player's");
    assert!(ask(&mut a, "report Joey").contains("Usage") || ask(&mut a, "report Joey").contains("No player"), "a reason is needed");
    assert!(ask(&mut a, "report Yugi because").contains("can't report yourself"));
    assert!(b.pushed().is_empty(), "the reported player is not told");
    let list = s.hub.lock().unwrap().reports.list(None, 10).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!((list[1].reporter.as_str(), list[1].target.as_str(), list[1].reason.as_str(), list[1].status), ("Yugi", "Joey Wheeler", "cheats in duels", Status::Open));

    // The limit is per sender per hour (5 by default); the others still report.
    for n in 3..=5 {
        assert!(ask(&mut a, &format!("report \"Joey Wheeler\" again {n}")).contains(&format!("(#{n})")));
    }
    let limited = ask(&mut a, "report \"Joey Wheeler\" once more");
    assert!(limited.contains("5 reports in the last hour"), "{limited}");
    assert_eq!(s.hub.lock().unwrap().reports.list(None, 10).unwrap().len(), 5);
    assert!(ask(&mut b, "report Yugi he is rude").contains("sent to the staff (#6)"));
}

#[test]
fn reports_can_be_turned_off() {
    let (s, d) = report_world();
    let mut a = s.join_from(&d, addr(1));
    s.world.settings.set("report-limit", "0").unwrap();
    assert!(ask(&mut a, "report Joey rude").contains("turned off"));
}

fn staff(hub: &Arc<Mutex<yo3_server::front::Hub>>, dir: Option<&std::path::Path>) -> (Api, Arc<Mutex<Directory>>) {
    logins::use_fast_hashing();
    let mut d = Directory::new(vec!["Yugi".into()]);
    let hash = logins::hash_password_now("LongPassword123").unwrap();
    d.register(Login::new("Croquet", hash.clone(), "RECOVERY_ONE".into()), None, Registration::Open).unwrap();
    d.set_role("Croquet", Role::Moderator).unwrap();
    d.register(Login::new("Plain", hash, "RECOVERY_TWO".into()), None, Registration::Open).unwrap();
    let d = Arc::new(Mutex::new(d));
    let mut api = Api::new(d.clone(), Arc::new(yo3_server::settings::Live::open(None, vec![]).unwrap()), dir.map(|p| p.to_path_buf()), Default::default(), "server");
    api.hub = Some(hub.clone());
    (api, d)
}

#[test]
fn a_moderator_lists_and_handles_reports_and_it_is_audited() {
    let s = Server::with_world(world());
    {
        let mut hub = s.hub.lock().unwrap();
        hub.reports.add((1, "Yugi"), (2, "Kaiba"), "cheats", 5).unwrap();
        hub.reports.add((1, "Yugi"), (3, "Joey"), "rude", 5).unwrap();
    }
    let (api, _) = staff(&s.hub, None);
    let moderator = Some(Role::Moderator);
    let listed = api.apply_as(&Op::Reports { status: Some("open".into()), limit: None }, "Croquet", "panel", moderator).unwrap();
    assert_eq!((listed["open"].as_u64(), listed["reports"].as_array().unwrap().len()), (Some(2), 2));
    assert_eq!(listed["reports"][0]["target"], "Joey", "newest first");
    assert_eq!(listed["reports"][0]["status"], "open");
    assert!(listed["message"].as_str().unwrap().contains("Yugi -> Joey"));

    // A player (no staff role) may not; a moderator may.
    let handle = |id, status: &str| Op::HandleReport { id, status: status.into(), note: "warned".into() };
    assert!(api.apply_as(&handle(1, "handled"), "Plain", "panel", Some(Role::Player)).is_err());
    let done = api.apply_as(&handle(1, "handled"), "Croquet", "panel", moderator).unwrap();
    assert_eq!((done["report"]["status"].as_str(), done["report"]["handled_by"].as_str(), done["report"]["note"].as_str()), (Some("handled"), Some("Croquet"), Some("warned")));
    // The same change again is answered as done and audited once; another status on a closed one is refused.
    api.apply_as(&handle(1, "handled"), "Croquet", "panel", moderator).unwrap();
    assert!(api.apply_as(&handle(1, "dismissed"), "Croquet", "panel", moderator).unwrap_err().contains("already"));
    assert!(api.apply_as(&handle(99, "handled"), "Croquet", "panel", moderator).unwrap_err().contains("No report 99"));
    assert!(api.apply_as(&handle(2, "open"), "Croquet", "panel", moderator).is_err());
    api.apply_as(&handle(2, "dismissed"), "Croquet", "panel", moderator).unwrap();

    let open = api.apply_as(&Op::Reports { status: Some("open".into()), limit: None }, "Croquet", "panel", moderator).unwrap();
    assert_eq!(open["reports"].as_array().unwrap().len(), 0);
    let all = api.apply_as(&Op::Reports { status: None, limit: Some(10) }, "Croquet", "panel", moderator).unwrap();
    assert_eq!(all["reports"][0]["status"], "dismissed");
    let audit: Vec<_> = api.audit(20).unwrap().into_iter().filter(|r| r.op == "handle-report").collect();
    assert_eq!(audit.len(), 2, "{audit:?}");
    assert_eq!((audit[1].actor.as_str(), audit[1].origin.as_str(), audit[1].target.as_str()), ("Croquet", "panel", "Kaiba"));
}

#[test]
fn reports_are_kept_in_the_database_and_go_with_a_deleted_account() {
    let dir = std::env::temp_dir().join(format!("yo3-reports-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    yo3_server::store::initialize(&dir).unwrap();
    let s = Server::with_world(world());
    s.hub.lock().unwrap().reports = Reports::at(&dir);
    let d = directory();
    let mut a = s.join_from(&d, addr(1));
    let user = d.lock().unwrap().account_for(addr(1)).user_id;
    d.lock().unwrap().create_player(user, 1, "Kaiba").unwrap();
    assert!(ask(&mut a, "report Kaiba cheats").contains("(#1)"));
    // A new Reports over the same folder (a restart, or the CLI on a stopped server) sees it.
    let fresh = Reports::at(&dir);
    let list = fresh.list(Some(Status::Open), 10).unwrap();
    assert_eq!((list.len(), list[0].reporter.as_str(), list[0].target.as_str()), (1, "Yugi", "Kaiba"));
    // The rate limit counts what was kept.
    let mut reports = Reports::at(&dir);
    for _ in 0..4 { reports.add((list[0].reporter_id, "Yugi"), (list[0].target_id, "Kaiba"), "more", 5).unwrap(); }
    assert!(reports.add((list[0].reporter_id, "Yugi"), (list[0].target_id, "Kaiba"), "more", 5).is_err());
    assert_eq!(yo3_server::reports::forget(&dir, &[list[0].target_id]).unwrap(), 5);
    assert!(Reports::at(&dir).list(None, 10).unwrap().is_empty());
    yo3_server::store::close(&dir);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn staff_set_an_accounts_banlist_and_the_account_shows_it() {
    let s = Server::with_world(world());
    let (api, d) = staff(&s.hub, None);
    let moderator = Some(Role::Moderator);
    let user = d.lock().unwrap().user_of("Plain").unwrap();
    let detail = api.apply_as(&Op::Account { who: "Plain".into() }, "Croquet", "panel", moderator).unwrap();
    assert_eq!(detail["banlist"]["chosen"], false);
    // Without the game's data the names are unknown: only `default` is accepted, an id is refused.
    assert!(api.apply_as(&Op::SetBanlist { who: "Plain".into(), banlist: "Unlimited".into() }, "Croquet", "panel", moderator).is_err());
    assert!(api.apply_as(&Op::SetBanlist { who: "Plain".into(), banlist: "default".into() }, "Croquet", "panel", moderator).is_ok());
    assert_eq!(d.lock().unwrap().account_of(user).unwrap().banlist, None);

    // With the running server's world: the override is audited and the player's next login carries it.
    let mut api = api;
    api.world = Some(Arc::new(world()));
    let done = api.apply_as(&Op::SetBanlist { who: "Plain".into(), banlist: "unlimited".into() }, "Croquet", "panel", moderator).unwrap();
    assert!(done["message"].as_str().unwrap().contains("Unlimited"), "{done}");
    assert_eq!(d.lock().unwrap().account_of(user).unwrap().banlist, Some(3));
    let detail = api.apply_as(&Op::Account { who: "Plain".into() }, "Croquet", "panel", moderator).unwrap();
    assert_eq!((detail["banlist"]["id"].as_u64(), detail["banlist"]["name"].as_str(), detail["banlist"]["chosen"].as_bool()), (Some(3), Some("Unlimited"), Some(true)));
    assert!(api.apply_as(&Op::SetBanlist { who: "Plain".into(), banlist: "season 99".into() }, "Croquet", "panel", moderator).is_err());
    let audit: Vec<_> = api.audit(20).unwrap().into_iter().filter(|r| r.op == "set-banlist").collect();
    assert_eq!(audit.len(), 1);
    assert_eq!((audit[0].actor.as_str(), audit[0].before.clone(), audit[0].after.clone()), ("Croquet", Some(serde_json::json!(null)), Some(serde_json::json!(3))));
    // The same again changes nothing and is not audited twice; a moderator can't act on another staff account.
    api.apply_as(&Op::SetBanlist { who: "Plain".into(), banlist: "unlimited".into() }, "Croquet", "panel", moderator).unwrap();
    assert_eq!(api.audit(20).unwrap().iter().filter(|r| r.op == "set-banlist").count(), 1);
    let choices = api.apply_as(&Op::Banlists, "Croquet", "panel", moderator).unwrap();
    assert_eq!(choices["banlists"]["choices"].as_array().unwrap().len(), 3);
    assert_eq!(choices["banlists"]["server_default"]["name"], "Season 17", "the default login banlist is the built-in id 20");
}

#[test]
fn no_player_can_take_the_servers_name() {
    // Commands are whispers to "Server": a player of that name would get them instead of the server.
    let d = directory();
    let user = d.lock().unwrap().account_for(addr(1)).user_id;
    for name in ["Server", "server", " SERVER "] {
        assert!(d.lock().unwrap().create_player(user, 1, name).is_err(), "{name:?}");
        assert!(d.lock().unwrap().add_player_to(user, name).is_err(), "{name:?}");
        assert!(d.lock().unwrap().rename("Yugi", name).is_err(), "{name:?}");
    }
    assert!(d.lock().unwrap().create_player(user, 1, "Servers").is_ok());
}

/// `bug what happened` sends the player's last duel to the staff: a report about the opponent with the duel's
/// recording id, pinned so the daily pruning keeps it. Without a recent duel the note goes alone.
#[test]
fn bug_sends_the_players_last_duel_pinned_with_the_note() {
    use yo3_server::recordings::{Recordings, Seat};
    let dir = std::env::temp_dir().join(format!("yo3-bug-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    yo3_server::store::initialize(&dir).unwrap();
    let recordings = Arc::new(Recordings::at(&dir));
    let s = Server::with_world(World { recordings: Some(recordings.clone()), ..world() });
    s.hub.lock().unwrap().reports = Reports::at(&dir);
    let d = directory();
    let mut a = s.join_from(&d, addr(1));
    assert!(ask(&mut a, "bug").contains("Usage: bug"));
    assert!(ask(&mut a, "help").contains("bug what happened"));
    let alone = ask(&mut a, "bug my trap did nothing");
    assert!(alone.contains("(#1)") && alone.contains("No recent duel"), "{alone}");
    let me = Reports::at(&dir).list(None, 10).unwrap()[0].reporter_id;

    let duel = recordings.start("npc", &[Seat { player_id: Some(me), name: "Yugi".into() }, Seat { player_id: None, name: "Pegasus".into() }], yo3_server::recordings::Pools::new(false, true), None).unwrap();
    let id = duel.id().to_string();
    // During the duel (the recording still open) as after it.
    let sent = ask(&mut a, "!bug Mirror Force destroyed nothing");
    assert!(sent.contains("against Pegasus") && sent.contains("(#2)"), "{sent}");
    drop(duel);
    let list = Reports::at(&dir).list(None, 10).unwrap();
    let report = &list[0];
    assert_eq!((report.recording.as_deref(), report.duel_problem, report.target.as_str(), report.target_id), (Some(id.as_str()), true, "Pegasus", 0));
    assert_eq!(report.reason, "Duel problem: Mirror Force destroyed nothing");
    assert_eq!((list[1].recording.as_deref(), list[1].duel_problem, list[1].target.as_str()), (None, true, "(no recent duel)"));
    assert!(dir.join(format!("recordings/pinned/{id}.jsonl.gz")).is_file());
    recordings.prune(0).unwrap();
    assert!(recordings.find(&id).is_some(), "pinned: the pruning keeps it");
    // An ordinary report has no recording and isn't a duel problem.
    let staff_view = Reports::at(&dir);
    assert!(staff_view.list(None, 10).unwrap().iter().all(|r| r.duel_problem));
    s.world.settings.set("report-limit", "0").unwrap();
    assert!(ask(&mut a, "bug again").contains("turned off"));
}

/// Nothing should depend on a server staying up: a player on this PC (Singleplayer, or a host playing on their own
/// server: a loopback address) is told where the pinned recording is on their disk, to send it to the developer if they
/// like; a player elsewhere is told the host keeps it.
#[test]
fn bug_tells_a_player_on_this_pc_where_the_recording_is_and_others_that_the_host_keeps_it() {
    use yo3_server::recordings::{Recordings, Seat};
    let dir = std::env::temp_dir().join(format!("yo3-bug-local-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    yo3_server::store::initialize(&dir).unwrap();
    let recordings = Arc::new(Recordings::at(&dir));
    let s = Server::with_world(World { recordings: Some(recordings.clone()), ..world() });
    s.hub.lock().unwrap().reports = Reports::at(&dir);
    let d = directory();
    let mut here = s.join_at(&d, IpAddr::V4(Ipv4Addr::LOCALHOST));
    let mut there = s.join_at(&d, addr(2));
    let ids: Vec<u32> = d.lock().unwrap().accounts().flat_map(|(_, a)| a.players.iter().map(|p| p.player_id)).collect();
    for me in ids {
        drop(recordings.start("npc", &[Seat { player_id: Some(me), name: "Yugi".into() }, Seat { player_id: None, name: "Pegasus".into() }], yo3_server::recordings::Pools::new(false, true), None).unwrap());
    }
    let local = ask(&mut here, "bug the card did nothing");
    let pinned = dir.join("recordings/pinned");
    assert!(local.contains("Saved on this PC") && local.contains(&pinned.display().to_string()), "{local}");
    let remote = ask(&mut there, "bug the card did nothing");
    assert!(remote.contains("kept on this server") && !remote.contains(&pinned.display().to_string()), "{remote}");
}

/// A database made before duel problems gets the reports' `recording` column at the next start.
#[test]
fn an_older_database_gets_the_recording_column() {
    let dir = std::env::temp_dir().join(format!("yo3-bug-schema-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    yo3_server::store::initialize(&dir).unwrap();
    rusqlite::Connection::open(dir.join("server.db")).unwrap().execute_batch("ALTER TABLE reports DROP COLUMN recording;").unwrap();
    yo3_server::store::initialize(&dir).unwrap();
    let mut reports = Reports::at(&dir);
    reports.add_duel_problem((1, "Yugi"), (0, "Pegasus"), "it froze", Some("20261122-120000-001"), 5).unwrap();
    assert_eq!(reports.list(None, 1).unwrap()[0].recording.as_deref(), Some("20261122-120000-001"));
}

/// An anime-only added card (#75: Orichalcos Gigas) while the server's anime cards are off: Select Deck refuses the deck
/// whatever the banlist (here Unlimited), and the chat says which card and why. With anime cards on the anime check
/// passes (this test player doesn't own the card, so the deck still fails the ownership check, without that line).
#[test]
fn a_deck_with_an_anime_only_card_is_refused_while_anime_cards_are_off() {
    use yo3_data::added::{Added, AddedCard, Group};
    let gigas = AddedCard { row: 21, cid: 1021, passcode: 170000171, name: "Orichalcos Gigas".into(), desc: "[Anime]\rtext".into(),
        a: 1021, b: 1 << 3, genre: 0, anime_only: true, token: false, boss: false, needs_more: false, note: String::new(), group: Some(Group::LegacyEpisodes), needs: vec![], stand_ins: vec![] };
    let s = Server::with_world(World { added: Arc::new(Added { first_row: 21, cards: vec![gigas], ..Default::default() }), ..world() });
    s.world.settings.set("login-regulation", "Unlimited").unwrap();
    let deck: Vec<u16> = (1..=20).chain(1..=19).chain([21]).collect();
    let d = directory();
    let mut c = s.join_from(&d, addr(1));
    let id = npc_duel(&mut c);
    c.pushed();
    assert_eq!(pick(&mut c, id, "Orichalcos", &deck), 0x22CB, "refused");
    let said = |c: &mut Client| c.pushed().iter().flat_map(|m| m.items.iter()).filter_map(|i| i.get("chat_str").and_then(|v| v.as_str())).collect::<Vec<_>>().join("\n");
    let line = said(&mut c);
    assert!(line.contains("Orichalcos Gigas is one of the Legacy Episodes cards: this server has Legacy Episodes off"), "{line}");
    let starter: Vec<u16> = (1..=20).chain(1..=20).collect();
    assert_eq!(pick(&mut c, id, "Starter", &starter), 0x22CA, "a deck without it is fine");
    s.world.settings.set("anime-cards", "on").unwrap();
    let mut c = s.join_from(&d, addr(1));
    let id = npc_duel(&mut c);
    c.pushed();
    pick(&mut c, id, "Orichalcos", &deck);
    assert!(!said(&mut c).contains("Legacy Episodes"), "with its group on, the check passes");
}

/// A More card (#146: a printed card the game never had, here Card Advance) while the server has More Cards off: Select
/// Deck refuses the deck whatever the banlist, and the chat names the card and why. On, the default, the check passes.
#[test]
fn a_deck_with_a_more_card_is_refused_while_more_cards_are_off() {
    use yo3_data::added::{Added, AddedCard, Group};
    let advance = AddedCard { row: 21, cid: 1021, passcode: 4295, name: "Card Advance".into(), desc: "text".into(),
        a: 1021, b: 13 << 3, genre: 0, anime_only: false, token: false, boss: false, needs_more: false, note: String::new(),
        group: Some(Group::FutureBoosters), needs: vec![], stand_ins: vec![] };
    let s = Server::with_world(World { added: Arc::new(Added { first_row: 21, cards: vec![advance], ..Default::default() }), ..world() });
    // A server from before the card groups: its printed cards on (a new one starts as the 2011 game).
    s.world.settings.set("more-cards", "on").unwrap();
    s.world.settings.set("login-regulation", "Unlimited").unwrap();
    let deck: Vec<u16> = (1..=20).chain(1..=19).chain([21]).collect();
    let said = |c: &mut Client| c.pushed().iter().flat_map(|m| m.items.iter()).filter_map(|i| i.get("chat_str").and_then(|v| v.as_str())).collect::<Vec<_>>().join("\n");
    let d = directory();
    let mut c = s.join_from(&d, addr(1));
    let id = npc_duel(&mut c);
    c.pushed();
    pick(&mut c, id, "Advance", &deck);
    assert!(!said(&mut c).contains("Future Boosters"), "the Boosters groups are on by default");
    s.world.settings.set("legacy-boosters", "off").unwrap();
    let mut c = s.join_from(&d, addr(1));
    let id = npc_duel(&mut c);
    c.pushed();
    pick(&mut c, id, "Advance", &deck);
    assert!(!said(&mut c).contains("Future Boosters"), "another group off: it still plays");
    s.world.settings.set("future-boosters", "off").unwrap();
    let mut c = s.join_from(&d, addr(1));
    let id = npc_duel(&mut c);
    c.pushed();
    assert_eq!(pick(&mut c, id, "Advance", &deck), 0x22CB, "refused");
    let line = said(&mut c);
    assert!(line.contains("Card Advance is one of the Future Boosters cards: this server has Future Boosters off, so a deck with it can't duel."), "{line}");
    let starter: Vec<u16> = (1..=20).chain(1..=20).collect();
    assert_eq!(pick(&mut c, id, "Starter", &starter), 0x22CA, "a deck without it is fine");
}

/// An NPC level's deck while some of its cards are out of play: those cards replaced by their stand-ins (game cards, or
/// added cards still in play) within the banlist's copies; a deck too far out of play (at least half its cards) retires:
/// a custom NPC's level isn't offered, and picking it says why in the chat.
#[test]
fn an_npc_plays_its_cards_out_of_play_by_their_stand_ins_and_a_retired_level_is_refused() {
    use yo3_data::added::{Added, AddedCard, Group};
    let card = |row: u16, stand_ins: Vec<u16>| AddedCard { row, cid: 1000 + row, passcode: 4000 + row as u32, name: format!("Card {row}"),
        desc: "text".into(), a: 1000 + row as u32, b: 1, genre: 0, anime_only: false, token: false, boss: false, needs_more: false,
        note: String::new(), group: Some(Group::FutureBoosters), needs: vec![], stand_ins };
    let deck = |main: Vec<u16>| Deck { id: 12400, name: String::new(), main, extra: vec![], side: vec![], protector: 0 };
    let added = Added { first_row: 21, cards: vec![card(21, vec![8]), card(22, vec![])], ..Default::default() };
    let mut w = World { npcs: vec![124, 125, 126], added: Arc::new(added), ..world() };
    // A server from before the card groups: its printed cards on (a new one starts as the 2011 game).
    w.settings.set("more-cards", "on").unwrap();
    let mixed: Vec<u16> = [21; 3].into_iter().chain([9; 37]).collect();
    w.npc_decks.insert(124, deck(mixed.clone()));
    w.npc_decks.insert(125, deck([22; 20].into_iter().chain([9; 20]).collect()));
    w.npc_decks.insert(126, deck(vec![9; 40]));
    w.npc_names.insert(125, "Zigfried".into());
    assert_eq!(w.npc_deck(124).unwrap().main, mixed, "in play: the usual deck");
    assert!(w.npc_offered(125));
    w.settings.set("future-boosters", "off").unwrap();
    assert_eq!(w.npc_deck(124).unwrap().main.iter().filter(|&&r| r == 8).count(), 3, "its stand-ins");
    assert_eq!(w.npc_deck(126).unwrap().main, vec![9; 40], "no card of it leaves");
    assert!(w.npc_deck(125).is_none() && !w.npc_offered(125) && w.npc_retired(125), "retired");
    let s = Server::with_world(w);
    s.world.settings.set("login-regulation", "Unlimited").unwrap();
    let said = |c: &mut Client| c.pushed().iter().flat_map(|m| m.items.iter()).filter_map(|i| i.get("chat_str").and_then(|v| v.as_str())).collect::<Vec<_>>().join("\n");
    let d = directory();
    let mut c = s.join_from(&d, addr(1));
    let rule = Message::record().with("cpu_id", Value::U32(125)).with("match_type", Value::U32(4));
    let duel = Message::reply(0x17AC).with("event_id", Value::U32(1)).with("join_id", Value::U32(1)).item(rule);
    let id = one(c.send(Packet::Message(duel))).get("duel_id").and_then(Value::as_u32).unwrap();
    c.pushed();
    let starter: Vec<u16> = (1..=20).chain(1..=20).collect();
    assert_eq!(pick(&mut c, id, "Starter", &starter), 0x22CB, "refused");
    let line = said(&mut c);
    assert!(line.contains("Zigfried plays a deck at this level built on cards this server has off"), "{line}");
}

/// An anime-only card built on More cards (#146, `needs_more`: D - Boost names D - Force) plays only with both settings
/// on: with anime cards on and More Cards off, Select Deck refuses it and says what it is built on.
#[test]
fn an_anime_card_built_on_more_cards_needs_more_cards_on_too() {
    use yo3_data::added::{Added, AddedCard, Group};
    let boost = AddedCard { row: 21, cid: 1021, passcode: 511000999, name: "D - Boost".into(), desc: "[Anime]\rtext".into(),
        a: 1021, b: 13 << 3, genre: 0, anime_only: true, token: false, boss: false, needs_more: false, note: String::new(),
        group: Some(Group::LegacyEpisodes), needs: vec![Group::LegacyBoosters], stand_ins: vec![] };
    let s = Server::with_world(World { added: Arc::new(Added { first_row: 21, cards: vec![boost], ..Default::default() }), ..world() });
    s.world.settings.set("login-regulation", "Unlimited").unwrap();
    s.world.settings.set("anime-cards", "on").unwrap();
    s.world.settings.set("more-cards", "off").unwrap();
    let deck: Vec<u16> = (1..=20).chain(1..=19).chain([21]).collect();
    let said = |c: &mut Client| c.pushed().iter().flat_map(|m| m.items.iter()).filter_map(|i| i.get("chat_str").and_then(|v| v.as_str())).collect::<Vec<_>>().join("\n");
    let d = directory();
    let mut c = s.join_from(&d, addr(1));
    let id = npc_duel(&mut c);
    c.pushed();
    assert_eq!(pick(&mut c, id, "Boost", &deck), 0x22CB, "refused");
    let line = said(&mut c);
    assert!(line.contains("D - Boost is built on Legacy Boosters cards: this server has Legacy Boosters off"), "{line}");
    s.world.settings.set("more-cards", "on").unwrap();
    let mut c = s.join_from(&d, addr(1));
    let id = npc_duel(&mut c);
    c.pushed();
    pick(&mut c, id, "Boost", &deck);
    assert!(!said(&mut c).contains("Legacy Boosters"), "both on: it plays");
}

/// Revival Season's rows for the More cards (#146): while More Cards are off the server checks decks against the list
/// without them (`regulations_without_more`), and against the usual one when on.
#[test]
fn with_more_cards_off_a_banlist_checks_its_without_more_copies() {
    let rule = |lists: [Vec<u16>; 4]| yo3_data::Regulation { id: 21, kind: 0, status: 0, name_id: 0, lists, default_limit: 3, record: Default::default() };
    let w = World { regulations: [(21, rule([vec![], vec![], vec![], vec![]]))].into(),
        regulations_without_more: [(21, rule([vec![], vec![], vec![7], vec![]]))].into(), ..world() };
        // A server from before the card groups: its printed cards on (a new one starts as the 2011 game).
        w.settings.set("more-cards", "on").unwrap();
    assert_eq!(w.regulation(21).unwrap().limit(7), 3, "More Cards on");
    w.settings.set("more-cards", "off").unwrap();
    assert_eq!(w.regulation(21).unwrap().limit(7), 2, "off: the list without them");
}

#[test]
fn debug_commands_are_for_admins_and_the_owners_key_accounts_not_for_anyone_on_this_pc() {
    // "Loopback is not admin" (#111): another local user, or a reverse proxy, also connects from 127.0.0.1. `!dev` is
    // for the Admin role, and on Desktop's own server (`--owned`) for its key accounts, which are the owner's.
    let refused = "Debug commands are for admins.";
    let local = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let signed_in = |s: &Server, d: &Arc<Mutex<Directory>>| {
        let mut c = s.join_at(d, local);
        let user_id = d.lock().unwrap().account_for(local).user_id;
        c.session.set_identity(yo3_server::auth::Identity { user_id, session_id: 1 });
        c
    };
    let hosted = world();
    hosted.settings.set("debug-duels", "on").unwrap();
    let s = Server::with_world(hosted);
    let d = directory();
    assert_eq!(ask(&mut signed_in(&s, &d), "dev help"), refused, "a key account on this PC, on a server that isn't Desktop's");
    assert_eq!(ask(&mut s.join_at(&d, local), "dev help"), refused, "no identity at all");

    let own = World { owned: true, ..world() };
    own.settings.set("debug-duels", "on").unwrap();
    let s = Server::with_world(own);
    let d = directory();
    assert_ne!(ask(&mut signed_in(&s, &d), "dev help"), refused, "the owner's key account on Desktop's own server");
}

/// `hints on|off` (2026-12-18): the duel chat's click hints are the player's choice, off by default; kept for the account
/// (so a second sign-in of it still has it) and listed by `help`.
#[test]
fn hints_are_off_until_the_player_turns_them_on_and_the_account_keeps_it() {
    let s = Server::with_world(world());
    let d = directory();
    let mut a = s.join_from(&d, addr(1));
    assert!(ask(&mut a, "help").contains("hints [on|off]"));
    assert!(ask(&mut a, "hints").starts_with("Duel hints are off"));
    assert!(ask(&mut a, "hints maybe").starts_with("Type hints on"));
    assert!(ask(&mut a, "hints on").starts_with("Duel hints are on"));
    assert!(ask(&mut a, "hints").starts_with("Duel hints are on"));
    let user = d.lock().unwrap().accounts().map(|(id, _)| id).next().expect("an account");
    assert!(d.lock().unwrap().account_of(user).is_some_and(|a| a.hints), "kept in the directory");
    assert!(ask(&mut a, "hints off").starts_with("Duel hints are off"));
    assert!(!d.lock().unwrap().account_of(user).is_some_and(|a| a.hints));
}

/// #146: an imported deck with More cards comes whole while More Cards are off, and its answer says it can't duel.
#[test]
fn an_import_with_more_cards_says_it_cant_duel_while_more_cards_are_off() {
    use yo3_data::added::{Added, AddedCard, Group};
    let advance = AddedCard { row: 21, cid: 1021, passcode: 4295, name: "Card Advance".into(), desc: "text".into(),
        a: 1021, b: 13 << 3, genre: 0, anime_only: false, token: false, boss: false, needs_more: false, note: String::new(),
        group: Some(Group::FutureBoosters), needs: vec![], stand_ins: vec![] };
    let w = World { added: Arc::new(Added { first_row: 21, cards: vec![advance], ..Default::default() }), ..world() };
    // A server from before the card groups: its printed cards on (a new one starts as the 2011 game).
    w.settings.set("more-cards", "on").unwrap();
    let deck = |main: Vec<u16>| Deck { id: 1, name: "D".into(), main, extra: vec![], side: vec![], protector: 0 };
    assert_eq!(yo3_server::deckcheck::out_import_note(&w, &deck(vec![21, 21, 1])), None, "on by default");
    w.settings.set("more-cards", "off").unwrap();
    let note = yo3_server::deckcheck::out_import_note(&w, &deck(vec![21, 21, 1])).unwrap();
    assert!(note.starts_with("2 of its cards are ones this server has off"), "{note}");
    assert_eq!(yo3_server::deckcheck::out_import_note(&w, &deck(vec![1; 40])), None);
}
