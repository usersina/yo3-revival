# Changelog

Beta: expect bugs, and please [report them](https://github.com/usersina/yo3-revival/issues/new/choose). The beta starts
at v0.1.0; v0.0.1 to v0.0.26 were the alpha (published as "pre-alpha").

Each section is a release. To release, rename the "Unreleased" section at the top to the next version
(`## vX.Y.Z (date)`), set the same workspace version in `Cargo.toml`, and push to `main`: the release workflow builds
the bundles, publishes the version and container images, then updates the configured VPS automatically. After a healthy
deployment, only the newest two beta releases and their images remain on GitHub; the alpha releases (v0.0.x), Git tags
and this history stay. A push
whose newest version is already released skips the server release but can deliver compatible dashboard changes.

Older entries describe their release at the time. For current setup, use the [README](README.md) and
[graphical setup guide](docs/launcher.md). Releases through v0.0.3 predate the graphical launcher and TLS login.

## v0.1.91 (2027-01-02)

- **Kite's Photon and Galaxy, and Trey's Chronomaly**: 57 printed cards, led by Galaxy-Eyes Photon Dragon, with Galaxy
  Soldier, Galaxy Knight, Photon Emperor, Chronomaly Nebra Disk and the rest. They play with Future Boosters on and are in
  the ZEXAL Duelists pack. Their Xyz Monsters are left out: the game can't show them. With Future Episodes on they bring
  seven anime cards along: Galaxy Rebirth, Galaxy Shockwave, Chronomaly Resonance, Palenque Sarcophagus, Heart of Stone,
  Thunder Pot and Orichalcum Mirage.
- **Cathy's cats, and Trey's and Mizar's cards**: 26 more of ZEXAL's anime cards, among them Stray Cat, Monster Cat, Cat
  World, Stonehenge Shield, Final Prophecy, Damage Alteration and Dragon King's Demise. They play with Future Episodes on.
- **Five more ZEXAL decks' monsters**: Quattro's Gimmick Puppets, Alito's Battlin' Boxers, Nistro's Heroic Challengers, Yuma's
  Gagaga and the Heraldic Beasts, with D.D. Jet Iron and Coach Captain Bearman: 58 printed cards. They play with Future
  Boosters on and are in the ZEXAL Duelists pack.
- **The rest of ZEXAL's anime cards**: 226 more, among them Unsinkable Titanica, Indestructible Airship Hindenkraft,
  Electromagnetic Magnedragon, the Junk Robots, the Debuggers, Tomato Paradise and Numeron Spell Revision. They play with
  Future Episodes on and are in the Anime Collection pack. Cards about Xyz Monsters are left out.
- **Revival Season** limits four of them to one copy: Space Ration, Split Defender, Shining Reborn and Traitor Fog.
- **A rare frozen duel is fixed.** A borrowed monster going back to a full field could stop the duel for good when a card
  like Sacred Arrow was in someone's deck. It is now destroyed, as the rules say, and the duel goes on.

## v0.1.90 (2027-01-01)

- **The windows we added speak your game's language.** Import, Export and Problems, the tag duel list and lobby, Send a
  Present, deleting a player, the map's notes and Enemy Controller's pad are in Japanese, German, French, Italian, Spanish
  and Korean. Two people in one lobby each read it in their own. The translations are by a machine: tell us when one
  sounds wrong. Chat commands are still in English.
- In the tag duel lobby, computer players have the name your game's language gives them.
- The chain question's hint is no longer cut short in German.

## v0.1.89 (2027-01-01)

- **Import and Export:** after typing a folder that doesn't exist, a folder in the list opens again when you press it.
- Leaving Edit Deck while your deck is still being checked no longer leaves Import, Export and Problems stuck ("That didn't work") until you restart the game.
- Files from a Mac show their accents in the list (é, not a box), and a file ending in `.YDK` opens too.
- Stopping an import of several decks no longer leaves one without its name in the results.
- **Import** and **Problems** name cards in your game's language.

## v0.1.88 (2027-01-01)

- **Import shows your PC's folders.** Go to where your `.ydk` files are, search, or paste a folder or a `ydke://` link into the
  path box. Choosing a deck shows what is in it before you import it. No other program is needed.
- **Import several decks at once.** Tick as many as you like; each is saved, and a list says what each one still needs. When
  your fifty are full it stops and says so.
- **An imported deck is yours to look at first.** It opens in Edit Deck unsaved, and the game's own Save keeps it, with the
  name ready. Tick **Save to my decks** to have it saved at once, as before. Rename is gone: Save does it.
- **More deck files can be read:** ones saved as UTF-16 by Notepad or with old line ends, and names from a Mac, whose accents
  came apart and made a second deck of the same name.
- **Problems, a new button in Edit Deck,** lists what keeps the open deck from dueling: the cards you don't own and where to
  get them, too many copies, too few cards. It shows each card and takes cards out, one or all.
- **Export saves where you choose,** under the name you choose, also with changes you haven't saved. Ctrl+C, Ctrl+X and
  Ctrl+V work in these windows.
- **Tag duels: your partner watches rock-paper-scissors live.** They see each throw as it happens, draws too, and who chooses
  who goes first, with the same countdown. Before, they waited and got it all at once at the end.
- **Deleting a player in the game asks you to type their name**, not a password. Started from YO3 Revival, the game had no
  password to compare with: your real one was refused and an empty box accepted.
- **Exporting a deck never replaces another one unasked**, however many decks the folder has. Past 2,000 files it could.
- **A file that is no deck is refused on import.** One with thousands of numbers could be kept while the game said the server
  didn't answer, and held up everyone else on the server.

## v0.1.87 (2026-12-31)

- **Import, Export and Rename are in Edit Deck now.** Import lists the decks of your EDOPro (with a search) or takes a copied
  `ydke://` link, and the deck opens at once. Export saves the open deck for EDOPro or copies its link. The launcher's deck
  lists are gone; Settings → Game has the EDOPro folder, found by itself. Your banlists stay in the launcher.
- **Any deck name works.** Characters a file can't have become spaces, long names are cut, a taken name gets "(2)": when
  importing, renaming and saving alike.
- **Importing a deck with a very long name twice no longer freezes the server.**
- **An imported deck that can't duel says why at once**, and a deck too big for the game is refused instead of cut.
- **Saving more than fifty decks tells you** which one the server no longer keeps, in the chat.
- **No more crash when you press OK quickly on Select Deck** as a tag duel against the computer starts. The game closed if
  you pressed it before it was pressed for you.
- **Select Deck no longer flashes by as a tag duel starts.** You chose your deck in the lobby, so the game goes straight to
  rock-paper-scissors, a little sooner than before.
- **Leaving a tag duel at Kaiba Corporation no longer leaves the second opponent behind.** After the Back arrow, that
  character could stand in the scene of your next duels.
- **Card lists no longer open with everything selected.** When a card let you take every card on offer (Ra's Disciple,
  Nimble Momonga or Soul Charge with two or three left, Pot of Avarice with exactly five monsters), all of them came
  numbered and none could be left out. Now nothing is selected: click the ones you want, and right-click to finish with
  fewer where the card allows it.
- **Hosts: delete one player of an account** in the dashboard (the account's page), with everything kept for them. The
  account, its BP and its other players stay; an account keeps at least one player.
- **Player names are letters and digits everywhere**, as the game asks when you make one. The dashboard also took names the
  game can't use: such a player lost their decks or could not be picked. A player who has one keeps it until you rename them.
- **Deleting a player in the game** (Select Player) now removes everything kept for them: duel records, event scores,
  Championship entries, card tags and duel logs stayed before.
- **Renaming your own player** in your server's page no longer confuses YO3 Revival's banlists and friends online.
- **Hosts: a renamed player has the new name everywhere.** Friend lists, teams, D-Mail, rentals, events and rankings kept
  the old one.
- Putting six or more cards back on the Deck in an order (Multiple Destruction) says to select them in order; it said to
  drag them, which works with up to five.

## v0.1.86 (2026-12-31)

- **No more crash at Next after a duel.** v0.1.85 could close the game as any duel ended, whether alone, in a tag duel or
  one against two. The duel's result was already saved.
- **Open tag duels show up for your friends.** Someone who was already in a lobby of their own (after a duel, or by clicking
  the Tag Duel hexagon) saw "1 open" but could not get to it without an invitation. The hexagon and Duel → Tag Duel now show
  the list first, with **Join**, and making a new tag duel opens the lobby you already lead.
- **A tag duel no longer shows characters of the one before**: portraits, rock-paper-scissors and the cut-ins.

## v0.1.85 (2026-12-30)

- **No more crash when you click while a duel loads.** From the second duel of a session on, a click before the field was ready
  could close the game (since v0.1.83, any opponent).

## v0.1.84 (2026-12-30)

- **Decks show all their cards in the Tag Duel lobby.** With about 400 different cards across your decks, Select Deck there
  left cards out of the last ones in the list (a 40-card deck showed 29). Only the picture was short: duels had every card.
  Its Side Deck number also showed 1 for 15.
- **All your decks from the first start on a PC**, instead of the starter deck alone until the second.
- **A deck changed on another PC replaces this one's old copy** at your next PLAY, unless you changed it here too. The old
  copy is kept in `replaced-decks`.
- **Saving a deck into EDOPro's folder says which cards your EDOPro is too old to know**: it opens the deck without them and
  says nothing. The second prints of Dark Magician and Polymerization are exported too.
- Effects that let you add a card to your hand or do something else with it (The True Name and many more) now ask with
  words on both buttons, not with two copies of the card.
- **See Details shows on Graveyards and banished cards on your own turn too** when you point at them. There they opened on a
  click only, with nothing to say so. They light up only when you can use something from them.
- The attack swords go as soon as an effect is activated, so none hang over monsters Tributed for it.

## v0.1.83 (2026-12-29)

- **See Details at any time.** Point at a Graveyard, banished cards or your Extra Deck, on anyone's turn, and click **See
  Details** to look through the cards and read them. In a tag duel it works on your partner's Extra Deck too, unless the host hid
  partners' cards. The duel plays on around the list, which closes by itself when it is your move.
- **Edit Deck from the tag lobby** shows card texts again, and your open lobby no longer disappears from the
  others' list while you are there.

## v0.1.82 (2026-12-28)

- **NPC luck.** Yugi, Yami Yugi, Jaden, Yusei, Ishizu, Sartorius and Z-one can call the top card, get favourable
  tosses and rolls, and find the cards their effects need. Shooting Star Dragon can only reveal Tuners still in the
  Deck. Joey gets a helping hand with coins and dice, and can still miss. Carly glimpses how they will land but can't
  change it, and now plays Cup of Ace. Hosts can turn **NPC luck** off under House rules.
- **Everyone else gambles for real.** The computer used to know how every coin, die and random pick would come out before
  it chose. Now Kaiba, Bandit Keith and the rest weigh the odds and take the risk.
- **Signature plays.** Look out for Yami Yugi naming a card to call Slifer, Yusei counting Shooting Star Dragon's
  Tuners and Joey celebrating a six. Their decks and titles change with the level and card pool, as do Yugi Muto's
  comeback cards and Jaden's HERO plays. The original recipe prizes stay the same.

## v0.1.81 (2026-12-28)

- **In a tag duel you see your partner's hand** while they play, and a click on their Extra Deck lists its cards. Your partner sees
  yours too; the opponents never do. The host can turn this off in the lobby, with the eye at the top.
- **You see the swords in everyone's Battle Phase,** not only yours: over the monsters your opponent, or your tag partner, can still
  attack with. The computer waits a moment before it attacks, so you have time to see them.
- **The computer's decks are called what they are.** Many kept the name of the deck they had in 2011 (Kaiba's Blue-Eyes deck was
  "The Reign of Obelisk"). The name now follows your Card pool settings, as the deck does; press Play again after changing them.
- **The Graveyard keeps its order.** Cards no longer jump to the top of the pile one after another when something there can be used.
- **Nothing in a pile activates by surprise.** Clicking a lit Graveyard, banished pile or Deck opens a list of the cards you can use,
  even if there is only one, so you can hover it and read it first. Right-click goes back.
- Settings → Singleplayer → Card pool says what **Game's era** and **Legacy** really hold: the Duel Monsters, GX and 5D's decks with
  their newer support, not only cards printed back then.
- **Card pictures** download three at a time, so a first download takes about a third of the time, and the bar shows the speed. The
  launcher also says its real size now: about 200 MB, not 16.
- **The Seal of Orichalcos** survives one attempt to destroy it each turn, whatever it is. Your opponent activating another Field
  Spell counts as one: that Field Spell is destroyed instead. A second attempt that turn destroys the Seal. Its card text says so.
- **Spell Books from the Pot** can be activated while your opponent can't draw (Orichalcos Gigas): whoever can draw does.
- When the game asks whether to activate a card, the window at the top says **what each lit card would do** before you click, such as
  "Shooting Star Dragon: Negate attack".
- In a tag duel, when your partner wants to **surrender**, your game asks you Yes or No instead of only saying it in the chat.
- The tag duel's deck list shows a deck that can't be used, in red with the reason ("The Main Deck has 39 cards"), instead of hiding it.
- In a tag duel, the small portrait of the **opponent who waits** could be someone from an earlier duel (Dartz instead of Yami Yugi).
- When a Field Spell leaves and the other player's is still face-up, the field shows that one instead of the plain board.

## v0.1.80 (2026-12-27)

- **Open to LAN** is the new name of Open to friends, and it is simpler: one **Network** list says where friends join from (all your
  networks, only your VPN, or the internet) instead of two address settings. You can change it while your server is open. Kick, Ban
  and your server's name moved to your server's page: click the friends online to get there.
- **Your server's options are now all in one place, its page in the browser** (**Manage your server**, on the main screen and in
  Settings, under Singleplayer): Destiny Draw, the revival rule, face-up Defense summons, debug duels, Unlock all cards, Back up now
  and the NPCs' language model. What you had set is kept. The launcher keeps the card pool, the banlist, your decks, Restore and Reset.
- **The dashboard can keep several language models** for NPCs and switch between them: pick, add, copy or remove one, search a
  service's models, and see why one stopped answering. Hosted servers get this too.
- **Unlock all cards in the dashboard**, under Settings, Cards, for admins.
- **Fixed:** the banlist or server name you set on your server's page went back to the launcher's own choice at the next start.
  Your server now keeps them, and the launcher shows and changes the same ones. What you had chosen in the launcher is kept.
- **Fixed:** changing an option in the launcher while your server was stopped could put a banlist you added yourself back to Revival
  Season.
- Banlists you added to your own server can be picked in Settings, under Singleplayer.
- **Reset** says that your server's settings start again too; that now includes the banlist.

## v0.1.79 (2026-12-27)

- **Manage your server from your browser.** A new link in Singleplayer opens your own server's page, already signed in: give cards and
  BP, make codes and events, look after backups and change any setting. Only your PC can open it, even while your server is
  open to friends.
- **A nicer dashboard.** Settings are changed right where they are, with plain names and explanations; the menu is grouped, every
  page has its icon, and fewer steps ask you to confirm twice. It works better on a phone too.
- **See your news as players will.** News & maintenance shows your announcements as you write them, in the launcher or in the game,
  and the countdown players get before maintenance. Below is a history of everything you posted; open an old post to use it again.
- **Fixed:** the game's Information list showed the news upside down, the first entry at the bottom. It now follows the launcher's
  order, with planned maintenance on top.
- **For hosts:** the bundles now include the dashboard's pages, so `dashboard_port` in `server.toml` and an SSH tunnel are enough
  to use it without nginx.

## v0.1.78 (2026-12-26)

- **Watch tag duels.** Find someone who is in one, open their Player Information and press Watch Duel, as for any duel. Both teams'
  hands stay hidden.
- **Tag duels leave a replay.** A tag duel with other people is in your Duel Log afterwards, with both partners taking turns.
- **Computer players talk in your tag duels.** The characters you play against greet you, comment and have the last word, in the
  Opponents tab. Your own computer partner says something at the end.
- **Everyone has their face in tag duels.** When you watch a tag duel or play its replay, partners who are people show
  their own avatar.
- **NPCs think with less of your PC.** The same moves, worked out about three times faster, which helps most on slow PCs and
  busy servers.
- **NPCs stop throwing cards away in tag duels.** They only counted their partner's hand after the turn passed, so every card they
  played looked free, and they Set Spells such as Polymerization for nothing.
- **Auto Duel always finds the match.** When two players pressed it at the same moment, one could be left on "Waiting for
  opponent" while the other went into the duel.
- **Online duels answer a little sooner.** Small messages leave at once instead of waiting for the one before to arrive.
- **One duel can't slow the others.** While a computer thought in one duel, every other duel on the server had its clock
  held up.

## v0.1.77 (2026-12-25)

- **NPCs take a win that is on the field.** One with a monster that can attack directly (Jinzo #7, Spell Striker) sent its
  strongest monster into yours instead, even when the direct attack ended the duel.
- **NPCs keep Scapegoat for when they need it.** They counted each Token as a whole card, so Scapegoat went off at the first
  chance, and they could not Summon that turn.
- **NPCs hold their Traps and Quick-Play Spells.** They used to activate whatever helped a little in your Draw Phase (Metal
  Reflect Slime, Book of Moon, Ring of Destruction). Now they wait for your attack or the end of your turn when that is as good,
  and they Set the Trap that would stop your attack first.
- **NPCs no longer waste cards on themselves.** With nothing on your field, Kaiba used Shrink on his own monster and Heavy
  Storm on his own Set cards. They hold on to such cards now.

## v0.1.76 (2026-12-25)

- **The Linux launcher opens on more systems**: Ubuntu 22.04 and 24.04, Debian 12, Linux Mint 21 and later. It used to close
  at once with "GLIBC_2.43 not found". The Linux server download starts on Ubuntu 22.04 and Debian 12 too.
- **"There are no valid Decks available." says why, in the box itself.** It names your newest deck (two when they fit)
  with what is wrong ("Giant Orc is Forbidden in Season 16.") and how many more there are. Until now the reasons were only
  lines in the chat window. `!deck` in the chat still lists every deck.
- **Send a Present looks like the rest of the game**: its own windows, buttons, lists and scroll bars. **BP is clearer too:** the
  screen shows how much you have and how much you keep, you can type the amount, and it stops at what you have (or at the
  day's 2,000).
- **Play on Windows no longer stops for minutes after a card picture changes.** Thousands of cards without a picture were
  separate copies (about 280 MB) that Windows read again each time; they now share a few files.
- **Someone else's wrong passwords no longer keep you out.** Anyone could make your account wait up to 15 minutes by typing
  wrong passwords for it. Now only the network they come from waits.
- **The game's website links (Leaderboard, Official Website, …) no longer carry your game's secret** into the browser's
  address and history.
- For hosts: `connections-per-account` (32) caps what one account may hold open, and guessing BOOSTERPASS codes slows down
  after ten wrong ones.
- When the game crashes, the launcher says so. It used to say that YO3 Revival's files needed repair.
- The card name search's **Aa** switch matches the reset button beside it.
- The launcher's scroll bars no longer cover the ends of lines in What's new and the bell's list.

## v0.1.75 (2026-12-25)

- **The first Play on a new PC no longer prepares the new cards twice.** The launcher made the game's files for a server
  without Revival Season, so the first Play made them all again while you waited (about two minutes on a slow PC).
- **PLAY always answers on Windows.** With the pointer left where it was while the game opened and closed over the launcher,
  clicks did nothing until the mouse moved.
- **The first duel on a slow Windows PC no longer ends in a draw.** Before the first duel after each start, the server
  read all of the card scripts to label the duel's recording, and the duel waited: seconds on most PCs, but past two minutes on
  a slow one with an antivirus, where it then ended at once. Duels now start without waiting for it.
- **Play no longer waits minutes while card pictures download.** Each Play first made the small versions of all new pictures
  and copied them: up to four minutes on a slow Windows PC in the first evening. They are now made as they arrive.
- **The launcher is quieter while it downloads card pictures.** After a first setup it redrew its window for every picture,
  also while you played.
- **The tag duel lobby's title stays clear.** New mail and other notices covered it; they now stand right of Back.

## v0.1.74 (2026-12-24)

- **Blister sells Special Packs again.** Purchase Special Packs, greyed out until now, has three packs of our own at 200 BP
  each: the **Random Rare Pack** (five cards, all Rare or better), **Dragon's Hoard** (Dragons of every era) and **New
  Horizons** (cards from ZEXAL, ARC-V and VRAINS, while the server has Future Boosters on). Each shows its odds in the
  shop, and `pack` and `where` in the chat know them. With Dragon's Hoard and New Horizons comes a **bonus**: a booster
  pack you choose, any but the Anime Collection. Hosts: `special-packs` turns them off, `special-pack-cost` sets the price.
- **Send a Present.** Click a player's name, then **Send a Present** in their Player Information: pick cards of yours, add BP and
  a message, and confirm. They get a D-Mail and open it from the map. `gift` in the chat does the same, also for a friend who
  is away. Up to 20 cards and 2,000 BP a day, not between accounts played from one place. Hosts: `presents` turns them off.
- **Tag duels with friends, in a lobby of their own.** Open it from the map's Tag Duel hexagon or from Duel → Tag Duel, which
  lists the open ones. Everyone sees the four seats: click an empty one to move there, or a player to ask them to swap.
  The host adds computers, sets their level by clicking their stars, takes them out again, and invites players
  with Invite to Tag Duel in their Player Information. When everyone is ready the duel starts, and you all come back to the
  lobby after it. Two people, three or four can play. The chat's `!tagduel` does it too. The start, rock-paper-scissors, the intro
  and the result name both duelists of a team, and every player is shown with their own avatar.
- **Tag duel screens in the game's own style.** The lobby, the list of open tag duels, invitations and the map's notes use the
  game's windows, buttons and lettering. The list shows each duel's duelists, turn time and banlist, and the host picks a
  banlist in Edit Deck's own Change Regulations window, with its cards.
- **In a tag duel a small bubble shows who is thinking**, under their portrait beside the waiting partner's picture, instead of
  "Now Thinking". Clocks also stop the moment a duel ends, in every duel between players.
- **One against two.** Leave a seat empty and one duelist takes on a team, with twice the Life Points.
- In a tag duel among people you see your own hand, never your partner's, and talk in the Partner and Opponents tabs. Someone who leaves is played
  by the computer. It gives BP and leaves your record and ranking as they are.
- **Destiny Draw in tag duels with friends.** With the setting on, each of you has your own, once per duel: your own Destiny
  cards, at your own turns. The three others see only the card's back.
- **Fixed: Destiny Draw in a tag duel against computers** looked in your partner's Deck instead of yours when your team went
  second.
- **Fixed: a game opened directly just as your own server was stopping** could be refused at sign-in, although the server had
  started again.
- **Destiny Draw has its moment.** The duel darkens, your card rises in a gold glow and turns over, then goes to your hand. Your
  opponent sees only its back. A click skips it, and Settings → Game → Destiny Draw animation turns it off.
- **A tag duel started from the chat names its banlist in the lobby.** It said "No banlist" there, and was played with the server's.

## v0.1.73 (2026-12-23)

- **Fixed: cards that keep the opponent's hand revealed showed nothing** (#150). With The Eye of Truth, Mind Scan or a
  card like them, the opponent's hand stays face up for as long as the effect lasts, and pointing at a card reads it.
  With Mind Scan you can also point at the opponent's Set cards to see what they are.
- **Fixed: a second game could take away the first one's new cards.** Starting another game on a server with other cards
  removed the files of the game already running. Each game now keeps its own until you close it.
- **Damaged card files are repaired.** When a file of the new cards is missing or incomplete (an antivirus removed it, for
  example), the launcher makes them again at the next start. The first Play after this update prepares them once more.
- **An invite link asks before it adds a server.** A link can carry any name, so the launcher now shows the server's name
  and address first. Servers that aren't official show their address above the sign-in, and can't copy the official ★.
- **Fixed:** an invite link with a long server name could lose its invite code when pasted.

## v0.1.72 (2026-12-23)

- **Fixed: the game closed by itself in Edit Deck, Load Deck or when picking a deck for a duel** (#151, #152). The game had
  room for 8,192 cards in its own tables and the newest cards went past that, so a deck with certain cards in it broke
  the game. It has room for all of them now.
- **Card switches**: Anime cards and More Cards become five switches in Settings → Singleplayer (and five settings for
  hosts). The cards the game never had come in four groups: **Legacy Boosters** and **Future Boosters** (printed cards,
  up to 5D's and from ZEXAL on) and **Legacy Episodes** and **Future Episodes** (cards only seen in the anime). **Anime
  Effects** plays the game's own cards as they were in the anime. Presets set them in one click: **2011 game**,
  **Printed cards**, **Game's era**, **Everything**, and **Custom**, which puts back your own mix. A card of a group
  that's off stays in your trunk but is Forbidden, NPCs play other cards in its place (and keep to the banlist, which is
  stricter in the 2011 game; a character built on newer cards, such as Antinomy or Aigami, has a deck of its own for it), and the shop's packs deal only the cards in play. A new server starts as the 2011 game; a server you already had keeps the cards it played.
- **ZEXAL's anime cards begin**: 37 cards from Yuma Tsukumo's duels in the anime, among them Gagaga Guardian, Revenge
  Attack, Double Tension, Flip Flap, Three Card Summon, Plus Star 123 and the Statues of Dark Magician and Dark Magician
  Girl. Like every anime-only card from ZEXAL on they play with Future Episodes on, and they are in the Anime Collection pack. The cards
  that need Xyz Monsters stay out. They use card ids below the game's own range, which only launchers since v0.1.67
  read: update your launcher (this release already asks for it).
- **More of ZEXAL**: 48 cards from Reginald Kastle's and Yuma's duels, among them Shark Splash, Hide and Shark, Tri-Slice,
  Deep Sea Attack, Break Stream, Battle Rush, Courageous Heart and Fish Spawn with its Tokens.
- **Kite's and Vector's cards**: 35 more of ZEXAL's anime cards, among them Photon World, Photon Specter, Galaxy Burst,
  Photon Wind, Damage Pot, Evil 1 and the Umbral Horror cards. The Photon cards work with Photon Thrasher.
- **Dartz, redone from the anime's drawings.** His coat opens at the hips and sweeps back, his clothes and hair have proper
  folds, shadows and ink lines, he stands as tall as the game's own duelists, and his duel faces smirk, snarl and gasp
  instead of tearing his mouth. His shoulder pieces, sleeves, cuffs, collar, boots and pendant are new and drawn clean, his duel
  disk is sharp, and in motion his clothes hold: no leg through the coat, no gap at the shoulder, no pinched elbow. The card he
  draws sits between his fingers, and there is no gap between his hair and his face when he turns. His portrait and duel
  faces are close up and turned to you, like the game's own.
- **Fixed**: with an Episodes group on and Anime Effects off, every duel's chat told you to restart the game although
  nothing had changed.
- **A damaged deck file no longer stops the game from starting**: the launcher moves it to a `damaged-decks` folder beside
  your decks and says so in its log.
- **If the game does close by itself, the log now says where it was**, so a problem report is enough to look into it.
- **Fixed**: short opponents such as Noah, Weevil, Blair and Rex stood too low in the duel's close-ups, and when they took damage only the top of their
  head was in the picture. The camera now comes down to them.
- **Fixed**: the anime Score the Melodious Diva could stop a duel when a Spell such as Medicine Eater lay in your
  Graveyard.

## v0.1.71 (2026-12-21)

- **New cards** (#144): Power of the Guardians, Spirit of the Fall Wind and Diana the Light Spirit.
- **Zuzu's Melodious**: 22 cards from the ARC-V anime's Fusion deck, every Melodious Diva, Songstress and Maestra that
  plays without Pendulum or Link, with Ostinato, Fortissimo and 1st Movement Solo. They are in the Fusion Dimension pack
  with the Frightfurs and Predaplants. Revival Season allows one Ostinato.
- **Yugo's Speedroids and Rin's Windwitches**: 50 cards from the ARC-V anime's Synchro decks, every Speedroid,
  Hi-Speedroid and Windwitch that plays without Pendulum or Link, with Clear Wing Synchro Dragon of the Four Heavenly
  Dragons, Crystal Wing Synchro Dragon and their Spells and Traps. They are in a new pack, the **Synchro Dimension**.
  Revival Season allows one Speedroid Terrortop and one Hi-Speedroid Kitedrake.
- **Gong's Superheavy Samurai**: 39 cards, every Superheavy Samurai that plays without Pendulum or Link, with the Soul
  monsters that equip themselves and the Synchro Monsters up to Steam Train King. They join the Speedroids and
  Windwitches in the Synchro Dimension pack.
- **Shinji's Battlewasps**: 16 cards, the Insects that swarm the field for Synchro Summons, with their Spells and Trap,
  up to Ballista the Armageddon and Grand Partisan the Revolution. They are in the Synchro Dimension pack too.
- **Aura's Prediction Princesses**: 10 cards, the Flip monsters, Prediction Princess Tarotrei and its two Ritual Spells,
  in a new pack, the **Ritual Dimension**. Tarotreith is left out: the game can't show a Ritual Monster of its kind.
- **ZEXAL's other printed cards**: 178 monsters, Spells and Traps that ZEXAL's duelists played outside a deck of their
  own, from Night Express Knight and Schwarzschild Limit Dragon to the Bounzers, Butterspies and Crashbugs, in a new
  pack, **ZEXAL Duelists**. Cards that only work with Photon, Utopia, Chronomaly or Gagaga are left out.
- **ARC-V's other printed cards**: 86 more, from the Yosenju, the Aquaactresses, the new Goyo and the Star Fusions
  (Idaten, Shura, Raijin) to Quaking, Storming and Blazing Mirror Force, in a new pack, **ARC-V Duelists**. Cards that
  only work with Performapal, Raidraptor, Dark Contract or Spellbook are left out.
- **VRAINS' other printed cards**: 42 more, from the Fairy Tails, Checksum and Defrag Dragon to Red Reboot, Evenly
  Matched and Heavy Storm Duster, in a new pack, **VRAINS Duelists**. Cards that only work with Rokket, Tindangle,
  Salamangreat or other later decks, or with Cyberse monsters, are left out.
- **The Flower Cardians**: 23 cards, the hanafuda monsters that draw, show and summon each other, up to Flower Cardian
  Lightflare, with Super Koi Koi, Flower Gathering, Flower Stacking, Recardination, Super All In! and Fraud Freeze. They
  are in the Synchro Dimension pack.
- **Celina's Lunalights**: 22 cards, the Beast-Warriors that search, revive and fuse each other, from Gold Leo and
  Silver Hound to Lunalight Leo Dancer and Liger Dancer, with Lunalight Fusion and their Spells and Traps. They are in
  the Fusion Dimension pack. Lunalight Wolf and Tiger are left out: the game can't show Pendulum Monsters.
- **Transaction Rollback's anime version** no longer stops the duel when another Transaction Rollback is in the
  Graveyard it looks at.
- **Dimension Trap (anime)** no longer stops the duel when its cost banishes the only monster the copied Trap could
  target (Meteor Wave's Synchro Monster): the copy ends without an effect.
- **Naming a card (The True Name)**: the Aa button now lights up for the exact name search, as in code editors, and
  stays unlit for the default search by name or effect in any order.

## v0.1.70 (2026-12-20)

- **Kaiba Corporation's list of characters**: scrolling it fast with the mouse wheel no longer makes every name
  disappear (#147).
- **The True Name**: in Japanese and Korean, the card list's ATK and DEF are no longer cut off at the bottom.

## v0.1.69 (2026-12-20)

- **More Cards setting (for hosts)**: `set more-cards off` keeps the cards the game never had out of duels. They stay
  in trunks and decks, show as Forbidden in Edit Deck, and a deck with one is refused with a line naming the card. On
  by default, so nothing changes until a host turns it off. Anime cards built on those cards (D - Boost, the alchemy
  cards) go with them, and Revival Season puts back its limits from before the added support. NPCs and official decks
  play versions with the game's own cards in their place; the few built mostly on them sit out until it's back on.
  Blister's packs of those cards leave the shop meanwhile, and the Anime Collection stops dealing the anime cards built
  on them. In Desktop it is Settings → Singleplayer → More Cards, under Anime cards.
- **More in Edit Deck**: cards the game never had now say so with a More pill beside their tags, in the card panel and
  on the deck's cards, and Filter by Tag has a More button to list just them.

- **Card Advance**: no more empty number window first. It looks at the most cards it can (5) and goes straight to
  ordering them, and the ordering window now says in one line that you drag the cards and which one ends up on top
  (or, for cards going to the bottom of the Deck, which ends up lowest). Its Confirm is the game's own button.
- **Naming a card (The True Name)**: the card list now narrows as you type, so the Filter button is gone (Enter still works). A new Aa button left
  of reset turns Fuzzy on or off: on (the default), your words count in any order, in the name or the effect text, and a
  typo in a name is forgiven; off, the name must contain what you typed. The cards' ATK/DEF, shown as boxes before, are
  readable.
- **More time for chains**: in duels between players, ending your turn with less than half of your turn clock left now
  tops it up to half for your opponent's turn, so a long turn no longer loses the duel on the first chain question
  after it. The duel's total clock is unchanged.

## v0.1.68 (2026-12-19)

- **Sora's Frightfurs**: 44 cards from the ARC-V anime's Fusion deck, every Fluffal, Edge Imp and Frightfur that plays
  without Pendulum, with Toy Vendor and Suture Rebirth. Revival Season allows two Frightfur Patchwork and one Frightfur
  Tiger.
- **Yuri's Predaplants**: 35 cards from the ARC-V anime's other Fusion deck, every Predaplant and Predap card that
  plays without Pendulum or Link, with the Starving Venom Fusion Dragons and Thorns of Violet Poison. Revival Season
  allows one Predaprime Fusion.
- **The Fusion Dimension pack**: Blister's sells the Frightfurs and Predaplants in a pack of their own, at a booster
  pack's price, whatever the anime setting. Its picture is the Anime Collection's for now.
- **Put cards in order by dragging them**: when a card asks you to order cards (cards going back on the Deck, chain
  links), drag them into place and press Confirm, instead of clicking them one by one in order.
- **The anime Enemy Controller on a pad**: its commands are pressed on a D-pad with A, B and C (or the arrow keys and
  Z X C), and each combo lights up as you match it.
- Card Advance with one card declared now shows you that card.
- A duel no longer freezes when a Trap Monster (The First Monarch, Embodiment of Apophis) has to go back to a player
  whose Spell & Trap Zones are all full: it is destroyed instead, as a monster with no free Monster Zone is.
- Two duels that stopped with an engine error now go on: the anime Copycat with a Cubic Mandala in the opponent's
  Graveyard, and Pegasus's Spell B with monsters beside the Spells in the Graveyard.
- **The True Name's echo**: with Destiny Draw on, The True Name tells you the top card of your Deck as a riddle in the
  duel's chat before you name a card ("My deck is echoing Oxxxxxx txx Txxxxxxxx"). The computer always names its own
  right.
- The card name search now says which card asks you to name a card ("The True Name": declare 1 card name.), for every
  card that has you name one.
- **Hosts can tag a player's cards**: `yo3-server tag-card CARD TAG --player NAME` puts Destiny, Ace, Trump or Tag A–D
  on one of their cards as the chat's `tag` does, even with the server stopped (`--off` takes it off).

## v0.1.67 (2026-12-18)

- **A stronger Slifer deck** (Official tab, anime cards on): Ultimate Divine-Beast brings Slifer back from the Graveyard
  when you are attacked, and Divine Evolution makes his effects impossible to negate. It won 57% of its duels against
  the official decks, up from 49%.
- **New Obelisk and Ra decks** (Official tab, anime cards on): both now use Reactor Slime, whose two tokens and itself
  are the three Tributes a God needs. Obelisk keeps Kuriboh's tokens for his effect and Soul Energy MAX!!!; Ra gets
  Ancient Chant's extra Tribute Summon, and Immortal Phoenix to bring him back.

## v0.1.66 (2026-12-18)

- **A quieter duel chat**: the lines that say what to click ("Click the lit cards one at a time…", "Picked X from the
  Graveyard…") no longer fill the chat. Type `hints on` (to Server, or `!hints on`) to have them back; `hints off`
  turns them off again, and it applies from your next duel. The start-of-duel notes are one line now ("Banlist: Revival
  Season · anime versions on."). Lists of options and a shown Deck still appear.
- **Slifer's and Ra's ATK survives Skill Drain**: Ra's ATK (the Tributes' total, or all LP but 1 when Special Summoned) and Slifer's
  (1000 per card in your hand) are the God itself, like a printed ∞: Skill Drain, or any other negation, no longer takes them. Their
  other effects are still negated for the turn. On the field the ATK shows white, as the card's own.
- **NPCs that talk back see the duel**: when a language-model NPC answers what you type, it now knows the table (life
  points, fields, hands, what just happened) and may choose not to answer at all, or just "...", as a real opponent would.
  Your face-down cards and hand stay hidden from it.
- **Tag duels: the partner no longer stands stiffly behind**: your opponents' partner (and yours) no longer stands
  frozen behind the leader in every turn cut-in, and a partner's own cut-in no longer shows a second copy of them behind
  them. After a duel the partner now appears together with their leader on Kaiba Corporation's screen, not alone on a
  black screen first, and Kaiba's character list no longer flashes when a Hall duel starts.
- **Tag duels: the partners have their say when it ends**: when a tag duel is won or lost, both opponents (the leader
  and their partner, in the Opponent tab) and your own partner (in the Partner tab) say their line, not only whoever
  happened to be playing.
- **The Opponent chat tab stays**: in a duel against an NPC or another player, the Opponent tab is checked while you
  duel and put back if it went missing (it could be absent in the second of two duels in a row). The opponent's name
  in a duel between players is red, as an NPC's already was.
- **Huge numbers read right**: an ATK, DEF, LP or damage above 99,999 that isn't infinite shows in thousands ("100k",
  "250k") on the field, in the card panel, in the LP disc and in the damage pop-up, instead of ∞ or 99999. ∞ is kept
  for true infinity. A pop-up between two such LPs no longer vanishes at once.
- **Boss Duel monsters play as they look**: their Level, Type and Attribute stay on the field (a "Level 4 or lower" or
  "Fiend" effect sees them), and Edit Deck lists Don Thousand's Numerronius by its 10,000 ATK.

## v0.1.65 (2026-12-18)

- **The official God decks have anime lists.** With anime cards on, Obelisk, Slifer and The Winged Dragon of Ra on Load Deck's
  Official tab are new decks built on their anime effects. With them off, they are the decks you know.
- **The NPCs play by the banlist**, and their Boss decks are much harder: every level's deck, with anime cards off and
  on, is legal under Revival Season, and each character's Boss runs its archetype at full strength with the newer cards.
- **Seven official decks have anime versions**: with anime cards on, Elemental HERO, Dark Magician, Stardust, Earthbound
  Immortal, Destiny HERO, Red Dragon Archfiend and Zombies show their anime lists on the Official tab.
- **Nine more official decks**, the most famous of the era: Exodia, Toon, Harpie Lady, Chaos, Lightsworn, Gladiator Beast,
  Six Samurai, Monarchs and Zombies, on Load Deck's Official tab.
- **Fiend's Sanctuary is limited to 1** in Revival Season: with anime cards on, its Token can win the duel by itself. A deck
  with more copies needs a change before its next duel.

- **EDOPro's Boss Duel cards are in**, with anime cards on: Darkness's, Pegasus's, Don Thousand's and Z-ONE's boss versions,
  shown with the pictures of the cards they stand for. They are Forbidden in Revival Season, for free duels and your own
  banlists.
- **Fit of Rage, Monster Replace and Silent Swordsman LV0** are new anime cards (Fit of Rage, an Equip Trap, shows as a
  Continuous Trap), and **Quick Summon** plays its anime version with anime cards on.

## v0.1.64 (2026-12-17)

- **Chain on the field.** When you can respond, the cards you can activate light up where they are: click one to activate
  it, or right-click to pass. No more Yes/No and then a list. An effect in the Graveyard lights the pile: a single usable
  card shows on top, and of several a click lists just those. How often the game asks is still your Activation Message
  option.
- **See what you can use without hovering.** On your turn, your Extra Deck, a pile or a hand card glows gold when you can
  Special Summon from it, and a pile glows blue when you can activate an effect there. If a single card in your Graveyard
  is usable, it shows on top of the pile.
- **Card lists say where each card is.** Hand, Deck, Graveyard and the rest are written over each card, blue for yours
  and red for your opponent's, with your hand first, so Red-Eyes Fusion's materials in your hand and your Deck are no longer mixed up.
- **Destiny Draw comes when you need it.** It used to wait for 1000 LP. Now it is offered at your Draw Phase when you have
  1000 LP or less, when the monsters you can see could beat you next turn, or when your opponent has the upper hand (you
  have half your LP or less, they have at least twice yours, and a monster stronger than all of yours). The question says
  which. Still once per duel.
- **One Destiny Draw setting, one rule.** Turning it on is enough, against the computer and against friends
  (`destiny-draw-players` is gone; a host who had it on keeps Destiny Draw on). It always draws one of your cards tagged
  **Destiny**, at random, and no longer lets you pick any card against the computer: tag a few in Edit Deck first. With
  none in your deck, the duel's chat tells you at the start. Your Deck is shuffled before the card goes on top.
- **Importing an EDOPro deck says it clearly.** The notification is one sentence: the deck, its size and how many cards
  were left out. **Show more** opens the list, one part per reason, with the cards under Main, Extra and Side Deck. It
  stays until you dismiss it, and scrolls instead of filling the corner.
- **Every long notification is shortened**, with **Show more**, in the corner and behind the bell.
- **More decks import whole.** Other versions of a card (Pre-Errata, Manga, Goat) come as the card the game has:
  Exchange of the Spirit (Pre-Errata), for one, was an unknown number before. So does a retired number of Card of
  Sanctity. Anime cards that can't come are now named.
- **Twelve cards imported decks asked for**: Peropero Cerperus, Galaxy Cyclone, Elder Entity Norden, PSY-Framelord Omega,
  Odd-Eyes Meteorburst Dragon, Clear Wing Synchro Dragon, Burning Soul and Jar of Avarice; and, with anime cards on,
  Magician's Library, Spell Books from the Pot, Card of Compensation and Heaven's Lost Property. Odd-Eyes Meteorburst
  Dragon can't bring back a Pendulum Monster, as the game has none.
- **Importing a deck on a friend's server names the cards you don't hold correctly.** It listed other cards, or blanks.
- **44 cards that give older decks more to do.** Tributes and Gods: Card Advance, Illusory Snatcher, Eidos the Underworld
  Squire, The True Name, Back to the Front. Extra summons: Tour Guide From the Underworld, Goblindbergh, Tin Goldfish,
  Kagetokage, Photon Thrasher, Fire Hand, Ice Hand. Chaos and Dragons: Lightpulsar Dragon, Darkflare Dragon, Eclipse
  Wyvern, Black Dragon Collapserpent, White Dragon Wyverburster, Dragon Shrine, Return of the Dragon Lords, Divine Dragon
  Lord Felgrand. Synchros: Vulcan the Divine, Coral Dragon, Mist Bird Clausolas, Armades, Beelze, Beelzeus, Azure-Eyes
  Silver Dragon. Rituals: Pre-Preparation of Rites, Sprite's Blessing, Sauravis. Answers: Breakthrough Skill, Infinite
  Impermanence, Ghost Ogre, Ghost Belle, Solemn Strike, Twin Twisters, Cosmic Cyclone, Swords of Burning Light. And Pot of
  Desires, One Day of Peace, Thunder Short, Alexandrite Dragon, Megalosmasher X and Phantom Gryphon.
- **19 more.** The five other Magician Girls (Apple, Berry, Chocolate, Kiwi, Lemon); Miscellaneousaurus and Souleating
  Oviraptor for Dinosaurs; Parasite Paranoid and Metamorphosed Insect Queen for Insects; Fencing Fire Ferret and Fire
  Formation - Tenki for Beast-Warriors; the Synchros Leo, Star Eater, Black Rose Moonlight Dragon, Ancient Pixie Dragon and
  Angel of Zera; Kuribandit, Lost Wind and Backup Squad.
- **Revival Season is kinder to older decks.** Back to three: Treeborn Frog, Call of the Haunted, Swords of Revealing
  Light, Scapegoat, Spirit Reaper, Summoner Monk, Debris Dragon, Chaos Sorcerer, Tragoedia and Neo-Spacian Grand Mole. Up
  to two: Swap Frog, Gorz, Card Trooper, Elemental HERO Stratos, Reinforcement of the Army, Magician of Faith and Destiny
  Draw. Down to one: Red-Eyes Dark Dragoon (the official Red-Eyes deck now has one). The strongest new cards start at one or two: see the
  [banlist](docs/banlist.md). A deck with more copies than that needs a change before its next duel.

## v0.1.63 (2026-12-16)

- **Revival Season** is now available and selected by default in Settings → Singleplayer → Banlist. Unlimited and
  the original lists are still available, and existing choices are kept.

## v0.1.62 (2026-12-14)

- **Tag your cards in Edit Deck.** Right-click a card in your Trunk or your deck and the game's own Tag dialog opens with
  the card's tags ticked: Tag A to D as before, plus **Destiny**, **Ace** and **Trump**, several on one card. Your tags
  now live on the server, so they follow you to another PC; tags you had set on this PC move there by themselves. Each
  tag shows as a pill on Trunk cards, a small tab on deck cards and above the ATK/DEF in the card's details, and Filter
  by Tag finds them. From the chat: `!tag dark magician ace`, `!untag`, `!tags`.
- **Your Ace and Trump play in duels.** Your Ace monster gets your character's ace moments (its own summon, its attack
  line, a surprise when it leaves the field) and your Trump card its trump card moment, as the NPCs' do, for you and for
  your opponent. Ace is one monster and Trump one card: tagging another moves it, and the help line says where from.
- **Destiny Draw draws your Destiny cards.** With Destiny Draw on and a Destiny card left in your Deck, saying Yes draws
  one of them at random instead of picking from the list; with none in your Deck it is the pick, as before. A host can
  now allow Destiny Draw between players too (`destiny-draw-players`, off by default): there it comes only from Destiny
  cards, never as a pick.
- **A better card search.** Words in any order, upper or lower case, hyphens and dots ignored, and the words may be
  split between the name and the effect ("champion fierce" finds Gaia the Dragon Champion). Each search looks at your
  whole Trunk again instead of the last results, and keeps the order you sorted by. Blister's Trade Card and Rental lists
  search the same way.
- **Tag names in your game's language.** Tag A to D use the game's own words; Destiny, Ace and Trump and the "moved
  from" note are in Japanese, English, German, French, Italian, Spanish and Korean.
- **Red-Eyes Dark Dragoon is no longer limited in Revival Season.** Red-Eyes is played like Blue-Eyes, and the official
  Red-Eyes deck gets its second Dragoon back.

## v0.1.61 (2026-12-13)

- **Rename and delete your decks in Desktop.** Settings → Singleplayer → Your data → EDOPro decks, and Decks… on a
  Multiplayer server: each deck has a pencil to rename it right in its line (a name the game can't use, or one you already
  have, is said as you type) and a bin that deletes it after asking. The game shows the change from your next PLAY, on
  every PC you play on: a deck deleted on one PC no longer comes back from another.
- **Deck names up to 32 characters in the game.** Edit Deck's New and Save took only 15, cutting names such as
  "Blue-Eyes Chaos MAX Dragon Deck". The lists still show a long name cut at their edge.
- **An imported EDOPro deck says which cards it left out, and why.** Before, it listed bare passcodes. Now it names
  each card: a Link, Xyz or Pendulum Monster the game can't show, or a card printed after the game that this server
  hasn't added (Infinite Impermanence...).
- **A new banlist of our own, Revival Season, is every server's default.** One list for every card of the game, from
  every era, and the cards we added, each judged on how it plays here. Only Butterfly Dagger - Elma, Magical Scientist
  and Victory Dragon are forbidden; the other strong cards are Limited or Semi-Limited, and the story's one-of-a-kind
  cards, from the Egyptian and Wicked Gods to the Signer Dragons and the Nordic gods, are allowed once each. A card with
  an anime version is judged by the stronger one, such as Card of Sanctity refilling both hands to six. The game's own
  lists, Season 16 among them, are still there to pick. Every card and why: the banlist page in the docs.
- **The official decks on Load Deck's Official tab follow Revival Season.** The God decks hold one copy of their God, with
  Gold Sarcophagus to fetch it (the Ra deck adds Sphere Mode); the Stardust, Red Dragon Archfiend, Blackwing,
  Crystal Beast, Earthbound and Dark Magician decks drop their extra copies of one-of-a-kind or Limited cards.
- **Nine modern staples join the game**: Ash Blossom & Joyous Spring, Called by the Grave, Pot of Prosperity, Forbidden
  Droplet, Drowning Mirror Force, Trap Trick, Where Arf Thou?, Dimensional Barrier and Borreload Savage Dragon. Popular
  EDOPro decks import more completely. Borreload Savage Dragon has no usable effect here: both need Link Monsters.
- **Fixed: with anime cards on, a deck holding both Amazoness Call and Amazoness Call (Anime) could draw one as the
  other.** The same went for Elemental HERO Clay Guardian. Both played the same anime card in the rules engine, which
  can't tell two cards apart by one passcode. The printed cards now keep their printed text; the (Anime) cards are their
  anime versions.
- **Fixed: importing an EDOPro deck stopped at ten decks**, although the server keeps fifty since v0.1.59. Imports now go
  up to fifty too.

## v0.1.60 (2026-12-13)

- **Rex Goodwin's and Greiger's Boss decks fight back.** Their Earthbound decks now summon the Earthbound Prisoners
  from the Deck and Synchro Summon the Geo servants, as the newest Earthbound cards do, and win about twice as often.
  With anime cards on, where those cards work differently, they bring out their Immortals another way.

## v0.1.59 (2026-12-13)

- **Up to fifty decks follow you to another computer.** The server now keeps your fifty most recent decks instead of
  ten, and Desktop writes the ones a computer is missing when you press Play there. Before, a computer only ever got ten.
- **Every NPC's third level is now a Boss deck.** Each character plays their archetype at full strength with the newest
  support printed since the game closed: Kaiba's Blue-Eyes Chaos MAX, Yugi's Dark Magician, Jaden's Neos, Yusei's
  Stardust, Crow's Blackwings and so on, for all 59. Their anime decks are the same Boss decks with the show's
  anime-only cards in. Levels 1 and 2 stay as they were, for warming up.
- **Fifteen new official decks on Load Deck's Official tab**, archetype decks to start your own from: Elemental HERO,
  Cyber Dragon, Dark Magician, Obelisk, Ra, Slifer, Stardust, Earthbound Immortal, Blue-Eyes Chaos, Red-Eyes, Destiny
  HERO, Blackwing, Crystal Beast, Ancient Gear and Red Dragon Archfiend. Every one is legal under the server's banlist.
- **Fixed: four anime cards broke a duel with anime cards on.** The anime Red-Eyes Black Dragon Sword, Goddess Bow,
  Time Magic Hammer and Rocket Hermos Cannon are Spells that live in the Extra Deck. A deck with one in its Main Deck
  started a duel whose card counts didn't match, which ended it. The deck check now asks for them in the Extra Deck.

## v0.1.58 (2026-12-12)

- **Every notification is kept in the bell.** Each message Desktop shows (good news and problems, on any screen) now
  also goes to the bell's list, which keeps the newest hundred across restarts and says when each came. **Clear all**
  empties it.
- **A Copy button on every notification**, for pasting it to a friend or a bug report: the message, its details and
  when it came.
- **Dismissing slides a notification away** instead of making it vanish, in the corner and in the bell.
- **NPCs Set their monsters again when face-up Defense Summons are on.** With that house rule, the computer had stopped
  Setting: it Summoned weak monsters face up in Defense instead, even Flip monsters such as Man-Eater Bug, whose
  effect then never came. A monster it would put in Defense is now Set face down.
- **A funding goal met turns gold.** The donation bar in the Information panel says FUNDED, shines once the first time
  you see it met, and shows money given past the goal (such as 147%).

## v0.1.57 (2026-12-12)

- **Updated Desktops use their own card list.** A Desktop updated from an older download and opened from a shortcut
  could read the first download's card list: Unlock all cards and EDOPro deck imports then stopped at the cards that
  download had. Run Unlock all cards again once updated to get the rest.
- **EDOPro decks keep their alternate artworks.** A deck holding an artwork EDOPro knows under its own number (several
  of Dark Magician's, for example) now imports it as that card instead of leaving it out.
- **Adding language models is clearer, and DeepSeek is there.** Settings → Singleplayer → NPCs → Language model lists
  only the providers you added, as many as you like; **Add…** opens the dialog for a new one, where you pick the
  service: OpenAI, Anthropic, Google Gemini, DeepSeek, OpenRouter or any OpenAI-compatible one. The services you never
  set up no longer fill the list.
- **Tag duels swap partners as in Tag Force.** When a partner takes over, the leaving duelist's hand, Deck and Extra
  Deck drop off their edge of the screen and the partner's come straight back in, in about a third of a second,
  instead of the hand flying back onto the Deck and the new one being drawn card by card.
- **An NPC thinking with the language model shows "Now Thinking".** While a model-driven NPC decides, its side shows
  "Now Thinking" and its portrait glows, as a player's does in a duel between players.
- **NPC duels have an Opponent chat tab.** What the NPC says, and your talk with it, go to an Opponent tab next to
  Lobby and TRADE, as in a duel between players; the Lobby stays the Lobby. In tag duels a Partner tab lets you talk
  with your partner, and on the other side whoever plays now is the one who speaks.
- **"No card or effect can be activated" no longer pops up by surprise.** Only three quick clicks on the duel field ask
  to stop at the next chance; clicks on the chat window, the card text or the top bar don't.
- **Tag duels: the waiting partner's picture no longer glows** with the one playing.
- **A Ritual's banner says which kind it is.** "Levels add up to exactly 6" for Rituals that need an exact total (Dragon
  Eyes Max Dragon's), "8 or more" for those that don't (Black Luster Ritual's), in the chat line too.
- **Right-click finishes or cancels instead of opening a list.** When you pick cards by clicking them, a right-click
  now finishes an "up to" choice with the cards you picked, or cancels with none picked when the card lets you (a
  Tribute Summon you changed your mind about). Where it would do neither, such as under a Ritual's banner, it does
  nothing. The chat line says what a right-click does each time.
- **Effects that pick from the field and the Graveyard are clicked too.** The cards on the field and in the hand light
  up, and so does the Graveyard (or banished) pile: click it to pick its card, or choose from its cards when it holds
  several. An effect that picks only from the Graveyard still shows the list.
- **Confiscation turns your opponent's hand face up where it is.** Picking a card from your opponent's hand opened a list
  of card backs. Now the cards the effect revealed turn face up in your opponent's hand, lit: click the one to discard.
  They turn back face down afterwards, and the hand is shuffled in front of you.
- **A card picked at random is shown being picked.** For Delinquent Duo's random discard (and any random pick from a
  hand), the outline runs quickly along the hand twice and stops on the card picked, without showing its face.
- **Graveyard cards in a click pick are clearer.** When an effect such as Chaos Form can use a Graveyard card that lies
  under others, the Graveyard shows that card on top, so clicking it picks the card you see. A picked Graveyard card
  flashes and the chat line names it, and the line says the Graveyard is among the places to pick from.
- **Only the cards that still fit stay lit.** When you pick a Ritual's Tributes, picking a Level 4 for a Ritual that
  needs exactly 6 used to let you pick another Level 4 too: the banner closed and you had to take one back. Now a card
  that can't complete the Ritual goes dark as soon as it can't, so every card you can click leads to a summon. Tribute
  Summons work the same way with monsters that count as two Tributes.
- **A Graveyard list says what you picked there.** When several cards in your Graveyard can be used, clicking the pile
  lists them; the list's title now names the ones you already picked, so picking one again takes it back.
- **Cards that count turns show the count.** Swords of Revealing Light shows how many of your opponent's turns have
  passed (1, 2, then 3 as it leaves), and Wave-Motion Cannon how many of your Standby Phases, as a turn icon with the
  number on the card, as the original game showed it. Future Fusion, Dark Snake Syndrome and other cards that count
  turns on the field show theirs too, Final Countdown pops its count up from the Graveyard at the end of each
  turn, and Gold Sarcophagus both of its counts.
- **A Graveyard card you take back goes back under the pile.** Picking a card buried in your Graveyard shows it on
  top; taking it back (or cancelling) now puts the pile's real top card back on top.
- **Big choices work like small ones.** With more than 16 cards to pick from, only the cards that still fit stay lit,
  as with fewer, and such a choice is no longer answered for you with a pick the game refuses.

## v0.1.56 (2026-12-11)

- **The map's Arcade and Team Meeting Place say hello.** The two tiles the original game never finished (the shop front
  and the shack) now light up and show their names like the others. Click one to find out where their budget went, and
  how you can help get them built.
- **Opening the game directly stays up to date.** With **Open the game without the launcher** on, an update reached a
  game opened from its own shortcut only after a PLAY. Now YO3 Revival's next start gives it the new version by
  itself. If the game is open then, or its folder needs permission, the next PLAY still does it.
- **Select Player on slow PCs.** Clicking a name while your character was still loading could freeze the game on
  some slow PCs and emulators. The screen now waits for the character to finish loading before it moves on. If it
  still gets stuck, a problem report shows where.
- **"There are no valid Decks available." tells you what to do.** It now says to type `!deck` in the chat, which lists
  what keeps each deck from the duel.
- **Each character has their own duel music.** A duel against the computer opens with the character's own track of
  the game's eight, instead of whichever came next.
- **Character lists have a scrollbar.** In Kaiba Corporation and the Tag Duel Hall's character picker, with more than
  10 characters on a tab, the scrollbar beside the list shows and works, so you can see there are more.
- **No more "Npc Name" in the character lists** ([#135](https://github.com/usersina/yo3-revival/issues/135)). Hovering
  or clicking characters in Kaiba Corporation's list could show "Npc Name" on a row for a moment; the rows now keep
  their names, in the Tag Duel Hall's picker too.
- **More titles to earn.** MR. 1 TURN SURRENDER, KING OF DESTRUCTION (win in one turn from your opponent's full LP),
  MARITIME PILOT (10 friends), Jaden's second titles (THE SEEKER OF TRUTH, TRUE JADEN FAN, MAGNET FOR DESTRUCTION) and
  Jim Crocodile Cook's three can now be earned.
- **A better banlist list in the Tag Duel Hall.** The deck picker's list of banlists has a scrollbar you can drag,
  click or hold, the whole row lights up under the pointer, and your banlist has a check mark. It no longer shows the
  cards through it or opens the card under it in the card window, and a click elsewhere or Escape closes it.
- **Duelists react when their ace is destroyed.** A destroyed card now shows its cut-in, and when it is the duelist's
  ace monster or trump card they react to it, as in the original game.

## v0.1.55 (2026-12-10)

- **Opening the game directly shows every card.** With **Open the game without the launcher** on, cards added after
  the original game (Dodger Dragon, Kidmodo Dragon and the rest) showed blank with "?" for ATK and DEF, and Edit Deck
  showed a red X. The game now gets the same cards and card pictures as PLAY. The first start after an update can wait
  a little longer at the logos while they are prepared.

## v0.1.54 (2026-12-10)

- **Click Tributes where they are.** When a summon or a Ritual Spell asks for Tributes, click the monsters in your hand
  and on the field instead of picking them from a list. Each one glows once picked, and a Ritual shows a star for every
  Level until the total is reached. Click a card again to take it back. A card in the Graveyard (Chaos Form's Blue-Eyes)
  is clicked on the Graveyard. Right-click for the old list.
- **The cards an effect can pick light up.** When an effect asks you to pick cards (a target, Yubel's End Phase Tribute,
  cards to return or destroy), the cards you can pick are lit on the field and in your hand, so it's clear the effect
  is waiting for you. Click them there; right-click for the list.
- **Yubel's End Phase question says what it does.** With anime cards on, it asked "Special Summon Yubel - Terror
  Incarnate?" when a Yes Tributes a monster; it now asks "Tribute 1 other monster".
- **Obelisk's Soul Energy Max aims on the field.** Pick its target with the aiming arc from Obelisk, as for any attack.
- **New monster Type icons.** Illusion, Creator God, Wyrm and Yokai now have illustrated symbols in the game's style.
- **More cards from Yu-Gi-Oh! R.** Powered Crawler, the three Puppet monsters, Toy Tank and Two-for-One Repair Job
  play as printed. Turn on **Anime cards** for manga-only cards such as Alpha-Wave Emission, Mantis Egg, Forceful Deal
  and Shadow Guardsmen, whose Guard Tokens show their real 1 ATK and 1 DEF, and Refracting Prism, which splits
  your monster into copies that share its ATK and DEF.
- **Waking the Dragons support.** 16 newer cards for the Wicked Gods and Relinquished: the Lady of Lament monsters,
  Lair of Darkness (with its Torment Tokens), Darkest Diabolos, Ahrima, Vouiburial, Ultimate Divine-Beast, Soul
  Crossing, Mirage Mirror Force, Northern Crossfire, Distrust Paranoia, Dark Eye Nightmare, Darklight and Jongleur-Ghoul
  Illusionist.
- **Yokai from the GX manga.** With **Anime cards** on, nine cards play their manga versions, including
  Crow Tengu, Gozuki, Haunted Shrine and Nine-Tailed Fox. Yokai has its own icon and deck filter, and the manga
  Fox Token shows as Yokai. Turn the setting off to keep the printed effects.
- **A card an effect removes from the duel leaves the field.** Refracting Prism's original monster no longer stays on
  the duel screen beside its copies.
- **Safe Zone no longer stops a duel.** After its monster was turned face-down, Safe Zone could break the duel
  the next time anyone attacked.
- **Counters clear when a card switches between Monster and Spell & Trap Zones.** Vijam no longer keeps a stale
  counter on the duel screen after moving to the back row.

## v0.1.53 (2026-12-09)

- The classic-era cards added in v0.1.52 are now tested effect by effect, including their once-per-turn limits and the
  turns they stop other summons. Every one played as printed, so nothing changes in your duels.

## v0.1.52 (2026-12-09)

- **117 more cards from the classic era.** Cards from the Duel Monsters, GX and 5D's years that belong to no
  archetype and that the game never had: Maxx "C", Droll & Lock Bird, D.D. Destroyer, the Underworld trio, the Psychic
  monsters, the planet monsters, Promotion, Debunk, Safe Zone and more, with the Tokens they make.
- Twelve of the new cards keep their printed effect with anime cards on, because the game can't show their anime
  versions: Nine-Tailed Fox, Poisonous Viper, Armament Reincarnation, Promotion, Reptia Egg, Born from Draconis, and
  the anime's Yokai (Onmoraki, Long-Tailed Black Horse, Daidara-Bocchi, Nurikabe, Haunted Shrine, Enma's Judgment).

## v0.1.51 (2026-12-08)

- **No more crash opening Edit Deck after a duel.** The game read past the end of your card list after a duel, and on
  some Windows PCs that closed it.
- **Three cards for Blue-Eyes decks.** The White Stone of Ancients, The Melody of Awakening Dragon and Dragon Revival
  Rhapsody are in the game. Before, a Blue-Eyes deck imported from EDOPro lost them.
- **101 more cards for the classic archetypes.** Newer cards that work with an archetype the game had, without being
  part of it: Sage with Eyes of Blue, The Black Stone of Legend, Red Warg, Rainbow Bridge, Brilliant Fusion, Ultimaya
  Tzolkin, Vision Fusion and more.
- **Masked Doll with Level Tax.** With both anime cards in play, summoning a Level 5 or higher monster no longer
  breaks the duel.
- **Allure Queen with Millennium-Eyes Illusionist.** With an Allure Queen on your field, the Illusionist no longer
  stops the duel with an error.
- **A Field Spell that can't replace the old one stays in your hand.** With Stardust Spark Dragon keeping your Field
  Spell, the new one goes back to its place in your hand instead of jumping to the end.

## v0.1.50 (2026-12-08)

- **Debug duels: only admins.** `!dev` commands work for the Admin role, and on your own server (Desktop) for your own
  accounts. Before, anyone playing on the server's PC could use them.
- **Ignore lists stop invitations.** A player you ignore can no longer send you friend, trade, rental or team requests.

## v0.1.49 (2026-12-08)

- **Staff dashboard: fewer sign-ins and codes.** After you type your authenticator code, that browser is remembered
  for 30 days: next time the password alone signs you in. A session stays open while you use it and ends after 4 idle
  hours, and restarting or updating the server no longer signs anyone out. Only changing roles, your authenticator or
  recovery codes, and downloading a backup ask for a fresh code. **Sign out everywhere** forgets every remembered
  browser.

## v0.1.48 (2026-12-08)

- **News you can read at a glance.** The Information panel draws its news with bold, lists, tables and links, and
  a progress bar for goals such as the servers' costs; long news scrolls. Singleplayer's news now comes from the
  project and updates without a new launcher (the last copy is kept for when you're offline). Hosts can write their
  `news` setting the same way; the game's own list shows the plain words.

- **NPC language models: pick from a list, and see what went wrong** (fixes #130). Settings → Singleplayer → NPCs now
  lists OpenAI, Anthropic, Google Gemini, OpenRouter and any OpenAI-compatible service; **+** adds as many as you like,
  **Duplicate** copies one to try another model, and **None** (the default) leaves NPCs as they were. Each service is
  called the way it documents, so Google's and others' that failed the test now answer. When a test fails it says
  what to do, with the service's own words under it; **Show the request** shows the exact request as a `curl` command
  you can copy and try. OpenRouter lists its models without a key and suggests its free router first.

- **Play starts the game faster on Linux.** The launcher kept starting Wine to name files and to check the game twice,
  and each time waited seconds for Wine's background programs to quit. It now works the names out itself and checks
  once: the game opens about 6 s sooner on each Play, and up to most of a minute sooner when Wine wasn't running yet.

## v0.1.47 (2026-12-07)

- **Three new monster Types: Illusion, Creator God and Wyrm.** The game never had them, so their cards couldn't be
  added; now 12 more Duel Monsters cards are in: Maiden of the Millennium Moon, Fiend Reflection of the Millennium,
  Chimera the Illusion Beast, Nightmare-Eyes Restrict, Cornfield Coatl, Mirror Swordknight, Dark-Eyes Illusionist
  Faceless Mage, Holactie the Creator of Light and the four Metaphys cards. Each Type shows its name and its own
  picture wherever a card's Type shows, can be declared (DNA Surgery) and has its button in Edit Deck's Filter by Type.
  The pictures are temporary until the real ones are drawn.
- **Blue-Eyes Toon Ultimate Dragon, Blackwing - Sudri the Phantom Glimmer and its Token,** and, with the anime cards
  on, **Big Bang Dragon Blow** (The Claw of Hermos' Fusion with Big Bang Blow). The game shows them as a Fusion, a
  Token and a Fusion Monster, and they play by their own rules; the Token's text starts with "[Tuner]" and the
  Dragon's with "[Toon]".
- With the anime cards on, **T.G. Catapult Dragon** no longer hits a script error when its effect starts before there
  is anything to target.

## v0.1.46 (2026-12-07)

- **About 1,380 more cards: the newer cards of the Duel Monsters, GX and 5D's archetypes and characters.** Every printed
  card of an archetype the game already had, whatever year it came out: Blue-Eyes Alternative White Dragon, Elemental
  HERO Brave Neos, Red-Eyes Dark Dragoon, Assault Blackwing, Accel Synchro Stardust Dragon, the newer Cyber Dragons and
  Gladiator Beast cards, and many more, in Edit Deck and in duels. Also the cards made for a game card by name: Dark
  Magical Circle, Kaibaman the Legend, Absolute Powerforce, Timaeus the United Dragon, the Destruction Swordsman cards.
  Nothing from ZEXAL on (no Xyz, Pendulum or Link). The card list is now too big for older launchers: Desktop updates
  itself, and Scripts users need this release's bundle.
- **An infinite attack no longer holds the duel's end.** After an ∞ attack (the anime Obelisk's Soul Energy Max, the
  anime Divine Serpent Geh) the LP counted down 99,999 points and the result came about 40 s later; it now counts what
  the LP actually lose and the result follows in seconds.
- **NPCs can play with a language model.** With a model set up and **How NPCs play** set to *Guided by the model* or *Model's
  own choice* (Settings → Singleplayer → NPCs, or the host's dashboard), the NPCs you choose let the model pick their
  moves: what to summon, whether to attack, whether to chain. The duel bot still thinks at every move and plays instead
  whenever the model is slow, fails, or the turn's or the duel's limits are used, so a duel never waits for it. Guided
  means it picks among the bot's best few moves; the bot's special abilities and Pegasus' Millennium Eye work as before.
  The duel's chat note says when a model plays, and hosts see a summary line per duel. For hosts, `npc-llm-blend` mixes
  the model's confidence with the bot's own rating ([guide](docs/guide.md#npc-minds-the-models-moves)).
- **NPCs can play as themselves.** *Plays as the character*, the fourth choice of **How NPCs play**, lets the model decide
  every move on its own: it reads the cards' texts as this server plays them, knows its deck and what is left in it,
  remembers what both players did this duel (your face-down cards stay hidden from it) and keeps a plan through its turn.
  It thinks before it moves, so its turns are slower and cost more; the duel bot still steps in if it fails.
- **NPCs can speak with a language model.** With a model set up and **NPCs talk with it** on (Settings → Singleplayer →
  NPCs in the launcher, or the host's dashboard), the NPCs you choose write their duel chat lines themselves, in
  character, instead of picking one from their lines. A line that is late or fails is replaced by their usual one, so a
  duel never waits. The duel's chat starts with a note from Server saying which NPC speaks with a model and where it
  runs, and what is sent there. Hosts see one summary line per duel in the log
  ([guide](docs/guide.md#npc-minds-the-chat-voice)).
- **Those NPCs answer what you type.** In a duel against an NPC that speaks with a model, type in the chat window and the
  NPC answers in character, at most once every few seconds and ten times a duel. The note at the start of the duel now
  says your chat is sent to the model too. Lines starting with `!` or `/` are commands and are never sent.
- **For hosts: the language-model provider from the command line.** `yo3-server set-provider URL --model NAME` saves one
  OpenAI-compatible endpoint (a local Ollama or LM Studio, or an online one); `provider-models` lists its models and
  `test-provider` checks it answers. An API token is read from piped stdin, kept encrypted and never shown again. The
  `npc-llm-*` settings are all off by default. Models are asked not to think before answering, so a thinking model
  such as qwen3 answers in seconds; on a PC without a graphics card, a local model is best kept to chat
  ([guide](docs/guide.md#npc-minds-the-language-model-provider), [NPC minds](docs/npc-minds.md)).
- **Claude for NPC minds, and a benchmark.** A provider at `https://api.anthropic.com/v1` is now asked on Anthropic's own
  API, so Claude's answers always fit and come in seconds. Models that think before answering get room to finish, an
  answer written twice or missing its last brace is still read, and a line never shows the model's JSON. Measured with
  13 online models playing Kaiba against the duel bot: all quick and reliable enough, the small ones about a cent a duel
  ([choosing a model](docs/npc-minds.md#choosing-a-model)).
- **Set up the NPCs' language model in the launcher.** Settings → Singleplayer → **NPCs** sets up your own server's
  model: type its address, pick one of the models it lists, add a key if it needs one and **Test** it step by step.
  Then choose how NPCs play with it, whether they talk with it, which NPCs (tick them in a list) and its limits
  ([guide](docs/launcher.md#npc-minds)).
- **Set up the NPCs' language model in the dashboard.** Admins get an **NPC language model** page for a hosted
  server: the same form (address, key, model list, step-by-step test, remove) and the same settings beside it. The key
  is kept encrypted on the server and never shown again; the model list and each test are in the audit log
  ([guide](docs/dashboard.md)).
- **A guide for hosts on NPC minds**: adding a language model (Ollama as the example), its settings, costs and limits,
  and what is sent ([NPC minds](docs/npc-minds.md)).

## v0.1.45 (2026-12-06)

- **Check the field means look at the field.** After your three quick clicks, answering **Yes** to "Check the field?"
  now closes the question and keeps the duel paused, so you can look over the whole field and open the piles.
  Right-click the field when you're done and the question comes back; **No** carries on. Before, Yes put the same
  question straight back up.
- **The janken and the turn order don't wait forever.** Between players, the dial at the top right now counts down 30
  seconds for rock, paper or scissors and for FIRST TO GO / SECOND TO GO. If someone doesn't pick in time, a hand is
  picked for them, and a winner who doesn't choose goes first. Card Swap between match duels counts down 90 seconds.
  Before, a player whose game froze or who walked away kept the other waiting on that screen.
- **A duel that can't start says so.** A duel against a computer opponent the server has no deck for is cancelled
  straight away instead of hanging after Select Deck, and a server missing its rules engine ends a duel between players
  as a draw instead of leaving both on the janken.

## v0.1.44 (2026-12-06)

- **Nothing changes for players.** This release is for hosts and testers.
- **Replay an NPC duel on the game's screen.** A test server started with `--duel-replay FILE` deals a recorded duel
  against the computer again, such as one a player sent with `bug`: the same hands, field, LP and turn order, with the
  NPC making its recorded moves. You make the player's moves; the server log says what each one was.

## v0.1.43 (2026-12-05)

- **The anime Power Bond hurts once.** With anime cards on, Power Bond's damage now comes only at the end of the turn
  you play it, as in the later episodes and on the real card. Before, it hit you again at the end of every one of your
  turns while the Fusion Monster stayed on the field.
- **The finger points at the right Graveyard card.** When an effect targets a card in a Graveyard, such as Premature
  Burial or Pot of Avarice, that card now shows on top of the pile with the finger on it. Before, the finger always
  pointed at the pile's top card.
- **Graveyards and banished cards list newest first.** Looking through a Graveyard or the banished cards, or picking
  from them, now reads left to right from the newest card to the oldest.

## v0.1.42 (2026-12-05)

- **Open your own server to friends, like Open to LAN.** Host for friends moved to Singleplayer: turn on **Open to
  friends** under Your own server, and your friends join the server you play on. You keep your own cards, decks and
  record, you are already its owner (no account to make, no Make admin), and Settings' card options, such as the anime
  cards, are its rules. While it is open the panel lists your friends online with Kick and Ban, copies an invite link
  for each friend and shows the address to share; Options holds the name, port and addresses. Opening or closing
  restarts your server, so close the game first. The old hosted server's accounts aren't carried over.

## v0.1.41 (2026-12-05)

- **Summon in face-up Defense Position, as in the anime.** A host can turn on Face-up Defense summons (Desktop:
  Settings → Singleplayer; a server: `face-up-defense-summons`). A Normal Summon, a Tribute Summon too, then asks
  whether the monster goes in Attack or Defense Position, and Defense puts it face-up. Set still puts it face-down. Off
  by default.

## v0.1.40 (2026-12-04)

- **A readable game when your Windows lacks your language's font.** With a Korean region format but no Korean fonts
  installed, the game's texts were empty boxes. It now plays in English then, as it does for Chinese.
- **A game folder with Chinese, Japanese or Korean letters in its name works on a Windows in another language.** The
  original game crashed at start there; PLAY, and opening the game from its own shortcut, now start it through the
  folder's short name. Where Windows keeps no short names, Desktop's setup check says to move the game to a folder with
  only English letters, such as `C:\Games\Yu-Gi-Oh! ONLINE 3`.

## v0.1.39 (2026-12-04)

- **The game starts again on Windows.** Since v0.1.36 the connection file Desktop and Scripts put into the game needed
  a file Windows doesn't have, so on most Windows PCs the game didn't start at all. Desktop updates itself; Scripts
  players download the new version.

## v0.1.38 (2026-12-04)

- **The game starts on a Chinese Windows** (#108). It used to stay on a black screen after the logos: on a Chinese
  Windows the game picks Chinese, which it never had texts for. It now plays in English when your Windows language is
  one the game has no texts for. Your flag then starts as the UK's; pick yours with `flag CN` in the chat.
- **Reports show how far the game got.** Report a problem and Export logs now keep the game's own steps (each screen it
  opens, each reply it reads) with only players' names, ids, chat, mail and profile texts blanked out; before, they left
  the game's steps out entirely. The game's steps also reach the log as they happen, so a game that hangs or goes black
  shows its last step. The log also says which language the game starts in, whether that language's files and font are
  on your PC, and any error box the game shows.

## v0.1.37 (2026-12-04)

- **The Tag Duel Hall's team screen has a new look**, designed for the project: a TAG DUEL title with the rules under it
  (no time limit, your banlist and the starting LP), YOUR TEAM and OPPONENTS headers, a 1st and 2nd badge on each seat
  (the leader opens for the team), a YOU tag and silhouette on your seat, a bracket joining each team's partners and a
  Start Tag Duel button that stays greyed out until you have chosen your partner and both opponents. It fits the
  1024×600 window too.

## v0.1.36 (2026-12-04)

- **The Tag Duel Hall's tile on the map grows and names itself when you point at it**, as the game's own places do.
  Pointing at Kaiba Corporation no longer leaves the hall's tile over its larger picture and name, and the hall dims
  with the other places.
- **The janken of a tag duel shows both partners**: each partner's framed face and name plate under their leader's. In
  the duel each partner's face sits under their leader's portrait in the same box, which lights up on their team's
  turn, and the name at the top is whoever plays the turn.
- **Choose your own deck on the Tag Duel Hall's team screen**: your seat lists your decks with their cards, as it does
  for the characters, and the duel uses the one you chose without asking again.
- **Pick your banlist on the Tag Duel Hall's team screen**: click the banlist at the top of your seat's Select Deck to
  choose another, and your cards show its forbidden and limited marks. It is your banlist for every duel against the
  computer, as Edit Deck's Change Regulations sets it. The characters' decks show Unlimited, and there is no time limit.
- **Tag duel replays show the duel as it was played**: each partner swaps in with their own portrait, name and cut-ins,
  and the computer's side shows its own character instead of your avatar. This also fixes the computer's portrait and
  cut-ins in replays of ordinary duels against the computer. Replays saved before this update stay as they were.
- **After a tag duel, the opposing partner stands beside their leader** for the leader's lines, and you go back to the
  Tag Duel Hall's team screen, your team kept, instead of Kaiba Corporation's character list.

## v0.1.35 (2026-12-03)

- **A black screen after the game's logos says why in Report a problem.** The report now shows whether the game's update
  check got its answer, whether the game could open each of Revival's files, and your Windows' language settings (its
  code page), so problems on some PCs, like a Chinese Windows, can be found from one report.

## v0.1.34 (2026-12-02)

- **PREPARING… shows how far it is**: "characters 12 of 34", then "files 400 of 1030".
- **Updates prepare in seconds.** The new characters' pictures are kept between updates, so an update only draws the
  ones that changed: on a Windows test PC, 8 s instead of 31 s. A first install still draws them all once.
- **Every Play starts a little sooner**: when your card pictures haven't changed, the launcher no longer goes through
  all of them again.

## v0.1.33 (2026-12-01)

- **Play no longer fails with "The server did not become ready within 10 seconds".** On some Windows PCs (an antivirus
  scanning every file, a slower disk) your own server took longer than the launcher waited. It now waits as long as
  the server is still starting, CANCEL stops it at once, and if a start really fails the message shows the server's
  last steps.
- **The first Play after an update is much faster.** The new cards' files for your game are prepared once, right after the
  launcher starts: PREPARING… with "Preparing the new cards for your game…" (about half a minute on a Windows test PC,
  where it used to take over two minutes inside Play, with the game waiting). Every later Play skips the work: before,
  each one rewrote over 3,000 card pictures. The files also take 60% less disk space.
- **Starting the game is more patient on slow PCs**, from loading the connection to the first duel's rules engine.

## v0.1.32 (2026-12-01)

- **Report a problem asks where your report should go.** Save it as a file to post on GitHub, or, when you're signed in
  to a server, send it there: each choice says who will read it (on the YO3 Revival server, the developer), and you get
  a report ID to copy. In Singleplayer it saves a file, as before.
- **The bell tells you when your logs were sent.** When a game on a server breaks, its logs still go to that server, and
  now the bell says so and where. Singleplayer games no longer send them anywhere: they stay on your PC.
- **Clearer bug forms on GitHub**, with a separate form for duel and card problems, and an automatic reply when a
  report is missing its version or logs.
- **The default Activation Message option no longer skips a chance that matters.** Whenever a card of yours could
  respond, the game asks, as EDOPro does by default (two "during your Draw Phase" effects at the start of your turn were
  skipped before). Only the quiet moments (the end of your opponent's Main Phase, the Battle Step) are still left out.
  Against the computer, its own moves no longer use up your chance after a chain resolves on its turn.
- **Stop and check the field, as EDOPro's "always chain".** Click the left mouse button three times quickly while the
  duel plays, and at the next chance to respond the game asks "No card or effect can be activated right now. Check the
  field?", even when you have nothing to activate. Look through the Graveyards and cards while it is up, then answer No
  to go on. DUEL OPTIONS' Activation Message descriptions tell of it.

## v0.1.31 (2026-12-01)

- **The hosted server gets v0.1.30.** Its update didn't go out with v0.1.30; with this one, tag duels, debug duels and
  the other v0.1.30 changes reach the hosted server too.
- **Solemn Judgment and Solemn Warning work again.** When your opponent summons a monster, the game now asks whether you
  want to activate them, instead of the default Activation Message option skipping the question for you.

## v0.1.30 (2026-12-01)

- **Tag duels against the computer.** A new hexagon at the top right of the map, the Tag Duel Hall, lets you pick a
  partner and two opponents and their decks, then duel two against two at Kaiba Corporation. Each team's partner takes
  over at its team's turns with their own hand, Deck and Extra Deck, sharing the field and Life Points, with their
  portrait, name and their own cut-ins. Your team is remembered for next time.
- **Your monsters look like yours.** Hovering one of your own monsters no longer shows the opponent's red frame.
- **Gateway of the Six and other cards with several effects** now ask which effect by its text, not with two identical
  pictures of the card.
- **Sleeves and flags.** Your opponent now sees the card sleeves you picked, each deck keeps its own sleeve, and
  replays show both players' Decks in their sleeves and their flags.
- **Smarter opponents.** NPCs no longer summon a Malefic monster without a Field Spell, where it destroys itself.
- **New cards:** Kidmodo Dragon and Dodger Dragon.

- **The chat no longer stars words.** The game's own filter starred parts of ordinary words ("Blue-Eyes White
  ****on"); it is off. Moderation stays with the host (mute, report).
- **Debug duels for hosts.** With the server's `debug-duels` setting on, an admin (or you on your own Singleplayer
  server) can type `!dev` commands in a duel's chat (against an NPC or a friend) to put any card anywhere, summon it (ignoring its conditions if
  you like), move or clear cards, set LP, draw and mill, and print the board to start a test duel from: handy to try a
  card or recreate a bug. `!dev help` lists them. Settings → Singleplayer → Debug duels turns them on for your own
  games, and Host for friends has the same switch for your server's admins. Such a duel counts for nothing.

- **Opponents have their aces.** Every opponent, the game's and ours, now has an ace monster and a trump card, so their
  own cut-ins play again: Kaiba's Blue-Eyes White Dragon attacks with "Burst Stream of Destruction!!", Yusei's Stardust
  Dragon and Dartz's Orichalcos Shunoros get their summon scenes, and a trump card like Dartz's Seal of Orichalcos gets
  its own.

## v0.1.29 (2026-11-30)

- **Dartz in his own body.** The first opponent off the doll: Dartz now stands in his own face, hair, white robes and
  Orichalcos duel disk, with teal and gold eyes, his circlet, and a face that blinks, glances and smiles in his duel
  scenes. In the opponent list his tallest hair spikes reach past the top of the picture.
- **The doll's shirt fits.** The opponents still on the doll now wear their Kaiba Korporation T-shirt as a T-shirt: it
  ends straight across the hips and its sleeves end straight on the upper arm, where it used to run down to the legs.

## v0.1.28 (2026-11-29)

- **The 34 new opponents stand on one clean doll for now.** Until characters of our own are ready, every one of them
  is a white-grey mannequin painted in the game's own style (hard two-tone shading, as your avatar has), at their own
  height and build. Its hands are its own, at the game's size: a fist, scissors and an open hand that match the arms,
  with the drawn card held in the fingers. It wears the shirt of our "Artwork not found" card's model: Kaiba
  Korporation, Missing Art Department.
- **New avatar items.** Azure Spiky Hair for everyone, and in the shop the Amber Duel Disk and Dartz's hair, clothes
  and duel disk.
- **Opponents play toward their bosses.** The computer now knows its own deck: which monsters it plays toward and
  which cards bring them out, so it keeps Fusion materials, sets up its Field Spells and Special Summons its bosses
  more often (a third more bosses in our test duels). Its slowest thinking is also quicker.
- **30 new opponents at Kaiba Corporation.** From Duel Monsters: Rafael, Valon, Alister, Noah Kaiba, Ishizu Ishtar,
  Weevil Underwood, Rex Raptor, Zigfried von Schroeder, Odion and Mako Tsunami. From GX: Yubel, Sartorius, Bastion
  Misawa, Nightshroud, Tyranno Hassleberry, Axel Brodie, Camula, Lyman Banner, Jim Crocodile Cook and Blair Flannigan.
  From 5D's: Z-one, Rex Goodwin, Aporia, Primo, Antinomy, Misty Tredwell, Roman Goodwin, Sherry LeBlanc, Greiger and
  Tetsu Trudge. Each has three decks to beat, their own words in the talk and the duel, and their own style of play.
  Scroll the list with the mouse wheel to find them.
- **Room for 75 of Kaiba Corporation's own characters.** Their duels count towards their stars and Friendship Level,
  their deck names show, and their bodies appear in the duel's cut-ins over a background of their own.
- **Three movie villains.** Anubis with his Sphinxes and Pyramid of Light, and Aigami with his Cubic monsters, on the
  Yu-Gi-Oh! tab; Paradox with his Malefic monsters on the 5D's tab.
- **The Dark Side of Dimensions' cards.** Aigami's Cubic cards, Kaiba's Chaos Form, Blue-Eyes Chaos MAX Dragon, Neo
  Blue-Eyes Ultimate Dragon and Dragon Spirit of White, and Yugi's Dark Magician the Dragon Knight, Dark Burning Magic,
  Dark Burning Attack and Magician Navigation. With anime cards on, most play as in the movie.
- **The game's opponents play their anime decks with anime cards on.** Kaiba brings Obelisk and Blue-Eyes Shining
  Dragon, Yami Marik his Ra deck, Alexis her Cyber Angels, Chazz his Ojama Delta cards, Jack Red Nova Dragon, Akiza her
  Rose cards. Their usual decks, and the recipes you win, are unchanged.
- **Opponents play the cards they're known for.** No banlist holds back a computer opponent any more (yours still
  applies): Kaiba's Crush Card Virus, Yami Yugi's Card of Sanctity, Hell Kaiser's three Power Bonds. Every opponent's
  decks were reviewed and tried in practice duels; several that couldn't bring out their monsters now can (Alister's Air
  Fortress, Odion's Serket, Blair's Mystic Dragon, Axel's Volcanic Doomfire), and Pegasus and Jesse play bolder.
- **Ishizu, Sartorius and Z-one see what is coming:** like the heroes, they draw the card they need.
- **Zigfried calls his Valkyries,** and the Dark Signers Rex Goodwin, Roman Goodwin and Greiger bring their Dark
  Synchro Monsters with their Dark Tuners.
- **Earthbound Release works with anime cards on.** It used to break the duel when an Earthbound Immortal was on the
  field.
- **Every anime-only card of Duel Monsters, GX and 5D's that can be played.** 28 more batches, about 930 cards: the
  last Duel Monsters decks (Valon's Armor monsters, Tristan, Rebecca, Rex Raptor, Mako), all of GX (Jaden's Neos cards,
  Chazz's Ojamas, Sartorius' Arcana Force, Camula, Dr. Eisenstein, Bastion's formulas, the Dark World, Yubel) and all of
  5D's (Yusei's Synchro cards, Jack's, Akiza's Plants, the Meklord Emperors' parts, the Dark Signers' Dark Tuners, Z-one's
  Timelord support), and the anime cards the Tag Force games kept, Bastion's Magnet Warriors Σ+, Ω− and Σ− among them.
  Armor monsters and the Magnet Warriors' poles play by their rules; Dark Synchro Summons work with the anime Dark Tuners.
  About 50 cards whose scripts were wrong now play by their text (Fossil Hammer, Monster Chain, Shadow Moon, Spotlight,
  Brilliant Shrine Art and more), and Cemetery Change's swap shows right. With anime cards off they stay Forbidden.
- **What can't be added yet is written down.** Riding Duel cards (Speed Spells and the cards that count Speed
  Counters), cards ProjectIgnis has only placeholders for and the 42 it lacks: the list, with why and what each would take,
  is in the docs (Anime cards left out).
- **Anime-only cards, sixth batch: Battle City's and the Big Five's.** 33 more (Duke Devlin's Diamond Head Dragon and
  Adamantine Sword Revival, Odion's Seal of Serket, Gansley's Ruklamba The Spirit King, Umbra's Masked Doll and
  Masquerade, the Big Five's Dragon Revival Ritual for the anime Five-Headed Dragon, Gurimo's Bronze Knights and Shield
  Wall, Spell Transfer and Curse Transfer, and more). Dragon Revival Ritual no longer lets Five-Headed Dragon be its own
  DARK Tribute, and Spell Transfer against another Spell Transfer just negates it.
- **Anime-only cards, fifth batch: Yami Marik's, Valon's, Pegasus', Dartz's, Jean-Claude Magnum's and Mai's.** 37 more
  (Orichalcos Malevolence and Mirror Knight Calling with its Mirror Knights, Jean-Claude Magnum's Ninja Master Shogun with
  Ninja Soldier Katana and Kunoichi Ayame, Mai's Harpie Lady Sparrow Formation, Nightmare Mirror and more), and the
  anime's vanilla monsters, which no batch had: Tom Thumb, the Landstar soldiers, Necro Mannequin and Aeris now, the
  others with their decks.
- **Anime-only cards, fourth batch: Noah Kaiba's, Zigfried von Schroeder's, Solomon Muto's and Vivian Wong's.** 33 more
  (Next World, Deepest Impact, Zigfried's Nibelung's Ring and Treasure and Wotan's Judgment, Solomon's Ancient Dragon,
  Ancient City and The Legendary Gambler, Vivian's Dragon Lady and Luminous Clouds, and more). Nibelung's Ring goes back
  to the Deck when its monster is destroyed in battle, The Legendary Gambler answers only the opponent's dice, and Take
  One Chance leaves a card in the Graveyard when it can't be activated then, instead of stopping the duel.
- **Desktop says less, and explains on request.** Each setting has one short sentence; when there is more to know, a
  small **?** beside its name shows it while you rest the pointer on it. The same goes for Setup's last step, Host for
  friends and Multiplayer's dialogs.
- **Desktop's Settings are tidier.** Each row has one labelled button; the rest are small icons with a hint (open the
  folder, restore a backup, save for EDOPro, delete). Your decks and banlists fold under "3 decks" until you open them.
  Questions before something you can't undo (Reset, Unlock all cards, deleting a banlist, Sign out everywhere…) are
  dialogs now. Everything that opens a web page shows the little arrow leaving a box.
- **Errors are notifications.** A wrong password, a used invite code, a file that couldn't be read: each shows as a toast
  (with what to do about it, when there is something), on Multiplayer, in Settings and in Setup, instead of a red line
  that a long form could hide. Long server names fit the server list.
- **Host for friends: choose where your server listens.** **Listen on** is every interface by default, or one of this
  PC's addresses (your home network's, a VPN's such as NetBird or Tailscale). **Address to share** shows what friends
  get when you leave it empty, and its **?** explains when to type your public address.

## v0.1.27 (2026-11-27)

- **Dartz joins Kaiba Corporation.** A new opponent on the Yu-Gi-Oh! tab, in three levels: his Seal of Orichalcos
  decks, printed cards normally and the Orichalcos cards he used in the anime while the server plays the anime cards.
  He talks before and during the duel in his own words, and stands, poses and plays his duel scenes as a clothes-store
  mannequin until he has his own art. More characters can follow the same way (#95).
- **The Field Spells the game never had show their own field.** The Seal of Orichalcos, Advanced Dark, Toon Kingdom and
  the other added Field Spells come with their duel field picture, EDOPro's, downloaded with the card pictures (Settings →
  Game → Card pictures). Until then they leave the plain board, where the field used to turn white.
- **A Set Field Spell can be activated.** A Field Spell you Set had no menu to activate it later; it has now, and
  turned face up it shows its field (Sogen's grassland) like one played from the hand.

- **Set cards can be picked when a card needs several.** Brionac, Dragon of the Ice Barrier and other cards that
  pick two or more cards on the field showed the opponent's Set cards as blank slots you couldn't click; they show as
  card backs and can be picked (#90).
- **Black Brutdrago from Tuned Magician** (made a Tuner by Unleash Your Power!) is covered by a test; the crash it
  caused before v0.1.26 is gone (#87).

- **The Extra Deck always asks which monster.** With only one Synchro you could summon, a click on the Extra Deck went
  straight to the materials without naming it; the list now shows it first, and closing it takes you back (#92).
- **The server's own duel prompts speak your game's language.** "Select the monster(s) to use as Synchro Material." and
  the other lines the game has no text for are now in Japanese, German, French, Italian, Spanish and Korean too (#92).
  A card's own options (Enemy Controller's, Elemental HERO Stratos') are still in English.

- **Nobleman of Crossout no longer takes minutes.** When it banishes a Flip monster each Deck is shown to the other
  player; instead of turning every card over one at a time, the chat window lists your opponent's Deck in one line (#94).

- **Each duel says its banlist.** When you pick your deck, the chat window tells you which banlist the duel uses, so an
  opponent's three Morphing Jar in a room on Unlimited no longer looks like cheating.

- **Hosts can add their own banlists, in EDOPro's format.** Drop an EDOPro `lflist.conf` into the server's
  `banlists` folder and restart it: each list in it can be chosen like the game's own (`/p Server banlist NAME`,
  Create Duel, events), and the game's Edit Deck shows its limits (#77, a first step: players' own lists come next).

- **Pick an effect's target on the field.** Mystical Space Typhoon, Dust Tornado and other cards that target one card
  on the field let you click it there, as attacks do, instead of a list of look-alike Set cards; right-click opens the
  list if you prefer it (#91).

- **Dartz hails his trump cards.** He calls out the Seal of Orichalcos and Divine Serpent Geh in the chat when he
  plays them.

- **Your banlist, chosen in Edit Deck.** Edit Deck → Change Regulations is no longer a preview: the banlist you confirm
  there is yours for duels against the computer, at once, without logging in again, and Create Duel starts on it.
  `/p Server banlist NAME` does the same. Auto Duel always uses the host's banlist, so everyone meets everyone, and
  an event under its own banlist checks your deck against it without asking you to change yours.
- **Your own banlists.** Import an EDOPro banlist (`lflist.conf`) in Desktop (Settings → Singleplayer → Your data →
  Banlists, or Decks… under your User ID on a friend's server), up to 3 on a server. Everyone there finds it in Edit Deck
  → Change Regulations from the game's next start; export it back for EDOPro or delete it any time.
- **"There are no valid Decks available." now says why.** The chat window lists what breaks each of your decks under
  that duel's banlist.

## v0.1.26 (2026-11-26)

- **EDOPro decks.** Desktop imports an EDOPro deck file (`.ydk`) into your decks, and exports yours for EDOPro: Settings →
  Singleplayer → Your data → EDOPro decks on your own server, and **Decks…** under your User ID on a friend's server.
  The deck is in Load Deck the next time the game lists your decks. Cards the server doesn't have are left out and
  listed; cards you don't hold are named. Hosts: `decks`, `import-deck` (a `.ydk` file or a `ydke://` link) and
  `export-deck`.
- **The Anime Collection pack.** Blister's sells a new pack while the server plays the anime cards: the anime-only
  cards (never printed), five a pack with a rarer card among them, for 300 BP. It is the only way to get them: they
  aren't in the shop's Rental or Trade Card. With anime cards off the pack isn't on the shelf. `where` names it. Hosts:
  `anime-pack-cost` sets its price.
- **Rarities for the anime-only cards**: 12 Ultra Rare, 13 Super Rare and 25 Rare, picked by their place in the anime; the
  rest are Common. The reveal shows each in its frame.
- **Why a deck can't duel.** The game only says "Invalid Deck" or "There are no valid Decks available."; now the
  server says why in the chat, card by card: "Pot of Greed is Forbidden in Season 16.", "Mirror Force: 2 copies, but
  Season 16 allows 1.", "The Main Deck has 38 cards: it needs 40 to 60.", "You hold 1 Blue-Eyes White Dragon but the
  deck has 3.". It says so when you save such a deck in Edit Deck, when a duel refuses one, and for the new `deck` chat
  command (`deck` checks all your decks, `deck NAME` one).

- **358 more cards from the anime.** Cards the Duel Monsters, GX and 5D's anime showed that the game never had: the
  Advanced Crystal Beasts, Valkyries, Timelords, T.G. monsters, Fortune Fairies, Life Stream Dragon, the Legendary
  Dragon Spells and many more. A host gives them with `give-cards`; with anime cards on, 238 of them play their anime
  versions.
- **Anime-only cards, first batch: Yami Yugi's, Yami Bakura's and Rafael's.** 42 cards the anime showed and that were
  never printed (Magical Pigeon, Necro Wall, Guardian Formation, Summoning Clock and more), played with anime cards on.
- **Anime-only cards, second batch: Seto Kaiba's, Joey Wheeler's and Alister's.** 35 more (Sky Union and Air Fortress
  Ziggurat, Tank Corps and KC-1 Crayton, Toy Robot Box, Clone Dragon, Roll of Fate, Compensation Mediation and more),
  with their Robot, Tank and Player Tokens.
- **Anime-only cards, third batch: Yugi Muto's, Weevil Underwood's and Leon von Schroeder's.** 28 more (Mirage Ruler,
  Turn Jump, Spell Textbook, Weevil's Parasite cards and Infestation, Leon's Little Red Riding Hood, Thorn Princess,
  Seven Kid Goats and more).
- **Tokens the game never had.** Blackwing - Steam the Cloak, Ecole de Zone, Gadget Box, Demiurge Ema, Black Wing
  Revenge and Spirit Illusion join the new cards (and, with anime cards on, Natural Selection, Cell Division and
  Reckless Parasite), with their Tokens (Steam, Mask, Gadget Box, Homunculus, Black Crest, Doppelganger, Selection,
  Cell Division and Parasite Tokens, and the anime Gadget Box's Gadget Token), shown on the field like the game's own;
  a Token that copies a monster shows that monster's Level, Type and Attribute.
- **Anime card fixes.** With anime cards on, Bounce Spell no longer stops when its target is gone, Limit Tribute also
  stops Summons that need two Tributes, Call of the Haunted brings a monster destroyed in battle back with 10% more than its own ATK, growing with each revival (an Equip Spell's boost isn't counted, and applies on top), Take One Chance leaves a card that can't be activated in the Graveyard, Seven Kid Goats destroys the Beast it picks, Iron Cage sends the monster to its owner's Graveyard, Dark Element summons
  Dark Guardian, Advanced Crystal Beast Emerald Tortoise can turn a monster that attacked to Defense Position, Spirit
  Shield negates the attack even with its last Fiend, and Catapult Turtle's effect no longer fails when its target is gone.
- **Synchro Summons with many possible materials** are worked out quickly: with the anime T.G. Cyber Magician (any
  monster in the hand can be a material), finding the summons took the rules engine half a minute or more.
- **Revivals reach further by default, as in the anime.** Monster Reborn and every other revival from the Graveyard or
  banishment brings back a monster that was never properly Summoned (a discarded Ritual Monster, a Synchro Monster sent
  from the Extra Deck). A host who wants the official ruling sets `revival-rule` to `official` (Desktop: Settings →
  Singleplayer → Revival → Official rules); a server that already chose a rule keeps it.
- **With anime cards off, anime-only cards are Forbidden in every banlist** (Unlimited too): Edit Deck shows them with
  the Forbidden mark, and the game refuses a deck with one before you queue, instead of at Select Deck.
- **Unlock all cards happens once.** Desktop shows how many cards you have out of all of them (1,214 / 5,030); after the
  unlock the button reads All cards unlocked, and comes back as Unlock N new only when an update adds cards. Players
  made later start with the unlocked cards, and cards you traded away stay gone.
- **Watching a duel needs a game started with the server's card versions**: after a host switches anime cards on or
  off, a game opened before is told to restart instead of watching duels with the wrong cards.
- **An Equip Spell left with no monster to equip** does nothing instead of failing with a script error.
- **A Spell or Trap moved to the other player's field** (Bounce Spell) shows without the counters it lost, and **a card
  put back on the field from the Graveyard** (Compensation Mediation) no longer shows a Synchro Summon if it was once a
  Synchro Material.
- **A monster made a Tuner by an effect** (Noble Knight's Spearholder) tunes as one in the Synchro Summon's animation.

## v0.1.25 (2026-11-25)

- **The card panel shows ∞ too.** A card with an infinite ATK reads "ATK ∞" in the card panel beside the field instead of
  a long number.
- **Hosted servers update again.** The server's container image failed to build for v0.1.23 and v0.1.24, so servers
  run from it stayed on v0.1.22; this release brings them everything since.

## v0.1.24 (2026-11-25)

- **∞ LP.** Mystik Wok on an infinite ATK gives **∞ LP**, shown as ∞ in the LP disc. Damage, costs and gains leave it
  as it is and show nothing, no number and no reaction, as a hit by a monster with 0 ATK.
- **∞ is one value**, for LP and ATK alike. Half or double of ∞ is ∞ (Solemn Judgment, Riryoku, Megamorph), +1000 or
  -700 leave an ∞ ATK as it is, and ∞ against ∞ is a tie. A card that takes all your LP takes ∞: Ra's "pay all but 1"
  leaves you 1 and gives Ra ∞, De-Fusion gives it back; Yu-Jo Friendship gives both players ∞; "your LP become X" makes
  it X (Life Equalizer, Wiraqocha Rasca). An infinite ATK still takes all LP, ∞ too.
- **∞ damage shows as ∞.** The damage pop-up shows **-∞** (red) for infinite damage and **∞** (cyan) for an infinite
  gain, instead of 99999.
- **Comeback wins count right.** A win after your LP fell to 1000 or less counts as a comeback even when an effect set
  your LP that low (Wiraqocha Rasca, Life Equalizer) or after ∞ (Ra's "pay all but 1").
- **Long number choices work.** A card that asks for an amount from a long list (Wall of Revealing Light, Bark of Dark
  Ruler with a lot of LP) offered only part of it, sometimes nothing; it now offers 255 choices, up to the largest.

## v0.1.23 (2026-11-25)

- **The Gods play their manga versions** with anime cards on: Obelisk, Slifer and Ra, and the Wicked Gods Dreadroot,
  Avatar and Eraser, marked [Manga]. Each has its Divine Hierarchy, so a God is no longer destroyed in battle by a
  stronger ordinary monster, and Obelisk's Soul Energy Max (Tribute two in the Battle Phase) wins the duel. Skill
  Drain negates a God's effects for one turn only, as its text says. A God turned face-down by Book of Moon is still a
  God (Spell and Trap cards can't destroy it) and turns face-up again at the end of that turn.
- **New card: The Winged Dragon of Ra - Sphere Mode.** Tribute it for The Winged Dragon of Ra from your hand or Deck
  with 4000 ATK and DEF. With anime cards on, that is the manga Ra, and it stays on the field with its 4000: it is Ra
  out of its sphere form, so it doesn't go back at the End Phase as other Special Summoned Gods do.
- **∞ on the field.** An infinite ATK shows as ∞ instead of 99999: white when it is the card's own printed ATK (the
  anime Divine Serpent Geh), blue when an effect gave it (Obelisk's Soul Energy Max, Avatar matching it).
- **Infinite is infinite.** Soul Energy Max, the anime Divine Serpent Geh's attack, Ring of Destruction on Geh and
  Avatar risen to infinity take every LP a player has, even tens of millions from Mystik Wok (it used to turn into a
  huge gain). Half of ∞ is still ∞, so the Wicked Dreadroot leaves an infinite ATK alone. The anime Geh's ∞ is its
  printed ATK: Skill Drain negates its effects but leaves the ∞, and other cards' ATK changes (The Seal of Orichalcos,
  Axe of Despair, Shrink, Shield & Sword) don't touch it.
- LP above 99,999 shows as 99,999 and stays right as it changes, and a huge LP change no longer freezes the duel.
- **New card pictures** for the manga Gods (Obelisk, Slifer, Ra, Dreadroot, Avatar, Eraser) and the anime Divine
  Serpent Geh, drawn for YO3 Revival.
- **Your own card pictures, as in EDOPro:** put `<passcode>.jpg` or `.png` in the `pics` folder beside `anime-art` and
  it becomes that card's picture from the next PLAY, for anime and manga versions and the cards the game never had.
- **New cards the game never had:** Ra's Disciple, The Seal of Orichalcos, Divine Serpent Geh, Illusion Gate and
  Underworld Circle. A host gives them with `give-cards` for now. With anime cards on, Divine Serpent Geh and Underworld
  Circle play their anime versions.
- **Anime-only cards**, played when the host turns on anime cards: Orichalcos Gigas, Kyutora, Dexia, Aristeros,
  Deuteros and Tritos, and Arduous Decision. Their text starts with [Anime]. With anime cards off, a deck holding one
  can't duel, and the chat tells you which card to take out.
- Added cards are found by Edit Deck's Search Key filters (Special Summon, Destroy monster...), and their new-card
  reveal shows their rarity's frame.
- Hosts can choose a house rule on reviving monsters that "must first be properly Summoned" (Fusion, Synchro, Ritual
  monsters...), the `revival-rule` setting: the official ruling (the default), cards that say "ignoring its Summoning
  conditions" ignore that too (Illusion Gate takes a Divine Serpent Geh that was only ever sent to the Graveyard), or
  every revival from the Graveyard does, as in the anime (Monster Reborn revives a discarded Ritual monster). Playing
  alone, pick it in Settings, Singleplayer, **Revival**.
- **Smaller downloads:** each edition carries only the card scripts the game can use (about 5,700 files instead of
  19,300), and the developer documents stay on GitHub. Desktop 0.0.9 or older can't update to this version by itself:
  download it again.

## v0.1.22 (2026-11-24)

Multiplayer: update to v0.1.22 to join the hosted server after deployment.

- Updates no longer download by themselves. "Update X is available" in the footer (or **See the update** in Settings,
  About) opens the update's window with what's new and a **Download** button; it then installs when you restart. Turn
  on **Download updates automatically** in Settings, About if you prefer the old way.
- **Restart to install** hides this window right away, so the new version's window no longer opens beside it.
- **Report a problem** now saves one file in your Downloads folder with what you wrote, an optional way to reach you,
  your recent logs (personal details removed), this PC's details and, in Singleplayer, the duels you marked with `bug`.
  Nothing is sent anywhere: send that file to the developer on Discord, privately, or on a GitHub issue.
- In Singleplayer, the `bug` chat command also tells you where the duel's recording was saved on your PC. On someone
  else's server it says the host keeps it.
- Logs are now in one readable format with exact times, so problems are easier to track down.

## v0.1.21 (2026-11-23)

Multiplayer: update to v0.1.21 to join the hosted server after deployment.

- A draw in the rock-paper-scissors against the computer now says so in the chat window: the game asks for another
  hand with no message, which looked like a freeze (#83).

## v0.1.20 (2026-11-23)

Multiplayer: update to v0.1.20 to join the hosted server after deployment.

- Blister greets you in your game's language when you open the shop: the first line was always in English (#84).
- A Starter Deck you delete in Edit Deck stays deleted instead of coming back the next time you open the editor (#85).
  Its recipe stays under Load Deck → Official.
- A booster pack no longer holds the same card twice (#86).

## v0.1.19 (2026-11-22)

Multiplayer: update to v0.1.19 to join the hosted server after deployment.

- The computer Sets its Flip monsters, such as Morphing Jar and Man-Eater Bug, face down instead of summoning them in
  Attack Position, so their effects work when they are flipped (#80).
- Choose the flag others see next to your name: whisper `flag BR` to the server (`/p Server flag BR`) with your
  country's two-letter code, or `flag auto` to follow your game's language again (#81). Others see it at once.
- Fixed: your own game could show you the German flag after you entered the map, whatever your language.
- The shop's avatar items are every part the game has, 104 Duel Disks among them: the player guide now says so (#82).

## v0.1.18 (2026-11-22)

Multiplayer: update to v0.1.18 to join the hosted server after deployment. The hosted server never got v0.1.17 (its
server image failed to build), so this release also brings v0.1.17's changes to it: Shooting Quasar Dragon,
Doppelwarrior's question after a chain.

- Fixed: your opponent's Fusion and Synchro Summons, a computer opponent's included (Jaden's Fusions), showed only the
  light: the summoned monster now appears in the animation (#79). The same fix shows the card when your opponent
  Tributes a Set monster, uses Fusion materials from their hand or activates an effect from their hand.
- Fixed: a monster your opponent Special Summoned face down and then showed you for a moment arrived face up without
  its picture before it turned face down.

## v0.1.17 (2026-11-22)

Multiplayer: update to v0.1.17 to join the hosted server after deployment.

- New card: **Shooting Quasar Dragon**, the first card the game never had. It plays by its real effects (two Synchro
  Monsters and a Synchro Tuner summon it; it attacks once per non-Tuner, negates an activation once per turn and brings
  Shooting Star Dragon when it leaves). Your host gives it for now. Its picture comes with the other card pictures; until
  then it shows a stand-in picture. With anime cards on, it plays as the anime's Shooting Quasar Dragon (when it leaves the field it destroys
  every monster and brings Shooting Star Dragon).
- Fixed: an effect you could use right after a chain resolved was skipped without asking with the default Activation
  Message option, such as Doppelwarrior coming from your hand when Junk Synchron brings a monster back from the Graveyard.
  The game now asks.
- Singleplayer's banlist is now **Unlimited** by default, so any deck works from the start, the character decks
  included. Choose Season 16 (or any other list) in Settings → Singleplayer → Banlist to play by the original rules.
- The Multiplayer tab's server list now updates every 3 seconds while you look at it: online status, players and ping.
- Card pictures moved to Settings → Game → **Card pictures**: the anime cards' and the new cards' pictures, with
  **Download automatically**. Setup's last step has the same tick, ticked, so new players get them in the background
  after setup. While they download, the footer shows the progress; click it to open the group.
- Setup's game check now says "Wine took too long to start" in plain words, and waits longer for a slow first start.
- Edit Deck now lists Blue Rose Dragon: the game's last card was missing from every trunk.
- Hosts and developers: `--duel-field 0:mzone:ID,1:hand:ID` starts every duel between players with those cards in place,
  to test a card without building the board first.

## v0.1.16 (2026-11-22)

Multiplayer: update to v0.1.16 to join the hosted server after deployment.

- New chat command `bug what happened` (`/p Server bug …`): if a card effect went wrong, send it right after the duel
  (or during a duel against another player, on the Opponent tab).
  Your duel goes to the host's staff with your note, and they can play it again exactly as it happened to find the
  cause.
- Chat that never arrived now does: lines on the Opponent tab (before and during a duel against another player), on
  the trade screen's Trade Partner tab and on a chat room's TRADE tab used to answer "That command is not available."
  and reach no one.
- The chat joins the Lobby by itself after you log in, so what you type on the map reaches the room straight away (you
  can still pick another room, or leave it).
- Hosts: every duel is now recorded for two weeks (about 10 KB each; the `recording-days` setting, 0 turns it off), and
  the duels players send with `bug` are kept until you delete them. They show on the Reports page.

## v0.1.15 (2026-11-21)

Multiplayer: update to v0.1.15 to join the hosted server after deployment.

- The Tribute list now shows the opponent's face-up monsters you may Tribute (Soul Exchange) with their faces, not as
  card backs.

## v0.1.14 (2026-11-21)

Multiplayer: update to v0.1.14 to join the hosted server after deployment.

- `where CARD` now names the Special Pack (an Official Event win's prize) for the cards only it gives, such as Malefic
  Paradox Dragon and Malefic World, instead of "no normal route".

## v0.1.13 (2026-11-21)

Multiplayer: update to v0.1.13 to join the hosted server after deployment.

- A Synchro Summon that uses Formula Synchron as a material now treats it as the Tuner it is. Before, the server
  ordered it among the other materials, which could break the game's Synchro animation.

## v0.1.12 (2026-11-21)

Multiplayer: update to v0.1.12 to join the hosted server after deployment.

- **See a pack's cards before you buy it.** The game's website links (the title screen's Official Website, Main Menu →
  Leaderboard) now have a **Packs** page: every booster pack on sale with every card it can give, by rarity, and the odds
  of each rarity. In the chat, `/p Server pack NAME` lists a pack's cards, rarest first; `pack` alone lists the packs.
- The website pages show the server's name and a bar to every page: Home, Leaderboard, Teams, Packs, BP and Events. BP
  says how points come in on the server, Events where tournaments and official events are on the map.
- When a page can't load, you now see why (you're not signed in, the game is still signing in, the server didn't answer
  or took too long) instead of the browser's "connection reset".
- `where CARD` names packs as the shop does ("Pack 1", not "Booster Pack 1").
- Anime cards: each anime card's text now starts with **[Anime]**, so you can see which cards play as their anime versions.
- Anime cards: The Winged Dragon of Ra now shows its anime text. It played the anime effect, but its text was too long for
  the game, which showed the normal card's text instead.

## v0.1.11 (2026-11-21)

Multiplayer: update to v0.1.11 to join the hosted server after deployment.

- Brings v0.1.10 to the hosted server: its update didn't go through (the staff dashboard didn't start, and the server
  went back to v0.1.9 by itself). Nothing else changes for players.

## v0.1.10 (2026-11-21)

Multiplayer: update to v0.1.10 to join the hosted server after deployment.

- The game now gets each reply from the server in one piece. This aims at the shop disconnecting some players
  (#65): the game waits for a whole reply before reading it, and on some Windows PCs it could give up on the shop's
  larger lists instead.
- If the game drops its connection anyway, its log now says why and where. Please send **Settings → Advanced → Export
  logs…** with a report.
- A sign-in or a game connection no longer waits while the server is busy saving.
- If your connection drops while making an account, making it again with the same User ID and password now works and
  shows you a new recovery code, instead of "That User ID is taken".
- A sign-in that can't reach the server says so within about 12 seconds, not 40.
- One lost answer no longer shows a server as Offline until you click RETRY.
- An old website page that stops loading now ends after 30 seconds.
- When a game's connection breaks or it closes with an error, its logs now go to the server you played on by
  themselves, so the host can see what went wrong without asking you for files. Setup asks about it (on unless you
  untick it); Settings → Advanced → **Send logs when something breaks** turns it off. Passwords and keys are never in
  them.
- **Report a problem** sends your logs the same way and puts their report ID in the GitHub form: there is nothing to
  attach any more. In Singleplayer it still saves a file for you to attach.

## v0.1.9 (2026-11-21)

Multiplayer: update to v0.1.9 to join the hosted server after deployment.

- **Destiny Draw** (off by default): in a duel against the computer, once per duel, at the start of your Draw Phase with
  1000 LP or less, the game asks whether to use Destiny Draw; if you do, you pick any card left in your Deck and draw it.
  Say no and you are asked again at a later draw, until you use it. Turn it on in Settings → Singleplayer → Cards, or, as
  a host, with `yo3 set destiny-draw on` (it applies from the next duel). Duels between players and events never have it.
- **The Stadium pays in Special Packs.** Every win in an official event (a duel, or a match) earns a Special Pack of five
  cards no other pack gives (the promo cards such as the Malefic monsters, Dragunity Arma Leyvaten, Blackwing - Zephyrus and
  the Masked Heroes, and the cards you could only rent until now), up to 10 in one event, as a present with a D-Mail from the Host. Your host's BP prizes still arrive when an
  event ends.
- **Event titles.** TRIALIST, ULTRA and ULTIMATE TRIALIST (3, 10, 30 Duelist Trial wins), GUNSLINGER to ULTIMATE GUNSLINGER
  (a best streak of 3, 7, 10, 15), EVOLUTION to ULTIMATE EVOLUTION (30, 100, 300, 500 stars), THE ANNIVERSARIAN, and the
  three CHAMPION titles for first place in a finished event: the numbers are the game's own title texts.
- **Deck recipes.** Beat an NPC for the first time and you get the recipe of the deck it played (Load Deck → Official). The
  22 theme decks, the two other starter decks and the 57 decks of NPCs you can't duel (the shop's shelf can't show them)
  are sold by a chat command: whisper
  `recipes` to the server to see them and `recipes NAME` to buy one with its cards.
- **Other artworks.** Booster packs and Special Packs now sometimes (about one pull in twenty) give another artwork of a
  card, such as Blue-Eyes White Dragon's other pictures.
- **More trades.** Blister's Trade Card list has one more pool, the game's own card list, with cards no booster pack gives.
- The map's **Championship** (Tournament tile) works: your host schedules one with `create-championship` (or the staff
  dashboard's new Championship page) with an entry window and a start time. Opening the tile while entries are open enters
  you (the host may ask for a number of duels played). At the start the lobby shows "Selecting players for entry…", draws
  up to 16 players, and plays a single-day knockout Final (1st Round, Quarter-Final, Semi-Finals, Final) with byes where
  seats are empty; fewer than two entrants cancels it with a D-Mail. The titles Y.O.C. QUALIFIER, Q-FINALIST, S-FINALIST,
  FINALIST and WINNER follow the rounds, the host's BP prizes arrive by D-Mail, and Duel Log lists past Championships
  (its viewer of one shows an empty tree: no replays are kept).
- In a user event or Championship, a player who leaves the janken or the turn order choice now loses the round to the one
  who stayed (both used to be out).

## v0.1.8 (2026-11-20)

Multiplayer: update to v0.1.8 to join the hosted server after deployment.

- Settings → Singleplayer → Your data has **Unlock all cards**: three of every card, in every artwork, for every player of
  your own server. Hosts have the same as `unlock-cards`.
- Anime pictures: the download keeps going when you leave Settings and ends in a toast, a picture that times out or
  arrives broken is tried three times before it's given up, and the progress shows only under the switch, never in a
  dialog. The section under Anime cards is tidier.
- An effect with more than four choices now shows them as buttons, three at a time with "More choices" to see the next
  ones, instead of a card list with the choices written in the chat window.
- More of the hover markers in a duel: pointing at a monster or a card now also shows which Field Spell powers it up,
  which continuous Spell or Trap holds it back (Gravity Bind, Messenger of Peace) and what negates it, both ways.

## v0.1.7 (2026-11-20)

Multiplayer: update to v0.1.7 to join the hosted server after deployment.

- Choices the game's own windows could not show are now asked of you, in steps, instead of being picked for you. A
  monster that can be placed in three or four positions asks Attack or Defense first, then face-up or face-down. An effect
  that makes you declare several Types asks one Type at a time, "Select Type 1 of 2." and so on, without the ones you
  already named. A number the number window cannot hold is narrowed in a few steps of ranges ("1000-75000") until you
  pick the number itself. No card in the game today asks for these, so you may never see them.
- The Stadium's Ultimate Match can be played against the computer: if no other player joins you within about half a minute
  of pressing Ready, a computer opponent plays you instead. A win counts as a star like a win against a player. Hosts can
  change the wait or turn it off with the `ultimate-cpu-wait` setting.

## v0.1.6 (2026-11-20)

Multiplayer: update to v0.1.6 to join the hosted server after deployment.

- Cards from a pack, structure deck or exchange are in Edit Deck right away. Before, the cards you bought only showed there
  after you opened the shop again or signed in again.
- Desktop is calmer. Messages now float as a toast at the bottom of the window instead of pushing the screen around: good
  news goes by itself after a few seconds, a problem stays until you dismiss it, and Settings' jobs show their progress
  there too.
- **Open the game without the launcher** is one tick, asked once in setup (off unless you tick it) and kept in Settings →
  Game. Ticking it sets it up right away; if your game folder is protected, Windows asks for permission then. Say no and it
  simply stays off: PLAY no longer asks you to **Allow** every time.
- Anime pictures now sit right under the **Anime cards** tick in Settings → Singleplayer, shown while it is on.
- A new footer: a red-heart **Support us** on the left, the version in the middle, and **Help** and **Settings** on the right
  (Settings moved there from the title bar). Help opens a small window: read the guide, ask the community, or report a
  problem; every problem's toast also has its own Report link.
- Settings is easier to read: each section is short groups of rows, with the setting's name and one line on the left and
  its control on the right, and switches for everything that is on or off.
- Fixed: **Create account** always has the **Invite code** box now, unless the server says anyone can join (#70). Before,
  it only appeared once the server had answered, so it could be missing.
- Fixed: choosing another game folder in setup no longer asks Windows for permission to tidy a folder another launcher set
  up; the anime picture count refreshes when you come back to it; after Sign out you can type your User ID straight away;
  Cancel during a slow start no longer shows "Start your server first."; REPAIR checks the files again first, so a file you put back yourself turns it back into PLAY.

## v0.1.5 (2026-11-20)

Multiplayer: update to v0.1.5 to join the hosted server after deployment.

- Anime card pictures without anyone hosting them (#60). Settings → Game has a new **Anime pictures** line ("12 of 418"): **Get
  pictures** downloads them (about 10 MB) from ProjectIgnis' picture server when you press it, one card at a time, with a
  count and **Cancel**, and pressing it again only fetches what is missing. **Add pictures from a file…** takes a zip of
  pictures and **Save pictures to a file…** makes one to share with a friend. It all works without any server, so Singleplayer
  gets them too. Pictures show from your next PLAY; a card without one keeps the game's own picture with the anime card's
  stats and text, and pictures you put there yourself are never replaced.
- New **Anime cards** switch in Settings → Singleplayer (off by default): play some cards as they were in the anime. Turning
  it on while pictures are missing opens a window offering to get them (about 10 MB), with a progress bar; the switch stays on
  whichever you choose. It takes effect from the next game start, and an open game offers RESTART THE GAME.
- Desktop now shows a progress bar where it waits: the picture download, an update downloading in What's new, a game starting
  or closing, the setup wizard's folder check, and Settings' longer jobs (a moving band when it can't tell how long).
- Desktop's Settings now says "YO3 Revival's own file in the game folder needs repair. The next PLAY puts it right." when the
  game folder holds our loader without its receipt and "Open the game without the launcher" is on (it only said the next PLAY
  sets it up). The "Starting a game as…" line under Play as another account no longer stays on screen after that game has started.
- Desktop fixes: Cancel or CLOSE GAME during a start no longer leaves a red "The game could not start" notice; a failed
  Play as another account now says so on the Multiplayer tab, with Repair; Escape closes the topmost dialog or list first;
  the sign-in form puts the cursor in its first empty field; a long server name no longer hides its state in the picker.
- YO3 Revival no longer calls its own `winmm.dll` another program's (#65). If the game folder holds our loader (any version)
  but its small receipt file is missing, Desktop now says it needs repair and PLAY fixes it, instead of warning about "an
  unowned WINMM mod" and offering to move it aside. Another program's `winmm.dll` is still named as before. Sorry to the
  players we told otherwise.
- If the game's connection is cut on your PC, the log now says whether the game's side was reading or writing, how much was
  on its way, and whether Cheat Engine, a debugger or a similar tool was running, so a report can show who closed it. Nothing is
  blocked for those tools. If the shop disconnects you, see the [new troubleshooting row](docs/launcher.md#troubleshooting).
- Several games from one launcher (#64): signed in on a server, **Play as another account…** starts another game signed in
  to a different account (the same account twice is refused). Running games are listed with their account and server and
  can be closed one by one; closing the launcher asks, then closes them all. Each extra game has its own ports and
  connection, its own saved settings, decks and duel logs, and on Linux its own Wine prefix, removed when it closes.
  An update waits until every game is closed. Singleplayer stays at one game.
- Hosts: accounts seen on the same PC or network are linked (#64). A duel between them is played but pays no BP and counts no
  record, rating or title, they can't trade or rent to each other, and the dashboard shows an account's linked accounts.
  `linked-accounts off` turns that off, and `games-per-device` (default 1, which changes nothing until you raise it) caps
  the games one PC runs. See [hosting](docs/hosting.md#linked-accounts-and-fair-play).
- Hosts: `clean-game on` makes the launcher refuse to start the game on your server while another program's files or network
  software are inside it, with no Continue anyway (#69). A tidiness rule for friends' games, not anti-cheat. See
  [hosting](docs/hosting.md#clean-game).
- Hosts can turn on anime card versions (#60): `anime-cards on` (a live setting in the admin panel and the command line, off
  by default, at the next duel) makes NPC and player duels play 415 cards by their anime effects (Card of Sanctity, Mirror
  Force, Junk Warrior and others), and the game shows them as the anime cards: type, Level, stats, text and Main or Extra Deck
  (the card profile: every kind of difference is released, from type flags, Spell/Trap kinds, monster types, Main and Extra Deck,
  Level, attribute, race, ATK and DEF to a Monster, Spell or Trap that changes class). Cards and decks stay yours, a changed class moves a card to the other list by itself, and a change of the setting needs a
  restart of the game. Anime artwork is never shipped: put 200x290 PNGs in the launcher's `anime-art` folder. The
  [list](docs/anime-cards.md) names the cards and says why 3 others keep the game's version (Theinen the Great Sphinx's trigger from the Deck, and the two "?" ATK cards Clear Vice Dragon and Blackwing - Aurora, play as the anime has them). When the host changes the
  setting, Desktop offers RESTART THE GAME instead of leaving you with the old cards, and the launcher places the cards of
  your own saved decks in the right lists before the game starts (the first version of a changed deck is kept beside it).
  A game that is still open with the old cards cannot start any duel (Auto Duel, NPC duels, hosting or challenging a duel,
  events): the server refuses it with a chat line telling you to press Play again, so nobody duels with card data that
  differs from what the server plays. With the setting off every game duels as before.
- Two anime cards ProjectIgnis has no real script for are now our own reconstructions, played with the anime setting on and
  marked as reconstructions in the card's text: **Dark Strike Fighter** (Level 7, 2600/1800; once per turn for each copy,
  in either Main Phase, Tribute another monster you control to inflict its Level x 200 damage, and it cannot attack the turn
  you do) and **Fortune Lady Fire** (the official card, but it destroys a monster and burns its ATK whenever it is Special
  Summoned face-up in Attack Position, by anything). Temple of the Kings, Time Wizard and Thousand Dragon keep the game's version on purpose (the list gives the reasons). Skill
  Drain now treats the three Egyptian Gods as the anime has it: the Gods already on the field are negated until that turn
  ends and then come back (Ra's ATK is 0 for the rest of that turn), and a God summoned while Skill Drain is face up is not
  affected. Each activation counts on its own: a second Skill Drain negates the Gods on the field again for that turn. See [the list](docs/anime-cards.md#reconstructions).
- The Stadium on the map now has events (#18). Your host schedules Gunslinger (win streak), Duelist Trial and Anniversary
  Trial (wins), and Evolution and Ultimate Match (stars, played as matches). Open one, press Ready and you are paired with
  another player in the same event, and matched again after every duel until you press Not Ready. Your score for the event
  shows in the lobby and on the result screen, the prize (BP) arrives by D-Mail when the event ends, and Tournament Points
  on My Profile add up from the events you played. Everyone counts as premium here.
- Main Menu's Leaderboard and the team ranking now show everyone's real wins and losses against other players, best first
  (#16). The Leaderboard shows your own country's players when the game opens it with one.
- Hosts: `create-event`, `events`, `edit-event` and `cancel-event` (and a new Events page in the staff dashboard) schedule
  the official events with BP prizes for taking part and for reaching a score, optionally under one banlist. See the
  [hosting guide](docs/guide.md#official-events-the-stadium).

## v0.1.4 (2026-11-19)

Multiplayer: update to v0.1.4 to join the hosted server after deployment.

- Duels can be given up (#57): click your own Deck pile, choose Surrender and answer Yes (from the fifth turn on, as the original game's text says). The other player wins, in NPC duels, Auto Duel and challenge duels; a host who turns Surrender off in Create Duel leaves it out.
- The Extra Deck lights up only when you can summon from it (#16). To look through it at other times, click it and choose See Details.
- Cards that target (a Spell aimed at a monster) now show the lock-on cursor on each target with the aiming marker until the effect resolves, and a shuffled Deck plays the shuffle animation, as the original game did (#52).
- Hosts: the staff dashboard now asks every admin and moderator for an authenticator code (TOTP) after the password.
  A staff account that has not set one up reaches only a setup screen with a QR code and ten one-time recovery codes.
  Sensitive actions (roles, deletions, setup codes and keys, settings, backups, stopping the server) ask for a fresh code,
  and "Sign out everywhere" and new recovery codes are under Settings. A lost phone is fixed on the server with
  `yo3-server staff-mfa-reset USER`. Back up `data/staff-mfa.key` with your other secrets. While staff enroll, `--staff-mfa optional`
  (`YO3_STAFF_MFA=optional` for Compose) keeps password-only sessions for accounts without an authenticator; remove it afterwards.
  Public backup downloads stay off unless you start the server with `--dashboard-public-backups`. See [hosting](docs/hosting.md#staff-sign-in-with-an-authenticator) (#43).
- PLAY checks for other programs running inside the game (#68). Another program's file in the game folder now opens a dialog with **Move it aside** (Settings → Advanced puts it back) or **Continue anyway**, with advice for a broken network setup or security software. A program that changes the game's own connection stops PLAY, since the game can't work with it.
- Opening `yo3.exe` directly now uses the higher resolution your last PLAY used (#16).
- Clicking the launcher's footer version opens Settings → About. The update notice still opens What's new.
- Chat commands: the server now answers a few commands in your own chat window, nobody else's. Send them as a private message to **Server** (`/p Server banlist`; the game keeps `/p Server ` in the box) or start a chat line with `!`. [Playing guide](docs/playing.md#chat-commands).
  - `banlist` shows the banlist your Auto Duel and computer duels use, and `banlist unlimited` (or `season 16`, any name or number from the list) chooses your own, so the Yugi, Jaden and Yusei decks no longer need editing for the host's list (#63). It applies the next time you log in, and Auto Duel only matches players on the same banlist. `banlist default` goes back to the host's.
  - `draw5` (or `draw 7`, or `draw 5 part of a deck name`) draws random cards from your newest deck, to see what an opening hand could look like (#58).
  - `where red-eyes` tells you where a card comes from: which booster packs, structure deck, Blister's Trade Card pool, the shop's Rental or starting deck holds it, or "no normal route" (#55).
  - `report PLAYER reason` tells the host's staff about a player, without leaving the game; a few reports an hour (#44).
- Hosts can set what the shop asks: a booster pack's and a structure deck's BP, the number of cards a Trade Card swap takes, and the Rental's cards, BP and days, as live settings (#16). The staff dashboard has a Reports page for the `report` command, and shows each account's banlist, which staff can change.
- No player can be named "Server", the name the chat commands go to.
- Searching cards in Edit Deck and at Blister's ignores upper and lower case: "red" finds Red-Eyes (#54). A search still looks inside the cards listed; Reset (the circular arrow) lists them all again.

## v0.1.3 (2026-11-18)

Multiplayer: update to v0.1.3 to join the hosted server after deployment.

- GitHub update checks, downloads, the official server list and bug reporting use bundled Mozilla certificates,
  so an outdated Windows certificate store no longer prevents secure connections. If update checks already fail,
  download this version manually once. Windows 7 remains unsupported.

- Play warns when an unrecognized `winmm.dll` is in the game folder, without changing or removing it.
  Connection errors now identify whether the game side or server side failed. The reported shop disconnect
  remains under investigation.

- The playing guide explains which monsters contribute to Junk Warrior's ATK gain, backed by new regression tests.

- Developer tools are grouped by purpose, with a shared local/CI check command, scratch-server setup and Windows VM helpers.

- Release CI uses measured browser/build concurrency on the home runner, reducing component times without
  dropping checks. Local image builds keep their conservative compilation default.
- Adding Rust integration tests no longer makes release images rebuild unchanged third-party dependencies.
  All existing release checks remain required, with an additional cache-invalidation regression.

## v0.1.2 (2026-11-18)

- The staff dashboard’s card picker now shows original game thumbnails and a larger preview with readable original
  effect text. Images stay on the host, load on demand and use a private browser cache; missing artwork never prevents
  giving a card.
- The home runner keeps Cargo build output locally instead of transferring a large Rust cache archive to GitHub.
  The cache is bounded, survives checkout cleanup and leaves installed tools intact; release checks are unchanged.

## v0.1.1 (2026-11-18)

- The Windows game-runtime check now falls back to the game’s own DLL search when Windows rejects newer
  loader flags. This fixes a false “missing DirectX” result on older systems; Windows 7 remains unsupported.
- Dashboard dropdowns now use shadcn controls with keyboard navigation and consistent light/dark styling.
  Settings groups can collapse; searching reveals matching settings. Invalid fields show a specific inline error,
  keep focus on the first invalid input, and clear errors when corrected or reset.
- The staff dashboard has a saved light/dark toggle and a System appearance option. Success, warnings, errors,
  information, fields and dialogs now share a consistent palette in both modes.
- Server settings are grouped by purpose, with readable names and units, group/search/custom-value filters,
  and visible default/custom states. Additional server settings remain available under Audit & other.
- Accounts now have their own dashboard pages at `/accounts/<id>`, with player cards, rewards, access controls,
  profile and moderation sections. Closing an action keeps the account open; balance changes refresh in place.
  Direct links and reloads are supported by nginx, so this routing change ships with a full release.
- Dashboard sign-in now uses the project logo and a compact centered form. Failed sign-ins keep their error
  visible, including after session expiry. Tablet navigation, audit/invite/code/backup rows, log insets and
  backup confirmations now follow the same responsive layout as the account pages.
- Dashboard account/player actions now fit phones and tablets. Long dialogs keep their actions visible, searches
  can be cleared, and card gifts list artworks with icons, an official card-database link and checked copy counts.
- Compatible dashboard changes can deploy automatically from `main` without restarting the game server or requiring
  player updates. The generated API must match the deployed release, and runtime/browser checks precede delivery.
- The dashboard shows its own build alongside the server version and offers an explicit reload when new files are
  available. Open forms stay intact, and missing page files get a recovery message.
- Release and dashboard delivery share a FIFO queue on the `self-hosted, home` runner. Cleanup protects the running
  and previous successful dashboard alongside retained releases, after a disposable package-deletion probe.

## v0.1.0 (2026-11-17)

Hosts: releases now update the configured VPS automatically after all builds pass, with a pre-upgrade backup and
rollback if startup fails. Multiplayer servers require launchers at least as new as their own release; older players
are told to update before playing. Container builds require the latest published release tag at the exact source
commit. After successful deployment, GitHub keeps that release and the previous version, removing older beta downloads
and container versions; the alpha releases (v0.0.x) are always kept. The updater check always starts from the latest published Desktop bundle.

The server container now uses a minimal scratch runtime with its required libraries and health/admin tools, still
running as an unprivileged user. Builds cache compiled Rust dependencies across releases, avoid recompiling for card
override edits and remove duplicate frontend API checks. Temporary files cannot execute or gain privileges; image
checks cover the packaged engine, runtime permissions and actual cards before deployment.

The first beta: a new launcher, accounts with a User ID and password, and a server that can be hosted for real.
Choose **Desktop** for the graphical app or **Scripts** for terminal commands. Both editions include the server, rules
engine and required connection components. Original game files are not included. **Windows 7 is not supported.**

**The beta starts fresh.** Everyone who plays on the same server updates together: a v0.0.x launcher can't join a beta
server, and the beta doesn't read v0.0.x invitation files or saved connections. Your v0.0.x Singleplayer collection is
left untouched in the app's `server` folder, but the beta's Singleplayer starts a new one. Hosts: back up your whole
data folder, with the server stopped, before updating. On Desktop, click the version, then **Review & install…** and
**Download & restart**, as before; from v0.1.0 on, updates download by themselves. See the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.1.0/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.1.0/docs/scripts.md).

- **A new launcher that looks like the game's era.** A first-run setup finds and checks your game, then the main
  screen opens straight away from then on. **Singleplayer** is one PLAY: your own server starts with the game and
  stops after it. Settings, Help, **Report a problem** and plain error messages, with the technical details behind
  **Details**.
- **Multiplayer with a User ID and password.** The project's **YO3 Revival** server is listed already. Add another
  server by address or with an invite link from its host, create
  an account with an invite code, sign in, and stay signed in if you like. Save the recovery code you get at sign-up:
  **Forgot password** uses it, or a reset code from the server's moderators.
- **Opening `yo3.exe` on its own still signs you in,** to whichever you last played. After **Delete Login Data**, the
  game asks for your User ID and password itself, as the original did.
- **Each server keeps its own local game data**, so deck saves from one server don't mix with another's.
- **Updates you can see:** a dot on the version and What's new, downloaded in the background only when the release
  carries the project's signature, and installed when you choose to restart.
- **Host for friends** from the launcher, or on a Linux server with the Server bundle. Hosts get an admin panel, live
  settings without a restart (banlist, life points, clocks, news, registration), moderation (kick, restrict, ban,
  mute, the game's own maintenance countdown), backups with restore, and an audit log of every change. A separate web
  dashboard and a Docker setup with HTTPS are included for servers on a VPS ([deployment guide](https://github.com/usersina/yo3-revival/blob/v0.1.0/docs/deployment.md)).
- **Attacks are aimed on the field.** Hover a monster to aim the arc at it, click to attack, right-click to take the
  attack back, as the original did. Before, a list of targets opened.
- **The card info panel** now shows a hand monster's level, and a Graveyard monster's attribute, Type and level.
- **Fixed:** a duel ended as a loss for the player who was waiting for their opponent's move, when their game had
  gone quiet for three minutes; that player's game also stayed stuck on the field.

## v0.0.26 (2026-11-17)

A duel fix: effects you can use during a phase are asked about again. Choose **Desktop** for the graphical app or
**Scripts** for terminal commands. Both editions include the server, rules engine and required connection components.
Original game files are not included. **Windows 7 is not supported.**

Players and hosts should update: the fix is in the server, so it reaches your duels once whoever runs the server you
play on (your own for Singleplayer, the host's for friends) has updated. Friends on v0.0.13 or later can still join.
Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.26/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.26/docs/scripts.md).

- **Effects you can use during a phase are asked about again** (#53). When Stardust Dragon negated an effect in your
  opponent's turn, its "Special Summon this card during the End Phase" never asked you, and it stayed in the Graveyard.
  When such an effect came up together with another card you could activate, the game's default **Activation
  Message** setting (Semi Auto Cancel) answered No for you. Questions in the Draw, Standby, Battle and End Phases now
  always show on the default setting. You may see the question a little more often, for example when a Set Spell or
  Trap could be activated at the End Phase.

## v0.0.25 (2026-11-16)

A startup fix for Windows 10 version 1809 (LTSC 2019). Choose **Desktop** for the graphical app or **Scripts** for
terminal commands. Both editions include the server, rules engine and required connection components. Original game
files are not included. **Windows 7 is not supported.**

Players on Windows should update; hosts need nothing new. Friends on v0.0.13 or later can still join. Before updating,
close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.25/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.25/docs/scripts.md).

- **The game starts on Windows 10 version 1809 (LTSC 2019) again.** It closed at once with `0xc0000139`, or with
  "The procedure entry point waveInGetDevCapsW could not be located", when opened directly. On that Windows, its own
  sound library loads the `winmm.dll` YO3 Revival puts beside `yo3.exe`, and that file had only the few functions the
  game itself uses. It now passes every other Windows multimedia function on to Windows. The next **Play** updates
  the file in your game folder. If you replaced it with a copy of Windows' own `winmm.dll` as a workaround, delete
  that copy first, so YO3 Revival can put its own back.

## v0.0.24 (2026-11-16)

A duel fix. Choose **Desktop** for the graphical app or **Scripts** for terminal commands. Both editions include the
server, rules engine and required connection components. Original game files are not included.
**Windows 7 is not supported.**

Hosts should update: the fix is in the server, and players need nothing new. Friends on v0.0.13 or later can still
join. Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.24/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.24/docs/scripts.md).

- **Coin tosses and dice rolls are shown.** A card that tossed a coin or rolled a die (Time Wizard, Sasuke Samurai #4,
  Graceful Dice and others) showed nothing, only its outcome, so it could look as if the result was always the same.
  The duel now plays the coin and dice animations with the real result: each coin's face, highlighted when it lands
  on the side you called, and the die's number. The results were always random; now you can see them.

## v0.0.23 (2026-11-16)

A duel fix. Choose **Desktop** for the graphical app or **Scripts** for terminal commands. Both editions include the
server, rules engine and required connection components. Original game files are not included.
**Windows 7 is not supported.**

Hosts should update: the fix is in the server, and players need nothing new. Friends on v0.0.13 or later can still
join. Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.23/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.23/docs/scripts.md).

- **Choosing a monster's position no longer freezes the duel.** When you Special Summoned a monster while your opponent
  (an NPC, or another player) still had another copy of it hidden in their hand or Deck, the position window could
  show no card on either button, with nothing to click. Reported with Doom Shaman; it now always shows the card.

## v0.0.22 (2026-11-16)

A shop fix. Choose **Desktop** for the graphical app or **Scripts** for terminal commands. Both editions include the
server, rules engine and required connection components. Original game files are not included.
**Windows 7 is not supported.**

Hosts should update: the fix is in the server, and players need nothing new. Friends on v0.0.13 or later can still
join. Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.22/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.22/docs/scripts.md).

- **Every pack in the shop can be bought again.** Cards from Blister's **Trade Card** list also showed on the
  **Purchase Pack** shelves, as "packs" at 10 BP, and buying one always said "An error occurred." They are gone from
  the shelves; the real packs, at 100 BP, were never affected, and Trade Card works as before
  ([#46](https://github.com/usersina/yo3-revival/issues/46)).

## v0.0.21 (2026-11-15)

Token fixes. Choose **Desktop** for the graphical app or **Scripts** for terminal commands. Both editions include the
server, rules engine and required connection components. Original game files are not included.
**Windows 7 is not supported.**

Hosts should update: the fixes are in the server, and players need nothing new. Friends on v0.0.13 or later can still
join. Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.21/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.21/docs/scripts.md).

- **Choosing a token's position no longer freezes the duel.** Gorz the Emissary of Darkness's token (and those of
  Fiend's Sanctuary, Phantom Skyblaster and others) showed an empty position window that couldn't be clicked; it now
  shows the token.
- **Sweet Corn's Grain Corn Token now appears on the field.**

## v0.0.20 (2026-11-15)

Fusion Summons fixed. Choose **Desktop** for the graphical app or **Scripts** for terminal commands. Both editions
include the server, rules engine and required connection components. Original game files are not included.
**Windows 7 is not supported.**

Hosts should update: the fixes are in the server, and players need nothing new. Friends on v0.0.13 or later can still
join. Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.20/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.20/docs/scripts.md).

- **Fusion Summons from the hand no longer crash the game.** Polymerization with its materials in the hand crashed
  the game as they swirled into the vortex, whether they were the listed materials or King of the Swamp in one's place
  ([#40](https://github.com/usersina/yo3-revival/issues/40)).
- **Two copies of a card are two materials.** A Fusion Summon with two copies of the same card from the hand
  (Ultimate Ancient Gear Golem's two Ancient Gear Golems) now shows both copies going into the vortex, not one of them
  twice.

## v0.0.19 (2026-11-15)

Safer saves and hosting. Choose **Desktop** for the graphical app or **Scripts** for terminal commands. Both editions
include the server, rules engine and required connection components. Original game files are not included.
**Windows 7 is not supported.**

Hosts should update: most changes are in the server. Players need it too for the game-folder fix in Desktop. Friends on
v0.0.13 or later can still join. Before updating, close the game and stop hosting. Keep your server data and local
game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.19/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.19/docs/scripts.md).

- **Failed account and player saves are now refused.** If the server can't save those changes (a full disk, a
  locked file), a BOOSTERPASS code, a duel's BP, a title, a trade, a rating, a deck upload or an avatar change is refused
  instead of seeming to work and being lost at the next start.
- **One server per data folder.** Starting a second server on the same data (Desktop and Scripts together, or the same
  server twice) is now refused instead of both running and overwriting each other's saves.
- **Changing the game folder no longer gets stuck.** It used to ask you to turn off direct launch first, an option
  that is gone. Now the old folder is cleaned up for you, and a Windows registry entry that was already missing no
  longer stops the cleanup halfway.
- **Tighter checks against modified clients.** A duel closed to watchers can no longer be watched by going around the
  menu, one player can't take both seats of a duel, and an avatar must have the game's own size.

## v0.0.18 (2026-11-15)

Titles to earn, working website links, Auto Card Placing, and opening the game directly with nothing to set up.
Choose **Desktop** for the graphical app or **Scripts** for terminal commands. Both editions include the server, rules
engine and required connection components. Original game files are not included. **Windows 7 is not supported.**

Hosts and players should both update: titles and Auto Card Placing come from the server, the website links need
both, and opening the game directly comes with the app. Friends on v0.0.13 or later can still join. Before updating,
close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.18/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.18/docs/scripts.md).

- **Titles you can earn.** Lose to an NPC, master all its levels, win 10 times against it, play duels, summon high-level,
  Fusion and Synchro Monsters, win with Exodia or after falling to 1000 LP, collect cards, wear an Afro… about 120
  titles now come from playing, each announced in chat. Wear them in Avatar Settings. Hosts can hand out the special
  ones with `yo3-server grant-title`.
- **No more dead links.** Leaderboard, team ranking, the BOOSTERPASS page and the title screen's Official Website used
  to open Konami's long-gone website. They now open a short page from your host's server instead. Both the host and the
  player need this version for it.
- **Auto Card Placing works.** Turn it OFF in **Main Menu → DUEL OPTIONS** and you choose the zone for every monster
  you summon or set and every Spell or Trap you play; ON (the default), the game places them for you as before.
- **Open the game directly, with nothing to switch on.** Press Play once in YO3 Revival and from then on `yo3.exe` or
  its shortcut connects to the server and account you last played on. The "Allow opening yo3.exe directly" checkbox is
  gone. **Delete Login Data** on the title screen signs that PC out until you press Play again.
- **Shop errors explained for hosts.** When a purchase fails, the game only says "An error occurred."; the host's
  server log now says why, which player and which pack.

## v0.0.17 (2026-11-15)

Summons look like the original game's again. Choose **Desktop** for the graphical app or **Scripts** for terminal
commands. Both editions include the server, rules engine and required connection components. Original game files are
not included. **Windows 7 is not supported.**

Only the host needs to update: these changes are all in the server, and friends on v0.0.13 or later can still join.
Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.17/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.17/docs/scripts.md).

- **Summons look like the original again.** Tribute Summons show the tribute leaving, Fusion Summons play the full-screen
  Fusion vortex with the materials swirling away, and Synchro Summons play the original Synchro animation: the Tuner's
  rings, the materials passing through, the monster bursting out of the light. Synchro Summons also use the avatar's
  Synchro line. Contact Fusions (Gladiator Beasts) play the Fusion animation too, and Flip Summons play the avatar's
  summon cut-in.

## v0.0.16 (2026-11-14)

Avatar Settings works again, and Pegasus has met his match. Choose **Desktop** for the graphical app or **Scripts** for
terminal commands. Both editions include the server, rules engine and required connection components. Original game
files are not included. **Windows 7 is not supported.**

Only the host needs to update: these changes are all in the server, and friends on v0.0.13 or later can still join.
Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.16/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.16/docs/scripts.md).

- **Fixed: Avatar Settings had nothing to pick.** Hair styles, eyes, clothes, the duel disk and titles were empty
  lists. Every player now starts with the game's free parts and the BEGINNER DUELIST title, and items bought in the
  shop show up next to them.
- **A new look shows straight away.** Other players see your changed avatar without you logging in again.
- **Pegasus can't read a Millennium Eye holder.** Wear Bakura's Accessories (the Millennium Eye, sold in the shop) as
  Facial Accessory 2, and Pegasus stops seeing your hand and Set cards, and lets you know he's not happy about it.

## v0.0.15 (2026-11-14)

Cards that play by the text on them, and a way to give rented cards back early. Choose **Desktop** for the graphical
app or **Scripts** for terminal commands. Both editions include the server, rules engine and required connection
components. Original game files are not included. **Windows 7 is not supported.**

Friends on v0.0.13 or v0.0.14 can still join a v0.0.15 host: the connection files work together. The card changes
come from the host's rules engine, so they apply once the host updates; the Return button appears for each player who
updates. Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.15/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.15/docs/scripts.md).

- **Cards play by the text you read.** 38 more cards whose rules changed after 2012 now do what the game's own card
  text says: Sangan, Witch of the Black Forest, Sinister Serpent, Rescue Cat, Dark Strike Fighter, Catapult Turtle,
  Goddess of Whim, Brionac and Mind Master have no once-per-turn limit; each Ancient Fairy Dragon, Dewloren, Second
  Coin Toss and Red-Eyes Darkness Metal Dragon can use its effect once per turn on its own; Dark Magician of Chaos adds
  its Spell when it is summoned; Disk Commander draws every time it comes back from the Graveyard; Exchange of the
  Spirit needs 15 cards in your Graveyard only; Makyura lets you activate any number of Traps from your hand, however
  it reached the Graveyard; Ring of Destruction takes any face-up monster in either turn and hits both players for its
  ATK; Chaos Emperor Dragon deals 300 for every card it sends; Temple of the Kings lets every Trap be activated the
  turn it is Set; Mausoleum of the Emperor's LP payment is part of your Normal Summon; Imperial Custom's Continuous
  Traps can't be destroyed at all. Crush Card Virus also checks the cards your opponent draws until their 3rd turn;
  Brain Control takes any face-up monster, Synchro and Fusion Monsters too; Necrovalley lets a card in the Graveyard
  use its own effect; Darkness Approaches keeps the monster's battle position; you pay for Imperial Order only in your
  own Standby Phase, and may choose not to; Future Fusion sends its materials as soon as it is activated; Ultimate
  Tyranno must attack first, and attack every monster; Twin-Headed Behemoth comes back by itself; Night Assailant can
  return another Night Assailant; and Y-Dragon Head, Z-Metal Tank, W-Wing Catapult, Heavy Mech Support Platform,
  Armored Cybern and the Machina Unions follow the old Union rules on your card text (back in Attack Position, and
  the first three only protect from battle).
- **Give borrowed cards back early.** In **Main Menu → Rental Card List**, the **Borrowed** tab now has a Return button
  (the round arrow under the list): pick a rental and press it, and the cards go back to their owner straight away, as
  if its term had ended. It works for rentals from friends and from the shop, and with servers from v0.0.13 on, so
  hosts don't need to update for it.

## v0.0.14 (2026-11-14)

A real banlist by default, and a host setting to choose it. Choose **Desktop** for the graphical app or **Scripts** for
terminal commands. Both editions include the server, rules engine and required connection components. Original game
files are not included. **Windows 7 is not supported.**

Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.14/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.14/docs/scripts.md).

- **A real banlist by default.** Auto Duel and duels against the computer now use **Season 16**, the newest
  Forbidden/Limited list the game has, as on the original server. Hosts can pick another one (or "unlimited") in
  Desktop under **Hosting → Overview → Banlist** (Normal mode shows it with a **Change** link), or with
  `--regulation` in Scripts. The Yugi, Jaden and Yusei character decks hold cards Season 16 forbids or limits, so edit
  them before using them there; your starter deck is fine.
- **Fixed:** Desktop's dropdown lists (Resolution, Connect to…) were see-through, their choices mixed with the page.

## v0.0.13 (2026-11-14)

Duel windows that speak the card's words, a bigger and sharper game, NPC duel logs, fairer clocks and the shop's
Trade Card and Rental. Choose **Desktop** for the graphical app or **Scripts** for terminal commands. Both editions
include the server, rules engine and required connection components. Original game files are not included.
**Windows 7 is not supported.**

**Everyone needs this version:** the connection files changed, so a host and their friends must all update together.
Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.13/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.13/docs/scripts.md).

- **You choose the zones.** Ground Collapse, Seismic Shockwave and the other cards that make zones unusable now ask you
  with the game's own message, and you click the zones; Senet Switch asks where to move. Unusable zones show a red
  cross. Cards you summon, Set or activate fill the middle zones first, as on the original server.
- **You choose the order.** Big Eye and the other cards that put cards back on your Deck, and effects that trigger
  together, let you click them in order; the first click goes on top.
- **Revealed cards are shown.** Ancient Telescope, Reversal Quiz and other looks at a Deck turn its top cards over on
  the pile, a Set card shown to you flips up for a moment, and with Convulsion of Nature both Decks show their top card.
- **Changed Types and Attributes show.** After Scroll of Bewitchment, DNA Surgery or Zombie World, the card's label and
  info panel show the new Attribute or Type.
- **The duel windows speak for themselves.** A card's effect choices now show as buttons with the card's own words
  (Pyramid Energy: ATK or DEF), Synchro Summons ask for "Synchro Material", and a card's own question or hint shows in
  its window. Big Eye no longer asks you to "Declare monster level". Choices with more than four effects still list
  them in the chat window.
- **Duel logs for NPC duels.** A duel against an NPC is now saved like one against a player: find it in Duel Log →
  Latest Duel Logs and press Play to watch it again.
- **Fairer duel clocks.** Your clock no longer runs while the game is still playing animations: your game now tells
  the server when it has finished them, so a slower computer no longer loses thinking time.
- Your avatar speaks its line when you flip a Set card or reveal a hand card to activate it, as in the original.
- **A bigger, sharper game (optional).** Desktop: Advanced → Game setup → Display → Resolution; Scripts: add
  `--resolution 1440x1080` (or `auto`) to `play`. The game keeps its 4:3 shape, with black bars on a wider screen;
  card pictures stay as detailed as their files. Opening `yo3.exe` directly still uses the original size.
- **Trade Card at the shop.** Give Blister 10 cards you don't need and get any card you pick from the first 48
  booster packs.
- **Rent from the shop.** Borrow 5 cards of your choice for 100 BP for 7 days, to try a deck before you build it.
- **Fixed:** a token equipped to Allure Queen stayed on the field after it left.
- **Fixed:** summoning a Psychic with Brain Research Lab's extra Normal Summon could stop the duel with an error.
- **Fixed:** Card Trooper could send a different number of cards than the one you picked.
- **Goyo Guardian plays by its card text:** any Tuner will do for its Synchro Summon, not only an EARTH one.
- **Fixed:** with two Double Spells in your opponent's Graveyard, a duel could freeze or stop with an error.

## v0.0.12 (2026-11-13)

Decks that follow you, an Official deck tab and fixes for getting stuck or thrown out. Choose **Desktop** for the
graphical app or **Scripts** for terminal commands. Both editions include the server, rules engine and required
connection components. Original game files are not included. **Windows 7 is not supported.**

Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.12/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.12/docs/scripts.md).

- **Your decks follow you as soon as you save them.** Saving a deck in Edit Deck (Save or New) now sends it to the
  server, so it shows up in Load Deck when you play from another computer, without using it in a duel first. A
  computer that already has a deck of that name keeps its own copy.
- **Official decks have their own tab.** The Yugi, Jaden and Yusei character decks, your starter deck's original
  recipe and the structure decks you bought are now under Edit Deck → Load Deck → **Official**, which used to be
  empty. Your **Deck** tab keeps your own decks, so they all fit. To duel with an official deck, load it and save it
  with New. Copies you already have stay where they are.
- **Fixed: stuck at rock-paper-scissors.** If your opponent left a duel while you were choosing rock, paper or
  scissors, you stayed on that screen for good and had to close the game. You now see "(name) has disconnected." and
  return to the map, with nothing counted.
- **Fixed: the game closing when the host goes away.** If the host's server stopped or crashed, or the network
  dropped, the game itself crashed. You now see "You have been disconnected" and go back to the title screen. A host
  whose computer went to sleep or lost its network is noticed within about a minute and a half too.
- **Fixed: waiting for an opponent who never shows up.** If your opponent's game closed after choosing a deck, you
  waited for good. After 90 seconds the duel is cancelled and you're sent back. In events, a match nobody joins now
  ends on its own so the tournament goes on.
- **Each server keeps its own decks.** Everyone starts as "Duelist", so joining a second server showed the first
  server's decks (which it might refuse) and skipped its starter deck. Each server now has its own local game data.
  The first server you play on keeps your current decks; any other server starts with your display settings and a
  fresh starter deck.
- **Fixed:** a duel against a computer opponent the server doesn't have now stops at deck selection instead of
  leaving you stuck after rock-paper-scissors.

## v0.0.11 (2026-11-13)

A fairness fix for duels against the computer. Choose **Desktop** for the graphical app or **Scripts** for terminal
commands. Both editions include the server, rules engine and required connection components. Original game files are
not included. **Windows 7 is not supported.**

Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.11/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.11/docs/scripts.md).

- **No more peeking at computer opponents' face-down cards.** In NPC duels the attack-target window and the card
  panel showed a face-down monster's name, art and ATK/DEF. They now show a card back until the card is revealed, as
  in duels between players.

## v0.0.10 (2026-11-13)

Computer opponents that think, talk and have a character of their own, and much smaller downloads. Choose
**Desktop** for the graphical app or **Scripts** for terminal commands. Both editions include the server, rules engine
and required connection components. Original game files are not included. **Windows 7 is not supported.**

Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.10/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.10/docs/scripts.md).

- **No more Node.js inside:** the rules engine is now a small program of its own, built from the same EDOPro core,
  instead of the core running inside a bundled copy of Node.js. Downloads are much smaller and hosts still install
  nothing. Duels play exactly as before: every test duel was played through both engines and they agreed.
  Updating from v0.0.9 or older works as usual from the app.
- **Computer opponents actually play now.** Kaiba and the other NPCs used to summon their first monster and attack
  with everything. They now think about each move: they try their options ahead within their turn, use their Spells
  and Traps (removal when you summon, Ritual Summons, Set Traps waiting for your attack), choose good targets and
  keep blockers up, and they think through your next turn before committing, in about a second at most. They
  play fair: they never peek at your hand, your Set cards or anyone's Deck (with a few famous exceptions below).
- **Each opponent has a character:** Kaiba and Jack Atlas attack relentlessly, Syrus and Luna play it safe, and
  Maximillion Pegasus... reads your mind. His Millennium Eye sees your face-down monsters and Set cards.
- **The heroes believe in the Heart of the Cards:** Yami Yugi, Yugi Muto, Jaden Yuki and Yusei Fudo always draw the
  card they need. Good luck.
- **The opponents talk.** Every NPC has its own lines in the duel's chat window: a greeting, taunts, its big
  monsters by name, its direct attacks, its reaction to a heavy hit, and a word when the duel ends. The heroes call
  on the Heart of the Cards as they draw, and Pegasus tells you which card is in your hand and which one you just
  Set. He is not bluffing.

## v0.0.9 (2026-11-12)

Every card checked against the rules engine, duels that look and sound like the original game, and choices back in
your hands. Choose **Desktop** for the graphical app or **Scripts** for terminal commands. Both editions include the
server, rules engine and required connection components. Original game files are not included. **Windows 7 is not
supported.**

Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.9/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.9/docs/scripts.md).

- **Duels show what the original game showed,** worked out from duel logs recorded on Konami's own server in
  2010–2012: Life Point changes show their number and sound, a Field Spell changes the duel field's background,
  Sets and activations play their effects, and your avatar speaks your Avatar Settings lines when drawing,
  summoning, activating, Setting, ending a turn and taking damage (the game's "speech" duel option turns it off).
  Moves play the right sound, and a surrender reads as in the original.
- **Every card checked:** each of the game's cards now has to load in the rules engine with the game's own Level,
  ATK and DEF, and each is played through a full test duel, as are the decks people used on Konami's server. This
  found and fixed:
  - Barrel Dragon and Red-Eyes Darkness Metal Dragon didn't work in v0.0.8.
  - A deck's second-print Dark Magician or Polymerization silently vanished from the duel.
  - Placing a card on the opponent's field (Give and Take, Black Garden), disabling two zones (Ground Collapse) and
    removing counters from several cards (Cloudian - Altus) could stall the duel.
  - Machina Fortress couldn't be Special Summoned, and Doomsday Token, Grinder Golem's tokens and Slime Tokens never
    appeared.
- **Your choices are yours:** a card with two effects you can activate at once asks which one; an effect's options
  the game has no label for show as cards to pick from instead of the first option being chosen for you; and when
  cards must add up to a Level (Machina Fortress's discards, a Ritual Summon's tributes) you pick them, then confirm
  with a right-click.
- **Replays show both players' cards,** as the original's did, and duel log files match the original's layout.
- **Decks the duel can't play are refused:** a Fusion or Synchro Monster in the main deck (the game's deck editor
  doesn't allow it either), and the 12 game exclusives the rules engine doesn't have (Ulevo, Xexex and others; no
  pack or preset deck holds them).
- Removed the starting-deck onboarding notice from in-game login news.
- Desktop folders now include `yo3-revival.ico` and `yo3-revival.png` for custom shortcuts. The Windows executable
  continues to contain the launcher icon itself.

## v0.0.8 (2026-11-12)

A new look for the Desktop app, BP that shows up right away, and BOOSTERPASS codes you can manage from the app.
Choose **Desktop** for the graphical app or **Scripts** for terminal commands. Both editions include the server,
rules engine and required connection components. Original game files are not included. **Windows 7 is not supported.**

Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.8/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.8/docs/scripts.md).

- **A new look for the app:** calm dark panels with small corner labels and one blue accent, in the spirit of Master
  Duel's menus, over a backdrop of faint circuit traces like the icon's. Logs keep the original game's green-on-black
  chat style, with errors in red and warnings in amber.
- The app has a new Duel Disk icon with a Monster Reborn badge, shown in the app itself, its window and the Windows
  executable.
- **BP shows up right away:** BP from duels and from the host appears in the game on its next screen, without logging
  in again. Before, the game showed new BP only after a purchase or the next login. A gift from the host also arrives
  as a D-Mail "BP received" (the mail icon lights up, even during a duel).
- **Give BP and BOOSTERPASS codes in the app:** Advanced → Hosting → Players & invitations has Give BP for the selected
  account, and a BOOSTERPASS codes section to make codes (random ones too), see who claimed each and when, and remove
  them. The `codes` command lists claim times too.
- **Duel logs in the database:** the replays the game downloads after a duel between players are now kept in
  `server.db` (the newest 1000) instead of loose files. An old `duellogs/` folder is reported as safe to delete.
- **Clearer logs:** errors are red and warnings amber in the app, and in a server terminal. Old `accounts.json` copies
  are reported as a warning that they are no longer read and safe to delete (accounts live in `server.db`).
- **No firewall prompt when playing alone:** your local server only accepts this computer until you save a sharing
  address for friends. Before, Windows asked to allow `yo3-server.exe`, and choosing Cancel quietly blocked friends
  later. If that happened to you, see Connection help in the Desktop guide.
- **Coming from the Scripts edition:** Hosting → Advanced shows which data folder the app uses; choose your Scripts
  `data/` folder there to keep its accounts and BP. Starting while another server uses the same port now says so.
- Fixed: a shop purchase that could not be saved took the BP without giving the cards. Two games on one account
  can no longer buy the same protector or avatar item twice, and BP given during a session can be spent at once.
- Fixed: a command-line (Scripts) server's certificate expired after a year and friends could no longer connect.
  The server now renews it at start, keeping the same identity, so existing invitations and profiles keep working.

## v0.0.7 (2026-11-12)

A smoother Desktop experience, clearer startup errors and bug reports with diagnostics attached automatically.
Choose **Desktop** for the graphical app or **Scripts** for terminal commands. Both editions include the server,
rules engine and required connection components. Original game files are not included. **Windows 7 is not supported.**

Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.7/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.7/docs/scripts.md).

### Built-in bug reports

- Added in-app GitHub sign-in and **Publish bug report**. Reports include version/system details, captured errors and
  linked diagnostic logs automatically; the review keeps the public-sharing notice and action buttons visible.
  The smaller **Exclude chat, decks, paths & addresses** option filters the report while preserving original logs.
- Failed report publishing preserves progress across reopening, reuses uploaded logs and checks uncertain requests
  before retrying. GitHub credentials use the system credential store, with a session-only fallback when unavailable.

### Startup and recovery

- Added **Help & support → Reset local game data…** with **Back up & reset**. The default preserves every player file, saved
  deck and selected deck; an explicit full reset moves the entire client folder into a dated backup. Server data
  and Revival connections are preserved, with running-game and folder-overlap checks before changes.
- Fixed intermittent Windows authentication failures caused by TLS response cleanup. Complete, validated replies
  remain successful when the peer resets during closure; incomplete replies and authentication failures still fail.
- Failed Desktop server startup now stops its own unfinished process and permits another Start. Shutdown waits
  before permitting a restart, including when Desktop reconnects to an already-running server.
- Connection timeouts identify the stalled stage in the logs, distinguishing TCP, TLS and discovery response waits.

### Simpler Desktop controls

- Desktop now uses one **Play** button with checking/starting progress. Choosing a game folder checks it and saves
  successful results automatically; Play rechecks required files, and imported invitations verify the server and account.
- Refined Desktop guidance with inline field errors and visible filenames, failure stages and native codes when
  available. Original launch failures stay visible during background checks. Status colors and contextual help remain
  consistent; formatted update notes scroll separately while restart warnings and action buttons stay visible.
- Direct launch is now a checkbox with contextual repair and clear prerequisites. Normal/Advanced controls fit the
  sidebar, and server/account selection visibly locks while an operation is running.
- Missing required files now appear together as exact paths, with a short antivirus/recovery hint. Local Play and
  hosting recheck the bundled server, Node.js and engine dependencies, including when hosting is already running.
- Error notices show the useful diagnosis directly, with a copy icon replacing the details expander. Normal mode
  has a smaller log box that groups repeats and hides Wine diagnostics; exports preserve the original output.
- Removed empty space in short log panels, release notes and forms, with consistent mode labels and dialog spacing.

## v0.0.6 (2026-11-11)

- Desktop logs open at the newest line and follow new output only while you are at the bottom. Scrolling up keeps
  older lines in view; scrolling back down resumes following. The scrollbar now sits at the right edge in both modes.
- Rust package versions now match the application release: `0.0.6`.

## v0.0.5 (2026-11-11)

A simpler launcher, native Windows startup fixes and more reliable duels. Choose **Desktop** for the graphical app
or **Scripts** for terminal start/play commands. Both editions include the server, rules engine and required
connection components. Original game files are not included. **Windows 7 is not supported.**

Before updating, close the game and stop hosting. Keep your server data and local game Documents; see the
[Desktop update guide](https://github.com/usersina/yo3-revival/blob/v0.0.5/docs/launcher.md#application-updates) or
[Scripts guide](https://github.com/usersina/yo3-revival/blob/v0.0.5/docs/scripts.md).

### Simpler play and hosting

- Normal mode is one screen: choose the game folder, **Validate game**, **Start**, and visible logs.
  Switch to **Advanced** for server connections, hosting and full controls without losing settings or drafts.
- The launcher opens in a smaller, centered window so Version, GitHub and Help remain visible on laptop-sized screens.
- Advanced hosting lists the server's actual CLI flags, including independent `--duel-check` controls, with
  validation and per-option reset. New run flags appear automatically.
- Startup has animated feedback, live logs, cancellation and timeouts. Errors stay visible with details, copy and
  log export; diagnostic failures have their own recovery controls. Missing game files and missing Revival files
  get different repair guidance, and early helper/server failures are captured. A folder-picker fallback allows pasting a path.
- Releases provide **Desktop** and **Scripts** editions for Windows and Linux. Archives remain versioned, while
  their inner folders are `yo3-revival-desktop/` and `yo3-revival-scripts/`. Desktop still downloads and installs
  complete verified updates after confirmation; terminal users get start-server/play scripts and a dedicated guide.
- Script defaults can be overridden for bind/data/log paths. Ctrl+C during early game startup now cleans up.
- The README is a short first-play guide; detailed help is organized in `docs/`, with current screenshots in
  root `screenshots/`. Release bundles keep the same documentation layout and check their links.

### Windows startup and game validation

- Fixed Windows game startup requesting administrator access and then failing to inject the connection DLL.
  Desktop and Scripts now run the game with your normal user permissions.
- Fixed the connection DLL rejecting supported Windows games when ASLR changes their load address. Login,
  starter-deck setup and duel diagnostics now follow the actual image base without disabling ASLR.
- Fixed native Windows path handling: a supported game no longer fails runtime validation merely because its
  resolved path uses Windows' extended-path prefix. Game, connection DLL and direct-start paths use the compatible form.
- Game validation checks the supported v1.153 executable's hook signatures and probes its legacy DirectX/VC++ 2008
  dependencies before startup. Missing runtimes get specific repair instructions.
- DLL startup failures include their native stage and available Windows error/exit codes in launcher details and exported
  logs, with credential redaction. Logs also identify the executable fingerprint and connection mod version.
- Hosting now refuses missing, corrupt or unusable game card/deck data instead of accepting players with an empty
  collection. Fix the host's game-folder selection and retry; existing accounts, decks and identity files are kept.
- Added clear antivirus recovery guidance, including which Revival and game-folder files may need restoring after
  a verified false positive. The app does not change antivirus or firewall settings.

### Login and duels

- **ONLINE** now opens player selection directly. The required connection mod skips the unused original login
  form, including when opening the game through the installed direct-start loader.
- Fixed a local gate disconnect race exposed by automatic login, which could crash the client during connection.
- Fixed monsters such as Fortress Warrior and Shield Wing disappearing after surviving a protected battle.
  They remain visible and usable; destruction is shown only when the rules engine actually removes the card.
- Detailed diagnostics now also enables the duel checker on the next hosted-server start. The checker tracks
  battle animations that hide cards, closing a gap that let occupied but invisible slots go undetected.
- Added real-engine regressions for battle protection and Stardust's legal/illegal Debris Dragon combinations,
  plus simulations using all three original Yusei decks from the installed game.
- Fixed counters being removed during control changes and dynamic monster stats resetting during some swaps.

### Logs and bug reports

- Managed game launches automatically retain game output, connection-mod messages and decoded server packets;
  engine stderr is retained too. No capture checkbox needs enabling before a problem happens.
- Current-session and retained-history ZIP exports include full diagnostic detail by default. Optional
  **Remove personal data** filters only the exported ZIP, leaving local logs available for a later full report.
  Credentials remain scrubbed in every mode; nothing is uploaded automatically.
- Duel diagnostics now compare LP, monster stats, counters, turns and phases, and independently inspect the running
  game's state through the connection DLL. Reports reject missing snapshots and explicitly list coverage gaps.
  Exact engine recordings include deck order, choices and dependency fingerprints for developer replay.
- Detailed duel diagnostics allow cold dependency fingerprinting up to two minutes without extending the
  30-second deadline for game actions. Recording errors no longer claim that the engine and model disagree.

### Development and release checks

- All seven Rust crates inherit shared dependency versions, package metadata, one crate version and common lints
  from the workspace manifest. Resolved dependencies, enabled features and `Cargo.lock` are unchanged.
- Four test fixtures now exercise the same assertions on native Windows as on Linux.
- Publishing requires the final Desktop archive to pass the packaged-updater startup check after tests and builds.
- Fixed packaging with MinGW toolchains whose runtime code exceeds the DLL test fixture's old fixed reservation.
  Regression checks preserve its hook addresses, callback relocation and native Windows section layout.

## v0.0.4 (2026-11-10)

A graphical launcher for playing and hosting from one window. Download the bundle for your system, extract the
whole folder, and open **yo3-revival.exe** (Windows) or **yo3-revival** (Linux). Game files are not included;
Linux players also need Wine. This is still a pre-alpha.

### Play, join and host

- **Play** starts your local server automatically, or connects to a saved friend's server. Import a private
  invitation, or enter a server address and confirm its identity before supplying an account key.
- **My server** manages hosting independently of your game. Create accounts, add players and export private
  invitations without stopping hosting. Advanced interface, port and sharing options stay out of the normal flow.
- **Settings** checks your game folder and required connection components before login. Optional **direct launch**
  lets the original game executable or shortcut use your saved connection, with fail-fast component/server checks
  and repair guidance. The original executable and INI stay unchanged.
- **Activity** shows server and game logs. Export the current session or all retained sessions as a diagnostic ZIP,
  with a size/date preview and credential redaction. Nothing is uploaded automatically.
- The sidebar shows the version, Help and GitHub links. Updates are checked at startup; future updates download,
  verify and install a complete bundle **after confirmation**, with recovery to the previous version if startup fails.
- Fresh players receive a legal, selected starting deck automatically. Setup runs only once; existing decks,
  default selections, unfinished decks, and later manual edits or deletions are preserved by automatic setup.
- The launcher uses native Iced controls, icons, question-mark help and four clear pages. Wine options appear only
  on Linux. Starting a server does not request administrator access or change firewall rules.

### Upgrade from v0.0.3 or earlier

**Stop the old server and back up its entire data folder before upgrading.** Extract this bundle into a separate
folder, set the game folder in Settings, then select your existing data folder under **My server → Advanced**
**before starting hosting**. Accounts, cards, BP and records import into SQLite automatically; original JSON files
remain as migration copies. Keep players' local `Documents/Yu-Gi-Oh! ONLINE 3` folders too.

The revival launcher and connection DLL are now required. Accounts sharing one router remain separate through
TLS authentication. Allow the chosen TCP port (**7443** by default); the old raw game ports and browser `/join`
page are retired. Choose each existing account in **Players & invitations**, export its private invitation, and
send it only to its owner. Existing account credentials and player data carry over.

The GUI keeps its preferences and connections in a separate SQLite database in private application storage.
Self-managed server certificates are maintained when starting through the GUI, preserving the private identity key.
Existing launchers from v0.0.3 and earlier have no updater: download this release manually. The
[illustrated setup and upgrade guide](https://github.com/usersina/yo3-revival/blob/main/docs/launcher.md)
walks through the complete process, backups and rollback limits.

### Other fixes

- Changing a trade after confirmation requires both players to approve the new offer. Existing key-based accounts
  can trade, rental offers check ownership, and collections refresh after another session changes them.
- Refusing deletion of an account's last player preserves that player's friends, mail and rentals.
- An unrelated player cannot enter or cancel another pair's duel. Create Duel keeps the host's chosen banlist.
- Exporting another player's invitation does not switch the account used on Play. Start uses saved settings.
- Game exit, hosting after closing/reopening the manager, Unicode game/DLL paths and cold headless startup behave
  correctly. Missing or incompatible connection components stop startup before account login.

## v0.0.3 (2026-11-09)

Fixes a locked main screen and a crash. Download the bundle for your system below, unpack it, copy the `data` folder
from your old one into it (your accounts, cards and decks), and run it as before.

- Fixed: for a player with a friend (or someone ignored), the main screen stayed locked after login: only the chat
  answered clicks. The game was waiting for an old Yu-Gi-Oh! Online 2 step the server didn't answer.
- Fixed: clicking the eagle icon at the top left crashed the game. It now shows your Duelist premium.
- The "Duels are unavailable" message now says what to do with a release bundle (unpack it again) instead of asking
  for Node.js.

## v0.0.2 (2026-11-09)

BOOSTERPASS codes and BP from the host. Download the bundle for your system below, unpack it, copy the `data` folder
from your old one into it (your accounts, cards and decks), and run it as before.

- BOOSTERPASS codes: the host makes codes (`add-code`) that players type in the game's BOOSTERPASS window (Main Menu →
  BOOSTERPASS) for BP, each account once; the game shows the points and "Acquired Duelist premium!".
- `give-bp` gives BP to one player's account. Both work while the server runs, from the server's own PC.
- The admin commands that need the server stopped now say so instead of having their change overwritten.

## v0.0.1 (2026-11-09)

The first pre-alpha. A private server for Yu-Gi-Oh! ONLINE 3 (ver. 1.153): log in with the original game client and
duel the computer or your friends. Download the bundle for your system below, unpack it and run `run.cmd` (Windows) or
`./run.sh` (Linux); nothing else to install. Then follow the [README](https://github.com/usersina/yo3-revival#readme).

### What works

- Duels against the computer opponents at Kaiba Corporation and between players (Auto Duel, Create Duel, Single and
  Match Mode with side decks, spectating), on EDOPro's rules engine, in the game's own dialogs and animations. Duel
  logs and replays.
- Edit Deck, the starter deck and nine official decks for Yugi, Jaden and Yusei, banlists and a server-side deck check.
- The shop (booster packs, structure decks, protectors, avatar items) paid in BOOSTERPASS Points earned in duels, card
  trades and rentals.
- Chat rooms and whispers, player search, friends and ignore lists, D-Mail, teams, user events (knockout tournaments).
- A join page (`http://HOST:8080/join`) where friends make their own account in a browser.

### Fixed since the first test builds

- The rules engine ships inside the bundle with its own Node.js: no Node.js, Git or curl to install. A duel whose
  engine can't run ends as a draw instead of stopping at the first Draw Phase.
- The game client no longer crashes after a search (Sangan, and any card that adds from the Deck): the server now
  follows the engine's hand shuffles.
- Creature Swap, Magical Hats, Exchange of the Spirit, stolen tokens and Xyz materials show where the engine has them.
- Hovering a monster shows markers on its equip cards and on the cards that target it.
