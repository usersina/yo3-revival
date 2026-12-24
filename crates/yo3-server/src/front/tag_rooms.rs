//! Tag duels among people (#97): the room where they are put together, by the chat's `tagduel` command, and their start.
//! The game has no screen for a duel of four, so each person of a full room waits in Auto Duel, which every client takes a
//! match from (`0x1978`); the room then becomes one duel ([`crate::tag_table`]), its empty seats the computer's.
use std::time::{Duration, Instant};

use yo3_proto::{Message, Value};

use super::{Hub, LINKED_DUEL, Match, Player, SINGLE_MODE, Waiting, World, chat_note, duel_over_with_log};
use crate::lock::Locked;
use crate::tag_table::{TagPlan, TagSeat};

/// How long an invitation waits for its answer.
pub const INVITE: Duration = Duration::from_secs(120);

/// How long everyone must have waited in Auto Duel before the match goes out. A game takes `0x1978` only once its waiting
/// window (0x4A1D10) is made, some frames after `0x1799`: one that got it 170 ms after stayed on "Waiting for opponent"
/// (live 2026-12-24).
pub const SETTLE: Duration = Duration::from_secs(2);

struct Member {
    id: u32,
    name: String,
    /// Waiting in Auto Duel. Taken out of a room while they do, they wait there for an ordinary duel.
    ready: Option<Waiting>,
}

struct Room {
    host: u32,
    /// The host's team (host, partner), then the other.
    seats: [Option<Member>; 4],
    /// The characters asked for by name, in seats without a person: (NPC id, name).
    npcs: [Option<(u32, String)>; 4],
    /// The computer takes the seats still empty.
    filled: bool,
    /// The room was told that the server is full.
    told_busy: bool,
    /// (player, their name, the team asked to, when).
    invited: Vec<(u32, String, usize, Instant)>,
}

#[derive(Default)]
pub(super) struct Rooms(Vec<Room>);

const READY: &str = "Everyone, open Duel, choose Auto Duel and confirm: the tag duel starts once all of you wait there.";
/// Said before the duel: its end would tell the result while the last moves still play, and the result screen adds a win
/// or loss of its own ("+001").
const COUNTS: &str = "A tag duel gives BP and doesn't change your record or ranking.";

const HOST_ONLY: &str = "Only the one who made the tag duel picks its players (tagduel leave to make your own).";

fn full(team: usize) -> String {
    if team == 0 { "You have a partner, or asked one already." } else { "The other team is full, or asked already." }.into()
}

impl Room {
    fn members(&self) -> impl Iterator<Item = &Member> {
        self.seats.iter().flatten()
    }

    fn holds(&self, player: u32) -> bool {
        self.members().any(|m| m.id == player)
    }

    fn free(&self, team: usize) -> Option<usize> {
        [team * 2, team * 2 + 1].into_iter().find(|&s| self.empty(s))
    }

    fn empty(&self, seat: usize) -> bool {
        self.seats[seat].is_none() && self.npcs[seat].is_none()
    }

    /// Seats of a team nobody has, less the invitations to it.
    fn open(&self, team: usize) -> usize {
        let empty = (team * 2..team * 2 + 2).filter(|&s| self.empty(s)).count();
        empty.saturating_sub(self.invited.iter().filter(|(_, _, t, _)| *t == team).count())
    }

    /// Only the host is left, asking nobody.
    fn deserted(&self) -> bool {
        self.members().count() < 2 && self.invited.is_empty() && self.npcs.iter().all(Option::is_none)
    }

    fn complete(&self) -> bool {
        self.filled || (0..4).all(|s| !self.empty(s))
    }

    /// The two teams in a line.
    fn line(&self) -> String {
        let empty = if self.filled { "the computer" } else { "(empty)" };
        let name = |s: usize| match (&self.seats[s], &self.npcs[s]) {
            (Some(m), _) => m.name.clone(),
            (_, Some((_, npc))) => format!("{npc} (computer)"),
            _ => empty.to_string(),
        };
        format!("Tag duel: {} and {} against {} and {}.", name(0), name(1), name(2), name(3))
    }
}

impl Hub {
    fn tag_room(&self, player: u32) -> Option<usize> {
        self.tag_rooms.0.iter().position(|r| r.holds(player))
    }

    fn tell_room(&self, at: usize, line: &str) {
        for m in self.tag_rooms.0[at].members() { self.push(m.id, &chat_note(super::commands::SERVER, line)); }
    }

    /// The teams as they are now, to everyone, and what to do once they are full.
    fn tell_teams(&self, at: usize) {
        self.tell_room(at, &self.tag_rooms.0[at].line());
        if self.tag_rooms.0[at].complete() { self.tell_room(at, READY); self.tell_room(at, COUNTS) }
    }

    /// The room `host` leads, made now if they are in none; None when they are in someone else's.
    fn tag_room_of_host(&mut self, (host, name): (u32, &str)) -> Option<usize> {
        if let Some(at) = self.tag_room(host) { return (self.tag_rooms.0[at].host == host).then_some(at) }
        let me = self.tag_member(host, name);
        self.tag_rooms.0.push(Room { host, seats: [Some(me), None, None, None], npcs: Default::default(), filled: false, told_busy: false, invited: vec![] });
        Some(self.tag_rooms.0.len() - 1)
    }

    /// A player as a room's member: ready already when they wait in Auto Duel, where nobody else may take them now.
    fn tag_member(&mut self, id: u32, name: &str) -> Member {
        let waits = self.waiting.iter().position(|w| w.player_id == id && w.event.is_none());
        Member { id, name: name.to_string(), ready: waits.map(|i| self.waiting.remove(i)) }
    }

    /// Someone is out of their room: a game still in Auto Duel waits for an ordinary duel from now on.
    fn tag_release(&mut self, member: Member) {
        let Some(wait) = member.ready.filter(|_| self.is_online(member.id)) else { return };
        self.waiting.push(wait);
        self.push(member.id, &chat_note(super::commands::SERVER, "Your Auto Duel now looks for an ordinary duel: Cancel if you don't want one."));
    }

    /// Ends a room whose host is alone again.
    fn tag_close_deserted(&mut self, at: usize) {
        if !self.tag_rooms.0[at].deserted() { return }
        self.tell_room(at, "Nobody else is in your tag duel any more, so it is off.");
        let room = self.tag_rooms.0.remove(at);
        for m in room.seats.into_iter().flatten() { self.tag_release(m); }
    }

    /// `host` asks a player to their room, as their partner (team 0) or on the other team; what to tell the host.
    pub(super) fn tag_invite(&mut self, (host, name): (u32, &str), (to, to_name): (u32, String), team: usize) -> Vec<String> {
        if to == host { return vec!["You are in your own tag duel already.".into()] }
        let now = Instant::now();
        self.tag_expire(now);
        if self.tag_room(host).is_some_and(|at| self.tag_rooms.0[at].host != host) { return vec![HOST_ONLY.into()] }
        if !self.is_online(to) || self.social.ignores(to, host) { return vec![format!("{to_name} isn't online.")] }
        if self.tag_room(to).is_some() || self.tag_rooms.0.iter().any(|r| r.invited.iter().any(|(p, ..)| *p == to)) {
            return vec![format!("{to_name} is in a tag duel, or was already asked to one.")]
        }
        let Some(at) = self.tag_room_of_host((host, name)) else { return vec![HOST_ONLY.into()] };
        let room = &mut self.tag_rooms.0[at];
        if room.open(team) == 0 { return vec![full(team)] }
        room.filled = false;
        room.invited.push((to, to_name.clone(), team, now));
        let place = if team == 0 { "as their partner" } else { "against them" };
        self.push(to, &chat_note(super::commands::SERVER, &format!("{name} asks you to a tag duel, {place}. Type !tagduel yes or !tagduel no.")));
        vec![format!("You asked {to_name} {}. They have two minutes to answer.", if team == 0 { "to be your partner" } else { "to play against you" })]
    }

    /// `host` gives a seat of a team to a character.
    pub(super) fn tag_seat_npc(&mut self, (host, name): (u32, &str), npc: (u32, String), team: usize) -> Vec<String> {
        self.tag_expire(Instant::now());
        let Some(at) = self.tag_room_of_host((host, name)) else { return vec![HOST_ONLY.into()] };
        let room = &mut self.tag_rooms.0[at];
        if room.npcs.iter().flatten().any(|(id, _)| crate::tag::slot(*id) == crate::tag::slot(npc.0)) {
            return vec![format!("{} is in this tag duel already.", npc.1)]
        }
        let Some(seat) = room.free(team).filter(|_| room.open(team) > 0) else { return vec![full(team)] };
        room.npcs[seat] = Some(npc);
        self.tell_teams(at);
        vec![]
    }

    /// Invitations nobody answered in time are over, and their hosts hear of it.
    fn tag_expire(&mut self, now: Instant) {
        for at in (0..self.tag_rooms.0.len()).rev() {
            let room = &mut self.tag_rooms.0[at];
            let (late, open) = std::mem::take(&mut room.invited).into_iter().partition(|(.., since)| now.saturating_duration_since(*since) >= INVITE);
            room.invited = open;
            let (host, late): (u32, Vec<(u32, String, usize, Instant)>) = (room.host, late);
            for (_, name, ..) in &late { self.push(host, &chat_note(super::commands::SERVER, &format!("{name} didn't answer your tag duel in time."))); }
            if !late.is_empty() { self.tag_close_deserted(at); }
        }
    }

    /// The answer to an invitation.
    pub(super) fn tag_answer(&mut self, (me, name): (u32, &str), yes: bool) -> Vec<String> {
        let now = Instant::now();
        let found = self.tag_rooms.0.iter().enumerate().find_map(|(at, r)| {
            r.invited.iter().position(|(p, _, _, t)| *p == me && now.saturating_duration_since(*t) < INVITE).map(|i| (at, i))
        });
        let Some((at, i)) = found else { return vec!["Nobody waits for your answer to a tag duel (an invitation lasts two minutes).".into()] };
        let (_, _, team, _) = self.tag_rooms.0[at].invited.remove(i);
        if !yes {
            let host = self.tag_rooms.0[at].host;
            self.push(host, &chat_note(super::commands::SERVER, &format!("{name} doesn't join your tag duel.")));
            self.tag_close_deserted(at);
            return vec!["You don't join the tag duel.".into()]
        }
        if self.tag_room(me).is_some() {
            self.tag_close_deserted(at);
            return vec!["You are in a tag duel already (tagduel leave to leave it).".into()]
        }
        let Some(seat) = self.tag_rooms.0[at].free(team) else { return vec!["That team is full by now.".into()] };
        let member = self.tag_member(me, name);
        self.tag_rooms.0[at].seats[seat] = Some(member);
        self.tell_teams(at);
        vec!["You joined the tag duel.".into()]
    }

    /// The host gives the empty seats to the computer.
    pub(super) fn tag_fill(&mut self, me: u32) -> Vec<String> {
        let Some(at) = self.tag_room(me) else { return vec!["You are in no tag duel. Ask someone first: tagduel with NAME, tagduel against NAME.".into()] };
        let room = &mut self.tag_rooms.0[at];
        if room.host != me { return vec!["Only the one who made the tag duel starts it.".into()] }
        if room.members().count() < 2 && room.npcs.iter().all(Option::is_none) {
            return vec!["Nobody has joined yet. To play a tag duel alone, visit the Tag Duel Hall.".into()]
        }
        room.filled = true;
        let unasked = std::mem::take(&mut room.invited);
        for (p, ..) in unasked { self.push(p, &chat_note(super::commands::SERVER, "The tag duel you were asked to starts without you.")); }
        self.tell_teams(at);
        vec![]
    }

    /// The room of a player in words.
    pub(super) fn tag_room_line(&self, me: u32) -> Option<Vec<String>> {
        let room = &self.tag_rooms.0[self.tag_room(me)?];
        let mut lines = vec![room.line()];
        let asked: Vec<&str> = room.invited.iter().map(|(_, n, ..)| n.as_str()).collect();
        if !asked.is_empty() { lines.push(format!("Asked: {}.", asked.join(", "))) }
        if room.complete() {
            let away: Vec<&str> = room.members().filter(|m| m.ready.is_none()).map(|m| m.name.as_str()).collect();
            lines.push(if away.is_empty() { "Everyone is ready.".into() } else { format!("Not in Auto Duel yet: {}.", away.join(", ")) });
        }
        Some(lines)
    }

    /// A player leaves their room (or the server) and any invitation of theirs; the host's room goes with them.
    pub(super) fn leave_tag_room(&mut self, me: u32) -> bool {
        // A room holds one invitation of theirs at most, and no room but theirs may be gone after this.
        if let Some(at) = self.tag_rooms.0.iter().position(|r| r.invited.iter().any(|(p, ..)| *p == me)) && !self.is_online(me) {
            let room = &mut self.tag_rooms.0[at];
            let i = room.invited.iter().position(|(p, ..)| *p == me).unwrap_or_default();
            let (host, name) = (room.host, room.invited.remove(i).1);
            self.push(host, &chat_note(super::commands::SERVER, &format!("{name} signed out before answering your tag duel.")));
            self.tag_close_deserted(at);
        }
        let Some(at) = self.tag_room(me) else { return false };
        let name = self.tag_rooms.0[at].members().find(|m| m.id == me).map(|m| m.name.clone()).unwrap_or_default();
        if self.tag_rooms.0[at].host == me {
            self.tell_room(at, &format!("{name}'s tag duel is off."));
            let room = self.tag_rooms.0.remove(at);
            for (p, ..) in &room.invited { self.push(*p, &chat_note(super::commands::SERVER, &format!("{name}'s tag duel is off."))); }
            for m in room.seats.into_iter().flatten() { self.tag_release(m); }
            return true;
        }
        let left = self.tag_rooms.0[at].seats.iter_mut().find(|s| s.as_ref().is_some_and(|m| m.id == me)).and_then(Option::take);
        // Their seat waits for someone again rather than going to the computer unasked.
        self.tag_rooms.0[at].filled = false;
        let line = self.tag_rooms.0[at].line();
        self.tell_room(at, &format!("{name} left. {line}"));
        if let Some(m) = left { self.tag_release(m); }
        self.tag_close_deserted(at);
        true
    }

    /// A player of a room waits in Auto Duel; given back when they are in none (an ordinary Auto Duel).
    pub(super) fn tag_ready(&mut self, wait: Waiting) -> Option<Waiting> {
        let player = wait.player_id;
        let Some(at) = self.tag_room(player) else { return Some(wait) };
        self.waiting.retain(|w| w.player_id != player);
        self.matches.retain(|_, m| !(m.cpu && m.players[0] == player));
        let room = &mut self.tag_rooms.0[at];
        if let Some(m) = room.seats.iter_mut().flatten().find(|m| m.id == player) { m.ready = Some(wait) }
        if !room.complete() {
            self.push(player, &chat_note(super::commands::SERVER, "You wait for your tag duel, which isn't full: tagduel start gives the empty seats to the computer, tagduel leave goes back to ordinary duels."));
        }
        None
    }

    pub(super) fn tag_unready(&mut self, player: u32) {
        for m in self.tag_rooms.0.iter_mut().flat_map(|r| r.seats.iter_mut().flatten()).filter(|m| m.id == player) { m.ready = None }
    }

    /// Starts the tag duels whose people all wait (called every second), [`SETTLE`] after the last one
    /// began to.
    pub fn start_tag_duels(&mut self, world: &World, now: Instant) {
        self.tag_expire(now);
        // Someone who got into another duel (a Championship's) isn't waiting any more.
        let duelling: Vec<u32> = self.matches.values().flat_map(|m| m.players.iter().copied()).collect();
        for p in duelling { self.tag_unready(p); }
        let settled = |m: &Member| m.ready.as_ref().is_some_and(|w| now.saturating_duration_since(w.since) >= SETTLE);
        if self.duels_busy() {
            for at in 0..self.tag_rooms.0.len() {
                let room = &mut self.tag_rooms.0[at];
                if room.told_busy || !room.complete() || !room.members().all(settled) { continue }
                room.told_busy = true;
                self.tell_room(at, "The server has as many duels as it can hold: yours starts when one ends.");
            }
            return;
        }
        while !self.duels_busy() {
            let Some(at) = self.tag_rooms.0.iter().position(|r| r.complete() && r.members().all(settled)) else { return };
            let mut room = self.tag_rooms.0.remove(at);
            // A person leads each team that has one.
            for t in [0, 2] {
                if room.seats[t].is_none() && room.seats[t + 1].is_some() {
                    room.seats.swap(t, t + 1);
                    room.npcs.swap(t, t + 1);
                }
            }
            self.last_duel += 1;
            let duel_id = self.last_duel;
            let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
            let mut rng = (nanos ^ u64::from(duel_id) << 40) | 1;
            let mut npcs: Vec<u32> = world.npcs.iter().copied().filter(|id| world.npc_deck(*id).is_some()).collect();
            // Four different characters.
            let slots: Vec<u32> = room.npcs.iter().flatten().map(|(id, _)| crate::tag::slot(*id)).collect();
            npcs.retain(|id| !slots.contains(&crate::tag::slot(*id)));
            let mut computer = || {
                if npcs.is_empty() { return TagSeat::Computer { npc: 0, name: "CPU".into() } }
                let npc = npcs[(crate::duel::next(&mut rng) % npcs.len() as u64) as usize];
                npcs.retain(|id| crate::tag::slot(*id) != crate::tag::slot(npc));
                TagSeat::Computer { npc, name: world.npc_names.get(&npc).cloned().unwrap_or_else(|| "CPU".into()) }
            };
            let plan = TagPlan { seats: std::array::from_fn(|s| match (&room.seats[s], &room.npcs[s]) {
                (Some(m), _) => TagSeat::Player { id: m.id, name: m.name.clone() },
                (_, Some((npc, name))) => TagSeat::Computer { npc: *npc, name: name.clone() },
                _ => computer(),
            }) };
            // The host's banlist is the duel's (its rule's regulation_id, which every client's Select Deck reads).
            let banlist = room.members().find(|m| m.id == room.host).and_then(|m| m.ready.as_ref()).map_or(0, |w| w.regulation);
            let rule = vec![("match_type".to_string(), Value::U32(SINGLE_MODE)), ("regulation_id".to_string(), Value::U32(banlist))];
            let record = |s: usize| match &plan.seats[s] {
                TagSeat::Player { .. } => room.seats[s].as_ref().and_then(|m| m.ready.as_ref()).map(|w| w.record.clone()).unwrap_or_else(Message::record),
                // A record with an `npc_id` is a character's to the client (0x51BF90: the NPC loader 0x51C4F0, which reads
                // `npc_name`): its own portrait, faces and cut-ins rather than the plain avatar's.
                TagSeat::Nobody => Message::record(),
                TagSeat::Computer { npc, name } => Player::new(*npc, name).record().with("npc_id", Value::U32(*npc)).with("npc_name", Value::text(name)),
            };
            let pushes: Vec<(u32, Message)> = (0..4).filter_map(|s| plan.seats[s].player().map(|id| (id, s))).map(|(id, s)| {
                let data = rule.iter().fold(Message::record().with("name", Value::text("duelData")), |m, (k, v)| m.with(k, v.clone()));
                let vs = record((1 - s / 2) * 2).with("name", Value::text("vsPlayerData"));
                (id, Message::reply(0x1978).item(vs).item(data.with("duel_id", Value::U32(duel_id))))
            }).collect();
            tracing::info!("tag duel {duel_id}: {}", plan.seats.iter().map(TagSeat::name).collect::<Vec<_>>().join(", "));
            self.matches.insert(duel_id, Match { players: plan.players(), tag: Some(plan), rule, times: None, watchable: false, made: Instant::now(), event: None, cpu: false });
            for (id, push) in pushes { self.push(id, &push); }
        }
    }

    /// Whether any tag duel's table is kept (tests).
    pub fn tag_tables_left(&self) -> bool { !self.tag_tables.is_empty() }

    /// The seats of tag duel `duel_id`, none for any other duel.
    pub fn tag_plan(&self, duel_id: u32) -> Option<TagPlan> {
        self.matches.get(&duel_id).and_then(|m| m.tag.clone())
    }

    /// The seats of the tag duel a player is in.
    pub(super) fn tag_plan_of(&self, player: u32) -> Option<&TagPlan> {
        self.matches.values().filter_map(|m| m.tag.as_ref()).find(|p| p.seat_of(player).is_some())
    }

    /// A person's seat of tag duel `duel_id` is the computer's from now on: they are in no duel, and the others' chat no
    /// longer reaches them.
    pub fn left_tag_duel(&mut self, duel_id: u32, player: u32) {
        let Some(m) = self.matches.get_mut(&duel_id) else { return };
        m.players.retain(|&p| p != player);
        if let Some(plan) = m.tag.as_mut() && let Some(s) = plan.seat_of(player) {
            plan.seats[s] = TagSeat::Computer { npc: 0, name: plan.seats[s].name().to_string() };
        }
    }

    /// A player signed out of a tag duel nobody's duel connection came to yet: the computer has their seat while their
    /// team has somebody (else the match ends, as any whose player is gone).
    pub(super) fn leave_unseated_tag_duels(&mut self, player: u32) {
        let found = self.matches.iter().find(|(d, m)| m.players.contains(&player) && !self.seated(d) && m.tag.as_ref().is_some_and(|p| p.partner(player).is_some()));
        let Some((&duel_id, m)) = found else { return };
        let name = m.tag.as_ref().and_then(|p| Some(p.seats[p.seat_of(player)?].name().to_string())).unwrap_or_default();
        self.left_tag_duel(duel_id, player);
        let others = self.matches.get(&duel_id).map(|m| m.players.clone()).unwrap_or_default();
        for p in others { self.push(p, &chat_note(super::commands::SERVER, &format!("{name} left the duel: the computer plays for them."))); }
    }

    /// Each game draws the opponents' card backs with one protector (`0x1982`, see `enter_duel`): the other leader's, once
    /// they picked a deck.
    pub(super) fn tag_sleeves(&self, duel_id: u32) {
        let Some(plan) = self.tag_plan(duel_id) else { return };
        for leader in [0, 2].into_iter().filter_map(|s| plan.seats[s].player()) {
            let Some(entry) = self.duel_entries.get(&leader).filter(|e| e.duel_id == Some(duel_id)) else { continue };
            for p in plan.opponents(leader) { self.push(p, &Message::reply(0x1982).with("card_protector", Value::U32(entry.protector))); }
        }
    }

    /// A tag duel's end for one of its people: the result screen, and the BP of a duel when it `counts` and no two people
    /// on opposite teams have linked accounts (#64). No record, title or rating yet.
    pub fn finish_tag_duel(&mut self, plan: &TagPlan, player: u32, result: u32, counts: bool) {
        let linked = plan.seats[..2].iter().filter_map(TagSeat::player)
            .any(|a| plan.seats[2..].iter().filter_map(TagSeat::player).any(|b| self.linked(a, b)));
        let rival = plan.seat_of(player).map(|s| &plan.seats[(1 - s / 2) * 2]);
        let rival = match rival { Some(TagSeat::Player { id, .. } | TagSeat::Computer { npc: id, .. }) => *id, _ => 0 };
        let record = self.records.get(&(player, rival)).copied().unwrap_or_default();
        self.push(player, &duel_over_with_log(player, result, record, None));
        if linked {
            self.push(player, &chat_note(super::commands::SERVER, LINKED_DUEL));
        } else if counts {
            let bp = crate::shop::duel_bp(result);
            let paid = self.directory.as_ref().map(|d| { let mut d = d.locked(); (d.pay(player, bp), d.account_players(player)) });
            match paid {
                Some((Ok(Some(left)), players)) => self.push_bp(&players, left),
                Some((Err(e), _)) => tracing::warn!("player {player}'s BP for a tag duel not saved: {e}"),
                _ => {}
            }
        }
    }
}
