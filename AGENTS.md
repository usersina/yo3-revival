# yo3-revival: working guide

A private server for the retired Konami PC game Yu-Gi-Oh! ONLINE 3 (Duel Accelerator), so the user can play with
friends. The server is reverse-engineered from the client: **the client binary is the spec.** The project also goes past
the game as it closed: cards printed since ([adding cards](docs/added-cards.md)), anime versions, features of our own,
always through what the client can already show. This file is the guide
for anyone, human or AI agent, working on the repo. The project overview is the [README](README.md).

**Contents**

- [yo3-revival: working guide](#yo3-revival-working-guide)
  - [Where things are documented](#where-things-are-documented)
  - [Ground rules](#ground-rules)
  - [Repo map](#repo-map)
  - [Commands](#commands)
  - [The loop: answering a new request](#the-loop-answering-a-new-request)
  - [Conventions](#conventions)
  - [Environment gotchas](#environment-gotchas)

## Where things are documented

The [docs index](docs/README.md) says what each document is for. The ones you will use most:
[docs/features.md](docs/features.md) (what works today, per feature, and how it was verified), the release plan (what
is next: the open GitHub issue labelled `epic`, with its sub-issues; everything else open is the Backlog issue, #138;
there is no roadmap file),
[docs/guesses.md](docs/guesses.md) (the guesses table), [docs/history.md](docs/history.md) (dated records),
[docs/protocol.md](docs/protocol.md) (every request/reply pair with its client evidence),
[docs/client-internals.md](docs/client-internals.md) (client addresses, data formats, crash history) and
[docs/launcher.md](docs/launcher.md) (Desktop play and hosting), [docs/scripts.md](docs/scripts.md) (terminal setup), [docs/added-cards.md](docs/added-cards.md) (adding cards the game never had),
[docs/3d/](docs/3d/README.md) (3D characters: the character file, faces, hair, checking, export; Dartz as the example),
[docs/guide.md](docs/guide.md) (command-line reference) and [docs/development.md](docs/development.md) (source builds,
checks and releases). Keep the root README short; link to those guides for detail.

## Ground rules

1. **Never touch the user's screen or mouse.** Run the game only on the private Xvfb display through
   `tools/client/vclient.sh` (display `:77`, and `:78`+ for extra clients). The user asked for this explicitly.
2. **Evidence, not invention.** Every reply shape cites client evidence (an address, a `File.cpp Lnnn` trace line,
   or a logged packet) in `docs/protocol.md` with a status: confirmed / shape / guess / open. Send only fields the
   client reads. Label guesses and add them to the guesses table in `docs/guesses.md`.
3. **Test first.** New client requirement → failing contract test → implementation → green → live check. Keep
   `cargo nextest run --workspace` green and `cargo clippy --workspace --all-targets` clean before every commit.
4. **Keep four places in step:** `docs/protocol.md`, `crates/yo3-server/src/front.rs`, the contract tests
   (`crates/yo3-server/tests/front_contract.rs`, `chat_contract.rs`, one file per screen family) and
   `docs/features.md` (the feature's row: status and "Verified by" change with the work, and "Since" says
   "Unreleased" until the release that ships it; open work lives in the release plan, the open `epic` issue on GitHub, and the Backlog (#138),
   `docs/guesses.md` keeps the guesses table, and `docs/history.md` the dated records). A change a host or player sees also
   goes in the relevant Desktop/Scripts/playing guide; keep command details in `docs/guide.md`. Run `tools/docs/docs-check.py` after
   moving or renaming anything in the docs: it checks every relative link and anchor.
5. **Small, logical commits** (conventional style: `feat(server): …`, `fix(…)`, `docs: …`, `refactor(…)`,
   `chore: …`) on a feature branch per slice of work. **`main` is the source of truth:** when a slice is done, tests
   are green and the live check passes, fast-forward `main` and delete the branch (the user's standing preference).
   Ask before pushing anywhere.
6. **Code only in git.** Never commit game files, Konami data, decompiled code or packet logs. `re/`, `logs/` and
   `target/` are ignored. Docs may cite addresses and field names, but not paste decompiled code. One exception
   is the root `screenshots/` folder: it shows our launcher and the game running, not game data. Keep game
   screenshots to 1024x768 client frames, optimised PNGs under about 600 KB, with test player names and no host paths. The picture guide in
   `screenshots/` (shipped in the release bundles) may also contain guide crops of such frames and browser pages with red
   boxes drawn on them, about 800 px wide and under about 300 KB each. A drawn game-folder listing must be labelled
   as an illustration. Launcher screenshots show the real current UI with test accounts and no private credentials.
   The second exception is `crates/yo3-launcher/assets/pics/`: card pictures the project's owner drew, shipped in the
   launcher, as 200x290 faces only (`tools/engine/shipped-pictures.py` makes them; the originals stay with the owner).
   Add a picture there only when the owner gives it. `crates/yo3-launcher/assets/packs/` likewise holds the owner's pack
   art (the Anime Collection's, 145x290, made from the owner's original in `logs/artwork/`). The third is `tools/mod/art/`: the project's own pictures shown in
   the game, with their SVG sources: the LP and damage pop-up "∞" the connection DLL draws (compiled into the DLL), and
   the Tag Duel Hall's team screen's (`tag-duel/`, the owner's design: compiled into the launcher, which writes them beside
   the screen for the DLL to serve), and the map's "coming soon" card (`coming-soon/`, the owner's picture, served the same way).
   **The only exception for data made from Konami's is 3D character models** (the owner's decision, 2026-12-23): a finished character's model
   reworked from the game's, such as Dartz, goes in `crates/yo3-data/assets/konami-based/CHARACTER/` and nowhere else, so it can be deleted
   in one step if Konami complains. Nothing may depend on that folder: without it the build and tests pass and the character stands on the
   mannequin. Never put a mesh or picture there as the game has it; add the character's row to the
   folder's README and its license and credits to its LICENSE.md: the project's MIT license covers nothing in it. A model with nothing of the game's in it goes in `assets/parts/`.
7. **Don't disturb a live setup.** The user may have a server on the default ports (7443, 8080; older setups may use
   5730/1213/1214) and a client queued on display `:77`. Never stop, restart or touch them, or their `data/`. For your own checks run a
   dev server on other ports and scratch dirs (see Commands) and the second client (`YO3_INSTANCE=b`, display `:78`).

## Repo map

| Path                                            | What                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| ----------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `crates/yo3-proto`                              | Wire codec: frame, Blowfish (`BlowfishLE`), key/value messages, the version-string opener; `words.txt` = the words of the windows we added, in the game's seven languages, `words.rs` = `said!` and `Said`, a sentence kept until its reader's language is known (docs/development.md, "Our windows' words")                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `crates/yo3-ocg`                                | The rules engine's vocabulary shared by the server and the engine program (MIT): ids (`msg`, `resp`, `loc`…), `Response` (the answers), and `message` (a typed struct per engine message the server reads, `Ask`/`Event`, strict for the duel check, lenient for the server)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| `crates/yo3-data`                               | Client data: `.ypk` archives, card table, UI text table, regulations, preset decks, packs (golden tests skip without the game); `added.rs` = the cards the game never had (#75), added after its rows and written into its card files                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| `crates/yo3-desktop`                            | The player launcher (`yo3-revival`), rebuilt for the beta on the skin kit: `app.rs` = window, title bar, footer and dialogs; `home.rs` = main screen and the Play button's states; `multi.rs` = the Multiplayer tab (server list, sign-in, sign-up, recovery, Settings → Accounts); `setup.rs` = the setup wizard; `settings.rs` = Settings; `help.rs` = Help (the guide's topics in `help.txt`); `host.rs` = Open to LAN: its switch, invites, friends online and the network dialog; `ui_texts.rs` = the check over the UI texts; `info.rs` = the Information panel (news as Markdown, a `progress` block as a bar); `games.rs` = several games from one launcher (Play as…, #64: running games, per-game Wine prefix, close all). The toolkit-free library under it: connections, process control, direct start, updates, reports, `store.rs` = `launcher.db` on its own thread, `instance.rs` = one launcher per user, `setup_check.rs` = the wizard's checks and `yo3.exe` fingerprint, `multiplayer.rs` = the signed server list, a server's status, the account requests' client and errors, the credential vault (`bin/yo3-server-list` signs the list), `singleplayer.rs` = your own server's lifetime (`--owned`), finding a game opened elsewhere, forced close, backups, reset; `options.rs` = each setting's check and save; `words.rs` = what counts as technical on the player's path; `hosting.rs` = opening your own server to friends (#37, #111), `news.rs` = the project's signed Singleplayer news (`deploy/news.md`, fetched, checked, cached)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `crates/yo3-skin`                               | The beta launcher's skin kit on iced: chrome frames, pill buttons, tabs, the circuit backdrop, fonts; `examples/main_screen.rs` is the #21 look spike. Style guide: `docs/launcher-style.md`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `crates/yo3-server`                             | Gate / front / duel / patch-HTTP servers (`main.rs` also holds the admin subcommands). `front.rs` = the reply contract and the `Hub` of online players, `duel.rs` = the duel connection and its words (engine commands, the client's requests), `table/` = the one table every duel is played at, whoever sits there (`mod.rs` the seats, the rules of each kind of duel, the loop and what is sent; `plan.rs` who sits where, `janken.rs`, `opening.rs`, `ending.rs`, `npc.rs` a character's duel, `voices.rs` what characters say, `watch.rs` spectators, `debug.rs` `!dev`), tag duels among people put together by `front/tag_rooms.rs` (the chat's `tagduel`) and the lobby's words `front/tag_lobby.rs`, `shop.rs` = packs on sale and what a pack holds, Blister's exchange pools and the shop's rental offer, `social.rs` = friends and ignore lists, `translate/` = engine messages to duel commands (`mod.rs` the types and `Translator`, `events.rs` engine messages as commands, `prompts.rs` the prompts' windows, `chain_field.rs` a chain chance answered on the field, `answers.rs` the client's answers, `reach.rs` the duel check's reachability helpers, `moves.rs`/`texts.rs`/`cpu.rs` helpers), `ocg` = `yo3-ocg` re-exported, `wire.rs` = the client's duel ids, places and the typed `Cmd` (each defined once), `client_commands.rs` = `CLIENT_COMMANDS`, every duel command the client understands, `duelcheck.rs` = the duel check (a model of the client's card manager compared with the engine after each step, and the self-play that drives it), `accounts.rs` = persistent accounts and TLS credential lookup, `logins.rs` = password accounts (User IDs, argon2id, devices, invites, the throttle), `settings.rs` = the live settings' registry and snapshot, `config.rs` = the server.toml file, `account_ops.rs` = the account requests (TLS operation 6), `auth.rs`/`transport.rs` = session tickets and authenticated connections, `staff_mfa.rs` = the staff dashboard's TOTP second factor (sealed seeds, recovery codes, throttling, step-up), `api.rs` = the admin API (one `Op` per command, the audit log), `admin.rs` = how tools find a running server (`data/admin.json`), `deckcheck.rs` = the server-side deck check, `devduel.rs` = debug duels' `!dev` commands (#104: the hidden power's answers), `engine.rs` = the rules engine process, `npc.rs` = each NPC's duel bot style, `mind.rs` = an NPC's mind (#117): its `Brain` (moves: the duel bot today) and `Voice` (words: the lines file today), `decision.rs` = what an NPC decides and sees (#119): a `Decision` (the prompt's kind and named options with their engine answers), the `View` it sees (Pegasus' sight, the Millennium Eye), the `Track` of turn, phase and chain, `RandomBrain` for the duel check, `llm_voice.rs` = the language-model voice (#123): the call per moment on its own thread, the line sent in time or the file line, the Server notice and the duel's summary log, `model.rs` = the language-model provider's client (#120: one OpenAI-compatible endpoint, native JSON with fallbacks, calls on a worker with a hard deadline, the token sealed; `model::fake` a fake provider for tests), `api/provider.rs` = its admin operations, `llm_brain.rs` = the language-model brain (#121: guided/free offer, confidence and blend, the bot as fallback), `banter.rs` = when NPCs speak in the duel's chat window and the lines file's voice (`npc_lines.txt`; `banter_golden.txt` a long duel's lines for a seed), `trade.rs`, `rental.rs`, `mail.rs`, `teams.rs`, `events.rs` = the player features of those names, `recordings.rs` = every duel's rules-engine recording (`data/recordings/`, `recording-days`) and the pinned ones `bug` sends, `official.rs` = the Stadium's official events with their scores and prizes (#18), `championship.rs` and `front/champ.rs` = the Championship's schedule, entries, seating and its hub side (#17; the bracket is an `events::Event` with a tag), `ranking.rs` = the leaderboard's and team ranking's data (`web.rs` renders it), `links.rs` = linked accounts (devices and addresses an account was seen on, #64), `problems.rs` = players' problem reports (TLS operation 7: a broken game's launcher log, kept in `data/reports/` with the server's lines about the account), `duellog.rs` = duel logs, `clock.rs` = turn and total clocks, `web.rs` = the pages behind the game's links to Konami's old website, `store.rs` = what is kept in `data/`, `lock.rs` = locks that survive a panic, `dashboard.rs`/`dashboard_socket.rs` = the staff dashboard's API and its nginx socket, `dashboard_files.rs` = its built pages served on the loopback port, `owner_door.rs` = your own server's one-time pass into it, `panel.rs` = the older HTML admin panel, `cli.rs` = the command line, `bootstrap.rs` = one-time offline administrator setup for a deployment, `reports.rs` = player reports and `bug` notes, `prizes.rs` = event prizes and recipes, `gifts.rs` = what the host gives a player (cards, art), `titles.rs` = titles earned by duel counts, `sources.rs` = where a card comes from (`where`), `profile.rs` = the card profile a server pins for its players (#60), `card_options.rs` = labels for options that are a card's own strings, `recent.rs` = the recent log lines the panel shows, `net.rs` = framing and per-connection outbox, `log.rs` = packet log |
| `crates/yo3-launcher`, `crates/yo3-tunnel`      | Authenticated launcher, private loopback proxy, shared TLS wire protocol; `problems.rs` = the helper's problem report when a game breaks; `desk.rs` = Edit Deck's Import, Export and Problems for the connection DLL, `browse.rs` = this PC's folders and `.ydk` files for its file windows; `art/` = card pictures (`pics.rs` the player's `pics` folder and the shipped owner art, `get.rs` the downloads, `pack.rs` zips)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `crates/yo3-engine`                             | The rules engine program (AGPL, like the core it links): `build.rs` compiles EDOPro's core and Lua from `engine/vendor/ygopro-core`, `core.rs` = the core's C API, `decode.rs`/`encode.rs` = messages and answers in ocgcore-wasm 0.1.6's JSON, `cards.rs` = database, scripts and Konami ids, `session.rs` = the JSON-lines requests, `bot/` = the NPCs' duel bot (look-ahead in copies of the duel, `think`), `skills.lua` = the heroes' hidden skills, `guards.lua` = ∞ as one value for LP, ATK and DEF (19,999,998, finite changes leave it), LP amounts kept within the core's 32 bits, infinite damage, number declarations of at most 255 options, the printed-∞ list and a monster whose control returns to a full field destroyed (the core looped: Trap Monsters, and any while destructions are watched), in every duel, `house_rules.lua` = the `revival-rule` house rules. The server starts one per duel (`engine::program`: beside the server, or `YO3_ENGINE`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `tools/mod/`                                    | Required 32-bit connection DLL (duel dialog texts `dialog-text.h`, NPC duel logs `npc-duel-log.h`, the Rental Card List's Return button `rental-return.h`, the case-blind card search `card-search.h`, the old website links to the host's pages `web-links.h`, the opt-in higher resolution `resolution.h`, the exit guard `teardown.h`, Delete Login Data signing direct start out `signout.h`, the chat joining the Lobby at sign-in `chat-lobby.h`, "∞" for an infinite ATK on the field and LP above 99,999 `duel-numbers.h`, and ∞ damage in the pop-up, its pictures `art/*.png` (from their SVGs) made into a header by `make-infinity-pictures.py`, the Types the game never had (Illusion, Creator God, Wyrm and Yokai as races 25–28: names, panels, the type dialog and Filter by Type) `new-types.h` with its helper movies `flash/type-list` and `flash/type-filter` and pictures `art/type-*`, `art/field-*`, room for every card row in the game's fixed tables `card-rows.h` with its sites `card-rows-logic.h`, a crash's reason and place in the log `crash-log.h` with its logic `crash-log-logic.h`, every object of the game's we remember, forgotten as the game deletes it `kept.h` with its logic `kept-logic.h` (a new file-scope pointer goes there: `test_kept.py`), the off-by-default UI probe `ui-probe.h`, the chat's word filter off `chat-filter.h`, Select Player waiting for its model and logging its steps `player-select.h`, the tag duels' partner swap sliding the cards (#97) `tag-slide.h` with its logic `tag-slide-logic.h`, why "There are no valid Decks available." in that dialog `deck-reasons.h` with its logic `deck-reasons-logic.h`, the bubble of who thinks in a tag duel `flash/tag-think`, Select Deck kept black in a tag duel (in `tag-hall.h`, its steps `tag-deck-logic.h`), a partner's live janken there too with its movie `flash/janken-watch`, the tag duel lobby `tag-lobby.h` (its words `tag-lobby-wire.h`, who sits where for the game's own screens `tag-names-logic.h`, people's faces from their avatars `tag-faces.h`, its movies `flash/tag-hall` and `flash/tag-team`, the Duel Menu's button `flash/duel-menu`), an NPC deciding slowly showing "Now Thinking" (`0x5F5`) `duel-thinking.h`, a random pick from a hand shown by the hover outline running along it (`0x5F6`) `hand-roulette.h`, an NPC duel's Opponent tab and a tag duel's Partner tab `npc-chat.h`; chain questions asked on the field instead of the Effect dialog `chain-field.h`, See Details on a pile at any time of a duel `pile-look.h` with its logic `pile-look-logic.h`, the swords over the monsters someone else can attack with `attack-swords.h`, the usable piles and Special Summons lit in the player's own phases `usable-lights.h` with its logic `usable-lights-logic.h`, the opponent's Set cards an effect shows named on hover `seen-cards.h`; the card list's places over its cards `card-places.h` with its logic `card-places-logic.h` and movies `flash/card-places` and `flash/chain-banner` (the Ritual banner without its star box); Edit Deck's card tags (the server's Destiny, Ace, Trump and Tag A–D as the game's pills, its Tag dialog tagging a card, Filter by Tag) `card-tags.h` with its movies `flash/card-tags` and `flash/tag-filter`; Send a Present in Player Information `present-send.h` with its movie `flash/present-send`; Edit Deck's Import, Export and Problems `deck-desk.h` with its movie `flash/deck-desk` and the one deck name rule in C `deck-name.h` (Rust: yo3-proto's `deck_name.rs`, the same cases in its `tests/deck_names.txt`); Select Player's Delete asking for the player's name `delete-name.h` with its movie `flash/delete-name`; Destiny Draw's moment `destiny-draw.h`; the words of our windows in the game's seven languages `say.h` (`yo3_tr`), its rows `words.h` made by `words.py` from yo3-proto's `words.txt`; `flash/shared/` the Flash scripts' shared code, put in place of an `#include` line by `make-flash.py`: `npc-list.as` the game's character list in `kaiba-tag` and `tag-team`, `dialog.as` the dialogs and buttons in the game's look, `icons.as` the lobby's icons, `words.as` the movies' `tr`, `npc-names.as` the characters' names in the game's language; `flash_kit.py` cuts the game's frames and buttons into `flash/kit.swf`, which names the game's bitmaps and holds none), injector and native/Wine regression tests                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `engine/`                                       | Rules engine data and pins: `added/{legacy,future}-{boosters,episodes}.tsv` (the cards the game never had, one permanent row each, a file per group, the switch that puts them in play (docs/added-cards.md): `task cards:find -- NAME` checks one, `task cards:add -- NAME --group GROUP --note TEXT` adds it (`tools/engine/added-cards.py` makes `added-cards.json`), docs/added-cards.md), `added/archetypes.tsv` (which of the game's archetypes bring their newer printed cards: `task cards:archetypes`), `added/banlist.tsv` (Revival Season, the default banlist: a card, its copies, group and why; `tools/engine/banlist.py` writes the server's built-in list and docs/banlist.md, `tools/engine/banlist-review.py` shortlists the anime cards to judge), `added/native.tsv` (each More card's game-card stand-ins, best first, for the decks with More Cards off, #146: `tools/engine/native-standins.py`; rows marked `checked` are hand-picked), `added/named.tsv` (which game cards bring the cards naming them: `task cards:archetypes -- --named`) (`-- --supporters` the cards that work with an archetype, `-- --generic` the era's cards in none), `added/npcs/` (one JSON file per NPC: `custom/25-dartz.json` our characters, `game/01-seto-kaiba.json` what we add to the game's 25; `task npcs -- check|list|new`, `tools/engine/npcs.py`), `added/schemas/` (JSON schemas of the NPC and avatar-item files: editors read each file's `$schema`, `added-cards.py` refuses a file that fails), `overrides/` (our card scripts, loaded before ProjectIgnis' of the same name: cards played by their 2010–2012 text, upstream bugs), `fetch.sh` (EDOPro's core and Lua sources, card scripts and card database at pinned commits, the pinned Konami ids `card-ids.json`, into the ignored `engine/vendor/`; `--update` moves the data pins, see docs/development.md), `card-ids.py`; `anime-cards.json` (the reviewed map from the client's cards to their anime versions, #60: made by `tools/engine/anime-map.py` from `anime/cards.tsv`, one row per card of the game with its optional `anime_id`); `anime/pictures.tsv` (the anime pictures Desktop fetches)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `tools/client/vclient.sh`                       | Headless client: `xvfb`, `start [--trace]`, `login [SLOT]`, `check`, `ui`, `shot`, `click`, `pixel`, `key`, `type`, `stop`, `prefix`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| `tools/tracer/`                                 | Field-read tracer: `yo3trace.dll` + injector (C, mingw-w64), `summarize.py`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `tools/re/`                                     | Python reverse-engineering helpers (see Commands)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `tools/ghidra/`                                 | Headless export script                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `crates/yo3-monkey`, `tools/monkey/`            | The monkeys: `yo3-monkey` (protocol: replayed, mutated, random and garbage traffic, floods, a canary, Auto Duel and NPC duel clients) and `ui-monkey.py` (random input on the two headless clients)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `dashboard/` | React/Vite/SWC/Tailwind staff dashboard; generated OpenAPI/Orval client and browser contracts. Current architecture: `docs/dashboard.md`. |
| `compose.yaml`, `deploy/`, `Taskfile.yml` | Separate server/engine and nginx/dashboard images, Unix staff transport, HTTPS lifecycle and Ansible provisioning. One-time local setup: `docs/deployment.md`; release image publishing: `.github/workflows/containers.yml`. |
| `Taskfile.yml`, `tools/check.py`                | Every common command (`task --list`). `tools/check.py`: the checks by group, the one list CI's release job runs |
| `tools/vm/`, `tools/dev/`                       | `vm.py` drives the Windows VMs (`vms.toml`); `scratch-server.py` makes a scratch server beside a live one, `slow-link.py` a slow, unsteady connection to it |
| `docs/`                                         | Guides for Desktop, Scripts, playing, CLI and development; authentication/protocol/internals/features/guesses/history/research references. Index: `docs/README.md`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `screenshots/`                                  | Real current Desktop screenshots and game frames/crops shared by the README, guides and release bundles                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| `tools/logs/`                                   | `yo3log.py`: every log (yo3-log/1 and older, report ZIPs) as one timeline, filtered by level, src, user, duel, report, time; `--json` for jq. `yo3-log.lnav.json` for lnav. Schema: `docs/logs.md` |
| `tools/docs/`                                   | `docs-check.py`: every relative link and anchor in the Markdown; a table of contents (`--toc FILE`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| `tools/release/`                                | `release.sh` builds Desktop and Scripts release bundles, and the Linux Server bundle (#37: server, engine, `tools/host/` units and scripts), into `dist/` (ignored); `package-editions.py` lays out each edition, `bundle-docs.py` picks the player and host docs; `tools/engine/engine-scripts.py`/`engine-files.sh` choose the card scripts the engine can load and `test-shipped.sh` (`task check:shipped`) tests a bundle's engine                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `CHANGELOG.md`, `.github/workflows/release.yml` | Releases: each `## vX.Y.Z (date)` section is one; the workflow publishes a new top version on push to `main` (`.github/scripts/release_notes.py` reads the version and writes the notes)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `LICENSE`                                       | MIT                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `.github/ISSUE_TEMPLATE/`                       | Issue forms for players (bug, duel, setup help, idea) and the new-issue page's links. Labels: kind `bug`, `setup help`, `idea` (set by the forms: `idea` for players' requests), `epic` (a release's plan, the open one is what's next), `security`, `support & funding` (what needs money: one issue), `enhancement` (the owner's own standalone improvements); areas `duels`, `cards & decks`, `accounts & joining`, `hosting`; status `needs info`, `confirmed`, `client limitation`, `duplicate`, `frozen` (not being worked on: waits on funding or a decision, or closed as not planned); `beta` (the closed beta tracker's, not used since). The repository is a personal account's, so GitHub's issue types don't exist here: the kind labels stand in for them                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `re/` (ignored)                                 | Ghidra project `re/ghidra`, `re/yo3_decompiled.c`, GhidraMCP jar                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| `logs/` (ignored)                               | `packets-*.jsonl`, `client-stdout.log` (client trace), `client-wine.log`, `shots/`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |

## Commands

`task --list` is the menu (Task, `go-task` on some systems); arguments pass after `--`. `task build`, `start`, `stop`,
`status` and `logs:compose` are the Docker stack (docs/docker.md), not a source build. The usual loop:

```bash
task build:dev                  # release builds of server, launchers, Desktop, engine + the connection DLL, as dev builds
task check -- py docs           # seconds: the hermetic Python tests and the docs links
task check                      # everything CI's release job runs (tools/check.py: lint py docs rust dashboard e2e)
task check:game                 # before a release: the DLL's tests, two tag duels and every added card in the real game, on the DLL as
                                # the release builds it; writes the record CI asks for
task check:mod                  # local only: the connection DLL's Wine tests (tools/check.py mod)
task check:cards                # the duel check, then which card effects it exercised (tools/engine/coverage.py)
task check:selfplay             # 300 self-played duels each with the added cards and the anime versions (slow answers fail)
task check:npcs                 # the custom NPCs' decks in bot self-play under the duel check (YO3_NPC_ONLY=Name)
task check:difficulty           # every NPC level against a gauntlet of preset decks: its win share (npc-difficulty.tsv)
task check:balance              # our official decks against each other, bot on both sides: each deck's win share (deck-round-robin.tsv; about an hour)
python3 tools/engine/card-pool.py --like CARD    # the cards a deck can use, by archetype (--name, --check FILE); docs/npc-decks.md
task check:fuzz                 # the per-card fuzz (YO3_FUZZ_ROWS=a-b, YO3_FUZZ_DUELS=8): cards to give scenario tests
task npcs -- check              # the NPC files (engine/added/npcs/) against their schemas; list, new SLOT "Name"
task check:added                # after adding cards (docs/added-cards.md): generated files, smoke, scenarios, self-play
task logs -- PATH [--level warn] [--user N]   # any logs (sessions, server, packets, a report ZIP) as one timeline (docs/logs.md)
task dev:server                 # a scratch server on free ports with two key accounts; prints the client exports
task client -- start            # the headless client (tools/client/vclient.sh) with those exports
task client:scenario -- tools/client/scenarios/card-search.scn   # a scripted UI scenario on that client
task vm -- list                 # the Windows VMs (tools/vm/vm.py): shot, click, type, key, run, put, wait
task vm:smoke                   # the standard Windows check of the newest dist/ Desktop bundle on win11 (before a release)
```

Not wrapped by a task (each needs its own setup):

```bash
engine/fetch.sh                                   # the rules engine's sources and data at the pinned versions (engine tests skip without them)
tools/mod/test-dll.sh                             # named/ordinal imports, local cookies and fail-closed injection (private :78)
tools/mod/test-loader.sh                          # WINMM forwarding, Unicode config, missing/changed DLL and missing state
# Direct start's rows (#33) under Wine: first build the Windows yo3-launcher and the Linux yo3-server; a fresh private
# prefix without LoaderConfig; it runs its own scratch servers on YO3_TEST_PORT (default 17443, must be free). ~4 min
YO3_WINEPREFIX=/path/to/private/prefix YO3_DISPLAY=:78 tools/mod/test-direct.sh
#   cargo nextest's duel check self-plays 240 duels (tests/duel_check.rs, YO3_CHECK_DUELS=n per test for more): run it
#   after any change to translate/ or the engine. A failure names the seed, the step and the engine messages before it
YO3_BOT_DUELS=40 cargo nextest run --release -p yo3-server --test npc_bot --no-capture   # the duel bot vs the old CPU
#   YO3_BOT_MIRROR=1 same deck both sides, YO3_BOT_ONLY=i one duel, YO3_BOT_TRACE=FILE its look-ahead decisions
YO3_ENGINE=$PWD/tools/engine/parity.py cargo nextest run --release -p yo3-server --test duel_check
#   the native engine against the old Node sidecar, request by request (after `engine/fetch.sh --sidecar`, needs Node.js)
# Image tests (tools/check.py's OTHER lists what each needs): test_images.py, test_dashboard_browser.py,
#   test_dashboard_runtime.py, test_dashboard_deploy.py, test_stack.py, test_certificates.py (docs/development.md)
python3 tools/containers/test_build_cache.py  # real Docker planner; --builder NAME reuses a Buildx builder
tools/docs/docs-check.py --root /path/to/bundle   # the link checks against an extracted release
tools/release/test-packaged-update.sh v0.0.5 dist/yo3-revival-desktop-v0.0.5-linux-x86_64.tar.gz
#   after building that stable-version test archive; private Xvfb/xauth and fresh app data, no game/server start.
#   once: rustup target add x86_64-pc-windows-gnu (mingw-w64 links it). A Windows build under Wine needs its own prefix
#   (WINEPREFIX=.wine-c): a bare `vclient.sh stop` would kill every process of the default prefix (it now refuses without YO3_INSTANCE unless YO3_STOP_DEFAULT=1)
```

Releasing (`task release` builds the bundles into `dist/`): rename CHANGELOG.md's **Unreleased** section to the next
version (`## vX.Y.Z (date)`, players' words, what changed for them), set the same workspace Cargo.toml version (and
Cargo.lock), replace "Unreleased" in docs/features.md's Since column, then push to main (ask first, rule
5). Before the push, `YO3_INSTANCE=b task check:game` and commit `tools/release/game-check.json`. Release CI stops if that
record is older than the cards, characters or DLL; it runs `tools/check.py`'s groups, builds and checks the Desktop, Scripts and Server bundles (every edition
carries the player docs, screenshots and the rules engine with the card scripts it can load), publishes the release (title "vX.Y.Z (beta)", not a
pre-release) and both GHCR images, then deploys their digests to the VPS. Never move or reuse a released tag: fix
forward with the next version. Details: [development](docs/development.md#build-release-bundles).

The server (`yo3-server --help` lists everything). The first commands are initial host setup reference;
for agent checks beside an existing setup, use `task dev:server` below.

```bash
target/release/yo3-server init-auth localhost 127.0.0.1  # once, before starting; add names/IPs friends reach
target/release/yo3-server add-account Yugi              # once per account; data persists
target/release/yo3-server profile Yugi client.json --advertise localhost
# copy data/server.crt beside the private client.json as server.crt
cargo run --release -p yo3-server -- --log-dir logs     # run in the background; authenticated clients only
ss -ltnp | rg ':7443 '                          # the server's pid, to stop it
#   --bind 0.0.0.0 (default 127.0.0.1)  --advertise HOST (the address friends dial, for port forwarding)
#   --auth-port --auth-cert --auth-key --http-port --data-dir --log-dir --game-dir: listeners, TLS identity and state
#   testing aids: --duel-lp 1000 (reach a duel's end in one attack), --duel-deck 1149,1449 (the player's main deck as
#   CARD_Prop rows repeated to 40: here Marauding Captain and Giant Orc, for a yes/no question and a card choice),
#   --duel-extra 3359 (the extra deck as rows: Gaia Knight, the Force of Earth, a Synchro for Krebons 3397 and Giant Orc;
#   Goyo Guardian 3437 works too, by its 2010 text: engine/overrides/ lets it take any Tuner, as Krebons is DARK),
#   --duel-regulation 4 (check every duel's deck against that banlist, whatever the duel names: the starter deck breaks 4),
#   --duel-time 0,0 (the turn and total clocks of duels between players off: live checks are slower than 180 s a turn),
#   --duel-field 0:mzone:9709,1:hand:4342 (every duel starts with these cards in place: between players TEAM 0 goes first,
#   against the computer TEAM 0 is the player; PLACE hand|mzone|mzone-def|mzone-set|szone|szone-set|grave|banished|deck|extra
#   (deck: on top, the first given on top), Konami ids; a card's effects without summoning or drawing it first; scenario tests: `Scenario::start_field`),
#   --duel-check (compare model/engine state; the required DLL also logs native checkpoints; ERROR duel check on drift)
#   --duel-replay FILE (an NPC duel's recording replayed on the client: same deal, field, LP, turn order, the NPC's moves;
#   make the player's by hand, the log's `duel replay: the recording answered` lines name them; ends at the first difference)
#   Detailed diagnostics also records exact engine inputs/answers and dependency fingerprints for replay.
#   state: server.db (SQLite, WAL, schema 6: one row per account, record, mail…) in data/ (ignored; --data-dir), backed up
#   into data/backups/ at start, hourly and at stop (`backups` lists, `restore latest|NAME` puts one back, server stopped)

# A dev server beside a live one (never 7443/8080): its own data, logs, ports and key-account profiles.
task dev:server                                   # or: -- --accounts 3 --port 17443 --http 18080 [-- --duel-lp 1000]
task dev:server -- --from-db copy/server.db --profile-for SomePlayer   # another server's accounts, a key profile each
eval "$(python3 tools/dev/scratch-server.py env --account 2)"   # in the client terminal; `task dev:server:stop` after
python3 tools/dev/scratch-server.py admin set anime-effects on   # an admin command on the scratch server's data (never a hand-made --data-dir)
python3 tools/dev/scratch-server.py dir                          # its folder alone, for scripts: "$(... dir)"/server.log
# Do not edit yo3.ini: the connection DLL supplies the local endpoints.

# admin subcommands (each takes --data-dir; `yo3-server --help` lists them all): each is one admin API operation (api.rs, POST /api/admin/v1/<op>, the
# token in data/admin.json): sent to the running server, else applied to the data folder under its lock; every change
# audited (`audit`). init-auth, restore and backups work on the files. WHO is a User ID or a player's name
target/release/yo3-server accounts                # list: User ID or key, role, country, players
#   add-account NAME [--also B,C]: make a key account; profile PLAYER FILE --advertise HOST exports its private profile
#   key WHO [--advertise HOST]: print (or make) an existing account profile
#   add-player WHO NAME, rename OLD NEW, set-country WHO CODE|auto (`countries` lists the codes)
#   give-bp WHO N, add-code CODE BP [--uses N], remove-code CODE, codes: BP and BOOSTERPASS codes
#   invite [--uses N] [--days D], invites, add-user USER, reset-code USER, set-role USER ROLE: password accounts (#23)
#   audit [--limit N]: the newest changes; stop: a graceful stop (as SIGTERM and Ctrl+C)
#   dev WHO COMMAND: a debug duel's !dev command for WHO's NPC duel (#104, debug-duels on);
#   kick, ban, restrict, lift, mute, unmute, sign-out WHO; maintenance --in MINUTES [--message TEXT] | --off (#26);
#   --by NAME records the moderator in the audit log
#   settings, set NAME VALUE, reset NAME: live settings (#24, settings.rs): login-regulation (the login banlist, an id
#   or a name; default "Season 16"), start-lp, turn-seconds, total-seconds, news, registration, server-name, headline,
#   min-launcher, the throttle's; saved in server.db, on a running server too. Restart-only ones: server.toml
#   (--config, config.rs). Tests set them with Config::settings or world.settings.set
#   TLS is required; there is no stock-client/IP fallback. Launchers sign in with a key profile (key accounts) or a
#   User ID and password (TLS operation 6, account_ops.rs). See docs/authentication.md. Tests call
#   logins::use_fast_hashing() before any password work.
```

The headless client (use private `:78` / `:79`; leave an existing `:77` client alone):

```bash
export YO3_INSTANCE=b                             # :78, logs/b/, prefix .wine-b/
export YO3_AUTH_PROFILE=/path/to/private/client.json  # absolute scratch-server profile path from above
# Create the private display and prefix only when they are not already in use.
tools/client/vclient.sh xvfb && tools/client/vclient.sh prefix
YO3_DISPLAY=:88 YO3_DESKTOP_DATA=/tmp/yo3-gui tools/client/vclient.sh desktop # foreground GUI; create its private display first
# YO3_DESKTOP_BIN=/absolute/path/to/bundle/yo3-revival tests an extracted bundle using the same private display/prefix.
# The beta launcher has no hosting settings yet: seed its scratch launcher.db with free ports and a private prefix
# first (docs/development.md, "Check the launcher").
tools/client/vclient.sh start && tools/client/vclient.sh login 0   # cold start, about 30 s
tools/client/vclient.sh start-stock               # after a GUI Play set up direct start; same private game/display/prefix
tools/client/vclient.sh check
tools/client/vclient.sh ui                         # open screens/dialogs, recent UI texts and Flash calls, duel field (--raw: JSON)
tools/client/vclient.sh npc [--second]             # from the map into a duel against Kaiba Corporation's NPC (talk, deck, janken, first/second)
tools/client/vclient.sh duel                       # the duel by card name (hands, field, Graveyard) and the question asked now with each
                                                   # choice by name, from the scratch server's log (--duel-check)
tools/client/vclient.sh shot NAME                  # logs/b/shots/NAME.png, then view it
tools/client/vclient.sh click X Y                  # also: rclick X Y (right), hover X Y (a card's large picture), key KEY, type TEXT, pixel X Y
tools/client/vclient.sh stop                       # only your own instance; also clears its crashed client
YO3_MOD_BUILD=tools/mod/build-ci tools/client/vclient.sh start     # with the DLL as the release builds it (tools/mod/build-ci.sh first):
                                                   # a crash can need that compiler (v0.1.85's did)
YO3_MOD_BUILD=tools/mod/build-ci tools/client/duel-rounds.py       # two tag duels to Next and back, its own scratch server

# In a second terminal, use YO3_INSTANCE=c (:79), a separate prefix, and another account's profile.
# Each account's first player is slot 0; login 1 means the second player within the same account.
# Coordinates below are the 1024x768 frame's. A 1024x600 window (YO3_XVFB_SCREEN=1024x600x24, or Options -> Screen)
# lays screens out differently: `login` knows its title (75 px higher); other clicks need that frame's own positions.
#   a duel between two clients: on each, the menu bar's duel button (195,752) -> Auto Duel (503,401) -> Confirm
#   (420,522), then Select Deck OK (393,533). The mod prepares a legal starting deck once after a fresh player's login;
#   Edit Deck is optional. NPC duel: map -> Kaiba Corporation (765,275), click through the talk, Yes (270,277),
#   pick a deck, OK (393,533), janken. In a duel a left click on a hand card does its default action (summon or set); a
#   right click opens the menu (xdotool button 3). Phase buttons: BP (645,240), M2 (710,240), EP (795,240).
#   the shop: map (370,190) -> greeting (540,150) -> Purchase Pack (510,216) -> a pack (348,225) -> Confirm and Purchase
#   (430,485 twice) -> SKIP (636,530) per pack
```

The tracer (what the client reads from each reply):

```bash
tools/client/vclient.sh start --trace                          # with the exports above: logs/b/fields.tsv
YO3_TRACE_HITS=0x473ae0,0x4725b0 tools/client/vclient.sh start --trace   # also log when these addresses run (H lines)
python3 tools/tracer/summarize.py logs/b/fields.tsv --missing                    # per reply: fields the client read but didn't find
python3 tools/tracer/summarize.py logs/b/fields.tsv --reply 0x2398               # everything read for one reply (top/sub level, caller)
tools/tracer/build.sh                                          # rebuild the tracer after editing it
```

Reverse-engineering helpers (`re/` holds the Ghidra project and the decompiled client, both ignored):

```bash
python3 tools/re/dispatch.py 0x4f4a4f 0x2398    # route a reply id through the global dispatcher; fields it reads
python3 tools/re/handlers.py 0x435950           # a screen's handler: per case, the field names and getters
python3 tools/re/yodis.py 0x435950 400          # annotated disassembly (shows the log strings Ghidra's C drops)
python3 tools/re/rtti.py ClassName              # vtable of a class (MSVC RTTI)
python3 tools/re/emp.py FILE.y3d                # decode a client data file
python3 tools/re/ypk.py x re/gfx '*main.swf' "<game dir>"/package/*.ypk     # extract files from the .ypk archives
ffdec -export script re/gfx/as/main re/gfx/data002.ypk/data/gfx/main.swf  # a Flash screen's ActionScript
grep -n '0x2775' re/yo3_decompiled.c            # find a request id in the decompiled client
```

Ghidra export (stop GhidraMCP first, because Ghidra locks the project):
`/opt/ghidra/support/analyzeHeadless re/ghidra yo3 -import "<game dir>/yo3.exe" -overwrite -scriptPath tools/ghidra -postScript ExportDecompiled.java "$PWD/re/yo3_decompiled.c"`

GhidraMCP tools (`mcp__ghidra__*`): `decompile_function_by_address`, `get_xrefs_to`, `disassemble_function`,
`list_strings`, `rename_function_by_address`, `set_decompiler_comment`. Name what we understand, so the project keeps
the knowledge.

Monkey testing (a scratch dir for the server's data and logs, never the repo's `data/`; the protocol monkey picks free
ports, so it runs beside a live server; exit status 1 on a failure):

```bash
tools/monkey/protocol-monkey.sh fuzz --seed 1 --plans 2000 --par 8      # plans of recorded, mutated, random, garbage requests
tools/monkey/protocol-monkey.sh duel --seed 1 --pairs 20                # Auto Duel pairs and NPC duels, random duel commands
tools/monkey/protocol-monkey.sh soak --secs 300 --conns 24 --duel-pairs 4   # all at once + floods + canary + monitor
tools/monkey/protocol-monkey.sh soak --secs 300 --players 100 --conns 40 --duel-pairs 30 2>proxies.log  # twice the beta's peak (#27): a
#   password account, sign-in and launcher proxy per simulated player; duel pairs between two accounts
tools/monkey/protocol-monkey.sh tag --seed 1 --groups 6 --rounds 4     # tag duels of 2-4 people, each through its own proxy
tools/monkey/protocol-monkey.sh accounts --seed 1 --requests 1500 --par 16  # account requests from many 127.x addresses
tools/monkey/protocol-monkey.sh repro FILE                              # a saved plan ($SCRATCH/failures/*/plan-*.txt)
tools/monkey/protocol-monkey.sh minimize FILE [--sig TEXT]              # cut a failing plan down (FILE.min.txt)
#   SCRATCH=/tmp/yo3-monkey holds server.log, stats.csv (rss, fds, data size over time) and failures/. The corpus is the
#   packet logs in logs/ (--corpus DIR). Add `--server-arg=--duel-lp --server-arg=1000` to end duels quickly. duel and
#   soak start the server with --duel-check (`--no-duel-check` to leave it off)
tools/monkey/ui-monkey.py --secs 1800 --seed 1                          # random clicks/drags/keys on both headless clients
#   uses private displays :78/:79 and isolated prefix/document copies, refuses busy displays, needs a release build.
#   Failures (screenshots, packets, logs): /tmp/yo3-ui-monkey/ui-failures/.
python3 tools/monkey/duel-report.py --server SERVER.log --client GAME_A.log GAME_B.log
#   Include all rotated parts of matching sessions. Every native acknowledgement is required; gaps fail validation.
python3 tools/monkey/duel-replay.py --server SERVER.log                  # list engine recording IDs in one session
python3 tools/monkey/duel-replay.py --server SERVER.log --duel 1         # replay exact recorded inputs/answers
python3 tools/monkey/duel-replay.py --recording DATA/recordings/pinned/ID.jsonl.gz   # a duel the server recorded (a player's `bug`)
YO3_RECORDING=FILE cargo nextest run --release -p yo3-server --test recording_check --no-capture   # that duel under the duel check
#   Requires the identical engine program and files; replays the engine, not the UI. Includes exact shuffled deck order.
```

## The loop: answering a new request

Changing how a game system behaves (making objects, wrapping its calls) rather than answering a request? Map the system
by reading first: [lessons from the tag duels](docs/development.md#hooking-a-game-system-lessons-from-the-tag-duels-97).

1. **Observe.** Start the server and run `vclient.sh start --trace && vclient.sh login && vclient.sh check`, then
   `tools/tracer/summarize.py --missing`. Look for:
   - an unanswered request (the last `<-` in `check`, or `UNHANDLED` in the server output)
   - fields the client looked up and didn't find (the tracer); `top` means the reply itself
   - a "There is no response from the server. (N)" dialog (N is the request id in decimal)
   - a Wine "page fault … at address X" in `logs/client-wine.log`, or an `E` line in `logs/fields.tsv` (traced runs):
     the exception and the game-code addresses on the stack, a rough backtrace even when Wine prints none
   - what is on screen: `vclient.sh ui` names the open screens and dialogs, the texts just shown, what the game
     just handed its Flash screens (NPC talk, dialogs, janken) and, in a duel, each slot's card and position (docs/development.md, "Which tool sees what"); a screenshot for the rest
   - clicks that do nothing: the screen may still be locked (the main screen locks itself until its startup steps
     finish; see the main-screen section of the protocol). `YO3_TRACE_HITS` shows which step it stopped at.
2. **Locate.** Find the request's builder and the reply ids its screen compares (grep the id in
   `re/yo3_decompiled.c`, or use GhidraMCP xrefs). Read which fields the handler reads.
3. **Check the global dispatcher.** Run `tools/re/dispatch.py 0x4f4a4f <reply id>`. Every reply also passes through
   it, and unchecked reads there have crashed us before.
4. **Record** the pair in `docs/protocol.md` with its evidence and status.
5. **Red:** add a contract test in `front_contract.rs` naming the client address it protects.
6. **Green:** implement in `front.rs` with the minimum the client reads.
7. **Live:** restart the server, rerun the traced client, confirm the tracer now shows the fields as `found`, check
   the client's own trace line (e.g. `… recv success`), and take a screenshot.
8. **Commit** test, code and docs together; update the feature's row in `docs/features.md` and tick its item in the
   release plan (the open `epic` issue on GitHub) or the Backlog (#138).

## Conventions

- Dashboard HTTP contracts come from the annotated Rust routes in `dashboard.rs` (utoipa-axum), not handwritten JSON
  or TypeScript DTOs. From `dashboard/`, `npm run api:generate` exports the pure Rust schema and runs pinned Orval;
  commit the spec and generated fetch/hooks/types/Zod together. Never hand-edit `dashboard/src/api/generated/`.
  Rust's `dashboard_contract` test checks schema drift without Node; `npm run api:check` checks the client without
  writing. Mount the staff router only on its dedicated `--dashboard-port` (opt-in, loopback) or the nginx-only
  `--dashboard-socket` with an exact `--dashboard-origin`; public password access is enabled for VPS testing, MFA pending. Your own server's owner signs in with a one-time pass (`owner_door.rs`), only with `--owned` and only on the loopback port. Keep host-token operations and the legacy fallback on the local management socket; never merge
  them into the staff listener, even for loopback callers. [Guide](docs/dashboard.md).
- Build messages with `Message::reply(0x2398).with("field", Value::…).item(Message::record()…)`. Request and reply
  ids are hex literals.
- Binary blobs are `Value::Bin`. Text (`Value::Text`) is read by the client up to the first NUL.
- Times sent to the client are JST (`jst_now()` in `front.rs`).
- Lists the client indexes (`item[0]`) need at least one record, or the client crashes.
- New content that grows (rows, ids, slots) meets a fixed table in the game: look it up in docs/client-internals.md,
  "What the game holds a fixed number of", and add its bound to `tools/engine/test_client_limits.py`.
- Game content (cards, banlists, decks, packs) comes from the client's files through `yo3-data`, never typed by
  hand. Decks and packs use CARD_Prop rows; regulations use Konami card ids. Cards the game never had come from the
  pinned EDOPro data (`engine/added/`'s four group files, `tools/engine/added-cards.py`); their rows are permanent.
- Unknown meaning: name the arm by its id, comment "meaning unknown", and list it as a guess.
- Python is only for tools (`tools/re/`, `tools/tracer/summarize.py`). Run it with system `python3` (capstone,
  pefile and pycryptodome are installed). The tracer DLL is C, built with mingw-w64 (`i686-w64-mingw32-gcc`).
- Message ids and UI text ids overlap: a number passed to `FUN_0051E6C0(table, id)` is a text string, not a reply.

- A card effect a player reports, or one `tools/engine/coverage.py` lists as never exercised, gets a scenario test
  (`duelcheck::scenario`, `tests/card_scenarios.rs`) before any fix. New tests name their cards with
  `scenario::card("Name")` (the id the client knows, a stand-in for a newer card) rather than ids looked up by hand.
- Tools live in `tools/<area>/`, each with a `--help`; Python tests are `test_*.py` (unittest, standard library),
  shell tests `test-*.sh`. Register a new Python test in `tools/check.py` (PY if hermetic, else OTHER with what it
  needs; `test_check.py` fails otherwise), and give a new common command a task. A helper an agent writes twice
  belongs in `tools/`, not in a scratchpad.

## Environment gotchas

- Platform scope: 64-bit Windows 10/11 and Linux with Wine. Windows 7 is unsupported and compatibility work is
  out of scope for now; do not pursue it unless the user explicitly reopens it. This applies to Desktop and Scripts.
  Desktop runs there with VxKex (docs/launcher.md, Windows 7); the `win7` VM has it. Test C helpers for it with
  `task build:mod:ci`: this machine's mingw-w64 links the Universal CRT, missing on 7.
- The user's shell aliases `ls` → eza and `cat` → bat. Use `command ls` / `command cat` in scripts.
- Don't run `cargo fmt`: there is no `rustfmt.toml` and the code was never formatted with the defaults (lines run to
  about 120 columns), so it rewraps every file. Match the surrounding style by hand.
- `pgrep -f` / `pkill -f` match the calling shell's own command line. Find processes by port (`ss -ltnp`) instead.
- Ports: authenticated TLS 7443, internal HTTP/admin 8080 (loopback). The launcher assigns private local game ports.
  Set `YO3_AUTH_PROFILE` before `vclient.sh start`; the INI is unchanged and the connection DLL is required.
- Game install: `~/.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3` (override with `YO3_GAME_DIR`).
- A crashed client stays frozen in winedbg. Run `vclient.sh stop` before relaunching.
- Software rendering under Xvfb: boot takes about 20 s, and there's a "Click the screen" logo between the splash and
  the menu (`login` handles both).
- Ghidra 12.1.2 lives at `/opt/ghidra`. GhidraMCP 2.0 runs headless (`--no-analyze`) on `re/ghidra`, registered in
  the local MCP configuration. Only one Ghidra process can hold the project at a time.
- Ghidra's addresses use the exe's preferred image base `0x400000`. Native Windows ASLR can map it elsewhere;
  DLL code/data/vtable addresses must resolve through the actual module base (`tools/mod/game-image.h`).
- With `--trace`, the client's own stdout trace reaches `logs/client-stdout.log` in buffered chunks, so recent lines
  can lag. `logs/fields.tsv` is written straight away. Wine's `winepath` prints startup noise on stderr; silence it.
- Wine assumes one X display per prefix: two clients in one prefix on two displays die with X `BadWindow`. Each extra
  client gets its own prefix (`vclient.sh prefix`, a btrfs reflink copy of `~/.wine`, so near-instant).
- Each launcher authenticates its account key over TLS. Two clients sharing an IP keep different identities; each
  needs its own private profile. Additional players of one account use `login SLOT`. No legacy client path exists.
- The Ghidra C export drops the client's log strings, so a log line ("chat room list success") can't be grepped
  there. Use `yodis.py` on the handler to see which case prints it.
- A Windows 11 VM (libvirt `win11`, 192.168.122.71, shared folder `/data/shared`, guest `Z:`) runs the real client
  natively. Desktop and Scripts standard-user startup, a complete checked NPC duel, exports and updater activation
  passed on build 22000.2538 using a private writable game copy. Windows 10/protected-folder checks remain separate.
  Use VM input only with explicit user authorization; libvirt/QEMU virtual input does not move the host pointer.
  Keep the VM/host clocks correct for TLS; the scratch identity is renewed without replacing its key when needed.
  A guest connecting to the host needs a profile/certificate for that host. Networking reaches the host once
  firewalld's `libvirt` zone allows TLS port 7443 (its catch-all reject blocks
  them; the user runs `sudo firewall-cmd --zone=libvirt --add-port=7443/tcp`).
- Drive the Windows VMs (`win7`, `win10`, `win11` in `tools/vm/vms.toml`) with `task vm -- …`, never with scratch
  scripts: `shot VM FILE` (looking never needs permission), `click`/`scroll`/`type`/`key` (QEMU's virtual tablet and keyboard; `scroll` is the mouse wheel),
  `run VM -- CMD` (a cmd.exe command in the signed-in session through the shared folder: its output and exit code come
  back; OpenSSH instead when the VM has `ssh`), `put` (files into `Z:`) and `wait --changed | --pixel`. The guest's
  screen size is read from each screenshot, so coordinates are always the screenshot's. An elevated prompt can't see
  `Z:`: `run` a copy to `C:` first. Test C helpers built with `task build:mod:ci` (msvcrt, as released).
- Card drags (Edit Deck, Card Swap) need a hover before the press: `xdotool` on the client's display, moving onto the
  card's left edge, pausing, then `mousedown`, moving in steps and `mouseup`. `vclient.sh click` alone can't drag.
- Chat request fields arrive nested in one item (tag 10), not at the top level. Check a real packet before assuming
  a request's layout.
- A game that crashed under Wine leaves its "serious problem" dialog with the processes alive, and the next start of
  that instance may never show a window: `vclient.sh stop`, then `wineserver -k` with that instance's own
  `WINEPREFIX`, before starting again. Never kill another prefix's processes.
- Start a scratch server with `scratch-server.py start` (or restart one from the repo folder): started from elsewhere it
  can't find the rules engine and every duel ends at once.
- `img://NAME` of a texture the game hasn't loaded breaks a Flash movie of ours (a black block); the player's own face
  texture (`game/face00`) exists only from a duel's start.
- The launcher embeds the compiled Flash scripts (`tools/mod/flash/*.swf`): after `make-flash.py`, rebuild yo3-launcher
  and restart the client, or the game keeps the old screens.
- A long branch behind a moved main: merge main into it (one round of conflicts) rather than rebasing every commit,
  then fast-forward main.
- The tracer's reply attribution is a 300 ms window after each `request` read, so local data read just after a reply
  (e.g. banlist files) can be listed under that reply. The `top`/`sub` column tells you which dataset was read.
