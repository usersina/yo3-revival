//! Card tags: a player's own marks on their cards (Edit Deck's Tag A–D, which the game keeps on the PC, and ours:
//! Destiny, Ace and Trump), kept on the server so they follow the player (docs/client-internals.md, "Edit Deck's Tags").
//!
//! A card's tags are one byte, the bits of [`Tag`], by CARD_Prop row, as the game's own mark byte (`KabanSelect+0x457E`)
//! will hold them once the connection DLL syncs it; bit 7 stays the DLL's. Ace and Trump are one card each per player
//! (every artwork of that card): tagging another card moves them. Anime is not a tag kept here: the server puts it on
//! anime cards ([`crate::profile::ANIME_TAG`] in their text), so nobody can take it off.
//!
//! Kept in `server.db` (`card_tags`); without a data folder (tests) in memory. A tag on a card the player no longer owns
//! is never shown or used: readers go through [`owned`], so a trade or gift needs no clean-up of its own.
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

pub const TABLE: &str = "CREATE TABLE IF NOT EXISTS card_tags (player_id INTEGER NOT NULL, row INTEGER NOT NULL,
    mask INTEGER NOT NULL, PRIMARY KEY (player_id, row));";

/// A tag, by its bit in a card's byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    A,
    B,
    C,
    D,
    Destiny,
    Ace,
    Trump,
}

/// Every tag, in the order players see them.
pub const ALL: [Tag; 7] = [Tag::Destiny, Tag::Ace, Tag::Trump, Tag::A, Tag::B, Tag::C, Tag::D];

/// The bits a tag byte may have (bit 7 is the connection DLL's own).
pub const BITS: u8 = 0x7F;

impl Tag {
    pub fn bit(self) -> u8 {
        match self { Tag::A => 1, Tag::B => 2, Tag::C => 4, Tag::D => 8, Tag::Destiny => 16, Tag::Ace => 32, Tag::Trump => 64 }
    }

    /// Its name, as the game's Tag filter and our chat show it.
    pub fn name(self) -> &'static str {
        match self { Tag::A => "Tag A", Tag::B => "Tag B", Tag::C => "Tag C", Tag::D => "Tag D", Tag::Destiny => "Destiny", Tag::Ace => "Ace", Tag::Trump => "Trump" }
    }

    /// The tag a player typed: destiny, ace, trump, or a–d (also "taga", "tag-a").
    pub fn parse(word: &str) -> Option<Tag> {
        let w: String = word.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        Some(match w.strip_prefix("tag").filter(|r| r.len() == 1).unwrap_or(&w) {
            "destiny" => Tag::Destiny,
            "ace" => Tag::Ace,
            "trump" => Tag::Trump,
            "a" => Tag::A,
            "b" => Tag::B,
            "c" => Tag::C,
            "d" => Tag::D,
            _ => return None,
        })
    }

    /// Whether a player has at most one card with it.
    pub fn unique(self) -> bool { matches!(self, Tag::Ace | Tag::Trump) }
}

/// The tags in a byte, in [`ALL`]'s order.
pub fn tags(mask: u8) -> Vec<Tag> { ALL.into_iter().filter(|t| mask & t.bit() != 0).collect() }

/// What tagging (`on`) or untagging `rows` (every owned artwork of one card) with `tag` changes: each changed row's new
/// byte (0: no tag left). A unique tag ([`Tag::unique`]) put on a card leaves every row of another card (`card_of` a
/// row's card, its Konami id).
pub fn change(current: &BTreeMap<u16, u8>, rows: &[u16], tag: Tag, on: bool, card_of: impl Fn(u16) -> u16) -> BTreeMap<u16, u8> {
    let mut changed = BTreeMap::new();
    let mut set = |row: u16, mask: u8| {
        if current.get(&row).copied().unwrap_or(0) != mask { changed.insert(row, mask); }
    };
    if on && tag.unique() {
        let cards: Vec<u16> = rows.iter().map(|&r| card_of(r)).collect();
        for (&row, &mask) in current {
            if mask & tag.bit() != 0 && !cards.contains(&card_of(row)) { set(row, mask & !tag.bit()) }
        }
    }
    for &row in rows {
        let mask = current.get(&row).copied().unwrap_or(0);
        set(row, if on { mask | tag.bit() } else { mask & !tag.bit() });
    }
    changed
}

/// `tags` less the rows the player doesn't own (`owned`: their collection by row).
pub fn owned(tags: BTreeMap<u16, u8>, owned: &BTreeMap<u16, u32>) -> BTreeMap<u16, u8> {
    tags.into_iter().filter(|(row, mask)| *mask & BITS != 0 && owned.get(row).is_some_and(|&n| n > 0)).collect()
}

/// The player's Ace and Trump as a duel reads them (`ace_monster`, `trump_card`: the card's first CARD_Prop row,
/// `first_row` of a tagged row; 0 when untagged), from their owned tags ([`owned`]).
pub fn signature(tags: &BTreeMap<u16, u8>, first_row: impl Fn(u16) -> u32) -> (u32, u32) {
    let of = |tag: Tag| tags.iter().find(|(_, m)| *m & tag.bit() != 0).map_or(0, |(&row, _)| first_row(row));
    (of(Tag::Ace), of(Tag::Trump))
}

/// What Edit Deck's OK is told besides the rows that changed (`changed`, [`answer`]'s): the player's Ace and Trump as
/// `=ACE TRUMP` (card rows, 0 for none) when either changed, which the DLL writes into the game's own record (no second
/// request), and a `#` line for each that left another card (`name_of` a card row's name), which Edit Deck shows in
/// the game's help line, as the chat's `tag` says it.
pub fn set_reply(changed: String, before: (u32, u32), after: (u32, u32), name_of: impl Fn(u32) -> String) -> String {
    let mut reply = changed;
    if before != after { reply.push_str(&format!("={} {}\n", after.0, after.1)) }
    for (tag, was, now) in [("Ace", before.0, after.0), ("Trump", before.1, after.1)] {
        if was != 0 && now != 0 && was != now { reply.push_str(&format!("#{tag} moved from {}: a player has one.\n", name_of(was))) }
    }
    reply
}

/// The player's Destiny cards in a duel's Deck (`deck`, CARD_Prop rows): the Konami ids of the cards tagged Destiny (on
/// any of their artworks) that the Deck holds, each once, in order. Destiny Draw draws one of them (#71).
pub fn destiny_cids(tags: &BTreeMap<u16, u8>, deck: &[u16], cid_of: impl Fn(u16) -> Option<u16>) -> Vec<u16> {
    let tagged: std::collections::BTreeSet<u16> = tags.iter().filter(|(_, m)| *m & Tag::Destiny.bit() != 0)
        .filter_map(|(row, _)| cid_of(*row)).collect();
    let in_deck: std::collections::BTreeSet<u16> = deck.iter().filter_map(|row| cid_of(*row)).collect();
    tagged.intersection(&in_deck).copied().collect()
}

/// Tags as the connection DLL reads them (`/web/card-tags`): a `row|byte` line per row.
pub fn listing(tags: &BTreeMap<u16, u8>) -> String {
    tags.iter().map(|(row, mask)| format!("{row}|{}\n", mask & BITS)).collect()
}

/// The rows of the printed cards the game never had (More cards, #146) as the connection DLL reads them
/// (`/web/card-tags/more`): a `first-last` line per run of rows, so Edit Deck shows their More pill.
pub fn more_listing(rows: impl IntoIterator<Item = u16>) -> String {
    let rows: std::collections::BTreeSet<u16> = rows.into_iter().collect();
    let mut out = String::new();
    let mut run: Option<(u16, u16)> = None;
    for row in rows {
        match run {
            Some((first, last)) if last.checked_add(1) == Some(row) => run = Some((first, row)),
            _ => {
                if let Some((first, last)) = run { out += &format!("{first}-{last}\n") }
                run = Some((row, row));
            }
        }
    }
    if let Some((first, last)) = run { out += &format!("{first}-{last}\n") }
    out
}

/// Tagging (`on`) or untagging one card from Edit Deck by one of its rows (`/web/card-tags/set`): every owned artwork
/// of the card changes (`card_of` a row's Konami id, `is_monster` for Ace); the rows that change, or why not.
pub fn set_row(owned: &BTreeMap<u16, u32>, current: &BTreeMap<u16, u8>, row: u16, tag: Tag, on: bool, card_of: impl Fn(u16) -> u16,
               is_monster: bool) -> Result<BTreeMap<u16, u8>, yo3_proto::words::Said> {
    if !owned.get(&row).is_some_and(|&n| n > 0) { return Err(yo3_proto::said!("You don't own that card.")) }
    if on && tag == Tag::Ace && !is_monster { return Err(yo3_proto::said!("Ace is a monster. Trump can be any card.")) }
    let card = card_of(row);
    let rows: Vec<u16> = owned.iter().filter(|(r, n)| **n > 0 && card_of(**r) == card).map(|(r, _)| *r).collect();
    Ok(change(current, &rows, tag, on, card_of))
}

/// A card's whole set of tags from Edit Deck's Tag dialog (`mask`, the tags' bits): each tag that differs from the
/// card's (by `row`, one of its artworks) is set or cleared as [`set_row`] does; the rows that change, or why not
/// (nothing changes then).
pub fn set_mask(owned: &BTreeMap<u16, u32>, current: &BTreeMap<u16, u8>, row: u16, mask: u8, card_of: impl Fn(u16) -> u16,
                is_monster: bool) -> Result<BTreeMap<u16, u8>, yo3_proto::words::Said> {
    let had = current.get(&row).copied().unwrap_or(0);
    if mask & Tag::Ace.bit() != 0 && had & Tag::Ace.bit() == 0 && !is_monster { return Err(yo3_proto::said!("Ace is a monster. Trump can be any card.")) }
    let (mut now, mut changed) = (current.clone(), BTreeMap::new());
    for tag in ALL {
        let on = mask & tag.bit() != 0;
        if (had & tag.bit() != 0) == on { continue }
        for (r, m) in set_row(owned, &now, row, tag, on, &card_of, is_monster)? {
            now.insert(r, m);
            changed.insert(r, m);
        }
    }
    Ok(changed)
}

/// The connection DLL's requests (`/web/card-tags` and `/web/card-tags/set?row=R&mask=M`) for a player (id and language), who owns
/// `owned`: an HTTP status and the body (`row|byte` lines, or `!why` for a refused change).
pub fn answer(store: &mut CardTags, (id, lang): (u32, u32), owned: &BTreeMap<u16, u32>, card_of: impl Fn(u16) -> u16, monster: impl Fn(u16) -> bool,
              route: &str, query: &str) -> (&'static str, String) {
    let Ok(kept) = store.of(id) else { return ("503 Service Unavailable", String::new()) };
    let current = self::owned(kept, owned);
    match route {
        "" => ("200 OK", listing(&current)),
        "/set" => {
            let field = |name: &str| query.split('&').find_map(|kv| kv.strip_prefix(name).and_then(|v| v.strip_prefix('=')));
            let (Some(row), Some(mask)) = (field("row").and_then(|r| r.parse::<u16>().ok()), field("mask").and_then(|m| m.parse::<u8>().ok())) else {
                return ("400 Bad Request", String::new());
            };
            match set_mask(owned, &current, row, mask & BITS, &card_of, monster(row)) {
                Ok(changed) => {
                    if store.write(id, &changed).is_err() { return ("503 Service Unavailable", String::new()) }
                    tracing::info!(player = id, row, mask, "[card tags] set from Edit Deck's Tag dialog");
                    ("200 OK", listing(&changed))
                }
                Err(why) => ("200 OK", format!("!{}\n", why.in_lang(lang))),
            }
        }
        _ => ("404 Not Found", String::new()),
    }
}

/// Every player's card tags.
#[derive(Debug, Default)]
pub struct CardTags {
    dir: Option<PathBuf>,
    memory: BTreeMap<(u32, u16), u8>,
}

impl CardTags {
    /// The tags kept in `dir`'s database.
    pub fn at(dir: &Path) -> CardTags { CardTags { dir: Some(dir.to_path_buf()), memory: BTreeMap::new() } }

    /// A player's tags by row, as kept (cards they gave away included: see [`owned`]).
    pub fn of(&self, player: u32) -> io::Result<BTreeMap<u16, u8>> {
        match &self.dir {
            Some(dir) => {
                let conn = crate::store::hold(dir)?;
                let mut query = conn.prepare("SELECT row, mask FROM card_tags WHERE player_id=?1").map_err(crate::store::sql)?;
                let rows = query.query_map([player], |r| Ok((r.get::<_, u16>(0)?, r.get::<_, u8>(1)?))).map_err(crate::store::sql)?;
                rows.collect::<Result<_, _>>().map_err(crate::store::sql)
            }
            None => Ok(self.memory.range((player, 0)..=(player, u16::MAX)).map(|(&(_, row), &mask)| (row, mask)).collect()),
        }
    }

    /// Writes `changed` rows' bytes for a player, all or none (0 removes the row).
    pub fn write(&mut self, player: u32, changed: &BTreeMap<u16, u8>) -> io::Result<()> {
        match &self.dir {
            Some(dir) => {
                // A savepoint, so a write inside `store::together` (the admin's `tag-card`) joins its transaction.
                let mut conn = crate::store::hold(dir)?;
                let tx = conn.savepoint().map_err(crate::store::sql)?;
                for (&row, &mask) in changed {
                    if mask & BITS == 0 {
                        tx.execute("DELETE FROM card_tags WHERE player_id=?1 AND row=?2", rusqlite::params![player, row]).map_err(crate::store::sql)?;
                    } else {
                        tx.execute("INSERT INTO card_tags (player_id, row, mask) VALUES (?1, ?2, ?3) ON CONFLICT (player_id, row) DO UPDATE SET mask=?3",
                            rusqlite::params![player, row, mask & BITS]).map_err(crate::store::sql)?;
                    }
                }
                tx.commit().map_err(crate::store::sql)
            }
            None => {
                for (&row, &mask) in changed {
                    if mask & BITS == 0 { self.memory.remove(&(player, row)); } else { self.memory.insert((player, row), mask & BITS); }
                }
                Ok(())
            }
        }
    }
}

/// Deletes the tags of any of `players` (a deleted account's).
pub fn forget(dir: &Path, players: &[u32]) -> io::Result<usize> {
    if !dir.join("server.db").is_file() { return Ok(0) }
    let conn = crate::store::hold(dir)?;
    let mut gone = 0;
    for p in players {
        gone += conn.execute("DELETE FROM card_tags WHERE player_id=?1", [p]).map_err(crate::store::sql)?;
    }
    Ok(gone)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rows 10 and 11 are two artworks of card 100; row 20 is card 200, row 30 card 300.
    fn card_of(row: u16) -> u16 { match row { 10 | 11 => 100, r => r * 10 } }

    #[test]
    fn the_more_rows_go_to_the_dll_as_ranges_issue_146() {
        assert_eq!(more_listing([12000, 12001, 12002, 12005, 12007, 12008]), "12000-12002\n12005-12005\n12007-12008\n");
        assert_eq!(more_listing([9, 3, 4]), "3-4\n9-9\n", "in order, whatever order they come in");
        assert_eq!(more_listing([]), "", "none: no line");
    }

    #[test]
    fn tags_parse_by_name_and_letter_and_keep_their_bits() {
        assert_eq!(Tag::parse("Destiny"), Some(Tag::Destiny));
        assert_eq!(Tag::parse("ACE"), Some(Tag::Ace));
        assert_eq!(Tag::parse("b"), Some(Tag::B));
        assert_eq!(Tag::parse("tag-d"), Some(Tag::D));
        assert_eq!(Tag::parse("taga"), Some(Tag::A));
        assert_eq!(Tag::parse("anime"), None, "the server's own, not a player's");
        assert_eq!(Tag::parse("tag"), None);
        let all: u8 = ALL.iter().map(|t| t.bit()).fold(0, |a, b| a | b);
        assert_eq!(all, BITS, "seven distinct bits, bit 7 left to the DLL");
        assert_eq!(tags(16 | 32 | 2), vec![Tag::Destiny, Tag::Ace, Tag::B]);
    }

    #[test]
    fn a_card_holds_several_tags_and_untagging_leaves_the_others() {
        let mut current = BTreeMap::new();
        current.extend(change(&current, &[20], Tag::Destiny, true, card_of));
        current.extend(change(&current, &[20], Tag::B, true, card_of));
        assert_eq!(current[&20], 16 | 2);
        let untag = change(&current, &[20], Tag::Destiny, false, card_of);
        assert_eq!(untag, BTreeMap::from([(20, 2)]));
        assert!(change(&current, &[20], Tag::B, true, card_of).is_empty(), "already tagged: nothing changes");
    }

    #[test]
    fn ace_and_trump_are_one_card_each_and_move() {
        let mut current = BTreeMap::from([(20, 32 | 16)]);
        // Ace on card 100 (both artworks) takes it off card 200, which keeps its Destiny.
        let moved = change(&current, &[10, 11], Tag::Ace, true, card_of);
        assert_eq!(moved, BTreeMap::from([(10, 32), (11, 32), (20, 16)]));
        current.extend(moved);
        // Trump is separate: card 300 gets it, the Ace stays.
        current.extend(change(&current, &[30], Tag::Trump, true, card_of));
        assert_eq!(current[&30], 64);
        assert_eq!(current[&10], 32);
        // Destiny is not unique.
        assert_eq!(change(&current, &[30], Tag::Destiny, true, card_of), BTreeMap::from([(30, 64 | 16)]));
    }

    #[test]
    fn edit_deck_tags_a_card_by_one_row_and_gets_every_changed_row() {
        let owned = BTreeMap::from([(10, 1), (11, 2), (20, 1)]);
        let current = BTreeMap::from([(20, 32)]);
        let changed = set_row(&owned, &current, 11, Tag::Ace, true, card_of, true).unwrap();
        assert_eq!(changed, BTreeMap::from([(10, 32), (11, 32), (20, 0)]), "both artworks, and the old Ace loses it");
        assert_eq!(listing(&changed), "10|32\n11|32\n20|0\n");
        assert!(set_row(&owned, &current, 30, Tag::Destiny, true, card_of, true).is_err(), "not owned");
        assert_eq!(set_row(&owned, &current, 10, Tag::Ace, true, card_of, false), Err(yo3_proto::said!("Ace is a monster. Trump can be any card.")));
        assert!(set_row(&owned, &current, 20, Tag::Ace, false, card_of, false).is_ok(), "untagging needs no monster");
    }

    #[test]
    fn the_dll_reads_tags_and_bad_requests_are_refused() {
        let mut store = CardTags::default();
        let owned = BTreeMap::from([(10, 1), (11, 1), (20, 1)]);
        let monster = |_| true;
        assert_eq!(answer(&mut store, (7, 1), &owned, card_of, monster, "", ""), ("200 OK", String::new()));
        assert_eq!(answer(&mut store, (7, 1), &owned, card_of, monster, "/set", "row=20&mask=2").1, "20|2\n");
        assert_eq!(answer(&mut store, (7, 1), &owned, card_of, monster, "", ""), ("200 OK", "20|2\n".into()));
        assert_eq!(answer(&mut store, (7, 1), &owned, card_of, monster, "/set", "row=40&mask=2").1, "!You don't own that card.\n");
        assert_eq!(answer(&mut store, (7, 1), &owned, card_of, monster, "/set", "row=10&mask=999").0, "400 Bad Request");
        assert_eq!(answer(&mut store, (7, 1), &owned, card_of, monster, "/set", "row=10&tag=b&on=1").0, "400 Bad Request");
        assert_eq!(answer(&mut store, (7, 1), &owned, card_of, monster, "/x", "").0, "404 Not Found");
        assert_eq!(answer(&mut store, (8, 1), &owned, card_of, monster, "", "").1, "", "another player's own tags");
    }

    #[test]
    fn destiny_cards_are_the_tagged_cards_the_deck_holds_by_card_not_artwork() {
        // Rows 10 and 11 are two artworks of card 100, 20 is card 200, 30 card 300.
        let cid_of = |row: u16| Some(row / 10 * 100);
        let tags = BTreeMap::from([(10, 16 | 32), (20, 1), (30, 16)]);
        assert_eq!(destiny_cids(&tags, &[11, 11, 20, 30], cid_of), vec![100, 300], "artwork 11 of a Destiny card 100");
        assert_eq!(destiny_cids(&tags, &[20, 20], cid_of), Vec::<u16>::new(), "Tag A is not Destiny");
        assert_eq!(destiny_cids(&BTreeMap::new(), &[10], cid_of), Vec::<u16>::new());
    }

    #[test]
    fn edit_decks_ok_is_told_a_changed_ace_or_trump_and_where_it_moved_from() {
        let name = |row: u32| format!("Card {row}");
        assert_eq!(set_reply("5|32\n".into(), (0, 0), (5, 0), name), "5|32\n=5 0\n", "a new Ace: the record's fields");
        assert_eq!(set_reply("5|32\n9|0\n".into(), (9, 7), (5, 7), name), "5|32\n9|0\n=5 7\n#Ace moved from Card 9: a player has one.\n");
        assert_eq!(set_reply("5|0\n".into(), (5, 7), (0, 7), name), "5|0\n=0 7\n", "an Ace taken off moved nowhere");
        assert_eq!(set_reply("5|1\n".into(), (5, 7), (5, 7), name), "5|1\n", "Tag A alone: nothing more");
    }

    #[test]
    fn the_tag_dialog_sets_a_cards_whole_set() {
        let mut store = CardTags::default();
        let owned = BTreeMap::from([(10, 1), (11, 1), (20, 1), (30, 1)]);
        let monster = |row: u16| row != 20;
        // Destiny and Tag B on both artworks of card 100.
        assert_eq!(answer(&mut store, (7, 1), &owned, card_of, monster, "/set", "row=10&mask=18").1, "10|18\n11|18\n");
        // Ace to card 300, then Ace and Trump to card 100: Ace leaves card 300.
        assert_eq!(answer(&mut store, (7, 1), &owned, card_of, monster, "/set", "row=30&mask=32").1, "30|32\n");
        assert_eq!(answer(&mut store, (7, 1), &owned, card_of, monster, "/set", "row=11&mask=114").1, "10|114\n11|114\n30|0\n");
        // A Spell can't be Ace, and nothing of the set changes.
        assert_eq!(answer(&mut store, (7, 1), &owned, card_of, monster, "/set", "row=20&mask=36").1, "!Ace is a monster. Trump can be any card.\n");
        assert_eq!(answer(&mut store, (7, 1), &owned, card_of, monster, "", "").1, "10|114\n11|114\n");
        // Clearing every tag.
        assert_eq!(answer(&mut store, (7, 1), &owned, card_of, monster, "/set", "row=10&mask=0").1, "10|0\n11|0\n");
    }

    #[test]
    fn only_owned_cards_show_their_tags() {
        let tags = BTreeMap::from([(10, 32), (20, 16), (30, 0)]);
        let have = BTreeMap::from([(10, 1), (20, 0), (30, 3)]);
        assert_eq!(owned(tags, &have), BTreeMap::from([(10, 32)]), "row 20 given away, row 30 no tag");
    }

    #[test]
    fn tags_are_kept_in_server_db_and_forgotten_with_the_account() {
        let dir = std::env::temp_dir().join(format!("yo3-card-tags-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        crate::store::initialize(&dir).unwrap();
        let mut kept = CardTags::at(&dir);
        kept.write(7, &BTreeMap::from([(10, 32), (20, 16 | 128)])).unwrap();
        kept.write(8, &BTreeMap::from([(10, 1)])).unwrap();
        assert_eq!(CardTags::at(&dir).of(7).unwrap(), BTreeMap::from([(10, 32), (20, 16)]), "bit 7 is never kept");
        kept.write(7, &BTreeMap::from([(10, 0)])).unwrap();
        assert_eq!(kept.of(7).unwrap(), BTreeMap::from([(20, 16)]));
        assert_eq!(forget(&dir, &[7]).unwrap(), 1);
        assert!(kept.of(7).unwrap().is_empty());
        assert_eq!(kept.of(8).unwrap(), BTreeMap::from([(10, 1)]));
        crate::store::close(&dir);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn without_a_data_folder_tags_are_kept_in_memory() {
        let mut kept = CardTags::default();
        kept.write(7, &BTreeMap::from([(10, 32), (11, 2)])).unwrap();
        kept.write(8, &BTreeMap::from([(10, 1)])).unwrap();
        kept.write(7, &BTreeMap::from([(11, 0)])).unwrap();
        assert_eq!(kept.of(7).unwrap(), BTreeMap::from([(10, 32)]));
    }
}
