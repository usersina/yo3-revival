# Desktop guide

> The Desktop window is the launcher of the public beta
> ([#20](https://github.com/usersina/yo3-revival/issues/20)). It downloads updates in the background and installs them
> when it restarts ([#32](https://github.com/usersina/yo3-revival/issues/32), [Application updates](#application-updates)).

Use **Desktop** for a window with setup, a Play button, settings and help. Use [Scripts](scripts.md) if you prefer a
terminal. Both editions include the server, rules engine and required connection components. Game files are separate.

- [Desktop guide](#desktop-guide)
  - [First launch](#first-launch)
  - [Singleplayer](#singleplayer)
  - [Join another server](#join-another-server)
    - [Several games at once](#several-games-at-once)
  - [Host friends](#host-friends)
  - [Settings](#settings)
    - [Card pictures](#card-pictures)
    - [Screen size](#screen-size)
    - [Card switches](#card-switches)
    - [Destiny Draw](#destiny-draw)
    - [Debug duels](#debug-duels)
    - [Banlist](#banlist)
  - [Open the game directly](#open-the-game-directly)
  - [Help and errors](#help-and-errors)
  - [Logs and support](#logs-and-support)
    - [Problem reports](#problem-reports)
  - [Application updates](#application-updates)
  - [Your data and upgrades](#your-data-and-upgrades)
  - [Reset local game data](#reset-local-game-data)
  - [Other programs inside the game](#other-programs-inside-the-game)
  - [Troubleshooting](#troubleshooting)
  - [Windows 7](#windows-7)
  - [Getting the original game](#getting-the-original-game)

## First launch

You need a complete original **Yu-Gi-Oh! ONLINE 3 v1.153** installation and **64-bit Windows 10/11** or **Linux with Wine**.
**Windows 7 is not supported**, but Desktop can run there with a third-party compatibility layer: [Windows 7](#windows-7).
macOS does not have a supported build. [Game installation help](#getting-the-original-game).

1. [Download the latest release](https://github.com/usersina/yo3-revival/releases/latest). Choose the **Desktop**
   archive for your system and extract **all** of it.
2. Open `yo3-revival.exe` on Windows or `yo3-revival` on Linux inside `yo3-revival-desktop/`.
   On Windows, look for the Duel Disk icon with the Monster Reborn badge.
3. The first time, **Setup** opens. It has three steps: **Welcome**, **Game** and **Ready**.
4. On **Game**, YO3 Revival lists the copies of the game it found: Program Files on every drive (Windows), or your
   Wine prefixes, including Lutris and Bottles ones (Linux). Pick one, or use **Browse…** to choose the folder that
   holds `yo3.exe`. On Linux, **More options** sets the Wine prefix.
5. Wait for the checklist. Each line is green, amber (a warning) or red, with one sentence on how to fix it and
   **Details** for the technical text. **Next** opens once nothing is red.
6. On **Ready**, choose whether the game may open without the launcher, whether to put a shortcut on your
   desktop, whether to **download card pictures** (on unless you untick it: [card pictures](#card-pictures)), and whether
   to **send logs when something breaks** (on unless you untick it:
   [problem reports](#problem-reports)), then click **Done**.
7. Click **PLAY**. In the game, choose **ONLINE**, then select your player. [Start your first duel](playing.md#your-first-duel).

![Setup's Game step: the copy found in Program Files and its checklist](../screenshots/setup-game.png)

![Setup's Ready step: direct start, the desktop shortcut, card pictures and problem reports](../screenshots/setup-ready.png)

The checklist:

| Line | Red or amber means |
| --- | --- |
| Yu-Gi-Oh! ONLINE 3, the supported version | No `yo3.exe` in that folder, or another version of the game |
| Game data can be read | `yo3.idx` or the game's data files are missing or damaged: reinstall, or choose a complete copy |
| Wine is installed (Linux) | Wine is missing (the line says how to install it on your distribution), or the chosen prefix doesn't exist |
| DirectX 9 and Visual C++ 2008 runtimes | The line names the runtime to install, then **Retry** |
| Opening the game without the launcher | Amber only: the folder is protected (Windows asks for permission once, the first time it's needed) or read-only (the game then opens only from YO3 Revival) |
| YO3 Revival needs repair | Shown only when YO3 Revival's own files are missing or changed, often after an antivirus scan: **Repair** explains how to restore them |

Later starts are quick: YO3 Revival remembers a fingerprint of `yo3.exe` and runs the full check again only when the
game changed. If the game folder disappears (moved, or a drive unplugged), the main screen says **We can't find your
game** with **Fix**, which reopens Setup at the Game step. Settings → Game → **Change…** reopens it too.

## Singleplayer

![The main screen: Singleplayer, with the Information panel and PLAY](../screenshots/desktop.png)

After an update (or a new game folder), the launcher first prepares the new cards' files for your game, once:
**PREPARING…** with "Preparing the new cards for your game…" counts the characters it draws, then the files it writes;
it takes about half a minute the first time and a few seconds after an update (only the characters that changed are
drawn again), then PLAY is ready.

**PLAY** starts your own server, then the game, and the line above the button names each step; after 30 seconds
without the game, the big button becomes **CANCEL**, which stops what it started: a game that appears while or just after you press it is closed, and PLAY comes back only once the start has settled. A notice about the game ("already running", a failed start) goes as soon as the game's state changes. While you play it is **CLOSE GAME**,
which asks the game to stop and forces it after 10 seconds. Your server stops 30 seconds after the game exits, so a quick relaunch reuses it. If YO3 Revival
crashes, the game keeps playing and your server stops by itself once nobody has played for two minutes. A game opened
without the launcher shows as **PLAYING**, so a second copy can't be started.

Your first legal starting deck is prepared and selected once, without opening Edit Deck. Existing decks and later
edits are kept. See [the playing guide](playing.md) for computer opponents, friends and decks.

The panel shows the [banlist](#banlist) your server uses, with **Change**. Cards you earn in Singleplayer stay on this
PC. If its data can't be opened, the notice offers **Restore a backup** (your server keeps one from each of its last
starts, newest first); Settings → Singleplayer has the backups, a reset and the data folder.

## Join another server

### The Information panel

The panel on the left of the main screen shows news. On **Singleplayer** it is the project's news: a file the project
signs (`deploy/news.md`, published on each change), fetched at start and kept for when you're offline; the launcher's
own lines stand in until the first one comes. On **Multiplayer** it is the chosen server's news (its host's `news`
setting). Both are Markdown: bold, italics, lists, tables and links (only `https` links open, in your browser). A
`progress` block is a progress bar with a link under it, such as a funding goal:

    ```progress
    label: Server costs this month
    raised: 5
    goal: 15
    unit: $
    link: https://donatr.ee/usersina/
    button: Donate
    ```

A goal met turns its bar gold, marked **FUNDED**, with its Donate button quieter; money past the goal shows too
("FUNDED · 147%", the part past the goal brighter, after a mark where the goal is). The first time the launcher sees a
goal met, a light passes once along the bar; it remembers that (`launcher.db`), and a goal that drops below its target
again (next month's costs) shines again when met.

Long news scrolls. The game's own Information list shows the same news as plain words.

The **Multiplayer** tab signs in to servers with a User ID and password ([accounts](authentication.md#accounts)):

![The Multiplayer tab with the YO3 Revival server listed and online, the sign-in form and the server tools](../screenshots/multiplayer.png)

- **The server list**: the official servers (the project's YO3 Revival server, from a list the project signs) and the ones
  you added, the last one you played on first. Each shows whether it is online (the dot: green, amber or red), with how
  many players and its ping, or Maintenance, Offline, Needs a newer launcher, or Identity changed. While the tab is shown
  the statuses are asked again every 3 seconds (v0.1.17 (2026-11-22)), so a server coming back or players joining show without RETRY. The Information panel
  shows the chosen server's news, drawn as Markdown ([the news](#the-information-panel)).
- **Server tools** (the **⋯** beside the list): **Add a server**, and **Remove this server** for one you added. To host,
  open your own server to friends ([Host friends](#host-friends)).
- **Add a server**: paste an invite link a host sent you (`yo3revival://server?…`), or type an address (`host` or
  `host:port`). The line under the box says what it found as you type: the link's server, or the name of the server
  that answers at that address; **Add** works once something is found. Then **Add this
  server?** shows the server's name and address before anything is added: anyone can write a link with any name in it, so add
  it only if you know the host and the address is theirs. **Details** shows its identity, to compare with one the host
  gave you. A link made for you carries your invite code too: making your account opens with it filled in. Only the
  servers on the project's signed list have the **★**; under any other, the address you are signing in to stays in sight
  as "not an official server". A link to a server you already have only chooses it. YO3 Revival checks the identity on every connection after that. If it ever changes, the server's row says
  so and nothing connects: remove the server and add it again only if the host confirms the change.
- **Create account** (under the sign-in, **New here?**): a User ID (3 to 16 letters or digits), a password of 8 to 16
  letters or digits that isn't the User ID, typed twice, and the server's invite code when it asks for one. A list
  under the form ticks each rule green as you type; **Create account** works once all are met and the rules are
  accepted. You then see a **recovery code** once: **Copy** it or **Save** it as a text file, then **I saved it** signs
  you in.
- **LOG IN**: the User ID field has the typing when the form opens (the password, when a saved User ID is filled in). **Save User ID** keeps only the name. **Stay signed in** keeps a sign-in token in your system's credential
  store (Windows Credential Manager, or the Secret Service on Linux), never the password; without such a store the box is greyed out, off, and its **?** says why. Wrong User ID or password get the same message, and repeated tries wait longer each time.
- **Forgot password?**: your recovery code (or a reset code from the server's moderators, who check it's you first) and
  a new password. A recovery code is replaced by a new one, shown once.
- **PLAY** starts the game signed in to the server; **CLOSE GAME** and **CANCEL** work as in Singleplayer. Signed in,
  the panel shows your User ID with a red **Sign out**, which forgets this PC's sign-in. Signing in elsewhere ends this game's session: the newest sign-in wins. PLAY checks your sign-in first:
  if it ended (the server restarted, a moderator, or a sign-in on another PC), **Stay signed in** starts a new one, and
  otherwise you sign in again.

Settings → Accounts lists every server you're signed in to on this PC, with Sign out everywhere and Change password.

### Several games at once

**Since v0.1.5 (2026-11-20).** There is still one launcher per user (a second start brings the open window to the front). Signed in on a
server, **Play as another account…** under your User ID starts another game on that server signed in to a *different*
account: type its User ID and password and press **Play**. The password is used once and not kept, and the other account
doesn't "stay signed in".

**Decks…** beside it lists your account's decks on that server: **Import…** keeps an EDOPro deck
file (`.ydk`) as one of them, in Load Deck the next time the game lists your decks, and each deck's download button
saves it as a `.ydk` file; its pencil renames it (the line becomes a field: Enter or the check keeps the name, Escape or
the cross takes it back, and a name the game can't keep, or one another deck has, is said under it as you type) and its
bin deletes it, after asking in a dialog. The game shows a renamed or deleted deck from your next PLAY, on every PC you play
on; both wait while that account's game is open, which would save the old deck back. Your player must exist first (the game's Select Player); cards the server doesn't have are left
out, and **Show more** on the notification lists them by reason, with the cards you don't hold. Below them, **your banlists**: their **Import…** keeps an EDOPro `lflist.conf` as one of your
own (the game shows it after its next start, in Edit Deck → Change Regulations), each one's download button saves it as an
`lflist.conf` and its bin deletes it, after asking in a dialog. **Since v0.1.28 (2026-11-29):** what went wrong (a wrong
password, a used invite code, a file that couldn't be read) and what was done are toasts at the bottom left, as the
rest of the launcher's notices, not lines in the server panel; a long form scrolls inside it.

- **Games running** lists every game with its account and server and a **Close** for each. Closing the launcher asks first,
  then closes every game it started. Singleplayer stays at one game, against your own server.
- **The same account twice is refused**, with a message, before anything is asked of the server (the server ends an
  account's older sign-in when it signs in again, so the first game would be cut off). That includes the account this
  launcher is signed in as: PLAY is for that one.
- **Each game is its own.** It has its own local ports and its own connection to the server, its own game data folder (the
  game's `options.y3o`, `users` and `players` folders: for an extra game they are in
  `Documents\YO3 Revival\servers\<a number made from the server and the account>`, so each account keeps its own saved
  settings, decks and duel logs next time), and on Linux its own Wine prefix (Wine allows one X display per prefix): a copy
  of the main prefix made when the game starts and removed when it closes. On a file system that can share data between
  files (btrfs, XFS) the copy is nearly free; elsewhere the copy shares the main prefix's `C:` drive instead of copying it.
  The main game keeps the data folder it always had. On Linux that folder is in the prefix's Documents: where Wine links
  it to your own Documents (its default) it is kept after the copy is removed, and in a prefix whose user folders are
  real folders (a sandboxed one) it goes with the copy.
- **Updates and Repair.** An update downloaded in the background installs on **Restart to install**, which waits until
  every game is closed; settings that change the game folder wait the same way.
- **A host can cap the games one PC runs** (`games-per-device`, **default 1**, which changes nothing until a host raises it):
  a second game on the same PC is then refused with "This server lets one PC run 1 game at once…". Hosts can also keep
  accounts on one PC or network from earning together: see [linked accounts](hosting.md#linked-accounts-and-fair-play).

## Host friends

**Open to friends**, under **Your own server** on the Singleplayer tab, opens your own server to
your friends, like a game's "Open to LAN". You play as yourself, with your own cards, decks and record, and your
friends join the same server. Settings' card options (the card switches, Destiny Draw, the revival rule, face-up Defense
Summons) are its rules. It stays open while YO3 Revival is open.

![Your own server open to friends: a friend online with Kick and Ban, an invite link and the address](../screenshots/host-friends.png)

1. Close the game if it is open: opening restarts your server.
2. Turn **Open to friends** on. Your server now listens on your network too, and the panel shows its **Address**.
3. For each friend, click **Copy an invite link** and send them what it copied. Each friend gets their own link: it
   carries a single-use invite code that works for a week.
4. Your friend pastes the link under Multiplayer → **⋯** → **Add a server**: making their account opens with the code
   filled in.
5. Press **PLAY** as usual and duel your friends.

The panel lists the friends online, each with **Kick** (they can sign in again) and **Ban** (asked first; their account
is refused from then on). **Check reachability** asks your server at the address you share. From this PC that also needs
your router to loop the connection back, so a failure there means "maybe", not "no". The footer says **Open to friends**
with how many players are online; click it to come back to this panel. Turning the switch off closes your server to
friends: it stops (friends' duels end as draws) and starts again on this PC only at the next PLAY. Closing YO3 Revival
closes it too, and asks first while friends are online. You are your server's admin in duels (a player on this PC is
one), so **Debug duels** in Settings → Singleplayer lets you use `!dev` there.

**Options** (beside the switch, while closed) holds how friends reach your server; changes apply the next time you open
it:
- **Server name**: the name in friends' lists.
- **Port**: your server's port (**7443** unless something else uses it), for you and your friends.
- **Listen on** (**Since v0.1.28 (2026-11-29)**): where your server takes friends: every interface (`0.0.0.0`) by default,
  or one of this PC's addresses, as your home network's or a VPN's (NetBird, Tailscale), to take friends only there. The
  list leaves out loopback and the bridges of containers and virtual machines, which friends can't reach. Your own game
  then dials that address too.
- **Address to share**: the address friends dial, carried in their invite links. Left empty, it is the address you listen
  on, or this PC's network address (friends on your home network reach it). For friends elsewhere, type your public
  address or a name such as `play.example.com` (see [Friends can't connect](#troubleshooting)).

Only the TLS port needs to be reachable. If another program has it, the panel says so in one line with **Change port**.
**Reset** and **Restore a backup** in Settings → Singleplayer act on the accounts friends made on your server too.

Until v0.1.41, Host for friends (on the Multiplayer tab) ran a second server with its own data in `hosting/`; that folder is left as it was.
For a server that runs without the launcher (an always-on PC or a VPS), use the server on its own: the
[command-line reference](guide.md) and the [Scripts edition](scripts.md#host-friends).

## Settings

**Settings** at the bottom right opens **Settings**; **Back**, **Settings** again or Escape returns to the main screen. **Since v0.1.6 (2026-11-20):** it moved there from the title bar, and each section is grouped rows: a setting's name and a short sentence on the left, its control (a switch for on and off) on the right. **Since v0.1.28 (2026-11-29):** a setting with more to say has a **?** beside its name: rest the pointer on it for the details.
Every change is saved at once and applies at the next PLAY (or your server's next start), without restarting YO3 Revival.

**Escape** closes the topmost thing first (**Since v0.1.5 (2026-11-20)**): an open dialog, then the bell's list or the server tools, then a
Multiplayer form (**Add a server**, **Create account**, **Forgot password?**; a recovery code shown once stays until you
press **I saved it**), then Settings. In a text box the first Escape only leaves the box.

![Settings, Game: the game folder, Verify and repair, the screen size, direct start and the shortcut](../screenshots/settings.png)

| Section | What it has |
| --- | --- |
| Game | The game folder (**Change…** opens Setup), **Verify** (checks the game and YO3 Revival's own files in full, and says how to fix what isn't right), the [screen size](#screen-size), [opening the game without the launcher](#open-the-game-directly) (a tick: pressing it sets it up at once, asking Windows for permission when the game folder needs it), **Add** for a desktop shortcut, and [**Card pictures**](#card-pictures) |
| Accounts | Each server you're signed in to on this PC: **Sign out**, **Sign out everywhere** (every PC signed in to the account must sign in again; asks for the password when this PC didn't stay signed in) and **Change password** (signs every PC out, this one too) |
| Singleplayer | **Card pool**: the presets and the **card switches** (**Legacy Boosters**, **Future Boosters**, **Legacy Episodes**, **Future Episodes** and **Anime Effects**: your own server's settings of those names, [see below](#card-switches); while some anime pictures are missing, a link under Anime Effects leads to Card pictures); **House rules**: **Destiny Draw** (your own server's `destiny-draw` setting, [see below](#destiny-draw)), **Revival** (your own server's `revival-rule` setting: Official rules; Ignoring conditions: all; Anime: any revival, the default; from the next duel, [house rules](rules-privacy.md#house-rules)), **Face-up Defense summons** (your own server's `face-up-defense-summons` setting, off by default: a Normal Summon asks Attack or face-up Defense Position, as in the anime; from the next duel, [house rules](rules-privacy.md#house-rules)), the [banlist](#banlist), **Back up now**, the clock button (restores a backup from a recent start) and the folder button (opens your data folder), **EDOPro decks** (**Import…** keeps an EDOPro deck file, `.ydk`, as one of your player's decks, in Load Deck the next time the game lists them; **N decks** shows your decks, and each one's download button saves it as a `.ydk` file for EDOPro, its pencil renames it in its line and its bin deletes it after asking in a dialog (v0.1.61: the game follows at the next PLAY, on every PC; both wait while the game is open); cards your server doesn't have are left out, and cards you don't hold are named), **Your banlists** (**Import…** keeps an EDOPro banlist, an `lflist.conf`'s first list, as one of your own, up to the server's `player-banlists`, 3 by default; pick it in the game's Edit Deck → Change Regulations after its next start; **N banlists** shows yours, each with a download button that saves it as an `lflist.conf` and a bin that deletes it), **Unlock all cards** (three of every card, in every artwork, for every player of your own server, once; it asks first in a dialog. Beside it, your player's cards out of every card, as 1,214 / 5,030; after the unlock it reads **All cards unlocked**, until an update adds cards, which **Unlock N new** gives), **NPCs** (the language model NPCs play and speak with, and its settings, [see below](#npc-minds)), **Reset…** (starts your Singleplayer data again; the old data is kept beside it, renamed). **Since v0.1.28 (2026-11-29):** whatever can't be undone (Reset, Unlock, deleting a banlist, Reset local game data, and the Accounts page's Sign out everywhere and Change password) asks in a dialog over Settings; Cancel, its × or Escape closes it |
| Advanced | On Linux, the Wine prefix and the Wine program (empty for Wine's defaults; **Save** checks it); **Detailed logs** for your servers; **Send logs when something breaks** ([problem reports](#problem-reports)); **Export logs…** and the folder button beside it (opens the logs folder); [Reset local game data](#reset-local-game-data) |
| About | The version, **Check for updates**, release notes, the project, licences and credits |

### Card pictures

Settings → Game → **Card pictures** (v0.1.17 (2026-11-22); before, **Anime pictures** under the anime switch in Settings →
Singleplayer) holds the pictures of the anime cards and of the [cards the game never had](anime-cards.md#artwork) (Shooting
Quasar Dragon, Divine Serpent Geh and the others your host gives): about 16 MB from ProjectIgnis' picture server. The game's own cards keep their artwork.
With them come the duel field pictures of the added Field Spells (The Seal of Orichalcos, Advanced Dark, Toon Kingdom...),
EDOPro's: the board shows one while its Field Spell is face up. Until it is downloaded, that Field Spell leaves the plain board.

![Settings, Game, Card pictures: the switch, the bar and its buttons](../screenshots/settings-card-pictures.png)

- **Download automatically**: on, Desktop gets the missing pictures by itself, at each start and as soon as you turn it on.
  Setup's last step has the same tick (**Download card pictures**), ticked: untick it to download nothing. Off (the
  setting of a launcher set up before), nothing downloads unless you press **Get pictures**.
- The bar counts the pictures you have ("N of M pictures ready"). **Get pictures** beside it (**Get the rest** once you have some)
  downloads the missing ones, with **Cancel**; each picture is tried three times before it counts as not fetched. The
  download goes on while you use the rest of the launcher: the footer then shows **Card pictures · N of M**, which opens
  this group, and it ends in a toast.
- The upload button after it adds a zip of pictures, and the disk button saves one (rest the pointer on them for their names).
- **Your own pictures, as in EDOPro:** put a card's picture in the `pics` folder beside `anime-art` in the launcher's
  data folder (`%LOCALAPPDATA%\YO3 Revival\pics` on Windows, `~/.local/share/yo3-revival/pics` on Linux), named by
  its passcode (`513000137.png`, `82103466.jpg`), a PNG or JPEG in a card's shape, up to 4096 pixels a side and 24 MB (a
  `pics` folder beside `yo3.exe` works too). It shows from the next PLAY on that card, whether it is an
  anime or manga version or a card the game never had, and wins over every other picture. You can copy EDOPro's
  `pics` folder in as it is. The manga Gods and the anime Divine Serpent Geh come with pictures of their own.
- Pictures show from the next PLAY, and your own pictures are never replaced. Until its picture arrives, a card the game
  never had shows a stand-in picture that ships with YO3 Revival.

**Since v0.1.4 (2026-11-19):** clicking the version at the bottom (now in the middle of the footer, with an "About YO3 Revival" hint) also opens **About**, from Settings too.

### Screen size

Settings → Game → **Screen size** draws the game larger and sharp, in its own 4:3 shape. Menus, text and the duel
field are drawn at the new size; card pictures and backgrounds keep the detail their files have, so they are scaled up.
**Original (1024 × 768)** is the game as it always was. **Fit my screen** picks the largest window your screen holds;
a size such as **1440 × 1080** is the game window's size. If the window doesn't fit, Windows or Wine keeps it smaller
and the game fits inside, with black bars when the shapes differ.

The game's own **Full** screen setting (title screen → **Options** → **Screen**) becomes a borderless window the size
of your screen, the game centred with black bars beside it: on a 1920 × 1080 screen it is drawn at 1440 × 1080.
Changing **Screen** there closes the game, as it always has; the mode applies the next time you play.

The size applies at the next PLAY. If the higher resolution can't be used with your game files, the game doesn't start:
choose **Original** to play.

**Since v0.1.4 (2026-11-19):** opening `yo3.exe` [directly](#open-the-game-directly) draws the game at the size the last PLAY used (the
loader sets it up before the game makes its window). Change the size in Settings, PLAY once, and the next direct start follows.
A game this can't scale just opens at its own size.

### Card switches

Settings → Singleplayer's **Card pool** group holds five switches, your own server's live settings of the same names
([what each holds](added-cards.md#the-card-switches)). Above them, five presets set them all at once: **2011 game**
(everything off: the game's own cards, a new server's choice), **Printed cards** (both Boosters groups: what a server
had before the groups), **Game's era** (Legacy Boosters, Legacy Episodes and Anime Effects), **Everything**, and
**Custom**. Exactly one is lit: the preset the switches match, else Custom. Any mix that matches no preset is your
Custom mix and the launcher remembers the latest one, so after trying a preset, **Custom** puts it back (greyed out until
you have made one). The four groups are a grid, Legacy and Future by Boosters and Episodes, with Anime Effects under it:

- **Legacy Boosters** and **Future Boosters**: the printed cards the game never had, up to 5D's and
  from ZEXAL on ([the list](added-cards.md)). Off on a new server; a server from before the groups keeps them on.
- **Legacy Episodes** and **Future Episodes** (off by default): the cards only seen in the anime, up to 5D's (with the
  manga's and the Boss Duel cards) and from ZEXAL on.
- **Anime Effects** (off by default): some of the game's own cards play as they were in the anime ([the list](anime-cards.md)).

Each shows what the server has (asked of it while it runs, read from its saved settings while it is stopped) and writes it
the same way. A group off, its cards stay in your trunk and decks but are Forbidden in every banlist, a deck with one
can't duel (Select Deck names the card and its group in the chat), NPCs play other cards in their place, and its packs
leave the shop. Nothing is deleted: turning it back on restores everything. A change takes effect from the next game
start; with the game open, **RESTART THE GAME** appears on the main screen.

Bringing anime cards into play (an Episodes group or Anime Effects, by a switch or a preset, when none was on) while
some pictures are missing opens a dialog: what is about to be
downloaded (about 16 MB from ProjectIgnis' picture server, how many of the cards still have no picture, that a card
without one keeps the game's artwork), **Get pictures** (the dialog closes and the bar under the switch shows the
download; the result is a toast) or **Not now**. The switch stays on whatever you choose, and
[Card pictures](#card-pictures) downloads later. A server you join never shows these switches: its host decides.

### Destiny Draw

Settings → Singleplayer → **Destiny Draw** (off by default) is your own server's `destiny-draw` setting, read from and written to it
the same way as the card switches. It takes effect at your next duel, with no restart, against the computer and against friends on your
server: once per duel, when you are in danger at your Draw Phase, the game asks whether to draw one of the cards you tagged
Destiny ([when, and how to tag them](playing.md#destiny-draw)). A server you join never shows this switch: its host decides.

Its moment on screen is a setting of this PC, Settings → Game → **Destiny Draw animation** (on by default, from the next PLAY,
also for a game opened directly): off, the card comes as a plain draw, on every server you play on.

### Debug duels

Settings → Singleplayer → **Debug duels** (**Since v0.1.30 (2026-12-01)**, off by default) is your own server's `debug-duels`
setting, kept the same way. From your next duel against the computer, `!dev` commands in the duel's chat put any card
anywhere, summon it (ignoring its conditions if you like), move or clear cards, set LP, draw and mill, and `!dev field`
prints the board as a `--duel-field` line: to try a card or recreate a bug. `!dev help` lists them
([the commands](guide.md#live-settings)). A duel where you used one counts for nothing (no record, BP or title). Host for
friends has its own switch for the server you host.

### NPC minds

The whole picture, for any host: [NPC minds](npc-minds.md).

Settings → Singleplayer → **NPCs** (v0.1.46 (2026-12-07), #126) sets up the language model your own server's NPCs will play and
speak with (#117; NPCs speak with it from the duel's chat, #123, and play their moves with it, #121). **Language model**
is a list: **None** (the default: NPCs play and speak as before), then the providers you added, as many as you like
(#130). Picking one uses it; **Add…** opens the dialog for a new one and **Edit…** the one used (one whose key can no
longer be read says what it needs and opens its dialog when picked): a **Name**, the **Service** (OpenAI, Anthropic,
Google Gemini, DeepSeek, OpenRouter or OpenAI-compatible), the
**Address** (the named services' own, shown; an OpenAI-compatible one's typed, such as Ollama's
`http://localhost:11434/v1`), the **API key** (with **Get a key** to the service's keys page) and the **Model**, searched
in the list the service gives (OpenRouter's lists without a key, with **Free ones only**). A saved key is never shown
again: its field says it is saved, and a key typed there replaces it. **Test** checks that the service answers, takes
the key and that the model replies; its result shows under it, each step on one line and, when one fails, what to do
and the service's own words. **Show the request** shows the request Test sends as a `curl` command, the key hidden;
**Copy, with the key** puts it on the clipboard with the real key, to try it in a terminal. **Save** keeps it and NPCs
use it. Beside a saved provider's name, the copy icon duplicates it, key too (to try another model), and the bin
takes it out of the list after a confirmation. The keys are
kept encrypted by your own server, never by the launcher.

Once a model is set up, the group shows **How NPCs play** (Duel bot only, the default; Guided by the model; Model's own
choice; Plays as the character), **NPCs talk with it**, **Which NPCs** (**Choose…**: every NPC, those an update adds too, or the ones you
tick in a list) and **Limits** (**Change…**: how long one answer and one turn may take, how many calls a duel may make,
and the model's weight against the duel bot). Each is your own server's `npc-llm-*` setting
([the settings](guide.md#live-settings)), kept the same way as the switches above, from the next duel.

### Banlist

Settings → Singleplayer → **Banlist** sets the Forbidden/Limited list your own server checks decks against. Auto Duel
and duels against the computer use it, and Edit Deck shows it as the **Latest Regulation**. **[Revival Season](banlist.md)**
is the default. Choose **Unlimited** to play without banned or limited cards, or choose one of the game's original lists
such as **Season 16**. **Create Duel** can still pick another list for one duel. Change the setting while the game is closed.
It applies at your server's next start. On a server, each player can choose their own with `banlist` in the
game's chat ([chat commands](playing.md#chat-commands)); the host's list is the one before they choose.

## Open the game directly

With **Open the game without the launcher** on (Setup's Ready step, or Settings → Game), PLAY sets things up so that
`yo3.exe`, or its Start menu or desktop shortcut, plays what you last played here, without this window. On Windows,
the original game asks for administrator rights each time it is opened this way (PLAY here doesn't); answer Yes. Each PLAY,
Singleplayer or Multiplayer, keeps it up to date. Settings → Game says whether it is set up, or that the next PLAY does
it.

- **Singleplayer:** your own server starts with the game if it isn't running, and stops about 30 seconds after the
  game closes. If it can't start, the game says "Failed to connect to server.".
- **Multiplayer:** with **Stay signed in**, the game goes straight to Select Player. Without it, or once that sign-in
  has ended, **ONLINE** shows the game's own login screen: type your User ID and password there. **Save Password**
  keeps this PC signed in (the next start skips the screen); **Save User ID** fills in your User ID next time. The game
  never stores the password itself. A wrong password gets "Incorrect User ID or
  Password", a ban "This User ID is currently restricted.", a server that is down or in maintenance "Failed to connect
  to server."; a server that needs a newer YO3 Revival adds one line saying to open it and update.

The setup adds an owned `winmm.dll` loader and a small receipt beside `yo3.exe`; the game's own files are never
changed. Your sign-in stays in the system's credential store (on Linux, also in the game's Wine prefix), never a
password. The connection helper is copied into the app's own data folder, so moving or updating YO3 Revival leaves
direct start working; if that copy is gone, the game opens offline and one line says to open YO3 Revival once. It never
replaces another mod's file of that name: the setting then says so, and PLAY here still works. It is a tick, in Setup's last step (off for a new player) and in Settings → Game:
pressing it sets it up at once, and in a protected game folder Windows asks for permission then. Say no and the tick
stays off, with one quiet line; nothing asks again at PLAY (**since v0.1.6 (2026-11-20)**: before, each PLAY's notice offered **Allow**). If
it was on but the game folder lost its files, Settings → Game says so beside the tick, with **Ask again**. Turning the
setting off takes the loader out of the game folder again.

A game opened this way has the same cards and artwork as PLAY: the cards added after the original game and the
downloaded card pictures (**since v0.1.55**: before, those cards showed blank, with "?" for ATK and DEF). The first
start after an update, or after the server added cards, waits a little longer at the logos while YO3 Revival prepares
them. If it can't, a message says so: close the game and press PLAY here.

When a game opened this way couldn't play (its server didn't start or refused the sign-in), YO3 Revival's main screen
says so once, the next time it is open with the game closed, with the technical reason behind **Details**.

**Delete Login Data** on the game's title screen ends this PC's saved sign-in for the server you last played on: the
server forgets it too, and the game's saved User ID is cleared. Singleplayer has nothing to delete. After an update,
YO3 Revival's next start gives a game opened this way the new version's files by itself (**since v0.1.56**: before,
that waited for a PLAY), unless the game is open then or the game folder needs permission: then the next PLAY does it,
as it does after a changed Wine prefix. Choosing another game folder takes it out of the old one first.

## Help and errors

**Help** at the bottom right, beside Settings (**since v0.1.6 (2026-11-20)**), opens **Need a hand?**: **Read the guide**, **Ask the community** (the
project's discussions) and **Report a problem**. The guide is inside the launcher, a topic at a time: getting started, Singleplayer,
Multiplayer, hosting, settings, the common problems and where to talk with other players (the project's
[discussions](https://github.com/usersina/yo3-revival/discussions)). Its **Report a problem** starts a report.

**Support us**, the red heart at the bottom left, says how to help the project: its discussions, and a donation link. YO3 Revival
is free, and giving changes nothing in the game.

Every error is one plain sentence with one action: its own (**Retry**, **Fix**, **Repair**, **Restore a
backup**) or **Report**. It shows as a toast above the footer (bottom left on the main screen, clear of PLAY; bottom right in Settings), so the page never moves
(**since v0.1.6 (2026-11-20)**): good news goes by itself after a few seconds, a problem stays until **Dismiss**. Settings' jobs show
there too, with a waiting bar. Those about both tabs (a game opened without the
launcher that couldn't play, an update that didn't install) go to the **bell** in the title
bar, which counts the new ones; click it to see them. **Help** opens the topic for that error. **Details** shows the technical text, with your
folders written as names such as `<game>` or `<app data>`. A long message is cut short: **Show more** opens the rest,
and good news with more to read stays until you dismiss it.

Every notification, wherever it showed, is also kept in the bell's list: the newest hundred,
across restarts, each with when it came; the same message twice moves to the top instead of showing again. Each has a
**Copy** button (the message, its details and when, for a friend or a bug report) and a **✕** that slides it away;
**Clear all** empties the list.

![Help: the guide inside the launcher](../screenshots/help.png)

## Logs and support

**Report a problem** (in **Help** at the bottom right, in the guide, or on a problem's toast):

![Report a problem in Singleplayer: Save as a file, and Save report](../screenshots/report-a-problem.png)

1. Say what you were doing and what went wrong, and, if you'd like an answer, how to reach you (optional). Your recent
   logs and this PC's details go with it, with personal details removed.
2. Under **Where should it go?**, pick one (**Since v0.1.32 (2026-12-01)**):
   - **Send to *server***, for each server you're signed in to in Multiplayer: the report is filed there. Its line says
     who reads it: on the YO3 Revival server, the developer (picked for you when you're signed in there); on any other
     server, only its host. A server that can't be reached, or whose host takes no reports, stays in the list greyed
     out, with that reason as its line. In Singleplayer, on a server you host yourself, or when you aren't signed in,
     there's no server to pick, and one line says so.
   - **Save as a file**: **Since v0.1.22 (2026-11-24):** one file in your **Downloads** folder: what you wrote, your
     recent logs (this session's and the latest game's), this PC's details (system, processor, memory, graphics card)
     and, in Singleplayer, the duels you marked with `bug` ([what's inside](report-format.md)).
3. Press **Send report** or **Save report** (the button says which). The window then confirms it, says who can read it,
   and offers the next step:
   - sent: the report ID with **Copy ID**. On the YO3 Revival server, **Post it on GitHub** fills the ID into the public
     form, with nothing to attach; on another server, **Also save a file** makes the file for GitHub too.
   - saved: the file with **Open folder** and **Copy path**, and **Post it on GitHub** (the public form, filled in: drag
     the file into it).

Reports on GitHub are public, and the file can still hold player names, chat and decks, so look through it before
posting it there.

### Problem reports

When a game's connection breaks or the game closes with an error, YO3 Revival's helper sends that game's log to the
server you played on, before signing out. The host reads it by its report ID, beside the server's own log of the same
minutes, without asking you for anything. The bell says it was sent, and to which server (**Since v0.1.32 (2026-12-01)**); the
game's log says the ID (`Problem report R-… sent to …`), and Report a problem's file lists the recent ones. A game that
ended well sends nothing, and neither does one on a server on this PC, Singleplayer's or one you host (**Since
v0.1.32 (2026-12-01)**): its logs are here already, and Report a problem saves them.

The logs never hold your password, keys or tokens: they are removed when written, and again by the server. They do
hold your player names and what the game did. Untick it in Setup, or turn off Settings → Advanced → **Send logs when
something breaks**: it applies to the next game, and to a game opened [without the launcher](#open-the-game-directly)
too. A host can refuse them all (the server's `problem-reports` setting).

"Personal details removed" means players' names, ids, chat, mail and profile texts are blanked out of what the game
logged, and your PC's paths and network addresses are masked; what the game did (each screen it opened, each reply it
read, its language, files and errors) stays, so a report shows how far the game got.

Settings → Advanced → **Export logs…** saves the logs in a ZIP of your choosing, also with personal details removed;
The folder button beside **Export logs…** shows them. **Detailed logs** makes your servers write more (their debug level) from their next
start; turn it on to reproduce a problem for a report, then off again.

Logs rotate at 2 MiB and are kept for up to 14 days or 100 MiB. A remote player's export can't include the host's
server logs: the host exports those separately. For a duel bug that needs state checks and exact replay, the host runs
the server with `--duel-check` ([developer replay and validation](development.md#duel-diagnostics)).

## Application updates

YO3 Revival checks for a new release when it starts and every 6 hours while it is open (Settings → About → **Check for
updates** asks at once). When one is out:

- **"Update X is available"** beside the version in the footer (with a dot). Clicking it opens the **Update to X**
  window: that version's section of the [changelog](https://github.com/usersina/yo3-revival/blob/main/CHANGELOG.md),
  where it is, a **Download** button and a link to the release page. Settings → About's **Check for updates** opens the
  same window (**See the update**). **Since v0.1.22 (2026-11-24):** nothing downloads until you press **Download**, unless you turn
  on **Download updates automatically** in Settings → About (off by default; before, every new version downloaded by
  itself). While it downloads the footer says "Downloading update X…", then "Update X is ready: restart to install".
- **It downloads in the background, only if the project signed it.** Each release carries `SHA256SUMS` and the
  project's signature over it, `SHA256SUMS.sig`. Before downloading, YO3 Revival checks that signature with the
  project's key, which is built into the launcher, and checks that the signed list has the same SHA-256 that GitHub reports
  for the archive. The download is then checked against that SHA-256. A release without the signature, or with a
  signature or checksum that doesn't match, is refused with the reason, written to the logs and never installed; the
  window's **Download** tries again. The new
  version is unpacked beside this one: your settings, accounts, decks and server data stay where they are, and game
  files are never part of an update.
- **A ribbon above PLAY: "Update X is ready · Restart to install".** **Restart to install** (or the same button in the
  Update window) hides this window at once, opens the new version and closes this one once the new window is up (if the new version doesn't start, this window comes back). If you are hosting for friends it asks
  first, because restarting stops your server.
- **Never while the game runs.** While you play, the ribbon says the update installs after you close the game. Closing
  YO3 Revival is enough too: the next time you open it, it installs the update before its window opens (and waits again
  if a game is still open).
- **If the new version doesn't start,** this version stays, says "Update X didn't start, so YO3 Revival kept
  version Y" with the reason behind **Details**, and doesn't download that version again by itself (the release page
  still has it).
- **A server that needs a newer YO3 Revival** shows **UPDATE** on its Play button in Multiplayer, which opens the
  Update window (or the release page before the update is known). Each server names the oldest launcher it accepts (`min-launcher`). Let the
  signed update finish, then restart to install it. Your original game files do not need replacing. Singleplayer
  runs your own bundled server; other servers have their own version requirement.

You can still update by hand: download the new Desktop archive and extract it in place of the old folder, with
YO3 Revival closed. Your settings and data are kept in the app's storage.

**From v0.0.21 or older:** those versions update to the beta as before: version → **Review & install…** →
**Download & restart**. They
don't check signatures, only GitHub's checksum. After the update, the shortcut or folder you opened the old version
from still opens the new one, because the old version hands over to the installed update. Your settings stay in the
same `launcher.db`, and the old version can still read it. Keep that original folder: it is what the shortcut opens.

Archives have versioned filenames, but stable inner folders: `yo3-revival-desktop/` and `yo3-revival-scripts/`.
Do not overwrite a running bundle. [Scripts updates](scripts.md#updates) are manual.

## Your data and upgrades

App storage is `%LOCALAPPDATA%\YO3 Revival` on Windows and `${XDG_DATA_HOME:-~/.local/share}/yo3-revival` on Linux.
The folder buttons in Settings → Singleplayer (beside **Backups**) and Settings → Advanced (beside **Export logs…**) open parts of it.

| Location inside app storage | Contents |
| --- | --- |
| `launcher.db` | Settings and your Multiplayer servers (never a password) |
| `singleplayer/` | Your own server: `server.db` (accounts, cards, decks, BP, mail, duel logs), `server.crt` and `server.key` (its identity), `backups/` |
| `hosting/` | Host for friends' second server, until v0.1.41: left as it was, no longer used |
| `logs/`, `profiles/` | Diagnostics, and the private files the game's helper reads (no keys or passwords: those are in the system's credential store) |
| `reports/` | Report a problem's file when this PC has no Downloads folder |

Each server start makes a consistent database backup under its folder's `backups/`. These backups exclude the identity
key: to keep everything, back up the **whole folder** with the server stopped. Players should also back up their local
`Documents/Yu-Gi-Oh! ONLINE 3` folder, which holds editor-only deck saves, and `Documents/YO3 Revival/servers/`,
which holds the same for every server after the first ([details](playing.md)).

The beta starts with new data: it doesn't read a v0.0.x Desktop's hosting data or invitations. Restore only with the
server stopped. Older releases can't read newer data; downgrading needs the backup taken before the upgrade.

## Reset local game data

For broken game preferences or saved stock login details, close every game window and choose Settings → Advanced →
**Reset local game data** → **Reset…**, then in its dialog:

- **Display and login** resets the game's options and cached stock logins, keeping player files, saved decks,
  deck selection and starter setup markers.
- **All of it** moves the whole local folder into the backup, and the game makes fresh files next launch.

Server accounts, cards and BP stay on the server either way. Dated backups live in `.yo3-revival-backups/` beside the
game's local data folder in Documents; a full backup contains the original folder as `data/`. Windows Documents
redirection and the chosen Wine prefix are respected. Wine prefixes can share this folder, so close games in other
prefixes too. Reset works on `Documents/Yu-Gi-Oh! ONLINE 3`, the folder of the first server you played on; other
servers' folders under `Documents/YO3 Revival/servers/` are left alone.

To restore, close the game and move newly created files aside first. For a full reset, move the backup's `data/`
folder back to the original location; for the settings reset, move `options.y3o` and `users/` back from the backup.
Keep backups private: they can contain personal files and cached stock login details.

## Other programs inside the game

**Since v0.1.4 (2026-11-19).** Each PLAY, before the game is released, the connection DLL looks at what else runs inside it: other programs'
`.dll` and `.asi` files in the game folder, the programs Windows loaded into the game from outside its own folders, whether
anything has redirected the game's network functions, and the 32-bit Winsock providers the game's connection goes through
(the game is a 32-bit program; YO3 Revival's own helper never uses that list). Nothing on your PC is changed by looking, and
overlays and drivers that only sit in the game are not reported to you (they are in the logs for a problem report).

If something is found, a dialog says so in plain words, with the technical text behind **Details**:

- **A file in the game folder** (a mod loader, a plugin, a `winmm.dll` that isn't YO3 Revival's; YO3 Revival's own loader is recognised by its mark, with or without its receipt, and is never offered here): **Move it aside** renames it
  to end in `.yo3-disabled`, after you confirm, so Windows no longer loads it. Nothing is deleted; Settings → Advanced →
  **Files moved aside** lists each one with **Put back**. In a protected folder Windows may refuse the rename; move the
  file out yourself then.
- **A Winsock provider that isn't Microsoft's** (often from an old VPN, an ad blocker or security software): the dialog
  gives the command `netsh winsock reset`, which you run in a Command Prompt opened as administrator, then restart the PC.
  YO3 Revival never runs it or changes Windows' settings.
- **Security software** attached to the game's network functions: add an exception for the game folder in its settings, or
  switch off its web protection while you play. The product is named when YO3 Revival knows its files.
- **Continue anyway** starts the game as it is.

PLAY refuses to start the game in two cases only, with no Continue anyway: another program has *redirected* one of the game's
network functions (it sits between the game and the connection YO3 Revival guards), or a file is known to break the game's
connection (a list that ships empty). **Move it aside** is offered when the culprit is a file in the game folder.
Everything else stays a warning, unless the host asks for a clean game (next paragraph). The same check runs for Scripts' `play` (it prints what it found and stops; `--accept-foreign`
goes on past a warning). A game opened [directly](#open-the-game-directly) is not held: what was found goes in the logs.

**A server that asks for a clean game** (**Since v0.1.5 (2026-11-20)**, the host's `clean-game` setting, off by default): on that server PLAY
stops for anything the check lists, with no **Continue anyway**: another program's `.dll` or `.asi` in the game folder, a
Winsock provider that isn't Microsoft's, or a detour on the game's network functions. The dialog is titled "This server asks
for a clean game" and says so; **Move it aside** is still offered for files, and the other advice (the Winsock command,
security software) applies as above. It asks only on that server: other servers and your own Singleplayer are unchanged.
It is the host's tidiness rule for friends' games, not protection against cheating: anything on your PC can be hidden from
a check.

## Troubleshooting

Help in the footer has these topics too; an error's **Help** opens its own.

| Problem | What to do |
| --- | --- |
| Downloaded Revival but have no game | [Install the original game separately](#getting-the-original-game), then choose its installed folder in Setup. |
| PLAY says SET UP, REPAIR or RETRY | Click it: Setup opens at the game folder, Repair explains how to restore YO3 Revival's files, Retry checks again. Settings → Game → **Verify** checks everything in full. |
| Unsupported game executable | Use the original **v1.153** installation. Replacing Revival's helpers can't fix a different game build. |
| Missing DirectX or VC90 runtime | Setup's checklist names it. Follow [original game runtime repair](guide.md#original-game-runtimes), then **Retry**. |
| YO3 Revival needs repair / antivirus removed a file | Extract the complete matching Desktop archive again. For a verified false positive, allow the affected file or exclude only the extracted Desktop folder. [Exact files and recovery steps](antivirus.md). |
| The game doesn't start, or stops | Read the notice; **Details** has the technical text. Close any other copy of the game, then PLAY again. If it repeats, **Report** beside the error. |
| The game disconnects you in the shop or another screen | Another program is running inside the game: a mod loader or plugin file in the game folder (a `winmm.dll` that isn't YO3 Revival's, a `dinput8.dll`, an `.asi` file), software in Windows' network path, or security software. **Since v0.1.4 (2026-11-19):** PLAY now checks this each time and stops, with a dialog saying what it found ([below](#other-programs-inside-the-game)). Before that version the bell showed a notice for a foreign `winmm.dll`: close the game, move that file out of the game folder, then **PLAY** again. |
| The shop (or another screen) disconnects you with "An established connection was aborted by the software in your host machine" (error 10053) in the logs | **YO3 Revival's own `winmm.dll` is never the cause**: a `winmm.dll` in the game folder that carries YO3 Revival's mark (any release, even without its receipt file) is our loader, which does nothing while you press PLAY and only passes Windows' sound functions on. Desktop now says so and PLAY repairs its receipt. The 10053 is raised on your PC, not by the server: the log line says whether the game's side or the server's failed and, since the next release, whether it was reading or writing and how many bytes were in flight. Try, in this order: close **security software, VPN, "network protection" and firewall add-ons** (or add the game folder and `YO3 Revival` to their exclusions); run `netsh winsock reset` as administrator and restart the PC; update Windows (Insider builds can differ); and close **Cheat Engine, debuggers and process tools**, which can pause the game or change its time functions. The helper's log names a memory tool (Cheat Engine, x64dbg, Process Hacker and others) when one is running at PLAY and again when the game's connection fails. Nothing is blocked for it. |
| PLAY says "Another program is running in your game" | See [Other programs inside the game](#other-programs-inside-the-game): **Move it aside** for a file, `netsh winsock reset` for a network provider, an exception for security software, or **Continue anyway**. |
| PLAY says "YO3 Revival can't start the game safely" | Another program has taken over the game's network connection (or a file known to break it is present). Close that program or move its file out of the game folder. There is no Continue anyway for this one. |
| The game closes at once with `0xc0000139` or "waveInGetDevCapsW could not be located" | Update YO3 Revival, then PLAY. Versions up to v0.0.24 put a `winmm.dll` beside `yo3.exe` that Windows 10 version 1809 (LTSC 2019) couldn't use; PLAY replaces it with the current one. |
| The game closes at once, or stays black after the logos, and your game folder's name has Chinese, Japanese or Korean letters on a Windows in another language | The original game can't open its files from a folder Windows' language can't spell. **Since the release after v0.1.39** PLAY, and opening the game from its own shortcut, start it through the folder's short name, which works when Windows keeps short names (it does on C:). If the helper's log says the folder "has no short name", move the game to a folder whose name has only English letters, such as `C:\Games\Yu-Gi-Oh! ONLINE 3`, and choose it again in Setup. A Windows whose region format is Korean, Japanese or Chinese without that language's fonts plays in English from that release on too. |
| Another program is using the port | Close the other server (a Scripts server, another YO3 Revival), or for hosting use **Change port**. |
| Friends can't connect to your hosted server | Friends elsewhere need your public address as the **Address to share** and your router forwarding the port to this PC (look for Port forwarding in its settings). When Windows asks whether `yo3-server.exe` may use the network, allow it; if you clicked Cancel once, allow it in Windows Defender Firewall (**Allow an app through firewall**), again after each update. Some providers share one public address between homes (CGNAT): forwarding can't work then; ask for a public address, or use a VPN you both join. |
| ATK/DEF and the decks' card counts show as empty boxes (Linux) | Wine's own fonts are missing: install `fonts-wine` (Debian, Ubuntu; it comes with `wine` unless recommended packages were left out), then start the game again. |
| Can't connect to a server | Check its row: Offline means it didn't answer. **Retry**, and ask the host whether it runs. Identity changed: don't sign in; ask the host. |
| "You have been disconnected from the Duel Server." in a duel, then the title | The server stopped answering for about a minute (it hung, or the host's network went away), so the launcher closed the game's connections instead of leaving the duel waiting. Ask the host to check the server, then sign in again. |
| Old game preferences or saved login details | [Reset local game data](#reset-local-game-data), display and login settings first. |
| A long session disconnects | Sessions last 12 hours. Close the game and start it again. |
| A duel ends immediately as a draw | The server's logs say **DUELS WON'T WORK**: restore the complete bundled engine. Source builds need the [engine dependencies](development.md#build-from-source). |
| A card seems to behave incorrectly | Check [card rules](playing.md#card-effects-and-summon-rules), then [report it](#logs-and-support). |
| "The program can't start because api-ms-win-core-synch-l1-2-0.dll is missing" (or `bcryptprimitives.dll`) | You're on Windows 7 or 8. Don't download that DLL: see [Windows 7](#windows-7). |

The Linux downloads (Desktop, Scripts and Server) need **glibc 2.35 or newer**: Ubuntu 22.04, Debian 12, Linux Mint 21,
Fedora 36 and anything later. `ldd --version` prints yours. **Up to v0.1.75** Desktop needed glibc 2.43 and closed on
Ubuntu 24.04 with `GLIBC_2.43 not found`: download the newest release. On an older system,
[build from source](development.md#build-from-source).

On minimal Debian/Ubuntu X11 systems, install Desktop's runtime libraries with
`sudo apt install libxcursor1 libx11-xcb1 libxi6 libxkbcommon-x11-0`. Missing-library errors prevent the app from
opening its window.

These executables and the injector/DLL are unsigned for now ([#38](https://github.com/usersina/yo3-revival/issues/38)).
[Antivirus warnings](antivirus.md) explains how to check a download against its published checksum. For terminal errors,
see [Scripts troubleshooting](scripts.md#when-something-fails).

## Windows 7

Unsupported and untested in releases: use it at your own risk. Checked once on 64-bit Windows 7 SP1 (2026-11-18):
Setup, a Singleplayer duel against Kaiba, and joining a server by address.

1. Install [VxKex](https://github.com/i486/VxKex/releases) (1.2.2.2316 checked). It warns about missing updates; it
   worked without them.
2. Right-click `yo3-revival.exe` → **Properties** → **VxKex** → tick **Enable VxKex for this program** → **OK**. The
   programs it starts (server, engine, game connection) inherit it.
3. Install the game's runtimes as usual: DirectX End-User Runtimes (June 2010) and Visual C++ 2008 (x86).
4. If the game says "Initialization of direct3d device failed" (no Direct3D acceleration, as in most virtual machines),
   put SwiftShader's software `d3d9.dll` in the game folder. Rendering is slow.
5. Releases through v0.1.2 can fail GitHub update checks with `UnknownIssuer`, and leave the server list empty when
   Windows lacks current root certificates. v0.1.3 bundles its own Mozilla certificates for GitHub;
   download it manually once to receive this fix. Until then, **Add a server** by its address
   (ours: `ygo-3-revival.work.gd:7443`).

Desktop v0.1.0's Setup wrongly reports `d3dx9_40.dll` missing (Windows error 87) on Windows 7; later releases fix it.
Scripts was not tried.

## Getting the original game

Revival does not download or distribute the original game. Use a complete **v1.153** installation you are entitled
to use. A third-party archive reference is the
[MyAbandonware game listing](https://www.myabandonware.com/game/yu-gi-oh-online-3-duel-accelerator-qy4).
This link is a reference, not a Revival download or a guarantee about that archive.

A typical installed folder contains `yo3.exe`, `yo3.idx` and `package/`. On Windows it is often under
`C:\Program Files (x86)\Konami\Yu-Gi-Oh! ONLINE 3`; on Linux it is often inside your Wine prefix's `drive_c`.
Keep the original game's folder separate from the extracted `yo3-revival-desktop/` folder.
On Windows the game can stay in protected `Program Files`: YO3 Revival asks for Windows' permission to put its loader beside
the game. If you refuse, opening the game directly stays off and Play still asks. A folder your account can write to
(for example under `C:\Games\`) never needs it.
