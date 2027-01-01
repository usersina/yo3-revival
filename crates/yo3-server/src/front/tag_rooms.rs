//! Tag duels among people (#97): the rooms where they are put together, and their start. A room is a lobby on each
//! person's screen (`tag_lobby`), or the chat's `tagduel` command for someone without it: they wait in Auto Duel, which
//! every client takes a match from (`0x1978`). The room then becomes one duel ([`crate::table`]); a lobby's stays for
//! the next one.
use std::time::{Duration, Instant};

use yo3_proto::words::{ENGLISH, Said};
use yo3_proto::{Message, Value, said};

use super::{Hub, LINKED_DUEL, Match, Player, SINGLE_MODE, Waiting, World, chat_note, duel_over_uncounted};
use crate::lock::Locked;
use crate::table::{TagPlan, TagSeat};

/// How long an invitation waits for its answer.
pub const INVITE: Duration = Duration::from_secs(120);

/// How long everyone must have waited in Auto Duel before the match goes out. A game takes `0x1978` only once its waiting
/// window (0x4A1D10) is made, some frames after `0x1799`: one that got it 170 ms after stayed on "Waiting for opponent"
/// (live 2026-12-24). A game that starts from the lobby says itself when it takes the match (`arrived`).
pub const SETTLE: Duration = Duration::from_secs(2);

/// How long the games have to come to the duel once the host started it.
pub const START: Duration = Duration::from_secs(15);
/// The lobby screen says it is open every five seconds: someone not heard of for this long is away (another screen).
pub const AWAY: Duration = Duration::from_secs(13);
/// A host away for this long hands the lobby to someone who is there; a lobby nobody was in for [`FORGOTTEN`] is gone
/// (long enough to build a deck in Edit Deck meanwhile).
pub const HOST_AWAY: Duration = Duration::from_secs(120);
pub const FORGOTTEN: Duration = Duration::from_secs(3600);

pub(super) struct Member {
    pub id: u32,
    pub name: String,
    /// Waiting in Auto Duel. Taken out of a room while they do, they wait there for an ordinary duel.
    pub ready: Option<Waiting>,
    /// Pressed Ready in the lobby.
    pub set: bool,
    /// The deck chosen there, for the others to see.
    pub deck: String,
    /// The lobby screen's last word, and whether it is taken for closed.
    pub seen: Option<Instant>,
    pub away: bool,
    /// Their game left the lobby for a duel against the computers (`gone`), until it is heard of again.
    pub playing: bool,
    /// Their game takes the match of the start under way.
    pub arrived: bool,
}

impl Member {
    /// Nothing more is needed of them for the duel to start.
    pub fn is_ready(&self) -> bool {
        self.ready.is_some() || (self.set && !self.away)
    }
}

pub(super) struct Invite {
    pub player: u32,
    pub name: String,
    pub seat: usize,
    pub since: Instant,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Phase {
    Open,
    /// The host started it: the games come to the duel.
    Starting(Instant),
    /// Its duel is played; the lobby waits for the next one.
    Duel(u32),
}

pub(super) struct Room {
    pub id: u32,
    pub host: u32,
    /// Blue (leader, partner), then Red.
    pub seats: [Option<Member>; 4],
    /// The computer's characters, in seats without a person: (NPC id, name).
    pub npcs: [Option<(u32, String)>; 4],
    /// The room was told that the server is full.
    told_busy: bool,
    pub invited: Vec<Invite>,
    /// Someone has the lobby screen: the room stays after its duel, and its host starts it.
    pub lobby: bool,
    /// Anyone may join (the list of open tag duels), else only who was invited.
    pub open: bool,
    /// Partners see each other's hand and Extra Deck.
    pub partner_cards: bool,
    /// The duel's banlist (0: the host's login one) and each duelist's LP at its start.
    pub banlist: u32,
    pub lp: u32,
    pub phase: Phase,
    /// Who asked whom to swap places.
    pub asks: Vec<(u32, u32)>,
    /// When somebody was last here.
    used: Instant,
}

#[derive(Default)]
pub(super) struct Rooms {
    pub all: Vec<Room>,
    last: u32,
}

const READY: &str = "Everyone, open Duel, choose Auto Duel and confirm: the tag duel starts once all of you wait there.";
/// Said before the duel: its end would tell the result while the last moves still play.
const COUNTS: &str = "A tag duel gives BP and doesn't change your record or ranking.";

const HOST_ONLY: &str = "Only the one who made the tag duel picks its players (tagduel leave to make your own).";

fn full(team: usize) -> String {
    if team == 0 { "You have a partner, or asked one already." } else { "The other team is full, or asked already." }.into()
}

/// "A", "A and B", "A, B and C".
pub(super) fn and(names: &[&str]) -> Said {
    Said::list(names.iter().map(|n| Said::from(*n)).collect())
}

impl Room {
    pub fn members(&self) -> impl Iterator<Item = &Member> {
        self.seats.iter().flatten()
    }

    pub fn member(&mut self, player: u32) -> Option<&mut Member> {
        self.seats.iter_mut().flatten().find(|m| m.id == player)
    }

    pub fn seat_of(&self, player: u32) -> Option<usize> {
        self.seats.iter().position(|s| s.as_ref().is_some_and(|m| m.id == player))
    }

    pub fn host_name(&self) -> &str {
        self.members().find(|m| m.id == self.host).map_or("", |m| &m.name)
    }

    /// Someone else is in it: its people are taken for other tag duels.
    pub fn shared(&self) -> bool {
        self.members().count() > 1
    }

    /// The free seat of a team for the chat's words "with" (the host's team) and "against".
    fn team_of_host(&self, team: usize) -> usize {
        let mine = self.seat_of(self.host).unwrap_or(0) / 2;
        if team == 0 { mine } else { 1 - mine }
    }

    pub fn empty(&self, seat: usize) -> bool {
        self.seats[seat].is_none() && self.npcs[seat].is_none()
    }

    pub fn kept_for(&self, seat: usize) -> Option<&Invite> {
        self.invited.iter().find(|i| i.seat == seat)
    }

    /// A team's seat nobody has or is asked to.
    fn free(&self, team: usize) -> Option<usize> {
        [team * 2, team * 2 + 1].into_iter().find(|&s| self.empty(s) && self.kept_for(s).is_none())
    }

    /// Where someone new sits: an empty seat of the team with fewer duelists (Red when even: a duel needs both), else the
    /// computer's last seat. None when four people sit, or the rest is kept for the invited.
    pub fn place(&self) -> Option<usize> {
        let taken = |t: usize| (t * 2..t * 2 + 2).filter(|&s| !self.empty(s)).count();
        let teams = if taken(0) < taken(1) { [0, 1] } else { [1, 0] };
        teams.into_iter().find_map(|t| self.free(t)).or_else(|| (0..4).rev().find(|&s| self.npcs[s].is_some()))
    }

    /// Only the host is left, asking nobody (a room of the chat's; a lobby stays while its screen is open).
    fn deserted(&self) -> bool {
        self.members().next().is_none() || !self.lobby && !self.shared() && self.invited.is_empty() && self.npcs.iter().all(Option::is_none)
    }

    /// Everyone of the lobby duels its computers now, whom someone new would replace. One whose people are in another
    /// screen (Edit Deck, a shop) stays open: they come back to it.
    pub fn plays_computers(&self) -> bool {
        self.lobby && self.members().all(|m| m.playing)
    }

    pub fn taken(&self) -> usize {
        (0..4).filter(|&s| !self.empty(s)).count()
    }

    fn complete(&self) -> bool {
        self.taken() == 4
    }

    /// The seat that leads its team in the duel: a person before the computer, else the first.
    pub fn leads(&self, seat: usize) -> bool {
        let mate = seat ^ 1;
        match (self.seats[seat].is_some(), self.seats[mate].is_some()) {
            (true, false) => true,
            (false, true) => false,
            _ if self.empty(seat) != self.empty(mate) => self.empty(mate),
            _ => seat.is_multiple_of(2),
        }
    }

    /// The team that plays alone against two, with twice the LP.
    pub fn lone(&self) -> Option<usize> {
        let taken = |t: usize| (t * 2..t * 2 + 2).filter(|&s| !self.empty(s)).count();
        match (taken(0), taken(1)) { (1, 2) => Some(0), (2, 1) => Some(1), _ => None }
    }

    /// Two seats' people or characters change places; who moved is not ready any more.
    pub fn swap(&mut self, a: usize, b: usize) {
        self.seats.swap(a, b);
        self.npcs.swap(a, b);
        for s in [a, b] {
            let Some(m) = &mut self.seats[s] else { continue };
            m.set = false;
            let id = m.id;
            self.asks.retain(|(from, to)| *from != id && *to != id);
        }
    }

    /// The two teams in a line, the host's first.
    fn line(&self) -> String {
        let name = |s: usize| match (&self.seats[s], &self.npcs[s]) {
            (Some(m), _) => m.name.clone(),
            (_, Some((_, npc))) => format!("{npc} (computer)"),
            _ => "(empty)".to_string(),
        };
        let first = self.team_of_host(0) * 2;
        let other = 2 - first;
        format!("Tag duel: {} and {} against {} and {}.", name(first), name(first + 1), name(other), name(other + 1))
    }

    /// The seats as the duel's: each team's leader first, nobody beside someone who plays alone.
    pub fn plan(&self) -> TagPlan {
        let seat = |s: usize| match (&self.seats[s], &self.npcs[s]) {
            (Some(m), _) => TagSeat::Player { id: m.id, name: m.name.clone() },
            (_, Some((npc, name))) => TagSeat::Computer { npc: *npc, name: name.clone() },
            _ => TagSeat::Nobody,
        };
        TagPlan { seats: std::array::from_fn(|s| {
            let first = s / 2 * 2;
            seat(if self.leads(first) == (s % 2 == 0) { first } else { first + 1 })
        }), partner_cards: self.partner_cards }
    }
}

impl Hub {
    pub(super) fn tag_room(&self, player: u32) -> Option<usize> {
        self.tag_rooms.all.iter().position(|r| r.seat_of(player).is_some())
    }

    /// Whether partners see each other's cards in the lobby a player is in (as they do without one).
    pub(crate) fn tag_partner_cards(&self, player: u32) -> bool {
        self.tag_room(player).is_none_or(|at| self.tag_rooms.all[at].partner_cards)
    }

    /// Whether a player is in a tag duel with others.
    pub(super) fn tag_taken(&self, player: u32) -> bool {
        self.tag_room(player).is_some_and(|at| self.tag_rooms.all[at].shared())
    }

    /// A line of the server's in a player's chat, in their language.
    pub(super) fn tell(&self, player: u32, line: impl Into<Said>) {
        self.push(player, &chat_note(super::commands::SERVER, &line.into().in_lang(self.lang_of(player).unwrap_or(ENGLISH))));
    }

    pub(super) fn tell_room(&self, at: usize, line: impl Into<Said>) {
        let line = line.into();
        for m in self.tag_rooms.all[at].members() { self.tell_member(at, m.id, &line); }
    }

    /// A line for one of a tag duel's people: in the chat, and on the lobby's own line, which hides the chat at first.
    pub(super) fn tell_member(&self, at: usize, player: u32, line: &Said) {
        self.tell(player, line);
        if self.tag_rooms.all[at].lobby { self.push(player, &super::tag_lobby::note(line, self.lang_of(player).unwrap_or(ENGLISH))); }
    }

    /// The teams as they are now, to everyone: in the chat, with what to do once they are full, and on the lobby screens.
    pub(super) fn tell_teams(&self, at: usize) {
        self.push_lobby(at);
        let room = &self.tag_rooms.all[at];
        if room.lobby { return }
        self.tell_room(at, room.line());
        if room.complete() { self.tell_room(at, READY); self.tell_room(at, COUNTS) }
    }

    /// A new room with `host` in its first seat.
    pub(super) fn tag_new_room(&mut self, host: u32, name: &str) -> usize {
        let me = self.tag_member(host, name);
        self.tag_rooms.last += 1;
        let lp = self.settings.as_ref().map_or(8000, |s| s.now().start_lp);
        self.tag_rooms.all.push(Room { id: self.tag_rooms.last, host, seats: [Some(me), None, None, None], npcs: Default::default(), told_busy: false,
            invited: vec![], lobby: false, open: false, partner_cards: true, banlist: 0, lp, phase: Phase::Open, asks: vec![], used: Instant::now() });
        self.tag_rooms.all.len() - 1
    }

    /// The room `host` leads, made now if they are in none; None when they are in someone else's.
    fn tag_room_of_host(&mut self, (host, name): (u32, &str)) -> Option<usize> {
        if let Some(at) = self.tag_room(host) { return (self.tag_rooms.all[at].host == host).then_some(at) }
        Some(self.tag_new_room(host, name))
    }

    /// A player as a room's member: ready already when they wait in Auto Duel, where nobody else may take them now.
    pub(super) fn tag_member(&mut self, id: u32, name: &str) -> Member {
        let waits = self.waiting.iter().position(|w| w.player_id == id && w.event.is_none());
        Member { id, name: name.to_string(), ready: waits.map(|i| self.waiting.remove(i)), set: false, deck: String::new(), seen: None, away: false, playing: false, arrived: false }
    }

    /// Someone is out of their room: a game still in Auto Duel waits for an ordinary duel from now on.
    fn tag_release(&mut self, member: Member) {
        if !self.is_online(member.id) { return }
        self.push_no_lobby(member.id);
        let Some(wait) = member.ready else { return };
        self.waiting.push(wait);
        self.tell(member.id, "Your Auto Duel now looks for an ordinary duel: Cancel if you don't want one.");
    }

    /// Ends a room nobody but its host is in, or nobody at all.
    fn tag_close_deserted(&mut self, at: usize) {
        if !self.tag_rooms.all[at].deserted() { return }
        self.tell_room(at, said!("Nobody else is in your tag duel any more, so it is off."));
        let room = self.tag_rooms.all.remove(at);
        for i in &room.invited {
            self.tell(i.player, said!("The tag duel you were asked to is off."));
            self.push_no_invite(i.player);
        }
        for m in room.seats.into_iter().flatten() { self.tag_release(m); }
    }

    /// `host` asks a player to their room, as their partner (team 0) or on the other team; what to tell the host.
    pub(super) fn tag_invite(&mut self, (host, name): (u32, &str), to: (u32, String), team: usize) -> Vec<String> {
        if to.0 == host { return vec!["You are in your own tag duel already.".into()] }
        let now = Instant::now();
        self.tag_expire(now);
        if self.tag_room(host).is_some_and(|at| self.tag_rooms.all[at].host != host) { return vec![HOST_ONLY.into()] }
        if let Err(why) = self.tag_may_ask(host, &to) { return vec![why.to_string()] }
        let Some(at) = self.tag_room_of_host((host, name)) else { return vec![HOST_ONLY.into()] };
        let room = &self.tag_rooms.all[at];
        let Some(seat) = room.free(room.team_of_host(team)) else { return vec![full(team)] };
        let asked = format!("You asked {} {}. They have two minutes to answer.", to.1, if team == 0 { "to be your partner" } else { "to play against you" });
        self.tag_ask(at, to, seat, now);
        vec![asked]
    }

    /// Whether `host` may ask a player: online, not ignoring them, in no tag duel with others and not asked by anyone.
    pub(super) fn tag_may_ask(&self, host: u32, (to, name): &(u32, String)) -> Result<(), Said> {
        if !self.is_online(*to) || self.social.ignores(*to, host) { return Err(said!("{0} isn't online.", name)) }
        if self.tag_taken(*to) || self.tag_rooms.all.iter().any(|r| r.invited.iter().any(|i| i.player == *to)) {
            return Err(said!("{0} is in a tag duel, or was already asked to one.", name))
        }
        Ok(())
    }

    /// The invitation itself, to a seat kept for them.
    pub(super) fn tag_ask(&mut self, at: usize, (player, name): (u32, String), seat: usize, now: Instant) {
        let room = &mut self.tag_rooms.all[at];
        room.invited.push(Invite { player, name, seat, since: now });
        let mine = room.seat_of(room.host).unwrap_or(0) / 2;
        let place = if seat / 2 == mine { "as their partner" } else { "against them" };
        let line = format!("{} asks you to a tag duel, {place}. Type !tagduel yes or !tagduel no.", room.host_name());
        self.tell(player, line);
        self.push_invite(at, player);
        self.push_lobby(at);
    }

    /// `host` gives a seat of a team to a character.
    pub(super) fn tag_seat_npc(&mut self, (host, name): (u32, &str), npc: (u32, String), team: usize) -> Vec<String> {
        self.tag_expire(Instant::now());
        let Some(at) = self.tag_room_of_host((host, name)) else { return vec![HOST_ONLY.into()] };
        let room = &mut self.tag_rooms.all[at];
        if room.npcs.iter().flatten().any(|(id, _)| crate::tag::slot(*id) == crate::tag::slot(npc.0)) {
            return vec![format!("{} is in this tag duel already.", npc.1)]
        }
        let Some(seat) = room.free(room.team_of_host(team)) else { return vec![full(team)] };
        room.npcs[seat] = Some(npc);
        self.tag_stop_start(at, None);
        self.tell_teams(at);
        vec![]
    }

    /// Invitations nobody answered in time are over, and their hosts hear of it.
    fn tag_expire(&mut self, now: Instant) {
        for at in (0..self.tag_rooms.all.len()).rev() {
            let room = &mut self.tag_rooms.all[at];
            let (late, open): (Vec<Invite>, Vec<Invite>) = std::mem::take(&mut room.invited).into_iter().partition(|i| now.saturating_duration_since(i.since) >= INVITE);
            room.invited = open;
            let host = room.host;
            for i in &late {
                self.tell_member(at, host, &said!("{0} didn't answer your tag duel in time.", &i.name));
                self.push_no_invite(i.player);
            }
            if !late.is_empty() {
                self.push_lobby(at);
                self.tag_close_deserted(at);
            }
        }
    }

    /// The answer to an invitation.
    pub(super) fn tag_answer(&mut self, (me, name): (u32, &str), yes: bool) -> Vec<Said> {
        let now = Instant::now();
        let found = self.tag_rooms.all.iter().enumerate().find_map(|(at, r)| {
            r.invited.iter().position(|i| i.player == me && now.saturating_duration_since(i.since) < INVITE).map(|i| (at, i))
        });
        let Some((at, i)) = found else { return vec![said!("Nobody waits for your answer to a tag duel (an invitation lasts two minutes).")] };
        let invite = self.tag_rooms.all[at].invited.remove(i);
        self.push_no_invite(me);
        if !yes {
            self.tell_member(at, self.tag_rooms.all[at].host, &said!("{0} doesn't join your tag duel.", name));
            self.push_lobby(at);
            self.tag_close_deserted(at);
            return vec!["You don't join the tag duel.".into()]
        }
        if self.tag_taken(me) {
            self.push_lobby(at);
            self.tag_close_deserted(at);
            return vec![said!("You are in a tag duel already (tagduel leave to leave it).")]
        }
        let room = &self.tag_rooms.all[at];
        let seat = if room.empty(invite.seat) { Some(invite.seat) } else { room.place() };
        let Some(seat) = seat else { return vec![said!("The tag duel is full by now.")] };
        self.tag_sit_new((me, name), room.id, seat);
        vec!["You joined the tag duel.".into()]
    }

    /// Someone new sits in seat `seat` of room `id`, in the computer's place if it sits there. A tag duel they only put
    /// together themselves is over.
    pub(super) fn tag_sit_new(&mut self, (me, name): (u32, &str), id: u32, seat: usize) {
        self.leave_tag_room(me);
        let member = self.tag_member(me, name);
        let Some(at) = self.tag_rooms.all.iter().position(|r| r.id == id) else { return };
        let room = &mut self.tag_rooms.all[at];
        let gone = room.npcs[seat].take();
        room.seats[seat] = Some(member);
        if room.lobby {
            let line = match gone { Some((_, npc)) => said!("{0} joined in {1}'s place.", name, npc), None => said!("{0} joined.", name) };
            self.tell_room(at, line);
        }
        self.tag_stop_start(at, None);
        self.tell_teams(at);
    }

    /// The host gives the empty seats to the computer: a different character each.
    pub(super) fn tag_fill(&mut self, world: &World, me: u32) -> Vec<String> {
        let Some(at) = self.tag_room(me) else { return vec!["You are in no tag duel. Ask someone first: tagduel with NAME, tagduel against NAME.".into()] };
        let room = &mut self.tag_rooms.all[at];
        if room.host != me { return vec!["Only the one who made the tag duel starts it.".into()] }
        if !room.shared() && room.npcs.iter().all(Option::is_none) {
            return vec!["Nobody has joined yet. To play a tag duel alone, visit the Tag Duel Hall.".into()]
        }
        for seat in 0..4 {
            if room.empty(seat) { room.npcs[seat] = Some(any_npc(world, &room.npcs)) }
        }
        let unasked = std::mem::take(&mut room.invited);
        for i in unasked {
            self.tell(i.player, "The tag duel you were asked to starts without you.");
            self.push_no_invite(i.player);
        }
        self.tell_teams(at);
        vec![]
    }

    /// The room of a player in words.
    pub(super) fn tag_room_line(&self, me: u32) -> Option<Vec<String>> {
        let room = &self.tag_rooms.all[self.tag_room(me)?];
        let mut lines = vec![room.line()];
        let asked: Vec<&str> = room.invited.iter().map(|i| i.name.as_str()).collect();
        if !asked.is_empty() { lines.push(format!("Asked: {}.", asked.join(", "))) }
        if room.lobby {
            lines.push(room.status().1.to_string());
        } else if room.complete() {
            let away: Vec<&str> = room.members().filter(|m| m.ready.is_none()).map(|m| m.name.as_str()).collect();
            lines.push(if away.is_empty() { "Everyone is ready.".into() } else { format!("Not in Auto Duel yet: {}.", away.join(", ")) });
        }
        Some(lines)
    }

    /// A player leaves their room (or the server) and any invitation of theirs; the host's place goes to the next person.
    pub(super) fn leave_tag_room(&mut self, me: u32) -> bool {
        // A room holds one invitation of theirs at most, and no room but theirs may be gone after this.
        if let Some(at) = self.tag_rooms.all.iter().position(|r| r.invited.iter().any(|i| i.player == me)) && !self.is_online(me) {
            let room = &mut self.tag_rooms.all[at];
            let i = room.invited.iter().position(|i| i.player == me).unwrap_or_default();
            let (host, name) = (room.host, room.invited.remove(i).name);
            self.tell_member(at, host, &said!("{0} signed out before answering your tag duel.", name));
            self.push_lobby(at);
            self.tag_close_deserted(at);
        }
        let Some(at) = self.tag_room(me) else { return false };
        self.tag_take_out(at, me, false);
        true
    }

    /// `player` is out of room `at`: they left, or the host had them leave.
    pub(super) fn tag_take_out(&mut self, at: usize, player: u32, by_host: bool) {
        let room = &mut self.tag_rooms.all[at];
        let Some(seat) = room.seat_of(player) else { return };
        let Some(member) = room.seats[seat].take() else { return };
        room.asks.retain(|(from, to)| *from != player && *to != player);
        let mut line = if by_host { said!("{0} was taken out by the host.", &member.name) } else { said!("{0} left.", &member.name) };
        let next = room.members().next().map(|m| (m.id, m.name.clone()));
        if room.host == player && let Some(next) = next {
            room.host = next.0;
            line = said!("{0} {1} leads the tag duel now.", line, next.1);
        }
        if !room.lobby { line = Said::Join(" ", vec![line, room.line().into()]); }
        self.tell_room(at, line);
        self.tag_stop_start(at, None);
        self.push_lobby(at);
        self.tag_release(member);
        self.tag_close_deserted(at);
    }

    /// A player of a room waits in Auto Duel; given back when they are in none with others (an ordinary Auto Duel).
    pub(super) fn tag_ready(&mut self, wait: Waiting) -> Option<Waiting> {
        let player = wait.player_id;
        let Some(at) = self.tag_room(player) else { return Some(wait) };
        if self.tag_rooms.all[at].lobby && !self.tag_rooms.all[at].shared() { return Some(wait) }
        self.waiting.retain(|w| w.player_id != player);
        self.matches.retain(|_, m| !(m.cpu && m.players[0] == player));
        let room = &mut self.tag_rooms.all[at];
        if let Some(m) = room.member(player) { m.ready = Some(wait) }
        if room.lobby {
            self.tell(player, "You wait for your tag duel: its host starts it. tagduel leave goes back to ordinary duels.");
        } else if !room.complete() {
            self.tell(player, "You wait for your tag duel, which isn't full: tagduel start gives the empty seats to the computer, tagduel leave goes back to ordinary duels.");
        }
        self.push_lobby(at);
        None
    }

    pub(super) fn tag_unready(&mut self, player: u32) {
        let Some(at) = self.tag_room(player) else { return };
        let Some(m) = self.tag_rooms.all[at].member(player) else { return };
        if m.ready.take().is_none() { return }
        self.tag_stop_start(at, None);
        self.push_lobby(at);
    }

    /// The start under way is off (nothing to do without one); `why` is told to everyone.
    pub(super) fn tag_stop_start(&mut self, at: usize, why: Option<Said>) {
        let room = &mut self.tag_rooms.all[at];
        if !matches!(room.phase, Phase::Starting(_)) { return }
        room.phase = Phase::Open;
        for m in room.seats.iter_mut().flatten() { m.arrived = false; }
        if let Some(why) = why { self.tell_room(at, why); }
    }

    /// Starts the tag duels whose people are all there (called every second): a lobby's once its host started it and every
    /// game takes the match, the chat's [`SETTLE`] after the last one began to wait in Auto Duel.
    pub fn start_tag_duels(&mut self, now: Instant) {
        self.tag_expire(now);
        // Someone who got into another duel (a Championship's) isn't waiting any more.
        let duelling: Vec<u32> = self.matches.values().flat_map(|m| m.players.iter().copied()).collect();
        for p in duelling { self.tag_unready(p); }
        self.tag_presence(now);
        for at in 0..self.tag_rooms.all.len() {
            let room = &self.tag_rooms.all[at];
            let Phase::Starting(since) = room.phase else { continue };
            if now.saturating_duration_since(since) < START { continue }
            let late: Vec<&str> = room.members().filter(|m| !m.arrived && m.ready.is_none()).map(|m| m.name.as_str()).collect();
            let why = if late.is_empty() { said!("The tag duel didn't start: try again.") } else { said!("The tag duel didn't start: {0}'s game didn't answer.", and(&late)) };
            let late: Vec<u32> = room.members().filter(|m| !m.arrived && m.ready.is_none()).map(|m| m.id).collect();
            for id in late { if let Some(m) = self.tag_rooms.all[at].member(id) { m.set = false } }
            self.tag_stop_start(at, Some(why));
            self.push_lobby(at);
        }
        let settled = |m: &Member| m.ready.as_ref().is_some_and(|w| now.saturating_duration_since(w.since) >= SETTLE);
        let due = |r: &Room| match r.phase {
            Phase::Starting(_) => r.members().all(|m| m.arrived || settled(m)),
            Phase::Open => r.complete() && r.members().all(settled),
            Phase::Duel(_) => false,
        };
        while let Some(at) = self.tag_rooms.all.iter().position(|r| due(r) && !(self.duels_busy() && r.told_busy)) {
            if self.duels_busy() {
                self.tag_rooms.all[at].told_busy = true;
                self.tag_stop_start(at, None);
                self.tell_room(at, said!("The server has as many duels as it can hold: yours starts when one ends."));
                self.push_lobby(at);
            } else {
                self.launch_tag_duel(at);
            }
        }
    }

    /// The banlist of room `at`'s duel: the one chosen in its lobby, else the host's.
    pub(super) fn tag_banlist(&self, at: usize) -> u32 {
        let room = &self.tag_rooms.all[at];
        let waits = room.members().find(|m| m.id == room.host).and_then(|m| m.ready.as_ref()).map_or(0, |w| w.regulation);
        let login = self.settings.as_ref().map_or(0, |s| s.now().login_regulation);
        [room.banlist, waits, login].into_iter().find(|&b| b != 0).unwrap_or(0)
    }

    /// Room `at` becomes a duel: one match push each.
    fn launch_tag_duel(&mut self, at: usize) {
        self.last_duel += 1;
        let duel_id = self.last_duel;
        let room = &self.tag_rooms.all[at];
        let plan = room.plan();
        // Its rule's regulation_id, which every client's Select Deck reads.
        let banlist = self.tag_banlist(at);
        let rule = vec![("match_type".to_string(), Value::U32(SINGLE_MODE)), ("regulation_id".to_string(), Value::U32(banlist))];
        let pushes: Vec<(u32, Message)> = (0..4).filter_map(|s| plan.seats[s].player().map(|id| (id, s))).map(|(id, s)| {
            let data = rule.iter().fold(Message::record().with("name", Value::text("duelData")), |m, (k, v)| m.with(k, v.clone()));
            let vs = self.duelist_record(&plan.seats[(1 - s / 2) * 2]).unwrap_or_else(Message::record).with("name", Value::text("vsPlayerData"));
            (id, Message::reply(0x1978).item(vs).item(data.with("duel_id", Value::U32(duel_id))))
        }).collect();
        tracing::info!("tag duel {duel_id}: {}", plan.seats.iter().map(TagSeat::name).collect::<Vec<_>>().join(", "));
        self.matches.insert(duel_id, Match { players: plan.players(), tag: Some(plan), rule, times: None, watchable: true, made: Instant::now(), event: None, cpu: false });
        for (id, push) in pushes { self.push(id, &push); }
        let room = &mut self.tag_rooms.all[at];
        if !room.lobby { self.tag_rooms.all.remove(at); return }
        room.phase = Phase::Duel(duel_id);
        room.told_busy = false;
        for m in room.seats.iter_mut().flatten() { (m.ready, m.set, m.arrived) = (None, false, false); }
        self.push_lobby(at);
    }

    /// The record of a duelist for the games that show them as one of a duel's two. None for a player who isn't online and
    /// whose name the seat doesn't know (a duel of one against one: it is over without them); a tag duel goes on for
    /// someone who left, with their name on the plain avatar.
    pub(super) fn duelist_record(&self, seat: &TagSeat) -> Option<Message> {
        match seat {
            TagSeat::Player { id, name } => self.online.values().find(|o| o.player_id == *id).map(|o| o.record.clone())
                .or_else(|| (!name.is_empty()).then(|| Player::new(0, name).record())),
            // A record with an `npc_id` is a character's to the client (0x51BF90: the NPC loader 0x51C4F0, which reads
            // `npc_name`): its own portrait, faces and cut-ins rather than the plain avatar's, and by `npc_type` its series'
            // mark for a flag (0x501FBC).
            TagSeat::Computer { npc, name } => Some(Player::new(*npc, name).record().with("npc_id", Value::U32(*npc)).with("npc_name", Value::text(name)).with("npc_type", Value::U32(self.flags.series(*npc)))),
            TagSeat::Nobody => None,
        }
    }

    /// Duel `duel_id` is over: its lobby is open for the next one.
    pub(super) fn tag_lobby_again(&mut self, duel_id: u32) {
        let Some(at) = self.tag_rooms.all.iter().position(|r| r.phase == Phase::Duel(duel_id)) else { return };
        let room = &mut self.tag_rooms.all[at];
        room.phase = Phase::Open;
        let now = Instant::now();
        room.used = now;
        // Nobody is back on the map yet.
        for m in room.seats.iter_mut().flatten() { (m.seen, m.away) = (now.checked_sub(AWAY), true); }
        self.push_lobby(at);
    }

    /// Who has the lobby screen open: the host's place passes on when they are away too long, and a lobby nobody comes
    /// back to is gone.
    fn tag_presence(&mut self, now: Instant) {
        for at in (0..self.tag_rooms.all.len()).rev() {
            let room = &mut self.tag_rooms.all[at];
            if !room.lobby || matches!(room.phase, Phase::Duel(_)) { continue }
            let mut changed = vec![];
            for m in room.seats.iter_mut().flatten() {
                let here = m.ready.is_some() || m.seen.is_some_and(|t| now.saturating_duration_since(t) < AWAY);
                if m.away == here { m.away = !here; changed.push(m.id); }
            }
            // Nor is one forgotten whose person duels its computers, however long that takes.
            if room.members().any(|m| !m.away || m.playing) { room.used = room.used.max(now) }
            if now.saturating_duration_since(room.used) >= FORGOTTEN {
                let people: Vec<u32> = room.members().map(|m| m.id).collect();
                for p in people { self.leave_tag_room(p); }
                continue;
            }
            let gone = room.members().find(|m| m.id == room.host).is_some_and(|m| m.away && m.seen.is_none_or(|t| now.saturating_duration_since(t) >= HOST_AWAY));
            let next = room.members().find(|m| !m.away).map(|m| (m.id, m.name.clone())).filter(|_| gone);
            if let Some((id, name)) = &next { room.host = *id; self.tell_room(at, said!("{0} leads the tag duel now: its host is away.", name)); }
            if changed.is_empty() && next.is_none() { continue }
            self.push_lobby(at);
        }
    }

    /// Whether any tag duel's table is kept (tests).
    pub fn tag_tables_left(&self) -> bool { !self.tables.is_empty() }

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

    /// A tag duel's end for one of its people: the result screen, and when they played to the `end` (the duel's id and
    /// replay) their copy of its log, and the BP of a duel when no two people on opposite teams have linked accounts (#64).
    /// No record, title or rating yet.
    pub fn finish_tag_duel(&mut self, plan: &TagPlan, player: u32, result: u32, end: Option<(u32, Option<&crate::duellog::Replay>)>) {
        let linked = plan.seats[..2].iter().filter_map(TagSeat::player)
            .any(|a| plan.seats[2..].iter().filter_map(TagSeat::player).any(|b| self.linked(a, b)));
        let rival = plan.seat_of(player).map(|s| &plan.seats[(1 - s / 2) * 2]);
        let rival = match rival { Some(TagSeat::Player { id, .. } | TagSeat::Computer { npc: id, .. }) => *id, _ => 0 };
        let record = self.records.get(&(player, rival)).copied().unwrap_or_default();
        let log = |(duel_id, replay): (u32, Option<&crate::duellog::Replay>)| {
            let log = crate::duellog::Log { duel_id, match_type: SINGLE_MODE, owner: player, ..Default::default() };
            self.keep_log(log, Some(replay?)).map(|file| self.log_url(player, &file))
        };
        let url = end.and_then(log);
        self.push(player, &duel_over_uncounted(player, result, record, url.as_deref()));
        if linked {
            self.push(player, &chat_note(super::commands::SERVER, LINKED_DUEL));
        } else if end.is_some() {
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

/// A character of the computer's with a deck, whose character none of `taken` is; the plain "CPU" when there is none.
pub(super) fn any_npc(world: &World, taken: &[Option<(u32, String)>]) -> (u32, String) {
    let slots: Vec<u32> = taken.iter().flatten().map(|(id, _)| crate::tag::slot(*id)).collect();
    let free: Vec<u32> = world.npcs.iter().copied().filter(|id| world.npc_deck(*id).is_some() && !slots.contains(&crate::tag::slot(*id))).collect();
    if free.is_empty() { return (0, "CPU".into()) }
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    let npc = free[(crate::duel::next(&mut (nanos | 1)) % free.len() as u64) as usize];
    (npc, world.npc_names.get(&npc).cloned().unwrap_or_else(|| "CPU".into()))
}
