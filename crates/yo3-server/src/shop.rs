//! The shop's stock (shopmain.cpp): booster packs and structure decks from the client's own pack and recipe files,
//! what a pack holds, and the presents bought goods arrive as (PresentWindow).
use yo3_proto::{Message, Value};

/// BOOSTERPASS Points a pack costs, and the most one purchase may take (item_cost, item_max; **guess**: the
/// original prices are unknown).
pub const PACK_COST: u32 = 100;
pub const PACK_MAX: u32 = 10;
/// The same for a structure deck (**guess**), sold under DECK_SALE + its deck id since pack and deck ids overlap.
pub const DECK_COST: u32 = 500;
pub const DECK_MAX: u32 = 3;
pub const DECK_SALE: u32 = 20000;
/// Protectors and avatar items, one of each a player (**guess** prices), sold under ITEM_SALE + their pbin id.
pub const PROTECTOR_COST: u32 = 200;
pub const AVATAR_ITEM_COST: u32 = 100;
pub const ITEM_SALE: u32 = 30000;
/// The shelf types: a protector (AddProtector), an avatar item (any type above 2 hides once owned).
const PROTECTOR: u32 = 6;
const AVATAR_ITEM: u32 = 3;
/// Shelf dates for goods without a file of their own.
const ITEM_DATE: &str = "2010-03-23 00:00:00";
/// A card a pack gives is, one time in this many, another artwork of the card instead (#19; **guess**: the original's
/// odds are unknown), when the card has an artwork no pack or free deck gives.
pub const ALT_ART_ODDS: u32 = 20;
/// A pack holds this many cards of its first rarity tier, then one of a higher tier (**guess**).
const COMMONS: usize = 4;
/// Card exchange (Blister's "Trade Card"): the client's exchange pools are its pack files 264-268 (pack_type 4), one
/// per run of the first booster packs (1-14, 15-23, 24-32, 33-40, 41-48), and a card of one costs this many of the
/// player's own cards (item_cost, "Cards Required:"; **guess**: the original costs are unknown).
pub const EXCHANGE_POOLS: std::ops::RangeInclusive<u32> = 264..=268;
pub const EXCHANGE_COST: u32 = 10;
/// One more pool (#19): the client's "card list" pack file 232 (`pack_type` 3, 4,110 cards), the nearest the client has to
/// a list of cards to trade for beyond those five; it holds 435 of the cards the packs never give for keeps.
pub const EXTRA_POOL: u32 = 232;
/// The exchange's item_type: Purchase Pack shelves 0 and 3 (packs), 1 and 4 (decks), 6 (protectors), 10 and 11, and
/// leaves any other out (0x48E240). 2 is one it leaves out (**guess**: the original's value is unknown).
const EXCHANGE_TYPE: u32 = 2;
/// Shop rental: the client lists the cards of its pack file 10000 to pick from, and the server sets the offer, "You
/// can borrow %d cards for %dBP for %d days." (**guess**: a pack's price, for a week).
pub const RENTAL_POOL: u32 = 10000;
pub const RENTAL_CARDS: u32 = 5;
pub const RENTAL_BP: u32 = 100;
pub const RENTAL_DAYS: u32 = 7;

/// The BP a duel's result (1 won, 2 lost, 3 draw) pays into the player's account. The original's duels paid none (no
/// reply after a duel sets the client's BP); a server choice, so friends can keep buying packs.
pub fn duel_bp(result: u32) -> u32 {
    match result {
        1 => 100,
        3 => 50,
        _ => 30,
    }
}

/// The other artworks of cards (CARD_Prop row -> the rows of its card no pack gives) and the odds of one coming up in
/// place of the card pulled: one in `odds` (0 never, 1 always).
#[derive(Clone, Debug)]
pub struct Arts {
    pub alts: std::collections::HashMap<u16, Vec<u16>>,
    pub odds: u32,
}

impl Default for Arts {
    fn default() -> Arts {
        Arts { alts: Default::default(), odds: ALT_ART_ODDS }
    }
}

impl Arts {
    /// The card that comes up for a pulled `row`: usually itself, rarely another artwork of the card.
    pub fn pull(&self, row: u16, rng: &mut u64) -> u16 {
        let Some(alts) = self.alts.get(&row).filter(|a| !a.is_empty() && self.odds > 0) else { return row };
        if !crate::duel::next(rng).is_multiple_of(u64::from(self.odds)) {
            return row;
        }
        alts[(crate::duel::next(rng) % alts.len() as u64) as usize]
    }
}

/// A pack on sale: its id (the client's pack file, which gives the name, description and image), its dates, and its
/// cards (CARD_Prop rows) by rarity tier.
#[derive(Clone, Debug)]
pub struct ShopPack {
    pub id: u32,
    pub released: String,
    pub modified: String,
    pub tiers: Vec<Vec<u16>>,
}

/// A structure deck on sale: its dates and the deck itself, whose id is its preset deck (the client's recipe file,
/// which gives the shelf its name, description and art) and whose name (from the client's text table) it takes in a
/// buyer's deck list.
#[derive(Clone, Debug)]
pub struct ShopDeck {
    pub released: String,
    pub modified: String,
    pub deck: crate::front::Deck,
    /// The recipe's item (pbin_no): its bit puts the bought deck on Load Deck's Official tab.
    pub item: Option<u16>,
}

/// A booster pack's cards for players to read before buying (#73: the `packs` page and the `pack` chat command): its id,
/// name, description (the shop's) and each rarity tier's card names (in [`tiers`]' order, a name once per tier, sorted).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackList {
    pub id: u32,
    pub name: String,
    pub about: String,
    pub tiers: Vec<Vec<String>>,
    /// A Special Pack (#137): its own price and odds, its five tiers there even when empty.
    pub special: Option<Special>,
}

/// How a listed Special Pack deals its cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Special {
    pub cost: u32,
    pub all_rare: bool,
}

impl PackList {
    /// BP it costs, `pack_cost` for a booster pack.
    pub fn price(&self, pack_cost: u32) -> u32 { self.special.map_or(pack_cost, |s| s.cost) }

    /// How often a tier's cards come, in words.
    pub fn odds(&self, tier: usize) -> String {
        match self.special {
            Some(s) if tier == 0 => if s.all_rare { "never" } else { "four cards of every pack" }.into(),
            Some(s) => format!("{} {}% of the time", if s.all_rare { "each card" } else { "the fifth card" },
                yo3_data::added::SPECIAL_ODDS.get(tier - 1).copied().unwrap_or(0)),
            None if tier == 0 && self.tiers.len() == 1 => "all five cards of a pack".into(),
            None if tier == 0 => "four cards of every pack".into(),
            None => format!("the fifth card {}% of the time", fifth_card_chances(self.tiers.len()).get(tier - 1).copied().unwrap_or(0)),
        }
    }
}

/// The booster packs' lists and those of the Special Packs on sale now, with their cards in play (the Packs pages and
/// the `pack` command).
pub fn lists_now(world: &crate::front::World) -> Vec<PackList> {
    let now = world.settings.now();
    let name_of = |row: u16| world.cards.get(&row).and_then(|c| world.card_names.get(&c.cid)).cloned();
    let special = special_packs(world).into_iter().map(|p| PackList { special: Some(Special { cost: now.shop.special_pack_cost, all_rare: p.all_rare }),
        ..PackList::new(p.id, p.name.clone(), p.about.clone(), &p.in_play(world, &now.cards), name_of) });
    special.chain(world.pack_lists.iter().cloned()).collect()
}

/// Where the Special Packs on sale now give their cards, for `where`.
pub fn special_sources(world: &crate::front::World) -> Vec<crate::sources::CardSource> {
    let switches = world.settings.now().cards;
    special_packs(world).into_iter().map(|p| crate::sources::CardSource { kind: crate::sources::Kind::Pack,
        name: yo3_proto::said!("the {0} (Blister's Special Packs)", p.name.to_string()),
        cards: p.in_play(world, &switches).iter().flatten().filter_map(|r| world.cards.get(r).map(|c| c.cid)).collect() }).collect()
}

impl PackList {
    /// A pack's list from its tiers of CARD_Prop rows and each row's card name (a row without a name is left out).
    pub fn new(id: u32, name: String, about: String, tiers: &[Vec<u16>], name_of: impl Fn(u16) -> Option<String>) -> PackList {
        let tiers = tiers.iter().map(|tier| {
            let mut names: Vec<String> = tier.iter().filter_map(|&row| name_of(row)).collect();
            names.sort_by_key(|n| n.to_lowercase());
            names.dedup();
            names
        }).collect();
        PackList { id, name, about, tiers, special: None }
    }
}

/// The rarity names of a pack's tiers (**guess**: the OCG's, [`tiers`]).
pub fn rarity(tier: usize, tiers: usize) -> String {
    const NAMES: [&str; 6] = ["Common", "Rare", "Super Rare", "Ultra Rare", "Secret Rare", "Ultimate Rare"];
    match NAMES.get(tier) { Some(name) if tiers <= NAMES.len() => (*name).to_string(), _ => format!("Rarity {}", tier + 1) }
}

/// What a pack gives, as [`open`] deals it: four of its first tier, then one of a higher tier, each half as likely
/// as the one below it. A tier's chance of being the fifth card, in whole percent.
pub fn fifth_card_chances(tiers: usize) -> Vec<u32> {
    let higher = tiers.saturating_sub(1) as u32;
    let total = (1u32 << higher) - 1;
    (0..higher).map(|i| ((1u32 << (higher - 1 - i)) * 100 + total / 2) / total.max(1)).collect()
}

/// An exchange pool: its id (the client's pack file, which the client expands into one card per row), dates and cards.
#[derive(Clone, Debug)]
pub struct ExchangePool {
    pub id: u32,
    pub released: String,
    pub modified: String,
    pub cards: Vec<u16>,
}

/// The Anime Collection: the anime-only cards, on the shelf only while the server has anime cards on.
pub const ANIME_PACK: u32 = yo3_data::added::ANIME_PACK;

/// A pack of printed cards the game never had (`yo3_data::added::PRINTED_PACKS`): sold like a booster pack.
pub fn added_pack(id: u32) -> bool {
    yo3_data::added::PRINTED_PACKS.iter().any(|p| p.id == id)
}

/// The Anime Collection's price by default (`anime-pack-cost`): three booster packs', as it is the only way to the
/// anime-only cards (no shop rental, no Trade Card).
pub const ANIME_PACK_COST: u32 = 300;

/// A pack's price: the Anime Collection's own, every other booster pack's `pack-cost`.
pub fn pack_price(pack: &ShopPack, shop: &crate::settings::Shop) -> u32 {
    if pack.id == ANIME_PACK { shop.anime_pack_cost } else { shop.pack_cost }
}

/// The rows of `pack` out of play with `switches` (added cards whose groups are off): it no longer deals them.
pub fn out_of_play(world: &crate::front::World, pack: &ShopPack, switches: &yo3_data::added::Switches) -> Vec<u16> {
    pack.tiers.iter().flatten().copied().filter(|r| world.added.card(*r).is_some_and(|c| !c.in_play(switches))).collect()
}

/// Whether `pack` is on sale with `switches`: every booster pack of the game's, and a pack of added cards (the Anime
/// Collection, the packs of printed cards) while some of its cards are in play; it deals only those then. The client has
/// no sold-out state, so a pack with none leaves the shelf.
pub fn on_sale(world: &crate::front::World, pack: &ShopPack, switches: &yo3_data::added::Switches) -> bool {
    match pack.id {
        ANIME_PACK if !switches.any_episodes() => return false,
        id if added_pack(id) && switches.no_boosters() => return false,
        id if id != ANIME_PACK && !added_pack(id) => return true,
        _ => {}
    }
    let out = out_of_play(world, pack, switches);
    pack.tiers.iter().flatten().any(|r| !out.contains(r))
}

/// A Special Pack of ours on Blister's Purchase Special Packs (#137): `yo3_data::added::SPECIAL_PACKS`' entry with its
/// cards by rarity, Common to Secret Rare, some tiers empty.
#[derive(Clone, Debug)]
pub struct SpecialPack {
    pub id: u32,
    pub name: String,
    pub about: String,
    pub name_text: u32,
    pub desc_text: u32,
    pub image: String,
    /// Every card is Rare or better (else the first four are Commons).
    pub all_rare: bool,
    /// A booster pack of the player's choice comes with it ([`bonus_pack`]).
    pub bonus: bool,
    pub tiers: [Vec<u16>; 5],
}

/// A Special Pack's price by default (`special-pack-cost`): twice a booster pack's.
pub const SPECIAL_PACK_COST: u32 = 200;
/// The end of sale a Special Pack names, far away: the client reads one (`0x485A00`) and we rotate none yet.
const SPECIAL_END: &str = "2037-12-31 23:59:59";

impl SpecialPack {
    /// Its tiers with only the cards in play now: the added cards of the groups that are off left out.
    pub fn in_play(&self, world: &crate::front::World, switches: &yo3_data::added::Switches) -> [Vec<u16>; 5] {
        self.tiers.clone().map(|tier| tier.into_iter().filter(|r| world.added.card(*r).is_none_or(|c| c.in_play(switches))).collect())
    }

    /// Whether those tiers fill a pack: a rarer card, and Commons for a pack that deals them.
    pub fn sellable(&self, tiers: &[Vec<u16>; 5]) -> bool {
        tiers[1..].iter().any(|t| !t.is_empty()) && (self.all_rare || !tiers[0].is_empty())
    }
}

/// The Special Packs on sale now: none while the host has them off, nor one with no cards in play.
pub fn special_packs(world: &crate::front::World) -> Vec<&SpecialPack> {
    let now = world.settings.now();
    if !now.shop.special_packs { return vec![] }
    world.special_packs.iter().filter(|p| p.sellable(&p.in_play(world, &now.cards))).collect()
}

/// A rarer card's tier (1 Rare to 4 Secret Rare) at `yo3_data::added::SPECIAL_ODDS`: a tier with no cards gives its
/// share to the next one down that has some, else to the next one up.
fn special_tier(tiers: &[Vec<u16>; 5], rng: &mut u64) -> Option<usize> {
    let mut roll = (crate::duel::next(rng) % 100) as u32;
    let mut at = 1;
    for (i, share) in yo3_data::added::SPECIAL_ODDS.into_iter().enumerate() {
        at = i + 1;
        if roll < share { break }
        roll -= share;
    }
    (1..=at).rev().chain(at + 1..5).find(|&t| !tiers[t].is_empty())
}

/// The five cards of a Special Pack: four Commons and a rarer card, or five rarer cards. None comes twice while its tier
/// has others left.
pub fn open_special(tiers: &[Vec<u16>; 5], all_rare: bool, arts: &Arts, rng: &mut u64) -> Vec<u16> {
    let mut rows: Vec<u16> = vec![];
    for i in 0..=COMMONS {
        let Some(tier) = (if all_rare || i == COMMONS { special_tier(tiers, rng) } else { Some(0) }) else { break };
        let fresh: Vec<u16> = tiers[tier].iter().copied().filter(|r| !rows.contains(r)).collect();
        let from = if fresh.is_empty() { &tiers[tier] } else { &fresh };
        if from.is_empty() { break }
        rows.push(from[(crate::duel::next(rng) % from.len() as u64) as usize]);
    }
    rows.into_iter().map(|row| arts.pull(row, rng)).collect()
}

/// A Special Pack on Blister's list (a 0x1C2E item, read by 0x4861E0): the item itself carries the name, description and
/// picture. `item_type` 0 goes straight to the purchase, 7 opens the bonus chooser first ([`bonus_pack`]); `number` 0 takes `name_id` as
/// it is (above 0 it fills a "%d" in the name and shows the numbered anniversary picture).
pub fn special_item(pack: &SpecialPack, cost: u32) -> Message {
    Message::record()
        .with("item_type", Value::U32(if pack.bonus { 7 } else { 0 }))
        .with("item_id", Value::U32(pack.id))
        .with("item_cost", Value::U32(cost))
        .with("item_max", Value::U32(PACK_MAX))
        .with("sale_id", Value::U32(pack.id))
        .with("sale", Value::U32(0))
        .with("item_trade", Value::U32(0))
        .with("modified", Value::text(ITEM_DATE))
        .with("rel_time", Value::text(ITEM_DATE))
        .with("item_img", Value::text(&pack.image))
        .with("end_time", Value::text(SPECIAL_END))
        .with("name_id", Value::U32(pack.name_text))
        .with("number", Value::U32(0))
        .with("discription_id", Value::U32(pack.desc_text))
}

/// The booster pack picked as a Special Pack's bonus: the client's chooser (`sppac_tokuten` in shop.swf) lists the whole
/// Booster Packs shelf and sends the picked one's `sale_id` as `ex_pack` (0x490081). Any pack on sale but the Anime
/// Collection, whose own price is above a Special Pack's.
pub fn bonus_pack(world: &crate::front::World, sale_id: u32) -> Option<Goods<'_>> {
    if sale_id == ANIME_PACK { return None }
    Goods::find(world, sale_id).filter(|g| matches!(g, Goods::Pack(..)))
}

/// What a sale id sells.
pub enum Goods<'a> {
    /// A pack, with the rows it no longer deals now (its cards out of play).
    Pack(&'a ShopPack, Vec<u16>),
    /// A Special Pack, with its cards in play now.
    Special(&'a SpecialPack, [Vec<u16>; 5]),
    Deck(&'a ShopDeck),
    /// A protector or an avatar item (with its name text), by pbin id.
    Protector(u16),
    AvatarItem(u16, u16),
}

impl<'a> Goods<'a> {
    pub fn find(world: &'a crate::front::World, sale_id: u32) -> Option<Goods<'a>> {
        if let Some(pack) = world.packs.iter().find(|p| p.id == sale_id) {
            let now = world.settings.now();
            return on_sale(world, pack, &now.cards).then_some(Goods::Pack(pack, out_of_play(world, pack, &now.cards)));
        }
        if let Some(pack) = special_packs(world).into_iter().find(|p| p.id == sale_id) {
            return Some(Goods::Special(pack, pack.in_play(world, &world.settings.now().cards)));
        }
        let item = sale_id.checked_sub(ITEM_SALE).and_then(|id| u16::try_from(id).ok());
        if let Some(id) = item {
            if world.protectors.contains(&id) {
                return Some(Goods::Protector(id));
            }
            return world.avatar_items.iter().find(|(a, _)| *a == id).map(|&(id, name)| Goods::AvatarItem(id, name));
        }
        world.structure_decks.iter().chain(&world.recipe_decks).find(|d| Some(d.deck.id) == sale_id.checked_sub(DECK_SALE)).map(Goods::Deck)
    }

    /// Its price in BP (a pack's and a deck's are the host's settings) and the most one purchase may take.
    pub fn price(&self, shop: &crate::settings::Shop) -> (u32, u32) {
        match self {
            Goods::Pack(pack, _) => (pack_price(pack, shop), PACK_MAX),
            Goods::Special(..) => (shop.special_pack_cost, PACK_MAX),
            Goods::Deck(_) => (shop.deck_cost, DECK_MAX),
            Goods::Protector(_) => (PROTECTOR_COST, 1),
            Goods::AvatarItem(..) => (AVATAR_ITEM_COST, 1),
        }
    }

    /// The pbin id it gives the player, for an item.
    pub fn item(&self) -> Option<u16> {
        match self {
            Goods::Protector(id) | Goods::AvatarItem(id, _) => Some(*id),
            _ => None,
        }
    }

    /// One of it, as the present it arrives as: a pack opened now, the deck, or the item.
    pub fn take(&self, rng: &mut u64, arts: &Arts) -> Present {
        match self {
            Goods::Pack(pack, out) if out.is_empty() => Present::Pack { id: pack.id, cards: open(&pack.tiers, arts, rng) },
            Goods::Pack(pack, out) => {
                // A tier left empty is dropped (`open` deals its commons from the first).
                let tiers: Vec<Vec<u16>> = pack.tiers.iter().map(|t| t.iter().copied().filter(|r| !out.contains(r)).collect::<Vec<_>>())
                    .filter(|t| !t.is_empty()).collect();
                Present::Pack { id: pack.id, cards: open(&tiers, arts, rng) }
            }
            Goods::Special(pack, tiers) => Present::Pack { id: pack.id, cards: open_special(tiers, pack.all_rare, arts, rng) },
            Goods::Deck(deck) => Present::Deck { id: deck.deck.id, cards: deck.deck.cards().collect() },
            Goods::Protector(id) => Present::Protector(*id),
            Goods::AvatarItem(id, name) => Present::AvatarItem(*id, *name),
        }
    }
}

/// A bought pack or structure deck waiting for the client to show it.
#[derive(Clone, Debug)]
pub enum Present {
    Pack { id: u32, cards: Vec<u16> },
    Deck { id: u32, cards: Vec<u16> },
    Protector(u16),
    AvatarItem(u16, u16),
    /// The card an exchange gave, with the booster pack it first came in (the window's title and line come from that
    /// pack's file: an exchange pool's own file has neither, and the window showed "Card" over "Attack").
    Card { pack: u32, card: u16 },
    /// The host's gift of cards (#19): no pack (pack_id 0).
    Gift { cards: Vec<u16> },
    /// A Special Pack won in an Official Event (#18): shown as a gift is, but its cards are given while the player may be
    /// in a duel, so the trunk follows the last present (as after a purchase).
    Prize { cards: Vec<u16> },
}

impl Present {
    /// The cards it puts in the collection.
    pub fn cards(&self) -> &[u16] {
        match self {
            Present::Pack { cards, .. } | Present::Deck { cards, .. } => cards,
            Present::Card { card, .. } => std::slice::from_ref(card),
            Present::Gift { cards } | Present::Prize { cards } => cards,
            Present::Protector(_) | Present::AvatarItem(..) => &[],
        }
    }

    /// As a 0x2777 (PresentWindow 0x476DE0, which reads present_id, type, level, form, item_img, end_time and item):
    /// a pack is type 0 with its cards as item (big-endian u16 rows, shown one at a time) and pack_id, whose name
    /// comes from the client's pack file; a structure deck is type 1 with its deck id as item's first u16 (case 1,
    /// 0x4777D3) and desc "-1" for the deck's own description; a protector type 7 (case 7, 0x47800E) and an avatar item
    /// type 6 with its name text as name_id (the shop's own 0x2777 case), each with its pbin id as item's first u16.
    pub fn message(&self, present_id: u32) -> Message {
        let m = Message::reply(0x2777)
            .with("present_id", Value::U32(present_id))
            .with("level", Value::U32(0))
            .with("form", Value::U32(0))
            .with("item_img", Value::text(""))
            .with("end_time", Value::text(""));
        match self {
            Present::Pack { id, cards } => {
                m.with("type", Value::U32(0)).with("item", Value::u16_be_array(cards)).with("pack_id", Value::U32(*id))
            }
            Present::Card { pack, card } => {
                m.with("type", Value::U32(0)).with("item", Value::u16_be_array(&[*card])).with("pack_id", Value::U32(*pack))
            }
            Present::Gift { cards } | Present::Prize { cards } => m.with("type", Value::U32(0)).with("item", Value::u16_be_array(cards)).with("pack_id", Value::U32(0)),
            Present::Deck { id, .. } => {
                m.with("type", Value::U32(1)).with("item", Value::u16_be_array(&[*id as u16])).with("desc", Value::text("-1"))
            }
            Present::Protector(id) => m.with("type", Value::U32(7)).with("item", Value::u16_be_array(&[*id])),
            Present::AvatarItem(id, name) => {
                m.with("type", Value::U32(6)).with("item", Value::u16_be_array(&[*id])).with("name_id", Value::U32(*name as u32))
            }
        }
    }
}

/// A pack file's cards split into their ascending runs, read as rarity tiers: 44, 18, 9, 9 for an 80-card pack, the
/// OCG's Normal, Rare, Super and Ultra Rares (**guess**).
pub fn tiers(cards: &[u16]) -> Vec<Vec<u16>> {
    let mut tiers: Vec<Vec<u16>> = vec![];
    for &row in cards {
        match tiers.last_mut() {
            Some(tier) if tier.last().is_some_and(|&last| row > last) => tier.push(row),
            _ => tiers.push(vec![row]),
        }
    }
    tiers
}

/// The cards of one pack: four of the first tier, then one of a higher tier, each tier half as likely as the one
/// below it (**guess**); a pack of one tier gives five of it. No card comes twice while its tier has others left, as in
/// a printed pack (#86): a tier smaller than what the pack takes from it repeats only once each of its cards came up.
pub fn open(tiers: &[Vec<u16>], arts: &Arts, rng: &mut u64) -> Vec<u16> {
    let Some(first) = tiers.first().filter(|t| !t.is_empty()) else { return vec![] };
    // Picks from `left` (refilled from `tier` once empty) a card not in `taken` when there is one.
    let pick = |tier: &[u16], left: &mut Vec<u16>, taken: &[u16], rng: &mut u64| {
        if left.is_empty() {
            left.extend_from_slice(tier);
        }
        let fresh: Vec<usize> = (0..left.len()).filter(|&i| !taken.contains(&left[i])).collect();
        let at = if fresh.is_empty() { (crate::duel::next(rng) % left.len() as u64) as usize }
            else { fresh[(crate::duel::next(rng) % fresh.len() as u64) as usize] };
        left.swap_remove(at)
    };
    let mut rows: Vec<u16> = vec![];
    let mut left = vec![];
    for _ in 0..COMMONS {
        let row = pick(first, &mut left, &rows, rng);
        rows.push(row);
    }
    let higher: Vec<&Vec<u16>> = tiers[1..].iter().filter(|t| !t.is_empty()).collect();
    let weight = |i: usize| 1u64 << (higher.len() - 1 - i);
    let mut roll = crate::duel::next(rng) % (0..higher.len()).map(weight).sum::<u64>().max(1);
    let mut last = first;
    for (i, tier) in higher.iter().enumerate() {
        if roll < weight(i) {
            last = tier;
            break;
        }
        roll -= weight(i);
    }
    // A one-tier pack draws its fifth card from what the first four left.
    if !std::ptr::eq(last, first) {
        left.clear();
    }
    let row = pick(last, &mut left, &rows, rng);
    rows.push(row);
    rows.into_iter().map(|row| arts.pull(row, rng)).collect()
}

/// A pack on the shelves (a 0x1C22 item, read by 0x485E50): item_type 0 puts it on the Booster Packs shelf
/// (AddPack, 0x48C790). sale_id is what a purchase names: the pack's id.
pub fn shelf_item(pack: &ShopPack, cost: u32) -> Message {
    Message::record()
        .with("item_type", Value::U32(0))
        .with("item_id", Value::U32(pack.id))
        .with("item_cost", Value::U32(cost))
        .with("item_max", Value::U32(PACK_MAX))
        .with("sale_id", Value::U32(pack.id))
        .with("sale", Value::U32(0))
        .with("item_trade", Value::U32(0))
        .with("modified", Value::text(&pack.modified))
        .with("rel_time", Value::text(&pack.released))
}

/// A structure deck on the shelves: item_type 1 puts it on the STRUCTURE DECK tab (AddStruct, 0x48CE40).
pub fn shelf_deck(deck: &ShopDeck, cost: u32) -> Message {
    Message::record()
        .with("item_type", Value::U32(1))
        .with("item_id", Value::U32(deck.deck.id))
        .with("item_cost", Value::U32(cost))
        .with("item_max", Value::U32(DECK_MAX))
        .with("sale_id", Value::U32(DECK_SALE + deck.deck.id))
        .with("sale", Value::U32(0))
        .with("item_trade", Value::U32(0))
        .with("modified", Value::text(&deck.modified))
        .with("rel_time", Value::text(&deck.released))
}

/// An item on its shelf (0x1C32 protectors, 0x1C2A avatar items; read by 0x485E50 like the packs).
fn shelf_entry(item_type: u32, id: u16, cost: u32) -> Message {
    Message::record()
        .with("item_type", Value::U32(item_type))
        .with("item_id", Value::U32(id as u32))
        .with("item_param", Value::U32(id as u32))
        .with("item_cost", Value::U32(cost))
        .with("item_max", Value::U32(1))
        .with("sale_id", Value::U32(ITEM_SALE + id as u32))
        .with("sale", Value::U32(0))
        .with("item_trade", Value::U32(0))
        .with("modified", Value::text(ITEM_DATE))
        .with("rel_time", Value::text(ITEM_DATE))
}

/// A card protector on its shelf: item_type 6 (AddProtector, 0x48D520).
pub fn shelf_protector(id: u16) -> Message {
    shelf_entry(PROTECTOR, id, PROTECTOR_COST)
}

/// An avatar item on its shelf: item_type above 2 with item_param its pbin id, which the client hides once owned.
pub fn shelf_avatar_item(id: u16) -> Message {
    shelf_entry(AVATAR_ITEM, id, AVATAR_ITEM_COST)
}

/// An exchange pool on Blister's Trade Card list (a 0x1C26 item, case 0x48AE5F's reply): the client expands item_id,
/// its own pack file, into one card per row, each costing item_cost of the player's cards; item_trade 0 leaves the
/// received card tradable, and the exchange names sale_id. The case appends those cards to the list Purchase Pack
/// shelves (0x48E240), so item_type is one it leaves out (EXCHANGE_TYPE); with 0 each card was a 10 BP "pack" (#46).
pub fn exchange_item(pool: &ExchangePool, cost: u32) -> Message {
    Message::record()
        .with("item_type", Value::U32(EXCHANGE_TYPE))
        .with("item_id", Value::U32(pool.id))
        .with("item_cost", Value::U32(cost))
        .with("item_trade", Value::U32(0))
        .with("sale_id", Value::U32(pool.id))
        .with("modified", Value::text(&pool.modified))
        .with("rel_time", Value::text(&pool.released))
}
