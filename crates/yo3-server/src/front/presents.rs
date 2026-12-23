//! Presents between players (#136): cards from the sender's collection and BP, with a short message. The game only
//! receives presents (its PresentWindow, `0x2775`), so the server moves the goods in one committed step: both players,
//! the D-Mail and the audit row together, or nothing. What the receiver sees is the game's own: the present window, the
//! bell's mail, their cards and BP. The chat's `gift` command and the present screen both come here.
use std::collections::BTreeMap;

use crate::accounts::Directory;
use super::{Hub, World, chat_note, commands::SERVER};
use crate::lock::Locked;
use crate::store::{self, AuditRow};

/// What one account may give in a day (JST, as every time the game shows).
pub const CARDS_A_DAY: u32 = 20;
pub const BP_A_DAY: u32 = 2000;
/// Copies of one row a player may hold: the trunk counts them in a byte (`trade::trunk`).
const COPIES_MAX: u32 = 255;
/// The longest message, in characters.
pub const MESSAGE_MAX: usize = 120;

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
    pub fn words(&self, world: &World) -> String {
        let mut names: BTreeMap<String, u32> = BTreeMap::new();
        for &(row, n) in &self.cards { *names.entry(card_name(world, row)).or_default() += n; }
        let mut parts: Vec<String> = names.into_iter().map(|(name, n)| if n == 1 { name } else { format!("{n} × {name}") }).collect();
        if self.bp > 0 { parts.push(format!("{} BP", self.bp)); }
        match parts.split_last() {
            Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
            Some((last, _)) => last.clone(),
            None => String::new(),
        }
    }
}

/// A row's card by name.
pub fn card_name(world: &World, row: u16) -> String {
    world.cards.get(&row).and_then(|c| world.card_names.get(&c.cid)).cloned().unwrap_or_else(|| format!("card {row}"))
}

/// A message as it is kept: one line of printable characters, at most [`MESSAGE_MAX`].
pub fn clean(message: &str) -> String {
    message.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).take(MESSAGE_MAX).collect()
}

impl Hub {
    /// Whether `from` can give `offer` now, by the rules of #136, or why not in the player's words.
    pub fn check_present(&self, world: &World, d: &Directory, from: u32, offer: &Offer) -> Result<(), String> {
        let settings = world.settings.now();
        let to = offer.to.0;
        let name = &offer.to.1;
        if !settings.presents { return Err("Presents are turned off on this server.".into()) }
        let (Some(me), Some(them)) = (d.player(from), d.player(to)) else { return Err(format!("There is no player named {name}.")) };
        if d.user_of_player(from) == d.user_of_player(to) { return Err("You can't send a present to yourself.".into()) }
        // `Hub::linked` would take the accounts' lock, which the caller holds.
        if settings.linked_fair && d.players_linked(from, to, crate::logins::now()) { return Err(format!("You and {name} play from one place, so you can't send each other presents.")) }
        if self.social.ignores(to, from) { return Err(format!("{name} takes no presents from you.")) }
        let now = crate::logins::now();
        if d.user_of_player(from).and_then(|u| d.login_by_id(u)).is_some_and(|l| l.refusal(now).is_some()) {
            return Err("Your account can't send presents now.".into())
        }
        if !offer.message.is_empty() && d.mute_of_player(from, now).is_some() { return Err("You are muted, so your present can't carry a message.".into()) }
        if self.in_scene(from) { return Err("Finish your trade first.".into()) }
        let count = offer.count();
        if count == 0 && offer.bp == 0 { return Err("Choose a card or some BP to give.".into()) }
        if offer.cards.iter().any(|(_, n)| *n == 0) { return Err("Give at least one copy.".into()) }
        let given = d.given_by(from).on(today());
        if given.cards.saturating_add(count) > CARDS_A_DAY {
            return Err(format!("You can give {CARDS_A_DAY} cards a day: {} left today.", CARDS_A_DAY.saturating_sub(given.cards)))
        }
        if given.bp.saturating_add(offer.bp) > BP_A_DAY {
            return Err(format!("You can give {BP_A_DAY} BP a day: {} left today.", BP_A_DAY.saturating_sub(given.bp)))
        }
        let have = d.player_bp(from).unwrap_or(0);
        if offer.bp > have { return Err(format!("You have {have} BP.")) }
        if d.player_bp(to).unwrap_or(0).checked_add(offer.bp).is_none() { return Err(format!("{name} can't hold more BP.")) }
        for &(row, _) in &offer.cards {
            if let Some(group) = crate::deckcheck::out_of_play(world, row) {
                return Err(format!("{} needs {} cards, which are off on this server.", card_name(world, row), group.title()))
            }
        }
        if !crate::trade::owns(world, me, &self.rentals.lent_by(from), &offer.rows()) {
            return Err("You don't have those cards to give (cards you lent out stay yours but can't be given).".into())
        }
        let theirs = crate::trade::collection(world, them);
        let mut adding: BTreeMap<u16, u32> = BTreeMap::new();
        for &(row, n) in &offer.cards { *adding.entry(row).or_default() += n; }
        if let Some((row, _)) = adding.iter().find(|(row, n)| theirs.get(row).copied().unwrap_or(0) + **n > COPIES_MAX) {
            return Err(format!("{name} can't hold more copies of {}.", card_name(world, *row)))
        }
        if self.mail.count(to) >= crate::mail::MAX_WAITING { return Err(format!("{name}'s mailbox is full.")) }
        Ok(())
    }

    /// Sends a present: checked again and saved in one step under the accounts' lock, then shown. The sender's BP after it.
    pub fn send_present(&mut self, world: &World, from: u32, offer: &Offer) -> Result<u32, String> {
        let directory = self.directory.clone().ok_or("Presents need a saved account.")?;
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
        let body = format!("{sender} sent you a present: {words}.{said}\n\nIt is yours already. Send one back: whisper gift to Server.");
        let mail = self.bp_mail().prepare_from((from, &sender), (to, &offer.to.1), "A present for you", body)?;
        if let Some(dir) = self.records_file.as_deref().and_then(std::path::Path::parent).map(std::path::Path::to_path_buf) {
            let row = AuditRow { at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true), actor: format!("player:{sender}"), origin: "game".into(),
                op: "player-present".into(), target: offer.to.1.clone(), before: Some(before), after: Some(after),
                detail: Some(serde_json::json!({ "user": sender, "from_id": from, "to_id": to, "cards": offer.cards, "bp": offer.bp, "message": offer.message })) };
            store::together(&dir, || { next.persist()?; mail.persist()?; store::audit(&dir, &row) }).map_err(|e| {
                tracing::warn!("[present] {sender} -> {}: not saved, nothing moved: {e}", offer.to.1);
                "The present could not be saved, so nothing was sent. Try again later.".to_string()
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
        self.push(to, &chat_note(SERVER, &format!("{sender} sent you a present: {words}.{line}")));
        tracing::info!(player = from, to, bp = offer.bp, cards = offer.count(), "[present] {sender} -> {}: {words}", offer.to.1);
        Ok(left)
    }
}
