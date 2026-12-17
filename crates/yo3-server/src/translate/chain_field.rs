//! A chain chance answered on the field, with no dialog (the player's call, 2026-12-16: the Yes/No and then the card list
//! were two windows for one click). The cards that can be activated light up where they are (Confirm, the pick mode, as
//! `field_picks`), a click activates one, and the field's right-click passes. A banner (the Ritual banner with no stars:
//! the client's own, movable, never in the pointer's way) says what is responded to and how to pass, so a duel waiting for
//! the player never looks stuck.
//!
//! A card in the Graveyard, banished, or in a Deck or Extra Deck lights its pile. The one usable card of a Graveyard is
//! shown on top of it, and the click activates it; of several, the click lists only those. A card with two effects it can
//! activate asks which, by their texts.
//!
//! Whether the player is asked at all stays the game's own Activation Message option, which only the client knows: the
//! question is still sent as the Effect dialog, marked `dialog::ON_FIELD`, and the connection DLL
//! (`tools/mod/chain-field.h`) answers `SHOWN_ON_FIELD` in the dialog's place when the option would show it. A forced
//! chain of several has no question, so it is asked on the field at once, with no right-click. A chance with a card that
//! can't be clicked (an Xyz material) keeps the dialog and the list.
use super::*;

/// The dialog result the connection DLL gives for a chain question marked `dialog::ON_FIELD` that the player's Activation
/// Message option shows: ask it on the field (0 No and 1 Yes are the dialog's own buttons).
pub(super) const SHOWN_ON_FIELD: u32 = 2;

/// What the client is doing while a chain chance is answered on the field.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum ChainStep {
    /// Clicking the lit cards.
    Field,
    /// A pile's cards (or a card's effects that have no text) in the card list: each entry's indices in the prompt.
    Listing(Vec<Vec<usize>>),
    /// Which of a card's effects, in the Select dialog: each label's index in the prompt.
    Effects(Vec<usize>),
}

impl Translator {
    /// Whether every card of a chain chance can be clicked where it is.
    pub(super) fn chain_fits_field(&self, chain: &SelectChain) -> bool {
        !chain.selects.is_empty() && chain.selects.iter().all(|e| self.chain_key(&e.loc).is_some())
    }

    /// Where a card that can be activated is clicked: its place in the hand or on the field, else its pile.
    fn chain_key(&self, card: &Loc) -> Option<u32> {
        let place = self.engine_place(card)?;
        match place.zone {
            z if z >= zone::EXTRA => Some(table_place(place.player, z, 0)),
            _ => self.place(card),
        }
    }

    /// The chain chance on the field: the lone usable Graveyard card on top of its pile, the banner, then the lit cards.
    /// The other piles can still be looked through (their "See Details", which lights nothing).
    pub(super) fn chain_field(&mut self, chain: &SelectChain) -> Vec<Message> {
        self.asking = Asking::Chain(ChainStep::Field);
        self.picks.clear();
        let mut map: Vec<(u32, u32)> = vec![];
        for key in chain.selects.iter().filter_map(|e| self.chain_key(&e.loc)) {
            if !map.iter().any(|(p, _)| *p == key) {
                map.push((key, 1 << menu::CONFIRM));
            }
        }
        let mut piles = vec![];
        self.add_pile_views(&mut piles);
        for (place, _) in piles {
            if !map.iter().any(|(p, _)| *p == place) {
                map.push((place, 1 << menu::DETAILS));
            }
        }
        let mut out: Vec<Message> = self.raise_usable(&chain.selects.iter().map(|e| &e.loc).collect::<Vec<_>>());
        // One more than no stars "to go": the banner closes itself once its stars are all lit (0x4C6D00).
        out.push(command(cmd::COUNTS, [1, 0, 0, 0]));
        let mut entries = match self.chaining.as_ref().map(|link| link.loc.cid.unwrap_or(0) as u32) {
            Some(cid) => vec![entry::TEXT | self.text(&mut out, chain_to_words(self.lang)), entry::CARD_NAME | cid],
            None => self.chain_question(),
        };
        let words = self.text(&mut out, chain_words(self.lang, chain.forced));
        entries.extend([entry::LINE_BREAK, entry::TEXT | words]);
        out.extend(message(&entries));
        // Marked, so the connection DLL leaves the pointer where it is (the game's auto focus put it on the first card,
        // where a click already on its way activated it).
        out.push(command(cmd::DIALOG, [dialog::RITUAL, dialog::FROM_ENTRIES, 0, dialog::ON_FIELD]));
        let flags: &[(u8, u8)] = if chain.forced { &[] } else { &[(flag::RIGHT_CLICK, 1)] };
        out.push(command_data(&map, flags));
        out.push(command(cmd::INPUT, [mode::PICK, CLIENT, 0, 0]));
        out
    }

    /// The chain question's text entries, the game's own: the chain's last link by name, else "Activate the effect of a
    /// card?".
    pub(super) fn chain_question(&self) -> Vec<u32> {
        match &self.chaining {
            Some(link) => {
                let spell_trap = link.loc.location == loc::SZONE;
                let text = if spell_trap { text::CHAIN_CARD } else { text::CHAIN_EFFECT };
                vec![entry::TEXT | text, entry::CARD_NAME | link.loc.cid.unwrap_or(0) as u32]
            }
            None => vec![entry::TEXT | text::ACTIVATE_CARD],
        }
    }

    /// The Graveyards whose one usable card (of `usable`) lies under others show it on top, so a lit pile says what it is
    /// lit for; what is shown already stays as it is.
    pub(super) fn raise_usable(&mut self, usable: &[&Loc]) -> Vec<Message> {
        let mut out = vec![];
        for player in [CLIENT, CPU] {
            let mut cards: Vec<&Loc> = vec![];
            for &card in usable {
                if self.engine_place(card).is_some_and(|p| p.zone == zone::GRAVE && p.player == player) && !cards.iter().any(|c| same_card(c, card)) {
                    cards.push(card);
                }
            }
            let [card] = cards[..] else { continue };
            let (Some(shown), Some(uid)) = (self.grave_shown(card), self.grave_uid(card)) else { continue };
            if !self.raised.contains(&(player, uid)) {
                self.raised.push((player, uid));
                out.push(shown);
            }
        }
        out
    }

    /// The raised cards' piles as they lie again.
    pub(super) fn lower_raised(&mut self) -> Vec<Message> {
        std::mem::take(&mut self.raised).into_iter().filter_map(|(player, _)| self.grave_top_of(player)).collect()
    }

    /// A click while a chain chance is on the field: a lit card's activation, a pile's usable cards or any other pile's
    /// view.
    pub(super) fn chain_click(&mut self, m: &Json, cmd: CardCommand) -> Option<Prompt> {
        if self.asking != Asking::Chain(ChainStep::Field) {
            return None;
        }
        if cmd.command == menu::DETAILS && cmd.zone >= zone::EXTRA {
            let out = self.pile_view(cmd.player, cmd.zone)?;
            self.asking = Asking::PileView { from: ViewedFrom::Chain };
            return Some(Prompt::Client(out));
        }
        if cmd.command != menu::CONFIRM {
            return None;
        }
        let chain: SelectChain = typed(m);
        let key = click_key(&cmd);
        let at: Vec<usize> = (0..chain.selects.len()).filter(|&i| self.chain_key(&chain.selects[i].loc) == Some(key)).collect();
        let mut cards: Vec<Vec<usize>> = vec![];
        for i in at {
            match cards.iter_mut().find(|c| same_card(&chain.selects[c[0]].loc, &chain.selects[i].loc)) {
                Some(card) => card.push(i),
                None => cards.push(vec![i]),
            }
        }
        match cards.len() {
            0 => None,
            // A Deck or Extra Deck card isn't in sight: even one is listed, so the player sees what the click activates.
            1 if !matches!(cmd.zone, zone::DECK | zone::EXTRA) => Some(self.chain_card(&chain, cards.remove(0))),
            _ => Some(self.chain_listing(&chain, cards)),
        }
    }

    /// One card's activation: its effect, or which of its effects.
    fn chain_card(&mut self, chain: &SelectChain, at: Vec<usize>) -> Prompt {
        if let [index] = at[..] {
            return self.chain_answer(Some(index));
        }
        let texts: Vec<Option<&str>> = at.iter().map(|&i| chain.selects[i].description_text.as_deref()).collect();
        match self.effect_labels(&texts) {
            Some(out) => {
                self.asking = Asking::Chain(ChainStep::Effects(at));
                Prompt::Client(out)
            }
            None => self.chain_listing(chain, at.into_iter().map(|i| vec![i]).collect()),
        }
    }

    /// The card list of a pile's usable cards; closed with no pick, it goes back to the field.
    fn chain_listing(&mut self, chain: &SelectChain, cards: Vec<Vec<usize>>) -> Prompt {
        let selects = cards.iter().map(|c| chain.selects[c[0]].loc.clone()).collect();
        let out = self.card_list(&CardList { selects, min: 0, max: 1, cancelable: false }, Some(text::SELECT_EFFECT));
        self.picks.clear();
        self.asking = Asking::Chain(ChainStep::Listing(cards));
        Prompt::Client(out)
    }

    /// The chain's list or Select dialog closed. None: nothing of the field's was open (the banner, or a stale answer).
    pub(super) fn chain_step_result(&mut self, step: ChainStep, count: u32) -> Option<Prompt> {
        let chain: SelectChain = typed(self.pending.as_ref()?);
        match step {
            ChainStep::Field => {
                self.asking = Asking::Chain(ChainStep::Field);
                None
            }
            ChainStep::Listing(cards) => {
                let pick = (count >= 1).then(|| self.picks.first().and_then(|&i| cards.get(i).cloned())).flatten();
                self.picks.clear();
                Some(match pick {
                    Some(at) => self.chain_card(&chain, at),
                    None => Prompt::Client(self.chain_field(&chain)),
                })
            }
            ChainStep::Effects(at) => Some(match at.get(count as usize) {
                Some(&index) => self.chain_answer(Some(index)),
                None => Prompt::Client(self.chain_field(&chain)),
            }),
        }
    }

    /// The field's right-click: pass, unless the chain is forced.
    pub(super) fn chain_pass(&mut self) -> Option<Prompt> {
        let chain: SelectChain = typed(self.pending.as_ref()?);
        (!chain.forced).then(|| self.chain_answer(None))
    }

    /// The engine's answer. Ahead of what follows: the banner closed (and the raised Graveyards as they lie, `events`).
    fn chain_answer(&mut self, index: Option<usize>) -> Prompt {
        self.ahead.extend([command(cmd::TRIBUTE_RESET, [CLIENT, 0, 0, 0]), command(cmd::COUNTS, [0, 0, 0, 0])]);
        self.asking = Asking::Prompt;
        self.pending = None;
        self.stop &= !std::mem::take(&mut self.stopping);
        Prompt::Answer(Response::Chain(index).json())
    }
}

/// Whether two of a prompt's entries are one card (two effects of it).
fn same_card(a: &Loc, b: &Loc) -> bool {
    (a.controller, a.location, a.sequence) == (b.controller, b.location, b.sequence)
}

/// The command map's place for a click: the client sends a field card from its own slot, index 0 (see `listed`), and a
/// pile at index 0.
pub(super) fn click_key(cmd: &CardCommand) -> u32 {
    let (zone, index) = match (cmd.zone, cmd.index) {
        (z @ 1..=4, 0) => (0, z as usize),
        (z @ 6..=9, 0) => (5, z as usize - 5),
        (z, _) if z >= zone::EXTRA => (z, 0),
        (z, i) => (z, i as usize),
    };
    table_place(cmd.player, zone, index)
}
