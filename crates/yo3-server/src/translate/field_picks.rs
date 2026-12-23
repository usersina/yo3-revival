//! Cards picked by clicking them where they lie (Tributes, a Ritual Summon's Levels, an effect's cards in the hand and
//! on the field, and those an effect takes one at a time, MSG_SELECT_UNSELECT_CARD), as the original did.
//!
//! The card list doesn't say where a card is, so a Ritual's Tributes from the hand and the field were a blind pick
//! (2026-12-10). The client has what the original server used instead: Confirm (bit 11) on every candidate in the
//! command map (a hand card's left click runs its first entry, a field card's the same), DuelSummon's Tribute marks on
//! each card picked (0x2A, the white glow; Reset 0x2B clears them all and closes the banner, which Konami's logs show
//! around its choices) and, for a Ritual, its banner (dialog kind 14) counting the Levels as stars (command 1014). A click on a
//! picked card takes it back; a candidate in a pile is picked on the pile (several there: a card list of them). The
//! picks answer the engine once they make the choice. The field's right-click finishes with the picks when they are
//! enough for a choice of "up to" (or one at a time), backs out when none are picked and the engine allows it, and is
//! not offered where it does neither (a Ritual's banner): it opened the card list before (2026-12-11, the player's
//! call: the list only undid the clicks). The list stays for choices clicks can't make (a Deck card, two on one place).
use super::*;

/// The most stars the Ritual banner is asked to show: a Level of 12 is the highest a Ritual Monster has.
const MAX_STARS: u64 = 12;

impl Translator {
    /// The client's Tributes (MSG_SELECT_TRIBUTE) or Level sum (MSG_SELECT_SUM) picked by clicks, when every candidate
    /// can be clicked (in the hand, on the field or in a pile other than the Deck; two candidates never share a field
    /// place). A sum under the Tribute hint (a Ritual Summon's) gets the Ritual banner. None: the card list.
    pub(super) fn field_picks(&mut self, m: &Json, ask: &Ask, hint: u64) -> Option<Vec<Message>> {
        if self.side(ask.player()) != CLIENT {
            return None;
        }
        let cards = pick_candidates(ask)?;
        let mut seen = vec![];
        let mut on_table = false;
        for card in &cards {
            let key = self.pick_key(card)?;
            let place = self.engine_place(card)?;
            on_table |= place.zone < zone::EXTRA;
            // An effect's cards are clicked in the hand, on the field and on the Graveyard and banished piles (with the
            // Tributes' pile click, 2026-12-12); one in the Extra Deck keeps the list, which shows it face up.
            if matches!(ask, Ask::Card(_) | Ask::UnselectCard(_)) && place.zone == zone::EXTRA {
                return None;
            }
            if place.zone < zone::EXTRA && seen.contains(&key) {
                return None;
            }
            seen.push(key);
        }
        // Only piles (Monster Reborn's Graveyard): the list, the natural view of a stack, as before.
        if !on_table && matches!(ask, Ask::Card(_) | Ask::UnselectCard(_)) {
            return None;
        }
        let piles = (cards.iter().any(|c| self.engine_place(c).is_some_and(|p| p.zone == zone::GRAVE)),
            cards.iter().any(|c| self.engine_place(c).is_some_and(|p| p.zone == zone::REMOVED)));
        let banner = match ask {
            Ask::Sum(s) => hint == hintmsg::RELEASE && (1..=MAX_STARS).contains(&s.amount),
            _ => false,
        };
        self.asking = Asking::FieldPicks { hint, banner, picked: vec![], listing: None };
        self.pending = Some(m.clone());
        self.picks.clear();
        self.click_hint(match ask {
            Ask::Sum(s) if banner => format!(
                "Click the monsters to {} in your hand{} until their Levels make {} (click one again to take it back).",
                // Chaos Form banishes its Graveyard monsters rather than Tributing them.
                if piles.0 || piles.1 { "use" } else { "Tribute" },
                places_words(piles),
                if s.select_max == 0 { format!("exactly {}", s.amount) } else { format!("{} or more", s.amount) }
            ),
            Ask::Sum(_) => format!("Click the cards to pick in your hand{} (click one again to take it back).", places_words(piles)),
            Ask::Card(c) => {
                let words = hint_words(hint, self.lang).map(|w| w.replace("@0", "").replace("@2", "").replace("@3", ""));
                let count = match (c.min, c.max) {
                    (_, 1) => "Click one of the lit cards".to_string(),
                    (min, max) if min == max => format!("Click {max} of the lit cards"),
                    (_, max) => format!("Click up to {max} of the lit cards"),
                };
                let right = match (c.min < c.max, c.can_cancel) {
                    (true, true) => "; right-click to finish, or with none picked to cancel",
                    (true, false) => "; right-click to finish",
                    (false, true) => "; right-click to cancel",
                    (false, false) => "",
                };
                format!("{}{count} (click one again to take it back{right}).", words.map(|w| w + " ").unwrap_or_default())
            }
            Ask::UnselectCard(u) => {
                let words = hint_words(hint, self.lang).map(|w| w.replace("@0", "").replace("@2", "").replace("@3", ""));
                let rest = if u.can_finish || u.can_cancel { " (right-click to finish)" } else { "" };
                format!("{}Click the lit cards one at a time{rest}.", words.map(|w| w + " ").unwrap_or_default())
            }
            Ask::Tribute(c) if c.can_cancel => "Click the monsters to Tribute (click one again to take it back; right-click to cancel).".to_string(),
            _ => "Click the monsters to Tribute (click one again to take it back).".to_string(),
        });
        let mut out = vec![];
        // One card at a time: the ones already picked keep their marks (cleared ahead of each answer).
        if let Ask::UnselectCard(u) = ask {
            out.extend(u.unselect_cards.iter().flat_map(|c| self.pick_mark(c)));
        }
        if banner {
            out.extend(self.ritual_banner(ask, &[]));
        }
        out.extend(self.hand_opened(&cards));
        // A Graveyard with one candidate shows it on top (Chaos Form's Blue-Eyes under other cards): the click there picks
        // the card the pile shows. Several: the pile's list says which.
        let open = open_picks(m, ask, &[]);
        for player in [CLIENT, 1 - CLIENT] {
            let in_grave: Vec<&Loc> = (0..cards.len())
                .filter(|&i| open[i] && self.engine_place(&cards[i]).is_some_and(|p| p.zone == zone::GRAVE && p.player == player))
                .map(|i| &cards[i])
                .collect();
            if let [card] = in_grave[..] {
                out.extend(self.grave_shown(card));
            }
        }
        out.extend(self.pick_map(&cards, &open, right_click_works(ask)));
        Some(out)
    }

    /// A Confirm click while cards are picked by clicks: a candidate taken or given back (a pile with several opens their
    /// list), and once the picks make the choice, the engine's answer.
    pub(super) fn field_pick_click(&mut self, m: &Json, cmd: CardCommand) -> Option<Prompt> {
        let Asking::FieldPicks { hint, banner, mut picked, listing: None } = self.asking.clone() else { return None };
        if cmd.command != menu::CONFIRM {
            return None;
        }
        let key = super::chain_field::click_key(&cmd);
        let ask = Ask::lenient(m).ok()??;
        let cards = pick_candidates(&ask)?;
        // Only a card that can still be picked (`open_picks`), or a picked one to take back.
        let open = open_picks(m, &ask, &picked);
        let at: Vec<usize> = (0..cards.len()).filter(|&i| open[i] && self.pick_key(&cards[i]) == Some(key)).collect();
        let index = match at[..] {
            [] => return None,
            [i] => i,
            _ => {
                // Several candidates in a pile: which one, in the card list (a pick takes or gives it back), its title
                // naming the pile's picked ones (the list can't mark them: its marks are place icons, dlg_cardlist.swf).
                let selects: Vec<Loc> = at.iter().map(|&i| cards[i].clone()).collect();
                let grave = self.engine_place(&cards[at[0]]).is_some_and(|p| p.zone == zone::GRAVE);
                let names: Vec<String> = at.iter().filter(|i| picked.contains(i)).map(|&i| self.card_name(&cards[i])).collect();
                let mut out = vec![];
                let title = self.text(&mut out, &pile_words(self.lang, grave, &names));
                out.extend(self.card_list(&CardList { selects, min: 0, max: 1, cancelable: false }, Some(title)));
                self.picks.clear();
                self.asking = Asking::FieldPicks { hint, banner, picked, listing: Some(at) };
                return Some(Prompt::Client(out));
            }
        };
        let taken_back = picked.contains(&index).then_some(index);
        if taken_back.is_some() {
            picked.retain(|&i| i != index);
        } else {
            picked.push(index);
        }
        Some(self.picked(m, &ask, &cards, hint, banner, picked, taken_back))
    }

    /// The pile's list closed: its pick taken or given back, then the clicks again.
    pub(super) fn field_pick_listed(&mut self, count: u32) -> Option<Prompt> {
        let Asking::FieldPicks { hint, banner, mut picked, listing: Some(at) } = self.asking.clone() else { return None };
        let m = self.pending.clone()?;
        let ask = Ask::lenient(&m).ok()??;
        let cards = pick_candidates(&ask)?;
        let pick = (count >= 1).then(|| self.picks.first().and_then(|&i| at.get(i).copied())).flatten();
        self.picks.clear();
        let Some(index) = pick else {
            let open = open_picks(&m, &ask, &picked);
            self.asking = Asking::FieldPicks { hint, banner, picked, listing: None };
            return Some(Prompt::Client(self.pick_map(&cards, &open, right_click_works(&ask))));
        };
        let taken_back = picked.contains(&index).then_some(index);
        if taken_back.is_some() {
            picked.retain(|&i| i != index);
        } else {
            picked.push(index);
        }
        Some(self.picked(&m, &ask, &cards, hint, banner, picked, taken_back))
    }

    /// After a pick changed: the engine's answer when the picks make the choice (the marks and the banner's count
    /// cleared ahead of what follows), else the marks, the banner and the clicks again.
    #[allow(clippy::too_many_arguments, reason = "the choice, its cards and the picking state, read once each")]
    fn picked(&mut self, m: &Json, ask: &Ask, cards: &[Loc], hint: u64, banner: bool, picked: Vec<usize>, taken_back: Option<usize>) -> Prompt {
        let done = match ask {
            Ask::Tribute(c) => tribute_done(m, c, &picked),
            Ask::Sum(s) => sum_fits(s, &picked),
            Ask::Card(c) => card_done(c, &picked),
            Ask::UnselectCard(_) => true,
            _ => false,
        };
        if done {
            let marked = matches!(ask, Ask::UnselectCard(u) if !u.unselect_cards.is_empty());
            if banner || marked || !matches!(ask, Ask::UnselectCard(_)) {
                let cleared = self.picks_cleared(banner, cards, &picked);
                self.ahead.extend(cleared);
            } else {
                let closed = self.hand_closed();
                self.ahead.extend(closed);
            }
            self.asking = Asking::Prompt;
            self.pending = None;
            return Prompt::Answer(match ask {
                Ask::Tribute(_) => Response::cards(resp::TRIBUTE, Some(picked)).json(),
                Ask::Card(_) => Response::Card(Some(picked)).json(),
                Ask::UnselectCard(_) => Response::UnselectCard(picked.first().copied()).json(),
                _ => Response::Sum(picked).json(),
            });
        }
        let mut out = vec![];
        if let Some(back) = taken_back {
            // Reset clears every mark (and closes the banner): the others are marked again.
            out.push(command(cmd::TRIBUTE_RESET, [CLIENT, 0, 0, 0]));
            // A buried Graveyard card given back leaves the pile: its real top card goes back on top (before any other
            // buried pick there is raised again by its mark).
            out.extend(self.grave_shown(&cards[back]).and_then(|_| self.grave_top_back(&cards[back])));
            out.extend(picked.iter().flat_map(|&i| self.pick_mark(&cards[i])));
            if banner {
                out.extend(self.ritual_banner(ask, &picked));
            }
        } else {
            out.extend(picked.last().into_iter().flat_map(|&i| self.pick_mark(&cards[i])));
            // A pile shows no mark on a picked card: the chat line says which was picked.
            if let Some(card) = picked.last().map(|&i| &cards[i])
                && let Some(place) = self.engine_place(card).filter(|p| p.zone >= zone::EXTRA)
            {
                let pile = if place.zone == zone::GRAVE { "the Graveyard" } else { "the banished cards" };
                let name = self.card_name(card);
                self.click_hint(format!("Picked {name} from {pile} (click the pile again to take it back)."));
            }
            if banner {
                out.push(command(cmd::COUNTS, [stars_needed(ask, &picked), 0, 0, 0]));
            }
        }
        // A card that would lead past the total (or leave one to spare) is not offered, so the banner never counts past
        // it, and every lit card leads to an answer, however many candidates there are. Should picks still lead nowhere
        // (a choice the checks can't read), nothing more lights up and the chat says why.
        let open = open_picks(m, ask, &picked);
        if !picked.is_empty() && (0..cards.len()).all(|i| picked.contains(&i) || !open[i]) {
            self.click_hint("No other card fits with those: click one again to take it back.".to_string());
        }
        out.extend(self.pick_map(cards, &open, right_click_works(ask)));
        self.asking = Asking::FieldPicks { hint, banner, picked, listing: None };
        Prompt::Client(out)
    }

    /// The field's right-click while cards are picked by clicks (`right_click_answer`): the picks' answer, with their
    /// marks cleared ahead of what follows, or (a right-click that does nothing now: too few picks) the clicks again.
    pub(super) fn field_picks_right_click(&mut self) -> Option<Prompt> {
        let Asking::FieldPicks { banner, picked, listing: None, .. } = self.asking.clone() else { return None };
        let m = self.pending.clone()?;
        let ask = Ask::lenient(&m).ok()??;
        if !right_click_works(&ask) {
            return None;
        }
        let Some(answer) = right_click_answer(&m, &ask, &picked) else {
            let cards = pick_candidates(&ask)?;
            let open = open_picks(&m, &ask, &picked);
            return Some(Prompt::Client(self.pick_map(&cards, &open, true)));
        };
        let marked = matches!(&ask, Ask::UnselectCard(u) if !u.unselect_cards.is_empty());
        if banner || marked || !matches!(ask, Ask::UnselectCard(_)) {
            let cards = pick_candidates(&ask).unwrap_or_default();
            let cleared = self.picks_cleared(banner, &cards, &picked);
            self.ahead.extend(cleared);
        } else {
            let closed = self.hand_closed();
            self.ahead.extend(closed);
        }
        self.asking = Asking::Prompt;
        self.pending = None;
        Some(Prompt::Answer(answer))
    }

    /// The choice picked by clicks (or an effect's target on the field) shown as its card list instead, the marks and the
    /// banner's count cleared: what the
    /// player gets where clicks can't pick (a Deck candidate, two on one place), callable for the list's own checks (the
    /// contract tests, the duel check). The right-click opened it before 2026-12-11.
    pub fn list_instead(&mut self) -> Option<Prompt> {
        if let Asking::EffectTarget(hint) = self.asking {
            let m = self.pending.clone()?;
            let choice: SelectCard = typed(&m);
            self.asking = Asking::Prompt;
            let list = Prompt::Client(self.choice_list(&m, &choice, hint));
            return Some(self.with_ids(list));
        }
        let Asking::FieldPicks { hint, banner, picked, .. } = self.asking.clone() else { return None };
        let m = self.pending.clone()?;
        let ask = Ask::lenient(&m).ok()??;
        self.asking = Asking::Prompt;
        let cards = pick_candidates(&ask).unwrap_or_default();
        let mut out = self.picks_cleared(banner, &cards, &picked);
        match &ask {
            Ask::Tribute(c) => out.extend(self.choice_list(&m, &tribute_view(&m, c), hint)),
            Ask::Sum(s) => out.extend(self.sum_list(&m, s, hint)),
            Ask::Card(c) => out.extend(self.choice_list(&m, c, hint)),
            Ask::UnselectCard(u) => out.extend(self.unselect_list(&m, u, hint)),
            _ => return None,
        }
        Some(self.with_ids(Prompt::Client(out)))
    }

    /// Clearing what the picks left on the client: the marks (Reset, which also closes the banner) and the banner's count.
    /// A buried Graveyard card a pick raised on its pile goes back under it: the pile's own top on top again.
    fn picks_cleared(&mut self, banner: bool, cards: &[Loc], picked: &[usize]) -> Vec<Message> {
        let mut out = vec![command(cmd::TRIBUTE_RESET, [CLIENT, 0, 0, 0])];
        for &i in picked {
            if let Some(card) = cards.get(i).filter(|c| self.grave_shown(c).is_some())
                && let Some(back) = self.grave_top_back(card)
                && !out.contains(&back)
            {
                out.push(back);
            }
        }
        if banner {
            out.push(command(cmd::COUNTS, [0, 0, 0, 0]));
        }
        out.extend(self.hand_closed());
        out
    }

    /// The opponent's hand cards among the candidates that the engine showed the player (`seen_hand`: Confiscation's
    /// MSG_CONFIRM_CARDS), held face up where they lie for the pick (the player's call, 2026-12-12: the choice is made
    /// on the hand, not in a list): each card's table entry with its row (the face comes from it), then HandOpen.
    fn hand_opened(&mut self, cards: &[Loc]) -> Vec<Message> {
        let mut out = vec![];
        let mut opened = vec![];
        for card in cards {
            let Some(place) = self.engine_place(card).filter(|p| p.zone == zone::HAND && p.player != CLIENT) else { continue };
            let Some(c) = self.sides[place.player as usize].zones.get(&zone::HAND).and_then(|h| h.get(place.index)).copied() else { continue };
            if !self.seen_hand.contains(&c.uid) || self.opened_hand.contains(&(place.player, c.uid)) || self.is_revealed(c.uid) {
                continue;
            }
            out.push(Cmd::Card { uid: c.uid, open: false, row: c.row as u32, place: table_place(place.player, zone::HAND, place.index) }.message());
            opened.push((place.player, c.uid));
        }
        // The whole hand shown (Confiscation): one HandOpen for it (uid 0). Per card, the last of five stayed a card
        // back (live, 2026-12-12).
        let whole = opened.first().map(|&(p, _)| p).filter(|&p| {
            let hand = self.sides[p as usize].zones.get(&zone::HAND).map_or(&[][..], Vec::as_slice);
            !hand.is_empty() && hand.iter().all(|c| opened.contains(&(p, c.uid)))
        });
        match whole {
            Some(p) => out.push(command(cmd::HAND_OPEN, [p, 1, 0, 0])),
            None => out.extend(opened.iter().map(|&(p, uid)| command(cmd::HAND_OPEN, [p, 1, uid, 0]))),
        }
        self.opened_hand.extend(opened);
        out
    }

    /// The opponent's hand cards `hand_opened` held face up, face down again.
    fn hand_closed(&mut self) -> Vec<Message> {
        std::mem::take(&mut self.opened_hand).into_iter().map(|(p, uid)| command(cmd::HAND_OPEN, [p, 0, uid, 0])).collect()
    }

    /// The Ritual banner over the field: the count first (the banner reads it as it opens), the sum's text and its stars.
    fn ritual_banner(&mut self, ask: &Ask, picked: &[usize]) -> Vec<Message> {
        let Ask::Sum(s) = ask else { return vec![] };
        let mut out = vec![command(cmd::COUNTS, [stars_needed(ask, picked), 0, 0, 0])];
        let words = ritual_words(self.lang, s.amount, s.select_max == 0);
        let words = self.text(&mut out, &words);
        out.extend(message(&[entry::TEXT | words]));
        out.push(Cmd::Dialog { kind: dialog::RITUAL, message: dialog::FROM_ENTRIES, param: s.amount as u32 }.message());
        out
    }

    /// A candidate's name for the chat and a pile's list (its Konami id's name), "a card" when it is hidden.
    fn card_name(&self, card: &Loc) -> String {
        card.cid.and_then(|c| self.card_names.get(&(c as u16)).cloned()).unwrap_or_else(|| "a card".to_string())
    }

    /// Confirm on every candidate that can still be picked (`open`; a pile's at index 0, once), the field's right-click where it finishes or backs out
    /// (`right_click_works`), and the wait for the player.
    fn pick_map(&self, cards: &[Loc], open: &[bool], right_click: bool) -> Vec<Message> {
        let mut map: Vec<(u32, u32)> = vec![];
        for key in cards.iter().zip(open).filter(|(_, o)| **o).filter_map(|(c, _)| self.pick_key(c)) {
            if !map.iter().any(|(p, _)| *p == key) {
                map.push((key, 1 << menu::CONFIRM));
            }
        }
        let flags: &[(u8, u8)] = if right_click { &[(flag::RIGHT_CLICK, 1)] } else { &[] };
        vec![command_data(&map, flags), command(cmd::INPUT, [mode::PICK, CLIENT, 0, 0])]
    }

    /// Where a candidate is clicked: its place in the hand or on the field, or its pile at index 0 (a Deck card can't be).
    pub(super) fn pick_key(&self, card: &Loc) -> Option<u32> {
        let place = self.engine_place(card)?;
        match place.zone {
            zone::DECK => None,
            z if z >= zone::EXTRA => Some(table_place(place.player, z, 0)),
            _ => self.place(card),
        }
    }

    /// A picked card's Tribute mark {player, zone, uid, 0} (DuelSummon 0x5165A0: the white glow on the field, its own
    /// in the hand). A Graveyard card has no mark there (live, Chaos Form, 2026-12-12: none showed on the pile): it is
    /// shown on its pile (`grave_shown`) and flashed by its lock-on, and the chat line names it (`picked`). None for a
    /// card in another pile, which has no object of its own.
    fn pick_mark(&self, card: &Loc) -> Vec<Message> {
        let Some(place) = self.engine_place(card) else { return vec![] };
        if place.zone >= zone::EXTRA && place.zone != zone::GRAVE {
            return vec![];
        }
        let Some(uid) = self.sides[place.player as usize].zones.get(&place.zone).and_then(|z| z.get(place.index)).map(|c| c.uid) else {
            return vec![];
        };
        if place.zone == zone::GRAVE {
            let mut out: Vec<Message> = self.grave_shown(card).into_iter().collect();
            out.push(command(cmd::CARD_LOCKON, [place.player, zone::GRAVE | (place.index as u32) << 8, 0, 0]));
            return out;
        }
        vec![command(cmd::TRIBUTE_SET, [place.player, place.zone, uid, 0])]
    }

    /// The Graveyard's own top card back on top of the pile `card` lies in (GraveTop of the top card's uid), after a card
    /// under it was shown there ([`grave_shown`](Self::grave_shown)) and given back.
    pub(super) fn grave_top_back(&self, card: &Loc) -> Option<Message> {
        self.grave_top_of(self.engine_place(card).filter(|p| p.zone == zone::GRAVE)?.player)
    }

    /// GraveTop of the Graveyard's own top card.
    pub(super) fn grave_top_of(&self, player: u32) -> Option<Message> {
        let top = self.sides[player as usize].zones.get(&zone::GRAVE)?.last()?;
        Some(command(cmd::GRAVE_TOP, [player, zone::GRAVE, top.uid, 0]))
    }

    /// The uid of a Graveyard card.
    pub(super) fn grave_uid(&self, card: &Loc) -> Option<u32> {
        let place = self.engine_place(card).filter(|p| p.zone == zone::GRAVE)?;
        self.sides[place.player as usize].zones.get(&zone::GRAVE)?.get(place.index).map(|c| c.uid)
    }

    /// A Graveyard card under the pile's top given its own face-up object on the top (GraveTop, as a target's lock-on
    /// does): the pile shows the card a click there picks. None for the top card (it has its object) or another place.
    pub(super) fn grave_shown(&self, card: &Loc) -> Option<Message> {
        let place = self.engine_place(card).filter(|p| p.zone == zone::GRAVE)?;
        let pile = self.sides[place.player as usize].zones.get(&zone::GRAVE)?;
        let c = pile.get(place.index).filter(|_| place.index + 1 < pile.len())?;
        Some(command(cmd::GRAVE_TOP, [place.player, zone::GRAVE, c.uid, 0]))
    }
}

/// Which candidates a click can pick now: every one, but for a sum only those some fitting pick with these has
/// (`sum_open`: an exact Ritual's banner never counts past its total, live 2026-12-12 it closed there), and for
/// Tributes those some Tribute the engine takes has (`tribute_open`: a Tribute of 2 never picks a Double Coston after
/// a monster). The picked ones stay open to be taken back.
fn open_picks(m: &Json, ask: &Ask, picked: &[usize]) -> Vec<bool> {
    let Some(cards) = pick_candidates(ask) else { return vec![] };
    let open: Vec<bool> = match ask {
        Ask::Sum(s) => sum_open(s, picked).unwrap_or_else(|| vec![true; cards.len()]),
        Ask::Tribute(c) => tribute_open(&release_params(m), c, picked),
        _ => vec![true; cards.len()],
    };
    open.into_iter().enumerate().map(|(i, o)| o || picked.contains(&i)).collect()
}

/// Which Tribute candidates some Tribute the engine takes (`release_param`s adding up to `min..=max`) holds with the
/// picked ones. Past 16 candidates, by counting the Tribute sums the others can still add.
fn tribute_open(params: &[u64], c: &SelectCard, picked: &[usize]) -> Vec<bool> {
    let n = c.selects.len();
    let param = |i: usize| params.get(i).copied().unwrap_or(1);
    let have: u64 = picked.iter().map(|&i| param(i)).sum();
    if n > 16 {
        // Too many to try every Tribute: the Tribute sums the other monsters can add, up to the most it may take.
        return (0..n)
            .map(|i| {
                let fixed = if picked.contains(&i) { have } else { have + param(i) };
                if fixed > c.max {
                    return false;
                }
                let mut reach = vec![false; (c.max - fixed) as usize + 1];
                reach[0] = true;
                for j in (0..n).filter(|&j| j != i && !picked.contains(&j)) {
                    for at in (0..reach.len()).rev() {
                        if reach[at] && at + (param(j) as usize) < reach.len() {
                            reach[at + param(j) as usize] = true;
                        }
                    }
                }
                reach.iter().enumerate().any(|(add, &r)| r && fixed + add as u64 >= c.min)
            })
            .collect();
    }
    let base: u32 = picked.iter().filter(|&&i| i < n).fold(0, |m, &i| m | 1 << i);
    let rest = !base & ((1u32 << n) - 1);
    let mut open = vec![false; n];
    let mut sub = rest;
    loop {
        let mask = base | sub;
        let sum: u64 = (0..n).filter(|i| mask >> i & 1 == 1).map(param).sum();
        if (c.min..=c.max).contains(&sum) {
            (0..n).filter(|i| mask >> i & 1 == 1).for_each(|i| open[i] = true);
        }
        if sub == 0 {
            break;
        }
        sub = (sub - 1) & rest;
    }
    open
}

/// A pile's list of candidates: where they are, and the picked ones by name (picked again, one is taken back).
fn pile_words(lang: u32, grave: bool, picked: &[String]) -> String {
    let names = picked.join(", ");
    let head = match (lang, grave) {
        (0, true) => "墓地から選ぶカードを選択してください。",
        (0, false) => "除外されたカードから選ぶカードを選択してください。",
        (2, true) => "Wähle eine Karte aus dem Friedhof.",
        (2, false) => "Wähle eine der verbannten Karten.",
        (3, true) => "Sélectionnez une carte du Cimetière.",
        (3, false) => "Sélectionnez une des cartes bannies.",
        (4, true) => "Seleziona una carta dal Cimitero.",
        (4, false) => "Seleziona una delle carte bandite.",
        (5, true) => "Selecciona una carta del Cementerio.",
        (5, false) => "Selecciona una de las cartas desterradas.",
        (6, true) => "묘지에서 카드를 선택하세요.",
        (6, false) => "제외된 카드 중에서 선택하세요.",
        (_, true) => "Pick a card from the Graveyard.",
        (_, false) => "Pick one of the banished cards.",
    };
    if picked.is_empty() {
        return head.to_string();
    }
    let tail = match lang {
        0 => format!("選択済み：{names}（もう一度選ぶと取り消します）"),
        2 => format!("Gewählt: {names} (erneut wählen, um es zurückzunehmen)."),
        3 => format!("Choisi : {names} (choisissez-le à nouveau pour l'annuler)."),
        4 => format!("Scelto: {names} (sceglilo di nuovo per annullare)."),
        5 => format!("Elegido: {names} (elígelo otra vez para devolverlo)."),
        6 => format!("선택함: {names} (다시 선택하면 취소됩니다)."),
        _ => format!("Picked: {names} (pick it again to take it back)."),
    };
    format!("{head} {tail}")
}

/// Where a sum's cards are, after "in your hand": the field, and the Graveyard and banished piles when it has
/// candidates there (Chaos Form banishes a Blue-Eyes from the Graveyard).
fn places_words((grave, banished): (bool, bool)) -> &'static str {
    match (grave, banished) {
        (true, true) => ", on the field, in the Graveyard and among the banished cards",
        (true, false) => ", on the field and in the Graveyard",
        (false, true) => ", on the field and among the banished cards",
        (false, false) => " and on the field",
    }
}

/// Whether the field's right-click does anything for a choice picked by clicks: finishing a choice of "up to" (fewer
/// than its most), or one at a time, or backing out where the engine allows it. A sum does neither (its picks answer as
/// they make it, and the engine has no cancel): a Ritual's banner gets no right-click.
pub(super) fn right_click_works(ask: &Ask) -> bool {
    match ask {
        Ask::Tribute(c) | Ask::Card(c) => c.can_cancel || c.min < c.max,
        Ask::UnselectCard(u) => u.can_finish || u.can_cancel,
        _ => false,
    }
}

/// The right-click's answer for these picks: backing out with none picked (where the engine allows it), finishing with
/// enough of them, or None when it is too few to finish (the clicks go on).
fn right_click_answer(m: &Json, ask: &Ask, picked: &[usize]) -> Option<Json> {
    match ask {
        Ask::Tribute(c) if picked.is_empty() => c.can_cancel.then(|| Response::cards(resp::TRIBUTE, None).json()),
        Ask::Tribute(c) => tribute_enough(m, c, picked).then(|| Response::cards(resp::TRIBUTE, Some(picked.to_vec())).json()),
        Ask::Card(c) if picked.is_empty() => c.can_cancel.then(|| Response::Card(None).json()),
        Ask::Card(c) => (picked.len() as u64 >= c.min).then(|| Response::Card(Some(picked.to_vec())).json()),
        Ask::UnselectCard(u) => (u.can_finish || u.can_cancel).then(|| Response::UnselectCard(None).json()),
        _ => None,
    }
}

/// The candidates of a choice picked by clicks: a Tribute's or a sum's cards, in the engine's order.
fn pick_candidates(ask: &Ask) -> Option<Vec<Loc>> {
    match ask {
        Ask::Tribute(c) | Ask::Card(c) => Some(c.selects.clone()),
        Ask::UnselectCard(u) => Some(u.select_cards.clone()),
        Ask::Sum(s) => Some(s.selects.iter().map(|c| c.loc.clone()).collect()),
        _ => None,
    }
}

/// Whether Tribute picks are the answer: enough for the engine, and no card left that still fits under its `max`.
fn tribute_done(m: &Json, c: &SelectCard, picked: &[usize]) -> bool {
    if !tribute_enough(m, c, picked) {
        return false;
    }
    let params = release_params(m);
    let sum: u64 = picked.iter().map(|&i| params.get(i).copied().unwrap_or(1)).sum();
    (0..c.selects.len()).filter(|i| !picked.contains(i)).all(|i| sum + params.get(i).copied().unwrap_or(1) > c.max)
}

/// The Levels the picks (with the `selects_must`) still lack, each card counted at its first Level.
fn stars_needed(ask: &Ask, picked: &[usize]) -> u32 {
    let Ask::Sum(s) = ask else { return 0 };
    let level = |a: u64| a & 0xFFFF;
    let have: u64 = s.selects_must.iter().map(|c| level(c.amount)).sum::<u64>()
        + picked.iter().filter_map(|&i| s.selects.get(i)).map(|c| level(c.amount)).sum::<u64>();
    s.amount.saturating_sub(have) as u32
}

/// Whether an effect's picks are the answer: as many as it takes at most, or every candidate once that is enough. Fewer
/// than its most (an "up to" choice) are given in the right-click's list.
pub(super) fn card_done(c: &SelectCard, picked: &[usize]) -> bool {
    picked.len() as u64 == c.max || (picked.len() == c.selects.len() && picked.len() as u64 >= c.min)
}
