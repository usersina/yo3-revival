# NPC decks and difficulty

How hard each Kaiba Corporation opponent is, how we measure it, and the plan for the Boss decks: each character's third
level as a strong deck of its archetype, built from the game's cards and the cards added since (3,295, with 189
archetypes "in"). The characters themselves are in [Custom NPCs](custom-npcs.md); how the duel bot plays is in
[development](development.md).

**Contents**

- [The three levels](#the-three-levels)
- [The 2011 decks](#the-2011-decks)
- [Measuring difficulty](#measuring-difficulty)
- [Building a Boss deck](#building-a-boss-deck)
- [Anime decks](#anime-decks)
- [The Boss plan](#the-boss-plan)
- [Official decks](#official-decks)

## The three levels

| Level | Name   | Meant for                               | The deck                                                                                           |
| ----- | ------ | --------------------------------------- | -------------------------------------------------------------------------------------------------- |
| 1     | Casual | a new player with the starter deck      | the character's cards as the show played them, few staples                                        |
| 2     | Solid  | a player with a built deck              | the character's archetype, focused, the support the game itself has                               |
| 3     | Boss   | a player with a strong deck, to lose to | the archetype at full strength: the newest printed support in the pool, staples, three of anything |

NPCs play by the players' banlist: every level's deck, printed and anime, is legal under Revival Season (the login
banlist), so a Boss is strong without running three of a card players may have one of. `custom_npc.rs`
(`every_npc_deck_respects_the_banlist_in_both_modes`) checks every deck the server plays, the game's presets included:
a preset that breaks the banlist gets a legal copy as the level's `deck`, its recipe stays the preset.

The game's own NPCs play the client's preset decks, which are also their first-win recipes. A level of theirs may name a
printed deck of ours instead (`deck` and `extra` in `engine/added/npcs/game/*.json`): the World plays it under the
preset's deck id, so the recipe a win gives stays the client's preset. Custom NPCs name every deck already.

## The 2011 decks

A new server starts as the 2011 game, with none of the added cards. Every deck is still written for all of them and
plays as written while they are in play; card by card, what is out of play gives way to its stand-in
([the card switches](added-cards.md#the-card-switches)). A deck that is mostly added cards can't be saved that way, so its
level carries a second deck, `classic_deck` and `classic_extra` in the NPC's file: the game's own cards only, legal under
Revival Season's 2011 limits. It plays while both Boosters groups are off, and whenever the level's own deck retires.

| NPC | Levels | The 2011 deck |
| --- | --- | --- |
| Zigfried von Schroeder | 1, 2, 3 | Light Fairies; Nordics with the Aesir; Agents and Master Hyperion with Valhalla |
| Rex Goodwin, Greiger | 3 | Gravekeeper's with Necrovalley and two Earthbound Immortals each |
| Aporia, Primo | 3 | Machina (Primo's with the Gadgets) and the three Meklord Emperors |
| Antinomy | 1, 2, 3 | Genex; Karakuri; Karakuri with Machina Fortress |
| Aigami (Diva) | 1, 2, 3 | Dark beatdown with Steelswarm; Steelswarm; Steelswarm Monarchs with Dark Armed Dragon |
| Akiza Izinski | 3 | Plants and Black Rose Dragon |
| Seto Kaiba, Joey Wheeler | 3 | Blue-Eyes with Crush Card Virus; Red-Eyes; both with strong Level 4 monsters |
| Maximillion Pegasus | 3 | Toons with regular attackers beside them |
| Yami Bakura | 3 | Dark Necrofear, Caius and Dark Armed Dragon |
| Chazz Princeton | 3 | X-Head Cannon and Armed Dragons |
| Hell Kaiser | 3 | Cyber Dragons, Power Bond and Machina Fortress |
| Vellian Crowler | 3 | Ancient Gears with Geartown |
| Weevil Underwood | 3 | Insects and Doom Dozer |
| Paradox | 3 | Malefics and Beast King Barbaros with Malefic World |

The Valkyries, T.G. and Cubic monsters are added cards, so those three characters play a theme of the era close to
theirs, without their ace. Yami Yugi, Mai, Alexis and Jack play the client's own level 3 preset instead, Konami's deck of the time.

Measured in the 2011 game (`YO3_BENCH_MODE=2011`, 8 duels against each of the four presets, 2026-12-22), levels 1, 2 and 3:
Zigfried 0.75, 0.91, 0.94; Antinomy 0.80, 0.88, 0.98; Aigami 0.78, 0.84, 0.86; level 3 alone: Greiger 0.95, Akiza 0.94,
Aporia 0.92, Primo 0.92, Rex Goodwin 0.80. Rex Goodwin's and Greiger's level 2 scored 0.55 each and were rebuilt with two
Immortals and stronger Level 4 monsters: 0.78 and 0.83 (0.73 and 0.77 with the printed cards, 0.66 and 0.72 with the
anime ones). Then every level 3 (4 duels against each preset): eight scored below 0.60 and got a 2011 deck, with Seto
Kaiba (0.62, 1 of 4 against the starter deck). At 8 duels: Joey 0.97 (from 0.56), Weevil 0.97 (0.41), Yami Bakura 0.94
(0.56), Seto Kaiba 0.92, Pegasus 0.92 (0.50), Chazz 0.92 (0.47), Crowler 0.91 (0.59), Hell Kaiser 0.84 (0.59), Paradox
0.83 (0.50), each its character's hardest level. The lowest left are Yubel 0.62 and Luna, Odion and Roman Goodwin 0.66.

Stand-ins for the other decks are in `engine/added/native.tsv`. Mark a row `checked` when you pick them by hand: a card
that works without its archetype (removal, a battle Trap, a good Level 4) beats one that shares a name or Type and does
nothing alone.

## Measuring difficulty

`task check:difficulty` (`tests/npc_difficulty.rs`) plays every NPC level against a fixed gauntlet of the client's preset
decks, weak to strong: the starter deck (Equip to Beat Down), Dragon's Dominion, Advent of the Emperors and Stardust
Rising. The NPC plays with its character's bot style, the gauntlet with the default style, half the duels each going
first, under the duel check. The score is the NPC's share of wins (draws and stalls count half).
`npc-difficulty.tsv` ranks the levels; `npc-difficulty-duels.tsv` has every duel. `YO3_NPC_ONLY=Name` measures one
character, `YO3_BENCH_MODE=anime|both` the anime decks, `2011` a new server's (no added card in play); the full run of both modes takes about three hours.

The first numbers (2026-12-13, Seto Kaiba, 32 duels a level): level 1 0.77, level 2 0.75, his old level 3 0.78 (16
duels), his Boss deck 0.94. The gauntlet is too weak to tell the strong decks apart: once a few Boss decks exist, the
gauntlet takes the strongest of them as its top, so a Boss deck has to beat other Boss decks to score high.

## Building a Boss deck

1. Pick the archetype from the plan below; keep the character's ace and trump card in the deck (the cut-ins need them).
2. List the support: `tools/engine/card-pool.py --like "CARD"` (the card's archetypes), `--name TEXT`. A game card goes by
   the client's spelling ("Trishula, Dragon of the Ice barrier"), which the tool prints.
3. Write the 40 cards and the Extra Deck in a file, one name a line, and check them:
   `tools/engine/card-pool.py --check FILE --printed` (`--printed`: no anime-only card, for a printed deck;
   leave it out for an anime deck).
4. Put them in the NPC's file (a custom NPC's level 3 `deck`/`extra`, a game NPC's level 3 `deck`/`extra`), then
   `python3 tools/engine/added-cards.py` and `cargo nextest run --release -p yo3-server --test custom_npc`.
5. Measure: `YO3_NPC_ONLY="Name" YO3_BENCH_DUELS=8 task check:difficulty`.

What makes a deck strong for the duel bot: searchers and cards that are strong alone (it plays one good card well, a
five-card combo rarely; the bot brings out few bosses that need several steps, [Custom NPCs](custom-npcs.md)), removal,
and floodgates it does not have to time. Prefer an archetype's direct engine over its longest combo line.

## Anime decks

With an Episodes group or the server's `anime-effects` on, an NPC plays its level's anime deck, while every card of it is in play (an anime-only card of a group that is off: its printed deck). A Boss level's anime deck is its printed
Boss deck with the anime-only versions swapped in where the character played them in the show (the same core and
strength, the show's cards on top), not a separate deck. Official decks (Load Deck's Official tab) are printed only.

The exception: a printed engine whose cards have anime versions that work differently. With `anime-effects` on, every card
with an anime version plays it (ProjectIgnis' anime script, unchanged), so a printed combo can stop existing. The anime
Earthbound Prisoners and Servants are such cards: anime Ground Keeper protects instead of summoning from the Deck, and
anime Earthbound Prison gives no extra Normal Summon. The anime Immortals also destroy themselves without a Field Spell,
so Rex Goodwin's and Greiger's anime Boss decks bring two Immortals with a Gravekeeper's core: Necrovalley is the Field
Spell, the Gravekeepers and Stone Sweeper's free summon the tributes. Check what a deck's cards turn into with `engine/anime/cards.tsv` (a row
with an `anime_id` plays its anime script) before copying a printed engine into an anime deck.

## The Boss plan

Each character's level 3, every one in its NPC file. The score is its share of points (a draw counts half) in 2 duels against each of the four presets and the Boss decks of Seto Kaiba, Yusei Fudo, Jaden Yuki and Crow Hogan (`YO3_BENCH_LEVELS=3 YO3_BENCH_RIVALS=...`, 2026-12-18, after the decks were made legal under Revival Season and the weak Bosses rebuilt; Valon, Anubis printed, Weevil and the anime Earthbound decks with 4–6 duels against each). The presets alone no longer separate them: nearly every Boss deck wins all those duels, so the Boss rivals decide the spread.

| Slot | NPC | Boss engine | Key cards | Score (printed / anime) |
| ---- | --- | ----------- | --------- | ----------------------- |
| 0 | Yami Yugi | Dark Magician | Dark Magician Girl, Magician's Rod, Dark Magical Circle, Eternal Soul, Dark Magician the Dragon Knight, Illusion Magic | 1.00 / 0.94 |
| 1 | Seto Kaiba | Blue-Eyes Chaos MAX | Sage with Eyes of Blue, Chaos Form, Advanced Ritual Art, Trade-In, Twin Burst, Spirit Dragon | 0.93 / 0.93 |
| 2 | Joey Wheeler | Red-Eyes | Red-Eyes Fusion, Red-Eyes Insight, Black Metal Dragon, Red-Eyes Darkness Metal Dragon, Red-Eyes Slash Dragon | 0.69 / 0.69 |
| 3 | Mai Valentine | Harpie | Harpie Channeler, Harpie Perfumer, Harpies' Hunting Ground, Elegant Egotist, Hysteric Sign, Harpie's Pet Dragon - Fearsome Fire Blast | 0.56 / 0.56 |
| 4 | Bandit Keith | Machina | Machina Fortress, Machina Gearframe, Machina Megaform, Barrel Dragon, Limiter Removal | 0.75 / 0.75 |
| 5 | Maximillion Pegasus | Toon | Toon World, Toon Kingdom, Toon Table of Contents, Toon Page-Flip, Blue-Eyes Toon Dragon, Toon Dark Magician | 0.81 / 0.88 |
| 6 | Yami Bakura | Archfiends and Dark Necrofear | Highness Archfiend, Royal Archfiend, Archfiend Strategy, Dark Necrofear (Destiny Board stays in level 1) | 0.62 / 0.81 |
| 7 | Yami Marik | Winged Dragon of Ra | Ra's Disciple, Millennium Revelation, Ra Sphere Mode, Immortal Phoenix, tributes from the opponent's field | 0.41 / 0.50 |
| 8 | Yugi Muto | Silent Magician and Magna Warriors | Silent Magician LV8, Magicians Unite, Alpha/Beta/Gamma, Valkyrion the Magna Warrior | 0.94 / 0.94 |
| 9 | Jaden Yuki | Elemental HERO and Neos | Neos Fusion, Miracle Fusion, Elemental HERO Stratos, Shadow Mist, Shining Neos Wingman | 0.71 / 0.86 |
| 10 | Chazz Princeton | Thunder Dragon and Armed Dragon | Thunder Dragon Fusion, Armed Dragon Thunder LV3–LV7, Armed Dragon LV10, Ojama Delta Hurricane!! | 0.81 / 0.78 |
| 11 | Alexis Rhodes | Cyber Angel ritual | Machine Angel Ritual, Machine Angel Absolute Ritual, Cyber Angel Benten/Dakini/Idaten, Cyber Blader | 0.62 / 0.56 |
| 12 | Syrus Truesdale | Cyber Dragon with Vehicroid | Cyber Dragon Core, Cyber Emergency, Power Bond, Cyber End Dragon, Super Vehicroid Jumbo Drill | 0.56 / 0.56 |
| 13 | Hell Kaiser | Cyber Dragon and Cyberdark | Cyber Emergency, Cyber Dragon Core/Nachster, Power Bond, Cyber End Dragon, Cyberdark End Dragon | 0.88 / 0.59 |
| 14 | Vellian Crowler | Ancient Gear | Ancient Gear Box, Ancient Gear Catapult, Ancient Gear Golem, Chaos Ancient Gear Giant, Ancient Gear Castle | 0.44 / 0.38 |
| 15 | Aster Phoenix | Destiny HERO | Destiny HERO - Dogma, Malicious, Disk Commander, Destiny Draw, Clock Tower Prison, Destroyer Phoenix Enforcer | 0.56 / 0.56 |
| 16 | Jesse Andersen | Crystal Beast | Rainbow Dragon, Rainbow Overdragon, Crystal Bond, Crystal Beacon, Rainbow Bridge | 0.69 / 0.75 |
| 17 | Yusei Fudo | Synchron and Stardust | Junk Synchron, Synchron Carrier, Stardust Dragon, Stardust Spark Dragon, Scrap-Iron Scarecrow | 0.57 / 0.71 |
| 18 | Jack Atlas | Resonator and Red Dragon Archfiend | Red Dragon Archfiend, Scarlight Red Dragon Archfiend, the Resonators, Burning Rebirth | 0.56 / 0.81 |
| 19 | Akiza Izinski | Rose Dragon plants | Black Rose Dragon, Blue/White/Red Rose Dragon, Black Garden | 0.62 / 0.56 |
| 20 | Leo | Morphtronic and Power Tool | Power Tool Dragon, Life Stream Dragon, Morphtronic Gearframe, Double Tool C&D | 0.62 / 0.50 |
| 21 | Luna | Fairies into Ancient Fairy Dragon | Regulus, Herald of Perfection, Sunlight Unicorn, Lightwave Tuning, Ancient Forest, Ancient Fairy Dragon | 0.34 / 0.47 |
| 22 | Crow Hogan | Blackwing | Kalut, Shura, Gale, Black Whirlwind, Black-Winged Dragon, Blackwing Full Armor Master | 0.71 / 0.64 |
| 23 | Carly Carmine | Fortune Lady | Fortune Lady Light/Every, Fortune's Future, the time spells | 0.56 / 0.69 |
| 24 | Kalin Kessler | Infernity | Infernity Archfiend, Infernity Necromancer, Infernity Launcher, Dark Armed Dragon, Hundred Eyes Dragon | 0.56 / 0.38 |
| 25 | Dartz | Orichalcos | The Seal of Orichalcos, Orichalcos Shunoros, Divine Serpent Geh | 0.50 / 0.47 |
| 26 | Rafael | Guardian | Guardian Eatos, Celestial Sword - Eatos, Honest, Guardian Formation (anime) | 0.50 / 0.34 |
| 27 | Valon | Six Samurai warriors with Armor | Legendary Six Samurai - Kageki, Six Samurai United, Armor Exe, Full Armor Gravitation (anime) | 0.66 / 0.53 |
| 28 | Alister | Cyber Dragon and Air Fortress machines | Power Bond, Cybernetic Revolution, Air Fortress Ziggurat, Sky Union | 0.56 / 0.81 |
| 29 | Noah Kaiba | Shinato fairies | Shinato, King of a Higher Plane, Shinato's Ark | 0.62 / 0.47 |
| 30 | Ishizu Ishtar | Sphinxes and prediction | Andro Sphinx, Sphinx Teleia, Mind Crush | 0.56 / 0.56 |
| 31 | Weevil Underwood | Insects | Perfectly Ultimate Great Moth, Insect Knight, Insect Queen, Insect Imitation, steal and removal | 0.34 / 0.39 |
| 32 | Rex Raptor | Jurrac and dinosaurs | Super Conductor Tyranno, Jurrac Meteor, Jurassic World | 0.50 / 0.62 |
| 33 | Zigfried von Schroeder | Valkyries with the Agent fairies | Valkyrie Brunhilde, Ride of the Valkyries, The Agent of Mystery - Earth, Master Hyperion | 0.38 / 0.50 |
| 34 | Odion | Trap monsters | Mystical Beast of Serket, Embodiment of Apophis, Temple of the Kings | 0.59 / 0.69 |
| 35 | Mako Tsunami | Umi and sea serpents | Levia-Dragon - Daedalus, Neo-Daedalus, Kairyu-Shin, Umi | 0.56 / 0.38 |
| 36 | Yubel | Yubel and Dark World | Yubel's three forms, Grapha, Dragon Lord of Dark World, Dark World Dealings, Eternal Reverse (anime) | 0.38 / 0.41 |
| 37 | Sartorius | Arcana Force | Arcana Force EX - The Light Ruler, Arcana Call, Light Barrier | 0.75 / 0.62 |
| 38 | Bastion Misawa | Magna Warriors and Bonding | Alpha/Beta/Gamma, Magnet Bonding, Valkyrion the Magna Warrior, Water Dragon, Bonding - H2O | 0.66 / 0.62 |
| 39 | Nightshroud | Red-Eyes Darkness | Red-Eyes Fusion, Red-Eyes Insight, Red-Eyes Darkness Metal Dragon, Red-Eyes Darkness Dragon, Darkness (anime) | 1.00 / 0.81 |
| 40 | Tyranno Hassleberry | Dinosaurs | Ultimate Tyranno, Souleating Oviraptor, Giant Rex, Jurassic World, Jurassic Impact | 0.56 / 0.38 |
| 41 | Axel Brodie | Volcanic | Volcanic Doomfire, Tri-Blaze Accelerator, Blaze Accelerator | 0.81 / 0.78 |
| 42 | Camula | Vampires | Vampire Lord, Vampire Sorcerer, Vampire Kingdom, Vampire Genesis, Zombie World | 0.56 / 0.41 |
| 43 | Lyman Banner | Alchemy and banishing | Demiurge Ema, Chaos Distill, Macro Cosmos, Helios, Dimensional Alchemist | 0.44 / 0.38 |
| 44 | Jim Crocodile Cook | Fossil | Fossil Dragon Skullgios, Fossil Fusion | 0.75 / 0.66 |
| 45 | Blair Flannigan | Maiden in Love | Maiden in Love, Cupid's Kiss | 0.50 / 0.59 |
| 46 | Z-one | Timelord | Sephylon, the Ultimate Timelord, Time Travel | 0.88 / 0.69 |
| 47 | Rex Goodwin | Earthbound Immortals (anime: with Gravekeepers) | Earthbound Immortal Uru, Call of the Earthbound, Necrovalley and Stone Sweeper in the anime deck | 0.62 / 0.47 |
| 48 | Aporia | Meklord | Meklord Astro Mekanikle, Meklord Fortress | 0.44 / 0.62 |
| 49 | Primo | Meklord Army and Emperors | Meklord Army Deployer Obbligato, Meklord Assembly, Meklord Fortress, the ∞ Emperors, Infinity Guard Formation (anime) | 0.47 / 0.38 |
| 50 | Antinomy | T.G. | T.G. Halberd Cannon, T.G. Hyper Librarian, Sonic Stun | 0.62 / 0.56 |
| 51 | Misty Tredwell | Reptilianne | Reptilianne Vaskii, Sad Story - Atrocious Day | 0.62 / 0.53 |
| 52 | Roman Goodwin | Spiders and Dark Tuners | Spyder Spider, Mother Spider, Doom Dozer, Dark Tuner Nightmare Hand, Spider Web | 0.44 / 0.44 |
| 53 | Sherry LeBlanc | Fleur warriors | Sorciere de Fleur, Fleur de Vertiges, Black Garden, Twilight Rose Knight | 0.47 / 0.56 |
| 54 | Greiger | Earthbound Immortals (anime: with Gravekeepers) | Earthbound Immortal Chacu Challhua, Ultimate Flare, Necrovalley and Stone Sweeper in the anime deck | 0.62 / 0.42 |
| 55 | Tetsu Trudge | Machina with Gate Guardian | Machina Fortress, Machina Gearframe, Gate Guardian, Scarlet Security | 0.69 / 0.69 |
| 56 | Anubis | Gravekeepers (anime: Sphinx and Pyramid) | Gravekeeper's Commandant, Necrovalley; anime: Theinen the Great Sphinx, Pyramid of Light | 0.49 / 0.72 |
| 57 | Aigami (Diva) | Cubic | Crimson Nova the Dark Cubic Lord, Cubic Karma | 0.44 / 0.44 |
| 58 | Paradox | Malefic | Malefic Truth Dragon, Malefic World, Malefic Paradox Dragon | 0.47 / 0.56 |


The scores are noisy (about ±0.12 at 2 duels against each): read a gap under 0.15 as a tie.

## Official decks

Archetype decks on Load Deck's Official tab, for players to load as a start: one file per deck in
`engine/added/decks/` (`NN-name.json`: `name` at most 28 characters, `description`, `deck`, `extra`; the number is the
deck's permanent slot). Unlike NPC decks they are players' decks, so each passes the login banlist, [Revival Season](banlist.md)
(`tests/official_decks.rs`; check a list with `tools/engine/card-pool.py --check FILE --printed`, which counts Revival
Season's limits; `--season16` the game's): one copy of each God and of the story's other one-of-a-kind cards. They are archetype
builds, not copies of a character's deck. `tools/engine/added-cards.py` carries them into `engine/added-cards.json` as
card rows; the launcher writes each one's recipe, catalogue row and texts, and every player holds them
([protocol](protocol.md), "Our official decks on the tab").

A deck may have an anime list: a file of its own with `anime_of`, the slot of the deck it replaces. Players see it in that
deck's place while the server plays anime cards (from their next sign-in), so it may use anime-only cards. Obelisk, Slifer and Ra have one
(16-18), built on plays their printed cards don't have (`tests/god_plays.rs`). On 2026-12-18 Slifer's took Ultimate
Divine-Beast and Divine Evolution (0.57 against the official decks at 10 duels each, up from 0.49), and Obelisk's and
Ra's were rebuilt around Reactor Slime, whose two tokens and itself are a God's three Tributes (Ra's with Ancient Chant's
second Tribute Summon); those two were only checked to play cleanly (2 duels against each), not measured.

Measured as the Boss plan's table (2 duels against each of the four presets and the Boss decks of Seto Kaiba, Yusei Fudo,
Jaden Yuki and Crow Hogan, `YO3_BENCH_OFFICIAL=1`, 2026-12-13): the weakest were Ra 0.25, Crystal Beast 0.34 and
Obelisk 0.38; after a round of tuning, at 4 duels against each, Obelisk 0.42, Crystal Beast 0.39 and Ra 0.38, level with
the Boss decks. The score of 16 duels moves by 0.1 or more from a reordered deck list alone. `YO3_NPC_ONLY` names an
official deck as its entry does ("Official: Crystal Beast").
