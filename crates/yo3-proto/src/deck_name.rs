//! What a deck may be called: one rule for the server, the launcher and Desktop. The connection DLL has the same one in C
//! (tools/mod/deck-name.h), and both are tested against `tests/deck_names.txt`.
//!
//! The game keeps each deck as `<name>.y3d`, so a name is what Windows can name a file, and two names that differ in case
//! only are one deck. A name from outside (a file's name, a typed one) goes through [`tidy`], which always gives a name
//! that works; [`free`] then finds one no other deck has.

use unicode_normalization::UnicodeNormalization;

/// The most characters of a name: what Edit Deck's Save dialog takes (`yo3_data::added::DECK_NAME_MAX`).
pub const MAX_CHARS: usize = 32;
/// The most bytes (UTF-8): what the server reads of a deck's name.
pub const MAX_BYTES: usize = 64;
/// The name of a deck whose own has nothing left to use.
pub const DEFAULT: &str = "New deck";

fn forbidden(c: char) -> bool { c.is_control() || "\\/:*?\"<>|".contains(c) }

/// Characters that draw nothing or turn the text around: two names could look the same with them.
fn invisible(c: char) -> bool {
    matches!(c, '\u{AD}' | '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{FE00}'..='\u{FE0F}' | '\u{FEFF}' | '\u{FFFD}')
}

/// Whether Windows keeps the name for a device, whatever comes after a dot (`NUL`, `con.old`, `COM1`).
pub fn device(name: &str) -> bool {
    let base = name.split('.').next().unwrap_or_default().trim_end().to_ascii_uppercase();
    matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (base.len() == 4 && (base.starts_with("COM") || base.starts_with("LPT")) && base.as_bytes()[3].is_ascii_digit())
}

/// `name` cut to `chars` characters and `bytes` bytes, without a space or dot at its end.
fn cut(name: &str, chars: usize, bytes: usize) -> &str {
    let end = name.char_indices().map(|(at, c)| at + c.len_utf8()).take(chars).take_while(|&end| end <= bytes).last().unwrap_or(0);
    name[..end].trim_end_matches([' ', '.'])
}

/// `name` with each accent in its letter (Unicode's NFC): a Mac's files have them apart, and the two look the same. Edit
/// Deck does it with Windows' own (`desk_tidy`, tools/mod/deck-desk.h).
pub fn composed(name: &str) -> String { name.nfc().collect() }

/// Any text as a name that works: accents in their letters, characters a file can't have become spaces, runs of spaces one, none at the ends, cut to
/// the length the game takes; no `$` at the start, which the game reads as the number of a text. [`DEFAULT`] when nothing is left. A name that works already comes back as it is.
pub fn tidy(name: &str) -> String {
    let spaced: String = name.nfc().filter(|&c| !invisible(c)).map(|c| if forbidden(c) || c.is_whitespace() { ' ' } else { c }).collect();
    let words = spaced.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    let mut out = cut(words.trim_start_matches(['$', ' ']), MAX_CHARS, MAX_BYTES).to_owned();
    if device(&out) { out = cut(&format!("Deck {out}"), MAX_CHARS, MAX_BYTES).to_owned() }
    if out.is_empty() { DEFAULT.into() } else { out }
}

/// Whether two names are one deck: case aside, as Windows names files.
pub fn same(a: &str, b: &str) -> bool { a == b || key(a) == key(b) }
fn key(name: &str) -> String { composed(name).to_lowercase() }

/// [`tidy`], then " (2)", " (3)"… when `taken` has the name: the words are cut to make room, never the number.
pub fn free<'a>(name: &str, taken: impl IntoIterator<Item = &'a str>) -> String {
    let taken: Vec<String> = taken.into_iter().map(key).collect();
    let base = tidy(name);
    let mut out = base.clone();
    let mut number = 1;
    // Each try ends in another number, so one of `taken.len() + 1` is free: this ends.
    while taken.contains(&key(&out)) {
        number += 1;
        let suffix = format!(" ({number})");
        out = format!("{}{suffix}", cut(&base, MAX_CHARS - suffix.len(), MAX_BYTES - suffix.len()));
    }
    out
}

/// Why a typed name can't be a deck's, as a sentence a player reads; None when it can.
pub fn problem(name: &str) -> Option<String> {
    if name.trim().is_empty() { return Some("A deck needs a name.".into()) }
    if let Some(c) = name.chars().find(|&c| forbidden(c) || invisible(c)) {
        return Some(if c.is_control() || invisible(c) { "A deck's name can't hold that character.".into() } else { format!("A deck's name can't hold {c}") })
    }
    if name.starts_with('$') { return Some("A deck's name can't start with $".into()) }
    if name.chars().count() > MAX_CHARS || name.len() > MAX_BYTES { return Some(format!("A deck's name is at most {MAX_CHARS} characters.")) }
    if name.ends_with(['.', ' ']) { return Some("A deck's name can't end with a dot or a space.".into()) }
    if device(name) { return Some(format!("Windows keeps \"{name}\" for itself: pick another name.")) }
    None
}

/// Whether a file can have the name: for names already in use, which may be longer than new ones.
pub fn fits_a_file(name: &str) -> bool {
    !name.is_empty() && name.len() <= MAX_BYTES && !name.ends_with(['.', ' ']) && !name.chars().any(forbidden) && !device(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An accent apart from its letter (a file from a Mac) and in it are one name.
    #[test]
    fn a_split_accent_is_the_same_name() {
        let (apart, one) = ("Cafe\u{301} Poke\u{301}mon", "Café Pokémon");
        assert_eq!(tidy(apart), one);
        assert!(same(apart, one) && same(apart, "CAFÉ POKÉMON"));
        assert_eq!(free(one, [apart]), "Café Pokémon (2)");
    }

    /// `tests/deck_names.txt`: `given<TAB>kept` lines, `\xNN` a byte.
    fn cases() -> Vec<(String, String)> {
        let plain = |s: &str| {
            let (mut out, bytes, mut i) = (vec![], s.as_bytes(), 0);
            while i < bytes.len() {
                if bytes[i..].starts_with(b"\\x") { out.push(u8::from_str_radix(&s[i + 2..i + 4], 16).unwrap()); i += 4 } else { out.push(bytes[i]); i += 1 }
            }
            String::from_utf8(out).unwrap()
        };
        include_str!("../tests/deck_names.txt").lines().filter(|l| !l.starts_with('#') && !l.is_empty())
            .map(|l| l.split_once('\t').unwrap()).map(|(a, b)| (plain(a), plain(b))).collect()
    }

    #[test]
    fn any_text_becomes_a_name_that_works() {
        assert!(cases().len() > 20);
        for (given, kept) in cases() {
            assert_eq!(tidy(&given), kept, "{given:?}");
            assert_eq!(tidy(&kept), kept, "tidying again changes nothing");
            assert!(problem(&kept).is_none() && fits_a_file(&kept), "{kept:?}: {:?}", problem(&kept));
        }
    }

    #[test]
    fn a_free_name_is_always_found_and_keeps_its_number() {
        let long = "x".repeat(200);
        let mut have: Vec<String> = vec![];
        for _ in 0..120 {
            let next = free(&long, have.iter().map(String::as_str));
            assert!(problem(&next).is_none() && !have.iter().any(|h| same(h, &next)), "{next}");
            have.push(next);
        }
        assert_eq!((have[0].as_str(), have[1].as_str(), have[119].as_str()), (&*"x".repeat(32), &*format!("{} (2)", "x".repeat(28)), &*format!("{} (120)", "x".repeat(26))));
        assert_eq!(free("dragons", ["Dragons"]), "dragons (2)", "one file on Windows");
        assert_eq!(free("Dragons (2)", ["Dragons (2)"]), "Dragons (2) (2)");
        let wide = "デ".repeat(40);
        let first = free(&wide, []);
        assert_eq!(first.len(), 63);
        assert!(free(&wide, [first.as_str()]).ends_with(" (2)"));
    }

    #[test]
    fn a_typed_name_says_whats_wrong() {
        assert_eq!(problem("Red-Eyes: Dark").as_deref(), Some("A deck's name can't hold :"));
        assert_eq!(problem("  ").as_deref(), Some("A deck needs a name."));
        assert_eq!(problem(&"x".repeat(33)).as_deref(), Some("A deck's name is at most 32 characters."));
        assert!(problem("nul.old").unwrap().contains("Windows"));
        assert!(problem("Dark.Magic").is_none());
        assert!(fits_a_file(&"x".repeat(64)) && !fits_a_file(&"x".repeat(65)) && !fits_a_file("a/b"), "longer names of before stay");
    }
}
