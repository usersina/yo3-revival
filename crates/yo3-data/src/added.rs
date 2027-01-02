//! Cards the game never had (#75): `engine/added-cards.json` (made by `tools/engine/added-cards.py` from
//! `engine/added`), each a complete row of the client's card table after the game's own rows.
//!
//! Two consumers read the same list. The server adds the rows to the [`CardDb`] it uses for everything ([`CardDb::add`]),
//! so decks, collections, deck checks and duels know the cards by row like any other. The launcher builds the extended
//! copies of the game's card files ([`extend_files`]), which the connection DLL hands the game in place of its own when
//! it loads them (the loader `0x40DEE0` reads every file to its end into growable arrays, and finds a Konami id's row
//! through `CARD_IntID`, whose bounds it computes from the rows: no count is fixed in the game). The game then has the
//! new rows as if they had always been there.
//!
//! The files, by what a row needs (docs/client-internals.md, Card data):
//! - `CARD_Prop` (8 bytes a row) and `CARD_Genre` (8 bytes a row): appended.
//! - `CARD_IntID`: a row number (u16) per Konami id from the lowest id of the table; grown to the new ids.
//! - `CARD_Indx_<lang>`: a name and a text offset per row into `CARD_Name_<lang>` / `CARD_Desc_<lang>` (UTF-16, NUL
//!   ended), then one more entry, the files' ends. `_R` (the readings) has no text file.
//! - `CARD_Sort_<lang>` and `CARD_Sort2_<lang>`: the rows in two display orders (`Sort2` alphabetical, `Sort` the game's
//!   own; alternate artworks are left out of `Sort`). A new row goes in alphabetical place in `Sort2` and at the end of
//!   `Sort`. A row missing from them would not appear where the game walks these lists.
//!
//! The added cards' names and texts are English in every language's files (the database has no other).
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::{Card, CardDb};

/// The file's `format`.
pub const FORMAT: &str = "yo3-added-cards";
/// The languages whose card files the game ships (`E` English first), and `R`, the readings, which has names only.
pub const LANGUAGES: [&str; 7] = ["E", "F", "G", "I", "J", "K", "S"];

/// One added card: its permanent row and Konami id, the EDOPro passcode the engine plays, and the row's words.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AddedCard {
    pub row: u16,
    pub cid: u16,
    pub passcode: u32,
    pub name: String,
    /// The card's text, with the game's line break (`\r`).
    pub desc: String,
    /// `CARD_Prop`'s two words: `a` the Konami id, ATK/10 and DEF/10; `b` the kind, attribute, level, race and artwork.
    pub a: u32,
    pub b: u32,
    #[serde(default)]
    pub genre: u64,
    /// A card never printed (#75): played only with the anime card versions on; every duel with it is refused otherwise.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub anime_only: bool,
    /// A Token a card's effect makes (TYPE_TOKEN, no Konami id: a stand-in): a row of the client's card table, so the
    /// client can show it on the field, and never a card a player holds.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub token: bool,
    /// One of EDOPro's Boss Duel cards (anime-only, Forbidden in Revival Season): kept out of the Anime Collection pack,
    /// where it would be a pull no deck can use; the host gives it (`give-cards`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub boss: bool,
    /// An anime-only card built on More cards (#146), as servers before the card groups served it; read for them only
    /// (the groups' [`needs`](Self::needs) say it now).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub needs_more: bool,
    /// Its group: the switch that puts it in play (the file of engine/added it is in). A server before the groups sent
    /// none: [`group`](Self::group) works it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Group>,
    /// The other groups it is built on (its script names one of their cards, or its archetype is theirs): it plays only
    /// while they are on too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<Group>,
    /// The game's cards that take its place in an NPC's or official deck while it is out of play, best first (CARD_Prop
    /// rows, engine/added/native.tsv): [`Added::resolve`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stand_ins: Vec<u16>,
    /// Its line's note in engine/added: the batch it came in, which puts a printed card in its pack
    /// ([`PRINTED_PACKS`]).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// A group of added cards (engine/added/GROUP.tsv), each in play while the server's setting of its name is on: printed
/// cards (Boosters) or anime-only ones (Episodes), of the game's era (Legacy: DM, GX, 5D's) or later series (Future).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Group {
    LegacyBoosters,
    FutureBoosters,
    LegacyEpisodes,
    FutureEpisodes,
}

impl Group {
    pub const ALL: [Group; 4] = [Group::LegacyBoosters, Group::FutureBoosters, Group::LegacyEpisodes, Group::FutureEpisodes];

    /// Its setting's and file's name.
    pub fn name(self) -> &'static str {
        match self {
            Group::LegacyBoosters => "legacy-boosters",
            Group::FutureBoosters => "future-boosters",
            Group::LegacyEpisodes => "legacy-episodes",
            Group::FutureEpisodes => "future-episodes",
        }
    }

    /// How players read it: Legacy Boosters...
    pub fn title(self) -> &'static str {
        match self {
            Group::LegacyBoosters => "Legacy Boosters",
            Group::FutureBoosters => "Future Boosters",
            Group::LegacyEpisodes => "Legacy Episodes",
            Group::FutureEpisodes => "Future Episodes",
        }
    }

    /// An Episodes group: anime-only cards.
    pub fn episodes(self) -> bool {
        matches!(self, Group::LegacyEpisodes | Group::FutureEpisodes)
    }
}

/// Which cards a server has in play: each [`Group`] of added cards, and the game's own cards played by their anime
/// effects (`anime_effects`, the reviewed anime versions, #60).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Switches {
    pub legacy_boosters: bool,
    pub future_boosters: bool,
    pub legacy_episodes: bool,
    pub future_episodes: bool,
    pub anime_effects: bool,
}

impl Switches {
    /// A new server's: the 2011 game, nothing added and no anime effect (a server from before the groups keeps its
    /// printed cards: `store::keep_printed_cards` in the server).
    pub const DEFAULT: Switches = Switches::NONE;
    /// Every printed card, no anime one: what a server had before the card groups unless its host changed it.
    pub const PRINTED: Switches = Switches { legacy_boosters: true, future_boosters: true, legacy_episodes: false, future_episodes: false, anime_effects: false };
    /// Everything on.
    pub const ALL: Switches = Switches { legacy_boosters: true, future_boosters: true, legacy_episodes: true, future_episodes: true, anime_effects: true };
    /// The game as it was (2011): nothing added, no anime effect.
    pub const NONE: Switches = Switches { legacy_boosters: false, future_boosters: false, legacy_episodes: false, future_episodes: false, anime_effects: false };

    /// The switches of the two settings before the groups (#146): `anime-cards` (both Episodes groups and the anime
    /// effects) and `more-cards` (both Boosters groups).
    pub fn of_pools(anime: bool, more: bool) -> Switches {
        Switches { legacy_boosters: more, future_boosters: more, legacy_episodes: anime, future_episodes: anime, anime_effects: anime }
    }

    pub fn on(&self, group: Group) -> bool {
        match group {
            Group::LegacyBoosters => self.legacy_boosters,
            Group::FutureBoosters => self.future_boosters,
            Group::LegacyEpisodes => self.legacy_episodes,
            Group::FutureEpisodes => self.future_episodes,
        }
    }

    pub fn with(mut self, group: Group, on: bool) -> Switches {
        match group {
            Group::LegacyBoosters => self.legacy_boosters = on,
            Group::FutureBoosters => self.future_boosters = on,
            Group::LegacyEpisodes => self.legacy_episodes = on,
            Group::FutureEpisodes => self.future_episodes = on,
        }
        self
    }

    /// The groups switched off.
    pub fn off(&self) -> Vec<Group> {
        Group::ALL.into_iter().filter(|g| !self.on(*g)).collect()
    }

    /// Some anime-only card is in play: the engine loads the anime cards' data and scripts.
    pub fn any_episodes(&self) -> bool {
        self.legacy_episodes || self.future_episodes
    }

    /// No printed card the game never had is in play: banlists keep the copies they have without them (Revival Season's
    /// `without_more` rows).
    pub fn no_boosters(&self) -> bool {
        !self.legacy_boosters && !self.future_boosters
    }

    /// The rules engine loads the anime cards' data: an anime-only card or an anime effect is on.
    pub fn anime_data(&self) -> bool {
        self.anime_effects || self.any_episodes()
    }

    /// NPCs play their anime decks (and official decks their anime lists): some anime card or effect is on.
    pub fn anime_decks(&self) -> bool {
        self.anime_effects || self.any_episodes()
    }

    /// Every combination of the five switches, for the tests that hold for each.
    pub fn every() -> impl Iterator<Item = Switches> {
        (0u8..32).map(|b| Switches { legacy_boosters: b & 1 != 0, future_boosters: b & 2 != 0, legacy_episodes: b & 4 != 0,
            future_episodes: b & 8 != 0, anime_effects: b & 16 != 0 })
    }
}

/// What [`Added::resolve`] makes of a deck with the cards out of play now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolved {
    /// Every card of it is in play.
    AsIs,
    /// Too many of its cards are out (at least [`RETIRE_SHARE`]), or one has no stand-in left within the limits: a custom
    /// NPC's level isn't offered, a game NPC's plays the client's preset, an official deck leaves the Official tab.
    Retired,
    /// Its lists with the cards out of play replaced by their stand-ins (main, extra).
    Deck(Vec<u16>, Vec<u16>),
}

/// The share of a deck's cards out of play from which it retires rather than play stand-ins.
pub const RETIRE_SHARE: f64 = 0.5;

impl AddedCard {
    /// Its group: the one its file gave, else (a server before the groups) Legacy Episodes for an anime-only card and
    /// Legacy Boosters for the others.
    pub fn group(&self) -> Group {
        self.group.unwrap_or(if self.anime_only { Group::LegacyEpisodes } else { Group::LegacyBoosters })
    }

    /// Whether a player's deck may hold it now: its group and the groups it needs are on. A Token is never held.
    pub fn in_play(&self, switches: &Switches) -> bool {
        !self.token && switches.on(self.group()) && self.needs.iter().all(|g| switches.on(*g))
    }

    /// A More card (#146): a printed card the game never had, in play only while the server's `more-cards` setting is
    /// on. Not an anime-only card (the Anime pool, `anime-cards`), nor a Token (no card a player holds).
    pub fn more(&self) -> bool {
        !self.anime_only && !self.token
    }

    /// Whether this card is out of play while the server has More Cards off: a More card, or an anime-only card built on
    /// them ([`needs_more`](Self::needs_more)).
    pub fn out_without_more(&self) -> bool {
        self.more() || (self.needs_more && !self.token)
    }

    /// A Field Spell (kind 13 Spell, subtype 2 Field in `b` bits 16-18, as the game's own Field Spells have it): the game
    /// has no duel field picture (`data/field/<id>_1.png`) for it, so the launcher puts one in its folder.
    pub fn field_spell(&self) -> bool {
        (self.b >> 3) & 0x1F == 13 && (self.b >> 16) & 7 == 2
    }

    /// The row as [`CardDb`] holds the game's own.
    pub fn card(&self) -> Card {
        let (a, b) = (self.a, self.b);
        Card {
            row: self.row,
            cid: self.cid,
            atk: ((a >> 14) & 0x1FF) * 10,
            def: ((a >> 23) & 0x1FF) * 10,
            level: (b >> 12) & 0xF,
            attribute: (b >> 8) & 0xF,
            race: (b >> 19) & 0x1F,
            kind: (b >> 3) & 0x1F,
            art: (b >> 27) & 7,
            words: [a, b],
            genre: self.genre,
            name: self.name.clone(),
            desc: self.desc.clone(),
        }
    }
}

/// The added cards of a server: none, or rows `first_row`, `first_row + 1`, ... in order.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Added {
    pub first_row: u16,
    pub cards: Vec<AddedCard>,
    /// The server has anime cards off: its anime-only cards are Forbidden in every banlist the launcher writes
    /// ([`extend_files`]), so Edit Deck marks them and the game's own deck check refuses a deck with one. Not in the
    /// engine's file; the server sets it in what it serves ([`Added::render_for`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub anime_only_banned: bool,
    /// The server has More Cards off (#146): its More cards ([`AddedCard::more`]) are Forbidden in every banlist the
    /// launcher writes, as the anime-only cards are with [`anime_only_banned`](Self::anime_only_banned). Not in the
    /// engine's file; the server sets it in what it serves.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub more_banned: bool,
    /// The groups the server has off now: their cards (and the cards needing them) are Forbidden in every banlist the
    /// launcher writes, as [`anime_only_banned`](Self::anime_only_banned) and [`more_banned`](Self::more_banned) did. Not in
    /// the engine's file; the server sets it in what it serves ([`Added::render_for`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub off_groups: Vec<Group>,
    /// Revival Season's copies of a card, where not three, by CARD_Prop row (a card's lowest, as the decks name it): the
    /// limits [`Added::resolve`] keeps a deck within. Not served.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub limits: std::collections::BTreeMap<String, u32>,
    /// The same without the cards the game never had: the limits while both Boosters groups are off. Not served.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub native_limits: std::collections::BTreeMap<String, u32>,
    /// The stand-ins of the game's own limited cards, by the same rows: what a deck plays for its copies past
    /// the limits. Not served.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub native_stand_ins: std::collections::BTreeMap<String, Vec<u16>>,
    /// Characters the game never had as NPCs (`engine/added/npcs/`), in the Kaiba Corporation slots past its 25.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub npcs: Vec<AddedNpc>,
    /// The game's own NPCs' anime decks (`engine/added/npcs/game/`): their printed decks stay the client's
    /// presets (the decks their recipes give), and with anime cards on they play these.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub game_npcs: Vec<GameNpc>,
    /// The host's own banlists (#77, EDOPro `lflist.conf` files in the server's `banlists` folder): each becomes
    /// `data/regulation/<id>.y3r` with its name in the UI texts, so Edit Deck marks its limits and the game's own deck
    /// check knows it. Not in the engine's file; the server sets them in what it serves.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub banlists: Vec<AddedBanlist>,
    /// Avatar items the game never had (`engine/added/avatar-items.json`): a free catalogue id, a style, new files made from
    /// a game part's model and texture. See [`AddedAvatarItem`] and docs/avatar-items.md.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub avatar_items: Vec<AddedAvatarItem>,
    /// Characters' looks (`engine/added/avatar-items.json`'s `character_sets`, expanded by tools/engine/added-cards.py): each
    /// names the [`avatar_items`](Self::avatar_items) that make it up, which a player wears piece by piece and an NPC's figure
    /// `avatar:set=NAME` wears whole. See [`CharacterSet`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub character_sets: Vec<CharacterSet>,
    /// Official decks of ours (`engine/added/decks/`): archetype decks on Load Deck's Official tab, as the game's own recipes
    /// ([`official_deck_files`]); every player holds them. See [`OfficialDeck`] and docs/npc-decks.md.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub official_decks: Vec<OfficialDeck>,
}

/// One official deck of ours: a recipe on Load Deck's Official tab (`0x43D8D0` lists the catalogue's kind-5 rows the
/// player holds and loads each one's `data/recipe/<id>.y3d`, its name from the recipe's `name_id` text). Its `slot` is
/// permanent (the file's number) and gives its recipe id, catalogue row and texts.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OfficialDeck {
    pub slot: u16,
    pub name: String,
    pub description: String,
    /// CARD_Prop rows (tools/engine/added-cards.py resolves the file's card names).
    pub main: Vec<u16>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<u16>,
    /// The slot of the deck this one takes the place of while the server plays anime cards: a list built on anime effects,
    /// shown only then ([`official_decks_for`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anime_of: Option<u16>,
}

/// The official decks' recipe ids (`data/recipe/<id>.y3d`): past the game's (1-219).
pub const OFFICIAL_DECK_IDS: u32 = 900;
/// Their catalogue rows (the item a player holds; `yo3pbininfo.bin` has 4,096, the game's recipes and items below 3000
/// and none from there; the pbin bitmap covers all 4,096).
pub const OFFICIAL_DECK_ROWS: u16 = 3000;
/// Their texts: name `24200 + 2 * slot`, description `+ 1` (24118-24499 is free in every language; the game's recipe
/// texts are 24000-24117).
pub const OFFICIAL_DECK_TEXTS: u32 = 24200;
/// How many slots there are (the texts' room).
pub const OFFICIAL_DECK_SLOTS: u16 = 100;

impl OfficialDeck {
    pub fn recipe_id(&self) -> u32 {
        OFFICIAL_DECK_IDS + u32::from(self.slot)
    }
    /// Its catalogue row, the item a player holds to see it on the Official tab.
    pub fn item(&self) -> u16 {
        OFFICIAL_DECK_ROWS + self.slot
    }
    pub fn name_text(&self) -> u32 {
        OFFICIAL_DECK_TEXTS + 2 * u32::from(self.slot)
    }
    pub fn description_text(&self) -> u32 {
        self.name_text() + 1
    }
}

/// Checks the official decks: slots 1 to [`OFFICIAL_DECK_SLOTS`] - 1, once each, 40-60 main cards and at most 15 extra.
pub fn check_official_decks(decks: &[OfficialDeck]) -> Result<(), String> {
    let mut seen = std::collections::HashSet::new();
    for d in decks {
        if d.slot == 0 || d.slot >= OFFICIAL_DECK_SLOTS || !seen.insert(d.slot) {
            return Err(format!("official deck {} ({}): its slot is taken or not 1-{}", d.slot, d.name, OFFICIAL_DECK_SLOTS - 1));
        }
        if !(40..=60).contains(&d.main.len()) || d.extra.len() > 15 {
            return Err(format!("official deck {} ({}): {} main and {} extra cards (40-60, at most 15)", d.slot, d.name, d.main.len(), d.extra.len()));
        }
        if d.anime_of.is_some_and(|of| !decks.iter().any(|o| o.slot == of && o.anime_of.is_none())) {
            return Err(format!("official deck {} ({}): the deck it is the anime list of is not one", d.slot, d.name));
        }
    }
    Ok(())
}

fn male() -> u8 {
    1
}

/// The UI text ids of the new avatar items' names (`AddedAvatarItem::text_id`): 26700-26999 are free in every language
/// (the game's item names run 26000-26600, its next text is 27000+ and 26367-26999 are unused in all seven tables).
pub const AVATAR_TEXTS: std::ops::Range<u32> = 26700..27000;
/// The catalogue ids the client's tables cover (`0x427AA0`: below 0x4FA); a new item takes a free one (kind 0).
pub const AVATAR_IDS: u16 = 0x4FA;
/// The only men's hair style no game item uses (the leftover `mh087`): the connection DLL's first new hair takes it.
pub const FREE_HAIR_STYLE: u32 = 21;
/// The duel disk styles a new disk takes: the game's table has 108 rows (its 53 disks, then the facial accessories' files),
/// and the connection DLL's copy of it 128 (docs/avatar-items.md).
pub const NEW_DISK_STYLES: std::ops::RangeInclusive<u32> = 108..=255;
/// The hair front styles of new items (the connection DLL copies the game's tables, men's 0-32 and women's 33-63, to hold 192): men's 64-127
/// and, besides the free [`FREE_HAIR_STYLE`], women's 128-191.
pub const NEW_HAIR_MEN: std::ops::RangeInclusive<u32> = 64..=127;
pub const NEW_HAIR_WOMEN: std::ops::RangeInclusive<u32> = 128..=191;
/// The back hair styles of new items (the game's are men's 0-3 and women's 4-6): men's 7-38, women's 39-71. A back style is a column of every
/// front hair's rows, so a new one is a whole-hair mesh worn with any front style.
pub const NEW_BACK_MEN: std::ops::RangeInclusive<u32> = 7..=38;
pub const NEW_BACK_WOMEN: std::ops::RangeInclusive<u32> = 39..=71;
/// The eyes and mouth styles of new items (the game's eyes are men's 0-8 and women's 9-16, its mouths men's 0-2 and women's 3-4). A face model is
/// one per (eyes, mouth) pair, so a new eyes style is one face mesh worn with any mouth and a new mouth one worn with any eyes.
pub const NEW_EYES_MEN: std::ops::RangeInclusive<u32> = 17..=55;
pub const NEW_EYES_WOMEN: std::ops::RangeInclusive<u32> = 56..=95;
pub const NEW_MOUTH_MEN: std::ops::RangeInclusive<u32> = 5..=25;
pub const NEW_MOUTH_WOMEN: std::ops::RangeInclusive<u32> = 26..=47;
/// The facial accessories' styles of new items (one table of styles; the game's are glasses 0-13 for both sexes, men's slot 1 14-36 and slot 2
/// {27, 28, 34, 37-40}, women's slot 1 41-50 and slot 2 {44, 48, 51-54}): slot 1 (category 2) men's 55-86, women's 87-118, slot 2 (category 9, the
/// glasses) men's 119-150, women's 151-183.
pub const NEW_ACC1_MEN: std::ops::RangeInclusive<u32> = 55..=86;
pub const NEW_ACC1_WOMEN: std::ops::RangeInclusive<u32> = 87..=118;
pub const NEW_ACC2_MEN: std::ops::RangeInclusive<u32> = 119..=150;
pub const NEW_ACC2_WOMEN: std::ops::RangeInclusive<u32> = 151..=183;
/// The clothes styles of new items (the game's table has 109 rows, men's 0-60 and women's 61-108): men's 109-172, women's 173-236.
pub const NEW_CLOTHES_MEN: std::ops::RangeInclusive<u32> = 109..=172;
pub const NEW_CLOTHES_WOMEN: std::ops::RangeInclusive<u32> = 173..=236;

/// A new avatar item (hair front, clothes and duel disks are the categories the connection DLL's tables take yet): `id` a catalogue row the
/// game leaves free, shown as `name` (text `text_id`), worn through `style`. Its files are made from the game's own: the
/// model `from_model` (`mh001`) copied as `model` (`mh900`), the texture `from_texture` (`mh0100`) turned by `hue` degrees
/// into `texture` (`mh9000`), in the launcher's folder (`avatar/`); the DLL reads them by full path.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AddedAvatarItem {
    pub id: u16,
    pub name: String,
    pub text_id: u32,
    /// 1 hair front, 2 and 9 facial accessories 1 and 2, 4 eyes, 5 mouth, 6 clothes, 7 back hair, 8 duel disks. For eyes and mouth `texture` and `from_texture` are stems without the
    /// skin tone's digit (`mf000` for `mf0000.png`, `mf0001.png`, `mf0002.png`).
    pub category: u32,
    /// 1 a men's part, 2 a women's (a disk's style is shared: only the catalogue row differs; hair and clothes take the
    /// sex's own style range).
    #[serde(default = "male")]
    pub kind: u8,
    pub style: u32,
    /// 0 the shop sells it (100 BP), 1 every player owns it.
    pub sub: u8,
    pub model: String,
    pub texture: String,
    pub from_model: String,
    pub from_texture: String,
    /// The texture's hue turned by this many degrees (-180 to 180), 0 for the game's colours.
    #[serde(default)]
    pub hue: i32,
}

/// A character's look: new avatar items (a hair, clothes, a duel disk) a player can wear and an NPC's figure can wear whole
/// (`avatar:set=dartz,scale=0.95`, see [`expand_sets`]). `face` is the face part the figure takes (`mf001`, `ff000` by `kind`
/// when absent), `skin` and `eyes` as in a figure.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CharacterSet {
    pub name: String,
    pub title: String,
    /// 1 men's, 2 women's.
    #[serde(default = "male")]
    pub kind: u8,
    /// The ids of [`Added::avatar_items`] that make it up.
    pub items: Vec<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skin: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eyes: Option<String>,
}

/// A banlist the game never had: its number (21 on, never reused), its name and its name's UI text id, its lists by
/// Konami id (Forbidden, Limited, Semi-Limited, three copies) and the copies of a card in none (3; 0 for an allowlist).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AddedBanlist {
    pub id: u32,
    pub name: String,
    pub name_id: u32,
    pub lists: [Vec<u16>; 4],
    pub default_limit: u32,
    /// Its lists while the server has More Cards off (#146), when they differ: Revival Season's rows that exist only
    /// because of the More cards go back to their copies without them. The server serves these in place of `lists` then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub without_more: Option<[Vec<u16>; 4]>,
}

/// The UI text ids of the custom banlists' names (`AddedBanlist::name_id`): after the Anime Collection's (23120-23121),
/// in the free range 23120-23199 of every language's table.
pub const BANLIST_NAME_TEXT: u32 = 23130;
/// How many custom banlists (the host's and the players') a server serves at once (one name text each).
pub const MAX_BANLISTS: usize = 70;

impl AddedBanlist {
    /// Its `.y3r` record from a game banlist's (`template`, the game's newest): its number, name and lists, each value in
    /// the type the template has it.
    pub fn record(&self, template: &yo3_proto::Message) -> yo3_proto::Message {
        let mut rule = template.clone();
        let mut set = |key: &str, value: yo3_proto::Value| match rule.fields.iter_mut().find(|(k, _)| k == key) {
            Some((_, v)) => *v = value,
            None => rule.fields.push((key.into(), value)),
        };
        let number = |key: &str, n: u32| match template.get(key) {
            Some(yo3_proto::Value::Text(_) | yo3_proto::Value::TextAlt(_)) => yo3_proto::Value::text(&n.to_string()),
            Some(yo3_proto::Value::U32Alt(_)) => yo3_proto::Value::U32Alt(n),
            _ => yo3_proto::Value::U32(n),
        };
        set("regulation_id", number("regulation_id", self.id));
        set("name_id", number("name_id", self.name_id));
        set("addition_card", number("addition_card", self.default_limit));
        for (i, list) in self.lists.iter().enumerate() {
            set(&format!("card{i}"), yo3_proto::Value::Bin(list.iter().flat_map(|c| c.to_be_bytes()).collect()));
        }
        rule
    }
}

/// A custom NPC: a slot in [`CUSTOM_NPC_SLOTS`] (ids `120 + 3 * slot` to `+ 2`, one per level), on a body the game has
/// (`body`, one of its 25 NPCs: the launcher copies that NPC's model, portrait and faces until the character has its own
/// pictures).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AddedNpc {
    pub slot: u32,
    pub name: String,
    /// The Kaiba Corporation screen's text about them.
    pub help: String,
    /// The tab: 0 Yu-Gi-Oh!, 1 GX, 2 5D's.
    pub series: u32,
    /// The game NPC whose skeleton and animations it moves with (0-24).
    pub body: u32,
    /// What it wears on that skeleton: "mannequin" for our clothes-store mannequin (`doll.rs`), else the game NPC's
    /// own body and skins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub figure: Option<String>,
    /// The duel cut-in's background, `data/gfx/cutin_bg_npc01.swf` to `10` (the connection DLL's table for 0x788C40);
    /// absent: the body's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cutin_bg: Option<u32>,
    /// Its ace monster and trump card, by card name: the client plays the ace's own summon and attack cut-ins (`summon_3*`,
    /// `attack_2*`) and the trump card's activation (`h_invoke_1*`, `f_invoke_1*`) for them, with their lines (the server sends
    /// them in the roster as `ace_monster` and `trump_card`; docs/client-internals.md, "Which motion a cut-in plays").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ace: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trump: Option<String>,
    /// Three, the easiest first: each a deck by card names (the anime deck plays while the server has anime cards on).
    pub levels: Vec<AddedNpcLevel>,
    /// What they say, by line number in their block of the UI texts (`62000 + 300 * slot + n`): per level a hundred,
    /// as the game's own NPCs (0 the duel's opening, 1-24 the duel's moments, 24 the ace monster with `@@m`, 25-36
    /// Kaiba Corporation's talk, 37-86 the win, loss and draw; `@@s` the player's name). The talk needs them: without,
    /// the scene shows no body.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    /// Keyed by the line number as text: the added cards are read flattened, where serde can't read number keys.
    pub lines: std::collections::BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AddedNpcLevel {
    /// The title of `deck`, and of the others without their own. What the server serves is the title of the deck the level
    /// plays now (`World::npc_deck`).
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anime_title: Option<String>,
    /// The title of `classic_deck`, or, without one, of `deck` with its stand-ins while the Legacy
    /// Boosters are off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classic_title: Option<String>,
    pub deck: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anime_deck: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anime_extra: Vec<String>,
    /// Anime-only cards this level's anime deck wants that the server doesn't have yet (a later batch's): each plays
    /// in place of one copy of `instead` (in `anime_deck` or `anime_extra`) until the server knows the card.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anime_waiting: Vec<AnimeWaiting>,
    /// Its deck in the 2011 game, the game's own cards only: played while both Boosters groups are off, and when its own
    /// deck retires (`World::npc_deck`). Empty: stand-ins, as every other deck.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classic_deck: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classic_extra: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnimeWaiting {
    pub card: String,
    pub instead: String,
}

impl AddedNpcLevel {
    /// The anime deck as it plays now (main, extra): each waiting card the server knows (`known`) replaces one copy of
    /// its stand-in, the others wait.
    pub fn anime_cards(&self, known: impl Fn(&str) -> bool) -> (Vec<String>, Vec<String>) {
        anime_cards(&self.anime_deck, &self.anime_extra, &self.anime_waiting, known)
    }
}

/// A deck by card names as it plays now (main, extra): each waiting card the server knows (`known`) replaces one copy
/// of its stand-in, the others wait.
fn anime_cards(deck: &[String], extra: &[String], waiting: &[AnimeWaiting], known: impl Fn(&str) -> bool) -> (Vec<String>, Vec<String>) {
    let (mut main, mut extra) = (deck.to_vec(), extra.to_vec());
    for w in waiting.iter().filter(|w| known(&w.card)) {
        for list in [&mut main, &mut extra] {
            if let Some(at) = list.iter().position(|n| *n == w.instead) {
                list[at] = w.card.clone();
                break;
            }
        }
    }
    (main, extra)
}

/// One of the game's own NPCs (`slot` 0-24, `name` for reading the file) with an anime deck per level.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameNpc {
    pub slot: u32,
    pub name: String,
    /// Its ace monster and trump card, by card name: the client plays the ace's own summon and attack cut-ins (`summon_3*`,
    /// `attack_2*`) and the trump card's activation (`h_invoke_1*`, `f_invoke_1*`) for them, with their lines (the server sends
    /// them in the roster as `ace_monster` and `trump_card`; docs/client-internals.md, "Which motion a cut-in plays").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ace: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trump: Option<String>,
    pub levels: Vec<GameNpcLevel>,
}

/// A game NPC level's anime deck, by card names, as [`AddedNpcLevel`]'s, and the printed deck it plays instead of the
/// client's preset when one is given (a Boss deck: the preset stays its first-win recipe).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameNpcLevel {
    /// The titles of our decks, as [`AddedNpcLevel`]'s; without one, a deck keeps the client's own title for its preset (in
    /// the player's language). What the server serves is the title of the deck the level plays now, if it isn't the preset's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anime_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classic_title: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deck: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<String>,
    pub anime_deck: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anime_extra: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anime_waiting: Vec<AnimeWaiting>,
    /// Its deck in the 2011 game, the game's own cards only: played while both Boosters groups are off, and when its own
    /// deck retires (`World::npc_deck`). Empty: stand-ins, as every other deck.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classic_deck: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classic_extra: Vec<String>,
}

impl GameNpcLevel {
    /// The anime deck as it plays now, as [`AddedNpcLevel::anime_cards`].
    pub fn anime_cards(&self, known: impl Fn(&str) -> bool) -> (Vec<String>, Vec<String>) {
        anime_cards(&self.anime_deck, &self.anime_extra, &self.anime_waiting, known)
    }
}

impl GameNpc {
    /// Its three NPC ids, one per level.
    pub fn ids(&self) -> [u32; 3] {
        let first = FIRST_NPC_ID + 3 * self.slot;
        [first, first + 1, first + 2]
    }
}

/// Checks the game NPCs' anime decks: each one of the game's 25 slots, once, with three levels.
pub fn check_game_npcs(npcs: &[GameNpc]) -> Result<(), String> {
    let mut seen = std::collections::HashSet::new();
    for npc in npcs {
        if npc.slot >= 25 {
            return Err(format!("{}: slot {} is no game NPC's (0-24)", npc.name, npc.slot));
        }
        if !seen.insert(npc.slot) {
            return Err(format!("{}: slot {} twice", npc.name, npc.slot));
        }
        if npc.levels.len() != 3 {
            return Err(format!("{}: {} levels, not 3", npc.name, npc.levels.len()));
        }
        if let Some(level) = npc.levels.iter().position(|l| l.deck.is_empty() && !l.extra.is_empty()) {
            return Err(format!("{}: level {} has an Extra Deck but no printed deck", npc.name, level + 1));
        }
    }
    Ok(())
}

/// The first NPC id (0x4BFE34): NPC k's levels are `FIRST_NPC_ID + 3k` to `+ 2`.
pub const FIRST_NPC_ID: u32 = 120;
/// Text ids: NPC k's name `0x5208 + 2k` and help `+ 1` (0x4BFE34); NPC id i's preset's title `0x5FB4 + 2i` (0x4BFE05).
pub const NPC_NAME_TEXT: u32 = 0x5208;
pub const NPC_DECK_TITLE_TEXT: u32 = 0x5FB4;
/// NPC k's lines: texts `62000 + 300k` on (Pegasus's "My turn now!" is 63501).
pub const NPC_LINES_TEXT: u32 = 62000;
/// The Kaiba Corporation slots a custom NPC can take: past the game's 25 (0-24), up to 99, the last whose name
/// (`NPC_NAME_TEXT + 2 * slot`) is a free text (slot 100's is another of the game's). The connection DLL makes room for
/// as many (`NPC_SLOTS` in tools/mod/card-profile.h), moves the deck titles ([`deck_title_text`]) and reads
/// the players' NPC experience (the record's `npcbin`, 0x51C680) up to id 512. docs/custom-npcs.md has the limits.
pub const CUSTOM_NPC_SLOTS: std::ops::RangeInclusive<u32> = 25..=99;
/// NPC id `id`'s deck title text: the connection DLL moves the game's three lookups of it (0x4BB299, 0x4BFE05, 0x5174A8;
/// tools/mod/card-profile.h `npc_ids_install`) from `NPC_DECK_TITLE_TEXT + 2 * id`, which also names the preset's recipe
/// (its `name_id`) and from id 250 is a player title (text 25000, "THE AFRO KAISER"). The launcher writes every NPC's.
pub fn deck_title_text(id: u32) -> u32 {
    200_000 + 2 * id
}

/// Checks the custom NPCs: each in [`CUSTOM_NPC_SLOTS`], one per slot, on a game body (0-24), three levels, a cut-in
/// background of 1-10.
pub fn check_npcs(npcs: &[AddedNpc]) -> Result<(), String> {
    let mut seen = std::collections::HashSet::new();
    for npc in npcs {
        let (first, last) = (CUSTOM_NPC_SLOTS.start(), CUSTOM_NPC_SLOTS.end());
        if !CUSTOM_NPC_SLOTS.contains(&npc.slot) || npc.body >= 25 {
            return Err(format!("{}: slot {} ({first}-{last}) on body {} (0-24)", npc.name, npc.slot, npc.body));
        }
        if !seen.insert(npc.slot) {
            return Err(format!("{}: slot {} is another NPC's", npc.name, npc.slot));
        }
        if npc.levels.len() != 3 {
            return Err(format!("{}: {} levels, not 3", npc.name, npc.levels.len()));
        }
        if npc.cutin_bg.is_some_and(|bg| !(1..=10).contains(&bg)) {
            return Err(format!("{}: cut-in background {:?} (1-10)", npc.name, npc.cutin_bg));
        }
    }
    Ok(())
}

impl AddedNpc {
    /// Its three NPC ids, one per level.
    pub fn ids(&self) -> [u32; 3] {
        let first = FIRST_NPC_ID + 3 * self.slot;
        [first, first + 1, first + 2]
    }

    /// Its UI texts: name, help and each level's deck title.
    pub fn texts(&self) -> Vec<(u32, String)> {
        let mut out = vec![(NPC_NAME_TEXT + 2 * self.slot, self.name.clone()), (NPC_NAME_TEXT + 2 * self.slot + 1, self.help.clone())];
        out.extend(self.ids().iter().zip(&self.levels).map(|(id, level)| (deck_title_text(*id), level.title.clone())));
        out.extend(self.lines.iter().filter_map(|(n, text)| Some((NPC_LINES_TEXT + 300 * self.slot + n.parse::<u32>().ok().filter(|&n| n < 300)?, text.clone()))));
        out
    }
}

#[derive(Deserialize)]
struct File {
    format: String,
    version: u32,
    #[serde(flatten)]
    added: Added,
}

impl Added {
    /// Reads `engine/added-cards.json`'s text: its format, and rows that follow the game's without a gap.
    pub fn parse(text: &str) -> Result<Added, String> {
        let file: File = serde_json::from_str(text).map_err(|e| format!("added cards: {e}"))?;
        if file.format != FORMAT || file.version != 1 {
            return Err(format!("added cards: not a {FORMAT} 1 file ({} {})", file.format, file.version));
        }
        let added = file.added;
        for (i, card) in added.cards.iter().enumerate() {
            if usize::from(card.row) != usize::from(added.first_row) + i {
                return Err(format!("added cards: {} is row {}, not {}", card.name, card.row, usize::from(added.first_row) + i));
            }
            if card.a & 0x3FFF != u32::from(card.cid) || card.cid == 0 {
                return Err(format!("added cards: {}'s row doesn't hold its Konami id {}", card.name, card.cid));
            }
        }
        check_npcs(&added.npcs).map_err(|e| format!("added cards: custom NPC {e}"))?;
        check_game_npcs(&added.game_npcs).map_err(|e| format!("added cards: game NPC {e}"))?;
        check_avatar_items(&added.avatar_items).map_err(|e| format!("added cards: {e}"))?;
        check_character_sets(&added).map_err(|e| format!("added cards: {e}"))?;
        Ok(added)
    }

    /// The added cards of an engine directory (`added-cards.json` in it): none when the file isn't there.
    pub fn load(engine_dir: &std::path::Path) -> Result<Added, String> {
        match std::fs::read_to_string(engine_dir.join("added-cards.json")) {
            Ok(text) => Added::parse(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Added::default()),
            Err(e) => Err(format!("added cards: {e}")),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    /// A short name for this list (FNV-1a of its JSON), for a launcher's folder of extended files.
    pub fn hash(&self) -> String {
        // With the files' format: a launcher writes new kinds of files (the Anime Collection pack) into a new folder.
        // And with our own parts' files when a figure or an item uses one: a changed part is a new folder too.
        let json = serde_json::to_string(self).unwrap_or_default();
        let parts = json.contains(crate::figure::OWN).then(crate::figure::own_parts_fingerprint);
        hash_of(&json, parts)
    }
}

/// [`Added::hash`] of a list's JSON and, when it uses our own parts, their fingerprint.
fn hash_of(json: &str, own_parts: Option<u64>) -> String {
    let parts = own_parts.map(|p| format!("{p:016x} ")).unwrap_or_default();
    // Our screens' scripts too (#97): a changed script is a new folder, so the launcher remakes the screens.
    let screens = TAG_TEAM_SCRIPT.iter().chain(KAIBA_TAG_SCRIPT).chain(DUEL_MENU_SCRIPT).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3));
    let text = format!("{FILES_FORMAT}{parts}{screens:016x} {json}");
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    format!("{hash:016x}")
}

impl Added {
    /// The file the server serves the launcher with `switches`: the cards out of play banned, the banlists' lists as they
    /// are then, and each official deck's recipe as it plays then (its stand-ins in; a retired one as it is, unheld).
    pub fn render_for(&self, switches: &Switches) -> String {
        // A launcher before the groups reads only the two flags: they say what is exactly true of both groups of a kind.
        let mut served = Added { off_groups: switches.off(), limits: Default::default(), native_limits: Default::default(), native_stand_ins: Default::default(),
            anime_only_banned: !switches.any_episodes(), more_banned: switches.no_boosters(), ..self.clone() };
        for b in served.banlists.iter_mut() {
            match b.without_more.take() {
                Some(lists) if switches.no_boosters() => b.lists = lists,
                _ => {}
            }
        }
        for d in served.official_decks.iter_mut() {
            if let Resolved::Deck(main, extra) = self.resolve(&d.main, &d.extra, switches) {
                (d.main, d.extra) = (main, extra);
            }
        }
        for card in served.cards.iter_mut() {
            card.stand_ins.clear();
        }
        served.render()
    }

    /// The Konami ids of the cards the server bans now: those out of play ([`AddedCard::in_play`] with the groups off),
    /// and, from a server before the groups, the anime-only ones while anime cards were off and the More ones while More
    /// Cards were.
    fn banned_cids(&self) -> Vec<u16> {
        let off = |g: &Group| self.off_groups.contains(g);
        let banned = |c: &&AddedCard| !c.token && ((self.anime_only_banned && c.anime_only) || (self.more_banned && c.out_without_more())
            || off(&c.group()) || c.needs.iter().any(off));
        self.cards.iter().filter(banned).map(|c| c.cid).collect()
    }

    /// The added card of `row`, if it is one.
    pub fn card(&self, row: u16) -> Option<&AddedCard> {
        self.cards.get(usize::from(row.checked_sub(self.first_row)?)).filter(|c| c.row == row)
    }

    /// A deck (CARD_Prop rows) as it plays with `switches`: as it is, its cards out of play replaced by their stand-ins
    /// (best first, one the deck already holds preferred), or retired. Every copy keeps within Revival Season
    /// ([`limits`](Self::limits); [`native_limits`](Self::native_limits) with both Boosters groups off, as
    /// [`AddedBanlist::without_more`]): the deck's own copies past it are replaced too (an Extra Deck copy with no stand-in
    /// is left out). They don't count towards retiring: the deck keeps the card.
    pub fn resolve(&self, main: &[u16], extra: &[u16], switches: &Switches) -> Resolved {
        let out = |row: &u16| self.card(*row).is_some_and(|c| !c.in_play(switches));
        let limits = if switches.no_boosters() { &self.native_limits } else { &self.limits };
        let limit = |row: u16| limits.get(&row.to_string()).copied().unwrap_or(3);
        let leaving = main.iter().chain(extra).filter(|r| out(r)).count();
        if leaving > 0 && leaving as f64 >= RETIRE_SHARE * (main.len() + extra.len()) as f64 {
            return Resolved::Retired;
        }
        // The copies that stay, counted before any stand-in is picked: a stand-in never takes a kept card's place.
        let mut count: std::collections::HashMap<u16, u32> = std::collections::HashMap::new();
        let mut stays = |row: &u16| {
            let n = count.entry(*row).or_default();
            let stays = !out(row) && limits.get(&row.to_string()).is_none_or(|l| *n < *l);
            *n += u32::from(stays);
            stays
        };
        let kept: [Vec<bool>; 2] = [main, extra].map(|part| part.iter().map(&mut stays).collect());
        if kept.iter().flatten().all(|k| *k) {
            return Resolved::AsIs;
        }
        count.retain(|_, n| *n > 0);
        let mut lists = [vec![], vec![]];
        for (i, part) in [main, extra].into_iter().enumerate() {
            for (row, kept) in part.iter().zip(&kept[i]) {
                if *kept {
                    lists[i].push(*row);
                    continue;
                }
                // A stand-in is the game's own card, or an added one in play now.
                let usable = |s: &&u16| self.card(**s).is_none_or(|c| c.in_play(switches)) && count.get(s).copied().unwrap_or(0) < limit(**s);
                let all = self.card(*row).map(|c| &c.stand_ins).or_else(|| self.native_stand_ins.get(&row.to_string()));
                let fits: Vec<u16> = all.map(|s| s.iter().filter(usable).copied().collect()).unwrap_or_default();
                match fits.iter().find(|s| count.contains_key(s)).or(fits.first()) {
                    Some(&pick) => {
                        *count.entry(pick).or_default() += 1;
                        lists[i].push(pick);
                    }
                    None if i == 1 && !out(row) => {}
                    None => return Resolved::Retired,
                }
            }
        }
        let [main, extra] = lists;
        Resolved::Deck(main, extra)
    }

    /// The official decks a player holds with `switches`, as they play then: an anime list in place of its deck while
    /// NPCs play their anime decks ([`Switches::anime_decks`]) and it plays, else the deck; the cards out of play replaced
    /// by their stand-ins, a retired deck left out.
    pub fn official_decks_for(&self, switches: &Switches) -> Vec<OfficialDeck> {
        let now = |d: &OfficialDeck| match self.resolve(&d.main, &d.extra, switches) {
            Resolved::AsIs => Some(d.clone()),
            Resolved::Retired => None,
            Resolved::Deck(main, extra) => Some(OfficialDeck { main, extra, ..d.clone() }),
        };
        let anime: Vec<OfficialDeck> = if switches.anime_decks() { self.official_decks.iter().filter(|d| d.anime_of.is_some()).filter_map(now).collect() } else { vec![] };
        let mut out: Vec<OfficialDeck> = self.official_decks.iter().filter(|d| d.anime_of.is_none() && !anime.iter().any(|a| a.anime_of == Some(d.slot)))
            .filter_map(now).collect();
        out.extend(anime);
        out.sort_by_key(|d| d.slot);
        out
    }

    /// The file the server serves the launcher (and the launcher reads back).
    pub fn render(&self) -> String {
        let mut value = serde_json::to_value(self).unwrap_or_default();
        if let Some(map) = value.as_object_mut() {
            map.insert("format".into(), FORMAT.into());
            map.insert("version".into(), 1.into());
        }
        value.to_string()
    }
}

impl CardDb {
    /// Whether `row` is an added card's (after the game's own table).
    pub fn added_row(&self, row: u16) -> bool {
        self.first_added.is_some_and(|first| row >= first)
    }

    /// Adds `added`'s rows after the game's own: `first_row` must be the row after the table's last.
    pub fn add(&mut self, added: &Added) -> Result<(), String> {
        if added.is_empty() {
            return Ok(());
        }
        let next = self.cards.iter().map(|c| c.row).max().map_or(0, |r| r + 1);
        if added.first_row != next {
            return Err(format!("added cards start at row {}, but the game's table ends at row {}", added.first_row, next));
        }
        self.first_added = Some(added.first_row);
        for card in &added.cards {
            if self.by_cid.contains_key(&card.cid) {
                return Err(format!("added cards: Konami id {} ({}) is a card of the game", card.cid, card.name));
            }
            let c = card.card();
            self.by_cid.insert(c.cid, self.cards.len());
            self.by_row.insert(c.row, self.cards.len());
            self.cards.push(c);
        }
        Ok(())
    }
}

fn u16s(bytes: &[u8]) -> Vec<u16> {
    bytes.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect()
}

fn u32s(bytes: &[u8]) -> Vec<u32> {
    bytes.as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect()
}

fn bytes16(values: &[u16]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn bytes32(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn utf16z(text: &str) -> Vec<u8> {
    text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

/// The name at a byte offset of a `CARD_Name` file, lower-cased, for `Sort2`'s alphabetical place.
fn name_at(names: &[u8], offset: u32) -> String {
    crate::utf16z(names.get(offset as usize..).unwrap_or_default()).to_lowercase()
}

/// The game's card files with `added`'s rows, from `read` (a file of the game's archives by its name, as
/// `data/bin#/CARD_Prop.bin`): every file that changes, by that name. Empty when nothing is added.
pub fn extend_files(read: impl Fn(&str) -> Option<Vec<u8>> + Sync, added: &Added) -> Result<Vec<(String, Vec<u8>)>, String> {
    extend_files_with(read, added, &Build::default())
}

/// How far [`extend_files_with`] (and the launcher writing its files) is: what a launcher's progress line says.
#[derive(Debug, Default)]
pub struct Progress {
    /// The custom NPCs whose files are made, of `characters_total` (drawing their figures is most of the time).
    pub characters: std::sync::atomic::AtomicUsize,
    pub characters_total: std::sync::atomic::AtomicUsize,
    /// The files written, of `files_total` (the launcher counts these).
    pub files: std::sync::atomic::AtomicUsize,
    pub files_total: std::sync::atomic::AtomicUsize,
}

/// How [`extend_files_with`] builds: where it keeps the NPCs' drawn files between builds, and where it says how far it is.
#[derive(Debug, Default, Clone)]
pub struct Build {
    /// A folder keeping each custom NPC's files made from a figure (`<key>.bin`), by everything they are made from: a new
    /// list of added cards (an update) redraws only the NPCs that changed. Entries a build didn't use are removed.
    pub npc_cache: Option<std::path::PathBuf>,
    pub progress: Option<std::sync::Arc<Progress>>,
}

/// [`extend_files`], built as `build` says.
pub fn extend_files_with(read: impl Fn(&str) -> Option<Vec<u8>> + Sync, added: &Added, build: &Build) -> Result<Vec<(String, Vec<u8>)>, String> {
    if added.is_empty() {
        return Ok(vec![]);
    }
    let path = |name: &str| format!("data/bin#/{name}.bin");
    let need = |name: &str| read(&path(name)).ok_or_else(|| format!("the game has no {}", path(name)));
    let mut out = Vec::new();
    let rows = usize::from(added.first_row);

    let mut prop = need("CARD_Prop")?;
    if prop.len() != rows * 8 {
        return Err(format!("CARD_Prop has {} rows, the added cards start at {rows}", prop.len() / 8));
    }
    let row_words: Vec<(u32, u32)> = prop.as_chunks::<8>().0.iter().map(|r| (u32::from_le_bytes(r[..4].try_into().unwrap()), u32::from_le_bytes(r[4..].try_into().unwrap()))).collect();
    for card in &added.cards {
        prop.extend(bytes32(&[card.a, card.b]));
    }
    out.push((path("CARD_Prop"), prop));

    if let Some(mut genre) = read(&path("CARD_Genre")) {
        genre.resize(rows * 8, 0);
        for card in &added.cards {
            genre.extend(card.genre.to_le_bytes());
        }
        out.push((path("CARD_Genre"), genre));
    }

    // CARD_IntID[i] is the row of Konami id `base + i`: 0x536FF0 takes `base` as the rows' lowest id less the table's
    // leading empty entries. A card below the game's lowest id (3900) moves it down: the table gains entries in front,
    // the lowest card's first, and the same computation in the game finds the new base.
    let lowest = row_words.iter().map(|(a, _)| (a & 0x3FFF) as u16).filter(|&c| c != 0).min().ok_or("CARD_Prop has no card")?;
    let mut intid = u16s(&need("CARD_IntID")?);
    let lead = intid.iter().take_while(|&&r| r == 0).count() as u16;
    let game_base = lowest.checked_sub(lead).ok_or("CARD_IntID has more empty entries in front than its lowest id")?;
    let base = added.cards.iter().map(|c| c.cid).fold(game_base, u16::min);
    intid.splice(0..0, std::iter::repeat_n(0, usize::from(game_base - base)));
    for card in &added.cards {
        let at = usize::from(card.cid - base);
        if intid.len() <= at {
            intid.resize(at + 1, 0);
        }
        intid[at] = card.row;
    }
    out.push((path("CARD_IntID"), bytes16(&intid)));

    for lang in LANGUAGES.iter().copied().chain(["R"]) {
        let (Some(index), Some(mut names)) = (read(&path(&format!("CARD_Indx_{lang}"))), read(&path(&format!("CARD_Name_{lang}")))) else { continue };
        let mut index = u32s(&index);
        if index.len() != (rows + 1) * 2 {
            return Err(format!("CARD_Indx_{lang} has {} entries for {rows} rows", index.len() / 2));
        }
        let mut descs = if lang == "R" { None } else { read(&path(&format!("CARD_Desc_{lang}"))) };
        index.truncate(rows * 2);
        let desc_end = |descs: &Option<Vec<u8>>, index: &[u32]| descs.as_ref().map_or(index.last().copied().unwrap_or(0), |d| d.len() as u32);
        for card in &added.cards {
            index.push(names.len() as u32);
            index.push(desc_end(&descs, &index));
            names.extend(utf16z(&card.name));
            if let Some(d) = &mut descs {
                d.extend(utf16z(&card.desc));
            }
        }
        index.push(names.len() as u32);
        index.push(desc_end(&descs, &index));
        let names_of = names.clone();
        out.push((path(&format!("CARD_Indx_{lang}")), bytes32(&index)));
        out.push((path(&format!("CARD_Name_{lang}")), names));
        if let Some(d) = descs {
            out.push((path(&format!("CARD_Desc_{lang}")), d));
        }
        if lang == "R" {
            continue;
        }
        if let Some(sort) = read(&path(&format!("CARD_Sort_{lang}"))) {
            let mut sort = u16s(&sort);
            sort.extend(added.cards.iter().map(|c| c.row));
            out.push((path(&format!("CARD_Sort_{lang}")), bytes16(&sort)));
        }
        if let Some(sort) = read(&path(&format!("CARD_Sort2_{lang}"))) {
            let mut sort = u16s(&sort);
            let name_of_row = |row: u16| index.get(usize::from(row) * 2).map(|&o| name_at(&names_of, o)).unwrap_or_default();
            // Each listed card's name decoded once, beside it (decoding them again for each added card was 60 million
            // decodes, most of the 15 s these files took to make).
            let mut names: Vec<Option<String>> = sort.iter().map(|&r| (r != 0).then(|| name_of_row(r))).collect();
            for card in &added.cards {
                let name = card.name.to_lowercase();
                let at = names.iter().position(|n| n.as_ref().is_some_and(|n| *n > name)).unwrap_or(sort.len());
                sort.insert(at, card.row);
                names.insert(at, Some(name_of_row(card.row)));
            }
            out.push((path(&format!("CARD_Sort2_{lang}")), bytes16(&sort)));
        }
    }
    out.extend(banlists(&read, added)?);
    out.extend(custom_banlists(&read, added)?);
    out.extend(pack_files(&read, added)?);
    out.extend(text_files(&read, added)?);
    out.extend(npc_files_with(&read, added, build)?);
    out.extend(avatar_files(&read, added)?);
    out.extend(catalogue_file(&read, added)?);
    out.extend(official_deck_files(&read, added)?);
    out.extend(screen_files(&read)?);
    out.extend(placeholder_portraits(&read));
    let mirrored = mirrored_faces(&read, &out);
    out.extend(mirrored);
    Ok(out)
}

/// A PNG mirrored left to right (alpha and size kept).
pub fn mirror_png(png: &[u8]) -> Result<Vec<u8>, String> {
    let mut decoder = png::Decoder::new(png);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| format!("face: {e}"))?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("face: {e}"))?;
    let channels = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        other => return Err(format!("face: {other:?} is not RGB or RGBA")),
    };
    let row = info.width as usize * channels;
    for line in buf[..info.buffer_size()].chunks_exact_mut(row) {
        let (mut a, mut b) = (0usize, info.width as usize - 1);
        while a < b {
            for k in 0..channels {
                line.swap(a * channels + k, b * channels + k);
            }
            a += 1;
            b -= 1;
        }
    }
    let mut out = vec![];
    let mut encoder = png::Encoder::new(&mut out, info.width, info.height);
    encoder.set_color(info.color_type);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().map_err(|e| e.to_string())?.write_image_data(&buf[..info.buffer_size()]).map_err(|e| e.to_string())?;
    Ok(out)
}

/// The duel faces mirrored (#97, `data/face/np<slot>f<n>r.png`): a computer partner on your side looks right, at the
/// opponents, as yours does (the connection DLL's tag-duel.h). Every NPC's: the game's 25 and the added ones written in
/// `files`.
pub fn mirrored_faces(read: &impl Fn(&str) -> Option<Vec<u8>>, files: &[(String, Vec<u8>)]) -> Vec<(String, Vec<u8>)> {
    let is_face = |name: &str| {
        name.strip_prefix("data/face/np").and_then(|l| l.strip_suffix(".png"))
            .is_some_and(|l| l.len() == 5 && l.as_bytes()[3] == b'f' && l.bytes().enumerate().all(|(i, c)| i == 3 || c.is_ascii_digit()))
    };
    let mut faces: Vec<(String, Vec<u8>)> = files.iter().filter(|(n, _)| is_face(n)).cloned().collect();
    for slot in 0..GAME_NPCS {
        for k in 0..5 {
            let name = format!("data/face/np{slot:03}f{k}.png");
            if !faces.iter().any(|(n, _)| *n == name) && let Some(png) = read(&name) {
                faces.push((name, png));
            }
        }
    }
    faces.into_iter().filter_map(|(name, png)| {
        let mirrored = mirror_png(&png).ok()?;
        Some((format!("{}r.png", name.strip_suffix(".png")?), mirrored))
    }).collect()
}

/// The game's own NPC slots (0-24): their Kaiba Corporation portraits.
const GAME_NPCS: u32 = 25;

/// The game's "coming soon" portrait: the one picture several of its NPC slots share (`data/npc/npcsel003.png`, Mai
/// Valentine's, is it), found as the bytes three or more slots have.
fn placeholder_portrait(read: &impl Fn(&str) -> Option<Vec<u8>>) -> Option<Vec<u8>> {
    let mut seen: Vec<(Vec<u8>, u32)> = vec![];
    for slot in 0..GAME_NPCS {
        let Some(png) = read(&format!("data/npc/npcsel{slot:03}.png")) else { continue };
        match seen.iter_mut().find(|(p, _)| *p == png) {
            Some((_, n)) => *n += 1,
            None => seen.push((png, 1)),
        }
    }
    seen.into_iter().filter(|(_, n)| *n >= 3).max_by_key(|(_, n)| *n).map(|(p, _)| p)
}

/// The doll's portrait (#97) for each game NPC whose portrait is the "coming soon" placeholder: Kaiba Corporation's
/// list, the Tag Duel Hall's seats and a tag duel's opponents show a figure instead of the notice.
pub fn placeholder_portraits(read: &impl Fn(&str) -> Option<Vec<u8>>) -> Vec<(String, Vec<u8>)> {
    let Some(placeholder) = placeholder_portrait(read) else { return vec![] };
    let doll = crate::doll::portrait_png();
    (0..GAME_NPCS).map(|slot| format!("data/npc/npcsel{slot:03}.png"))
        .filter(|path| read(path).is_some_and(|png| png == placeholder))
        .map(|path| (path, doll.clone())).collect()
}

/// The Tag Duel Hall's team screen's script (#97): our compiled ActionScript only (tools/mod/make-flash.py).
pub const TAG_TEAM_SCRIPT: &[u8] = include_bytes!("../../../tools/mod/flash/tag-team.swf");

/// The game's own windows and buttons in pieces (tools/mod/flash_kit.py): names of the game's bitmaps only, no picture.
pub const KIT: &[u8] = include_bytes!("../../../tools/mod/flash/kit.swf");

/// Kaiba Corporation's start of the Hall's tag duel (#97): our script only, added after the game's own.
pub const KAIBA_TAG_SCRIPT: &[u8] = include_bytes!("../../../tools/mod/flash/kaiba-tag.swf");

/// The Duel Menu's Tag Duel button (#97): our script only, added after the game's own.
pub const DUEL_MENU_SCRIPT: &[u8] = include_bytes!("../../../tools/mod/flash/duel-menu.swf");

/// Revival's screens made from the game's own movies (crate::swf), served by the connection DLL: the Tag Duel Hall's
/// team screen (`data/gfx/yo3_tag_team.swf`: Kaiba Corporation's movie with our script as its timeline) and Kaiba
/// Corporation itself with the hall's start added (`data/gfx/yo3_kaiba_main.swf`, served for the game's
/// `kaiba_main.swf`), and Edit Deck's Save dialog taking deck names of [`DECK_NAME_MAX`] characters
/// (`data/gfx/yo3_deck_edit_regist.swf`, served for the game's `deck_edit_regist.swf`), and the Duel Menu with Tag Duel
/// (`data/gfx/yo3_duel_kind_menu.swf`, served for `duel_kind_menu.swf`). Each needs the game's movie.
pub fn screen_files(read: &impl Fn(&str) -> Option<Vec<u8>>) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut out = vec![];
    if let Some(kaiba) = read("data/gfx/kaiba_main.swf") {
        let team = crate::swf::with_timeline(&kaiba, TAG_TEAM_SCRIPT).and_then(|team| crate::swf::with_library(&team, KIT)).map_err(|e| format!("the Tag Duel Hall's screen: {e}"))?;
        let start = crate::swf::with_script(&kaiba, KAIBA_TAG_SCRIPT).map_err(|e| format!("Kaiba Corporation's tag start: {e}"))?;
        // The map's dialogs (tag-hall) load the kit itself: a movie of the DLL's can't import the game's libraries.
        out.push(("data/gfx/yo3_kit.swf".to_string(), KIT.to_vec()));
        out.extend([("data/gfx/yo3_tag_team.swf".to_string(), team), ("data/gfx/yo3_kaiba_main.swf".to_string(), start)]);
        out.extend(TAG_TEAM_PICTURES.iter().chain(&MAP_PICTURES).map(|(name, png)| (format!("data/gfx/yo3_{name}.png"), png.to_vec())));
    }
    if let Some(menu) = read("data/gfx/duel_kind_menu.swf") {
        let tag = crate::swf::with_script(&menu, DUEL_MENU_SCRIPT).map_err(|e| format!("the Duel Menu's Tag Duel: {e}"))?;
        out.push(("data/gfx/yo3_duel_kind_menu.swf".to_string(), tag));
    }
    if let Some(regist) = read("data/gfx/deck_edit_regist.swf") {
        let longer = crate::swf::with_text_limit(&regist, "_root.deck_name_s", DECK_NAME_MAX).map_err(|e| format!("Edit Deck's Save dialog: {e}"))?;
        out.push(("data/gfx/yo3_deck_edit_regist.swf".to_string(), longer));
    }
    Ok(out)
}

/// The characters a deck's name takes in Edit Deck's Save dialog: the game's 15 cut names such as "Blue-Eyes Chaos MAX
/// Dragon Deck" (the official decks' reach 28). The server keeps 64 bytes (`front::MAX_DECK_NAME`).
pub const DECK_NAME_MAX: u16 = 32;

/// The team screen's pictures (#97, the owner's design: tools/mod/art/tag-duel/, the project's own art), loaded by the
/// screen beside it as `yo3_NAME.png` (the DLL serves `data/gfx/yo3_*.png` from the launcher's folder).
pub const TAG_TEAM_PICTURES: [(&str, &[u8]); 27] = [
    ("order-1st-neutral", include_bytes!("../../../tools/mod/art/tag-duel/order-1st-neutral.png")),
    ("order-2nd-neutral", include_bytes!("../../../tools/mod/art/tag-duel/order-2nd-neutral.png")),
    ("you-tag", include_bytes!("../../../tools/mod/art/tag-duel/you-tag.png")),
    ("you-silhouette", include_bytes!("../../../tools/mod/art/tag-duel/you-silhouette.png")),
    ("vs", include_bytes!("../../../tools/mod/art/tag-duel/vs.png")),
    // The duel's portraits of partners who are people (the connection DLL, tag-duel.h).
    ("person-yours", include_bytes!("../../../tools/mod/art/tag-duel/person-yours.png")),
    ("person-opponent", include_bytes!("../../../tools/mod/art/tag-duel/person-opponent.png")),
    ("plate-blue", include_bytes!("../../../tools/mod/art/tag-duel/plate-blue.png")),
    ("plate-red", include_bytes!("../../../tools/mod/art/tag-duel/plate-red.png")),
    ("plate-blank-blue", include_bytes!("../../../tools/mod/art/tag-duel/plate-blank-blue.png")),
    ("plate-blank-red", include_bytes!("../../../tools/mod/art/tag-duel/plate-blank-red.png")),
    ("plate-blank-normal", include_bytes!("../../../tools/mod/art/tag-duel/plate-blank-normal.png")),
    ("plate-blank-hover", include_bytes!("../../../tools/mod/art/tag-duel/plate-blank-hover.png")),
    ("plate-blank-pressed", include_bytes!("../../../tools/mod/art/tag-duel/plate-blank-pressed.png")),
    ("plate-blank-disabled", include_bytes!("../../../tools/mod/art/tag-duel/plate-blank-disabled.png")),
    ("plate-start-normal", include_bytes!("../../../tools/mod/art/tag-duel/plate-start-normal.png")),
    ("plate-start-hover", include_bytes!("../../../tools/mod/art/tag-duel/plate-start-hover.png")),
    ("plate-start-pressed", include_bytes!("../../../tools/mod/art/tag-duel/plate-start-pressed.png")),
    ("plate-start-disabled", include_bytes!("../../../tools/mod/art/tag-duel/plate-start-disabled.png")),
    ("plate-ready-normal", include_bytes!("../../../tools/mod/art/tag-duel/plate-ready-normal.png")),
    ("plate-ready-hover", include_bytes!("../../../tools/mod/art/tag-duel/plate-ready-hover.png")),
    ("plate-ready-pressed", include_bytes!("../../../tools/mod/art/tag-duel/plate-ready-pressed.png")),
    ("plate-ready-disabled", include_bytes!("../../../tools/mod/art/tag-duel/plate-ready-disabled.png")),
    ("plate-cancel-normal", include_bytes!("../../../tools/mod/art/tag-duel/plate-cancel-normal.png")),
    ("plate-cancel-hover", include_bytes!("../../../tools/mod/art/tag-duel/plate-cancel-hover.png")),
    ("plate-cancel-pressed", include_bytes!("../../../tools/mod/art/tag-duel/plate-cancel-pressed.png")),
    ("plate-cancel-disabled", include_bytes!("../../../tools/mod/art/tag-duel/plate-cancel-disabled.png")),
];

/// The map's pictures (tools/mod/art/coming-soon/, the owner's art): the Arcade's and Team Meeting Place's "coming soon"
/// note (the Tag Duel Hall's movie, tools/mod/flash/tag-hall) shows the "ARTWORK NOT FOUND" card at half its size.
pub const MAP_PICTURES: [(&str, &[u8]); 1] = [
    ("budget-went-to-blue-eyes", include_bytes!("../../../tools/mod/art/coming-soon/budget-went-to-blue-eyes.png")),
];

/// What [`extend_files`] writes, as part of [`Added::hash`]: 2 added the Anime Collection pack's file and texts, 3 the
/// avatar items and an avatar figure's rendered portrait and faces, 4 the items' models naming their new texture, 5 the
/// Tag Duel Hall's team screen (#97), 6 the doll's portrait for the game's "coming soon" NPC portraits, 7 the mirrored
/// duel faces, 8 the Activation Message descriptions' paragraph about the chain stop's three clicks, 9 the team screen's
/// pictures, 10 the map's "coming soon" picture, 11 the official decks' recipes, catalogue rows and texts, 12 the packs of
/// printed cards ([`PRINTED_PACKS`]) with their texts, 13 the Special Packs ([`SPECIAL_PACKS`]) with theirs, 14
/// the Duel Menu with Tag Duel and the tag duel lobby's pictures, 15 the kit of the game's own parts ([`KIT`]),
/// 16 the Special Packs' bonus in their descriptions, 17 every NPC deck's title as a text of its own ([`deck_title_text`]).
const FILES_FORMAT: &str = "files 17 ";

/// The Anime Collection pack (pack id [`ANIME_PACK`]): Blister's sells it while the server has anime cards on.
pub const ANIME_PACK: u32 = 300;
/// Its name and description in the UI text table: 23120-23199 is free in every language (the packs' texts are 23000-23119).
pub const ANIME_PACK_NAME: u32 = 23120;
pub const ANIME_PACK_DESC: u32 = 23121;
/// Its picture (`data/img/pack/`, 145x290; the launcher ships it).
pub const ANIME_PACK_IMAGE: &str = "YO3_ANIME_1.png";
const ANIME_PACK_TEXTS: [(u32, &str); 2] = [(ANIME_PACK_NAME, "Anime Collection"),
    (ANIME_PACK_DESC, "Cards from the anime that were never printed. On sale while the server plays the anime cards.")];

/// A card's rarity (`b` bits 24-26: 0 Common, 4 Rare, 3 Super Rare, 2 Ultra Rare) as its tier: 0 to 3.
fn tier_of(card: &AddedCard) -> usize {
    match (card.b >> 24) & 7 { 4 => 1, 3 => 2, 2 | 1 | 5 => 3, _ => 0 }
}

/// The anime-only cards (no Tokens) by rarity tier, Common first, each tier in row order; empty tiers left out.
pub fn anime_pack_tiers(added: &Added) -> Vec<Vec<u16>> {
    let mut tiers = vec![vec![]; 4];
    for card in added.cards.iter().filter(|c| c.anime_only && !c.token && !c.boss) {
        tiers[tier_of(card)].push(card.row);
    }
    tiers.into_iter().filter(|t: &Vec<u16>| !t.is_empty()).collect()
}

/// A pack of printed cards the game never had: the batches named by `notes` (the start of their lines' note in
/// engine/added), sold in Blister's shop like the game's booster packs, at their price, whatever the anime
/// setting. Its two texts in [`PRINTED_PACK_TEXTS`].
pub struct PrintedPack {
    pub id: u32,
    pub name_text: u32,
    pub desc_text: u32,
    pub name: &'static str,
    pub description: &'static str,
    /// Its picture (`data/img/pack/`, 145x290): the launcher's; the Anime Collection's art stands in until the owner's.
    pub image: &'static str,
    pub released: &'static str,
    pub notes: &'static [&'static str],
}

/// The UI text ids printed packs' names and descriptions may take, all free in every language's table (the client finds
/// a text through a map, so any id works: docs/client-internals.md, "Our UI text ids"). 23122-23129 holds the first four
/// packs, between the Anime Collection's (23120-23121) and the banlists' names (23130-23199); 23208-23299 the next 46.
pub const PRINTED_PACK_TEXTS: [std::ops::Range<u32>; 2] = [23122..23130, 23208..23300];

/// The packs of printed cards, one per anime era.
pub const PRINTED_PACKS: [PrintedPack; 6] = [PrintedPack { id: 301, name_text: 23122, desc_text: 23123, name: "Fusion Dimension",
    description: "Cards printed after 5D's: Sora's Frightfurs, Yuri's Predaplants, Zuzu's Melodious and Celina's Lunalights, the Fusion decks of the ARC-V anime.",
    image: "YO3_FUSION_1.png", released: "2026-12-19 00:00:00", notes: &["Post-5D's batch 1:", "Post-5D's batch 2:", "Post-5D's batch 3:", "Post-5D's batch 12:"] },
    PrintedPack { id: 302, name_text: 23124, desc_text: 23125, name: "Synchro Dimension",
    description: "Cards printed after 5D's: Yugo's Speedroids, Rin's Windwitches, Gong's Superheavy Samurai, Shinji's Battlewasps and the Flower Cardians, the Synchro decks of the ARC-V anime.",
    image: "YO3_SYNCHRO_1.png", released: "2026-12-21 00:00:00", notes: &["Post-5D's batch 4:", "Post-5D's batch 5:", "Post-5D's batch 6:", "Post-5D's batch 11:"] },
    PrintedPack { id: 303, name_text: 23126, desc_text: 23127, name: "Ritual Dimension",
    description: "Cards printed after 5D's: Aura's Prediction Princesses, the Ritual deck of the ARC-V anime.",
    image: "YO3_RITUAL_1.png", released: "2026-12-21 00:00:00", notes: &["Post-5D's batch 7:"] },
    PrintedPack { id: 304, name_text: 23128, desc_text: 23129, name: "ZEXAL Duelists",
    description: "Cards printed after 5D's that the ZEXAL anime's duelists played: Kite's Photon and Galaxy, Trey's Chronomaly and Heraldic Beasts, Quattro's Gimmick Puppets, Alito's Battlin' Boxers, Nistro's Heroic Challengers, Yuma's Gagaga, and cards for any deck.",
    image: "YO3_ZEXAL_1.png", released: "2026-12-21 00:00:00", notes: &["Post-5D's batch 8:", "Post-5D's batch 13:", "Post-5D's batch 14:", "Post-5D's batch 15:",
        "Post-5D's batch 16:", "Post-5D's batch 17:", "Post-5D's batch 18:", "Post-5D's batch 19:", "Post-5D's batch 20:"] },
    PrintedPack { id: 305, name_text: 23208, desc_text: 23209, name: "ARC-V Duelists",
    description: "Cards printed after 5D's that the ARC-V anime's duelists played outside a deck of their own: the Yosenju, the Aquaactresses, the Goyo, the Star Fusions and cards for any deck.",
    image: "YO3_ARCV_1.png", released: "2026-12-21 00:00:00", notes: &["Post-5D's batch 9:"] },
    PrintedPack { id: 306, name_text: 23210, desc_text: 23211, name: "VRAINS Duelists",
    description: "Cards printed after 5D's that the VRAINS anime's duelists played outside a deck of their own: the Fairy Tails, the Captains, the network Dragons and cards for any deck.",
    image: "YO3_VRAINS_1.png", released: "2026-12-21 00:00:00", notes: &["Post-5D's batch 10:"] }];

/// A printed pack's cards (no Tokens, nothing anime-only) by rarity tier, Common first, each tier in row order; empty
/// tiers left out.
pub fn printed_pack_tiers(added: &Added, pack: &PrintedPack) -> Vec<Vec<u16>> {
    let mut tiers = vec![vec![]; 4];
    let ours = |c: &AddedCard| !c.anime_only && !c.token && !c.boss && pack.notes.iter().any(|n| c.note.starts_with(n));
    for card in added.cards.iter().filter(|c| ours(c)) {
        tiers[tier_of(card)].push(card.row);
    }
    tiers.into_iter().filter(|t: &Vec<u16>| !t.is_empty()).collect()
}

/// Every pack of added cards the server sells, with its cards: (id, picture, released, tiers). The Anime Collection
/// first, then [`PRINTED_PACKS`]; a pack with no cards is left out.
pub fn added_packs(added: &Added) -> Vec<(u32, &'static str, &'static str, Vec<Vec<u16>>)> {
    let anime = (ANIME_PACK, ANIME_PACK_IMAGE, "2026-11-26 00:00:00", anime_pack_tiers(added));
    std::iter::once(anime).chain(PRINTED_PACKS.iter().map(|p| (p.id, p.image, p.released, printed_pack_tiers(added, p))))
        .filter(|(.., tiers)| !tiers.is_empty()).collect()
}

/// Which cards a Special Pack can give, among the packs' and the printed added cards ([`special_pack_tiers`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecialPool {
    /// Every card, Commons left out: all five cards are Rare or better.
    Rares,
    /// The Dragons, of every era.
    Dragons,
    /// The printed cards of the later series ([`Group::FutureBoosters`]).
    Later,
}

/// A Special Pack of ours (Blister's Purchase Special Packs, #137): its cards follow a rule, so new batches join it by
/// themselves. Its pack file is only for the present window, which reads the name and description from it.
pub struct SpecialPack {
    pub id: u32,
    pub name_text: u32,
    pub desc_text: u32,
    pub name: &'static str,
    /// What is in it and its odds, which the shop shows ([`SPECIAL_ODDS`]).
    pub description: &'static str,
    /// One of the game's own pack pictures no pack uses (`data/img/pack/`).
    pub image: &'static str,
    pub pool: SpecialPool,
    /// Whether a booster pack of the player's choice comes with it (the game's own bonus chooser).
    pub bonus: bool,
}

/// The chances in percent of a Special Pack's rarer card: Rare, Super Rare, Ultra Rare, Secret Rare.
pub const SPECIAL_ODDS: [u32; 4] = [75, 18, 6, 1];

pub const SPECIAL_PACKS: [SpecialPack; 3] = [
    SpecialPack { id: 307, name_text: 23212, desc_text: 23213, name: "Random Rare Pack", image: "EX_03_001.png",
        description: "Five cards, all Rare or better, from every card in play. Each is a Rare 75% of the time, a Super Rare 18%, an Ultra Rare 6% and a Secret Rare 1%.",
        pool: SpecialPool::Rares, bonus: false },
    SpecialPack { id: 308, name_text: 23214, desc_text: 23215, name: "Dragon's Hoard", image: "PTM-1-A01.png",
        description: "Dragons of every era: four Commons and a rarer one, a Rare 75% of the time, a Super Rare 18%, an Ultra Rare 6% and a Secret Rare 1%. With it comes a booster pack you choose (not the Anime Collection).",
        pool: SpecialPool::Dragons, bonus: true },
    SpecialPack { id: 309, name_text: 23216, desc_text: 23217, name: "New Horizons", image: "PST-1-A10.png",
        description: "Printed cards from ZEXAL, ARC-V and VRAINS: four Commons and a rarer one, a Rare 75% of the time, a Super Rare 18%, an Ultra Rare 6% and a Secret Rare 1%. With it comes a booster pack you choose (not the Anime Collection).",
        pool: SpecialPool::Later, bonus: true },
];

/// The client's Dragon Type.
const DRAGON: u32 = 1;

/// A Special Pack's cards by rarity: always five tiers, Common to Secret Rare, some of them empty. `packed` are the rows
/// the game's booster packs give; the printed added cards (no Tokens, Boss Duel or anime-only cards, which only the Anime
/// Collection gives) join them, whether in play or not: the shop leaves out the others when it deals.
pub fn special_pack_tiers<'a>(cards: impl Iterator<Item = &'a crate::Card>, packed: &std::collections::HashSet<u16>, added: &Added, pool: SpecialPool) -> [Vec<u16>; 5] {
    let ours: HashMap<u16, &AddedCard> = added.cards.iter().map(|c| (c.row, c)).collect();
    let mut tiers: [Vec<u16>; 5] = Default::default();
    for card in cards {
        let own = ours.get(&card.row);
        let eligible = match own { Some(c) => !c.anime_only && !c.token && !c.boss, None => packed.contains(&card.row) };
        // The rarity bits (0x418890): 0 Common, 4 Rare, 3 Super, 2 Ultra, the others the top tiers and promotional cards.
        let tier = match (card.words[1] >> 24) & 7 { 0 => 0, 4 => 1, 3 => 2, 2 => 3, _ => 4 };
        let wanted = match pool {
            SpecialPool::Rares => tier > 0,
            SpecialPool::Dragons => card.race == DRAGON,
            SpecialPool::Later => own.is_some_and(|c| c.group() == Group::FutureBoosters),
        };
        if eligible && wanted { tiers[tier].push(card.row) }
    }
    tiers
}

/// A pack's file (`data/pack/<id>.y3a`): pack 1's record with its own id, texts, picture and cards.
fn pack_file(template: &[u8], id: u32, texts: (u32, u32), image: &str, tiers: &[Vec<u16>]) -> Result<(String, Vec<u8>), String> {
    let mut pack = yo3_proto::decode_file(template).map_err(|e| format!("data/pack/1.y3a: {e}"))?;
    let rows: Vec<u8> = tiers.iter().flatten().flat_map(|r| r.to_be_bytes()).collect();
    for (key, value) in [("pack_id", yo3_proto::Value::U32Alt(id)), ("name_id", yo3_proto::Value::text(&texts.0.to_string())),
        ("discription_id", yo3_proto::Value::text(&texts.1.to_string())), ("pack_image", yo3_proto::Value::text(image)),
        ("pack", yo3_proto::Value::Bin(rows)), ("pbin_no", yo3_proto::Value::U32Alt(0))] {
        match pack.fields.iter_mut().find(|(k, _)| k == key) {
            Some((_, v)) => *v = value,
            None => pack.fields.push((key.into(), value)),
        }
    }
    Ok((format!("data/pack/{id}.y3a"), yo3_proto::frame(&pack.encode())))
}

/// The packs' files (`data/pack/300.y3a` the Anime Collection when the server has anime-only cards, then each printed pack
/// with cards, and the Special Packs, whose file holds no card: only their present's name comes from it). Their names and
/// descriptions are in [`text_files`]; the pictures are the launcher's, the Special Packs' the game's.
pub fn pack_files(read: &impl Fn(&str) -> Option<Vec<u8>>, added: &Added) -> Result<Vec<(String, Vec<u8>)>, String> {
    let packs = added_packs(added);
    let Some(template) = read("data/pack/1.y3a") else {
        return if packs.is_empty() { Ok(vec![]) } else { Err("the game has no data/pack/1.y3a".into()) };
    };
    packs.iter().map(|(id, image, _, tiers)| {
        let texts = PRINTED_PACKS.iter().find(|p| p.id == *id).map_or((ANIME_PACK_NAME, ANIME_PACK_DESC), |p| (p.name_text, p.desc_text));
        pack_file(&template, *id, texts, image, tiers)
    }).chain(SPECIAL_PACKS.iter().map(|p| pack_file(&template, p.id, (p.name_text, p.desc_text), p.image, &[]))).collect()
}

/// DUEL OPTIONS' Activation Message descriptions (UI texts: Auto Cancel, Semi Auto Cancel, Manual), which gain a
/// paragraph on the chain stop (three quick clicks, `tools/mod/chain-stop.h`).
pub const ACTIVATION_MESSAGE_TEXTS: [u32; 3] = [13145, 13146, 13147];

/// The chain stop's paragraph in a language of [`LANGUAGES`], in the game's own words for its descriptions (the German
/// "du", the Japanese 場の確認).
pub fn chain_stop_help(lang: &str) -> &'static str {
    match lang {
        "F" => "Pour vous arrêter et regarder le terrain même quand aucune carte ne peut être activée, cliquez trois fois rapidement avec le clic gauche de la souris pendant le duel.",
        "G" => "Um anzuhalten und das Spielfeld anzusehen, auch wenn keine Karte aktiviert werden kann, klicke während des Duells dreimal schnell mit der linken Maustaste.",
        "I" => "Per fermarti e controllare il terreno anche quando nessuna carta può essere attivata, fai clic tre volte rapidamente con il Pulsante Sinistro del mouse durante il duello.",
        "J" => "発動できるカードがない時でも場の確認を行うには、デュエル中にマウスの左ボタンを素早く3回クリックしてください。",
        "K" => "발동할 수 있는 카드가 없을 때에도 필드를 확인하려면, 듀얼 중에 왼쪽 마우스 버튼을 빠르게 세 번 클릭하세요.",
        "S" => "Para detenerte y revisar el campo aunque no se pueda activar ninguna carta, haz clic tres veces rápidamente con el botón izquierdo del ratón durante el duelo.",
        _ => "To stop and check the field even when no card can be activated, click the Left Mouse button three times quickly while the duel plays.",
    }
}

/// Select Deck's "There are no valid Decks available." (UI text 0x295B: a duel's deck check, `0x4A1038`, and four other
/// screens' own checks), which gains how to learn why: the server's `deck` command (`!deck` in a chat room) lists what
/// keeps each deck out, wherever the dialog came from. The duel's check also sends the reasons by itself (#77).
pub const NO_VALID_DECKS_TEXT: u32 = 0x295B;

/// The line [`NO_VALID_DECKS_TEXT`] gains, in a language of [`LANGUAGES`].
pub fn no_valid_decks_help(lang: &str) -> &'static str {
    match lang {
        "F" => "Pour savoir pourquoi, tapez !deck dans la fenêtre de discussion.",
        "G" => "Gib !deck im Chatfenster ein, um zu sehen, warum.",
        "I" => "Per sapere perché, scrivi !deck nella finestra della chat.",
        "J" => "理由を確認するには、チャットウィンドウで !deck と入力してください。",
        "K" => "이유를 확인하려면 채팅 창에 !deck 을 입력하세요.",
        "S" => "Para saber por qué, escribe !deck en la ventana del chat.",
        _ => "To see why, type !deck in the chat window.",
    }
}

/// The UI text tables with the server's own texts (the Anime Collection's, the custom NPCs'), all seven languages, and
/// the Activation Message descriptions with the chain stop's paragraph ([`chain_stop_help`]).
pub fn text_files(read: &impl Fn(&str) -> Option<Vec<u8>>, added: &Added) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut texts: Vec<(u32, String)> = vec![];
    if !anime_pack_tiers(added).is_empty() {
        texts.extend(ANIME_PACK_TEXTS.iter().map(|(id, t)| (*id, t.to_string())));
    }
    for pack in PRINTED_PACKS.iter().filter(|p| !printed_pack_tiers(added, p).is_empty()) {
        texts.extend([(pack.name_text, pack.name.to_string()), (pack.desc_text, pack.description.to_string())]);
    }
    texts.extend(SPECIAL_PACKS.iter().flat_map(|p| [(p.name_text, p.name.to_string()), (p.desc_text, p.description.to_string())]));
    for npc in &added.npcs {
        texts.extend(npc.texts());
    }
    // The game's NPCs' deck titles: the deck of ours a level plays now, else the preset's own in each language (below).
    let ours: std::collections::HashMap<u32, &String> = added.game_npcs.iter()
        .flat_map(|n| n.ids().into_iter().zip(&n.levels)).filter_map(|(id, l)| Some((id, l.title.as_ref()?))).collect();
    texts.extend(added.banlists.iter().map(|b| (b.name_id, b.name.clone())));
    texts.extend(added.avatar_items.iter().map(|i| (i.text_id, i.name.clone())));
    texts.extend(added.official_decks.iter().flat_map(|d| [(d.name_text(), d.name.clone()), (d.description_text(), d.description.clone())]));
    let mut out = vec![];
    for lang in LANGUAGES {
        let name = format!("data/text/txttbl_{lang}.bin");
        let Some(table) = read(&name) else { continue };
        let game = crate::parse_texts(&table);
        let help = ACTIVATION_MESSAGE_TEXTS.iter().filter_map(|id| Some((*id, format!("{}\n\n{}", game.get(id)?, chain_stop_help(lang)))))
            .chain(game.get(&NO_VALID_DECKS_TEXT).map(|t| (NO_VALID_DECKS_TEXT, format!("{t}\n{}", no_valid_decks_help(lang)))));
        let titles = (FIRST_NPC_ID..FIRST_NPC_ID + 3 * CUSTOM_NPC_SLOTS.start()).filter_map(|id| {
            let title = ours.get(&id).copied().or_else(|| game.get(&(NPC_DECK_TITLE_TEXT + 2 * id)))?;
            Some((deck_title_text(id), title.clone()))
        });
        let all: Vec<(u32, String)> = texts.iter().cloned().chain(help).chain(titles).collect();
        if all.is_empty() {
            continue;
        }
        let all: Vec<(u32, &str)> = all.iter().map(|(id, t)| (*id, t.as_str())).collect();
        out.push((name.clone(), with_texts(&table, &all).map_err(|e| format!("{name}: {e}"))?));
    }
    Ok(out)
}

fn avatar_stem_ok(s: &str) -> bool {
    !s.is_empty() && s.len() <= 16 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// What a list of new avatar items needs to be: free catalogue ids, one style and one name text each, file stems the
/// DLL's manifest takes.
pub fn check_avatar_items(items: &[AddedAvatarItem]) -> Result<(), String> {
    for (i, item) in items.iter().enumerate() {
        let who = format!("avatar item {} ({})", item.id, item.name);
        if item.id >= AVATAR_IDS {
            return Err(format!("{who}: the client's tables stop below id {AVATAR_IDS}"));
        }
        let style_ok = match item.category {
            1 => match item.kind {
                1 => item.style == FREE_HAIR_STYLE || NEW_HAIR_MEN.contains(&item.style),
                2 => NEW_HAIR_WOMEN.contains(&item.style),
                _ => false,
            },
            2 => match item.kind {
                1 => NEW_ACC1_MEN.contains(&item.style),
                2 => NEW_ACC1_WOMEN.contains(&item.style),
                _ => false,
            },
            9 => match item.kind {
                1 => NEW_ACC2_MEN.contains(&item.style),
                2 => NEW_ACC2_WOMEN.contains(&item.style),
                _ => false,
            },
            4 => match item.kind {
                1 => NEW_EYES_MEN.contains(&item.style),
                2 => NEW_EYES_WOMEN.contains(&item.style),
                _ => false,
            },
            5 => match item.kind {
                1 => NEW_MOUTH_MEN.contains(&item.style),
                2 => NEW_MOUTH_WOMEN.contains(&item.style),
                _ => false,
            },
            7 => match item.kind {
                1 => NEW_BACK_MEN.contains(&item.style),
                2 => NEW_BACK_WOMEN.contains(&item.style),
                _ => false,
            },
            6 => match item.kind {
                1 => NEW_CLOTHES_MEN.contains(&item.style),
                2 => NEW_CLOTHES_WOMEN.contains(&item.style),
                _ => false,
            },
            8 => NEW_DISK_STYLES.contains(&item.style) && matches!(item.kind, 1 | 2),
            _ => false,
        };
        if !style_ok {
            return Err(format!("{who}: hair front (category 1: men's style 21 or 64-127, women's 128-191), back hair (7: men's 7-38, women's 39-71), eyes (4: men's 17-55, women's 56-95), mouth (5: men's 5-25, women's 26-47), facial accessories (2: men's 55-86, women's 87-118; 9: men's 119-150, women's 151-183), clothes (6: men's 109-172, women's 173-236) and duel disks (8: style 108-255) are supported"));
        }
        if !AVATAR_TEXTS.contains(&item.text_id) || item.sub > 1 || item.hue.abs() > 180 {
            return Err(format!("{who}: text {} outside {AVATAR_TEXTS:?}, sub {} or hue {} out of range", item.text_id, item.sub, item.hue));
        }
        for stem in [&item.model, &item.texture, &item.from_model, &item.from_texture] {
            // A source of ours (`own:NAME`, a part from Blender in `assets/parts`) is a stem behind the prefix.
            if !avatar_stem_ok(stem.strip_prefix(crate::figure::OWN).unwrap_or(stem)) {
                return Err(format!("{who}: {stem:?} is not a file stem (letters, digits, - and _, up to 16)"));
            }
        }
        if items[..i].iter().any(|o| o.id == item.id || o.text_id == item.text_id || (o.category == item.category && o.style == item.style)) {
            return Err(format!("{who}: id, text or style given twice"));
        }
    }
    Ok(())
}

/// What a list of character sets needs to be: unique names, items that exist (each a hair or clothes of the set's sex, or a disk)
/// and no item in two sets.
pub fn check_character_sets(added: &Added) -> Result<(), String> {
    for (i, set) in added.character_sets.iter().enumerate() {
        let who = format!("character set {}", set.name);
        if set.name.is_empty() || !set.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') || !matches!(set.kind, 1 | 2) {
            return Err(format!("{who}: a lowercase name and kind 1 or 2"));
        }
        if added.character_sets[..i].iter().any(|o| o.name == set.name || o.items.iter().any(|id| set.items.contains(id))) {
            return Err(format!("{who}: name or item given twice"));
        }
        for id in &set.items {
            let item = added.avatar_items.iter().find(|a| a.id == *id).ok_or_else(|| format!("{who}: no avatar item {id}"))?;
            if item.category != 8 && item.kind != set.kind {
                return Err(format!("{who}: item {id} is not for kind {}", set.kind));
            }
        }
        if set.skin.is_some_and(|s| s > 2) {
            return Err(format!("{who}: skin 0 to 2"));
        }
    }
    Ok(())
}

/// A figure's `set=NAME` entries (`avatar:set=dartz,scale=0.95`) written out as the parts the set stands for: its face (the set's, else
/// `mf001`/`ff000`), then its hair and clothes each as `MODEL+TEXTURE` and its disk as `disk=MODEL+TEXTURE` (the new item's own files, which [`avatar_files`]
/// makes), `skin=` and `eyes=` when the set has them. Other entries stay as they are, so a figure can add or override parts. A
/// figure with no `set=` is returned unchanged.
pub fn expand_sets(figure: &str, added: &Added) -> Result<String, String> {
    let Some(list) = figure.strip_prefix(crate::figure::PREFIX) else { return Ok(figure.to_string()) };
    let mut out: Vec<String> = vec![];
    for entry in list.split(',') {
        let Some(name) = entry.strip_prefix("set=") else { out.push(entry.to_string()); continue };
        let set = added.character_sets.iter().find(|s| s.name == name).ok_or_else(|| format!("no character set named {name:?}"))?;
        // The face: the set's own, else a new eyes or mouth item's face mesh (its skin 0 texture), else the game's default.
        let face_item = [4u32, 5].iter().find_map(|c| set.items.iter().filter_map(|id| added.avatar_items.iter().find(|a| a.id == *id)).find(|a| a.category == *c));
        out.push(match (&set.face, face_item) {
            (Some(face), _) => face.clone(),
            (None, Some(item)) => format!("{}+{}0", item.model, item.texture),
            (None, None) => if set.kind == 2 { "ff000" } else { "mf001" }.into(),
        });
        for id in &set.items {
            let item = added.avatar_items.iter().find(|a| a.id == *id).ok_or_else(|| format!("character set {name}: no avatar item {id}"))?;
            // A back hair item is a whole-hair mesh: a figure wears it as its hair when the set has no front hair of its own.
            let has_front = set.items.iter().any(|o| added.avatar_items.iter().any(|a| a.id == *o && a.category == 1));
            match item.category {
                // Hair and clothes, and the facial accessories (slot 1) and glasses (slot 2): parts of the figure like any `ma`/`fa`/`gl` part.
                1 | 2 | 6 | 9 => out.push(format!("{}+{}", item.model, item.texture)),
                7 if !has_front => out.push(format!("{}+{}", item.model, item.texture)),
                8 => out.push(format!("disk={}+{}", item.model, item.texture)),
                _ => {}
            }
        }
        if let Some(skin) = set.skin { out.push(format!("skin={skin}")) }
        if let Some(eyes) = &set.eyes { out.push(format!("eyes={eyes}")) }
    }
    Ok(format!("{}{}", crate::figure::PREFIX, out.join(",")))
}

/// A catalogue file (`yo3pbininfo.bin`: u32 count, then {u16 id, u8 sub, u8 kind, u16 a, u16 b} per pbin id) with the items'
/// rows: each id must be a free row (kind 0).
pub fn with_avatar_catalogue(catalogue: &[u8], items: &[AddedAvatarItem]) -> Result<Vec<u8>, String> {
    let mut out = catalogue.to_vec();
    let count = catalogue.get(..4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).ok_or("the catalogue is too short")? as usize;
    if catalogue.len() != 4 + 8 * count {
        return Err(format!("the catalogue has {} bytes for {count} rows", catalogue.len()));
    }
    for item in items {
        let at = 4 + 8 * usize::from(item.id);
        if usize::from(item.id) >= count || out[at + 3] != 0 {
            return Err(format!("avatar item {} ({}): the catalogue's row is not free", item.id, item.name));
        }
        out[at..at + 2].copy_from_slice(&item.id.to_le_bytes());
        out[at + 2] = item.sub;
        out[at + 3] = item.kind; // 1 a men's part, 2 a women's
        out[at + 4..at + 6].copy_from_slice(&(item.category as u16).to_le_bytes());
        out[at + 6..at + 8].copy_from_slice(&(item.text_id as u16).to_le_bytes());
    }
    Ok(out)
}

/// A PNG with its hue turned by `degrees`, alpha and size kept (a recolour: the part's shading is painted in, so only
/// the colour moves). Greys stay grey.
pub fn recolour_png(png: &[u8], degrees: i32) -> Result<Vec<u8>, String> {
    let mut decoder = png::Decoder::new(png);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| format!("texture: {e}"))?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("texture: {e}"))?;
    let channels = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        other => return Err(format!("texture: {other:?} is not RGB or RGBA")),
    };
    let (sin, cos) = (f32::from(degrees as i16).to_radians().sin(), f32::from(degrees as i16).to_radians().cos());
    // The rotation about the grey axis (the usual hue matrix).
    let m = [
        [cos + (1.0 - cos) / 3.0, (1.0 - cos) / 3.0 - 0.577_350_3 * sin, (1.0 - cos) / 3.0 + 0.577_350_3 * sin],
        [(1.0 - cos) / 3.0 + 0.577_350_3 * sin, cos + (1.0 - cos) / 3.0, (1.0 - cos) / 3.0 - 0.577_350_3 * sin],
        [(1.0 - cos) / 3.0 - 0.577_350_3 * sin, (1.0 - cos) / 3.0 + 0.577_350_3 * sin, cos + (1.0 - cos) / 3.0],
    ];
    for px in buf[..info.buffer_size()].chunks_exact_mut(channels) {
        let c = [f32::from(px[0]), f32::from(px[1]), f32::from(px[2])];
        for k in 0..3 {
            px[k] = (m[k][0] * c[0] + m[k][1] * c[1] + m[k][2] * c[2]).round().clamp(0.0, 255.0) as u8;
        }
    }
    let mut out = vec![];
    let mut encoder = png::Encoder::new(&mut out, info.width, info.height);
    encoder.set_color(info.color_type);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().map_err(|e| e.to_string())?.write_image_data(&buf[..info.buffer_size()]).map_err(|e| e.to_string())?;
    Ok(out)
}

/// The new avatar items' files, by the game's name: `data/avatar/<model>.mdl` and `<texture>.png` made from the game's,
/// `data/avatar/items.txt` (the DLL's manifest, avatar-items-logic.h) and `data/extra/yo3pbininfo.bin` with their rows.
pub fn avatar_files(read: &impl Fn(&str) -> Option<Vec<u8>>, added: &Added) -> Result<Vec<(String, Vec<u8>)>, String> {
    check_avatar_items(&added.avatar_items)?;
    if added.avatar_items.is_empty() {
        return Ok(vec![]);
    }
    let mut out = vec![];
    let mut manifest = String::from("# the new avatar items (yo3-added-cards avatar_items)\n");
    // The game's part or, for `from_model: "own:NAME"`, one of ours made in Blender (its textures in the folder `own:NAME/`).
    let source = |path: &str| crate::figure::own_part(path).or_else(|| read(path));
    for item in &added.avatar_items {
        let dir = if item.from_model.starts_with(crate::figure::OWN) { format!("data/avatar/{}/", item.from_model) } else { "data/avatar/".to_string() };
        // The model names its textures (`.\\mh0300.png`) and the game loads them beside it, retrying a missing one for ever (a
        // black screen when a duel loads): the recoloured texture takes the source's place, any other is copied from the game.
        let from = format!("data/avatar/{}.mdl", item.from_model);
        let mut model = crate::mdl::Model::parse(&source(&from).ok_or_else(|| format!("the game has no {from}"))?).map_err(|e| format!("{from}: {e}"))?;
        // A face's texture comes in three skin tones (`mf0000`, `mf0001`, `mf0002`): the model names the first.
        let face = matches!(item.category, 4 | 5);
        let tones: &[&str] = if face { &["0", "1", "2"] } else { &[""] };
        let source_png = format!("{}{}.png", item.from_texture, tones[0]);
        let mut others: Vec<String> = vec![];
        for top in &mut model.items {
            let crate::mdl::Top::Material(_, material) = top else { continue };
            for name in &mut material.textures {
                let file = String::from_utf8_lossy(name).rsplit(['\\', '/']).next().unwrap_or("").to_string();
                if file.eq_ignore_ascii_case(&source_png) {
                    *name = format!(".\\\\{}{}.png", item.texture, tones[0]).into_bytes();
                } else if !file.is_empty() && !others.contains(&file) {
                    others.push(file);
                }
            }
        }
        out.push((format!("data/avatar/{}.mdl", item.model), model.encode()));
        for file in others {
            let path = format!("{dir}{file}");
            out.push((format!("data/avatar/{file}"), source(&path).ok_or_else(|| format!("the game has no {path}"))?));
        }
        for tone in tones {
            let from = format!("{dir}{}{tone}.png", item.from_texture);
            let png = source(&from).ok_or_else(|| format!("the game has no {from}"))?;
            out.push((format!("data/avatar/{}{tone}.png", item.texture), recolour_png(&png, item.hue).map_err(|e| format!("{from}: {e}"))?));
        }
        manifest += &format!("item {} {} {} {} {}\n", item.id, item.category, item.style, item.model, item.texture);
    }
    out.push(("data/avatar/items.txt".into(), manifest.into_bytes()));
    Ok(out)
}

/// The item catalogue (`data/extra/yo3pbininfo.bin`) with the new avatar items' rows ([`with_avatar_catalogue`]) and the
/// official decks' ([`with_recipe_catalogue`]), when there is either.
pub fn catalogue_file(read: &impl Fn(&str) -> Option<Vec<u8>>, added: &Added) -> Result<Vec<(String, Vec<u8>)>, String> {
    if added.avatar_items.is_empty() && added.official_decks.is_empty() {
        return Ok(vec![]);
    }
    let name = "data/extra/yo3pbininfo.bin";
    let catalogue = read(name).ok_or_else(|| format!("the game has no {name}"))?;
    let catalogue = with_avatar_catalogue(&catalogue, &added.avatar_items)?;
    Ok(vec![(name.into(), with_recipe_catalogue(&catalogue, &added.official_decks)?)])
}

/// The catalogue with a row per official deck: kind 5 (a deck recipe, what the Official tab lists) and `a` its recipe id,
/// at [`OfficialDeck::item`], which must be free.
pub fn with_recipe_catalogue(catalogue: &[u8], decks: &[OfficialDeck]) -> Result<Vec<u8>, String> {
    check_official_decks(decks)?;
    let mut out = catalogue.to_vec();
    let count = catalogue.get(..4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).ok_or("the catalogue is too short")? as usize;
    for deck in decks {
        let row = usize::from(deck.item());
        let at = 4 + 8 * row;
        if row >= count || out.len() < at + 8 || out[at + 3] != 0 {
            return Err(format!("official deck {} ({}): the catalogue's row {row} is not free", deck.slot, deck.name));
        }
        out[at..at + 2].copy_from_slice(&deck.item().to_le_bytes());
        out[at + 2] = 0;
        out[at + 3] = 5;
        out[at + 4..at + 6].copy_from_slice(&(deck.recipe_id() as u16).to_le_bytes());
        out[at + 6..at + 8].copy_from_slice(&0u16.to_le_bytes());
    }
    Ok(out)
}

/// Each official deck's recipe (`data/recipe/<id>.y3d`): a Structure Deck's recipe of the game (15, Dragon's Dominion)
/// with the deck's id, texts, catalogue row and cards; the client reads it like its own (live, 2026-12-13: the Official tab
/// lists it last and Load fills the editor).
pub fn official_deck_files(read: &impl Fn(&str) -> Option<Vec<u8>>, added: &Added) -> Result<Vec<(String, Vec<u8>)>, String> {
    if added.official_decks.is_empty() {
        return Ok(vec![]);
    }
    let template = read("data/recipe/15.y3d").ok_or("the game has no data/recipe/15.y3d")?;
    let template = yo3_proto::decode_file(&template).map_err(|e| format!("data/recipe/15.y3d: {e}"))?;
    let rows = |list: &[u16]| yo3_proto::Value::Bin(list.iter().flat_map(|r| r.to_be_bytes()).collect());
    let mut out = vec![];
    for deck in &added.official_decks {
        let mut recipe = template.clone();
        for (key, value) in [("deck_id", yo3_proto::Value::U32Alt(deck.recipe_id())), ("name_id", yo3_proto::Value::text(&deck.name_text().to_string())),
            ("discription_id", yo3_proto::Value::text(&deck.description_text().to_string())), ("pbin_no", yo3_proto::Value::U32Alt(u32::from(deck.item()))),
            ("main", rows(&deck.main)), ("extra", rows(&deck.extra)), ("side", rows(&[]))] {
            match recipe.fields.iter_mut().find(|(k, _)| k == key) {
                Some((_, v)) => *v = value,
                None => recipe.fields.push((key.into(), value)),
            }
        }
        out.push((format!("data/recipe/{}.y3d", deck.recipe_id()), yo3_proto::frame(&recipe.encode())));
    }
    Ok(out)
}

/// The textures a model names (`.\\np0050.png`), by their file name.
fn skins(mesh: &[u8]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for at in mesh.windows(4).enumerate().filter(|(_, w)| w.eq_ignore_ascii_case(b".png")).map(|(i, _)| i) {
        let start = mesh[..at].iter().rposition(|&b| !(b.is_ascii_alphanumeric() || b == b'_' || b == b'-')).map_or(0, |i| i + 1);
        let name = String::from_utf8_lossy(&mesh[start..at + 4]).to_string();
        if start < at && !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

/// Each custom NPC's body, portrait and faces, copied from the game NPC it borrows them from (`data/model/np005.mdl` ->
/// `data/model/np025.mdl`, `data/npc/npcsel025.png`, `data/face/np025f0.png`...): the model names its skins relatively,
/// so it wears the borrowed NPC's.
pub fn npc_files(read: &(impl Fn(&str) -> Option<Vec<u8>> + Sync), added: &Added) -> Result<Vec<(String, Vec<u8>)>, String> {
    npc_files_with(read, added, &Build::default())
}

/// What an NPC's files in [`npc_files`] are made by, besides their inputs: bump when `npc_files_with` makes an NPC's files
/// differently (the drawing code itself is in [`npc_key`] already).
const NPC_FILES_FORMAT: &str = "npc files 1";

/// The cache key of an NPC drawn from a figure: its own entry, the avatar items and sets its figure may wear, our own
/// parts, the game's body it is built on, and the drawing code's sources (a change there draws every NPC again).
fn npc_key(npc: &AddedNpc, added: &Added, mesh: &[u8]) -> String {
    const CODE: [&str; 5] = [include_str!("figure.rs"), include_str!("render.rs"), include_str!("mdl.rs"), include_str!("rigs.rs"), include_str!("bake.rs")];
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |bytes: &[u8]| for &b in bytes { h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3) };
    for part in [NPC_FILES_FORMAT, FILES_FORMAT] { eat(part.as_bytes()) }
    for code in CODE { eat(code.as_bytes()) }
    eat(serde_json::to_string(npc).unwrap_or_default().as_bytes());
    eat(serde_json::to_string(&added.avatar_items).unwrap_or_default().as_bytes());
    eat(serde_json::to_string(&added.character_sets).unwrap_or_default().as_bytes());
    eat(&crate::figure::own_parts_fingerprint().to_le_bytes());
    eat(mesh);
    format!("{h:016x}")
}

/// An NPC's files as one cache entry: per file, its name's and bytes' lengths (u32, u64 little-endian), then them.
fn pack(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::with_capacity(files.iter().map(|(n, b)| 12 + n.len() + b.len()).sum());
    for (name, bytes) in files {
        out.extend((name.len() as u32).to_le_bytes());
        out.extend((bytes.len() as u64).to_le_bytes());
        out.extend(name.as_bytes());
        out.extend(bytes);
    }
    out
}

fn unpack(mut data: &[u8]) -> Option<Vec<(String, Vec<u8>)>> {
    let mut files = vec![];
    while !data.is_empty() {
        let n = u32::from_le_bytes(data.get(..4)?.try_into().ok()?) as usize;
        let b = usize::try_from(u64::from_le_bytes(data.get(4..12)?.try_into().ok()?)).ok()?;
        let name = String::from_utf8(data.get(12..12 + n)?.to_vec()).ok()?;
        let bytes = data.get(12 + n..(12 + n).checked_add(b)?)?.to_vec();
        files.push((name, bytes));
        data = &data[12 + n + b..];
    }
    Some(files)
}

/// [`npc_files`], built as `build` says: NPCs drawn from a figure come from its cache when nothing they are made from changed.
pub fn npc_files_with(read: &(impl Fn(&str) -> Option<Vec<u8>> + Sync), added: &Added, build: &Build) -> Result<Vec<(String, Vec<u8>)>, String> {
    let placeholder = placeholder_portrait(read);
    check_npcs(&added.npcs)?;
    // A figure that wears a character set wears its new items' files, made as the player's are (the game's part, recoloured).
    let wears_set = added.npcs.iter().any(|n| n.figure.as_deref().is_some_and(|f| f.contains("set=")));
    let item_files: HashMap<String, Vec<u8>> = if wears_set {
        avatar_files(read, added)?.into_iter().filter(|(name, _)| name.starts_with("data/avatar/")).collect()
    } else {
        HashMap::new()
    };
    let with_items = |path: &str| item_files.get(path).cloned().or_else(|| read(path));
    // Each NPC's files on their own: drawing a figure's portrait and faces takes about 0.3 s, so the NPCs are drawn side by
    // side, one thread a core (one after another, 35 of them took 13 s of the first start after an update).
    let one = |npc: &AddedNpc| -> Result<Vec<(String, Vec<u8>)>, String> {
        let mut out = vec![];
        let (from, to) = (npc.body, npc.slot);
        let model = format!("data/model/np{from:03}.mdl");
        let mut mesh = read(&model).ok_or_else(|| format!("the game has no {model}"))?;
        // An avatar figure's own portrait and faces, rendered from it.
        let mut pictures: Option<(Vec<u8>, Vec<Vec<u8>>)> = None;
        if npc.figure.as_deref() == Some("mannequin") {
            mesh = crate::doll::mannequin(&mesh).map_err(|e| format!("{}'s mannequin: {e}", npc.name))?;
            out.push((format!("data/model/np{to:03}/{}", crate::doll::TEXTURE), crate::doll::shading_png()));
        } else if let Some(figure) = npc.figure.as_deref().filter(|f| f.starts_with(crate::figure::PREFIX)) {
            let figure = crate::figure::or_mannequin(&expand_sets(figure, added).map_err(|e| format!("{}: {e}", npc.name))?);
            let parts = crate::figure::parse_figure(&figure).map_err(|e| format!("{}: {e}", npc.name))?;
            let (built, textures) = crate::figure::compose(&mesh, &with_items, &parts).map_err(|e| format!("{}'s figure: {e}", npc.name))?;
            pictures = Some(crate::figure::portraits(&mesh, &with_items, &parts).map_err(|e| format!("{}'s portrait: {e}", npc.name))?);
            mesh = built;
            for (name, png) in textures { out.push((format!("data/model/np{to:03}/{name}"), png)) }
        } else if let Some(figure) = &npc.figure {
            return Err(format!("{}: no figure named {figure:?} (mannequin, avatar:PART,...)", npc.name));
        }
        // Its own folder, `data/model/np025/`: the model finds its skins by name beside it, so the borrowed body's
        // textures go there too (a character's own skins later replace them under the same names: the "doll").
        for skin in skins(&mesh).into_iter().filter(|s| s != crate::doll::TEXTURE) {
            if let Some(png) = read(&format!("data/model/{skin}")) {
                out.push((format!("data/model/np{to:03}/{skin}"), png));
            }
        }
        out.push((format!("data/model/np{to:03}/np{to:03}.mdl"), mesh));
        // Which game NPC's animations it plays, for the DLL's cut-in timing, then its cut-in background when it has its
        // own (tools/mod/card-profile.h, `yo3_npc_donor`; an older DLL reads only the first number).
        let donor = match npc.cutin_bg { Some(bg) => format!("{from}\n{bg}"), None => from.to_string() };
        out.push((format!("data/model/np{to:03}/donor.txt"), donor.into_bytes()));
        // Its portrait and duel faces: the mannequin's own pictures, else the borrowed NPC's.
        let mannequin = npc.figure.as_deref().is_some_and(|f| f == "mannequin" || f.starts_with(crate::figure::PREFIX));
        let borrowed = read(&format!("data/npc/npcsel{from:03}.png"));
        // A borrowed "coming soon" placeholder is the doll's portrait too (placeholder_portraits).
        let borrowed = if borrowed.is_some() && borrowed == placeholder { Some(crate::doll::portrait_png()) } else { borrowed };
        let portrait = if let Some((p, _)) = &pictures { Some(p.clone()) } else if mannequin { Some(crate::doll::portrait_png()) } else { borrowed };
        if let Some(portrait) = portrait {
            out.push((format!("data/npc/npcsel{to:03}.png"), portrait));
        }
        for k in 0..5 {
            let face = if let Some((_, faces)) = &pictures { Some(faces[k].clone()) } else if mannequin { Some(crate::doll::face_png()) } else { read(&format!("data/face/np{from:03}f{k}.png")) };
            if let Some(face) = face {
                out.push((format!("data/face/np{to:03}f{k}.png"), face));
            }
        }
        Ok(out)
    };
    // Each thread takes the next NPC as it is free (Dartz alone takes 1.7 s), and the files keep the NPCs' order.
    let progress = build.progress.clone();
    if let Some(p) = &progress { p.characters_total.store(added.npcs.len(), std::sync::atomic::Ordering::Relaxed) }
    let used = std::sync::Mutex::new(Vec::<String>::new());
    let one = |npc: &AddedNpc| -> Result<Vec<(String, Vec<u8>)>, String> {
        let done = |files| { if let Some(p) = &progress { p.characters.fetch_add(1, std::sync::atomic::Ordering::Relaxed); } Ok(files) };
        let figure = npc.figure.as_deref().is_some_and(|f| f.starts_with(crate::figure::PREFIX));
        let (Some(dir), true) = (&build.npc_cache, figure) else { return done(one(npc)?) };
        let mesh = read(&format!("data/model/np{:03}.mdl", npc.body)).ok_or_else(|| format!("the game has no model for {}'s body", npc.name))?;
        let key = npc_key(npc, added, &mesh);
        used.lock().unwrap_or_else(|e| e.into_inner()).push(format!("{key}.bin"));
        let path = dir.join(format!("{key}.bin"));
        if let Some(files) = std::fs::read(&path).ok().and_then(|b| unpack(&b)) { return done(files) }
        let files = one(npc)?;
        let part = dir.join(format!("{key}.part"));
        if std::fs::create_dir_all(dir).is_ok() && std::fs::write(&part, pack(&files)).is_ok() { let _ = std::fs::rename(&part, &path); }
        done(files)
    };
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 16).min(added.npcs.len().max(1));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut done: Vec<(usize, Result<Vec<_>, String>)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads).map(|_| scope.spawn(|| {
            let mut mine = vec![];
            loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(npc) = added.npcs.get(i) else { return mine };
                mine.push((i, one(npc)));
            }
        })).collect();
        workers.into_iter().flat_map(|w| w.join().unwrap_or_else(|_| vec![(0, Err("an NPC's files could not be made".into()))])).collect()
    });
    done.sort_by_key(|(i, _)| *i);
    let mut out = vec![];
    for (_, files) in done { out.extend(files?) }
    // The cache keeps what this build used: an NPC that changed leaves its old drawing behind otherwise.
    if let Some(dir) = &build.npc_cache {
        let used = used.into_inner().unwrap_or_else(|e| e.into_inner());
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if !used.iter().any(|u| *u == entry.file_name().to_string_lossy()) { let _ = std::fs::remove_file(entry.path()); }
        }
    }
    Ok(out)
}

/// A UI text table (`crate::parse_texts`' format) with `texts` added after its own (an id it has already is pointed at the
/// new text; the game builds a map from the pairs at load, 0x51E6C0, so their order doesn't matter):
/// u32 count, count pairs {u32 id, u32 offset into the strings}, u32 the strings' size, then the strings (UTF-16LE, NUL).
pub fn with_texts(table: &[u8], texts: &[(u32, &str)]) -> Result<Vec<u8>, String> {
    let u32_at = |at: usize| table.get(at..at + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).ok_or("too short");
    let count = u32_at(0)? as usize;
    let base = 8 + 8 * count;
    if table.len() < base { return Err("too short".into()) }
    let mut pairs: Vec<(u32, u32)> = (0..count).map(|i| Ok((u32_at(4 + 8 * i)?, u32_at(8 + 8 * i)?))).collect::<Result<_, &str>>()?;
    let mut strings = table[base..].to_vec();
    for &(id, text) in texts {
        let offset = strings.len() as u32;
        strings.extend(utf16z(text));
        match pairs.iter_mut().find(|(i, _)| *i == id) {
            Some(pair) => pair.1 = offset,
            None => pairs.push((id, offset)),
        }
    }
    let mut out = (pairs.len() as u32).to_le_bytes().to_vec();
    for (id, offset) in &pairs { out.extend(id.to_le_bytes()); out.extend(offset.to_le_bytes()); }
    out.extend((strings.len() as u32).to_le_bytes());
    out.extend(strings);
    Ok(out)
}

/// The game's banlists (`data/regulation/<id>.y3r`, 1 to 20) with the anime-only cards Forbidden, when the server has
/// anime cards off ([`Added::anime_only_banned`]), and the More cards when it has More Cards off ([`Added::more_banned`]):
/// each card's Konami id joins `card0`, the Forbidden list, which Edit Deck
/// marks and the game's deck check (0x51A9A0) refuses. A banlist whose unlisted cards are allowed none
/// (`addition_card` 0, the formats) already refuses them and is left alone.
fn banlists(read: &impl Fn(&str) -> Option<Vec<u8>>, added: &Added) -> Result<Vec<(String, Vec<u8>)>, String> {
    let banned = added.banned_cids();
    if banned.is_empty() {
        return Ok(vec![]);
    }
    let mut out = vec![];
    for id in 1..=255u32 {
        let name = format!("data/regulation/{id}.y3r");
        let Some(blob) = read(&name) else { continue };
        let mut rule = yo3_proto::decode_file(&blob).map_err(|e| format!("{name}: {e}"))?;
        // A format (unlisted cards allowed none) may still list a banned card by name: it leaves the lists, and the
        // format is written only then.
        let mut struck = false;
        for (_, v) in rule.fields.iter_mut().filter(|(k, _)| ["card1", "card2", "card3"].contains(&k.as_str())) {
            let Some(bytes) = v.as_bytes() else { continue };
            let kept: Vec<u8> = bytes.as_chunks::<2>().0.iter().filter(|c| !banned.contains(&u16::from_be_bytes(**c))).flatten().copied().collect();
            if kept.len() != bytes.len() {
                struck = true;
                *v = yo3_proto::Value::Bin(kept);
            }
        }
        if rule.get("addition_card").and_then(yo3_proto::Value::as_u32).unwrap_or(3) == 0 {
            if struck { out.push((name, yo3_proto::frame(&rule.encode()))) }
            continue;
        }
        let mut forbidden: Vec<u8> = rule.get("card0").and_then(yo3_proto::Value::as_bytes).map(<[u8]>::to_vec).unwrap_or_default();
        let listed: Vec<u16> = forbidden.as_chunks::<2>().0.iter().map(|c| u16::from_be_bytes(*c)).collect();
        for cid in banned.iter().filter(|c| !listed.contains(c)) {
            forbidden.extend(cid.to_be_bytes());
        }
        match rule.fields.iter_mut().find(|(k, _)| k == "card0") {
            Some((_, v)) => *v = yo3_proto::Value::Bin(forbidden),
            None => rule.fields.push(("card0".into(), yo3_proto::Value::Bin(forbidden))),
        }
        out.push((name, yo3_proto::frame(&rule.encode())));
    }
    Ok(out)
}

/// The host's banlists ([`Added::banlists`]) as `data/regulation/<id>.y3r`, from the game's banlist 20's record; with
/// the anime-only and More cards Forbidden too while the server bans them, as the game's own banlists ([`banlists`]).
fn custom_banlists(read: &impl Fn(&str) -> Option<Vec<u8>>, added: &Added) -> Result<Vec<(String, Vec<u8>)>, String> {
    if added.banlists.is_empty() {
        return Ok(vec![]);
    }
    let name = "data/regulation/20.y3r";
    let template = read(name).ok_or_else(|| format!("the game has no {name}"))?;
    let template = yo3_proto::decode_file(&template).map_err(|e| format!("{name}: {e}"))?;
    let banned = added.banned_cids();
    Ok(added.banlists.iter().map(|b| {
        let mut b = b.clone();
        if b.default_limit != 0 {
            let more: Vec<u16> = banned.iter().copied().filter(|c| !b.lists[0].contains(c)).collect();
            b.lists[0].extend(more);
        }
        (format!("data/regulation/{}.y3r", b.id), yo3_proto::frame(&b.record(&template).encode()))
    }).collect())
}

#[cfg(test)]
mod tests {
    /// A deck of rows 0-39 and a Fusion (row 50) beside the added cards 100 (a Legacy Booster), 101 (a Future Booster,
    /// limited by its stand-in 5) and 102 (a Legacy Episode needing Future Boosters).
    fn resolving() -> Added {
        let card = |row: u16, group: Group, stand_ins: Vec<u16>| AddedCard { group: Some(group), stand_ins, ..quasar(row) };
        let cards = vec![card(100, Group::LegacyBoosters, vec![7, 8]), card(101, Group::FutureBoosters, vec![5, 6]),
            AddedCard { anime_only: true, needs: vec![Group::FutureBoosters], ..card(102, Group::LegacyEpisodes, vec![]) }];
        Added { first_row: 100, cards, limits: [("5".to_string(), 1)].into(), native_limits: [("5".to_string(), 1)].into(), ..Default::default() }
    }

    #[test]
    fn a_card_is_in_play_while_its_group_and_the_groups_it_needs_are_on() {
        let added = resolving();
        let episode = &added.cards[2];
        assert!(episode.in_play(&Switches::ALL));
        assert!(!episode.in_play(&Switches::ALL.with(Group::FutureBoosters, false)), "it needs the Future Boosters");
        assert!(!episode.in_play(&Switches::DEFAULT), "Legacy Episodes are off by default");
        assert!(added.cards[0].in_play(&Switches::PRINTED) && !added.cards[0].in_play(&Switches::NONE));
        // A server before the groups sent none: an anime-only card is a Legacy Episode, the others Legacy Boosters.
        assert_eq!((AddedCard { group: None, anime_only: true, ..quasar(3) }.group(), quasar(3).group()), (Group::LegacyEpisodes, Group::LegacyBoosters));
        assert_eq!(Switches::of_pools(true, false), Switches { legacy_episodes: true, future_episodes: true, anime_effects: true, ..Switches::NONE });
        assert_eq!(Switches::every().count(), 32);
    }

    #[test]
    fn a_deck_plays_its_cards_out_of_play_by_their_stand_ins_within_the_limits() {
        let added = resolving();
        let main: Vec<u16> = (10..47).chain([100, 101, 101]).collect();
        assert_eq!(added.resolve(&main, &[50], &Switches::ALL), Resolved::AsIs);
        // Only the Future Boosters off: 101 leaves, its first stand-in (5) is limited to one, so the second copy is 6.
        let future_off = Switches::ALL.with(Group::FutureBoosters, false);
        let Resolved::Deck(got, extra) = added.resolve(&main, &[50], &future_off) else { panic!() };
        assert_eq!((&got[37..], extra), (&[100, 5, 6][..], vec![50]));
        // A stand-in the deck already holds comes first.
        let Resolved::Deck(got, _) = added.resolve(&(10..46).chain([8, 100, 100, 100]).collect::<Vec<_>>(), &[], &Switches::NONE) else { panic!() };
        assert_eq!(&got[36..], [8, 8, 8, 7], "8 is in the deck already; three copies at most");
        // Both Boosters off: the deck's own copies of 5 past its limit go too, though no card of it is out of play; the
        // Extra Deck's with no stand-in is left out, a Main Deck's retires the deck.
        let strict = Added { limits: Default::default(), native_limits: [("5".to_string(), 1), ("50".to_string(), 1)].into(), native_stand_ins: [("5".to_string(), vec![9, 7])].into(), ..resolving() };
        let own: Vec<u16> = (10..47).chain([5, 5, 5]).collect();
        let Resolved::Deck(got, extra) = strict.resolve(&own, &[50, 50], &Switches::NONE) else { panic!() };
        assert_eq!((&got[37..], extra), (&[5, 9, 9][..], vec![50]));
        assert_eq!(strict.resolve(&own, &[50, 50], &Switches::PRINTED), Resolved::AsIs, "the usual banlist: the deck as written");
        assert_eq!(strict.resolve(&own, &[50, 50], &Switches::NONE.with(Group::LegacyBoosters, true)), Resolved::AsIs);
        let usual = Added { limits: [("5".to_string(), 2)].into(), ..strict.clone() };
        let Resolved::Deck(got, _) = usual.resolve(&own, &[], &Switches::PRINTED) else { panic!() };
        assert_eq!(&got[37..], [5, 5, 9], "the usual banlist's own limits with printed cards on");
        assert_eq!(Added { native_stand_ins: Default::default(), ..strict }.resolve(&own, &[], &Switches::NONE), Resolved::Retired);
        // Half the deck out, or a card with no stand-in left: retired.
        assert_eq!(added.resolve(&[[100; 20], [0; 20]].concat(), &[], &Switches::NONE), Resolved::Retired);
        assert_eq!(added.resolve(&(10..49).chain([102]).collect::<Vec<_>>(), &[], &future_off), Resolved::Retired, "an anime card has none");
    }

    /// The served file's official decks are the ones a player holds then, as they play: the recipes the launcher writes
    /// are decks the player can use.
    #[test]
    fn an_official_deck_is_served_as_it_plays_now() {
        let mut added = resolving();
        added.official_decks = vec![OfficialDeck { slot: 4, name: "Ra".into(), main: (10..47).chain([100, 100, 101]).collect(), ..Default::default() },
            OfficialDeck { slot: 5, name: "Ra (anime)".into(), main: (10..49).chain([102]).collect(), anime_of: Some(4), ..Default::default() }];
        let served = |s: Switches| Added::parse(&added.render_for(&s)).unwrap();
        let held = |s: Switches| added.official_decks_for(&s).iter().map(|d| d.slot).collect::<Vec<_>>();
        assert_eq!(held(Switches::ALL), [5], "the anime list in its deck's place");
        assert_eq!(held(Switches::PRINTED), [4]);
        // Anime decks on but its anime card out (it needs the Future Boosters): the printed deck, with its stand-in.
        let future_off = Switches::ALL.with(Group::FutureBoosters, false);
        assert_eq!(held(future_off), [4]);
        assert_eq!(added.official_decks_for(&future_off)[0].main[37..], [100, 100, 5]);
        // The launcher writes every recipe, each as it plays then: a retired one as it is.
        let all = served(Switches::ALL);
        assert_eq!(all.official_decks.len(), 2);
        assert!(all.cards.iter().all(|c| c.stand_ins.is_empty()) && all.limits.is_empty() && all.native_limits.is_empty() && all.native_stand_ins.is_empty(), "the server's alone");
        let off = served(future_off);
        assert_eq!((&off.official_decks[0].main[37..], &off.official_decks[1].main), (&[100, 100, 5][..], &added.official_decks[1].main));
        assert_eq!(served(Switches::PRINTED).off_groups, [Group::LegacyEpisodes, Group::FutureEpisodes]);
    }

    #[test]
    fn printed_packs_take_their_own_text_ids() {
        // Two texts each, inside the reserved ranges, never shared, never the banlists' or the Anime Collection's.
        let ids: Vec<u32> = PRINTED_PACKS.iter().flat_map(|p| [p.name_text, p.desc_text]).collect();
        let reserved = |id: &u32| PRINTED_PACK_TEXTS.iter().any(|r| r.contains(id));
        assert!(ids.iter().all(reserved), "{ids:?}");
        assert_eq!(ids.iter().collect::<std::collections::HashSet<_>>().len(), ids.len(), "{ids:?}");
        let others = [ANIME_PACK_NAME, ANIME_PACK_DESC].into_iter().chain(BANLIST_NAME_TEXT..BANLIST_NAME_TEXT + MAX_BANLISTS as u32);
        assert!(others.into_iter().all(|id| !reserved(&id)));
        assert_eq!(PRINTED_PACK_TEXTS.iter().map(|r| r.len() / 2).sum::<usize>(), 50, "room for fifty packs");
    }

    /// #97: a face mirrored, left to right.
    #[test]
    fn a_face_is_mirrored_for_the_partner_on_your_side() {
        let mut out = vec![];
        let mut encoder = png::Encoder::new(&mut out, 3, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().unwrap().write_image_data(&[1, 1, 1, 255, 2, 2, 2, 255, 3, 3, 3, 0]).unwrap();
        let mirrored = mirror_png(&out).unwrap();
        let mut reader = png::Decoder::new(mirrored.as_slice()).read_info().unwrap();
        let mut buf = vec![0; reader.output_buffer_size()];
        reader.next_frame(&mut buf).unwrap();
        assert_eq!(buf, [3, 3, 3, 0, 2, 2, 2, 255, 1, 1, 1, 255]);
        let files = vec![("data/face/np030f2.png".to_string(), out.clone()), ("data/npc/npcsel030.png".to_string(), out)];
        let names: Vec<String> = mirrored_faces(&|_: &str| None, &files).into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["data/face/np030f2r.png"]);
    }

    /// #97: the "coming soon" portrait several game NPCs share becomes the doll's; a real portrait stays.
    #[test]
    fn the_games_placeholder_portraits_become_the_dolls() {
        let read = |path: &str| -> Option<Vec<u8>> {
            let slot: u32 = path.strip_prefix("data/npc/npcsel")?.strip_suffix(".png")?.parse().ok()?;
            Some(if matches!(slot, 3..=6) { b"soon".to_vec() } else { format!("real {slot}").into_bytes() })
        };
        let files = placeholder_portraits(&read);
        let paths: Vec<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(paths, ["data/npc/npcsel003.png", "data/npc/npcsel004.png", "data/npc/npcsel005.png", "data/npc/npcsel006.png"]);
        assert!(files.iter().all(|(_, png)| *png == crate::doll::portrait_png()));
        assert!(placeholder_portraits(&|_: &str| None).is_empty());
    }

    use super::*;
    use std::collections::HashMap;

    fn quasar(row: u16) -> AddedCard {
        AddedCard { row, cid: 30, passcode: 35952884, name: "Bravo".into(), desc: "Text\rmore".into(),
            a: 30 | 400 << 14 | 400 << 23, b: 18 << 3 | 1 << 8 | 12 << 12 | 1 << 19 | 1 << 27, genre: 5, anime_only: false, token: false, boss: false, needs_more: false,
            group: None, needs: vec![], stand_ins: vec![], note: String::new() }
    }

    /// A game of three rows (0 empty, "Alpha" id 10, "Charlie" id 12) in English and the readings.
    fn game() -> HashMap<String, Vec<u8>> {
        let mut files = HashMap::new();
        let mut put = |name: &str, bytes: Vec<u8>| { files.insert(format!("data/bin#/{name}.bin"), bytes); };
        put("CARD_Prop", bytes32(&[0, 0, 10, 0, 12, 0]));
        put("CARD_Genre", vec![0; 24]);
        put("CARD_IntID", bytes16(&[1, 0, 2]));
        let mut names = utf16z(""); let mut descs = utf16z("");
        let mut index = vec![0, 0];
        for (n, d) in [("Alpha", "a"), ("Charlie", "c")] {
            index.extend([names.len() as u32, descs.len() as u32]);
            names.extend(utf16z(n)); descs.extend(utf16z(d));
        }
        index.extend([names.len() as u32, descs.len() as u32]);
        put("CARD_Indx_E", bytes32(&index)); put("CARD_Name_E", names.clone()); put("CARD_Desc_E", descs);
        put("CARD_Indx_R", bytes32(&index)); put("CARD_Name_R", names);
        put("CARD_Sort_E", bytes16(&[0, 2, 1]));
        put("CARD_Sort2_E", bytes16(&[0, 1, 2]));
        files
    }

    #[test]
    fn a_hosts_banlist_is_a_regulation_file_named_in_every_language() {
        // #77: the game loads banlist N as data/regulation/N.y3r (0x52DB30) and names it by its name_id's UI text.
        let mut files = game();
        let template = yo3_proto::Message::record().with("regulation_id", yo3_proto::Value::U32Alt(20))
            .with("regulation_type", yo3_proto::Value::U32Alt(0)).with("name_id", yo3_proto::Value::text("15800"))
            .with("addition_card", yo3_proto::Value::U32Alt(3)).with("card0", yo3_proto::Value::Bin(vec![0, 10]));
        files.insert("data/regulation/20.y3r".into(), yo3_proto::frame(&template.encode()));
        files.insert("data/pack/1.y3a".into(), yo3_proto::frame(&yo3_proto::Message::record().with("pack_id", yo3_proto::Value::U32Alt(1)).encode()));
        let table = |texts: &[(u32, &str)]| with_texts(&{
            let mut t = 0u32.to_le_bytes().to_vec(); t.extend(0u32.to_le_bytes()); t }, texts).unwrap();
        for lang in LANGUAGES { files.insert(format!("data/text/txttbl_{lang}.bin"), table(&[(1, "One")])); }
        let goat = AddedBanlist { id: 21, name: "Goat".into(), name_id: BANLIST_NAME_TEXT, lists: [vec![12], vec![10], vec![], vec![]], default_limit: 3, without_more: None };
        let added = Added { first_row: 3, cards: vec![AddedCard { anime_only: true, ..quasar(3) }], anime_only_banned: true, banlists: vec![goat], ..Default::default() };
        let out: HashMap<String, Vec<u8>> = extend_files(|n| files.get(n).cloned(), &added).unwrap().into_iter().collect();
        let rule = yo3_proto::decode_file(&out["data/regulation/21.y3r"]).unwrap();
        assert_eq!(rule.get("regulation_id"), Some(&yo3_proto::Value::U32Alt(21)));
        assert_eq!(rule.get("name_id"), Some(&yo3_proto::Value::text("23130")), "the name's text id, as text like the game's");
        let list = |k: &str| rule.get(k).and_then(yo3_proto::Value::as_bytes).unwrap().as_chunks::<2>().0.iter().map(|c| u16::from_be_bytes(*c)).collect::<Vec<_>>();
        assert_eq!(list("card0"), [12, 30], "Forbidden, with the anime-only card the server bans");
        assert_eq!(list("card1"), [10]);
        for lang in LANGUAGES {
            let texts = crate::parse_texts(&out[&format!("data/text/txttbl_{lang}.bin")]);
            assert_eq!(texts.get(&BANLIST_NAME_TEXT).map(String::as_str), Some("Goat"), "{lang}");
        }
        assert_eq!(Added::parse(&added.render()).unwrap(), added, "served and read back");
        // #146: with More Cards off, a printed added card joins Forbidden instead; a Token never.
        let cards = vec![quasar(3), AddedCard { cid: 31, a: 31 | 400 << 14 | 400 << 23, token: true, ..quasar(4) }];
        let more = Added { first_row: 3, cards, more_banned: true, banlists: added.banlists.clone(), ..Default::default() };
        let out: HashMap<String, Vec<u8>> = extend_files(|n| files.get(n).cloned(), &more).unwrap().into_iter().collect();
        let rule = yo3_proto::decode_file(&out["data/regulation/21.y3r"]).unwrap();
        let list = |k: &str| rule.get(k).and_then(yo3_proto::Value::as_bytes).unwrap().as_chunks::<2>().0.iter().map(|c| u16::from_be_bytes(*c)).collect::<Vec<_>>();
        assert_eq!(list("card0"), [12, 30], "the More card, not the Token");
        assert_eq!(Added::parse(&more.render()).unwrap(), more, "served and read back");
        // A banlist with other lists while More Cards are off: served in its place then.
        let mut season = added.banlists[0].clone();
        season.without_more = Some([vec![12], vec![], vec![10], vec![]]);
        let with = Added { banlists: vec![season], ..Default::default() };
        let off = Added::parse(&with.render_for(&Switches { legacy_boosters: false, future_boosters: false, ..Switches::ALL })).unwrap();
        assert_eq!((off.banlists[0].lists.clone(), off.banlists[0].without_more.clone()), ([vec![12], vec![], vec![10], vec![]], None));
        for one_on in [Switches::PRINTED, Switches::NONE.with(Group::FutureBoosters, true)] {
            assert_eq!(Added::parse(&with.render_for(&one_on)).unwrap().banlists[0].lists, [vec![12], vec![10], vec![], vec![]], "{one_on:?}");
        }
        // The groups a server has off ban their cards, and the cards needing them.
        let grouped = Added { off_groups: vec![Group::FutureBoosters], ..resolving() };
        assert_eq!(grouped.banned_cids().len(), 2, "101 and 102 (built on it), not 100");
    }

    #[test]
    fn an_id_below_the_games_lowest_grows_the_lookup_downward() {
        // 0x536FF0 takes the lookup's base from the rows' lowest id (less CARD_IntID's leading empty entries), so a card
        // under the game's lowest id (3900 in the game, 10 here) moves the base down: the table gains entries in front.
        let files = game();
        let low = AddedCard { cid: 7, a: 7 | 400 << 14, ..quasar(3) };
        let added = Added { first_row: 3, cards: vec![low], ..Default::default() };
        let out: HashMap<String, Vec<u8>> = extend_files(|n| files.get(n).cloned(), &added).unwrap().into_iter().collect();
        let intid = u16s(&out["data/bin#/CARD_IntID.bin"]);
        assert_eq!(intid, [3, 0, 0, 1, 0, 2], "id 7 first, then the game's ids 10-12 three entries on");
        let prop = &out["data/bin#/CARD_Prop.bin"];
        let parsed = CardDb::parse(prop, &out["data/bin#/CARD_Indx_E.bin"], &out["data/bin#/CARD_Name_E.bin"], &out["data/bin#/CARD_Desc_E.bin"]);
        assert_eq!(parsed.by_cid(7).map(|c| c.row), Some(3));
    }

    #[test]
    fn the_files_gain_the_row_in_every_table() {
        let files = game();
        let added = Added { first_row: 3, cards: vec![quasar(3)], ..Default::default() };
        let out: HashMap<String, Vec<u8>> = extend_files(|n| files.get(n).cloned(), &added).unwrap().into_iter().collect();
        let file = |n: &str| out[&format!("data/bin#/{n}.bin")].clone();
        assert_eq!(u32s(&file("CARD_Prop"))[6..], [added.cards[0].a, added.cards[0].b]);
        assert_eq!(file("CARD_Genre").len(), 32);
        // Id 30 is base 10 + 20: the lookup grows to it, the ids in between stay 0.
        let intid = u16s(&file("CARD_IntID"));
        assert_eq!((intid.len(), intid[20], intid[0], intid[2]), (21, 3, 1, 2));
        // The index gains the row and keeps its end entry; the names and texts follow.
        let index = u32s(&file("CARD_Indx_E"));
        assert_eq!(index.len(), 10);
        assert_eq!(name_at(&file("CARD_Name_E"), index[6]), "bravo");
        assert_eq!(crate::utf16z(&file("CARD_Desc_E")[index[7] as usize..]), "Text\rmore");
        assert_eq!(index[8] as usize, file("CARD_Name_E").len());
        assert_eq!(index[9] as usize, file("CARD_Desc_E").len());
        let parsed = CardDb::parse(&file("CARD_Prop"), &file("CARD_Indx_E"), &file("CARD_Name_E"), &file("CARD_Desc_E"));
        assert_eq!(parsed.by_cid(30).map(|c| (c.row, c.name.as_str(), c.atk, c.kind)), Some((3, "Bravo", 4000, 18)));
        assert_eq!(parsed.by_cid(12).map(|c| c.name.as_str()), Some("Charlie"), "the game's rows are untouched");
        // The readings have names only.
        assert_eq!(u32s(&file("CARD_Indx_R")).len(), 10);
        assert!(!out.contains_key("data/bin#/CARD_Desc_R.bin"));
        // Sort2 is alphabetical: Bravo between Alpha and Charlie; Sort gets it at the end.
        assert_eq!(u16s(&file("CARD_Sort2_E")), [0, 1, 3, 2]);
        assert_eq!(u16s(&file("CARD_Sort_E")), [0, 2, 1, 3]);
    }

    #[test]
    fn a_list_must_follow_the_game_and_parse_its_own_rendering() {
        let files = game();
        let wrong = Added { first_row: 5, cards: vec![quasar(5)], ..Default::default() };
        assert!(extend_files(|n| files.get(n).cloned(), &wrong).is_err(), "a gap after the game's rows");
        assert!(extend_files(|n| files.get(n).cloned(), &Added::default()).unwrap().is_empty());
        let added = Added { first_row: 3, cards: vec![quasar(3)], ..Default::default() };
        assert_eq!(Added::parse(&added.render()).unwrap(), added);
        assert_eq!(added.hash(), Added::parse(&added.render()).unwrap().hash());
        // A list whose figures use our own parts is keyed on their files too: a release that changes the doll's mesh
        // gets a new folder though no figure's spec changed. Without own parts the key is the list alone.
        let json = serde_json::to_string(&added).unwrap();
        assert_eq!(added.hash(), hash_of(&json, None));
        assert_ne!(hash_of(&json, Some(1)), hash_of(&json, Some(2)));
        let mut doll = added.clone();
        doll.npcs.push(AddedNpc { figure: Some("avatar:own:doll,hands=own:doll".into()), ..serde_json::from_str(r#"{"slot":25,"name":"N","help":"","series":0,"body":5,"levels":[]}"#).unwrap() });
        let json = serde_json::to_string(&doll).unwrap();
        assert_eq!(doll.hash(), hash_of(&json, Some(crate::figure::own_parts_fingerprint())));
        let mut skipped = added.clone();
        skipped.cards[0].row = 4;
        assert!(Added::parse(&skipped.render()).is_err());
        let mut db = CardDb::parse(&files["data/bin#/CARD_Prop.bin"], &files["data/bin#/CARD_Indx_E.bin"], &files["data/bin#/CARD_Name_E.bin"], &files["data/bin#/CARD_Desc_E.bin"]);
        db.add(&added).unwrap();
        assert_eq!(db.by_row(3).map(|c| (c.cid, c.extra_deck())), Some((30, true)), "a Synchro belongs in the Extra Deck");
        let mut fresh = CardDb::parse(&files["data/bin#/CARD_Prop.bin"], &files["data/bin#/CARD_Indx_E.bin"], &files["data/bin#/CARD_Name_E.bin"], &files["data/bin#/CARD_Desc_E.bin"]);
        assert!(fresh.add(&wrong).is_err(), "rows must start right after the game's");
        assert!(db.add(&added).is_err(), "a Konami id the table has already");
        // The tool's file: a stand-in card keeps its real Konami id beside the id the client knows (`cid`), and every card
        // a note; the server reads only what it needs, and an added Spell is a main-deck card.
        let file = r#"{"format":"yo3-added-cards","version":1,"first_row":3,"cards":[{"row":3,"cid":11,"passcode":12644061,"name":"Spell",
            "desc":"","a":11,"b":133224,"genre":0,"note":"","konami_id":17632}]}"#;
        let spell = Added::parse(file).unwrap();
        assert_eq!((spell.cards[0].cid, spell.cards[0].card().kind), (11, 13));
        let mut db = CardDb::parse(&files["data/bin#/CARD_Prop.bin"], &files["data/bin#/CARD_Indx_E.bin"], &files["data/bin#/CARD_Name_E.bin"], &files["data/bin#/CARD_Desc_E.bin"]);
        db.add(&spell).unwrap();
        assert_eq!(db.by_row(3).map(|c| (c.cid, c.extra_deck())), Some((11, false)));
    }

    fn npc(slot: u32) -> AddedNpc {
        AddedNpc { slot, name: format!("N{slot}"), help: "H".into(), series: 0, body: 3, figure: None, cutin_bg: None, ace: None, trump: None,
            levels: (0..3).map(|_| AddedNpcLevel { title: "T".into(), anime_title: None, classic_title: None, deck: vec![], extra: vec![], anime_deck: vec![], anime_extra: vec![], anime_waiting: vec![], classic_deck: vec![], classic_extra: vec![] }).collect(),
            lines: Default::default() }
    }

    #[test]
    fn game_npcs_anime_decks_take_the_games_slots_once_with_three_levels() {
        let level = GameNpcLevel { title: None, anime_title: None, classic_title: None, deck: vec![], extra: vec![], anime_deck: vec!["A".into()], anime_extra: vec![], anime_waiting: vec![], classic_deck: vec![], classic_extra: vec![] };
        let npc = |slot| GameNpc { slot, name: "N".into(), ace: None, trump: None, levels: vec![level.clone(); 3] };
        assert!(check_game_npcs(&[npc(0), npc(24)]).is_ok());
        assert!(check_game_npcs(&[npc(25)]).unwrap_err().contains("(0-24)"));
        assert!(check_game_npcs(&[npc(1), npc(1)]).unwrap_err().contains("twice"));
        assert!(check_game_npcs(&[GameNpc { levels: vec![], ..npc(2) }]).is_err());
        let extra_only = GameNpcLevel { extra: vec!["E".into()], ..level.clone() };
        assert!(check_game_npcs(&[GameNpc { levels: vec![level.clone(), level.clone(), extra_only], ..npc(3) }]).unwrap_err().contains("no printed deck"));
        let waiting = GameNpcLevel { title: None, anime_title: None, classic_title: None, deck: vec![], extra: vec![], anime_deck: vec!["Old".into(), "Old".into()], anime_extra: vec![],
            anime_waiting: vec![AnimeWaiting { card: "New".into(), instead: "Old".into() }], classic_deck: vec![], classic_extra: vec![] };
        assert_eq!(waiting.anime_cards(|n| n == "New").0, vec!["New".to_string(), "Old".into()]);
        assert_eq!(waiting.anime_cards(|_| false).0, vec!["Old".to_string(), "Old".into()]);
    }

    #[test]
    fn custom_npcs_take_slots_25_to_99_one_each() {
        assert!(check_npcs(&[npc(25), npc(42), npc(99)]).is_ok());
        for bad in [24, 100, 250] {
            assert!(check_npcs(&[npc(bad)]).unwrap_err().contains("(25-99)"), "slot {bad}");
        }
        assert!(check_npcs(&[npc(30), npc(30)]).unwrap_err().contains("another NPC's"));
        assert!(check_npcs(&[AddedNpc { body: 25, ..npc(26) }]).is_err());
        assert!(check_npcs(&[AddedNpc { levels: vec![], ..npc(26) }]).is_err());
        for (bg, ok) in [(Some(1), true), (Some(10), true), (Some(0), false), (Some(11), false), (None, true)] {
            assert_eq!(check_npcs(&[AddedNpc { cutin_bg: bg, ..npc(26) }]).is_ok(), ok, "{bg:?}");
        }
    }

    #[test]
    fn an_npcs_cache_entry_gives_back_its_files() {
        let files = vec![("data/model/np025/np025.mdl".to_string(), vec![1, 2, 3]), ("data/face/np025f0.png".to_string(), vec![])];
        assert_eq!(unpack(&pack(&files)), Some(files));
        assert_eq!(unpack(&pack(&[])), Some(vec![]));
        assert_eq!(unpack(&[9, 0, 0, 0]), None, "a cut entry is no entry");
    }

    #[test]
    fn a_custom_npcs_donor_file_names_its_body_then_its_own_cut_in_background() {
        // tools/mod/added-cards-logic.h `yo3_npc_donor` reads it: the donor, then the background when the NPC has one.
        let read = |name: &str| name.starts_with("data/model/np003").then(|| b"mesh .\\np0030.png".to_vec());
        let donor = |npc: AddedNpc| {
            let added = Added { npcs: vec![npc], ..Added::default() };
            let files = npc_files(&read, &added).unwrap();
            files.into_iter().find(|(n, _)| n.ends_with("donor.txt")).map(|(n, b)| (n, String::from_utf8(b).unwrap())).unwrap()
        };
        assert_eq!(donor(npc(42)), ("data/model/np042/donor.txt".into(), "3".into()));
        assert_eq!(donor(AddedNpc { cutin_bg: Some(7), ..npc(31) }), ("data/model/np031/donor.txt".into(), "3\n7".into()));
        let added = Added { npcs: vec![npc(100)], ..Added::default() };
        assert!(npc_files(&read, &added).is_err(), "no slot past 99");
    }


    /// The three lookups read `200000 + 2 * id` for every NPC: a game NPC's level says the deck of ours it plays, else its
    /// preset's title in the player's language, and the preset's recipe keeps its own name (text `0x5FB4 + 2 * id`).
    #[test]
    fn every_npc_deck_title_has_its_own_text() {
        assert_eq!((deck_title_text(120), deck_title_text(195), deck_title_text(419)), (200_240, 200_390, 200_838));
        let titles: Vec<u32> = npc(99).texts().into_iter().map(|(id, _)| id).filter(|&id| id >= 200_000).collect();
        assert_eq!(titles, [200_834, 200_836, 200_838], "slot 99's levels, ids 417-419");
        let level = |title: Option<&str>| GameNpcLevel { title: title.map(String::from), anime_title: None, classic_title: None, deck: vec![], extra: vec![],
            anime_deck: vec![], anime_extra: vec![], anime_waiting: vec![], classic_deck: vec![], classic_extra: vec![] };
        let added = Added { game_npcs: vec![GameNpc { slot: 1, name: "Seto Kaiba".into(), ace: None, trump: None,
            levels: vec![level(None), level(None), level(Some("Legacy of the White Dragon"))] }], ..Added::default() };
        let table = with_texts(&[0u8; 8], &[(24_746, "Roar"), (24_750, "Obelisk")]).unwrap();
        let out = text_files(&|name| name.ends_with("txttbl_E.bin").then(|| table.clone()), &added).unwrap();
        let texts = crate::parse_texts(&out[0].1);
        let text = |id: u32| texts.get(&id).map(String::as_str);
        assert_eq!((text(200_246), text(200_250)), (Some("Roar"), Some("Legacy of the White Dragon")));
        assert_eq!((text(24_746), text(24_750)), (Some("Roar"), Some("Obelisk")), "the recipes' names");
    }


    #[test]
    fn a_waiting_anime_card_plays_once_the_server_has_it() {
        let level = AddedNpcLevel { title: "T".into(), anime_title: None, classic_title: None, deck: vec![], extra: vec![],
            anime_deck: vec!["A".into(), "Stand-in".into(), "Stand-in".into()], anime_extra: vec!["Fusion".into()],
            anime_waiting: vec![AnimeWaiting { card: "New".into(), instead: "Stand-in".into() },
                AnimeWaiting { card: "New Fusion".into(), instead: "Fusion".into() },
                AnimeWaiting { card: "Later".into(), instead: "A".into() }], classic_deck: vec![], classic_extra: vec![] };
        let (main, extra) = level.anime_cards(|n| n != "Later");
        assert_eq!(main, ["A", "New", "Stand-in"], "one copy replaced, the card not yet known waits");
        assert_eq!(extra, ["New Fusion"]);
        assert_eq!(level.anime_cards(|_| false), (level.anime_deck.clone(), level.anime_extra.clone()));
    }


    fn hair() -> AddedAvatarItem {
        AddedAvatarItem { id: 50, name: "Azure Spiky Hair".into(), text_id: 26900, category: 1, kind: 1, style: FREE_HAIR_STYLE, sub: 1,
            model: "mh900".into(), texture: "mh9000".into(), from_model: "mh030".into(), from_texture: "mh0300".into(), hue: 180 }
    }

    fn png(rgba: [u8; 4]) -> Vec<u8> {
        let mut out = vec![];
        let mut encoder = png::Encoder::new(&mut out, 2, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().unwrap().write_image_data(&[rgba, [90, 90, 90, 255]].concat()).unwrap();
        out
    }

    fn pixels(png_bytes: &[u8]) -> Vec<u8> {
        let mut reader = png::Decoder::new(png_bytes).read_info().unwrap();
        let mut buf = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).unwrap();
        buf[..info.buffer_size()].to_vec()
    }

    #[test]
    fn avatar_items_are_checked() {
        assert!(check_avatar_items(&[hair()]).is_ok());
        for bad in [
            AddedAvatarItem { id: AVATAR_IDS, ..hair() },                // the client's tables stop below 0x4FA
            AddedAvatarItem { category: 6, ..hair() },                    // only men's hair
            AddedAvatarItem { style: 33, ..hair() },                      // the men's hair window is 0-32
            AddedAvatarItem { text_id: 26000, ..hair() },                 // a text of the game's
            AddedAvatarItem { model: "../x".into(), ..hair() },           // not a file stem
            AddedAvatarItem { hue: 181, ..hair() },
        ] {
            assert!(check_avatar_items(&[bad]).is_err());
        }
        let disk = AddedAvatarItem { id: 51, text_id: 26901, category: 8, style: 108, from_model: "dd001".into(), from_texture: "dd0010".into(), ..hair() };
        assert!(check_avatar_items(&[hair(), disk.clone()]).is_ok());
        for bad in [AddedAvatarItem { style: 107, ..disk.clone() }, AddedAvatarItem { style: 256, ..disk.clone() }, AddedAvatarItem { kind: 3, ..disk.clone() },
                    AddedAvatarItem { kind: 2, ..hair() }] {
            assert!(check_avatar_items(&[bad]).is_err());
        }
        let twin = AddedAvatarItem { id: 51, text_id: 26901, ..hair() }; // the same style
        assert!(check_avatar_items(&[hair(), twin]).is_err());
    }

    #[test]
    fn hair_and_clothes_take_the_sexs_own_new_styles() {
        let item = |category, kind, style| AddedAvatarItem { id: 60, text_id: 26910, category, kind, style, ..hair() };
        for (category, kind, style) in [(1, 1, 64), (1, 1, 127), (1, 2, 128), (1, 2, 191), (6, 1, 109), (6, 1, 172), (6, 2, 173), (6, 2, 236), (7, 1, 7), (7, 1, 38), (7, 2, 39), (7, 2, 71), (8, 1, 255), (8, 2, 200), (4, 1, 17), (4, 1, 55), (4, 2, 56), (4, 2, 95), (5, 1, 5), (5, 1, 25), (5, 2, 26), (5, 2, 47), (2, 1, 55), (2, 1, 86), (2, 2, 87), (2, 2, 118), (9, 1, 119), (9, 1, 150), (9, 2, 151), (9, 2, 183)] {
            assert!(check_avatar_items(&[item(category, kind, style)]).is_ok(), "{category} {kind} {style}");
        }
        for (category, kind, style) in [(1, 1, 128), (1, 2, 127), (1, 2, 63), (1, 1, 192), (1, 1, 20), (6, 1, 173), (6, 2, 172), (6, 1, 108), (6, 2, 237), (6, 3, 120), (7, 1, 6), (7, 1, 39), (7, 2, 38), (7, 2, 72), (8, 1, 256), (4, 1, 16), (4, 1, 56), (4, 2, 55), (4, 2, 96), (5, 1, 4), (5, 1, 26), (5, 2, 25), (5, 2, 48), (2, 1, 54), (2, 1, 87), (2, 2, 86), (2, 2, 119), (9, 1, 118), (9, 1, 151), (9, 2, 150), (9, 2, 184)] {
            assert!(check_avatar_items(&[item(category, kind, style)]).is_err(), "{category} {kind} {style}");
        }
    }

    fn dartz() -> Added {
        let item = |id, category, style, from: &str| AddedAvatarItem { id, name: format!("Dartz {id}"), text_id: 26910 + u32::from(id), category, style, kind: 1,
            model: format!("{}{id}", &from[..2]), texture: format!("{}{id}0", &from[..2]), from_model: from.into(), from_texture: format!("{from}0"), ..hair() };
        Added {
            avatar_items: vec![item(56, 1, 65, "mh040"), item(57, 6, 110, "mb012"), item(58, 8, 109, "dd004")],
            character_sets: vec![CharacterSet { name: "dartz".into(), title: "Dartz".into(), kind: 1, items: vec![56, 57, 58], face: Some("mf041".into()), skin: Some(1), eyes: None }],
            ..Default::default()
        }
    }

    #[test]
    fn a_character_sets_accessory_and_glasses_are_worn_by_its_figure() {
        let mut added = dartz();
        let item = |id, category, style, from: &str| AddedAvatarItem { id, name: format!("Dartz {id}"), text_id: 26910 + u32::from(id), category, style, kind: 1,
            model: format!("{}{id}", &from[..2]), texture: format!("{}{id}0", &from[..2]), from_model: from.into(), from_texture: format!("{from}0"), ..hair() };
        added.avatar_items.extend([item(60, 2, 55, "ma002"), item(61, 9, 119, "gl001")]);
        added.character_sets[0].items = vec![56, 57, 60, 61, 58];
        assert!(check_character_sets(&added).is_ok());
        assert_eq!(expand_sets("avatar:set=dartz", &added).unwrap(), "avatar:mf041,mh56+mh560,mb57+mb570,ma60+ma600,gl61+gl610,disk=dd58+dd580,skin=1");
    }

    #[test]
    fn a_character_set_is_checked_and_written_out_as_a_figure() {
        let added = dartz();
        assert!(check_character_sets(&added).is_ok());
        // the face, then the hair, clothes and disk as the new items' own files, skin
        assert_eq!(expand_sets("avatar:set=dartz,scale=0.95", &added).unwrap(), "avatar:mf041,mh56+mh560,mb57+mb570,disk=dd58+dd580,skin=1,scale=0.95");
        assert_eq!(expand_sets("avatar:mh001,mf001,mb001", &added).unwrap(), "avatar:mh001,mf001,mb001", "no set: unchanged");
        assert_eq!(expand_sets("mannequin", &added).unwrap(), "mannequin");
        assert!(expand_sets("avatar:set=nobody", &added).is_err());
        let women = Added { character_sets: vec![CharacterSet { face: None, skin: None, kind: 2, items: vec![], ..added.character_sets[0].clone() }], ..added.clone() };
        assert_eq!(expand_sets("avatar:set=dartz", &women).unwrap(), "avatar:ff000", "a women's set takes the women's face");
        for bad in [
            CharacterSet { name: "Dartz".into(), ..added.character_sets[0].clone() },
            CharacterSet { items: vec![56, 99], ..added.character_sets[0].clone() },       // an item that does not exist
            CharacterSet { kind: 2, ..added.character_sets[0].clone() },                      // men's items in a women's set
            CharacterSet { skin: Some(3), ..added.character_sets[0].clone() },
        ] {
            assert!(check_character_sets(&Added { character_sets: vec![bad], ..added.clone() }).is_err());
        }
        let twice = Added { character_sets: vec![added.character_sets[0].clone(), CharacterSet { name: "again".into(), ..added.character_sets[0].clone() }], ..added.clone() };
        assert!(check_character_sets(&twice).is_err(), "an item in two sets");
    }

    #[test]
    fn avatar_catalogue_rows_are_made_in_free_ids_only() {
        let mut catalogue = 4096u32.to_le_bytes().to_vec();
        catalogue.extend(vec![0u8; 8 * 4096]);
        catalogue[4 + 8 * 7 + 3] = 1; // id 7 is the game's
        let out = with_avatar_catalogue(&catalogue, &[hair()]).unwrap();
        assert_eq!(&out[4 + 8 * 50..4 + 8 * 51], &[50, 0, 1, 1, 1, 0, 0x14, 0x69]); // id 50, sub 1, kind 1, category 1, text 26900
        assert_eq!(out.len(), catalogue.len());
        assert!(with_avatar_catalogue(&catalogue, &[AddedAvatarItem { id: 7, ..hair() }]).is_err());
        assert!(with_avatar_catalogue(&catalogue[..100], &[hair()]).is_err());
    }

    #[test]
    fn a_recolour_turns_the_hue_and_keeps_greys_and_alpha() {
        let orange = png([220, 160, 90, 200]);
        let same = pixels(&recolour_png(&orange, 0).unwrap());
        assert_eq!(same, [220, 160, 90, 200, 90, 90, 90, 255]);
        let blue = pixels(&recolour_png(&orange, 180).unwrap());
        assert!(blue[2] > blue[0] + 40, "orange turned half way round is bluish: {blue:?}");
        assert_eq!((blue[3], &blue[4..]), (200, &[90, 90, 90, 255][..])); // alpha and the grey stay
    }

    #[test]
    fn official_decks_are_recipes_with_a_catalogue_row_and_texts() {
        let mut files = game();
        let mut catalogue = 4096u32.to_le_bytes().to_vec();
        catalogue.extend(vec![0u8; 8 * 4096]);
        files.insert("data/extra/yo3pbininfo.bin".into(), catalogue);
        let mut recipe = yo3_proto::Message::deck();
        for (k, v) in [("deck_id", yo3_proto::Value::U32Alt(15)), ("deck_type", yo3_proto::Value::U32Alt(2)), ("name_id", yo3_proto::Value::text("24014")),
            ("main", yo3_proto::Value::Bin(vec![0, 1])), ("pbin_no", yo3_proto::Value::U32Alt(786))] {
            recipe.fields.push((k.into(), v));
        }
        files.insert("data/recipe/15.y3d".into(), yo3_proto::frame(&recipe.encode()));
        let empty = with_texts(&[0u8; 8], &[]).unwrap();
        for lang in LANGUAGES { files.insert(format!("data/text/txttbl_{lang}.bin"), empty.clone()); }
        let deck = OfficialDeck { slot: 3, name: "Blue-Eyes".into(), description: "Dragons.".into(), main: vec![7; 40], extra: vec![9], anime_of: None };
        let added = Added { official_decks: vec![deck.clone()], ..Default::default() };
        let read = |name: &str| files.get(name).cloned();
        let out: HashMap<String, Vec<u8>> = catalogue_file(&read, &added).unwrap().into_iter()
            .chain(official_deck_files(&read, &added).unwrap()).chain(text_files(&read, &added).unwrap()).collect();
        // The recipe: the template's other fields, the deck's id, texts, row and cards (rows big-endian, as the game's).
        let r = yo3_proto::decode_file(&out["data/recipe/903.y3d"]).unwrap();
        assert_eq!(r.get("deck_id").and_then(yo3_proto::Value::as_u32), Some(903));
        assert_eq!(r.get("deck_type").and_then(yo3_proto::Value::as_u32), Some(2));
        assert_eq!(r.get("pbin_no").and_then(yo3_proto::Value::as_u32), Some(3003));
        assert_eq!(r.get("name_id"), Some(&yo3_proto::Value::text("24206")));
        assert_eq!(r.get("discription_id"), Some(&yo3_proto::Value::text("24207")));
        assert_eq!(r.get("main"), Some(&yo3_proto::Value::Bin([0u8, 7].repeat(40))));
        assert_eq!(r.get("extra"), Some(&yo3_proto::Value::Bin(vec![0, 9])));
        // The catalogue row: kind 5, `a` the recipe id.
        let at = 4 + 8 * 3003;
        assert_eq!(&out["data/extra/yo3pbininfo.bin"][at..at + 8], &[0xBB, 0x0B, 0, 5, 0x87, 0x03, 0, 0]);
        // The texts in every language.
        let texts = crate::parse_texts(&out["data/text/txttbl_E.bin"]);
        assert_eq!((texts[&24206].as_str(), texts[&24207].as_str()), ("Blue-Eyes", "Dragons."));
        // A taken row, a slot twice, a short deck: refused.
        let mut taken = files["data/extra/yo3pbininfo.bin"].clone();
        taken[at + 3] = 1;
        assert!(with_recipe_catalogue(&taken, std::slice::from_ref(&deck)).unwrap_err().contains("not free"));
        assert!(check_official_decks(&[deck.clone(), deck.clone()]).is_err());
        assert!(check_official_decks(&[OfficialDeck { main: vec![7; 39], ..deck.clone() }]).is_err());
        let anime = OfficialDeck { slot: 4, anime_of: Some(3), ..deck.clone() };
        assert!(check_official_decks(&[deck.clone(), anime.clone()]).is_ok());
        assert!(check_official_decks(&[anime]).is_err(), "an anime list of no deck");
        assert!(catalogue_file(&read, &Added::default()).unwrap().is_empty());
    }

    #[test]
    fn avatar_files_are_the_games_copies_the_manifest_and_the_catalogue() {
        let mut files = game();
        let material = |textures: &[&str]| crate::mdl::Top::Material(b"hair".to_vec(), crate::mdl::Material {
            face: [0; 4], power: [0; 4], specular: [0; 3], emissive: [0; 3], textures: textures.iter().map(|t| t.as_bytes().to_vec()).collect() });
        files.insert("data/avatar/mh030.mdl".into(), crate::mdl::Model { items: vec![material(&[".\\\\mh0300.png", ".\\\\other.png"])] }.encode());
        files.insert("data/avatar/mh0300.png".into(), png([220, 160, 90, 255]));
        files.insert("data/avatar/other.png".into(), png([1, 2, 3, 255]));
        let mut catalogue = 4096u32.to_le_bytes().to_vec();
        catalogue.extend(vec![0u8; 8 * 4096]);
        files.insert("data/extra/yo3pbininfo.bin".into(), catalogue);
        let added = Added { avatar_items: vec![hair()], ..Default::default() };
        let out: HashMap<String, Vec<u8>> = avatar_files(&|name| files.get(name).cloned(), &added).unwrap().into_iter().collect();
        // The copy names the new texture in the source's place, and any other texture it names comes along.
        let model = crate::mdl::Model::parse(&out["data/avatar/mh900.mdl"]).unwrap();
        let [crate::mdl::Top::Material(_, m)] = &model.items[..] else { panic!("one material") };
        assert_eq!(m.textures, [b".\\\\mh9000.png".to_vec(), b".\\\\other.png".to_vec()]);
        assert!(out.contains_key("data/avatar/other.png"));
        assert!(out["data/avatar/mh9000.png"].starts_with(&[0x89, b'P', b'N', b'G']));
        assert_eq!(String::from_utf8_lossy(&out["data/avatar/items.txt"]).lines().last(), Some("item 50 1 21 mh900 mh9000"));
        let catalogue: HashMap<String, Vec<u8>> = catalogue_file(&|name| files.get(name).cloned(), &added).unwrap().into_iter().collect();
        assert_eq!(catalogue["data/extra/yo3pbininfo.bin"][4 + 8 * 50 + 3], 1);
        assert!(avatar_files(&|_| None, &added).is_err(), "a game without the part's files");
        assert!(avatar_files(&|_| None, &Added::default()).unwrap().is_empty());
        // The names go into every language's texts.
        let empty = with_texts(&[0u8; 8], &[]).unwrap();
        for lang in LANGUAGES { files.insert(format!("data/text/txttbl_{lang}.bin"), empty.clone()); }
        let texts = text_files(&|name| files.get(name).cloned(), &added).unwrap();
        assert_eq!(texts.len(), LANGUAGES.len());
        assert!(texts.iter().all(|(_, table)| crate::parse_texts(table).get(&26900).map(String::as_str) == Some("Azure Spiky Hair")));
    }

    #[test]
    fn the_activation_message_descriptions_tell_of_the_chain_stop_in_every_language() {
        // DUEL OPTIONS' Activation Message describes each option (UI texts 13145-13147); the launcher's copy of the text
        // tables adds the three quick clicks that stop at the next chain chance (tools/mod/chain-stop.h), after the
        // game's own words, whatever the server adds or not.
        let mut files: HashMap<String, Vec<u8>> = HashMap::new();
        for lang in LANGUAGES {
            let game: Vec<(u32, String)> = ACTIVATION_MESSAGE_TEXTS.iter().map(|id| (*id, format!("{lang} option {id}"))).collect();
            let game: Vec<(u32, &str)> = game.iter().map(|(id, t)| (*id, t.as_str())).collect();
            files.insert(format!("data/text/txttbl_{lang}.bin"), with_texts(&[0u8; 8], &game).unwrap());
        }
        let out: HashMap<String, Vec<u8>> = text_files(&|name| files.get(name).cloned(), &Added::default()).unwrap().into_iter().collect();
        assert_eq!(out.len(), LANGUAGES.len());
        for lang in LANGUAGES {
            let texts = crate::parse_texts(&out[&format!("data/text/txttbl_{lang}.bin")]);
            for id in ACTIVATION_MESSAGE_TEXTS {
                assert_eq!(texts[&id], format!("{lang} option {id}\n\n{}", chain_stop_help(lang)), "{lang} {id}");
            }
        }
        assert!(chain_stop_help("E").contains("three times quickly"));

        // "There are no valid Decks available." says how to learn why, in each language.
        for lang in LANGUAGES {
            let game = [(NO_VALID_DECKS_TEXT, "None valid")];
            files.insert(format!("data/text/txttbl_{lang}.bin"), with_texts(&[0u8; 8], &game).unwrap());
        }
        let out: HashMap<String, Vec<u8>> = text_files(&|name| files.get(name).cloned(), &Added::default()).unwrap().into_iter().collect();
        for lang in LANGUAGES {
            let texts = crate::parse_texts(&out[&format!("data/text/txttbl_{lang}.bin")]);
            assert_eq!(texts[&NO_VALID_DECKS_TEXT], format!("None valid\n{}", no_valid_decks_help(lang)));
            assert!(no_valid_decks_help(lang).contains("!deck"), "{lang}");
        }
        assert!(text_files(&|_| None, &Added::default()).unwrap().is_empty(), "no game tables: nothing to write");
    }

    #[test]
    fn an_item_made_in_blender_takes_its_own_part_for_its_source_and_needs_no_game_part() {
        // `own:dartz_hair` is a part of ours in assets/parts: the item's model is a copy of it naming the item's texture, the
        // texture its picture; only the catalogue comes from the game.
        let mut catalogue = 4096u32.to_le_bytes().to_vec();
        catalogue.extend(vec![0u8; 8 * 4096]);
        let item = AddedAvatarItem { from_model: "own:dartz_hair".into(), from_texture: "dartz_hair".into(), hue: 0, ..hair() };
        let added = Added { avatar_items: vec![item], ..Default::default() };
        assert!(check_avatar_items(&added.avatar_items).is_ok());
        let read = |name: &str| (name == "data/extra/yo3pbininfo.bin").then(|| catalogue.clone());
        let out: HashMap<String, Vec<u8>> = avatar_files(&read, &added).unwrap().into_iter().collect();
        let model = crate::mdl::Model::parse(&out["data/avatar/mh900.mdl"]).unwrap();
        let named: Vec<Vec<u8>> = model.items.iter().filter_map(|i| if let crate::mdl::Top::Material(_, m) = i { Some(m.textures.clone()) } else { None }).flatten().collect();
        assert_eq!(named, [b".\\\\mh9000.png".to_vec()], "the copy names the item's own texture");
        assert!(out["data/avatar/mh9000.png"].starts_with(&[0x89, b'P', b'N', b'G']));
        let missing = AddedAvatarItem { from_model: "own:nobody".into(), ..added.avatar_items[0].clone() };
        assert!(avatar_files(&read, &Added { avatar_items: vec![missing], ..Default::default() }).is_err(), "no such part of ours");
        let bad = AddedAvatarItem { from_model: "own:bad name".into(), ..added.avatar_items[0].clone() };
        assert!(check_avatar_items(&[bad]).is_err());
    }

    /// The map's "coming soon" card is the owner's picture at twice the 150 by 218 the note shows it at.
    #[test]
    fn the_coming_soon_card_is_twice_its_size_on_the_map() {
        let info = png::Decoder::new(MAP_PICTURES[0].1).read_info().unwrap().info().clone();
        assert_eq!((info.width, info.height), (300, 435));
    }

    /// Every picture of ours the connection DLL and the map's movie name is one the launcher writes.
    #[test]
    fn the_pictures_named_by_the_dll_are_shipped_issue_97() {
        // Read when it runs, not embedded: the server's image builds without the DLL's sources (deploy/Dockerfile.server).
        let sources = ["tag-duel.h", "flash/tag-hall/frame_1/DoAction.as"].map(|file| {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/mod").join(file);
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        });
        let named: Vec<&str> = sources.iter().flat_map(|s| s.split("yo3_").skip(1)).filter_map(|s| s.split('"').next()?.strip_suffix(".png")).collect();
        assert!(named.len() >= 4, "{named:?}");
        for name in named {
            assert!(TAG_TEAM_PICTURES.iter().chain(&MAP_PICTURES).any(|(shipped, _)| *shipped == name), "yo3_{name}.png isn't written beside the game");
        }
    }

    /// The team screen's pictures (#97) are transparent PNGs at the frame's 1x, the sizes the screen lays them out by.
    #[test]
    fn the_team_screens_pictures_have_their_sizes_and_colours_issue_97() {
        // The order ribbons, YOU, the silhouette, VS, the people's portraits (opaque, as the game's own faces fill their
        // frame), then the drawn plates: a header a team, with its words and blank, and the main button's sixteen.
        use png::ColorType::{Rgb, Rgba};
        let mut expected = vec![(72, 28, Rgba), (72, 28, Rgba), (60, 24, Rgba), (110, 110, Rgba), (160, 88, Rgba),
            (128, 128, Rgb), (128, 128, Rgb), (250, 34, Rgba), (250, 34, Rgba), (250, 34, Rgba), (250, 34, Rgba)];
        expected.resize(TAG_TEAM_PICTURES.len(), (340, 62, Rgba));
        for ((name, png), expected) in TAG_TEAM_PICTURES.iter().zip(expected) {
            let info = png::Decoder::new(*png).read_info().unwrap().info().clone();
            assert_eq!((info.width, info.height, info.color_type), expected, "{name}");
        }
    }
}
