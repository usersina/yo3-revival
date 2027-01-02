# Anime card versions

<!-- Made by tools/engine/anime-map.py from engine/anime/cards.tsv: do not edit by hand. -->

With the `anime-effects` setting on (a host sets it; a single player turns on **Anime Effects** in Desktop's Settings → Singleplayer: [playing](playing.md#anime-card-versions)), the 1108 cards below play by their anime effects, ProjectIgnis' unofficial scripts (CardScripts `915c6ff`), in NPC and player duels, and the game shows them as their anime versions: the **card profile**. The other cards, and the 3 retained or held back below, play and show as they always did. The reviewed table is the issue [#60](https://github.com/usersina/yo3-revival/issues/60); an unofficial script loading without an error is not proof of anime accuracy, only that it plays.

## The card profile

A card keeps its Konami id, so it is the card a player already owns, in the decks they already have: under the anime profile it becomes its anime version. A profile is a named set of card data that every part reads (`yo3-server`'s `profile.rs`; the `anime` profile is `engine/anime-cards.json`).

| Part | What changes |
| --- | --- |
| Rules engine | The anime card's script: its effects, stats, types and summoning procedures |
| Client metadata | The client's own card table is rewritten in memory by the connection DLL: kind (Normal, Effect, Spell, Trap...), Spell/Trap kind, Level, ATK and DEF (also numbers that are not multiples of ten, and `?`), attribute, race, and whether the card is a Main or an Extra Deck card |
| Card display | The anime card's effect text under an **[Anime]** line and, when you provide it, its artwork ([below](#artwork)) |
| Saved decks | Cards keep their place in the collection and their quantities in every deck; a card whose class changes (Flame Swordsman: Extra Deck in the game, Main Deck in the anime) moves to the list the profile puts it in, in the server's decks (list, uploads, checks, NPC and official decks) and in your own local deck files (the launcher places them before the game starts, [below](#local-deck-files)), with no manual editing |
| Duel check | `--duel-check` compares the client's view with the engine, and holds the profile's cards to what the profile changes of them (what is the game's own is the client's data, which `card_data.rs` holds equal to the engine's for every card): the first time a profile monster is face-up on the field its base ATK and DEF (a `?` too) must be the profile's, and the self-play (`tests/duel_check.rs`, anime decks of 60 duels by default, 300 with `task check:selfplay`, and decks made of the cards the profile changes) also checks each deck card's Level, race and attribute against the engine's card data (on the field those are the effects' as much as the card's), so a profile that disagrees with what the engine plays fails the check (`a_profile_that_differs_from_the_engine_fails_the_duel_check` proves it fails). The native checkpoints (`[YO3 EXPECT]`) hash the stats the client actually received, which come from the profile's row and the engine's field reports |

The server picks the profile (the `anime-effects` setting, later an event) and pins it: the game fetches it once, when it starts (`GET /web/card-profile` through the launcher, which only a signed-in launcher reaches), and reads its card table once. **A change of profile therefore needs a restart of the game** (Play again), until it is proven that every cached card refreshes safely.

### When the profile changes

- **A server restart activates the profile the saved setting selects**; a live change (`yo3 set anime-effects on|off`) applies to the next request for it. The rules engine reads the same setting at each duel, so it plays the anime scripts exactly while the pinned profile is the anime one.
- **The server remembers what each signed-in game fetched** (the profile's name and hash, by launcher session) and **an open game that loaded another profile than the pinned one is refused every duel**, not just warned: it would play with the card data it started with. It is refused at every way in with a reply the client shows (Auto Duel and the official events' Participate `0x179A`, NPC duels and Create Duel `0x17AE`, a challenge `0x17B8` 201, creating or joining a user event `0x33F5`/`0x33FB`), each with a line from "Server" in the player's chat: close the game and press Play again. Select Deck (`0x22CB`, back to the map; the opponent is released as for any refused deck) is the last gate, so a game that went stale while queued, matched or hosting cannot start either, and a host's Accept from such a game is a decline ([protocol](protocol.md), under "A game with stale card data cannot duel").
- **A game that loaded nothing counts as stale while a profile is pinned**: one that started before the host turned the setting on, or without the connection DLL's profile support (it never fetches), cannot be shown to display the pinned cards. The launcher's own read of the profile, to place the local decks (`?for=decks`), is not the game's fetch and proves nothing. **With the game's own cards pinned (the setting off, or no anime data on the server) every client duels as before**, except one that loaded a profile.
- **A relaunch matches**: Play again fetches the pinned profile (and the launcher places the local decks by it first), so client and engine agree. Desktop's helper polls the pinned profile every 20 seconds and turns the Play button into RESTART THE GAME while it differs from what the helper saw the game load; that is a convenience, the server's refusal is the rule.
- **Switching off and on again keeps every deck's cards and quantities**, in the server's decks and in the local deck files (each pass only moves a card between the Main and Extra lists; nothing is lost, a deck is never deleted, the first version of a changed file is kept once).
- **Missing artwork is not a mismatch**: a card without a picture in `anime-art` keeps the game's own artwork while its stats and text still follow the profile. (The connection DLL reports nothing back, so a profile it fetched but could not apply is not noticed by the server: its log says so.)

## Local deck files

The game keeps your decks as `players/<name>/decks/*.y3d` in its Documents folder, and its deck editor files a card by the card's kind, so a deck saved under another profile holds Flame Swordsman in the wrong list. **The launcher places them before the game is released** (the helper, once it has the session and the profile the game will fetch; `yo3_launcher::decks`): each card the profile covers goes to the list the profile puts it in, by the server's own rule, with every card and copy kept and the others in their order. A deck is never deleted. The first change to a file keeps a copy beside it (`<deck>.y3d.pre-profile`, never overwritten), the profile a player was last adapted to is noted in `players/<name>/revival-profile.txt` (with where each moved card was, so the game's own profile brings it back), and a start with the same profile changes nothing. A file that is not a deck the game wrote, or cannot be written, is left alone and named in the game's log. The folder is the game's own for that server (the original `Yu-Gi-Oh! ONLINE 3` folder for the first server played on, `YO3 Revival/servers/<id>/Yu-Gi-Oh! ONLINE 3` for every other; the Desktop tells the helper where Documents is). A game opened without the launcher (direct start) adapts at the next Play; the server places the deck for every duel meanwhile.

## Artwork

**Which picture a card shows**, first wins: a picture in the player's `pics` folder; a face the player put in `anime-art/card` by hand; a picture the project ships; a downloaded picture; else the game's own artwork (a card the game never had: the stand-in, below). Everything happens on the player's own PC and needs no server (Singleplayer works alone).

- **The `pics` folder, as EDOPro has it** (`crates/yo3-launcher/src/art/pics.rs`): a card's picture named by its passcode, `pics/<passcode>.jpg` or `.png`, any size up to 4096 pixels a side and 24 MB, the shape of a card (EDOPro's 177x254 and 813x1185 pictures, a scan, a drawing of your own). The folder is `pics` beside `anime-art` in the launcher's data folder (`%LOCALAPPDATA%\YO3 Revival\pics`, `~/.local/share/yo3-revival/pics`), or beside `yo3.exe`; EDOPro's own `pics` folder can be copied in as it is. At each start the launcher makes each picture the game's 200x290 face and its thumbnail, for every card of the picture list (the anime and manga versions and the cards the game never had), by the card's anime passcode first and then its official one. The faces made so are listed in `anime-art/card/.pics` with their picture's size and time: a changed picture is made again, and a face whose picture was taken away is removed. A picture that can't be used (not a PNG or JPEG, not a card's shape) is refused and logged, and the card keeps the face it had.
- **Pictures the project ships**: the owner's own artwork for the manga Gods (Obelisk, Slifer, Ra, Dreadroot, Avatar, Eraser) and the anime Divine Serpent Geh, scaled to 200x290 by `tools/engine/shipped-pictures.py` (`--check`; the originals stay with their author) into `crates/yo3-launcher/assets/pics/` and built into the launcher. They take the place of a downloaded picture, never of the player's own.
- **Get pictures** (Desktop, Settings → Game → [Card pictures](launcher.md#card-pictures)): on the player's click, or by itself when the player left **Download automatically** on (setup's **Download card pictures** tick, ticked by default; off for a launcher set up before it), Desktop downloads about 200 MB from ProjectIgnis' picture server (`https://pics.projectignis.org:2096/pics/<passcode>.jpg`, the same pictures EDOPro shows, and each added Field Spell's duel field `field/<passcode>.png`, `engine/anime/fields.tsv`, made the game's 512x512 field), three cards at a time (EDOPro asks for eight) with 0.4 s between each one's requests, a generic `User-Agent` that says only that it is YO3 Revival and nothing about the player, timeouts, three tries per picture (a failed request or a picture that cannot be read, waiting 0.4, 2 and 4 s), and **Cancel** at any moment; the download goes on while the player leaves Settings. Which passcode each card is asked by comes from the reviewed map: `engine/anime/pictures.tsv` (one row per card: Konami id, anime passcode, official passcode), generated from `engine/anime-cards.json` by `tools/engine/anime-pictures.py` (`--check` compares) and compiled into Desktop; the three Gods are fetched by ProjectIgnis' anime passcodes like any card. The cards the game never had are in the same list, by their official passcode (or their anime one when they have an anime version). When the server has no anime picture of a card (a 404) the official card's normal picture is fetched instead (Damage Polarizer, Dark Strike Fighter, Fortune Lady Fire; Temple of the Kings has no anime passcode, so its official picture). Each JPEG is checked before it is decoded (a JPEG, at most 2 MB, between 32 and 2048 pixels, the shape of a card) and then made the game's 200x290 face (bilinear enlargement from the server's 177x254) and its 50x72 thumbnail; anything else is refused and that card keeps the game's artwork. A second click only fetches the cards that still have no picture.
- **Add pictures from a file** takes a `.zip` in the folder's own layout, `card/<Konami id>.png` (200x290) and optionally `mini/<Konami id>.png` (50x72), at the root or inside the zip's single top folder; **Save pictures to a file** writes the folder as such a zip, so a player can pass theirs to a friend or keep them if the server ever goes away. Only those names are read (everything else is ignored and counted, a name that leaves the folder is refused), each entry has a size cap whatever the zip claims (1 MB each, 96 MB in all, 4000 entries), and each picture must be a PNG of exactly the size the folder wants.

**What a card without a picture does.** A card the game never had (#75) has no artwork of the game's to fall back on: until its picture arrives it shows a stand-in, an *Artwork not found* card face that ships with the launcher (`crates/yo3-launcher/assets/no-picture.png`, made by `tools/engine/no-picture.py`, the project's own picture; `added.rs` writes it and its thumbnail into the added cards' folder at each start, and the card's own picture replaces it at the next start after it arrives). For any other card, a picture that is not there for any reason (not downloaded yet, cancelled, the server unreachable or without it, a file refused, or a download that finishes while a game is already open) leaves that card on **the game's own artwork, with the profile's stats and text unchanged**: never a blank or broken picture. Pictures are written whole or not at all (a temporary name, then renamed), so the game never reads a half-written file, and a partly finished download is simply a folder with some cards' pictures (`art.rs`, `art/get.rs` `a_partial_download_leaves_whole_pictures_and_cards_that_keep_the_games_art`). The game reads the folder when it starts, so pictures that arrive while it is open show after it is closed and PLAY is pressed again.

**Never over your own pictures.** Desktop lists the faces its download made in `card/.downloaded`. A face not listed there is the player's own, and neither a later download nor a zip import replaces it (an import reports how many it kept); a face Desktop downloaded is replaced by a picture from a file. Thumbnails keep the existing rule below.

The folder and its files:

- `anime-art/card/<Konami id>.png`: the whole card face as the anime version reads (frame, name, picture, text, stats), a 200x290 PNG like the game's own `data/card/<id>_<art>.png`. One file per Konami id serves all of that card's artworks (Flame Swordsman's two). A player may also copy such files in by hand.
- `anime-art/mini/<Konami id>.png`: optional, the 50x72 thumbnail like `data/mini/<id>_<art>.png` (Edit Deck lists, the duel's field). When it is missing the launcher makes it from the face (the thumbnails it made are listed in `mini/.derived`, made again when the face changes, and never replace one you provided).
- The folder is `%LOCALAPPDATA%\YO3 Revival\anime-art` on Windows and `~/.local/share/yo3-revival/anime-art` on Linux (the launcher's data folder; `$YO3_DESKTOP_DATA/anime-art` when that is set). The launcher creates it, passes it to the game as `YO3_ANIME_ART` (and writes it into the direct-start profile) and logs how many faces it found and which files it skipped (not a PNG, not 200x290). Games started without the launcher look in `anime-art` beside `yo3.exe`.
- A host's players each get their own pictures: the server never sends artwork.

## Shown as the anime card

These cards differ from the game's in what the client draws; the profile covers every difference. (The cards that do not differ are shown with the anime card's text only.)

| Card | What the client shows now |
| --- | --- |
| Alchemy Cycle | subtype: +Counter |
| Ancient Gear Statue | def: 800 -> 500 |
| Anti-Magic Arrows | subtype: -Quick-Play |
| Ape Fighter | level: 4 -> 5 |
| Aquaactress Tetra | race: 64 -> 131072 |
| Arcana Force EX - The Dark Ruler | attribute: 16 -> 32 |
| Arms Regeneration | subtype: -Quick-Play |
| Assault Blackwing - Kusanagi the Gathering Storm | def: 1000 -> 3000 |
| Barox | deck: Main/Extra Deck placement differs (Fusion -> Main Deck)<br>type: +Normal<br>atk: 1380 -> 1800<br>def: 1530 -> 2000 |
| Bickuribox | deck: Main/Extra Deck placement differs (Fusion -> Main Deck)<br>type: +Normal |
| Bicorn Re'em | type: +Tuner |
| Blackwing - Backlash | subtype: +Counter |
| Blade Garoodia the Cubic Beast | flags: -Special Summon only |
| Blast Sphere | atk: 1400 -> 2900 |
| Blazing Bombardment Beast | type: -Effect |
| Booby Trap E | subtype: +Continuous |
| Boost Warrior | type: +Tuner |
| Bowganian | level: 3 -> 4 |
| Burgundy the Magic Elf | attribute: 32 -> 1 |
| Buster Gundil the Cubic Behemoth | flags: -Special Summon only |
| Call of the Haunted | kind: the game's card is a Trap, the anime one a Spell |
| Candelato, the Beast of Light | flags: +Special Summon only |
| Castle of Dark Illusions | flags: -Flip |
| Catapult Warrior | atk: 1000 -> 2000 |
| Chiron the Mage | race: 32768 -> 16384 |
| Chronomaly Crystal Skull | flags: +Special Summon only |
| Chthonian Blast | kind: the game's card is a Trap, the anime one a Spell |
| Clock Resonator | race: 8 -> 32 |
| Conduction Warrior Linear Magnum Plus Minus | flags: -Special Summon only |
| Contract with Exodia | type: +Ritual |
| Converging Wishes | subtype: +Continuous |
| Copycat | kind: the game's card is a Monster, the anime one a Spell |
| Crow Tengu | race: 16 -> 4611686018427387904 |
| Cyber Blader | level: 7 -> 6 |
| Cyber Raider | type: +Normal, -Effect<br>race: 32 -> 1<br>attribute: 32 -> 1 |
| Cyber Tutubon | def: 1600 -> 1500 |
| Daidara-Bocchi | race: 16 -> 4611686018427387904 |
| Dark Garnex the Cubic Beast | flags: -Special Summon only |
| Dark Spell Regeneration | kind: the game's card is a Trap, the anime one a Spell |
| Dark Tinker | level: 2 -> 3 |
| Dark-Eyes Illusionist | flags: -Flip<br>def: 1400 -> 0 |
| Des Feral Imp | type: +Normal, -Effect<br>flags: -Flip<br>race: 524288 -> 8 |
| Different Dimension Dragon | atk: 1200 -> 1400 |
| Divine Evolution | subtype: +Quick-Play |
| Divine Serpent Geh | level: 12 -> 10 |
| Doomcaliber Knight | type: +Normal, -Effect<br>race: 8 -> 16 |
| Dragon Capture Jar | kind: the game's card is a Trap, the anime one a Monster |
| Dragon Master Knight | def: 5000 -> 4000 |
| Dragon Piper | flags: -Flip<br>attribute: 4 -> 32 |
| Drillago | type: +Normal, -Effect<br>attribute: 32 -> 1 |
| Dungeon Worm | type: -Normal, +Effect<br>level: 5 -> 6 |
| Earthbound Immortal Chacu Challhua | def: 2400 -> 1600 |
| Earthbound Immortal Wiraqocha Rasca | atk: 100 -> 1<br>def: 100 -> 1 |
| Earthbound Wave | subtype: -Counter |
| Ectoplasmer | subtype: -Continuous, +Field |
| Egyptian God Slime | atk: 3000 -> -2<br>def: 3000 -> -2 |
| Elemental Hero Divine Neos | atk: 2500 -> 3000 |
| Elemental Hero Flame Wingman | level: 6 -> 8 |
| Elemental Hero Neo Bubbleman | deck: Main/Extra Deck placement differs (Main Deck -> Fusion)<br>flags: -Special Summon only |
| Elemental Hero Prisma | level: 4 -> 5 |
| Energy Drain | kind: the game's card is a Trap, the anime one a Spell |
| Enma's Judgment | subtype: +Counter |
| Evil Hero Infernal Sniper | type: -Effect |
| Exodia Necross | type: +Ritual<br>flags: -Special Summon only |
| Extra Veiler | type: +Tuner |
| Eye of Illusion | subtype: -Quick-Play |
| Fiend's Sanctuary | subtype: +Quick-Play |
| Fiery Fervor | subtype: +Continuous |
| Five-Headed Dragon | deck: Main/Extra Deck placement differs (Fusion -> Main Deck)<br>type: +Ritual |
| Flame Swordsman | deck: Main/Extra Deck placement differs (Fusion -> Main Deck)<br>type: +Normal |
| Flower Cardian Clover with Boar | flags: -Special Summon only |
| Flower Cardian Maple with Deer | flags: -Special Summon only |
| Future Fusion | subtype: -Continuous, +Equip |
| Galaxy Knight | atk: 2800 -> 2000 |
| Gearspring Spirit | flags: -Special Summon only |
| Geira Guile the Cubic King | flags: -Special Summon only |
| Gernia | type: +Normal, -Effect<br>race: 16 -> 8 |
| Gilti-Gearfried the Magical Steel Knight | type: -Effect<br>level: 8 -> 7 |
| Goblin Zombie | type: +Normal, -Effect |
| Goddess Bow | kind: the game's card is a Monster, the anime one a Spell |
| Gold Sarcophagus | subtype: +Continuous |
| Golden Homunculus | flags: +Special Summon only<br>atk: 1500 -> -2<br>def: 1500 -> -2 |
| Gorgon's Eye | subtype: +Continuous |
| Gozuki | race: 16 -> 4611686018427387904 |
| Granadora | attribute: 2 -> 32 |
| Hamon, Lord of Striking Thunder | race: 4096 -> 2097152<br>attribute: 16 -> 64 |
| Harpie's Feather Storm | subtype: +Counter |
| Holding Arms | def: 1200 -> 0<br>attribute: 32 -> 1 |
| Holding Legs | attribute: 32 -> 1 |
| Indiora Doom Volt the Cubic Emperor | flags: -Special Summon only |
| Infinite Dismissal | subtype: -Continuous |
| Interdimensional Matter Transporter | kind: the game's card is a Trap, the anime one a Spell |
| Ipiria | level: 2 -> 3 |
| Ivy Shackles | kind: the game's card is a Trap, the anime one a Spell |
| Jigen Bakudan | flags: -Flip |
| Judgment of Anubis | subtype: -Counter |
| Junk Berserker | atk: 2700 -> 2500 |
| Kuribabylon | atk: 1500 -> -2<br>def: 1000 -> 200 |
| Labyrinth Tank | deck: Main/Extra Deck placement differs (Fusion -> Main Deck)<br>type: +Normal |
| Larvae Moth | type: +Normal, -Effect<br>flags: -Special Summon only |
| Lava Golem | flags: -Special Summon only |
| Learning Elf | race: 2 -> 4 |
| Left Arm Offering | kind: the game's card is a Spell, the anime one a Trap |
| Level Modulation | kind: the game's card is a Spell, the anime one a Trap |
| Life Shaver | subtype: -Continuous |
| Lightforce Sword | kind: the game's card is a Trap, the anime one a Spell |
| Little-Winguard | type: +Normal, -Effect |
| Loki, Lord of the Aesir | race: 2 -> 2097152<br>attribute: 32 -> 64 |
| Long-Tailed Black Horse | race: 16 -> 4611686018427387904 |
| Lord of the Red | def: 2100 -> 2000<br>race: 8192 -> 1 |
| Machine Conversion Factory | subtype: -Equip |
| Magicians Unite | subtype: +Quick-Play |
| Magnet Reverse | subtype: -Quick-Play |
| Megasonic Eye | level: 5 -> 4 |
| Meklord Astro Dragon Asterisk | flags: -Special Summon only |
| Meklord Astro Mekanikle | flags: -Special Summon only |
| Meklord Emperor Granel ∞ | flags: -Special Summon only |
| Meklord Emperor Skiel ∞ | flags: -Special Summon only<br>atk: 2200 -> 0<br>def: 2200 -> 0 |
| Meklord Emperor Wisel ∞ | flags: -Special Summon only<br>atk: 2500 -> 0<br>def: 2500 -> 0 |
| Mind Control | kind: the game's card is a Spell, the anime one a Trap |
| Mirror Barrier | subtype: +Equip |
| Mystical Elf | type: -Normal, +Effect |
| Negate Attack | kind: the game's card is a Trap, the anime one a Spell |
| Neos Wiseman | deck: Main/Extra Deck placement differs (Main Deck -> Fusion)<br>flags: -Special Summon only |
| Nine-Tailed Fox | race: 16 -> 4611686018427387904 |
| Nurikabe | type: +Normal, -Effect<br>race: 16 -> 4611686018427387904<br>attribute: 1 -> 16 |
| Odin, Father of the Aesir | race: 4 -> 2097152<br>attribute: 16 -> 64 |
| Onmoraki | race: 16 -> 4611686018427387904 |
| Over Limit | subtype: +Continuous |
| Pair Cycroid | level: 5 -> 6 |
| Paladin of Dark Dragon | race: 8192 -> 1 |
| Perfect Machine King | deck: Main/Extra Deck placement differs (Main Deck -> Fusion)<br>def: 1500 -> 2200 |
| Phantasm Emperor Trilojig | type: -Effect |
| Photon Thrasher | flags: -Special Summon only |
| Prediction Princess Petalelf | level: 3 -> 2 |
| Pumpkin Carriage | def: 300 -> 800 |
| Pumpking the King of Ghosts | atk: 1800 -> 1500 |
| Rainbow Dark Dragon | attribute: 32 -> 16 |
| Rapid Warrior | level: 4 -> 3 |
| Raviel, Lord of Phantasms | race: 8 -> 2097152<br>attribute: 32 -> 64 |
| Reaper of the Cards | flags: -Flip<br>atk: 1380 -> 1800<br>def: 1930 -> 2000 |
| Rebellion | subtype: -Quick-Play |
| Red Cocoon | subtype: +Continuous |
| Red-Eyes Black Dragon Sword | kind: the game's card is a Monster, the anime one a Spell |
| Red-Eyes Darkness Metal Dragon | flags: +Special Summon only |
| Righty Driver | attribute: 1 -> 32 |
| Rocket Hermos Cannon | kind: the game's card is a Monster, the anime one a Spell |
| Rose Lover | level: 1 -> 4 |
| Royal Straight | subtype: -Quick-Play |
| Skull Dice | kind: the game's card is a Trap, the anime one a Spell |
| Snow Plow Hustle Rustle | flags: +Special Summon only |
| Soul Taker | subtype: +Quick-Play |
| Speedroid Den-Den Daiko Duke | atk: 1000 -> 1200<br>def: 1000 -> 600 |
| Speedroid Terrortop | flags: +Special Summon only |
| Spell Absorption | subtype: +Quick-Play, -Continuous |
| Stardust Spark Dragon | type: +Tuner |
| Subspace Battle | subtype: +Continuous |
| Supersonic Skull Flame | atk: 2600 -> 3000<br>def: 2000 -> 2300 |
| Swordstalker | type: -Normal, +Effect |
| Synkron Resonator | def: 100 -> 300 |
| T.G. Recipro Dragonfly | def: 300 -> 100 |
| Tenma the Sky Star | def: 1000 -> 0<br>attribute: 16 -> 1 |
| The Eye of Truth | kind: the game's card is a Trap, the anime one a Spell |
| The Legendary Fisherman III | flags: -Special Summon only |
| The Wicked Avatar | race: 8 -> 2097152<br>attribute: 32 -> 64 |
| The Wicked Dreadroot | race: 8 -> 2097152<br>attribute: 32 -> 64 |
| The Wicked Eraser | race: 8 -> 2097152<br>attribute: 32 -> 64 |
| Theinen the Great Sphinx | flags: -Special Summon only |
| Thor, Lord of the Aesir | race: 32768 -> 2097152<br>attribute: 1 -> 64 |
| Time Magic Hammer | kind: the game's card is a Monster, the anime one a Spell |
| Time Maiden | flags: +Special Summon only<br>race: 4 -> 2 |
| Toon Rollback | subtype: +Quick-Play |
| Tragedy | kind: the game's card is a Trap, the anime one a Spell |
| Trap Eater | type: -Tuner |
| Ultimaya Tzolkin | level: 12 -> 0 |
| Uria, Lord of Searing Flames | race: 128 -> 2097152<br>attribute: 4 -> 64 |
| Virus Cannon | kind: the game's card is a Trap, the anime one a Spell |
| Vulcan Dragni the Cubic King | flags: -Special Summon only |
| Wall of Ivy | flags: -Flip |
| Wall Shadow | deck: Main/Extra Deck placement differs (Main Deck -> Fusion)<br>flags: -Special Summon only |
| White Night Dragon | attribute: 2 -> 32 |
| Zoma the Spirit | subtype: -Continuous |
| Zombie Warrior | deck: Main/Extra Deck placement differs (Fusion -> Main Deck)<br>type: +Normal |

## Released categories

A card is released only when the client side of each difference is proven: the connection DLL shows it, the deck rule places it and the duel check holds the engine to it. The proof set (Flame Swordsman, Mystical Elf, Negate Attack) came first: Normal and Effect, Monster and Spell/Trap, Main and Extra Deck, text and artwork, end to end. Then, category by category, the held cards that differ in that category (and in nothing else a hold names) were released, each with a test card (`tests/card_profile.rs`: the row and its deck placement), a real-core scenario in which the changed property matters (`tests/anime_cards.rs`) and the anime self-play duel checks with the category on (`tests/duel_check.rs`). `PROFILE_COVERS` in `tools/engine/anime-map.py` lists them; `tools/engine/anime-map.py --releases` says what a category would still release (nothing now).

| Category | What the client shows | Cards that differ | Test card and scenario |
| --- | --- | ---: | --- |
| flags | nothing: Flip and Special Summon only are shown nowhere, the engine plays the anime card | 38 | Wall of Ivy: its token comes when it is attacked face-up |
| subtype | a Spell or Trap's own kind (Continuous, Quick-Play, Equip, Field, Counter) | 33 | Fiend's Sanctuary: a Quick-Play Spell, activated on the opponent's turn |
| type | Normal, Effect, Tuner, Ritual and the other kinds of monster | 29 | Boost Warrior: a Tuner, so it Synchro Summons |
| deck | Main or Extra Deck: a Fusion Monster is an Extra Deck card, a Normal one a Main Deck card | 10 | Perfect Machine King: a Fusion Monster, Fusion Summoned from the Extra Deck |
| level | Level | 16 | Rapid Warrior: Level 3, so it makes the Level 6 Synchro Monster |
| attribute | attribute | 22 | Granadora: DARK, so Umiiruka does not raise it |
| race | type of monster (Warrior, Beast...) | 27 | Chiron the Mage: a Beast, so Sogen does not raise it |
| atk | ATK, also a number that is not a multiple of ten, and `?` | 17 | Pumpking the King of Ghosts: 1500 ATK, the damage it takes |
| def | DEF, as ATK | 23 | Earthbound Immortal Chacu Challhua: 1600 DEF |
| kind | Monster, Spell or Trap | 21 | Mind Control: a Trap, activated on the opponent's turn |

Negate Attack is the pinned database's anime card (a Quick-Play Spell that negates the attack and ends the Battle Phase), not the Counter Trap the game has; the version is the issue's open era decision, shown here so it can be checked in play.

Every reviewed card has one disposition: anime enabled, the game's version retained as the default with a reason (Time Wizard and Thousand Dragon, reviewed together, and Temple of the Kings), or held for a technical fix (none now). Power Bond (it stays Power Bond and is treated as Polymerization), Multiply and Cloning (the copy shows as the monster itself), the Sphinxes that summon themselves from the Deck, Theinen the Great Sphinx (its trigger from the Deck: offered, accepted and declined, in tests and in the real client) and Clear Vice Dragon and Blackwing - Aurora the Northern Lights (the game's "?" ATK kept by a corrected record, [below](#upstream-scripts-with-the-games-)) are released, each with a test in `tests/anime_cards.rs`.

**Source of truth for effects:** EDOPro/ProjectIgnis's anime scripts at the pinned commit. Effects are not re-checked against the episodes; a disagreement is fixed upstream or with a documented override in `engine/overrides/`. Three exceptions (#60): cards for which ProjectIgnis has only a placeholder (Dark Strike Fighter and Fortune Lady Fire) are researched and get our own record and script ([below](#reconstructions)); the six Gods play their manga versions, not the anime ones (the owner's choice, [below](#the-gods-manga-versions)); and Skill Drain against the Gods was a bug, fixed by an override of Skill Drain (`engine/overrides/c82732705.lua`, which changes only how it treats the Gods; every other monster is as before). The Gods are unaffected by most effects, but Skill Drain, when activated, negates the effects of the Gods already on the field until the end of that turn; then they come back, though Skill Drain stays face up. Ra's ATK (the Tributes' total) is 0 for the rest of that turn and the total again from the next one. A God summoned while Skill Drain is already face up is not affected at all. Each activation counts on its own, as the Gods' text says other cards' effects apply to them for 1 turn only: a second copy, or the same card activated again, negates the Gods on the field for that turn, and a God that leaves the field and comes back is a new card, unaffected by the Skill Drain already face up and negated by the next activation. The end-of-turn recovery is the engine's reset of a marker on the God, not an effect, so no negation can hold it back. ProjectIgnis' own Skill Drain negates the Gods for as long as it stays face up, which their text rules out. With the setting off, the official Gods and Skill Drain are the game's. Each point has a real-core test in `tests/anime_reconstructions.rs` and `tests/manga_gods.rs`.

## Reconstructions

Where ProjectIgnis has no usable script, the data record and the script are ours (`engine/anime/records.json`, `engine/overrides/`) and the card's text in the game says it is a reconstruction. Everything else about the card (the engine, the profile, the duel check, the deck placement) is as for any other mapped card; the official (standard) card, its record and its script do not change.

| Card | Anime card | Text the game shows | Basis |
| --- | --- | --- | --- |
| Dark Strike Fighter | 513000079 | [Anime card, a reconstruction of episodes 21 and 134: not verified] 1 Tuner + 1 or more non-Tuner monsters<br>During either Main Phase, once per turn for each copy of this card: You can Tribute 1 other monster you control; inflict damage to your opponent equal to the Tributed monster's Level (as it was when Tributed) x 200. This card cannot attack during the turn you activate this effect. | The placeholder row has 2700 ATK and no script. Stats: 2600/1800, Level 7, DARK Machine Synchro Effect. The effect is a community reconstruction of 5D's episodes 21 and 134, unverified. |
| Fortune Lady Fire | 511247002 | [Anime card, a reconstruction] This card's ATK/DEF become its Level x 200. Once per turn, during your Standby Phase: Increase this card's Level by 1 (max. 12). When this card is Special Summoned face-up in Attack Position, by any card or procedure (no "Fortune Lady" card needed): Target 1 face-up monster your opponent controls; destroy that target, and if you do, inflict damage to your opponent equal to the destroyed monster's ATK as it was before it was destroyed. | The placeholder row only says 'same as OCG'. The official card with one change: the destroy trigger works when this card is Special Summoned face-up in Attack Position by any means, with no Fortune Lady source required. The target (1 face-up monster the opponent controls) is the official card's, the rule the anime card's text gives too. |

### Dark Strike Fighter (8035)

A Level 7 DARK Machine Synchro/Effect Monster, 2600/1800 (the upstream placeholder had 2700 ATK). The rules below are the community's
reconstruction of 5D's episodes 21 and 134, not verified against the footage; where it left room, the choice is ours.

- Summoned with the Synchro procedure the game already has (1 Tuner + 1 or more non-Tuner monsters).
- An ignition effect, usable in either of your Main Phases, once per turn **for each copy** (not "by name").
- Cost: Tribute another monster you control (this card itself can never be the Tribute). Its Level is taken when it is Tributed.
- Effect: inflict that Level x 200 damage to your opponent. The amount belongs to the activation, so it is dealt even if Dark Strike Fighter
  has left the field before the effect resolves.
- Attack restriction, our interpretation of "this card cannot attack during the turn you activate this effect": the effect cannot be
  activated if that copy has already declared an attack this turn, and activating it forbids that copy to attack for the rest of the turn.
  The restriction is installed at activation, so negating the effect does not lift it, and it ends with the turn.

### Fortune Lady Fire (8302)

The official card (ATK/DEF = its Level x 200, the Level up by 1 in each of your Standby Phases to at most 12) with one change: its destroy
effect triggers whenever it is Special Summoned face-up in Attack Position, by any means. No "Fortune Lady" source is needed, and a Special
Summon procedure with no effect that activates counts (Monster Reborn, a Fortune Lady effect, anything). Special Summoned in Defense
Position, or Normal Summoned, it does not trigger. The target is the official card's (1 face-up monster your opponent controls),
the rule the anime card's text gives too; if the opponent has none, the trigger is not activated. The destruction and the damage go together: nothing destroyed
(a protected monster, one that left the field before the effect resolved) means no damage, and the damage is the destroyed monster's ATK
as it was before it was destroyed.

### Skill Drain and the Gods

See above: not a reconstruction but a fix (`engine/overrides/c82732705.lua`); it applies to the six manga Gods. Slifer's and Ra's ATK and DEF (Ra's total of the Tributes and its Special Summon gain, Slifer's 1000 per card in the hand) are the God itself, like a printed ∞: Skill Drain, or any negation, never takes them (`crates/yo3-engine/src/guards.lua`); the God's other effects stay negated. Their original ATK is that same value, so the field shows it white.

### The Gods' manga versions

Obelisk the Tormentor, Slifer the Sky Dragon and The Winged Dragon of Ra, and the Wicked Gods (Dreadroot, Avatar and Eraser) play
ProjectIgnis' manga scripts (513000134-139), labelled `[Manga]` in the profile. Each has a Divine Hierarchy, a rule of the duel rather than
an effect of the card, so Skill Drain does not take it: Ra and Avatar are 2, the others 1. A God is unaffected by Spell/Trap effects
that would make it leave the field and by other monsters' effects, except a monster with the same or a higher Hierarchy; it is not destroyed
by battle with a monster of a lower Hierarchy (an ordinary monster is 0), and its controller takes no damage from that battle; Special
Summoned, it goes back where it came from at the End Phase, except a Ra that The Winged Dragon of Ra - Sphere Mode summons (a house rule:
it is Ra out of its sphere form, `proc_unofficial.lua`), which also keeps Sphere Mode's 4000 ATK/DEF past the 1-turn limit on other cards' effects. Their own effects: Obelisk's Soul Energy Max (in the Battle Phase, Tribute
two monsters: it attacks with infinite ATK, damage of a hundred times the opponent's LP); Slifer's ATK of 1000 per card in the hand;
Ra's the Tributes' total; Dreadroot halves every other monster's ATK and DEF but a Divine-Beast's; Avatar is 1 stronger than the strongest
other monster; Eraser is 1000 per card the opponent controls and takes every monster with it when it goes. The Wicked Gods' rows keep the
game's Type and Attribute; the profile shows them as the manga cards' (DIVINE, Divine-Beast).

Infinite ATK (Obelisk's Soul Energy Max, the anime Geh) is one value to the engine: any ATK, DEF or LP of 9,999,999 or more
is ∞, and finite changes leave it (below), and the Hierarchy settles every meeting
(`tests/manga_gods.rs`): Avatar matches infinity rather than going 1 above it, a tie that Avatar survives and Obelisk
does not; Ra can't be destroyed by Soul Energy Max, nor Obelisk by Geh, and their controllers take no damage from it; Geh,
with no Hierarchy, is destroyed in a tie with Obelisk. Ring of Destruction can't destroy a God, so it deals no damage;
the anime Geh it destroys deals its infinite ATK to both players at once, a draw. ∞ is one value (`crates/yo3-engine/src/guards.lua`,
rules of ours, `tests/infinite_lp.rs`): any LP, ATK or DEF of 9,999,999 or more becomes exactly ∞, and a finite cost,
damage, gain or ATK change leaves it as it is (Premature Burial's 800, Dian Keto's 1000, Axe of Despair, Shadow Spell,
Megamorph's half); ∞ against ∞ is a tie. An amount that is itself ∞ moves as is: Mystik Wok on Geh gives ∞ LP, Solemn
Judgment's or Riryoku's half of ∞ leaves ∞ (and Riryoku's monster gains ∞), Yu-Jo Friendship gives both players ∞, Ra
revived pays all but 1 and has ∞ ATK, De-Fusion on it gives ∞ back, Granel's ATK is the ∞ LP. "LP becomes X" is X (Life
Equalizer, the anime Rasca, Self-Destruct Button; Reversal Quiz swaps ∞). Infinite damage is infinite: the scripts' own
"100 times the LP" (Soul Energy Max, Geh's attack), effect damage of 9,999,999 or more (Ring of Destruction on Geh) and
battle damage from a monster with infinite ATK (Avatar risen to infinity), directly or through a monster with finite
ATK, all take every LP a player has, ∞ LP too; the core's 32 bits once wrapped the largest into a gain. Half of infinity
is still infinite: Dreadroot halves every other monster but an infinite ATK or DEF (`engine/overrides/c513000137.lua`),
so Geh under it keeps its infinite damage and Avatar ties it at infinity.
The anime Geh's infinity is printed (its card says "ATTACK ∞"): it is the card's ATK, not an effect, though the script can
only give it as ATK "?" and an effect. So Skill Drain negates Geh's effects but leaves its infinite ATK, and other cards'
effects that change ATK (The Seal of Orichalcos, Axe of Despair, Shrink, Shield & Sword) don't touch it. Its original ATK
is infinite too, so the field shows its ∞ in white and an effect's ∞ (Soul Energy Max, Avatar) in blue (`guards.lua`'s
list of printed infinities, a rule of ours; [adding cards](added-cards.md#infinite-atk-and-lp)).
A God's control can't switch (Change of Heart and Creature Swap find no target), the opponent can't Tribute it (Sphere
Mode takes other monsters) and Shrink halves it for the turn. Book of Moon turns it face-down, as the manga text only keeps
a God from Spell/Trap effects that would make it leave the field; but face-down it is still a God (its Hierarchy is the
card's, as against Skill Drain: Raigeki Break still can't destroy it), and as other cards' effects apply to it for 1 turn,
it is face-up in Attack Position again from the end of that turn. `tests/duel_check.rs` `duels_with_the_gods` self-plays
random decks of the Gods, Geh's Orichalcos line and these cards.

One fix to the shared procedure (`engine/overrides/proc_unofficial.lua`): the upstream Hierarchy check compared a God with a monster
without a Hierarchy as if that monster outranked it, so a stronger ordinary monster destroyed a God by battle. A monster without one is
now Hierarchy 0. Infinite ATK shows on the field as ∞ and ∞ LP in the LP disc (the connection DLL's `duel-numbers.h`).

### Upstream scripts with the game's "?"

Clear Vice Dragon and Blackwing - Aurora the Northern Lights play by ProjectIgnis' scripts, unchanged. Their pinned database rows spell the card's "?" ATK as 0, where the game shows "?" (-2, as the official card has it), and the profile has no way to show a 0 as "?". So the row is corrected to the game's "?" in our record and the script is the upstream one (the record's `upstream_script`): the card keeps the game's "?" in every client panel, and the core plays a "?" base ATK as 0 on the field, exactly what the 0 would give. Neither script sets an ATK of its own: Clear Vice Dragon doubles its target's ATK in the Damage Step, Aurora copies the Synchro Monster it banishes (base ATK included).

| Card | Anime card | Corrected row |
| --- | --- | --- |
| Clear Vice Dragon | 513000096 | ATK ? (-2), DEF 0, Level 8 |
| Blackwing - Aurora the Northern Lights | 511002602 | ATK ? (-2), DEF 0, Level 10 |
| Divine Serpent Geh | 170000170 | ATK ? (-2), DEF 0, Level 10 |
| Pumpkin Carriage | 511000432 | type 0x21 (the pinned database marks this monster a Token (0x4021), so a copy sent to the hand or the Deck would vanish as a Token does. Its type is the official card's, an Effect Monster (0x21).) |
| Iron Hans | 511001416 | type 0x21 (the pinned database marks this monster a Token (0x4021), so a copy sent to the hand or the Deck would vanish as a Token does. Its type is the official card's, an Effect Monster (0x21).) |
| Iron Knight | 511001415 | type 0x21 (the pinned database marks this monster a Token (0x4021), so a copy sent to the hand or the Deck would vanish as a Token does. Its type is the official card's, an Effect Monster (0x21).) |
| Hexe Trude | 511000434 | type 0x21 (the pinned database marks this monster a Token (0x4021), so a copy sent to the hand or the Deck would vanish as a Token does. Its type is the official card's, an Effect Monster (0x21).) |
| The Eye of Timaeus | 170000152 | type 0x2 (the pinned database's row has no type (0) and no archetype, so the card would be neither a Spell nor a Monster. Its type and archetype are the official card's (a Normal Spell, a "Legendary Dragon").) |
| The Fang of Critias | 170000151 | type 0x2 (the pinned database's row has no type (0) and no archetype, so the card would be neither a Spell nor a Monster. Its type and archetype are the official card's (a Normal Spell, a "Legendary Dragon").) |
| The Claw of Hermos | 170000153 | type 0x2 (the pinned database's row has no type (0) and no archetype, so the card would be neither a Spell nor a Monster. Its type and archetype are the official card's (a Normal Spell, a "Legendary Dragon").) |
| Legend of Heart | 170000201 | type 0x2 (the pinned database's row has no type (0) and no archetype, so the card would be neither a Spell nor a Monster. Its type and archetype are the official card's (a Normal Spell).) |
| Quick Summon | 100000078 | type 0x10002 (the pinned row's 0x14002 carries TYPE_TOKEN (0x4000) on a Quick-Play Spell, which no card has. It is 0x10002, as the printed Quick Summon.) |
| Tenma the Sky Star | 511002012 | type 0x21 (the pinned database marks this monster a Token (0x4021), so a copy sent to the hand or the Deck would vanish as a Token does (the added cards' smoke found it, 2026-12-21). Its type is the official card's, an Effect Monster (0x21).) |

Temple of the Kings (5231) keeps the game's version: its anime rules would need a reconstruction of Duel Monsters episodes 87 and 89 (which cards the sealed-card effect may seal, the set restrictions, how far the protection reaches, the release costs and when the card is lost). The upstream script mixes the original, later and printed rules, so it is never enabled; nothing is implemented.

## Played as their anime versions

| Card | Anime card | Notes |
| --- | --- | --- |
| 1st Movement Solo | 511002490 |  |
| Acorno | 511027110 |  |
| Advanced Crystal Beast Amber Mammoth | 511001135 |  |
| Advanced Crystal Beast Amethyst Cat | 511001115 |  |
| Advanced Crystal Beast Cobalt Eagle | 511001111 |  |
| Advanced Crystal Beast Emerald Tortoise | 511001134 |  |
| Advanced Crystal Beast Ruby Carbuncle | 511001114 |  |
| Advanced Crystal Beast Sapphire Pegasus | 511001101 |  |
| Advanced Crystal Beast Topaz Tiger | 511001148 |  |
| Afterglow | 511050013 |  |
| Alchemy Cycle | 511027026 |  |
| Allure Dance | 511310037 |  |
| Allure Palace | 511310036 |  |
| Amazoness Chain Master | 810000028 |  |
| Amazoness Empress | 511002962 |  |
| Amazoness Hall | 511002964 |  |
| Amazoness Hot Spring | 511002966 |  |
| Amazoness Pet Liger | 511002963 |  |
| Amazoness Spy | 511009055 |  |
| Amplifier | 810000042 |  |
| Amulet Dragon | 170000158 |  |
| Ancient Gear Explosive | 511024009 |  |
| Ancient Gear Howitzer | 511009307 |  |
| Ancient Gear Hunting Hound | 511001539 |  |
| Ancient Gear Reborn | 511001542 |  |
| Ancient Gear Statue | 500000006 |  |
| Ancient Pixie Dragon | 511002202 |  |
| Andro Sphinx | 513000028 |  |
| Anti-Magic Arrows | 513000121 |  |
| Ape Fighter | 511001396 |  |
| Ape Magician | 511001395 |  |
| Apparition | 100000502 |  |
| Apple Magician Girl | 511600048 |  |
| Apple of Enlightenment | 100000545 |  |
| Aqua Jet | 810000031 |  |
| Aquaactress Tetra | 810000075 |  |
| Aquarium Lighting | 810000077 |  |
| Aquarium Set | 810000078 |  |
| Arcana Force 0 - The Fool | 511016002 |  |
| Arcana Force EX - The Dark Ruler | 511005639 |  |
| Arcana Force EX - The Light Ruler | 511003201 | names other anime cards |
| Arcana Force VII - The Chariot | 511016000 |  |
| Arcana Force XV - The Fiend | 100000116 |  |
| Aria the Melodious Diva | 511002486 |  |
| Armityle the Chaos Phantom | 511000253 | names other anime cards |
| Armored Cybern | 511002821 |  |
| Arms Regeneration | 511000926 |  |
| Assault Armor | 511777005 |  |
| Assault Blackwing - Kusanagi the Gathering Storm | 511001969 |  |
| Assault Blackwing - Onimaru the Divine Thunder | 511002083 |  |
| Assault Blackwing - Raikiri the Rain Shower | 511001955 |  |
| Assault Blackwing - Sohaya the Rain Storm | 511002042 |  |
| Assault Mode Activate | 511002480 |  |
| Attack Guidance Armor | 511002051 |  |
| Aurora Wing | 511002545 |  |
| Background Dragon | 511030062 |  |
| Bacon Saver | 511013031 |  |
| Barox | 511002909 |  |
| Barrel Dragon | 511000769 |  |
| Bat, the Forest Ninja | 100000340 |  |
| Battle Break | 511247008 |  |
| Battle Fusion | 513000161 |  |
| Battle of Sleeping Spirits | 511002899 | names other anime cards |
| Battle Waltz | 511002844 | makes Waltz Token |
| Battlefield Tragedy | 511000714 |  |
| Battleguard King | 511002035 |  |
| Battleguard Rage | 511015110 |  |
| Battlewasp - Arbalest the Rapidfire | 511001942 |  |
| Battlewasp - Azusa the Ghost Bow | 511001947 |  |
| Battlewasp - Ballista the Armageddon | 511001948 |  |
| Battlewasp - Dart the Hunter | 511001943 |  |
| Battlewasp - Halberd the Charge | 511001941 |  |
| Battlewasp - Hama the Conquering Bow | 511001949 |  |
| Battlewasp - Nest | 511001951 |  |
| Battlewasp - Pin the Bullseye | 511001944 |  |
| Battlewasp - Sting the Poison | 511001946 |  |
| Battlewasp - Twinbow the Attacker | 511001945 |  |
| Battlin' Boxer Headgeared | 511016004 |  |
| Battlin' Boxer Rib Gardna | 511003088 |  |
| Beelze of the Diabolic Dragons | 511001992 |  |
| Beelzeus of the Diabolic Dragons | 511001993 |  |
| Berserk Dragon | 511000378 |  |
| Berserker Soul | 511600130 |  |
| Bickuribox | 511002614 |  |
| Bicorn Re'em | 511002882 |  |
| Big Jaws | 511001766 |  |
| Black Feather Beacon | 810000052 |  |
| Black Garden | 511014000 | makes Rose Token |
| Black Illusion | 100000536 |  |
| Black Mamba | 511002282 |  |
| Black Rose Moonlight Dragon | 511002831 |  |
| Black-Winged Dragon | 511027112 |  |
| Blackboost | 810000051 |  |
| Blackwing - Aurora the Northern Lights | 511002602 |  |
| Blackwing - Backlash | 511030014 |  |
| Blackwing - Boreas the Sharp | 511600076 |  |
| Blackwing - Calima the Haze | 511002623 |  |
| Blackwing - Gladius the Midnight Sun | 511002664 |  |
| Blackwing - Gofu the Vague Shadow | 511002081 | makes Vague Shadow Token |
| Blackwing - Gram the Shining Star | 511001962 |  |
| Blackwing - Harmattan the Dust | 700000001 |  |
| Blackwing - Hillen the Tengu-wind | 511247014 |  |
| Blackwing - Hurricane the Tornado | 511013029 |  |
| Blackwing - Kris the Crack of Dawn | 511002665 |  |
| Blackwing - Pinaki the Waxing Moon | 511003115 |  |
| Blackwing - Sharnga the Waning Moon | 511000767 |  |
| Blackwing - Silverwind the Ascendant | 511001954 |  |
| Blackwing - Steam the Cloak | 511002726 | makes Steam Token; names other anime cards |
| Blackwing - Tornado the Reverse Wind | 511002040 |  |
| Blackwing - Vayu the Emblem of Honor | 511002219 |  |
| Blackwing - Zephyrus the Elite | 511001961 |  |
| Blade Garoodia the Cubic Beast | 511004438 |  |
| Blast Held by a Tribute | 511005091 |  |
| Blast Sphere | 511002509 | names other anime cards |
| Blazing Bombardment Beast | 511002225 |  |
| Blizzard Falcon | 511002546 |  |
| Blizzard Thunderbird | 511002544 |  |
| Blue Flame Swordsman | 511756000 |  |
| Blue-Eyes Alternative White Dragon | 511013026 |  |
| Blue-Eyes Chaos MAX Dragon | 511013021 |  |
| Blue-Eyes Shining Dragon | 511002418 |  |
| Bond Between Teacher and Student | 511600266 |  |
| Bonfire | 170000121 |  |
| Booby Trap E | 511001283 |  |
| Boon of the Meklord Emperor | 511002378 |  |
| Boost Warrior | 511600376 |  |
| Bowganian | 511005647 |  |
| Brain Control | 511002549 |  |
| Break Away | 511106010 |  |
| Bright Star Dragon | 511001435 |  |
| Bubble Bringer | 511002850 |  |
| Burgundy the Magic Elf | 511000826 |  |
| Burial from a Different Dimension | 511002813 |  |
| Burning Dragon | 511002175 |  |
| Burning Land | 511002578 |  |
| Burning Soul | 513000011 |  |
| Buster Gundil the Cubic Behemoth | 511004439 |  |
| Bye Bye Damage | 511001567 |  |
| Byroad Sacrifice | 511756006 |  |
| Call of the Haunted | 511002048 |  |
| Candelato, the Beast of Light | 511000647 |  |
| Canon the Melodious Diva | 511002488 |  |
| Card Breaker | 810000050 |  |
| Card of Demise | 511001149 |  |
| Card of Sacrifice | 511002552 |  |
| Card of Safe Return | 511000258 |  |
| Card of Sanctity | 511001126 |  |
| Cardcar D | 511001770 |  |
| Cards for Black Feathers | 810000056 |  |
| Cards of Consonance | 511600013 |  |
| Castle of Dark Illusions | 511002167 |  |
| Catapult Turtle | 511004015 |  |
| Catapult Warrior | 511001983 |  |
| Chaos Ancient Gear Giant | 700000028 | names other anime cards |
| Chaos Burst | 511002837 |  |
| Chaos Core | 100000257 |  |
| Chaos Form | 511002984 |  |
| Chaos Infinity | 511002527 |  |
| Chaos King Archfiend | 511009313 |  |
| Checksum Dragon | 511030013 |  |
| Chevalier de Fleur | 511002227 |  |
| Chimeratech Fortress Dragon | 511002463 |  |
| Chimeratech Overdragon | 511002108 |  |
| Chiron the Mage | 511310000 |  |
| Chosen One | 513000116 |  |
| Chronomaly Aztec Mask Golem | 511023001 |  |
| Chronomaly Cabrera Trebuchet | 511020011 |  |
| Chronomaly Colossal Head | 511023002 |  |
| Chronomaly Crystal Skull | 511002861 |  |
| Chronomaly Moai | 511002862 |  |
| Chronomaly Winged Sphinx | 511002863 |  |
| Chthonian Alliance | 511002542 |  |
| Chthonian Blast | 511002541 |  |
| Chthonian Soldier | 511001211 |  |
| Clear Effector | 511001459 |  |
| Clear Kuriboh | 511018001 |  |
| Clear Vice Dragon | 513000096 | names other anime cards |
| Clear Wall | 513000165 |  |
| Clear Wing Synchro Dragon | 511002034 |  |
| Clock Resonator | 511002880 |  |
| Clockwork Night | 511000405 |  |
| Cloning | 511600007 | makes copies of a monster |
| Cloudian - Eye of the Typhoon | 511001786 |  |
| Cocoon of Evolution | 511600069 | names other anime cards |
| Combat Wheel | 511002690 |  |
| Conduction Warrior Linear Magnum Plus Minus | 170000116 | names other anime cards |
| Contact | 511600382 |  |
| Contract with Don Thousand | 511001186 |  |
| Contract with Exodia | 511000241 |  |
| Converging Wishes | 513000056 |  |
| Convert Contact | 511600348 |  |
| Copy Plant | 511003025 |  |
| Copycat | 511002387 | names other anime cards |
| Cosmic Compass | 511600432 | makes Compass Token |
| Cost Down | 511002540 |  |
| Crane Crane | 511013010 |  |
| Creation Resonator | 511002603 |  |
| Crimson Blader | 511001501 |  |
| Crimson Fire | 511010530 |  |
| Crimson Mefist | 511001274 |  |
| Crow Tengu | 100001002 |  |
| Crush Card Virus | 513000009 |  |
| Crystal Beacon | 511002946 |  |
| Crystal Beast Ruby Carbuncle | 511001823 |  |
| Crystal Counter | 511001108 |  |
| Crystal Pair | 511001129 |  |
| Crystal Rose | 511002976 | names other anime cards |
| Crystal Wing Synchro Dragon | 511003047 | names other anime cards |
| Cubic Karma | 511004442 |  |
| Cubic Mandala | 511004440 |  |
| Cubic Rebirth | 511004436 |  |
| Cubic Wave | 511004444 |  |
| Curse Reflection Doll | 500000152 |  |
| Cyber Angel Vrash | 511009071 |  |
| Cyber Blader | 511001600 |  |
| Cyber Emergency | 511002288 |  |
| Cyber Petit Angel | 511001521 |  |
| Cyber Phoenix | 511007022 |  |
| Cyber Prima | 511001598 |  |
| Cyber Raider | 511002828 |  |
| Cyber Tutubon | 511009311 |  |
| Cyber Valley | 511002464 |  |
| Cyberdark Dragon | 511001117 |  |
| Cyberdark Edge | 511001146 |  |
| Cyberdark Horn | 511001124 |  |
| Cyberdark Keel | 511001123 |  |
| Cybernetic Hidden Technology | 511002826 |  |
| Cyclone Blade | 511000309 |  |
| Cyclone Boomerang | 511023008 |  |
| D - Burst | 511000311 |  |
| D - Time | 511002728 |  |
| D Cubed | 511000308 | names other anime cards |
| D-Fusion | 511106009 |  |
| D2 Shield | 511002879 |  |
| Daidara-Bocchi | 100000256 |  |
| Damage Polarizer | 511003243 |  |
| Dandylion | 511005643 | makes Fluff Token |
| Dark Alligator | 511002155 | makes Alligator Token |
| Dark Bribe | 511013023 |  |
| Dark Corridor | 511000468 |  |
| Dark Cure | 511247006 |  |
| Dark Diviner | 511600138 |  |
| Dark Element | 511000138 |  |
| Dark Garnex the Cubic Beast | 511004437 |  |
| Dark Guardian | 511000137 |  |
| Dark Magic Curtain | 511002532 |  |
| Dark Magic Twin Burst | 100000104 |  |
| Dark Magician Girl the Dragon Knight | 170000157 |  |
| Dark Renewal | 100000073 |  |
| Dark Sanctuary | 511000119 | names other anime cards |
| Dark Spell Regeneration | 810000002 |  |
| Dark Strike Fighter | 513000079 |  |
| Dark Summoning Beast | 513000106 | names other anime cards |
| Dark Tinker | 511014001 |  |
| Dark-Eyes Illusionist | 511002416 |  |
| Darklord Descent | 100000265 |  |
| Darkness Neosphere | 511310113 | names other anime cards |
| Darksea Rescue | 511002818 |  |
| Deep Diver | 511021001 |  |
| Deep-Eyes White Dragon | 511247010 |  |
| Demiurge Ema | 511000609 | names other anime cards |
| Des Feral Imp | 511002513 |  |
| Designer Frightfur | 511050010 |  |
| Destiny End Dragoon | 511002195 |  |
| Destiny Hero - Blade Master | 511027000 |  |
| Destiny Hero - Captain Tenacious | 511018024 |  |
| Destiny HERO - Celestial | 100000275 |  |
| Destiny HERO - Dark Angel | 100000274 |  |
| Destiny HERO - Decider | 511013033 |  |
| Destiny Hero - Dogma | 511002729 |  |
| Destiny Hero - Dreadmaster | 511806001 |  |
| Destiny HERO - Dreamer | 511004407 |  |
| Destiny HERO - Dusktopia | 511009376 |  |
| Destiny HERO - Dynatag | 511013035 |  |
| Destiny HERO - Dystopia | 511009053 | names other anime cards |
| Destiny Hero - Plasma | 511000614 |  |
| Destruction of Destiny | 511001910 |  |
| Diabound Kernel | 511000118 |  |
| Dice Dungeon | 511001152 |  |
| Different Dimension Dragon | 511010701 |  |
| Dimension Dice | 316000124 |  |
| Dimension Explosion | 511002824 |  |
| Dimension Fusion Destruction | 100000365 |  |
| Discord | 511001212 |  |
| Divine Evolution | 513000065 | names other anime cards |
| Divine Relic Mjollnir | 511002988 |  |
| Divine Serpent Geh | 170000170 |  |
| Division | 511002335 | names other anime cards |
| Doctor D | 511000310 |  |
| Doll Hammer | 511001470 |  |
| Doodle Beast - Tyranno | 511009134 |  |
| Doodlebook - Uh uh uh! | 511009135 |  |
| Doom Virus Dragon | 170000150 |  |
| Doomcaliber Knight | 511002514 |  |
| Doppelwarrior | 511600433 | makes Doppel Token |
| Dotedotengu | 511024000 |  |
| Double Evolution Pill | 100000318 |  |
| Double Exposure | 511009084 |  |
| Double Fusion | 511001334 |  |
| Double Magical Arm Bind | 511001116 |  |
| Double Resonator | 511009305 |  |
| Double Spell | 513000055 |  |
| Dragged Down into the Grave | 511000218 |  |
| Dragon Capture Jar | 511001040 |  |
| Dragon Master Knight | 511002859 |  |
| Dragon Nails | 810000089 |  |
| Dragon Piper | 511756001 |  |
| Dragon's Bind | 511002534 |  |
| Dragonecro Nethersoul Dragon | 511003233 | makes Dark Soul Token |
| Dragonroid | 511001190 |  |
| Draw Discharge | 511030022 |  |
| Dream Cicada | 810000083 |  |
| Dreamsprite | 511600193 |  |
| Drill Synchron | 511002910 |  |
| Drill Warrior | 511001982 |  |
| Drillago | 511003056 |  |
| Driven Daredevil | 511001967 |  |
| Dungeon Worm | 511130000 |  |
| Dyna Base | 511001649 | names other anime cards |
| Dyna Tank | 511001648 | names other anime cards |
| Earthbound Fusion | 511002717 |  |
| Earthbound Immortal Aslla piscu | 511000239 |  |
| Earthbound Immortal Ccapac Apu | 511000255 |  |
| Earthbound Immortal Ccarayhua | 511000263 |  |
| Earthbound Immortal Chacu Challhua | 511000262 |  |
| Earthbound Immortal Cusillu | 511000250 |  |
| Earthbound Immortal Uru | 511000242 |  |
| Earthbound Immortal Wiraqocha Rasca | 511000252 |  |
| Earthbound Prison | 511002986 |  |
| Earthbound Prisoner Ground Keeper | 511002987 |  |
| Earthbound Prisoner Line Walker | 511002715 |  |
| Earthbound Prisoner Stone Sweeper | 511002711 |  |
| Earthbound Release | 100000430 |  |
| Earthbound Resonance | 511000804 |  |
| Earthbound Servant Geo Grasha | 511002721 |  |
| Earthbound Servant Geo Gremlin | 511002719 |  |
| Earthbound Servant Geo Gremlina | 511002720 |  |
| Earthbound Servant Geo Gryphon | 511002713 |  |
| Earthbound Servant Geo Kraken | 511002712 |  |
| Earthbound Wave | 511013025 |  |
| Ecole de Zone | 513000084 | makes Mask Token; names other anime cards |
| Ectoplasmer | 511003218 |  |
| Edge Imp Frightfuloid | 511027455 |  |
| Edge Imp Sabres | 810000111 |  |
| Edge Imp Saw | 810000105 |  |
| Egyptian God Slime | 511000285 |  |
| Einroid | 511002242 | names other anime cards |
| Electromagnetic Turtle | 511002957 |  |
| Elemental Hero Aqua Neos | 511023010 |  |
| Elemental Hero Bubbleman | 810000011 |  |
| Elemental Hero Chaos Neos | 511001652 |  |
| Elemental HERO Core | 513000024 |  |
| Elemental Hero Darkbright | 511023005 |  |
| Elemental Hero Divine Neos | 511001645 | names other anime cards |
| Elemental HERO Escuridao | 511310003 |  |
| Elemental Hero Flame Wingman | 511018028 |  |
| Elemental Hero Magma Neos | 511023006 |  |
| Elemental Hero Necroshade | 511023014 |  |
| Elemental Hero Neo Bubbleman | 511015128 |  |
| Elemental Hero Neos Knight | 511002031 |  |
| Elemental Hero Prisma | 511600012 |  |
| Elemental Hero Storm Neos | 511023007 |  |
| Elemental Hero Tempest | 511600286 |  |
| Elemental Hero Thunder Giant | 511002533 |  |
| Empty Machine | 513000046 |  |
| EN Shuffle | 100000555 |  |
| Enemy Controller | 511000604 |  |
| Energy Drain | 511001307 |  |
| Enma's Judgment | 511002274 |  |
| Eradicating Aerosol | 511002426 |  |
| Etoile Cyber | 511001599 |  |
| Eucalyptus Mole | 511001229 |  |
| Evil Hero Infernal Prodigy | 511024010 |  |
| Evil Hero Infernal Sniper | 511023015 | names other anime cards |
| Exodia Necross | 511000240 |  |
| Exodius the Ultimate Forbidden Lord | 511000243 | names other anime cards |
| Exploder Dragonwing | 511013005 |  |
| Expressroid | 511009089 |  |
| Extra Veiler | 511013004 |  |
| Eye of Illusion | 511005001 |  |
| Fallen Angel in Darkness | 100000264 |  |
| Falling Current | 511027094 |  |
| Fiend's Sanctuary | 511001596 | makes Metal Fiend Token |
| Fiendish Chain | 511600109 |  |
| Fiery Fervor | 511003087 | names other anime cards |
| Final Attack Orders | 513000111 |  |
| Final Cross | 511005021 |  |
| Final Fusion | 513000179 |  |
| Fire Ant Ascator | 511009950 |  |
| Fire Flint Lady | 511001789 |  |
| Fire Recovery | 170000120 |  |
| Fish Rain | 511600293 |  |
| Five Star Twilight | 511000148 |  |
| Five-Headed Dragon | 511013020 |  |
| Flame Swordsman | 511001128 |  |
| Flash Fusion | 100000471 |  |
| Flint Cragger | 511000527 |  |
| Flower Cardian Cherry Blossom with Curtain | 511001697 |  |
| Flower Cardian Clover with Boar | 511001723 |  |
| Flower Cardian Lightflare | 511002477 |  |
| Flower Cardian Lightshower | 511001701 |  |
| Flower Cardian Maple with Deer | 511001725 |  |
| Flower Cardian Paulownia | 511001693 |  |
| Flower Cardian Paulownia with Phoenix | 511001694 |  |
| Flower Cardian Peony with Butterfly | 511001724 |  |
| Flower Cardian Pine | 511001695 |  |
| Flower Cardian Pine with Crane | 511001696 |  |
| Flower Cardian Willow | 511001692 |  |
| Flower Cardian Willow with Calligrapher | 511001700 |  |
| Flower Cardian Zebra Grass | 511001698 |  |
| Flower Cardian Zebra Grass with Moon | 511001699 |  |
| Flower Gathering | 511001702 |  |
| Flower Stacking | 511001703 |  |
| Fluffal Bear | 511050001 |  |
| Fluffal Leo | 511050002 |  |
| Fluffal Octopus | 511050003 |  |
| Fluffal Sheep | 810000097 |  |
| Fluffal Wings | 511001279 |  |
| Fog King | 511001783 | names other anime cards |
| Follow Wing | 511002756 |  |
| Foolish Burial | 511001056 |  |
| Formula Synchron | 511001963 |  |
| Fortissimo the Mobile Fortress | 511009088 | names other anime cards |
| Fortune Chariot | 100000527 |  |
| Fortune Lady Earth | 511027035 | names other anime cards |
| Fortune Lady Fire | 511247002 |  |
| Fortune Lady Light | 511021000 |  |
| Fortune Lady Water | 511247003 |  |
| Fossil Dyna Pachycephalo | 511024011 |  |
| Fraud Freeze | 511001704 |  |
| Frightfur Bear | 511002018 |  |
| Frightfur Chimera | 810000109 |  |
| Frightfur Factory | 810000098 |  |
| Frightfur Fusion | 810000106 |  |
| Frightfur Kraken | 511009165 |  |
| Frightfur Leo | 810000110 |  |
| Frightfur March | 511003004 | names other anime cards |
| Frightfur Sabre-Tooth | 511002228 |  |
| Frightfur Sanctuary | 511002652 |  |
| Frightfur Sheep | 511050004 |  |
| Friller Rabca | 511005709 |  |
| Full Moon Mirror | 511000919 | names other anime cards |
| Fusion Fright Waltz | 511002221 |  |
| Fusion Parasite | 511002961 |  |
| Future Fusion | 513000094 |  |
| Gabrion, the Timelord | 513000043 | names other anime cards |
| Gadget Box | 511001301 |  |
| Gagaga Caesar | 511013027 |  |
| Gagaga Child | 511018009 |  |
| Gagaga Head | 511015114 |  |
| Gagaga Magician | 511013003 |  |
| Gagaga Mancer | 511020004 |  |
| Galaxy Dragon | 511003214 |  |
| Galaxy Knight | 511013032 |  |
| Galaxy Mirror Sage | 511002895 |  |
| Ganbara Lancer | 511002772 |  |
| Gandora-X the Dragon of Demolition | 511600050 |  |
| Garbage Lord | 344000000 |  |
| Garbage Ogre | 344000001 |  |
| Gate Blocker | 100100090 | names other anime cards |
| Gearspring Spirit | 511002906 |  |
| Geira Guile the Cubic King | 511004441 |  |
| Gem-Knight Lady Brilliant Diamond | 511003003 | names other anime cards |
| Gem-Knight Lady Lapis Lazuli | 511106008 |  |
| Gernia | 511027032 |  |
| Ghost Fusion | 100002002 |  |
| Ghost Lancer, the Underworld Spearman | 100002001 |  |
| Ghostrick Museum | 151000021 |  |
| Giant Rex | 100000315 |  |
| Gilti-Gearfried the Magical Steel Knight | 511002372 |  |
| Gimmick Puppet Gear Changer | 511002738 |  |
| Gimmick Puppet Scissor Arms | 511002865 |  |
| Gimmick Puppet Shadow Feeler | 511002827 |  |
| Gingerbread House | 511000430 |  |
| Glacial Beast Iceberg Narwhal | 511001965 |  |
| Gladiator Beast Andabata | 511009300 |  |
| Gladiator Beast Tamer Editor | 511009304 |  |
| Glife the Phantom Bird | 511000436 |  |
| Glow-Up Bulb | 511002598 |  |
| Goblin Zombie | 511003057 |  |
| Goddess Bow | 170000194 | names other anime cards |
| Goddess Skuld's Oracle | 511000419 |  |
| Goddess Urd's Verdict | 511000421 |  |
| Goddess Verdande's Guidance | 511000420 |  |
| Gold Moon Coin | 511000429 |  |
| Gold Sarcophagus | 511000208 |  |
| Golden Castle of Stromberg | 513000144 |  |
| Golden Homunculus | 511003217 |  |
| Golden Rule | 511001921 |  |
| Gorgon's Eye | 511002444 |  |
| Goyo Defender | 511001743 |  |
| Goyo Predator | 511001742 |  |
| Gozuki | 100001001 |  |
| Graceful Dice | 511000541 |  |
| Granadora | 511002127 |  |
| Graveyard of Wandering Souls | 511002267 | makes Fireball Token |
| Gravity Balance | 511600230 |  |
| Great Moth | 511002501 |  |
| Greedy Venom Fusion Dragon | 511009381 |  |
| Grief Tablet | 511000414 |  |
| Grinder Golem | 511002836 | makes Grinder Token |
| Guard Penguin | 511002547 |  |
| Guarded Treasure | 500000051 |  |
| Guardian Eatos | 511001771 |  |
| Guivre | 511002176 |  |
| Hailon, the Timelord | 513000042 | names other anime cards |
| Hamon, Lord of Striking Thunder | 511000246 |  |
| Hand Destruction | 511002601 |  |
| Hand-Holding Genie | 513000087 |  |
| Harmonic Synchro Fusion | 511002620 |  |
| Harpie Lady Phoenix Formation | 513000107 |  |
| Harpie's Feather Storm | 100000296 |  |
| Haunted Shrine | 511002273 |  |
| Hayate the Earth Star | 511002011 |  |
| Heartfelt Appeal | 511247013 |  |
| Heliosphere Dragon | 511002741 |  |
| Heraldic Beast Basilisk | 511003202 |  |
| Heraldic Beast Berners Falcon | 511002869 |  |
| Hexe Trude | 511000434 |  |
| Hi-Speed Re-Level | 511310016 |  |
| Hi-Speedroid Chanbara | 511020002 |  |
| Hi-Speedroid Hagoita | 511002524 |  |
| Hi-Speedroid Puzzle | 511002223 |  |
| Holding Arms | 511000164 |  |
| Holding Legs | 511000165 |  |
| Honest | 511021006 |  |
| Hope for Escape | 810000006 |  |
| Horse of the Floral Knights | 513000103 |  |
| Hot Red Dragon Archfiend | 100000336 |  |
| Hot Red Dragon Archfiend Bane | 511001637 |  |
| Hot Red Dragon Archfiend King Calamity | 511001603 |  |
| Hundred Eyes Dragon | 513000004 |  |
| Hyper Synchron | 511002755 |  |
| Ice Barrier | 511000394 |  |
| Ice Knight | 511000688 |  |
| Ido the Supreme Magical Force | 511003208 |  |
| Indiora Doom Volt the Cubic Emperor | 511004434 |  |
| Infernity Beetle | 511010703 |  |
| Infernity Destroyer | 511023004 |  |
| Infernity Doom Slinger | 513000108 |  |
| Infernity Knight | 511003211 |  |
| Infernity Mirage | 511010511 |  |
| Infernity Patriarch | 511003213 |  |
| Infernity Pawn | 511000291 |  |
| Infernity Queen | 511009206 |  |
| Infernity Randomizer | 511130001 |  |
| Inferno Tempest | 511002523 |  |
| Infinite Dismissal | 511002884 |  |
| Infinite Light | 513000051 | names other anime cards |
| Infinite Machine | 513000047 |  |
| Influence Dragon | 511002689 |  |
| Interdimensional Matter Transporter | 511002539 |  |
| Intruder Alarm - Yellow Alert | 511001369 |  |
| Invincible Demise Lord | 810000001 |  |
| Ipiria | 511000639 |  |
| Iron Cage | 511001419 |  |
| Iron Draw | 511001245 |  |
| Iron Hans | 511001416 |  |
| Iron Knight | 511001415 |  |
| Ivy Shackles | 511021002 |  |
| Jam Breeding Machine | 511002461 | makes Slime Token |
| Jawsman | 511600379 |  |
| Jigen Bakudan | 511000772 |  |
| Jinzo | 513000053 |  |
| Jinzo - Lord | 513000120 |  |
| Jinzo - Returner | 511020007 |  |
| Judgment of Anubis | 511002446 |  |
| Junk Anchor | 511015120 |  |
| Junk Berserker | 511027027 |  |
| Junk Breaker | 511000737 |  |
| Junk Changer | 511001639 |  |
| Junk Dragonlet | 511000738 |  |
| Junk Gardna | 511600105 |  |
| Junk Warrior | 511009416 |  |
| Junkuriboh | 511018002 |  |
| Jurassic Impact | 513000091 |  |
| Jurassic World | 511002874 |  |
| Justice Bringer | 511010531 |  |
| Kagetokage | 511600279 |  |
| Kaiki the Unity Star | 511009110 |  |
| Kamion, the Timelord | 513000040 | names other anime cards |
| Kazejin | 511002508 |  |
| King Scarlet | 511013007 |  |
| King's Knight | 511001594 |  |
| King's Synchro | 511003072 |  |
| Kuribabylon | 511000150 |  |
| Kuribah | 511000153 |  |
| Kuribandit | 511000149 |  |
| Kuribee | 511000151 |  |
| Kuribeh | 511000152 |  |
| Kuriboh | 511002854 |  |
| Kuriboo | 511000154 |  |
| Kuriphoton | 511806000 |  |
| Labyrinth Tank | 511002616 |  |
| Larvae Moth | 511002500 |  |
| Last Minute Cancel | 511600127 |  |
| Last Resort | 511005642 |  |
| Lava Golem | 511600435 |  |
| Lazion, the Timelord | 513000041 | names other anime cards |
| Learning Elf | 511001509 |  |
| Left Arm Offering | 511000415 |  |
| Legacy of a HERO | 511000503 |  |
| Legend of Heart | 170000201 | names other anime cards |
| Legendary Knight Critias | 170000203 |  |
| Legendary Knight Hermos | 170000204 | names other anime cards |
| Legendary Knight Timaeus | 170000202 |  |
| Lemon Magician Girl | 511600049 |  |
| Level Eater | 511013018 |  |
| Level Modulation | 511756003 |  |
| Liberty at Last! | 511002574 |  |
| Life Shaver | 511001125 | names other anime cards |
| Life Stream Dragon | 511000558 |  |
| Light Barrier | 511005633 |  |
| Lightforce Sword | 511600004 |  |
| Lightning Crash | 511000612 |  |
| Lightning Tricorn | 511002229 |  |
| Lineage of Destruction | 511002484 |  |
| Little-Winguard | 511009331 |  |
| Living Fossil | 110000102 |  |
| Ljosalf of the Nordic Alfar | 511002796 |  |
| Loge's Flame | 100000542 |  |
| Loki, Lord of the Aesir | 511000260 |  |
| Long-Tailed Black Horse | 100001005 |  |
| Lord Gaia the Fierce Knight | 511600047 | names other anime cards |
| Lord of the Red | 511002050 |  |
| Lost Wind | 511247005 |  |
| Lullaby of Obedience | 511000168 |  |
| Lumenize | 511027294 |  |
| Luminous Dragon Ritual | 511003070 |  |
| Lunalight Black Sheep | 511002220 |  |
| Lunalight Blue Cat | 511001286 |  |
| Lunalight Cat Dancer | 511001289 |  |
| Lunalight Leo Dancer | 511002373 |  |
| Lunalight Panther Dancer | 511002009 |  |
| Lunalight Purple Butterfly | 511001290 |  |
| Lunalight White Rabbit | 511001291 |  |
| Machine Angel Absolute Ritual | 511600133 |  |
| Machine Conversion Factory | 511002415 |  |
| Mad Archfiend | 511013001 |  |
| Magic Formula | 511002515 |  |
| Magic Planter | 511002701 |  |
| Magical Dimension | 511600038 |  |
| Magical King Moonstar | 511000761 |  |
| Magical Mallet | 511000613 |  |
| Magical Star Illusion | 511600117 |  |
| Magical Stone Excavation | 511016003 |  |
| Magical Trick Mirror | 511001112 | names other anime cards |
| Magicians Unite | 511600006 |  |
| Magnet Force | 511000302 |  |
| Magnet Reverse | 810000102 |  |
| Magnum Shield | 511013011 |  |
| Majestic Red Dragon | 513000078 |  |
| Makiu, the Magical Mist | 511002502 |  |
| Malefic Blue-Eyes White Dragon | 513000068 |  |
| Malefic Cyber End Dragon | 513000070 |  |
| Malefic Divide | 513000098 |  |
| Malefic Force | 513000099 |  |
| Malefic Paradigm Shift | 100000092 |  |
| Malefic Paradox Dragon | 513000074 |  |
| Malefic Parallel Gear | 513000072 |  |
| Malefic Rainbow Dragon | 513000073 |  |
| Malefic Red-Eyes B. Dragon | 513000069 |  |
| Malefic Selector | 513000071 |  |
| Malefic Stardust Dragon | 513000075 |  |
| Malefic Truth Dragon | 513000076 | names other anime cards |
| Malefic Tune | 100000094 |  |
| Malefic World | 511001597 |  |
| Malevolent Catastrophe | 511000376 |  |
| Mark of the Rose | 511030007 |  |
| Masked HERO Acid | 511310009 |  |
| Masked HERO Blast | 511756009 |  |
| Masked HERO Dian | 511310010 |  |
| Mathematician | 513000164 |  |
| Mausoleum of the Emperor | 511756002 |  |
| Megasonic Eye | 511600239 |  |
| Meklord Army of Granel | 511002529 |  |
| Meklord Army of Skiel | 511002528 |  |
| Meklord Army of Wisel | 511002530 |  |
| Meklord Astro Dragon Asterisk | 511001644 |  |
| Meklord Astro Mekanikle | 511002517 |  |
| Meklord Emperor Granel ∞ | 511003222 |  |
| Meklord Emperor Skiel ∞ | 513000173 |  |
| Meklord Emperor Wisel ∞ | 513000167 |  |
| Melodious Illusion | 511002489 |  |
| Mesmeric Control | 511002166 |  |
| Metaion, the Timelord | 513000039 | names other anime cards |
| Metal Reflect Slime | 511009214 |  |
| Meteor Flare | 511013009 |  |
| Meteor of Destruction | 511021008 |  |
| Michion, the Timelord | 513000045 | names other anime cards |
| Mimicat | 511001136 |  |
| Mimiclay | 511002810 |  |
| Mimimic | 511027093 |  |
| Mind Control | 511000278 |  |
| Miracle Contact | 511600380 |  |
| Miracle Locus | 511002911 |  |
| Miracle Rupture | 100000167 |  |
| Mirage Tube | 511600375 |  |
| Mirror Barrier | 511001513 |  |
| Mirror Force | 513000001 |  |
| Mirror Force Dragon | 170000154 |  |
| Mirror Gate | 511310017 |  |
| Mirror Wall | 513000002 |  |
| Mischief of the Time Goddess | 511600383 |  |
| Monster Recovery | 511000373 |  |
| Monster Reincarnation | 511001651 |  |
| Moon Dragon Quilla | 513000186 | names other anime cards |
| Morphtronic Impact Return | 511000933 |  |
| Morphtronic Lantron | 511002877 |  |
| Morphtronic Vacuumen | 511002597 |  |
| Motor Frenzy | 511002414 |  |
| Motor Shell | 511002412 |  |
| Mound of the Bound Creator | 100000280 |  |
| Mozarta the Melodious Maestra | 511247018 |  |
| Multiple Destruction | 511000627 |  |
| Multiplication of Ants | 511018004 | names other anime cards |
| Multiply | 810000034 | makes copies of a monster |
| Mystic Piper | 511010533 |  |
| Mystical Elf | 511009014 |  |
| Natural Disaster | 511027782 |  |
| Necroid Synchro | 511001821 |  |
| Negate Attack | 511004341 |  |
| Neo Blue-Eyes Ultimate Dragon | 511016006 |  |
| Neo-Spacian Aqua Dolphin | 511231002 |  |
| Neo-Spacian Glow Moss | 511600103 |  |
| Neos Wiseman | 511000497 |  |
| Night Express Knight | 511027121 |  |
| Nine-Tailed Fox | 100001006 |  |
| Ninjitsu Art of Mosquito Marching | 511002685 |  |
| Nitwit Outwit | 511777008 |  |
| No Entry!! | 511600322 |  |
| Null and Void | 810000055 |  |
| Nurikabe | 511002264 |  |
| Obelisk the Tormentor | 513000135 |  |
| Ocean of Regeneration | 511001324 |  |
| Odin, Father of the Aesir | 511000264 | names other anime cards |
| Offering to the Immortals | 511247015 | makes Ceremonial Token |
| Oily Cicada | 511002163 |  |
| Onmoraki | 100001003 |  |
| Opera the Melodious Diva | 511247017 |  |
| Orichalcos Shunoros | 170000167 | names other anime cards |
| Orichalcos Sword of Sealing | 511001650 |  |
| Over Limit | 511005644 |  |
| Overdoom Line | 511003005 |  |
| Overload Fusion | 511010525 |  |
| Owner's Seal | 810000071 |  |
| Pair Cycroid | 511002958 |  |
| Paladin of Dark Dragon | 100000488 |  |
| Paladin of Photon Dragon | 511600385 |  |
| Parallel Selection | 511027651 |  |
| Pegasus Wing | 100000526 |  |
| Penguin Sword | 511000375 |  |
| Penguin Torpedo | 511000642 |  |
| Perfect Machine King | 511001057 |  |
| Performapal Kuribohble | 511018017 |  |
| Phantasm Emperor Trilojig | 511009001 |  |
| Phantasmal Martyrs | 511002835 | makes Phantasmal Martyr Token |
| Phantom of Chaos | 511001926 |  |
| Phantom Skyblaster | 511002834 | makes Skyblaster Token |
| Phoenix Gearblade | 511310027 |  |
| Phoenixian Cluster Amaryllis | 511027024 |  |
| Photon Advancer | 511002072 |  |
| Photon Jumper | 511002073 |  |
| Photon Satellite | 511002101 |  |
| Photon Thrasher | 511002816 |  |
| Pianissimo | 511001253 |  |
| Pinpoint Guard | 511024005 |  |
| Piri Reis Map | 511001757 |  |
| Poison Chain | 511027135 |  |
| Power Bond | 511002825 | treated as Polymerization (24094653) |
| Power Pickaxe | 511001782 |  |
| Power Tool Dragon | 511600116 |  |
| Power Tool Mecha Dragon | 511002203 |  |
| Power Wall | 513000104 |  |
| Powerful Rebirth | 511010702 |  |
| Predaplant Chimerafflesia | 511009350 |  |
| Predaplant Cordyceps | 511009406 |  |
| Predaplant Darlingtonia Cobra | 511009425 |  |
| Predaplant Drosophyllum Hydra | 511018007 |  |
| Predaplant Ophrys Scorpio | 511009424 |  |
| Predaplant Squid Drosera | 511010503 |  |
| Prediction Princess Coinorma | 511000589 |  |
| Prediction Princess Petalelf | 511000592 |  |
| Prediction Princess Tarotrei | 511000587 |  |
| Prima Light | 511000132 |  |
| Prinzessin | 511000431 |  |
| Protection of the Elements | 511000500 |  |
| Psychic Wave | 511000532 |  |
| Pumpkin Carriage | 511000432 |  |
| Pumpking the King of Ghosts | 511001147 |  |
| Puppet Master | 511002194 |  |
| Pyramid of Light | 511001887 |  |
| Queen Butterfly Danaus | 511000519 |  |
| Quick Summon | 100000078 |  |
| Quickdraw Synchron | 511002860 |  |
| Quiet Life | 511002969 |  |
| Rain Storm | 511600439 |  |
| Rainbow Bridge Bifrost | 100000539 |  |
| Rainbow Dark Dragon | 511001139 |  |
| Rainbow Dragon | 511600140 |  |
| Rainbow Kuriboh | 511020010 |  |
| Raphion, the Timelord | 513000050 | names other anime cards |
| Rapid Warrior | 511002881 |  |
| Rare Value | 511600378 |  |
| Raviel, Lord of Phantasms | 511000261 | makes Phantasm Token |
| Re-dyce-cle | 511106011 |  |
| Reaper of the Cards | 511002504 |  |
| Rebellion | 511001109 |  |
| Recardination | 511002775 |  |
| Red Cocoon | 511000902 |  |
| Red Dragon Archfiend/Assault Mode | 511002518 |  |
| Red Dragon Vase | 511002483 |  |
| Red Gardna | 511013000 |  |
| Red Lotus King, Flame Crime | 511000762 |  |
| Red Mirror | 511002718 |  |
| Red Nova Dragon | 513000013 |  |
| Red Resonator | 511600014 |  |
| Red Screen | 511600437 |  |
| Red Sprinter | 511002126 |  |
| Red Supremacy | 511001653 |  |
| Red Warg | 511002716 |  |
| Red Wyvern | 511001964 |  |
| Red-Eyes Black Dragon Sword | 170000193 |  |
| Red-Eyes Burn | 100000113 |  |
| Red-Eyes Darkness Metal Dragon | 511000670 | names other anime cards |
| Red-Eyes Spirit | 511017003 |  |
| Reflect Bounder | 511020012 |  |
| Regenerating Rose | 511005737 | makes Regenerating Rose Token |
| Reinforce Truth | 511018015 |  |
| Reject Reborn | 511002125 |  |
| Relay Soul | 511002521 |  |
| Release Restraint | 511027011 |  |
| Release Restraint Wave | 511013016 |  |
| Remote Revenge | 511010535 |  |
| Return of the Doomed | 511000548 |  |
| Reversal of Fate | 511016001 |  |
| Reverse Buster | 511002581 |  |
| Revival Jam | 513000142 |  |
| Revival Rose | 511002845 |  |
| Revival Swarm | 511001989 |  |
| Ride of the Valkyries | 100000532 |  |
| Righty Driver | 511000743 |  |
| Ring of Defense | 511002776 |  |
| Riryoku | 511000474 |  |
| Rise of the Snake Deity | 511002525 |  |
| Ritual Sanctuary | 511000133 |  |
| Rocket Arrow Express | 511027120 |  |
| Rocket Hermos Cannon | 170000197 |  |
| Rope of Life | 511020009 |  |
| Rose Bell of Revelation | 100000411 |  |
| Rose Lover | 511000788 |  |
| Rose Papillon | 511000521 |  |
| Royal Straight | 511000088 |  |
| Royal Straight Slasher | 511000089 |  |
| Sacred Knight Joan | 511002960 |  |
| Sadion, the Timelord | 513000044 | names other anime cards |
| Sage's Stone | 511777009 |  |
| Samsara Lotus | 511002833 |  |
| Sandaion, the Timelord | 513000049 | names other anime cards |
| Sanga of the Thunder | 511002506 |  |
| Satellite Cannon | 511777001 |  |
| Sauropod Brachion | 511003090 |  |
| Scarlight Red Dragon Archfiend | 511009051 |  |
| Schuberta the Melodious Maestra | 511030005 |  |
| Score the Melodious Diva | 511002526 |  |
| Scramble Egg | 511000623 |  |
| Scrap Garage | 511002409 |  |
| Sea Lord's Amulet | 511003216 |  |
| Sephylon, the Ultimate Timelord | 513000052 |  |
| Shadow Toon | 511000549 |  |
| Shadow's Light | 511000359 |  |
| Shell Knight | 511001588 |  |
| Shield Worm | 511005645 |  |
| Shining Silver Force | 511013017 |  |
| Shooting Quasar Dragon | 513000031 |  |
| Shooting Star Dragon | 513000012 |  |
| Shrine of Mist Valley | 151000043 |  |
| Shrink | 511002777 |  |
| Shuffle Reborn | 511001403 |  |
| Shura the Combat Star | 511009109 |  |
| Silent Angler | 511002838 |  |
| Silent Doom | 511020001 |  |
| Silent Sea Nettle | 511002466 |  |
| Silent Wobby | 511002771 |  |
| Silver Wing | 511010532 |  |
| Singularity Fiend | 511001232 |  |
| Skull Dice | 511000540 |  |
| Skull Flame | 511050012 |  |
| Skull Kraken | 810000029 |  |
| Skyscraper | 511002379 |  |
| Skyscraper 2 - Hero City | 511777006 |  |
| Slash Draw | 511600139 |  |
| Slifer the Sky Dragon | 513000136 |  |
| Smile Potion | 511009316 | names other anime cards |
| Snow Plow Hustle Rustle | 511777007 |  |
| Solemn Authority | 511777010 |  |
| Sonic Stun | 511001025 |  |
| Soprano the Melodious Songstress | 511002485 |  |
| Sorcerer of Dark Magic | 513000095 |  |
| Soul Binding Gate | 513000082 | names other anime cards |
| Soul Charge | 511000552 |  |
| Soul Exchange | 513000054 |  |
| Soul Fist | 511002724 |  |
| Soul Rope | 511001593 |  |
| Soul Taker | 511000372 |  |
| Soul Union | 511000483 |  |
| Spacetime Transcendence | 511000657 |  |
| Specimen Inspection | 100000531 |  |
| Speedroid Den-Den Daiko Duke | 511002222 |  |
| Speedroid Horse Stilts | 511009170 |  |
| Speedroid Maliciousmagnet | 511009380 |  |
| Speedroid Menko | 511001277 |  |
| Speedroid Pachingo-Kart | 511002377 |  |
| Speedroid Razorang | 511001010 |  |
| Speedroid Red-Eyed Dice | 511027556 |  |
| Speedroid Rubberband Plane | 511009384 |  |
| Speedroid Scratch | 511009169 |  |
| Speedroid Skull Marbles | 511009385 |  |
| Speedroid Taketomborg | 511050011 |  |
| Speedroid Terrortop | 511017001 |  |
| Speedroid Tri-Eyed Dice | 511027541 |  |
| Spell Absorption | 511000377 |  |
| Spell Calling | 511024007 |  |
| Spell Chronicle | 511000300 |  |
| Spell Gear | 511777004 |  |
| Spell of Pain | 511001785 |  |
| Spellbinding Circle | 511001016 |  |
| Sphinx Teleia | 513000029 |  |
| Spider Web | 511002589 |  |
| Spirit Illusion | 511001891 |  |
| Spirit Shield | 511000116 |  |
| Stardust Assault Warrior | 511001516 |  |
| Stardust Charge Warrior | 511001517 |  |
| Stardust Chronicle Spark Dragon | 511001658 |  |
| Stardust Flash | 810000057 |  |
| Stardust Mirage | 511000599 |  |
| Stardust Phantom | 511002883 |  |
| Stardust Re-Spark | 511002519 |  |
| Stardust Sifr Divine Dragon | 511000774 |  |
| Stardust Spark Dragon | 511001957 |  |
| Stardust Xiaolong | 511002807 |  |
| Starlight Road | 511002520 |  |
| Starving Venom Fusion Dragon | 511009025 |  |
| Stealthroid | 511002894 |  |
| Steam Synchron | 511002136 |  |
| Stonehenge | 511001803 |  |
| Stygian Sergeants | 511002841 |  |
| Subspace Battle | 511000496 |  |
| Suijin | 511002507 |  |
| Summon Cloud | 511001924 |  |
| Summon Dice | 511000480 |  |
| Summoning Swarm | 511001950 |  |
| Sun Dragon Inti | 511001981 |  |
| Sunlight Unicorn | 511018014 |  |
| Super All In! | 511002476 |  |
| Super Koi Koi | 511001721 |  |
| Super Polymerization | 511003010 |  |
| Super Vehicroid - Stealth Union | 511002959 |  |
| Superheavy Samurai Fist | 511247001 |  |
| Superheavy Samurai Helper | 511015108 |  |
| Superheavy Samurai Magnet | 700000000 |  |
| Superheavy Samurai Ninja Sarutobi | 511009065 |  |
| Superheavy Samurai Steam Train King | 511009553 |  |
| Superheavy Samurai Trumpeter | 511009064 |  |
| Superheavy Samurai Warlord Susanowo | 511000770 |  |
| Supersonic Skull Flame | 511001202 |  |
| Surface | 511001425 |  |
| Survival Instinct | 511600441 |  |
| Suture Rebirth | 810000103 |  |
| Swords of Burning Light | 511002751 |  |
| Swordstalker | 810000114 |  |
| Synchro Cracker | 511001278 |  |
| Synchro Material | 511002750 |  |
| Synkron Resonator | 810000045 |  |
| T.G. Blade Blaster | 513000015 |  |
| T.G. Catapult Dragon | 513000035 | names other anime cards |
| T.G. Cyber Magician | 513000182 |  |
| T.G. Halberd Cannon | 513000014 |  |
| T.G. Jet Falcon | 513000036 | names other anime cards |
| T.G. Recipro Dragonfly | 511001973 |  |
| T.G. Rush Rhino | 513000183 |  |
| T.G. Warwolf | 513000181 |  |
| Tannhauser Gate | 511310002 |  |
| Tasuke Knight | 511027091 |  |
| Tellus the Little Angel | 511001364 | makes Tellus Wing Token |
| Tenma the Sky Star | 511002012 |  |
| The Blazing Mars | 100000301 |  |
| The Claw of Hermos | 170000153 |  |
| The Door of Destiny | 511001433 |  |
| The Duke of Demise | 511000117 |  |
| The Eye of Timaeus | 170000152 |  |
| The Eye of Truth | 511002295 |  |
| The Fang of Critias | 170000151 |  |
| The Gates of Dark World | 151000019 |  |
| The Golden Apples | 511003080 | makes Malus Token |
| The Grand Jupiter | 100000302 |  |
| The Ice-Bound God | 511002184 |  |
| The Legendary Fisherman III | 511001489 |  |
| The Melody of Awakening Dragon | 511002419 |  |
| The Shallow Grave | 511002531 |  |
| The Suppression Pluto | 100000304 |  |
| The Supremacy Sun | 513000022 |  |
| The Tripper Mercury | 100000303 |  |
| The Wicked Avatar | 513000138 |  |
| The Wicked Dreadroot | 513000137 |  |
| The Wicked Eraser | 513000139 | names other anime cards |
| The Winged Dragon of Ra | 513000134 | names other anime cards |
| Theinen the Great Sphinx | 513000030 |  |
| Thor, Lord of the Aesir | 511000247 |  |
| Thorns of Violet Poison | 511009546 |  |
| Thunder Short | 511021004 |  |
| Thunder Unicorn | 511002706 |  |
| Ties of the Brethren | 100000478 |  |
| Timaeus the Knight of Destiny | 170000210 | names other anime cards |
| Time Machine | 511247012 |  |
| Time Magic Hammer | 140000131 |  |
| Time Maiden | 513000048 |  |
| Timelord Progenitor Vorpgate | 511009000 |  |
| Toon Briefcase | 511000629 |  |
| Toon Mask | 511000915 |  |
| Toon Rollback | 511000410 |  |
| Torrential Tribute | 511310007 |  |
| Totem Pole | 511000202 |  |
| Tour of Doom | 511011004 |  |
| Toy Knight | 511310006 |  |
| Toy Parade | 511003210 |  |
| Toy Vendor | 511600381 |  |
| Tragedy | 511008009 |  |
| Train Connection | 450000001 |  |
| Transaction Rollback | 511009701 |  |
| Trap Eater | 511013002 |  |
| Trap Hole of Spikes | 511001121 |  |
| Trap Jammer | 511013024 |  |
| Treasure Map | 511600359 |  |
| Tribute Burial | 511000169 |  |
| Triple Star Trion | 511002945 |  |
| Trust Guardian | 511310011 |  |
| Tuning | 511002846 |  |
| Turbo Cannon | 511002708 |  |
| Twilight Ninja Getsuga, the Shogun | 511002467 |  |
| Twin Pillars of Ice | 511310020 |  |
| Tyr of the Nordic Champions | 511002985 |  |
| Tyrant Burst Dragon | 170000155 |  |
| Tyrant Red Dragon Archfiend | 511009049 |  |
| Tyrant Wing | 170000149 |  |
| Ultimate Ancient Gear Golem | 511027033 |  |
| Ultimaya Tzolkin | 511000817 |  |
| Ultra Polymerization | 511016005 |  |
| Underground Arachnid | 511600137 |  |
| Underworld Circle | 513000118 |  |
| Unknown Synchron | 511002135 |  |
| Uria, Lord of Searing Flames | 511000234 |  |
| Urubonus, the Avatar of Malice | 511002285 |  |
| Valkyrie Brunhilde | 100000538 |  |
| Valkyrie Dritte | 100000534 |  |
| Valkyrie Erste | 100000537 |  |
| Valkyrie of the Nordic Ascendant | 511000251 | makes Einherjar Token |
| Valkyrie Zweite | 100000533 |  |
| Valkyrie's Embrace | 100000529 |  |
| Vampire Kingdom | 151000051 |  |
| Variety Comes Out | 511010537 |  |
| Vehicroid Connection Zone | 511003235 |  |
| Vennominaga the Deity of Poisonous Snakes | 511002110 |  |
| Vijam the Cubic Seed | 511004447 |  |
| Violet Witch | 511021009 |  |
| Viper's Grudge | 511000735 |  |
| Virus Cannon | 513000122 |  |
| Vision Fusion | 100000501 |  |
| Vision HERO Faris | 100000506 |  |
| Vision HERO Gravito | 100000508 |  |
| Vision HERO Increase | 100000507 |  |
| Vision HERO Minimum Ray | 100000505 |  |
| Vision HERO Multiply Guy | 100000510 |  |
| Vision HERO Poisoner | 100000511 |  |
| Vision HERO Vyon | 100000509 |  |
| Vision HERO Witch Raider | 100000512 |  |
| Vulcan Dragni the Cubic King | 511004443 |  |
| Wall of Disruption | 511106012 |  |
| Wall of Ivy | 511001522 | makes Ivy Token |
| Wall Shadow | 511000477 |  |
| Water of Life | 511001417 |  |
| White Knight Lord | 511000595 |  |
| White Night Dragon | 511001784 |  |
| White Rose Cloister | 100000412 |  |
| White Veil | 513000089 | names other anime cards |
| Wicked Rebirth | 511002989 |  |
| Wild Tornado | 511004111 |  |
| Windwitch - Crystal Bell | 511002954 |  |
| Windwitch - Ice Bell | 511002951 |  |
| Windwitch - Snow Bell | 511002952 |  |
| Windwitch - Winter Bell | 511002953 |  |
| Wing Requital | 511000736 |  |
| Winged Kuriboh | 511018019 |  |
| Wish Dragon | 511002179 |  |
| Witch of the Black Rose | 511027025 |  |
| Wonder Balloons | 511005646 |  |
| Wroughtweiler | 511024001 |  |
| Yosen Whirlwind | 810000096 |  |
| Yowie | 511000633 |  |
| Yubel | 511001391 |  |
| Yubel - Terror Incarnate | 511001392 |  |
| Yubel - The Ultimate Nightmare | 511600424 |  |
| Z-ONE | 511000279 |  |
| Zaphion, the Timelord | 513000003 | names other anime cards |
| Zero Force | 511001873 |  |
| Zoma the Spirit | 511000212 |  |
| Zombie Warrior | 511002615 |  |
| Zushin the Sleeping Giant | 513000162 | names other anime cards |

## The game's version retained

Reviewed, and kept as the game has them on purpose: a decision with its reason, not something waiting for a fix.

| Card | Why |
| --- | --- |
| Temple of the Kings | Default retained: the anime rules need a reconstruction of Duel Monsters episodes 87 and 89 (which cards the sealed-card effect may seal, the set restrictions, how far the protection reaches, the release costs, when the card is lost). Upstream 513000016 mixes the original, later and printed rules and its cost check is wrong (hand vs field), so it is never enabled. |
| Thousand Dragon | Default retained with Time Wizard, which summons it: the two are reviewed together (Time Wizard's roulette and aging effect differ from the episodes). |
| Time Wizard | Default retained, reviewed with Thousand Dragon: the pinned anime script's roulette wins on 2 of the die's 6 numbers (1 in 3) where the anime's wins 1 in 2, and its aging effect is not the episodes'. Both keep the game's version until a corrected script is written and verified. |

## Held for a technical fix

A card is held back when the profile does not cover a difference between its anime version and the game's card yet (the
client draws a card's type, level, ATK, DEF, attribute and race from its own files and keeps Fusion and Synchro Monsters in the
Extra Deck), or when the research or the script is not settled. Each reason is kept in `engine/anime-cards.json` too.

| Card | Why |
| --- | --- |
| None now | Every reviewed card is enabled or retained on purpose. |

## Kept on purpose

| Card | Why |
| --- | --- |
| Alligator's Sword | upstream 511003060: the anime Normal Monster is equivalent |
| Anthrosaurus | upstream 511003069: the anime Normal Monster is equivalent |
| Armament Reincarnation | added card (#75); upstream's anime version (511000708) equips copies of Equip cards it makes out of nothing, which the client can't follow (batch 51's fuzz) |
| Battlin' Boxer Switchitter | added card (#75); upstream 511002761 only counts double for an Xyz Summon |
| Bloom Diva the Melodious Choir | added card (#75); upstream 511002487 calls Card.IsMelodiousSongtress, which the engine's core does not have: it plays as printed |
| Bloom Prima the Melodious Choir | added card (#75); upstream 700000029 calls Card.IsMelodiousSongtress, which the engine's core does not have: it plays as printed |
| Born from Draconis | added card (#75); upstream's anime version (511000662) summons a Level 10 "Cyber" monster from the hand, and the client's can't be Special Summoned by an effect (batch 51's fuzz) |
| Card Guard | upstream 511000155 is a different card or a prize card |
| D - Force | added card (#75); upstream 100000270: its anime script has an effect used from the Deck (EFFECT_CANNOT_DRAW, EFFECT_DRAW_COUNT), which the client's menus have not been shown to offer: it plays as printed |
| Draw of Fate | added card (#75); upstream 511003084 (both players draw, a penalty for a drawn card left unused) is unreviewed: it plays as printed |
| Fiend's Mirror | upstream 511002611 is a different card or a prize card |
| Flying Elephant | added card (#75); upstream 511002505 has no script: it plays as printed |
| Frightfur Reborn | added card (#75); upstream 511009041: a placeholder ("Replaced by OCG") with no script |
| Gagaga Girl | added card (#75); upstream 511018010 only reduces an Xyz Monster's ATK when used for one |
| Galaxy Tyranno | upstream 511002848 only Xyz Summons |
| Galaxy-Eyes Photon Dragon | upstream 511003205 adds only what it does to an Xyz Monster, and could come out by its own Tribute alone: Galactikuriboh and Photon Change Dragon could not bring it |
| Gathering Light | added card (#75); upstream 511009330 keeps cards underneath itself, as Xyz Materials, which the client can't show |
| Gimmick Puppet Magnet Doll | added card (#75); upstream 511002739 only came out against an Xyz Monster |
| Glass Slippers | added card (#75); upstream 511000433: its move to the opponent's monster after Prinzessin's battle damage never happens in the engine (scenario 2026-11-25): it plays as printed |
| Goyo Emperor | added card (#75); upstream 511002109 calls Card.IsGoyo, which the engine's core does not have: it plays as printed |
| Goyo King | added card (#75); upstream 511001744 calls Card.IsGoyo, which the engine's core does not have: it plays as printed |
| Guardian Dreadscythe | added card (#75); upstream 511002452: its anime script has an effect used from the Deck (EVENT_TO_GRAVE), which the client's menus have not been shown to offer: it plays as printed |
| Heraldic Beast Leo | added card (#75); upstream 511001663 could never be Summoned, and lost its search |
| Hero of the East | upstream 511003068: the anime Normal Monster is equivalent |
| Heroic Challenger - Double Lance | added card (#75); upstream 511002760 only counts double for an Xyz Summon |
| Idaten the Conqueror Star | added card (#75); upstream 511002013 calls Card.IsEarth, Card.IsSky, which the engine's core does not have: it plays as printed |
| Jumbo Drill | added card (#75); upstream 511009061 calls Card.IsHeavyIndustry, which the engine's core does not have: it plays as printed |
| Juragedo | added card (#75); upstream 511000286 has no script: it plays as printed |
| Kageningen | upstream 511003066: the anime Normal Monster is equivalent |
| Little D | upstream 511003059: the anime Normal Monster is equivalent |
| Meotoko | upstream 511003063: the anime Normal Monster is equivalent |
| Orgoth the Relentless | added card (#75); upstream 140000074 has no script: it plays as printed |
| Photon Caesar | upstream 511002849 is only about being an Xyz Material |
| Poisonous Viper | added card (#75); upstream's anime version (511002284) is typed as a Token, so it can't stay in a Deck (batch 51's smoke) |
| Predaplant Lilizard | added card (#75); upstream 511009407: the anime version is only the printed card's draw |
| Promotion | added card (#75); upstream's anime version (511009143) Tributes Puppet Pawn and summons Puppet Rook, Queen, Bishop or Knight, none a card of the client (batch 51's fuzz) |
| Raijin the Breakbolt Star | added card (#75); upstream 511002014 calls Card.IsEarth, Card.IsSky, which the engine's core does not have: it plays as printed |
| Ray of Hope | upstream 511000901 is a different card or a prize card |
| Reptia Egg | added card (#75); upstream's anime version (511002402) summons Reptiles of an archetype (0x508) the client has no card of (batch 51's fuzz) |
| Sabatiel - The Philosopher's Stone | added card (#75); upstream 513000057: its anime script has an effect used from the Deck (EVENT_DESTROYED), which the client's menus have not been shown to offer: it plays as printed |
| Senko the Skybolt Star | added card (#75); upstream 511009150 has no script: it plays as printed |
| Short Circuit | upstream 511000181 is a different card or a prize card |
| Skull Stalker | upstream 511003064: the anime Normal Monster is equivalent |
| Stone Armadiller | upstream 511003067: the anime Normal Monster is equivalent |
| Super War-Lion | upstream 511002612 is a different card or a prize card |
| Todoroki the Earthbolt Star | added card (#75); upstream 511009148 has no script: it plays as printed |
| Wolf | upstream 511003065: the anime Normal Monster is equivalent |
| Zera the Mant | upstream 511002610 is a different card or a prize card |

Every other card of the game (6,400 of 7,559 in `engine/anime/cards.tsv`) has no anime_id: no anime version, or none we use, and keeps its current behaviour.

| Card | Note |
| --- | --- |
| "A" Cell Recombination Device | added card (#75) |
| A-Assault Core | added card (#75) |
| A-to-Z-Dragon Buster Cannon | added card (#75) |
| ABC-Dragon Buster | added card (#75) |
| Absolute Crusader | added card (#75) |
| Absolute Powerforce | added card (#75) |
| Absorb Fusion | added card (#75) |
| Abyss of the Sacred Beasts | added card (#75) |
| Abyss-strom | added card (#75) |
| Accel Synchro Stardust Dragon | added card (#75) |
| Accel Synchron | added card (#75) |
| Achacha Archer | added card (#75) |
| Achacha Chanbara | added card (#75) |
| Advanced Dark | added card (#75) |
| Ahrima, the Wicked Warden | added card (#75) |
| Air Armor Ninja | added card (#75) |
| Air Cracking Storm | added card (#75) |
| Airorca | added card (#75) |
| Akz, the Pumer | added card (#75) |
| ALERT! | added card (#75) |
| Alexandrite Dragon | added card (#75) |
| Alice, Lady of Lament | added card (#75) |
| Alien Stealthbuster | added card (#75) |
| Alluring Mirror Split | added card (#75) |
| Alpha The Electromagnet Warrior | added card (#75) |
| Alviss of the Nordic Alfar | added card (#75) |
| Amarylease | added card (#75) |
| Amazoness Augusta | added card (#75) |
| Amazoness Baby Tiger | added card (#75) |
| Amazoness Call | added card (#75); its anime version is the anime-only Amazoness Call (Anime), which plays it (one passcode, one card) |
| Amazoness Heirloom | added card (#75) |
| Amazoness Onslaught | added card (#75) |
| Amazoness Pet Liger King | added card (#75) |
| Amazoness Princess | added card (#75) |
| Amazoness Scouts | added card (#75) |
| Amazoness Secret Arts | added card (#75) |
| Amazoness Shamanism | added card (#75) |
| Amazoness Spiritualist | added card (#75) |
| Amazoness War Chief | added card (#75) |
| Amphibious Bugroth MK-11 | added card (#75) |
| Anarchist Monk of the Six Samurai | added card (#75) |
| Anchorbolt Hedgehog | added card (#75) |
| Ancient Chant | added card (#75) |
| Ancient Dragon | added card (#75); its anime row 511000128 is not mapped: a Level 8 2800/2100 LIGHT card of the same name, not this Level 4 card |
| Ancient Fairy Life Dragon | added card (#75) |
| Ancient Gear Advance | added card (#75) |
| Ancient Gear Box | added card (#75) |
| Ancient Gear Catapult | added card (#75) |
| Ancient Gear Commander | added card (#75) |
| Ancient Gear Dark Golem | added card (#75) |
| Ancient Gear Dragon | added card (#75) |
| Ancient Gear Duel | added card (#75) |
| Ancient Gear Fortress | added card (#75) |
| Ancient Gear Frame | added card (#75) |
| Ancient Gear Fusion | added card (#75) |
| Ancient Gear Gadget | added card (#75) |
| Ancient Gear Golem - Ultimate Pound | added card (#75) |
| Ancient Gear Hydra | added card (#75) |
| Ancient Gear Megaton Golem | added card (#75) |
| Ancient Gear Reactor Dragon | added card (#75) |
| Ancient Gear Tanker | added card (#75) |
| Ancient Gear Wyvern | added card (#75) |
| Angel O1 | added card (#75) |
| Angel of Zera | added card (#75) |
| Animadorned Archosaur | added card (#75) |
| Ankuriboh | added card (#75) |
| Annihilator Archfiend | added card (#75) |
| Anubis the Last Judge | added card (#75) |
| Apophis the Serpent | added card (#75) |
| Apophis the Swamp Deity | added card (#75) |
| Apprentice Illusion Magician | added card (#75) |
| Aqua Armor Ninja | added card (#75) |
| Aqua Story - Urashima | added card (#75) |
| Aquaactress Arowana | added card (#75) |
| Aquaactress Guppy | added card (#75) |
| Aquamirror Cycle | added card (#75) |
| Aquamirror Illusion | added card (#75) |
| Aquarium Stage | added card (#75) |
| Arcana Force EX - The Chaos Ruler | added card (#75) |
| Arcana Force V - The Hierophant | added card (#75) |
| Arcana Force XII - The Hangman | added card (#75); its anime row 513000163 is not mapped: upstream makes it an alias of another anime card (100000106) |
| Arcana Force XIX - The Sun | added card (#75) |
| Arcana Reading | added card (#75) |
| Arcana Spread | added card (#75) |
| Arcana Triumph Joker | added card (#75) |
| Archfiend Black Skull Dragon | added card (#75) |
| Archfiend Cavalry | added card (#75) |
| Archfiend Commander | added card (#75) |
| Archfiend Emperor, the First Lord of Horror | added card (#75) |
| Archfiend Empress | added card (#75) |
| Archfiend Giant | added card (#75) |
| Archfiend Heiress | added card (#75) |
| Archfiend Palabyrinth | added card (#75) |
| Archfiend Playtime | added card (#75) |
| Archfiend Strategy | added card (#75) |
| Archfiend's Advent | added card (#75) |
| Archfiend's Awakening | added card (#75) |
| Archfiend's Call | added card (#75) |
| Archfiend's Fervor | added card (#75) |
| Archfiend's Ghastly Glitch | added card (#75) |
| Archfiend's Manifestation | added card (#75) |
| Archfiend's Origin | added card (#75) |
| Archfiend's Staff of Despair | added card (#75) |
| Archfiend's Usurpation | added card (#75) |
| Arisen Gaia the Fierce Knight | added card (#75) |
| Arkbrave Dragon | added card (#75) |
| Armades, Keeper of Boundaries | added card (#75) |
| Armed Dragon Blitz | added card (#75) |
| Armed Dragon Catapult Cannon | added card (#75) |
| Armed Dragon Flash | added card (#75) |
| Armed Dragon Lightning | added card (#75) |
| Armed Dragon LV10 White | added card (#75) |
| Armed Dragon Thunder LV10 | added card (#75) |
| Armed Dragon Thunder LV3 | added card (#75) |
| Armed Dragon Thunder LV5 | added card (#75) |
| Armed Dragon Thunder LV7 | added card (#75) |
| Armed Dragon Thunderbolt | added card (#75) |
| Armed Dragon, the Armored Dragon | added card (#75); 511002171 is its manga version, without a script: not mapped |
| Armed Neos | added card (#75) |
| Armed Protector Dragon | added card (#75) |
| Armityle the Chaos Phantasm - Phantom of Fury | added card (#75) |
| Armor Ninjitsu Art of Alchemy | added card (#75) |
| Armor Ninjitsu Art of Freezing | added card (#75) |
| Armor Ninjitsu Art of Rust Mist | added card (#75) |
| Armored White Bear | added card (#75) |
| Arms of Genex Return Zero | added card (#75) |
| Arrive in Light | added card (#75) |
| Artillery Catapult Turtle | added card (#75) |
| Ascator, Dawnwalker | added card (#75) |
| Ash Blossom & Joyous Spring | added card (#75) |
| Ashoka Pillar | added card (#75) |
| Assault Blackwing - Chidori the Rain Sprinkling | added card (#75) |
| Assault Blackwing - Kunai the Drizzle | added card (#75) |
| Assault Blackwing - Sayo the Rain Hider | added card (#75) |
| Assault Dog | added card (#75) |
| Assault Lich | added card (#75) |
| Assault Mode Zero | added card (#75) |
| Assault Reboot | added card (#75) |
| Assault Sentinel | added card (#75) |
| Assault Sonic Warrior | added card (#75) |
| Assault Synchron | added card (#75) |
| Attachment Cybern | added card (#75) |
| Attraffic Control | added card (#75) |
| Aurora Paragon | added card (#75) |
| Aussa the Earth Channeler | added card (#75) |
| Awakening of Nephthys | added card (#75) |
| Awakening of the Crystal Ultimates | added card (#75) |
| Awakening of the Possessed | added card (#75) |
| Awakening of the Possessed - Gagigobyte | added card (#75) |
| Awakening of the Possessed - Greater Inari Fire | added card (#75) |
| Awakening of the Possessed - Nefariouser Archfiend | added card (#75) |
| Awakening of the Possessed - Rasenryu | added card (#75) |
| Awakening of the Sacred Beasts | added card (#75) |
| Aye-Iron | added card (#75) |
| Ayers Rock Sunrise | added card (#75) |
| Azure-Eyes Silver Dragon | added card (#75) |
| B-Buster Drake | added card (#75) |
| B.E.F. Zelos | added card (#75) |
| B.E.S. Big Core MK-3 | added card (#75) |
| B.E.S. Blaster Cannon Core | added card (#75) |
| B.E.S. Derringer Core | added card (#75) |
| Baby Raccoon Ponpoko | added card (#75) |
| Bacha the Melodious Maestra | added card (#75) |
| Back to the Front | added card (#75) |
| Backup Squad | added card (#75) |
| Baku the Beast Ninja | added card (#75) |
| Banishment of the Darklords | added card (#75) |
| Barrier of the Voiceless Voice | added card (#75) |
| Basal Rose Shoot | added card (#75) |
| Batteryman 9-Volt | added card (#75) |
| Batteryman Solar | added card (#75) |
| Battleguard Cadet | added card (#75) |
| Battleguard Echoes | added card (#75) |
| Battleguard Howling | added card (#75) |
| Battlewasp - Grand Partisan the Revolution | added card (#75) |
| Battlewasp - Rapier the Onslaught | added card (#75) |
| Battlewasp - Sachi the Ceremonial Bow | added card (#75) |
| Battlewasp Wind | added card (#75) |
| Battlin' Boxer Big Bandage | added card (#75) |
| Battlin' Boxer Chief Second | added card (#75) |
| Battlin' Boxer Counterpunch | added card (#75) |
| Battlin' Boxer Glassjaw | added card (#75) |
| Battlin' Boxer Promoter | added card (#75) |
| Battlin' Boxer Rabbit Puncher | added card (#75) |
| Battlin' Boxer Sparrer | added card (#75) |
| Battlin' Boxer Uppercutter | added card (#75) |
| Battlin' Boxer Veil | added card (#75) |
| Baxia, Brightness of the Yang Zing | added card (#75) |
| Beacon of White | added card (#75) |
| Beast of Talwar - The Sword Summit | added card (#75) |
| Beast-Warrior Puma | added card (#75) |
| Beginning Knight | added card (#75) |
| Beginning of Heaven and Earth | added card (#75) |
| Berfomet the Mythical King of Phantom Beasts | added card (#75) |
| Berry Magician Girl | added card (#75) |
| Berserk Archfiend | added card (#75) |
| Berserk Scales | added card (#75) |
| Berserkion the Electromagna Warrior | added card (#75) |
| Beta Evolution Pill - Ultranscendance | added card (#75) |
| Beta The Electromagnet Warrior | added card (#75) |
| Big Whale | added card (#75) |
| Bingo Machine, Go!!! | added card (#75) |
| Black Cat-astrophe | added card (#75) |
| Black Dragon Collapserpent | added card (#75) |
| Black Dragon Ninja | added card (#75) |
| Black Feather Whirlwind | added card (#75) |
| Black Luster Soldier - Envoy of the Evening Twilight | added card (#75) |
| Black Luster Soldier - Legendary Swordsman | added card (#75) |
| Black Luster Soldier - Sacred Soldier | added card (#75) |
| Black Luster Soldier - Soldier of Light and Darkness | added card (#75) |
| Black Luster Soldier - Super Soldier | added card (#75) |
| Black Metal Dragon | added card (#75) |
| Black Rose Dragon/Assault Mode | added card (#75) |
| Black Rose Garden | added card (#75) |
| Black Shadow Squall | added card (#75) |
| Black Sonic | added card (#75) |
| Black Wing Revenge | added card (#75) |
| Black-Winged Assault Dragon | added card (#75) |
| Blackbird Close | added card (#75) |
| Blackwing - Auster the South Wind | added card (#75) |
| Blackwing - Boreastorm the Wicked Wind | added card (#75) |
| Blackwing - Chinook the Snow Blast | added card (#75) |
| Blackwing - Damascus the Polar Night | added card (#75) |
| Blackwing - Decay the Ill Wind | added card (#75) |
| Blackwing - Kogarashi the Wanderer | added card (#75) |
| Blackwing - Nothung the Starlight | added card (#75) |
| Blackwing - Oroshi the Squall | added card (#75) |
| Blackwing - Shamal the Sandstorm | added card (#75) |
| Blackwing - Simoon the Poison Wind | added card (#75) |
| Blackwing - Sudri the Phantom Glimmer | added card (#75) |
| Blackwing - Twin Shadow | added card (#75) |
| Blackwing - Vata the Emblem of Wandering | added card (#75) |
| Blackwing - Zonda the Dusk | added card (#75) |
| Blackwing Full Armor Master | added card (#75) |
| Blackwing Tamer - Obsidian Hawk Joe | added card (#75) |
| Blade Bounzer | added card (#75) |
| Blaze Accelerator Reload | added card (#75) |
| Blaze Cannon | added card (#75) |
| Blazing Mirror Force | added card (#75) |
| Block Spider | added card (#75) |
| Blooming of the Darkest Rose | added card (#75) |
| Blue Dragon Ninja | added card (#75) |
| Blue Mountain Butterspy | added card (#75) |
| Blue-Eyes Abyss Dragon | added card (#75) |
| Blue-Eyes Alternative Ultimate Dragon | added card (#75) |
| Blue-Eyes Chaos Dragon | added card (#75) |
| Blue-Eyes Jet Dragon | added card (#75) |
| Blue-Eyes Solid Dragon | added card (#75) |
| Blue-Eyes Spirit Dragon | added card (#75) |
| Blue-Eyes Toon Ultimate Dragon | added card (#75) |
| Blue-Eyes Twin Burst Dragon | added card (#75) |
| Blue-Eyes Tyrant Dragon | added card (#75) |
| Blue-Eyes Ultimate Spirit Dragon | added card (#75) |
| Blue-Eyes White Dragon, the White Phantom Beast | added card (#75) |
| Blustering Winds | added card (#75) |
| Bonding - D2O | added card (#75) |
| Bonding - DHO | added card (#75) |
| Bone Archfiend | added card (#75) |
| Borreload Savage Dragon | added card (#75) |
| Boss on Parade | added card (#75) |
| Bound Wand | added card (#75) |
| Bounzer Guard | added card (#75) |
| Brain Hazard | added card (#75) |
| Bramble Rose Dragon | added card (#75) |
| Break the Destiny | added card (#75) |
| Break the Seal | added card (#75) |
| Breaking of the World | added card (#75) |
| Breakthrough Skill | added card (#75) |
| Brilliant Fusion | added card (#75) |
| Brilliant Rose | added card (#75) |
| Brilliant Spark | added card (#75) |
| Bull Blader | added card (#75) |
| Burgeoning Whirlflame | added card (#75) |
| Burning Bamboo Sword | added card (#75) |
| Burst Rebirth | added card (#75) |
| Buster Blader, the Destruction Swordmaster | added card (#75) |
| Buster Blader, the Dragon Destroyer Swordsman | added card (#75) |
| Buster Blaster | added card (#75) |
| Buster Dragon | added card (#75) |
| Buster Whelp of the Destruction Swordsman | added card (#75) |
| Butterflyoke | added card (#75) |
| Butterspy Protection | added card (#75) |
| C-Crush Wyvern | added card (#75) |
| Cabrera Stone | added card (#75) |
| Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder | added card (#75) |
| Caligo Claw Crow | added card (#75) |
| Call of the Archfiend | added card (#75) |
| Called by the Grave | added card (#75) |
| Cameraclops | added card (#75) |
| Canopic Protector | added card (#75) |
| Capricious Darklord | added card (#75) |
| Carboneddon | added card (#75) |
| Card Advance | added card (#75) |
| Cards of the Red Stone | added card (#75) |
| Cassimolar | added card (#75) |
| Celestial Sword - Eatos | added card (#75) |
| Celestial Wolf Lord, Blue Sirius | added card (#75) |
| Centaur Mina | added card (#75) |
| Centerfrog | added card (#75) |
| Cerulean Sacred Phoenix of Nephthys | added card (#75) |
| Cerulean Skyfire | added card (#75) |
| Ceruli, Guru of Dark World | added card (#75) |
| Chachaka Archer | added card (#75) |
| Chain Resonator | added card (#75) |
| Champion's Pulse | added card (#75); 511002637 is its manga version, whose script calls Card.IsChampion, which the engine's core does not have: not mapped |
| Chaos Allure Queen | added card (#75) |
| Chaos Archfiend | added card (#75) |
| Chaos Daedalus | added card (#75) |
| Chaos Distill | added card (#75) |
| Chaos Hunter | added card (#75) |
| Chaos Nephthys | added card (#75) |
| Chaos Scepter Blast | added card (#75) |
| Chaos Summoning Beast | added card (#75) |
| Charge Into a Dark World | added card (#75) |
| Charging Gaia the Fierce Knight | added card (#75) |
| Charmers of the Grand Circle | added card (#75) |
| Chimera Fusion | added card (#75) |
| Chimera the Illusion Beast | added card (#75) |
| Chimera the King of Phantom Beasts | added card (#75) |
| Chimeratech Megafleet Dragon | added card (#75) |
| Chimeratech Rampage Dragon | added card (#75) |
| Chocolate Magician Girl | added card (#75) |
| Chow Chow Chan | added card (#75) |
| Chronicle Magician | added card (#75) |
| Chronicle Sorceress | added card (#75) |
| Chronicler of Nephthys | added card (#75) |
| Chronomaly Acambaro Figures | added card (#75) |
| Chronomaly Crystal Bones | added card (#75) |
| Chronomaly Golden Jet | added card (#75) |
| Chronomaly Gordian Knot | added card (#75) |
| Chronomaly Magella Globe | added card (#75) |
| Chronomaly Mayan Machine | added card (#75) |
| Chronomaly Moai Carrier | added card (#75) |
| Chronomaly Mud Golem | added card (#75) |
| Chronomaly Nebra Disk | added card (#75) |
| Chronomaly Sol Monolith | added card (#75) |
| Chronomaly Tula Guardian | added card (#75) |
| Chronomaly Tuspa Rocket | added card (#75) |
| Clear Cube | added card (#75) |
| Clear Phantom | added card (#75) |
| Clear Rage Golem | added card (#75) |
| Clear Vicious Knight | added card (#75) |
| Clear Wing Synchro Dragon of the Four Heavenly Dragons | added card (#75) |
| Clorless, Chaos King of Dark World | added card (#75) |
| Cloudcastle | added card (#75) |
| Cloudian Aerosol | added card (#75) |
| Coach Captain Bearman | added card (#75) |
| Coach Soldier Wolfbark | added card (#75) |
| Cockadoodledoo | added card (#75) |
| Comic Cat | added card (#75) |
| Comic Hand | added card (#75) |
| Commander of Swords | added card (#75) |
| Commander Souza, Swordmaster | added card (#75) |
| Condemned Maiden | added card (#75) |
| Conduction Warrior Plasma Magnum | added card (#75) |
| Conductor of Nephthys | added card (#75) |
| Construction Train Signal Red | added card (#75) |
| Contact Gate | added card (#75) |
| Contact with the Aquamirror | added card (#75) |
| Contrast HERO Chaos | added card (#75) |
| Converging Wills Dragon | added card (#75) |
| Copy Knight | added card (#75) |
| Coral Dragon | added card (#75) |
| Core Overclock | added card (#75) |
| Cornfield Coatl | added card (#75) |
| Cosmic Cyclone | added card (#75) |
| Cosmic Flare | added card (#75) |
| Cosmos Channelling | added card (#75) |
| Counterforce | added card (#75) |
| Court of Cards | added card (#75) |
| Cracking | added card (#75) |
| Cracking Dragon | added card (#75) |
| Crashbug Road | added card (#75) |
| Crashbug X | added card (#75) |
| Crashbug Y | added card (#75) |
| Crashbug Z | added card (#75) |
| Crimson Blader/Assault Mode | added card (#75) |
| Crimson Call | added card (#75) |
| Crimson Gaia | added card (#75) |
| Crimson Nova the Dark Cubic Lord | added card (#75) |
| Crimson Nova Trinity the Dark Cubic Lord | added card (#75) |
| Crimson Resonator | added card (#75) |
| Cross Attack | added card (#75) |
| Cross Keeper | added card (#75) |
| Cross-Dimensional Duel | added card (#75) |
| Crossmind Archfiend | added card (#75) |
| Crossroad Sonic Chick | added card (#75) |
| Crystal Aegis | added card (#75) |
| Crystal Beast Rainbow Dragon | added card (#75) |
| Crystal Bond | added card (#75) |
| Crystal Boon | added card (#75) |
| Crystal Brilliance | added card (#75) |
| Crystal Conclave | added card (#75) |
| Crystal Girl | added card (#75) |
| Crystal Miracle | added card (#75) |
| Crystal Skull | added card (#75) |
| Cubic Ascension | added card (#75) |
| Cubic Causality | added card (#75) |
| Cubic Dharma | added card (#75) |
| Curse of Dragon, the Cursed Dragon | added card (#75) |
| Curse of Dragon, the Magical Knight Dragon | added card (#75) |
| Cursed Bamboo Sword | added card (#75) |
| Cyber Angel Benten | added card (#75) |
| Cyber Angel Dakini | added card (#75) |
| Cyber Angel Idaten | added card (#75) |
| Cyber Angel Izana | added card (#75) |
| Cyber Angel Natasha | added card (#75) |
| Cyber Dragon Core | added card (#75) |
| Cyber Dragon Drei | added card (#75) |
| Cyber Dragon Herz | added card (#75) |
| Cyber Dragon Nachster | added card (#75) |
| Cyber Dragon Vier | added card (#75) |
| Cyber Egg Angel | added card (#75) |
| Cyber End Dragon the Decisive Strike Dragon | added card (#75) |
| Cyber Energy Shock | added card (#75) |
| Cyber Eternal | added card (#75) |
| Cyber Eternity Dragon | added card (#75) |
| Cyber Jormungardr | added card (#75) |
| Cyber Network | added card (#75) |
| Cyber Pharos | added card (#75) |
| Cyber Repair Plant | added card (#75) |
| Cyber Revsystem | added card (#75) |
| Cyber Slash Harpie Lady | added card (#75) |
| Cyberdark Cannon | added card (#75) |
| Cyberdark Chimera | added card (#75) |
| Cyberdark Claw | added card (#75) |
| Cyberdark End Dragon | added card (#75) |
| Cyberdark Inferno | added card (#75) |
| Cyberdark Invasion | added card (#75) |
| Cyberdark Realm | added card (#75) |
| Cyberdark Wurm | added card (#75) |
| Cyberdarkness Dragon | added card (#75) |
| Cyberload Fusion | added card (#75) |
| Cybernetic Fusion Support | added card (#75) |
| Cybernetic Horizon | added card (#75) |
| Cybernetic Overflow | added card (#75) |
| Cybernetic Revolution | added card (#75) |
| Cyberse Beacon | added card (#75) |
| Cycle of the World | added card (#75) |
| D - Tactics | added card (#75) |
| D.D. Destroyer | added card (#75) |
| D.D. Esper Star Sparrow | added card (#75) |
| D.D. Jet Iron | added card (#75) |
| Daigusto Falcos | added card (#75) |
| Daigusto Laplampilica | added card (#75) |
| Damage Diet | added card (#75) |
| Damage Mage | added card (#75) |
| Damage Vaccine Ω MAX | added card (#75) |
| Dangerous Frightfur Nightmary | added card (#75) |
| Dangers of the Divine | added card (#75) |
| Dark Angel | added card (#75) |
| Dark Armed Dragon Punisher | added card (#75) |
| Dark Beckoning Beast | added card (#75) |
| Dark Burning Attack | added card (#75) |
| Dark Burning Magic | added card (#75) |
| Dark Cavalry | added card (#75) |
| Dark Contact | added card (#75) |
| Dark Desertapir | added card (#75) |
| Dark Dragon Ritual | added card (#75) |
| Dark Eye Nightmare | added card (#75) |
| Dark Flare Swordsman | added card (#75) |
| Dark Magic Expanded | added card (#75) |
| Dark Magic Inheritance | added card (#75) |
| Dark Magic Mirror Force | added card (#75) |
| Dark Magic Talisman | added card (#75) |
| Dark Magical Circle | added card (#75) |
| Dark Magical Curtain | added card (#75) |
| Dark Magician Girl the Magician's Apprentice | added card (#75) |
| Dark Magician of Destruction | added card (#75) |
| Dark Magician the Dragon Knight | added card (#75) |
| Dark Magician the Knight of Dragon Magic | added card (#75) |
| Dark Magician the Magician of Black Magic | added card (#75) |
| Dark Magician, the Pharaoh's Servant | added card (#75) |
| Dark Spirit's Mastery | added card (#75) |
| Dark Supremacy | added card (#75) |
| Dark Tuner Catastrogue | added card (#75) |
| Dark Tuner Nightmare Hand | added card (#75) |
| Dark Tyranno | added card (#75) |
| Dark World Accession | added card (#75) |
| Dark World Archives | added card (#75) |
| Dark World Brainwashing | added card (#75) |
| Dark World Punishment | added card (#75) |
| Dark World Puppetry | added card (#75) |
| Dark-Eyes Illusionist Faceless Mage | added card (#75) |
| Darkest Diabolos, Lord of the Lair | added card (#75) |
| Darkflare Dragon | added card (#75) |
| Darklight | added card (#75) |
| Darklon | added card (#75) |
| Darklord Amdusc | added card (#75) |
| Darklord Contact | added card (#75) |
| Darklord Dance | added card (#75) |
| Darklord Djehuty | added card (#75) |
| Darklord Enchantment | added card (#75) |
| Darklord Eveningstar | added card (#75) |
| Darklord Gulgolet | added card (#75) |
| Darklord Ixchel | added card (#75) |
| Darklord Morningstar | added card (#75) |
| Darklord Nasten | added card (#75) |
| Darklord Nergal | added card (#75) |
| Darklord Rebellion | added card (#75) |
| Darklord Tezcatlipoca | added card (#75) |
| Darklord Ukoback | added card (#75); 511002278 is its manga version, without a script: not mapped |
| Darklord Uprising | added card (#75) |
| Darkness Resonator | added card (#75) |
| Darkuriboh | added card (#75) |
| Daybreaker | added card (#75) |
| Debunk | added card (#75) |
| Deck Devastation Virus | Its anime appearance (ZEXAL) has the game's text. ProjectIgnis' Deck Destruction Virus (511001119) is another card, from the Pyramid of Light film. |
| Deep Sea Repetiteur | added card (#75) |
| Deep Sweeper | added card (#75) |
| Deep-Eyes White Dragon, the Blue Abyss | added card (#75) |
| Deep-Space Cruiser IX | added card (#75) |
| Defender of Nephthys | added card (#75) |
| Defense of the Temple | added card (#75) |
| Defrag Dragon | added card (#75) |
| Delta The Magnet Warrior | added card (#75) |
| Demise, Agent of Armageddon | added card (#75) |
| Destined Rivals | added card (#75) |
| Destiny HERO - Dangerous | added card (#75) |
| Destiny HERO - Denier | added card (#75) |
| Destiny HERO - Destroyer Phoenix Enforcer | added card (#75) |
| Destiny HERO - Dominance | added card (#75) |
| Destiny HERO - Drawhand | added card (#75) |
| Destiny HERO - Drilldark | added card (#75) |
| Destruction Dragon | added card (#75) |
| Destruction Sword Flash | added card (#75) |
| Destruction Sword Memories | added card (#75) |
| Destruction Swordsman Fusion | added card (#75) |
| Detonating Kuriboh | added card (#75) |
| Devotee of Nephthys | added card (#75) |
| Diamond Core of Koa'ki Meiru | added card (#75) |
| Diamond Dust | added card (#75) |
| Diana the Light Spirit | added card (#75) |
| Dice Roll Battle | added card (#75) |
| Diceversity | added card (#75) |
| Dictator of D. | added card (#75) |
| Different Dimension Deepsea Trench | added card (#75) |
| Dimension Conjurer | added card (#75) |
| Dimension Gate | added card (#75) |
| Dimensional Barrier | added card (#75) |
| Disciple of Nephthys | added card (#75) |
| Distrust Paranoia | added card (#75) |
| Divine Dragon Lord Felgrand | added card (#75) |
| Divine Scorpion Beast of Serket | added card (#75) |
| Divine Serpent Apophis | added card (#75) |
| DMZ Dragon | added card (#75) |
| Doble Passe | added card (#75) |
| Dodger Dragon | added card (#75) |
| Domain of the True Monarchs | added card (#75) |
| Doodle Beast - Stego | added card (#75) |
| Doom Donuts | added card (#75) |
| Doom Kraken | added card (#75) |
| Double Attack! Wind and Thunder!! | added card (#75) |
| Double Defender | added card (#75) |
| Double Hero Attack | added card (#75) |
| Double or Nothing! | added card (#75) |
| Dragon Buster Destruction Sword | added card (#75) |
| Dragon Master Magia | added card (#75) |
| Dragon Revival Rhapsody | added card (#75) |
| Dragon Shield | added card (#75) |
| Dragon Shrine | added card (#75) |
| Dragon Spirit of White | added card (#75) |
| Dragon's Rebirth | added card (#75) |
| Dragonic Warrior | added card (#75) |
| Dragunity Arma Gram | added card (#75) |
| Dragunity Couse | added card (#75) |
| Dragunity Divine Lance | added card (#75) |
| Dragunity Divine Wind | added card (#75) |
| Dragunity Draft | added card (#75) |
| Dragunity Falchion | added card (#75) |
| Dragunity Glow | added card (#75) |
| Dragunity Guisarme | added card (#75) |
| Dragunity Knight - Areadbhair | added card (#75) |
| Dragunity Knight - Areus | added card (#75) |
| Dragunity Knight - Ascalon | added card (#75) |
| Dragunity Knight - Gormfaobhar | added card (#75) |
| Dragunity Knight - Luin | added card (#75) |
| Dragunity Legatus | added card (#75) |
| Dragunity Legion | added card (#75) |
| Dragunity Oubliette | added card (#75) |
| Dragunity Quirinus | added card (#75) |
| Dragunity Remus | added card (#75) |
| Dragunity Senatus | added card (#75) |
| Dragunity Whirlwind | added card (#75) |
| Drastic Draw | added card (#75) |
| Draw Muscle | added card (#75) |
| Drill Armed Dragon | added card (#75) |
| Drill Barnacle | added card (#75) |
| Droll & Lock Bird | added card (#75) |
| Drowning Mirror Force | added card (#75) |
| Duamutef, Blessing of Horus | added card (#75) |
| Duel Evolution - Assault Zone | added card (#75) |
| Duke Archfiend | added card (#75) |
| Duoterion | added card (#75) |
| Dust Knight | added card (#75) |
| Dust Storm of Gusto | added card (#75) |
| Dustflame Blast | added card (#75) |
| Duza the Meteor Cubic Vessel | added card (#75) |
| Earth Armor Ninja | added card (#75) |
| Earthbound Geoglyph | added card (#75) |
| Earthbound Greater Linewalker | added card (#75) |
| Earthbound Immortal Red Nova | added card (#75) |
| Eclipse Wyvern | added card (#75) |
| Edea the Heavenly Squire | added card (#75) |
| Edge Imp Chain | added card (#75) |
| Edge Imp Scythe | added card (#75) |
| Edge Imp Tomahawk | added card (#75) |
| Ego Boost | added card (#75) |
| Ehther the Heavenly Monarch | added card (#75) |
| Eidos the Underworld Monarch | added card (#75) |
| Eidos the Underworld Squire | added card (#75) |
| Ekhajar, Descendant Dragon of the Ice Barrier | added card (#75) |
| Elborz, the Sacred Lands of Simorgh | added card (#75) |
| Elder Entity Norden | added card (#75) |
| Elder of the Six Samurai | added card (#75) |
| Electric Jellyfish | added card (#75) |
| Electro Blaster | added card (#75) |
| Elegy the Melodious Diva | added card (#75) |
| Elemental HERO Blazeman | added card (#75) |
| Elemental HERO Brave Neos | added card (#75) |
| Elemental HERO Clay Guardian | added card (#75); its anime version is the anime-only Elemental HERO Clay Guardian (Anime), which plays it (one passcode, one card) |
| Elemental HERO Cosmo Neos | added card (#75) |
| Elemental HERO Flame Wingman - Infernal Rage | added card (#75) |
| Elemental HERO Grandmerge | added card (#75) |
| Elemental HERO Honest Neos | added card (#75) |
| Elemental HERO Liquid Soldier | added card (#75) |
| Elemental HERO Nebula Neos | added card (#75) |
| Elemental HERO Neos Kluger | added card (#75) |
| Elemental HERO Shadow Mist | added card (#75) |
| Elemental HERO Shining Neos Wingman | added card (#75) |
| Elemental HERO Solid Soldier | added card (#75) |
| Elemental HERO Spirit of Neos | added card (#75) |
| Elemental HERO Sunrise | added card (#75) |
| Elemental HERO Thunder Giant - Voltic Thunder | added card (#75) |
| Emergeroid Call | added card (#75) |
| Empire of Endymion | added card (#75) |
| EN - Engage Neo Space | added card (#75) |
| EN Wave | added card (#75) |
| End of the World Ruler | added card (#75) |
| Endymion's Lab | added card (#75) |
| Endymion, the Magistus of Mastery | added card (#75) |
| Enlightenment Dragon | added card (#75) |
| Envoy of Chaos | added card (#75) |
| Epsilon The Magnet Warrior | added card (#75) |
| Erebus the Underworld Monarch | added card (#75) |
| Eria the Water Channeler | added card (#75) |
| Escalation of the Monarchs | added card (#75) |
| Escher the Frost Vassal | added card (#75) |
| ESP Amplifier | added card (#75) |
| Esper Girl | added card (#75) |
| Eternal Favorite | added card (#75) |
| Eternal Soul | added card (#75) |
| Eternal Sunshine | added card (#75) |
| Evening Twilight Knight | added card (#75) |
| Evenly Matched | added card (#75) |
| Everlasting Alloy | added card (#75) |
| Evigishki Gustkraken | added card (#75) |
| Evigishki Levianima | added card (#75) |
| Evigishki Neremanas | added card (#75) |
| Evil Assault | added card (#75) |
| Evil Box | added card (#75) |
| Evil HERO Adusted Gold | added card (#75) |
| Evil HERO Darkest Knight | added card (#75) |
| Evil HERO Dead-End Prison | added card (#75) |
| Evil HERO Infernal Rider | added card (#75) |
| Evil HERO Inferno Wing - Backfire | added card (#75) |
| Evil HERO Malicious Bane | added card (#75) |
| Evil HERO Neos Lord | added card (#75) |
| Evil HERO Sinister Necrom | added card (#75) |
| Evil HERO Toxic Bubble | added card (#75) |
| Evil HERO Vicious Claws | added card (#75) |
| Evil Mind | added card (#75) |
| Evilswarm Mandragora | added card (#75) |
| Evilswarm Salamandra | added card (#75) |
| Evolution End Burst | added card (#75) |
| Exodia, the Legendary Defender | added card (#75) |
| Exxod Fires of Rage | added card (#75) |
| Fabled Andwraith | added card (#75) |
| Fabled Gammajin | added card (#75) |
| Fabled Levilazebul | added card (#75) |
| Fabled Marcosia | added card (#75) |
| Fabled Realm's Revival | added card (#75) |
| Fabled Treason | added card (#75) |
| Face Card Fusion | added card (#75) |
| Fairy Tail - Luna | added card (#75) |
| Fairy Tail - Rella | added card (#75) |
| Fairy Tail - Sleeper | added card (#75) |
| Fairy Tail - Snow | added card (#75) |
| Fallen Paradise | added card (#75) |
| Fallen Paradise of the Sacred Beasts | added card (#75) |
| Fallen Sanctuary | added card (#75) |
| Familiar-Possessed - Dharc | added card (#75) |
| Familiar-Possessed - Lyna | added card (#75) |
| Favorite Contact | added card (#75) |
| Favorite Hero | added card (#75) |
| Favorite HERO Flame Wingman | added card (#75) |
| Favorite HERO Shining Flare Wingman | added card (#75) |
| Feast of the Wild LV5 | added card (#75) |
| Feedback Warrior | added card (#75) |
| Felis, Lightsworn Archer | added card (#75) |
| Fencing Fire Ferret | added card (#75) |
| Fenrir the Nordic Wolf | added card (#75) |
| Fiend Piece Golem | added card (#75) |
| Fiend Reflection of the Millennium | added card (#75) |
| Fiendish Golem | added card (#75) |
| Fighting Flame Dragon | added card (#75) |
| Fighting Flame Sword | added card (#75) |
| Fighting Flame Swordsman | added card (#75) |
| Final Light | added card (#75) |
| Fire Ejection | added card (#75) |
| Fire Formation - Tenki | added card (#75) |
| Fire Hand | added card (#75) |
| Fish Sonar | added card (#75) |
| Fishborg Archer | added card (#75) |
| Fishborg Doctor | added card (#75) |
| Fishborg Harpooner | added card (#75) |
| Fishborg Launcher | added card (#75) |
| Fishborg Planter | added card (#75) |
| Fist Armed Dragon | added card (#75) |
| Fist of Fate | added card (#75) |
| Flame Armor Ninja | added card (#75) |
| Flame Coating Metalmorph | added card (#75) |
| Flame Swordsdance | added card (#75) |
| Flame Swordsrealm | added card (#75) |
| Flavian - Colosseum of the Gladiator Beasts | added card (#75) |
| Flelf | added card (#75) |
| Flower Cardian Boardefly | added card (#75) |
| Flower Cardian Cherry Blossom | added card (#75) |
| Flower Cardian Moonflowerviewing | added card (#75) |
| Flowering Etoile the Melodious Magnificat | added card (#75) |
| Fluffal Cat | added card (#75) |
| Fluffal Crane | added card (#75) |
| Fluffal Dog | added card (#75) |
| Fluffal Dolphin | added card (#75) |
| Fluffal Mouse | added card (#75) |
| Fluffal Owl | added card (#75) |
| Fluffal Penguin | added card (#75) |
| Fluffal Rabbit | added card (#75) |
| Focused Aquamirror | added card (#75) |
| Forbidden Droplet | added card (#75) |
| Force Resonator | added card (#75) |
| Form Change | added card (#75) |
| Fortissimo | added card (#75) |
| Fortune Fairy Ann | added card (#75) |
| Fortune Fairy Chee | added card (#75) |
| Fortune Fairy En | added card (#75) |
| Fortune Fairy Hikari | added card (#75) |
| Fortune Fairy Hu | added card (#75) |
| Fortune Fairy Swee | added card (#75) |
| Fortune Lady Calling | added card (#75) |
| Fortune Lady Every | added card (#75) |
| Fortune Lady Past | added card (#75) |
| Fortune Lady Rewind | added card (#75) |
| Fortune Vision | added card (#75) |
| Fossil Dragon Skullgar | added card (#75) |
| Fossil Dragon Skullgios | added card (#75) |
| Fossil Fusion | added card (#75) |
| Fossil Machine Skull Buggy | added card (#75) |
| Fossil Machine Skull Convoy | added card (#75) |
| Fossil Machine Skull Wagon | added card (#75) |
| Fossil Warrior Skull Bone | added card (#75) |
| Fossil Warrior Skull King | added card (#75) |
| Fossil Warrior Skull Knight | added card (#75) |
| Fragment Fusion | added card (#75) |
| Freezing Chains of the Ice Barrier | added card (#75) |
| Frightfur Cruel Whale | added card (#75) |
| Frightfur Daredevil | added card (#75) |
| Frightfur Jar | added card (#75) |
| Frightfur Patchwork | added card (#75) |
| Frightfur Repair | added card (#75) |
| Frightfur Tiger | added card (#75) |
| Frightfur Wolf | added card (#75) |
| Frost Blast of the Monarchs | added card (#75) |
| Frost Tiger | added card (#75) |
| Frozen Domain of the Ice Barrier | added card (#75) |
| Full-Force Strike | added card (#75) |
| Full-Speed Warrior | added card (#75) |
| Funny Dark Rabbit | added card (#75) |
| Fury of Kairyu-Shin | added card (#75) |
| Fusion Conscription | added card (#75) |
| Fusion Destiny | added card (#75) |
| Fusion Reserve | added card (#75) |
| Future Fusion Nova | added card (#75) |
| Gadget Gamer | added card (#75) |
| Gagaga Clerk | added card (#75) |
| Gagaga Gardna | added card (#75) |
| Gagaga Sister | added card (#75) |
| Gaia the Fierce Knight Origin | added card (#75) |
| Gaia the Magical Knight | added card (#75) |
| Gaia the Magical Knight of Dragons | added card (#75) |
| Galactikuriboh | added card (#75) |
| Galaxy Brave | added card (#75) |
| Galaxy Cleric | added card (#75) |
| Galaxy Cyclone | added card (#75) |
| Galaxy Defense Robot Orbital 7 | added card (#75) |
| Galaxy Serpent | added card (#75) |
| Galaxy Soldier | added card (#75) |
| Galaxy Summoner | added card (#75) |
| Galaxy War Drake | added card (#75) |
| Galaxy Wizard | added card (#75) |
| Galaxy Worm | added card (#75) |
| Galaxy-Eyes Afterglow Dragon | added card (#75) |
| Galaxy-Eyes Cloudragon | added card (#75) |
| Galaxy-Eyes Photon Change Dragon | added card (#75) |
| Galloping Gaia | added card (#75) |
| Gameciel, the Sea Turtle Kaiju | added card (#75) |
| Gamma The Electromagnet Warrior | added card (#75) |
| Gamushara | added card (#75) |
| Ganbara Knight | added card (#75) |
| Gandora-G the Dragon of Destruction | added card (#75) |
| Garden Rose Maiden | added card (#75) |
| Gate Guardian of Thunder and Wind | added card (#75) |
| Gate Guardian of Water and Thunder | added card (#75) |
| Gate Guardian of Wind and Water | added card (#75) |
| Gate Guardians Combined | added card (#75) |
| Gateway to Chaos | added card (#75) |
| Gatling Ogre | added card (#75) |
| Gearfried the Red-Eyes Iron Knight | added card (#75) |
| Geistgrinder Golem | added card (#75) |
| Gem-Knight Amber | added card (#75) |
| Gem-Knight Amethyst | added card (#75) |
| Gem-Knight Dispersion | added card (#75) |
| Gem-Knight Hollowcore | added card (#75) |
| Gem-Knight Iolite | added card (#75) |
| Gem-Knight Lady Rose Diamond | added card (#75) |
| Gem-Knight Lapis | added card (#75) |
| Gem-Knight Lazuli | added card (#75) |
| Gem-Knight Master Diamond | added card (#75) |
| Gem-Knight Master Diamond Dispersion | added card (#75) |
| Gem-Knight Nepyrim | added card (#75) |
| Gem-Knight Obsidian | added card (#75) |
| Gem-Knight Quartz | added card (#75) |
| Gem-Knight Sardonyx | added card (#75) |
| Gem-Knight Seraphinite | added card (#75) |
| Gem-Knight Zirconia | added card (#75) |
| General Wayne of the Ice Barrier | added card (#75) |
| Generation Next | added card (#75) |
| Genni, the Maid of Endymion | added card (#75) |
| Genta, Gateman of Dark World | added card (#75) |
| Gentlemander | added card (#75) |
| Georgius, Swordman of the Ice Barrier | added card (#75) |
| Ghost Belle & Haunted Mansion | added card (#75) |
| Ghost Ogre & Snow Rabbit | added card (#75) |
| Ghost Sleeper, the Underworld Princess | added card (#75) |
| Ghost Wyvern, the Underworld Dragon | added card (#75) |
| Gigarays Gandora the Dragon of Destruction | added card (#75) |
| Gillagillancer | added card (#75) |
| Gimmick Puppet Bisque Doll | added card (#75) |
| Gimmick Puppet Des Troy | added card (#75) |
| Gimmick Puppet Dreary Doll | added card (#75) |
| Gimmick Puppet Egg Head | added card (#75) |
| Gimmick Puppet Fiendish Knight | added card (#75) |
| Gimmick Puppet Humpty Dumpty | added card (#75) |
| Gimmick Puppet Little Soldiers | added card (#75) |
| Gimmick Puppet Terror Baby | added card (#75) |
| Gimmick Puppet Twilight Joker | added card (#75) |
| Gishki Avance | added card (#75) |
| Gishki Diviner | added card (#75) |
| Gishki Emilia | added card (#75) |
| Gishki Grimness | added card (#75) |
| Gishki Mollusk | added card (#75) |
| Gishki Natalia | added card (#75) |
| Gishki Nekromirror | added card (#75) |
| Gishki Photomirror | added card (#75) |
| Gishki Psychelone | added card (#75) |
| Gishki Vision | added card (#75) |
| Gishki Zielgigas | added card (#75) |
| Glacial Beast Blizzard Wolf | added card (#75) |
| Glacial Beast Polar Penguin | added card (#75) |
| Gladiator Beast Attorix | added card (#75) |
| Gladiator Beast Augustus | added card (#75) |
| Gladiator Beast Charge | added card (#75) |
| Gladiator Beast Claudius | added card (#75) |
| Gladiator Beast Domitianus | added card (#75) |
| Gladiator Beast Essedarii | added card (#75) |
| Gladiator Beast Gistel | added card (#75) |
| Gladiator Beast Nerokius | added card (#75) |
| Gladiator Beast Noxious | added card (#75) |
| Gladiator Beast Sagittarii | added card (#75) |
| Gladiator Beast Tygerius | added card (#75) |
| Gladiator Beast United | added card (#75) |
| Gladiator Beast Vespasius | added card (#75) |
| Gladiator Beast's Comeback | added card (#75) |
| Gladiator Naumachia | added card (#75) |
| Gladiator Rejection | added card (#75) |
| Gladiator Taming | added card (#75) |
| Glowing Crossbow | added card (#75) |
| Goblin Marauding Squad | added card (#75) |
| Goblindbergh | added card (#75) |
| Golden-Eyes Idol | added card (#75) |
| Golem that Guards the Millennium Treasures | added card (#75) |
| Gorgonic Cerberus | added card (#75) |
| Gorgonic Gargoyle | added card (#75) |
| Gorgonic Ghoul | added card (#75) |
| Gottoms' Second Call | added card (#75) |
| Goyo Chaser | added card (#75) |
| Grand Spiritual Art - Ichirin | added card (#75) |
| Grapha, Dragon Lord of Dark World | added card (#75) |
| Grapha, Dragon Overlord of Dark World | added card (#75) |
| Gravekeeper's Ambusher | added card (#75) |
| Gravekeeper's Headman | added card (#75) |
| Gravekeeper's Heretic | added card (#75) |
| Gravekeeper's Inscription | added card (#75) |
| Gravekeeper's Nobleman | added card (#75) |
| Gravekeeper's Oracle | added card (#75) |
| Gravekeeper's Recruiter | added card (#75) |
| Gravekeeper's Shaman | added card (#75) |
| Gravekeeper's Spiritualist | added card (#75) |
| Gravekeeper's Supernaturalist | added card (#75) |
| Gravekeeper's Trap | added card (#75) |
| Gravity Blaster | added card (#75) |
| Graydle Dragon | added card (#75) |
| Green Ninja | added card (#75) |
| Gruesome Grave Squirmer | added card (#75) |
| Guard Mantis | added card (#75) |
| Guardian of the Voiceless Voice | added card (#75) |
| Guardian Slime | added card (#75) |
| Gusto Codor | added card (#75) |
| Gusto Falco | added card (#75) |
| Gusto Griffin | added card (#75) |
| Gusto Vedir | added card (#75) |
| Guts of Steel | added card (#75) |
| H.E.R.O. Flash! | added card (#75) |
| Hack Worm | added card (#75) |
| Half Unbreak | added card (#75) |
| Hammer Bounzer | added card (#75) |
| Hapi, Guidance of Horus | added card (#75) |
| Harmonic Waves | added card (#75) |
| Harpie Channeler | added card (#75) |
| Harpie Dancer | added card (#75) |
| Harpie Harpist | added card (#75) |
| Harpie Lady Elegance | added card (#75) |
| Harpie Oracle | added card (#75) |
| Harpie Perfumer | added card (#75) |
| Harpie's Feather Rest | added card (#75) |
| Harpie's Pet Dragon - Fearsome Fire Blast | added card (#75) |
| Hazy Flame Sphynx | added card (#75) |
| Heart of Gaia | added card (#75) |
| Heart of the Blue-Eyes | added card (#75) |
| Heavy Storm Duster | added card (#75) |
| Heraldic Beast Aberconway | added card (#75) |
| Heraldic Beast Amphisbaena | added card (#75) |
| Heraldic Beast Eale | added card (#75) |
| Heraldic Beast Gryphon | added card (#75) |
| Heraldic Beast Stad Whale | added card (#75) |
| Hero's Rule 1: Five Freedoms | added card (#75) |
| Heroic Challenger - Ambush Soldier | added card (#75) |
| Heroic Challenger - Assault Halberd | added card (#75) |
| Heroic Challenger - Clasp Sword | added card (#75) |
| Heroic Challenger - Knuckle Sword | added card (#75) |
| Heroic Challenger - Morning Star | added card (#75) |
| Heroic Challenger - Night Watchman | added card (#75) |
| Heroic Challenger - Spartan | added card (#75) |
| Heroic Challenger - Swordshield | added card (#75) |
| Heroic Challenger - Thousand Blades | added card (#75) |
| Heroic Challenger - War Hammer | added card (#75) |
| Hexa Spirit of the Ice Barrier | added card (#75) |
| Hi-Speedroid Clear Wing Rider | added card (#75) |
| Hi-Speedroid Cork Shooter | added card (#75) |
| Hi-Speedroid Glider #2 | added card (#75) |
| Hi-Speedroid Kendama | added card (#75) |
| Hi-Speedroid Kitedrake | added card (#75) |
| Hidden Temples of Necrovalley | added card (#75) |
| Hidden Village of Ninjitsu Arts | added card (#75) |
| High Rate Draw | added card (#75) |
| Highness Archfiend | added card (#75) |
| Hiita the Fire Channeler | added card (#75) |
| Holactie the Creator of Light | added card (#75) |
| Horned Saurus | added card (#75) |
| Horus the Black Flame Deity | added card (#75) |
| Hot Red Dragon Archfiend Abyss | added card (#75) |
| Hushed Psychic Cleric | added card (#75) |
| Hyper Blaze | added card (#75) |
| Hysteric Sign | added card (#75) |
| I.A.S. -Invasive Alien Species- | added card (#75) |
| Ice Doll | added card (#75) |
| Ice Doll Mirror | added card (#75) |
| Ice Hand | added card (#75) |
| Ice Mirror | added card (#75) |
| Icy Breeze Refrain | added card (#75) |
| Icy Crevasse | added card (#75) |
| Illusion Gate | added card (#75, stand-in): upstream has a video game version only |
| Illusion Magic | added card (#75) |
| Illusion of Chaos | added card (#75) |
| Illusionist Faceless Magician | added card (#75) |
| Illusory Snatcher | added card (#75) |
| Impenetrable Attack | added card (#75) |
| Imperial Bower | added card (#75) |
| Imperial Tombs of Necrovalley | added card (#75) |
| Imperion Magnum the Superconductive Battlebot | added card (#75) |
| Imsety, Glory of Horus | added card (#75) |
| Incarnated Machine Angel | added card (#75) |
| Incoming Machine! | added card (#75) |
| Indulged Darklord | added card (#75) |
| Infected Mail | added card (#75) |
| Infernity Archer | added card (#75) |
| Infernity Barrier | added card (#75) |
| Infernity Conjurer | added card (#75) |
| Infernity Doom Archfiend | added card (#75) |
| Infernity General | added card (#75) |
| Infernity Paranoia | added card (#75) |
| Infernity Sage | added card (#75) |
| Infernity Suppression | added card (#75) |
| Infernity Wildcat | added card (#75) |
| Inferno of the Sacred Beasts - Uria, Lord of Searing Flames | added card (#75) |
| Infinite Impermanence | added card (#75) |
| Infinity of the Sacred Beasts - Raviel, Lord of Phantasms | added card (#75) |
| Instant Contact | added card (#75) |
| Interceptomato | added card (#75) |
| Intrigue Shield | added card (#75) |
| Iron Call | added card (#75) |
| Ironhammer the Giant | added card (#75) |
| Jack Wyvern | added card (#75) |
| Jain, Twilightsworn General | added card (#75) |
| Jar of Avarice | added card (#75) |
| Jar Turtle | added card (#75) |
| Jet Synchron | added card (#75) |
| Jinzo - Jector | added card (#75) |
| Jinzo the Machine Menace | added card (#75) |
| Jioh the Gravity Ninja | added card (#75) |
| Joker's Knight | added card (#75) |
| Joker's Straight | added card (#75) |
| Joker's Wild | added card (#75) |
| Jongleur-Ghoul Illusionist | added card (#75) |
| Jormungardr the Nordic Serpent | added card (#75) |
| Judge of the Ice Barrier | added card (#75) |
| Junk Armor | added card (#75); 511001638 is its manga version, without a script: not mapped |
| Junk Converter | added card (#75) |
| Junk Giant | added card (#75) |
| Junk Mail | added card (#75) |
| Junk Meister | added card (#75) |
| Junk Puppet | added card (#75) |
| Junk Servant | added card (#75) |
| Junk Signal | added card (#75) |
| Junk Sleep | added card (#75) |
| Junk Speeder | added card (#75) |
| Junk Warrior Extreme | added card (#75) |
| Junk Warrior/Assault Mode | added card (#75) |
| Jurrac Astero | added card (#75) |
| Jurrac Impact | added card (#75) |
| Jurrac Megalo | added card (#75) |
| Jurrac Stego | added card (#75) |
| Jurrac Volcano | added card (#75) |
| Kagero the Cannon Ninja | added card (#75) |
| Kaibaman the Legend | added card (#75) |
| Kairyu-Shin's Dark Reef | added card (#75) |
| Kaitoptera | added card (#75) |
| Kamui, Hope of Gusto | added card (#75) |
| Karakuri Barrel mdl 96 "Shinkuro" | added card (#75) |
| Karakuri Bonze mdl 9763 "Kunamzan" | added card (#75) |
| Karakuri Cash Inn | added card (#75) |
| Karakuri Cash Shed | added card (#75) |
| Karakuri Gama mdl 4624 "Shirokunishi" | added card (#75) |
| Karakuri Gama Oil | added card (#75) |
| Karakuri Komachi mdl 224 "Ninishi" | added card (#75) |
| Karakuri Muso mdl 818 "Haipa" | added card (#75) |
| Karakuri Ninja mdl 7749 "Nanashick" | added card (#75) |
| Karakuri Super Shogun mdl 00N "Bureibu" | added card (#75) |
| Karma of the Destruction Swordsman | added card (#75) |
| Key Man the Key Warrior | added card (#75) |
| Kidmodo Dragon | added card (#75) |
| King Beast Barbaros | added card (#75) |
| King's Resonance | added card (#75) |
| King's Sarcophagus | added card (#75) |
| Kiwi Magician Girl | added card (#75) |
| Knight Armed Dragon, the Armored Knight Dragon | added card (#75) |
| Koa'ki Meiru Overload | added card (#75) |
| Koa'ki Meiru Prototype | added card (#75) |
| Koa'ki Meiru Supplier | added card (#75) |
| Koa'ki Meiru Wall | added card (#75) |
| Kuribohrn | added card (#75) |
| Kuribon the Fairy Spirit | added card (#75) |
| Labrynth Archfiend | added card (#75) |
| Labyrinth Heavy Tank | added card (#75) |
| Labyrinth Wall Shadow | added card (#75) |
| Lair of Darkness | added card (#75) |
| Lancea, Ancestral Dragon of the Ice Mountain | added card (#75) |
| Last Hope of Nephthys | added card (#75) |
| Latinum, Exarch of Dark World | added card (#75) |
| Laval Archer | added card (#75) |
| Laval Blaster | added card (#75) |
| Laval Coatl | added card (#75) |
| Laval Lakeside Lady | added card (#75) |
| Laval Magma Cannoneer | added card (#75) |
| Laval Phlogis | added card (#75) |
| Lavalval Dragun | added card (#75) |
| Lavalval Exlord | added card (#75) |
| Lavalval Salamander | added card (#75) |
| Law of the Cosmos | added card (#75) |
| Lefty Driver | added card (#75) |
| Legendary Lord Six Samurai - Enishi | added card (#75) |
| Legendary Lord Six Samurai - Kizan | added card (#75) |
| Legendary Lord Six Samurai - Shi En | added card (#75) |
| Legendary Secret of the Six Samurai | added card (#75) |
| Legion the Fiend Jester | added card (#75) |
| Leo, the Keeper of the Sacred Tree | added card (#75) |
| Leraje the God of Archery | added card (#75) |
| Level Lifter | added card (#75) |
| Level Resist Wall | added card (#75) |
| Life Extreme | added card (#75) |
| Light and Darkness Ritual | added card (#75) |
| Light Force | added card (#75) |
| Light Law Medium | added card (#75) |
| Lightpulsar Dragon | added card (#75) |
| Lightray Daedalus | added card (#75) |
| Lightserpent | added card (#75) |
| Lightsworn Aegis | added card (#75) |
| Lightsworn Dragonling | added card (#75) |
| Lightsworn Judgment | added card (#75) |
| Lightsworn Sanctuary | added card (#75) |
| Lilith, Lady of Lament | added card (#75) |
| Lionhearted Locomotive | added card (#75) |
| Litmus Doom Ritual | added card (#75) |
| Litmus Doom Swordsman | added card (#75) |
| Little Fairy | added card (#75) |
| Lo, the Prayers of the Voiceless Voice | added card (#75) |
| Localized Tornado | added card (#75) |
| Loop of Destruction | added card (#75) |
| Loris, Lady of Lament | added card (#75) |
| Lucent, Netherlord of Dark World | added card (#75) |
| Lucky Loan | added card (#75) |
| Lumina, Twilightsworn Shaman | added card (#75) |
| Luna Light Perfume | added card (#75) |
| Lunalight Crimson Fox | added card (#75) |
| Lunalight Emerald Bird | added card (#75) |
| Lunalight Fusion | added card (#75) |
| Lunalight Gold Leo | added card (#75) |
| Lunalight Kaleido Chick | added card (#75) |
| Lunalight Liger Dancer | added card (#75) |
| Lunalight Masquerade | added card (#75) |
| Lunalight Perfume Dancer | added card (#75) |
| Lunalight Reincarnation Dance | added card (#75) |
| Lunalight Sabre Dancer | added card (#75) |
| Lunalight Scarlet Tiger | added card (#75) |
| Lunalight Serenade Dance | added card (#75) |
| Lunalight Silver Hound | added card (#75) |
| Lunalight Yellow Marten | added card (#75) |
| Lyla, Twilightsworn Enchantress | added card (#75) |
| Machina Air Raider | added card (#75) |
| Machina Citadel | added card (#75) |
| Machina Defense Perimeter | added card (#75) |
| Machina Irradiator | added card (#75) |
| Machina Megaform | added card (#75) |
| Machina Metalcruncher | added card (#75) |
| Machina Overdrive | added card (#75) |
| Machina Possesstorage | added card (#75) |
| Machina Redeployment | added card (#75) |
| Machina Resavenger | added card (#75) |
| Machina Ruinforce | added card (#75) |
| Machina Unclaspare | added card (#75) |
| Machine Angel Ritual | added card (#75) |
| Mad Mauler | added card (#75) |
| Magia Magic - Thunder of Judgment | added card (#75) |
| Magic Hand | added card (#75) |
| Magical Cylinders | added card (#75) |
| Magical Undertaker | added card (#75) |
| Magician Navigation | added card (#75) |
| Magician of Chaos | added card (#75) |
| Magician of Dark Illusion | added card (#75) |
| Magician of Faithfulness | added card (#75) |
| Magician's Robe | added card (#75) |
| Magician's Rod | added card (#75) |
| Magician's Salvation | added card (#75) |
| Magicians' Combination | added card (#75) |
| Magicians' Souls | added card (#75) |
| Magikuriboh | added card (#75) |
| Magistery Alchemist | added card (#75) |
| Magnet Bonding | added card (#75) |
| Magnet Conversion | added card (#75) |
| Magnet Induction | added card (#75) |
| Magnet Warrior Omega Plus | added card (#75) |
| Magnet Warrior Sigma Minus | added card (#75) |
| Magnet Warrior Sigma Plus | added card (#75) |
| Magnetic Field | added card (#75) |
| Magnificent Machine Angel | added card (#75) |
| Maiden in Love | added card (#75) |
| Maiden of the Millennium Moon | added card (#75) |
| Maiden of White | added card (#75) |
| Maiden with Eyes of Blue | added card (#75) |
| Majestic Absorption | added card (#75) |
| Majestic Mirage | added card (#75) |
| Majesty Hyperion | added card (#75) |
| Majesty of the White Dragons | added card (#75) |
| Majesty with Eyes of Blue | added card (#75) |
| Makourai, the Lightning Strike | added card (#75) |
| Malefic Paradigm Dragon | added card (#75) |
| Malefic Paradox Gear | added card (#75) |
| Malefic Territory | added card (#75) |
| Malice, Lady of Lament | added card (#75) |
| Malicevorous Fork | added card (#75) |
| Malicevorous Knife | added card (#75) |
| Malicevorous Spoon | added card (#75) |
| Mara of the Nordic Alfar | added card (#75) |
| March of the Dark Brigade | added card (#75) |
| March of the Monarchs | added card (#75) |
| Marmiting Captain | added card (#75) |
| Martyr of the Sacred Beasts | added card (#75) |
| Mask Change II | added card (#75) |
| Mask Charge | added card (#75) |
| Masked Beast Des Gardius | added card (#75) |
| Masked Chameleon | added card (#75) |
| Masked HERO Anki | added card (#75) |
| Masked HERO Atomic | added card (#75) |
| Masked HERO Dark Law | added card (#75) |
| Masked HERO Divine Wind | added card (#75) |
| Masked HERO Dusk Crow | added card (#75); its anime version 100000514 is a Normal Monster placeholder without a script: not mapped |
| Masked HERO Fountain | added card (#75); its anime version 100000517 is a Normal Monster placeholder without a script: not mapped |
| Masked HERO Furnace | added card (#75) |
| Masked HERO Koga | added card (#75) |
| Masked Ninja Ebisu | added card (#75) |
| Master of Chaos | added card (#75) |
| Master of the Flaming Dragonswords | added card (#75) |
| Master with Eyes of Blue | added card (#75) |
| Masterflare Hyperion | added card (#75) |
| Matador Archfiend | added card (#75) |
| Matriarch of Nephthys | added card (#75) |
| Mature Chronicle | added card (#75) |
| Mausoleum of White | added card (#75) |
| Max Metalmorph | added card (#75) |
| Maxx "C" | added card (#75) |
| Mega Fortress Whale | added card (#75) |
| Megalosmasher X | added card (#75) |
| Megaroid City | added card (#75) |
| Meizen the Battle Ninja | added card (#75) |
| Meklord Army Deployer Obbligato | added card (#75) |
| Meklord Assembly | added card (#75) |
| Meklord Astro Dragon Triskelion | added card (#75) |
| Meklord Astro the Eradicator | added card (#75) |
| Meklord Deflection | added card (#75) |
| Meklord Emperor Wisel - Synchro Absorption | added card (#75) |
| Meklord Factory | added card (#75) |
| Meklord Nucleus Infinity Core | added card (#75) |
| Mektimed Blast | added card (#75) |
| Melodious Concerto | added card (#75) |
| Memory Loss | added card (#75) |
| Mental Seeker | added card (#75) |
| Merciful Machine Angel | added card (#75) |
| Merciless Scorpion of Serket | added card (#75) |
| Metal Illusionist | added card (#75) |
| Metalzoa X | added card (#75) |
| Metamorphosed Insect Queen | added card (#75) |
| Metaphys Armed Dragon | added card (#75) |
| Metaphys Daedalus | added card (#75) |
| Metaphys Horus | added card (#75) |
| Metaphys Nephthys | added card (#75) |
| Meteor Black Comet Dragon | added card (#75) |
| Meteor Dragon Red-Eyes Impact | added card (#75) |
| Meteor Rush - Monochroid | added card (#75) |
| Michael, the Arch-Lightsworn | added card (#75) |
| Mighty Warrior | added card (#75) |
| Millennium Ankh | added card (#75) |
| Millennium Revelation | added card (#75) |
| Millennium Seeker | added card (#75) |
| Millennium-Eyes Illusionist | added card (#75) |
| Millennium-Eyes Restrict | added card (#75) |
| Mimighoul Archfiend | added card (#75) |
| Mind Scan | added card (#75) |
| Minerva, Lightsworn Maiden | added card (#75) |
| Minerva, Scholar of the Sky | added card (#75) |
| Minerva, the Athenian Lightsworn | added card (#75) |
| Mini-Guts | added card (#75) |
| Miracle Ejector | added card (#75) |
| Miracle Stone | added card (#75) |
| Mirage Mirror Force | added card (#75) |
| Mirage Swordsman | added card (#75) |
| Mirror Force Launcher | added card (#75) |
| Mirror Mage of the Ice Barrier | added card (#75) |
| Mirror Mail | added card (#75) |
| Mirror Resonator | added card (#75) |
| Mirror Swordknight | added card (#75) |
| Miscellaneousaurus | added card (#75) |
| Mischief of the Yokai | added card (#75) |
| Mist Bird Clausolas | added card (#75) |
| Mistaken Arrest | added card (#75) |
| Mitsu the Insect Ninja | added card (#75) |
| Mixeroid | added card (#75) |
| Mobius the Mega Monarch | added card (#75) |
| Mogmole | added card (#75) |
| Moissa Wight | added card (#75) |
| Mokey Mokey Adrift | added card (#75) |
| Molten Conduction Field | added card (#75) |
| Monarchic Perfection | added card (#75) |
| Mono Synchron | added card (#75) |
| Monster Slots | added card (#75) |
| Moonlit Papillon | added card (#75) |
| Morpho Butterspy | added card (#75) |
| Morphtronic Converter | added card (#75) |
| Morphtronic Earfon | added card (#75) |
| Morphtronic Scannen | added card (#75) |
| Morphtronic Smartfon | added card (#75) |
| Morphtronic Staplen | added card (#75) |
| Morphtronic Telefon | added card (#75) |
| Motivating Captain | added card (#75) |
| Motor Kaiser | added card (#75) |
| Multiplying Kuriboh! | added card (#75) |
| Musto, Oracle of Gusto | added card (#75) |
| Mystery Shell Dragon | added card (#75) |
| Mythic Tree Dragon | added card (#75) |
| Mythic Water Dragon | added card (#75) |
| Nanana | added card (#75) |
| Naturia Blessing | added card (#75) |
| Naturia Camellia | added card (#75) |
| Naturia Gaiastrio | added card (#75) |
| Naturia Marron | added card (#75) |
| Naturia Mole Cricket | added card (#75) |
| Naturia Pineapple | added card (#75) |
| Naturia Sacred Tree | added card (#75) |
| Necro Defender | added card (#75) |
| Necro Synchron | added card (#75) |
| Necrovalley Temple | added card (#75) |
| Necrovalley Throne | added card (#75) |
| Necroworld Banshee | added card (#75) |
| Needle Sunfish | added card (#75) |
| Nefarious Archfiend Eater of Nefariousness | added card (#75) |
| Neo Flamvell Lady | added card (#75) |
| Neo Kaiser Sea Horse | added card (#75) |
| Neo Space Connector | added card (#75) |
| Neos Fusion | added card (#75) |
| Neutron Blast | added card (#75) |
| NEXT | added card (#75) |
| Night Beam | added card (#75) |
| Night's End Administrator | added card (#75) |
| Nightmare Pain | added card (#75) |
| Nightmare Throne | added card (#75) |
| Nightmare-Eyes Restrict | added card (#75) |
| Nightwinged Cleric | added card (#75) |
| Nimble Angler | added card (#75) |
| Nimble Beaver | added card (#75) |
| Nimble Manta | added card (#75) |
| Nimble Sunfish | added card (#75) |
| Ninja Grandmaster Hanzo | added card (#75) |
| Ninjitsu Art Notebook | added card (#75) |
| Ninjitsu Art Notebook of Mystery | added card (#75) |
| Ninjitsu Art of Dancing Leaves | added card (#75) |
| Ninjitsu Art of Duplication | added card (#75) |
| Ninjitsu Art of Mirage-Transformation | added card (#75) |
| Ninjitsu Art of Shadow Sealing | added card (#75) |
| Ninjitsu Art of Super-Transformation | added card (#75) |
| Ninjitsu Art Tool - Iron Digger | added card (#75) |
| Noble Knight's Shield-Bearer | added card (#75) |
| Noble Knight's Spearholder | added card (#75) |
| Nordic Beast Gullinbursti | added card (#75) |
| Nordic Relic Hlidskjalf | added card (#75) |
| Nordic Relic Megingjord | added card (#75) |
| Nordic Relic Svalinn | added card (#75) |
| Nordic Smith Ivaldi | added card (#75) |
| Northern Crossfire | added card (#75) |
| Obliterate!!! | added card (#75) |
| Obliterate!!! Blaze | added card (#75) |
| Ocean Dragon Lord - Kairyu-Shin | added card (#75) |
| Odd-Eyes Meteorburst Dragon | added card (#75) |
| Oil | added card (#75) |
| Ojama Duo | added card (#75) |
| Ojama Pajama | added card (#75) |
| Ojama Pink | added card (#75) |
| Ojamassimilation | added card (#75) |
| Ojamatch | added card (#75) |
| On Your Mark, Get Set, DUEL! | added card (#75) |
| One Day of Peace | added card (#75) |
| One-Shot Wand | added card (#75) |
| One-Way Synchro | added card (#75) |
| Onomatokage | added card (#75) |
| Opening of the Spirit Gates | added card (#75) |
| Original Bamboo Sword | added card (#75) |
| Ostinato | added card (#75) |
| Out of the Blue | added card (#75) |
| Outstanding Dog Mary | added card (#75) |
| Over Fusion | added card (#75) |
| Overmind Archfiend | added card (#75) |
| Overtex Qoatlus | added card (#75) |
| Pain Painter | added card (#75) |
| Palladium Oracle Mahad | added card (#75) |
| Palladium Oracle Mana | added card (#75) |
| Pantheism of the Monarchs | added card (#75) |
| Parasite Paranoid | added card (#75) |
| Parl, Hermit of Dark World | added card (#75) |
| Parsec, the Interstellar Dragon | added card (#75) |
| Particle Fusion | added card (#75) |
| Patchwork Fluffal | added card (#75) |
| Penguin Ninja | added card (#75) |
| Pennant of Revolution | added card (#75) |
| Peropero Cerperus | added card (#75) |
| Phantasm Spiral Assault | added card (#75) |
| Phantasm Spiral Battle | added card (#75) |
| Phantasm Spiral Power | added card (#75) |
| Phantasmal Summoning Beast | added card (#75) |
| Phantom Bounzer | added card (#75) |
| Phantom Gryphon | added card (#75) |
| Phantom of Yubel | added card (#75) |
| Phoenix Beast Gairuda | added card (#75) |
| Photon Cerberus | added card (#75) |
| Photon Chargeman | added card (#75) |
| Photon Circle | added card (#75) |
| Photon Crusher | added card (#75) |
| Photon Delta Wing | added card (#75) |
| Photon Emperor | added card (#75) |
| Photon Leo | added card (#75) |
| Photon Lizard | added card (#75) |
| Photon Orbital | added card (#75) |
| Photon Pirate | added card (#75) |
| Photon Sabre Tiger | added card (#75) |
| Photon Vanisher | added card (#75) |
| Photon Wyvern | added card (#75) |
| Pile Armed Dragon | added card (#75) |
| Pilica, Descendant of Gusto | added card (#75) |
| Pinecono | added card (#75) |
| Planet Pathfinder | added card (#75) |
| Plasma Ball | added card (#75) |
| Plasma Warrior Eitom | added card (#75) |
| Poki Draco | added card (#75) |
| Possessed Destiny | added card (#75) |
| Possessed Destiny - Wynn | added card (#75) |
| Possessed Partnerships | added card (#75) |
| Pot of Desires | added card (#75) |
| Pot of Prosperity | added card (#75) |
| Power of the Guardians | added card (#75) |
| Power Tool Braver Dragon | added card (#75) |
| Power Vice Dragon | added card (#75) |
| Power-Up Adapter | added card (#75) |
| Powered Crawler | added card (#75) |
| Powered Inzektron | added card (#75) |
| Prayers of the Voiceless Voice | added card (#75) |
| Praying Mantis | added card (#75) |
| Pre-Preparation of Rites | added card (#75) |
| Predaplanet | added card (#75) |
| Predaplanning | added card (#75) |
| Predaplant Ambulomelides | added card (#75) |
| Predaplant Bal Teah | added card (#75) |
| Predaplant Banksiogre | added card (#75) |
| Predaplant Byblisp | added card (#75) |
| Predaplant Chlamydosundew | added card (#75) |
| Predaplant Daredevil | added card (#75) |
| Predaplant Dragostapelia | added card (#75) |
| Predaplant Flytrap | added card (#75) |
| Predaplant Heliamphorhynchus | added card (#75) |
| Predaplant Longinephila | added card (#75) |
| Predaplant Moray Nepenthes | added card (#75) |
| Predaplant Pterapenthes | added card (#75) |
| Predaplant Sarraceniant | added card (#75) |
| Predaplant Spinodionaea | added card (#75) |
| Predaplant Triphyoverutum | added card (#75) |
| Predaplast | added card (#75) |
| Predaponics | added card (#75) |
| Predapractice | added card (#75) |
| Predaprime Fusion | added card (#75) |
| Predaprimitive | added card (#75) |
| Predapruning | added card (#75) |
| Prediction Princess Arrowsylph | added card (#75) |
| Prediction Princess Astromorrigan | added card (#75) |
| Prediction Princess Bibliomuse | added card (#75) |
| Prediction Princess Crystaldine | added card (#75) |
| Prediction Ritual | added card (#75) |
| Prey of the Jirai Gumo | added card (#75) |
| Priestess with Eyes of Blue | added card (#75) |
| Prior of the Ice Barrier | added card (#75) |
| Prologue of the Destruction Swordsman | added card (#75) |
| Prominence Hand | added card (#75) |
| Protector with Eyes of Blue | added card (#75) |
| Psi-Blocker | added card (#75) |
| Psi-Reflector | added card (#75) |
| PSY-Framelord Omega | added card (#75) |
| Psychic Bounder | added card (#75) |
| Psychic Feel Zone | added card (#75) |
| Psychic Megacyber | added card (#75) |
| Psychic Nightmare | added card (#75) |
| Psychic Reactor | added card (#75) |
| Pulse Mines | added card (#75) |
| Punch-in-the-Box | added card (#75) |
| Punishment Dragon | added card (#75) |
| Puppet Pawn | added card (#75) |
| Puppet Queen | added card (#75) |
| Puppet Rook | added card (#75) |
| Puzzle Reborn | added card (#75) |
| Qebehsenuef, Protection of Horus | added card (#75) |
| Quaking Mirror Force | added card (#75) |
| R-Genex Turing | added card (#75) |
| R-Genex Undine | added card (#75) |
| Ra's Disciple | added card (#75) |
| Rabidragon | added card (#75) |
| Rage of Kairyu-Shin | added card (#75) |
| Rage with Eyes of Blue | added card (#75) |
| Rai Rider | added card (#75) |
| Raiden, Hand of the Lightsworn | added card (#75) |
| Rain of Frogs | added card (#75) |
| Rainbow Bridge | added card (#75) |
| Rainbow Bridge of Salvation | added card (#75) |
| Rainbow Bridge of the Heart | added card (#75) |
| Rainbow Overdragon | added card (#75) |
| Rainbow Refraction | added card (#75) |
| Raviel, Lord of Phantasms - Shimmering Scraper | added card (#75) |
| Re-Cover | added card (#75) |
| Reactor Slime | added card (#75) |
| Reaper Scythe - Dreadscythe | added card (#75) |
| Rebirth Judgment | added card (#75) |
| Rebirth of Nephthys | added card (#75) |
| Rebirth of Parshath | added card (#75) |
| Reboot | added card (#75) |
| Red Carpet | added card (#75) |
| Red Dragon Archfiend's Chain | added card (#75) |
| Red Dragon Ninja | added card (#75) |
| Red Hypernova Dragon | added card (#75) |
| Red Nova | added card (#75) |
| Red Nova Dragon - Burning Soul | added card (#75) |
| Red Nova Dragon/Assault Mode | added card (#75) |
| Red Reboot | added card (#75) |
| Red Rising Dragon | added card (#75) |
| Red Rose Dragon | added card (#75) |
| Red Zone | added card (#75) |
| Red-Eyes Alternative Black Dragon | added card (#75) |
| Red-Eyes Archfiend of Lightning | added card (#75) |
| Red-Eyes Baby Dragon | added card (#75) |
| Red-Eyes Black Flare Dragon | added card (#75) |
| Red-Eyes Black Fullmetal Dragon | added card (#75) |
| Red-Eyes Black Meteor Dragon | added card (#75) |
| Red-Eyes Dark Dragoon | added card (#75) |
| Red-Eyes Fang with Chain | added card (#75) |
| Red-Eyes Fusion | added card (#75) |
| Red-Eyes Insight | added card (#75) |
| Red-Eyes Metal Claws Dragon | added card (#75) |
| Red-Eyes Retro Dragon | added card (#75) |
| Red-Eyes Slash Dragon | added card (#75) |
| Red-Eyes Soul | added card (#75) |
| Red-Eyes Toon Dragon | added card (#75) |
| Red-Eyes Transmigration | added card (#75) |
| Red-Eyes Zombie Dragon Lord | added card (#75) |
| Red-Eyes Zombie Necro Dragon | added card (#75) |
| Regenesis Archfiend | added card (#75) |
| Regulus the Fairy Beast | added card (#75) |
| Regulus, the Prince of Endymion | added card (#75) |
| Reign-Beaux, Overking of Dark World | added card (#75) |
| Relinkuriboh | added card (#75) |
| Relinquished Fusion | added card (#75) |
| Reptilianne Coatl | added card (#75) |
| Reptilianne Lamia | added card (#75) |
| Reptilianne Melusine | added card (#75) |
| Reptilianne Nyami | added card (#75) |
| Reptilianne Ramifications | added card (#75) |
| Reptilianne Recoil | added card (#75) |
| Resonant Destruction | added card (#75) |
| Resonator Call | added card (#75) |
| Resonator Command | added card (#75) |
| Restoration of the Monarchs | added card (#75) |
| Return of the Dragon Lords | added card (#75) |
| Return of the Monarchs | added card (#75) |
| Return of the Red-Eyes | added card (#75) |
| Revealer of the Ice Barrier | added card (#75) |
| Reverse Glasses | added card (#75) |
| Reverse Reuse | added card (#75) |
| Revolution Cyber Dragon | added card (#75) |
| Revolution Synchron | added card (#75) |
| Riryoku Guardian | added card (#75) |
| Ritual of the Matador | added card (#75) |
| Roar of the Blue-Eyed Dragons | added card (#75) |
| Robot Buster Destruction Sword | added card (#75) |
| Rogue of Endymion | added card (#75) |
| Rokket Synchron | added card (#75) |
| Roulette Spider | added card (#75) |
| Roxrose Dragon | added card (#75) |
| Royal Archfiend | added card (#75) |
| Ruddy Rose Dragon | added card (#75) |
| Ruddy Rose Witch | added card (#75) |
| Ruffian Railcar | added card (#75) |
| Ruin, Angel of Oblivion | added card (#75) |
| Ruin, Supreme Queen of Oblivion | added card (#75) |
| Runaway Karakuri | added card (#75) |
| Rush Warrior | added card (#75) |
| Ryko, Twilightsworn Fighter | added card (#75) |
| Saber Combination | added card (#75) |
| Saber Reflection | added card (#75) |
| Saber Shark | added card (#75) |
| Saber Vault | added card (#75) |
| Sacred Arch-Airknight Parshath | added card (#75) |
| Sacred Beasts Combined Assault | added card (#75) |
| Sacred Beasts Released | added card (#75) |
| Sacred Beasts Thunderclap | added card (#75) |
| Safe Zone | added card (#75) |
| Sage with Eyes of Blue | added card (#75) |
| Salamandra Fusion | added card (#75) |
| Salamandra with Chain | added card (#75) |
| Salamandra, the Flying Flame Dragon | added card (#75) |
| Salvage Warrior | added card (#75) |
| Samsara D Lotus | added card (#75) |
| Samsara, Dragon of Rebirth | added card (#75) |
| Sargasso Lighthouse | added card (#75) |
| Satellite Synchron | added card (#75) |
| Satellite Warrior | added card (#75) |
| Sauravis, the Ancient and Ascended | added card (#75) |
| Scarlet Security | added card (#75) |
| Scarred Dragon Archfiend | added card (#75) |
| Scatter Fusion | added card (#75) |
| Schwarzschild Limit Dragon | added card (#75) |
| Scrap Archfiend | added card (#75) |
| Scrap Breaker | added card (#75) |
| Scrap Factory | added card (#75) |
| Scrap Fist | added card (#75) |
| Scrap Kong | added card (#75) |
| Scrap Mind Reader | added card (#75) |
| Scrap Raptor | added card (#75) |
| Scrap Synchron | added card (#75) |
| Scrap Warrior | added card (#75) |
| Scrap-Iron Statue | added card (#75) |
| Scrum Force | added card (#75) |
| Sea Stealth Attack | added card (#75) |
| Sea Stealth II | added card (#75) |
| Sealing Ceremony of Mokuton | added card (#75) |
| Secret Sect Druid Dru | added card (#75) |
| Secret Sect Druid Wid | added card (#75) |
| Secret Six Samurai - Doji | added card (#75) |
| Secret Six Samurai - Fuma | added card (#75) |
| Secret Six Samurai - Genba | added card (#75) |
| Secret Six Samurai - Hatsume | added card (#75) |
| Secret Six Samurai - Kizaru | added card (#75) |
| Secret Six Samurai - Rihan | added card (#75) |
| Secret Skills of the Six Samurai | added card (#75) |
| Secrets of Dark Magic | added card (#75) |
| Self-Mummification | added card (#75) |
| Sengenjin Wakes from a Millennium | added card (#75) |
| Senior Silver Ninja | added card (#75) |
| Sentence of Doom | added card (#75) |
| Serenade the Melodious Diva | added card (#75) |
| Serene Psychic Witch | added card (#75) |
| Shadow Ghoul of the Labyrinth | added card (#75) |
| Shadow Impulse | added card (#75) |
| Shadow Vampire | added card (#75) |
| Shield of the Millennium Dynasty | added card (#75) |
| Shien's Advisor | added card (#75) |
| Shien's Daredevil | added card (#75) |
| Shien's Dojo | added card (#75) |
| Shine Knight | added card (#75) |
| Shipping Archfiend | added card (#75) |
| Shock Surprise | added card (#75) |
| Shocktopus | added card (#75) |
| Shooting Majestic Star Dragon | added card (#75) |
| Shooting Star | added card (#75) |
| Shooting Star Dragon T.G. EX | added card (#75) |
| Shopina the Melodious Maestra | added card (#75) |
| Showdown of the Secret Sense Scroll Techniques | added card (#75) |
| Shuttleroid | added card (#75) |
| Silent Burning | added card (#75) |
| Silent Magician | added card (#75) |
| Silent Magician Zero | added card (#75) |
| Silent Paladin | added card (#75) |
| Silent Psychic Wizard | added card (#75) |
| Silent Sword Slash | added card (#75) |
| Silent Swordsman | added card (#75) |
| Silent Swordsman Zero | added card (#75) |
| Simorgh of Darkness | added card (#75) |
| Simorgh Onslaught | added card (#75) |
| Simorgh Repulsion | added card (#75) |
| Simorgh Sky Battle | added card (#75) |
| Simorgh, Bird of Beginning | added card (#75) |
| Simorgh, Bird of Bringing | added card (#75) |
| Simorgh, Bird of Calamity | added card (#75) |
| Simorgh, Bird of Perfection | added card (#75) |
| Simorgh, Bird of Protection | added card (#75) |
| Simorgh, Lord of the Storm | added card (#75) |
| Simul Archfiends | added card (#75) |
| Six Strike - Double Assault | added card (#75) |
| Six Strike - Sextuple Barrage | added card (#75) |
| Six Strike - Thunder Blast | added card (#75) |
| Six Style - Dual Wield | added card (#75) |
| Skilled Blue Magician | added card (#75) |
| Skilled Brown Magician | added card (#75) |
| Skilled Red Magician | added card (#75) |
| Skull Archfiend of Chaos | added card (#75) |
| Skull Guardian, Protector of the Voiceless Voice | added card (#75) |
| Skull Meister | added card (#75) |
| Sky Galloping Gaia the Dragon Champion | added card (#75) |
| Skydive Scorcher | added card (#75) |
| Smile World | added card (#75) |
| Sniffer Dragon | added card (#75) |
| Snoww, Unlight of Dark World | added card (#75) |
| Snyffus | added card (#75) |
| Solar Wind Jammer | added card (#75) |
| Soldier Gaia the Fierce Knight | added card (#75) |
| Solemn Strike | added card (#75) |
| Solo the Melodious Songstress | added card (#75) |
| Sonata the Melodious Diva | added card (#75) |
| Sonic Warrior | added card (#75) |
| Soul Crossing | added card (#75) |
| Soul Energy MAX!!! | added card (#75) |
| Soul Resonator | added card (#75) |
| Soul Scissors | added card (#75) |
| Soul Servant | added card (#75) |
| Soul Strike | added card (#75) |
| Souleating Oviraptor | added card (#75) |
| Soulicer Crystal | added card (#75) |
| Soundproofed | added card (#75) |
| Speaker for the Ice Barriers | added card (#75) |
| Spearfish Soldier | added card (#75) |
| Special Schedule | added card (#75) |
| Speed Bird | added card (#75) |
| Speed Recovery | added card (#75) |
| Speedburst Dragon | added card (#75) |
| Speedlift | added card (#75) |
| Speedroid Block-n-Roll | added card (#75) |
| Speedroid CarTurbo | added card (#75) |
| Speedroid Clear Wing Wonder | added card (#75) |
| Speedroid Darumaknocker | added card (#75) |
| Speedroid Double Yoyo | added card (#75) |
| Speedroid Dupligate | added card (#75) |
| Speedroid Fuki-Modoshi Piper | added card (#75) |
| Speedroid Gum Prize | added card (#75) |
| Speedroid Ohajikid | added card (#75) |
| Speedroid Ultra Hound | added card (#75) |
| Speedroid Wheel | added card (#75) |
| Spell Power Mastery | added card (#75) |
| Spell Recycler | added card (#75) |
| Spellstone Sorcerer Karood | added card (#75) |
| Sphere Kuriboh | added card (#75) |
| Spiral Discharge | added card (#75) |
| Spiral Fusion | added card (#75) |
| Spiral Reborn | added card (#75) |
| Spirit Charmers | added card (#75) |
| Spirit of the Fall Wind | added card (#75) |
| Spirit of Yubel | added card (#75) |
| Spiritual Art Familiars | added card (#75) |
| Spiritual Light Art - Hijiri | added card (#75) |
| Spiritual Power Recovery Potion | added card (#75) |
| Spore the Fairy Seed | added card (#75) |
| Sprite's Blessing | added card (#75) |
| Stairway to a Fabled Realm | added card (#75) |
| Stand-Off | added card (#75) |
| Star Eater | added card (#75) |
| Star Light, Star Bright | added card (#75) |
| Stardust Dragon - Victim Sanctuary | added card (#75) |
| Stardust Illumination | added card (#75) |
| Stardust Synchron | added card (#75) |
| Stardust Trail | added card (#75) |
| Stardust Warrior | added card (#75) |
| Stardust Wish | added card (#75) |
| Stardust Wurm | added card (#75) |
| Starduston | added card (#75) |
| Starfish | added card (#75) |
| Starjunk Synchron | added card (#75) |
| Starlight Junktion | added card (#75) |
| Starving Venom Fusion Dragon of the Four Heavenly Dragons | added card (#75) |
| Starving Venom Predapower Fusion Dragon | added card (#75) |
| Stegocyber | added card (#75) |
| Stinging Swordsman | added card (#75) |
| Storming Mirror Force | added card (#75) |
| Strength in Unity | added card (#75) |
| Strike of the Monarchs | added card (#75) |
| Summon Storm | added card (#75) |
| Summoner of the Sacred Beasts | added card (#75) |
| Sun God Unification | added card (#75) |
| Supay, Duskwalker | added card (#75) |
| Super B.E.S. Metal Slave | added card (#75) |
| Super Crashbug | added card (#75) |
| Super Defense Robot Lio | added card (#75) |
| Super Defense Robot Monki | added card (#75) |
| Super Rush Recklessly | added card (#75) |
| Super Soldier Rebirth | added card (#75) |
| Super Soldier Ritual | added card (#75) |
| Super Soldier Shield | added card (#75) |
| Super Soldier Soul | added card (#75) |
| Super Soldier Synthesis | added card (#75) |
| Super Strident Blaze | added card (#75) |
| Super Vehicroid - Mobile Base | added card (#75) |
| Superheavy Samurai Battleball | added card (#75) |
| Superheavy Samurai Beast Kyubi | added card (#75) |
| Superheavy Samurai Big Benkei | added card (#75) |
| Superheavy Samurai Big Waraji | added card (#75) |
| Superheavy Samurai Blowtorch | added card (#75) |
| Superheavy Samurai Blue Brawler | added card (#75) |
| Superheavy Samurai Brave Masurawo | added card (#75) |
| Superheavy Samurai Drum | added card (#75) |
| Superheavy Samurai Flutist | added card (#75) |
| Superheavy Samurai Gigagloves | added card (#75) |
| Superheavy Samurai Kabuto | added card (#75) |
| Superheavy Samurai Motorbike | added card (#75) |
| Superheavy Samurai Ogre Shutendoji | added card (#75) |
| Superheavy Samurai Prepped Defense | added card (#75) |
| Superheavy Samurai Scales | added card (#75) |
| Superheavy Samurai Security | added card (#75) |
| Superheavy Samurai Soulbang Cannon | added card (#75) |
| Superheavy Samurai Soulbeads | added card (#75) |
| Superheavy Samurai Soulbreaker Armor | added card (#75) |
| Superheavy Samurai Soulbuster Gauntlet | added card (#75) |
| Superheavy Samurai Soulclaw | added card (#75) |
| Superheavy Samurai Soulfire Suit | added card (#75) |
| Superheavy Samurai Soulgaia Booster | added card (#75) |
| Superheavy Samurai Soulhorns | added card (#75) |
| Superheavy Samurai Soulpeacemaker | added card (#75) |
| Superheavy Samurai Soulpiercer | added card (#75) |
| Superheavy Samurai Soulshield Wall | added card (#75) |
| Superheavy Samurai Stealth Ninja | added card (#75) |
| Superheavy Samurai Stealthy | added card (#75) |
| Superheavy Samurai Swordmaster Musashi | added card (#75) |
| Superheavy Samurai Swordsman | added card (#75) |
| Superheavy Samurai Thief | added card (#75) |
| Superheavy Samurai Transporter | added card (#75) |
| Superheavy Samurai Wagon | added card (#75) |
| Swallowtail Butterspy | added card (#75) |
| Swords at Dawn | added card (#75) |
| Synchro Chase | added card (#75) |
| Synchro Dilemma | added card (#75) |
| Synchro Emergency | added card (#75) |
| Synchro Fellowship | added card (#75) |
| Synchron Carrier | added card (#75) |
| T.G. All Clear | added card (#75) |
| T.G. Booster Raptor | added card (#75) |
| T.G. Close | added card (#75) |
| T.G. Drill Fish | added card (#75) |
| T.G. Gear Zombie | added card (#75) |
| T.G. Glaive Blaster | added card (#75) |
| T.G. Halberd Cannon/Assault Mode | added card (#75) |
| T.G. Hyper Librarian | added card (#75) |
| T.G. Limiter Removal | added card (#75) |
| T.G. Metal Skeleton | added card (#75) |
| T.G. Mighty Striker | added card (#75) |
| T.G. Over Dragonar | added card (#75) |
| T.G. Power Gladiator | added card (#75) |
| T.G. Rocket Salamander | added card (#75) |
| T.G. Screw Serpent | added card (#75) |
| T.G. Star Guardian | added card (#75) |
| T.G. Striker | added card (#75) |
| T.G. Tank Grub | added card (#75) |
| T.G. Wonder Magician | added card (#75) |
| Tactical Trainer of the Six Samurai | added card (#75) |
| Tailwind of Gusto | added card (#75) |
| Talons of Shurilane | added card (#75) |
| Tamtam the Melodious Diva | added card (#75) |
| Tatakawa Knight | added card (#75) |
| Tatsunoko | added card (#75) |
| Tellusion the Magna Warrior | added card (#75) |
| Tenacity of the Monarchs | added card (#75) |
| Tenchi Kaimei | added card (#75) |
| Tenshin | added card (#75) |
| Terror of Trishula | added card (#75) |
| Tessera the Primal Squire | added card (#75) |
| Test Bear | added card (#75) |
| TG-SX1 | added card (#75) |
| TG1-EM1 | added card (#75) |
| TGX1-HL | added card (#75) |
| TGX3-DX2 | added card (#75) |
| TGX300 | added card (#75) |
| The Agent of Destruction - Venus | added card (#75) |
| The Agent of Entropy - Uranus | added card (#75) |
| The Agent of Life - Neptune | added card (#75) |
| The Black Stone of Legend | added card (#75) |
| The Breaking Ruin God | added card (#75) |
| The Chaotic Phantasmal Sacred Beasts | added card (#75) |
| The Chorus in the Sky | added card (#75) |
| The Crimson King | added card (#75) |
| The Dark Magicians | added card (#75) |
| The Despair Uranus | added card (#75) |
| The Executor of the Underworld - Pluto | added card (#75) |
| The Fabled Abanc | added card (#75) |
| The Fabled Behilmoth | added card (#75) |
| The First Darklord | added card (#75) |
| The First Monarch | added card (#75) |
| The Gaze of Timaeus | added card (#75) |
| The Humble Sentry | added card (#75) |
| The King of D. | added card (#75) |
| The Legendary Exodia Incarnate | added card (#75) |
| The Legendary Fisherman II | added card (#75) |
| The Man with the Mark | added card (#75) |
| The Mask of Remnants | added card (#75) |
| The Monarchs Awaken | added card (#75) |
| The Monarchs Erupt | added card (#75) |
| The Monarchs Masterplan | added card (#75) |
| The Monarchs Revolt | added card (#75) |
| The Monarchs Stormforth | added card (#75) |
| The Nordic Lights | added card (#75) |
| The Prime Monarch | added card (#75) |
| The Resolute Meklord Army | added card (#75) |
| The Revived Sky God | added card (#75) |
| The Sacred Waters in the Sky | added card (#75) |
| The Sanctified Darklord | added card (#75) |
| The Sanctum of Parshath | added card (#75) |
| The Seal of Orichalcos | added card (#75): no anime version upstream |
| The True Name | added card (#75) |
| The True Sun God | added card (#75) |
| The Ultimate Creature of Destruction | added card (#75) |
| The Unstoppable Exodia Incarnate | added card (#75) |
| The White Stone of Ancients | added card (#75) |
| The Winged Dragon of Ra - Immortal Phoenix | added card (#75) |
| The Winged Dragon of Ra - Sphere Mode | added card (#75) |
| Thestalos the Shadowfire Monarch | added card (#75) |
| This Creepy Little Punk | added card (#75) |
| Three Strikes Barrier | added card (#75) |
| Throne of the Archfiends | added card (#75) |
| Thunder Dragon Colossus | added card (#75) |
| Thunder Dragon Discharge | added card (#75) |
| Thunder Dragon Fusion | added card (#75) |
| Thunder Dragon Titan | added card (#75) |
| Thunder Dragondark | added card (#75) |
| Thunder Dragonduo | added card (#75) |
| Thunder Dragonhawk | added card (#75) |
| Thunder Dragonlord | added card (#75) |
| Thunder Dragonmatrix | added card (#75) |
| Thunder Dragonroar | added card (#75) |
| Thunder Dragons' Hundred Thunders | added card (#75) |
| Thunderforce Attack | added card (#75) |
| Thunderspeed Summon | added card (#75) |
| Timaeus the United Dragon | added card (#75) |
| Timaeus the United Magical Dragon | added card (#75) |
| Time Engine | added card (#75) |
| Time Stream | added card (#75) |
| Time to Stand Up | added card (#75) |
| Time Wizard of Tomorrow | added card (#75) |
| Tin Goldfish | added card (#75) |
| Tobari the Sky Ninja | added card (#75) |
| Toon Ancient Gear Golem | added card (#75) |
| Toon Barrel Dragon | added card (#75) |
| Toon Black Luster Soldier | added card (#75) |
| Toon Bookmark | added card (#75) |
| Toon Buster Blader | added card (#75) |
| Toon Cyber Dragon | added card (#75) |
| Toon Dark Magician | added card (#75) |
| Toon Harpie Lady | added card (#75) |
| Toon Kingdom | added card (#75) |
| Toon Page-Flip | added card (#75) |
| Toon Terror | added card (#75) |
| Toon World the Perfect World | added card (#75) |
| Torrential Reborn | added card (#75) |
| Tour Guide From the Underworld | added card (#75) |
| Toy Box | added card (#75) |
| Toy Soldier | added card (#75); its anime row 511600241 is not mapped: upstream makes it an alias of another card (511000005) |
| Toy Tank | added card (#75) |
| Tradetoad | added card (#75) |
| Trance Archfiend | added card (#75) |
| Transmodify | added card (#75) |
| Trap Trick | added card (#75) |
| Treasures of the Kings | added card (#75) |
| Triangle O | added card (#75) |
| Tripod Fish | added card (#75) |
| Trishula, Zero Dragon of the Ice Barrier | added card (#75) |
| True Exodia | added card (#75) |
| True Light | added card (#75) |
| Turning of the World | added card (#75) |
| Twilight Cloth | added card (#75) |
| Twilight Eraser | added card (#75) |
| Twilight Ninja Nichirin, the Chunin | added card (#75) |
| Twilight Ninja Shingetsu | added card (#75) |
| Twilight Rose Black Knight | added card (#75) |
| Twilight Twin Dragons | added card (#75) |
| Twin Photon Lizard | added card (#75) |
| Twin Twisters | added card (#75) |
| Two-for-One Repair Job | added card (#75) |
| Tyrant's Tantrum | added card (#75) |
| Ultimate Crystal Magic | added card (#75) |
| Ultimate Crystal Rainbow Dragon Overdrive | added card (#75) |
| Ultimate Divine-Beast | added card (#75) |
| Ultimate Earthbound Immortal | added card (#75) |
| Ultimate Flame Swordsman | added card (#75) |
| Ultimate Fusion | added card (#75) |
| Unacceptable Result | added card (#75) |
| Underworld Ritual of Prediction | added card (#75) |
| Uni-Zombie | added card (#75) |
| Unification of the Cubic Lords | added card (#75) |
| Unpossessed | added card (#75) |
| Upstart Golden Ninja | added card (#75) |
| Utopic Onomatopoeia | added card (#75) |
| Valkyrian Knight | added card (#75) |
| Vampire Awakening | added card (#75) |
| Vampire Domination | added card (#75) |
| Vampire Dragon | added card (#75) |
| Vampire Duke | added card (#75) |
| Vampire Familiar | added card (#75) |
| Vampire Fraulein | added card (#75) |
| Vampire Ghost | added card (#75) |
| Vampire Grace | added card (#75) |
| Vampire Grimson | added card (#75) |
| Vampire Hunter | added card (#75) |
| Vampire Red Baron | added card (#75) |
| Vampire Retainer | added card (#75) |
| Vampire Scarlet Scourge | added card (#75) |
| Vampire Sorcerer | added card (#75) |
| Vampire Takeover | added card (#75) |
| Vampire Vamp | added card (#75) |
| Vampire Voivode | added card (#75) |
| Vampire's Desire | added card (#75) |
| Vampire's Domain | added card (#75) |
| Vanadis of the Nordic Ascendant | added card (#75) |
| Vengeful Witch | added card (#75) |
| Verdict of Anubis | added card (#75) |
| Verre, the Maid of Endymion | added card (#75) |
| Vision Release | added card (#75) |
| Vision Resonator | added card (#75) |
| Vision with Eyes of Blue | added card (#75) |
| Volcanic Blaze Accelerator | added card (#75) |
| Volcanic Emission | added card (#75) |
| Volcanic Emperor | added card (#75) |
| Volcanic Inferno | added card (#75) |
| Volcanic Rimfire | added card (#75) |
| Volcanic Trooper | added card (#75) |
| Vortex the Whirlwind | added card (#75) |
| Votis | added card (#75) |
| Vouiburial, the Dragon Undertaker | added card (#75) |
| Vulcan the Divine | added card (#75) |
| Vylon Filament | added card (#75) |
| Vylon Pentachloro | added card (#75) |
| Vylon Polytope | added card (#75) |
| Vylon Segment | added card (#75) |
| Vylon Stigma | added card (#75) |
| Vylon Tesseract | added card (#75) |
| W Nebula Meteorite | added card (#75) |
| Wake Up Your Elemental HERO | added card (#75) |
| Walls of the Imperial Tomb | added card (#75) |
| Water Dragon Cluster | added card (#75) |
| Wattaildragon | added card (#75) |
| Wattcancel | added card (#75) |
| Wattcobra | added card (#75) |
| Wattkinetic Puppeteer | added card (#75) |
| Wattkingdom | added card (#75) |
| Wattkyuki | added card (#75) |
| Wattrain | added card (#75) |
| Wattsychic Fighter | added card (#75) |
| Wattsychic Fighting Porter | added card (#75) |
| Wattuna | added card (#75) |
| Wave-Motion Inferno | added card (#75) |
| Weathering Soldier | added card (#75) |
| Weiss, Lightsworn Archfiend | added card (#75) |
| Wheel Synchron | added card (#75) |
| Where Arf Thou? | added card (#75) |
| Whirlwind of Gusto | added card (#75) |
| White Dragon Ninja | added card (#75) |
| White Dragon Wyverburster | added card (#75) |
| White Rose Dragon | added card (#75) |
| Wight Reanimator | added card (#75) |
| Wightbaking | added card (#75) |
| Wightlord | added card (#75) |
| Wightprince | added card (#75) |
| Wightprincess | added card (#75) |
| Winds Over the Ice Barrier | added card (#75) |
| Windwitch - Blizzard Bell | added card (#75) |
| Windwitch - Diamond Bell | added card (#75) |
| Windwitch - Freeze Bell | added card (#75) |
| Windwitch - Glass Bell | added card (#75) |
| Windwitch Chimes | added card (#75) |
| Winged Kuriboh LV6 | added card (#75) |
| Winged Kuriboh Sabatiel LV10 | added card (#75) |
| Wiretap | added card (#75) |
| Wishes for Eyes of Blue | added card (#75) |
| Wizard Buster Destruction Sword | added card (#75) |
| Wonder Wand | added card (#75) |
| World of Spirits | added card (#75) |
| Wynn the Wind Channeler | added card (#75) |
| X-Saber Bruno | added card (#75) |
| X-Saber Gottoms | added card (#75) |
| X-Saber Pellina | added card (#75) |
| XX-Saber Boggart Knight | added card (#75) |
| XX-Saber Darksoul | added card (#75) |
| XYZ Combine | added card (#75) |
| XYZ Hyper Cannon | added card (#75) |
| Yaguramaru the Armor Ninja | added card (#75) |
| Yellow Dragon Ninja | added card (#75) |
| Yellow Ninja | added card (#75) |
| Yorishiro of the Aqua | added card (#75) |
| Yosen Training Grounds | added card (#75) |
| Yosenju Kama 1 | added card (#75) |
| Yosenju Kama 2 | added card (#75) |
| Yosenju Kama 3 | added card (#75) |
| Yosenju Kodam | added card (#75) |
| Yosenju Oyam | added card (#75) |
| Yubel - The Loving Defender Forever | added card (#75) |
| Zerozerock | added card (#75) |
| Zoa the Fiendish Beast | added card (#75) |
| Zoma the Earthbound Spirit | added card (#75) |
| Zombina | added card (#75) |
| Zombino | added card (#75) |
| Zubaba Knight | added card (#75) |
| Zubababancho Gagagacoat | added card (#75) |
| Zuijin of the Ice Barrier | added card (#75) |
