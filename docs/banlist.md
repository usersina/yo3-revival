# Revival Season: the banlist

The server's default banlist since the release after v0.1.60: one list for every card of the game, the Duel Monsters, GX and 5D's cards it shipped with and the ones this project added, judged on what each card does here (the Synchro, Fusion and Ritual era, without Xyz, Pendulum or Link). It forbids only three cards, the ones that break the duel or the match itself; the other strong cards are Limited. A card with an anime version is judged by the stronger of the two, as one entry: with anime cards on, the anime one plays. `tools/engine/banlist-review.py` shortlists the anime cards worth a look. A host can still pick another (`login-regulation`, [guide](guide.md#live-settings)) and a player their own (Edit Deck → Change Regulations). Its table is `engine/added/banlist.tsv`.

## Forbidden (0)

Only the three cards that break the duel or the match itself: an endless loop, a two-card kill and a win of the whole Match.

| Card | Why |
| --- | --- |
| Butterfly Dagger - Elma | An infinite loop with the cards that equip and return it (Gearfried the Iron Knight): the duel never ends. |
| Magical Scientist | A two-card OTK with Catapult Turtle, from cards every deck can play: 1000 LP per Fusion Monster, thrown for half its ATK, over and over. |
| Victory Dragon | Its direct attack wins the whole Match, skipping the duels left: a win no other card can answer in a best of three. |
| Darkness/Monster A | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Darkness/Monster B | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Darkness/Spell A | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Darkness/Trap B | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Darkness/Trap A | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Darkness/Trap C | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Darkness/Trap D | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Darkness/Trap E | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Pegasus/Monster A | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Pegasus/Monster B | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Pegasus/Monster C | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Pegasus/Spell A | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Pegasus/Spell C | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Pegasus/Monster D | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Pegasus/Spell B | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Pegasus/Trap A | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Don Thousand/Spell B | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Don Thousand/Monster A | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Don Thousand/Spell A | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Don Thousand/Spell C | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Don Thousand/Trap A | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Don Thousand/Trap B | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Z-ONE/Trap A | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Z-ONE/Monster A | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Z-ONE/Monster B | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Z-ONE/Monster D | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Z-ONE/Trap B | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Z-ONE/Monster C | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Z-ONE/Trap C | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Z-ONE/Monster E | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Don Thousand/Monster B | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |
| Don Thousand/Monster C | EDOPro's Boss Duel card, made for one boss against several players: far stronger than any card of a two-player duel. Kept for free duels only. |

## Exactly one: the anime's one-of-a-kind cards

In the story each of these exists once: the gods, the Signer Dragons and the Crimson Dragon's forms, the villains' bosses. One copy, printed and anime version alike: an anime version is the same card of the game.

| Card | Why |
| --- | --- |
| Obelisk the Tormentor | The Egyptian Gods. |
| Slifer the Sky Dragon | The Egyptian Gods. |
| The Winged Dragon of Ra | The Egyptian Gods. |
| The Winged Dragon of Ra - Sphere Mode | The Egyptian Gods. |
| The Winged Dragon of Ra - Immortal Phoenix | The Egyptian Gods. |
| The Wicked Avatar | The Wicked Gods. |
| The Wicked Dreadroot | The Wicked Gods. |
| The Wicked Eraser | The Wicked Gods. |
| Holactie the Creator of Light | The Gods' creator. |
| Uria, Lord of Searing Flames | The Sacred Beasts and their fusion (proposed: say if they should stay free). |
| Hamon, Lord of Striking Thunder | The Sacred Beasts and their fusion (proposed: say if they should stay free). |
| Raviel, Lord of Phantasms | The Sacred Beasts and their fusion (proposed: say if they should stay free). |
| Armityle the Chaos Phantasm | The Sacred Beasts and their fusion (proposed: say if they should stay free). |
| Inferno of the Sacred Beasts - Uria, Lord of Searing Flames | Their later forms (proposed). |
| Calamity of the Sacred Beasts - Hamon, Lord of Striking Thunder | Their later forms (proposed). |
| Infinity of the Sacred Beasts - Raviel, Lord of Phantasms | Their later forms (proposed). |
| Raviel, Lord of Phantasms - Shimmering Scraper | Their later forms (proposed). |
| Armityle the Chaos Phantasm - Phantom of Fury | Their later forms (proposed). |
| The Eye of Timaeus | The Legendary Dragons (proposed). |
| The Fang of Critias | The Legendary Dragons (proposed). |
| The Claw of Hermos | The Legendary Dragons (proposed). |
| The Seal of Orichalcos | Dartz's cards (proposed). |
| Divine Serpent Geh | Dartz's cards (proposed). |
| Earthbound Immortal Aslla piscu | One Immortal per Dark Signer (proposed). |
| Earthbound Immortal Ccapac Apu | One Immortal per Dark Signer (proposed). |
| Earthbound Immortal Cusillu | One Immortal per Dark Signer (proposed). |
| Earthbound Immortal Chacu Challhua | One Immortal per Dark Signer (proposed). |
| Earthbound Immortal Ccarayhua | One Immortal per Dark Signer (proposed). |
| Earthbound Immortal Uru | One Immortal per Dark Signer (proposed). |
| Earthbound Immortal Wiraqocha Rasca | One Immortal per Dark Signer (proposed). |
| Earthbound Immortal Red Nova | One Immortal per Dark Signer (proposed). |
| Stardust Dragon | One of the five Signer Dragons: Yusei's. |
| Red Dragon Archfiend | One of the five Signer Dragons: Jack's. |
| Black Rose Dragon | One of the five Signer Dragons: Akiza's. |
| Ancient Fairy Dragon | One of the five Signer Dragons: Luna's. |
| Black-Winged Dragon | One of the five Signer Dragons: Crow's. |
| Life Stream Dragon | Leo's Signer Dragon. |
| Majestic Star Dragon | A form of the Crimson Dragon: Yusei's. |
| Majestic Red Dragon | A form of the Crimson Dragon: Jack's. |
| Shooting Quasar Dragon | Yusei's last Synchro, the Crimson Dragon's power. |
| Shooting Star Dragon | Yusei's Accel Synchro: there is one. |
| Red Nova Dragon | Jack's Accel Synchro: there is one. |
| Odin, Father of the Aesir | One of the Nordic gods. |
| Thor, Lord of the Aesir | One of the Nordic gods. |
| Loki, Lord of the Aesir | One of the Nordic gods. |
| Sun Dragon Inti | One of the Dark Signers' dragons. |
| Moon Dragon Quilla | One of the Dark Signers' dragons. |
| Meklord Emperor Wisel | One of Yliaster's three Meklord Emperors. |
| Meklord Emperor Skiel | One of Yliaster's three Meklord Emperors. |
| Meklord Emperor Granel | One of Yliaster's three Meklord Emperors. |
| Malefic Truth Dragon | Paradox's dragon: there is one. |
| Rainbow Dragon | Jesse's: there is one. |
| Rainbow Dark Dragon | Jesse's dark form's: there is one. |
| Yubel | Jaden's other half: there is one, in each of its forms. |
| Yubel - Terror Incarnate | Yubel's second form. |
| Yubel - The Ultimate Nightmare | Yubel's last form. |
| Exodia Necross | Exodia brought back: there is one. |
| Clear Wing Synchro Dragon | Yugo's dragon in ARC-V: one, like the Signer Dragons. |

## Limited (1)

The strongest cards: free card advantage, board wipes, the searches and engines every deck of their kind would run three of, locks that can be answered.

| Card | Why |
| --- | --- |
| Pot of Greed | Free card advantage; one copy is a fair luxury. |
| Graceful Charity | Free card advantage; one copy is a fair luxury. |
| Last Turn | A one-card gamble on a single monster fight: legitimate at one copy. |
| Cyber-Stein | A Fusion Monster for 5000 LP: a real cost, and one copy can't repeat it. |
| Sixth Sense | A gamble that can draw several cards; one copy keeps it a gamble. |
| Yata-Garasu | Locks the opponent's draws only with an empty board on their side: one copy is a finisher, not a deck. |
| Painful Choice | Dig or reset the hand far beyond a normal card. |
| Card Destruction | Dig or reset the hand far beyond a normal card. |
| Magical Explosion | Dig or reset the hand far beyond a normal card. |
| Confiscation | Hand disruption: one is fine, three decides duels before they start. |
| Delinquent Duo | Hand disruption: one is fine, three decides duels before they start. |
| The Forceful Sentry | Hand disruption: one is fine, three decides duels before they start. |
| Exchange of the Spirit | Resets that undo a duel: one copy keeps them as a gamble, not a plan. |
| Morphing Jar | Resets that undo a duel: one copy keeps them as a gamble, not a plan. |
| Fiber Jar | Resets that undo a duel: one copy keeps them as a gamble, not a plan. |
| Self-Destruct Button | Resets that undo a duel: one copy keeps them as a gamble, not a plan. |
| Dimension Fusion | Summon everything banished back at once: one-turn kills at more than one. |
| Return from the Different Dimension | Summon everything banished back at once: one-turn kills at more than one. |
| Monster Reborn | Take or revive the best monster on the field. |
| Premature Burial | Take or revive the best monster on the field. |
| Change of Heart | Take or revive the best monster on the field. |
| Snatch Steal | Take or revive the best monster on the field. |
| Brain Control | Take or revive the best monster on the field. |
| Mind Control | Take or revive the best monster on the field. |
| Last Will | Take or revive the best monster on the field. |
| Raigeki | One-sided or full wipes. |
| Dark Hole | One-sided or full wipes. |
| Heavy Storm | One-sided or full wipes. |
| Harpie's Feather Duster | One-sided or full wipes. |
| Giant Trunade | One-sided or full wipes. |
| Cold Wave | Shut a whole card type off for a turn or more: answerable, so one copy. |
| Imperial Order | Shut a whole card type off for a turn or more: answerable, so one copy. |
| Time Seal | Shut a whole card type off for a turn or more: answerable, so one copy. |
| Mirage of Nightmare | Draw engines. |
| Reasoning | Draw engines. |
| Chaos Emperor Dragon - Envoy of the End | Bosses that end a duel when they land, easy to reach in the era. |
| Black Luster Soldier - Envoy of the Beginning | Bosses that end a duel when they land, easy to reach in the era. |
| Dark Magician of Chaos | Bosses that end a duel when they land, easy to reach in the era. |
| Evil HERO Dark Gaia | Bosses that end a duel when they land, easy to reach in the era. |
| Thousand-Eyes Restrict | Bosses that end a duel when they land, easy to reach in the era. |
| Dark Armed Dragon | Repeated wipes from the Graveyard. |
| Judgment Dragon | Repeated wipes from the Graveyard. |
| Dark Strike Fighter | Synchros that kill or strip a hand in one go. |
| Trishula, Dragon of the Ice Barrier | Synchros that kill or strip a hand in one go. |
| Brionac, Dragon of the Ice Barrier | Synchros that kill or strip a hand in one go. |
| Crush Card Virus | Each warps the format at three (Makyura: Traps from the hand). |
| Tribe-Infecting Virus | Each warps the format at three (Makyura: Traps from the hand). |
| Ring of Destruction | Each warps the format at three (Makyura: Traps from the hand). |
| Makyura the Destructor | Each warps the format at three (Makyura: Traps from the hand). |
| Advanced Ritual Art | Each warps the format at three (Makyura: Traps from the hand). |
| Witch of the Black Forest | Searches, loops and plus-ones that every deck of their kind would run three of. |
| Sangan | Searches, loops and plus-ones that every deck of their kind would run three of. |
| Rescue Cat | Searches, loops and plus-ones that every deck of their kind would run three of. |
| Cyber Jar | Searches, loops and plus-ones that every deck of their kind would run three of. |
| Substitoad | Searches, loops and plus-ones that every deck of their kind would run three of. |
| Armed Samurai - Ben Kei | Searches, loops and plus-ones that every deck of their kind would run three of. |
| Sinister Serpent | Searches, loops and plus-ones that every deck of their kind would run three of. |
| Tsukuyomi | Searches, loops and plus-ones that every deck of their kind would run three of. |
| Shooting Star Bow - Ceal | Searches, loops and plus-ones that every deck of their kind would run three of. |
| Metamorphosis | Searches, loops and plus-ones that every deck of their kind would run three of. |
| Destiny HERO - Disk Commander | Searches, loops and plus-ones that every deck of their kind would run three of. |
| Temple of the Kings | Searches, loops and plus-ones that every deck of their kind would run three of. |
| Exodia the Forbidden One | One each, as always. |
| Left Arm of the Forbidden One | One each, as always. |
| Left Leg of the Forbidden One | One each, as always. |
| Right Arm of the Forbidden One | One each, as always. |
| Right Leg of the Forbidden One | One each, as always. |
| Foolish Burial | Searches that every deck of their kind runs. |
| One for One | Searches that every deck of their kind runs. |
| Charge of the Light Brigade | Searches that every deck of their kind runs. |
| Emergency Teleport | Searches that every deck of their kind runs. |
| Future Fusion | Searches that every deck of their kind runs. |
| Overload Fusion | Searches that every deck of their kind runs. |
| Elemental HERO Absolute Zero | Engines of the era's strongest decks. |
| Plaguespreader Zombie | Engines of the era's strongest decks. |
| Infernity Launcher | Engines of the era's strongest decks. |
| Dandylion | Engines of the era's strongest decks. |
| Blackwing - Gale the Whirlwind | Engines of the era's strongest decks. |
| Royal Oppression | Locks or swings that decide a duel when drawn. |
| Trap Dustshoot | Locks or swings that decide a duel when drawn. |
| Solemn Judgment | Locks or swings that decide a duel when drawn. |
| Limiter Removal | Locks or swings that decide a duel when drawn. |
| Wall of Revealing Light | Locks or swings that decide a duel when drawn. |
| Ultimate Offering | Locks or swings that decide a duel when drawn. |
| Skill Drain | Locks or swings that decide a duel when drawn. |
| Level Eater | Free Synchro material every turn: loops with the new Synchrons (Jet Synchron, Junk Speeder). |
| Fishborg Blaster | Free Synchro material every turn: loops with the new Synchrons (Jet Synchron, Junk Speeder). |
| Gateway of the Six | Their decks' engines, much stronger with the added support (Shi En, Toon World the Perfect World, the added Fusions). |
| Toon Table of Contents | Their decks' engines, much stronger with the added support (Shi En, Toon World the Perfect World, the added Fusions). |
| Instant Fusion | Their decks' engines, much stronger with the added support (Shi En, Toon World the Perfect World, the added Fusions). |
| Vanity's Emptiness | Floodgates: one copy as a tech card, never a lock built from three. |
| Barrier Statue of the Drought | Floodgates: one copy as a tech card, never a lock built from three. |
| Barrier Statue of the Inferno | Floodgates: one copy as a tech card, never a lock built from three. |
| Barrier Statue of the Stormwinds | Floodgates: one copy as a tech card, never a lock built from three. |
| Barrier Statue of the Torrent | Floodgates: one copy as a tech card, never a lock built from three. |
| Spell Canceller | Floodgates: one copy as a tech card, never a lock built from three. |
| Summon Limit | Floodgates: one copy as a tech card, never a lock built from three. |
| Kaiser Colosseum | Floodgates: one copy as a tech card, never a lock built from three. |
| Gozen Match | Floodgates: one copy as a tech card, never a lock built from three. |
| Rivalry of Warlords | Floodgates: one copy as a tech card, never a lock built from three. |
| Anti-Spell Fragrance | Floodgates: one copy as a tech card, never a lock built from three. |
| Secret Village of the Spellcasters | Floodgates: one copy as a tech card, never a lock built from three. |
| Mass Driver | Floodgates: one copy as a tech card, never a lock built from three. |
| Tempest Magician | Floodgates: one copy as a tech card, never a lock built from three. |
| Hot Red Dragon Archfiend King Calamity | Stops the opponent activating anything for the turn. |
| Maxx "C" | Punishes every big summoning turn; one copy keeps it a tech card. |
| Soul Charge | Draw and revival power the era never had. |
| Card of Demise | Draw and revival power the era never had. |
| Pot of Prosperity | Draw and revival power the era never had. |
| Slash Draw | Draw and revival power the era never had. |
| Harpie's Feather Storm | Turns off the opponent's Traps for the turn. |
| Called by the Grave | Each stops a whole turn's plan; Dimensional Barrier declaring Synchro shuts out a 5D's deck. |
| Forbidden Droplet | Each stops a whole turn's plan; Dimensional Barrier declaring Synchro shuts out a 5D's deck. |
| Dimensional Barrier | Each stops a whole turn's plan; Dimensional Barrier declaring Synchro shuts out a 5D's deck. |
| Magicians' Souls | Draws or free materials every turn. |
| T.G. Hyper Librarian | Draws or free materials every turn. |
| Phantom of Yubel | Draws or free materials every turn. |
| Blackwing - Gofu the Vague Shadow | Draws or free materials every turn. |
| Brilliant Fusion | Engines of their decks; Droll & Lock Bird stops every search after the first. |
| Gem-Knight Master Diamond | Engines of their decks; Droll & Lock Bird stops every search after the first. |
| Naturia Sacred Tree | Engines of their decks; Droll & Lock Bird stops every search after the first. |
| Toon Bookmark | Engines of their decks; Droll & Lock Bird stops every search after the first. |
| Bonfire | Engines of their decks; Droll & Lock Bird stops every search after the first. |
| Toon World the Perfect World | Engines of their decks; Droll & Lock Bird stops every search after the first. |
| Droll & Lock Bird | Engines of their decks; Droll & Lock Bird stops every search after the first. |
| Card of Variation | Anime-only: draw 2 and discard 1 at the End Phase, a Graceful Charity with no cost. |
| Akashic Record | Anime-only: draw 2 for nothing but the cards already played. |
| Roll of Fate | Anime-only: up to six cards for one. |
| Forceful Deal | Anime-only: takes every monster the opponent controls when they summon. |
| Eva Abductor | Anime-only: takes a monster each turn for a discard. |
| Nibelung's Ring | Anime-only: two cards every Draw Phase. |
| Cursebreaker | Anime-only: negates and destroys every Spell the opponent controls. |
| Tuner's Explosion | Anime-only: wipes the opponent's monsters and burns 1000 for each. |
| Silent Pain | Anime-only: wipes the opponent's monsters and burns 1000 every turn while it is alone in the Graveyard. |
| Infernalvania | Anime-only: destroys every monster for a Zombie discard, more than once. |
| Monster Recovery | Its anime version always draws five. |
| Five-Headed Dragon | Its anime version destroys every card the opponent controls when summoned. |
| Red-Eyes Dark Dragoon | Negates a card, destroys and burns every turn, and no card effect targets or destroys it: one boss, not three. |
| Elder Entity Norden | A free body and a free revival from one Instant Fusion. |
| PSY-Framelord Omega | Takes a card from the opponent's hand every turn, on either turn. |
| Solemn Strike | Stops any monster effect or Special Summon: one beside Solemn Judgment and three Solemn Warnings. |
| Pot of Desires | Draw and revival power the era never had. |
| Return of the Dragon Lords | A second Monster Reborn for the big Dragons, which already have the most support. |
| Dragon Shrine | Searches that every deck of their kind runs. |
| Fiend's Sanctuary | Its anime version's Token has the opponent's LP as ATK and may attack at once: alone, it wins on an empty field. |
| Frightfur Tiger | Destroys a card for each Fusion Material when Fusion Summoned: one Polymerization can clear a field. |
| Predaprime Fusion | Fusion Summons with the opponent's monsters as material, none needing a Predator Counter: removal and a 2800 ATK Dragon from one card. |
| Ostinato | Fusion Summons a Melodious from two cards of the Deck, and both materials come back at the End Phase: two monsters and a Fusion from one card. |
| Speedroid Terrortop | Special Summons itself to an empty field and searches a Speedroid: a free monster and a Tuner for any deck's first Synchro Summon. |
| Hi-Speedroid Kitedrake | Destroys every other card on the field when Synchro Summoned, from any WIND Machine Tuner and a Level 4: a field wipe from the Extra Deck. |
| Palenque Sarcophagus | Draws 2 cards for no cost beside any Chronomaly monster: Pot of Greed for the deck. |
| Space Ration | Draws 2 cards for no cost beside D.D. Esper Star Sparrow: Pot of Greed for the deck. |
| Split Defender | Takes the opponent's best defender for good, at no cost, from an empty field: a Change of Heart that never gives back. |
| Shining Reborn | Empties the opponent's whole hand for two Tributes, which Tokens can pay. |
| Traitor Fog | Takes any Special Summoned monster for good, at no cost: the opponent's best Summon changes sides. |

## Semi-Limited (2)

Strong but fair cards that would warp duels at three.

| Card | Why |
| --- | --- |
| Destiny Draw | Eased from one for the older decks (2026-12-17): strong, but no more than the support added since. |
| Magician of Faith | Eased from one for the older decks (2026-12-17): strong, but no more than the support added since. |
| Swap Frog | Eased from one for the older decks (2026-12-17): strong, but no more than the support added since. |
| Reinforcement of the Army | Eased from one for the older decks (2026-12-17): strong, but no more than the support added since. |
| Card Trooper | Eased from one for the older decks (2026-12-17): strong, but no more than the support added since. |
| Elemental HERO Stratos | Eased from one for the older decks (2026-12-17): strong, but no more than the support added since. |
| Gorz the Emissary of Darkness | Eased from one for the older decks (2026-12-17): strong, but no more than the support added since. |
| Ash Blossom & Joyous Spring | Stops the searches the era leans on, but it is a one-for-one trade. |
| Mind Crush | Strong but fair. |
| Allure of Darkness | Strong but fair. |
| Burial from a Different Dimension | Strong but fair. |
| Monster Gate | Strong but fair. |
| The Transmigration Prophecy | Strong but fair. |
| Gold Sarcophagus | The Blackwings' and burn's engines: two keeps them strong. |
| Chain Strike | The Blackwings' and burn's engines: two keeps them strong. |
| Black Whirlwind | The Blackwings' and burn's engines: two keeps them strong. |
| Blackwing - Kalut the Moon Shadow | The Blackwings' and burn's engines: two keeps them strong. |
| Blackwing - Blizzard the Far North | The Blackwings' and burn's engines: two keeps them strong. |
| Destiny HERO - Malicious | Engines and toolbox monsters. |
| Lonefire Blossom | Engines and toolbox monsters. |
| Goyo Guardian | Engines and toolbox monsters. |
| Mezuki | Engines and toolbox monsters. |
| Lumina, Lightsworn Summoner | Engines and toolbox monsters. |
| Mind Master | Engines and toolbox monsters. |
| Gladiator Beast Gyzarus | Strong defence and removal. |
| Gravity Bind | Strong defence and removal. |
| Level Limit - Area B | Strong defence and removal. |
| Brain Dragon | Anime-only: two more cards each Draw Phase. |
| Command Silencer | Anime-only: negates an attack, ends the Battle Phase and draws. |
| Twinkle Wall | Anime-only: negates an attack and locks the opponent's Spells and Traps for the turn. |
| Dazzling Radiance | Anime-only: steals a monster from any deck's trap. |
| Cross Heart | Anime-only: steals a monster from any deck's trap. |
| Plunder Decoy | Anime-only: steals a monster from any deck's trap. |
| Slime Ball | Anime-only: destroys any Special Summoned monster and gains its ATK. |
| Card of Sanctity | Its anime version refills both players to six cards. |
| Doll Hammer | Its anime version draws two for one of your monsters. |
| Formula Synchron | Its anime version draws a card every turn. |
| Guarded Treasure | Its anime version draws a card more every turn. |
| Ghost Ogre & Snow Rabbit | Answers from the hand for a deck that goes second: two, like Ash Blossom, so they help without filling every deck. |
| Ghost Belle & Haunted Mansion | Answers from the hand for a deck that goes second: two, like Ash Blossom, so they help without filling every deck. |
| Infinite Impermanence | Answers from the hand for a deck that goes second: two, like Ash Blossom, so they help without filling every deck. |
| Twin Twisters | Two Spells or Traps for two cards: strong, and it answers True Light and Eternal Soul. |
| Black Dragon Collapserpent | Engines and toolbox monsters: each replaces itself or brings its partner. |
| White Dragon Wyverburster | Engines and toolbox monsters: each replaces itself or brings its partner. |
| Eclipse Wyvern | Engines and toolbox monsters: each replaces itself or brings its partner. |
| Tour Guide From the Underworld | Engines and toolbox monsters: each replaces itself or brings its partner. |
| Miscellaneousaurus | Protects your Dinosaurs and then brings any of them from the Deck. |
| Kuribandit | A Spell or Trap of your choice, and up to five cards in the Graveyard. |
| Fire Formation - Tenki | A search that stays on the field, as Reinforcement of the Army. |
| Pre-Preparation of Rites | Engines and toolbox monsters: each replaces itself or brings its partner. |
| One Day of Peace | A card for each player and a turn without damage: fair, but three stall. |
| Magician's Library | Anime-only: any Spell from the Deck, so a second copy of every Limited one. |
| Spell Books from the Pot | Anime-only: three cards for both players. |
| Card of Compensation | Anime-only: two cards for one discarded. |
| Frightfur Patchwork | An Edge Imp and Polymerization from the Deck for one card: the plus-one every Frightfur deck opens with. |

## Free, though other lists restrict them

Their restriction elsewhere is for Xyz, Link or later decks, or they are good without warping a duel.

| Card | Why |
| --- | --- |
| Call of the Haunted | Freed for the older decks (2026-12-17): fair next to the support added since. |
| Treeborn Frog | Freed for the older decks (2026-12-17): fair next to the support added since. |
| Debris Dragon | Freed for the older decks (2026-12-17): fair next to the support added since. |
| Neo-Spacian Grand Mole | Freed for the older decks (2026-12-17): fair next to the support added since. |
| Tragoedia | Freed for the older decks (2026-12-17): fair next to the support added since. |
| Spirit Reaper | Freed for the older decks (2026-12-17): fair next to the support added since. |
| Summoner Monk | Freed for the older decks (2026-12-17): fair next to the support added since. |
| Chaos Sorcerer | Freed for the older decks (2026-12-17): fair next to the support added since. |
| Swords of Revealing Light | Freed for the older decks (2026-12-17): fair next to the support added since. |
| Scapegoat | Freed for the older decks (2026-12-17): fair next to the support added since. |
| Borreload Savage Dragon | No effect works here (both need a Link Monster). |
| Mirror Force | Good cards, not format-warping: any deck may play three. |
| Torrential Tribute | Good cards, not format-warping: any deck may play three. |
| Bottomless Trap Hole | Good cards, not format-warping: any deck may play three. |
| Mystical Space Typhoon | Good cards, not format-warping: any deck may play three. |
| Magic Cylinder | Good cards, not format-warping: any deck may play three. |
| Megamorph | Good cards, not format-warping: any deck may play three. |
| Necro Gardna | Good cards, not format-warping: any deck may play three. |
| Night Assailant | Good cards, not format-warping: any deck may play three. |
| Necroface | Good cards, not format-warping: any deck may play three. |
| Marshmallon | Good cards, not format-warping: any deck may play three. |
| Ojama Trio | Good cards, not format-warping: any deck may play three. |
| Ceasefire | Good cards, not format-warping: any deck may play three. |
| Honest | Good cards, not format-warping: any deck may play three. |
| Gift Card | Good cards, not format-warping: any deck may play three. |
| Reckless Greed | Good cards, not format-warping: any deck may play three. |
| Magical Stone Excavation | Good cards, not format-warping: any deck may play three. |
| Caius the Shadow Monarch | Their decks' staples; fair at three next to the rest of the pool. |
| Demise, King of Armageddon | Their decks' staples; fair at three next to the rest of the pool. |
| Dewloren, Tiger King of the Ice Barrier | Their decks' staples; fair at three next to the rest of the pool. |
| Gladiator Beast Bestiari | Their decks' staples; fair at three next to the rest of the pool. |
| Gladiator Beast Equeste | Their decks' staples; fair at three next to the rest of the pool. |
| Gladiator Beast Laquari | Their decks' staples; fair at three next to the rest of the pool. |
| Gladiator Beast War Chariot | Their decks' staples; fair at three next to the rest of the pool. |
| Gladiator Proving Ground | Their decks' staples; fair at three next to the rest of the pool. |
| Into the Void | Today's lists restrict them for later decks. |
| Final Countdown | Today's lists restrict them for later decks. |
| Divine Wind of Mist Valley | Today's lists restrict them for later decks. |
| Terraforming | Today's lists restrict them for later decks. |
| Super Polymerization | Today's lists restrict them for later decks. |
| Solemn Warning | Today's lists restrict them for later decks. |
| Archlord Kristya | Banned today for Link, Xyz or modern combos that don't exist here; strong but answerable in this pool. |
| Fossil Dyna Pachycephalo | Banned today for Link, Xyz or modern combos that don't exist here; strong but answerable in this pool. |
| Naturia Beast | Banned today for Link, Xyz or modern combos that don't exist here; strong but answerable in this pool. |
| Naturia Rosewhip | Banned today for Link, Xyz or modern combos that don't exist here; strong but answerable in this pool. |
| Jowgen the Spiritualist | Banned today for Link, Xyz or modern combos that don't exist here; strong but answerable in this pool. |
| XX-Saber Gottoms | Banned today for Link, Xyz or modern combos that don't exist here; strong but answerable in this pool. |
| Djinn Releaser of Rituals | Banned today for Link, Xyz or modern combos that don't exist here; strong but answerable in this pool. |
| Appointer of the Red Lotus | Banned today for Link, Xyz or modern combos that don't exist here; strong but answerable in this pool. |
| Phoenixian Cluster Amaryllis | Banned today for Link, Xyz or modern combos that don't exist here; strong but answerable in this pool. |
| The Tyrant Neptune | Banned today for Link, Xyz or modern combos that don't exist here; strong but answerable in this pool. |
| Ronintoadin | Banned today for Link, Xyz or modern combos that don't exist here; strong but answerable in this pool. |
| Smoke Grenade of the Thief | Banned today for Link, Xyz or modern combos that don't exist here; strong but answerable in this pool. |
| Grinder Golem | Banned today for Link, Xyz or modern combos that don't exist here; strong but answerable in this pool. |
| Cannon Soldier | The OCG restricts them for modern loops; with Magical Scientist forbidden their loops are gone. |
| Cannon Soldier MK-2 | The OCG restricts them for modern loops; with Magical Scientist forbidden their loops are gone. |
| Catapult Turtle | The OCG restricts them for modern loops; with Magical Scientist forbidden their loops are gone. |
| Toon Cannon Soldier | The OCG restricts them for modern loops; with Magical Scientist forbidden their loops are gone. |
| Amazoness Archer | The OCG restricts them for modern loops; with Magical Scientist forbidden their loops are gone. |
| Life Equalizer | The OCG restricts them for modern loops; with Magical Scientist forbidden their loops are gone. |
| Divine Sword - Phoenix Blade | The OCG restricts them for modern loops; with Magical Scientist forbidden their loops are gone. |
| Blaze Fenix, the Burning Bombardment Bird | The OCG restricts them for modern loops; with Magical Scientist forbidden their loops are gone. |
| Herald of Orange Light | The OCG restricts them for modern loops; with Magical Scientist forbidden their loops are gone. |
| Primal Seed | The OCG restricts them for modern loops; with Magical Scientist forbidden their loops are gone. |

## With More Cards off

A host can keep the cards the game never had out of play (both Boosters groups off, [added cards](added-cards.md#the-card-switches)). These rows exist only because of those cards, so they go back to their copies without them.

| Card | Copies | Without More Cards |
| --- | --- | --- |
| Level Eater | 1 | 3 |
| Fishborg Blaster | 1 | 3 |
| Gateway of the Six | 1 | 3 |
| Toon Table of Contents | 1 | 3 |
| Instant Fusion | 1 | 3 |
| Destiny Draw | 2 | 1 |
| Magician of Faith | 2 | 1 |
| Swap Frog | 2 | 1 |
| Reinforcement of the Army | 2 | 1 |
| Card Trooper | 2 | 1 |
| Elemental HERO Stratos | 2 | 1 |
| Gorz the Emissary of Darkness | 2 | 1 |
| Call of the Haunted | 3 | 2 |
| Treeborn Frog | 3 | 2 |
| Debris Dragon | 3 | 2 |
| Neo-Spacian Grand Mole | 3 | 2 |
| Tragoedia | 3 | 2 |
| Spirit Reaper | 3 | 2 |
| Summoner Monk | 3 | 2 |
| Chaos Sorcerer | 3 | 2 |
| Swords of Revealing Light | 3 | 2 |
| Scapegoat | 3 | 2 |
