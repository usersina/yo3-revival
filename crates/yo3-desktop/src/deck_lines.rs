//! The lines of a deck list, shared by Settings → Singleplayer → Your data → EDOPro decks and the Multiplayer tab's Decks
//! form: each deck with Rename (the pencil: the line becomes a field, Enter or the check keeps it, Esc or the cross
//! takes it back, a name the server would refuse is said under it as it is typed), Save it for EDOPro and Delete (the
//! bin, which asks first in a dialog the screen draws).
use iced::widget::{Space, column, row, text, text_input};
use iced::{Alignment::Center, Element, Length::Fill};
use yo3_skin::{Icon, color};

/// A deck being renamed: its name now and the name typed so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Renaming {
    pub old: String,
    pub draft: String,
}

impl Renaming {
    pub fn new(old: &str) -> Renaming { Renaming { old: old.to_owned(), draft: old.to_owned() } }

    /// Why the typed name can't be kept, as the server would say it (`yo3_server::ydk::deck_name_problem`), or another of
    /// `decks` has it (case aside, as Windows names files). None for the deck's own name: keeping it changes nothing.
    pub fn problem(&self, decks: &[String]) -> Option<String> {
        let new = self.draft.trim();
        if new == self.old { return None }
        if let Some(why) = yo3_server::ydk::deck_name_problem(new) { return Some(why) }
        decks.iter().any(|d| d != &self.old && d.eq_ignore_ascii_case(new)).then(|| format!("You already have a deck named \"{new}\"."))
    }

    /// Whether the check (or Enter) does anything: a new name with no problem.
    pub fn ready(&self, decks: &[String]) -> bool { self.draft.trim() != self.old && self.problem(decks).is_none() }
}

/// The rename field's id, focused when the pencil is pressed.
pub fn field_id() -> iced::widget::Id { iced::widget::Id::new("deck-rename") }

/// What each action sends.
pub struct Actions<M> {
    pub rename: fn(Option<String>) -> M,
    pub draft: fn(String) -> M,
    pub keep: M,
    pub export: fn(String) -> M,
    pub delete: fn(String) -> M,
}

/// One line per deck; `renaming` turns its deck's line into the field. `idle`: no request is running (the buttons work);
/// `changeable`: Rename and Delete work too (not while the game is open: it would save the old deck back).
pub fn lines<'a, M: Clone + 'a>(decks: &'a [String], renaming: Option<&'a Renaming>, idle: bool, changeable: bool, on: Actions<M>) -> Element<'a, M> {
    let mut lines = column![].spacing(2);
    for deck in decks {
        let icon = yo3_skin::icon(Icon::Deck, 15.0, color::INK_SOFT);
        match renaming.filter(|r| &r.old == deck) {
            Some(r) => {
                let ready = idle && r.ready(decks);
                let mut field = text_input("The deck's name", &r.draft).id(field_id()).on_input(on.draft).style(yo3_skin::field).padding([3, 7]).size(14).width(Fill);
                if ready { field = field.on_submit(on.keep.clone()) }
                let line = row![icon, field,
                    yo3_skin::icon_button(Icon::Check, ready.then(|| on.keep.clone()), "Keep this name", false),
                    yo3_skin::icon_button(Icon::Cross, Some((on.rename)(None)), "Cancel", false)].spacing(8).align_y(Center);
                lines = lines.push(line);
                if let Some(why) = r.problem(decks) {
                    lines = lines.push(row![Space::new().width(23), text(why).size(13).color(color::BAD)]);
                }
            }
            None => {
                // Another line being renamed keeps the others' buttons off, so one change happens at a time.
                let free = idle && renaming.is_none();
                let change = free && changeable;
                let (rename_tip, delete_tip) = if changeable { ("Rename it", "Delete it") } else { ("Rename it once the game is closed", "Delete it once the game is closed") };
                lines = lines.push(row![icon, text(deck.as_str()).size(14).color(color::INK).width(Fill),
                    yo3_skin::icon_button(Icon::Pencil, change.then(|| (on.rename)(Some(deck.clone()))), rename_tip, false),
                    yo3_skin::icon_button(Icon::Save, free.then(|| (on.export)(deck.clone())), "Save it for EDOPro", false),
                    yo3_skin::icon_button(Icon::Trash, change.then(|| (on.delete)(deck.clone())), delete_tip, false),
                ].spacing(8).align_y(Center));
            }
        }
    }
    lines.into()
}

/// The question before a deck is deleted, for the screen's dialog: its title and what happens.
pub fn delete_question(deck: &str) -> (&'static str, String) {
    ("Delete this deck?", format!("\"{deck}\" is deleted from the server, and from the game's Load Deck the next time you press PLAY, on every PC you play on."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_name_is_checked_as_it_is_typed() {
        let decks = vec!["Dragons".to_owned(), "Spells".to_owned()];
        let mut r = Renaming::new("Dragons");
        assert!(!r.ready(&decks) && r.problem(&decks).is_none(), "its own name: nothing to keep, nothing wrong");
        r.draft = "SPELLS".into();
        assert_eq!(r.problem(&decks).as_deref(), Some("You already have a deck named \"SPELLS\"."));
        r.draft = "Red-Eyes: Dark".into();
        assert_eq!(r.problem(&decks).as_deref(), Some("A deck's name can't hold :"));
        r.draft = "  ".into();
        assert_eq!(r.problem(&decks).as_deref(), Some("A deck needs a name."));
        r.draft = " Red-Eyes Dark Dragoon & King Calamity ".into();
        assert!(r.ready(&decks));
    }
}
