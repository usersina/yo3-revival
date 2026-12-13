# NPC decks and difficulty

How hard each Kaiba Corporation opponent is, how we measure it, and the plan for the Boss decks: each character's third
level as a strong deck of its archetype, built from the game's cards and the cards added since (3,295, with 189
archetypes "in"). The characters themselves are in [Custom NPCs](custom-npcs.md); how the duel bot plays is in
[development](development.md).

**Contents**

- [The three levels](#the-three-levels)
- [Measuring difficulty](#measuring-difficulty)
- [Building a Boss deck](#building-a-boss-deck)
- [Anime decks](#anime-decks)
- [The Boss plan](#the-boss-plan)

## The three levels

| Level | Name   | Meant for                               | The deck                                                                                           |
| ----- | ------ | --------------------------------------- | -------------------------------------------------------------------------------------------------- |
| 1     | Casual | a new player with the starter deck      | the character's cards as the show played them, few staples                                        |
| 2     | Solid  | a player with a built deck              | the character's archetype, focused, the support the game itself has                               |
| 3     | Boss   | a player with a strong deck, to lose to | the archetype at full strength: the newest printed support in the pool, staples, three of anything |

NPCs are not held to a banlist (only players are): a Boss deck may run three of any card. The server's deck check still
applies its sizes and the Extra Deck's placement (`custom_npc.rs` checks every deck under the Unlimited list).

The game's own NPCs play the client's preset decks, which are also their first-win recipes. A level of theirs may name a
printed deck of ours instead (`deck` and `extra` in `engine/added/npcs/game/*.json`): the World plays it under the
preset's deck id, so the recipe a win gives stays the client's preset. Custom NPCs name every deck already.

## Measuring difficulty

`task check:difficulty` (`tests/npc_difficulty.rs`) plays every NPC level against a fixed gauntlet of the client's preset
decks, weak to strong: the starter deck (Equip to Beat Down), Dragon's Dominion, Advent of the Emperors and Stardust
Rising. The NPC plays with its character's bot style, the gauntlet with the default style, half the duels each going
first, under the duel check. The score is the NPC's share of wins (draws and stalls count half).
`npc-difficulty.tsv` ranks the levels; `npc-difficulty-duels.tsv` has every duel. `YO3_NPC_ONLY=Name` measures one
character, `YO3_BENCH_MODE=anime|both` the anime decks; the full run of both modes takes about three hours.

The first numbers (2026-12-13, Seto Kaiba, 32 duels a level): level 1 0.77, level 2 0.75, his old level 3 0.78 (16
duels), his Boss deck 0.94. The gauntlet is too weak to tell the strong decks apart: once a few Boss decks exist, the
gauntlet takes the strongest of them as its top, so a Boss deck has to beat other Boss decks to score high.

## Building a Boss deck

1. Pick the archetype from the plan below; keep the character's ace and trump card in the deck (the cut-ins need them).
2. List the support: `tools/engine/card-pool.py --like "CARD"` (the card's archetypes), `--name TEXT`. A game card goes by
   the client's spelling ("Trishula, Dragon of the Ice barrier"), which the tool prints.
3. Write the 40 cards and the Extra Deck in a file, one name a line, and check them:
   `tools/engine/card-pool.py --check FILE --no-banlist`.
4. Put them in the NPC's file (a custom NPC's level 3 `deck`/`extra`, a game NPC's level 3 `deck`/`extra`), then
   `python3 tools/engine/added-cards.py` and `cargo nextest run --release -p yo3-server --test custom_npc`.
5. Measure: `YO3_NPC_ONLY="Name" YO3_BENCH_DUELS=8 task check:difficulty`.

What makes a deck strong for the duel bot: searchers and cards that are strong alone (it plays one good card well, a
five-card combo rarely; the bot brings out few bosses that need several steps, [Custom NPCs](custom-npcs.md)), removal,
and floodgates it does not have to time. Prefer an archetype's direct engine over its longest combo line.

## Anime decks

With the server's `anime-cards` setting on, an NPC plays its level's anime deck. A Boss level's anime deck is its printed
Boss deck with the anime-only versions swapped in where the character played them in the show (the same core and
strength, the show's cards on top), not a separate deck. Official decks (Load Deck's Official tab) are printed only.

## The Boss plan

Each character's level 3. **Done** rows have their deck in the NPC file and a measured score; the others are the plan.

| Slot | NPC                    | Boss engine                       | Key cards                                                                                                                 |
| ---- | ---------------------- | --------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| 0    | Yami Yugi              | Dark Magician                     | Dark Magician Girl, Magician's Rod, Dark Magical Circle, Eternal Soul, Dark Magician the Dragon Knight, Illusion Magic       |
| 1    | Seto Kaiba             | **Done**: Blue-Eyes Chaos MAX     | Sage with Eyes of Blue, Chaos Form, Advanced Ritual Art, Trade-In, Twin Burst, Spirit Dragon (0.94)                       |
| 2    | Joey Wheeler           | Red-Eyes                          | Red-Eyes Fusion, Red-Eyes Insight, Black Metal Dragon, Red-Eyes Darkness Metal Dragon, Red-Eyes Slash Dragon               |
| 3    | Mai Valentine          | Harpie                            | Harpie Channeler, Harpie's Feather Duster, Harpies' Hunting Ground, Elegant Egotist, Hysteric Sign, Cyber Slash Harpie Lady |
| 4    | Bandit Keith           | Machina                           | Machina Fortress, Machina Gearframe, Machina Megaform, Barrel Dragon, Limiter Removal                                      |
| 5    | Maximillion Pegasus    | Toon                              | Toon World, Toon Kingdom, Toon Table of Contents, Toon Page-Flip, Blue-Eyes Toon Dragon, Toon Dark Magician                |
| 6    | Yami Bakura            | Destiny Board and Dark Necrofear  | Spirit Message cards, Dark Sanctuary, Dark Necrofear, fiends that protect the board                                         |
| 7    | Yami Marik             | Winged Dragon of Ra               | Ra's Disciple, Millennium Revelation, Ra Sphere Mode, Immortal Phoenix, tributes from the opponent's field                 |
| 8    | Yugi Muto              | Silent Magician and Magna Warriors| Silent Magician LV8, Magicians Unite, Alpha/Beta/Gamma, Valkyrion the Magna Warrior                                        |
| 9    | Jaden Yuki             | Elemental HERO and Neos           | Neos Fusion, Miracle Fusion, Elemental HERO Stratos, Shadow Mist, Shining Neos Wingman                                     |
| 10   | Chazz Princeton        | Armed Dragon and VWXYZ            | Armed Dragon LV7/LV10, the Thunder line, VWXYZ-Dragon Catapult Cannon, Ojama Delta Hurricane!!                             |
| 11   | Alexis Rhodes          | Cyber Angel ritual                | Machine Angel Ritual, Machine Angel Absolute Ritual, Cyber Angel Benten/Dakini/Idaten, Cyber Blader                        |
| 12   | Syrus Truesdale        | Vehicroid                         | Super Vehicroid Jumbo Drill, the Roid support, Power Bond                                                                  |
| 13   | Hell Kaiser            | Cyber Dragon and Cyberdark        | Cyber Emergency, Cyber Dragon Core/Nachster, Power Bond, Cyber End Dragon, Cyberdark End Dragon                            |
| 14   | Vellian Crowler        | Ancient Gear                      | Ancient Gear Box, Ancient Gear Catapult, Ancient Gear Golem, Chaos Ancient Gear Giant, Ancient Gear Castle                 |
| 15   | Aster Phoenix          | Destiny HERO                      | Destiny HERO - Dogma, Malicious, Disk Commander, Destiny Draw, Clock Tower Prison, Destroyer Phoenix Enforcer              |
| 16   | Jesse Andersen         | Crystal Beast                     | Rainbow Dragon, Rainbow Overdragon, Crystal Bond, Crystal Beacon, Rainbow Bridge                                           |
| 17   | Yusei Fudo             | Synchron and Stardust             | Junk Synchron, Synchron Carrier, Stardust Dragon, Stardust Spark Dragon, Scrap-Iron Scarecrow                              |
| 18   | Jack Atlas             | Resonator and Red Dragon Archfiend| Red Dragon Archfiend, Scarlight Red Dragon Archfiend, the Resonators, Burning Rebirth                                      |
| 19   | Akiza Izinski          | Rose Dragon plants                | Black Rose Dragon, Blue/White/Red Rose Dragon, Black Garden                                                                |
| 20   | Leo                    | Morphtronic and Power Tool        | Power Tool Dragon, Life Stream Dragon, Morphtronic Gearframe, Double Tool C&D                                              |
| 21   | Luna                   | Ancient Fairy Dragon fairies      | Ancient Fairy Dragon, Ancient Forest, Regulus, the field-spell fairies                                                     |
| 22   | Crow Hogan             | Blackwing                         | Kalut, Shura, Gale, Black Whirlwind, Black-Winged Dragon, Blackwing Full Armor Master                                     |
| 23   | Carly Carmine          | Fortune Lady                      | Fortune Lady Light/Every, Fortune's Future, the time spells                                                                |
| 24   | Kalin Kessler          | Infernity                         | Infernity Archfiend, Infernity Launcher, Infernity Force, Hundred Eyes Dragon                                              |
| 25   | Dartz                  | Orichalcos                        | The Seal of Orichalcos, Orichalcos Shunoros, Divine Serpent Geh                                                            |
| 26   | Rafael                 | Guardian                          | Guardian Eatos, Guardian Formation, the Guardians' equips                                                                  |
| 27   | Valon                  | Armor                             | Armor Exe, Full Armor Gravitation                                                                                          |
| 28   | Alister                | Air Fortress machines             | Air Fortress Ziggurat, Sky Union                                                                                           |
| 29   | Noah Kaiba             | Shinato fairies                   | Shinato, King of a Higher Plane, Shinato's Ark                                                                             |
| 30   | Ishizu Ishtar          | Sphinxes and prediction           | Andro Sphinx, Sphinx Teleia, Mind Crush                                                                                    |
| 31   | Weevil Underwood       | Insects                           | Perfectly Ultimate Great Moth, Insect Imitation                                                                            |
| 32   | Rex Raptor             | Jurrac and dinosaurs              | Super Conductor Tyranno, Jurrac Meteor, Jurassic World                                                                     |
| 33   | Zigfried von Schroeder | Valkyries                         | Valkyrie Brunhilde, Ride of the Valkyries                                                                                  |
| 34   | Odion                  | Trap monsters                     | Mystical Beast of Serket, Embodiment of Apophis, Temple of the Kings                                                       |
| 35   | Mako Tsunami           | Umi and sea serpents              | Levia-Dragon - Daedalus, Umi, A Legendary Ocean                                                                            |
| 36   | Yubel                  | Yubel                             | Yubel's three forms, Eternal Reverse                                                                                       |
| 37   | Sartorius              | Arcana Force                      | Arcana Force EX - The Light Ruler, Arcana Call, Light Barrier                                                              |
| 38   | Bastion Misawa         | Bonding                           | Water Dragon, Bonding - H2O                                                                                                |
| 39   | Nightshroud            | Red-Eyes Darkness                 | Red-Eyes Darkness Dragon, Darkness                                                                                         |
| 40   | Tyranno Hassleberry    | Dinosaurs                         | Ultimate Tyranno, Jurassic Impact                                                                                          |
| 41   | Axel Brodie            | Volcanic                          | Volcanic Doomfire, Tri-Blaze Accelerator, Blaze Accelerator                                                                |
| 42   | Camula                 | Vampires                          | Vampire Genesis, Zombie World                                                                                              |
| 43   | Lyman Banner           | Alchemy                           | Demiurge Ema, Chaos Distill                                                                                                |
| 44   | Jim Crocodile Cook     | Fossil                            | Fossil Dragon Skullgios, Fossil Fusion                                                                                     |
| 45   | Blair Flannigan        | Maiden in Love                    | Maiden in Love, Cupid's Kiss                                                                                               |
| 46   | Z-one                  | Timelord                          | Sephylon, the Ultimate Timelord, Time Travel                                                                               |
| 47   | Rex Goodwin            | Earthbound Immortal               | Earthbound Immortal Uru, Call of the Earthbound                                                                            |
| 48   | Aporia                 | Meklord                           | Meklord Astro Mekanikle, Meklord Fortress                                                                                  |
| 49   | Primo                  | Meklord Emperor                   | Meklord Emperor Wisel, Infinity Guard Formation                                                                            |
| 50   | Antinomy               | T.G.                              | T.G. Halberd Cannon, T.G. Hyper Librarian, Sonic Stun                                                                      |
| 51   | Misty Tredwell         | Reptilianne                       | Reptilianne Vaskii, Sad Story - Atrocious Day                                                                              |
| 52   | Roman Goodwin          | Spiders and Earthbound            | Underground Arachnid, Spider Web, Earthbound Immortal Uru                                                                  |
| 53   | Sherry LeBlanc         | Fleur warriors                    | Sorciere de Fleur, Fleur de Vertiges                                                                                       |
| 54   | Greiger                | Earthbound Immortal               | Earthbound Immortal Chacu Challhua, Ultimate Flare                                                                         |
| 55   | Tetsu Trudge           | Gate Guardian and Security        | Gate Guardian, Scarlet Security, Goyo Guardian                                                                             |
| 56   | Anubis                 | Sphinx and Pyramid                | Theinen the Great Sphinx, Pyramid of Light                                                                                 |
| 57   | Aigami (Diva)          | Cubic                             | Crimson Nova the Dark Cubic Lord, Cubic Karma                                                                              |
| 58   | Paradox                | Malefic                           | Malefic Truth Dragon, Malefic World, Malefic Paradox Dragon                                                                |
