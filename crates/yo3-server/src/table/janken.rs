//! The janken and the turn order: each team's speaker picks a hand (the computer at random for a team of computers), the
//! winner says who goes first, and the server decides for whoever lets the countdown run out.
use std::time::Instant;

use super::{DECIDE_GRACE, JANKEN_TIME, Table, team};
use crate::duel::{FIRST, SECOND, command};
use crate::lock::Locked;
use crate::wire::cmd;

/// A hand against another (0 rock, 1 scissors, 2 paper), for the one who threw `mine`: 0 a draw, 1 won, 2 lost. Each hand
/// beats the next one: rock > scissors > paper > rock.
fn judge(mine: u32, theirs: u32) -> u32 {
    if theirs == mine { 0 } else if theirs == (mine + 1) % 3 { 1 } else { 2 }
}

/// `JANKEN_BEGIN`'s first parameter on a screen that only watches: the game doesn't read it (`0x518D80`), the connection
/// DLL does (tools/mod/tag-hall.h).
const WATCHES: u32 = 1;

impl Table {
    /// The janken, once everyone who is coming has.
    pub(super) fn begin(&mut self) {
        if self.began || self.over || self.awaits_someone() { return }
        self.began = true;
        self.speakers = [0, 1].map(|t| [t * 2, t * 2 + 1].into_iter().find(|&s| self.here(s)));
        for s in (0..4).filter(|&s| self.here(s)).collect::<Vec<_>>() {
            self.out[s].push(command(cmd::JANKEN_BEGIN, [if self.watches_janken(s) { WATCHES } else { 0 }, 0, 0, 0]));
        }
        self.ask_hands();
    }

    /// A partner's screen: it plays the leaders' janken as it happens, and its own hands count for nothing.
    fn watches_janken(&self, seat: usize) -> bool {
        self.speakers[team(seat)] != Some(seat)
    }

    /// A round of the janken: the first after `JANKEN_BEGIN`; after a draw each screen asks again by itself.
    pub(super) fn ask_hands(&mut self) {
        self.janken_by = self.countdown();
        for t in 0..2 {
            if self.speakers[t].is_none() { self.hands[t] = Some(self.any_hand()); }
        }
    }

    /// Every screen counts down from now, where this duel has countdowns: when the server decides instead.
    fn countdown(&mut self) -> Option<Instant> {
        if !self.rules.countdowns { return None }
        for s in (0..4).filter(|&s| self.here(s)).collect::<Vec<_>>() { self.out[s].push(crate::clock::countdown(JANKEN_TIME.as_secs() as u32)); }
        Some(Instant::now() + JANKEN_TIME + DECIDE_GRACE)
    }

    pub(super) fn any_hand(&mut self) -> u32 {
        (crate::duel::next(&mut self.rng) % 3) as u32
    }

    /// A speaker's janken hand; with both in, the result to all, and the winner's turn-order choice.
    pub(super) fn hand(&mut self, seat: usize, hand: u32) {
        if self.speakers[team(seat)] == Some(seat) { self.throw(team(seat), hand) }
    }

    pub(super) fn throw(&mut self, t: usize, hand: u32) {
        if !self.began || self.picker.is_some() || self.over { return }
        self.hands[t] = Some(hand);
        // A draw between two teams the computer throws for is thrown again at once: nobody else would.
        while let [Some(h0), Some(h1)] = self.hands {
            if self.resolve(h0, h1) { break }
        }
    }

    /// Both hands of a round are in: the result to every screen, a partner's as its leader sees it, and whether it ended the janken (the winner picks the order; the
    /// computer goes first).
    fn resolve(&mut self, h0: u32, h1: u32) -> bool {
        self.hands = [None; 2];
        self.janken_by = None;
        self.janken = [judge(h0, h1), h1, h0];
        for (t, (mine, theirs)) in [(h0, h1), (h1, h0)].into_iter().enumerate() {
            let result = judge(mine, theirs);
            if result == 1 { self.picker = Some(t) }
            for s in [t * 2, t * 2 + 1].into_iter().filter(|&s| self.here(s)).collect::<Vec<_>>() {
                self.out[s].push(command(cmd::JANKEN_RESOLVE, [result, theirs, mine, 0]));
                let chooses = result == 1 && !self.watches_janken(s);
                if result != 0 { self.out[s].push(command(cmd::FIRST_BEGIN, [u32::from(chooses), 0, 0, 0])); }
            }
        }
        let Some(winner) = self.picker else {
            // The scene shows both hands for a moment and asks again with no word, and without a countdown (its clock at
            // 0) a player read it as a hang (#83): the chat window says so.
            if !self.rules.countdowns {
                for s in self.speakers.into_iter().flatten() {
                    self.tell(s, &crate::banter::line_from("Duel", "A draw: pick rock, paper or scissors again."));
                }
            }
            self.ask_hands();
            return false;
        };
        if self.speakers[winner].is_some() { self.order_by = self.countdown() } else { self.order(winner, FIRST) }
        true
    }

    /// The janken winner's choice (1 first, 2 second).
    pub(super) fn choose(&mut self, seat: usize, choice: u32) {
        let t = team(seat);
        if self.picker == Some(t) && self.speakers[t] == Some(seat) { self.order(t, choice) }
    }

    /// Team `t` goes first or second: the order on every screen, then the duel's opening.
    pub(super) fn order(&mut self, t: usize, choice: u32) {
        if self.ordered || self.over { return }
        self.ordered = true;
        for s in &mut self.seats { (s.gives_up, s.asked_to_surrender) = (false, false); }
        self.order_by = None;
        // A replayed duel (--duel-replay) keeps its turn order, whatever the janken said.
        let first = self.replay_first().unwrap_or(if choice == SECOND { 1 - t } else { t });
        for s in 0..4 {
            if !self.here(s) { continue }
            self.out[s].push(command(cmd::FIRST_RESOLVE, [if team(s) == first { FIRST } else { SECOND }, 0, 0, 0]));
        }
        self.open(first);
    }

    /// A countdown before the duel that has run out, with its grace: the server decides for whoever hasn't, as the client
    /// would have: Card Swap done with the deck as it was, a random hand, going first. One step a check, and the next
    /// countdown's end counted from this check's `now`. Whether anything was decided.
    pub(super) fn decide_late(&mut self, now: Instant) -> bool {
        let late = |by: Option<Instant>| by.is_some_and(|by| now >= by);
        if late(self.swap_by) {
            self.swap_by = None;
            for s in (0..4).filter(|&s| self.swapping[s]).collect::<Vec<_>>() {
                tracing::info!("duel {}: seat {s} never finished Card Swap; moved on to the janken", self.duel_id);
                self.swapped(s);
            }
        } else if late(self.janken_by) {
            self.janken_by = None;
            // Who was late in this round: a draw starts another, with its own time.
            let late = [0, 1].map(|t| self.hands[t].is_none());
            for t in (0..2).filter(|&t| late[t]) {
                let hand = self.any_hand();
                tracing::info!("duel {}: team {t} picked no janken hand in time; picked {hand}", self.duel_id);
                self.throw(t, hand);
            }
        } else if late(self.order_by) && let Some(t) = self.picker {
            tracing::info!("duel {}: team {t} chose no turn order in time; it goes first", self.duel_id);
            self.order(t, FIRST);
        } else {
            return false;
        }
        for by in [&mut self.janken_by, &mut self.order_by] {
            if by.is_some() { *by = Some(now + JANKEN_TIME + DECIDE_GRACE) }
        }
        true
    }

    /// A line in a seat's person's chat window.
    pub(super) fn tell(&self, seat: usize, line: &yo3_proto::Message) {
        let Some(id) = self.plan.seats[seat].player().filter(|_| self.here(seat)) else { return };
        if let Some((_, outbox)) = self.hub.locked().front_of(id) { let _ = outbox.send(line.clone()); }
    }
}
