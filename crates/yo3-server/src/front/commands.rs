//! Chat commands: lines the server answers to the sender alone, in their chat window (#63, #58, #55, #44).
//!
//! The game handles its own `/` commands (`/h` lists them) and refuses an unknown one ("That command is not
//! available.") before anything is sent, but `/p NAME MESSAGE` goes to the server as a whisper (`chat_type` 0, `to_name`
//! NAME, `chat_str` MESSAGE; live). So the server is a player named [`SERVER`]: `/p Server banlist` is the command
//! `banlist`, answered privately (the game keeps `/p Server ` in the input, so the next command is just typed). A
//! line in a chat room that starts with `!` and a command's name does the same. Nothing of either is sent on.
use std::collections::BTreeMap;

use yo3_proto::Message;

use super::{FrontSession, chat_note};
use crate::lock::Locked;

/// The name a whisper goes to for the server's commands.
pub const SERVER: &str = "Server";

/// The commands, by the word that starts them.
const COMMANDS: [&str; 23] = ["help", "banlist", "draw", "draw5", "where", "pack", "report", "bug", "recipes", "flag", "country", "deck", "decks", "h", "dev", "tag", "untag", "tags", "hints", "gift", "present", "tagduel", "td"];

/// The longest reason a command's help line and answers may run: the game's chat window wraps longer lines.
const LINE: usize = 110;

/// Splits a line into its command word and the rest, if it is a command: any line whispered to [`SERVER`], or a line in
/// a chat room that starts with `!` and names a command.
pub fn parse(text: &str, whisper_to: Option<&str>) -> Option<(String, String)> {
    let text = text.trim();
    let to_server = whisper_to.is_some_and(|n| n.trim().eq_ignore_ascii_case(SERVER));
    let body = match text.strip_prefix('!') {
        Some(rest) => rest,
        None if to_server => text.strip_prefix('/').unwrap_or(text),
        None => return None,
    };
    let (word, rest) = body.trim_start().split_once(char::is_whitespace).unwrap_or((body.trim_start(), ""));
    let word = word.to_lowercase();
    (to_server || COMMANDS.contains(&word.as_str())).then(|| (word, rest.trim().to_string()))
}

/// `items` joined into chat lines of at most [`LINE`] characters.
fn wrap(head: &str, items: &[String], separator: &str) -> Vec<String> {
    let mut lines = vec![];
    let mut line = head.to_string();
    for (i, item) in items.iter().enumerate() {
        let piece = if i + 1 < items.len() { format!("{item}{separator}") } else { item.clone() };
        if line.chars().count() + piece.chars().count() > LINE && !line.trim().is_empty() && line != head {
            lines.push(std::mem::take(&mut line));
            line = "  ".to_string();
        }
        line.push_str(&piece);
    }
    lines.push(line);
    lines
}

/// `pack NAME` (#73): every card of the booster pack whose name has NAME in it, by rarity, the rarest first (a long tier
/// by its count); `pack` alone lists the packs on sale.
pub fn pack_command(query: &str, packs: &[crate::shop::PackList], cost: u32) -> Vec<String> {
    // A long tier (a beginner's pack holds 155 commons) would fill the chat window: its count, and the page lists it.
    const TIER_MAX: usize = 30;
    let page = "Every card is on the Packs page: Main Menu, Leaderboard, then Packs in the bar.";
    if packs.is_empty() { return vec!["This server has no booster packs on sale.".into()] }
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        let names: Vec<String> = packs.iter().map(|p| p.name.clone()).collect();
        let mut lines = wrap("Packs: ", &names, ", ");
        lines.push("Type pack NAME (or part of it) for its cards.".into());
        return lines
    }
    let found: Vec<&crate::shop::PackList> = match packs.iter().find(|p| p.name.to_lowercase() == query) {
        Some(exact) => vec![exact],
        None => packs.iter().filter(|p| crate::sources::matches(&p.name.to_lowercase(), &query)).collect(),
    };
    let shown: String = query.chars().take(40).collect();
    match found[..] {
        [] => vec![format!("No pack is named like \"{shown}\". Type pack alone for the list.")],
        [pack] => {
            let mut lines = vec![format!("{} ({} BP for 5 cards):", pack.name, pack.price(cost))];
            for (i, cards) in pack.tiers.iter().enumerate().rev().filter(|(_, cards)| pack.special.is_none() || !cards.is_empty()) {
                let rarity = crate::shop::rarity(i, pack.tiers.len());
                if cards.len() > TIER_MAX { lines.push(format!("{rarity}: {} cards (see the Packs page)", cards.len())) }
                else { lines.extend(wrap(&format!("{rarity}: "), cards, ", ")) }
            }
            lines.push(page.into());
            lines
        }
        _ => {
            let names: Vec<String> = found.iter().map(|p| p.name.clone()).collect();
            let mut lines = wrap(&format!("{} packs match \"{shown}\": ", found.len()), &names, ", ");
            lines.push("Type more of the name.".into());
            lines
        }
    }
}

impl FrontSession {
    /// A chat line that is a command: what to answer the sender, as chat lines. None: it is ordinary chat.
    pub(super) fn chat_command(&mut self, text: &str, whisper_to: Option<&str>) -> Option<Vec<String>> {
        let (word, rest) = parse(text, whisper_to)?;
        Some(match word.as_str() {
            "banlist" => self.banlist_command(&rest),
            "draw" | "draw5" => self.draw_command(&rest, word == "draw5"),
            "where" => {
                let sources: Vec<_> = self.world.card_sources.iter().cloned().chain(crate::shop::special_sources(&self.world)).collect();
                crate::sources::answer(&rest, &self.world.card_names, &sources)
            },
            "pack" | "packs" => pack_command(&rest, &crate::shop::lists_now(&self.world), self.world.settings.now().shop.pack_cost),
            "report" => self.report_command(&rest),
            "bug" => self.bug_command(&rest),
            "recipes" => self.recipes_command(&rest),
            "deck" | "decks" => self.deck_command(&rest),
            "flag" | "country" => self.flag_command(&rest),
            "dev" => self.dev_command(&rest),
            "tag" => self.tag_command(&rest, true),
            "untag" => self.tag_command(&rest, false),
            "tags" => self.tags_command(),
            "hints" => self.hints_command(&rest),
            "gift" | "present" => self.gift_command(&rest),
            "tagduel" | "td" => self.tagduel_command(&rest),
            _ => help(),
        })
    }

    /// `banlist` shows the banlist the player logs in with; `banlist NAME` chooses one and `banlist default` goes back to
    /// the server's (#63). It is kept for the account (the game asks for it at login, before a player is chosen) and
    /// reaches the game at its next login, which is when the game checks its decks against it.
    fn banlist_command(&mut self, arg: &str) -> Vec<String> {
        let world = self.world.clone();
        let name_of = |id: u32| world.banlist_names().iter().find(|(k, _)| *k == id).map_or_else(|| format!("banlist {id}"), |(_, n)| n.clone());
        let server_default = world.settings.now().login_regulation;
        let choices: Vec<String> = world.banlist_names().iter().map(|(_, n)| n.clone()).collect();
        let usage = |lead: String| {
            let mut lines = vec![lead];
            lines.extend(wrap("Choices: ", &choices, ", "));
            lines.push("Type banlist NAME to choose one, or banlist default for the server's.".into());
            lines
        };
        let Some(directory) = self.directory.clone() else { return vec!["Your banlist can't be saved on this server.".into()] };
        let own = directory.locked().account_of(self.account.user_id).and_then(|a| a.banlist);
        let arg = arg.trim();
        if arg.is_empty() {
            let shown = match own {
                Some(id) => format!("Your banlist for duels against the computer is {} (your choice; Auto Duel uses {}).", name_of(id), name_of(server_default)),
                None => format!("Your banlist is {} (the server's).", name_of(server_default)),
            };
            return usage(shown);
        }
        let chosen = if arg.eq_ignore_ascii_case("default") {
            None
        } else if choices.is_empty() {
            return vec!["This server doesn't know the game's banlists yet: ask the host.".into()];
        } else {
            match crate::regulation_by(arg, &world.banlist_names()) {
                Ok(id) => Some(id),
                Err(_) => return usage(format!("There is no banlist \"{}\".", arg.chars().take(40).collect::<String>())),
            }
        };
        let _ = directory;
        self.set_personal_regulation(chosen).unwrap_or_else(|e| vec![e])
    }

    /// `hints on|off` chooses whether a duel's chat window says what to click (`Translator::click_hint`); off by default.
    /// Kept for the account; it applies from the player's next duel (the deck pick hands it to the duel).
    fn hints_command(&mut self, arg: &str) -> Vec<String> {
        let Some(directory) = self.directory.clone() else { return vec!["Your hints setting can't be saved on this server.".into()] };
        let now = self.hints_on();
        let on = match arg.trim().to_ascii_lowercase().as_str() {
            "" => return vec![format!("Duel hints are {} for you. Type hints on or hints off; it applies from your next duel.", if now { "on" } else { "off" })],
            "on" => true,
            "off" => false,
            _ => return vec!["Type hints on or hints off.".into()],
        };
        if directory.locked().set_hints_of(self.account.user_id, on).is_err() {
            return vec!["Your hints setting could not be saved: try again.".into()];
        }
        self.account.hints = on;
        vec![if on { "Duel hints are on: the chat says what to click. They apply from your next duel." } else { "Duel hints are off. They apply from your next duel." }.into()]
    }

    /// `flag CODE` chooses the country flag others see (#81): the game has no place to choose it (its Detailed Search only
    /// filters by it, and Konami's server took it from the account), so the account keeps the code, as the host's
    /// `set-country` does, and others see it at once. `flag auto` follows the game's language again; `flag` alone shows it.
    fn flag_command(&mut self, arg: &str) -> Vec<String> {
        let usage = "Type flag CODE with your country's two-letter code (flag BR for Brazil, flag US, flag FR), or flag auto for your game's language.";
        let Some(directory) = self.directory.clone() else { return vec!["Your flag can't be saved on this server.".into()] };
        let arg = arg.trim();
        if arg.is_empty() {
            let chosen = directory.locked().account_of(self.account.user_id).is_some_and(|a| !a.country.is_empty());
            let flag = self.player().country.clone();
            let whose = if chosen { "" } else { " (from your game's language)" };
            return vec![format!("Your flag is {flag}{whose}."), usage.into()];
        }
        let code = if arg.eq_ignore_ascii_case("auto") { String::new() } else { arg.to_ascii_uppercase() };
        let known = |c: &str| if self.world.countries.is_empty() { c.len() == 2 && c.bytes().all(|b| b.is_ascii_uppercase()) } else { self.world.countries.iter().any(|k| k == c) };
        if !code.is_empty() && !known(&code) {
            return vec![format!("The game has no flag for \"{}\".", arg.chars().take(20).collect::<String>()), usage.into()];
        }
        if let Err(e) = directory.locked().set_country_of(self.account.user_id, &code) {
            tracing::warn!("[chat] flag not saved: {e}");
            return vec!["Your flag could not be saved: try again.".into()];
        }
        self.account.country = code.clone();
        self.apply_country();
        {
            let mut hub = self.hub();
            for player in &self.account.players {
                hub.refresh(player);
            }
        }
        let flag = self.player().country.clone();
        let whose = if code.is_empty() { " (from your game's language)" } else { "" };
        vec![format!("Your flag is now {flag}{whose}. Others see it now; your own game shows it from your next login.")]
    }

    /// `draw [N] [DECK]` (and `draw5`) deals N cards (5 by default, at most [`MAX_DRAW`]) at random from the player's
    /// newest saved or picked deck, or the one named DECK, to see what an opening hand could be (#58).
    fn draw_command(&mut self, arg: &str, five: bool) -> Vec<String> {
        const MAX_DRAW: usize = 10;
        let mut words = arg.split_whitespace().peekable();
        let mut count = 5;
        if !five && let Some(n) = words.peek().and_then(|w| w.parse::<usize>().ok()) {
            count = n.clamp(1, MAX_DRAW);
            words.next();
        }
        let wanted = words.collect::<Vec<_>>().join(" ").to_lowercase();
        let decks = self.uploaded_decks();
        let deck = if wanted.is_empty() {
            decks.last().cloned().or_else(|| self.world.starter_deck.clone())
        } else {
            let all = decks.iter().rev().chain(self.world.starter_deck.iter());
            all.clone().find(|d| d.name.to_lowercase() == wanted).or_else(|| all.clone().find(|d| d.name.to_lowercase().contains(&wanted))).cloned()
        };
        let Some(deck) = deck else {
            return vec![if wanted.is_empty() { "You have no deck yet: save one in Edit Deck first.".to_string() } else { format!("You have no deck named like \"{}\".", wanted.chars().take(40).collect::<String>()) }];
        };
        if deck.main.is_empty() { return vec![format!("\"{}\" has no main deck cards.", deck.name)] }
        let mut pile = deck.main.clone();
        let count = count.min(pile.len());
        for i in 0..count {
            let j = i + (crate::duel::next(&mut self.rng) % (pile.len() - i) as u64) as usize;
            pile.swap(i, j);
        }
        let names: Vec<String> = pile[..count].iter().map(|row| {
            let cid = self.world.cards.get(row).map(|c| c.cid);
            cid.and_then(|c| self.world.card_names.get(&c)).cloned().unwrap_or_else(|| format!("card #{row}"))
        }).collect();
        wrap(&format!("Draw {count} from \"{}\" ({} cards): ", deck.name, deck.main.len()), &names, ", ")
    }

    /// `recipes` lists the deck recipes the shop's shelf can't show (the 22 theme decks and the two other starter decks, #19)
    /// with their price; `recipes NAME` buys one for the host's deck price: the recipe (Load Deck's Official tab) and its
    /// cards, as a present like a structure deck's.
    /// `deck` checks each of the player's decks (the starter while they have it, then the saved ones) against the banlist
    /// they duel under and the cards they hold, as Select Deck does: one line for a deck that can duel, its first problem
    /// for one that can't. `deck NAME` lists every problem of that deck (`deckcheck::explain`).
    fn deck_command(&mut self, arg: &str) -> Vec<String> {
        let decks: Vec<super::Deck> = self.starter().cloned().into_iter().chain(self.uploaded_decks()).collect();
        if decks.is_empty() { return vec!["You have no deck yet: save one in Edit Deck first.".into()] }
        let wanted = arg.trim().to_lowercase();
        if !wanted.is_empty() {
            let Some(deck) = decks.iter().find(|d| d.name.to_lowercase() == wanted).or_else(|| decks.iter().find(|d| d.name.to_lowercase().contains(&wanted))) else {
                return vec![format!("You have no deck named like \"{}\".", wanted.chars().take(40).collect::<String>())];
            };
            let problems = self.explain_deck(None, deck);
            if problems.is_empty() { return vec![format!("\"{}\" can duel.", deck.name)] }
            return std::iter::once(format!("\"{}\" can't duel:", deck.name)).chain(problems).collect();
        }
        decks.iter().take(10).map(|deck| match self.explain_deck(None, deck).as_slice() {
            [] => format!("\"{}\": can duel.", deck.name),
            [one] => format!("\"{}\": {one}", deck.name),
            [first, rest @ ..] => format!("\"{}\": {first} (and {} more: deck {})", deck.name, rest.len(), deck.name),
        }).collect()
    }

    /// The selected player's Ace and Trump now (`card_signature`), by their collection as saved.
    pub(crate) fn signature(&self) -> (u32, u32) {
        let me = self.player();
        let saved = self.directory.as_ref().and_then(|d| d.locked().player(me.player_id).cloned());
        let kept = self.hub().card_tags.of(me.player_id);
        super::card_signature(&self.world, saved.as_ref().unwrap_or(me), kept)
    }

    /// The selected player's cards by row (their collection as saved, starting cards included) with each row's card name.
    fn owned_named(&self) -> (BTreeMap<u16, u32>, BTreeMap<u16, String>) {
        let me = self.player();
        let saved = self.directory.as_ref().and_then(|d| d.locked().player(me.player_id).cloned());
        let owned = crate::trade::collection(&self.world, saved.as_ref().unwrap_or(me));
        let names = owned.keys().filter_map(|&row| {
            let cid = self.world.cards.get(&row)?.cid;
            Some((row, self.world.card_names.get(&cid)?.clone()))
        }).collect();
        (owned, names)
    }

    /// `tag CARD TAG` puts a tag on a card the player owns (every artwork of it), `untag CARD [TAG]` takes one or all off,
    /// `tag CARD` says which it has: Destiny, Ace (one monster), Trump (one card), or Edit Deck's Tag A–D (`card_tags.rs`).
    fn tag_command(&mut self, arg: &str, on: bool) -> Vec<String> {
        let usage = || if on { "Usage: tag CARD destiny|ace|trump|a|b|c|d (or tag CARD to see its tags; tags lists them all)" }
            else { "Usage: untag CARD [destiny|ace|trump|a|b|c|d] (without a tag: all of them)" };
        let words: Vec<&str> = arg.split_whitespace().collect();
        let (query, tag) = match words.split_last() {
            Some((last, rest)) if !rest.is_empty() && crate::card_tags::Tag::parse(last).is_some() => (rest.join(" "), crate::card_tags::Tag::parse(last)),
            Some((last, [])) if crate::card_tags::Tag::parse(last).is_some() => return vec![usage().into()],
            _ => (words.join(" "), None),
        };
        if query.chars().count() < 2 { return vec![usage().into()] }
        let (owned, names) = self.owned_named();
        let wanted = query.to_lowercase();
        let mut matched: BTreeMap<String, Vec<u16>> = BTreeMap::new();
        for (&row, name) in &names { if name.to_lowercase().contains(&wanted) { matched.entry(name.clone()).or_default().push(row) } }
        if let Some((name, rows)) = matched.iter().find(|(n, _)| n.to_lowercase() == wanted).map(|(n, r)| (n.clone(), r.clone())) { matched = BTreeMap::from([(name, rows)]) }
        let shown: String = query.chars().take(40).collect();
        let (name, rows) = match matched.len() {
            0 if self.world.card_names.values().any(|n| n.to_lowercase().contains(&wanted)) => return vec![format!("You don't own a card named like \"{shown}\".")],
            0 => return vec![format!("No card is named like \"{shown}\".")],
            1 => matched.into_iter().next().unwrap(),
            n => {
                let first: Vec<String> = matched.keys().take(6).cloned().collect();
                return vec![format!("{n} of your cards match \"{shown}\": {}{}. Be more specific.", first.join(", "), if n > 6 { ", ..." } else { "" })];
            }
        };
        let me = self.player().player_id;
        let kept = self.hub().card_tags.of(me);
        let Ok(kept) = kept else { return vec!["Your tags can't be read right now. Try again later.".into()] };
        let current = crate::card_tags::owned(kept, &owned);
        let has = |current: &BTreeMap<u16, u8>| crate::card_tags::tags(rows.iter().fold(0, |m, r| m | current.get(r).copied().unwrap_or(0)));
        let list = |tags: Vec<crate::card_tags::Tag>| if tags.is_empty() { "no tags".to_string() } else { tags.iter().map(|t| t.name()).collect::<Vec<_>>().join(", ") };
        let card_of = |row: u16| self.world.cards.get(&row).map_or(row, |c| c.cid);
        let tags: Vec<crate::card_tags::Tag> = match (tag, on) {
            (None, true) => return vec![format!("{name}: {}.", list(has(&current)))],
            (None, false) => has(&current),
            (Some(t), _) => vec![t],
        };
        if let (Some(crate::card_tags::Tag::Ace), true) = (tag, on)
            && matches!(self.world.card_kinds.get(&card_of(rows[0])), Some(13 | 14)) {
            return vec![format!("Ace is a monster, and {name} isn't one. Trump can be any card.")];
        }
        let mut changed = BTreeMap::new();
        let mut after = current.clone();
        let mut moved_from: Vec<String> = vec![];
        for t in tags {
            let step = crate::card_tags::change(&after, &rows, t, on, card_of);
            for row in step.keys().filter(|r| !rows.contains(r)) {
                if let Some(other) = names.get(row).filter(|o| !moved_from.contains(o)) { moved_from.push(other.clone()) }
            }
            after.extend(step.iter().map(|(&r, &m)| (r, m)));
            changed.extend(step);
        }
        if changed.is_empty() { return vec![format!("{name} already has {}.", list(has(&current)))] }
        if self.hub().card_tags.write(me, &changed).is_err() { return vec!["Your tags can't be saved right now. Try again later.".into()] }
        let signature = self.signature();
        self.hub().sign(me, signature);
        tracing::info!(player = me, card = %name, tag = ?tag, on, "[card tags] changed");
        let mut lines = vec![format!("{name} now has {}.", list(has(&after)))];
        if !moved_from.is_empty() {
            lines.push(format!("{} moved from {}: a player has one.", tag.map_or("The tag", |t| t.name()), moved_from.join(", ")));
        }
        lines
    }

    /// `tags`: every tagged card the player owns, by tag.
    fn tags_command(&mut self) -> Vec<String> {
        let (owned, names) = self.owned_named();
        let me = self.player().player_id;
        let kept = self.hub().card_tags.of(me);
        let Ok(kept) = kept else { return vec!["Your tags can't be read right now. Try again later.".into()] };
        let tagged = crate::card_tags::owned(kept, &owned);
        if tagged.is_empty() { return vec!["You have no tagged cards. Tag one: tag CARD destiny (or ace, trump, a-d).".into()] }
        let mut lines = vec![];
        for t in crate::card_tags::ALL {
            let mut cards: Vec<String> = tagged.iter().filter(|(_, m)| **m & t.bit() != 0).filter_map(|(r, _)| names.get(r).cloned()).collect();
            cards.dedup();
            if cards.is_empty() { continue }
            lines.extend(wrap(&format!("{} ({}): ", t.name(), cards.len()), &cards, ", "));
        }
        lines
    }

    /// `tagduel` (#97): a tag duel among people, put together in the chat (`tag_rooms`).
    fn tagduel_command(&mut self, arg: &str) -> Vec<String> {
        let me = (self.player().player_id, self.player().name.clone());
        let (word, rest) = arg.trim().split_once(char::is_whitespace).unwrap_or((arg.trim(), ""));
        let team = match word.to_ascii_lowercase().as_str() {
            "yes" => return self.hub().tag_answer((me.0, &me.1), true).iter().map(|l| l.to_string()).collect(),
            "no" => return self.hub().tag_answer((me.0, &me.1), false).iter().map(|l| l.to_string()).collect(),
            "start" => { let world = self.world.clone(); return self.hub().tag_fill(&world, me.0) }
            "leave" => return vec![if self.hub().leave_tag_room(me.0) { "You left the tag duel." } else { "You are in no tag duel." }.into()],
            "with" => Some(0),
            "against" => Some(1),
            _ => None,
        };
        let Some(team) = team.filter(|_| !rest.trim().is_empty()) else {
            return self.hub().tag_room_line(me.0).unwrap_or_else(|| vec![
                "tagduel with NAME: your partner; tagduel against NAME: an opponent (up to two). A player answers !tagduel yes.".into(),
                "NAME can be a character too (tagduel against Kaiba 3). tagduel start gives empty seats to the computer.".into(),
            ]);
        };
        let wanted = rest.trim().trim_matches('"');
        // A player who is online first, then a character of the game's.
        let player = self.player_named(wanted);
        if let Some(to) = player.clone().filter(|(id, _)| self.hub().is_online(*id)) { return self.hub().tag_invite((me.0, &me.1), to, team) }
        match (self.npc_named(wanted), player) {
            (Ok(npc), _) => self.hub().tag_seat_npc((me.0, &me.1), npc, team),
            (Err(_), Some(to)) => self.hub().tag_invite((me.0, &me.1), to, team),
            (Err(several), None) if !several.is_empty() => vec![format!("Which one: {}?", several.join(", "))],
            (Err(_), None) => vec![format!("No player or character is named \"{}\".", wanted.chars().take(40).collect::<String>())],
        }
    }

    /// The character a player means by `name`, a part of the name being enough, with their level (1 to 3) after it if they
    /// want one: its NPC id (the lowest level offered without one) and name. Several characters' names when it fits them all.
    fn npc_named(&self, name: &str) -> Result<(u32, String), Vec<String>> {
        let (name, level) = match name.rsplit_once(' ') {
            Some((n, l)) if let Ok(l @ 1..=3) = l.trim().parse::<u32>() => (n.trim(), Some(l - 1)),
            _ => (name, None),
        };
        let name = name.to_lowercase();
        if name.is_empty() { return Err(vec![]) }
        let world = &self.world;
        let mut found: Vec<(u32, &String)> = world.npcs.iter().filter(|id| world.npc_deck(**id).is_some())
            .filter_map(|id| Some((*id, world.npc_names.get(id)?))).filter(|(_, n)| n.to_lowercase().contains(&name)).collect();
        found.sort_by_key(|(id, _)| *id);
        if found.iter().any(|(_, n)| n.to_lowercase() == name) { found.retain(|(_, n)| n.to_lowercase() == name) }
        let Some((first, spelled)) = found.first().map(|(id, n)| (*id, (*n).clone())) else { return Err(vec![]) };
        let slot = crate::tag::slot(first);
        if found.iter().any(|(id, _)| crate::tag::slot(*id) != slot) {
            let mut names: Vec<String> = found.into_iter().map(|(_, n)| n.clone()).collect();
            names.dedup();
            names.truncate(5);
            return Err(names);
        }
        let id = found.iter().map(|(id, _)| *id).find(|id| level.is_some_and(|l| id % 3 == l)).unwrap_or(first);
        Ok((id, spelled))
    }

    /// `gift PLAYER CARD [xN] [500bp] [: message]` (#136) puts a present together and says what it is; `gift yes` within a
    /// minute sends it, as it can't be undone.
    fn gift_command(&mut self, arg: &str) -> Vec<String> {
        const WAIT: std::time::Duration = std::time::Duration::from_secs(60);
        let usage = || vec![
            "Usage: gift PLAYER CARD [x2] [500bp] [: message], as in gift Yugi Kuriboh x2 : for your deck".to_string(),
            format!("Up to {} cards and {} BP a day. A present can't be taken back.", super::presents::CARDS_A_DAY, super::presents::BP_A_DAY),
        ];
        let me = self.player().player_id;
        let world = self.world.clone();
        match arg.trim().to_ascii_lowercase().as_str() {
            "" | "help" => return usage(),
            "no" => return vec![if self.gift.take().is_some() { "Your present was not sent." } else { "No present is waiting to be sent." }.into()],
            "yes" => {
                let Some((_, offer)) = self.gift.take().filter(|(at, _)| at.elapsed() < WAIT) else {
                    return vec!["No present is waiting to be sent (you have a minute to say yes). Type it again.".into()]
                };
                let sent = self.hub().send_present(&world, me, &offer);
                return vec![match sent {
                    Ok(left) if offer.bp > 0 => format!("Sent to {}: {}. You have {left} BP left.", offer.to.1, offer.words(&world)),
                    Ok(_) => format!("Sent to {}: {}.", offer.to.1, offer.words(&world)),
                    Err(why) => why.to_string(),
                }]
            }
            _ => {}
        }
        self.gift = None;
        // The player's name in quotes, else the longest run of words that is a player's name.
        let words: Vec<&str> = arg.split_whitespace().collect();
        let (to, what) = match arg.trim().strip_prefix('"').and_then(|a| a.split_once('"')) {
            Some((name, rest)) => (self.player_named(name), rest.trim().to_string()),
            None => (1..=words.len()).rev().find_map(|n| self.player_named(&words[..n].join(" ")).map(|t| (Some(t), words[n..].join(" "))))
                .unwrap_or((None, String::new())),
        };
        let Some(to) = to else {
            let named = words[0].trim_matches('"').chars().take(40).collect::<String>();
            return vec![format!("No player is named \"{named}\"."), usage().remove(0)]
        };
        if what.is_empty() { return usage() }
        // The message starts at a colon, but a card's name can hold one ("Number 39: Utopia"): the longest line that
        // names a present wins.
        let cuts: Vec<usize> = what.char_indices().filter(|(_, c)| *c == ':').map(|(i, _)| i).collect();
        let mut wrong = None;
        let mut found = None;
        for cut in std::iter::once(None).chain(cuts.into_iter().rev().map(Some)) {
            let (goods, message) = match cut { Some(i) => (&what[..i], &what[i + 1..]), None => (what.as_str(), "") };
            match self.parse_goods(goods) {
                Ok((cards, bp)) => { found = Some(super::presents::Offer { to: to.clone(), cards, bp, message: super::presents::clean(message) }); break }
                Err(why) => wrong = Some(why),
            }
        }
        let Some(offer) = found else { return vec![wrong.unwrap_or_else(|| usage().remove(0))] };
        let checked = {
            let hub = self.hub();
            match &self.directory { Some(d) => hub.check_present(&world, &d.locked(), me, &offer), None => Err(yo3_proto::said!("Presents need a saved account.")) }
        };
        if let Err(why) = checked { return vec![why.to_string()] }
        let mut lines = vec![format!("A present for {}: {}.", offer.to.1, offer.words(&world))];
        if !offer.message.is_empty() { lines.push(format!("Message: \"{}\"", offer.message)) }
        let short = super::presents::decks_short(&world, &self.saved_self(), &offer.cards);
        if !short.is_empty() { lines.push(format!("Your deck {} uses it and would be a card short.", short.join(", "))) }
        lines.push("Type gift yes within a minute to send it (it can't be taken back), or gift no.".into());
        self.gift = Some((std::time::Instant::now(), offer));
        lines
    }

    /// A present's goods as typed: a card of the player's by name (part of it when only one fits), `x2` copies, `500bp`.
    fn parse_goods(&self, text: &str) -> Result<(Vec<(u16, u32)>, u32), String> {
        let text = text.trim();
        let (mut bp, mut copies, mut name) = (0u32, None::<u32>, vec![]);
        let words: Vec<&str> = text.split_whitespace().collect();
        let mut i = 0;
        while i < words.len() {
            let w = words[i].to_ascii_lowercase();
            let next_bp = words.get(i + 1).is_some_and(|n| n.eq_ignore_ascii_case("bp"));
            if let Some(n) = w.strip_suffix("bp").and_then(|n| n.replace(',', "").parse::<u32>().ok()) { bp = bp.saturating_add(n) }
            else if let (true, Ok(n)) = (next_bp, w.replace(',', "").parse::<u32>()) { bp = bp.saturating_add(n); i += 1 }
            // Copies come last, or first: a name can hold a number of its own.
            else if let Some(n) = w.strip_prefix('x').or(w.strip_suffix('x')).and_then(|n| n.parse::<u32>().ok()).filter(|_| copies.is_none()) { copies = Some(n) }
            else { name.push(words[i]) }
            i += 1;
        }
        let wanted = name.join(" ").to_lowercase();
        if wanted.is_empty() {
            return if bp > 0 && copies.is_none() { Ok((vec![], bp)) } else { Err("Which card? Type its name, or an amount as in 500bp.".into()) }
        }
        let copies = copies.unwrap_or(1);
        if copies == 0 { return Err("Give at least one copy.".into()) }
        let (owned, names) = self.owned_named();
        let mut matched: BTreeMap<String, Vec<u16>> = BTreeMap::new();
        for (&row, n) in &names {
            if owned.get(&row).is_some_and(|c| *c > 0) && crate::sources::matches(&n.to_lowercase(), &wanted) { matched.entry(n.clone()).or_default().push(row) }
        }
        if let Some((n, rows)) = matched.iter().find(|(n, _)| n.to_lowercase() == wanted) { matched = BTreeMap::from([(n.clone(), rows.clone())]) }
        let shown: String = wanted.chars().take(40).collect();
        let (name, mut rows) = match matched.len() {
            0 => return Err(format!("You own no card named like \"{shown}\".")),
            1 => matched.into_iter().next().unwrap(),
            n => {
                let first: Vec<String> = matched.into_keys().take(6).collect();
                return Err(format!("{n} of your cards match \"{shown}\": {}{}. Be more specific.", first.join(", "), if n > 6 { ", ..." } else { "" }))
            }
        };
        // The artwork they have the most of first; lent copies are not theirs to give now.
        let lent = { self.hub().rentals.lent_by(self.player().player_id) };
        let free = |row: u16| owned.get(&row).copied().unwrap_or(0).saturating_sub(lent.iter().filter(|r| **r == row).count() as u32);
        rows.sort_by_key(|r| (std::cmp::Reverse(free(*r)), *r));
        let (mut cards, mut left) = (vec![], copies);
        for row in rows {
            let n = free(row).min(left);
            if n > 0 { cards.push((row, n)); left -= n; }
        }
        if left > 0 { return Err(format!("You have {} × {name} to give.", copies - left)) }
        Ok((cards, bp))
    }

    /// The player as saved now: a present or a trade changes the saved copy, not this session's.
    fn saved_self(&self) -> super::Player {
        let me = self.player();
        self.directory.as_ref().and_then(|d| d.locked().player(me.player_id).cloned()).unwrap_or_else(|| me.clone())
    }

    fn recipes_command(&mut self, arg: &str) -> Vec<String> {
        let world = self.world.clone();
        let cost = world.settings.now().shop.deck_cost;
        let owned = world.granted_items(self.player());
        let has = |d: &crate::shop::ShopDeck| d.item.is_some_and(|i| owned.contains(&i));
        let mine: Vec<&crate::shop::ShopDeck> = world.recipe_decks.iter().filter(|d| !has(d)).collect();
        let arg = arg.trim().to_lowercase();
        if world.recipe_decks.is_empty() { return vec!["This server has no deck recipes for sale.".into()] }
        let list = |lead: String| {
            let names: Vec<String> = mine.iter().map(|d| d.deck.name.clone()).collect();
            let mut lines = wrap(&format!("{lead} "), &names, ", ");
            lines.push(format!("Type recipes NAME to buy one ({cost} BP, with its cards)."));
            lines
        };
        if arg.is_empty() {
            return if mine.is_empty() { vec!["You have every deck recipe on sale.".into()] } else { list(format!("Deck recipes for sale ({}):", mine.len())) };
        }
        let exact: Vec<&&crate::shop::ShopDeck> = mine.iter().filter(|d| d.deck.name.to_lowercase() == arg).collect();
        // The game's chat filter stars some words ("dragon" arrives as "****on"): stars match anything, as in `where`.
        let like = |d: &crate::shop::ShopDeck| crate::sources::matches(&d.deck.name.to_lowercase(), &arg);
        let found: Vec<&&crate::shop::ShopDeck> = if exact.len() == 1 { exact } else { mine.iter().filter(|d| like(d)).collect() };
        let shown: String = arg.chars().take(40).collect();
        let deck = match found.as_slice() {
            [one] => **one,
            [] if world.recipe_decks.iter().any(like) => return vec![format!("You have the recipe \"{shown}\" already.")],
            [] => return list(format!("No deck recipe is named like \"{shown}\".")),
            many => return list(format!("{} recipes match \"{shown}\": be more specific.", many.len())),
        };
        match self.purchase(crate::shop::DECK_SALE + deck.deck.id, 1, None) {
            Ok(left) => {
                let me = self.player().player_id;
                let players: Vec<u32> = self.account.players.iter().map(|p| p.player_id).collect();
                let waiting = self.presents.len() as u32;
                let hub = self.hub();
                hub.push_bp(&players, left);
                hub.push(me, &Message::reply(0x2774).with("present_count", yo3_proto::Value::U32(waiting)));
                vec![
                    format!("You bought the deck recipe {} with its {} cards for {cost} BP: {left} BP left.", deck.deck.name, deck.deck.cards().count()),
                    "Open the present from the map; the recipe is on Load Deck's Official tab.".into(),
                ]
            }
            Err(why) if why.contains("enough BP") => vec![format!("You need {cost} BP to buy {} (you have {}).", deck.deck.name, self.account.dpoint)],
            Err(why) => {
                tracing::warn!("[chat] recipe {} not bought: {why}", deck.deck.name);
                vec!["The recipe could not be bought: try again.".into()]
            }
        }
    }

    /// `report PLAYER reason` tells the staff about a player (#44): kept for them, at most `report-limit` an hour from
    /// one player. The player's name is the longest start of the line that names a player, or one in quotes.
    fn report_command(&mut self, arg: &str) -> Vec<String> {
        let settings = self.world.settings.now();
        if settings.report_limit == 0 { return vec!["Reports are turned off on this server.".into()] }
        let usage = || vec!["Usage: report PLAYER reason (a name with spaces in quotes: report \"Joe Bob\" reason).".to_string()];
        let words: Vec<&str> = arg.split_whitespace().collect();
        if words.len() < 2 { return usage() }
        let me = self.player().clone();
        // The name in quotes, else the longest run of words that is a player's name.
        let (target, reason) = match arg.strip_prefix('"').and_then(|a| a.split_once('"')) {
            Some((name, reason)) => (self.player_named(name), reason.trim().to_string()),
            None => (1..words.len()).rev().find_map(|n| self.player_named(&words[..n].join(" ")).map(|t| (Some(t), words[n..].join(" "))))
                .unwrap_or((None, String::new())),
        };
        let Some((target_id, target)) = target else {
            let named = words[0].trim_matches('"').chars().take(40).collect::<String>();
            return vec![format!("No player is named \"{named}\"."), usage().remove(0)];
        };
        if target_id == me.player_id { return vec!["You can't report yourself.".into()] }
        if reason.chars().count() < 3 { return usage() }
        let added = self.hub().reports.add((me.player_id, &me.name), (target_id, &target), &reason, settings.report_limit);
        match added {
            Ok(id) => {
                tracing::info!(player = me.player_id, report = id, "[report] {} -> {target}", me.name);
                vec![format!("Thank you: your report about {target} was sent to the staff (#{id}).")]
            }
            Err(e) if e == "too many reports" => vec![format!("You have sent {} reports in the last hour: please wait before sending another.", settings.report_limit)],
            Err(e) => {
                tracing::warn!("[report] not saved: {e}");
                vec!["Your report could not be saved: try again later.".into()]
            }
        }
    }

    /// `bug what happened` tells the staff a duel went wrong: a report about the player's current or last duel (within
    /// `recordings::BUG_WINDOW`), with that duel's recording pinned so it can be replayed exactly. Without a recent
    /// recorded duel the note goes alone. Under the same hourly limit as `report`.
    fn bug_command(&mut self, note: &str) -> Vec<String> {
        let settings = self.world.settings.now();
        if settings.report_limit == 0 { return vec!["Reports are turned off on this server.".into()] }
        let note = note.trim();
        if note.chars().count() < 3 {
            return vec!["Usage: bug what happened (during or right after the duel; your duel is sent with it so it can be replayed).".into()]
        }
        let me = self.player().clone();
        let latest = self.world.recordings.as_ref().and_then(|r| r.latest(me.player_id).map(|l| (r.clone(), l)));
        let mut file = None;
        let (opponent, recording) = match &latest {
            Some((recordings, duel)) => match recordings.pin(&duel.id) {
                Ok(path) => { file = Some(path); ((duel.opponent.player_id.unwrap_or(0), duel.opponent.name.clone()), Some(duel.id.as_str())) }
                Err(e) => {
                    tracing::warn!(duel = %duel.id, error = %e, "[bug] recording not pinned");
                    ((duel.opponent.player_id.unwrap_or(0), duel.opponent.name.clone()), None)
                }
            },
            None => ((0, "(no recent duel)".to_string()), None),
        };
        match self.hub().reports.add_duel_problem((me.player_id, &me.name), (opponent.0, &opponent.1), note, recording, settings.report_limit) {
            Ok(id) => {
                tracing::info!(player = me.player_id, report = id, duel = recording.unwrap_or("none"), "[bug] from {}", me.name);
                let mut lines = match recording {
                    Some(_) => vec![format!("Thank you: your duel against {} was sent to the staff with your note (#{id}).", opponent.1)],
                    None => vec![format!("Thank you: your note was sent to the staff (#{id}). No recent duel of yours was recorded, so say which duel and card it was.")],
                };
                // Nothing should depend on a server staying up: a player on this PC (Singleplayer, or a host on their own
                // server) is told where the recording is, to send it to the developer if they like; others that the
                // host keeps it.
                if let Some(file) = &file {
                    if self.peer.is_some_and(|p| p.is_loopback()) {
                        lines.push("Saved on this PC, to send the developer (Report a problem adds it too):".into());
                        lines.push(file.display().to_string());
                    } else {
                        lines.push(format!("It is kept on this server: ask the host for #{id} if the developer needs it."));
                    }
                }
                lines
            }
            Err(e) if e == "too many reports" => vec![format!("You have sent {} reports in the last hour: please wait before sending another.", settings.report_limit)],
            Err(e) => {
                tracing::warn!("[bug] not saved: {e}");
                vec!["Your note could not be saved: try again later.".into()]
            }
        }
    }

    /// `dev …`: a debug duel's command (#104, `crate::devduel`), for admins on a server with `debug-duels` on, in an NPC
    /// duel started while it was. Anyone else is told why nothing happens.
    fn dev_command(&mut self, arg: &str) -> Vec<String> {
        if !self.world.settings.now().debug_duels {
            return vec!["Debug commands are off on this server. Turn on Debug duels in Settings (Singleplayer), \
                or ask the host (yo3-server set debug-duels on).".into()];
        }
        if !self.admin() {
            return vec!["Debug commands are for admins.".into()];
        }
        let arg = arg.trim();
        if arg.is_empty() || arg.eq_ignore_ascii_case("help") {
            return crate::devduel::help();
        }
        let field = arg.eq_ignore_ascii_case("field");
        let commands = if field { vec![] } else {
            match crate::devduel::parse(arg, &self.world.card_names) {
                Ok(c) => c,
                Err(e) => return vec![e],
            }
        };
        let me = self.player().clone();
        let duel = self.hub().dev_duel(me.player_id);
        let Some((table, seat)) = duel else {
            return vec!["You are in no debug duel: start a duel (debug-duels must be on when it starts).".into()];
        };
        if field {
            return table.locked().dev_field(seat).0;
        }
        let said = table.locked().dev(seat, commands);
        tracing::info!(player = me.player_id, "[dev] {}: {arg} ({said})", me.name);
        vec![said]
    }

    /// An admin: the Admin role, or on Desktop's own server (`World::owned`) one of its owner's key accounts. Being on
    /// this PC is not enough: another local user, or a reverse proxy, also connects from loopback.
    fn admin(&self) -> bool {
        let (Some(id), Some(d)) = (self.identity, &self.directory) else { return false };
        let d = d.locked();
        d.login_by_id(id.user_id).is_some_and(|l| l.role == crate::logins::Role::Admin) || (self.world.owned && d.is_key_account(id.user_id))
    }

    /// The player named `name` (ignoring case): their id and their name as spelled. Among the saved players, else
    /// online ones.
    pub(super) fn player_named(&self, name: &str) -> Option<(u32, String)> {
        let name = name.trim();
        if name.is_empty() { return None }
        if let Some(d) = &self.directory && let Some((id, _, spelled)) = d.locked().player_named(name) { return Some((id, spelled)) }
        self.hub().online.values().find(|o| o.name.eq_ignore_ascii_case(name)).map(|o| (o.player_id, o.name.clone()))
    }
}

/// The help every unknown command gets.
fn help() -> Vec<String> {
    vec![
        "Server commands (whisper them to Server: /p Server banlist; or start a chat line with !):".into(),
        "hints [on|off]: the duel chat says what to click (off by default; from your next duel)".into(),
        "banlist [NAME|default]: the banlist your Auto Duel and NPC duels use".into(),
        "draw [N] [DECK]: draw N (5) random cards from your newest deck, or draw5".into(),
        "where CARD: where a card comes from (packs, decks, Trade Card, rental)".into(),
        "pack NAME: every card a booster pack can give, rarest first (pack alone lists the packs)".into(),
        "recipes [NAME]: the theme deck recipes for sale, or buy one with BP".into(),
        "deck [NAME]: why a deck can't duel (deck alone checks them all)".into(),
        "tag CARD destiny|ace|trump|a-d: tag your card (untag CARD [TAG] takes it off; tags lists your tags)".into(),
        "flag CODE: the country flag others see (flag BR for Brazil; flag auto for your game's language)".into(),
        "gift PLAYER CARD [x2] [500bp] [: message]: send a present (it asks before it goes)".into(),
        "tagduel with NAME, tagduel against NAME: a tag duel among people (tagduel alone says how)".into(),
        "report PLAYER reason: tell the staff about a player".into(),
        "bug what happened: tell the staff a duel went wrong (your duel is sent with it)".into(),
    ]
}

/// The answer to a command, as the sender's window shows it: success, then one line each from the server.
pub(super) fn reply(lines: &[String]) -> Vec<Message> {
    std::iter::once(Message::reply(0x2456)).chain(lines.iter().map(|l| chat_note(SERVER, l))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_whisper_to_the_server_is_a_command_and_a_bang_line_in_a_room_names_one() {
        assert_eq!(parse("banlist unlimited", Some("server")), Some(("banlist".into(), "unlimited".into())));
        assert_eq!(parse("/banlist", Some("Server")), Some(("banlist".into(), String::new())));
        assert_eq!(parse("whatever", Some("Server")), Some(("whatever".into(), String::new())));
        assert_eq!(parse("!draw 7", None), Some(("draw".into(), "7".into())));
        assert_eq!(parse("!!!", None), None, "not a command's name: ordinary chat");
        assert_eq!(parse("!lol that was close", None), None);
        assert_eq!(parse("banlist", None), None, "no bang, no whisper to the server");
        assert_eq!(parse("banlist", Some("Kaiba")), None);
    }

    #[test]
    fn long_answers_wrap() {
        let items: Vec<String> = (0..30).map(|i| format!("Card number {i}")).collect();
        let lines = wrap("Head: ", &items, ", ");
        assert!(lines.len() > 2 && lines.iter().all(|l| l.chars().count() <= LINE + 20), "{lines:?}");
        assert!(lines.join("").contains("Card number 29"));
    }
}
