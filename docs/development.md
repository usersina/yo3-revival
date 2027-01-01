# Development guide

These commands run in a **source checkout**, not an extracted release. For playing, use
[Desktop](launcher.md) or [Scripts](scripts.md). Contributors should first read the
[working guide](https://github.com/usersina/yo3-revival/blob/main/AGENTS.md).

The [dashboard development guide](dashboard.md#local-development) covers the React dashboard, disposable server,
Rust/OpenAPI/Orval generation and contract checks.

- [Development guide](#development-guide)
  - [Build from source](#build-from-source)
  - [Checks](#checks)
    - [Tools](#tools)
  - [Check the launcher](#check-the-launcher)
    - [The official server list](#the-official-server-list)
  - [Storage cost](#storage-cost)
  - [Capacity (R7, #27)](#capacity-r7-27)
  - [Which tool sees what](#which-tool-sees-what)
  - [Add a card the game never had](#add-a-card-the-game-never-had)
  - [Duel diagnostics](#duel-diagnostics)
    - [Effect coverage and scenario tests (#67)](#effect-coverage-and-scenario-tests-67)
    - [The rules engine](#the-rules-engine)
  - [Build release bundles](#build-release-bundles)
  - [Verify the packaged updater](#verify-the-packaged-updater)
    - [Signing releases](#signing-releases)
    - [launcher.db and released launchers](#launcherdb-and-released-launchers)
  - [Publish a release](#publish-a-release)
  - [Issues](#issues)

## Build from source

On Linux, install Rust/Cargo **1.98.1 or newer**, a C++17 compiler (`g++`; the rules engine builds EDOPro's core), Git,
curl, and 32-bit MinGW GCC/binutils (`i686-w64-mingw32-gcc`, `i686-w64-mingw32-dlltool`). Windows release builds also
need 64-bit MinGW GCC and G++ (`x86_64-w64-mingw32-gcc`, `x86_64-w64-mingw32-g++`; on Debian/Ubuntu
`gcc-mingw-w64-x86-64 g++-mingw-w64-x86-64`): the rules engine's C++ core is compiled for Windows. Linux game testing needs Wine.
The GUI also needs pkg-config and X11/Wayland/xkbcommon development libraries; on Debian/Ubuntu these are
`pkg-config libx11-dev libwayland-dev libxkbcommon-dev`.
X11 startup also needs `libxcursor1 libx11-xcb1 libxi6 libxkbcommon-x11-0` at runtime.
The self-hosted release runner has them installed as one-time prerequisites; jobs do not have sudo access. Every
workflow job runs on it (`[self-hosted, home]`; from 2026-11-26 to 2026-11-29 they ran on GitHub's `ubuntu-26.04`
runners while the home VM was off). How the release job is laid out for speed: [Release CI](#release-ci).

The root `Cargo.toml` owns the shared crate version, edition, license, Rust baseline, dependency versions and lint
settings. Every crate inherits them; crate-specific features such as Iced's renderer and Windows APIs stay in that
crate's manifest. Change shared versions there and review `Cargo.lock` when updating dependencies. Internal crate
dependencies use workspace paths and the workspace crates advance together. Published bundle versions still come from
`CHANGELOG.md` through `YO3_BUILD_VERSION`; reorganizing package metadata does not publish or bump a release.

Desktop's GitHub HTTPS clients use the Mozilla roots in `webpki-root-certs`, independently of the operating
system's certificate store. Refresh that dependency with releases. This trust policy does not accept OS-installed
private or HTTPS-interception CAs and does not use the platform verifier's revocation data; certificate signatures,
validity dates and hostnames remain checked. Game-server identity pinning is separate. The opt-in live check is
`cargo test -p yo3-desktop --lib github_live_https_with_bundled_roots -- --ignored --nocapture`; ordinary tests use
local TLS fixtures and need no GitHub connection.

The scratch-server lifecycle check needs a built server and the original game files. Run it explicitly with
`python3 tools/dev/test_scratch_server_live.py` (`YO3_SERVER` / `YO3_GAME_DIR` can select them). The ordinary Python
CI group keeps only its hermetic checks, so a cached binary cannot accidentally opt CI into starting a real server.

```bash
git clone https://github.com/usersina/yo3-revival.git
cd yo3-revival
engine/fetch.sh
cargo build --release -p yo3-server -p yo3-launcher -p yo3-desktop -p yo3-engine
tools/mod/build.sh
```

Build metadata resolves Git's actual HEAD/reference paths, including linked worktrees and packed references.
Source archives without `.git` use `YO3_BUILD_COMMIT` or `unknown`; neither case forces repeated unchanged builds.
`yo3-tunnel/tests/build_metadata.rs` checks these layouts.

For an existing checkout, skip cloning. Open `./target/release/yo3-revival` for the Desktop app. For CLI setup, follow
[Scripts setup](scripts.md#play-on-your-own-pc), replacing `./yo3-server` with `./target/release/yo3-server` and staying
in the repository root. The play equivalent is:

```bash
./target/release/yo3-launcher --profile /absolute/path/client.json \
  --game-dir "$HOME/.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3" \
  --injector tools/mod/build/yo3-auth-launch.exe --dll tools/mod/build/yo3-auth.dll
```

Source builds use the checkout's `engine/` data and the `yo3-engine` program beside the server in `target/release/`.
The release bundles carry both. The rules engine runs natively; dashboard development and builds use Node.js.
Game content comes from the installed client; never commit game files, extracted data or reverse-engineering exports.
The [repo map and exact scratch commands](https://github.com/usersina/yo3-revival/blob/main/AGENTS.md#commands)
cover server setup beside an existing live session.

## Checks

For independent dashboard delivery (#62), see the [compatibility gate](deployment.md#independent-dashboard-updates-62).
`python3 tools/containers/test_dashboard_delivery.py` checks cumulative eligibility using real Git histories.
`tools/containers/test_dashboard_browser.py` runs production browser checks against existing images, without
compiling Rust or using production data. `tools/containers/test_dashboard_runtime.py` builds disposable images to
test runtime equality and stale-asset removal. `test_dashboard_deploy.py` rehearses real replacement/rollback with
its own registry and stack. `test_dashboard_workflow.py` checks the shared FIFO, home runner, trusted triggers and
verification-before-deploy wiring. Full releases and independent UI delivery run on `[self-hosted, home]`; see
the [runner prerequisites](deployment.md#home-runner). The first automatic run still needs verification on GitHub.

`tools/check.py` groups the local checks. CI uses its Python registry and docs group; Rust, dashboard and browser
checks run in dedicated workflow steps with the same commands. Required tools and platform dependencies must still be installed. `task --list` shows the rest of the tooling.

```bash
task check -- py docs   # the hermetic Python tests and the docs links: seconds
task check:lint         # actionlint (skipped locally if not installed) and Clippy with -D warnings
task check              # all of it, in CI's order: lint, py, docs, rust (engine sources, nextest), dashboard, e2e
task check:list         # each group's steps
task check:mod          # local only: build the connection DLL, then its Wine tests (private :78; see below)
task check:cards        # the duel check's 240 duels, then which card effects they exercised
```

`mod` is a local group: CI's release job never runs it, because it needs Wine and a private display.
`tools/mod/test-direct.sh` needs `YO3_WINEPREFIX` set to a fresh private prefix, `YO3_GAME_DIR` when that prefix has
no game, and the release builds it names (the Linux server, and the Windows `yo3-launcher` with `cargo build --release
--target x86_64-pc-windows-gnu -p yo3-launcher`). Without `YO3_WINEPREFIX` the group reports that step as skipped
(and passes on the rest); with it but without the rest, the step fails and the group says so:

```bash
YO3_WINEPREFIX=/tmp/wine-direct YO3_GAME_DIR="$HOME/.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3" task check:mod
```

### The real-game checks

The server's tests, the duel check and the self-play never run the game, so a limit of the game itself goes unseen: the
added cards passed its 8,192 rows in v0.1.64 and players' games closed by themselves until v0.1.72 (#151, #152). Nor did
they play a duel to its end in it, so the connection DLL's own mistakes reached players in v0.1.83 to v0.1.86
([crash history](client-internals.md#crash-history-and-the-rule-each-one-taught)). These layers cover that now:

| Layer | Where it runs | What it catches |
| --- | --- | --- |
| `tools/engine/test_client_limits.py`: our cards and characters against the room the connection DLL makes, read from its sources | CI and `task check -- py`, under a second | content past a [known limit](client-internals.md#what-the-game-holds-a-fixed-number-of) |
| `tools/mod/test_kept.py`: every object of the game's the DLL remembers is in `kept.h`, which forgets it as the game deletes it | CI and `task check -- py`, under a second | a pointer kept past its object's life |
| `task check:game` (`tools/release/game-check.py run`), about 25 minutes, in three parts: | a development machine: it needs the game, Wine, Docker and a private display (`YO3_INSTANCE=b`) | |
| 1. the DLL's tests (`tools/mod/test-dll.sh`); `test_hook_stack.py` compares every hook and every call into the game with `yo3.exe`'s own bytes | | a hook or call that leaves the stack off |
| 2. `tools/client/duel-rounds.py`: two tag duels in a row to Next and back, with a start left by the Back arrow, OK pressed at once and clicks while the duel loads, on the DLL **as the release builds it** (`tools/mod/build-ci.sh`) | | what only a played duel shows, and only the release's compiler |
| 3. `tools/client/card-sweep.py`: every added card previewed, on that same DLL | | limits nobody knows of yet |
| `tools/release/game-check.py verify`: the record `check:game` writes, `tools/release/game-check.json`, is of these very files | the release job's first step, a second | a release whose cards, characters or DLL changed after the checks |

CI can't run `check:game`: the game's files are Konami's and are never in the repository or on the runner. So the
record is the gate: commit it with the release, and run the checks again when CI says they are stale.

### Release CI

The release job (`.github/workflows/release.yml`) on the home runner builds once and tests once (2026-11-29):

- **One optimized build.** `tools/release/release.sh` builds the bundles in release, and the tests run in release too,
  with the same `YO3_VERSION` in the job's environment, so they reuse that build instead of making a second, debug one.
  The browser contracts start their API server from it as well (`YO3_DASHBOARD_RELEASE=1` in
  `dashboard/playwright.config.ts`). Only Clippy's check build is a debug one.
- **One test run, against the engine the bundles ship.** `tools/engine/test-shipped.sh BUNDLE --workspace --release`
  runs every crate's tests with the extracted Desktop bundle's rules engine and card scripts, with `YO3_SMOKE=all` (every
  added card's smoke test). It replaces a debug test run, a second debug run of the server's and engine's tests
  against the shipped engine, and a separate release smoke run.
- **No long pole.** The per-card fuzz runs as eight tests side by side, the added cards' smoke test as twelve and the
  model-brain duel check as four (`tests/card_fuzz.rs`, `tests/added_cards_smoke.rs`, `llm_brain.rs`); each was one
  serial test, the fuzz alone 15 minutes.
- **A cheap engine start.** The ~2,300 scenario tests start an engine each: with the anime versions on its start took
  0.86 s (`Cards::open_with` scanned every card row for each added card) and a scenario with cards on the field started a
  second engine to ask their types. Now 0.1 s, and one engine.
- **No dependency built twice.** Features only tests asked for (`tokio`'s `test-util`, `getrandom`'s `std` and
  `regex-syntax`'s Unicode tables through `proptest`) are on in every build (`Cargo.toml`), so the bundles' build and
  the tests' agree. As test-only features they made the test build recompile 58 crates after the bundles'
  (`tokio`, `hyper`, `axum`, `reqwest`, the `iced` stack and our own); now 24, our crates' test builds and the
  test-only dependencies. Cargo's `resolver.feature-unification = "workspace"` does not cover dev-dependencies.
- **Warm Cargo output.** `local_cargo_cache.py` keeps the target directory on the runner and each of our crates' newest
  build, so a commit that leaves the rules engine's C/C++ core alone does not compile it again.

Measured on the development machine (12 threads, 2026-11-29), the whole workspace suite in release: 39.8 minutes and
16,070 CPU-seconds before the engine-start fix and the shards, 8.7 minutes and 4,694 CPU-seconds after (with the build);
every test passed both times. The home runner has 6 vCPUs.

Why it was slow, measured on the v0.1.27 run (GitHub's 4-vCPU runner): debug tests 58 min, the shipped-engine rerun
22 min, bundles 12 min, the release smoke run 9 min and the browser contracts 9 min, about 1h55 in all; the v0.1.28
run passed its two-hour limit in its debug tests. The engine program's own code unoptimised was the biggest cost
(`anime_only_02`: 519 s against a debug engine program, 83 s against the bundle's), which also slowed local debug runs:
`Cargo.toml` now optimises `yo3-engine` and `serde_json` in the dev profile. sccache (as in
[this write-up](https://rolandsdev.blog/posts/faster-rust-ci-sccache-and-cargo-llvm-cov/)) is not used: it pays off when
jobs start from an empty target directory, and the home runner keeps its own; our crates, which a commit changes,
miss any cache.

A new Python test goes in `tools/<area>/test_*.py` (unittest, standard library) and is registered in
`tools/check.py`: in `PY` if it needs nothing outside the repository, else in `OTHER` with what it needs.
`tools/test_check.py` fails on an unregistered test, and on `release.yml` copying the list instead of running it.

### Tools

| Tool | What it does |
| --- | --- |
| `tools/dev/slow-link.py` | A relay that behaves like a home connection between launchers and a scratch server: delay, jitter, stalls, cut connections; `--profile` writes the profile that goes through it. `protocol-monkey.sh tag --slow-link "--delay 80 --stall 2"` plays random tag duels through one |
| `task dev:server` (`tools/dev/scratch-server.py`) | A scratch server beside a live one: free ports (never 7443/8080), its own data and logs, key accounts and their profiles; `--from-db FILE --profile-for WHO` starts from a copy of another server's database; `--host HOST` names the address a client dials (a VM's: `--host 192.168.122.1 -- --bind 0.0.0.0`, only on ports the VM's firewall zone allows, never 7443/8080). `env`, `status`, `stop` (always with the server's DIR when others may run) |
| `task client -- …` (`tools/client/vclient.sh`) | The headless game client on a private display |
| `task client:scenario -- FILE` (`tools/client/ui-scenario.py`) | A scripted UI scenario on the running headless client: clicks, keys and text, then `expect text`, `expect flash` or `expect component` against the UI probe since the last action. On failure, the UI view and a screenshot. Scenarios live in `tools/client/scenarios/` (`card-search.scn`; `stadium-janken.scn`, the Stadium's computer match to the janken's answer, needs an open Ultimate Match on the server: its header) |
| `task check:cards` (`tools/engine/coverage.py`) | Which card effects the duel check's self-play exercised: per pool card, its chain links activated, resolved, resolved with a visible result, negated; `--sweep target/tmp/card-sweep.tsv` for a card sweep. A list to choose scenario tests from, not a gate |
| `task check:decks` (`tests/deck_coverage.rs`, `coverage.py --decks`) | Every preset deck the client ships (starter, structure, character and NPC decks) self-played; the report lists their effect cards that no duel, these or the duel check's, exercised, with the decks holding each (`--deck Yusei`, `--limit N`). `tools/engine/cardtext.py ID...` prints a card's text from the engine's data |
| `task vm:smoke` (`tools/vm/smoke.py`) | The standard Windows check of a release build: the newest `dist/` Desktop bundle (`git fetch --tags && task release` first) unpacked on the win11 VM, its own launcher and DLL against a scratch server on 192.168.122.1:1214, then the title, ONLINE and the player; from the server's packet log: login, the chat joining the Lobby by itself, a typed line delivered, `/p Server bug` answered. Screenshots and the server log in its output folder; exit 1 on a failed check. It drives the VM's virtual input: only on a VM you may drive |
| `task vm -- …` (`tools/vm/vm.py`) | The Windows VMs in `tools/vm/vms.toml` (`~/.config/yo3-revival/vms.toml` overrides): `list`, power and snapshots, `shot`, `click`, `type`, `key`, `run VM -- CMD` (output and exit code back), `put`, `wait` |
| `task build:dev` | Release builds of the server, launchers, Desktop and engine, and the connection DLL, as dev builds: it clears a stale `YO3_VERSION`, which would make the launcher refuse them |
| `YO3_ALT_ART_ODDS=1 yo3-server` | Test hook on the server (not a setting): one pull in N of a pack gives another artwork of the card (1: every pull that has one), for live checks of #19 |
| `task build:mod:ci` (`tools/mod/build-ci.sh`) | The connection DLL as releases build it (Ubuntu's mingw-w64, `msvcrt.dll`), for tests on real Windows; set `YO3_BUILD_VERSION`/`YO3_BUILD_COMMIT` to a release's to swap a file into that release |
| `task release` (`tools/release/release.sh`) | The Desktop, Scripts and Server bundles into `dist/` |
| `tools/mod/make-flash.py` | Our Flash movies: compiles each `tools/mod/flash/NAME/frame_1/DoAction.as` (ActionScript 2) with ffdec into a blank movie, `tools/mod/flash/NAME.swf`, and writes `flash-movies.h` for the DLL's own (the hall tile); `--check` (no ffdec needed) fails when `flash-movies.h` is not made from the compiled movies kept in `tools/mod/flash/`. The launcher embeds the compiled scripts of the screens it builds from the game's movies (`yo3_data::added`, `include_bytes!`), so rebuild `yo3-launcher` after it; the launcher remakes its added files when they change |
| `tools/mod/preview-flash.sh [SCREEN [SECONDS]]` | A Flash screen without starting the game: makes `logs/preview/files/` from this machine's game files as the launcher does (the `screen_preview` example of yo3-data: the screens, every game movie, the portraits, faces and card thumbnails), then plays SCREEN (default `yo3_tag_team`) in Ruffle's web build in headless Chrome (`tools/mod/preview-shot.mjs`, no window anywhere) for SECONDS (default 8) and saves `logs/preview/SCREEN.png`. `PREVIEW_VARS` gives the movie flashvars as a query (`open=1` the picker open, `decks=1` a computer's Select Deck, `h600=1` the 1024×600 layout, `vs=font` the team screen's VS in the game's font instead of the owner's picture; the page adds `preview=1`), `PREVIEW_LOG=1` prints the page's console. SCREEN `-` only makes the files. Ruffle draws no filters, draws masks as fills and shows text ids raw (`$14080`); check the real look in the game. Needs the Ruffle web build (`RUFFLE_WEB`, default `logs/tools/ruffle-web`) and Chrome |
| `tools/client/cutins.py [--duel] [--until TEXT] [--count N]` | A tag duel's turn cut-ins checked without watching (#97): with `--duel` it first goes from the map into a tag duel from the Tag Duel Hall's saved team (`tools/client/npc-duel.py --hall --second`: the partners play turns 2 and 3), then ends your turns, answers chain questions No, records the game window (ffmpeg x11grab, 6 frames a second) and prints the connection DLL's time-stamped lines: every swap and every cut-in (side, whose model, character, motion, the speaker's NPC id). Cut-in frames go to `logs/<instance>/cutins/` labelled with whose turn it was, with `sheet.png` putting them on one page. About three minutes from the map. Needs the scratch server's `YO3_SCRATCH` exported (its session logs hold the DLL's lines) |

Fetch engine dependencies before engine tests; game-data tests can skip without an original installation.
DLL/loader changes also need `tools/mod/test-dll.sh` and `tools/mod/test-loader.sh`. See the working guide for the
additional direct-launch fixture and prerequisites.

Keep the user's screen, default ports, live data and `:77` client untouched. Use private Xvfb displays, separate
Wine prefixes/documents, scratch server data and free alternate ports through `tools/client/vclient.sh`.
Never run `cargo fmt` across this repository; match its existing style.

## Check the launcher

The beta launcher ([#20](https://github.com/usersina/yo3-revival/issues/20)) is built from the
skin kit ([style guide](launcher-style.md)). Two example programs show the kit without the game:

```bash
cargo run --release -p yo3-skin --example gallery       # every component and state
cargo run --release -p yo3-skin --example main_screen   # the #21 look spike
```

The launcher has no setting for its servers' ports, so a live check beside a real setup starts from a scratch app-data
folder whose settings already name free ports (Singleplayer's `listen_port`, which Open to LAN uses too) and a
private Wine prefix. Run it on a private display only:

```bash
YO3_INSTANCE=d tools/client/vclient.sh prefix          # .wine-d: a private prefix, not shared with a running client
DATA=$(mktemp -d /tmp/yo3-gui.XXXXXXXX)
python3 - "$DATA" "$PWD/.wine-d" <<'PY'
import json, os, sqlite3, sys
db = sqlite3.connect(os.path.join(sys.argv[1], "launcher.db"))
db.executescript("CREATE TABLE settings (id INTEGER PRIMARY KEY CHECK(id=1), body TEXT NOT NULL);"
                 "CREATE TABLE servers (id INTEGER PRIMARY KEY, body TEXT NOT NULL); PRAGMA user_version=1;")
db.execute("INSERT INTO settings VALUES (1, ?)", (json.dumps({"wine_prefix": sys.argv[2], "listen_port": 17443, "host_port": 17543,
           "bind_address": "127.0.0.1", "host_address": "localhost", "game_dir": ""}),))
db.commit()
PY
env -u WAYLAND_DISPLAY DISPLAY=:88 YO3_DESKTOP_DATA=$DATA ./target/release/yo3-revival
```

An empty `game_dir` opens Setup first. A development launcher needs a connection DLL built with the same version
(`tools/mod/build.sh`); a release DLL left in `tools/mod/build/` shows Repair, and Setup's Details says why.

Two more things keep a live check private:

- **The credential store.** On Linux the launcher reaches the Secret Service through the session bus, which it finds
  under `XDG_RUNTIME_DIR` even without `DBUS_SESSION_BUS_ADDRESS`. Start it with both pointing away from your desktop
  (`env -u DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR=$DATA/run`, a private folder) so Multiplayer's Stay signed in can't
  write to your own store; it then shows as unavailable, which is a state worth seeing too.
- **The prefix's user folders.** A copied prefix keeps Wine's links from `drive_c/users/<you>/Documents` (and Desktop,
  Downloads…) to your real home folders, so the game would write there. Replace those links with empty folders in the
  copy, and point the launcher's game folder at the copy's own game.

**Updates (#32) without publishing a release.** A development build (debug assertions on) reads a fake newer release
from `YO3_UPDATE_FAKE_METADATA` (GitHub's release JSON: `tag_name`, `body`, and one asset with its `sha256:` digest) and
stages `YO3_UPDATE_FAKE_ARCHIVE` in place of the download, without the signature check (`tools/release/test-packaged-update.sh`
checks that); release builds ignore both. Build it with a stable version
(`YO3_BUILD_VERSION=v0.0.21`, in its own `CARGO_TARGET_DIR` so the main build isn't rebuilt), or the check says it is a
development build. The archive needs a `bundle.json` whose components' checksums match, like the fixtures in
`crates/yo3-desktop/tests/update_activation.rs`; a `yo3-revival` script that writes the readiness acknowledgement plays
the new version. The ribbon, What's new and Restart to install then work as with a real release, and a script that
exits shows the failed-start notice. The debug window redraws slowly on Xvfb: wait a few seconds after each click.

On Xvfb there is no window manager: give the launcher keyboard focus (`xdotool windowfocus`) before typing, and raise it
(`xdotool windowraise`) before clicking it while the game is open. Copy in the launcher reaches that display's
clipboard (`DISPLAY=:88 xsel -o -b` reads it).

Open to LAN makes your own server listen on every interface of the PC on its port: use a free scratch port. A friend's check is a
second launcher with its own scratch data, prefix and display (`:89`), pasting the host's invite link under Other
servers. Avoid clicking what opens the browser or a folder (Report a problem, the logs folder button) on a private display:
the system's opener may reach your own desktop.

### The official server list

The Multiplayer tab reads a server list signed with an ed25519 key whose public half is built into the launcher
(`multiplayer::OFFICIAL_LIST_KEYS`). The project's list is `deploy/official-servers.json` (today: YO3 Revival,
`ygo-3-revival.work.gd:7443`). Each release signs it with the `SERVER_LIST_KEY` secret (the private key, PKCS#8 in
base64; the owner also keeps it in their password manager) and attaches it as `servers.json`, which launchers fetch from
the latest release and cache. A release fails rather than publish without it. `yo3-server-list` makes the key, signs a
list and checks a signed file:

```bash
cargo build -p yo3-desktop --bin yo3-server-list
target/debug/yo3-server-list keygen /safe/place/list.key          # prints the public key; keep the file private
target/debug/yo3-server-list sign servers-list.json /safe/place/list.key servers.json
target/debug/yo3-server-list verify servers.json PUBLIC_KEY_HEX
```

The same key signs the launcher's Singleplayer news. `deploy/news.md` (a `## ` heading per entry, Markdown bodies,
[the panel](launcher.md#the-information-panel)) is signed by `.github/workflows/news.yml` on each push to main that
changes it and published as `news.json` on the `news` branch, which launchers fetch, check and cache (`news.rs`; a
file that fails the check is ignored, an older version never replaces a newer one). To try a news file before
publishing it, sign it with a key of your own and point a debug build at it:

```bash
target/debug/yo3-server-list keygen /tmp/news.key                 # prints PUBLIC_KEY_HEX
target/debug/yo3-server-list sign-news deploy/news.md /tmp/news.key /tmp/news.json
YO3_NEWS_FAKE_FILE=/tmp/news.json YO3_NEWS_FAKE_KEY=PUBLIC_KEY_HEX target/debug/yo3-revival
```

The list is `{"version": N, "servers": [{"name", "address", "identities": [...], "region", "description",
"invite_only"}]}`: each server's identities are the SHA-256 of its public key (the one `yo3-server` shows), two while it
rotates its key. A higher `version` replaces the cached list: raise it with every change to the list. To rotate the list's own key, ship a launcher that knows
both public keys before signing with the new one.

## Storage cost

The server keeps one row per account (with its players), record, friendship, mail, team, event and rental in
`server.db` (#22). The accounts are copy-on-write: a change copies only the account it touches, and a save serializes and
writes only accounts whose copy changed. Measured on 2026-11-15 (release build, NVMe), with 300 accounts of 4 players
owning 1,500 different cards each: one purchase, with its rollback copy and its save, takes about 2 ms; before, building
the accounts document alone took 115 ms, under the hub's lock. Re-measure with
`cargo test --release -p yo3-server --test accounts save_cost -- --ignored --nocapture`. The smaller domains still build
their whole document on each change and write only the changed rows.

## Capacity (R7, #27)

Measured on 2026-11-15 (release build, Ryzen 5 3600, 12 threads), by sampling each `yo3-engine` process's memory and
CPU time from `/proc` while tests played whole duels:

| What | Memory | CPU |
| --- | --- | --- |
| A duel between players (the duel check's self-play) | about 47 MB per engine | 0.16–0.3 s for the whole duel |
| An NPC duel with the bot's look-ahead (`npc_bot`, both sides thinking) | 81–99 MB per engine | 3–45 s per duel; with one NPC about half, spread over the duel |
| The server, idle / under 100 flooding connections | 17 MB / up to 275 MB | |
| A save (#22) | | about 2 ms |

So `max-duels` defaults to 30 (about 3 GB of engines at most) and `max-players` to 500: a 4 GB, 2–4 vCPU server
covers the closed beta's expected peak (about 50 players, 15 duels) with room. Each NPC duel's bot can take a core
while it thinks.

The soak at twice that peak passes: `tools/monkey/protocol-monkey.sh soak --secs 300 --players 100 --conns 40
--duel-pairs 30 2>proxies.log` (2026-11-16, the same machine, the monkey on it too). `--players` gives each simulated
player its own password account, sign-in and launcher proxy, as each real player's launcher has: 60 of them in 30 duel
pairs (Auto Duels between two accounts, and NPC duels), 40 sending fuzzing plans from their own sessions. In 300 s:
1,273 duels matched, 683 began and 518 ended with a result; no failure; the canary never stalled (median 310 ms, p99
944 ms, worst 1.86 s against the 2 s limit); the server peaked at 317 MB and 639 file descriptors and restarted cleanly
on the run's data. The in-process proxies report each dropped connection on stderr, hence `2>proxies.log`. The same
soak through the one key account's proxy (no `--players`) stalls at 100 flooding connections: that proxy, not the
server, is the bottleneck. The same soak on a VPS waits with the VPS (#47).

## Which tool sees what

Each debugging tool sees one layer. Start from the question and pick the tool that sees that layer. Commands are in
the [working guide](https://github.com/usersina/yo3-revival/blob/main/AGENTS.md#commands).

| Tool | What it sees | Use it for | Blind spots |
| --- | --- | --- | --- |
| Packet log (`--log-dir`: `packets-*.jsonl`, `[YO3 PACKET]` lines) | Every request and reply on the wire, decoded | Unanswered requests, reply contents, duel commands the server sent | What the client did with a reply |
| `vclient.sh check` | Client alive, its own `File.cpp Lnnn` trace lines, Wine crashes, the last packet | A quick health check after each step | The trace arrives in buffered chunks; nothing about the screen |
| Field tracer (`vclient.sh start --trace`, `tools/tracer/summarize.py`) | Every field the client looked up in each reply, found or missing; `E` lines for exceptions | New reply shapes, missing fields, crash addresses | Attribution is a 300 ms window; local data read then is listed too. Addresses in and out are Ghidra's: Wine 11 loads the game at a different base each run (the header's `base=`), and before 2026-12-11 the tracer then hooked nothing (`find=SKIPPED`, `hits=0`) |
| `YO3_TRACE_HITS` (with `--trace`) | Whether given client addresses ran | Where a screen's startup steps stopped | Only the addresses you name |
| UI probe (`vclient.sh ui`, [details](client-internals.md#the-ui-probe)) | Open screens, windows and dialogs by class; the last UI texts looked up, by id; the game's calls into its Flash screens (NPC talk, dialogs opening, janken, list data); each duel slot's card, face and position | Which screen or dialog is open, which menu, prompt or line just appeared, what the client holds on the field | Words written into a movie itself (the "Start Duel?" box's wording); which talk line is showing; rendering and animation |
| `vclient.sh shot`, `pixel` | The rendered frame, or one pixel's colour | Final visual checks, Flash-only prompts, animations | Needs reading an image; a pixel is only a colour |
| Duel check (`--duel-check`), native checkpoints, `duel-report.py` | The server's model of each client, the engine, and the client's own card manager, compared after every step; the summon commands' order (`duelcheck/summon.rs`) | State drift between engine, server and client; summon commands in an order the client's animations crash on | Rendering, menus, animations themselves |
| Duel replay (`duel-replay.py`) | The engine run again on the recorded inputs: any duel's recording (`--recording`, every duel writes one; a player's `bug` pins it) or a `--duel-check` session's log | Reproducing an engine-side problem exactly, a player's reported duel included | Mouse input and the client |
| Recording check (`tests/recording_check.rs`, `YO3_RECORDING=FILE`) | A duel against the computer's recording played again under the duel check: the engine on the recorded deal and answers, the translator and the model of the player's client (the opponent's cards hidden) checked after every step | Whether what a player saw in a real duel kept with the engine, without the client or `--duel-check` on: a player's `bug` report, a duel someone asks about | Rendering and menus; duels between players and tag duels; recordings before v0.1.44 (no team in the header) |
| Live duel replay (`--duel-replay FILE`) | An NPC duel's recording dealt again on the real client: the seed, dealt decks, field, LP, turn order and the NPC's answers | Bringing a client-side problem back in the same duel state (a crash, a wrong screen) | The player's own clicks and their timing: made by hand; NPC duels only |
| Duel transcripts (`tests/duel_transcripts.rs`) | Every kind of duel (a character, two players, a match, watched, tag duels with people, computers or nobody in a seat; leaving, giving up, running out of time) played through the duel connection by random clients from a seed, twice each, with everything each game was sent. `YO3_TRANSCRIPTS=DIR` writes them: `diff -r` of two builds' says whether a change to how duels are run changed what the games get; `YO3_TRANSCRIPT=two-3` plays one | A refactor of the tables, the connection or the opening | The words NPCs say and the clocks' seconds (they follow real time), and the bot's look-ahead (its characters play by its rules alone here) |
| Self-play tests (`duel_check.rs`, card sweep, real-deck sweep, `npc_bot.rs`) | Thousands of duel steps through translator and engine, offline | Regressions after translator, engine or bot changes | The real client; situations random play rarely reaches (`tools/engine/coverage.py` lists the cards it never exercised) |
| Scenario tests (`duelcheck::scenario`: `card_scenarios.rs`, `junk_warrior.rs`) | One card's situation played by plan through the real core, both seats' client models checked every step | That an effect does what its text says, and the client sees it | The real client's screen |
| UI scenarios (`ui-scenario.py`) | What the UI probe reports after scripted clicks and typing on the headless client | Screens that don't involve the server (the deck editor's search) | Anything the probe doesn't report; needs a running, logged-in client |
| Protocol monkey (`protocol-monkey.sh`) | The server under replayed, mutated, random and garbage traffic and floods | Server crashes, hangs and leaks | The client's reaction |
| UI monkey (`ui-monkey.py`) | Random input on two clients; crashes, "no response" dialogs (OCR), server errors | Finding crashes nobody thought to click | Why it happened; reproducing it needs the saved packets and shots |
| The DLL's own log lines (`[YO3 MOD] ...` in the scratch server's `logs/sessions/game-*.log`) | What a hook of ours did, when: tag swaps, each cut-in as it starts (side, model, character, motion, NPC id) | Proving a hook ran and what it changed, faster than any screenshot | Only what we log; a hook that never installs logs nothing unless its install is logged |
| `tools/client/cutins.py` (ffmpeg recording + those lines) | Every duel cut-in at 6 frames a second, labelled by whose turn the DLL says it is | Animations too short for screenshots (a cut-in lasts about two seconds) | Needs ffmpeg and `YO3_SCRATCH`; a cut-in needs a bright background to be picked out |
| Reverse-engineering helpers (`tools/re/`, GhidraMCP) | The client binary: handlers, fields read, disassembly with log strings | Locating what a screen sends and reads | Runtime state |
| Session logs and diagnostic ZIPs (Desktop) | A player's server, game and engine output | Bug reports from players | Only what was logged at the time |

## Our windows' words

The game comes in seven languages, and the windows we add speak the one it plays in. Every sentence they show is a row of
`crates/yo3-proto/src/words.txt`: the English text, which is its key in the code, and the other six below it.

| Where | How a text is written |
| --- | --- |
| A Flash movie | `#include "shared/words.as"` and `tr("Fill {0} seats", n)`; `make-flash.py` puts the movie's rows into it. The DLL says the language first (`yo3_say_in`) |
| The connection DLL | `yo3_tr("…")`, and `yo3_fill` for `{0}` and `{1}`; run `tools/mod/words.py` after adding one (it makes `words.h`) |
| The launcher, the server | `said!("…", x)` gives a `Said`, which becomes text with `.in_lang(lang)` once it is known who reads it (`Hub::lang_of`); printed plainly it is English |

- A new text: write it in the code, add its row, then `tools/mod/words.py`, `make-flash.py`, `task build:mod` and the
  launcher's build. `tools/mod/test_words.py` names a text without a row, and a row nobody shows.
- To correct a translation, change its line in `words.txt` and do the same.
- A name that goes into a sentence can be several ("A, B and C"): word the row so that it is right for one and for many.
- German and French run a third longer than English. `fitLine` (`shared/dialog.as`) makes one line smaller to fit; look at
  the window anyway: `YO3_GAME_LANG=2 tools/client/vclient.sh start` plays in German whatever the game's options say (0
  Japanese, 1 English, 2 German, 3 French, 4 Italian, 5 Spanish, 6 Korean). Japanese needs the font MS Gothic and Korean
  Dotum, or the game plays in English; under Wine a font replacement in the client's own prefix does
  (`HKCU\Software\Wine\Fonts\Replacements`).

## Hooking a game system: lessons from the tag duels (#97)

The tag duels' cut-ins took a day of crashes that a map of the client would have avoided. Before changing how a game
system behaves (making extra objects, swapping who acts, wrapping its calls):

- **Map it first, by reading, not by trying.** Who owns the objects, how and when they are made (often a setup task
  with a state machine), what updates them each frame, what reads them and when, what frees them. A read-only research
  pass over `re/yo3_decompiled.c` and `yodis.py` (a separate agent works well) answered in minutes what a dozen live
  runs had not: each run costs minutes and hides the cause. Write the map into [client internals](client-internals.md).
- **Find the real owner.** A class whose fields point at the objects is not necessarily their parent: the duel's
  cut-in models belong to DuelManager, and DuelCutin only copies their pointers. In the component tree only containers
  take children (vtable `+0x38` = `0x403C00`), and a component updates only as a child; adding a child to a
  non-container calls whatever its `+0x38` holds (for DuelCutin, data) and crashes. A vtable found by RTTI can be a
  secondary one: check `+0x38` before calling it.
- **Remember no object of the game's without `tools/mod/kept.h`.** The game deletes its scenes, movies and windows when it
  likes, and its allocator hands the same address to the next one, so neither "is it still there" nor "is it the same one"
  can be read off a pointer. Every file-scope pointer goes in `kept_places`, and is emptied as its object's destructor runs;
  the class goes in `kept_classes` when it is a new one. `test_kept.py` fails for one that is in neither.
- **An object of ours in the game's scene leaves with that scene.** The game deletes only what it made itself: give the
  scene's class a `before` in `kept_classes`.
- **A call into the game is checked by nobody but us.** Name the receiver's class in `test_hook_stack.py`'s `RECEIVERS`: the
  test then compares the bytes the call pushes with the bytes the function pops.
- **Make objects where the game makes its own,** at the same step of its setup and the same way, rather than later.
- **Change state only for the call that reads it.** Wrap the function that reads the state, put the change in, call
  the original, put everything back. Other code that reads the same data never sees it (the player block's NPC id is
  read for faces and the country too).
- **Detours: absolute operands are relocated.** A prologue such as `push 0x74A6F1` reads differently when the image
  is based elsewhere; build the expected bytes with `game_address`. `yo3_detour` fails silently on a mismatch, so log
  whether each hook installed.
- **Get a baseline before bisecting, and count it.** Run the same check, the same steps, with main's DLL, several
  times, and measure the symptom rather than eyeballing a screenshot. Under #97 the duel cockpit's top-left came up as
  a black block at some duel starts and was put down to main; the three runs with main's DLL had in fact been clean,
  and 25 starts with the finished DLL (plain and tag duels) showed none: the block came from the debugging builds of
  the day. A vectored exception handler logs first-chance exceptions the game handles itself too, so a logged fault is
  not necessarily the crash.
- **Make the duel reach the moment.** `--duel-lp 30000` on the scratch server keeps a duel going; going second
  (`npc-duel.py --second`) puts both tag partners on turns 2 and 3; a script that ends turns must also answer chain
  questions, or the duel waits forever.
- **Log what the hook does,** and check through the DLL's lines and `tools/client/cutins.py` rather than screenshots.

## Add a card the game never had

Since #75 the server can add cards after the game's own (the first: Shooting Quasar Dragon): `task cards:find -- NAME`
checks a card fits (its kind, its stats, its script's mechanics), `task cards:add -- NAME --group GROUP --note TEXT` writes both
tables and runs the generators, then a scenario test per effect, `task check:added` and a live check. The whole
procedure, batches, testing, pictures and how the cards reach the game: [Adding cards](added-cards.md).

## Duel diagnostics

Game output, native mod diagnostics, decoded packet traces and engine stderr are captured automatically in session
logs. The viewer hides verbose payloads until searched; exports include them by default. Privacy filtering at export
keeps the game's trace and the DLL's lines with personal packet values blanked ([how](client-internals.md#diagnostics-in-the-session-log-108)),
omits packet/engine payload traces and player activity, and masks common personal paths/addresses without changing
local evidence.

**Engine messages the client doesn't see.** `ENGINE_MESSAGES` in `crates/yo3-server/src/translate/mod.rs` lists every
message type the rules engine sends, as shown, asked (a prompt), ignored with a reason, or undecided (none are today, #52). The test
`every_engine_message_type_is_accounted_for` fails when the engine decodes a type the list doesn't have, and a duel logs
`engine message N (NAME) is not shown to the player` the first time it drops an undecided or unknown one. The duel check
can't catch these: a message that shows something without changing the cards (a coin toss, a die) leaves both views
equal. When a feature handles a new type, change its entry from `Undecided` to `Shown`.

**Commands the client understands.** `CLIENT_COMMANDS` in `crates/yo3-server/src/client_commands.rs` lists every duel
command the client's components handle or Konami's server sent: its handlers, how often Konami sent it in the 228
duel logs, and whether we send it, don't (with the evidence), it has no handler, or it is undecided. The card info
panel's level and stats (1018-1020) went unsent because nothing put "Konami sent it 1,322 times" next to "we never
do". `tests/client_commands.rs` decodes the dispatch tables from `yo3.exe` and fails when a handler differs from the
table, and recounts Konami's logs and fails when a count or an id differs (each skipped without the game or the logs).
The duel check takes its known commands from the table (`duelcheck::coverage::native`): sending a command the table
doesn't mark sent fails the duel. To send one, mark it `Sent` with its coverage; to settle an undecided one, read its
handler and Konami's uses, then mark it.

**Names, not numbers.** Every duel id the server uses is defined once, with its client evidence: the engine's in
`crates/yo3-ocg` (message and response types, actions, hints, positions, locations, reasons; shared with the engine
program, whose bot and answer encoder use it too) and the
client's in `wire.rs` (`cmd` commands, `request` duelRequestNames, `zone`, the card `menu`'s bits, other `flag`s, input
`mode`s, `dialog` kinds, message `entry` kinds, `list` kinds, prompt `text`s, `result`s). Tests tie `wire::cmd` to
`CLIENT_COMMANDS` and `ocg::msg` to `ENGINE_MESSAGES`, so a new id needs its table entry. The commands both the server
and the duel check's client model pack (the battle's, moves, card table entries, dialogs) go through `wire::Cmd`, one
encoder and one decoder (`tests/wire.rs` round-trips them); the engine's answers are built as `ocg::Response` (the
engine's `every_answer_the_server_builds_is_the_bytes_the_core_reads` runs each through its encoder); the client's duel
requests are read once as `duel::ClientRequest`; and what the client is answering besides a prompt's own window is one
`Asking` state in the translator. Add a new id or packing there, not as a local constant.

**Typed engine messages.** The server reads the engine's messages as structs, never `m["field"]`:
`yo3_ocg::message` has one per prompt (`Ask`) and per event it reads (`Event`), field for field as `yo3-engine` sends
them. The server reads leniently (a field a message lacks takes its default, as it always did); the duel check reads
strictly and fails a duel whose messages don't fit, so the 240 self-played duels check every struct against what the
engine really sends. A new field the server needs goes in its struct first; a hand-written test message must carry the
fields the engine sends. Only the engine's state report (the duel check's own `state` query) is still JSON.

**Questions the client answers by itself.** Below level 2, the client's Effect dialog answers No on its own under the
default Activation Message (Semi Auto Cancel), so the player never sees that chance. `CHAIN_WINDOWS` in `translate/mod.rs`
classifies every window the core marks with `MSG_HINT` `HINT_EVENT`. A **Phase** window (Draw, Standby, Battle start
and end, End) puts its optional triggers inside the chain question, so it must show. A **Step** window asks its triggers
one by one first, so its chain question may follow the player's option. Two checks keep this honest:
- `the_cores_chain_windows_are_all_classified` reads the vendored `processor.cpp` and fails when the core sends a
  window the table lacks, or when the Phase rows stop matching its PhaseEvent.
- The duel check plays every chance as the default option would: a chance that matters (`spe_count` above 0) left to
  the client's own No in a Phase window, or a window the table doesn't know, fails the duel. So does the server
  answering an optional effect's yes/no (`MSG_SELECT_EFFECTYN`) for the player. `Played::hidden_by_default` counts the
  chances the default hides, by window.

#53 (Stardust Dragon's End Phase return declined for the player) is the case this catches: with that fix undone, 14
of the 240 duels fail.

For state validation and exact engine replay, run the server with `--duel-check` (the Desktop launcher has no server
flags: use a server from the command line or the Scripts edition). Each player's play command
already captures client output. This extra engine work is optional and separate from automatic logging.

The server compares its model of both clients with the rules engine after each step. The required DLL independently
reports native slots, card visibility, hands/piles, LP, stats, counters, turns and phases. Exact engine inputs, shuffled
deck order and dependency fingerprints are recorded for replay. This catches model/native drift; it does not prove
that every rendered animation or legal menu interaction is correct.

The diagnostic dependency scan reads thousands of files and may be slow on cold Windows storage, especially during
extraction or security scanning. It has a separate two-minute deadline; normal duel-engine calls remain limited to
30 seconds. A recording failure still fails the report, and is not evidence that the engine and client model disagreed.
Heavy I/O can still exhaust that budget: failed recordings must remain failed. Keep live validation separate from
archive extraction and collect the complete session; do not discard an error to make a report pass.

The engine integration tests accept `YO3_ENGINE_DIR` to check an extracted bundle, including a copied Windows test
binary on a native VM. Without an override they use the source checkout's engine. Set the path explicitly and verify
that output does not say dependencies were skipped before treating a native test as evidence.

Collect the server and both players' matching session logs, including **every rotated part**. GUI users can export
[diagnostic ZIPs](launcher.md#logs-and-support). Full reports can reveal deck contents, player names and chat;
review them before sharing. Privacy-filtered exports omit replay inputs and cannot prove an exact replay. Disable
`--duel-check` when finished; ordinary log capture continues.

```bash
python3 tools/monkey/duel-report.py --server SERVER.log --client GAME_A.log GAME_B.log
python3 tools/monkey/duel-replay.py --server SERVER.log
python3 tools/monkey/duel-replay.py --server SERVER.log --duel 1
python3 tools/monkey/duel-replay.py --recording DATA/recordings/pinned/ID.jsonl.gz   # any duel the server recorded
# the same duel under the duel check: the client's view against the engine's, step by step (duels against the computer)
YO3_RECORDING=DATA/recordings/pinned/ID.jsonl.gz cargo nextest run --release -p yo3-server --test recording_check --no-capture
```

The report fails on missing/failed checkpoints and reports coverage gaps. Replay requires the same engine program, card
scripts, database and card-ID mapping; it compares exact recorded answers and state queries (card and player hints in
any order: see [the rules engine](#the-rules-engine)). The duel bot's `think` calls are skipped: the bot stops trying
options after a time budget, so its answer depends on the machine, and the answer it gave is replayed by `respond`.

To bring a client-side problem back in a recorded NPC duel, replay it live: start a scratch server with
`--duel-replay FILE` (`task dev:server -- --accounts 1 -- --duel-check --duel-time 0,0 --duel-replay $PWD/FILE`, an
absolute path) and start a duel against any NPC. The server deals it from the recording and, while the replay lasts,
gives the NPC's recorded answers instead of thinking. Each prompt the player gets logs `duel replay: the recording
answered …`: make that move on the client. The first answer that differs ends the replay with a warning (`answer N
differs from the recording's`) and the bot plays on. The header's `teams` (since this aid) says which side was the
player; for older recordings the server tells by which side's cards are not the NPC's deck. A replayed duel takes no
tag partners: the player's Tag Duel Hall choice and `--duel-tag` are ignored while it runs. Tested by
`tests/duel_replay.rs` and `table/npc.rs` `a_replayed_duel_takes_no_tag_partners`.
Replay exercises the engine, not mouse input or pixels. Use focused live checks for remaining UI behavior.

After translator or engine changes, run the full duel check: its 240 self-played duels compare modeled client and
engine state after every step. A failure reports the seed, step and preceding engine messages. A self-played duel also
fails when the engine reports a script error, or takes more than 5 s to answer (`YO3_SLOW_ANSWER_SECS`; the live server
stops the engine at 30 s): a search that grows with the board (the anime T.G. Cyber Magician) shows up there before it
can freeze a player's duel. `task check:selfplay` plays 300 duels each with the added cards and with the anime versions
on (40 and 60 by default); `task check:fuzz` plays chosen added cards one by one from the opening hand and reports
their effects that never activated or never did what their scripts declare ([adding cards](added-cards.md#test-it)); `tests/material_search.rs` puts every card whose script widens a summon's materials on a
crowded board, and `tools/engine/script-risks.py` lists the script lines that match a pattern which broke duels. It also checks the
summon commands against rules learnt from client crashes (`duelcheck/summon.rs`: each material's effect right before
its own move, a Synchro's Tuner first, an animation's material list); `tests/summon_order.rs` replays Konami's own duel
logs through the same rules, which must find nothing there (`YO3_ORIGINAL_LOGS`, skipped without the logs). When a
client crash comes from the order or state of duel commands, add its cause there as a rule, check it against the logs,
and keep a seed that reaches it in `the_seeds_reach_the_cases_that_drifted`. The client's dialogs are checked too: a
position dialog must name a card the client's card table has, or it shows nothing to click and the duel stops (a
token's position is asked before it appears; every seventh self-play deck carries cards that make such tokens).

The token check (`tests/tokens.rs`, with the game installed and the engine fetched) finds every token a client card's
script makes and requires a client token card for it (by Konami id, by name, or by `TOKEN_ALIASES` in `lib.rs` when the
names differ) and a position dialog that shows it. A new script or a data update that makes an unknown token fails it.

The card check (`crates/yo3-server/tests/card_data.rs`, with the game installed and the engine fetched) loads each of
the client's 4,771 cards in the engine: every one must be found, load its script without an error and have the
client's level, ATK and DEF. Only the 12 game exclusives EDOPro lacks (`engine::NOT_IN_THE_ENGINE`) may be missing; no
pack or preset deck holds them and the deck check refuses them.

**Engine data is pinned.** `engine/fetch.sh` installs ProjectIgnis' card scripts and card database at the commits it
names (`SCRIPTS_COMMIT`, `DATABASE_COMMIT`) and copies `engine/card-ids.json`, YGOPRODeck's Konami ids for each
passcode and its artworks, kept in git. The tests and the release use exactly that data, and
`tests/engine_cards.rs` checks that the installed copy matches the pins. Its other test, which needs no game files,
loads every Konami id of the client's era in the engine; CI runs it on the release bundle's own engine too. To move to
newer data, deliberately:

```bash
engine/fetch.sh --update            # newest scripts, database and ids; rewrites the pins and card-ids.json
cargo nextest run --workspace       # includes the card check and the 24-card sweep
YO3_CARD_SWEEP=all cargo nextest run --release -p yo3-server --test card_sweep --no-capture
```

Commit `engine/fetch.sh` and `engine/card-ids.json` only when all of these pass.
Then `tools/engine/anime-map.py --candidates` lists any new ProjectIgnis anime card that may be a game card's anime version
while its row in `engine/anime/cards.tsv` has no `anime_id` (exit 1): review it into the table, or name it in the row's note.

For a card a player reports, `tools/engine/anime-map.py --card NAME` prints its row, what the map decided and why, the
script that plays it and its text (and its length against the connection DLL's limit). `--compare EDOPRO_APP` lists the
anime cards whose name, text or script differ between the pins and an EDOPro install (its `app` folder).

**Card script overrides.** `engine/overrides/` holds our own card scripts, AGPL like ProjectIgnis' scripts they start
from: the engine loads `engine/overrides/c<passcode>.lua` instead of ProjectIgnis' script of that name. One is for a
card that should play by the client's 2010–2012 text rather than today's (Goyo Guardian takes any Tuner, Sangan has
no once-per-turn limit), or for an upstream bug (Double Spell). The folder's
[README](https://github.com/usersina/yo3-revival/blob/main/engine/overrides/README.md) lists each one and why. To add
one:

1. Read the client's text: `yo3_data::Card::desc` (CARD_Desc_E), against the database's (`texts.desc` in
   `engine/vendor/BabelCDB/cards.cdb`).
2. Write a failing engine test in `crates/yo3-engine/src/session/errata.rs`: `Play` sets cards out, answers every
   prompt but the idle and battle ones (using only the optional effects of `use_cards`, choosing other cards before
   those in `keep`), and lets the test summon, activate, end turns and read hands, zones and LP. Check it fails with
   the override moved aside.
   ProjectIgnis' `pre-errata/` scripts and the `(Pre-Errata)` entries of `vendor/BabelCDB/cards-unofficial.cdb`
   show many old rulings, under other passcodes: compare them with the client's text, and copy only what it says.
3. Copy ProjectIgnis' script from `engine/vendor/CardScripts/official/`, change it with a `yo3-revival override:`
   comment saying what and why, and add a row to the README.
4. Rebuild the engine and sweep the card: `YO3_CARD_SWEEP=<cid> YO3_CARD_SWEEP_SEEDS=10 cargo nextest run --release -p
   yo3-server --test card_sweep --no-capture` (the report counts the duels it was used in).

Both release editions ship the folder as `engine/overrides/` (`tools/engine/engine-files.sh`, checked by
`tools/release/test_package_editions.py`). The engine's `identity` fingerprints the overrides with the scripts, so a recorded
duel replays only with the same overrides. The old sidecar (`engine/duelcore.ts`) reads them too, so the parity check
compares like with like. After `engine/fetch.sh --update`, compare each overridden card's new upstream script with the one it was copied
from: carry an upstream change over, or delete an override upstream has fixed.

**Anime card versions (#60).** An Episodes group or the host's `anime-effects` setting starts the engine with `YO3_ANIME=1`, and
`YO3_ANIME_EFFECTS=0` beside it while `anime-effects` is off (the anime-only cards play, no anime version of the game's cards)
(`Engine::start_with` in `crates/yo3-server/src/engine.rs`, `Cards::open_with` in `crates/yo3-engine/src/cards.rs`): the cards `engine/anime-cards.json` maps play as their
ProjectIgnis unofficial versions (data from `cards-unofficial.cdb`, scripts from `CardScripts/unofficial/`, which also
holds `proc_unofficial.lua`), keyed by the client's Konami id as ever. Nothing is derived from upstream aliases. The map is
made by `tools/engine/anime-map.py` from `engine/anime/cards.tsv` (one row per card of the game: Konami id, name, the
EDOPro passcode the engine plays, an optional `anime_id` (the EDOPro passcode of its anime version; empty: none), a status
and a note; `card_profile.rs` checks it has every card of the game) and the fetched data; it also writes
[docs/anime-cards.md](anime-cards.md). A card is `mapped` only if the client can show what the engine plays: every difference
in card class, Main or Extra Deck, type, Spell/Trap kind, level, ATK, DEF, attribute and race from the game's card is in a
category the **card profile** covers (`PROFILE_COVERS` and the proof set in `anime-map.py`; `--releases` prints what each
category would release), an alias that is 0 or the game card's own (or `ALIAS_KEPT`), a script that exists and calls only
functions the pinned core has, tokens the client has a card of (`engine/anime/client-tokens.tsv`, kept equal to the game's;
a copy token is the copied card), an effect from the Deck only as a Special Summon procedure (`DECK_ROUTES`), and every
other anime card it names mapped too. Anything else is `held` with its reasons and plays as the game has it.

A card whose upstream entry is only a placeholder (Dark Strike Fighter, Fortune Lady Fire) has a corrected **record** in
`engine/anime/records.json` (passcode, alias, type, Level, ATK, DEF, race, attribute, setcode, name, script strings, the text the
game shows, and whether it is a reconstruction) and its own script in `engine/overrides/c<passcode>.lua` (a record with `upstream_script` keeps ProjectIgnis' script and only corrects the row: Clear Vice Dragon and Blackwing - Aurora keep the game's "?" ATK); the generator copies the
records into `anime-cards.json` (`"records"`), the engine's `Cards::open_with` reads them over the unofficial database's row, and
`profile::read_anime` builds the card profile from them. The real-core tests are `crates/yo3-server/tests/anime_reconstructions.rs`.

**The card profile (#60).** `crates/yo3-server/src/profile.rs` builds, from the client's card table (`yo3-data`) and the anime
card's data in `cards-unofficial.cdb`, each mapped card's rewritten `CARD_Prop` row words (`kind` bits 3-7, Spell/Trap kind
16-18, attribute 8-11, level 12-15, race 19-23; ATK and DEF 9 bits each in tens, all ones `?`), its text and its Main/Extra
class; `CardView` (the maps duels read), `Profiles` (what each launch fetched) and `World::place_deck` (decks) use it.
`yo3-server card-profile FILE` writes the client file (`yo3-card-profile 1`, format in the module's header) and
`GET /web/card-profile` through the launcher serves it; the connection DLL rewrites the client's table with it
(`tools/mod/`, [client internals](client-internals.md)). `tests/card_profile.rs` checks the mapping against all of the client's
cards; `tests/card_profile_route.rs` the route; `card_data.rs` the engine against the profile. The anime artwork folder is the
launcher's (`crates/yo3-launcher/src/art.rs`). The duel check judges each profile card's first face-up sighting against
`profile::Expect` (`ClientModel::expect_profile`; `tests/duel_check.rs` `a_profile_that_differs_from_the_engine_fails_the_duel_check`
makes the profile wrong and wants the failure). Local deck files are placed by `crates/yo3-launcher/src/decks.rs` with the same rule
as the server (`yo3_proto::placement::place`), and the helper compares what discovery announces (`ServerInfo::card_profile`) with the
profile its game loaded, every 20 seconds, for the Desktop's restart offer. To change a
disposition, edit the research table or the generator's rules, run the tool and review the diff; to approve a held card
anyway, give it an override script in `engine/overrides/` and the test for it first. Checks: `tools/engine/test_anime_map.py`
(with `--check` for the committed files), the engine's `every_mapped_script_loads_without_a_lua_error`,
`tests/anime_cards.rs`, `duels_with_the_anime_versions_on` in `tests/duel_check.rs`, and `card_data.rs`. A release ships the
unofficial scripts, `cards-unofficial.cdb` and `anime-cards.json` (`tools/engine/engine-files.sh`). A bundle without them
plays the game's cards with a warning.

The card sweep (`tests/card_sweep.rs`) plays each card in a self-played duel through the duel check: three copies in
both decks, two in the opening hand (twice in each Extra Deck for Fusion and Synchro Monsters). Every duel check also
runs the round trip: each answer the engine offers must be reachable through the client's windows, and choices the
server makes for the player are counted. By default it sweeps 24 cards; before a release or after engine changes run
all of them (10 to 15 minutes on 12 cores):

```bash
YO3_CARD_SWEEP=all cargo nextest run --release -p yo3-server --test card_sweep --no-capture
YO3_CARD_SWEEP=7986,7687 cargo nextest run --release -p yo3-server --test card_sweep --no-capture   # some cards
```

Its report, one line per card (activations, links resolved, resolved with a visible result, summons, choices made for
the player), is `target/tmp/card-sweep.tsv`; `tools/engine/coverage.py --sweep target/tmp/card-sweep.tsv` groups its
cards by what happened to their effects.

### Effect coverage and scenario tests (#67)

Random self-play rarely reaches a card's situation: Junk Warrior with a Level 2 monster left on the field, Goyo
Guardian destroying a monster by battle. The duel check therefore records, per card, its chain links activated,
resolved, resolved with a visible result (a card moved, LP, ATK, DEF or Level changed: a rough attribution) and
negated, and `tools/engine/coverage.py` reports them after a run:

```bash
task check:cards                     # 240 duels, then the report; YO3_CHECK_DUELS=n plays n per test instead of 30
python3 tools/engine/coverage.py     # the report again from target/tmp/duel-coverage/
```

The cards players meet first are the preset decks' (the starter and structure decks, each character's and each NPC's):
`task check:decks` self-plays all 162 of them (2 duels each, `YO3_DECK_COVERAGE_SEEDS=n` for more; about 90 s with 4
seeds) with the client's view checked after every step, merges their counts with the duel check's, and lists their effect
cards by what happened to them, never-exercised ones first. A duel that stops where the player has no way to answer (a
Tribute the client can't pick, a Special Summon from the Deck) is listed under the report, not failed
(`YO3_DECK_COVERAGE_STRICT=1` fails on it); those are findings for the release plan (the open `epic` issue on GitHub).

A card it lists as never activated, or resolved with nothing visible, gets a scenario test: `duelcheck::scenario`
plays a planned duel through the real core with both seats' client models checked after every step. Decks are drawn
from their end (the last five cards are the opening hand; `deck_with(&[cards])` in `card_scenarios.rs` pads with
Warwolves); each team's plan runs on its own prompts, and an action not possible yet waits for the next own turn:

```rust
let mut s = Scenario::start(&dir, 7, 8000, [(&deck, &[GOYO_GUARDIAN]), (&[WARWOLF; 40], &[])]).unwrap();
s.run_both([&[Summon(ZUBABA_KNIGHT), Summon(JUNK_SYNCHRON), SpSummon(GOYO_GUARDIAN), Attack(GOYO_GUARDIAN)],
            &[Summon(WARWOLF)]]).unwrap();
assert_eq!(s.position_of(0, WARWOLF), Some(FACE_UP_DEFENSE));
assert!(s.problems.is_empty(), "{:#?}", s.problems);
```

The actions are `Summon`, `SetMonster`, `SpSummon`, `SetSpell`, `Activate`, `Attack`, `Chain` (respond at the first
chance), `ChainOnAttack` (only in answer to an attack declaration: Zero Gardna, Kuriboh, Mirror Force) and `EndTurn`;
every other prompt gets the CPU's answer, and optional triggers are answered Yes (a plan needs no `Chain` for them: a
mandatory trigger never asks). `s.prefer(&[(team, cid)])` makes card choices (a target, a discard, a Tribute) take those
cards first: Brionac must return the opponent's monster, not itself. A plan that never completes fails with the cards
of each hand, field, Graveyard and banished pile and the engine message types of the last steps (`s.context()`), and a
Lua `error(...)` in a copy of a card script placed in a scratch engine folder's `overrides/` (`YO3_ENGINE_DIR`) is a way
to see inside the core, since the core's errors fail the duel. Watch for the hand limit: a plan that waits many turns
discards cards (the planned ones too) at the End Phase. `tests/card_scenarios.rs` holds one test per card, citing the
card's text (the pinned data's, `tools/engine/cardtext.py`, which can differ from the client's 2010-2012 wording).

To see a card on the game's own screen, give a scratch server the scenario's deck as CARD_Prop rows and play an NPC
duel on the headless client; the duel check compares the engine with the client after every step and the connection
DLL adds the native checkpoints (any drift is an `ERROR duel check` line in the server log). A card the client lacks
(Zubaba Knight) can't be played that way. Junk Warrior, checked this way on 2026-11-19 against Joey Wheeler: 3300/1500
on screen, its 2300 + 800 from a Quillbolt Hedgehog left on the field + 200 from Joey's Sogen, no duel check error.
Fortress Warrior, the same day (`--duel-deck 3557,3557,3339`, Fortress Warrior 3557): summoned (600 ATK shown), it
attacked Joey's Gene-Warped Warwolf (2000 ATK) and both Life Points stayed 8000, the card stayed on the field (no battle
damage, destruction cancelled once); on Joey's next turn two attacks left Yugi at 8000 and the card in the Graveyard
(the second destruction is not cancelled), and the client's card detail read "Cannot be destroyed" in between. No
`ERROR duel check` line. The recipe on the headless client (`YO3_INSTANCE=d`, scratch server): Kaiba Corporation
(765,275), the talk (a click at 300,200 about six times), Joey Wheeler twice (340,230 then 380,230), the talk again,
Yes (270,277), OK (393,533), janken (350,450 twice), First to go (510,293); in the duel a left click on a hand card
summons it, BP (645,240), the attacker twice then its "Attack" entry (617,355) and the target; EP (795,240).

```bash
task dev:server -- --accounts 1 -- --duel-deck 3367,3367,3339 --duel-extra 3357 --duel-check --duel-time 0,0
#   rows: Quillbolt Hedgehog 3367, Junk Synchron 3339, Junk Warrior 3357 (data/bin CARD_Prop.bin: row = index, id & 0x3FFF)
```

The real-deck sweep (`tests/original_decks.rs`) self-plays, the same way, the decks players used on Konami's own
server, rebuilt from 2010–2012 duel logs: each side's cards as its log showed them, filled to 40. The logs are private
and stay out of git (`YO3_ORIGINAL_LOGS`, default `re/Yu-Gi-Oh! ONLINE 3 GOLDMINE/players`); without them it skips.
By default it plays 8 deck pairs; before a release, all of them with several seeds:

```bash
YO3_ORIGINAL_DECKS=all YO3_ORIGINAL_DECKS_SEEDS=10 cargo nextest run --release -p yo3-server --test original_decks --no-capture
```

The NPCs' duel bot (`crates/yo3-engine/src/bot`, the engine's `think` request) is measured against the old placeholder
CPU on the client's own NPC decks (`tests/npc_bot.rs`, 6 duels in the normal run). After changing it, play more, with
the same deck on both sides too (skill alone), against the bot's first version (`YO3_BOT_RIVAL=action`) or itself
(`bot`), with a style of its own (`YO3_BOT_STYLE='{"sees":true}'`) or the heroes' Heart of the Cards (`YO3_BOT_SKILL=1`;
`YO3_CHECK_SKILLS=1` gives it to the duel check's opponent and Destiny Draw to its own side), and read a duel's look-ahead decisions with
`YO3_BOT_TRACE`:

```bash
YO3_BOT_DUELS=40 cargo nextest run --release -p yo3-server --test npc_bot --no-capture
YO3_BOT_DUELS=40 YO3_BOT_MIRROR=1 cargo nextest run --release -p yo3-server --test npc_bot --no-capture
YO3_BOT_ONLY=21 YO3_BOT_MIRROR=1 YO3_BOT_DUELS=40 YO3_BOT_TRACE=/tmp/bot.trace cargo nextest run --release -p yo3-server --test npc_bot
```

Each duel's winner and the bot's thinking time go to `target/tmp/npc-bot.tsv`; a duel that doesn't end prints its last
prompts. The trace gives each decision's time. A decision has a budget (`bot::BUDGET`, 700 ms, and 300 ms more for a
try already under way): late in a duel with a full field each engine step costs up to 80 ms (every idle prompt checks
the Extra Deck's summons), so copies rebuilt from the start are slow, and the bot keeps one ready copy per thread.

The NPC minds' language-model brain (#121) is measured against the bot with real models: the model plays Kaiba's NPC
deck, the bot the same deck on the other seat (`tests/npc_minds_bench.rs`, skipped without `YO3_BENCH_MODEL`). Each duel
is paid calls to the provider (40–90 calls of 1,000–1,600 tokens). `tools/engine/minds-bench.py` runs it for several
models side by side, keys from `providers.env` (gitignored, `DEEPSEEK_API_KEY=`, `ANTHROPIC_API_KEY=`), and prints the
table ([the 2026-12-06 run](history.md#2026-12-06--npc-minds-benchmark-13-online-models)):

```bash
task bench:minds -- run --out /tmp/bench.jsonl --duels 4 --play guided deepseek:deepseek-flash anthropic:claude-haiku-5-5
task bench:minds -- run --out /tmp/bench.jsonl --duels 4 --play free deepseek:deepseek-flash anthropic:claude-haiku-5-5
task bench:minds -- table /tmp/bench.jsonl
```

#### The duel bot

How it is built (`crates/yo3-engine/src/bot`):

- **The NPC's mind** (`crates/yo3-server/src/mind.rs`, #117): the server's side of an NPC. Its `Brain` answers the
  engine's prompts for the NPC's seat (`EngineBrain`: the engine's `think` with the character's style, so every brain
  below is one engine brain to the server) and its `Voice` gives the words at the moments `banter.rs` finds
  (`LinesVoice`: `npc_lines.txt`). A character names them (`brain`, `voice` in `npc_characters.json`).
- **Brains** (`brain.rs`): one interface, `Brain::decide`, for every way an NPC decides. `search` (the default) tries
  each option that matters in a copy of the duel; `rules` answers by the rules of thumb alone (`policy.rs`);
  `placeholder` is the first legal choice (`yo3_ocg::placeholder`, the same code the server's duel check plays with).
  A style names its brain (`"brain": "rules"`); brains stack: the search plays its copies on by the rules.
- **Knowledge** (`knowledge.rs`): what the bot knows of its own deck, made once a duel: its bosses (Fusion and Synchro
  Monsters, main deck monsters of 2400 ATK or more, Ritual and Special Summon-only monsters) and the pieces that bring
  them out (cards a boss's script names or that name it, by code, `CARD_*` or archetype). The score
  (`Board::value`) counts a boss on the field (`boss`) and each piece held, on the field or in the Graveyard (`piece`);
  in a copy the bot Special Summons a boss when it can and activates pieces first.
- **Explaining a decision** (#119): `{"op":"think","explain":true}` also returns `explain`: `{"now": the position's
  value, "options": [{"response": the engine answer that plays the option, "value": its value or null}]}`, the data
  `YO3_BOT_TRACE` writes. At an idle prompt the last option is doing nothing more (battle, or end the turn), valued as
  the position as it stays; a value is the best line through that action when the two-step lines were tried, null where
  the deadline cut the try off, and for an option past the sixteenth (the bot tries at most 16). A prompt the rules answer has no options. `answer` and everything else in the reply are
  as without the flag (`Engine::think_explained` in the server, `engine::Explained::value_of(response)` finds an
  option's value). The reply is no part of a duel's recording, as `think` never is.
- **Decisions and views** (`crates/yo3-server/src/decision.rs`, #119): `Decision::of(prompt, view)` is a Main Phase
  action, a battle command, a chain, a yes or no, an effect's option or one target (a one-card selection among several),
  each option with the exact `Response` and a name in the client's card names ("Normal Summon Dark Magician", "Set
  Mirror Force", "Attack Blue-Eyes White Dragon (3000 ATK) with Dark Magician", "Don't chain", "Go to the Battle Phase");
  every other prompt is the bot's alone and gives None. `View::of(state, seat, sees, track, names)` is what the seat
  sees as compact JSON (LP, its hand, the opponent's hand size, both fields, Graveyards, banished cards, the chain, phase,
  turn): the opponent's face-down cards and hand stay hidden unless the style `sees` (Pegasus, unless the player wears the
  Millennium Eye: `npc::against` has already turned it off). `Track` follows the messages the state query lacks, fed by
  `Brain::observe`. `Decision::explained(&explained, &answer)` puts the look-ahead's values next to the options and marks
  the bot's own pick. `RandomBrain` plays a random option of every decision: `tests/duel_check.rs`'s `random_decisions_0`
  to `_3` run it through the duel check (`YO3_CHECK_DECISIONS=n` duels per part, 75 by default), proving each named
  option is an answer the engine accepts and the client's view follows.
- **Characters** (`crates/yo3-server/src/npc_characters.json`): one record per NPC with its numbers, skills, brain and
  game plan (`"plan": {"bosses": [names], "pieces": [names]}`, for what scripts don't say: an Earthbound Immortal's
  Field Spell), and a note on how a change was measured.
- **Copies that rewind** (`core.rs` `Duel::save`/`rewind`, `src/arena.cpp`): the core can't copy a duel, but it keeps nothing
  outside its duel object and takes memory only through `operator new` and Lua's `realloc`. A copy's calls get theirs from one
  block of addresses, so saving it is copying the block's used part and rewinding is copying that back. `operator new` is
  replaced for the whole program (malloc, except inside such a call); build.rs puts `lua-memory.h` before Lua's files. A core
  update that adds a mutable `static`, or a `malloc`, breaks this: `a_rewound_duel_plays_on_as_the_one_that_was_never_played_ahead`
  is its test. The real duel is never in a block.
- **Hands in a tag duel** (`TagHands`, `bot/mod.rs`): a line is judged at the bot's next turn, when MSG_TAG_SWAP has put the
  partner's hand in place of its own. The hand put away is counted beside it, for both teams; without that, every card the
  bot spent was free.
- **Holding a card** (`Line::hold`, `bot/mod.rs`): at a chain window each card it could activate is also tried held, activated
  in the copy when the opponent attacks or in its End Phase, and "don't chain" counts as the best of those. Without it, not
  now meant never, and a Set card went off in the first window it gained anything. A card it could Set is tried sprung the
  same way. A Token counts 250 LP (`weights.token`), a card 700.
- **Keeping a card** (`Line::quiet`): the rules a copy plays by (`policy.rs`) activate what they can in the bot's Main
  Phases, except Quick-Play Spells and Traps, which wait. So each option is tried a second time with nothing more activated
  after it, and counts as the better of the two: otherwise Heavy Storm goes off in every line and keeping it is never judged.
  These lines run last, so a short thinking time drops them first.
- **Switches to measure by**, in a style: `"patient": false` (no held cards), `"springs": false` (no Set card sprung), `"quiet": false` (no line that activates nothing more), `"knowledge": false` (no deck knowledge), `"plain_copies": true` (the copies
  play the first card offered), `"bait": false` (the strongest attacker first even into unknown Set cards), and the
  `weights` (`boss`, `piece`, `token` among them). For example `YO3_ARENA_THEIRS_STYLE='{"knowledge":false}'` plays this build
  against itself without knowledge.

A change to the bot is measured in **the arena** (`tests/bot_arena.rs`): this build's bot against another engine
program's (the one to beat, usually `main`'s), on the NPC decks with their characters' styles, each deck pair played with
the sides swapped. Both programs run the same duel in lockstep and each side thinks in its own. Build the rival from
`main` in a worktree first; the engine program in `target/release` is not rebuilt by the server's tests, so build it too:

```bash
git worktree add --detach ../yo3-baseline main && (cd ../yo3-baseline && ln -s "$PWD/../yo3-revival/engine/vendor" engine/vendor && cargo build --release -p yo3-engine)
cargo build --release -p yo3-engine
YO3_RIVAL_ENGINE=$PWD/../yo3-baseline/target/release/yo3-engine YO3_ARENA_DUELS=40 cargo nextest run --release -p yo3-server --test bot_arena --run-ignored only --no-capture
```

A change lands when it wins clearly more duels than it loses there, and the bot's scenarios still pass
(`crates/yo3-engine/src/session.rs`: a lethal attack, a Tribute Summon past a stronger monster, Set Flip monsters,
copies that follow a spawned start). `kaiba_against_a_player_who_never_attacks` in `npc_bot.rs` (ignored) prints each turn
of Kaiba's decks against a player who summons and never attacks (`YO3_KAIBA_LEVEL` 0-2, `YO3_WALL_MONSTER`,
`YO3_WALL_SPAWN=1`).

Tried and dropped (2026-11-23, 40 arena duels each against the defaults; every duel is replayed with the same seeds,
so the duels whose winner changed show the effect): an opponent that plays its real hand by the bot's rules in the
copies (5 changed, 2 won and 3 lost), a fair guess that the opponent summons a 1900 ATK monster before its next battle
(none changed), the bot's own attacks tried in copies when nothing of the opponent's is face down (1 changed), and,
before them, three-action lines at an idle prompt (none changed). With the NPC decks, the decks and draws decide most
duels between bots this close; a skill change needs a reported situation as a scenario test, or hundreds of duels.

The arena's two decks differ, so nearly every deal goes to the better one (146 of 150 on 2026-12-25). To compare two styles
of this build, `YO3_BENCH_PLAY=bot` in `tests/npc_minds_bench.rs` plays the same deck on both seats, with `YO3_BENCH_STYLE`
and `YO3_BENCH_RIVAL_STYLE`: there `{"reach":"action"}` loses 12–41. Deeper lines won 31–23 there once and came out even on
fresh deals ([the record](history.md#2026-12-25--how-smart-are-the-npcs-the-bot-against-ai-mode)).

Protocol and UI monkeys are documented in the
[working guide](https://github.com/usersina/yo3-revival/blob/main/AGENTS.md#commands).

### One table for every duel

Every duel is played at a `Table` (`crates/yo3-server/src/table/`), whoever sits there: four seats, two teams, one rules
engine, a view of the duel per person. A kind of duel is a seat plan (`plan.rs`) and a few settings (`Rules` in `mod.rs`),
and nothing else tells them apart: a new kind gets a plan and rules, never a loop of its own (a test,
`no_other_code_runs_a_duel`, holds that). The files follow a duel: `janken.rs`, `opening.rs`, `Table::advance` in `mod.rs`,
`ending.rs`; `voices.rs` and `npc.rs` are what a character brings, `watch.rs` the spectators, `debug.rs` the `!dev`
commands. Two things to keep:

- *Everything a game is sent goes through its outbox in `Table::flush`, under the table's lock.* A message handed back to a
  connection to send after the lock is gone could reach the client after what the other player's connection sent since.
- *The hub is locked after the table, never before it.* Code that holds the hub collects the tables first, lets go, then
  locks them.

Before changing it, keep a run of the duel transcripts (above) and compare after.

### A slow NPC (#122)

A brain that may take seconds to decide (a language model's, #121) says so through `Brain::slow(&prompt)`. Before such a
decision the table (`Table::decide`) sends the steps decided so far through the duel connection's outbox, then goes on; the
rest leaves the same way once the player is asked, so the pieces put together are what one batch would have been.
`settle_positions` and the duel check run per piece, and `banter`'s times count from when the client will have played the
pieces sent before (`send_piece`). The duel bot is never slow, so nothing changes for it.

To see it with the bot, start the server with `YO3_NPC_SLOW_MS=3000`: every NPC decision waits that long and counts as
slow (`mind::SlowBrain`). A private scratch server with `--duel-lp 1000 --duel-check` and the headless client show the NPC's
turn arriving in pieces. Tests use `DuelSession::with_slow_decisions`.

### The rules engine

`yo3-engine` (`crates/yo3-engine`, AGPL-3.0-or-later like the core it links) is EDOPro's core and its Lua, compiled from
the sources `engine/fetch.sh` pins (`CORE_COMMIT`, `LUA_COMMIT`), behind the JSON-lines protocol the server speaks
(`crates/yo3-server/src/engine.rs`): one process per duel, Konami ids in and out. The server finds it beside itself,
or where `YO3_ENGINE` points. It answers exactly as the old Node sidecar (`engine/duelcore.ts`, EDOPro's core built for
WebAssembly by ocgcore-wasm 0.1.6, from the same commits) did, message for message, so the translator was unchanged by
the switch.

`tools/engine/parity.py` proves it: started in the engine's place, it sends every request to both engines and fails the
duel on any difference. It needs the old sidecar's packages (`engine/fetch.sh --sidecar`, which needs Node.js):

```bash
engine/fetch.sh --sidecar
cargo build --release -p yo3-engine
YO3_ENGINE=$PWD/tools/engine/parity.py cargo nextest run --release -p yo3-server --test duel_check
YO3_ENGINE=$PWD/tools/engine/parity.py YO3_CARD_SWEEP=all cargo nextest run --release -p yo3-server --test card_sweep
```

Differences go to `parity-failures.log` (`YO3_PARITY_LOG`) with the whole duel's requests. The one difference
allowed: the order within a run of card and player hints (MSG_CARD_HINT, MSG_PLAYER_HINT), which the core emits while
walking effects ordered by their addresses, so it follows the memory allocator (wasm's or the system's), not the game.
On one platform the order repeats run to run.

## Build release bundles

The Windows target also needs 64-bit MinGW (`x86_64-w64-mingw32-gcc`). Install `tar`, `xz`, `sha256sum` and system
`python3`, then run:

```bash
rustup target add x86_64-pc-windows-gnu
tools/release/release.sh
```

Set `YO3_VERSION` when building a specific unreleased version; otherwise the script uses Git's description.
The rules engine (`yo3-engine`, built for each platform), its card database, third-party notices and the card scripts
it can load are included: `tools/engine/engine-scripts.py` keeps the game's cards, the cards of its era, the added cards,
their anime versions and every script those reference (about 5,700 of ProjectIgnis' 19,300; `--stats`). To check a
change to that list, build the engine folder (`tools/engine/engine-files.sh DIR`) and run the server's tests on it with
`YO3_ENGINE_DIR=DIR/engine` (with the repository's own `engine/` files beside its `vendor/`): only the tests whose fixtures
are cards after the game's era may fail. Game files, account profiles and server keys are not included. From the release after v0.1.22
the bundles no longer carry the old Node sidecar's placeholder files, so Desktop 0.0.9 and older can't update to it by
themselves (download it again). The developer documents (`tools/release/bundle-docs.py`: protocol, client internals,
history, research, guesses, development, dashboard and deployment) stay on GitHub: the bundles' links to them point to the
release's tag there.

Five archives are produced under `dist/`:

| Edition | Linux                                             | Windows                                          | Stable inner folder    |
| ------- | ------------------------------------------------- | ------------------------------------------------ | ---------------------- |
| Desktop | `yo3-revival-desktop-VERSION-linux-x86_64.tar.gz` | `yo3-revival-desktop-VERSION-windows-x86_64.zip` | `yo3-revival-desktop/` |
| Scripts | `yo3-revival-scripts-VERSION-linux-x86_64.tar.gz` | `yo3-revival-scripts-VERSION-windows-x86_64.zip` | `yo3-revival-scripts/` |
| Server  | `yo3-revival-server-VERSION-linux-x86_64.tar.gz`  | (none)                                           | `yo3-revival-server/`  |

All contain the shared `docs/` (without the developer documents) and root `screenshots/` tree. Desktop opens with the short project README; Scripts
opens with its terminal guide; Server, for a Linux server or VPS (#37), opens with the [hosting guide](hosting.md) and
has only the server and the rules engine, plus `server.toml.example` and `systemd/` (the unit, the monitor and the
off-machine backup, from `tools/host/`; `tools/host/test_host_scripts.py` fires each alert against a fake webhook).
Packaging validates copied links and anchors before making each archive:

```bash
tools/docs/docs-check.py --root /absolute/path/to/extracted/yo3-revival-desktop
tools/docs/docs-check.py --root /absolute/path/to/extracted/yo3-revival-scripts
tools/docs/docs-check.py --root /absolute/path/to/extracted/yo3-revival-server
```

The Linux archives are checked for the oldest system their programs start on (`tools/release/check-glibc.py DIR`): glibc
2.35, Ubuntu 22.04's. A program asks for the newest version of each glibc function its build system has, and the loader
refuses all of it when one is missing: Desktop needed 2.43 up to v0.1.75, for three maths functions, and the server and
helper 2.39, for two functions Rust treats as optional but the linker doesn't mark so. `crates/yo3-tunnel/src/old_glibc.rs`
keeps those five names on versions every system has; a new one the check names goes there. To see a bundle start:
`docker run --rm -v DIR:/b:ro ubuntu:22.04 /b/yo3-server --version`.

The Windows archives are also checked for what their programs and DLLs load (`tools/release/check-imports.py DIR`):
each may import only Windows' own DLLs or files in the bundle. v0.1.36 to v0.1.38 shipped a `yo3-auth.dll` that
needed MinGW's `libgcc_s_dw2-1.dll`: 64-bit division from gcc's runtime, first used by the Tag Duel Hall's code (#97),
and `-shared` links that runtime as a DLL by default. Wine and a machine with MinGW have it, a player's Windows doesn't,
and the game never started. `tools/mod/build.sh` links gcc's runtime in (`-static-libgcc`).

Check the real app and scripts from extracted archives, including paths with spaces and non-default ports/data
folders. Verify Linux/Wine and native Windows separately. Native Windows 11 checks cover Desktop/Scripts hosting
and play, starter setup, a complete NPC duel, log export and updater activation. Windows 10 checks cover a fresh setup, a protected
game folder, the DirectX reinstall, hosting for a friend on another system and a published update; see the [current evidence](history.md#status).

## Verify the packaged updater

The release workflow runs the real Desktop archive through the updater **after bundling and before publishing**.
The test verifies archive checksums/contents, stages the update, opens its actual launcher on private Xvfb and
requires the process's window-readiness acknowledgement before activation. A failed check blocks publication.
CI setup, lints, tests, bundling and this archive check run only before publishing a new release version.
When the changelog version is already released, the workflow stops after checking its version and tag.

Run the same check locally on Linux with `Xvfb`, `xvfb-run` and `xauth` installed:

```bash
YO3_VERSION=v0.0.5 tools/release/release.sh
tools/release/test-packaged-update.sh v0.0.5 dist/yo3-revival-desktop-v0.0.5-linux-x86_64.tar.gz
```

Use the version being tested. Building with a stable version label does not publish or create a Git tag; `-dev`
archives are rejected by the production updater. The helper owns its Xvfb display and creates/removes fresh
application storage. It does not start the game or a server. The integration tests stay ignored in ordinary
workspace runs because they need the final archive; the release gate selects them explicitly and fails if none matches.
This checks Linux package activation; native Windows verification remains separate. What it checks:

- **The signature** (#32): it makes a throwaway Ed25519 key, writes `SHA256SUMS` over the archive and signs it with the
  Release workflow's own `.github/scripts/sign_release.sh`. That script refuses this key as Desktop's. The launcher's
  check (`signature::vouch`) then accepts the signed manifest and refuses a changed signature, the project's key, a
  missing `SHA256SUMS.sig` and a download the manifest doesn't list.
- **Activation:** the archive is staged, marked pending and installed at the next start once its window is up.
- **From a released version**, with `--from` and that release's Linux Desktop archive. The release gate selects the
  newest published stable release dynamically, so cleanup of older downloads cannot break the next release:

  ```bash
  previous=$(GITHUB_REPOSITORY=usersina/yo3-revival python3 .github/scripts/release_lifecycle.py previous v0.1.0)
  gh release download "$previous" --dir /tmp/released -p "yo3-revival-desktop-$previous-linux-x86_64.tar.gz"
  tools/release/test-packaged-update.sh v0.1.0 dist/yo3-revival-desktop-v0.1.0-linux-x86_64.tar.gz \
    --from "/tmp/released/yo3-revival-desktop-$previous-linux-x86_64.tar.gz"
  ```

  First the released launcher opens and makes its `launcher.db`. Then this release opens on that data and is
  promoted. Finally the released binary is started again, as the player's original shortcut is. It must hand over to
  the installed update and exit. That step runs the old version's own code: its `launcher.db` check, and its bundle
  checks (components, the old engine paths) on the new archive.

### Signing releases

The Release workflow signs `SHA256SUMS` with the repository secret `UPDATE_SIGNING_KEY`, an Ed25519 private key in
PEM. The step writes the secret to a private temporary file, removes it afterwards and never prints it. It then runs
`.github/scripts/sign_release.sh assets KEY`, which:

1. checks that the key's public half is the one built into Desktop (`updates/signature.rs` `PUBLIC_KEY`);
2. writes `SHA256SUMS.sig` (64 raw bytes, `openssl pkeyutl -sign -rawin`);
3. verifies the signature with the public key alone.

Both files are attached to the release, and the notes don't list the signature among the downloads. A release
Desktop would refuse is never published. To replace the key, generate a new one
(`openssl genpkey -algorithm ed25519`). Put its public half
(`openssl pkey -pubout -outform DER | tail -c 32 | od -An -tx1`) in `PUBLIC_KEY`, release that version signed with the
**old** key, and only then change the secret: launchers check with the key they were built with.

Desktop refuses a release without `SHA256SUMS.sig`. A launcher is only offered releases newer than itself, and every
release since the key was built in is signed, so an unsigned one is broken or substituted. v0.0.21 and older don't check
signatures, so they still update to a signed release.

### launcher.db and released launchers

Every released launcher (v0.0.21 and older) refuses a `launcher.db` whose `PRAGMA user_version` is above 1. It
opens the database on every start, to hand its original shortcut over to the installed update, and when it promotes
an update it launched. So `user_version` is a compatibility marker that stays `COMPATIBLE` (1). The schema revision
lives in the `launcher_schema` table, and its steps are `MIGRATIONS` in `crates/yo3-desktop/src/lib.rs`, append only.
A step may drop or reshape the beta's own tables. Released launchers recreate the tables they use (`settings`,
`servers`, `update_state`) when missing, so dropping the unused `servers` table is fine. A database at user_version 2
(beta development builds before this) is accepted and set back to 1. Raising `user_version` locks out every older
launcher and its shortcut. The test
`released_launchers_still_open_the_database_so_their_shortcuts_reach_the_update` replays v0.0.21's statements.

## Publish a release

Windows releases remain unsigned with Authenticode. SignPath Foundation declined the application; certificate
purchase/signing is deferred until funded (#48). The [code-signing policy](code-signing.md) is still a proposal.
The separate Ed25519 update signatures remain required.

1. Update the current **Unreleased** changelog entry with player-visible behavior, then give it the next unused
   `## vX.Y.Z (YYYY-MM-DD)` heading and set that same version in the workspace `Cargo.toml` (without the leading v).
   Update `Cargo.lock` too. Never move or reuse a published tag. In
   [features](features.md), replace each "Unreleased" in the Since column with that version and date.
2. Keep documentation/screenshots current, run required checks and live-test the extracted bundles. Run `task check:game`
   last and commit its record: the release job stops without it ([the real-game checks](#the-real-game-checks)).
3. Commit in logical slices on a feature branch. Follow the working guide's local merge policy and ask before pushing.
4. A push to `main` with an untagged top changelog version runs the release workflow: tests/lints, the Desktop/Scripts/Server bundles,
   the mandatory packaged-updater check (also from the latest published Desktop version), a `SHA256SUMS` file signed as `SHA256SUMS.sig` with the
   `UPDATE_SIGNING_KEY` secret ([signing releases](#signing-releases)), the same checksums in the release notes (with how
   to check them; players read [antivirus warnings](antivirus.md)), and a GitHub release. An already published top
   version skips verification, bundling and publishing after the changelog/Cargo version check.
5. Successful publication builds/pushes both GHCR images, then deploys their exact digests to the configured VPS.
   There is no approval button. Configure the restricted key/secrets once using the
   [deployment guide](deployment.md#enable-automatic-updates-once); startup failure restores previous images/data.
6. After healthy deployment, keep only the newest two stable releases, their downloads and their server/dashboard
   image versions (including referenced platform/provenance manifests). Preserve Git tags, changelog history and every
   release before v0.1.0 (the alpha).
   Failed release/deployment jobs skip cleanup. Image publication first verifies the latest published tag's exact
   commit; neither ordinary pushes nor historical tags build published images.

Desktop checks select only the matching Desktop archive; Scripts updates stay manual. Maintainer architecture and
protocol evidence live in [authentication](authentication.md), [protocol](protocol.md), [client internals](client-internals.md)
and the [release plan](https://github.com/usersina/yo3-revival/issues?q=is%3Aissue%20is%3Aopen%20label%3Aepic).

## Issues

Players report through two forms (`.github/ISSUE_TEMPLATE/`): **Something's broken** (`1-bug.yml`, the one Desktop's
Report a problem fills in through its link: keep its field IDs `what`, `steps`, `version`, `pc`, `logs`, which
`bug_report.rs`'s test checks) and **A duel or a card doesn't work** (`2-duel.yml`: the cards, the opponent, and the
chat's `/p Server bug`, which keeps the duel's recording). Both open with the guide picture
`screenshots/report-a-problem.png` (Desktop's window; retake it when the window changes) and require the version and
two dropdowns.

`.github/workflows/issues.yml` runs `.github/scripts/issue_triage.py` on GitHub's runners (issue text is anyone's: never
on the self-hosted one), tested by `tools/github/test_issue_triage.py`:

- **A new bug or duel report** without its version, or without logs (a report ID, an attached file or `/p Server bug`),
  gets one reply asking for them with the guide picture, and the `needs info` label. A version older than the newest
  two releases is asked to update first.
- **A reply** from anyone but the maintainer takes `needs info` off: the next move is the maintainer's. Put it back by
  hand when the reply still lacks what's needed.
- **Every day**, an issue labelled `needs info` gets one reminder after 7 days and is closed as not planned after 14,
  both counted from when the label went on. Ideas, `confirmed`, `frozen`, `client limitation` and `duplicate` issues and
  the maintainer's own are never touched.

Fixed issues are closed by hand at the release that ships the fix, with "Fixed in **vX.Y.Z**" and how to reopen.

