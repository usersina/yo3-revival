//! Card protectors (sleeves) and flags between players (#100, #101): each player's game draws the opponent's card backs
//! with the protector the server pushes (`0x1982 {card_protector}`, kept in MainGamen `+0x83C`), and a replay's player
//! blocks carry each player's protector and country code, as Konami's logs do.
mod common;
use common::Server;
use yo3_proto::{Message, Value};
use yo3_server::front::DuelEntry;

fn protector_pushes(pushed: &[Message]) -> Vec<u32> {
    pushed.iter().filter(|m| m.request() == Some(0x1982)).filter_map(|m| m.get("card_protector").and_then(Value::as_u32)).collect()
}

/// Both picked their decks (Select Deck's upload names each one's protector): each gets the other's, once.
#[test]
fn each_player_gets_the_opponents_card_protector() {
    let server = Server::new();
    let (mut a, mut b) = (server.join(1001, "Yugi"), server.join(1002, "Kaiba"));
    let _ = (a.pushed(), b.pushed());
    let entry = |opponent: u32, protector: u32| DuelEntry { duel_id: Some(7), opponent: Some(opponent), protector, ..DuelEntry::default() };
    server.hub.lock().unwrap().enter_duel(1001, entry(1002, 12));
    assert!(protector_pushes(&a.pushed()).is_empty(), "nothing until the opponent picked theirs");
    server.hub.lock().unwrap().enter_duel(1002, entry(1001, 0));
    assert_eq!(protector_pushes(&a.pushed()), [0], "Yugi sees Kaiba's default backs");
    assert_eq!(protector_pushes(&b.pushed()), [12], "Kaiba sees Yugi's protector");
    assert_eq!(server.hub.lock().unwrap().sleeve(1001), 12, "kept for the replay and watchers");
}

/// The protector a player picks for a deck in Edit Deck comes with its save (`0x1F4F` without a duel) and is kept with
/// the deck: the deck list (`0x22C8`) gives it back, so the choice follows the player to another PC (#100).
#[test]
fn a_decks_protector_is_kept_and_listed_with_it() {
    use common::{one, req, req_with};
    use yo3_proto::Packet;
    let server = Server::new();
    let mut c = server.join(1001, "Yugi");
    let deck = Message::record().with("deck_name", Value::text("Gold sleeves")).with("card_protector", Value::U32(12))
        .with("main", Value::u16_be_array(&[100, 101, 102]));
    let Packet::Message(save) = req_with(0x1F4F, &[("update_type", Value::U32(1))]) else { unreachable!() };
    let _ = c.send(Packet::Message(save.item(deck)));
    let list = one(c.send(req(0x1F4E)));
    let kept = list.items.iter().find(|d| d.get("deck_name").and_then(Value::as_str).as_deref() == Some("Gold sleeves")).expect("the deck is listed");
    assert_eq!(kept.get("card_protector").and_then(Value::as_u32), Some(12));
}
