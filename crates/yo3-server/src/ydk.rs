//! EDOPro decks: the `.ydk` file (`#main`, `#extra`, `!side`, a passcode per line) and the `ydke://` link (each section
//! base64 of little-endian 32-bit passcodes, ended by `!`), turned into the decks the game keeps (CARD_Prop rows) and back.
//!
//! A passcode names a card through the rules engine's data, as the engine itself plays it: YGOPRODeck's card info
//! (`engine/vendor/cardinfo.json`: every artwork's passcode and the card's Konami id), the cards the game never had
//! (`engine/added-cards.json`: their passcode under the id the client knows, a stand-in for the newer ones, #75) and the
//! anime versions (`engine/anime-cards.json`: an anime passcode names the game's card it is the anime version of, #60).
use base64::Engine as _;
use yo3_proto::{deck_name, said};
use yo3_proto::words::Said;
use serde_json::Value as Json;
use std::collections::HashMap;
use std::path::Path;

/// A deck as EDOPro writes it: passcodes by section, a copy per entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ydk {
    pub main: Vec<u32>,
    pub extra: Vec<u32>,
    pub side: Vec<u32>,
}

/// Said of a `ydke://` link that isn't whole (three sections of passcodes, each ended by `!`).
fn broken_link() -> Said { said!("That deck link is broken or incomplete. Copy it again.") }
/// The most passcodes read: three times a full deck, so one with cards to leave out still comes. Each unknown one is looked
/// up and named in the answer, under the lock on every account; a file of thousands held it, and its answer was more than a
/// launcher reads (`yo3_tunnel::MAX_DECK_PLAIN`): the deck was kept and the player told that the server didn't answer.
pub(crate) const MAX_CODES: usize = 270;

impl Ydk {
    /// A `.ydk` file's text or a `ydke://` link. Lines that are no passcode (`#created by ...`, blank) are skipped; a
    /// passcode before any section counts as the main deck's, as EDOPro reads it.
    pub fn parse(text: &str) -> Result<Ydk, Said> {
        let text = text.trim_start_matches('\u{feff}').trim();
        if let Some(link) = text.strip_prefix("ydke://") {
            return Ydk::parse_link(link);
        }
        let mut deck = Ydk::default();
        let mut section = 0;
        let mut any = false;
        for line in text.lines().map(str::trim) {
            match line {
                "#main" => section = 0,
                "#extra" => section = 1,
                "!side" => section = 2,
                _ => {
                    let Ok(code) = line.parse::<u32>() else { continue };
                    any = true;
                    [&mut deck.main, &mut deck.extra, &mut deck.side][section].push(code);
                }
            }
        }
        if !any {
            return Err(said!("There are no cards in it."));
        }
        deck.sized()
    }

    fn parse_link(link: &str) -> Result<Ydk, Said> {
        let parts: Vec<&str> = link.split('!').collect();
        if parts.len() < 3 {
            return Err(broken_link());
        }
        let section = |b64: &str| -> Result<Vec<u32>, Said> {
            let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim()).map_err(|_| broken_link())?;
            if bytes.len() % 4 != 0 {
                return Err(broken_link());
            }
            Ok(bytes.as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect())
        };
        let deck = Ydk { main: section(parts[0])?, extra: section(parts[1])?, side: section(parts[2])? };
        if deck == Ydk::default() { return Err(said!("There are no cards in it.")) }
        deck.sized()
    }

    fn sized(self) -> Result<Ydk, Said> {
        let n = self.main.len() + self.extra.len() + self.side.len();
        if n > MAX_CODES { return Err(said!("That isn't a deck: it has {0} cards.", n)) }
        Ok(self)
    }

    /// The `.ydk` file EDOPro reads: its sections in order, a passcode per copy.
    pub fn to_file(&self) -> String {
        let mut out = String::from("#created by yo3-revival\n#main\n");
        let lines = |out: &mut String, codes: &[u32]| codes.iter().for_each(|c| { out.push_str(&c.to_string()); out.push('\n') });
        lines(&mut out, &self.main);
        out.push_str("#extra\n");
        lines(&mut out, &self.extra);
        out.push_str("!side\n");
        lines(&mut out, &self.side);
        out
    }

    /// The `ydke://` link EDOPro's "Copy deck" makes and pastes.
    pub fn to_link(&self) -> String {
        let section = |codes: &[u32]| base64::engine::general_purpose::STANDARD.encode(codes.iter().flat_map(|c| c.to_le_bytes()).collect::<Vec<u8>>());
        format!("ydke://{}!{}!{}!", section(&self.main), section(&self.extra), section(&self.side))
    }
}

/// EDOPro's card databases an import reads, the first to name a passcode winning: the printed cards, then the anime and
/// video game ones (`Exchange of the Spirit (Pre-Errata)`, 511000820) and the Goat Format's, whose `alias` names the card
/// each is another version of. Without one, its passcodes have no name here.
const DATABASES: [&str; 3] = ["cards.cdb", "cards-unofficial.cdb", "goat-entries.cdb"];

/// EDOPro's alternate passcodes in the card database `cdb`: (passcode, the main passcode its `alias` names); without
/// the database (an engine folder from before it shipped), nothing.
fn aliases(cdb: &Path) -> Result<Vec<(u32, u32)>, String> {
    if !cdb.is_file() { return Ok(vec![]) }
    let fail = |e: rusqlite::Error| format!("{}: {e}", cdb.display());
    let db = rusqlite::Connection::open_with_flags(cdb, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(fail)?;
    let mut rows = db.prepare("SELECT id, alias FROM datas WHERE alias != 0").map_err(fail)?;
    let pairs = rows.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))).map_err(fail)?
        .filter_map(|r| r.ok()).filter_map(|(id, alias)| Some((u32::try_from(id).ok()?, u32::try_from(alias).ok()?))).collect();
    Ok(pairs)
}

/// Every card's name and type bits in an EDOPro database, by passcode: what an import says of a card it
/// leaves out. Without the database (an engine folder from before it shipped), nothing.
fn names(cdb: &Path) -> Result<HashMap<u32, (String, u32)>, String> {
    if !cdb.is_file() { return Ok(HashMap::new()) }
    let fail = |e: rusqlite::Error| format!("{}: {e}", cdb.display());
    let db = rusqlite::Connection::open_with_flags(cdb, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(fail)?;
    let mut rows = db.prepare("SELECT datas.id, texts.name, datas.type FROM datas JOIN texts ON texts.id = datas.id").map_err(fail)?;
    let cards = rows.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?))).map_err(fail)?
        .filter_map(|r| r.ok()).filter_map(|(id, name, ty)| Some((u32::try_from(id).ok()?, (name, u32::try_from(ty).ok()?)))).collect();
    Ok(cards)
}

/// The type bits of the monsters the client can't show (`constant.lua`'s TYPE_*), and Tokens (monsters: ProjectIgnis' database
/// also sets the bit on a few unfinished anime Spells, "- TBR").
const TYPE_MONSTER: u32 = 0x1;
const TYPE_TOKEN: u32 = 0x4000;
const TYPE_XYZ: u32 = 0x80_0000;
const TYPE_PENDULUM: u32 = 0x100_0000;
const TYPE_LINK: u32 = 0x400_0000;
/// The newest card the game itself has (its Konami id: `docs/added-cards.md`, "Which cards to add"). A card past it
/// that the server has no row for was printed after the game and not added.
const GAME_NEWEST: u16 = 9448;

/// Why an import left a card out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why {
    /// A kind of monster the client has no frame or zone for: "Link", "Xyz", "Pendulum".
    CantShow(&'static str),
    /// A Token: it is made by an effect, never in a deck.
    Token,
    /// Printed after the game (a Konami id past its newest) and not one of the server's added cards.
    Later,
    /// A card of the database with no Konami id (not released in the OCG or TCG, or a prize card) and not added.
    NotAdded,
    /// A card of the game's time the server's card list has no row for.
    NoRow,
    /// A passcode the card data doesn't know.
    Unknown,
}

impl Why {
    /// The heading of its part of the import's list.
    fn heading(self) -> String {
        match self {
            Why::CantShow(kind) => format!("{kind} Monsters, which the game can't show"),
            Why::Token => "Tokens, which are never in a deck".into(),
            Why::Later => "Printed after the game, not added here".into(),
            Why::NotAdded => "Anime, video game or prize cards, not added here".into(),
            Why::NoRow => "Not in this server's card list".into(),
            Why::Unknown => "Passcodes no card data here knows (retired or custom cards)".into(),
        }
    }

    /// The reason in a few words (the answer's `reason`).
    pub fn text(self) -> Said {
        match self {
            Why::CantShow(kind) => said!("the game can't show {0} Monsters", kind),
            Why::Token => said!("Tokens are never in a deck"),
            Why::Later => said!("printed after the game and not added to this server"),
            Why::NotAdded => said!("not added to this server"),
            Why::NoRow => said!("not in this server's card list"),
            Why::Unknown => said!("passcodes no card data here knows"),
        }
    }
}

/// The part of a deck a card is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part { Main, Extra, Side }

impl Part {
    const ALL: [Part; 3] = [Part::Main, Part::Extra, Part::Side];
    fn title(self) -> &'static str { match self { Part::Main => "Main Deck", Part::Extra => "Extra Deck", Part::Side => "Side Deck" } }
    /// The answer's `part`.
    fn id(self) -> &'static str { match self { Part::Main => "main", Part::Extra => "extra", Part::Side => "side" } }
}

/// A card an import left out: its passcode, the part of the deck it was in, how many copies there, and its name when the
/// card data has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    pub passcode: u32,
    pub part: Part,
    pub copies: usize,
    pub name: Option<String>,
    pub why: Why,
}

/// The game's second print of a card and its usual one, by Konami id: Dark Magician and Polymerization.
pub const SECOND_PRINTS: [(u16, u16); 2] = [(5165, 4041), (4867, 4837)];

/// Passcodes and the Konami ids the client knows, both ways.
#[derive(Clone, Debug, Default)]
pub struct Passcodes {
    cid_of: HashMap<u32, u16>,
    passcode_of: HashMap<u16, u32>,
    /// Each passcode's name and type bits (`DATABASES`), to say what a left-out card is.
    cards: HashMap<u32, (String, u32)>,
    /// Passcodes of another version of a card (Pre-Errata, Manga, GOAT...) that come as the card this server has.
    versions: std::collections::HashSet<u32>,
}

impl Passcodes {
    /// From the engine folder (`vendor/cardinfo.json`, `added-cards.json`, the aliases of `vendor/BabelCDB`'s
    /// `DATABASES`, `anime-cards.json`).
    pub fn load(engine_dir: &Path) -> Result<Passcodes, String> {
        let read = |name: &str| -> Result<Option<Json>, String> {
            match std::fs::read(engine_dir.join(name)) {
                Ok(text) => serde_json::from_slice(&text).map(Some).map_err(|e| format!("{name}: {e}")),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(format!("{name}: {e}")),
            }
        };
        let info = read("vendor/cardinfo.json")?.ok_or("vendor/cardinfo.json: missing (engine/fetch.sh)")?;
        let mut map = Passcodes::default();
        for card in info["data"].as_array().into_iter().flatten() {
            let Some(main) = card["id"].as_u64().map(|i| i as u32) else { continue };
            let arts: Vec<u32> = card["card_images"].as_array().into_iter().flatten().filter_map(|i| i["id"].as_u64()).map(|i| i as u32).collect();
            for misc in card["misc_info"].as_array().into_iter().flatten() {
                let Some(cid) = misc["konami_id"].as_u64().and_then(|c| u16::try_from(c).ok()).filter(|&c| c > 0) else { continue };
                map.passcode_of.entry(cid).or_insert(main);
                for code in std::iter::once(main).chain(arts.iter().copied()) {
                    map.cid_of.entry(code).or_insert(cid);
                }
            }
        }
        // An added card's passcode names it by the id the client knows (a stand-in for a newer card). A stand-in may be the
        // Konami id of a card the client can never show (an Xyz, Link or Pendulum Monster): the id is the added card's, and
        // that card's passcodes name nothing the client has (an EDOPro deck or banlist leaves it out).
        if let Some(added) = read("added-cards.json")? {
            let pairs: Vec<(u16, u32)> = added["cards"].as_array().into_iter().flatten()
                .filter_map(|c| Some((c["cid"].as_u64().and_then(|c| u16::try_from(c).ok())?, c["passcode"].as_u64()? as u32)))
                .collect();
            let owner: HashMap<u16, u32> = pairs.iter().copied().collect();
            let arts: HashMap<u32, u32> = info["data"].as_array().into_iter().flatten()
                .filter_map(|card| Some((card["id"].as_u64()? as u32, card)))
                .flat_map(|(main, card)| card["card_images"].as_array().into_iter().flatten().filter_map(move |i| Some((i["id"].as_u64()? as u32, main))))
                .collect();
            map.cid_of.retain(|code, cid| owner.get(cid).is_none_or(|&own| *code == own || arts.get(code) == Some(&own)));
            for (cid, code) in pairs {
                map.cid_of.insert(code, cid);
                map.passcode_of.insert(cid, code);
            }
        }
        // The game's second prints of two cards have Konami ids no card data lists: a deck holding one lost it as it was
        // exported. The passcode is the card's; on the way back it names the usual print.
        for (second, usual) in SECOND_PRINTS {
            if let Some(&code) = map.passcode_of.get(&usual) { map.passcode_of.entry(second).or_insert(code); }
        }
        // An alternate artwork EDOPro knows but YGOPRODeck's list doesn't (Dark Magician's 46986409, alias 46986414) names
        // what its main passcode names; one whose main card names nothing here names nothing either.
        // The names only explain what an import leaves out: a database without them still imports.
        let folder = engine_dir.join("vendor/BabelCDB");
        for (i, name) in DATABASES.iter().enumerate() {
            let cdb = folder.join(name);
            for (code, card) in names(&cdb).unwrap_or_default() { map.cards.entry(code).or_insert(card); }
            for (code, main) in aliases(&cdb)? {
                // An Action Field only counts as the field it is named after (A Legendary Ocean's alias is Umi).
                let action = map.cards.get(&code).is_some_and(|c| c.0.contains("(Action "));
                if map.cid_of.contains_key(&code) || action { continue }
                let Some(&cid) = map.cid_of.get(&main) else { continue };
                map.cid_of.insert(code, cid);
                if i > 0 { map.versions.insert(code); }
            }
        }
        // An anime version's passcode names the game's card; a deck written back keeps the printed passcode.
        if let Some(anime) = read("anime-cards.json")? {
            for c in anime["cards"].as_array().into_iter().flatten() {
                if let (Some(cid), Some(code)) = (c["cid"].as_u64().and_then(|c| u16::try_from(c).ok()), c["anime"].as_u64().map(|c| c as u32)) {
                    map.cid_of.entry(code).or_insert(cid);
                    map.versions.remove(&code); // the anime version itself, played with anime cards on
                }
            }
        }
        Ok(map)
    }

    /// The Konami id (or stand-in) a passcode names.
    pub fn cid(&self, passcode: u32) -> Option<u16> {
        self.cid_of.get(&passcode).copied()
    }

    /// The card a passcode names, and what to call it when it isn't the card this server has but another version of it.
    /// A passcode no card data has, just past a printed card's, is an artwork EDOPro has since retired (Card of
    /// Sanctity's 42664990 beside 42664989): artworks are numbered on from their card's passcode, and EDOPro tells them by
    /// that too. The numbers from 100,000,000 up are ProjectIgnis' own, one card after the other, so they say nothing.
    fn card_for(&self, passcode: u32) -> Option<(u16, Option<String>)> {
        if let Some(cid) = self.cid(passcode) {
            let version = self.versions.contains(&passcode).then(|| self.cards.get(&passcode).map(|c| c.0.clone())).flatten();
            return Some((cid, version));
        }
        if passcode >= 100_000_000 || self.cards.contains_key(&passcode) { return None }
        let (code, name) = (1..10).filter_map(|n| passcode.checked_sub(n)).find_map(|code| Some((code, &self.cards.get(&code)?.0)))?;
        Some((self.cid(code)?, Some(format!("{name} ({passcode})"))))
    }

    /// The passcode EDOPro knows a card by.
    pub fn passcode(&self, cid: u16) -> Option<u32> {
        self.passcode_of.get(&cid).copied()
    }

    /// What a passcode the server has no row for is, and why it can't come: its name (when the card data has it) and
    /// the reason, the kinds the client can't show first.
    pub fn why_left_out(&self, passcode: u32) -> (Option<String>, Why) {
        let card = self.cards.get(&passcode);
        let ty = card.map_or(0, |c| c.1);
        let why = if ty & TYPE_LINK != 0 { Why::CantShow("Link") }
            else if ty & TYPE_XYZ != 0 { Why::CantShow("Xyz") }
            else if ty & TYPE_PENDULUM != 0 { Why::CantShow("Pendulum") }
            else if ty & TYPE_TOKEN != 0 && ty & TYPE_MONSTER != 0 { Why::Token }
            else { match self.cid(passcode) {
                Some(cid) if cid > GAME_NEWEST => Why::Later,
                Some(_) => Why::NoRow,
                None if card.is_some() => Why::NotAdded,
                None => Why::Unknown,
            } };
        (card.map(|c| c.0.clone()), why)
    }

    #[cfg(test)]
    fn with(pairs: &[(u32, u16)]) -> Passcodes {
        let mut map = Passcodes::default();
        for &(code, cid) in pairs {
            map.cid_of.insert(code, cid);
            map.passcode_of.entry(cid).or_insert(code);
        }
        map
    }
}

/// An imported deck as the game's rows, with what could not come.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Imported {
    pub main: Vec<u16>,
    pub extra: Vec<u16>,
    pub side: Vec<u16>,
    /// Passcodes no card of the game (or the server's added cards) has, once per part of the deck with how many copies,
    /// its name and why, in the deck's order.
    pub unknown: Vec<LeftOut>,
    /// Other versions of a card (Pre-Errata, Manga, GOAT...) that came as the card this server has, by name, once each.
    pub versions: Vec<String>,
}

/// The rows of `ydk`: each passcode's card by `passcodes`, then its row by `row_of` (the artwork the player owns first;
/// `None` for a card the client has no row for, which counts as unknown).
pub fn import(ydk: &Ydk, passcodes: &Passcodes, row_of: impl Fn(u16) -> Option<u16>) -> Imported {
    let mut out = Imported::default();
    let mut unknown: Vec<LeftOut> = vec![];
    let mut versions: Vec<String> = vec![];
    let mut put = |part: Part, codes: &[u32], rows: &mut Vec<u16>| {
        for &code in codes {
            match passcodes.card_for(code).and_then(|(cid, version)| Some((row_of(cid)?, version))) {
                Some((row, version)) => {
                    rows.push(row);
                    versions.extend(version.filter(|v| !versions.contains(v)));
                }
                None => match unknown.iter_mut().find(|l| l.passcode == code && l.part == part) {
                    Some(l) => l.copies += 1,
                    None => {
                        let (name, why) = passcodes.why_left_out(code);
                        unknown.push(LeftOut { passcode: code, part, copies: 1, name, why });
                    }
                },
            }
        }
    };
    put(Part::Main, &ydk.main, &mut out.main);
    put(Part::Extra, &ydk.extra, &mut out.extra);
    put(Part::Side, &ydk.side, &mut out.side);
    (out.unknown, out.versions) = (unknown, versions);
    out
}

/// A deck the game keeps as EDOPro's: each row's card (`cid_of`) by its passcode. Rows with no passcode (a card EDOPro
/// lacks) are left out and returned.
pub fn export(main: &[u16], extra: &[u16], side: &[u16], passcodes: &Passcodes, cid_of: impl Fn(u16) -> Option<u16>) -> (Ydk, Vec<u16>) {
    let mut missing = vec![];
    let mut codes = |rows: &[u16]| -> Vec<u32> {
        rows.iter().filter_map(|&row| {
            let code = cid_of(row).and_then(|cid| passcodes.passcode(cid));
            if code.is_none() {
                missing.push(row);
            }
            code
        }).collect()
    };
    let ydk = Ydk { main: codes(main), extra: codes(extra), side: codes(side) };
    (ydk, missing)
}

/// The decks the server keeps for a player, which an import doesn't go past (it is refused, not dropped).
pub const MAX_DECKS: usize = crate::front::MAX_KEPT_DECKS;
/// What a player with that many is told.
pub fn full() -> Said { said!("There are {0} decks already, the most a player can have. Delete one first.", MAX_DECKS) }
/// The most cards of a deck's lists: Edit Deck has places for these (its size check `0x51AC50`), so more would be cards
/// the player couldn't see.
fn most() -> [(Said, usize); 3] { [(said!("Main Deck"), 60), (said!("Extra Deck"), 15), (said!("Side Deck"), 15)] }

/// What an import needs to know of the server: every card (row, Konami id, name; `gifts::Gifts::cards`), the rows a
/// player starts with, the starter deck's name when the player still has it, and the passcodes.
pub struct Cards<'a> {
    pub cards: &'a [crate::gifts::Card],
    pub starting: &'a [u16],
    pub passcodes: &'a Passcodes,
}

/// A deck kept from an EDOPro deck, and what didn't come or isn't held.
#[derive(Clone, Debug)]
pub struct Kept {
    pub deck: crate::front::Deck,
    /// Passcodes no card here has, with how many copies, the card's name and why.
    pub unknown: Vec<LeftOut>,
    /// Other versions of a card that came as the card this server has, by name.
    pub versions: Vec<String>,
    /// Cards beyond what the player holds, by name, with how many copies.
    pub unowned: Vec<(String, i64)>,
}

/// When an imported deck can be played, for an import from outside the game (Edit Deck's opens it at once).
const NEXT: &str = "It is in Load Deck the next time the game lists the decks.";

/// "1 card", "12 cards".
fn cards(n: usize) -> String { if n == 1 { "1 card".into() } else { format!("{n} cards") } }

/// A card's name and its copies past one: "Galaxy Cyclone ×2".
fn times(name: &str, copies: i64) -> String { if copies > 1 { format!("{name} ×{copies}") } else { name.into() } }

impl Kept {
    /// What happened in a sentence or two: the deck, its size, and how many cards didn't come.
    fn summary(&self, player: &str) -> String {
        let d = &self.deck;
        let left: usize = self.unknown.iter().map(|l| l.copies).sum();
        let mut out = format!("Imported \"{}\" for {player}: {} + {} + {} cards.", d.name, d.main.len(), d.extra.len(), d.side.len());
        if left > 0 { out.push_str(&format!(" {} left out.", cards(left))) }
        out
    }

    /// The whole story, a part per heading with its cards under it by their place in the deck: what was left out, by why
    /// (the kinds the client can't show first), what came as another version, what the player doesn't hold. `None` when
    /// every card came and is held.
    fn details(&self) -> Option<String> {
        let mut parts: Vec<String> = vec![];
        let mut whys: Vec<Why> = self.unknown.iter().map(|l| l.why).collect();
        whys.sort();
        whys.dedup();
        for why in whys {
            let of: Vec<&LeftOut> = self.unknown.iter().filter(|l| l.why == why).collect();
            let mut part = format!("{}: {}", why.heading(), cards(of.iter().map(|l| l.copies).sum()));
            for place in Part::ALL {
                let names: Vec<String> = of.iter().filter(|l| l.part == place)
                    .map(|l| times(&l.name.clone().unwrap_or_else(|| l.passcode.to_string()), l.copies as i64)).collect();
                if !names.is_empty() { part.push_str(&format!("\n  {}: {}", place.title(), names.join(", "))) }
            }
            parts.push(part);
        }
        if !self.versions.is_empty() { parts.push(format!("Came as this server's version of the card\n  {}", self.versions.join(", "))) }
        if !self.unowned.is_empty() {
            let names: Vec<String> = self.unowned.iter().map(|(n, k)| times(n, *k)).collect();
            parts.push(format!("In the deck, but not held: {}\n  {}", cards(self.unowned.iter().map(|(_, k)| *k as usize).sum()), names.join(", ")));
        }
        (!parts.is_empty()).then(|| parts.join("\n\n"))
    }

    /// The answer: the counts, the lists, and the words: `summary` and `details` apart for Edit Deck, which shows the rest
    /// on demand, `message` both and when the game has it (the command line, the panel, older launchers), all three in English; the left-out cards' reasons in `lang`.
    pub fn json(&self, player: &str, lang: u32) -> serde_json::Value {
        let d = &self.deck;
        let (summary, details) = (self.summary(player), self.details());
        let message = details.iter().map(String::as_str).chain([NEXT]).fold(summary.clone(), |m, d| format!("{m}\n\n{d}"));
        serde_json::json!({ "player": player, "deck": d.name, "main": d.main.len(), "extra": d.extra.len(), "side": d.side.len(),
            "unknown": self.unknown.iter().map(|l| {
                let mut o = serde_json::json!({ "passcode": l.passcode, "part": l.part.id(), "copies": l.copies, "reason": l.why.text().in_lang(lang) });
                if let Some(name) = &l.name { o["name"] = name.clone().into() }
                o
            }).collect::<Vec<_>>(),
            "unowned": self.unowned.iter().map(|(n, k)| serde_json::json!({ "name": n, "copies": k })).collect::<Vec<_>>(),
            "versions": self.versions, "summary": summary, "details": details, "message": message })
    }
}

/// The player's decks as Load Deck lists them: the starter deck (`starter`, unless the player deleted it), then the
/// uploaded ones.
pub fn decks_of(p: &crate::front::Player, starter: Option<&crate::front::Deck>) -> Vec<crate::front::Deck> {
    starter.filter(|_| !p.starter_deleted).cloned().into_iter().chain(p.uploaded.iter().cloned()).collect()
}

/// `decks`: each deck's name and its main, Extra and side deck sizes.
pub fn list(player: &str, decks: &[crate::front::Deck]) -> serde_json::Value {
    let rows: Vec<serde_json::Value> = decks.iter().map(|k| serde_json::json!({ "name": k.name, "main": k.main.len(), "extra": k.extra.len(), "side": k.side.len() })).collect();
    let lines: Vec<String> = decks.iter().map(|k| format!("{}\t{} + {} + {}", k.name, k.main.len(), k.extra.len(), k.side.len())).collect();
    serde_json::json!({ "player": player, "decks": rows, "message": if lines.is_empty() { format!("{player} has no decks.") } else { lines.join("\n") } })
}

/// The most names of removed decks a player keeps for the launchers (`Player::removed_decks`), the newest.
pub const MAX_REMOVED_DECKS: usize = 100;

/// Keeps `removed_decks` to the names no deck of the player holds now (case aside, as Windows names files), the newest
/// [`MAX_REMOVED_DECKS`], after adding `gone` (a deck renamed or deleted).
pub fn note_removed(p: &mut crate::front::Player, gone: Option<&str>, starter: Option<&crate::front::Deck>) {
    if let Some(gone) = gone {
        p.removed_decks.retain(|n| !deck_name::same(n, gone));
        p.removed_decks.push(gone.to_owned());
    }
    let kept: Vec<String> = decks_of(p, starter).into_iter().map(|d| d.name.to_lowercase()).collect();
    p.removed_decks.retain(|n| !kept.contains(&n.to_lowercase()));
    let extra = p.removed_decks.len().saturating_sub(MAX_REMOVED_DECKS);
    p.removed_decks.drain(..extra);
}

/// Renames the player's deck `old` to `new` (trimmed): its cards and place stay, the old name is noted for the launchers
/// to remove. The starter deck becomes one of the player's own under its new name. The sentence to show.
pub fn rename(p: &mut crate::front::Player, starter: Option<&crate::front::Deck>, old: &str, new: &str) -> Result<String, String> {
    let new = new.trim();
    let decks = decks_of(p, starter);
    let deck = decks.iter().find(|d| d.name == old).ok_or_else(|| format!("{} has no deck named \"{old}\".", p.name))?;
    if new == old { return Ok(format!("\"{old}\" keeps its name.")) }
    if let Some(why) = deck_name::problem(new) { return Err(why) }
    if decks.iter().any(|d| d.name != old && deck_name::same(&d.name, new)) {
        return Err(format!("There is already a deck named \"{new}\"."));
    }
    match p.uploaded.iter_mut().find(|d| d.name == old) {
        Some(kept) => kept.name = new.to_owned(),
        None => {
            // The starter deck, given to every player: it becomes the player's own, as Edit Deck's Save As would.
            p.uploaded.push(crate::front::Deck { name: new.to_owned(), ..deck.clone() });
            p.starter_deleted = true;
        }
    }
    note_removed(p, Some(old), starter);
    Ok(format!("\"{old}\" is now \"{new}\"."))
}

/// Deletes the player's deck `name` (the starter deck is no longer listed, as Edit Deck's delete does, #85); the name is
/// noted for the launchers to remove. The sentence to show.
pub fn delete(p: &mut crate::front::Player, starter: Option<&crate::front::Deck>, name: &str) -> Result<String, String> {
    if p.uploaded.iter().any(|d| d.name == name) {
        p.uploaded.retain(|d| d.name != name);
    } else if starter.is_some_and(|s| s.name == name) && !p.starter_deleted {
        p.starter_deleted = true;
    } else {
        return Err(format!("{} has no deck named \"{name}\".", p.name));
    }
    note_removed(p, Some(name), starter);
    Ok(format!("\"{name}\" is deleted."))
}

/// The `.ydk` file and `ydke://` link of the deck named `name`; cards EDOPro has no passcode for are left out and named.
pub fn export_named(player: &str, decks: &[crate::front::Deck], name: &str, cards: &Cards) -> Result<serde_json::Value, Said> {
    export_deck(player, decks.iter().find(|k| k.name == name).ok_or_else(|| said!("{0} has no deck named \"{1}\".", player, name))?, cards)
}

/// The deck `k`, kept or only open in Edit Deck, as a `.ydk` file and a link.
pub fn export_deck(player: &str, k: &crate::front::Deck, cards: &Cards) -> Result<serde_json::Value, Said> {
    if k.cards().next().is_none() { return Err(said!("The deck has no cards.")) }
    let cid_of: HashMap<u16, u16> = cards.cards.iter().map(|c| (c.row, c.cid)).collect();
    let (out, left) = export(&k.main, &k.extra, &k.side, cards.passcodes, |row| cid_of.get(&row).copied());
    let names: Vec<String> = left.iter().map(|row| cards.cards.iter().find(|c| c.row == *row).map_or(format!("row {row}"), |c| c.name.clone())).collect();
    let message = if names.is_empty() { format!("Exported \"{}\".", k.name) } else { format!("Exported \"{}\" without {}: no other game has them.", k.name, names.join(", ")) };
    // Each passcode's card, for a launcher that finds which of them the player's own EDOPro is too old to have.
    let name_of: HashMap<u16, &str> = cards.cards.iter().map(|c| (c.cid, c.name.as_str())).collect();
    let named: serde_json::Map<String, serde_json::Value> = [&k.main, &k.extra, &k.side].into_iter().flatten()
        .filter_map(|row| { let cid = *cid_of.get(row)?; Some((cards.passcodes.passcode(cid)?.to_string(), (*name_of.get(&cid)?).into())) }).collect();
    Ok(serde_json::json!({ "player": player, "deck": k.name, "ydk": out.to_file(), "link": out.to_link(), "left_out": names, "names": named, "message": message }))
}

/// The `.ydk` file or `ydke://` link `text` as a new deck of the player `p` (whose decks are `decks`), named `name`
/// (a free one: "Deck (2)" when taken). Passcodes with no card here are left out; cards the player doesn't hold are kept
/// and named (Edit Deck shows them, a duel's deck check refuses them).
pub fn import_for(p: &crate::front::Player, decks: &[crate::front::Deck], name: &str, text: &str, cards: &Cards) -> Result<Kept, Said> {
    let parsed = Ydk::parse(text)?;
    // How many of each row the player holds, starting cards included (as `collection`).
    let mut have: HashMap<u16, i64> = HashMap::new();
    for &row in cards.starting { *have.entry(row).or_default() += 1 }
    for (&row, &n) in &p.cards { *have.entry(row).or_default() += i64::from(n) }
    for (&row, &n) in &p.given { *have.entry(row).or_default() -= i64::from(n) }
    // A card's artwork the player holds, else its first.
    let mut rows_of: HashMap<u16, Vec<u16>> = HashMap::new();
    for c in cards.cards { rows_of.entry(c.cid).or_default().push(c.row) }
    let row_of = |cid: u16| -> Option<u16> {
        let rows = rows_of.get(&cid)?;
        rows.iter().copied().find(|r| have.get(r).is_some_and(|&n| n > 0)).or(rows.first().copied())
    };
    let got = import(&parsed, cards.passcodes, row_of);
    if got.main.is_empty() && got.extra.is_empty() {
        return Err(said!("None of the deck's cards are cards of this server."));
    }
    for ((list, most), n) in self::most().into_iter().zip([got.main.len(), got.extra.len(), got.side.len()]) {
        if n > most { return Err(said!("The deck has {0} cards in its {1}, and the game has room for {2}.", n, list, most)) }
    }
    if p.uploaded.len() >= MAX_DECKS {
        return Err(full());
    }
    let free = deck_name::free(name, decks.iter().map(|d| d.name.as_str()));
    let mut wanted: HashMap<u16, i64> = HashMap::new();
    for &row in got.main.iter().chain(&got.extra).chain(&got.side) { *wanted.entry(row).or_default() += 1 }
    let mut unowned: Vec<(String, i64)> = wanted.iter().filter_map(|(row, &n)| {
        let short = n - have.get(row).copied().unwrap_or(0).max(0);
        (short > 0).then(|| (cards.cards.iter().find(|c| c.row == *row).map_or(format!("row {row}"), |c| c.name.clone()), short))
    }).collect();
    unowned.sort();
    let id = p.uploaded.iter().map(|k| k.id).max().unwrap_or(1).max(1000) + 1;
    let deck = crate::front::Deck { id, name: free, main: got.main, extra: got.extra, side: got.side, protector: 0 };
    Ok(Kept { deck, unknown: got.unknown, versions: got.versions, unowned })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "#created by Player\n#main\n89631139\n89631139\n46986414\n#extra\n44508094\n!side\n5318639\n";

    fn kept(name: &str, main: &[u16]) -> crate::front::Deck {
        crate::front::Deck { id: 0, name: name.into(), main: main.to_vec(), extra: vec![], side: vec![], protector: 2 }
    }

    #[test]
    fn a_renamed_deck_keeps_its_cards_and_place_and_its_old_name_is_noted() {
        let mut p = crate::front::Player::new(1, "Yugi");
        p.uploaded = vec![kept("Dragons", &[1, 2]), kept("Spells", &[3])];
        assert_eq!(rename(&mut p, None, "Dragons", "  Blue-Eyes Chaos MAX Dragon Deck "), Ok("\"Dragons\" is now \"Blue-Eyes Chaos MAX Dragon Deck\".".into()));
        let names: Vec<&str> = p.uploaded.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["Blue-Eyes Chaos MAX Dragon Deck", "Spells"], "the same place, so its age in the list stays");
        assert_eq!((p.uploaded[0].main.clone(), p.uploaded[0].protector), (vec![1, 2], 2));
        assert_eq!(p.removed_decks, ["Dragons"]);
        // Back to the old name: no longer removed anywhere.
        rename(&mut p, None, "Blue-Eyes Chaos MAX Dragon Deck", "Dragons").unwrap();
        assert_eq!(p.removed_decks, ["Blue-Eyes Chaos MAX Dragon Deck"]);
        assert_eq!(rename(&mut p, None, "Dragons", "Dragons"), Ok("\"Dragons\" keeps its name.".into()));
    }

    #[test]
    fn a_rename_refuses_a_taken_name_a_bad_file_name_and_a_missing_deck() {
        let mut p = crate::front::Player::new(1, "Yugi");
        p.uploaded = vec![kept("Dragons", &[1]), kept("Spells", &[3])];
        let before = p.clone();
        assert_eq!(rename(&mut p, None, "Dragons", "spells"), Err("There is already a deck named \"spells\".".into()), "case aside, as Windows names files");
        assert_eq!(rename(&mut p, None, "Dragons", "   "), Err("A deck needs a name.".into()));
        assert_eq!(rename(&mut p, None, "Dragons", "a/b"), Err("A deck's name can't hold /".into()));
        assert_eq!(rename(&mut p, None, "Dragons", "Deck."), Err("A deck's name can't end with a dot or a space.".into()));
        assert!(rename(&mut p, None, "Dragons", "com1").unwrap_err().contains("Windows keeps"));
        assert!(rename(&mut p, None, "Dragons", &"x".repeat(65)).unwrap_err().contains("at most 32"));
        assert_eq!(rename(&mut p, None, "Nope", "New"), Err("Yugi has no deck named \"Nope\".".into()));
        assert_eq!((p.uploaded, p.removed_decks), (before.uploaded, before.removed_decks), "nothing changed");
    }

    #[test]
    fn the_starter_deck_renamed_becomes_the_players_own_and_deleted_stays_gone() {
        let starter = kept("Starter Deck", &[9]);
        let mut p = crate::front::Player::new(1, "Yugi");
        rename(&mut p, Some(&starter), "Starter Deck", "My first deck").unwrap();
        assert!(p.starter_deleted);
        let names: Vec<String> = decks_of(&p, Some(&starter)).into_iter().map(|d| d.name).collect();
        assert_eq!(names, ["My first deck"]);
        let mut q = crate::front::Player::new(2, "Joey");
        assert_eq!(delete(&mut q, Some(&starter), "Starter Deck"), Ok("\"Starter Deck\" is deleted.".into()));
        assert!(q.starter_deleted && decks_of(&q, Some(&starter)).is_empty());
        assert!(delete(&mut q, Some(&starter), "Starter Deck").is_err(), "already gone");
    }

    #[test]
    fn a_deleted_deck_is_noted_until_a_deck_takes_its_name_again() {
        let mut p = crate::front::Player::new(1, "Yugi");
        p.uploaded = vec![kept("Dragons", &[1]), kept("Spells", &[3])];
        delete(&mut p, None, "Dragons").unwrap();
        assert_eq!((p.uploaded.len(), p.removed_decks.clone()), (1, vec!["Dragons".to_owned()]));
        p.uploaded.push(kept("DRAGONS", &[4]));
        note_removed(&mut p, None, None);
        assert!(p.removed_decks.is_empty(), "the game saved a deck of that name again");
        for i in 0..MAX_REMOVED_DECKS + 5 { note_removed(&mut p, Some(&format!("Old {i}")), None) }
        assert_eq!((p.removed_decks.len(), p.removed_decks[0].as_str()), (MAX_REMOVED_DECKS, "Old 5"), "the newest only");
    }

    #[test]
    fn a_stand_in_on_an_unshown_cards_konami_id_names_the_added_card_only() {
        // An Xyz Monster's Konami id (9600, passcodes 111 and its art 112) given to an anime-only card as its stand-in: the
        // Xyz Monster's passcodes name nothing, so an EDOPro deck leaves it out. An added printed card (9800) keeps its art.
        let engine = std::env::temp_dir().join(format!("yo3-ydk-stand-in-{}", std::process::id()));
        std::fs::create_dir_all(engine.join("vendor")).unwrap();
        let card = |id: u32, arts: &[u32], cid: u16| serde_json::json!({"id": id, "card_images": arts.iter().map(|a| serde_json::json!({"id": a})).collect::<Vec<_>>(), "misc_info": [{"konami_id": cid}]});
        let info = serde_json::json!({"data": [card(111, &[111, 112], 9600), card(200, &[200], 9700), card(300, &[300, 301], 9800)]});
        std::fs::write(engine.join("vendor/cardinfo.json"), info.to_string()).unwrap();
        std::fs::write(engine.join("added-cards.json"), r#"{"cards":[{"cid":9600,"passcode":511000040},{"cid":9800,"passcode":300}]}"#).unwrap();
        let map = Passcodes::load(&engine).unwrap();
        std::fs::remove_dir_all(&engine).unwrap();
        assert_eq!((map.cid(111), map.cid(112)), (None, None), "the Xyz Monster names nothing the client has");
        assert_eq!((map.cid(511000040), map.passcode(9600)), (Some(9600), Some(511000040)));
        assert_eq!((map.cid(300), map.cid(301), map.cid(200)), (Some(9800), Some(9800), Some(9700)), "other cards as before");
    }

    #[test]
    fn an_alternate_artwork_only_edopro_knows_names_its_main_card() {
        // Reported on v0.1.56: Dark Magician's arts 46986409-46986413 and 46986422-46986423 are in EDOPro's database (alias
        // 46986414) but not in YGOPRODeck's list, so an EDOPro deck holding one lost that card.
        let engine = std::env::temp_dir().join(format!("yo3-ydk-alias-{}", std::process::id()));
        std::fs::create_dir_all(engine.join("vendor/BabelCDB")).unwrap();
        let info = serde_json::json!({"data": [{"id": 46986414, "card_images": [{"id": 46986414}], "misc_info": [{"konami_id": 4041}]}]});
        std::fs::write(engine.join("vendor/cardinfo.json"), info.to_string()).unwrap();
        let db = rusqlite::Connection::open(engine.join("vendor/BabelCDB/cards.cdb")).unwrap();
        db.execute_batch("CREATE TABLE datas (id INTEGER PRIMARY KEY, alias INTEGER);
            INSERT INTO datas VALUES (46986414, 0), (46986409, 46986414), (46986423, 46986414), (99999999, 12345);").unwrap();
        drop(db);
        let map = Passcodes::load(&engine).unwrap();
        std::fs::remove_dir_all(&engine).unwrap();
        assert_eq!((map.cid(46986409), map.cid(46986423)), (Some(4041), Some(4041)), "an art names its main card");
        assert_eq!(map.passcode(4041), Some(46986414), "a deck written back keeps the main passcode");
        assert_eq!(map.cid(99999999), None, "an alias of a card the server doesn't have names nothing");
    }

    #[test]
    fn a_ydk_file_reads_by_section_and_writes_back() {
        let deck = Ydk::parse(FILE).unwrap();
        assert_eq!(deck, Ydk { main: vec![89631139, 89631139, 46986414], extra: vec![44508094], side: vec![5318639] });
        assert_eq!(Ydk::parse(&deck.to_file()).unwrap(), deck);
        assert!(Ydk::parse("#main\n#extra\n!side\n").is_err());
        // Windows line ends and a byte-order mark, as Notepad saves it.
        assert_eq!(Ydk::parse(&format!("\u{feff}{}", FILE.replace('\n', "\r\n"))).unwrap(), deck);
    }

    #[test]
    fn a_ydke_link_reads_and_writes_back() {
        let deck = Ydk::parse(FILE).unwrap();
        let link = deck.to_link();
        assert!(link.starts_with("ydke://") && link.ends_with('!'));
        assert_eq!(Ydk::parse(&link).unwrap(), deck);
        assert!(Ydk::parse("ydke://abc").is_err());
    }

    #[test]
    fn import_maps_known_passcodes_and_counts_the_unknown_ones() {
        let map = Passcodes::with(&[(89631139, 4007), (46986414, 4041), (44508094, 7734)]);
        let row = |cid: u16| (cid != 7734).then_some(cid + 1);
        let got = import(&Ydk::parse(FILE).unwrap(), &map, row);
        assert_eq!((got.main, got.extra, got.side), (vec![4008, 4008, 4042], vec![], vec![]));
        // Stardust Dragon has no row here, Ash Blossom no card: both unknown.
        let left: Vec<(u32, usize)> = got.unknown.iter().map(|l| (l.passcode, l.copies)).collect();
        assert_eq!(left, vec![(44508094, 1), (5318639, 1)]);
    }

    #[test]
    fn import_names_each_left_out_card_and_says_why() {
        // A Link Monster, a staple printed after the game (Konami id past the game's newest), a card with no Konami id,
        // a game-era card with no row here, and a passcode the card data doesn't know.
        let mut map = Passcodes::with(&[(89631139, 4007), (14558127, 12950), (41999284, 13346), (61, 4500)]);
        map.cards.insert(41999284, ("Linkuriboh".into(), TYPE_LINK | 0x21));
        map.cards.insert(14558127, ("Ash Blossom & Joyous Spring".into(), 0x1021));
        map.cards.insert(40000000, ("Some OCG card".into(), 0x2));
        map.cards.insert(61, ("Old card".into(), 0x11));
        let ydk = Ydk { main: vec![89631139, 14558127, 14558127, 40000000, 61, 12345678], extra: vec![41999284], side: vec![14558127] };
        let got = import(&ydk, &map, |cid| (cid == 4007).then_some(816));
        assert_eq!(got.main, vec![816]);
        let left: Vec<(u32, usize, Option<&str>, Why)> = got.unknown.iter().map(|l| (l.passcode, l.copies, l.name.as_deref(), l.why)).collect();
        assert_eq!(left, vec![
            (14558127, 2, Some("Ash Blossom & Joyous Spring"), Why::Later),
            (40000000, 1, Some("Some OCG card"), Why::NotAdded),
            (61, 1, Some("Old card"), Why::NoRow),
            (12345678, 1, None, Why::Unknown),
            (41999284, 1, Some("Linkuriboh"), Why::CantShow("Link")),
            (14558127, 1, Some("Ash Blossom & Joyous Spring"), Why::Later),
        ]);
        // A short sentence, and apart from it a part per reason, its cards by name under their place in the deck.
        let kept = Kept { deck: crate::front::Deck { name: "D".into(), main: got.main, ..Default::default() }, unknown: got.unknown, versions: vec![], unowned: vec![("Pot of Greed".into(), 2)] };
        let json = kept.json("Yugi", 1);
        assert_eq!(json["summary"], "Imported \"D\" for Yugi: 1 + 0 + 0 cards. 7 cards left out.");
        assert_eq!(json["details"], "Link Monsters, which the game can't show: 1 card\n  Extra Deck: Linkuriboh\n\n\
            Printed after the game, not added here: 3 cards\n  Main Deck: Ash Blossom & Joyous Spring ×2\n  Side Deck: Ash Blossom & Joyous Spring\n\n\
            Anime, video game or prize cards, not added here: 1 card\n  Main Deck: Some OCG card\n\n\
            Not in this server's card list: 1 card\n  Main Deck: Old card\n\n\
            Passcodes no card data here knows (retired or custom cards): 1 card\n  Main Deck: 12345678\n\n\
            In the deck, but not held: 2 cards\n  Pot of Greed ×2");
        assert_eq!(json["message"].as_str().unwrap(), format!("{}\n\n{}\n\n{NEXT}", json["summary"].as_str().unwrap(), json["details"].as_str().unwrap()), "both, for the command line and older launchers");
        let first = &kept.json("Yugi", 1)["unknown"][0];
        assert_eq!((first["passcode"].as_u64(), first["copies"].as_u64(), first["name"].as_str()), (Some(14558127), Some(2), Some("Ash Blossom & Joyous Spring")));
        assert_eq!((first["part"].as_str(), first["reason"].as_str()), (Some("main"), Some("printed after the game and not added to this server")));
    }

    #[test]
    fn a_deck_that_came_whole_is_one_sentence() {
        let kept = Kept { deck: crate::front::Deck { name: "D".into(), main: vec![816], ..Default::default() }, unknown: vec![], versions: vec![], unowned: vec![] };
        let json = kept.json("Yugi", 1);
        assert_eq!(json["message"], "Imported \"D\" for Yugi: 1 + 0 + 0 cards.\n\nIt is in Load Deck the next time the game lists the decks.");
        assert_eq!((json["summary"].as_str(), json["details"].is_null()), (Some("Imported \"D\" for Yugi: 1 + 0 + 0 cards."), true));
    }

    #[test]
    fn another_version_of_a_card_comes_as_the_card_the_server_has_and_anime_cards_have_names() {
        // EDOPro's decks name Pre-Errata, Manga and GOAT versions by passcodes of their own, kept in its other databases:
        // Exchange of the Spirit (Pre-Errata), 511000820, was "a passcode no card data here knows".
        let engine = std::env::temp_dir().join(format!("yo3-ydk-versions-{}", std::process::id()));
        std::fs::create_dir_all(engine.join("vendor/BabelCDB")).unwrap();
        std::fs::write(engine.join("vendor/cardinfo.json"), r#"{"data":[{"id":17484499,"card_images":[{"id":17484499}],"misc_info":[{"konami_id":5360}]},{"id":22702055,"card_images":[],"misc_info":[{"konami_id":4346}]}]}"#).unwrap();
        let fill = |file: &str, rows: &str| {
            let db = rusqlite::Connection::open(engine.join("vendor/BabelCDB").join(file)).unwrap();
            db.execute_batch(&format!("CREATE TABLE datas (id INTEGER PRIMARY KEY, alias INTEGER, type INTEGER); CREATE TABLE texts (id INTEGER PRIMARY KEY, name TEXT); {rows}")).unwrap();
        };
        fill("cards.cdb", "INSERT INTO datas VALUES (17484499, 0, 4); INSERT INTO texts VALUES (17484499, 'Exchange of the Spirit');");
        fill("cards-unofficial.cdb", "INSERT INTO datas VALUES (511000820, 17484499, 4), (511000504, 0, 2), (151000026, 22702055, 2), (100000078, 0, 16386), (511000001, 0, 16401);
            INSERT INTO texts VALUES (511000820, 'Exchange of the Spirit (Pre-Errata)'), (511000504, 'Magician''s Library'), (151000026, 'A Legendary Ocean (Action Field)'), (100000078, 'Quick Summon (Anime) - TBR'), (511000001, 'Some Token');");
        let map = Passcodes::load(&engine).unwrap();
        std::fs::remove_dir_all(&engine).unwrap();
        // 17484500: an artwork number EDOPro has retired, just past the card's own; 511000821 isn't one (ProjectIgnis' own
        // numbers follow each other card by card).
        let got = import(&Ydk { main: vec![511000820, 511000820, 17484499, 17484500, 511000504, 151000026, 511000821], ..Default::default() }, &map, Some);
        assert_eq!(got.main, vec![5360; 4]);
        assert_eq!(got.versions, ["Exchange of the Spirit (Pre-Errata)", "Exchange of the Spirit (17484500)"], "said once, the printed card not at all");
        let left: Vec<(Option<&str>, Why)> = got.unknown.iter().map(|l| (l.name.as_deref(), l.why)).collect();
        assert_eq!(left, [(Some("Magician's Library"), Why::NotAdded), (Some("A Legendary Ocean (Action Field)"), Why::NotAdded), (None, Why::Unknown)], "an Action Field isn't the Umi its alias counts as");
        assert_eq!((map.why_left_out(100000078).1, map.why_left_out(511000001).1), (Why::NotAdded, Why::Token), "a Spell with the Token bit is no Token");
        assert_eq!(map.passcode(5360), Some(17484499), "a deck written back names the printed card");
    }

    #[test]
    fn export_writes_each_rows_passcode() {
        let map = Passcodes::with(&[(89631139, 4007), (46986414, 4041)]);
        let (ydk, missing) = export(&[4008, 4042, 9], &[], &[4008], &map, |row| (row != 9).then(|| row - 1));
        assert_eq!(ydk, Ydk { main: vec![89631139, 46986414], extra: vec![], side: vec![89631139] });
        assert_eq!(missing, vec![9]);
    }
}
