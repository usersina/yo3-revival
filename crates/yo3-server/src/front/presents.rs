//! Presents between players (#136): cards from the sender's collection and BP, with a short message. The game only
//! receives presents (its PresentWindow, `0x2775`), so the server moves the goods in one committed step: both players,
//! the D-Mail and the audit row together, or nothing. What the receiver sees is the game's own: the present window, the
//! bell's mail, their cards and BP. The chat's `gift` command and the present screen both come here.
use std::collections::{BTreeMap, VecDeque};

use crate::accounts::Directory;
use super::{Hub, World, chat_note, commands::SERVER};
use crate::lock::Locked;
use crate::store::{self, AuditRow};
use yo3_proto::said;
use yo3_proto::words::{ENGLISH, Said};

/// What one account may give in a day (JST, as every time the game shows).
pub const CARDS_A_DAY: u32 = 20;
pub const BP_A_DAY: u32 = 2000;
/// Copies of one row a player may hold: the trunk counts them in a byte (`trade::trunk`).
const COPIES_MAX: u32 = 255;
/// The longest message, in characters.
pub const MESSAGE_MAX: usize = 120;

/// Cards on one page of the present screen (`tools/mod/flash/present-send`).
pub const PAGE: usize = 15;
/// Answers to the screen's sends kept for a repeated request.
const RECEIPTS: usize = 256;

/// What an account gave on the last day it gave anything.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Given { pub day: i32, pub cards: u32, pub bp: u32 }

impl Given {
    /// As of `day`: another day's count is over.
    pub fn on(self, day: i32) -> Given { if self.day == day { self } else { Given { day, cards: 0, bp: 0 } } }
}

/// Today's number, by the server's date (JST).
pub fn today() -> i32 {
    use chrono::Datelike;
    (chrono::Utc::now() + chrono::Duration::hours(9)).date_naive().num_days_from_ce()
}

/// A present as its sender put it together.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offer {
    pub to: (u32, String),
    /// CARD_Prop rows and copies.
    pub cards: Vec<(u16, u32)>,
    pub bp: u32,
    pub message: String,
}

impl Offer {
    pub fn count(&self) -> u32 { self.cards.iter().map(|(_, n)| n).sum() }

    /// Its cards one by one, as trades move them.
    fn rows(&self) -> Vec<u16> { self.cards.iter().flat_map(|&(row, n)| std::iter::repeat_n(row, n as usize)).collect() }

    /// "2 × Dark Magician and 500 BP".
    pub fn words(&self, world: &World) -> Said {
        let mut names: BTreeMap<String, (Said, u32)> = BTreeMap::new();
        for &(row, n) in &self.cards {
            let name = world.card_said(row);
            names.entry(name.to_string()).or_insert((name, 0)).1 += n;
        }
        let mut parts: Vec<Said> = names.into_values().map(|(name, n)| if n == 1 { name } else { Said::Join(" × ", vec![n.into(), name]) }).collect();
        if self.bp > 0 { parts.push(format!("{} BP", self.bp).into()); }
        Said::list(parts)
    }
}

/// A message as it is kept: one line of printable characters, at most [`MESSAGE_MAX`].
pub fn clean(message: &str) -> String {
    message.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).take(MESSAGE_MAX).collect()
}

/// The names of `player`'s saved decks that use more copies of `cards` than they would have left without them.
pub fn decks_short(world: &World, player: &super::Player, cards: &[(u16, u32)]) -> Vec<String> {
    let owned = crate::trade::collection(world, player);
    player.uploaded.iter().filter(|deck| cards.iter().any(|&(row, n)| {
        let used = deck.cards().filter(|r| *r == row).count() as u32;
        used > 0 && used > owned.get(&row).copied().unwrap_or(0).saturating_sub(n)
    })).map(|deck| deck.name.clone()).collect()
}

/// The present screen's sends that were answered: a request asked twice (its answer got lost) gets the first answer
/// again and moves nothing.
#[derive(Debug, Default)]
pub struct Receipts(VecDeque<(u32, u32, String)>);

impl Receipts {
    fn of(&self, player: u32, id: u32) -> Option<String> { self.0.iter().find(|(p, i, _)| (*p, *i) == (player, id)).map(|(_, _, a)| a.clone()) }
    fn keep(&mut self, player: u32, id: u32, answer: &str) {
        self.0.push_back((player, id, answer.into()));
        if self.0.len() > RECEIPTS { self.0.pop_front(); }
    }
}

/// The present screen's requests from the connection DLL (`/web/present/...`, tools/mod/present-send.h) for player `me`:
/// `cards?p=PAGE&q=SEARCH` (the collection, a page at a time) and `send?check=0|1&id=N&to=NAME&c=ROW:COPIES,...&bp=N&m=TEXT`
/// (`check=1` asks what would happen, `0` sends). A body starting with `!` says why not, `?` asks for the confirmation
/// and `=` says it was sent. The words are in the player's language; a search finds a card by its English name too.
pub fn answer(world: &World, hub: &std::sync::Mutex<Hub>, accounts: &std::sync::Mutex<Directory>, me: u32, route: &str, query: &str) -> (&'static str, String) {
    let fields = crate::panel::form(query);
    let field = |name: &str| fields.get(name).map_or("", String::as_str);
    let lang = hub.locked().lang_of(me).unwrap_or(ENGLISH);
    let no = |why: &Said| ("200 OK", format!("!{}", why.in_lang(lang)));
    match route {
        "cards" => {
            let lent = hub.locked().rentals.lent_by(me);
            let d = accounts.locked();
            let Some(player) = d.player(me) else { return ("409 Conflict", String::new()) };
            let given = d.given_by(me).on(today());
            let wanted = field("q").trim().to_lowercase();
            let mut cards: Vec<(String, u16, u32)> = crate::trade::collection(world, player).into_iter()
                .filter(|&(row, n)| n > 0 && world.cards.contains_key(&row) && crate::deckcheck::out_of_play(world, row).is_none())
                .map(|(row, n)| (world.card_said(row), row, n))
                .filter(|(name, _, _)| wanted.is_empty() || [lang, ENGLISH].iter().any(|l| crate::sources::matches(&name.in_lang(*l).to_lowercase(), &wanted)))
                .map(|(name, row, n)| (name.in_lang(lang), row, n)).collect();
            cards.sort_by_key(|c| (c.0.to_lowercase(), c.1));
            let pages = cards.len().div_ceil(PAGE).max(1);
            let page = field("p").parse::<usize>().unwrap_or(0).min(pages - 1);
            let mut out = format!("me|{}|{}|{}\npage|{page}|{pages}|{}\n", d.player_bp(me).unwrap_or(0),
                CARDS_A_DAY.saturating_sub(given.cards), BP_A_DAY.saturating_sub(given.bp), cards.len());
            for (name, row, n) in cards.iter().skip(page * PAGE).take(PAGE) {
                let art = world.card_arts.get(row).copied().unwrap_or(1).max(1);
                let free = n.saturating_sub(lent.iter().filter(|r| *r == row).count() as u32);
                out += &format!("card|{row}|{}|{art}|{n}|{free}|{name}\n", world.cards[row].cid);
            }
            ("200 OK", out)
        }
        "send" => {
            let mut goods: BTreeMap<u16, u32> = BTreeMap::new();
            for part in field("c").split(',').filter(|p| !p.is_empty()) {
                let Some((row, n)) = part.split_once(':').and_then(|(r, n)| Some((r.parse::<u16>().ok()?, n.parse::<u32>().ok()?))) else {
                    return ("400 Bad Request", String::new())
                };
                let copies = goods.entry(row).or_default();
                *copies = copies.saturating_add(n);
            }
            let (Ok(id), Ok(bp)) = (field("id").parse::<u32>(), field("bp").parse::<u32>()) else { return ("400 Bad Request", String::new()) };
            let named = accounts.locked().player_named(field("to")).map(|(id, _, name)| (id, name));
            let Some(to) = named else { return no(&said!("There is no player of that name.")) };
            let offer = Offer { to, cards: goods.into_iter().collect(), bp, message: clean(field("m")) };
            if field("check") == "1" {
                let hub = hub.locked();
                let d = accounts.locked();
                if let Err(why) = hub.check_present(world, &d, me, &offer) { return no(&why) }
                let short = d.player(me).map(|p| decks_short(world, p, &offer.cards)).unwrap_or_default();
                let ask = if short.is_empty() { said!("Give {0} to {1}? A present can't be taken back.", offer.words(world), &offer.to.1) }
                    else { said!("Give {0} to {1}? Your deck {2} would be a card short. A present can't be taken back.", offer.words(world), &offer.to.1, short.join(", ")) };
                return ("200 OK", format!("?{}", ask.in_lang(lang)))
            }
            let mut hub = hub.locked();
            if let Some(before) = hub.present_receipts.of(me, id) { return ("200 OK", before) }
            match hub.send_present(world, me, &offer) {
                Ok(_) => {
                    let sent = format!("={}", said!("Sent to {0}: {1}.", &offer.to.1, offer.words(world)).in_lang(lang));
                    hub.present_receipts.keep(me, id, &sent);
                    ("200 OK", sent)
                }
                Err(why) => no(&why),
            }
        }
        _ => ("404 Not Found", String::new()),
    }
}

impl Hub {
    /// Whether `from` can give `offer` now, by the rules of #136, or why not in the player's words.
    pub fn check_present(&self, world: &World, d: &Directory, from: u32, offer: &Offer) -> Result<(), Said> {
        let settings = world.settings.now();
        let to = offer.to.0;
        let name = &offer.to.1;
        if !settings.presents { return Err(said!("Presents are turned off on this server.")) }
        let (Some(me), Some(them)) = (d.player(from), d.player(to)) else { return Err(said!("There is no player named {0}.", name)) };
        if d.user_of_player(from) == d.user_of_player(to) { return Err(said!("You can't send a present to yourself.")) }
        // `Hub::linked` would take the accounts' lock, which the caller holds.
        if settings.linked_fair && d.players_linked(from, to, crate::logins::now()) { return Err(said!("You and {0} play from one place, so you can't send each other presents.", name)) }
        if self.social.ignores(to, from) { return Err(said!("{0} takes no presents from you.", name)) }
        let now = crate::logins::now();
        if d.user_of_player(from).and_then(|u| d.login_by_id(u)).is_some_and(|l| l.refusal(now).is_some()) {
            return Err(said!("Your account can't send presents now."))
        }
        if !offer.message.is_empty() && d.mute_of_player(from, now).is_some() { return Err(said!("You are muted, so your present can't carry a message.")) }
        if self.in_scene(from) { return Err(said!("Finish your trade first.")) }
        let count = offer.count();
        if count == 0 && offer.bp == 0 { return Err(said!("Choose a card or some BP to give.")) }
        if offer.cards.iter().any(|(_, n)| *n == 0) { return Err(said!("Give at least one copy.")) }
        let given = d.given_by(from).on(today());
        if given.cards.saturating_add(count) > CARDS_A_DAY {
            return Err(said!("You can give {0} cards a day: {1} left today.", CARDS_A_DAY, CARDS_A_DAY.saturating_sub(given.cards)))
        }
        if given.bp.saturating_add(offer.bp) > BP_A_DAY {
            return Err(said!("You can give {0} BP a day: {1} left today.", BP_A_DAY, BP_A_DAY.saturating_sub(given.bp)))
        }
        let have = d.player_bp(from).unwrap_or(0);
        if offer.bp > have { return Err(said!("You have {0} BP.", have)) }
        if d.player_bp(to).unwrap_or(0).checked_add(offer.bp).is_none() { return Err(said!("{0} can't hold more BP.", name)) }
        for &(row, _) in &offer.cards {
            if let Some(group) = crate::deckcheck::out_of_play(world, row) {
                return Err(said!("{0} needs {1} cards, which are off on this server.", world.card_said(row), group.title()))
            }
        }
        if !crate::trade::owns(world, me, &self.rentals.lent_by(from), &offer.rows()) {
            return Err(said!("You don't have those cards to give (cards you lent out stay yours but can't be given)."))
        }
        let theirs = crate::trade::collection(world, them);
        let mut adding: BTreeMap<u16, u32> = BTreeMap::new();
        for &(row, n) in &offer.cards { *adding.entry(row).or_default() += n; }
        if let Some((row, _)) = adding.iter().find(|(row, n)| theirs.get(row).copied().unwrap_or(0) + **n > COPIES_MAX) {
            return Err(said!("{0} can't hold more copies of {1}.", name, world.card_said(*row)))
        }
        if self.mail.count(to) >= crate::mail::MAX_WAITING { return Err(said!("{0}'s mailbox is full.", name)) }
        Ok(())
    }

    /// Sends a present: checked again and saved in one step under the accounts' lock, then shown. The sender's BP after it.
    pub fn send_present(&mut self, world: &World, from: u32, offer: &Offer) -> Result<u32, Said> {
        let directory = self.directory.clone().ok_or_else(|| said!("Presents need a saved account."))?;
        let mut d = directory.locked();
        self.check_present(world, &d, from, offer)?;
        let sender = d.player(from).map(|p| p.name.clone()).unwrap_or_default();
        let to = offer.to.0;
        let count = |d: &Directory, id: u32| -> serde_json::Value {
            let owned = d.player(id).map(|p| crate::trade::collection(world, p)).unwrap_or_default();
            let cards: Vec<_> = offer.cards.iter().map(|(row, _)| serde_json::json!({ "row": row, "count": owned.get(row).copied().unwrap_or(0) })).collect();
            serde_json::json!({ "player_id": id, "bp": d.player_bp(id), "cards": cards })
        };
        let before = serde_json::json!({ "from": count(&d, from), "to": count(&d, to) });
        let mut next = d.prepare_present(from, to, &offer.rows(), offer.bp, today())?;
        let after = serde_json::json!({ "from": count(&next, from), "to": count(&next, to) });
        let words = offer.words(world);
        let said = if offer.message.is_empty() { String::new() } else { format!("\n\n\"{}\"", offer.message) };
        // In the receiver's language while they are here; a mail for someone who isn't is in English.
        let lang = self.lang_of(to).unwrap_or(ENGLISH);
        let told = said!("{0} sent you a present: {1}.", &sender, words.clone()).in_lang(lang);
        let back = said!("It is yours already. To send one back, click their name, then Send a Present (or whisper gift to Server).");
        let body = format!("{told}{said}\n\n{}", back.in_lang(lang));
        let mail = self.bp_mail().prepare_from((from, &sender), (to, &offer.to.1), &said!("A present for you").in_lang(lang), body)?;
        if let Some(dir) = self.records_file.as_deref().and_then(std::path::Path::parent).map(std::path::Path::to_path_buf) {
            let row = AuditRow { at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true), actor: format!("player:{sender}"), origin: "game".into(),
                op: "player-present".into(), target: offer.to.1.clone(), before: Some(before), after: Some(after),
                detail: Some(serde_json::json!({ "user": sender, "from_id": from, "to_id": to, "cards": offer.cards, "bp": offer.bp, "message": offer.message })) };
            store::together(&dir, || { next.persist()?; mail.persist()?; store::audit(&dir, &row) }).map_err(|e| {
                tracing::warn!("[present] {sender} -> {}: not saved, nothing moved: {e}", offer.to.1);
                said!("The present could not be saved, so nothing was sent. Try again later.")
            })?;
        }
        *d = next;
        let (left, theirs) = (d.player_bp(from).unwrap_or(0), d.player_bp(to).unwrap_or(0));
        let (mine, others) = (d.account_players(from), d.account_players(to));
        let trunk = |id: u32| d.player(id).filter(|_| !offer.cards.is_empty()).map(|p| crate::trade::trunk(world, p));
        let (from_trunk, to_trunk) = (trunk(from), trunk(to));
        drop(d);
        let shown: Vec<u16> = offer.rows().into_iter().take(5).collect();
        let present = (!shown.is_empty()).then_some(crate::shop::Present::Gift { cards: shown });
        self.publish_gift(mail, to, to_trunk.as_ref(), present);
        if let Some(trunk) = from_trunk && !self.matches.values().any(|m| m.players.contains(&from)) { self.push(from, &trunk); }
        if offer.bp > 0 { self.push_bp(&mine, left); self.push_bp(&others, theirs); }
        let line = if offer.message.is_empty() { String::new() } else { format!(" \"{}\"", offer.message) };
        self.push(to, &chat_note(SERVER, &format!("{told}{line}")));
        tracing::info!(player = from, to, bp = offer.bp, cards = offer.count(), "[present] {sender} -> {}: {words}", offer.to.1);
        Ok(left)
    }
}
