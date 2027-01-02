# Playing guide

First set up [Desktop](launcher.md#first-launch) or the [Scripts edition](scripts.md). Both launch the same original
game with the same connection DLL and rules engine.

- [Playing guide](#playing-guide)
  - [Enter the game](#enter-the-game)
  - [Your first duel](#your-first-duel)
  - [Play with a friend](#play-with-a-friend)
  - [Choose or edit a deck](#choose-or-edit-a-deck)
  - [Card effects and summon rules](#card-effects-and-summon-rules)
  - [Anime card versions](#anime-card-versions)
  - [Destiny Draw](#destiny-draw)
  - [Tag Duels](#tag-duels)
  - [Chatting](#chatting)
  - [Chat commands](#chat-commands)
  - [Features and limitations](#features-and-limitations)
    - [Website pages](#website-pages)

## Enter the game

Press **PLAY** in the launcher, on the Singleplayer or the Multiplayer tab. Once the game opens, choose **ONLINE** and
select your player. The launcher already signed you in; there is no original username/password form to fill in.
A new account's first player is in the first slot.

![Select your player](../screenshots/select-player.png)

## Your first duel

1. On the map, click **Kaiba Corporation**, the tall blue building.
2. Click through the conversation and accept the duel.
3. Choose a deck and confirm it, then play rock–paper–scissors to decide who goes first.

Your first starting deck is prepared and selected automatically. You can duel without opening Edit Deck.

Each character has three levels, shown as stars: one win against the first opens the second, two wins against the
second open the third. The third is their **Boss deck**, the character's archetype at full strength with cards
printed long after the game closed, and it is meant to be hard. NPCs don't follow a banlist.

![Kaiba Corporation on the map](../screenshots/kaiba.png)

In a duel, left-click a hand card for its default action; right-click it for the available actions.
Use the phase buttons to enter the Battle Phase, Main Phase 2 or End Phase. In a Battle Phase the swords mark the monsters that
can still attack, yours and everyone else's.
To attack a monster, click your attacker, then click the monster to attack: an arc aims at the monster under the pointer.
Right-click instead to take the attack back. An effect's attack (Obelisk's Soul Energy Max) is aimed the same way.
When an effect asks you to pick cards, the ones you can pick light up on the field and in your hand: click them
there. To Tribute (a Tribute Summon, a Ritual Spell), click the monsters in your hand and on the field: each picked one glows,
and a Ritual's banner lights a star per Level until the total is reached. The banner says which kind of Ritual it is:
one whose Levels must add up to **exactly** its number (Dragon Eyes Max Dragon's), or one that takes that number **or more**
(Black Luster Ritual's). Only the cards that can still make the total stay lit, so a Ritual never goes past it: after a
Level 4 for an exact 6, the other Level 4s go dark and the Level 2s stay lit. Click a card again to take it back; a card
in the Graveyard is picked from the list a click on the Graveyard pile opens, whose title names the ones you already picked.
An effect that picks from the field and the Graveyard works the same way (click the Graveyard pile for a
list of its cards that fit; the chat line names the one you pick); one
that picks only from the Graveyard shows a list. An effect that lets you look at your opponent's hand (Confiscation)
turns it face up where it is, lit: click the card; it turns back and is shuffled afterwards. A card picked at random
from a hand (Delinquent Duo) is shown by the outline running along the hand and stopping on it. A right-click finishes an "up to" choice with the cards picked so far, or cancels when nothing is picked and the card
lets you (a Tribute Summon); otherwise it does nothing. The chat line says which.
To give a duel up, click your own Deck pile (it doesn't light up) and choose **Surrender**, then Yes. From the fifth turn
on only; before it the game says so. A host can turn Surrender off in Create Duel.

In your Main and Battle Phase, what you could easily miss lights up by itself. **Gold** means a Special Summon is possible:
your Extra Deck, a pile, or a card in your hand such as Cyber Dragon. **Blue** means an effect can be activated from that
pile, usually your Graveyard. Choosing **Activate Effect** or **Special Summon** on a pile lists the cards that can be
used, even if there is only one: hover it to read it, click it to use it, or right-click to go back. A
dark pile has nothing to use right now. White lights are different: the game is asking you to pick one of those cards.

**Look through a pile at any time**, whoever's turn it is: point at a Graveyard, at banished cards or at your Extra Deck and click
**See Details**. Hover a card in the list to read it, right-click to close. You can only look. The duel
plays on around the list, which shows the pile as it was when you opened it, and the list closes by itself when the game
needs you. Characters' speeches are skipped meanwhile. You can open a pile again while a chain question waits: the right-click then closes the list, and the next one passes. Decks, your opponents' Extra Decks and face-down cards stay hidden.

**Main Menu → DUEL OPTIONS** sets how duels behave for you. With **Auto Card Placing** OFF you choose the zone for each
monster, Spell and Trap you put on the field (a prompt, then a click on a free zone); ON, the game picks for you.
**Activation Message** decides how often the game asks whether to activate a card, as EDOPro's chain buttons do. On the
default (Semi Auto Cancel) it asks whenever a card of yours could respond (a summon, an attack, a monster destroyed, a
phase's effects such as Stardust Dragon returning in the End Phase) and skips only the quiet moments (the end of your
opponent's Main Phase, the Battle Step); Manual asks at all of those too, and Auto Cancel at none. Holding the left mouse
button makes the game ask anyway, holding the right one skips.

When the game asks, every card you can activate lights up where it is: in your hand, on the field, or the Graveyard or
banished pile it is in. **Click a lit card to activate it, or right-click to pass** (a lit pile opens a list of
the cards you can use, even one, so you can read it first); a line at the top says what you would
be chaining to, and under it what each lit card would do ("Shooting Star Dragon: Negate attack"), when its effect has a name. You can open any other pile while you decide.

When a list of cards does open, each card has its place written over it (**Hand**, **Deck**, **Graveyard**…), with the cards
in your hand first. A blue label is your card, a red one your opponent's.

To stop and look at the field even when nothing can be
activated, click the left mouse button three times quickly on the duel field while the duel plays (clicks on the chat
window, the card text or the top bar don't count; the Activation Message descriptions in
DUEL OPTIONS say so too): at the next chance to respond the game asks "No card or effect can be activated right now.
Check the field?", whatever your Activation Message option. While it is up you can click a Graveyard or banished pile
and look at any card. **Yes** closes the question and keeps the duel paused so you can look over the whole field
(the piles open too); right-click the field when you're done and the question comes back. **No** goes on. Holding the button keeps its usual meaning. Against a player,
the stop can come one of their moves after your clicks.

Each NPC plays in character and talks in the chat window's **Opponent** tab below the field, as an opponent does in a
duel between players (the tab lights up when it says something; the Lobby tab stays the Lobby). Yami Yugi, Yugi,
Jaden and Yusei draw the card they need, and Maximillion Pegasus can see your hand and your Set cards, unless you wear
a Millennium Eye of your own: Bakura's Accessories from the shop, worn as Facial Accessory 2 in Avatar Settings. If the
host set NPCs to talk with a language model, the chat's first notes say so, and what you type in the Opponent tab is
answered in character (and sent to the model, which the notes tell you); while the model decides a move, the NPC's side
shows "Now Thinking" (a small bubble with three dots in a tag duel). In a tag duel a **Partner** tab is just you and your partner, who answers the same way, and on the
other side the duelist playing now is the one who talks.

**NPC luck** is on by default. Yami Yugi, Yugi Muto, Jaden, Yusei, Ishizu, Sartorius and Z-one can call the top card
for The True Name and Miracle Draw. They get favourable coins and dice, and can influence random picks and certain
reveals. Yusei can reveal five Tuners for Shooting Star Dragon if he still has five in his Deck. Heart of the Underdog
favours another Normal Monster for its extra draw. The anime Berserker Soul favours a monster for its next attack.
Both stop getting help with two cards left in the Deck. Ordinary effects such as Pot of Greed still draw in order.

Joey gets help only with coins and dice. Each time he tosses or rolls, there's a 90% chance of help. Otherwise it's
a fair toss or roll, so he can still get lucky on his own. That gives him a 95% chance to call Time Wizard correctly.
Carly's fortune telling shows her how a coin or a die will land. She skips a bad toss and takes a good one, but can't
change either. Everyone else weighs the odds and takes a real risk.
In a tag duel the luck stays with the character while they play. A human partner never inherits it. The host can
turn it off under **Settings → House rules** for duels starting after the change. The heroes' normal draws and
[Destiny Draw](#destiny-draw) work independently.

Watch **Opponent** for reactions to [signature plays](npc-decks.md#signature-plays). Joey can call a coin wrong,
Yusei counts the Tuners he actually reveals, and Yami Yugi and Jaden say the card they declare. They can react even
when NPC luck is off. The deck title tells you which version you're facing. With both card options on, for example,
Jaden's third deck is **Miracle Draw**. Winning still earns the original recipe where the game offers one.

Every duel, against an NPC or a player, is saved as a duel log: Main Menu → Duel Log → Latest Duel Logs, then click it
and Play to watch it again (both players' cards are shown).

![Maximillion Pegasus naming the Dark Mirror Force in the player's hand and the one just Set](../screenshots/pegasus.png)

![Stardust Dragon on the field during a duel](../screenshots/duel.png)

## Play with a friend

First [join the same server](launcher.md#join-another-server). Each friend makes their own account there, with an invite
code from the host.

- **Auto Duel:** both open the duel menu, choose **Auto Duel → Confirm**, then confirm their decks. Wait to be matched.
- **Pick a specific opponent:** one player uses **Create Duel**. The other opens that player's **Player Information**
  and chooses **Send Duel Request**. Confirm the request, choose decks and play.

![Auto Duel in the duel menu](../screenshots/auto-duel.png)

**Banlists.** There are three, and the chat window always says which one a duel uses when you pick your deck:

- **Auto Duel and official events** use the host's banlist, so everyone plays by the same limits. Both hosted servers
  and Singleplayer default to **[Revival Season](banlist.md)**. An event with its own banlist checks decks against that
  list and says so when you enter.
- **Your banlist**, for duels against the computer: choose it in **Edit Deck → Change Regulations** (the fifth button on
  the left), or with [`banlist` in the chat](#chat-commands). It applies at once, no need to log in again; Edit Deck
  shows its limits, and Create Duel starts on it (Detailed Rules → Customize → Regulations).
- **A room** uses the banlist its host picks in Create Duel (Customize → Regulations); challengers see it in Duel
  Conditions.

**Revival Season** is one list for every card, the game's and the added ones. It forbids only Butterfly Dagger - Elma,
Magical Scientist and Victory Dragon; the other strong cards are Limited or Semi-Limited, and the anime's one-of-a-kind cards (the
Egyptian and Wicked Gods, the Sacred Beasts, the Signer Dragons...) are allowed once each. The game's own lists,
Season 16 among them, are still there to choose. The Yugi, Jaden and Yusei character decks hold cards Season 16 forbids
or limits (Heavy Storm, Premature Burial...): edit them, or choose a list that allows them as your banlist for the
computer. When no deck of yours can be used ("There are no valid Decks available."), the box says what is wrong with your
newest one; `!deck` in the chat window lists them all.

**Decks from other programs and sites.** They come as `.ydk` files or `ydke://` links. Edit Deck has three buttons under
your deck: **Import**, **Export** and **Problems**.

- **Import** shows the folders of your PC and the `.ydk` files in them. Go where your decks are, type to search, or paste a
  folder's path or a `ydke://` link into the path box. Choose a deck to see what is in it, then press **Import**: it opens in
  Edit Deck, and nothing is kept until you press the game's **Save**, which has its name ready.
- **Save to my decks**, ticked, saves the deck at once as well. Your choice is remembered.
- **Several at once:** tick the boxes before their names (Ctrl, Shift and **Select all** work too). They are all saved, as
  only one deck can be open, and the one you had open stays. A list then says what each still needs; **Open** opens one.
- **Export** saves the open deck as a `.ydk` file, also with changes you haven't saved: choose the folder and the name. When
  the folder has another deck of that name, you choose: **Keep both** or **Replace**.
- **Problems** lists what keeps the open deck from dueling: cards you don't own and where to get them, too many copies for the
  banlist, too few cards. Choose a card to see it, and **Take out** or **Take all out**. The number follows the deck as you
  edit it, and it is there for every deck you open, imported or not.

Any name works: characters a file can't have become spaces, a long name is cut to 32 characters, and a taken one gets
"(2)", and accents and capitals make no other name. Cards the server doesn't have are left out, and Problems names them with why: Link, Xyz and Pendulum Monsters, which
the game can't show, or cards printed after the game that this server hasn't added. That list of left-out cards lasts until
you close the game, as they are no part of the deck. Cards you don't hold stay in the deck, crossed out. A deck over 60 Main,
15 Extra or 15 Side cards is refused. Another version of a card the game has (Pre-Errata, Manga, Goat) comes as the game's
own. A deck goes out and comes back card for card (but Konami's five prize cards nobody has effects for).

The server keeps fifty decks for you. With fifty, Import asks you to delete one first; saving another keeps it, and the
chat names the oldest, which is then on this PC only.

**Your own banlists.** Desktop imports a banlist file (`lflist.conf`, the format sites such as format libraries
share: Goat, Edison...) as one of your own, up to 3 on a server: Settings → Singleplayer → Your data → Your banlists for your
own server, **Banlists…** under your User ID on a Multiplayer server. Every player there can pick it: it is in Edit Deck →
Change Regulations from the game's next start, for duels against the computer and the rooms you host. In Desktop's
Settings, **N banlists** shows yours: the download button writes one back as a file and the bin deletes it (players who
picked it are back on the host's banlist); **Banlists…** has the same buttons.

**Two accounts on one PC.** Your launcher can run a second game as another account
([Play as another account](launcher.md#several-games-at-once)), for example to duel a friend who plays on the same computer.
Accounts seen on the same PC or network are *linked*: a duel between them is played, but **pays no BP and counts no record,
rating or title**, and they can't trade or rent to each other (the game says why in your chat). The host can turn that off
or let a PC run more games.

## Choose or edit a deck

Open **Main Menu → Edit Deck** to customise your cards, use another official character deck or make a side deck.
Drag a card after briefly hovering it. The Yugi, Jaden and Yusei character decks, your starter deck's original recipe
and the structure decks you bought are under **Load Deck → Official**: load one, then save it (Save → New) to make it
one of your decks and use it in duels. The **Deck** tab holds your own decks. Deleting your Starter Deck there is for
good; its recipe stays under **Official** if you want it back. After the game's own recipes, **Official** also lists
24 archetype decks of ours (Elemental HERO, Dark Magician, Blackwing, the three Gods, Exodia, Toon, Lightsworn and more), each legal under
the server's banlist: cards you don't own yet are marked with a red cross, so a recipe is also a shopping list.

![Main Menu and Edit Deck](../screenshots/edit-deck.png)

![Elemental Hero Shining Flare Wingman selected in the deck editor](../screenshots/decks.png)

Automatic starting-deck setup runs once for a fresh player profile. Existing decks and selections are kept,
including unfinished decks and any later edits or deletions. It will not recreate a deck you deliberately removed.

Editor saves live in your local `Documents/Yu-Gi-Oh! ONLINE 3` folder, and saving in Edit Deck (or selecting a deck
for a duel) also sends the deck to the server. When you play from another computer, Edit Deck → Load Deck lists it
there too. The server keeps your fifty most recent decks, and Desktop writes the ones a computer lacks when you press Play
there, from the first time on. A deck you changed on another computer replaces this one's old copy at your next PLAY
(the old one goes to the `replaced-decks` folder beside `decks`), unless you changed it here too: then this computer keeps
its own, so give one of them a new name (New). Back up the local folder all the same.

If Load Deck stays empty while your decks still show at a duel's Select Deck, or a duel finds no deck after a restart
until you open Edit Deck, the game can't save files in that folder. On Windows, look at Windows Security → Virus &
threat protection → Ransomware protection: with Controlled folder access on, allow `yo3.exe` (in your game folder).

Each server keeps its own local game data, so a player named "Duelist" on one server doesn't see another server's
"Duelist" decks. The first server you play on (since v0.0.12) keeps `Documents/Yu-Gi-Oh! ONLINE 3` and the decks
already there; every other server gets `Documents/YO3 Revival/servers/<server id>/Yu-Gi-Oh! ONLINE 3`, starting with
your display settings and a fresh starter deck. The folder's `revival-server.txt` names the server that owns it.

**Searching cards.** The pencil button above your trunk opens Search Text. Type words in any order: a card is found
when its name (or, with Card Text ticked, its effect) has every word. Upper or lower case and hyphens or dots don't
matter ("red eyes" finds Red-Eyes, "dragon white" finds Blue-Eyes White Dragon). Each search looks at your whole
trunk and turns any other filter off, as Reset (the circular arrow) does, but keeps the order you sorted by; filter by
Type or the others after a search to narrow its results. The words may be split between the name and the effect
("champion fierce" finds Gaia the Dragon Champion, made from Gaia The Fierce Knight). The box keeps your last search:
delete it before typing a new one. The card lists at Blister's (Trade Card, Rental) search the same way, each search
over the whole list.

## Card effects and summon rules

Battle protection can apply without a confirmation dialog. Fortress Warrior survives its first battle destruction
each turn and stays on the field. Debris Dragon cannot use another Level 4 monster as Synchro Material:
Debris Dragon + Max Warrior cannot summon Stardust Dragon. Debris Dragon + Fortress Warrior + Quillbolt Hedgehog
is a legal Level 8 combination. See the official [Fortress Warrior](https://www.db.yugioh-card.com/yugiohdb/card_search.action?cid=7985&ope=2)
and [Debris Dragon](https://www.db.yugioh-card.com/yugiohdb/card_search.action?cid=8005&ope=2) card text.

Junk Warrior gains the ATK of the Level 2 or lower monsters you control when its effect resolves, after the Synchro
Summon. Its Synchro Materials are in the Graveyard by then, so they don't count: Junk Synchron + Quillbolt Hedgehog
alone gives 2300 ATK. With another Quillbolt Hedgehog still on the field it becomes 3100. See the official
[Junk Warrior](https://www.db.yugioh-card.com/yugiohdb/card_search.action?cid=7696&ope=2) card text.

Revivals go further than the official rules unless the host chose them: Monster Reborn and every other revival from
the Graveyard or banishment brings back a monster that must first be properly Summoned even when it never was (a
discarded Ritual Monster), as in the anime ([the `revival-rule` house rule](rules-privacy.md#house-rules)).

When the host turns on face-up Defense summons, a Normal Summon (a Tribute Summon too) asks whether the monster goes in
Attack or Defense Position, and Defense puts it face-up, as in the anime. Set still puts it face-down, and the NPCs
still Set what they would put in Defense (a Flip monster's effect needs it). Off, the default,
a Normal Summon is always in Attack Position ([the `face-up-defense-summons` house rule](rules-privacy.md#house-rules)).

A few more rules that look like bugs and are not (each has a scenario test, `crates/yo3-server/tests/card_scenarios.rs`):
Zero Gardna must be used when the attack is declared: used earlier in your own turn it protects only that turn.
Mist Valley Soldier returns a monster that survived its battle without asking you. Turret Warrior gains only the ATK
printed on the Warrior you Tribute for it, not the bonuses Command Knight gives that Warrior. Marshmallon hurts the
attacker only when it was attacked face-down. Jinzo leaves your opponent's Set Traps on the field, unable to answer its
attack. Brionac may return cards from either side of the field, its own included, so check the cards you choose.

A monster that the engine lists as Special Summonable from your Deck (Familiar-Possessed - Wynn, Red-Eyes Black Metal Dragon) is on your **Deck pile**: click it and choose Special Summon (the pile doesn't light up). A monster that counts as two Tributes (Double Coston, for DARK monsters) is one pick in the Tribute list.

Some choices the game's windows can't show at once come in steps, in windows you know. A monster that can be placed in three
or four positions asks Attack or Defense (the position window), then **Face-up** or **Face-down** in a list titled the same
way. An effect that makes you name several Types asks "Select Type 1 of 2.", then "Select Type 2 of 2." without the first.
A number too large or too far from 1 for the number window is a list of ranges (for example "1000-75000"): pick the range
that holds your number, and again, until the list is the numbers themselves. No card in the game today asks these.

While a question such as "Activate the effect of …?" is up, click a Graveyard or banished pile to look through it; right-click
closes the list and the question comes back.

A host can turn on [anime card versions](#anime-card-versions), which changes some of these.

If a protected monster disappears, a slot appears empty but remains occupied, or a legal action fails, follow
[duel bug reporting](launcher.md#logs-and-support). Include the card names and the exact steps.

## Anime card versions

Playing alone, turn on **Anime Effects** in Desktop's Settings → Singleplayer: it is your own server's `anime-effects`
setting, off by default, and it shows what the server really has (beside it, **Legacy Episodes** and **Future Episodes**
put the anime-only cards in play, [below](#anime-card-versions)). Turning it on offers the anime pictures right away (a dialog: about 200 MB
from ProjectIgnis' picture server, how many cards have none yet, **Get pictures** or **Not now**; the switch stays on either way).
A host of a server sets `anime-effects` to `on` ([the setting](guide.md#live-settings)) for everyone who plays there; a server you
join is always its host's choice and has no switch for you. A change takes effect at the next duel; a game that is already open
shows RESTART THE GAME on the main screen, because the game fetches its cards once when it starts. Then NPC duels and duels
between players play **421 cards by their anime effects** instead of the game's: Card of Sanctity has both players draw until they hold six cards, Mirror Force also hurts
you by the ATK difference to each of your weaker monsters it destroys, Junk Warrior's ATK follows the Level 2 or lower
monsters you control from moment to moment, and so on. [The list](anime-cards.md) names every card and says why 3 others
keep the game's version.

The game shows those cards as their anime versions too (the **card profile**, [how it works](anime-cards.md#the-card-profile)):
the card's type, Level, ATK, DEF, attribute and race, its effect text, and whether it belongs in the Main or the Extra Deck.
An anime card's text starts with an **[Anime]** line, so you can tell which cards play as their anime versions; the six
Gods start with **[Manga]**. To list them in Edit Deck, type **anime** (or **manga**) in
Search Text with Card Text ticked (see "Searching cards" above): only the cards with that line stay.
Your card keeps its place: Flame Swordsman is still the Flame Swordsman you own, and becomes the anime's Normal Monster, a Main
Deck card.

- **Restart the game after the host changes the setting.** The game reads its card table once, when it starts. While your game is
  open and the server's cards are not the ones it loaded, the big button reads RESTART THE GAME: it closes the game and starts it
  again by itself. Until you do, **your game cannot start a duel**: Auto Duel, NPC duels, Create Duel, a challenge, an event, and
  a deck picked for a duel whose match you were already in are all refused, with a line from "Server" in the chat telling you to
  close the game and press Play again (a game that started before the host turned the setting on is refused too, since it
  cannot show those cards; with the setting off every game duels as always).
- **Your decks keep every card and every copy.** A card whose class changes moves to the other list by itself (Flame Swordsman
  from the Extra Deck to the Main Deck); there is nothing to edit. Decks saved in your own Documents folder are the game's files: the launcher places their cards in the right
  lists when you press Play (it keeps the first version of each changed deck beside it as `<name>.y3d.pre-profile`, never
  deletes a deck and never touches a file it cannot read), and the server places a deck again when you pick it for a duel. A game
  opened without the launcher gets this at its next Play from the launcher.
- **Pictures come from Settings.** The project does not host the anime pictures. In Desktop, Settings → Game → **Card
  pictures** downloads them (about 200 MB, from ProjectIgnis' picture server, by itself when **Download automatically** is on,
  else when you press **Get pictures**, with **Cancel**); the upload button beside the bar takes a zip a friend made with its disk button.
  They show from the next PLAY. A card with no picture (not fetched yet, or the download was cancelled or failed) keeps
  the game's own picture with the anime card's stats and text, and your own pictures are never replaced
  ([how](anime-cards.md#artwork)). The manga Gods and the anime Divine Serpent Geh come with pictures of their own, and
  any card's picture can be your own: put it in the `pics` folder, named by the card's passcode
  ([where](launcher.md#card-pictures)).
- **Reconstructions.** Dark Strike Fighter and Fortune Lady Fire have no real anime script upstream, so ours are rebuilt from
  descriptions of the episodes and the card's text says so ([what each does](anime-cards.md#reconstructions)): Dark Strike
  Fighter Tributes another monster for Level x 200 damage and cannot attack that turn; Fortune Lady Fire destroys a monster and
  burns its ATK whenever it is Special Summoned face-up in Attack Position. They are our best reading, not verified against
  the footage.
- **The Gods play their manga versions:** Obelisk, Slifer and Ra, and the Wicked Gods Dreadroot, Avatar and Eraser, each
  with its manga effect and the **Divine Hierarchy** (Ra and Avatar 2, the others 1): a God isn't destroyed by battle with
  a monster of lower Hierarchy and you take no battle damage from that battle, and other cards' effects only apply to it
  for one turn. Obelisk's Soul Energy Max (Tribute 2 monsters) makes its ATK infinite and wins the duel. **The Winged
  Dragon of Ra - Sphere Mode** summons Ra from your hand or Deck; the manga Ra it summons stays on the field with 4000
  ATK/DEF. [The rules in detail](anime-cards.md).
- **Infinite ATK and huge LP.** An infinite ATK shows as **∞** on the field: white when it is the card's own printed ATK
  (the anime Divine Serpent Geh), blue when an effect gave it (Soul Energy Max, Avatar matching it). Damage from an
  infinite ATK takes all your LP, however many you have. Mystik Wok on an infinite ATK gives **∞ LP**. ∞ is one value:
  finite damage, costs and gains leave it as it is and show nothing, as if hit by a monster with 0 ATK, and so do half
  or double of it; an ATK of ∞ stays ∞ through +1000 or -700, and ∞ against ∞ is a tie. A card that takes all your LP
  takes ∞ (Ra's "pay all but 1": you keep 1 and Ra gets ∞; De-Fusion gives it back), and "your LP become X" makes it X.
  A finite LP above 99,999 shows 99,999, the most the counter draws.
- **Anime-only cards** (Orichalcos Gigas, Orichalcos Kyutora, Arduous Decision...) play only with their group on:
  **Legacy Episodes** up to 5D's, **Future Episodes** from ZEXAL on. With it off, a deck holding one can't duel: the chat
  names the card to take out.
- **Yu-Gi-Oh! R manga cards** such as Alpha-Wave Emission and Mantis Egg are Legacy Episodes cards. The
  printed Puppets, Powered Crawler, Toy Tank and Two-for-One Repair Job don't need it.
- **GX Yokai.** With **Anime Effects** on, Crow Tengu, Gozuki and the other mapped GX manga cards use Yokai.
  Haunted Shrine revives Yokai, not Zombies, and Nine-Tailed Fox makes Yokai Tokens. With it off, those cards
  keep their printed effects. The Yokai filter is still available in Edit Deck, but Type declaration in a duel only offers
  Yokai when **Anime Effects** is on.
- **The Egyptian Gods and Skill Drain.** Skill Drain negates the Gods that are already on the field until the end of that turn
  (Slifer's and Ra's ATK is the God itself, as a printed one: Skill Drain does not take it, and the field shows it white), then they come back although Skill Drain stays face up. A God summoned while Skill Drain is
  face up is not affected, until the next Skill Drain is activated: each activation negates the Gods on the field for
  that turn. Every other monster stays negated.
- **Cards without an anime version**, the ones kept on purpose (Temple of the Kings, Time Wizard and Thousand Dragon: their anime
  rules are not settled), play and show as the game has them ([list](anime-cards.md)).

The anime effects are ProjectIgnis' scripts. They load and play, but only a few have been checked against the episodes: if
one looks wrong, [report it](launcher.md#logs-and-support) with the card and the steps.

## Destiny Draw

Once per duel, when you are in danger at the start of your Draw Phase, you may draw one of your **Destiny cards** instead of
the Deck's top card. Off by default: playing alone, turn on **Destiny Draw** in your server's page (**Manage your server** in YO3 Revival, then Settings; your
own server's `destiny-draw` setting, no restart: it starts at your next duel); a host of a server sets `destiny-draw` to `on`
([the setting](guide.md#live-settings)). It works the same against the computer and between players, but never in events or
the Ultimate Match. In a tag duel each of you has your own, once: your own Destiny cards, at your own turns.

**First, tag some cards Destiny**: Edit Deck's right-click Tag dialog, or `tag CARD destiny` in the chat. Which of them you draw
is random. With none in your deck, the duel's chat window says at the start that it can't come.

**When it is offered.** Any one of these, and the question says which:

- **Your LP are low:** 1000 or less.
- **You could lose next turn:** the monsters you can see, attacking once each at their present ATK, could take the rest of
  your LP. Your own monsters count: they must be beaten before anything attacks directly.
- **Your opponent has the upper hand:** you have half your starting LP or less, they have at least twice your LP, and their
  strongest monster has more ATK than any of yours.

Only face-up monsters count for the last two, so the offer never gives away what is Set, and an effect, a Set card or a
monster still to be summoned can beat you without a warning. Answer No and you are asked again at a later draw, until you use
it. It isn't offered when all your Destiny cards have left your Deck.

**On screen.** The duel darkens, the card rises in a gold glow and turns over for you, then goes to your hand: about two
seconds, and a click skips it. Your opponent, and your partner in a tag duel, see the same with only the card's back. Desktop's Settings →
Game → **Destiny Draw animation** turns it off on your own screen, from the next PLAY.

**The True Name's echo.** With Destiny Draw on, The True Name gives you a clue before you name a card: the duel's chat
window says which card is on top of your Deck as a riddle, each word's first letter and x for the rest, as in "My deck is
echoing Oxxxxxx txx Txxxxxxxx". Only you see it, so knowing your Deck pays. The computer hears its own Deck plainly: an
NPC that plays The True Name always names its top card.

**Naming a card.** The True Name's card list follows what you type (the Filter button is gone: Enter still searches at once). The Aa button left of
the reset button switches to an exact search and back: unlit (the default) is Fuzzy, lit is exact. With Fuzzy (the default), every word you type counts in any order, in the
card's name or its effect text, and a small typo in a name is forgiven ("obleisk" finds Obelisk the Tormentor). With
Aa lit, the name has to contain exactly what you typed (capitals aside).

## Tag Duels

Two teams share a field and Life Points, and partners take turns with their own hand, Deck and Extra Deck. Any seat can be
a person or a computer, and one duelist can take on two: whoever is alone starts with twice the Life Points.

**Open the lobby** with the **Tag Duel** hexagon at the top right of the map, or with the menu bar's **Duel** button, then
**Tag Duel**. When there are open tag duels you can join, both list them first, each with its duelists, turn time and
banlist; **New tag duel** makes one everyone sees there, **Invite only** one only the players you invite can join. The player list and the chat fold to their tabs while the
lobby is open: click a tab's window button to open them over it. They open again when the duel begins (in a 1024x600 window
the chat stays folded, off your hand).

In the lobby everyone sees the four seats, Blue on the left and Red on the right, with who plays first in each team:

- **Change seats:** click an empty seat to move there. The arrows beside a taken seat swap places, at once
  with a computer, while a player is asked first and accepts or refuses.
- **Add a computer** (the **HOST**, who opened the lobby): click the robot with the plus on an empty seat and choose a character. The buttons
  beside a computer choose another character or remove it. A player can be taken out the same way.
- **A computer's strength** (host): every character has three levels, each with its own deck. Point at the stars beside them
  to read a level's deck, click to choose it, or click their deck's button to see the three decks with their cards. A higher level's deck is stronger.
- **Invite a player** (host): open the player list, click a name and choose **Invite to Tag Duel** in their Player Information. They get
  a question on the map (in a shop or Edit Deck the chat opens with it, and the question waits for the map), for two minutes; the
  duel waits for their answer. Without a lobby of your own this opens one.
- **Open or by invitation** (host): click the lock or globe at the top. An open lobby is listed for everyone.
- **Your deck:** click the cards button beside you.
- **The banlist** (host): click it at the top, or in your deck's window. Edit Deck's Change Regulations opens, with every banlist and
  its cards; Confirm makes it count for all.

Everyone but the host presses **Ready**; the line above the button says who the duel waits for. The host then presses **Start Tag
Duel**: with three or four seats taken, at least one on each side. Everyone plays the deck chosen in the lobby, and the first of each team plays
rock–paper–scissors. Afterwards you are all back in the lobby for the next one. If the host leaves, another player leads it.

You can go to **Edit Deck** or another screen from the lobby's Main Menu: your place, the computers and the settings are kept, an open
lobby stays listed for others to join, and you are back in it when you return to the map. A host away for two minutes hands the
lead to someone who is there; a lobby nobody comes back to for an hour closes.

Alone with three computers you play at Kaiba Corporation, where both opponents stand together. There is no time limit when you are
the only person in the duel; with two or more, each team has a duel's usual time.

### Tag duels from the chat

The chat's commands make the same tag duels:

1. One of you types `!tagduel with NAME` to ask a partner, and `!tagduel against NAME` for each opponent (up to two).
   NAME can also be a character: `!tagduel against Seto Kaiba 2` seats Kaiba with his level 2 deck.
2. Whoever was asked types `!tagduel yes` (or `no`) within two minutes. Everyone sees the teams as they fill.
3. With fewer than four people, the one who asked types `!tagduel start`: the computer takes the empty seats.
4. All of you open **Duel**, choose **Auto Duel** and confirm. The duel starts a moment after the last one.

### Playing with friends

The turns go round the table: a duelist of one team, one of the other, then their partners. Only the one whose turn it is on your team
plays and answers for the team. While your partner plays you see their hand, and **See Details** on their Extra Deck lists it. Your partner sees yours the same way, the opponents never do, and nobody
sees a Deck. The host can hide partners' cards in the lobby (the eye at the top): then they are card backs to you too.
The field, Graveyard and Life Points are the team's, and you can point at your team's Set cards to read them. Chat in
the **Partner** tab reaches your partner only, the **Opponent** tab both opponents.

- Someone who leaves or loses their connection is played by the computer to the end. A team with nobody left loses.
- To surrender, both partners have to agree: one clicks their Deck and chooses Surrender on their turn, and the other's game
  asks **Yes** or **No**. The duel goes on until they answer, and after a No. With a computer partner, or one who left,
  yours alone is enough.
- The clocks are the team's; the total time is twice a normal duel's. If one of you runs out, the team loses.
- Someone who signs out before the duel opens, or whose game never gets there, is replaced by the computer too.
- It gives a duel's BP (not when accounts played from one place face each other) but no win or loss, title or ranking.
  [Destiny Draw](#destiny-draw) works in it when the server has it on.
- Others can watch it (Player Information → Watch Duel), with both teams' hands hidden, and it is in your
  Duel Log (Main Menu → Duel Log → Latest Duel Logs) afterwards if you stayed to the end.
- The computer's characters talk to the other team in the **Opponents** tab; yours says a last word in the **Partner** tab. They
  don't answer what you type, as one you duel alone can.
- A partner who is a person has no cut-ins.

## Chatting

The chat window at the bottom has a tab per place your lines go:

- **A chat room's tab** (Lobby, Free Talk, Trading, Duel Recruiting) and its **TRADE** tab: everyone in that room.
  You join the **Lobby** by yourself when you sign in ("In>>Lobby"); the speech-bubble button at the chat window's top
  left lists the rooms to switch or leave. Out of every room the first tab reads "----" and the game sends nothing you
  type there (Enter does nothing) until you pick one; after you leave, you stay out until your next sign-in.
- **Team**: your team, from anywhere, in a room or not.
- **Trade Partner** in a trade or rental, **Opponent** once you are matched for a duel and during it: that player alone.
- A whisper, `/p NAME message`: that player alone, from anywhere.

In a duel against the computer the chat window gets an **Opponent** tab too (and a **Partner** tab in a tag duel): what
you type there goes to the NPC, not to a player.

## Chat commands

The server answers a few commands **only to you**, in your chat window, so they never reach the room. The game's own
`/h` list has no place for them, and it refuses an unknown `/` command by itself, so send them as a **private message
to the player "Server"**: type `/p Server COMMAND`. The game keeps `/p Server ` in the text box afterwards, so the next
one is just the command. A line in a chat room that starts with `!` and a command's name works too (`!draw5`).
Anything else, such as `!lol`, is ordinary chat.

| Command | What it does |
| --- | --- |
| `help` | Lists these commands. Any word the server doesn't know does the same. |
| `banlist` | Shows your banlist for duels against the computer (and the host's, which Auto Duel uses), and the choices. |
| `banlist NAME` | Chooses it, by name (`unlimited`, `season 16`, any case) or number, as Edit Deck → Change Regulations does. It is kept for your account and applies **at once** to duels against the computer, Edit Deck and Create Duel's default. Auto Duel always uses the host's. |
| `banlist default` | Goes back to the host's banlist. |
| `draw` or `draw5` | Draws 5 random cards from your newest deck (the one you last saved in Edit Deck or picked for a duel; the starter deck before that), to see what an opening hand could look like. `draw 7` draws 7 (up to 10); add part of a deck's name to use another: `draw 5 starter`. |
| `where CARD` | Where a card comes from: which booster packs hold it, a structure deck, Blister's Trade Card, the shop's Rental, the Special Pack an Official Event win earns, or a deck every player starts with. A part of the name is enough (`where red-eyes`); a few cards at most are listed, so be specific. The game's chat filter hides some words as stars (`red-eyes black` arrives as `red-eyes *****`): stars match anything, so `where red-eyes` and `where red-eyes *****` both work. "No normal route" means nothing on the server gives it (only Obelisk, Ra and the three cards no deck may hold). |
| `pack` or `pack NAME` | Every card a booster pack or Special Pack can give, the rarest first, and its price: `pack 12`, `pack beginner`. A long list (a beginner's pack has 155 commons) is given as a count. `pack` alone lists the packs on sale. The same lists are on the Packs page ([website pages](#website-pages)). |
| `deck` or `deck NAME` | Why a deck can't duel: `deck` checks each of your decks against your banlist and the cards you hold (one line each), `deck NAME` lists every problem of one ("Pot of Greed is Forbidden in Season 16.", "Mirror Force: 2 copies, but Season 16 allows 1.", "The Main Deck has 38 cards: it needs 40 to 60.", "You hold 1 Blue-Eyes White Dragon but the deck has 3.", or for a format's list "Chiron the Mage isn't one of OCG 2004-03-01's cards."). Select Deck's "Invalid Deck" and "There are no valid Decks available." never say why; saving a deck that can't duel in Edit Deck also says it in the chat, and so does a deck the server refuses when a duel starts. |
| `recipes` or `recipes NAME` | Lists the theme deck recipes the shop's shelf can't show, or buys one for the structure decks' price: the recipe on Load Deck's Official tab and its cards, as a present you open from the map. |
| `gift PLAYER CARD [x2] [500bp] [: message]` | Sends a player cards of yours, BP or both, online or not: `gift Yugi Kuriboh x2 : for your deck`. It says what would go; `gift yes` within a minute sends it, `gift no` doesn't |
| `tagduel with NAME`, `tagduel against NAME` | Asks a player to a [tag duel with friends](#tag-duels-from-the-chat), as your partner or your opponent. `tagduel yes` or `no` answers, `tagduel start` gives the empty seats to the computer, `tagduel leave` leaves it, and `tagduel` alone shows the teams and who isn't ready. `td` is short for it. |
| `flag` or `flag CODE` | Shows or chooses the country flag other players see next to your name, by its two-letter code: `flag BR` for Brazil, `flag US`, `flag FR`. The game has no setting for it, so it follows your game's language until you choose (Spanish gives Spain's flag). Other players see it at once; your own game shows it from your next login. `flag auto` goes back to your game's language. Only flags the game has can be chosen; your host can also set it. |
| `tag CARD TAG`, `untag CARD [TAG]`, `tags` | Tags one of your cards: `destiny`, `ace`, `trump`, or Edit Deck's `a` to `d` (Tag A–D), several on one card: `tag dark magician ace`. **Ace** is one monster and **Trump** one card: tagging another moves it. `tag CARD` alone says which tags a card has, `untag CARD` takes them all off, `tags` lists every tagged card you own. The server keeps them, so they follow you to another PC; a card you give away loses its tags. In Edit Deck, right-click a card in the Trunk or your deck to tag it there instead: the game's Tag dialog opens with the card's tags ticked, and the card info panel lists a card's tags. In duels your **Ace** plays your character's ace moments (its own summon, its attack line, a surprise when it leaves the field) and your **Trump** its trump card moment, for you and for your opponent, from your next duel on. Your **Destiny** cards are what [Destiny Draw](#destiny-draw) draws, when the host has it on. |
| `hints on` or `hints off` | The duel's chat says what to click ("Click the lit cards one at a time…", "Picked X from the Graveyard…") only when you turn hints on; they are off by default, and an option list's texts and a shown Deck always show. `hints` alone says which you have. The server keeps it for your account and it applies from your next duel. |
| `report PLAYER reason` | Tells the host's staff about a player (cheating, abuse in chat). Use quotes for a name with spaces: `report "Joey Wheeler" spamming the chat`. The reported player is not told. You can send a few an hour. |
| `bug what happened` | Tells the host's staff a duel went wrong (an effect did nothing, a wrong card moved): your last duel is sent with your note, so the staff can play it again exactly as it happened. In a duel against another player you can send it during the duel, on the Opponent tab; after a duel against the computer (whose chat sends nothing), send it on the map, up to two hours later. Say which card and turn: `bug Mirror Force destroyed nothing on turn 4`. It counts towards the same few an hour as `report`. In Singleplayer (or on a server running on your own PC) the answer also gives where the duel's recording is saved on your PC, so you can send it to the developer; **Report a problem** puts it in its report file too. On someone else's server the host keeps it: mention the number in the answer. |

![The chat commands in the game's chat window](../screenshots/chat-commands.png)

## Features and limitations

The main playable features are:

- **Duels:** NPC opponents, Auto Duel, Create Duel, Single and Match Mode, spectating, and the client's choice dialogs
  and animations.
- **Cards and decks:** Edit Deck, official character decks, booster packs, structure decks, trading and rentals; cards the
  game never had (Shooting Quasar Dragon, Ra's Disciple, The Seal of Orichalcos, Divine Serpent Geh and more: your host
  gives them), four Types it never had (Illusion, Creator God, Wyrm and Yokai) and the cards' [anime versions](#anime-card-versions).
- **Community:** chat rooms, whispers, [chat commands](#chat-commands), player search, friends, D-Mail, teams and player-run knockout tournaments.
- **Customization:** avatar settings, card protectors and avatar items bought in the shop.

Each account starts with **5000 BOOSTERPASS Points**. Packs cost 100 BP (the host can set the shop's prices); duels earn 100 for a win, 50 for a draw and
30 for a loss. An open game shows updated points on its next screen. The host can also issue codes,
redeemed through **Main Menu → BOOSTERPASS** (after ten wrong codes you wait a minute for each more; the chat says so). Purchased cards stay on the server; a bought structure deck appears
in Edit Deck's deck list.

A bigger window: the game can be drawn larger and sharp, in its own 4:3 shape (Desktop: [Screen size](launcher.md#screen-size);
Scripts: [`--resolution`](guide.md#higher-resolution)).

Duels between players have clocks: 3 minutes a turn and 10 minutes a duel (or the host's choice in Create Duel), and
running out loses the duel. Your turn clock fills again at the start of each of your turns, and what is left of it is
your time for chains on your opponent's turn: end a turn with less than half of it left and it is topped up to half
(90 seconds of 3 minutes) for your opponent's turn. The duel's total clock is not.

Control changes preserve a monster's counters and current stats. For example, Breaker keeps its Spell Counter
and boosted ATK when Snatch Steal changes its controller.

Cards that count turns show the count on the card: Swords of Revealing Light counts your opponent's turns (it leaves at
the third), and Wave-Motion Cannon counts your Standby Phases (it deals 1000 damage for each when you send it). Final
Countdown shows its count from the Graveyard at the end of each turn, and Gold Sarcophagus shows 1 and then 2 at your
Standby Phases, the second as the card it removed comes back to your hand.

To add a friend, open their Player Information (click them in player search) and press Send Friend Request; they
get a friends icon at the top left, and accepting adds you to each other's lists. Main Menu → Friend List shows all your
friends; the search tab's two-people button shows the ones who are online. Friends are kept by the host's server.
In Create Duel, Opponent's Limits → Friend lets only your friends send you a duel request.

Main Menu → D-Mail sends a friend a message (Write Mail, then the friends button to pick them); they see a mail icon
at the top left, or get it at their next login if they were away.

Main Menu → Team forms a team; its leader invites players from their Player Information. A team has its own chat tab
and D-Mail (Send to Team), and Create Duel's Opponent's Limits → Team takes requests only from your team.

Satellite Plaza holds user events: Create User Event makes a knockout tournament, friends press Participate in its
details, and the host starts it from the duel button's Event Menu in the lobby; the server pairs everyone and each
pair duels, round by round, until one is left.

You can watch a friend's duel: find them in player search (they show as duelling), open Player Information and press
Watch Duel. You see the duel from one player's side with both hands hidden, and go back to the map when it's over.

In Match Mode, a player whose deck has a side deck gets the Card Swap screen between duels: drag cards between the
side deck and the main or extra deck, then press the arrow at the top left to go on. Build a side deck in Edit Deck.

The shop also sells card protectors (200 BP) and avatar items (100 BP): Avatar Settings and the deck editor offer
them once bought. The avatar items are every part the game has that a new player doesn't own already, 326 of them:
hair, eyes, masks, clothes, glasses and 104 duel disks (Battle City, Duel Academy, Yusei's, Luna's, Leo's...).
Avatar Settings is the tent on the right of the map; every player starts with a few hair styles, eyes, clothes, a
duel disk and the BEGINNER DUELIST title.

**Titles** are earned as you play, and a chat line tells you when; wear one in Avatar Settings → Title:

- **NPCs:** a title for losing to each NPC, one for friendship (all three of its levels mastered, the gold stars) and
  a "FAN" title for 10 wins against it; EVERYBODY'S FRIEND for friendship with all of them.
- **Duels:** BRONZE/SILVER/GOLDEN… DUELIST for duels played (10, 50, 100, 300, 1000), SUMMONER for level 7+ summons
  (10, 50, 200), FUSIONIST and TUNER for Fusion and Synchro Summons (5, 25, 100), TRAP ARTIST and SPELLCASTER for
  Traps and Spells activated (20, 100, 500), NEVER SAY DIE for wins after falling to 1000 LP or less (1, 10, 30).
- **Feats:** winning with Exodia, Final Countdown, Vennominaga or Destiny Board, and summoning each Egyptian God Card.
- **Collection and looks:** THE CARD ENTHUSIAST / COLLECTOR / HOARDER for 100, 500 and 1000 different cards from packs
  and trades, THE AFRO KAISER and THE KING OF QUIFFS for wearing that hair.

- **The Stadium's events:** GUNSLINGER, SUPER, ULTRA and ULTIMATE GUNSLINGER for a best win streak of 3, 7, 10 and 15;
  TRIALIST, ULTRA and ULTIMATE TRIALIST for 3, 10 and 30 Duelist Trial wins; EVOLUTION, SUPER, ULTRA and ULTIMATE EVOLUTION for
  30, 100, 300 and 500 stars (Evolution and Ultimate Match together); THE ANNIVERSARIAN for a win in an Anniversary Trial;
  and CHAMPION GUNSLINGER, CHAMPION TRIALIST and EVOUTION CHAMPION for first place of a finished event.
- **Deck recipes from NPCs:** the first time you beat an NPC, its deck's recipe is yours (Load Deck → Official tab; the
  cards are not included). See below.
- **The Championship:** Y.O.C. QUALIFIER (drawn into its bracket), Y.O.C. Q-FINALIST, Y.O.C. S-FINALIST and Y.O.C. FINALIST
  for the rounds you go through (a bye counts), and Y.O.C WINNER for winning it.

Your host can give the special titles (GAME MASTER…).

**The Championship** (the map's Tournament tile) is a single-day knockout your host schedules. While its entries are open the
tile shows it: opening the Tournament tile enters you (your host may ask for a number of duels played first, and tells
you in the chat if you have too few), and the lobby lists everyone who entered, with a countdown to the start. At the
start "Selecting players for entry…" shows, then you are told whether you made it into the bracket (up to 16 players are
drawn at random when more entered; fewer than two entries cancels it and you get a D-Mail). Stay in the lobby: the
Final is 16 seats and four rounds (1st Round, Quarter-Final, Semi-Finals, Final), and where a seat is empty the player
opposite goes through on a bye. Each round's duel starts by itself (pick your deck as for any duel); if you or your
opponent doesn't turn up, the one who is there goes on after a short wait. Your host may also pay BP, sent as a D-Mail;
the Y.O.C. titles come with the rounds. Duel Log lists past Championships.

**The Stadium** (the map's Duelking Titlematch tile) lists your host's official events: Gunslinger (win streak), Duelist
Trial and Anniversary Trial (wins), Evolution and Ultimate Match (stars, played as matches). Pick one to enter its lobby,
press **Ready** and you are paired with another entrant (in the Ultimate Match, if nobody joins you for a while, the computer
plays you instead: one duel that counts as the match); after each duel you are matched again until you press **Not Ready**.
Your score for the event shows in the lobby and the result screen. Every win (a duel, or a match) also earns a **Special
Pack**, up to 10 in one event: five of the promo cards no other pack gives (the Malefic monsters, Dragunity Arma Leyvaten,
the Blackwing and Masked Heroes and more), which arrives as a present you open from the map, with a D-Mail from the Host.
When an event ends your host's prize (BP) arrives as a D-Mail, and Tournament Points (My Profile) add up from the events you played. If an event is played under its own banlist, Ready
says so in the chat, and your deck is checked against it. Main Menu → Leaderboard and the team ranking open
your host's pages with everyone's wins and losses against other players.

### Website pages

The game's links to Konami's old website (the title screen's Official Website, Main Menu → Leaderboard and the team
ranking, BOOSTERPASS's purchase link and User Events) open your host's own pages in your browser. Each page names the
server you joined and has a bar to the others:

- **Home**, **Leaderboard** and **Teams**: everyone's wins and losses against other players.
- **Packs**: every booster pack on sale with every card it can give, by rarity, and the odds of each rarity, so you
  can see a pack's cards before you buy it.
- **BP**: how BOOSTERPASS Points come in on this server (they can't be bought with money), and **Events**: where
  tournaments and official events are on the map.

The address starts with `http://127.0.0.1`: the launcher fetches each page from your server over its secure
connection, so it isn't your own computer's page. These pages work **while your game is open**: once it closes, an old
tab can't load anything and just shows the browser's own error. If the server can't send a page, the launcher shows a
short page saying why (you're not signed in, the game is still signing in, the server didn't answer or took too long).

In the shop, Trade Card swaps cards you don't need for one you want: pick a card from Blister's list (cards from the
first 48 booster packs), then choose 10 of your own cards (or press Auto Select) and confirm. Rented cards and cards
you've lent out can't be given. Rental lends you 5 cards of your choice for 100 BP for 7 days: drag them into the list
and confirm. They count as borrowed, like a rental from a friend, and a new rental from the shop returns the last one.
The shelf of Blister's list has one more pool (the game's own card list) that holds cards no booster pack gives; 10 cards
buy one of them, like the others. Packs rarely (about one pull in twenty) give another artwork of a card than the usual one.
While an Episodes group is on, the shelf has one more pack: the **Anime Collection** (300 BP), the only way to
the anime-only cards (cards from the anime never printed; five a pack, one of them rarer), dealing those of the groups
that are on. With both off it isn't on the shelf. The **Fusion Dimension** pack, first on the shelf after it, holds cards printed after 5D's (Sora's
Frightfurs, Yuri's Predaplants, Zuzu's Melodious, Celina's Lunalights) at a booster pack's price, while **Future Boosters** is on; the
**Synchro Dimension** pack after it holds Yugo's Speedroids, Rin's Windwitches, Gong's Superheavy Samurai, Shinji's
Battlewasps and the Flower Cardians, the **Ritual Dimension** pack Aura's Prediction Princesses, the **ZEXAL Duelists** pack
Kite's Photon and Galaxy, Trey's Chronomaly and Heraldic Beasts, Quattro's Gimmick Puppets, Alito's Battlin' Boxers, Nistro's
Heroic Challengers, Yuma's Gagaga and the other cards that series' duelists played, and the **ARC-V Duelists** and
**VRAINS Duelists** packs theirs.

**Purchase Special Packs** has three packs of this project (200 BP each; the original's were event prizes whose contents are
lost). Each of their rarer cards is a Rare 75% of the time, a Super Rare 18%, an Ultra Rare 6% and a Secret Rare 1%:

- **Random Rare Pack:** five rarer cards, from every card in play.
- **Dragon's Hoard:** four Commons and a rarer card, all Dragons, of every era.
- **New Horizons:** four Commons and a rarer card from ZEXAL, ARC-V and VRAINS, while **Future Boosters** is on.

Dragon's Hoard and New Horizons come with a **bonus booster pack**: after you pick one, the game asks which booster pack
you want with it (one for each you buy). Any on the shelf but the Anime Collection, which costs more than they do; the shop
refuses that one without taking BP and says why in the chat.

The anime-only cards are in none of them. A host can turn the packs off, and the entry is then greyed out.

**More decks:** the 22 theme decks (E-HERO EVOLUTION DECK, DRAGON'S DOMINION, STARDUST RISING, DRAGUNITY STORM and the
others), the two other starter decks (EQUIP TO BEAT DOWN, RESIDENT OF DARKNESS) and 57 decks of NPCs you can't duel have no box art in the game's files, so the
shop can't show them. Whisper `recipes` to the server (`/p Server recipes`) to list them and `recipes NAME` to buy one for
the structure decks' price: you get its recipe (Load Deck's Official tab) and its cards, as a present from the map. Beating an
NPC for the first time gives you the recipe of the deck it played (no cards: build it from yours, or buy cards in the
shop), with a D-Mail from the Host.

To trade cards, open a player's Player Information and press Send Trade Request; once they accept, drag cards from
your trunk into your half of the table, press Ready to Trade., and answer Yes to "Execute Trade?". A deck that used a
card you traded away no longer counts as valid until you edit it.
Changing either offer withdraws both players' approvals: both must press Ready to Trade. and confirm the new offer.
Existing accounts and accounts made through `add-account` can trade and rent cards too; their collection follows the player.

To give cards or BP away, open a player's Player Information and press **Send a Present**. Click cards of yours to add
them (click a line of the present to take one out), add BP with the buttons or by typing the amount, and a message,
press Send, and confirm: a present can't be taken back. The screen shows how much BP you have and how much you keep, and never
goes past it. It is theirs at once, with a D-Mail from you, and the game shows it the next time they come to the map. You can give
up to 20 cards and 2,000 BP a day. In the chat, `gift` does the same and also reaches players who are away.

To lend cards, open a player's Player Information and press Send Rental Request. Once they accept, the lender sets the
conditions (a term of 1, 3, 7 or 14 days, and Free) and double-clicks cards from their trunk into the list, then presses
Confirm; the borrower answers "Borrow these cards?" and the cards join their trunk (marked as borrowed, so they can be
put in decks but not traded) while the lender's copies are out of theirs. When the term is over the cards are back with
their owner, even across a server restart (they are kept in the SQLite rentals document). Both players'
Main Menu → Rental Card List shows what they lent and borrowed. To give cards back before the term ends, the borrower
selects the rental on its **Borrowed** tab and presses the round-arrow Return button under the list ("Return these
cards now."): the row greys out and the cards are back with their owner at once. There is no confirmation, so pick the
row first. This works for shop rentals too. A deck that used a borrowed card is no longer valid once the rental ends.

Limitations: this is a beta. Computer opponents think through their turn and yours, but only plan around the
cards you show (and the heroes, Yugi, Jaden and Yusei, always draw the card they need).
The client has its original card pool and UI. Some reply fields remain inferred rather than confirmed against Konami's server; [the guesses](guesses.md) list those choices
and the remaining live checks, including play from separate friends' machines with the new launcher.
