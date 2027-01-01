//! The tag duel lobby (#97): what its screens (the connection DLL's movies, `tools/mod/flash/tag-team` and `tag-hall`)
//! ask and are told over the game's own connection, in [`super::REVIVAL_TAG`] messages with one text field, `tag`:
//! lines of `|`-separated words, as ActionScript 2 has no JSON. The first line's first word says what it is.
//!
//! Asked: `hello` (the map is up), `here` (the lobby is open, every five seconds), `list`, `new|OPEN`,
//! `join|ROOM`, `answer|yes` or `no`, `leave`, `sit|SEAT`, `swap|yes` or `no`, `ready|0/1|DECK`, `deck|DECK`, `arrived`,
//! and of the host `npc|SEAT|ID`, `clear|SEAT`, `invite|SEAT|NAME`, `open|0/1`, `cards|0/1` (partners see each other's), `banlist|ID`, `start|DECK`.
//! The game's Player Information window asks `invite|-|NAME`: for a free seat, in a new
//! lobby when the player is in none.
//!
//! Told: `room` (the lobby as its person sees it, after every change), `none` (they are in no lobby), `invite`,
//! `noinvite`, `list`, `note` (why something wasn't done), `out` (the host took them out: a dialog on the map). The
//! seats are 0 and 1 (Blue), 2 and 3 (Red).
use std::time::Instant;

use yo3_proto::words::{ENGLISH, Said};
use yo3_proto::{Message, Value, said};

use super::tag_rooms::{AWAY, Phase, Room, and};
use super::{FrontSession, Hub, REVIVAL_TAG, World};
use crate::lock::Locked;

/// The tag duels a list names at most.
const LISTED: usize = 60;

fn clean(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).map(|c| if c == '|' { ' ' } else { c }).take(64).collect()
}

fn told(text: String) -> Message {
    Message::reply(REVIVAL_TAG).with("tag", Value::text(&text))
}

/// Why something wasn't done, or what happened, in the reader's language.
pub(super) fn note(line: &Said, lang: u32) -> Message {
    told(format!("note|{}", line.in_lang(lang).replace('|', " ")))
}

impl Room {
    /// Whether the host may start, and what the duel waits for.
    pub(super) fn status(&self) -> (bool, Said) {
        match self.phase {
            Phase::Starting(_) => return (false, said!("The duel is starting...")),
            Phase::Duel(_) => return (false, said!("The duel is being played.")),
            Phase::Open => {}
        }
        // An invited seat is someone's: a start would leave them out.
        let invited: Vec<&str> = self.invited.iter().map(|i| i.name.as_str()).collect();
        if !invited.is_empty() { return (false, said!("Waiting for {0} to answer the invitation.", and(&invited))) }
        if let Some(t) = [0, 1].into_iter().find(|&t| self.empty(t * 2) && self.empty(t * 2 + 1)) {
            return (false, if t == 0 { said!("The Blue team needs a duelist or a computer.") } else { said!("The Red team needs a duelist or a computer.") })
        }
        if self.taken() < 3 { return (false, said!("Fill one more seat: a tag duel takes three or four.")) }
        let guests = || self.members().filter(|m| m.id != self.host);
        let away: Vec<&str> = guests().filter(|m| m.away && m.ready.is_none()).map(|m| m.name.as_str()).collect();
        if !away.is_empty() { return (false, said!("Waiting for {0} to come back to the lobby.", and(&away))) }
        let unready: Vec<&str> = guests().filter(|m| !m.is_ready()).map(|m| m.name.as_str()).collect();
        if !unready.is_empty() { return (false, said!("Waiting for {0} to press Ready.", and(&unready))) }
        (true, match self.lone() {
            Some(0) => said!("Ready: Blue duels alone, with {0} LP.", self.team_lp(0)),
            Some(t) => said!("Ready: Red duels alone, with {0} LP.", self.team_lp(t)),
            None => said!("Ready to start."),
        })
    }

    pub(super) fn team_lp(&self, team: usize) -> u32 {
        if self.invited.is_empty() && self.lone() == Some(team) { self.plan().lp(team, self.lp) } else { self.lp }
    }

    /// The lobby as player `me` sees it:
    /// `room|ID|open, starting or duel|HOST'S SEAT|YOUR SEAT|OPEN TO ALL|BANLIST|BLUE LP|RED LP|PARTNERS SEE CARDS`, `status|CAN START|TEXT`,
    /// then a line for each seat: `seat|N|LEADS|empty`, `...|invited|NAME`, `...|npc|ID|NAME|FLAG` or
    /// `...|person|NAME|LEVEL|ready, waiting or away|DECK|in, out or -|FLAG|AVATAR` (whether they asked you to swap places, or
    /// you them; an opponent's deck isn't named, only that there is one: "-"; the flag's picture in the duel; `avatar1`'s
    /// bytes in hex, from which the connection DLL has the game render their faces, tag-faces.h).
    fn told_to(&self, (me, lang): (u32, u32), level: impl Fn(u32) -> u32, country: impl Fn(u32) -> u32, series: impl Fn(u32) -> u32,
               avatar: impl Fn(u32) -> String) -> String {
        let phase = match self.phase { Phase::Open => "open", Phase::Starting(_) => "starting", Phase::Duel(_) => "duel" };
        let seat = |p: u32| self.seat_of(p).unwrap_or(0);
        let (can, status) = self.status();
        let mut out = format!("room|{}|{phase}|{}|{}|{}|{}|{}|{}|{}\nstatus|{}|{}\n", self.id, seat(self.host), seat(me), u8::from(self.open), self.banlist,
            self.team_lp(0), self.team_lp(1), u8::from(self.partner_cards), u8::from(can), clean_line(&status.in_lang(lang)));
        for s in 0..4 {
            out.push_str(&format!("seat|{s}|{}|", u8::from(self.leads(s))));
            out.push_str(&match (&self.seats[s], &self.npcs[s], self.kept_for(s)) {
                (Some(m), ..) => {
                    let state = if m.ready.is_none() && m.away { "away" } else if m.is_ready() { "ready" } else { "waiting" };
                    let ask = if self.asks.contains(&(m.id, me)) { "in" } else if self.asks.contains(&(me, m.id)) { "out" } else { "-" };
                    let deck = if m.deck.is_empty() || s / 2 == seat(me) / 2 { clean(&m.deck) } else { "-".into() };
                    format!("person|{}|{}|{state}|{deck}|{ask}|{}|{}", clean(&m.name), level(m.id), country(m.id), avatar(m.id))
                }
                (_, Some((id, name)), _) => format!("npc|{id}|{}|{}", clean(name), series(*id)),
                (.., Some(i)) => format!("invited|{}", clean(&i.name)),
                _ => "empty".into(),
            });
            out.push('\n');
        }
        out
    }
}

fn clean_line(s: &str) -> String {
    s.replace(['|', '\n', '\r'], " ")
}

impl Hub {
    fn level_of(&self, player: u32) -> u32 {
        self.online.values().find(|o| o.player_id == player).map_or(1, |o| o.level)
    }

    fn flag_of(&self, player: u32) -> u32 {
        let record = self.online.values().find(|o| o.player_id == player).map(|o| &o.record);
        record.and_then(|r| r.get("country")).and_then(Value::as_str).map_or(0, |code| self.flags.country(&code))
    }

    /// The lobby as it is now, to everyone in it.
    pub(super) fn push_lobby(&self, at: usize) {
        let Some(room) = self.tag_rooms.all.get(at) else { return };
        let avatar = |p: u32| self.avatar_of(p).unwrap_or_default().iter().map(|b| format!("{b:02x}")).collect::<String>();
        for m in room.members() {
            self.push(m.id, &told(room.told_to((m.id, self.lang_of(m.id).unwrap_or(ENGLISH)), |p| self.level_of(p), |p| self.flag_of(p), |npc| self.flags.npc(npc), avatar)));
        }
    }

    /// A player is in no lobby any more.
    pub(super) fn push_no_lobby(&self, player: u32) {
        self.push(player, &told("none".into()));
    }

    /// `invite|ROOM|HOST|1 their partner, 0 against them`.
    pub(super) fn push_invite(&self, at: usize, player: u32) {
        let room = &self.tag_rooms.all[at];
        let Some(i) = room.invited.iter().find(|i| i.player == player) else { return };
        let partner = room.seat_of(room.host).is_some_and(|s| s / 2 == i.seat / 2);
        self.push(player, &told(format!("invite|{}|{}|{}", room.id, clean(room.host_name()), u8::from(partner))));
    }

    pub(super) fn push_no_invite(&self, player: u32) {
        self.push(player, &told("noinvite".into()));
    }

    /// Whether `me` could join a room: open to all or invited, with a place left, its host on neither's ignore list. Not
    /// one whose people duel its computers now, whom someone new would replace.
    fn may_join(&self, room: &Room, me: u32) -> bool {
        let invited = room.invited.iter().any(|i| i.player == me);
        (room.open && !room.plays_computers() || invited) && (invited || room.place().is_some())
            && !self.social.ignores(room.host, me) && !self.social.ignores(me, room.host)
    }

    /// How many tag duels `me` could join now, for the Duel Menu's button.
    pub(super) fn tag_open(&self, me: u32) -> u32 {
        self.tag_rooms.all.iter().filter(|r| r.seat_of(me).is_none() && r.phase == Phase::Open && self.may_join(r, me)).count() as u32
    }

    /// The open tag duels, invitations first, then those with a place: `list`, then
    /// `table|ROOM|HOST|PEOPLE|join, invited, duel or full|BANLIST|BLUE'S NAMES|RED'S NAMES|A TURN'S SECONDS|
    /// BANLIST'S NAME|SEAT 0|SEAT 1|SEAT 2|SEAT 3`, a seat `-` when empty, `pNAME` a person or `SLOT^NAME` a computer (its
    /// face's number).
    fn tag_list(&self, world: &World, me: u32) -> String {
        let state = |r: &Room| if r.invited.iter().any(|i| i.player == me) { (0, "invited") }
            else if r.phase != Phase::Open { (2, "duel") } else if self.may_join(r, me) { (1, "join") } else { (3, "full") };
        let mut rooms: Vec<&Room> = self.tag_rooms.all.iter().filter(|r| r.seat_of(me).is_none())
            .filter(|r| r.open && (r.phase != Phase::Open || !r.plays_computers()) || r.invited.iter().any(|i| i.player == me))
            .filter(|r| !self.social.ignores(r.host, me) && !self.social.ignores(me, r.host)).collect();
        rooms.sort_by_key(|r| (state(r).0, r.id));
        let mut out = "list\n".to_string();
        let names = world.banlist_names();
        for r in rooms.into_iter().take(LISTED) {
            let team = |t: usize| (t * 2..t * 2 + 2).filter_map(|s| match (&r.seats[s], &r.npcs[s]) {
                (Some(m), _) => Some(clean(&m.name)),
                (_, Some((_, npc))) => Some(format!("{} (computer)", clean(npc))),
                _ => None,
            }).collect::<Vec<_>>().join(", ");
            let seats: Vec<String> = (0..4).map(|s| match (&r.seats[s], &r.npcs[s]) {
                (Some(m), _) => format!("p{}", clean(&m.name)),
                (_, Some((id, npc))) => format!("{}^{}", crate::tag::slot(*id), clean(npc)),
                _ => "-".into(),
            }).collect();
            let banlist = names.iter().find(|(id, _)| *id == r.banlist).map_or("", |(_, name)| name);
            out.push_str(&format!("table|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}\n", r.id, clean(r.host_name()), r.members().count(), state(r).1, r.banlist,
                team(0), team(1), world.settings.now().turn_seconds, clean(banlist), seats.join("|")));
        }
        out
    }

    /// The screen of `me` is on: they are here, in the lobby they are in.
    fn tag_here(&mut self, me: u32, lp: u32) -> Option<usize> {
        let at = self.tag_room(me)?;
        let now = Instant::now();
        let banlist = self.tag_banlist(at);
        let room = &mut self.tag_rooms.all[at];
        // A room of the chat's: from now on a lobby, whose others come to it as their screens open, and which names the
        // banlist its duel will have.
        room.lobby = true;
        room.banlist = banlist;
        room.lp = lp;
        for m in room.seats.iter_mut().flatten().filter(|m| m.seen.is_none()) { m.seen = now.checked_sub(AWAY); }
        let m = room.member(me)?;
        m.seen = Some(now);
        m.playing = false;
        if std::mem::take(&mut m.away) { self.push_lobby(at); }
        Some(at)
    }

    /// `me` sits on seat `s`, or asks its person to change places; what to tell them.
    fn tag_sit(&mut self, at: usize, me: u32, s: usize) -> Option<Said> {
        let room = &mut self.tag_rooms.all[at];
        let mine = room.seat_of(me)?;
        if s == mine { return None }
        if let Some(i) = room.kept_for(s) { return Some(said!("That seat is kept for {0}, who was asked to join.", &i.name)) }
        let Some((other, name, away)) = room.seats[s].as_ref().map(|m| (m.id, m.name.clone(), m.away)) else {
            room.swap(mine, s);
            self.tag_stop_start(at, None);
            self.push_lobby(at);
            return None
        };
        if room.asks.contains(&(other, me)) { return self.tag_swap(at, me, true) }
        if room.asks.contains(&(me, other)) {
            room.asks.retain(|a| *a != (me, other));
            self.push_lobby(at);
            return None
        }
        if away { return Some(said!("{0} is away from the lobby.", name)) }
        room.asks.retain(|(from, _)| *from != me);
        room.asks.push((me, other));
        self.push_lobby(at);
        Some(said!("You asked {0} to swap places.", name))
    }

    /// The answer to the first who asked `me` to swap places.
    fn tag_swap(&mut self, at: usize, me: u32, yes: bool) -> Option<Said> {
        let room = &mut self.tag_rooms.all[at];
        let i = room.asks.iter().position(|(_, to)| *to == me)?;
        let (from, _) = room.asks.remove(i);
        let (Some(a), Some(b)) = (room.seat_of(from), room.seat_of(me)) else { return None };
        if yes {
            room.swap(a, b);
            self.tag_stop_start(at, None);
        } else {
            let name = room.seats[b].as_ref().map_or(String::new(), |m| m.name.clone());
            self.push(from, &note(&said!("{0} stays on their seat.", name), self.lang_of(from).unwrap_or(ENGLISH)));
        }
        self.push_lobby(at);
        None
    }

    /// The host empties a seat: its computer goes, its person leaves, or its invitation is off.
    fn tag_clear(&mut self, at: usize, s: usize) {
        let room = &mut self.tag_rooms.all[at];
        if let Some(i) = room.invited.iter().position(|i| i.seat == s) {
            let i = room.invited.remove(i);
            self.tell(i.player, said!("The tag duel you were asked to is off."));
            self.push_no_invite(i.player);
        } else if room.npcs[s].take().is_none() {
            let Some(id) = room.seats[s].as_ref().map(|m| m.id).filter(|id| *id != room.host) else { return };
            let by = clean(room.host_name());
            self.tag_take_out(at, id, true);
            let line = said!("{0} took you out of the tag duel.", by).in_lang(self.lang_of(id).unwrap_or(ENGLISH));
            self.push(id, &told(format!("out|{}", clean_line(&line))));
            return;
        }
        self.tag_stop_start(at, None);
        self.push_lobby(at);
    }
}

impl FrontSession {
    /// The player's own lobby, unless they are in one, which is opened to all if that is asked and they lead it; `team`:
    /// with the team the Tag Duel Hall last had.
    fn tag_new(&mut self, open: bool, team: bool) {
        let (me, name) = (self.player().player_id, self.player().name.clone());
        let world = self.world.clone();
        let lp = world.test_lp.unwrap_or_else(|| world.settings.now().start_lp);
        // The host's own banlist for duels against the computer (#77), as the hall's roster names it.
        let own = self.directory.as_ref().and_then(|d| d.locked().account_of(self.account.user_id).and_then(|a| a.banlist));
        let banlist = own.filter(|id| world.banlist_names().iter().any(|(known, _)| known == id)).unwrap_or_else(|| self.chosen_regulation());
        let mut hub = self.hub();
        if hub.tag_room(me).is_none() {
            let at = hub.tag_new_room(me, &name);
            let room = &mut hub.tag_rooms.all[at];
            room.open = open;
            room.banlist = banlist;
            if let Some(c) = world.tag_choices.locked().get(self.account.user_id).filter(|_| team) {
                for (seat, id) in [(1, c.partner), (2, c.leader), (3, c.leader_partner)] { room.npcs[seat] = npc(&world, id); }
            }
        } else if open && let Some(at) = hub.tag_room(me) && hub.tag_rooms.all[at].host == me {
            hub.tag_rooms.all[at].open = true;
        }
        if let Some(at) = hub.tag_here(me, lp) { hub.push_lobby(at) }
    }

    /// A word of the lobby's screens (see the module's words); what they are told at once. A change is pushed to everyone.
    pub(super) fn tag_lobby(&mut self, msg: &Message) -> Vec<Message> {
        if self.selected.is_none() { return vec![] }
        let text = msg.get("tag").and_then(Value::as_str).unwrap_or_default().to_string();
        let mut words = text.splitn(3, '|').map(str::trim);
        let (verb, a, b) = (words.next().unwrap_or_default(), words.next().unwrap_or_default(), words.next().unwrap_or_default());
        let (me, name) = (self.player().player_id, self.player().name.clone());
        let world = self.world.clone();
        let lp = world.test_lp.unwrap_or_else(|| world.settings.now().start_lp);
        let lang = self.hub().lang_of(me).unwrap_or(ENGLISH);
        let note = |line: Said| vec![note(&line, lang)];
        let said = |line: Option<Said>| line.map(note).unwrap_or_default();
        match verb {
            "hello" => {
                let mut hub = self.hub();
                let invited = hub.tag_rooms.all.iter().position(|r| r.invited.iter().any(|i| i.player == me));
                match hub.tag_here(me, lp) { Some(at) => hub.push_lobby(at), None => hub.push_no_lobby(me) }
                if let Some(at) = invited { hub.push_invite(at, me) }
                return vec![]
            }
            "here" => {
                let mut hub = self.hub();
                if hub.tag_here(me, lp).is_none() { hub.push_no_lobby(me) }
                return vec![]
            }
            // Their game leaves the lobby's screen for a duel of its own, against the computers.
            "gone" => {
                let mut hub = self.hub();
                let Some(at) = hub.tag_here(me, lp) else { return vec![] };
                if let Some(m) = hub.tag_rooms.all[at].member(me) { (m.seen, m.away, m.playing) = (Instant::now().checked_sub(AWAY), true, true); }
                hub.push_lobby(at);
                return vec![]
            }
            "list" => return vec![told(self.hub().tag_list(&world, me))],
            "new" => {
                self.tag_new(a == "1", a != "1");
                return vec![]
            }
            "join" => {
                let id = a.parse().unwrap_or(0);
                let mut hub = self.hub();
                if hub.tag_taken(me) { return note(said!("Leave your own tag duel first.")) }
                let Some(at) = hub.tag_rooms.all.iter().position(|r| r.id == id) else { return [note(said!("That tag duel is off.")), vec![told(hub.tag_list(&world, me))]].concat() };
                if hub.tag_rooms.all[at].invited.iter().any(|i| i.player == me) {
                    hub.tag_answer((me, &name), true);
                } else {
                    let room = &hub.tag_rooms.all[at];
                    let seat = room.place().filter(|_| room.phase == Phase::Open && hub.may_join(room, me));
                    let Some(seat) = seat else { return [note(said!("That tag duel is full, or isn't open to all.")), vec![told(hub.tag_list(&world, me))]].concat() };
                    hub.tag_sit_new((me, &name), id, seat);
                }
                if let Some(at) = hub.tag_here(me, lp) { hub.push_lobby(at) }
                return vec![]
            }
            "answer" => {
                let mut hub = self.hub();
                let lines = hub.tag_answer((me, &name), a == "yes");
                let joined = a == "yes" && hub.tag_here(me, lp).is_some();
                return if a == "yes" && !joined { said(lines.into_iter().next()) } else { vec![] }
            }
            "leave" => {
                self.hub().leave_tag_room(me);
                return vec![]
            }
            _ => {}
        }
        // The rest is about the lobby one is in. What it needs from outside the hub first: the room may change meanwhile,
        // so it is looked up again under the one lock the change is made in.
        let seat = a.parse::<usize>().ok().filter(|s| *s < 4);
        let deck = clean(if verb == "ready" { b } else { a });
        if (verb == "ready" && a == "1") || verb == "start" {
            let banlist = { let hub = self.hub(); hub.tag_room(me).map(|at| hub.tag_rooms.all[at].banlist) };
            if let Some(banlist) = banlist && let Err(why) = self.tag_deck_fits(&deck, banlist) { return note(why) }
            if self.stale_game() { return note(Said::Word(crate::engine::STALE_GAME_NOTE, vec![])) }
        }
        let asked = (verb == "invite" && !b.is_empty()).then(|| self.player_named(b)).flatten();
        // Asked from Player Information (no seat) by someone in no tag duel: a lobby of their own to ask them to.
        if verb == "invite" && seat.is_none() && let Some(to) = &asked && to.0 != me {
            let hub = self.hub();
            if !hub.tag_taken(me) {
                if let Err(why) = hub.tag_may_ask(me, to) { return note(why) }
                drop(hub);
                self.tag_new(false, false);
            }
        }
        let mut hub = self.hub();
        let Some(at) = hub.tag_here(me, lp) else { return vec![told("none".into())] };
        let room = &mut hub.tag_rooms.all[at];
        if matches!(verb, "npc" | "clear" | "invite" | "open" | "cards" | "banlist" | "start") && room.host != me {
            return note(said!("Only {0} can do that, who leads this tag duel.", room.host_name()))
        }
        match verb {
            "sit" => return said(seat.and_then(|s| hub.tag_sit(at, me, s))),
            "swap" => return said(hub.tag_swap(at, me, a == "yes")),
            "deck" => if let Some(m) = room.member(me) { m.set &= m.deck == deck; m.deck = deck; },
            "ready" => {
                if let Some(m) = room.member(me) { m.set = a == "1"; m.deck = deck; }
                if a != "1" { hub.tag_stop_start(at, None) }
            }
            "arrived" => {
                if matches!(room.phase, Phase::Starting(_)) && let Some(m) = room.member(me) { m.arrived = true }
                hub.start_tag_duels(Instant::now());
                return vec![]
            }
            "clear" => { if let Some(s) = seat { hub.tag_clear(at, s) } return vec![] }
            "npc" => {
                let (Some(s), Some(who)) = (seat, b.parse().ok().and_then(|id| npc(&world, id))) else { return vec![] };
                if room.seats[s].is_some() || room.kept_for(s).is_some() { return note(said!("That seat is taken.")) }
                room.npcs[s] = Some(who);
                hub.tag_stop_start(at, None);
            }
            "invite" => {
                let Some(to) = asked else { return note(said!("No player has that name.")) };
                let free = || room.place().filter(|&s| room.empty(s));
                let Some(s) = seat.or_else(free) else { return note(said!("Every seat is taken: empty one first.")) };
                if to.0 == me { return note(said!("You are in it already.")) }
                if room.seats[s].is_some() || room.kept_for(s).is_some() { return note(said!("That seat is taken.")) }
                if let Err(why) = hub.tag_may_ask(me, &to) { return note(why) }
                hub.tag_rooms.all[at].npcs[s] = None;
                hub.tag_stop_start(at, None);
                hub.tag_ask(at, to, s, Instant::now());
                return vec![]
            }
            "open" => room.open = a == "1",
            "cards" => {
                if room.partner_cards == (a == "1") { return vec![] }
                room.partner_cards = a == "1";
                // It is about everyone's own cards: who was ready says so again.
                for m in room.seats.iter_mut().flatten() { m.set = false }
                hub.tag_stop_start(at, None);
            }
            "banlist" => {
                let known = a.parse().ok().filter(|id| world.banlist_names().iter().any(|(known, _)| known == id));
                let Some(id) = known.filter(|id| *id != room.banlist) else { return vec![] };
                room.banlist = id;
                // Decks chosen under another banlist are chosen again.
                for m in room.seats.iter_mut().flatten() { m.set = false }
                hub.tag_stop_start(at, None);
            }
            "start" => {
                let (can, why) = room.status();
                if !can { return note(why) }
                room.phase = Phase::Starting(Instant::now());
                for m in room.seats.iter_mut().flatten() { m.arrived = false }
                if let Some(m) = room.member(me) { m.deck = deck }
                if hub.duels_busy() {
                    hub.tag_stop_start(at, None);
                    return note(said!("The server has as many duels as it can hold: try again in a moment."))
                }
            }
            _ => return vec![],
        }
        hub.push_lobby(at);
        vec![]
    }

    /// Whether the player's saved deck of that name may be used under a banlist; a deck the server doesn't know yet is
    /// checked when the duel takes it.
    fn tag_deck_fits(&self, name: &str, banlist: u32) -> Result<(), Said> {
        if name.is_empty() { return Err(said!("Choose your deck first.")) }
        let Some(deck) = self.uploaded_decks().into_iter().find(|d| clean(&d.name) == name) else { return Ok(()) };
        let (_, owned) = self.deck_terms(None);
        match crate::deckcheck::problems(&self.world, banlist, &owned, &deck).first() {
            Some(problem) => Err(said!("\"{0}\" can't be used here: {1}", name, &problem.text)),
            None => Ok(()),
        }
    }
}

/// A character with a deck, by NPC id.
fn npc(world: &World, id: u32) -> Option<(u32, String)> {
    world.npc_deck(id)?;
    Some((id, world.npc_names.get(&id)?.clone()))
}
