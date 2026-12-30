//! The engine's messages as the client's commands: draws, moves, summons, chains, battles, counters, reveals.
use super::*;

/// The most Deck cards a reveal turns over one at a time (Ancient Telescope's five); more is a whole Deck (#94).
const MAX_DECK_REVEAL: usize = 5;


/// How many times a random pick's outline runs along the hand before it stops (`roulette`).
const ROULETTE_ROUNDS: u32 = 2;
/// `bytes` for the connection DLL in commands `id` {head | part << 8, 12 bytes}, the last one's filled with zeros.
fn in_parts(id: u32, head: u32, bytes: &[u8]) -> Vec<Message> {
    bytes.chunks(12).zip(0..).map(|(chunk, part)| {
        let word = |at: usize| u32::from_le_bytes(std::array::from_fn(|i| chunk.get(at + i).copied().unwrap_or(0)));
        command(id, [head | part << 8, word(0), word(4), word(8)])
    }).collect()
}

impl Translator {
    /// The client commands for the engine's events (prompts excluded).
    pub fn events(&mut self, messages: &[Json]) -> Vec<Message> {
        let staged = self.staged.take();
        let mut out = self.unstage_n(staged);
        out.append(&mut self.ahead);
        for (i, m) in messages.iter().enumerate() {
            if m["type"] == crate::ocg::msg::TAG_SWAP {
                out.extend(self.tag_swap(m));
                continue;
            }
            let event = match Event::lenient(m) {
                Ok(Some(event)) => event,
                Ok(None) => {
                    self.unshown(m);
                    continue;
                }
                Err(e) => {
                    tracing::warn!("engine message doesn't fit its struct: {e}");
                    continue;
                }
            };
            match event {
                Event::Field(f) => out.extend(self.field(&f)),
                Event::Draw(d) => {
                    let p = self.side(d.player);
                    if std::mem::take(&mut self.destiny[p as usize]) {
                        let cid = d.drawn.first().and_then(|c| c.cid).unwrap_or(0) as u16;
                        let row = self.sides[p as usize].zones.get(&zone::DECK)
                            .and_then(|deck| deck.iter().find(|c| self.cards.get(&c.row).is_some_and(|s| s.cid == cid))).map_or(0, |c| c.row);
                        let row = self.shown_row(&Place { player: p, zone: zone::DECK, index: 0, face_up: false, defense: false }, row);
                        out.push(command(super::DESTINY, [p, row, 0, 0]));
                    }
                    for drawn in &d.drawn {
                        out.extend(self.draw(p, drawn.cid.unwrap_or(0) as u16));
                    }
                }
                Event::NewTurn(t) => {
                    self.seen_hand.clear();
                    // The turn's end speaks for the player whose turn it was.
                    if self.turns > 0 {
                        out.push(command(cmd::SPEAK_TURN_END, [self.turn_player, 0, 0, 0]));
                    }
                    self.turn_player = self.side(t.player);
                    self.turns += 1;
                    self.foe_full_at_turn = (0..2).any(|team| self.side(team as u64) != CLIENT && self.lp[team] >= self.start_lp[team]);
                    // The client starts on turn 1; 6 would count it again.
                    if self.turns > 1 {
                        out.push(command(cmd::TURN, [self.turn_player, 0, 0, 0]));
                    }
                }
                Event::NewPhase(n) => {
                    self.summoning = None;
                    // Leaving a Battle Phase ends its battle mode even with no attack: the swords the client drew over
                    // the possible attackers (effect 0x3C) go only with BattleSelect, BattleAttack or BattleEnd.
                    let battle = (0x08..=0x80).contains(&n.phase);
                    let ended = self.end_battle();
                    if ended.is_empty() && self.battle_phase && !battle {
                        out.push(Cmd::BattleEnd.message());
                    }
                    out.extend(ended);
                    self.battle_phase = battle;
                    if let Some(phase) = client_phase(n.phase) {
                        out.push(command(cmd::PHASE, [self.turn_player, phase, 0, 0]));
                        // The turn player's draw line, as the Draw Phase starts.
                        if phase == 0 {
                            out.push(command(cmd::SPEAK_DRAW, [self.turn_player, 1, 0, 0]));
                        }
                    }
                }
                Event::Move(mv) => {
                    self.summon_window = false;
                    out.extend(self.summon_before_move(&mv, &messages[i..]));
                    out.extend(self.move_card(&mv));
                }
                Event::FieldDisabled(f) => out.extend(self.disabled_zones(&f)),
                Event::Hint(h) if h.hint_type == hint::EVENT && self.side(h.player) == CLIENT => {
                    self.window = Some(h.hint);
                }
                Event::Hint(h) if h.hint_type == hint::SELECTMSG && self.side(h.player) == CLIENT => {
                    self.hint = h.hint;
                    self.hint_note = h.hint_text.filter(|t| !t.is_empty()).map(|t| (self.hint, t));
                }
                Event::Hint(h) if h.hint_type == hint::DESTINY => {
                    let p = self.side(h.player);
                    self.destiny[p as usize] = true;
                }
                Event::Hint(_) => {}
                // Also a Set Spell/Trap turning face-up as it is activated.
                Event::PosChange(c) => out.extend(self.turn(&c.loc, c.loc.position.unwrap_or(0))),
                // A Flip Summon as Konami's logs show it: the summon line with kind 4 before the flip, RunSummon with 1
                // after it (DuelScene reads only its place and uid: the summon effect at the card).
                Event::FlipSummoning(f) => {
                    self.summon_window = true;
                    let mut turned = self.turn(&f.loc, f.loc.position.unwrap_or(0));
                    let card = self.engine_place(&f.loc).and_then(|p| Some((p, self.sides[p.player as usize].zones.get(&p.zone)?.first()?.uid)));
                    if let Some((place, uid)) = card {
                        let flip = turned.iter().position(|c| c.get("id").and_then(Value::as_u32) == Some(cmd::FLIP_TURN)).unwrap_or(turned.len());
                        turned.insert(flip, command(cmd::SPEAK_SUMMON, [place.player, 0x8000 | uid, SUMMON_FLIP, 0]));
                        let place = Place { index: 0, face_up: true, ..place };
                        turned.push(command(cmd::RUN_SUMMON, [place.packed(), uid, 1, 0]));
                    }
                    out.extend(turned);
                }
                Event::Chaining(c) => {
                    self.summon_window = false;
                    // The swords over the possible attackers go with an attack or the Battle Phase's end; an effect's cost or
                    // resolution can take the monsters away before either. The next battle question draws them again.
                    if self.battle_phase && !self.in_battle && self.chain.is_empty() {
                        out.push(command(ATTACKERS, [0; 4]));
                    }
                    let cid = c.loc.cid.unwrap_or(0);
                    if self.side(c.loc.controller) == CLIENT {
                        match self.card_kinds.get(&(cid as u16)) {
                            Some(13) => self.stats.spells += 1,
                            Some(14) => self.stats.traps += 1,
                            _ => {}
                        }
                    }
                    // A Set Spell or Trap that activates is face up from here on (the core says nothing else about the flip).
                    if c.loc.location == loc::SZONE
                        && let Some(place) = self.engine_place(&c.loc).filter(|p| (5..=zone::FIELD_SPELL).contains(&p.zone))
                    {
                        self.positions.insert((place.player, place.zone), (true, false));
                    }
                    out.extend(self.activation(&c));
                    let link = self.chain_link(&c);
                    let param = |k: &str| link.get(k).and_then(Value::as_u32).unwrap_or(0);
                    self.chain.push((param("param1"), param("param2")));
                    out.push(link);
                    // A hand card's effect: its avatar's reveal line after the ChainSet (Konami's logs).
                    if c.loc.location == loc::HAND {
                        out.push(command(cmd::SPEAK_REVEAL, [self.side(c.loc.controller), 1, cid as u32, 0]));
                    }
                    self.chaining = Some(c);
                }
                // The link's own {player, zone, link}, as its ChainSet (Konami's logs; the client reads only the link).
                Event::ChainSolving(c) => {
                    let n = c.chain_size as u32;
                    let (player, zone) = self.chain.get((n as usize).wrapping_sub(1)).copied().unwrap_or((0, 0));
                    self.solving = self.chain.get((n as usize).wrapping_sub(1)).copied().filter(|&(p, z)| p == CLIENT && z < 5);
                    out.push(command(cmd::CHAIN_RUN, [player, zone, n, 0]));
                }
                Event::Attack(a) => {
                    out.extend(self.end_battle());
                    out.extend(self.attack(&a));
                }
                Event::Battle(b) => out.extend(self.battle(&b)),
                Event::DamageStepEnd | Event::AttackDisabled => out.extend(self.end_battle()),
                Event::Summoning(ref a) | Event::SpSummoning(ref a) => {
                    self.summon_window = true;
                    let id = if matches!(event, Event::Summoning(_)) { cmd::RUN_SUMMON } else { cmd::RUN_SP_SUMMON };
                    // The effect plays at the place's zone (0x514E5A), so the place, not only the player.
                    let card = self.engine_place(&a.loc).and_then(|p| Some((p, self.sides[p.player as usize].zones.get(&p.zone)?.first()?.uid)));
                    // The place as moves give it, with its face and position bits (Konami's logs: 0x4000 | place for a
                    // Normal Summon, 0x4000/0xC000/0x8000 for a Special Summon).
                    // A Fusion or Synchro Summon said its line as it arrived; a Tribute Summon's line has its own kind.
                    let cid = a.loc.cid.unwrap_or(0) as u16;
                    if self.side(a.loc.controller) == CLIENT {
                        self.stats.summoned.push(cid);
                        if self.cards.values().find(|c| c.cid == cid).is_some_and(|c| c.level >= crate::titles::HIGH) {
                            self.stats.high_level += 1;
                        }
                    }
                    let summoning = self.summoning.take();
                    let spoken = summoning.as_ref().is_some_and(|s| s.arrived && s.cid == cid);
                    let tribute = summoning.is_some_and(|s| s.family == Family::Tribute);
                    if let Some((place, uid)) = card {
                        // The summon line first: 0 a Normal Summon, 1 a Tribute Summon, 5 a Special Summon (Konami's).
                        let kind = match event {
                            Event::Summoning(_) if tribute => SUMMON_TRIBUTE,
                            Event::Summoning(_) => SUMMON_NORMAL,
                            _ => SUMMON_SPECIAL,
                        };
                        if !spoken {
                            out.push(command(cmd::SPEAK_SUMMON, [place.player, 0x8000 | uid, kind, 0]));
                        }
                        out.push(command(id, [Place { index: 0, ..place }.packed(), uid, 0, 0]));
                    }
                }
                Event::ConfirmCards(c) => out.extend(self.confirm(&c)),
                Event::ConfirmDecktop(c) => out.extend(self.reveal_deck_top(c.player, &c.cards)),
                Event::ReverseDeck => {
                    self.decks_reversed = !self.decks_reversed;
                    if !self.decks_reversed {
                        out.extend((0..2).flat_map(|p| self.face_down_deck_top(p)).collect::<Vec<_>>());
                    }
                }
                Event::DeckTop(d) => out.extend(self.face_up_deck_top(&d)),
                Event::ShuffleHand(h) => out.extend(self.shuffle_hand(&h)),
                Event::ShuffleDeck(d) => out.push(command(cmd::DECK_SHUFFLE, [self.side(d.player), 0, 0, 0])),
                Event::BecomeTarget(t) => {
                    out.extend(self.target_lockons(&t.cards));
                    out.extend(self.sync_relations());
                }
                // A random pick (Delinquent Duo's discard) gets the lock-on cursor where it lies, a face-down hand card
                // too, without its face or a target marker: it went to the Graveyard with nothing to show which
                // (2026-12-12, the player's call).
                Event::RandomSelected(r) => out.extend(self.roulette(&r.cards)),
                Event::RemoveCards(r) => {
                    out.extend(self.remove_cards(&r.cards));
                    out.extend(self.sync_relations());
                }
                Event::ChainSolved(c) => {
                    self.solving = None;
                    self.target_marks.retain(|&(link, ..)| link != c.chain_size as u32);
                    out.extend(self.sync_relations());
                }
                Event::Swap(w) => out.extend(self.swap(&w)),
                Event::ShuffleSetCard(sh) => out.extend(self.shuffle_set(&sh)),
                Event::SwapGraveDeck(g) => out.extend(self.swap_grave_deck(&g)),
                Event::ChainEnd => {
                    self.after_chain = true;
                    self.chaining = None;
                    self.solving = None;
                    self.chain.clear();
                    self.target_marks.clear();
                }
                Event::Win(w) => {
                    let result = match w.player {
                        TEAM_DRAW => result::DRAW,
                        p if self.side(p) == CLIENT => result::WON,
                        _ => result::LOST,
                    };
                    if result == result::WON {
                        self.stats.win_reason = Some(w.reason);
                        // The opponent's LP from their start to 0 in one turn (the engine's WIN_REASON_LP_ZERO).
                        self.stats.wiped_out = w.reason == 0x01 && self.foe_full_at_turn;
                    }
                    let reason = end_reason(w.reason);
                    out.push(command(cmd::DUEL_END, [result, reason, 0, 0]));
                    self.result = Some(result);
                }
                Event::Damage(ref c) | Event::Recover(ref c) | Event::PayLpCost(ref c) => {
                    let amount = c.amount as i32;
                    let change = if matches!(event, Event::Recover(_)) { amount } else { -amount };
                    let damage = match event {
                        Event::Recover(_) => DAMAGE_GAIN,
                        Event::PayLpCost(_) => DAMAGE_COST,
                        _ if self.in_battle => DAMAGE_BATTLE,
                        _ => DAMAGE_EFFECT,
                    };
                    // As Konami's server sent it: the change shown (param3's low byte 1: its number and sound), the
                    // damage line, then the change applied (low byte 0). One message with 0 changed the LP silently.
                    let p = self.side(c.player);
                    // ∞ LP that stays ∞: nothing is shown, as for a hit by a monster with 0 ATK: no number, sound,
                    // avatar reaction or damage line, and no change to count. (The engine leaves ∞ LP alone for a
                    // finite amount; an amount that is ∞ itself, Solemn Judgment's half of ∞, comes here.)
                    let team = (c.player & 1) as usize;
                    let (before, after) = (self.lp[team], (self.lp[team] + change as i64).max(0));
                    if before >= INFINITY_FROM && after >= INFINITY_FROM {
                        self.set_lp(team, after);
                        continue;
                    }
                    // The client counts its LP display through the whole change (about 7,500 LP a second) and the duel
                    // waits for it, while its LP stays within 0..99999: a change beyond 99,999 is sent as 99,999 (an
                    // infinite ATK's +9,999,999 froze a duel for minutes). The LP itself follows as an LPUPDATE.
                    let clamped = change.clamp(-99_999, 99_999);
                    // An ∞ amount's change shows as ±LP_BEYOND, more than any finite one: the connection DLL shows its
                    // own "-∞" or "∞" in the pop-up for it (tools/mod/duel-numbers.h).
                    let shown = if change as i64 >= INFINITY_FROM { LP_BEYOND as i32 } else if -(change as i64) >= INFINITY_FROM { -LP_BEYOND as i32 } else { clamped };
                    if super::big(change as i64) {
                        out.push(command(super::BIG_NUMBER, [p, super::BIG_CHANGE, (change as i64).unsigned_abs() as u32, 0]));
                    }
                    out.push(command(cmd::CHANGE_LP, [p, shown as u32, damage << 8 | 1, 0]));
                    out.push(command(cmd::SPEAK_DAMAGE, [p, shown as u32, damage, 0]));
                    // ∞ LP is kept as LP_BEYOND, which the connection DLL shows as "∞" (and lets the change keep: it
                    // raises the clamp to LP_BEYOND), a finite LP above 99,999 as 99,999. ∞ is no number to count
                    // through: into ∞ the counter counts up INFINITE_COUNT beside the pop-up, then is set to ∞; out of
                    // ∞ it is set INFINITE_COUNT above the new LP and counts down to it (the pop-up stays up while the
                    // counter moves). Between finite LPs above 99,999 it moves by what it shows.
                    self.set_lp(team, after);
                    if before <= LP_SHOWN_MAX && after <= LP_SHOWN_MAX {
                        // A change beyond 99,999 (an ∞ ATK's damage) counts only what the LP moves: 8000 to 0 counts 8000,
                        // not 99,999, which held the duel's end for about 35 s (live, 2026-12-06: Soul Energy Max).
                        let applied = if clamped == change { clamped as i64 } else { after - before };
                        out.push(command(cmd::CHANGE_LP, [p, applied as i32 as u32, damage << 8, 0]));
                    } else if after >= INFINITY_FROM {
                        let up = INFINITE_COUNT.min(LP_SHOWN_MAX - shown_lp(before));
                        out.push(command(cmd::CHANGE_LP, [p, up as u32, damage << 8, 0]));
                        out.push(command(cmd::SET_LP, [p, LP_BEYOND as u32, 0, 0]));
                    } else if before >= INFINITY_FROM {
                        let from = (shown_lp(after) + INFINITE_COUNT).min(LP_SHOWN_MAX);
                        out.push(command(cmd::SET_LP, [p, from as u32, 0, 0]));
                        out.push(command(cmd::CHANGE_LP, [p, (shown_lp(after) - from) as i32 as u32, damage << 8, 0]));
                    } else {
                        let moved = (shown_lp(after) - shown_lp(before)).clamp(-99_999, 99_999);
                        out.push(command(cmd::CHANGE_LP, [p, moved as i32 as u32, damage << 8, 0]));
                    }
                    out.extend(Translator::big_lp(p, before, after));
                }
                Event::AddCounter(c) => out.extend(self.counter(&c, true)),
                Event::RemoveCounter(c) => out.extend(self.counter(&c, false)),
                // The client shows and keeps LP up to 99,999 (its LP changes are clamped there, DuelCockpit 0x502EB0);
                // ∞ is sent as LP_BEYOND, a finite LP above 99,999 as 99,999.
                Event::LpUpdate(u) => {
                    let before = self.lp[(u.player & 1) as usize];
                    self.set_lp((u.player & 1) as usize, u.lp as i64);
                    out.push(command(cmd::SET_LP, [self.side(u.player), shown_lp(u.lp as i64) as u32, 0, 0]));
                    out.extend(Translator::big_lp(self.side(u.player), before, u.lp as i64));
                }
                Event::Equip(l) => self.link(&l, msg::EQUIP),
                Event::CardTarget(l) => self.link(&l, msg::CARD_TARGET),
                Event::CancelTarget(l) => self.link(&l, msg::CANCEL_TARGET),
                Event::TossCoin(t) => {
                    let p = self.side(t.player);
                    let wins = self.coin_call.take().unwrap_or(true) as u32;
                    for coins in t.results.chunks(COINS_A_TOSS) {
                        let faces = coins.iter().enumerate().fold(0, |bits, (i, &h)| bits | (h as u32) << i);
                        out.push(command(cmd::RUN_COIN, [p | (coins.len() as u32) << 6 | wins << 14, 0, faces, 0]));
                    }
                }
                Event::TossDice(t) => {
                    let p = self.side(t.player);
                    for &face in &t.results {
                        out.push(command(cmd::RUN_DICE, [p, 0, face as u32, 0]));
                    }
                }
                // Shown by its move (`move_card` plays the Set effect, 0x1E): nothing of its own.
                Event::Set(_) => {}
            }
        }
        out.extend(self.sync_relations());
        self.sync_public(&mut out);
        with_card_ids(&self.cards, &mut out);
        self.note_deck_tops(&out);
        out
    }

    /// An engine message `events` has no case for: fine when [`ENGINE_MESSAGES`] says so, else a warning, once a duel.
    pub(super) fn unshown(&mut self, m: &Json) {
        let Some(kind) = m["type"].as_u64() else { return };
        let entry = ENGINE_MESSAGES.iter().find(|(k, _, _)| *k == kind);
        if matches!(entry, Some((_, _, Handling::Shown | Handling::Asked | Handling::Ignored(_)))) || !self.unshown.insert(kind) {
            return;
        }
        let name = entry.map_or("not in ENGINE_MESSAGES", |(_, name, _)| name);
        tracing::warn!("[duel] engine message {kind} ({name}) is not shown to the player");
    }

    /// The engine messages this duel dropped without a case for them (each warned once).
    pub fn unshown_messages(&self) -> Vec<u64> {
        let mut kinds: Vec<u64> = self.unshown.iter().copied().collect();
        kinds.sort();
        kinds
    }

    /// MSG_EQUIP {card, target} (an equip's new monster: its earlier link goes), MSG_CARD_TARGET {card, target} (a
    /// lasting target) and MSG_CANCEL_TARGET (its end): the cards' links, by uid.
    pub(super) fn link(&mut self, l: &Link, kind: u64) {
        let uid = |t: &Self, loc: &Loc| {
            let place = t.engine_place(loc).filter(|p| p.zone <= zone::FIELD_SPELL)?;
            t.sides[place.player as usize].zones.get(&place.zone)?.first().map(|c| c.uid)
        };
        let (Some(card), Some(target)) = (uid(self, &l.card), uid(self, &l.target)) else { return };
        match kind {
            msg::EQUIP => {
                self.links.retain(|&(c, _, mark)| !(c == card && mark == MARK_EQUIP));
                self.links.push((card, target, MARK_EQUIP));
            }
            msg::CARD_TARGET if !self.links.contains(&(card, target, MARK_TARGET)) => self.links.push((card, target, MARK_TARGET)),
            msg::CANCEL_TARGET => self.links.retain(|&l| l != (card, target, MARK_TARGET)),
            _ => {}
        }
    }

    /// The client's relations brought in line with the links, both ways round so either card shows it: a link whose
    /// card left the field goes, one whose cards moved is re-sent at their new places. Removals, additions, then a redraw.
    pub(super) fn sync_relations(&mut self) -> Vec<Message> {
        let place_of = |t: &Self, uid: u32| {
            (0..2u32).find_map(|p| {
                (0..=zone::FIELD_SPELL).find(|z| t.sides[p as usize].zones.get(z).and_then(|c| c.first()).is_some_and(|c| c.uid == uid)).map(|z| p | z << 8)
            })
        };
        let mut wanted = vec![];
        let want = |wanted: &mut Vec<_>, (a, b, mark): (u32, u32, u32)| {
            for pair in [(a, b, mark), (b, a, mark)] {
                if !wanted.contains(&pair) {
                    wanted.push(pair);
                }
            }
        };
        // Swords of Revealing Light keeps every monster the opponent controls from attacking, with no target to follow:
        // while it lies face up, each of them is marked (rows by Konami id from the card data).
        for p in 0..2u32 {
            for z in 5..=9u32 {
                let swords = self.sides[p as usize].zones.get(&z).and_then(|c| c.first()).is_some_and(|c| {
                    self.cards.get(&c.row).is_some_and(|d| d.cid == SWORDS_OF_REVEALING_LIGHT) && self.positions.get(&(p, z)).is_some_and(|&(up, _)| up)
                });
                if !swords {
                    continue;
                }
                for m in 0..=4u32 {
                    if self.sides[1 - p as usize].zones.get(&m).is_some_and(|c| !c.is_empty()) {
                        want(&mut wanted, (p | z << 8, (1 - p) | m << 8, MARK_LOCKED));
                    }
                }
            }
        }
        // The engine's lasting effects (the field report), unless the card is Swords of Revealing Light: marked above.
        let swords_at = |t: &Self, place: u32| {
            t.sides[(place & 0xFF) as usize].zones.get(&(place >> 8)).and_then(|c| c.first()).and_then(|c| t.cards.get(&c.row)).is_some_and(|d| d.cid == SWORDS_OF_REVEALING_LIGHT)
        };
        let occupied = |t: &Self, place: u32| t.sides[(place & 0xFF) as usize].zones.get(&(place >> 8)).is_some_and(|c| !c.is_empty());
        for &(a, b, mark) in &self.lasting {
            if occupied(self, a) && occupied(self, b) && !swords_at(self, a) {
                want(&mut wanted, (a, b, mark));
            }
        }
        let mut kept = vec![];
        for &link in &self.links {
            let (Some(a), Some(b)) = (place_of(self, link.0), place_of(self, link.1)) else { continue };
            kept.push(link);
            want(&mut wanted, (a, b, link.2));
        }
        self.links = kept;
        // The targets of the chain links on the way: a marker from the activating card until the link is solved.
        let marks: Vec<_> = self.target_marks.iter().copied().filter(|&(_, a, b)| place_of(self, a).is_some() && place_of(self, b).is_some()).collect();
        for &(_, a, b) in &marks {
            want(&mut wanted, (place_of(self, a).unwrap_or(0), place_of(self, b).unwrap_or(0), MARK_TARGET));
        }
        self.target_marks = marks;
        let mut out: Vec<Message> = self
            .relations
            .iter()
            .filter(|r| !wanted.contains(r))
            .map(|&(a, b, mark)| command(cmd::RELATION, [a, b, mark, 0]))
            .collect();
        out.extend(wanted.iter().filter(|r| !self.relations.contains(r)).map(|&(a, b, mark)| command(cmd::RELATION, [a, b, mark, 1])));
        if !out.is_empty() {
            out.push(command(cmd::RELATIONS_REDRAW, [0; 4]));
        }
        self.relations = wanted;
        out
    }

    /// The cards an effect targets (MSG_BECOME_TARGET, which follows the link's MSG_CHAINING: the cost and target are
    /// chosen after it) as Konami's server showed them (its logs: 1,373 CardLockon with param3 0, one per target of an
    /// effect, then the target marker from the activating card to it, taken away once the link is solved):
    /// CardLockon {player, zone | index << 8, 0} puts the lock-on cursor on the card (0x4FF000 case 0x19; param3 2 is the
    /// card's pop-up instead). Konami sent them before ChainSet; here they follow it. The marker (a relation) follows in
    /// `sync_relations`, from the chain's last link's card, until MSG_CHAIN_SOLVED.
    pub(super) fn target_lockons(&mut self, targets: &[Loc]) -> Vec<Message> {
        self.lockons(targets, true)
    }

    /// The lock-on cursor on each card (`target_lockons`), with the target marker from the chain link's card when
    /// `marked`.
    /// MSG_RANDOM_SELECTED: a card picked at random from a hand (Delinquent Duo) is shown as the pick it is (the
    /// player's call, 2026-12-12): the hand's hover frame runs along the hand and stops on the card (the ROULETTE
    /// marker, the connection DLL's), then the card's lock-on. Lock-ons alone were too slow for it: the client plays each
    /// to its end, about half a second, before the next command. Elsewhere, or several cards, each gets its lock-on.
    fn roulette(&mut self, cards: &[Loc]) -> Vec<Message> {
        let hand = match cards {
            [card] => self.engine_place(card).filter(|p| p.zone == zone::HAND),
            _ => None,
        };
        let Some(place) = hand else { return self.lockons(cards, false) };
        let mut out = vec![command(super::ROULETTE, [place.player, place.index as u32, ROULETTE_ROUNDS, 0])];
        out.extend(self.lockons(cards, false));
        out
    }

    pub(super) fn lockons(&mut self, targets: &[Loc], marked: bool) -> Vec<Message> {
        let uid_at = |t: &Self, loc: &Loc| {
            let place = t.engine_place(loc).filter(|p| p.zone <= zone::FIELD_SPELL)?;
            t.sides[place.player as usize].zones.get(&place.zone)?.first().map(|c| c.uid)
        };
        let link = self.chaining.clone();
        let source = link.as_ref().and_then(|c| uid_at(self, &Loc { location: c.loc.location & !loc::OVERLAY, ..c.loc.clone() }));
        let mut out = vec![];
        let places: Vec<Option<Place>> = targets.iter().map(|loc| self.engine_place(loc)).collect();
        for (loc, place) in targets.iter().zip(&places) {
            let Some(place) = place.filter(|p| !matches!(p.zone, zone::DECK | zone::EXTRA)) else { continue };
            let lock_on = command(cmd::CARD_LOCKON, [place.player, place.zone | (place.index as u32) << 8, 0, 0]);
            // Only a card with an object takes the lock-on (0x4FF000 case 0x19), and in a Graveyard only the top has one:
            // GraveTop first gives the target its own face-up object on the pile, as Konami's server did, and the pile's
            // own top goes back right after. Several targets in one pile leave it as it lies (they jumped up in turn).
            let alone = places.iter().flatten().filter(|p| p.zone == zone::GRAVE && p.player == place.player).count() == 1;
            let pile = self.sides[place.player as usize].zones.get(&zone::GRAVE).filter(|_| place.zone == zone::GRAVE && alone);
            match pile.and_then(|p| Some((p.get(place.index)?.uid, p.last()?.uid))) {
                Some((card, top)) if card != top => {
                    let on_top = |uid| command(cmd::GRAVE_TOP, [place.player, zone::GRAVE, uid, 0]);
                    out.extend([on_top(card), lock_on, on_top(top)]);
                }
                _ => out.push(lock_on),
            }
            if !marked {
                continue;
            }
            if let (Some(c), Some(a), Some(b)) = (&link, source, uid_at(self, loc)) {
                self.target_marks.push((c.chain_size as u32, a, b));
            }
        }
        out
    }

    /// MSG_FIELD_DISABLED {field_mask}: per player (× 16) monster zones bits 0-4, Spell/Trap zones 8-12, set when
    /// disabled. The client's 1006 {mask}: its own side low, the opponent's high, monster zones bits 0-4 and Spell/Trap
    /// zones 5-9, set when usable; DuelFieldManager applies it on the next 0x26 (0x50AA90), DuelInvalidZone drawing a
    /// zone that became unusable (effect 0x2D) or usable again (0x2E).
    pub(super) fn disabled_zones(&mut self, f: &FieldDisabled) -> Vec<Message> {
        let mask = f.field_mask as u32;
        let usable = |p: u32| {
            let dis = mask >> (16 * p);
            (0..5).filter(|z| dis & 1 << z == 0).fold(0, |a, z| a | 1 << z) | (0..5).filter(|z| dis & 1 << (8 + z) == 0).fold(0, |a, z| a | 1 << (5 + z))
        };
        let own = (0..2).find(|&p| self.side(p as u64) == CLIENT).unwrap_or(0);
        vec![command(cmd::ZONES_USABLE, [usable(own) | usable(1 - own) << 16, 0, 0, 0]), command(cmd::RELATIONS_REDRAW, [0; 4])]
    }

    /// Tag duels: who the two sides are, and the cards of those who wait.
    pub fn tag_sides(&mut self, sides: &TagSides) {
        self.partners(sides.waiting.each_ref().map(|(main, extra)| (&main[..], &extra[..])));
        self.tag_faces = sides.faces.clone().map(Some);
        self.tag_avatars = sides.avatars.clone();
        for side in 0..2 {
            self.partner_first[side] = sides.partner_starts[side];
            // Nobody to show or to swap with.
            if sides.alone[side] { (self.tag_faces[side], self.bench[side]) = (None, None); }
        }
    }

    /// Tag duels: the partners' names for a replay ([`TAG_NAME`]).
    pub fn tag_names(&self) -> Vec<Message> {
        let named = self.tag_faces.iter().enumerate().filter_map(|(side, f)| Some((side as u32, &f.as_ref()?.1)));
        named.flat_map(|(side, name)| {
            // Its end's NUL fits in the last part.
            let mut bytes = name.as_bytes()[..name.floor_char_boundary(3 * 12 - 1)].to_vec();
            bytes.resize(3 * 12, 0);
            in_parts(TAG_NAME, side, &bytes)
        }).collect()
    }

    /// Tag duels (#97 spike): each side's partner's Deck (main, extra) as CARD_Prop rows, kept off the table until their
    /// first turn. Uids follow the duel's, each side's by its parity (#99: the client reads a card's owner from it).
    fn partners(&mut self, decks: [(&[u16], &[u16]); 2]) {
        let mut next = self.sides.iter().flat_map(|s| s.zones.values()).flatten().map(|c| c.uid).max().unwrap_or(0) + 0x801;
        let in_order = self.in_order;
        for (p, (main, extra)) in decks.iter().enumerate() {
            let mut card = |row: &u16| Card { uid: next_uid(in_order, &mut next, p as u32), row: *row };
            self.bench[p] = Some((main.iter().map(&mut card).collect(), extra.iter().map(&mut card).collect()));
        }
    }

    /// Tag duels: the partners' cards off the table, (uid, row), for the duel check's model of the hidden ones.
    pub fn partner_rows(&self) -> Vec<(u32, u16)> {
        self.bench.iter().flatten().flat_map(|(deck, extra)| deck.iter().chain(extra)).map(|c| (c.uid, c.row)).collect()
    }

    /// Whether engine team `team`'s partner plays now (its prompts are the partner's, not the client's).
    pub fn partner_playing(&self, team: u64) -> bool {
        self.partner_playing_side(self.side(team) as usize)
    }

    /// The same for a client side.
    pub(super) fn partner_playing_side(&self, side: usize) -> bool {
        self.partner_turn[side] != self.partner_first[side]
    }

    /// MSG_TAG_SWAP {player, deck_size, hand, extra}: the turn player's Deck, hand and Extra Deck change places with their
    /// partner's. On the client: the hand goes back onto the Deck, the Deck becomes the partner's (its table entries
    /// and count, 1023 + DeckReset), the partner's hand is drawn, and the Extra Deck is the partner's.
    pub(super) fn tag_swap(&mut self, m: &Json) -> Vec<Message> {
        let p = self.side(m["player"].as_u64().unwrap_or(0));
        let side = p as usize;
        let Some((mut pool, mut extra_in)) = self.bench[side].take() else { return vec![] };
        let cid_of = |cards: &HashMap<u16, CardStats>, c: &Card| cards.get(&c.row).map(|s| s.cid).unwrap_or(0);
        // The leaving hand, Deck and Extra Deck slide off the screen first (the DLL holds what follows until they have).
        // With a person as the partner, the DLL also opens or closes this side's hand to the player.
        let open = match self.hides_partner && p == CLIENT {
            true if self.partner_playing_side(side) => 1,
            true => 2,
            false => 0,
        };
        let mut out = vec![command(TAG_SLIDE, [p, 0, open, 0])];
        // The hand back onto the Deck, last card first.
        while let Some(&card) = self.sides[side].zone(zone::HAND).last() {
            let i = self.sides[side].zone(zone::HAND).len() - 1;
            let cid = cid_of(&self.cards, &card);
            let from = Place { player: p, zone: zone::HAND, index: i, face_up: false, defense: false };
            let to = Place { player: p, zone: zone::DECK, index: 0, face_up: false, defense: false };
            out.extend(self.relocate(cid, from, to));
        }
        let out_deck = std::mem::take(self.sides[side].zone(zone::DECK));
        let out_extra = std::mem::take(self.sides[side].zone(zone::EXTRA));
        // The partner's hand by its ids, taken out of their cards; the rest is their Deck.
        let mut hand = vec![];
        for c in m["hand"].as_array().into_iter().flatten() {
            let cid = c["cid"].as_u64().unwrap_or(0) as u16;
            if let Some(at) = pool.iter().position(|card| cid_of(&self.cards, card) == cid) {
                hand.push(pool.remove(at));
            }
        }
        self.partner_turn[side] = !self.partner_turn[side];
        if self.hides_partner && p == CLIENT {
            self.hidden_piles[side] = self.partner_playing_side(side);
        }
        // The Deck with the hand on top, then drawn.
        let mut deck = hand.clone();
        deck.extend(pool);
        let hidden = self.hidden_piles[side];
        for (i, c) in deck.iter().enumerate() {
            let shown = if hidden { 0 } else { c.row as u32 };
            out.push(Cmd::Card { uid: c.uid, open: false, row: shown, place: table_place(p, zone::DECK, i) }.message());
        }
        out.push(command(cmd::PILE_COUNT, [p, zone::DECK, deck.len() as u32, 0]));
        out.push(command(cmd::DECK_RESET, [p, zone::DECK, 0, 0]));
        *self.sides[side].zone(zone::DECK) = deck;
        for c in &hand {
            out.extend(self.draw(p, cid_of(&self.cards, c)));
        }
        // The Extra Deck: the partner's, in the engine's order.
        let mut ordered = vec![];
        for c in m["extra"].as_array().into_iter().flatten() {
            let cid = c["cid"].as_u64().unwrap_or(0) as u16;
            if let Some(at) = extra_in.iter().position(|card| cid_of(&self.cards, card) == cid) {
                ordered.push(extra_in.remove(at));
            }
        }
        ordered.extend(extra_in);
        for (i, c) in ordered.iter().enumerate() {
            let shown = if hidden { 0 } else { c.row as u32 };
            out.push(Cmd::Card { uid: c.uid, open: false, row: shown, place: table_place(p, zone::EXTRA, i) }.message());
        }
        out.push(command(cmd::PILE_COUNT, [p, zone::EXTRA, ordered.len() as u32, 0]));
        out.push(command(cmd::DECK_RESET, [p, zone::EXTRA, 0, 0]));
        *self.sides[side].zone(zone::EXTRA) = ordered;
        with_card_ids(&self.cards, &mut out);
        self.bench[side] = Some((out_deck, out_extra));
        out.extend(self.tag_face(side));
        // Then the partner's slide in.
        out.push(command(TAG_SLIDE, [p, 1, 0, 0]));
        out
    }

    /// The tag duel's cockpit at the start: each side's partner waiting in the strip under its portrait.
    pub fn tag_opening(&mut self) -> Vec<Message> {
        let mut out: Vec<Message> = self.tag_avatars.iter().zip(0..).flat_map(|(avatar, side)| in_parts(TAG_AVATAR, side | (avatar.len() as u32) << 16, avatar)).collect();
        out.extend((0..2).flat_map(|side| self.tag_face(side)));
        out
    }

    /// The connection DLL's 0x5F2 for a side: who plays (portrait and name bar) and who waits (the strip), with the
    /// partner's face number. Nothing for a duel that isn't a tag duel.
    fn tag_face(&mut self, side: usize) -> Vec<Message> {
        let Some((leader, partner, face)) = self.tag_faces[side].clone() else { return vec![] };
        let mut out = vec![];
        let partner_plays = self.partner_playing_side(side);
        let hidden = if partner_plays && self.hides_partner && side == CLIENT as usize { TAG_HIDDEN } else { 0 };
        let ((name, shown), waiting) = if partner_plays { ((partner, face), leader) } else { ((leader, 0), partner) };
        let active = self.text(&mut out, &name) - TEXT_IDS + 1;
        let waits = self.text(&mut out, &waiting) - TEXT_IDS + 1;
        out.push(command(TAG_FACE, [side as u32, shown | hidden, active, waits | ((face & 0xFFFF) + 1) << 16]));
        out
    }

    /// A deck card with that id moves to the end of the hand.
    pub(super) fn draw(&mut self, p: u32, cid: u16) -> Vec<Message> {
        let hand = self.sides[p as usize].zone(zone::HAND).len();
        let from = Place { player: p, zone: zone::DECK, index: 0, face_up: false, defense: false };
        let to = Place { player: p, zone: zone::HAND, index: hand, face_up: false, defense: false };
        self.relocate(cid, from, to)
    }

    /// MSG_MOVE {card, cid, from, to}: the card leaves its place for the new one.
    /// Before a MSG_MOVE (`rest[0]`, the rest of the batch after it): a Tribute, Fusion or Synchro Summon's commands
    /// (see [`Summoning`]). The first material's move marks every material of the summon that moves in this batch; each
    /// plays its effect before its own move, but a Synchro's are all tuned at the first, the Tuners first (the client's
    /// first Tuner starts its level sums again, 0x5165A0; Konami's logs always tune the Tuner first, and the Synchro
    /// animation crashed on sums that left one out). An Extra Deck monster's arrival plays RunFusion and its summon
    /// line. The engine may report a summon's materials and its arrival in different batches (a Synchro Summon asks
    /// for its position in between).
    pub(super) fn summon_before_move(&mut self, mv: &Move, rest: &[Json]) -> Vec<Message> {
        let cid = mv.cid.unwrap_or(0) as u16;
        let reason = mv.reason;
        // This batch's moves from this one on.
        let moves: Vec<Move> = rest.iter().filter_map(|x| match Event::lenient(x) { Ok(Some(Event::Move(m))) => Some(m), _ => None }).collect();
        let mut out = vec![];
        if let Some(family) = Family::of_move(mv) {
            let mut s = match self.summoning.take() {
                Some(s) if s.family == family && !s.arrived => s,
                _ => Summoning { family, count: 0, tuned: 0, arrived: false, cid: 0, played: vec![], uids: vec![] },
            };
            if let Some(at) = s.played.iter().position(|(c, _)| *c == cid) {
                // An earlier material leaving the hand renumbered it and hid this one again: told again before its effect.
                let run = s.played.remove(at).1;
                let uid = run.as_ref().and_then(|m| m.get("param3")).and_then(Value::as_u32).unwrap_or(0) & 0xFFFF;
                out.extend(self.reveal(uid));
                out.extend(run);
                self.summoning = Some(s);
                return out;
            }
            // This move's material and the others of this batch: (Konami id, place, uid, Tuner). Each move's place is
            // the engine's as it happens, after the earlier ones: three materials from the hand all leave its index 0
            // (Ultimate Ancient Gear Golem's two Golems: both were taken for the first one's card), so each is found
            // among the cards the earlier ones left.
            let mut materials: Vec<(u16, Place, u32, bool)> = vec![];
            for x in &moves {
                if Family::of_move(x) != Some(family) {
                    continue;
                }
                let cid = x.cid.unwrap_or(0) as u16;
                let Some(from) = self.engine_place(&x.from) else { continue };
                let taken: Vec<u32> = materials.iter().map(|&(_, _, uid, _)| uid).collect();
                if let Some(uid) = self.uid_left(&from, cid, &taken) {
                    // A Tuner by its type on the field (an effect's Tuner too), else by its card.
                    let tuner = self.field_types.get(&(from.player, from.zone)).map_or(self.tuners.contains(&cid), |t| t & TYPE_TUNER != 0);
                    materials.push((cid, from, uid, tuner));
                }
            }
            // A Synchro of no Tuner by type treats one of them as its Tuner (Cyber Slash Harpie Lady: "treat 1 Harpie
            // monster you control as a Tuner"): the client's tuning needs one first, so the first material is told as it.
            if family == Family::Synchro && s.tuned == 0 && !materials.iter().any(|&(.., tuner)| tuner)
                && let Some(first) = materials.first_mut()
            {
                first.3 = true;
            }
            materials.sort_by_key(|&(.., tuner)| !(family == Family::Synchro && tuner));
            // An opponent's material the client holds without its card (a Set monster tributed, a Fusion material from
            // the hand) is told first: its marks and effect draw it (#79).
            for &(_, _, uid, _) in &materials {
                out.extend(self.reveal(uid));
            }
            let marks = family.set_and_run();
            for &(_, from, uid, _) in materials.iter().filter(|_| marks.is_some()) {
                out.push(command(marks.map_or(0, |m| m.0), [from.player, from.zone, uid, 0]));
            }
            // Each material's effect (none for a Contact Fusion's), by its Konami id.
            let mut runs: Vec<(u16, Option<Message>)> = vec![];
            for &(material, from, uid, tuner) in &materials {
                let variant = match family {
                    Family::Synchro if tuner => {
                        s.tuned += 1;
                        self.level_of(material) | if s.tuned == 1 { 0x100 } else { 0x200 }
                    }
                    Family::Synchro => self.level_of(material),
                    _ => 0,
                };
                runs.push((material, marks.map(|m| command(m.1, [from.player, from.zone, uid, variant]))));
            }
            s.count += materials.len() as u32;
            s.uids.extend(materials.iter().map(|&(_, _, uid, _)| uid));
            // A Synchro tunes them all now, the Tuners first. A Fusion's or a Tribute's material plays its effect right
            // before its own move, as in Konami's logs: run ahead of the first move, a Fusion's materials from the hand
            // crashed the client (0x4FC4A9, live 2026-11-15, issue #40).
            if family == Family::Synchro {
                for (_, run) in &mut runs {
                    out.extend(run.take());
                }
            }
            if let Some(at) = runs.iter().position(|(c, _)| *c == cid) {
                out.extend(runs.remove(at).1);
            }
            // The others' moves come later in this batch, with their effects if not yet played.
            s.played = runs;
            self.summoning = Some(s);
            return out;
        }
        // A tribute for a Set: the monster goes to its zone face down and no summon follows.
        let set = mv.to.location == loc::MZONE && mv.to.position.is_some_and(|p| p & 0xA != 0);
        if set && self.summoning.as_ref().is_some_and(|s| s.family == Family::Tribute) {
            self.summoning = None;
        }
        // The Extra Deck monster arrives: its animation and its line (Konami's logs: 8 for a Synchro, 6 for a Fusion).
        let arriving = reason & reason::SPSUMMON != 0 && mv.from.location == loc::EXTRA;
        let place = self.engine_place(&mv.from).and_then(|from| Some((from, self.uid_at(&from, cid)?)));
        // The monster and its materials as the animation draws them: an opponent's Extra Deck card is in the client's
        // table without its card until now, and the Fusion or Synchro animation showed only its light (#79).
        let mut shown: Vec<Message> = match place {
            Some((_, uid)) if arriving => {
                let materials = self.summoning.as_ref().map(|s| s.uids.clone()).unwrap_or_default();
                std::iter::once(uid).chain(materials).filter_map(|u| self.reveal(u)).collect()
            }
            _ => vec![],
        };
        if let Some(s) = self.summoning.as_mut().filter(|s| arriving && s.family != Family::Tribute && !s.arrived)
            && let Some((from, uid)) = place
        {
            out.append(&mut shown);
            let (kind, line) = match s.family {
                Family::Synchro => (2, SUMMON_SYNCHRO),
                Family::Contact => (1, SUMMON_EXTRA),
                _ => (0, SUMMON_EXTRA),
            };
            let at = |i: usize| s.uids.get(i).copied().unwrap_or(0);
            out.push(command(cmd::MATERIAL_LIST, [s.uids.len() as u32, at(0), at(1), at(2)]));
            for more in s.uids.get(3..).unwrap_or_default().chunks(4) {
                let at = |i: usize| more.get(i).copied().unwrap_or(0);
                out.push(command(cmd::MATERIAL_LIST_MORE, [at(0), at(1), at(2), at(3)]));
            }
            if from.player == CLIENT {
                match s.family {
                    Family::Synchro => self.stats.synchros += 1,
                    _ => self.stats.fusions += 1,
                }
            }
            out.push(command(cmd::RUN_FUSION, [from.player, uid, kind << 16 | s.count, 0]));
            out.push(command(cmd::SPEAK_SUMMON, [from.player, 0x8000 | uid, line, 0]));
            s.arrived = true;
            s.cid = cid;
        }
        out
    }

    /// The uid of the card with Konami id `cid` at `place` (in a list zone, at the place's index if it is there).
    pub(super) fn uid_at(&self, place: &Place, cid: u16) -> Option<u32> {
        let zone = self.sides[place.player as usize].zones.get(&place.zone)?;
        let id = |c: &Card| self.cards.get(&c.row).map(|s| s.cid);
        zone.get(place.index).filter(|c| id(c) == Some(cid)).or_else(|| zone.iter().find(|c| id(c) == Some(cid))).map(|c| c.uid)
    }

    /// [`uid_at`](Self::uid_at) once the cards `taken` have left: a place the engine gives after earlier moves of the
    /// same batch, which the translator hasn't followed yet.
    pub(super) fn uid_left(&self, place: &Place, cid: u16, taken: &[u32]) -> Option<u32> {
        let zone = self.sides[place.player as usize].zones.get(&place.zone)?;
        let id = |c: &Card| self.cards.get(&c.row).map(|s| s.cid);
        let left: Vec<&Card> = zone.iter().filter(|c| !taken.contains(&c.uid)).collect();
        left.get(place.index).filter(|c| id(c) == Some(cid)).or_else(|| left.iter().find(|c| id(c) == Some(cid))).map(|c| c.uid)
    }

    pub(super) fn level_of(&self, cid: u16) -> u32 {
        self.cards.values().find(|c| c.cid == cid).map_or(0, |c| c.level)
    }

    pub(super) fn move_card(&mut self, mv: &Move) -> Vec<Message> {
        let cid = mv.cid.unwrap_or(0) as u16;
        if mv.to.is_material() && !mv.from.is_material() {
            return self.attach(mv, cid);
        }
        if mv.from.is_material() {
            return self.engine_place(&mv.to).map(|to| self.detach(cid, to)).unwrap_or_default();
        }
        if mv.from.location == 0 {
            // A card out of limbo (see `limbo`): the move from the place it left, as the mirror still holds it there.
            if let Some(at) = self.limbo.iter().position(|(c, _, _)| *c == cid && cid != 0)
                && let Some(to) = self.engine_place(&mv.to)
            {
                let (_, from, uid) = self.limbo.remove(at);
                // The cards that left before this one, and those that arrived in its pile, moved it: it is found by the
                // mirror's own card, not by the index it left (the swap of two Graveyards holding copies of one card).
                let from = match self.sides[from.player as usize].zone(from.zone).iter().position(|c| c.uid == uid) {
                    Some(index) => Place { index, ..from },
                    None => from,
                };
                let kind = move_kind(mv.reason, from, to);
                let moved = self.relocate_as(cid, from, to, kind);
                return if moved.is_empty() { moved } else { self.presented(moved, cid, from, to, kind) };
            }
            // A card the duel never had, made by a debug duel's command (#104): not a token, so not shown as one.
            if self.creating && cid != 0 {
                return self.engine_place(&mv.to).map(|to| self.created(cid, to)).unwrap_or_default();
            }
            return self.engine_place(&mv.to).map(|to| self.token(mv, to)).unwrap_or_default();
        }
        if let Some(from) = self.engine_place(&mv.from).filter(|f| f.zone <= zone::FIELD_SPELL)
            && let Some(card) = self.sides[from.player as usize].zones.get(&from.zone).and_then(|z| z.first()).copied()
            && self.tokens.contains(&card.uid)
            && !self.engine_place(&mv.to).is_some_and(|to| to.zone <= zone::FIELD_SPELL)
        {
            // A token leaving the field is gone (EDOPro may send it to a pile first): it shatters off the field, a monster
            // zone or, equipped as a card (Allure Queen LV3), a Spell/Trap zone. One that changes sides (a control
            // change) or becomes an equip stays and moves like any card.
            let mut out = self.drop_counters(&from);
            self.sides[from.player as usize].zone(from.zone).clear();
            self.tokens.retain(|&t| t != card.uid);
            out.push(command(cmd::CARD_VANISH, [from.player, from.zone, 0, 0]));
            return out;
        }
        if let (Some(from), Some(to)) = (self.engine_place(&mv.from), self.engine_place(&mv.to))
            && from.zone == zone::HAND && from == to
        {
            // A card that goes back where it was: a Field Spell Set over one a replacement keeps (Stardust Spark Dragon
            // (Manga)) has no Field Zone and the core puts it back at its place in the hand. The client's move would send
            // it to the end of the hand; nothing changed, so nothing is shown.
            return vec![];
        }
        match (self.engine_place(&mv.from), self.engine_place(&mv.to)) {
            (Some(from), Some(to)) => {
                let reason = mv.reason;
                // MoveToField silently clears counters when a card switches between monster and Spell/Trap slots
                // (Vijam with a Maiden Counter), as when a card leaves the field or Bounce Spell moves a Spell across.
                // A monster that just changes control keeps its counters (RESET_CONTROL clears none).
                let crossed = from.player != to.player && (5..=zone::FIELD_SPELL).contains(&from.zone);
                let changed_kind = matches!((mv.from.location, mv.to.location), (loc::MZONE, loc::SZONE) | (loc::SZONE, loc::MZONE));
                let dropped = if to.zone > zone::FIELD_SPELL || crossed || changed_kind { self.drop_counters(&from) } else { vec![] };
                let kind = move_kind(reason, from, to);
                let lost = self.sides[from.player as usize].zones.get(&from.zone)
                    .and_then(|z| z.get(from.index).or_else(|| z.first())).map(|c| c.uid);
                let mut moved = self.relocate_as(cid, from, to, kind);
                if !moved.is_empty() {
                    moved = self.presented(moved, cid, from, to, kind);
                }
                if to.zone == zone::HAND && let Some(at) = self.revealing.iter().position(|&c| c == cid) {
                    self.revealing.remove(at);
                    let index = self.sides[to.player as usize].zone(zone::HAND).len().saturating_sub(1).min(to.index);
                    moved.extend(self.show_hand(to.player, index));
                }
                // Only an actual destruction move confirms the card died. MSG_BATTLE precedes limited battle
                // protection (Fortress Warrior, Shield Wing), so its tentative destroy flag cannot hide the card.
                if moved.is_empty() || reason & reason::DESTROY == 0 || from.zone > zone::HAND {
                    return dropped.into_iter().chain(moved).collect();
                }
                // As Konami's server: CardLose (the card's cut-in, and the surprise for an ace or trump card) first.
                let lose = lost.map(|uid| command(cmd::CARD_LOSE, [from.player, from.zone, uid, 0]));
                let vanish = command(cmd::CARD_VANISH, [from.player, from.zone | (from.index as u32) << 8, 0, 0]);
                dropped.into_iter().chain(lose).chain(std::iter::once(vanish)).chain(moved).collect()
            }
            // A card the core sets down in no place (location 0) waits there for its next move; the client sees nothing yet.
            (Some(from), None) if mv.to.location == 0 && cid != 0 && from.zone > zone::FIELD_SPELL => {
                let source = self.sides[from.player as usize].zone(from.zone);
                let uid = source.get(from.index).filter(|c| self.cards.get(&c.row).map(|s| s.cid) == Some(cid))
                    .or_else(|| source.iter().find(|c| self.cards.get(&c.row).map(|s| s.cid) == Some(cid))).map_or(0, |c| c.uid);
                self.limbo.push((cid, from, uid));
                vec![]
            }
            // Tokens and Xyz materials have no client place yet.
            _ => vec![],
        }
    }

    /// MSG_SHUFFLE_HAND {player, cards, cids}: the engine's hand in its new order (after a card in it was shown). The
    /// mirror takes that order and the client follows: each card's table entry at its new index, then HandShuffle. A
    /// list that doesn't match the mirror's hand (another count, an id it doesn't hold) is left alone: moves still find
    /// their card by id.
    pub(super) fn shuffle_hand(&mut self, h: &Shuffle) -> Vec<Message> {
        let p = self.side(h.player);
        let cids: Vec<u16> = h.cids.iter().map(|&c| c as u16).collect();
        // A hand the player just looked at (Confiscation: MSG_CONFIRM_CARDS, then ShuffleHand) is shuffled on screen
        // even when the engine kept its order, and its places are no longer known to the player.
        let seen = &mut self.seen_hand;
        let looked = self.sides[p as usize].zone(zone::HAND).iter().fold(false, |any, c| {
            let had = seen.contains(&c.uid);
            seen.retain(|&u| u != c.uid);
            any | had
        });
        let cards = &self.cards;
        let hand = self.sides[p as usize].zone(zone::HAND);
        if cids.len() != hand.len() {
            tracing::warn!("a hand shuffle of {} cards for a hand of {}", cids.len(), hand.len());
            return vec![];
        }
        let mut left = hand.clone();
        let mut order = Vec::with_capacity(left.len());
        for cid in &cids {
            let Some(at) = left.iter().position(|c| cards.get(&c.row).map(|s| s.cid) == Some(*cid)) else {
                tracing::warn!("a hand shuffle names card {cid}, which the hand doesn't hold");
                return vec![];
            };
            order.push(left.remove(at));
        }
        if !looked && order.iter().map(|c| c.uid).eq(hand.iter().map(|c| c.uid)) {
            return vec![];
        }
        *hand = order.clone();
        tracing::debug!("hand shuffle: player {p}, {} cards", order.len());
        let mut out: Vec<Message> = order
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let row = self.shown_row(&Place { player: p, zone: zone::HAND, index: i, face_up: false, defense: false }, c.row);
                Cmd::Card { uid: c.uid, open: false, row, place: table_place(p, zone::HAND, i) }.message()
            })
            .collect();
        out.push(command(cmd::HAND_SHUFFLE, [p, 0, 0, 0]));
        out
    }

    /// A field card becomes an Xyz material: the client has no place under a monster, so the card leaves the field with
    /// CardVanish (0x1F: marked off the field and hidden, 0x4FC520; the slot keeps the object until another card lands
    /// there) and the mirror keeps it among the materials. **Shape**: the shatter effect plays for it. From elsewhere (a
    /// hand or pile) it isn't followed (logged).
    pub(super) fn attach(&mut self, mv: &Move, cid: u16) -> Vec<Message> {
        let Some(mut from) = self.engine_place(&mv.from) else { return vec![] };
        let mut out = vec![];
        if from.zone > zone::FIELD_SPELL {
            // A card from the hand (Cubic Karma's Vijam, overlaid straight from it) or a pile has no field slot to
            // vanish from: it first flies to an empty field slot, as `detach` does the other way, and vanishes there.
            let empty = |s: &Self, p: u32| (0..=zone::FIELD_SPELL).find(|&z| s.sides[p as usize].zones.get(&z).is_none_or(Vec::is_empty)).map(|z| (p, z));
            let Some((player, zone)) = empty(self, from.player).or_else(|| empty(self, 1 - from.player)) else {
                tracing::warn!("an Xyz material from a place the client can't take it from: {mv:?}");
                return vec![];
            };
            let via = Place { player, zone, index: 0, face_up: false, defense: false };
            out = self.relocate_as(cid, from, via, move_kind(mv.reason, from, via));
            if out.is_empty() {
                return out;
            }
            from = via;
        }
        let Some(card) = self.sides[from.player as usize].zones.get(&from.zone).and_then(|z| z.first()).copied() else { return out };
        if self.cards.get(&card.row).map(|s| s.cid) != Some(cid) && cid != 0 {
            tracing::warn!("mirror out of step: Xyz material {cid} not at {from:?}");
        }
        out.extend(self.drop_counters(&from));
        self.sides[from.player as usize].zone(from.zone).clear();
        self.positions.remove(&(from.player, from.zone));
        self.materials.push((card, from));
        out.push(command(cmd::CARD_VANISH, [from.player, from.zone, 0, 0]));
        out
    }

    /// MSG_REMOVE_CARDS: the core takes cards out of the duel (`Duel.RemoveCards`, Refracting Prism's original monster
    /// before its copies arrive). A field card leaves the client as an Xyz material does: CardVanish (0x1F) hides it and
    /// the mirror forgets it. One elsewhere (a hand or a pile) isn't followed (logged): no card the client has does that.
    pub(super) fn remove_cards(&mut self, cards: &[Loc]) -> Vec<Message> {
        let mut out = vec![];
        for loc in cards {
            let Some(from) = self.engine_place(loc) else { continue };
            if from.zone > zone::FIELD_SPELL {
                tracing::warn!("a card removed from the duel from a place the client can't take it from: {loc:?}");
                continue;
            }
            out.extend(self.drop_counters(&from));
            self.sides[from.player as usize].zone(from.zone).clear();
            self.positions.remove(&(from.player, from.zone));
            out.push(command(cmd::CARD_VANISH, [from.player, from.zone, 0, 0]));
        }
        out
    }

    /// An Xyz material leaves its monster for a place (a detach to the Graveyard, its monster leaving the field): the
    /// card goes there with a move from the field slot it left when that slot is still empty (the client clears the
    /// move's slot, 0x5000E0, and so lets go of the hidden object), else from any empty field slot (another card landed
    /// on its old one, which let go of it). **Shape**: the card flies from that slot. None empty: not followed (logged).
    pub(super) fn detach(&mut self, cid: u16, to: Place) -> Vec<Message> {
        let Some(at) = self.materials.iter().position(|(c, _)| self.cards.get(&c.row).map(|s| s.cid) == Some(cid) || cid == 0) else { return vec![] };
        let empty_at = |s: &Self, p: u32, z: u32| s.sides[p as usize].zones.get(&z).is_none_or(Vec::is_empty);
        let left = self.materials[at].1;
        let empty = |s: &Self, p: u32| (0..=zone::FIELD_SPELL).find(|&z| empty_at(s, p, z)).map(|z| (p, z));
        let slot = if empty_at(self, left.player, left.zone) { Some((left.player, left.zone)) } else { empty(self, to.player).or_else(|| empty(self, 1 - to.player)) };
        let Some((player, zone)) = slot else {
            tracing::warn!("an Xyz material leaves with no empty field slot to move it from");
            return vec![];
        };
        let (card, _) = self.materials.remove(at);
        self.sides[player as usize].zone(zone).push(card);
        let via = Place { player, zone, index: 0, face_up: false, defense: false };
        self.relocate(cid, via, to)
    }

    /// MSG_SWAP_GRAVE_DECK {player, grave, extra}: a player's Graveyard and Deck trade their cards (Exchange of the Spirit),
    /// Extra Deck monsters going back to the Extra Deck. The sidecar gives the Graveyard and Extra Deck as they are after
    /// it. Each old Graveyard card moves out, from the top: to the Extra Deck while the engine's holds more of its id than
    /// the mirror's, else to the Deck; then each new Graveyard card moves in from the Deck, in the engine's order.
    pub(super) fn swap_grave_deck(&mut self, g: &SwapGraveDeck) -> Vec<Message> {
        let p = self.side(g.player);
        let cids = |cards: &[Coded]| -> Vec<u16> { cards.iter().map(|c| c.cid.unwrap_or(0) as u16).collect() };
        let (grave, extra) = (cids(&g.grave), cids(&g.extra));
        let cid_of = |s: &Self, c: &Card| s.cards.get(&c.row).map_or(0, |s| s.cid);
        let at = |zone: u32, index: usize| Place { player: p, zone, index, face_up: true, defense: false };
        let mut out = vec![];
        while let Some(card) = self.sides[p as usize].zones.get(&zone::GRAVE).and_then(|z| z.last()).copied() {
            let cid = cid_of(self, &card);
            let index = self.sides[p as usize].zone(zone::GRAVE).len() - 1;
            let in_extra = self.sides[p as usize].zones.get(&zone::EXTRA).map_or(0, |z| z.iter().filter(|c| cid_of(self, c) == cid).count());
            let to = if extra.iter().filter(|&&c| c == cid).count() > in_extra {
                Place { face_up: false, ..at(zone::EXTRA, self.sides[p as usize].zone(zone::EXTRA).len()) }
            } else {
                Place { face_up: false, ..at(zone::DECK, 0) }
            };
            out.extend(self.relocate(cid, at(zone::GRAVE, index), to));
        }
        for (i, cid) in grave.into_iter().enumerate() {
            out.extend(self.relocate(cid, Place { face_up: false, ..at(zone::DECK, 0) }, at(zone::GRAVE, i)));
        }
        out
    }

    /// MSG_SWAP {card1, card2}: two field cards trade places (Creature Swap: two monsters change sides), each keeping its
    /// own position. Which mirror card is the engine's card1 is told by its id; then [`trade`](Self::trade).
    pub(super) fn swap(&mut self, w: &Swap) -> Vec<Message> {
        let (Some(p1), Some(p2)) = (self.engine_place(&w.card1), self.engine_place(&w.card2)) else { return vec![] };
        if p1.zone > zone::FIELD_SPELL || p2.zone > zone::FIELD_SPELL {
            return vec![];
        }
        let cid1 = w.card1.cid.unwrap_or(0) as u16;
        let holds = |p: &Place| self.sides[p.player as usize].zones.get(&p.zone).and_then(|z| z.first()).and_then(|c| self.cards.get(&c.row)).map(|s| s.cid);
        // The message may name the places before or after the swap: card1 goes to whichever place doesn't hold it now.
        let (card1_at, card2_at) = if holds(&p2) == Some(cid1) && holds(&p1) != Some(cid1) { (p2, p1) } else { (p1, p2) };
        let (card1_to, card2_to) = (Place { face_up: p1.face_up, defense: p1.defense, ..card2_at }, Place { face_up: p2.face_up, defense: p2.defense, ..card1_at });
        self.trade(card1_to, card2_to)
    }

    /// MSG_SHUFFLE_SET_CARD {location, places: [{controller, location, sequence, position, cid}]}: Set cards shuffled
    /// among their zones (Magical Hats). The sidecar lists each shuffled zone and the card it holds after the shuffle (the
    /// core's own lists give only the old places, see `fix_shuffles` in crates/yo3-engine's session.rs); each of the mirror's cards in those
    /// zones is matched by id to its new zone (identical cards are interchangeable) and traded into place.
    pub(super) fn shuffle_set(&mut self, sh: &ShuffleSet) -> Vec<Message> {
        let places: Vec<(Place, u16)> = sh
            .places
            .iter()
            .filter_map(|p| Some((self.engine_place(p)?, p.cid.unwrap_or(0) as u16)))
            .filter(|(p, _)| p.zone <= zone::FIELD_SPELL)
            .collect();
        let mut left: Vec<(u32, u16)> = places
            .iter()
            .filter_map(|(p, _)| self.sides[p.player as usize].zones.get(&p.zone).and_then(|z| z.first()))
            .map(|c| (c.uid, self.cards.get(&c.row).map_or(0, |s| s.cid)))
            .collect();
        let mut moves = vec![];
        for (to, cid) in &places {
            if let Some(i) = left.iter().position(|(_, c)| c == cid) {
                moves.push((left.remove(i).0, *to));
            }
        }
        if !left.is_empty() {
            tracing::warn!("a Set card shuffle the mirror can't follow: {sh:?}");
        }
        let mut out = vec![];
        for (uid, to) in moves {
            let at = self.sides.iter().enumerate().find_map(|(p, side)| {
                side.zones.iter().find(|(z, cards)| **z <= zone::FIELD_SPELL && cards.first().is_some_and(|c| c.uid == uid)).map(|(z, _)| (p as u32, *z))
            });
            let Some((player, zone)) = at.filter(|&(p, z)| (p, z) != (to.player, to.zone)) else { continue };
            // The card already in the new zone takes this card's old zone as it is shown now.
            let (face_up, defense) = self.positions.get(&(to.player, to.zone)).copied().unwrap_or((to.face_up, to.defense));
            out.extend(self.trade(to, Place { player, zone, index: 0, face_up, defense }));
        }
        out
    }

    /// The cards at field places `a` and `b` trade places: the one at `b` lands at `a` with `a`'s face and position, the
    /// one at `a` at `b` with `b`'s. CardSwap (0x1B) when both are there, a move (0x1A) when one place is empty; then each
    /// card's table entry and, for a monster zone, its record.
    pub(super) fn trade(&mut self, a: Place, b: Place) -> Vec<Message> {
        let at = |s: &Self, p: &Place| s.sides[p.player as usize].zones.get(&p.zone).and_then(|z| z.first()).copied();
        let (card_a, card_b) = (at(self, &a), at(self, &b));
        let (record_a, record_b) = (self.records.get(&(a.player, a.zone)).copied(), self.records.get(&(b.player, b.zone)).copied());
        let mut out = match (card_a, card_b) {
            (Some(_), Some(_)) => vec![command(cmd::CARD_SWAP, [0, a.packed(), b.packed(), 0])],
            (Some(c), None) => vec![Cmd::Move { uid: c.uid, kind: 0, from: Place { face_up: false, defense: false, ..a }, to: b }.message()],
            (None, Some(c)) => vec![Cmd::Move { uid: c.uid, kind: 0, from: Place { face_up: false, defense: false, ..b }, to: a }.message()],
            (None, None) => return vec![],
        };
        for (place, card, record) in [(a, card_b, record_b), (b, card_a, record_a)] {
            let zone = self.sides[place.player as usize].zone(place.zone);
            zone.clear();
            zone.extend(card);
            match card {
                Some(c) => {
                    self.positions.insert((place.player, place.zone), (place.face_up, place.defense));
                    let row = self.shown_row(&place, c.row);
                    out.push(Cmd::Card { uid: c.uid, open: open(place.zone), row, place: table_place(place.player, place.zone, 0) }.message());
                    if place.zone < 5 && row != 0 && place.face_up {
                        out.extend(match record {
                            Some(values) => self.record(place.player, place.zone, c.row, values),
                            None => self.monster_record(place.player, place.zone, c.row),
                        });
                    }
                }
                None => {
                    self.positions.remove(&(place.player, place.zone));
                }
            }
        }
        out
    }

    /// MSG_CONFIRM_CARDS {player, cards}: the cards are shown to `player`. The client sees one it is shown to, and its
    /// own as the other side sees them; a hand card shows its face at once, a card from elsewhere (the Deck, a search)
    /// when it reaches the hand.
    pub(super) fn confirm(&mut self, c: &Confirm) -> Vec<Message> {
        let viewer = self.side(c.player);
        let mut out = vec![];
        // A Deck's top cards shown to the client (Ancient Telescope): turned over on the pile, as MSG_CONFIRM_DECKTOP.
        let deck_cards: Vec<Loc> = c.cards.iter().filter(|c| c.location == loc::DECK).cloned().collect();
        // A whole Deck shown (Nobleman of Crossout shows each player the other's, #94): turned over one card at a time it
        // took minutes, so the chat window lists it, and none of its cards waits to be shown when it reaches the hand.
        if deck_cards.len() > MAX_DECK_REVEAL && deck_cards.len() == c.cards.len() {
            let owner = self.side(deck_cards[0].controller);
            if viewer == CLIENT && owner != CLIENT {
                let line = self.deck_line(&deck_cards);
                self.note(line);
            }
            return out;
        }
        if viewer == CLIENT && !deck_cards.is_empty() && deck_cards.len() == c.cards.len() {
            let owner = deck_cards[0].controller;
            let size = self.sides[self.side(owner) as usize].zones.get(&zone::DECK).map_or(0, Vec::len) as u64;
            let top = deck_cards.iter().all(|c| c.controller == owner && c.sequence + deck_cards.len() as u64 >= size);
            if top {
                return self.reveal_deck_top(owner, &deck_cards);
            }
        }
        for card in &c.cards {
            let owner = self.side(card.controller);
            if viewer != CLIENT && owner != CLIENT {
                continue;
            }
            let cid = card.cid.unwrap_or(0) as u16;
            match card.location {
                loc::HAND => {
                    if viewer == CLIENT && owner != CLIENT
                        && let Some(c) = self.sides[owner as usize].zones.get(&zone::HAND).and_then(|h| h.get(card.sequence as usize))
                    {
                        self.seen_hand.push(c.uid);
                    }
                    out.extend(self.show_hand(owner, card.sequence as usize))
                }
                loc::MZONE | loc::SZONE => {
                    if viewer == CLIENT && owner != CLIENT {
                        out.extend(self.reveal_field(card));
                    }
                }
                _ if !self.revealing.contains(&cid) => self.revealing.push(cid),
                _ => {}
            }
        }
        out
    }

    /// "Your opponent's Deck (N cards): 3 Giant Orc, 2 ...", the names in the Deck's order of first appearance.
    pub(super) fn deck_line(&self, cards: &[Loc]) -> String {
        let mut counts: Vec<(u16, usize)> = vec![];
        for card in cards {
            let cid = card.cid.unwrap_or(0) as u16;
            match counts.iter_mut().find(|(c, _)| *c == cid) {
                Some((_, n)) => *n += 1,
                None => counts.push((cid, 1)),
            }
        }
        let names: Vec<String> = counts.iter().map(|&(cid, n)| {
            let name = self.card_names.get(&cid).cloned().unwrap_or_else(|| format!("card {cid}"));
            if n > 1 { format!("{n} {name}") } else { name }
        }).collect();
        format!("Your opponent's Deck ({} cards): {}", cards.len(), names.join(", "))
    }

    /// A face-down field card the client can't see, shown to it and hidden again, as Konami's server did (Stern Mystic in
    /// its logs): the table entry with the row, CardCheat (0x1D: the card object reloads its face from the row,
    /// 0x4FF000), the flip face up (0x1C), the card's popup (CardLockon 0x19 {player, zone, 2}), then the entry without a
    /// row, CardCheat and the flip back.
    pub(super) fn reveal_field(&mut self, loc: &Loc) -> Vec<Message> {
        let Some(place) = self.engine_place(loc).filter(|p| p.zone <= zone::FIELD_SPELL) else { return vec![] };
        let Some(&(face_up, defense)) = self.positions.get(&(place.player, place.zone)) else { return vec![] };
        let Some(card) = self.sides[place.player as usize].zones.get(&place.zone).and_then(|z| z.first()).copied() else { return vec![] };
        if face_up || !self.hidden[place.player as usize] {
            return vec![];
        }
        let cid = self.cards.get(&card.row).map_or(0, |s| s.cid as u32);
        let down = Place { face_up: false, defense: place.zone < 5 && defense, ..place };
        let up = Place { face_up: true, ..down };
        let key = table_place(place.player, place.zone, 0);
        vec![
            Cmd::Card { uid: card.uid, open: false, row: card.row as u32, place: key }.message(),
            command(cmd::CARD_CHEAT, [up.packed(), cid, card.uid, 0]),
            command(cmd::FLIP_TURN, [up.packed(), 0, 0, 0]),
            command(cmd::CARD_LOCKON, [place.player, place.zone, POPUP, 0]),
            Cmd::Card { uid: card.uid, open: false, row: 0, place: key }.message(),
            command(cmd::CARD_CHEAT, [down.packed(), 0, card.uid, 0]),
            command(cmd::FLIP_TURN, [down.packed(), 0, 0, 0]),
        ]
    }

    /// Remembers the table entries sent for each Deck's index 0 (see `deck_tops`).
    pub(super) fn note_deck_tops(&mut self, out: &[Message]) {
        for m in out {
            let int = |k: &str| m.get(k).and_then(Value::as_u32).unwrap_or(0);
            if int("id") != cmd::CARD {
                continue;
            }
            for p in 0..2 {
                if int("param4") == table_place(p, zone::DECK, 0) {
                    self.deck_tops[p as usize] = Some([int("param1"), int("param2"), int("param3"), int("param4")]);
                }
            }
        }
    }

    /// MSG_CONFIRM_DECKTOP {player, cards}: the Deck's top cards shown to both players, one at a time as Konami's server
    /// showed them: the card's table entry at the Deck's index 0, DeckReset (once), CardCheat, DeckFlipTop (the pile's
    /// top turns over from index 0's row) and the card's popup (CardLockon); then the top turns back and index 0 gets
    /// its last entry again, and DeckReset redraws the pile.
    pub(super) fn reveal_deck_top(&mut self, player: u64, cards: &[Loc]) -> Vec<Message> {
        let p = self.side(player);
        let key = table_place(p, zone::DECK, 0);
        let deck = self.sides[p as usize].zones.get(&zone::DECK).cloned().unwrap_or_default();
        let mut used: Vec<u32> = vec![];
        let mut out = vec![];
        for c in cards {
            let cid = c.cid.unwrap_or(0) as u16;
            let has_cid = |d: &&Card| !used.contains(&d.uid) && self.cards.get(&d.row).map(|s| s.cid) == Some(cid);
            let Some(card) = deck.iter().find(has_cid).copied() else { continue };
            used.push(card.uid);
            let hidden = self.shown_row(&Place { player: p, zone: zone::DECK, index: 0, face_up: false, defense: false }, card.row);
            // Index 0's last entry back while its card is still in the Deck; one that has left (drawn, sent) would pull
            // its table entry off its new place, so the revealed card stays there instead, hidden.
            let in_deck = |uid: u32| deck.iter().any(|d| d.uid == uid & !OPEN);
            let back = self.deck_tops[p as usize].filter(|e| in_deck(e[0]) && e[0] & OPEN == 0).unwrap_or([card.uid, hidden, 0, key]);
            out.push(Cmd::Card { uid: card.uid, open: false, row: card.row as u32, place: key }.message());
            if used.len() == 1 {
                out.push(command(cmd::DECK_RESET, [p, zone::DECK, 0, 0]));
            }
            out.extend([
                command(cmd::CARD_CHEAT, [0x4000 | move_place(p, zone::DECK, 0), cid as u32, card.uid, 0]),
                command(cmd::DECK_FLIP_TOP, [p, zone::DECK, 0, 0]),
                command(cmd::CARD_LOCKON, [p, zone::DECK, POPUP, 0]),
                command(cmd::DECK_FLIP_TOP, [p, zone::DECK, 0, 0]),
                command(cmd::CARD, back),
                command(cmd::DECK_RESET, [p, zone::DECK, 0, 0]),
            ]);
        }
        out
    }

    /// MSG_DECK_TOP {player, count, cid, position}: a face-up card on top of a Deck (Convulsion of Nature turned the
    /// Decks over): the table entry at the Deck's index 0 with its row and the public flag, then DeckReset, so the pile
    /// shows its face (0x4FE4D0), as a Graveyard shows its top card.
    pub(super) fn face_up_deck_top(&mut self, d: &DeckTop) -> Vec<Message> {
        let p = self.side(d.player);
        let cid = d.cid.unwrap_or(0) as u16;
        // A reversed Deck's top is public though its cards keep their position (field.cpp reverse_deck only reorders);
        // otherwise only a card turned face up in the Deck (ReverseInDeck).
        let face_up = self.decks_reversed || d.position & (pos::FACEUP_ATTACK | pos::FACEUP_DEFENSE) != 0;
        if d.count != 0 || !face_up {
            return vec![];
        }
        let deck = self.sides[p as usize].zones.get(&zone::DECK);
        let Some(card) = deck.and_then(|d| d.iter().find(|c| self.cards.get(&c.row).map(|s| s.cid) == Some(cid))).copied() else {
            return vec![];
        };
        vec![Cmd::Card { uid: card.uid, open: true, row: card.row as u32, place: table_place(p, zone::DECK, 0) }.message(), command(cmd::DECK_RESET, [p, zone::DECK, 0, 0])]
    }

    /// The Decks turned back: the card last shown on top of player `p`'s Deck loses its face (and, hidden, its row).
    pub(super) fn face_down_deck_top(&mut self, p: u32) -> Vec<Message> {
        let Some([uid, row, _, place]) = self.deck_tops[p as usize].filter(|e| e[0] & OPEN != 0) else { return vec![] };
        let uid = uid & !OPEN;
        // Only while that card is still in the Deck (a drawn one has its own entry by now).
        if !self.sides[p as usize].zones.get(&zone::DECK).is_some_and(|d| d.iter().any(|c| c.uid == uid)) {
            return vec![];
        }
        let shown = self.shown_row(&Place { player: p, zone: zone::DECK, index: 0, face_up: false, defense: false }, row as u16);
        vec![Cmd::Card { uid, open: false, row: shown, place }.message(), command(cmd::DECK_RESET, [p, zone::DECK, 0, 0])]
    }

    /// A hand card shows its face: its table entry with the row (the opponent's hand has none), then HandShow.
    pub(super) fn show_hand(&self, player: u32, index: usize) -> Vec<Message> {
        let Some(card) = self.sides[player as usize].zones.get(&zone::HAND).and_then(|z| z.get(index)).copied() else { return vec![] };
        vec![
            Cmd::Card { uid: card.uid, open: false, row: card.row as u32, place: table_place(player, zone::HAND, index) }.message(),
            command(cmd::HAND_SHOW, [player, index as u32, 0, 0]),
        ]
    }

    /// A token appears on a monster zone: the client's token card of its name (in turn when it has several, as for
    /// the four Sheep Tokens), a card table entry, its record and a move onto its own slot, which makes the card
    /// object (0x1A finds none by uid, 0x5003A0). A token with no card of its name isn't shown.
    pub(super) fn token(&mut self, mv: &Move, to: Place) -> Vec<Message> {
        let reserved = self.reserved_token.take();
        let Some(rows) = self.token_card_rows(mv.cid, mv.name.as_deref()) else {
            tracing::warn!("a token the client has no card for: {:?} {:?}", mv.cid, mv.name);
            return vec![];
        };
        if to.zone > zone::FIELD_SPELL {
            return vec![];
        }
        if to.zone >= 5 {
            // A Token made straight into a Spell & Trap Zone as an equip card (Reckless Parasite's Parasite Token,
            // `Duel.Equip` on a Token never summoned): it appears there face-up like a card played there, a Token still (it
            // shatters off the field); the engine's MSG_EQUIP then draws its line to the monster.
            let (uid, row) = self.next_token_card(&rows, to.player);
            self.tokens.push(uid);
            let zone = self.sides[to.player as usize].zone(to.zone);
            zone.clear();
            zone.push(Card { uid, row });
            self.positions.insert((to.player, to.zone), (to.face_up, to.defense));
            return vec![Cmd::Card { uid, open: false, row: row as u32, place: table_place(to.player, to.zone, 0) }.message(),
                Cmd::Move { uid, kind: MOVE_PLAIN, from: to, to }.message()];
        }
        // The uid and card its position dialog showed, so the dialog's card is the one that appears.
        let (uid, row) = match reserved {
            Some((uid, row)) if rows.contains(&row) && (self.in_order || uid & 1 == to.player & 1) => (uid, row),
            _ => self.next_token_card(&rows, to.player),
        };
        // The client's token cards (the game's, Konami ids 3900-3999, and the added Tokens) shatter when they leave the
        // field. A copy token (Multiply, Cloning: a token with another card's code) is that card to the engine, which keeps
        // it in the Graveyard like any card, so it moves like one (issue #60).
        let token_card = self.token_rows.values().any(|rows| rows.contains(&row));
        if token_card || self.cards.get(&row).is_none_or(|s| s.cid == 0 || (3900..4000).contains(&s.cid)) {
            self.tokens.push(uid);
        }
        let zone = self.sides[to.player as usize].zone(to.zone);
        zone.clear();
        zone.push(Card { uid, row });
        self.positions.insert((to.player, to.zone), (to.face_up, to.defense));
        let mut out = vec![Cmd::Card { uid, open: false, row: row as u32, place: table_place(to.player, to.zone, 0) }.message()];
        out.extend(self.monster_record(to.player, to.zone, row));
        out.push(Cmd::Move { uid, kind: MOVE_SPECIAL_SUMMON, from: to, to }.message());
        out
    }

    /// A card made from nothing by a debug duel's command (#104, skills.lua `YO3Dev`): no deck held it and it is no
    /// token. It takes the first row of its Konami id, and appears at its place as a token
    /// does: its card table entry there, then a move onto that place, which makes the client's card object (0x1A finds
    /// none by uid). In the hand and the piles the cards after it renumber as after any move. Its uid is from
    /// `FIRST_CREATED_UID`, below the tokens': a card like the deck's, which the duel check compares by id.
    pub(super) fn created(&mut self, cid: u16, to: Place) -> Vec<Message> {
        let Some(row) = self.cards.iter().filter(|(_, s)| s.cid == cid).map(|(&row, _)| row).min() else {
            tracing::warn!("a created card the client has no row for: {cid}");
            return vec![];
        };
        let uid = next_uid(self.in_order, &mut self.next_created, to.player);
        if to.zone <= zone::FIELD_SPELL {
            let zone = self.sides[to.player as usize].zone(to.zone);
            zone.clear();
            zone.push(Card { uid, row });
            self.positions.insert((to.player, to.zone), (to.face_up, to.defense));
            let shown = self.shown_row(&to, row);
            let mut out = vec![Cmd::Card { uid, open: false, row: shown, place: table_place(to.player, to.zone, 0) }.message()];
            if to.zone < 5 && shown != 0 {
                out.extend(self.monster_record(to.player, to.zone, row));
            }
            let kind = if to.zone < 5 { MOVE_SPECIAL_SUMMON } else { MOVE_PLAIN };
            out.push(Cmd::Move { uid, kind, from: to, to }.message());
            return out;
        }
        let pile = self.sides[to.player as usize].zone(to.zone);
        let index = if to.zone == zone::DECK { 0 } else { to.index.min(pile.len()) };
        pile.insert(index, Card { uid, row });
        let to = Place { index, ..to };
        let shown = self.shown_row(&to, row);
        let mut out = vec![];
        let mut hand = vec![];
        if to.zone != zone::DECK {
            let shifted: Vec<(usize, Card)> = self.sides[to.player as usize].zone(to.zone).iter().copied().enumerate().skip(index + 1).collect();
            for (i, c) in shifted {
                let row = self.shown_row(&Place { index: i, ..to }, c.row);
                let entry = Cmd::Card { uid: c.uid, open: open(to.zone), row, place: table_place(to.player, to.zone, i) }.message();
                if to.zone == zone::HAND { hand.push(entry) } else { out.push(entry) }
            }
        }
        out.push(Cmd::Card { uid, open: open(to.zone), row: shown, place: table_place(to.player, to.zone, index) }.message());
        // The client takes a moving card out of its source pile by index (and counts the pile down), and the new card is in
        // none: it comes from one of the owner's empty field slots, which changes no count, and the move makes its object.
        let side = &self.sides[to.player as usize];
        let free = (0..=zone::FIELD_SPELL).find(|z| side.zones.get(z).is_none_or(|c| c.is_empty())).unwrap_or(zone::FIELD_SPELL);
        let from = Place { player: to.player, zone: free, index: 0, face_up: true, defense: false };
        out.push(Cmd::Move { uid, kind: MOVE_PLAIN, from, to }.message());
        out.extend(hand);
        out
    }

    /// The client's token cards (CARD_Prop rows) for an engine token: a token with a Konami id (Doomsday Token, 3940)
    /// is the client's card of that id; one without, by its name. None for a card that isn't a token the client has.
    pub(super) fn token_card_rows(&self, cid: Option<u64>, name: Option<&str>) -> Option<Vec<u16>> {
        let cid = cid.filter(|&c| c != 0).map(|c| c as u16);
        let by_id: Option<Vec<u16>> = cid.map(|c| {
            let mut rows: Vec<u16> = self.cards.iter().filter(|(_, s)| s.cid == c).map(|(&r, _)| r).collect();
            rows.sort_unstable();
            rows
        });
        let by_name = || name.and_then(|n| self.token_rows.get(n)).cloned();
        by_id.filter(|r| !r.is_empty()).or_else(by_name).filter(|r| !r.is_empty())
    }

    /// A new token's uid (of client-side `player`'s parity, `uid_for`) and card: the next of its cards in turn (the four
    /// Sheep Tokens' colours).
    pub(super) fn next_token_card(&mut self, rows: &[u16], player: u32) -> (u32, u16) {
        let row = rows[self.tokens_made % rows.len()];
        self.tokens_made += 1;
        (next_uid(self.in_order, &mut self.next_token, player), row)
    }

    /// Moves a card in the mirror and on the client: the card table entry (1000), then on screen (0x1A); the
    /// cards whose index shifted in a list zone get their table entry again.
    pub(super) fn relocate(&mut self, cid: u16, from: Place, to: Place) -> Vec<Message> {
        self.relocate_as(cid, from, to, MOVE_PLAIN)
    }

    /// A move's presentation around it, as Konami's server sent it: a card leaving the hand for the field is announced
    /// first (`0x48`: a Set speaks), a Set plays the Set effect after it (`0x1E`), and the Field zone's card changes the
    /// field's background (7: its Konami id face up, 0 when it leaves).
    pub(super) fn presented(&self, moved: Vec<Message>, cid: u16, from: Place, to: Place, kind: u32) -> Vec<Message> {
        let mut out = vec![];
        if from.zone == zone::HAND && to.zone <= zone::FIELD_SPELL && matches!(kind, MOVE_NORMAL_SUMMON | MOVE_ACTIVATE | MOVE_SET) {
            // The speech never reads the id; a Set card the client may not see goes without it.
            let shown = if kind == MOVE_SET && self.hidden[to.player as usize] { 0 } else { cid as u32 };
            out.push(command(cmd::SPEAK_PLAY, [from.player, shown, (kind != MOVE_SET) as u32, (to.zone >= 5) as u32]));
        }
        out.extend(moved);
        if kind == MOVE_SET && to.zone <= zone::FIELD_SPELL {
            out.push(command(cmd::CARD_SET, [to.player, to.zone, (to.zone < 5) as u32, 0]));
        }
        if to.zone == zone::FIELD_SPELL && to.face_up {
            out.push(self.field_change(cid));
        } else if from.zone == zone::FIELD_SPELL && from.face_up && to.zone != zone::FIELD_SPELL {
            // The other side's Field Spell shows again, where both stand or the newer one's activation sent this one away.
            out.push(self.face_up_field(1 - from.player).map_or(command(cmd::FIELD_CHANGE, [0; 4]), |cid| self.field_change(cid)));
        }
        out
    }

    /// A side's face-up Field Spell, by Konami id.
    fn face_up_field(&self, player: u32) -> Option<u16> {
        let (face_up, _) = self.positions.get(&(player, zone::FIELD_SPELL)).copied()?;
        let row = self.sides[player as usize].zones.get(&zone::FIELD_SPELL)?.first()?.row;
        self.cards.get(&row).filter(|_| face_up).map(|c| c.cid)
    }

    /// An activation's presentation before its ChainSet, as Konami's server sent it: the activation line (`0x47`; for a
    /// Spell/Trap step 2 then 3, as from the hand, since a Set card is face up by its MSG_CHAINING; Konami's sent 1 for
    /// a Set one, which the client only keeps as context) and the card's activation effect (`0x22`). Nothing for a card
    /// the client has no place for.
    pub(super) fn activation(&self, c: &Chaining) -> Vec<Message> {
        let at = Loc { location: c.loc.location & !loc::OVERLAY, ..c.loc.clone() };
        let Some(place) = self.engine_place(&at) else { return vec![] };
        let index = if place.zone <= zone::FIELD_SPELL { 0 } else { place.index };
        let pile = self.sides[place.player as usize].zones.get(&place.zone);
        // A card activating from the Deck (an effect used from the Deck, Theinen the Great Sphinx's) is found by its id: the
        // mirror's Deck is in the order of the opening, so the card at its index 0 is some other card, which would have been
        // named to both players as the one that activates.
        let card = if place.zone == zone::DECK {
            let cid = c.loc.cid.unwrap_or(0) as u16;
            pile.and_then(|z| z.iter().find(|d| self.cards.get(&d.row).map(|s| s.cid) == Some(cid))).copied()
        } else {
            pile.and_then(|z| z.get(index)).copied()
        };
        let Some(card) = card else { return vec![] };
        let cid = self.cards.get(&card.row).map_or(0, |c| c.cid as u32);
        // An opponent's card activating from the hand or the Deck: the line and the effect draw it (#79).
        let mut out: Vec<Message> = self.reveal(card.uid).into_iter().collect();
        if (5..=zone::FIELD_SPELL).contains(&place.zone) {
            out.push(command(cmd::SPEAK_ACTIVATE, [place.player, 0x8000 | card.uid, 2, 0]));
            out.push(command(cmd::SPEAK_ACTIVATE, [place.player, 0x8000 | card.uid, 3, 0]));
        } else {
            out.push(command(cmd::SPEAK_ACTIVATE, [place.player, 0x8000 | card.uid, 4, 0]));
        }
        let place = Place { index, face_up: true, ..place };
        out.push(command(cmd::CARD_ACTIVATE, [place.packed(), cid, card.uid, 0]));
        out
    }

    /// What the card info panel reads for a monster moving into or out of the client's hand, or into a Graveyard, which
    /// field records don't cover ([`HAND_LEVEL`], [`PILE_STATS`]). The opponent's hand isn't given levels: its cards
    /// are hidden against a player.
    pub(super) fn panel_stats(&self, card: Card, from: Place, to: Place, row: u32) -> Vec<Message> {
        let Some(s) = self.cards.get(&card.row).filter(|s| s.level > 0) else { return vec![] };
        let mut out = vec![];
        if from.zone == zone::HAND && to.zone != zone::HAND && from.player == CLIENT {
            out.push(command(cmd::HAND_LEVEL, [card.uid, NO_LEVEL, 0, 0]));
        }
        if to.zone == zone::HAND && from.zone != zone::HAND && to.player == CLIENT && row != 0 {
            out.push(command(cmd::HAND_LEVEL, [card.uid, s.level, 0, 0]));
        }
        if to.zone == zone::GRAVE && from.zone != zone::GRAVE {
            let id = s.cid as u32;
            out.extend([command(cmd::PILE_STATS, [id, id, s.attribute, s.race]), command(cmd::PILE_STATS_COMMIT, [id, s.level, 0, 0])]);
        }
        out
    }

    /// [`relocate`] with the move's kind (`move_kind`), which the client's move takes in `param1`'s high half.
    pub(super) fn relocate_as(&mut self, cid: u16, from: Place, to: Place, kind: u32) -> Vec<Message> {
        let record = (from.zone <= zone::FIELD_SPELL).then(|| self.records.get(&(from.player, from.zone)).copied()).flatten();
        let cards = &self.cards;
        let source = self.sides[from.player as usize].zone(from.zone);
        let at = if from.zone == zone::DECK || from.zone == zone::EXTRA {
            source.iter().position(|c| cards.get(&c.row).map(|s| s.cid) == Some(cid)).or(if source.is_empty() { None } else { Some(0) })
        } else if source.is_empty() {
            None
        } else {
            // The engine's sequence, unless the mirror holds another card there: a list zone that fell out of step
            // with the engine would move (and show) the wrong card, so the card with the id is taken instead.
            let at = from.index.min(source.len() - 1);
            let id_at = |i: usize| cards.get(&source[i].row).map(|s| s.cid);
            let known = cid != 0 && !self.tokens.contains(&source[at].uid);
            if known && id_at(at) != Some(cid) && let Some(found) = (0..source.len()).find(|&i| id_at(i) == Some(cid)) {
                tracing::warn!("mirror out of step: card {cid} not at {from:?}, found at {found}");
                Some(found)
            } else {
                Some(at)
            }
        };
        let Some(at) = at else { return vec![] };
        // The client takes a hand card out by the move's index (0x5000E0 → 0x5005D0), so the move names the index the
        // mirror (the client's view) found it at, not the engine's: from another index the client drops the wrong card
        // and keeps this one in its hand list, and the next renumbering of that hand crashes on it (0x516185).
        let from = if from.zone == zone::DECK || from.zone == zone::EXTRA { from } else { Place { index: at, ..from } };
        let card = source.remove(at);
        let dest = self.sides[to.player as usize].zone(to.zone);
        let index = if to.zone > zone::FIELD_SPELL { to.index.min(dest.len()) } else { 0 };
        if to.zone <= zone::FIELD_SPELL {
            dest.clear();
        }
        dest.insert(index, card);
        let to = Place { index, ..to };
        // Monsters' face and position, and Spell/Traps' face (a revealed Set card, `reveal_field`).
        if to.zone <= zone::FIELD_SPELL {
            self.positions.insert((to.player, to.zone), (to.face_up, to.defense));
        }
        let row = self.shown_row(&to, card.row);
        let mut out = self.panel_stats(card, from, to, row);
        out.push(Cmd::Card { uid: card.uid, open: open(to.zone), row, place: table_place(to.player, to.zone, index) }.message());
        if to.zone < 5 && row != 0 {
            out.extend(match record {
                Some(values) => self.record(to.player, to.zone, card.row, values),
                None => self.monster_record(to.player, to.zone, card.row),
            });
        }
        // List zones renumber: re-send the shifted cards (not the face-down deck). A pile's go before the move, whose
        // count change redraws the pile from the table's top entry (0x4FE4D0); the hand's after.
        let mut hand = vec![];
        for (p, zone, start) in [(from.player, from.zone, at), (to.player, to.zone, index + 1)] {
            if zone <= zone::FIELD_SPELL || zone == zone::DECK {
                continue;
            }
            let shifted: Vec<(usize, Card)> = self.sides[p as usize].zone(zone).iter().copied().enumerate().skip(start).collect();
            for (i, c) in shifted {
                let row = self.shown_row(&Place { player: p, zone, index: i, face_up: true, defense: false }, c.row);
                let entry = Cmd::Card { uid: c.uid, open: open(zone), row, place: table_place(p, zone, i) }.message();
                if zone == zone::HAND { hand.push(entry) } else { out.push(entry) }
            }
        }
        out.push(Cmd::Move { uid: card.uid, kind, from, to }.message());
        out.extend(hand);
        out
    }

    /// MSG_ATTACK {card, target}: the battle's start and the attack, at the target or directly.
    pub(super) fn attack(&mut self, a: &Attack) -> Vec<Message> {
        let Some(attacker) = self.engine_place(&a.card) else { return vec![] };
        let target = a.target.as_ref().and_then(|t| self.engine_place(t)).map_or(Target::Direct { player: 1 - attacker.player }, |t| Target::Monster { player: t.player, zone: t.zone });
        self.in_battle = true;
        vec![Cmd::BattleInit.message(), Cmd::BattleAttack { player: attacker.player, zone: attacker.zone, target }.message()]
    }

    /// MSG_BATTLE {card, target: {attack, defense, position, destroyed}}: per player, the battle damage they take, by
    /// ATK against ATK, or DEF when the target defends (effects that change it aren't followed), and whether their card
    /// would be destroyed. Limited protection is applied after this message, so destruction is shown only when
    /// MSG_MOVE confirms it. The client pairs the values with the cards by player (DuelBattle states 5 and 6). A direct
    /// attack's target is an empty place (location 0; ocgcore-wasm parses it like any card): no figures, since there
    /// is no target card to show them at (the LP change shows the damage).
    pub(super) fn battle(&self, b: &Battle) -> Vec<Message> {
        let (card, target) = (&b.card, &b.target);
        if target.loc.location == 0 {
            return vec![Cmd::BattleRun { damage: [0; 2], flags: 0 }.message()];
        }
        let (to_attacker, to_target) = if target.loc.position.unwrap_or(0) & (pos::FACEUP_ATTACK | pos::FACEDOWN_ATTACK) != 0 {
            let diff = card.attack as i64 - target.attack as i64;
            (-diff.min(0), diff.max(0))
        } else {
            ((target.defense as i64 - card.attack as i64).max(0), 0)
        };
        let mut damage = [0u32; 2];
        let attacker = self.side(card.loc.controller) as usize;
        damage[attacker] = to_attacker as u32;
        damage[1 - attacker] = to_target as u32;
        // A player with ∞ LP takes no finite battle damage (the engine leaves ∞ LP alone, guards.lua): no figure, as
        // against 0 ATK. Damage from an ∞ ATK takes it all and shows.
        for (team, lp) in self.lp.iter().enumerate() {
            let p = self.side(team as u64) as usize;
            if *lp >= INFINITY_FROM && (damage[p] as i64) < INFINITY_FROM {
                damage[p] = 0;
            }
        }
        vec![Cmd::BattleRun { damage, flags: 0 }.message()]
    }

    /// The end of the battle shown on the client, if one is.
    pub(super) fn end_battle(&mut self) -> Vec<Message> {
        self.attacker = None;
        if std::mem::take(&mut self.in_battle) { vec![Cmd::BattleEnd.message()] } else { vec![] }
    }

    /// A field card turns in place to `position`: 0x1C with its new face and position, after its table entry and record
    /// when it shows a row it didn't before (the opponent's face-down card turning face-up when hiding).
    /// FieldChange to a Field Spell's background: its id when the client has a field picture for it, else 0, the plain
    /// board (a card the game never had: its id drew a white field).
    fn field_change(&self, cid: u16) -> Message {
        let pictured = self.field_pictures.is_empty() || self.field_pictures.contains(&cid);
        command(cmd::FIELD_CHANGE, [if pictured { cid as u32 } else { 0 }, 0, 0, 0])
    }

    pub(super) fn turn(&mut self, loc: &Loc, position: u64) -> Vec<Message> {
        let Some(place) = self.engine_place(loc) else { return vec![] };
        if place.zone > zone::FIELD_SPELL {
            return vec![];
        }
        // A Spell/Trap has no battle position.
        let place = Place { face_up: position & 5 != 0, defense: place.zone < 5 && position & 12 != 0, ..place };
        let before = (place.zone < 5).then(|| self.positions.insert((place.player, place.zone), (place.face_up, place.defense)));
        let mut out = vec![];
        let card = self.sides[place.player as usize].zones.get(&place.zone).and_then(|z| z.first()).copied();
        let mut field_change = None;
        if place.zone >= 5 {
            // A Set Spell/Trap turning face up is activated: its avatar's reveal line first (Konami's logs: 0x46 before the
            // flip; the activation line after it stays silent, DuelCutin +0x68).
            let was_down = self.positions.insert((place.player, place.zone), (place.face_up, false)).is_some_and(|(f, _)| !f);
            // A Set Field Spell activated only turns over in its zone: the client changes the field's background on a
            // move into the Field Zone alone (live: Sogen flipped face up left the plain board), so it comes here too.
            if place.zone == zone::FIELD_SPELL && was_down && place.face_up {
                let cid = card.and_then(|c| self.cards.get(&c.row)).map_or(0, |c| c.cid);
                field_change = Some(self.field_change(cid));
            }
            if let Some(card) = card
                && was_down
                && place.face_up
            {
                let cid = self.cards.get(&card.row).map_or(0, |c| c.cid as u32);
                out.push(command(cmd::SPEAK_REVEAL, [place.player, 1, cid, 0]));
            }
        }
        // Face down, the client empties the card's counters itself (0x4FBE50); so does EDOPro.
        if let Some(card) = card
            && !place.face_up
        {
            self.counters.retain(|(uid, _), _| *uid != card.uid);
        }
        if let Some(card) = card
            && self.hidden[place.player as usize]
            && place.face_up
        {
            out.push(Cmd::Card { uid: card.uid, open: false, row: card.row as u32, place: table_place(place.player, place.zone, 0) }.message());
            if place.zone < 5 {
                out.extend(self.monster_record(place.player, place.zone, card.row));
            } else {
                // The field card takes its face from a move (a flip only turns it over), and a Spell/Trap has no
                // record to carry its id: it moves onto its own slot with its row, face up.
                let down = Place { face_up: false, ..place };
                out.push(Cmd::Move { uid: card.uid, kind: 0, from: down, to: place }.message());
                out.extend(field_change);
                return out;
            }
        }
        // A player's own monster turned in place stayed upright on that player's screen (live, the VM round: every
        // 0x1C after its summon), while a card arriving by a move is drawn in its position: it moves onto its own
        // slot in the new position first.
        if let (Some(before), Some(card)) = (before, card) {
            let (face_up, defense) = before.unwrap_or((!place.face_up, !place.defense));
            let from = Place { face_up, defense, ..place };
            out.push(Cmd::Move { uid: card.uid, kind: 0, from, to: place }.message());
        }
        out.push(command(cmd::FLIP_TURN, [place.packed(), 0, 0, 0]));
        out.extend(field_change);
        out
    }

    /// MSG_ADD_COUNTER / MSG_REMOVE_COUNTER {counter_type, controller, location, sequence, count} on a field card: the
    /// change in the client's kind, a removal no more than the client holds.
    pub(super) fn counter(&mut self, c: &Counter, add: bool) -> Vec<Message> {
        let at = Loc { controller: c.controller, location: c.location, sequence: c.sequence, ..Loc::default() };
        let Some(place) = self.engine_place(&at).filter(|p| p.zone <= zone::FIELD_SPELL) else { return vec![] };
        let Some(card) = self.sides[place.player as usize].zones.get(&place.zone).and_then(|z| z.first()).copied() else { return vec![] };
        let kind = COUNTER_KINDS.iter().find(|(e, _)| *e == c.counter_type).map_or(ANY_COUNTER, |(_, k)| *k);
        let count = c.count as u32;
        let held = self.counters.entry((card.uid, kind)).or_default();
        let change = if add { count as i32 } else { -(count.min(*held) as i32) };
        *held = held.saturating_add_signed(change);
        if change == 0 {
            return vec![];
        }
        vec![command(cmd::COUNTER, [place.player | place.zone << 8, change as u32, kind, 0])]
    }

    /// A field card about to leave its place gives up its counters on the client, which would keep them (EDOPro drops
    /// them without a message).
    pub(super) fn drop_counters(&mut self, place: &Place) -> Vec<Message> {
        if place.zone > zone::FIELD_SPELL {
            return vec![];
        }
        let Some(card) = self.sides[place.player as usize].zones.get(&place.zone).and_then(|z| z.first()).copied() else { return vec![] };
        let mut held: Vec<(u32, u32)> =
            self.counters.iter().filter(|((uid, _), n)| *uid == card.uid && **n > 0).map(|((_, kind), n)| (*kind, *n)).collect();
        held.sort_unstable();
        self.counters.retain(|(uid, _), _| *uid != card.uid);
        held.into_iter().map(|(kind, n)| command(cmd::COUNTER, [place.player | place.zone << 8, (n as i32).wrapping_neg() as u32, kind, 0])).collect()
    }

    /// The record the card info and the field label show for a monster zone (0x523F00, keyed player | zone << 8):
    /// shown id, second id, race, attribute, level, ATK, DEF, base ATK, base DEF. Data commands 0x3E9 {_, values 0,
    /// 2, 3}, 0x3EA {_, values 4, 5, 6}, 0x3EB {key, values 7, 8, 1} (which commits it; the pop 0x522A50).
    /// Stats from CARD_Prop as the monster enters; the sidecar's field report brings later changes (`field`).
    pub(super) fn monster_record(&mut self, player: u32, zone: u32, row: u16) -> Vec<Message> {
        let s = self.cards.get(&row).copied().unwrap_or_default();
        self.record(player, zone, row, [s.level, s.atk, s.def, s.atk, s.def])
    }

    /// A monster zone's record with these values (level, ATK, DEF, base ATK, base DEF); race and attribute are
    /// CARD_Prop's.
    pub(super) fn record(&mut self, player: u32, zone: u32, row: u16, values: [u32; 5]) -> Vec<Message> {
        self.kinds.remove(&(player, zone));
        self.record_with(player, zone, row, values, None)
    }

    /// [`record`] with a Type and Attribute an effect changed (the client's numbers), kept for the zone.
    pub(super) fn record_with(&mut self, player: u32, zone: u32, row: u16, values: [u32; 5], kinds: Option<(u32, u32)>) -> Vec<Message> {
        self.records.insert((player, zone), values);
        let s = self.cards.get(&row).copied().unwrap_or_default();
        let cid = s.cid as u32;
        let (race, attribute) = kinds.unwrap_or((s.race, s.attribute));
        if let Some(k) = kinds {
            self.kinds.insert((player, zone), k);
        }
        let [level, atk, def, base_atk, base_def] = values;
        vec![
            command(cmd::RECORD_BEGIN, [0, cid, race, attribute]),
            command(cmd::RECORD_MORE, [0, level, atk, def]),
            command(cmd::RECORD_COMMIT, [player | zone << 8, base_atk, base_def, cid]),
        ]
    }

    /// The sidecar's report of the monsters' stats after an engine step ({"type": "field", monsters: [{controller,
    /// sequence, position, level, attack, defense, base_attack, base_defense, race, attribute}]}): a face-up monster
    /// whose values differ from those its record last went with gets the record again, which DuelCardManager picks up
    /// after the next command (0x4FFF14) and shows on its label. A level of 0 (an Xyz monster's) keeps CARD_Prop's.
    /// A Type or Attribute other than CARD_Prop's (DNA Surgery, Zombie World) goes in the record too: the info panel
    /// reads them from it (0x453740, 0x523F00).
    pub(super) fn field(&mut self, f: &Field) -> Vec<Message> {
        // A Field Spell's, a continuous card's or a negation's hold on a monster: drawn by `sync_relations` (Swords of
        // Revealing Light has its own marker there).
        self.lasting = f
            .relations
            .iter()
            .filter_map(|r| {
                let source = match r.from.location.unwrap_or(loc::MZONE) {
                    loc::MZONE if r.from.sequence < 5 => r.from.sequence as u32,
                    loc::SZONE if r.from.sequence == 5 => zone::FIELD_SPELL,
                    loc::SZONE if r.from.sequence < 5 => 5 + r.from.sequence as u32,
                    _ => return None,
                };
                (r.to.sequence < 5).then(|| (self.side(r.from.controller) | source << 8, self.side(r.to.controller) | (r.to.sequence as u32) << 8, r.kind as u32))
            })
            .collect();
        self.public.clone_from(&f.public);
        let mut out = self.sync_turn_counts(&f.turn_counts);
        self.field_types = f.monsters.iter().filter(|s| s.sequence < 5).filter_map(|s| Some(((self.side(s.controller), s.sequence as u32), s.kind?))).collect();
        for s in &f.monsters {
            let stat = |v: Option<i64>| v.unwrap_or(0).max(0) as u32;
            if s.position.unwrap_or(0) & (pos::FACEUP_ATTACK | pos::FACEUP_DEFENSE) == 0 || s.sequence >= 5 {
                continue;
            }
            let (player, zone) = (self.side(s.controller), s.sequence as u32);
            let Some(card) = self.sides[player as usize].zones.get(&zone).and_then(|z| z.first()).copied() else { continue };
            let level = s.level.map(|l| l as u32).filter(|&l| l > 0).unwrap_or(self.cards.get(&card.row).map_or(0, |c| c.level));
            let values = [level, stat(s.attack), stat(s.defense), stat(s.base_attack), stat(s.base_defense)];
            let printed = self.cards.get(&card.row).map_or((0, 0), |c| (c.race, c.attribute));
            let race = client_number(s.race, &TYPES).unwrap_or(printed.0);
            let attribute = client_number(s.attribute, &ATTRIBUTES).unwrap_or(printed.1);
            let kinds = Some((race, attribute)).filter(|&k| k != printed);
            if self.records.get(&(player, zone)) != Some(&values) || self.kinds.get(&(player, zone)).copied() != kinds {
                out.extend(self.record_with(player, zone, card.row, values, kinds));
                if kinds.is_none() {
                    self.kinds.remove(&(player, zone));
                }
            }
        }
        out
    }

    /// Whether the client is being shown this card of the other side by an effect that keeps it revealed.
    pub(super) fn is_revealed(&self, uid: u32) -> bool {
        self.revealed.iter().any(|r| r.uid == uid)
    }

    /// The other side's cards an effect keeps revealed (the field report's `public`: The Eye of Truth, Mind Scan, #150),
    /// as they lie once `out`, this step's commands, is done. Each has its table entry with its row, so the card panel
    /// and the lists name it: a Set card stays a card back, looked at by hovering over it (the connection DLL,
    /// `tools/mod/seen-cards.h`: the game previews no face-down card of the other side). A hand card is also held
    /// face up (HandOpen 0x14), the whole hand at once when all of it is revealed (per card, live, the last of five
    /// stayed a card back). A card the effect lets go of loses its row and turns back. The step's own entries for a
    /// revealed card (its hand moved up, an attack on it) carry its row too.
    fn sync_public(&mut self, out: &mut Vec<Message>) {
        let mut now: Vec<Revealed> = vec![];
        for c in &self.public {
            let at = Loc { controller: c.controller, location: c.location, sequence: c.sequence, ..Default::default() };
            let Some(place) = self.engine_place(&at).filter(|p| p.player != CLIENT || self.hides(p.player, p.zone)) else { continue };
            let index = if place.zone == zone::HAND { place.index } else { 0 };
            let Some(card) = self.sides[place.player as usize].zones.get(&place.zone).and_then(|z| z.get(index)) else { continue };
            // Turned up since the report: the client has it.
            if place.zone != zone::HAND && self.positions.get(&(place.player, place.zone)).is_none_or(|&(face_up, _)| face_up) {
                continue;
            }
            now.push(Revealed { uid: card.uid, row: card.row, level: self.cards.get(&card.row).map_or(0, |s| s.level), player: place.player, zone: place.zone, index });
        }
        if now.is_empty() && self.revealed.is_empty() {
            return;
        }
        let mut rebuilt = [false; 2];
        for m in out.iter_mut() {
            let int = |k: &str| m.get(k).and_then(Value::as_u32).unwrap_or(0);
            match int("id") {
                cmd::HAND_SHUFFLE => rebuilt[(int("param1") & 1) as usize] = true,
                cmd::CARD if int("param2") == 0 => {
                    let uid = int("param1");
                    if let Some(r) = now.iter().find(|r| r.uid == uid)
                        && let Some((_, v)) = m.fields.iter_mut().find(|(k, _)| k == "param2")
                    {
                        *v = Value::U32(r.row as u32);
                    }
                }
                _ => {}
            }
        }
        let before = std::mem::take(&mut self.revealed);
        // Let go of, and still where the client can't see it: its row goes, and in the hand it turns back.
        for old in before.iter().filter(|old| !now.iter().any(|r| r.uid == old.uid)) {
            let side = &self.sides[old.player as usize].zones;
            let hidden = |p: u32, z: u32| z == zone::HAND || self.positions.get(&(p, z)).is_some_and(|&(face_up, _)| !face_up);
            let lies = side.iter().filter(|&(&z, _)| z == zone::HAND || z <= zone::FIELD_SPELL).find_map(|(&z, cards)| Some((z, cards.iter().position(|c| c.uid == old.uid)?)));
            let Some((z, index)) = lies.filter(|&(z, _)| hidden(old.player, z)) else { continue };
            // A translator that shows everything (a duel log's) keeps the rows.
            let shows_all = !self.hides(old.player, z);
            if !shows_all {
                out.push(Cmd::Card { uid: old.uid, open: false, row: 0, place: table_place(old.player, z, index) }.message());
            }
            if z == zone::HAND {
                out.push(command(cmd::HAND_OPEN, [old.player, 0, old.uid, 0]));
            } else if z < 5 && !shows_all {
                out.extend(self.record(old.player, z, 0, [0; 5]));
                self.records.remove(&(old.player, z));
            }
        }
        // A hand card's level in the card panel, cleared once it isn't shown in the hand.
        let in_hand = |r: &&Revealed| r.zone == zone::HAND && r.level > 0;
        let still = |old: &&Revealed| now.iter().any(|r| r.uid == old.uid && r.zone == zone::HAND);
        out.extend(before.iter().filter(in_hand).filter(|old| !still(old)).map(|r| command(cmd::HAND_LEVEL, [r.uid, NO_LEVEL, 0, 0])));
        for p in 0..2u32 {
            // New ones, or newly in the hand (a Set card returned to it), and all of a hand the client rebuilt.
            let fresh: Vec<&Revealed> = now
                .iter()
                .filter(|r| r.player == p)
                .filter(|r| r.zone == zone::HAND && rebuilt[p as usize] || !before.iter().any(|b| b.uid == r.uid && b.zone == r.zone && b.player == p))
                .collect();
            out.extend(fresh.iter().map(|r| Cmd::Card { uid: r.uid, open: false, row: r.row as u32, place: table_place(p, r.zone, r.index) }.message()));
            out.extend(fresh.iter().copied().filter(in_hand).map(|r| command(cmd::HAND_LEVEL, [r.uid, r.level, 0, 0])));
            // A Set monster's record, which the card panel reads its Level, ATK and DEF from.
            let set: Vec<(u32, u16)> = fresh.iter().filter(|r| r.zone < 5).map(|r| (r.zone, r.row)).collect();
            let opened: Vec<u32> = fresh.iter().filter(|r| r.zone == zone::HAND).map(|r| r.uid).collect();
            for (zone, row) in set {
                out.extend(self.monster_record(p, zone, row));
            }
            if opened.is_empty() {
                continue;
            }
            let hand = self.sides[p as usize].zones.get(&zone::HAND).map_or(0, Vec::len);
            if now.iter().filter(|r| r.player == p && r.zone == zone::HAND).count() == hand {
                out.push(command(cmd::HAND_OPEN, [p, 1, 0, 0]));
            } else {
                out.extend(opened.iter().map(|&uid| command(cmd::HAND_OPEN, [p, 1, uid, 0])));
            }
        }
        self.revealed = now;
    }

    /// The cards' turn counts (the field report's `turn_counts`) as Konami's server showed them (`cmd::TURN_COUNT`). On
    /// the field (Swords of Revealing Light's turns, Wave-Motion Cannon's Standby Phases) the card's label shows the
    /// count: a card whose count changed gets it, one still on the field whose count went back to 0 (activated again)
    /// loses it; a card that leaves the field or turns face down loses its icons in the client by itself (0x4FBF30,
    /// 0x4FBE50). In a Graveyard or banished (Final Countdown, Gold Sarcophagus' card) a count that moved there gets a
    /// pop-up on the card: its card table entry, then the count with zone 0x10 (DuelScene 0x514B87 shows the last
    /// entry's card). The core keeps a card's count when it leaves the field (Swords of Revealing Light leaves with its
    /// 3), so a count is popped up only for a card that was already off the field, or had none, at the last report.
    /// `turn_counts` remembers every count reported since, the cards gone out of the report's sight included.
    fn sync_turn_counts(&mut self, counts: &[TurnCount]) -> Vec<Message> {
        // uid -> (place, count, on the field, the card table entry for an off-field card).
        let mut now: HashMap<u32, (u32, u32, bool, Option<Message>)> = HashMap::new();
        for t in counts {
            let at = Loc { controller: t.controller, location: t.location, sequence: t.sequence, ..Default::default() };
            let Some(place) = self.engine_place(&at) else { continue };
            let field = place.zone <= zone::FIELD_SPELL;
            if !field && !open(place.zone) {
                continue;
            }
            let index = if field { 0 } else { place.index };
            let Some(card) = self.sides[place.player as usize].zones.get(&place.zone).and_then(|c| c.get(index)).copied() else { continue };
            let entry = (!field).then(|| {
                Cmd::Card { uid: card.uid, open: true, row: card.row as u32, place: table_place(place.player, place.zone, index) }.message()
            });
            let shown_at = if field { place.player | place.zone << 8 } else { place.player | crate::wire::OFF_FIELD << 8 };
            now.insert(card.uid, (shown_at, t.count as u32, field, entry));
        }
        let on_field = |t: &Self, uid: u32| {
            (0..2u32).find_map(|p| {
                (0..=zone::FIELD_SPELL).find(|z| t.sides[p as usize].zones.get(z).and_then(|c| c.first()).is_some_and(|c| c.uid == uid)).map(|z| p | z << 8)
            })
        };
        let mut out = vec![];
        // Counts no longer reported: a card still on the field went back to 0 (off its label); any other card went where
        // the report doesn't look (a hand, a Deck) and keeps its count in the core, so it is remembered as off the field:
        // back in a pile with the same count it gets no pop-up (Gold Sarcophagus' card discarded with its 2).
        let gone: Vec<(u32, (u32, bool))> = self.turn_counts.iter().filter(|(u, _)| !now.contains_key(u)).map(|(&u, &v)| (u, v)).collect();
        for (uid, (count, field)) in gone {
            match on_field(self, uid) {
                Some(place) if count > 0 && field => {
                    out.push(command(cmd::TURN_COUNT, [place, 0, uid, 0]));
                    self.turn_counts.insert(uid, (0, true));
                }
                Some(_) => {}
                None => { self.turn_counts.insert(uid, (count, false)); }
            }
        }
        let mut changed: Vec<_> = now.into_iter().filter(|(uid, (_, c, field, _))| self.turn_counts.get(uid) != Some(&(*c, *field))).collect();
        changed.sort_by_key(|(uid, _)| *uid);
        for (uid, (place, count, field, entry)) in changed {
            let before = self.turn_counts.insert(uid, (count, field));
            if field {
                out.push(command(cmd::TURN_COUNT, [place, count, uid, 0]));
            } else if before.is_none_or(|(was, on)| !on && was != count) {
                out.extend(entry);
                out.push(command(cmd::TURN_COUNT, [place, count, uid, 0]));
            }
        }
        out
    }

    /// The client place of an engine location {controller, location, sequence, position}.
    pub(super) fn engine_place(&self, loc: &Loc) -> Option<Place> {
        // An Xyz material: ocgcore-wasm gives its Xyz Monster's location with an `overlay_sequence` (a material attached
        // in the Extra Deck read as the Extra Deck, one detached as its monster's zone); the client has no place for it.
        if loc.is_material() {
            return None;
        }
        let player = self.side(loc.controller);
        let seq = loc.sequence as usize;
        let (zone, index) = match loc.location {
            loc::DECK => (zone::DECK, 0),
            loc::HAND => (zone::HAND, seq),
            loc::MZONE => (seq as u32, 0),
            loc::SZONE if seq == 5 => (zone::FIELD_SPELL, 0),
            loc::SZONE => (5 + seq as u32, 0),
            loc::GRAVE => (zone::GRAVE, seq),
            loc::REMOVED => (zone::REMOVED, seq),
            loc::EXTRA => (zone::EXTRA, seq),
            _ => return None,
        };
        // ocgcore positions: 1 face-up attack, 2 face-down attack, 4 face-up defense, 8 face-down defense. Only
        // field cards carry them; the client shows each list zone its own way. Only monsters lie sideways: a set
        // Spell/Trap comes face-down defense, which drew it like a set monster (live).
        // The Graveyard is face up: face down, its top card showed only its back (live).
        let position = match zone {
            zone::GRAVE => pos::FACEUP_ATTACK,
            zone::REMOVED => loc.position.unwrap_or(pos::FACEUP_ATTACK),
            zone if zone <= zone::FIELD_SPELL => loc.position.unwrap_or(0),
            _ => 0,
        };
        Some(Place { player, zone, index, face_up: position & 5 != 0, defense: zone < 5 && position & 12 != 0 })
    }

    /// ChainSet for MSG_CHAINING {controller, location, sequence, chain_size}: the link over its card's zone (an Xyz
    /// material's over its monster).
    pub(super) fn chain_link(&self, c: &Chaining) -> Message {
        let at = Loc { location: c.loc.location & !loc::OVERLAY, ..c.loc.clone() };
        let zone = self.engine_place(&at).map_or(FIELD_CENTRE, |p| p.zone);
        command(cmd::CHAIN_SET, [self.side(c.loc.controller), zone, c.chain_size as u32, 0])
    }

}
