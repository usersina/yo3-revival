//! A player's decks as `.ydk` on any server they are signed in to (TLS operation 8, `yo3_tunnel::Client::decks`): the same
//! `decks`, `import`, `export`, `rename` and `delete` as the admin API's (`crate::ydk`), for the session's own account only, and
//! `preview`, an import that keeps nothing: what Edit Deck shows of a file before it is imported; and `check`, everything wrong
//! with the cards given (`main`, `extra`, `side` as rows: Edit Deck's open deck, saved or not; answered in `transport.rs`). Desktop's
//! Multiplayer tab sends them for a friend's server, where its player is no administrator.
//!
//! The request is deflated JSON `{op: "decks"|"preview"|"import"|"export"|"rename"|"delete", player?, name?, ydk?, deck?, lang?}` after
//! the session (`rename`: `deck` to `name`; `lang`: the game's number for the language of what it shows, English without one); the
//! answer is deflated JSON, the result with `ok: true`, or `{ok: false, error}`.
use std::io::Read;
use std::sync::{Arc, Mutex};
use serde_json::{Value as Json, json};
use crate::{accounts::Directory, deckcheck, front::{Deck, World}, lock::Locked, ydk};
use yo3_proto::words::Said;

/// What the operations read of the server, made once: every card (no Tokens), the rows every player starts with, the
/// starter deck and the passcodes.
pub struct DeckData {
    cards: Vec<crate::gifts::Card>,
    starting: Vec<u16>,
    starter: Option<Deck>,
    passcodes: ydk::Passcodes,
}

impl DeckData {
    pub fn from_world(world: &World) -> Result<DeckData, String> {
        let dir = world.engine_dir.clone().or_else(crate::engine::Engine::dir).ok_or("the rules engine's folder is missing")?;
        let passcodes = ydk::Passcodes::load(&dir)?;
        let mut cards: Vec<crate::gifts::Card> = world.cards.iter().filter(|(row, _)| world.card_kinds.get(row) != Some(&10))
            .map(|(&row, s)| crate::gifts::Card { row, cid: s.cid, art: 0, name: world.card_names.get(&s.cid).cloned().unwrap_or_default(), description: String::new() })
            .collect();
        cards.sort_by_key(|c| c.row);
        let starting = world.starter_deck.iter().chain(&world.official_decks).flat_map(Deck::cards).collect();
        Ok(DeckData { cards, starting, starter: world.starter_deck.clone(), passcodes })
    }
}

/// Inflates the request: at most [`yo3_tunnel::MAX_DECK_PLAIN`] bytes of a JSON object.
pub fn inflate(body: &[u8]) -> Option<Json> {
    let mut plain = Vec::new();
    flate2::read::DeflateDecoder::new(body).take(yo3_tunnel::MAX_DECK_PLAIN as u64 + 1).read_to_end(&mut plain).ok()?;
    if plain.len() > yo3_tunnel::MAX_DECK_PLAIN { return None }
    serde_json::from_slice::<Json>(&plain).ok().filter(Json::is_object)
}

/// The language a request wants its words in ([`yo3_proto::words`]).
pub fn lang_of(request: &Json) -> u32 { request["lang"].as_u64().and_then(|l| u32::try_from(l).ok()).unwrap_or(yo3_proto::words::ENGLISH) }

fn refused(error: &str) -> Json { json!({ "ok": false, "error": error }) }

/// The most card names a preview gives: its one line in the game cuts them.
const PREVIEW_NAMES: usize = 12;

/// The names of `deck`'s cards as the file has them, Main Deck first, each once with its copies.
fn names(deck: &Deck, cards: &[crate::gifts::Card]) -> Vec<String> {
    let mut seen: Vec<(&str, usize)> = vec![];
    for row in deck.main.iter().chain(&deck.extra) {
        let Ok(at) = cards.binary_search_by_key(row, |c| c.row) else { continue };
        let name = cards[at].name.as_str();
        match seen.iter_mut().find(|(n, _)| *n == name) { Some((_, k)) => *k += 1, None => seen.push((name, 1)) }
    }
    seen.into_iter().take(PREVIEW_NAMES).map(|(n, k)| if k > 1 { format!("{n} ×{k}") } else { n.to_owned() }).collect()
}

/// One request of the account `user_id` (the session's): its players only, the first when none is named. The answer, and
/// the deck an import kept or a preview would.
pub fn handle(request: &Json, user_id: u32, accounts: &Arc<Mutex<Directory>>, data: &DeckData) -> (Json, Option<Deck>) {
    let mut deck = None;
    let answer = answer(request, user_id, accounts, data, &mut deck);
    (answer, deck)
}

fn answer(request: &Json, user_id: u32, accounts: &Arc<Mutex<Directory>>, data: &DeckData, came: &mut Option<Deck>) -> Json {
    let mut d = accounts.locked();
    let Some(account) = d.account_of(user_id) else { return refused("session") };
    let mut players = account.players.clone();
    players.sort_by_key(|p| p.index);
    let named = request["player"].as_str().filter(|n| !n.is_empty());
    let Some(p) = (match named { Some(n) => players.iter().find(|p| p.name == n), None => players.first() }) else { return refused("player") };
    let Some(p) = d.player(p.player_id).cloned() else { return refused("player") };
    let decks = ydk::decks_of(&p, data.starter.as_ref());
    let cards = ydk::Cards { cards: &data.cards, starting: &data.starting, passcodes: &data.passcodes };
    let text = |k: &str| request[k].as_str().unwrap_or_default();
    let lang = lang_of(request);
    let answer: Result<Json, Said> = match request["op"].as_str().unwrap_or_default() {
        "decks" => Ok(ydk::list(&p.name, &decks)),
        // Edit Deck's open deck comes with its cards: it may not be saved.
        "export" if request["main"].is_array() => match rows_of(request) {
            Some(deck) => ydk::export_deck(&p.name, &Deck { name: text("deck").into(), ..deck }, &cards),
            None => return refused("bad_request"),
        },
        "export" => ydk::export_named(&p.name, &decks, text("deck"), &cards),
        "preview" => ydk::import_for(&p, &decks, text("name"), text("ydk"), &cards).map(|kept| {
            let mut v = kept.json(&p.name, lang);
            v["cards"] = names(&kept.deck, &data.cards).into();
            *came = Some(kept.deck);
            v
        }),
        "import" => ydk::import_for(&p, &decks, text("name"), text("ydk"), &cards).and_then(|kept| {
            d.update_player(p.player_id, |q| { q.uploaded.push(kept.deck.clone()); crate::front::keep_newest(&mut q.uploaded) })?;
            tracing::info!(user = user_id, player = %p.name, deck = %kept.deck.name, "[decks] a deck imported");
            let v = kept.json(&p.name, lang);
            *came = Some(kept.deck);
            Ok(v)
        }),
        op @ ("rename" | "delete") => {
            let mut changed = p.clone();
            let done = if op == "rename" { ydk::rename(&mut changed, data.starter.as_ref(), text("deck"), text("name")) }
                else { ydk::delete(&mut changed, data.starter.as_ref(), text("deck")) };
            done.map_err(Said::from).and_then(|message| {
                d.update_player(p.player_id, |q| {
                    (q.uploaded, q.starter_deleted, q.removed_decks) = (changed.uploaded.clone(), changed.starter_deleted, changed.removed_decks.clone());
                })?;
                tracing::info!(user = user_id, player = %p.name, deck = %text("deck"), "[decks] a deck {}", if op == "rename" { "renamed" } else { "deleted" });
                Ok(json!({ "player": p.name, "message": message }))
            })
        }
        _ => return refused("bad_request"),
    };
    match answer {
        Ok(mut v) => { v["ok"] = json!(true); v }
        // `full`: no other deck can be imported either.
        Err(message) => json!({ "ok": false, "error": "refused", "full": message == ydk::full(), "message": message.in_lang(lang) }),
    }
}

/// The deck of a `check`: `main`, `extra` and `side` as the game's rows. None when it isn't one.
pub fn rows_of(request: &Json) -> Option<Deck> {
    let list = |k: &str| -> Option<Vec<u16>> { request[k].as_array()?.iter().map(|r| r.as_u64().and_then(|r| u16::try_from(r).ok())).collect() };
    let deck = Deck { main: list("main")?, extra: list("extra")?, side: list("side")?, ..Default::default() };
    (deck.cards().count() <= ydk::MAX_CODES).then_some(deck)
}

/// What is wrong with a deck for Edit Deck's list: a row per card, its problems together, the worst first as
/// [`deckcheck::problems`] has them. `take` names the copies to take out, the Side Deck's first ("s12", "m345": the list and the row),
/// so the Main Deck keeps its cards while it can. The words are in the language `lang`.
pub fn problem_rows(world: &World, deck: &Deck, problems: &[deckcheck::Problem], lang: u32) -> Vec<Json> {
    use deckcheck::{List, Wrong};
    struct Row<'a> { first: &'a deckcheck::Problem, texts: Vec<Said>, take: Vec<String> }
    let cid = |row: u16| world.cards.get(&row).map(|c| c.cid);
    let same = |a: u16, b: u16| a == b || cid(a).is_some() && cid(a) == cid(b);
    let mut rows: Vec<Row> = vec![];
    for p in problems {
        let take: Vec<String> = p.row.into_iter().flat_map(|row| [List::Side, List::Extra, List::Main].into_iter().filter(|l| p.from.is_none_or(|f| f == *l))
            .flat_map(move |l| l.of(deck).iter().rev().filter(move |r| same(**r, row)).map(move |r| format!("{}{r}", l.letter())))).take(p.take as usize).collect();
        let mut texts = vec![p.text.clone()];
        if let (Wrong::NotOwned, Some(row)) = (p.kind, p.row) {
            let name = p.name.to_string();
            let cids: Vec<u16> = world.card_names.iter().filter(|(_, n)| **n == name).map(|(c, _)| *c).chain(cid(row)).collect();
            texts = vec![crate::sources::of_card(&cids, &world.card_sources)];
        }
        match rows.iter_mut().find(|r| matches!((r.first.row, p.row), (Some(a), Some(b)) if same(a, b))) {
            Some(r) => { r.texts.extend(texts); if take.len() > r.take.len() { r.take = take } }
            None => rows.push(Row { first: p, texts, take }),
        }
    }
    rows.into_iter().map(|r| {
        let copies = r.first.row.map_or(0, |row| deck.cards().filter(|c| same(*c, row)).count());
        json!({ "name": r.first.name.in_lang(lang), "row": r.first.row, "copies": copies, "short": r.first.short.in_lang(lang), "text": Said::Join(" ", r.texts).in_lang(lang), "take": r.take })
    }).collect()
}

/// Every deck the server keeps for the players of the account `user_id`, for its launcher (`/web/decks` over the relay):
/// Edit Deck takes only ten of the game's deck list (0x43FC60), so the launcher writes the files of the others the PC
/// lacks before the game starts (`yo3_launcher::decks::write_missing`), and removes the files of the decks renamed or
/// deleted (`removed`, `Player::removed_decks`). Each placed for the card profile now in use, as the deck list places them.
/// A player with decks of their own gets the starter deck first, as in the game's list (0x1F4E): a new PC then has them all
/// from its first start. One without gets none here: the game sets their starter deck up and selects it (starter.h).
/// `{players: [{name, decks: [{name, protector, main, extra, side}], removed: [name]}]}`, oldest deck first.
pub fn launcher_decks(world: &World, d: &Directory, user_id: u32) -> Json {
    let mut players = d.account_of(user_id).map(|a| a.players).unwrap_or_default();
    players.sort_by_key(|p| p.index);
    let players: Vec<Json> = players.iter().filter_map(|p| d.player(p.player_id)).map(|p| {
        let starter = world.starter_deck.as_ref().filter(|_| !p.starter_deleted && !p.uploaded.is_empty());
        let own = p.uploaded.iter().filter(|u| starter.is_none_or(|s| s.name != u.name));
        let decks: Vec<Json> = starter.into_iter().chain(own).map(|deck| world.place_deck(deck)).map(|deck| json!({
            "name": deck.name, "protector": deck.protector, "main": deck.main, "extra": deck.extra, "side": deck.side,
        })).collect();
        json!({ "name": p.name, "decks": decks, "removed": p.removed_decks })
    }).collect();
    json!({ "players": players })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn handle(request: &Json, user_id: u32, accounts: &Arc<Mutex<Directory>>, data: &DeckData) -> Json { super::handle(request, user_id, accounts, data).0 }

    #[test]
    fn the_launcher_gets_every_kept_deck_of_its_own_accounts_players() {
        let mut d = Directory::new(vec![]);
        d.add_account(&["Yugi".into(), "Yami".into()]).unwrap();
        d.add_account(&["Kaiba".into()]).unwrap();
        let deck = |name: &str, main: Vec<u16>| Deck { id: 0, name: name.into(), main, extra: vec![30], side: vec![], protector: 2 };
        for (who, decks) in [("Yugi", vec![deck("Dark Magic", vec![10, 11]), deck("Kuriboh", vec![12])]), ("Kaiba", vec![deck("Blue-Eyes", vec![13])])] {
            let id = d.player_id_named(who).unwrap();
            d.update_player(id, |p| p.uploaded = decks).unwrap();
        }
        let user = d.user_of("Yugi").unwrap();
        let got = launcher_decks(&World::new(vec![]), &d, user);
        assert_eq!(got, json!({ "players": [
            { "name": "Yugi", "decks": [
                { "name": "Dark Magic", "protector": 2, "main": [10, 11], "extra": [30], "side": [] },
                { "name": "Kuriboh", "protector": 2, "main": [12], "extra": [30], "side": [] } ], "removed": [] },
            { "name": "Yami", "decks": [], "removed": [] } ] }), "the account's players only, in their order");
        assert_eq!(launcher_decks(&World::new(vec![]), &d, 999_999), json!({ "players": [] }));
    }

    #[test]
    fn the_starter_deck_comes_with_the_decks_of_a_player_who_has_some() {
        let mut d = Directory::new(vec![]);
        d.add_account(&["Yugi".into(), "Yami".into()]).unwrap();
        let id = d.player_id_named("Yugi").unwrap();
        let deck = |name: &str| Deck { id: 0, name: name.into(), main: vec![10], extra: vec![], side: vec![], protector: 0 };
        d.update_player(id, |p| p.uploaded = vec![deck("Dark Magic"), deck("Starter Deck")]).unwrap();
        let mut world = World::new(vec![]);
        world.starter_deck = Some(deck("Starter Deck"));
        let user = d.user_of("Yugi").unwrap();
        let names = |d: &Directory| launcher_decks(&world, d, user)["players"].as_array().unwrap().iter()
            .map(|p| p["decks"].as_array().unwrap().iter().map(|k| k["name"].as_str().unwrap().to_owned()).collect()).collect::<Vec<Vec<String>>>();
        assert_eq!(names(&d), [vec!["Starter Deck".to_owned(), "Dark Magic".into()], vec![]], "none for Yami: the game makes that player's");
        d.update_player(id, |p| p.starter_deleted = true).unwrap();
        assert_eq!(names(&d)[0], ["Dark Magic", "Starter Deck"], "a deck of their own of that name");
    }

    #[test]
    fn a_request_acts_on_the_sessions_own_players_only() {
        let mut d = Directory::new(vec![]);
        let yugi = d.add_account(&["Yugi".into()]).unwrap();
        d.add_account(&["Kaiba".into()]).unwrap();
        let user = d.entries().find(|(_, _, a)| a.players.iter().any(|p| p.name == "Yugi")).map(|(_, _, a)| a.user_id).unwrap();
        let _ = yugi;
        let accounts = Arc::new(Mutex::new(d));
        let data = DeckData { cards: vec![crate::gifts::Card { row: 816, cid: 4007, art: 1, name: "Blue-Eyes White Dragon".into(), description: String::new() }],
            starting: vec![], starter: None, passcodes: ydk::Passcodes::default() };
        let listed = handle(&json!({ "op": "decks" }), user, &accounts, &data);
        assert_eq!((listed["ok"].as_bool(), listed["player"].as_str()), (Some(true), Some("Yugi")), "{listed}");
        assert_eq!(handle(&json!({ "op": "decks", "player": "Kaiba" }), user, &accounts, &data)["error"], "player", "another account's player");
        assert_eq!(handle(&json!({ "op": "decks" }), 999_999, &accounts, &data)["error"], "session");
        assert_eq!(handle(&json!({ "op": "nope" }), user, &accounts, &data)["error"], "bad_request");
        // No passcode is known here: a refusal with its words.
        let none = handle(&json!({ "op": "import", "ydk": "#main\n89631139\n" }), user, &accounts, &data);
        assert_eq!((none["ok"].as_bool(), none["error"].as_str()), (Some(false), Some("refused")), "{none}");
    }
}
