//! Decks. The client keeps them as local files (players\<pname>\decks\<deck_name>.y3d, saved by
//! 0x52EE60). The deck editor (DeckEditTest, handler 0x43FC60) asks for the deck list (0x1F4E, sent
//! at 0x440C43) and saves every listed deck it doesn't have yet. The NPC duel (0x4BD880) then needs
//! a deck that validates (0x51AB00) against the collection built from the trunk (0x4F6340).
mod common;

use common::{Server, one, req, req_with};
use yo3_proto::{Message, Value};
use yo3_server::front::{Deck, World};

fn world() -> World {
    let starter = Deck { id: 1, name: "Starter Deck".into(), main: vec![10, 10, 20], extra: vec![30], side: vec![], protector: 0 };
    // NPC 124 is the one the uploads' duels name (an NPC the server lacks is refused at Select Deck).
    World { card_rows: 4833, starter_deck: Some(starter), npcs: vec![124], ..World::new((1..=20).collect()) }
}

fn trunk(c: &mut common::Client) -> Message {
    let replies = c.send(req_with(0x1FA4, &[("player_id", Value::U32(1001))]));
    assert_eq!(replies[0].request(), Some(9000));
    replies[0].items[0].clone()
}

#[test]
fn the_deck_list_carries_the_starter_deck() {
    // 0x22C8 case (0x43FC60): per item deck_id (int), deck_name and discription (string),
    // card_protector (int), and main / extra / side (binary u16 BE CARD_Prop rows, read by 0x414410).
    let mut c = Server::with_world(world()).join(1001, "Yugi");
    let r = one(c.send(req(0x1F4E)));
    assert_eq!(r.request(), Some(0x22C8));
    assert_eq!(r.items.len(), 1);
    let d = &r.items[0];
    // The client builds each item by its tag (factory 0x531B90): 6 makes a YO3Deck (0x414240),
    // whose vectors 0x414410 fills. A plain record (tag 3) aborts the client there.
    assert_eq!(d.tag, 6);
    assert_eq!(d.get("deck_id"), Some(&Value::U32(1)));
    assert_eq!(d.get("deck_name").and_then(Value::as_str).as_deref(), Some("Starter Deck"));
    assert!(d.get("discription").and_then(Value::as_str).is_some());
    assert_eq!(d.get("card_protector"), Some(&Value::U32(0)));
    assert_eq!(d.get("main"), Some(&Value::u16_be_array(&[10, 10, 20])));
    assert_eq!(d.get("extra"), Some(&Value::u16_be_array(&[30])));
    assert_eq!(d.get("side"), Some(&Value::u16_be_array(&[])));
}

#[test]
fn no_starter_deck_means_an_empty_list() {
    let mut c = Server::new().join(1001, "Yugi");
    assert!(one(c.send(req(0x1F4E))).items.is_empty());
    c.send(req_with(0x1F4C, &[("player_id", Value::U32(1001))]));
    assert!(c.send(req_with(0x1FA4, &[("player_id", Value::U32(1001))])).iter()
        .all(|m| m.request() != Some(0x22C8)), "no automatic list without a candidate");
}

#[test]
fn login_supplies_a_native_starter_after_collection_and_rentals() {
    // DLL post-dispatch hook 0x4F44BD: player decks were loaded by 0x46BDB0; 0x51AA80
    // needs the trunk (slot 18) and rental records (slot 8) before validating/saving tag 6.
    let mut c = Server::with_world(world()).join(1001, "Yugi");
    c.send(req_with(0x1F4C, &[("player_id", Value::U32(1001))]));
    let replies = c.send(req_with(0x1FA4, &[("player_id", Value::U32(1001))]));
    assert_eq!(replies.iter().map(Message::request).collect::<Vec<_>>(),
        [Some(9000), Some(0x251C), Some(0x252A), Some(0x2D6C), Some(0x22C8)]);
    let deck = &replies[4].items[0];
    assert_eq!(deck.tag, 6);
    assert_eq!(deck, &one(c.send(req(0x1F4E))).items[0]);
}

#[test]
fn automatic_decks_are_only_pushed_on_the_first_trunk_after_each_player_selection() {
    let mut c = Server::with_world(world()).join(1001, "Yugi"); // already received the login trunk
    let has_bootstrap = |messages: Vec<Message>| messages.iter().any(|m| m.request() == Some(0x22C8));
    let trunk_request = || req_with(0x1FA4, &[("player_id", Value::U32(1001))]);
    assert!(!has_bootstrap(c.send(trunk_request())), "ordinary editor/shop refreshes keep their existing replies");
    c.send(req_with(0x1F4C, &[("player_id", Value::U32(1001))]));
    assert!(has_bootstrap(c.send(trunk_request())));
    assert!(!has_bootstrap(c.send(trunk_request())));
    c.send(req_with(0x1F4C, &[("player_id", Value::U32(9999))]));
    assert!(!has_bootstrap(c.send(trunk_request())), "a refused selection cannot initialize a player's decks");
}

#[test]
fn the_trunk_owns_every_card_of_the_starter_deck() {
    // cards: owned count per card at index row - 1 (0x410DB0); the deck must fit in it to be valid.
    let mut c = Server::with_world(world()).join(1001, "Yugi");
    let Some(Value::Bin(cards)) = trunk(&mut c).get("cards").cloned() else { panic!("no cards") };
    assert_eq!((cards[9], cards[19], cards[29]), (2, 1, 1));
    assert_eq!(cards.iter().map(|&n| n as u32).sum::<u32>(), 4);
}

#[test]
fn deleting_a_deck_is_acknowledged() {
    // The editor deletes the local file (0x52F0C0), then sends 0x1F50 (0x4449A9); 0x22CC only logs
    // "deck delete succes", 0x22CD would show an error. Saving a deck never reaches the server.
    let mut c = Server::with_world(world()).join(1001, "Yugi");
    let delete = req_with(0x1F50, &[("delete_type", Value::U32(0)), ("deck_name", Value::text("Starter Deck"))]);
    let r = one(c.send(delete));
    assert_eq!(r.request(), Some(0x22CC));
    assert_eq!(r.fields.len(), 1);
}

// Decks follow a player to another machine. A duel's Select Deck sends the whole deck it picked (0x1F4F update_type 1,
// DuelManager 0x50ECF0), and the connection DLL sends Edit Deck's saves the same way with no duel_id (the stock editor
// only writes the local file), so the server keeps those and lists them in 0x22C8, where a client that lacks a deck of
// that name saves it (0x43E550).
mod follow {
    use std::net::{IpAddr, Ipv4Addr};
    use std::sync::{Arc, Mutex};

    use super::*;
    use yo3_proto::Packet;
    use yo3_server::accounts::Directory;

    const ADDR: IpAddr = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 5));

    fn deck(name: &str, main: &[u16]) -> Message {
        Message::deck()
            .with("deck_id", Value::U32(7))
            .with("deck_name", Value::text(name))
            .with("discription", Value::text(""))
            .with("card_protector", Value::U32(0))
            .with("main", Value::u16_be_array(main))
            .with("extra", Value::u16_be_array(&[]))
            .with("side", Value::u16_be_array(&[]))
    }

    fn upload(c: &mut common::Client, update_type: u32, name: &str, main: &[u16]) {
        // A real Select Deck names a duel this session created; an arbitrary id grants no membership.
        let duel = one(c.send(Packet::Message(Message::reply(0x17AC).item(Message::record().with("cpu_id", Value::U32(124))))));
        let duel_id = duel.get("duel_id").cloned().unwrap();
        let Packet::Message(m) = req_with(0x1F4F, &[("duel_id", duel_id), ("event_id", Value::U32(0)), ("update_type", Value::U32(update_type))])
        else {
            unreachable!()
        };
        assert_eq!(one(c.send(Packet::Message(m.item(deck(name, main))))).request(), Some(0x22CA));
    }

    /// Edit Deck's Save and New as the connection DLL sends them (tools/mod/deck-upload.h: the record 0x415610 makes
    /// in 0x4159B0, just before 0x52EE60 writes the file): 0x1F4F {update_type 1} and the deck, no duel_id or event_id.
    fn save_in_editor(c: &mut common::Client, name: &str, main: &[u16]) -> Vec<Message> {
        let Packet::Message(m) = req_with(0x1F4F, &[("update_type", Value::U32(1))]) else { unreachable!() };
        c.send(Packet::Message(m.item(deck(name, main))))
    }

    fn names(c: &mut common::Client) -> Vec<String> {
        one(c.send(req(0x1F4E))).items.iter().map(|d| d.get("deck_name").and_then(Value::as_str).unwrap()).collect()
    }

    fn setup() -> (Server, Arc<Mutex<Directory>>) {
        (Server::with_world(world()), Arc::new(Mutex::new(Directory::new(vec!["Yugi".into()]))))
    }

    #[test]
    fn a_deck_picked_for_a_duel_is_listed_on_another_machine() {
        let (server, d) = setup();
        let mut here = server.join_from(&d, ADDR);
        upload(&mut here, 1, "Dragons", &[10, 11, 12]);
        let mut there = server.join_from(&d, ADDR);
        assert_eq!(names(&mut there), ["Starter Deck", "Dragons"]);
        let list = one(there.send(req(0x1F4E)));
        assert_eq!(list.items[1].tag, 6);
        assert_eq!(list.items[1].get("main"), Some(&Value::u16_be_array(&[10, 11, 12])));
        // the same name again updates it rather than adding one
        upload(&mut here, 1, "Dragons", &[10]);
        let list = one(there.send(req(0x1F4E)));
        assert_eq!(list.items.len(), 2);
        assert_eq!(list.items[1].get("main"), Some(&Value::u16_be_array(&[10])));
    }

    /// Edit Deck takes the first ten decks of 0x22C8 (0x43FC60: `if (10 < count) count = 10`, fixed slots), but the
    /// server keeps fifty a player: the launcher writes the rest (`/web/decks`). The list carries the starter and the
    /// nine newest, so a deck just saved on another machine reaches this one's Edit Deck at once.
    #[test]
    fn the_server_keeps_fifty_decks_and_lists_the_starter_and_the_nine_newest() {
        let (server, d) = setup();
        let mut here = server.join_from(&d, ADDR);
        for i in 0..52 { assert!(save_in_editor(&mut here, &format!("Deck {i:02}"), &[10]).is_empty()) }
        // Never silently: the chat names the deck that went, each time.
        let said: Vec<String> = here.pushed().iter().filter(|m| m.request() == Some(0x2455)).flat_map(|m| m.items.iter())
            .filter_map(|i| i.get("chat_str").and_then(Value::as_str)).collect::<Vec<String>>().into_iter().filter(|l| l.contains("keeps 50 decks")).collect();
        assert_eq!(said, ["Deck 00", "Deck 01"].map(|n| format!("The server keeps 50 decks: \"{n}\", the oldest, is now on this PC only. Delete decks you don't need.")));
        let mut there = server.join_from(&d, ADDR);
        let listed = names(&mut there);
        let newest: Vec<String> = (43..52).map(|i| format!("Deck {i:02}")).collect();
        assert_eq!(listed[0], "Starter Deck");
        assert_eq!(listed[1..], newest[..], "the nine newest, oldest first");
        let kept = { let d = d.lock().unwrap(); let id = d.player_id_named("Yugi").unwrap(); d.player(id).unwrap().uploaded.iter().map(|u| u.name.clone()).collect::<Vec<_>>() };
        assert_eq!(kept.len(), 50);
        assert_eq!((kept[0].as_str(), kept[49].as_str()), ("Deck 02", "Deck 51"), "the oldest two went");
        // Saving an old one again makes it the newest.
        assert!(save_in_editor(&mut here, "Deck 02", &[11]).is_empty());
        assert_eq!(names(&mut there).last().map(String::as_str), Some("Deck 02"));
    }

    #[test]
    fn a_deck_saved_in_the_editor_is_listed_on_another_machine() {
        // Unanswered: the editor's handler (0x43FC60) reloads its deck list on 0x22CA (0x1F4E again, resetting the
        // list's cursor) and opens a dialog (0x444BE0) on 0x22CB, and no timer waits for a reply to 0x1F4F.
        let (server, d) = setup();
        let mut here = server.join_from(&d, ADDR);
        assert!(save_in_editor(&mut here, "Edited", &[10, 11]).is_empty());
        let mut there = server.join_from(&d, ADDR);
        assert_eq!(names(&mut there), ["Starter Deck", "Edited"]);
        assert_eq!(one(there.send(req(0x1F4E))).items[1].get("main"), Some(&Value::u16_be_array(&[10, 11])));
        // Saving again replaces it; a later Select Deck upload of the same name does too.
        assert!(save_in_editor(&mut here, "Edited", &[12]).is_empty());
        assert_eq!(one(there.send(req(0x1F4E))).items[1].get("main"), Some(&Value::u16_be_array(&[12])));
        upload(&mut here, 1, "Edited", &[13]);
        let list = one(there.send(req(0x1F4E)));
        assert_eq!(list.items.len(), 2);
        assert_eq!(list.items[1].get("main"), Some(&Value::u16_be_array(&[13])));
    }

    #[test]
    fn a_deleted_starter_deck_stays_deleted_issue_85() {
        // The editor saves every listed deck it lacks (0x43E550), so a starter deck the server kept listing came back
        // after Delete (#85). Deleting it (0x1F50, after the editor removed the file) stops the list, on every machine
        // and at the next selection's automatic list; a deck the player then names "Starter Deck" is their own.
        let (server, d) = setup();
        let mut here = server.join_from(&d, ADDR);
        upload(&mut here, 1, "Dragons", &[10, 11, 12]);
        let delete = |name: &str| req_with(0x1F50, &[("delete_type", Value::U32(0)), ("deck_name", Value::text(name))]);
        assert_eq!(one(here.send(delete("Starter Deck"))).request(), Some(0x22CC));
        assert_eq!(names(&mut here), ["Dragons"]);
        let mut there = server.join_from(&d, ADDR);
        assert_eq!(names(&mut there), ["Dragons"]);
        there.send(req_with(0x1F4C, &[("player_id", Value::U32(1001))]));
        let trunk = there.send(req_with(0x1FA4, &[("player_id", Value::U32(1001))]));
        assert!(trunk.iter().all(|m| m.request() != Some(0x22C8)), "no starter at the selection's list either");
        assert!(save_in_editor(&mut here, "Starter Deck", &[12]).is_empty());
        assert_eq!(names(&mut there), ["Dragons", "Starter Deck"]);
        assert!(d.lock().unwrap().player(1001).unwrap().starter_deleted, "kept with the player");
    }

    #[test]
    fn an_editor_save_is_kept_unchecked_but_not_an_empty_deck_or_the_starters_name() {
        // A save is not a duel: a deck the login banlist or the collection refuses is still the player's to keep (the
        // client and the server check it at Select Deck). Card 4000 is a row the collection lacks.
        let (server, d) = setup();
        let mut c = server.join_from(&d, ADDR);
        assert!(save_in_editor(&mut c, "Unowned", &[4000]).is_empty());
        assert!(save_in_editor(&mut c, "Empty", &[]).is_empty());
        assert!(save_in_editor(&mut c, "Starter Deck", &[99]).is_empty());
        let list = one(c.send(req(0x1F4E)));
        assert_eq!(names(&mut c), ["Starter Deck", "Unowned"]);
        assert_eq!(list.items[0].get("main"), Some(&Value::u16_be_array(&[10, 10, 20])));
    }

    #[test]
    fn a_deck_named_like_an_official_deck_is_the_players_own() {
        // An official deck saved from the Official tab under its name is the player's copy, kept like any other.
        let yugi = Deck { id: 20, name: "Yugi - Miracle Magic".into(), main: vec![10, 40], extra: vec![], side: vec![], protector: 0 };
        let server = Server::with_world(World { official_decks: vec![yugi], ..world() });
        let d = Arc::new(Mutex::new(Directory::new(vec!["Yugi".into()])));
        let mut c = server.join_from(&d, ADDR);
        assert!(save_in_editor(&mut c, "Yugi - Miracle Magic", &[10]).is_empty());
        assert_eq!(names(&mut c), ["Starter Deck", "Yugi - Miracle Magic"]);
    }

    #[test]
    fn a_card_swap_and_the_starters_name_are_not_kept() {
        let (server, d) = setup();
        let mut c = server.join_from(&d, ADDR);
        upload(&mut c, 2, "Swapped", &[10]);
        upload(&mut c, 1, "Starter Deck", &[99]);
        let list = one(c.send(req(0x1F4E)));
        assert_eq!(list.items.len(), 1);
        assert_eq!(list.items[0].get("main"), Some(&Value::u16_be_array(&[10, 10, 20])));
    }

    #[test]
    fn deleting_a_deck_forgets_it_and_players_do_not_share_decks() {
        let (server, d) = setup();
        let mut c = server.join_from(&d, ADDR);
        upload(&mut c, 1, "Dragons", &[10]);
        upload(&mut c, 1, "Zombies", &[11]);
        let delete = req_with(0x1F50, &[("delete_type", Value::U32(0)), ("deck_name", Value::text("Dragons"))]);
        assert_eq!(one(c.send(delete)).request(), Some(0x22CC));
        assert_eq!(names(&mut c), ["Starter Deck", "Zombies"]);
        let mut other = server.join_from(&d, IpAddr::V4(Ipv4Addr::new(10, 0, 0, 6)));
        assert_eq!(names(&mut other), ["Starter Deck"]);
    }

    #[test]
    fn a_deck_deleted_in_the_editor_is_noted_for_the_players_other_pcs_until_saved_again() {
        // Their launchers move the deck's file aside before the game starts (yo3_launcher::decks::write_missing), so the
        // deck doesn't come back from another PC's folder at its next save.
        let (server, d) = setup();
        let mut c = server.join_from(&d, ADDR);
        upload(&mut c, 1, "Dragons", &[10]);
        let delete = req_with(0x1F50, &[("delete_type", Value::U32(0)), ("deck_name", Value::text("Dragons"))]);
        assert_eq!(one(c.send(delete)).request(), Some(0x22CC));
        let removed = |d: &Arc<Mutex<Directory>>| { let d = d.lock().unwrap(); d.player(d.player_id_named("Yugi").unwrap()).unwrap().removed_decks.clone() };
        assert_eq!(removed(&d), ["Dragons"]);
        save_in_editor(&mut c, "Dragons", &[10]);
        assert!(removed(&d).is_empty(), "the name is a deck again");
    }

    #[test]
    fn the_client_uses_ten_decks_at_most() {
        let (server, d) = setup();
        let mut c = server.join_from(&d, ADDR);
        for i in 0..12 {
            upload(&mut c, 1, &format!("Deck {i}"), &[10]);
        }
        assert_eq!(names(&mut c).len(), 10);
    }

    #[test]
    fn kept_decks_survive_a_restart() {
        let dir = std::env::temp_dir().join(format!("yo3-decks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("accounts.json");
        let server = Server::with_world(world());
        {
            let d = Arc::new(Mutex::new(Directory::open(vec!["Yugi".into()], &file).unwrap()));
            let mut c = server.join_from(&d, ADDR);
            upload(&mut c, 1, "Dragons", &[10, 11]);
        }
        let d = Arc::new(Mutex::new(Directory::open(vec!["Yugi".into()], &file).unwrap()));
        let mut c = server.join_from(&d, ADDR);
        assert_eq!(names(&mut c), ["Starter Deck", "Dragons"]);
    }
}

fn has_item(record: &Message, id: u16) -> bool {
    let pbin = record.get("pbin").and_then(Value::as_bytes).expect("pbin");
    pbin[id as usize >> 3] & 1 << (id & 7) != 0
}

#[test]
fn the_official_decks_are_on_the_official_tab() {
    // Load Deck's Official tab (0x43D8D0) lists the deck recipes the player owns as items: each catalogue entry
    // (yo3pbininfo.bin) of kind 5 or 8 whose pbin bit is set, by its recipe id (the entry's a), read from the client's
    // own data/recipe files (0x52DC10). Every recipe names its item (pbin_no): the starter's (preset 2: 773) and the main
    // characters' decks (Yami Yugi's, Jaden's and Yusei's NPC decks, three each, e.g. Miracle Magic 615) are every
    // player's. They stay out of the player's own decks (0x22C8), which keep only the starter deck, so the ten decks
    // the client takes are the player's. Their cards are still owned, so a deck loaded from the tab passes the check.
    let yugi = Deck { id: 20, name: "Yugi - Miracle Magic".into(), main: vec![10, 40], extra: vec![], side: vec![], protector: 0 };
    let yusei = Deck { id: 261, name: "Yusei - Power of Bonds".into(), main: vec![50], extra: vec![60], side: vec![], protector: 0 };
    let world = World { official_decks: vec![yugi, yusei], official_items: vec![773, 615, 1621], ..world() };
    let mut c = Server::with_world(world).join(1001, "Yugi");
    let r = one(c.send(req(0x1F4E)));
    let names: Vec<String> = r.items.iter().filter_map(|d| d.get("deck_name").and_then(Value::as_str)).collect();
    assert_eq!(names, ["Starter Deck"]);
    let me = one(c.send(req(0x2CEE))).items.remove(0);
    assert!([773, 615, 1621].iter().all(|&id| has_item(&me, id)));
    assert!(!has_item(&me, 619));
    let Some(Value::Bin(cards)) = trunk(&mut c).get("cards").cloned() else { panic!("no cards") };
    // Row 10: twice in the starter deck and once in Yugi's; rows 40, 50, 60 once each.
    assert_eq!((cards[9], cards[39], cards[49], cards[59]), (3, 1, 1, 1));
}

#[test]
fn every_player_holds_our_official_decks() {
    // Our official decks (engine/added/decks/) are recipes the launcher adds to the game: catalogue row 3000 + slot
    // (kind 5, its recipe id 900 + slot), which the Official tab (0x43D8D0) lists for a player whose pbin bit is set
    // (live, 2026-12-13: recipe 900 at row 3000 listed last, Load filled the editor). Every player holds them.
    let deck = yo3_data::added::OfficialDeck { slot: 4, name: "Cyber Dragon".into(), description: String::new(), main: vec![1; 40], extra: vec![], anime_of: None };
    let added = yo3_data::added::Added { official_decks: vec![deck], ..Default::default() };
    let world = World { added: std::sync::Arc::new(added), ..world() };
    let mut c = Server::with_world(world).join(1001, "Yugi");
    let me = one(c.send(req(0x2CEE))).items.remove(0);
    assert!(has_item(&me, 3004));
    assert!(!has_item(&me, 3005));
    let list = one(c.send(req(0x1F49)));
    assert!(list.items.iter().all(|p| has_item(p, 3004)), "the player list too");
}

#[test]
fn an_official_decks_anime_list_takes_its_place_with_anime_cards_on() {
    // Both are recipes in the game's files; the player's items (the pbin bits the Official tab reads) say which is listed.
    let deck = |slot, anime_of| yo3_data::added::OfficialDeck { slot, name: "Ra".into(), description: String::new(), main: vec![1; 40], extra: vec![], anime_of };
    let added = std::sync::Arc::new(yo3_data::added::Added { official_decks: vec![deck(4, None), deck(5, None), deck(16, Some(5))], ..Default::default() });
    for (anime, shown) in [("off", [true, true, false]), ("on", [true, false, true])] {
        let world = World { added: added.clone(), ..world() };
        world.settings.set("anime-cards", anime).unwrap();
        let mut c = Server::with_world(world).join(1001, "Yugi");
        let me = one(c.send(req(0x2CEE))).items.remove(0);
        assert_eq!([3004, 3005, 3016].map(|item| has_item(&me, item)), shown, "anime cards {anime}");
    }
}

#[test]
fn a_retired_official_deck_leaves_the_official_tab_while_more_cards_are_off() {
    // A deck at least half cards out of play (with no stand-in) isn't held while their group is off; the others stay
    // (their recipes then hold the stand-ins: yo3-data's render_for).
    use yo3_data::added::{AddedCard, Group};
    let card = AddedCard { row: 21, cid: 1021, passcode: 4295, name: "Card Advance".into(), desc: "text".into(), a: 1021, b: 1, genre: 0,
        anime_only: false, token: false, boss: false, needs_more: false, note: String::new(), group: Some(Group::FutureBoosters), needs: vec![], stand_ins: vec![] };
    let deck = |slot, main: Vec<u16>| yo3_data::added::OfficialDeck { slot, name: "Deck".into(), description: String::new(), main, extra: vec![], ..Default::default() };
    let added = std::sync::Arc::new(yo3_data::added::Added { first_row: 21, cards: vec![card],
        official_decks: vec![deck(4, vec![1; 40]), deck(7, [21; 20].into_iter().chain([1; 20]).collect())], ..Default::default() });
    for (more, shown) in [("on", [true, true]), ("off", [true, false])] {
        let world = World { added: added.clone(), ..world() };
        world.settings.set("more-cards", more).unwrap();
        let mut c = Server::with_world(world).join(1001, "Yugi");
        let me = one(c.send(req(0x2CEE))).items.remove(0);
        assert_eq!([3004, 3007].map(|item| has_item(&me, item)), shown, "More Cards {more}");
    }
}

#[test]
fn the_player_list_carries_the_official_items_too() {
    // The player list's records (0x1F49 -> 0x2260) are what the client loads as its own player data at selection.
    let world = World { official_items: vec![773], ..world() };
    let mut c = Server::with_world(world).join(1001, "Yugi");
    let list = one(c.send(req(0x1F49)));
    assert!(list.items.iter().all(|p| has_item(p, 773)));
}
