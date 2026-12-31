//! The client's answers to a prompt: card commands, phase buttons, dialog results, picks, the field's right-click.
use super::*;

impl Translator {
    /// The engine response for a phase button (0 DP .. 5 EP), if the pending prompt allows that phase.
    pub fn phase(&mut self, button: u32) -> Option<Json> {
        let ask = Ask::lenient(self.pending.as_ref()?).ok()??;
        let (kind, action) = match (&ask, button as u8) {
            (Ask::IdleCmd(p), flag::BUTTON_BP) if p.to_bp => (resp::IDLECMD, idle::TO_BP),
            (Ask::IdleCmd(p), flag::BUTTON_EP) if p.to_ep => (resp::IDLECMD, idle::TO_EP),
            (Ask::BattleCmd(p), flag::BUTTON_M2) if p.to_m2 => (resp::BATTLECMD, battle::TO_M2),
            (Ask::BattleCmd(p), flag::BUTTON_EP) if p.to_ep => (resp::BATTLECMD, battle::TO_EP),
            _ => return None,
        };
        self.pending = None;
        Some(Response::command(kind, action, None).json())
    }

    /// What the client's card command leads to: an attack with no monster to target asks "Attack your opponent
    /// directly?" first (225, the original's dialog: EDOPro asks only when the attacker could also target a monster;
    /// live, an attack on an empty field just went through), anything else answers the engine.
    pub fn command(&mut self, cmd: CardCommand) -> Option<Prompt> {
        let prompt = self.command_for(cmd);
        prompt.map(|p| self.with_ids(p))
    }

    /// A client request that answers the pending prompt (a card command, a phase button, a dialog's result, a list's
    /// pick, the field's right-click): what follows, for the engine or the client. The duel's own requests (janken,
    /// options, Card Swap, the settle answer) are no prompt's.
    pub fn request(&mut self, request: ClientRequest) -> Option<Prompt> {
        // While a pause waits for the client (`pacing`), it has no window open: only the stop or its answer counts.
        if self.paused.is_some() && !matches!(request, ClientRequest::Stop | ClientRequest::CaughtUp(_)) {
            return None;
        }
        match request {
            ClientRequest::Command(cmd) => self.command(cmd),
            ClientRequest::Phase(button) => self.phase(button).map(Prompt::Answer),
            ClientRequest::DialogResult(count) => self.dialog_result(count),
            ClientRequest::Pick(index) => {
                self.pick(index);
                None
            }
            ClientRequest::RightClick => self.finish(),
            ClientRequest::Stop => {
                self.stop = true;
                // Asked during a pause: that very chance is the question.
                let paused = self.paused.take()?;
                let m = self.pending.clone()?;
                tracing::debug!("chain stop at pause {paused}");
                Some(self.prompt(&m))
            }
            ClientRequest::CaughtUp(seq) => self.resume(seq),
            ClientRequest::Hand(_) | ClientRequest::Order(_) | ClientRequest::Swapped | ClientRequest::Options { .. } | ClientRequest::Settled(_) => None,
        }
    }

    /// A client prompt's card table entries with their Konami ids (see [`with_card_ids`]).
    pub(super) fn with_ids(&self, p: Prompt) -> Prompt {
        match p {
            Prompt::Client(mut out) => {
                with_card_ids(&self.cards, &mut out);
                Prompt::Client(out)
            }
            answer => answer,
        }
    }

    pub(super) fn command_for(&mut self, cmd: CardCommand) -> Option<Prompt> {
        let m = self.pending.clone()?;
        let ask = Ask::lenient(&m).ok().flatten();
        if self.asking == Asking::FieldTarget {
            return self.target_click(&m, cmd);
        }
        if matches!(self.asking, Asking::EffectTarget(_)) {
            return self.effect_target_click(&m, cmd);
        }
        if matches!(self.asking, Asking::FieldPicks { .. }) {
            return self.field_pick_click(&m, cmd);
        }
        if matches!(self.asking, Asking::Chain(_)) {
            return self.chain_click(&m, cmd);
        }
        if matches!(ask, Some(Ask::Disfield(_) | Ask::Place(_))) && matches!(self.asking, Asking::Zones(_)) {
            return Some(self.zone_click(&m, cmd));
        }
        if cmd.command == menu::SURRENDER && cmd.zone == zone::DECK && self.surrender {
            return Some(self.surrender_dialog());
        }
        if (cmd.command == menu::CONFIRM || (cmd.command == menu::DETAILS && cmd.zone >= zone::EXTRA))
            && let Some(out) = self.pile_view(cmd.player, cmd.zone)
        {
            let from = if self.asking == Asking::Looking { ViewedFrom::Look } else { ViewedFrom::Prompt };
            self.asking = Asking::PileView { from };
            return Some(Prompt::Client(out));
        }
        if cmd.zone >= zone::EXTRA {
            return self.pile_command(&m, cmd);
        }
        // A card that offers this command more than once (two effects it can activate now): the card list asks which,
        // the card once per effect in the engine's order.
        if let Some((list, kind, action, indices)) = self.listed(&cmd).filter(|l| l.3.len() > 1) {
            // Each effect by its text in the Select dialog (#98), where every one has some.
            let effects = match (&ask, list) {
                (Some(Ask::IdleCmd(p)), "activates") => Some(&p.activates),
                (Some(Ask::BattleCmd(p)), "chains") => Some(&p.chains),
                _ => None,
            };
            let texts: Vec<Option<&str>> = effects.map_or(vec![], |e| indices.iter().map(|&i| e.get(i).and_then(|e| e.description_text.as_deref())).collect());
            if let Some(out) = self.worded_effects(&texts, kind, action, indices.clone()) {
                self.picks.clear();
                return Some(Prompt::Client(out));
            }
            let cards = ask.as_ref().map_or(vec![], |a| command_list(a, list));
            let selects: Vec<Loc> = indices.iter().filter_map(|&i| cards.get(i)).map(|(loc, _)| (*loc).clone()).collect();
            let out = self.card_list(&CardList { selects, min: 0, max: 1, cancelable: false, ordered: false }, Some(text::SELECT_EFFECT));
            self.asking = Asking::Choice { kind, action, candidates: indices };
            self.picks.clear();
            return Some(Prompt::Client(out));
        }
        let response = self.answer_response(cmd)?;
        self.chose(&m, &response);
        let attack = match (&ask, &response) {
            (Some(Ask::BattleCmd(p)), Response::BattleCmd { action: battle::ATTACK, index: Some(i) }) => p.attacks.get(*i),
            _ => None,
        };
        let Some(attack) = attack.filter(|a| a.can_direct) else { return Some(Prompt::Answer(response.json())) };
        let opponent = 1 - self.side(attack.loc.controller) as usize;
        if !(0..5).all(|zone| self.sides[opponent].zones.get(&zone).is_none_or(Vec::is_empty)) {
            return Some(Prompt::Answer(response.json()));
        }
        self.pending = Some(m);
        self.asking = Asking::DirectAttack(response.json());
        let mut out = message(&[entry::TEXT | text::DIRECT]);
        out.push(Cmd::Dialog { kind: dialog::YES_NO, message: dialog::FROM_ENTRIES, param: 0 }.message());
        Some(Prompt::Client(out))
    }

    /// The client's answer to a prompt, as the engine gets it: an attack names the attacker its target is aimed from.
    /// The duel check calls it with the self-played answers, which reach the engine without a card command.
    pub fn answered(&mut self, prompt: &Json, response: &Response) {
        if let Ok(Some(ask)) = Ask::lenient(prompt)
            && self.side(ask.player()) == CLIENT
        {
            self.chose(prompt, response);
        }
    }

    pub(super) fn chose(&mut self, m: &Json, response: &Response) {
        if let Ok(Some(Ask::BattleCmd(p))) = Ask::lenient(m)
            && let Response::BattleCmd { action: battle::ATTACK, index: Some(i) } = response
        {
            let attack = p.attacks.get(*i);
            self.attacker = attack.and_then(|a| self.engine_place(&a.loc)).filter(|p| p.zone < 5).map(|p| (p.player, p.zone));
        }
    }

    /// The target of the client's own attack, picked on the field as the original did (#51): the battle's start, the
    /// attack with no target yet, BattleSelect's aiming state, Confirm on each target and the battle input wait, with
    /// the field's right-click for taking the attack back. None (the card list instead) without an attacker or with a
    /// target that is not a monster on the field.
    pub(super) fn target_on_field(&mut self, m: &Json) -> Option<Vec<Message>> {
        let (player, zone) = self.attacker.or(self.solving)?;
        let mut map = vec![];
        let choice: SelectCard = typed(m);
        for card in &choice.selects {
            let place = self.place(card).filter(|p| p >> 8 & 0xFF == 0)?;
            map.push((place, 1 << menu::CONFIRM));
        }
        self.asking = Asking::FieldTarget;
        self.pending = Some(m.clone());
        Some(vec![
            Cmd::BattleInit.message(),
            Cmd::BattleAttack { player, zone, target: Target::NotYet { player: 1 - player } }.message(),
            Cmd::BattleSelect.message(),
            command_data(&map, &[(flag::RIGHT_CLICK, 1)]),
            command(cmd::INPUT, [mode::BATTLE, CLIENT, 0, 0]),
        ])
    }

    /// A click while an attack target is picked on the field: Confirm on a target answers, anything else waits on.
    pub(super) fn target_click(&mut self, m: &Json, cmd: CardCommand) -> Option<Prompt> {
        // A field card comes from its own slot, index 0 (see `listed`); targets are keyed at (zone 0, index slot).
        let slot = if cmd.index == 0 && cmd.zone < 5 { cmd.zone as usize } else { return None };
        let place = table_place(cmd.player, 0, slot);
        let choice: SelectCard = typed(m);
        let index = choice.selects.iter().position(|c| self.place(c) == Some(place)).filter(|_| cmd.command == menu::CONFIRM)?;
        self.asking = Asking::Prompt;
        self.pending = None;
        Some(Prompt::Answer(Response::Card(Some(vec![index])).json()))
    }

    /// A card choice's list (`choice` as the list shows it, a Tribute's by card) under its hint's message.
    pub(super) fn choice_list(&mut self, m: &Json, choice: &SelectCard, hint: u64) -> Vec<Message> {
        let mut out = vec![];
        let opponents_hand = !choice.selects.is_empty()
            && choice.selects.iter().all(|c| c.location == loc::HAND && self.side(c.controller) != CLIENT);
        let text = if hint == hintmsg::DISCARD && opponents_hand {
            let words = opponents_discard_words(self.lang);
            Some(self.text(&mut out, words))
        } else {
            self.hint_message(&mut out, hint)
        };
        let list = CardList { selects: choice.selects.clone(), min: choice.min, max: choice.max, cancelable: choice.can_cancel, ordered: false };
        out.extend(self.card_list(&list, text));
        self.pending = Some(m.clone());
        self.picks.clear();
        out
    }

    /// An effect's one target picked on the field (#91: Mystical Space Typhoon's list made two of the opponent's Set cards
    /// hard to tell apart), as the original's attack targets were (`target_on_field`): every candidate a card on the
    /// field gets Confirm (bit 11) in the command map, nothing else, with the field's right-click, in the main mode; the
    /// chat window says what to pick. A click on a candidate's Confirm answers; the right-click backs out where the
    /// effect allows it (it opened the card list before 2026-12-11), and isn't offered otherwise. None (the list) for several picks or a candidate off
    /// the field.
    pub(super) fn effect_target_on_field(&mut self, m: &Json, choice: &SelectCard, hint: u64) -> Option<Vec<Message>> {
        if choice.min != 1 || choice.max != 1 || choice.selects.len() < 2 || self.side(choice.player) != CLIENT || hint == hintmsg::ATTACKTARGET {
            return None;
        }
        let mut map: Vec<(u32, u32)> = vec![];
        for card in &choice.selects {
            self.engine_place(card).filter(|p| p.zone <= zone::FIELD_SPELL)?;
            let place = self.place(card)?;
            if map.iter().any(|(p, _)| *p == place) {
                return None;
            }
            map.push((place, 1 << menu::CONFIRM));
        }
        self.asking = Asking::EffectTarget(hint);
        self.pending = Some(m.clone());
        self.picks.clear();
        let words = hint_words(hint, self.lang).map(|w| w.replace("@0", "").replace("@2", "").replace("@3", ""));
        let right = if choice.can_cancel { " (right-click to cancel)" } else { "" };
        self.click_hint(match words {
            Some(words) => format!("{words} Click it on the field{right}."),
            None => format!("Click the card on the field{right}."),
        });
        let flags: &[(u8, u8)] = if choice.can_cancel { &[(flag::RIGHT_CLICK, 1)] } else { &[] };
        Some(vec![command_data(&map, flags), command(cmd::INPUT, [mode::PICK, CLIENT, 0, 0])])
    }

    /// A click while an effect's target is picked on the field: Confirm on a candidate answers, anything else waits on.
    pub(super) fn effect_target_click(&mut self, m: &Json, cmd: CardCommand) -> Option<Prompt> {
        if cmd.command != menu::CONFIRM {
            return None;
        }
        // The client sends a field card at its own slot, index 0 (see `listed`).
        let (zone, index) = match (cmd.zone, cmd.index) {
            (z @ 1..=4, 0) => (0, z as usize),
            (z @ 6..=9, 0) => (5, z as usize - 5),
            (z, i) => (z, i as usize),
        };
        let place = table_place(cmd.player, zone, index);
        let choice: SelectCard = typed(m);
        let index = choice.selects.iter().position(|c| self.place(c) == Some(place))?;
        self.asking = Asking::Prompt;
        self.pending = None;
        Some(Prompt::Answer(Response::Card(Some(vec![index])).json()))
    }

    /// The field's right-click (duelRequestName 5): while a chain chance is on the field, passing it; while an attack target is picked on the field, the attack taken
    /// back when the engine allows it; while an effect's target is, the card list instead.
    pub fn finish(&mut self) -> Option<Prompt> {
        if self.asking == Asking::Looking {
            // The look at the field is over: the stop's question again.
            self.asking = Asking::Prompt;
            let m = self.pending.clone()?;
            let again = self.prompt(&m);
            return Some(self.with_ids(again));
        }
        if matches!(self.asking, Asking::FieldPicks { listing: None, .. }) {
            return self.field_picks_right_click();
        }
        if self.asking == Asking::Chain(ChainStep::Field) {
            return self.chain_pass();
        }
        if let Asking::EffectTarget(_) = self.asking {
            // Backing out, where the effect allows it (the map has no right-click otherwise): it opened the card list
            // before (2026-12-11).
            let m = self.pending.clone()?;
            if !typed::<SelectCard>(&m).can_cancel {
                return None;
            }
            self.asking = Asking::Prompt;
            self.pending = None;
            return Some(Prompt::Answer(Response::Card(None).json()));
        }
        let m = self.pending.as_ref().filter(|_| self.asking == Asking::FieldTarget)?;
        if !typed::<SelectCard>(m).can_cancel {
            return None;
        }
        self.asking = Asking::Prompt;
        self.taken_back = true;
        self.pending = None;
        Some(Prompt::Answer(Response::Card(None).json()))
    }

    /// A command on a pile (sent at index 0, where the client found it): the card list asks which card of the pile (the
    /// original's "Select the monster(s) to Special Summon from your Extra Deck.", 26), even for one (#92: a lone Synchro
    /// went straight to its materials, unnamed, with no way back; a Graveyard effect was activated unread, the player's
    /// call, 2026-12-28). Closed with no pick, it asks the pending prompt again.
    pub(super) fn pile_command(&mut self, m: &Json, cmd: CardCommand) -> Option<Prompt> {
        let ask = Ask::lenient(m).ok()??;
        let (lists, kind) = command_lists(&ask);
        let &(list, _, action) = lists.iter().find(|(_, bit, _)| *bit == cmd.command)?;
        let pile = table_place(cmd.player, cmd.zone, 0);
        let candidates: Vec<(usize, &Loc)> = command_list(&ask, list)
            .into_iter()
            .map(|(loc, _)| loc)
            .enumerate()
            .filter(|(_, loc)| self.command_place(loc).is_some_and(|p| p & 0xFFFF == pile))
            .collect();
        match candidates[..] {
            [] => None,
            _ => {
                let text = match (cmd.command, cmd.zone) {
                    (2, zone::EXTRA) => text::SPSUMMON_EXTRA,
                    (2, _) => text::SPSUMMON,
                    _ => text::SELECT_EFFECT,
                };
                let selects: Vec<Loc> = candidates.iter().map(|(_, loc)| (*loc).clone()).collect();
                let out = self.card_list(&CardList { selects, min: 0, max: 1, cancelable: false, ordered: false }, Some(text));
                self.asking = Asking::Choice { kind, action, candidates: candidates.iter().map(|(i, _)| *i).collect() };
                self.picks.clear();
                Some(Prompt::Client(out))
            }
        }
    }

    /// The Surrender entry (bit 10) on the player's Deck (zone 0xD, index 0), where Konami's menu has it (the issue's
    /// "hover over our deck"), when the duel allows it. The pile is not highlighted for it (0x50A690 lights piles for
    /// bits 0x808 only), the menu opens on a click all the same (live).
    pub(super) fn add_surrender(&self, map: &mut Vec<(u32, u32)>) {
        if !self.surrender {
            return;
        }
        let place = table_place(CLIENT, zone::DECK, 0);
        match map.iter_mut().find(|(p, _)| *p == place) {
            Some((_, bits)) => *bits |= 1 << menu::SURRENDER,
            None => map.push((place, 1 << menu::SURRENDER)),
        }
    }

    /// The menu's Surrender: "Do you surrender?" (Yes/No), or from before the fifth turn (a turn is either player's) the
    /// OK dialog that says Surrender opens from then (DLG_Text 6 and 82, the original's own).
    fn surrender_dialog(&mut self) -> Prompt {
        let early = self.turns < SURRENDER_TURN;
        self.asking = if early { Asking::SurrenderEarly } else { Asking::Surrender };
        let mut out = message(&[entry::TEXT | if early { text::SURRENDER_EARLY } else { text::SURRENDER }]);
        out.push(Cmd::Dialog { kind: if early { dialog::OK } else { dialog::YES_NO }, message: dialog::FROM_ENTRIES, param: 0 }.message());
        Prompt::Client(out)
    }

    /// A tag duel's partner wants to surrender: whether this player does too (Yes/No), in a window of its own while the
    /// engine waits on the partner. The table takes the answer, not this view.
    pub fn partner_surrenders(&mut self, name: &str) -> Vec<Message> {
        let mut out = vec![];
        let words = partner_surrenders_words(self.lang).replace("%s", name);
        let text = self.text(&mut out, &words);
        out.extend(message(&[entry::TEXT | text]));
        out.push(Cmd::Dialog { kind: dialog::YES_NO, message: dialog::FROM_ENTRIES, param: 0 }.message());
        out
    }

    /// The answer to the Surrender dialog: Yes ends the duel for the player ([`Translator::conceded`], the table or the
    /// NPC duel sends the end), anything else gives the prompt back.
    pub(super) fn surrender_answer(&mut self, yes: bool) -> Option<Prompt> {
        if yes {
            self.conceded = true;
            self.pending = None;
            return Some(Prompt::Client(vec![]));
        }
        let m = self.pending.clone()?;
        Some(self.prompt(&m))
    }

    /// What the player's client and its opponent's get when the player surrendered, as Konami's server sent it (every
    /// log of a surrender): the surrendering player's LP set to 0, then the duel's end with reason 12 (command 0x35,
    /// RunSurrender, has no handler in the client). `loser` is whether this view's player is the one who surrendered.
    pub fn surrender_end(&mut self, loser: bool) -> Vec<Message> {
        self.result = Some(if loser { result::LOST } else { result::WON });
        if loser {
            self.stats.surrendered_on_turn = Some(self.turns.max(1));
        }
        surrender_commands(loser)
    }

    /// The view of each pile that can be looked through, at its index 0: both players' Graveyards and banished piles and
    /// the player's own extra deck, when not empty. It is the menu's "See Details" (bit 1): the game shows no menu for a
    /// place with Confirm alone (0x50AC20), so on the player's own turn those piles opened on a click with nothing to tell
    /// of it. A pile lights up only when something can be done with it (#16): the field highlights one whose bits have
    /// Activate Effect or Confirm (0x808, 0x50A690), so a pile a Special Summon is possible from (bit 2) gets Confirm.
    pub(super) fn add_pile_views(&self, map: &mut Vec<(u32, u32)>) {
        for (player, zone) in [(CLIENT, zone::GRAVE), (CPU, zone::GRAVE), (CLIENT, zone::REMOVED), (CPU, zone::REMOVED), (CLIENT, zone::EXTRA)] {
            if self.sides[player as usize].zones.get(&zone).is_none_or(Vec::is_empty) {
                continue;
            }
            let place = table_place(player, zone, 0);
            let summons = map.iter().any(|(p, bits)| *p == place && bits & 1 << menu::SPECIAL_SUMMON != 0);
            let bit = if summons { menu::CONFIRM } else { menu::DETAILS };
            match map.iter_mut().find(|(p, _)| *p == place) {
                Some((_, bits)) => *bits |= 1 << bit,
                None => map.push((place, 1 << bit)),
            }
        }
    }

    /// A pile's view: its cards from the bottom in a card list with no picks (max 0: dlg_cardlist.swf ignores card
    /// clicks, and a right-click closes it), under the pile's title. A Graveyard or banished pile lists from its top, newest
    /// first, as card choices do (`field_order`).
    pub(super) fn pile_view(&self, player: u32, zone: u32) -> Option<Vec<Message>> {
        let title = PILE_TITLES.iter().find(|(z, _)| *z == zone)?.1 + (player != CLIENT) as u32;
        if zone == zone::EXTRA && player != CLIENT {
            return None;
        }
        self.pile_list(player, zone, title)
    }

    fn pile_list(&self, player: u32, zone: u32, title: u32) -> Option<Vec<Message>> {
        let cards = self.sides.get(player as usize)?.zones.get(&zone).filter(|c| !c.is_empty())?;
        let mut rows: Vec<u32> = cards
            .iter()
            .enumerate()
            .map(|(index, c)| self.shown_row(&Place { player, zone, index, face_up: true, defense: false }, c.row))
            .collect();
        if matches!(zone, zone::GRAVE | zone::REMOVED) {
            rows.reverse();
        }
        let mark = if player == CLIENT { 0 } else { list::OPPONENTS };
        let mut out = vec![command(cmd::LIST_BEGIN, [rows.len() as u32, 0, 0, 0])];
        out.extend(fours(cmd::LIST_ROWS, &rows));
        out.extend(fours(cmd::LIST_MARKS, &vec![mark; rows.len()]));
        out.extend(message(&[entry::TEXT | title]));
        out.push(command(cmd::CARD_LIST, [CLIENT, list::PICK_ANY, 1, 0]));
        Some(out)
    }

    /// The engine response for the client's card command, if it names a listed card (its first entry: `command`
    /// asks which when there are several).
    pub fn answer(&mut self, cmd: CardCommand) -> Option<Json> {
        self.answer_response(cmd).map(|r| r.json())
    }

    pub(super) fn answer_response(&mut self, cmd: CardCommand) -> Option<Response> {
        let (_, kind, action, indices) = self.listed(&cmd)?;
        self.pending = None;
        Some(Response::command(kind, action, Some(indices[0])))
    }

    /// The pending prompt's entries the client's card command names: the list, the response's type and action, and
    /// the entries' indices in the list (several when the card offers the command more than once).
    pub(super) fn listed(&self, cmd: &CardCommand) -> Option<(&'static str, u64, u64, Vec<usize>)> {
        let ask = Ask::lenient(self.pending.as_ref()?).ok()??;
        let (lists, kind) = command_lists(&ask);
        // The client looks a card's commands up at (zone 0, index slot) for monsters and (zone 5, index slot) for
        // Spells/Traps (0x50A690), but sends the one picked with the card's own place, (zone slot, index 0) (live: an
        // attack from the second monster slot came as zone 1, index 0). The Field Zone is looked up and sent alike, as
        // (zone 10, index 0) (live: a Set Field Spell's menu opened only once its commands were keyed so).
        let (zone, index) = match (cmd.zone, cmd.index) {
            (z @ 1..=4, 0) => (0, z as usize),
            (z @ 6..=9, 0) => (5, z as usize - 5),
            (z, i) => (z, i as usize),
        };
        let place = table_place(cmd.player, zone, index);
        for &(list, bit, action) in lists {
            if bit != cmd.command {
                continue;
            }
            let at: Vec<usize> = command_list(&ask, list).iter().enumerate().filter(|(_, (loc, _))| self.command_place(loc) == Some(place)).map(|(i, _)| i).collect();
            if !at.is_empty() {
                return Some((list, kind, action, at));
            }
        }
        None
    }
}

/// A surrender's two commands for a view whose player (player 0) is the one who surrendered (`loser`) or the other.
pub fn surrender_commands(loser: bool) -> Vec<Message> {
    let (result, player) = if loser { (result::LOST, CLIENT) } else { (result::WON, CPU) };
    vec![command(cmd::SET_LP, [player, 0, 0, 0]), command(cmd::DUEL_END, [result, SURRENDERED, 0, 0])]
}
