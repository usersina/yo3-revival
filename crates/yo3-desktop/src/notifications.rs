//! The notifications the launcher showed, kept behind the title bar's bell: every toast (Settings', Setup's, the main
//! screen's) and every notice meant for the bell alone, newest first, saved in `launcher.db` so they outlast a restart.
//! What each one can still do (its Retry, its Fix…) lives only while the launcher that raised it runs; what is saved is
//! its sentence, its details, whether it was good news, and when.
use serde::{Deserialize, Serialize};

/// How many are kept: the oldest beyond this go.
pub const KEEP: usize = 100;

/// One notification as it is saved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// When it was told, in milliseconds since 1970, made unique (`Clock::next`): its place in the list and its key.
    pub id: i64,
    pub summary: String,
    #[serde(default)]
    pub details: Option<String>,
    /// Good news (a backup put back), not a problem.
    pub good: bool,
    /// A player's own slip (a wrong password): nothing to report.
    #[serde(default)]
    pub plain: bool,
}

impl Entry {
    /// What its copy button puts on the clipboard: the sentence, its details, and when (local time).
    pub fn copy_text(&self) -> String { copy_text(&self.summary, self.details.as_deref(), Some(self.id)) }
}

/// A notification's text for the clipboard: `summary`, then `details` after a blank line, then when it was told.
pub fn copy_text(summary: &str, details: Option<&str>, id: Option<i64>) -> String {
    let mut out = summary.trim().to_owned();
    if let Some(details) = details.map(str::trim).filter(|d| !d.is_empty()) { out.push_str("\n\n"); out.push_str(details) }
    if let Some(at) = id.and_then(local) { out.push_str(&format!("\n\n{}", at.format("%Y-%m-%d %H:%M:%S"))) }
    out
}

/// The longest sentence a notification shows whole: about four lines of a toast.
pub const LONG: usize = 170;

/// A sentence too long for a notification, cut after a word ("…" said); `None` when it fits. The rest shows on demand
/// ("Show more"), so a long message never fills the corner or the bell's list.
pub fn cut(summary: &str) -> Option<String> {
    let first = summary.split("\n\n").next().unwrap_or_default().trim();
    if first.chars().count() <= LONG { return (first != summary.trim()).then(|| first.to_owned()) }
    let end = first.char_indices().nth(LONG).map_or(first.len(), |(at, _)| at);
    let head = &first[..end];
    Some(format!("{}…", head.rfind(char::is_whitespace).map_or(head, |at| &head[..at]).trim_end_matches([',', ' ', ':', ';'])))
}

/// What something done has to say: a sentence for the notification, and the rest behind its "Show more".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told { pub sentence: String, pub details: Option<String> }

impl Told {
    /// From a server's answer: its `summary` and `details`, or a `message` alone (every other answer, and older servers).
    pub fn of(answer: &serde_json::Value, otherwise: &str) -> Self {
        let text = |key: &str| answer[key].as_str().filter(|t| !t.is_empty()).map(str::to_owned);
        match text("summary") {
            Some(sentence) => Self { sentence, details: text("details") },
            None => Self { sentence: text("message").unwrap_or_else(|| otherwise.into()), details: None },
        }
    }
}

fn local(id: i64) -> Option<chrono::DateTime<chrono::Local>> {
    chrono::DateTime::from_timestamp_millis(id).map(|at| at.with_timezone(&chrono::Local))
}

/// When a notification came, said shortly: "Just now", "5 min ago", "Today, 14:02", or a date.
pub fn when(id: i64, now_ms: i64) -> String {
    let ago = (now_ms - id).max(0) / 1000;
    if ago < 60 { return "Just now".into() }
    if ago < 3600 { return format!("{} min ago", ago / 60) }
    let (Some(at), Some(now)) = (local(id), local(now_ms)) else { return String::new() };
    if at.date_naive() == now.date_naive() { at.format("Today, %H:%M").to_string() } else { at.format("%b %-d, %H:%M").to_string() }
}

/// Milliseconds since 1970, now.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// Unique ids in order: the time now, or one past the last id given when two come in the same millisecond (or the clock
/// went back).
#[derive(Clone, Copy, Debug, Default)]
pub struct Clock { last: i64 }
impl Clock {
    pub fn next(&mut self, now_ms: i64) -> i64 { self.last = now_ms.max(self.last + 1); self.last }
    /// Ids already taken (the saved list) are never given again.
    pub fn after(&mut self, id: i64) { self.last = self.last.max(id) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_in_order_even_in_one_millisecond() {
        let mut clock = Clock::default();
        assert_eq!([clock.next(1000), clock.next(1000), clock.next(999)], [1000, 1001, 1002]);
        clock.after(5000);
        assert_eq!(clock.next(1003), 5001, "never an id the saved list has");
    }

    #[test]
    fn the_copy_holds_the_sentence_its_details_and_when() {
        let entry = Entry { id: 1_765_500_000_000, summary: "The server couldn't start.".into(), details: Some("port 7443 in use\n".into()), good: false, plain: false };
        let text = entry.copy_text();
        assert!(text.starts_with("The server couldn't start.\n\nport 7443 in use\n\n20"), "{text}");
        assert_eq!(copy_text(" Saved. ", Some("  "), None), "Saved.", "no empty details, no time without one");
    }

    #[test]
    fn a_long_sentence_is_cut_after_a_word_and_a_short_one_is_not() {
        assert_eq!(cut("The deck is saved."), None);
        let long = format!("Imported \"Dragons\". Left out: {}", ["Galaxy Cyclone"; 30].join(", "));
        let shown = cut(&long).unwrap();
        assert!(shown.chars().count() <= LONG + 1 && shown.ends_with("…") && long.starts_with(shown.trim_end_matches('…')), "{shown}");
        assert!(!shown.ends_with(",…"), "{shown}");
        assert_eq!(cut("Imported.\n\nLink Monsters: 1 card").as_deref(), Some("Imported."), "its first paragraph is the sentence");
        assert_eq!(cut(&"é".repeat(400)).unwrap().chars().count(), LONG + 1, "no space to cut at, and not a byte position");
    }

    #[test]
    fn an_answer_is_told_by_its_summary_or_whole_from_an_older_server() {
        let new = serde_json::json!({ "summary": "Imported.", "details": "Link Monsters: 1 card", "message": "Imported.\n\nLink Monsters: 1 card" });
        assert_eq!(Told::of(&new, "Done."), Told { sentence: "Imported.".into(), details: Some("Link Monsters: 1 card".into()) });
        assert_eq!(Told::of(&serde_json::json!({ "message": "Imported. Left out: Linkuriboh." }), "Done."), Told { sentence: "Imported. Left out: Linkuriboh.".into(), details: None });
        assert_eq!(Told::of(&serde_json::json!({}), "Done.").sentence, "Done.");
        assert_eq!(Told::of(&serde_json::json!({ "summary": "Imported.", "details": null }), "Done.").details, None);
    }

    #[test]
    fn when_says_how_long_ago_then_the_time() {
        let now = 1_765_500_000_000;
        assert_eq!(when(now - 5_000, now), "Just now");
        assert_eq!(when(now - 5 * 60_000, now), "5 min ago");
        assert_eq!(when(now + 9_000, now), "Just now", "a clock a little behind");
        let older = when(now - 3 * 86_400_000, now);
        assert!(!older.is_empty() && !older.starts_with("Today"), "{older}");
    }
}
