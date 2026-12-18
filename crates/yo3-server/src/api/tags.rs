//! `tag-card`: a player's card tagged (or untagged) by the host, as the chat's `tag CARD TAG` does (`card_tags.rs`):
//! every artwork of the card the player owns, Ace on a monster only, Ace and Trump moving off another card. Works on
//! a stopped server's data folder too, so a host can set up a player's tags before the game starts.
use serde_json::{Value, json};
use crate::{card_tags::{self, Tag}, lock::Locked, logins::Role, store::{self, AuditRow, Receipt}};
use super::{Api, Actor, Op, MutationError, MutationErrorCode, mutation::{fingerprint, validate_id}};

fn invalid(e: impl ToString) -> MutationError { MutationError::new(MutationErrorCode::InvalidRequest, e.to_string()) }
fn missing() -> MutationError { MutationError::new(MutationErrorCode::NotFound, "No such player.") }

impl Api {
    /// A card's kind (13 Spell, 14 Trap, else a monster) by Konami id: the running server's, else the game's files.
    fn card_kind(&self, cid: u16) -> Option<u32> {
        if let Some(w) = &self.world { return w.card_kinds.get(&cid).copied() }
        let (data, _) = crate::game_data(&self.game_dir).ok()?;
        data.cards.iter().find(|c| c.cid == cid).map(|c| c.kind)
    }

    pub(super) fn tag_card(&self, op: &Op, id: &str, actor: Actor<'_>, origin: &str) -> Result<Value, MutationError> {
        validate_id(id)?;
        let Op::TagCard { player, card, tag, off } = op else { return Err(invalid("not a card tag")) };
        let tag = Tag::parse(tag).ok_or_else(|| invalid(format!("{tag:?} isn't a tag: destiny, ace, trump or a-d.")))?;
        let gifts = self.gifts().map_err(|e| MutationError::new(MutationErrorCode::PersistenceFailed, format!("The card data is unavailable: {e}")))?;
        let starting = self.starting_rows();
        let d = self.accounts.locked();
        let identity = actor.resolve(&d, Role::Admin)?;
        let operation = op.name(); let hash = fingerprint(op)?;
        if let Some(result) = self.replay::<Value>(&identity.scope, id, &operation, &hash)? { return Ok(result) }
        let (player_id, player_name) = Self::deck_player(&d, player.as_deref()).ok_or_else(missing)?;
        let p = d.player(player_id).ok_or_else(missing)?;
        let mut owned: std::collections::BTreeMap<u16, u32> = Default::default();
        for &row in &starting { *owned.entry(row).or_default() += 1 }
        for (&row, &n) in &p.cards { *owned.entry(row).or_default() += n }
        for (&row, &n) in &p.given { if let Some(h) = owned.get_mut(&row) { *h = h.saturating_sub(n) } }
        owned.retain(|_, n| *n > 0);

        // The card: a Konami id, else a name (an exact name first, else the one card whose name holds it).
        let wanted = card.trim().to_lowercase();
        let cid = match wanted.parse::<u16>() {
            Ok(cid) if gifts.cards.iter().any(|c| c.cid == cid) => cid,
            _ => {
                let mut names: Vec<(&str, u16)> = gifts.cards.iter().filter(|c| c.name.to_lowercase().contains(&wanted)).map(|c| (c.name.as_str(), c.cid)).collect();
                names.sort(); names.dedup();
                match names.iter().find(|(n, _)| n.to_lowercase() == wanted) {
                    Some(&(_, cid)) => cid,
                    None => match names.as_slice() {
                        [] => return Err(invalid(format!("No card is named like {:?}.", card.trim()))),
                        [(_, cid)] => *cid,
                        more => return Err(invalid(format!("{} cards match {:?}: {}. Be more specific.", more.len(), card.trim(),
                            more.iter().take(6).map(|(n, _)| *n).collect::<Vec<_>>().join(", ")))),
                    },
                }
            }
        };
        let name = gifts.cards.iter().find(|c| c.cid == cid).map(|c| c.name.clone()).unwrap_or_default();
        let card_of = |row: u16| gifts.cards.iter().find(|c| c.row == row).map_or(row, |c| c.cid);
        let rows: Vec<u16> = owned.keys().copied().filter(|&r| card_of(r) == cid).collect();
        if rows.is_empty() { return Err(invalid(format!("{player_name} doesn't own {name}."))) }
        if !off && tag == Tag::Ace && matches!(self.card_kind(cid), Some(13 | 14) | None) {
            return Err(invalid(format!("Ace is a monster, and {name} isn't one. Trump can be any card.")));
        }
        let kept = match &self.data_dir { Some(dir) => card_tags::CardTags::at(dir).of(player_id).map_err(MutationError::persistence)?, None => Default::default() };
        let current = card_tags::owned(kept, &owned);
        let changed = card_tags::change(&current, &rows, tag, !off, card_of);
        let moved: Vec<String> = {
            let mut m: Vec<String> = changed.keys().filter(|r| !rows.contains(r)).filter_map(|&r| gifts.cards.iter().find(|c| c.row == r).map(|c| c.name.clone())).collect();
            m.sort(); m.dedup(); m
        };
        let mut after = current.clone();
        after.extend(changed.iter().map(|(&r, &m)| (r, m)));
        let has: Vec<&str> = card_tags::tags(rows.iter().fold(0, |m, r| m | after.get(r).copied().unwrap_or(0))).iter().map(|t| t.name()).collect();
        let mut message = format!("{name} now has {}.", if has.is_empty() { "no tags".to_string() } else { has.join(", ") });
        if changed.is_empty() { message = format!("{name} already has {}.", if has.is_empty() { "no tags".to_string() } else { has.join(", ") }) }
        if !moved.is_empty() { message.push_str(&format!(" {} moved from {}: a player has one.", tag.name(), moved.join(", "))) }
        let result = json!({ "player": player_name, "card": name, "tags": has, "moved_from": moved, "message": message });
        let row = AuditRow { at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true), actor: identity.by, origin: origin.into(), op: operation.clone(),
            target: op.target(), before: None, after: Some(json!({ "card": name, "tags": has })), detail: Some(json!({ "request_id": id })) };
        let receipt = Receipt { operation, input: hash, result: result.clone() };
        let player_now = p.clone();
        drop(d);
        match &self.data_dir {
            Some(dir) => store::together(dir, || {
                card_tags::CardTags::at(dir).write(player_id, &changed)?;
                store::audit(dir, &row)?;
                store::put_receipt(dir, &identity.scope, id, &receipt)
            }).map_err(MutationError::persistence)?,
            None => { self.memory.locked().push(row); self.receipts.locked().insert((identity.scope, id.into()), receipt); }
        }
        // A player online now plays their new Ace and Trump from their next duel, as after the chat's `tag`.
        if let (Some(hub), Some(world)) = (&self.hub, &self.world) {
            let mut hub = hub.locked();
            let kept = hub.card_tags.of(player_id);
            let signature = crate::front::card_signature(world, &player_now, kept);
            hub.sign(player_id, signature);
        }
        Ok(result)
    }
}
