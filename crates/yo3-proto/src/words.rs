//! The words of the windows we added to the game, in the game's seven languages (`words.txt`, one table for the server,
//! the launcher, the connection DLL and the Flash movies).
//!
//! A sentence is kept as what it says ([`Said`]), not as text: [`said!`]`("{0} left.", name)`. It becomes text where the
//! reader is known ([`Said::in_lang`]), so one thing said to two players reads in each one's language. Printed as it is
//! it is English (logs, the chat's commands). `tools/mod/test_words.py` checks that every key in the code is in the table.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, OnceLock};

/// The game's own numbers for its languages; 7, Chinese, plays in English.
pub const JAPANESE: u32 = 0;
pub const ENGLISH: u32 = 1;
/// How many languages a name can be in: the numbers below 7.
pub const LANGUAGES: usize = 7;

/// The table's rows after the English key, in the game's order, English itself left out.
const CODES: [&str; 6] = ["ja", "de", "fr", "it", "es", "ko"];

fn table() -> &'static HashMap<String, [String; 6]> {
    static TABLE: OnceLock<HashMap<String, [String; 6]>> = OnceLock::new();
    TABLE.get_or_init(|| parse(include_str!("words.txt")))
}

fn parse(text: &str) -> HashMap<String, [String; 6]> {
    let mut words: HashMap<String, [String; 6]> = HashMap::new();
    let mut key: Option<String> = None;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let line = line.replace("\\n", "\n");
        if line.is_empty() {
            key = None;
        } else if let Some(k) = &key {
            let row = words.entry(k.clone()).or_default();
            if let Some((code, said)) = line.split_once(' ')
                && let Some(at) = CODES.iter().position(|c| *c == code)
            {
                row[at] = said.to_string();
            }
        } else {
            key = Some(line);
        }
    }
    words
}

/// A key as English text: without the `@place` that tells two uses of one word apart.
fn english(key: &str) -> &str {
    key.split_once('@').map_or(key, |(word, _)| word)
}

/// The table's text for `key`, its `{0}`s not filled in yet.
fn template(key: &str, lang: u32) -> &str {
    let at = match lang {
        0 => 0,
        2..=6 => lang as usize - 1,
        _ => return english(key),
    };
    match table().get(key) {
        Some(row) if !row[at].is_empty() => &row[at],
        _ => english(key),
    }
}

/// Something said to a player, in no language yet.
#[derive(Clone, Debug)]
pub enum Said {
    /// A row of the table and what fills its `{0}`, `{1}`...
    Word(&'static str, Vec<Said>),
    /// A name, a number, or text in no language of ours.
    Plain(String),
    /// A name that has one form per language, such as a card's.
    Each(Arc<[String; LANGUAGES]>),
    /// Several, one after the other with this text between them.
    Join(&'static str, Vec<Said>),
}

/// `said!("{0} left.", name)`: a row of `words.txt`, by its English text.
#[macro_export]
macro_rules! said {
    ($key:literal $(, $arg:expr)* $(,)?) => {
        $crate::words::Said::Word($key, vec![$($crate::words::Said::from($arg)),*])
    };
}

impl Said {
    pub fn in_lang(&self, lang: u32) -> String {
        match self {
            Said::Plain(text) => text.clone(),
            Said::Each(names) => names.get(lang as usize).filter(|n| !n.is_empty()).unwrap_or(&names[ENGLISH as usize]).clone(),
            Said::Join(between, parts) => parts.iter().map(|p| p.in_lang(lang)).collect::<Vec<_>>().join(between),
            Said::Word(key, args) => {
                let args: Vec<String> = args.iter().map(|a| a.in_lang(lang)).collect();
                fill(template(key, lang), &args)
            }
        }
    }

    /// "A", "A and B", "A, B and C".
    pub fn list(mut parts: Vec<Said>) -> Said {
        match parts.pop() {
            None => Said::from(""),
            Some(last) if parts.is_empty() => last,
            Some(last) => said!("{0} and {1}", Said::Join(", ", parts), last),
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Said::Plain(text) if text.is_empty())
    }
}

/// `{0}` and the rest filled in, in one pass: a name that looks like a place to fill stays as it is.
fn fill(template: &str, args: &[String]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(at) = rest.find('{') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let arg = rest.as_bytes().get(1).filter(|b| b.is_ascii_digit() && rest.as_bytes().get(2) == Some(&b'}'));
        match arg.and_then(|b| args.get(usize::from(b - b'0'))) {
            Some(arg) => {
                out.push_str(arg);
                rest = &rest[3..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// English, for the log and for whoever has no language.
impl fmt::Display for Said {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.in_lang(ENGLISH))
    }
}

impl std::error::Error for Said {}

impl From<&str> for Said {
    fn from(text: &str) -> Said {
        Said::Plain(text.to_string())
    }
}

impl From<String> for Said {
    fn from(text: String) -> Said {
        Said::Plain(text)
    }
}

impl From<&String> for Said {
    fn from(text: &String) -> Said {
        Said::Plain(text.clone())
    }
}

impl From<&Said> for Said {
    fn from(said: &Said) -> Said {
        said.clone()
    }
}

macro_rules! from_number {
    ($($t:ty),*) => { $(impl From<$t> for Said {
        fn from(n: $t) -> Said {
            Said::Plain(n.to_string())
        }
    })* };
}
from_number!(u8, u16, u32, u64, usize, i32, i64);

/// Two say the same when their English does.
impl PartialEq for Said {
    fn eq(&self, other: &Said) -> bool {
        self.to_string() == other.to_string()
    }
}

impl Eq for Said {}

impl PartialEq<str> for Said {
    fn eq(&self, other: &str) -> bool {
        self.in_lang(ENGLISH) == other
    }
}

impl PartialEq<&str> for Said {
    fn eq(&self, other: &&str) -> bool {
        self.in_lang(ENGLISH) == *other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sentence_reads_in_each_readers_language() {
        let left = said!("{0} left.", "Yugi");
        assert_eq!(left.to_string(), "Yugi left.");
        assert_eq!(left.in_lang(2), "Yugi ist gegangen.");
        assert_eq!(left.in_lang(0), "Yugiが退出しました。");
        assert_eq!(left.in_lang(6), "Yugi이(가) 나갔습니다.");
        // Chinese plays in English, and so does a number that is no language.
        assert_eq!(left.in_lang(7), "Yugi left.");
        assert_eq!(left.in_lang(99), "Yugi left.");
    }

    #[test]
    fn what_fills_a_sentence_is_in_the_same_language() {
        let size = said!("The {0} has {1} cards: at most 15.", said!("Side Deck"), 16);
        assert_eq!(size.to_string(), "The Side Deck has 16 cards: at most 15.");
        assert_eq!(size.in_lang(0), "サイドデッキは16枚です。15枚までです。");
    }

    #[test]
    fn a_card_has_its_name_in_the_language_or_its_english_one() {
        let mut names: [String; LANGUAGES] = Default::default();
        names[1] = "Dark Magician".into();
        names[2] = "Dunkler Magier".into();
        let card = Said::Each(Arc::new(names));
        assert_eq!(card.in_lang(2), "Dunkler Magier");
        assert_eq!(card.in_lang(3), "Dark Magician");
        assert_eq!(card.in_lang(7), "Dark Magician");
    }

    #[test]
    fn a_name_with_braces_is_not_filled_in_again() {
        assert_eq!(said!("{0} joined in {1}'s place.", "{1}", "{0}").to_string(), "{1} joined in {0}'s place.");
        assert_eq!(said!("{0} left.", "{").to_string(), "{ left.");
    }

    #[test]
    fn one_word_of_two_places_shows_without_its_place() {
        assert_eq!(said!("Open@lobby").to_string(), "Open");
        assert_eq!(said!("Open@lobby").in_lang(2), "Offen");
        assert_eq!(said!("Open").in_lang(2), "Öffnen");
    }

    #[test]
    fn a_list_is_read_as_one() {
        let list = |names: &[&str]| Said::list(names.iter().map(|n| Said::from(*n)).collect());
        assert_eq!(list(&[]), "");
        assert_eq!(list(&["A"]), "A");
        assert_eq!(list(&["A", "B"]), "A and B");
        assert_eq!(list(&["A", "B", "C"]).in_lang(2), "A, B und C");
    }

    /// Each row: all six languages, and the English text's `{0}`s, each once, in every one.
    #[test]
    fn the_table_is_whole() {
        let places = |text: &str| -> Vec<char> {
            let mut found: Vec<char> = text.match_indices('{').filter_map(|(at, _)| text[at + 1..].chars().next()).collect();
            found.sort_unstable();
            found.dedup();
            found
        };
        assert!(table().len() > 300);
        for (key, row) in table() {
            for (code, text) in CODES.iter().zip(row) {
                assert!(!text.is_empty(), "{key:?} has no {code}");
                assert_eq!(places(text), places(key), "{key:?} in {code}");
                assert_eq!(text.trim(), text, "{key:?} in {code}");
            }
        }
    }
}
