# History

Dated records of what was done, found and checked, moved here from the roadmap without rewording. Sections keep their
original order: release preparation notes first, then the dated investigations and sessions, then the milestones M0 to
M6. The ✅ and ▶ in a heading meant done and in progress when it was written; for what works today read
[features](features.md), and for what is open now the [release plan](https://github.com/usersina/yo3-revival/issues?q=is%3Aissue%20is%3Aopen%20label%3Aepic) on GitHub. Statements such as "below", "above" and
"open" refer to the page as it stood; unticked boxes here that are still open are repeated in the release plan.

**Contents**

- [2026-12-25 — How smart are the NPCs? The bot against AI mode](#2026-12-25--how-smart-are-the-npcs-the-bot-against-ai-mode)
- [2026-12-25 — Four small security fixes](#2026-12-25--four-small-security-fixes)
- [2026-12-25 — The remaining Windows checks](#2026-12-25--the-remaining-windows-checks)
- [2026-12-25 — Windows 10, from nothing to a duel](#2026-12-25--windows-10-from-nothing-to-a-duel)
- [2026-12-19 — The Fusion Dimension batches: the calls made](#2026-12-19--the-fusion-dimension-batches-the-calls-made)
- [2026-12-10 — A game opened directly gets the added cards (#133)](#2026-12-10--a-game-opened-directly-gets-the-added-cards-133)
- [2026-12-10 — Manga cards, Yokai and new Type icons](#2026-12-10--manga-cards-yokai-and-new-type-icons)
- [2026-12-06 — NPC minds with a real model: qwen3:4b on a CPU](#2026-12-06--npc-minds-with-a-real-model-qwen34b-on-a-cpu)
- [2026-12-01 — Play on a slow Windows PC: "did not become ready within 10 seconds"](#2026-12-01--play-on-a-slow-windows-pc-did-not-become-ready-within-10-seconds)
- [2026-12-01 — Tag duels against the computer, phase 1: the Tag Duel Hall (#97)](#2026-12-01--tag-duels-against-the-computer-phase-1-the-tag-duel-hall-97)
- [2026-11-29 — Release CI back on the home runner, built once and tested once](#2026-11-29--release-ci-back-on-the-home-runner-built-once-and-tested-once)
- [2026-11-20 · Staff MFA and a restore rehearsal on the hosted server](#2026-11-20--staff-mfa-and-a-restore-rehearsal-on-the-hosted-server)
- [2026-11-21 — Special Packs, event titles and normal ways to the missing cards and recipes (#18, #19)](#2026-11-21--special-packs-event-titles-and-normal-ways-to-the-missing-cards-and-recipes-18-19)
- [2026-11-27 — The anime's missing cards, anime-only batches 1-34 (#75)](#2026-11-27--the-animes-missing-cards-anime-only-batches-1-34-75)
- [2026-11-27 — Black Brutdrago's crash (#87) and Unlock all cards (#89)](#2026-11-27--black-brutdragos-crash-87-and-unlock-all-cards-89)
- [2026-11-21 — Player website pages and pack contents (#74, #73), anime Ra's text](#2026-11-21--player-website-pages-and-pack-contents-74-73-anime-ras-text)
- [2026-11-21 — Problem reports: a broken game's logs go to the host](#2026-11-21--problem-reports-a-broken-games-logs-go-to-the-host)
- [2026-11-21 — Network review: whole frames to the game, and its disconnect reasons logged (#65)](#2026-11-21--network-review-whole-frames-to-the-game-and-its-disconnect-reasons-logged-65)
- [2026-11-21 — The Championship (#17)](#2026-11-21--the-championship-17)
- [2026-11-20 — The Ultimate Match against the computer (#18)](#2026-11-20--the-ultimate-match-against-the-computer-18)
- [2026-11-19 — Official Events (the Stadium) and the real leaderboard (#18, #16)](#2026-11-19--official-events-the-stadium-and-the-real-leaderboard-18-16)
- [2026-11-19 — Issue sweep: surrender, chat commands, foreign programs, staff MFA (#57, #52, #51, #63, #58, #55, #44, #68, #43, #38, #16)](#2026-11-19--issue-sweep-surrender-chat-commands-foreign-programs-staff-mfa-57-52-51-63-58-55-44-68-43-38-16)
- [2026-11-19 — Card search ignores case; effect coverage and scenario tests (#54, #67)](#2026-11-19--card-search-ignores-case-effect-coverage-and-scenario-tests-54-67)
- [2026-11-20 — Preset-deck scenarios, paged effect choices and lasting-effect markers (#67, #16)](#2026-11-20--preset-deck-scenarios-paged-effect-choices-and-lasting-effect-markers-67-16)
- [2026-11-20 — Synchro Strike was never broken (#67)](#2026-11-20--synchro-strike-was-never-broken-67)
- [2026-11-18 — Bundled GitHub TLS trust](#2026-11-18--bundled-github-tls-trust)
- [2026-11-18 — Measured release-runner concurrency](#2026-11-18--measured-release-runner-concurrency)
- [2026-11-18 — Production image dependency-cache inputs](#2026-11-18--production-image-dependency-cache-inputs)
- [2026-11-18 — The shop disconnect and another program's winmm.dll (#65)](#2026-11-18--the-shop-disconnect-and-another-programs-winmmdll-65)
- [2026-11-20 — Choices the dialogs can't show, asked in steps (#16)](#2026-11-20--choices-the-dialogs-cant-show-asked-in-steps-16)
- [2026-11-20 — Three Discord reports after v0.1.5](#2026-11-20--three-discord-reports-after-v015)
- [2026-11-20 — #65: the winmm.dll was ours](#2026-11-20--65-the-winmmdll-was-ours)
- [2026-11-18 — Original card previews in the staff dashboard](#2026-11-18--original-card-previews-in-the-staff-dashboard)
- [2026-11-18 — Local Cargo cache on the home runner](#2026-11-18--local-cargo-cache-on-the-home-runner)
- [2026-11-18 — Full release and independent dashboard delivery](#2026-11-18--full-release-and-independent-dashboard-delivery)
- [2026-11-18 — First home-runner Actions check](#2026-11-18--first-home-runner-actions-check)
- [2026-11-18 — Dashboard automation and home runner (#62)](#2026-11-18--dashboard-automation-and-home-runner-62)
- [2026-11-18 — Windows 7 with VxKex (#5)](#2026-11-18--windows-7-with-vxkex-5)
- [2026-11-17 — Restricted dashboard replacement (#62, slice 2)](#2026-11-17--restricted-dashboard-replacement-62-slice-2)
- [2026-11-17 — Dashboard delivery compatibility gate (#62)](#2026-11-17--dashboard-delivery-compatibility-gate-62)
- [2026-11-17 — Automatic release deployment and launcher version floor](#2026-11-17--automatic-release-deployment-and-launcher-version-floor)
- [2026-11-17 — Public VPS deployment and recovery](#2026-11-17--public-vps-deployment-and-recovery)
- [2026-11-17 — First VPS checks and portable image exports](#2026-11-17--first-vps-checks-and-portable-image-exports)
- [2026-11-17 — Compose hosting and local VPS setup](#2026-11-17--compose-hosting-and-local-vps-setup)
- [2026-11-17 — Checked Overview and moderation-list parity](#2026-11-17--checked-overview-and-moderation-list-parity)
- [2026-11-17 — Real dashboard navigation and production entry](#2026-11-17--real-dashboard-navigation-and-production-entry)
- [2026-11-17 — Checked backups and audited streaming downloads](#2026-11-17--checked-backups-and-audited-streaming-downloads)
- [2026-11-17 — Connected audit and server logs](#2026-11-17--connected-audit-and-server-logs)
- [2026-11-17 — Durable graceful stop and checked live status](#2026-11-17--durable-graceful-stop-and-checked-live-status)
- [2026-11-17 — Transactional account deletion in the connected dashboard](#2026-11-17--transactional-account-deletion-in-the-connected-dashboard)
- [Status](#status)
- [▶ Overnight plan (2026-11-07): everything left, end to end](#-overnight-plan-2026-11-07-everything-left-end-to-end)
- [▶ Windows VM test (2026-11-08): what a real Windows client turned up](#-windows-vm-test-2026-11-08-what-a-real-windows-client-turned-up)
- [▶ Robustness review (2026-11-08): what three code reviews found, and the fixes](#-robustness-review-2026-11-08-what-three-code-reviews-found-and-the-fixes)
- [▶ Monkey testing (2026-11-08): two monkeys, what they covered and found](#-monkey-testing-2026-11-08-two-monkeys-what-they-covered-and-found)
- [✅ Screenshot session (2026-11-08): two things seen playing NPC duels](#-screenshot-session-2026-11-08-two-things-seen-playing-npc-duels)
- [▶ Duel check (2026-11-09): the client's view checked against the engine](#-duel-check-2026-11-09-the-clients-view-checked-against-the-engine)
- [▶ Connection DLL wave (2026-11-14): issues #10–#13](#-connection-dll-wave-2026-11-14-issues-1013)
- [▶ Website links, titles and official events (planned 2026-11-15)](#-website-links-titles-and-official-events-planned-2026-11-15)
- [✅ Summon animations (2026-11-15): Tribute, Fusion and Synchro as the original showed them](#-summon-animations-2026-11-15-tribute-fusion-and-synchro-as-the-original-showed-them)
- [✅ Avatars (2026-11-14): Avatar Settings' parts, and the Millennium Eye against Pegasus](#-avatars-2026-11-14-avatar-settings-parts-and-the-millennium-eye-against-pegasus)
- [✅ Duel windows (2026-11-13): every choice and reveal the client can show](#-duel-windows-2026-11-13-every-choice-and-reveal-the-client-can-show)
- [▶ Higher resolution (2026-11-14): issue #1's sharp 4:3](#-higher-resolution-2026-11-14-issue-1s-sharp-43)
- [✅ M0: Research and tooling](#-m0-research-and-tooling)
- [✅ M1: Stable world](#-m1-stable-world)
- [✅ M2: An instrumented client](#-m2-an-instrumented-client)
- [▶ M3: A social world](#-m3-a-social-world)
- [M4: Accounts, collection and economy](#m4-accounts-collection-and-economy)
- [✅ M5: Duels](#-m5-duels)
- [▶ M6: Play with friends](#-m6-play-with-friends)

## 2026-12-25 — How smart are the NPCs? The bot against AI mode

Players find the NPCs too easy (Discussion #116: Traps and Spells misused), and AI mode felt better. Measured with
`tests/npc_minds_bench.rs`: the level 3 decks of Seto Kaiba, Joey Wheeler, Jack Atlas, Hell Kaiser, Chazz Princeton, Mai
Valentine, Crow Hogan and Yami Bakura, the same deck on both seats, each deal played twice with the sides swapped. "Both
sides" is a deal one player won from both seats: play decided it, not the cards.

| Against the duel bot | Won–lost (undecided) | Deals won / lost from both sides |
| --- | --- | --- |
| DeepSeek Flash, free choice | 24–19 (5) | 4 / 1 |
| DeepSeek Flash, as the character, 20 s a move | 31–27 (6) | 6 / 3 |
| DeepSeek Flash, as the character, 60 s a move | 14–16 (2) | 2 / 3 |
| DeepSeek Flash, as the character and shown the bot's look-ahead values | 25–17 (6) | 5 / 1 |
| The bot seeing every hidden card | 30–24 (10) | 3 / 1 |
| The bot looking one action ahead only | 12–41 (11) | 0 / 13 |

- **AI mode is level with the bot**, within luck, in every variant. The benchmark does tell skill apart: the short-sighted
  bot loses clearly. The variant shown the look-ahead values is the most promising and not proven (its 5 / 1 happens by
  luck about one time in five); it stays in the benchmark (`YO3_BENCH_FORECAST=1`), not in the game.
- **DeepSeek runs out of time**: at 20 s a move and 90 s a turn the bot played 17% of its decisions. A duel as the
  character cost about 6 cents, the whole measurement $8.92.
- **What the two do differently** (about 3,300 decisions side by side) showed three faults of the bot, fixed with a test each: it
  activated Set Traps and Quick-Play Spells in the first window (not now counted as never), counted a Token as a whole
  card, and did not see a direct attack past monsters. It also Sets the Trap that would stop the attack first. These alone
  did not win it more duels: 58–56 (14) against the old bot with time to think, 29–26 (9) at the live 0.7 s.
- **The live check showed two more**, both from the rules a look-ahead copy plays by, which activate whatever they can.
  Kaiba used Shrink on his own Metal Reflect Slime (the copy would have used it on his Blue-Eyes, so wasting it looked like
  a gain): the copies now leave Quick-Play Spells and Traps for their moment. With that the bot beat the old one **129–104
  (23)**, 16 deals won from both sides and 5 lost (by luck about one time in forty).
  His Heavy Storm then destroyed his own three Set cards, since every line fired it sooner or later: each option is now
  also judged with nothing more activated after it. That beat the build without it **130–97 (29)** (65–47 with time to
  think, 65–50 at the live 0.7 s), 22 deals won from both sides and 10 lost (by luck about one time in twenty).
- **Still open**: a card held for later is judged with the copy's rules activating the rest, so with Heavy Storm in hand
  Kaiba put his Metal Reflect Slime up in his own Draw Phase. Harmless there, not how a person would play it.
- **Tried and not kept**: three-action lines from the four best (`depth` 3, `firsts` 4) won 31–23 (10), then came out even
  on 128 fresh duels. A result on 64 duels needs a second set of deals before it is believed.
- **Tried and not kept: planning instead of the rules a copy plays by.** Every option started from a turn that activates
  nothing, then the best plans grew by one move at one moment, so holding, using later and using another card first were
  all plans and `patient`, `springs` and `quiet` were not needed. It played the odd positions of three live duels as
  wanted, but against v0.1.77's bot on mirrored deals it came out 56–57 (15 undecided) at the 0.7 s an NPC gets, both
  sides of a deal won 6 times and lost 7. At 3 s it was 64–50 (14), 10 and 3, which luck gives about one time in eleven.
  About 50 imagined turns fit in 0.7 s, so a faster copy of the duel would have to come first.
- **Still there**: the bot may use a Trap Monster such as Metal Reflect Slime earlier than it needs to. A rule for that one
  case only moved the early play from the Draw Phase to the Main Phase, so it was dropped too.

## 2026-12-25 — Four small security fixes

From the open findings of #112, each with its test ([security](security.md#fixed)): the website
links without the launch cookie, the sign-in backoff per network, `connections-per-account`, and a slower guess at
BOOSTERPASS codes.

- Live, on a scratch server with the headless game: Main Menu → Leaderboard opened `http://127.0.0.1:PORT/web/v3/events/rank_info?country=GB`
  (caught by a stand-in `xdg-open`), which gave the page; `/web/decks`, `/web/tag/roster` and `/web/card-tags` without the
  cookie got no answer. Eleven wrong BOOSTERPASS codes were refused as before (one came back in the minute it took), the
  twelfth with "Too many wrong BOOSTERPASS codes: try again in 37 seconds." in the chat, readable beside the game's box.
- No idle timeout for a signed-in connection, which #112 also asked about: a real client says nothing for up to 3,000 s on
  the map. The cap per account answers what the finding was about.
- The stand-in browser needs the prefix's Wine already running: a `wine` probe killed by `timeout` takes the prefix's
  `explorer.exe` with it, and the next game then never shows a window (`vclient.sh stop` first).

## 2026-12-25 — The Linux downloads on older systems

The published v0.1.75 Desktop asked for glibc 2.43 and the server for 2.39, so on a bare Ubuntu 22.04 only the rules engine
started, though the hosting guide named Debian 12 (2.36). What asked for them, and what keeps it from coming back:
[development](development.md#build-release-bundles).

- **Three maths functions and two optional ones** were all of it, so no older build system was needed: `old_glibc.rs`
  keeps those names on versions every system has.
- **On a clean Ubuntu 24.04 container** (glibc 2.39, Wine 9.0, no network): the packaged launcher opened, setup found the
  game with every line green, Play started its server and the game, and two duels against Kaiba began, with a monster
  summoned in each.
- **Empty boxes for ATK/DEF and card counts** in the first duel: the container had Wine without `fonts-wine`. With Wine's
  fonts (this PC's copy of them) the numbers showed.
- **Found: a game that died said "Some of YO3 Revival's files need repair."** The helper's last line for every bad end
  names the injector, which the launcher took for a missing file. It now says that the game stopped unexpectedly.

## 2026-12-25 — The remaining Windows checks

The Backlog's list (#138), on the Windows 10 VM (build 19045, French) with the published v0.1.75 unless said.

- **A game in protected Program Files.** Setup says it will ask for permission. Refused, opening the game directly stays off and says
  why; given, the loader is installed, Play works, and `yo3.exe` opened directly from its own folder starts the server and signs in.
- **A missing runtime.** With `d3dx9_40.dll` away, setup names the DirectX End-User Runtimes (June 2010) and Next is off. Microsoft's
  installer (`directx_Jun2010_redist.exe`, signature valid, `DXSETUP /silent`) put the same file back.
- **A published update through the launcher.** v0.1.74 offered v0.1.75, downloaded and checked it, and Restart to install came back
  as v0.1.75 with Play ready.
- **A friend's invite.** The VM hosted with Open to friends; the packaged Linux launcher took the copied link, made an account,
  showed its recovery code, signed in and played. Auto Duel paired them, and both saw the first turn. The two systems share one PC,
  so nothing here says how it goes over the internet.
- **Windows' firewall asks again after each update**: the server's folder carries its version.
- **Found: Play took 2 min 47 s once a picture had changed.** Cards without a picture are hard links to one placeholder, but NTFS takes
  1,023 names for a file: of 4,117 cards, about 3,000 were copies (74 of 103 sampled), each read back and scanned. The
  placeholder is now a file for every 1,000 cards (`added.rs` `LINKS`), and a link is told by its size and time.

## 2026-12-25 — Windows 10, from nothing to a duel

The first run on Windows 10 (a VM that never had YO3 Revival: French, 150% scale, no graphics card, Windows' antivirus on), with
v0.1.75's bundles before release. What the slow, cold PC showed that the development PC never did, all fixed in v0.1.75:

- **The first duel ended in a draw on turn 1.** The first recording after a server's start asked the duel's own engine for its
  identity, a hash of about 9,900 card scripts: over its 120 s with the antivirus reading each file, so the engine was killed.
  Now a second engine answers in the background (one per server start, below normal priority on Windows, ended with the server:
  `YO3_ENGINE_BACKGROUND`), and the recording gets the identity as a later line.
- **Play during the picture download waited four minutes.** 2,000 thumbnails were made first (92 s), then as many pictures
  copied into the game's folder (148 s). Thumbnails are made with each picture now, and the folder holds hard links: with 850
  pictures, 1.4 s and 23 s.
- **The launcher used about 30% of a core during that download**, a redraw per picture. Once a second now, and still 20% on this
  VM: a redraw costs over 100 ms there without a graphics card. Not measured on a real PC.

## 2026-12-19 — The Fusion Dimension batches: the calls made

The owner left these to us when Sora's Frightfurs and Yuri's Predaplants shipped with the first pack of printed cards:

- **The pack is called Fusion Dimension** (301): both decks are the ARC-V anime's Fusion Dimension's, and later batches
  of that era can join it.
- **Rarities** (79 cards): Ultra for the aces and boss Fusions (the Frightfur and Starving Venom bosses, Dragostapelia,
  Triphyoverutum, Nightmary), Super for the engine's key pieces and main Fusions (Fluffal Dog and Owl, Edge Imp Sabres,
  Toy Vendor, Frightfur Patchwork, Predaprime Fusion), Rare for searchers and support, Common for the rest: 11, 22, 23
  and 23.
- **Revival Season limits** (`engine/added/banlist.tsv`, each with its reason): two Frightfur Patchwork (the deck's
  plus-one opener), one Frightfur Tiger and one Predaprime Fusion (removal from one card). Nothing else in the two
  decks breaks the 2010-2012 pace.
- **A Trap Monster with no Spell & Trap Zone to go back to is destroyed** (`guards.lua`), as a monster with no free
  Monster Zone is: the core's own answer, keeping it where it was, looped forever.
- **Cubic Mandala's group comes from its script** when a copy asks (Copycat, Fake Feather, Trap of Darkness): a copy
  can take it, as its text allows, rather than being refused.

## 2026-12-10 — A game opened directly gets the added cards (#133)

A player on an Android tablet (a Windows emulator) opened the game directly and saw Dodger Dragon and Kidmodo Dragon
blank, with "?" stats and a red X in Edit Deck. Their report showed `direct_start: true` and a direct session that signed
in but prepared nothing: Play's helper builds the added cards' files and names them before the game starts, the direct
start helper never did, and the loader never passed on the artwork folder Desktop saves for it either. The connection
DLL now asks the helper (`revival/content`) at the first card file and waits while the helper prepares both after its
sign-in, no change to the game folder's `winmm.dll` (a protected folder isn't asked again). Live under Wine with the
real `yo3.exe` through the loader: 33 s at the logos the first time, then both dragons in hand with their stats.
Protocol: "Content for a game opened directly" in [protocol.md](protocol.md).

## 2026-12-10 — Picks by clicks, lit

A player's two reports: Chaos Form's Tributes were a blind pick in the card list, and effects that pick cards (Yubel's
End Phase Tribute, targets) lit nothing on the field. The client had both answers. Tributes, a Ritual's Levels (under
its star banner) and an effect's cards in the hand and on the field are now clicked where they lie, with the Tribute
glow on each pick. Every pick waits in the client's pick mode (4), the only mode in which DuelFieldManager lights the
candidates. Obelisk's Soul Energy Max aims from Obelisk with the attack arc. Anime Yubel's End Phase question now says
it Tributes (an override). Protocol: "Lit candidates: the pick mode" in [protocol.md](protocol.md).

## 2026-12-10 — Manga cards, Yokai and new Type icons

The [R and GX card batch](added-cards.md#yu-gi-oh-r-and-gx-manga-coverage) added the supported R cards and
restored nine GX manga profiles. The manga Fox Token has its own row. Yokai became Type 28, with its engine race
kept at bit 62. The four illustrated icons replaced the earlier letter placeholders.

- **Checked live under Wine:** the card panel and Trunk show the new Yokai mask. Edit Deck filtered the two
  Yokai held by the test account. Abyssal Designator showed the four redrawn icons, accepted Yokai and resolved.
- **Remaining UI check:** native Windows. Later the same day DNA Surgery, Set at the duel's start, declared Yokai from
  the end of the type list, and Feral Imp and the opponent's Skull Servant both showed the redrawn red mask on their
  field labels (a label shows a Type only when it differs from the card's own, `0x4FBAA0`); the duel check stayed clean.
- **Votis:** the old random Deck pool rarely had a legal same-name target. In one 16-duel replay, the random player
  declined the only legal choice. A fixed-deck fuzz fixture now also checks the banish and search.
- **Found and fixed:** when Vijam switched between Monster and Spell & Trap Zones, the engine cleared its counter
  without a separate message. The server now clears it on the client before moving the card.

## 2026-12-07 — Illusion, Creator God and Wyrm, and the kinds the client lacks

The cards the add tool refused for a Type or kind no game card has: 12 of a new Type (the Millennium Illusions, Chimera
the Illusion Beast, Holactie, the four Metaphys), Blue-Eyes Toon Ultimate Dragon (Toon Fusion), Sudri's Phantom Glimmer
Token (Tuner Token) and the anime Big Bang Dragon Blow (Fusion Equip Spell). Cyberse stays out (no DM/GX/5D card). A
research pass first, then a throwaway DLL on the private display, showed real Types work: the card row's race has room
for 25-31, and the client treats 23 and above as a Spell or Trap in a handful of places, each patched by the connection
DLL with its bytes checked first ([client internals](client-internals.md#types-the-game-never-had)). The kinds are shown
as ones the client has, the engine playing the real one, with "[Tuner]" or "[Toon]" starting the text.

- **Checked live (Wine, private display):** the duel, hover and Trunk panels with ATK/DEF and the Type's picture; an
  attack by an Illusion; DNA Surgery's dialog listing the three and declaring Wyrm, the field labels following; Edit
  Deck's Filter by Type keeping only the Wyrm card and remembering it; the Toon Fusion and Big Bang Dragon Blow panels;
  Sudri's Token as Goyo Guardian's Tuner, the duel check clean.
- **Found and fixed:** the per-card fuzz, its decks reshuffled by the new rows, hit a Lua error in the anime T.G.
  Catapult Dragon's script (a chain's targets read before there were any): an override (`engine/overrides/c513000035.lua`).
- **Open:** the Types' pictures are placeholders until the owner draws them (`tools/mod/art/README.md`).

## 2026-12-07 — The DM/GX/5D's archetypes' newer cards

The owner's scope for printed cards: every card of the Duel Monsters, GX and 5D's archetypes, printed in any year
(docs/added-cards.md, "The archetypes' newer cards"). `engine/added/archetypes.tsv` rules on each EDOPro archetype the game's
cards carry, `tools/engine/archetype-cards.py` lists their newer cards, and 1,085 rows went in (6394-7478, 36 batches in
era order, 11 Tokens). `task check:added` and the full suite pass; the per-batch scenario tests and the per-card fuzz
follow in parallel sessions.

The archetypes miss the cards that support one of the game's cards by name alone (Dark Magician's, Blue-Eyes', Red
Dragon Archfiend's): `engine/added/named.tsv` rules on each game card such cards name (staples such as Polymerization and
Mystical Space Typhoon out), `archetype-cards.py --named` lists them, and 288 more rows went in (7479-7766, batches 37-45).

Five parallel sessions then tested the 45 batches (`tests/archetype_NN.rs`, the per-card fuzz of every batch: no failing
duel). Eight cards could not be Summoned or played without a card the game lacks; those cards went in as rows 7767-7774
(batch 46: Light and Darkness Ritual, Punishment Dragon, ABC-Dragon Buster and its Unions, the Voiceless Voice's Prayers
and Lo). Malefic Paradigm Dragon, reported as dead, is not: the game's Malefic Paradox Dragon pays its Extra Deck cost.

- **Found and fixed (live):** with 2,941 added cards their list is about 2.3 MB, and the launcher's relay cut it at a web
  page's 1 MiB, so the launcher read a broken list and closed the game before its title screen. The list has its own
  8 MiB limit now (`ADDED_CARDS_MAX`, `the_added_cards_pass_whole_where_a_page_is_cut`). The live NPC duel then went
  through ABC-Dragon Buster's Summon from its three Unions, its banishing Quick Effect on Punishment Dragon, its Quick
  Effects offered on the NPC's turn, and a battle, with the duel check clean.

- **Found and fixed:** seven archetype cards had an "anime version" the engine can't play: three now play their anime
  scripts (Earthbound Servant Geo Gremlina, Elemental HERO Clay Guardian, Amazoness Call), four entries have no script
  (Armed Dragon, the Armored Dragon, Darklord Ukoback, Junk Armor: manga; the two Masked HEROes: Normal placeholders)
  and Champion's Pulse's calls a function the core lacks; those keep their printed effects. `added-cards.py` now gives a
  row only an anime version with a script.
- **Found and fixed:** the self-play without anime versions knew only four of the game's Tokens, so an added card making
  another (Ojama Duo's Ojama Tokens) showed nothing in the duel check; it now has them all, as the anime self-play does
  (`duelcheck.rs` `plain_cards`). Cyber Slash Harpie Lady treats a Harpie as its Tuner, and the client's Synchro
  animation needs one first: the first material is now told as the Tuner when none is one by type (`translate/events.rs`,
  `cyber_slash_harpie_lady_tunes_a_harpie_treated_as_a_tuner`). The anime Last Resort stopped a duel on a Lua error
  looking at the anime Dark Sanctuary in the Deck: an override (`engine/overrides/c511000119.lua`,
  `the_anime_last_resort_can_look_at_the_anime_dark_sanctuary_in_the_deck`).
- **Not bugs:** the seven scenario tests left ignored by the batch sessions all pass now, each a setup fix in the test
  (no engine or translator change): Lavalval Exlord (Cannon Soldier Tributed itself as its cost; Card Trooper instead),
  Dark Magic Talisman (Magician's Robe needs a Dark Magician left in the Deck and was used in turn 1's End Phase:
  `ChainTo`), Dragunity Knight - Areus (a spawned Graveyard monster was never properly Summoned, so the core may not
  revive it: a real Synchro Summon first), Crossmind Archfiend (its Battle Phase effect: `BattleActivate`), Ultimate
  Pound (the hand limit discarded the Machine it needs), XYZ Hyper Cannon (the game's X-Head Cannon is Normal: it
  returns Y-Dragon Head), Double Hero Attack (a Fusion Monster properly Fusion Summoned, not spawned, in the Graveyard).

## 2026-12-06 — A player's PvP session: Kaiser Sea Horse, Obelisk's ∞, Debris Dragon

Four reports from a duel session between two players on the owner's singleplayer server, with anime cards on, read from its recordings and game logs.

- **Fixed:** an ∞ attack held the duel's end for about 40 s (the client's logs: 42 s from the end of the duel to the result, 5–9 s in the session's other duels). The applied LP change was sent as −99,999, which the LP counter counted out in full before the result. It is now what the LP moves (−8000 from 8000). Reproduced live with the anime Geh and with the anime Obelisk's Soul Energy Max after tributing two Warwolfs in the Battle Phase (42.6 s); 13.4 s after the fix, with the "-∞" pop-up and the count to 0.
- **Not a bug:** Kaiser Sea Horse counted as one tribute for Obelisk and Slifer: it counts as two only for a LIGHT monster (`card_scenarios.rs` `kaiser_sea_horse_is_two_tributes_for_a_light_monster_only`: printed and anime, its own and an opponent's through Soul Exchange).
- **Not a bug:** no response to Soul Energy Max's attack. Its script runs the damage calculation inside the effect's resolution (`Duel.CalculateDamage`), so there is no attack declaration or damage step for traps like Mirror Force to answer; only a chain to the activation itself, and the recording has no chain prompt for the opponent there: the engine asks only when something can respond.
- **Answering ∞ attacks** (`infinite_lp.rs`, through the real core with both seats' views checked): Magic Cylinder turns Geh's ∞ attack back (its controller goes to 0 LP and, by the anime Geh's text, does not lose); Waboku and Mirror Force answer it at the declaration; Magic Cylinder on Granel, whose ATK is its controller's ∞ LP, takes that LP to 0; Waboku chained to Soul Energy Max itself takes its ∞ damage away. Live (scratch server, `--duel-check`, anime cards on): Geh attacking into the NPC's set Magic Cylinder, the Cylinder activated, my LP fell to 0, the duel went on, no drift. The scenario harness gained `BattleActivate` (an effect by name in the Battle Phase) and `ChainTo` (a chain to one card's activation).
- **Not a bug:** Debris Dragon with Rockstone Warrior: Debris Dragon's other materials cannot be Level 4.
- **Asked:** Tour Guide From the Underworld is not in the game's card list (a later card); `task cards:find` finds it ready to add.

## 2026-12-06 — NPC minds playing as the character

The play mode of #129, `npc-llm-play own` ("Plays as the character"): the model picks among every legal move with no
ranking, value or pick from the bot, and reads the cards' texts as the server plays them, its deck and what is left in
it, a duel log that keeps the opponent's hidden cards hidden, and the plan it gave earlier that turn; it may think first
(`reasoning_effort: low`, Claude's adaptive thinking at low effort). The benchmark of the day before
([below](#2026-12-06--npc-minds-benchmark-13-online-models)), `YO3_BENCH_PLAY=own`, 8 duels a model: Claude Haiku
5.5, Sonnet 5.5 and Opus 5.5, DeepSeek Flash and v4-pro, at the live limits (20 s a call, 90 s a turn), then the two
DeepSeek models again at 60 s a call and 300 s a turn. The table and the recommendation:
[Playing as the character](npc-minds.md#playing-as-the-character).

- **Found and fixed:** a blend of 0 (`npc-llm-blend`) stopped the calls in this mode too, although the blend is the
  bot's and not used there; the model now plays regardless. The duel log read "attacked the opponent's a face-down
  monster": it now says "attacked a face-down monster".
- **Measured:** the models played the bot's own move 55–71% of the time (77–99% in the other modes). Results against
  the bot: Haiku 4–4, Sonnet 3–5, Opus 6–2, Flash 4–4 (5–3 at the longer limits), v4-pro 3–5 (2–5): within chance over 8
  duels. A Claude call carried about 4,400 prompt tokens and took 2.5–3.3 s (median); a duel cost 2 cents with Haiku,
  62 with Sonnet and a dollar with Opus at the day's list prices, about $13 in all. DeepSeek thinks longer than the 20 s
  limit allows: v4-pro answered in time for 68 of 246 moves and Flash 362 of 436; at 60 s Flash answered 96% of moves
  (3.8 s median), v4-pro 84% (17.7 s median, 34.6 s at the 90th percentile), most of its misses answers cut short by its
  thinking (about 2,000 tokens out a call). Recommended for this mode: Haiku 5.5 at the default limits, or Flash at 60 s
  a call and 300 s a turn.
- **Live:** a scratch server with `--duel-check`, Claude Haiku 5.5 as the provider, `npc-llm-play own` and the chat on,
  and the headless client duelling Seto Kaiba: 30 calls, every move on the model's answer, no drift, Kaiba won in five
  turns, and its lines followed its plan ("Manju will fetch what I need to summon my dragon").

## 2026-12-06 — NPC minds benchmark: 13 online models

How the NPC minds (#117) play with online models: DeepSeek's two (`deepseek-flash`, `deepseek-v4-pro`) and every Claude
model but the Fable ones (Opus 5.5, 5, 4.8, 4.7, 4.6, 4.5; Sonnet 5.5, 5, 4.6; Haiku 5.5, 4.5). The benchmark
(`tests/npc_minds_bench.rs`, run by `tools/engine/minds-bench.py`, `task bench:minds`): the model plays Seto Kaiba's NPC
deck through the model's brain, the duel bot the same deck and style on the other seat, seats alternating, under the
duel check and the live limits (20 s a call, 90 s a turn, 200 calls). 4 duels guided and 4 on the model's own choice
per model; each call's time, tokens, why the bot played instead, and what the model said. The table and what it shows:
[Choosing a model](npc-minds.md#choosing-a-model).

- **Found and fixed:** through Anthropic's OpenAI-compatible layer, Claude 5 models think whatever `reasoning_effort`
  says, and the thinking used up the move's cap of about 400 tokens: up to 69% of Haiku 5.5's answers were cut off or
  never began, and the bot played. Every call now has 2,048 tokens more room (`model::THINKING_ROOM`; providers bill
  what is used). The layer also didn't enforce the schema: Opus 4.6 answered, wrote "Wait, let me reconsider." and
  answered again; Sonnet 5 left off the closing brace (up to 20% of answers each). The JSON reader now takes the last
  whole object in an answer and closes one cut short of its brackets only. Anthropic calls that layer one for tests, so
  Claude is now asked on its own Messages API when the address is `api.anthropic.com` (`model::anthropic`): the schema
  as `output_config.format`, which Anthropic enforces, its key as `x-api-key`, thinking off the way each model takes it
  (from what Anthropic's refusal says, remembered per model). With it, 2,509 of 2,510 Claude moves came from the
  model's answer (the one miss: Sonnet 5.5 wrote newlines until its cap), against 92–99% for some models before, and
  Opus 5's slowest tenth of calls fell from about 10 s to 5 s. Listing Anthropic's models needs its `anthropic-version`
  header (HTTP 400 without it): sent to every provider, which ignore it. Sonnet 5.5 writes its answer's closing syntax
  into about a quarter of its lines (`Kneel.}`, `Know your place."}  ,`): a line now ends at the first JSON bracket.
- **Measured:** every online model answered in 1–3 s (median; 5 s at the 90th percentile for the slowest), well inside
  the limit. None played better than the bot: in guided play they chose the bot's own move 77–99% of the time, on their
  own choice about as often, and the duels came out even (3–5 to 5–3 over 8, within chance). Every model's lines were in
  character. A duel cost about a cent with Claude Haiku 5.5, 5 cents with Haiku 4.5, 10–15 with the Sonnets and 20–36
  with the Opus models, at the day's list prices.

## 2026-12-06 — NPC minds with a real model: qwen3:4b on a CPU

The epic's (#117) end-to-end check with a real model: Ollama's Linux release and `qwen3:4b` (2.5 GB), on this PC's CPU
(12 cores; the GPU was unavailable), a scratch server with `npc-llm-play guided`, `npc-llm-chat on`, `npc-llm-seconds`
30, and a headless client duelling Seto Kaiba.

- **Found and fixed:** the provider test took over 30 s while the model loaded, past the admin API client's read
  timeout: Desktop's and the CLI's Test said the server didn't answer. A test is now waited for
  (`provider::TEST_LONGEST`, 115 s, inside nginx's 120 s). qwen3 thinks before it answers: about 20 s of thinking on the
  CPU before a one-word reply that took 1.2 s without, and once its 256 test tokens ran out before any answer ("not
  JSON"). Every call now asks `reasoning_effort: none` (a provider that refuses it is asked without it from then on), and
  an answer cut off before it began says so. The model's `say` was once the move's own name ("Set Heavy Storm."):
  such a line is dropped and the prompt asks for a remark instead.
- **Worked:** the Server note named the model's host; Kaiba's lines and his reply to the player's chat were the
  model's, in character; the turn arrived move by move; the duel check found no drift.
- **Measured:** a move decision (about 700 prompt tokens) took 20–30 s on the CPU, a chat line 5–10 s, and Ollama
  answers one request at a time, so lines wait behind moves. The duel's log: `NPC model play, Seto Kaiba: 10 calls, 5
  moves played on the model's answer (3 the bot's own, 0 changed by the blend), 17 by the bot instead (5 timed out, 12
  turn budget spent), 3435 prompt and 462 reply tokens, 118.3 s in calls`; `NPC model voice, Seto Kaiba: 3 calls, 2
  lines sent, 1 file lines instead (1 late)`. On a CPU a small model can speak for NPCs; playing them needs a GPU or an
  online provider ([NPC minds](npc-minds.md#what-you-need)).

## 2026-12-01 — Play on a slow Windows PC: "did not become ready within 10 seconds"

A player could no longer start Singleplayer after updating to v0.1.31: "The server did not become ready within 10
seconds." Nothing in v0.1.31 had changed the start; measured with the released v0.1.32 on the Windows 11 VM, Play's steps
were several times as slow as on Linux and the fixed limits had no room left:

- Desktop's engine check (all the card data loaded, before every Play) 4.4 s, then the server 5 s (0.4 s on Linux; 0.8 s
  started alone on the same VM): half of the 10 s, so a slower PC or a heavier antivirus went over.
- The first Play after an update: the helper built the added cards' files for 2 min 12 s while the game waited. Every
  Play also rewrote all 1560 cards' pictures (1.7 s on Linux), and building the files took 15.7 s on Linux, 13.6 of it
  drawing the custom NPCs' portraits one after another and 1.5 s decoding every card name again for each added card.

Fixed in v0.1.33: the server is waited for while it runs (90 s for one that hangs, CANCEL stops it, a failure quotes its
last lines); the engine check runs once per engine; the NPCs are drawn on every core and the names decoded once (3.7 s);
a later start writes nothing (0.05 s); identical files are written once and hard-linked (313 MB → 128 MB); Desktop builds
the files after its start-up check (PREPARING…, from the server's own list: `yo3_server::added_cards_offline`); and a
review of every fixed limit on the start path raised the ones a slow PC could reach (the features table lists them).
On the VM afterwards: PREPARING… 33.6 s once, then Play to a resumed game in 21 s with the server ready in 5.7 s.

## 2026-12-01 — Tag duels against the computer, phase 1: the Tag Duel Hall (#97)

Issue #97 asked for tag duels. The client knows one duelist per side, but the rules engine (EDOPro) plays tag duels, so the
question was what the client can be made to show. Phase 1 plays them against the computer.

The engine loads each team's partner as its `duelist 1`; the core swaps a team at its turns after its first, and the server
turns MSG_TAG_SWAP into the commands the client already has: the hand back onto the Deck, the partner's Deck and Extra
Deck as card table entries with pile counts (1023, first sent here), DeckReset, the partner's hand drawn. A marker of our
own, `0x5F2`, tells the connection DLL to put the partner's face on the side's duel portrait and their name in its name
bar, with a strip under each portrait showing who waits, in the game's look. The leader plays its team's first turn (the
side going second starts with the partner's cards in play). The duel check models the swap; the seeded tag duels of `tests/tag_duel.rs` pass it.

The owner wanted it in the game's UI, not a command: a ninth hexagon at the map's top right, the Tag Duel Hall, drawn from
the map's own tile art and cut to the tile's opening, opens a team screen after the owner's sketch (Tag Force: a character
and a deck per seat). It is built from the game's movies on the player's machine (nothing of Konami's is committed): the
duel's versus screen as the stage, its portrait frames and name and deck plates for the four seats, Kaiba Corporation's
character list as the picker, rising for the seat clicked ("1st opponent"). A computer's deck plate opens the game's own
Select Deck with that character's three decks and their cards, the card under the pointer in the game's card window, under
"<Name>'s Deck". The boxes show the portraits the duel shows. Duel saves the team (kept in `server.db`) and goes to Kaiba
Corporation, where the host's greeting is skipped, the leader is picked as a click would, and the opposing partner's 3D
model stands a step behind the leader's: a second model the DLL makes as the scene makes its own. Then the game's own Start
Duel?, Select Deck and janken. The fourteen game characters whose Kaiba Corporation portrait is "coming soon" now show the
doll's. A preview (Ruffle in headless Chrome) shows a screen without starting the game; the team screen has a layout for
the 1024×600 frame. Checked live at 1024×768 and 1024×600 on the headless client.

Left for later ([release plan](https://github.com/usersina/yo3-revival/issues?q=is%3Aissue%20is%3Aopen%20label%3Aepic)): phase 2, the Tag Force swap where hand and Decks slide away; tag duels
between players.

Afterwards: the partners' Decks now take their side's uid parity (#99; `tests/tag_duel.rs` caught half a partner's cards
entering on the other side). The black block over the duel cockpit's top-left, seen at some duel starts while the cut-ins
were being debugged and first put down to main, came from those debugging builds: none in 25 starts (plain and tag duels,
measured on each frame) with the finished DLL.

## 2026-11-30 — Debug duels, and the chat's word filter off

Issue #104's first slice. A command typed mid-duel can't be pushed into a waiting engine without putting the bot's copies
and the recordings out of step (they replay a duel from its answers), so the player gets a hidden power the core lists
among the Main Phase choices, and the server activates it and answers its questions from the command: everything stays
an answer. Any card can be made (`Duel.CreateToken` with its code); the client takes it as a token, from its own uid range
and, for the hand and piles, from an empty field slot (the client counts a move's source pile down). Live, the first
`!dev place blue-eyes white dragon` arrived as "****on": the game stars listed words even inside others, so the
connection DLL turns that filter off.

## 2026-11-30 — The issue board, reproduced with debug duels and fixed

With the debug duels, every open bug report was tried live. Three reproduced and were fixed: #99 (a card's owner is its
uid's parity in the client, which Konami's logs confirm, and ours ran across both decks), #98 (a card's several effects in
the card list as identical pictures; now the Select dialog with each effect's text) and #103 (the bot summoned a Malefic to
its destruction). #100/#101 were found in the code: the server never kept or sent the protector a player picked (the
client takes the opponent's from a push, `0x1982`, the server had never sent), nor a replay's flags. #102's two cards were
added. #88, #78 and #89 did not reproduce. The `!dev` path also skipped the duel check, which then switched itself off.

## 2026-11-30 — One file per NPC, with schemas

`engine/added/npcs.json` had grown to 560 KB with 59 NPCs. It is now one file per NPC, `engine/added/npcs/custom/25-dartz.json`
and `engine/added/npcs/game/01-seto-kaiba.json`, each starting with `$schema` (`engine/added/schemas/`: npc, game-npc,
avatar-items), so an editor completes the fields and marks a mistake. `tools/engine/npcs.py` reads them for every tool and
checks them (standard library only, `task npcs -- check`), and `added-cards.py` refuses a file that fails. The database
stays for what changes while a server runs; the NPCs stay content in git, reviewed as diffs and checked by tests. The
generated `engine/added-cards.json` came out byte-identical.

## 2026-11-30 — Every opponent has an ace and a trump card

Mapping the cut-ins showed a gap in our server: no NPC, the game's or ours, had an `ace_monster` or `trump_card`, so Kaiba's
Blue-Eyes attacked with the plain "Take this!" and the ace and trump-card sets never played. The client reads both from the
duelist's PlayerData, which for an NPC is its `0x2711` roster item, and compares **card rows** (the Konami id's first CARD_Prop
row, `0x5371A0`): the first try with Konami ids played nothing. `engine/added/npcs.json` now names an `ace` and `trump` for all
59 NPCs (each in one of its decks, a test checks), the roster sends them; live, Kaiba's Blue-Eyes attack played "Go! Blue-Eyes
White Dragon!! … Burst Stream of Destruction!!".

## 2026-11-30 — Which cut-in plays which animation

The owner asked whether characters' special moves (an ace monster's summon, a finishing attack) were mapped. They weren't: the
docs said which of a set's three variants played was the game's choice. Read from the client and checked live: each duel moment
picks one of 23 motions (`0x505350`: a Normal, Special or Flip Summon each have their own, the ace monster's summon another, a
direct attack, the finishing blow, the trump card's activation, damage by how much), and the variant is how the duel stands for
that duelist (3,000 LP ahead or behind, `0x5040F0`); how often the animated cut-in plays depends on the moment (the finishing blow
every time, a draw every 8th). So a character's own gesture for its ace is a layer on `summon_3*`. Seto Kaiba's turn live: his
draw, summon, effect and "Take this!" on a direct attack. Our characters have no ace or trump card for the client yet (open).

## 2026-11-30 — The doll's shirt fitted, and its joints measured

The owner found the doll clunky: broken hands, arms that move unrealistically, clipping. In the game's own cut-in cameras the
arms flattened into ribbons where the game turns them furthest (98 degrees at the shoulder, 134 at the elbow), the armpit
opened, and the janken hands' straight wrist cut showed as a kink. A mannequin with ball joints was built and fixed the arms in
every set, but cutting the decimated body into closed pieces cost more than it was worth (the thighs share faces where they
touch), so the smooth body stays and better weights are the cheaper next step. Kept from it: the shirt now ends straight
across the hips instead of at the crotch (`doll-shirt-fit.blender.py`, which read as a leotard), and a clipping measure
(`clipping.blender.py`: 11 of 53 sets put a hand or forearm 0.8 or more into the torso; none of the hand-to-face gestures
does).

## 2026-11-30 — Motion of your own: layers on the game's, in Blender and in the game

The owner asked what rigging would take. The client turned out to need little: it plays per-joint keys by set number and
looks up only five joint names. What was missing was ours: the converter dropped every key on the donor's own bones, so a
designer could animate wings and capes but not an arm. Copying the game's keys into a part would have put Konami's motion in
the repository, so an action of the designer's is a **layer**: in Blender it plays above the set's game action with Combine
blending, keys going into it as the change from the game's pose; the part carries only that change; and the figure builder
(`rigs::layer`) puts it on the donor's keys on the player's machine, the same way: a turn in the joint's own axes at bind
after its keys, a position change in its parent's. A unit test holds the builder to Blender's sum on a joint bound turned
(as the GX bodies bind theirs), with `all` and a set's own action stacked. One rule now for every bone: on the body, on top
of the game's keys; on cape and hair joints, on top of the swing, which is baked from the changed body; on new bones, from
rest (so the example wings now open on top of their flap). Blender's motion export gives the game's motion under the layers.

The first Compare with game on a test layer (the doll's right arm raised in a summon) showed Blender right and the game
unchanged: Blender's glTF exporter writes no action for a rig without animation data, which a fresh file's rig is. The export
now creates it and exports the file's own actions only (the game's 53 sets had been sampled into every export for nothing).
Then the doll as Sartorius with the arm raised 70 degrees and the hips 4 forward in `summon_00c` and a nod in every set
matched within 0.02 to 0.25%; the comparison's shots include each layered set by default. The panel's Edit this set / Edit
every set / Done pose the rig over the game view with its bones as sticks in front.

## 2026-11-29 — The game view: Blender shows what the game shows, and proves it

The face work on Dartz kept going round: scratch scripts reshaped and repainted the face, the game's renderer judged it, and
what the owner liked was lost on the way. The owner asked for one flow instead: open the .blend and see the character exactly
as the game shows it, edit everything there, and one export that makes the game match.

`tools/models/gameview.py` (`task models:open`) gives the file the game's look, size and cameras, Model, Picker and Cut-in
views, the duel faces, 2D painting of the face pictures beside the model, and a YO3 panel with Check, Compare with game and
Export to game. `tools/models/match.py` (`task models:match`, and the last step of `task models:character`) renders the same
shots in Blender and with the launcher's renderer and compares them within a pixel. Its first runs on Dartz found three
differences, each fixed: the janken hands all showing in Blender (the switching reset them), the starter's reference hand
showing through Dartz's own, and back faces (the client culls them, the launcher's renderer did not; `render::Shot::cull`,
used by the comparison). What is left is a width other than 1.0: the game widens the skeleton before posing it, so Blender's
widened posed figure is a few pixels off at a far limb; the check warns and the guide says to model the build in the mesh.
At width 1.0 every shot matches within 0.4%. Dartz's working file is back to the designer's version the owner preferred.

## 2026-11-29 — Start a character file from anything: the doll, a model of yours, or the game's own

To see quickly how a character looks and start one, `task models:new` now starts a character file from any of the game's 25
characters as well as the doll or an earlier model, each opening in the game view and matching the game. Starting from the
game's Pegasus showed where the tools had assumed our own models: his face mesh is partly weighted to the neck (sorted by
where most weight sits now), his janken hands use `L_hand_exp` (the hands rule accepts it), and his own sleeves sit 2.2 off
the arm line measured on the avatar body (a rule the game's own mesh breaks is a warning). The comparison then found the
rest: the doll's file had no disk or cards while the game puts the body's in its hands (every file carries them as
references now, the disk's own cards going with the disk as the game takes them away), and the launcher's renderer read
pictures texel by texel where the client filters them with mipmaps (its comparison mode now filters too). A file holding the
game's meshes installs nothing: they are Konami's.

## 2026-11-29 — The character file: Blender as the source of truth

Dartz's new model (a CC BY 4.0 Sketchfab mesh the owner reworked in Blender) went into the game and broke in four ways, each
traced to a rule the game keeps and the model did not:

- **Two pairs of hands.** The game's bodies have no hands: six janken meshes (`opt11_goo_L`...) are shown and hidden at
  the wrists, and the cards are placed for them. The model's own hands showed beside them.
- **Arms stretched into tubes.** The shoulder's top was weighted a quarter to the neck and had no `shoulder`/
  `shoulder_exp` weight, so a raised arm left it behind; the cuff on `L_hand` from mid-forearm twisted with each gesture.
- **Eyes dragged into slits.** The painted face was weighted to the eye and lid joints, which the animations turn and blink.
- **Hands out of the cuff's rim.** The forearm sagged 4 units below the game's arm line (139.8 high, 1.5 deep).

Rather than fix them silently at export, the owner chose Blender as the source of truth: a character is one file with fixed
collections, names and properties (`tools/models/charspec.py`, [the character file](3d/character-file.md)),
checked inside Blender and by `task models:character`, which changes nothing in the design. Each fault is a rule with a fix,
and `tools/models/helpers.blender.py` holds opt-in steps for a model made elsewhere. A first automatic version (cut, cap,
re-weight and doll hands at export) was dropped: its caps painted noise and skin inside the cuffs, odd defaults the
designer could not see in Blender.

Then the motion: so a designer sees every pose before exporting, the starter carries the game's 53 animation sets as Blender
actions, written by the preview's own code (`render::skin_matrices`) rather than a second decoder, with each set's cut-in
camera and the janken hands' visibility keys. Two traps on the way: Blender does not animate a camera's `angle_y` (the
focal length is keyed instead), and the preview had ignored the visibility keys, drawing all three hand shapes at once in
the cut-ins and none in the picker, which made a fist that the game showed look missing.

Last, one file per character to work in: `task models:new` copies the starter, fills in the character's properties and
puts the doll in (body and hands, read back from the committed `doll.mdl`), or brings an earlier model in with `--from`.
Two rules were loosened by the doll, which works in the game: a bare forearm may overlap the hand's base by 2 units, and
only an open end wider than the hand (7 units) must be closed. Dartz's file was made from the owner's model (modelled in
Blender with a Sketchfab model as a reference) after the helpers, and passes every rule.

Then the game's own characters in Blender (`task models:game`), after a designer, and then this session, made Dartz's face
worse by reshaping its geometry under the paint: on a painted face the features and shade planes are in the picture, and
moving the vertices drags them (a narrowed cheek showed a shade plane as a dark band). Rendered beside Yami Yugi and
Pegasus on the same renderer, the game's faces showed what to follow instead: a head split into face, eyes, mouth and
teeth meshes, one flat skin tone with a single hard shade, a thin nose line, ink-lined hair. The face was put back as it
was. Importing Pegasus also found a motion bug: joints the composed figure's meshes are not weighted to took their stored
frames' inverse as their bind, and his sleeves on `L_hand_exp` stretched.

## 2026-11-29 — Release CI back on the home runner, built once and tested once

The v0.1.28 release run was cancelled at its two-hour limit, still in its debug tests, on GitHub's 4-vCPU runner (v0.1.27's
had taken about 1h55: debug tests 58 min, a second, debug run against the shipped engine 22, bundles 12, a release smoke
run 9, browser contracts 9). Every job is back on `[self-hosted, home]`, and the release job builds once in release
(bundles first) and runs the workspace's tests once against the bundle's engine with every added card's smoke test
(`test-shipped.sh --workspace --release`, `YO3_SMOKE=all`); the browser contracts use the same build. Measured where the
time went: an engine start with the anime versions on took 0.86 s, a quadratic scan in `Cards::open_with` (now an index:
0.1 s), and each scenario with cards on the field started a second engine (now its own answers): the ~2,300 scenario
tests were 76% of the run. The per-card fuzz and the added cards' smoke test are eight tests each. The runner's Cargo
cache keeps each of our crates' newest build (the engine's C/C++ core with it). On the development machine the whole
suite in release went from 39.8 minutes (16,070 CPU-seconds) to 8.7 (4,694), every test passing both times. Not yet run
on the runner itself. sccache was considered and left out: the runner keeps its target directory, and our crates miss
any cache. `Cargo.toml` optimises `yo3-engine` and `serde_json` in dev builds too (local debug runs). Then the test build
after the bundles' still recompiled 58 crates (in a fresh target directory): dev-dependency features (`tokio`'s
`test-util`, `getrandom`'s `std` and `regex-syntax`'s Unicode through `proptest`) changed shared dependencies.
Declared in every build, 24 (our crates' test builds and test-only dependencies), the test build 6m47 to 5m37.

## 2026-11-20 · Staff MFA and a restore rehearsal on the hosted server

- #43 closed: on the hosted server staff MFA is required (no `--staff-mfa` override); behind nginx every staff API
  answers 401 without a session, a foreign origin 403, public backup download is off (404), the security headers and
  certificate are in place, and the owner signs in with an authenticator.
- #47: the newest hourly backup of the live server, copied off without its private key (matching SHA-256), restored with
  v0.1.6's `restore latest` into a scratch folder: integrity ok, the same row counts in all 9 tables, the accounts command
  reads it, and a scratch server booted from it cleanly. The copies were deleted. Load with real clients is still open.

## 2026-11-21 — Special Packs, event titles and normal ways to the missing cards and recipes (#18, #19)

- **Research (client files only):** the 82 files of `data/pack/` are the 75 booster packs, the Trade Card pools 264-268,
  the card list 232 and the rental pool 10000: no Special Pack has a file of its contents, although the client has about 70
  of their pictures (`data/img/pack/EV_*`, `EX_*`, `PST-*`, `PTM-*`). The title lines of `yo3pbininfo.bin` state their own
  numbers (GUNSLINGER "3 win streak", SUPER 7, ULTRA 10, ULTIMATE 15; TRIALIST 3 wins, ULTRA 10, ULTIMATE 30; EVOLUTION
  "collected 30 stars", SUPER 100, ULTRA 300, ULTIMATE 500), which replaced the guessed 3/5/10/20 and 5/10/20/30. The exchange
  list can only name a pack file (the client expands it into its rows), so the extra pool is file 232. The 132 NPC deck
  recipes are 75 of the 25 selectable NPCs (ids 120-194), plus 57 of NPC ids 0-52 and 195-197 the roster doesn't list.
- **Built:** a Special Pack for each win of an official event (cap 10 an event), the event titles (counters in
  `Player::counters`, the CHAMPION titles at the end of an event), the first win against an NPC giving its deck's recipe,
  the 22 theme decks and 2 other starters on the structure deck shelf, another artwork as a rare pull from packs and the
  Special Pack, and pool 232 on Blister's list. `prizes.rs` holds the data from the client's files, `prizes_contract.rs` and
  `prizes_data.rs` the contracts.
- **Live (scratch server, two headless clients, 2026-11-21):** an Anniversary Trial with one player leaving mid-duel gave the
  other the result screen, the chat line "You earned the title THE ANNIVERSARIAN!", a Special Pack present (opened in the
  Stadium: Z-ONE NEW! among five cards, the trunk after it), Avatar Settings' Title list with the title, and 6 Tournament
  Points on My Profile. Blister's list ended with file 232's cards and a trade of Dice Try! worked. With
  `YO3_ALT_ART_ODDS=1` nine Pack 2 presents held other artworks (rows 4498 and 4499). **Theme decks on the shelf failed:**
  the STRUCTURE DECK tab drew them as empty, unclickable slots between the real boxes (no box art), so they are sold by the
  chat command `recipes` instead (bought ADVENT OF THE EMPERORS: its 40 cards as a present, the recipe on Load Deck's
  Official tab). A win against an NPC (for its recipe) was not reached by hand; the contract test covers it. Two clients on
  one PC are "linked accounts": the first duel counted nothing until `set linked-accounts off`.
- **Guesses** (roadmap): the Special Pack's contents, tiers and cap, the artwork odds (1 in 20), the theme decks' price, the
  champion rule and THE ANNIVERSARIAN's win.

## 2026-11-28 — The duel bot's brains and deck knowledge

- [x] One interface for every way the bot decides (`bot/brain.rs`: `search`, `rules`, `placeholder`); one placeholder
      CPU for the server's duel check and the engine (`yo3_ocg::placeholder`); every NPC's style as one record of
      `crates/yo3-server/src/npc_characters.json` (numbers, skills, brain, plan, a note on how it was measured).
- [x] Deck knowledge (`bot/knowledge.rs`): bosses and the pieces that bring them out, read from the cards' scripts
      (named codes, `CARD_*`, archetypes) and a character's `plan`, counted by the score (`boss` 800, `piece` 250); the
      copies Special Summon bosses and activate pieces first; attacks into unknown Set cards lead with the weakest
      useful monster.
- [x] Measured on the same seeds (2026-11-28): the arena against `main`'s bot on the game's decks, 31 won and 29 lost
      of 60 (knowledge alone against none: 21 and 19 of 40); the 558 self-played custom-NPC duels with the hero held to
      the old play: bosses 198 to 260, wins 237 to 237, losses 273 to 277, stalls 48 to 44, slowest answer 3.3 s to
      1.3 s. The new bot as the hero changed nothing measurable (235 wins against 237). The Earthbound decks' Field
      Spell plans changed nothing either (39 bosses with and without, 80 duels) and stay as data. `YO3_NPC_HERO_STYLE`
      and `YO3_NPC_STYLE_EXTRA` hold one side's bot fixed in the self-play.

## 2026-11-27 — The anime's missing cards, anime-only batches 1-34 (#75)

- [x] The anime's missing cards (#75; inventory of 2026-11-25 in the ignored `logs/anime-missing-20261125/`): 358 printed
      ones are added (rows 4848-5205), with scenario tests (`tests/anime_printed_*.rs`). Five that make Tokens the game never had came with their
      Tokens (rows 5206-5216), and the four whose Tokens copy a monster (Spirit Illusion, Natural Selection, Cell Division,
      Reckless Parasite) with theirs (rows 5325-5333, `tests/added_copy_tokens.rs`). The anime-only ones, in 34 deck batches
      (`engine/added/anime-batches.tsv`, `tools/engine/anime-batches.py`): batch 1 (rows 5217-5258, 42 cards), batch 2 (rows
      5259-5296, 38 with 3 Tokens), batch 3 (rows 5297-5324, 28), batch 4 (rows 5334-5366, 33 with 2 Tokens; Rainbow Bridge
      Bifrost (Anime) is the printed Bifrost's anime version, so it isn't added twice), batch 5 (rows 5367-5403, 37 with 2
      Tokens and the vanilla monsters of batches 1-5), batch 6 (rows 5404-5436, 33 with 2 Tokens), batches 7-34 (rows
      5437-6371, about 930 cards with their Tokens: the rest of the three series, Valon's Armor monsters among them, and
      30-34 the cards ProjectIgnis marks Video Game, with Bastion's Magnet Warriors; 12 cards counting Speed Counters were
      dropped before their rows were committed). Each batch tested in tiers ([the rule](added-cards.md#add-a-batch): the
      per-card fuzz, then scenarios for the flagged cards, those the checks point at, signature cards and a random 30% of
      the rest): `tests/anime_only_01.rs` to `anime_only_34.rs`, `anime_fixes.rs`. Batches 7-34 ran in parallel (the fuzz
      one batch at a time, scenario agents about four at once) and found about 50 ProjectIgnis scripts doing less than their
      text or stopping on a Lua error (overrides in `engine/overrides/`), two translator bugs in Cemetery Change's Graveyard
      swap, a Token named by a constant (Volcanic Mine's `TOKEN_BOMB`), a timing the core no longer raises
      (`EVENT_BATTLE_END`), and the anime Scab Scar Knight in place of the video game's. Stand-ins reach past the free ids:
      a printed Xyz, Link or Pendulum Monster's Konami id (the client never shows one) names the added card only.

## 2026-11-27 — Black Brutdrago's crash (#87) and Unlock all cards (#89)

- **#87.** The reporter's materials were Tuned Magician (they wrote "Tuning Magician", a card the game doesn't have), a
  Level 4 Gemini that is a Tuner only while it has its effect, and Evocator Chevalier, both given their effects by Unleash
  Your Power!. On v0.1.19 the server tuned both as non-Tuners, and the game's Synchro animation crashes on sums without
  a Tuner first (0x5165A0). v0.1.26's fix (ecb42b9, a Tuner by its type on the field) already covers it: with that line
  undone, `card_scenarios.rs` `black_brutdrago_from_a_tuned_magician_unleash_your_power_made_a_tuner_issue_87` fails
  with "a Synchro animation with no Tuner tuned"; with it, the test and its going-second twin pass. Live under Wine
  (NPC duel against Seto Kaiba, Kaiba first, `--duel-field` and `--duel-extra`, `--duel-check`): Unleash Your Power!,
  then Black Brutdrago from the Extra Deck with Tuned Magician offered first, the tuning and summon animations, Black
  Brutdrago 3000/2600 on the field; no crash, no drift. (A test build with the line undone also rebuilds
  `target/release/yo3-server`: rebuild before a live check.)
- **#89.** Not reproduced: after `unlock-cards` (15,699 cards for the scratch player) and a fresh start of the game, NPC
  duels against Seto Kaiba (going first) and Yugi Muto (going second, his first turn played with Enemy Controller
  asked of the player) opened and played with the Starter Deck; no warning in the server's log.

## 2026-11-21 — Player website pages and pack contents (#74, #73), anime Ra's text

A player asked to see a pack's cards before buying (#73); #74 asked for the pages behind the game's old website links
to be clearer and to explain failures. Checked in the code first: the helper closed the browser's connection on a
refused sign-in, a game still signing in or an unreachable server, and a timeout was an empty 504; the pages had no
navigation or server name; their links were already relative.

- [x] One layout (`web.rs`): the server's name (`server-name`) and a bar to Home, Leaderboard, Teams, Packs, BP and
      Events on every page. Links are relative at any depth (`../` per directory), so they keep the browser's
      `/session/COOKIE/web/` prefix; a test resolves every link of every page against it. Nothing redirects.
- [x] Packs (#73): `packs` lists the booster packs on sale, `packs/ID` one pack with the shop's description, its cards
      by rarity tier and the odds `shop::open` deals them at; `pack NAME` in the chat lists the same, rarest first. The
      lists come from the same pack files as the shop (`pack_lists`), checked against the game. Pack names were read
      with `as_u32` from a field the pack file stores as text, so `where` said "Booster Pack 1" for the shop's "Pack 1";
      fixed (`Pack::name_id`).
- [x] BP and Events say how points come in (start, duels, prizes, codes, never money) and where events are.
- [x] The helper's own pages (launcher `lib.rs`, `WebFailure`): not signed in (403), still signing in (503), the
      server didn't answer (502), took too long (504), sandboxed like a server's page. The game's own requests still
      end without an answer.
- [x] Two launchers on two scratch servers each showed their own server's name and pages; a stopped server's page
      said it didn't answer (`proxy.rs`).

A player reported anime cards showing the wrong text: The Winged Dragon of Ra and Crush Card Virus.

- [x] Ra: the engine played ProjectIgnis' anime Ra (511600400) but the game showed the normal text. Its text is 2406
      characters and the connection DLL took at most 2048, skipping a longer one (the game copies the text into a
      growing `std::wstring` at each reader of `0x537510`, so nothing of the game's bounds it). Raised to 4096; a test
      holds every anime text under the DLL's limit and the server's `profile::CLIENT_TEXT_CHARS` equal to it. Live
      (headless client, anime profile): `421 texts, 0 lines skipped`, the reveal panel scrolled Ra's whole anime text.
- [x] Crush Card Virus was right: both of the game's rows show the anime text, and a real-core scenario
      (`anime_crush_card_virus_destroys_every_strong_monster_in_the_deck`) destroyed all 40 Warwolves of the opponent's
      field, hand and Deck (the game's card: 6). Only the artwork's printed text box is the game's, until the player
      gets the anime pictures. EDOPro 41.0.2's own files hold the same text and script.
- [x] Deck Devastation Virus has no anime version to map: its anime appearance (ZEXAL) has the game's text, and
      ProjectIgnis' "Deck Destruction Virus" (511001119) is a different card from the Pyramid of Light film. A sweep of
      the client's cards with no reviewed entry against ProjectIgnis' anime cards found no other missed counterpart
      (no same-named anime version; the renamed candidates were different cards).
- [x] One table for every card (`engine/anime/cards.tsv`, the owner's choice): a row per card of the game (4,771 Konami
      ids) with its name, the EDOPro passcode the engine plays (checked against `card-ids.json`), an optional `anime_id`
      (the EDOPro passcode of its anime version), a status and a note. It replaces `research.tsv` (the 418 reviewed
      cards) and `retained.tsv`, so a card nobody reviewed can't hide: `card_profile.rs` fails on a game card without a
      row. One anime_id per card: where the anime had several versions (Crush Card Virus), it is the one ProjectIgnis
      scripts. A card whose anime version is the game's own (Deck Devastation Virus) has no anime_id and a note.
- [x] An `[Anime]` first line on every anime card's text (`profile::ANIME_TAG`, the owner's wording), so players see which
      cards play as their anime versions; a single `\n` (the game draws `\r\n` as a blank line). Live: the reveal panel
      showed "[Anime]" above Crush Card Virus's anime text.
- [x] `anime-map.py --card NAME` (one card's row, decision, script and text), `--compare EDOPRO_APP` (375 anime cards
      the same as EDOPro 41.0.2, 37 with another script or text, the rest our own records) and `--candidates` (none;
      Action Cards and Skills are not anime versions), tested in `test_anime_map.py`.
- [x] Synchro Tuners are Tuners (found by a co-worker's review of adding a card): `Card::tuner()` and the profile's
      Tuner list counted client kinds 15 and 16 only, so Formula Synchron (kind 19, the game's one Synchro Tuner) was
      not a Tuner to the server. A Synchro Summon with it as a material would order it among the non-Tuners and send
      no tuning flag, the shape that crashed the game's Synchro animation before (protocol, "Synchro"). The duel check
      and scenarios take Tuners from the engine, so they never saw it. Now `yo3_data::tuner_kind` (15, 16, 19) serves
      both; `card_data.rs` compares the server's Tuner set with the engine's for every card, with and without the
      anime profile (it failed on Formula Synchron alone before the fix). Not run live: no deck in the game reaches a
      Synchro Summon with Formula Synchron as a material without building one.
- [x] #76 (a player): `where malefic world` said "no normal route", but the Special Pack an Official Event win earns gives
      it (and Malefic Paradox Dragon). `where`'s places never listed the Special Pack. `player_card_sources` adds it;
      `prizes_data.rs` checks those two name it and that every card of the game but the five that stay out has a place.
      Every Malefic card is already in the game: nothing needs adding.
- [x] A player's report: after Soul Exchange (anime on) the Tribute list showed the opponent's face-up monster as a card
      back, though the Tribute worked. MSG_SELECT_TRIBUTE has no position (the other card prompts do), a field card
      without one read as face down, and the opponent's face-down cards are hidden. The engine program now adds each
      field card's position to the prompt (`session.rs` `add_tribute_positions`); `anime_cards.rs`
      `a_tribute_of_the_opponents_face_up_monster_shows_its_face` failed before. (The Node sidecar that
      `tools/engine/parity.py` compares against has no such field.)

## 2026-11-21 — Problem reports: a broken game's logs go to the host

Players' reports on GitHub came without logs: the form can't require an attachment, and Desktop's two ways to send them
asked for a GitHub sign-in (the gist publish path) or a ZIP dragged into the form. Now the launcher sends them to the
server it plays on, TLS operation 7, under the game's session (`problems.rs`).

- **The helper** (Play and direct start, Desktop and Scripts) reads the end of its session log when the game ends,
  before it signs out. A relay error, the server going quiet, the game's own network errors (the DLL's EasyMultiPlay
  lines, #65) or an exit with an error sends up to 768 KB of it, deflated. A normal quit sends nothing (checked live:
  the DLL logs the front connection's close, and no network error).
- **Report a problem**, signed in on Multiplayer, sends the app's and the latest game's logs and gets a report ID for
  the GitHub form, with the IDs the helper got for recent games. Without a session (Singleplayer, or turned off) it
  saves the ZIP as before. The GitHub sign-in and gist path (`github_report`, `bug_publish`, `bug_evidence`,
  `github_credentials`) is removed.
- **The server** files each report under the account with its own lines about it from the 15 minutes before, and each
  game connection's end now names what it carried and its last messages each way (`net::Trail`). 20 a day per
  account, 30 days, 2,000 reports or 256 MB; `problem-reports` setting. `problem-reports`, `problem-report ID` and the
  dashboard's Problem reports page read them.
- **Players' choice:** Setup's Ready step has a tick, on by default, and Settings → Advanced a switch. It writes
  `profiles/problem-reports.off`, which direct start's helper also reads; Play passes `--no-problem-reports` as well.

**v0.1.10's deployment failed** and rolled back by itself: the new dashboard route's nginx regex held `{1,16}`, and nginx
ends an unquoted location regex at a brace (pcre2 "missing closing parenthesis"), so the dashboard stayed unhealthy.
`test_stack.py` (real images, not in CI's check list) would have caught it. v0.1.11 uses `+`, `test_config.py` now
refuses a brace in an unquoted location regex, and the template was checked with `nginx -t` in the dashboard image.

Live (headless client on a scratch server): a QUIT from the title sent nothing; the game killed on the map sent
`game-error` report `R-A1SW-WVXS`, and `problem-report` showed the account, the summary, the server's lines (with the
new end-of-connection line) and 67 KB of the game's log.

## 2026-11-21 — Network review: whole frames to the game, and its disconnect reasons logged (#65)

The shop still disconnected some players. #65's two log sets were read again: the second game was connected to the
player's own server on the same PC, so no internet was involved, and the game exited normally afterwards (the DLL's
buffered "connection mod loaded" was flushed at exit): the game was alive and dropped its own connection. Its trace
stopped after the rental offer, the reply before the shop's avatar items, the largest reply of a session (59,676 bytes,
packet log; protectors 35,886, the pack shelves 13,378, the trunk 9,713).

The client's receive path (`0x535190`, now in client internals) takes a frame only once a `MSG_PEEK` returns all of it,
and Microsoft's KB 192599 warns that peeking for a complete message on Winsock "might never succeed". TLS hands the
helper a reply in 16 KiB records, and the helper wrote each one to the game as it came. The silent failure paths
(a read short of its peek, a select error) log only through the game's EasyMultiPlayWriteLog, which our DLL had made a
do-nothing stub. Not reproduced: the shop works under Wine and on the Windows 11 VM.

Changes: the helper writes each server frame to the game in one write, with a 2 MiB send buffer on its side; the DLL
gives the game's front and duel sockets a 2 MiB receive buffer before they connect; the DLL writes the game's own network
messages and each close of its front or duel connection (unread bytes, last error, callers by a stack scan) to the session
log; the server leaves out a frame past the client's 1 MiB buffer with an error instead of losing the player's
connection; and only discovery takes the hub lock in the TLS handshake (a sign-in, ticket or game connection waited
behind a busy hub). Live (headless client, scratch server): the shop and its avatar items through the framed relay; the
server stopped under the game logged `recv_nonblock 2067` and the close with callers `0x534dc5 0x4f78c6 0x401e95`.

Load, the protocol monkey's soak at twice the beta's peak (100 password players with their own launcher proxy, which
now frames, 40 fuzzing connections, 30 duel pairs, 300 s): 2,496,478 messages, 0 failures, 558 duels to a result,
canary p50 210 ms, p99 633 ms, max 1.3 s; server peak 293 MB and 543 descriptors, back to 18 after; a restart on the
run's data came up. A read-only review of the launcher's other paths (server list, account requests, liveness) found
nothing severe; its medium findings (a register whose reply is lost loses the recovery code, a failing account request
waits up to about 40 s, one dropped probe marks a server Offline, a relayed page with no read timeout) were fixed the
same day: a sign-up sent again within 15 minutes with the same password gets a new recovery code (the account keeps when
a player's own sign-up made it, `registered`), an account request has one 12 s deadline with its probes, a status probe
that fails within 2 s is tried once more after 300 ms, and a relayed answer has 30 s once connected (a page gets a 504).

## 2026-11-21 — The Championship (#17)

- **What was read first** (issue #17, the client): the setup queue, `0x32FB`'s Championship fields, the draw pushes and the
  Final's 16 seats. **What the live run corrected:** (1) the setup stops at `0x32FB.status` 0 before joining, so the entry
  window must report 1 and opening the lobby (`0x1784`) is the entry, the client having no other way in; (2) the Final's
  `total_round` is the round's number while the banners take the round's name; (3) `duelData.event_type` 10 / `official` 1
  crashed the client at the end of the first duel (the lobby sets mode 6 and BGM `0x22` itself); (4) a seat whose player
  went offline is drawn blank unless its avatar is kept; (5) Duel Log's past-Championship viewer crashed on an empty
  `0x19C9`; (6) a player leaving the janken ended the round with both out.
- **Built:** a host-scheduled Championship (`create-championship`, the dashboard's Championship page), the entry draw
  (16 of the entrants, the rest told), the 16-seat knockout with byes spread, the Y.O.C. titles, BP prizes, the record
  for Duel Log. Contract tests: `championship_contract.rs`, `championship_admin_contract.rs`, `dashboard_contract.rs`.
- **Live (scratch server, two headless clients, byes):** the map's Tournament tile showed the banner, "Tournament coming
  up", Duelist 0/2 and the TIME countdown; "Selecting players for entry..." and the "unable to enter" dialog (lots 0, 2, 3, 4)
  and "made it into the PRELIMINARY ROUND" (lot 1); with two entrants the Final block showed both seats and block A one
  player with the advance lines of three byes and seven empty seats; "Match-ups coming up" with the countdown, Select
  Deck, the janken, a duel (a clock loss and a disconnection ended it), "Tournament Completed" with the MC's winner speech;
  Avatar Settings listed the five titles; Duel Log's "YOC FINAL TOURNAMENT DUEL LOGS" listed the Championships. The
  Windows VM and more than two players were not tried (a third entrant needs a protocol client).
- **Guesses:** the roadmap's guesses table (the delays, the seasons' cycle, the titles' timing, the prizes).

## 2026-11-20 — The Ultimate Match against the computer (#18)

- **What the client says:** one text, 15261: "PvP or PvCPU Match Duel event. Special Pack unlocked according to the number
  of collected Stars" (the other kinds' texts say "PvP"). Nothing in the client tells when the computer plays, which NPC
  or how many duels make a match; the scenes' code only joins the lobby and sends Participate.
- **Built:** an Ultimate Match entrant nobody of the event pairs with within the live setting `ultimate-cpu-wait` (30 s,
  0 turns it off) gets the match push `0x1978` with a random NPC of the client's roster (a deck from its own presets);
  Select Deck then brings the NPC to the duel connection, which plays it with the bot like any NPC duel. The result
  counts as the event's match (a win is a star), pays BP like an NPC duel, and touches no player record, ranking or
  Tournament Points beyond the event's own.
- **Live (scratch server, wait 5 s, one headless client):** Ready showed "Auto-Match Searching", then "Starting Duel / Single
  Mode", Select Deck, the janken and a duel against Hell Kaiser with his chat lines; the bot won, the result screen showed
  the Score row, the end push carried `score_1001` 0, and the client queued again and got the next computer by itself.
  The opponent's picture is missing on the janken screen (the NPC's record carries no avatar).
- **Guesses:** the wait, the random NPC and one duel for the match are ours ([guesses](guesses.md#open-questions-and-guesses-revisit)).

## 2026-11-19 — Official Events (the Stadium) and the real leaderboard (#18, #16)

Built beside the other sweep tracks (branch `next/events`).

- **Official Events** (#18): the Stadium's list (`0x177B`), lobby (`0x1780`), entry (`0x1785` with `join_id`, `server_id`,
  `event_score` and the echoed `event_id`), Participate (`0x1798`, only entrants of one event are paired, the kind
  decides single or match) and the score in the duel's end push (`score_<player_id>`), all in `official.rs`, with
  admin operations, commands and a dashboard Events page; BP prizes by D-Mail; Tournament Points on My Profile. Details:
  [protocol](protocol.md#official-events-the-stadium-officialeventscene-0x4b0110-18-officialrs).
- **Found live:** `event_start` and `event_end` are text times (`0x4AB490` parses `%d-%d-%d %d:%d:%d`, then mktime and
  localtime), not epoch numbers: the issue's reading made the Stadium crash at `0x4B0E2F` (a null from localtime).
  After the fix the list showed the times in the player's zone, the lobby counted both participants, Ready paired them,
  and the client queues itself again after every duel (as the original's continuous matching), so the lobby's Participate
  is re-sent with a fresh `join_id`.
- **Leaderboard and team ranking** (#16): the pages behind Main Menu's Leaderboard are filled from real records
  (`ranking.rs`, `web.rs`).
- Open: Special Pack prizes, Ultimate Match against the computer, the event titles, the original's thresholds.

## 2026-11-19 — Issue sweep: surrender, chat commands, foreign programs, staff MFA (#57, #52, #51, #63, #58, #55, #44, #68, #43, #38, #16)

Built in four parallel tracks, merged, then checked together.

- **Duels.** Surrender (#57) from the Deck pile's menu, from the fifth turn, with the original's texts. Natively on
  Windows 11: "You may surrender starting from the 5th turn." on turn 2, then turn 6, Yes, LP 0, the loss counted.
  The 19 undecided engine messages (#52) are shown or ignored with evidence; the Deck shuffle animation plays on
  Windows 11. The per-Type attack effect (#51) is the client's damage/destroy effect, already driven by the data we
  send; documented. The Extra Deck lights only when a summon from it is possible (#16).
- **Chat commands.** The game refuses unknown `/` words itself, but `/p NAME` whispers reach the server, so the server
  answers whispers to "Server": `banlist` (#63: per account, sent at the next login, Select Deck and Auto Duel
  follow it; staff override on the dashboard), `draw5` (#58), `where` (#55), `report` (#44: stored, rate-limited,
  handled on the dashboard's Reports page). Hosts set the shop's prices as live settings (#16). Live on the headless
  client (merged build): `draw5`, `where Kuriboh`, `banlist`; after `banlist unlimited` and a re-login the login
  carried `regulation_id` 3 and the official "Attack of the Ancients" deck reached the janken against Kaiba.
- **Foreign programs (#68, slices 1–3).** The connection DLL lists foreign modules, already-hooked network functions
  and Winsock providers; PLAY shows a dialog with Move it aside, Continue anyway, and stops only for a hijacked
  connection. Windows 11 with a harmless test file in the protected game folder found two bugs, both fixed: the
  summary claimed Windows starts a file the game never loaded, and Move it aside failed with a raw "os error 5". It
  now asks for permission as direct start's Allow does; declining, permitting, and Put back were checked natively.
  Slice 4 (a host's "clean game" setting) is a follow-up issue. `yo3.exe` opened directly uses the last PLAY's
  resolution (#16).
- **Staff MFA (#43).** TOTP with sealed seeds, recovery codes, step-up for sensitive actions, revocation, a local
  reset command. The merged browser suite exhausted the test server's sign-in throttle (every spec signs in from one
  address): the disposable dev server now allows larger bursts; production limits are unchanged.
- **Windows download (#38).** v0.1.3 downloaded through Edge, extracted and started on Windows 11: no Edge or
  Defender warning, SmartScreen's "Unknown publisher" with Run anyway, nothing more at PLAY (`docs/antivirus.md`).
- **Checks.** `tools/check.py` reinstalls dashboard packages when `package-lock.json` changed since the last install
  (a merge brought a new dependency the old `node_modules` lacked).

Validation: every CI group (lint, py, docs, rust: 1,336 tests, dashboard, e2e and the MFA browser suite), the local
`mod` group, the Docker image, runtime and stack tests on images built from the merge, the Wine checks above and the
Windows 11 round. Not covered: MFA behind the real VPS nginx, and the final wording of the foreign-file dialog's title and Put back
messages on Windows (unit-tested).

## 2026-11-19 — Card search ignores case; effect coverage and scenario tests (#54, #67)

**#54.** The card search runs in the client, not the server: Edit Deck's Search Text and Blister's trade and rental
lists filter the list shown with a case-sensitive `wcsstr` (`0x416C10`). "red" found nothing; a second search
looked only inside the first one's results, so after a search with no result every search found 0 until Reset, which
read as "unreliable". The connection DLL now gives that matcher a case-blind comparison (`tools/mod/card-search.h`);
the narrowing stays, as the original's, and the playing guide explains Reset. Checked with the new UI scenario
(`tools/client/scenarios/card-search.scn`: failed on the old DLL, passed on the new one) and natively on Windows 11:
"dragon" in Edit Deck, "aqua" in Blister's Trade Card list.

**#67.** The duel check now records each card's chain links (activated, resolved, resolved with a visible result,
negated); `tools/engine/coverage.py` reports them. Of the 85 effect cards in its pool over 240 duels, 5 never
activated (Jinzo, Spirit Reaper, Goyo Guardian, Gorz, Zubaba Knight). `duelcheck::scenario` plays a planned duel
through the real core with both seats' client models checked every step; Junk Warrior's tests moved onto it, and
`tests/card_scenarios.rs` covers Spirit Reaper, Goyo Guardian, Gagaga Magician and Mirror Force. On the game's own
screen (headless client, NPC duel against Joey Wheeler, `--duel-check`) Junk Warrior showed 3300/1500: its 2300, a
Quillbolt Hedgehog's 800 and Sogen's 200, with no duel check error.

**Checks.** `tools/check.py mod` (`task check:mod`) runs the connection DLL's Wine tests, which CI can't. Its first run
found `test-direct.sh` stale since launchers became versioned (`cdfa4a5`): its raw account requests named no launcher
version and were refused; they now send the helper's.

Validation: every group CI's release job runs (lint, py, docs, rust, dashboard, e2e; actionlint not installed
locally) and the local `mod` group passed.

## 2026-11-20 — Preset-deck scenarios, paged effect choices and lasting-effect markers (#67, #16)

**#67.** `task check:decks` (564 duels, 162 decks, 1,323 effect cards) listed 652 cards never activated. Most of them
work without a chain link (continuous effects, summoning rules: Jinzo, Marshmallon, Bladedge), so the list is a guide,
not a count of untested effects. Of the NPC decks' cards it lists in the most decks, five more got scenario tests,
all passing without a fix: Negate Attack, Dimension Wall, Waboku, D.D. Assailant and Elemental HERO Bladedge (piercing
a Set Spirit Reaper). With the preset-deck report, the scenarios and the native-screen recipe (Development guide,
Effect coverage and scenario tests), #67's "done when" is met.

**#16, more than four effect choices.** They opened as a card list with the choices numbered in the chat window. Worded
options are now asked in the Select dialog a page at a time: three choices and "More choices (page/pages)", the last
page's going back to the first (`Steps::Options`; the duel check's reachability follows the pages). Options with no
words keep the card list.

**#16, the other markers.** The core sends no message for a Field Spell's or a continuous card's hold on a monster, or
for a negation, so `crates/yo3-engine/src/query.cpp` (`YO3_DuelRelations`) reads them from the core's effects after each
step, into the field report's `relations`; the server draws them as types 3, 5 and 7 (Konami's logs' use, a guess).
Gravity Bind's and Sogen's markers checked through the real core (`card_scenarios.rs`). `tools/engine/parity.py`
ignores the key; a field report the old sidecar wouldn't send (relations changed, monsters not) still differs there.

## 2026-11-20 — Synchro Strike was never broken (#67)

The preset-deck coverage listed Synchro Strike (7921) as never offered, and the roadmap read that as the core not
evaluating its condition or target. The card is a Normal Trap (database row type 4, script
`CardScripts/official/c30123142.lua`: `EFFECT_TYPE_ACTIVATE`, `aux.StatChangeDamageStepCondition`), not a Quick-Play
Spell: it has to be Set and can only be activated from the next turn. The scenario test
`synchro_strike_adds_500_attack_per_material` first tried to activate it from the hand (never offered, as the coverage
saw), then Set it, Synchro Summoned Goyo Guardian from two materials and activated it the next turn: offered, resolved,
2800 + 1000 ATK, client model clean. No core or script change was needed; the coverage's "never offered" came from
self-play that rarely has the Trap Set before a Synchro Monster is on the field. New scenario tests in the same pass:
Max Warrior, Fortress Warrior, Synchro Deflector and Mist Wurm, all passing without a fix.

## 2026-11-18 — Bundled GitHub TLS trust

Desktop's update discovery/downloads, signed official server list and GitHub reporting now share bundled Mozilla
roots (`webpki-root-certs` 1.0.12), independent of the OS certificate store. Server identity pinning is unchanged.
Local TLS regressions first failed with `UnknownIssuer`, then passed with the configured trust; untrusted issuers,
expired certificates and wrong hostnames are still refused. The opt-in live check reached GitHub and verified the
published official list.

Native Windows 7 SP1 with VxKex: the existing v0.1.0 launcher reproduced the reported `UnknownIssuer` update error.
The current development build on the same VM, without changing its root certificates, checked the latest v0.1.2
release and populated Multiplayer with the signed official server and its live status. Tests used isolated launcher
storage; the installed launcher and game were not replaced. This does not change Windows 7's unsupported status.
Released launchers with broken GitHub trust need a manual download once the fix ships.

Validation: 1,265 workspace tests passed (six opt-in/environment checks skipped), Clippy with warnings denied and
the documentation link check passed. The Windows x64 release build and the opt-in GitHub live check also passed.

## 2026-11-18 — Measured release-runner concurrency

Benchmarked the complete 77-test browser suite on the 6-vCPU/12-GiB home runner with retries disabled, fresh test
servers per run and no concurrent image builds. Other projects briefly used the shared VM, so repeated both
settings rather than relying on the fastest run. All 308 test executions passed.

| Work | Previous setting | Candidate setting | Result |
| --- | --- | --- | --- |
| Full browser suite | 2 workers: 6m20s, 6m35s | 3 workers: 4m47s, 5m32s | About 20% faster on average; at least 5.7 GiB memory available with 3 workers |
| Build/load the server and native engine image | 2 Cargo jobs: 2m25s | 4 Cargo jobs: 1m20s | About 45% faster; at least 7.7 GiB memory available with 4 jobs |

Both image runs reused the same warmed dependency, engine-download and source-input layers. Their measured times
include image export/loading, not registry uploads; sampled CPU steal was about 1% in both. Both server and engine
binaries had identical SHA-256 hashes between the two builds. CI selects four jobs
through `YO3_BUILD_JOBS`; local Docker builds retain a two-job default. Dependency cooking keeps its existing
budget. Release CI uses three browser workers; its test coverage, retry policy and subsequent release/deployment
checks stay intact. The four-job image passed runtime checks and all seven production HTTPS/nginx browser tests,
including original card previews. The workspace passed 1,256 Rust tests (5 skipped) and Clippy with warnings denied;
workflow linting and documentation links passed. These are component benchmarks; the next versioned release must
establish the end-to-end time.

## 2026-11-18 — Production image dependency-cache inputs

Compared the actual cargo-chef 0.1.78 recipes for v0.1.1 and v0.1.2 on the home runner. The only differences were
new integration-test targets (`bounded_archive` and `card_preview_contract`); third-party dependencies and masked
workspace versions matched. Discovering those tests unnecessarily invalidated the runtime image's dependency
layer, which took 1m57s to rebuild in v0.1.2.

Added a failing-then-passing Docker integration regression and excluded `crates/*/tests` from the image context.
The host checkout and its full test gates remain unchanged. The test exports the real production planner's recipe:
source edits, new contract files and release-version bumps retain it, while a changed dependency feature invalidates
it. It passed on the home runner in about four seconds with the existing builder cache. Release CI runs this check
before building the server image. The image still compiles production source after the dependency layer.

## 2026-11-18 — The shop disconnect and another program's winmm.dll (#65)

A player's report ZIP (v0.1.2, Windows 11): the client signed in and opened the shop, which received the trunk, shop
texts, shop items (7202) and Blister's exchange items (7206, "shop exchange item success"); then the helper logged
`Front connection: An established connection was aborted by the software in your host machine. (os error 10053)` and
the game ended three seconds later. The server logged the Front connection's start and nothing after: no close, no
error. 10053 is raised on the player's PC. The same app log said `An unowned WINMM mod is installed`: a `winmm.dll`
without Revival's receipt, which Windows loads into the game beside our connection DLL on every start, and which
only direct start's log line mentioned. The player was asked to move it out. Two changes: Play's bell names another
program's `winmm.dll` in the game folder, and the helper's relay replaces `copy_bidirectional` with one pump per
direction, so its error says whether the game's connection or the one to the server failed. The player's clock was
about 20 s behind the server's (the trace's timestamps against the server log). The foreign DLL is a suspect,
not a confirmed cause of the disconnect. Review regressions cover errors while shutting down either connection,
retrying interrupted reads and receiving a reply after the request side closes; the warning is checked on both tabs.

## 2026-11-20 — Choices the dialogs can't show, asked in steps (#16)

Three prompts had the server choose for the player because one client window could not show them: a position among
three or four (the position dialog has two buttons), several Types declared at once (the type dialog takes one) and a
number beyond the number dialog (255 of a unit, minimum and step 15). They are now asked in steps with windows the client
has: the position dialog for the side, then a Select dialog of face-up and face-down; one type dialog per Type with the
declared ones removed; Select dialogs of four ranges narrowing a number's options. The state is `Asking::Steps`; a stale
click asks the window again; the CPU's and the bot's answers are unchanged. The duel check's round trip walks every path
(each position, each pair of types, each option of a stepped number) and fails a duel when an answer has none.

What turned up looking for cards: none of the client's cards raises any of the three. `Duel.SelectPosition` is called with
two positions at most, the core's own summon choices (Cyber Jar, Spear Cretin) are face-up attack or face-down defense, no
script calls `AnnounceRace` with a count above 1 (DNA Checkup, Earthshaker and Disciple of the Forbidden Spell take several
Attributes, which the attribute dialog already does), and numbers: Wall of Revealing Light at 300,000 LP sent only 44
options, because the core counts the options of `MSG_ANNOUNCE_NUMBER` in a byte (300 mod 256), and the client shows at most
99,999 LP. So the windows are covered by contract tests and the duel check's round trip, and the number dialog's own path by
a scenario of Wall of Revealing Light through the translator's windows against the real engine; no live check, since no
engine prompt can open them. The Select dialog's two-line message (position text and card name) is the position dialog's
message on another window kind, untested on the client. Along the way a Type dialog with no type the client has, and an
Attribute dialog asked for more picks than it has attributes, now take the automatic answer rather than hold the player.

## 2026-11-20 — Three Discord reports after v0.1.5

A player on the hosted server (v0.1.5, standard cards) reported that bought packs could not be used, disconnects after
updating, and a reset duel record at Kaiba Corporation. Packs: the cards were in the account, but the client adds none of a
present's cards to its trunk and asks for the trunk only at login and when the shop opens, so Edit Deck showed the old
collection until then (trunk 498 after a pack, 503 after the next login, live on the headless client). This was always so
(the shop code is the same in v0.1.4 and v0.1.5); the trunk now follows the last present. Disconnects: no close by the server
turned up in a normal session (login, shop, Edit Deck, NPC duel); the server only closes a front connection when its account
signs in again (the newest sign-in wins), its session's 12 hours end, a second account's game starts on a device at the
`games-per-device` cap, or the client breaks a limit. The server's log now says which of these ended a connection. Not
reproduced. Duel record: the records, the npcbin the Kaiba screen reads, and the NPC duel's result path are the same code in
v0.1.4 and v0.1.5 (linked accounts leave NPC duels alone); not reproduced, an account or player other than the usual one
signed in is the likeliest reading. Open: whether the host has `anime-cards` on, which would refuse duels of a game that
fetched no profile (a game started with the login form typed after its start has none).

## 2026-11-20 — #65: the `winmm.dll` was ours

The file the player attached (SHA-256 `1fa64875…`) is byte for byte the loader in the v0.1.3 Windows Desktop bundle: our own,
with the `.yo3` mark (`YO3MOD02`, interface 3, v0.1.3). Desktop had called it "an unowned WINMM mod" only because its receipt
file was missing, and earlier replies told the player it wasn't from YO3 Revival: wrong. With PLAY the loader is inert and
only forwards WINMM. Both log sets show the shop loading, then the helper's 10053 on the game's connection 20 to 30 seconds
into the session, after different requests, with no server-side close or warning (the server's only stall disconnects are
the outbox limits). The cause is still open: a program on the player's PC (security software, VPN, a Winsock layer, or a
cheat or debugging tool the player later mentioned) is the likeliest. Changes: the loader is recognised without a receipt
and repaired, the relay's error says reading or writing and the bytes in flight, and the helper's log names a running
memory tool.

## 2026-11-18 — Original card previews in the staff dashboard

Added same-origin authenticated card PNGs and original description text to the gift catalogue, with generated
OpenAPI/Orval fetch/types/Zod output. Images remain in the host's original read-only archives, outside container images and
Git. The thumbnail/full paths use the actual card row, Konami ID and artwork; the installed-game check compares
both sizes with the archive's original bytes. Bounded reads reject oversized allocations, inflated output,
unsupported methods and mismatched sizes. Invalid PNG types/dimensions, absent archives and unknown revisions
cannot become a cacheable success.

Successful images alone use a versioned private one-day cache and content ETags. Authentication and admin roles
are checked before 304; account/session/catalogue/error responses remain no-store. The UI loads thumbnails lazily,
opens full artwork only on demand and shows original text separately. Preview controls do not select or give a card;
Escape preserves the current gift, copy count and focus. Missing images retain a useful fallback and working gifts.
Ansible copies the optional image archives on first setup and reruns; nginx allowlists only numeric card image
routes. This is a full-release change, not an independent dashboard deployment.
The full workspace passed 1,256 Rust tests (5 skipped), clippy with warnings denied, frontend type/lint/format and
26 unit tests. Browser checks cover cache reuse, retained gifts/focus, fallback, responsive themes and retry safety;
all seven production HTTPS/nginx checks passed. Staged both original image archives on the VPS (574,299,752 bytes),
verified SHA-256 hashes and readable permissions, without changing or restarting its running release.

Shipped in v0.1.2 from `1242af8`. The [release run](https://github.com/usersina/yo3-revival/actions/runs/44315682958)
passed 1,256 Rust tests (5 skipped), 77 dashboard browser tests, all five bundles, the packaged v0.1.1→v0.1.2 updater,
signed manifests, production-image checks, automatic deployment and retention. The VPS runs the exact published
image digests; both containers are healthy. Pinned-identity game discovery reports v0.1.2, ready, with minimum
launcher 0.1.2. Public dashboard metadata identifies `1242af8`, and the new image route refuses unauthenticated
requests. Authenticated rendering of the original images was checked with the production containers locally.

## 2026-11-18 — Local Cargo cache on the home runner

Replaced the Rust cache archive action with a local, repository-owned `target/` cache outside checkout. It avoids
the v0.1.1 upload of about 1.5 GB (7m38s). Checkout still cleans the workspace; the next build recreates only its
symlink. Cargo’s input checks and every existing release gate stay in place. Cache eviction is limited to the
marked cache at 40 GiB or under 20 GiB free; insufficient space after eviction refuses the build. Tool installations
and other repositories are untouched.

The v0.1.2 release exercised this with an initially empty cache. Its verification/publishing job took 26m22s,
against v0.1.1's 33m53s, without a cache archive upload or download. All jobs together took about 35½ minutes,
against 52 minutes previously; retained container layers also reduced the image builds. This is a measured
release comparison, not proof of a warm Cargo-cache speedup. After subsequent checkout cleanup, the runner
still had 31 GiB of cached output, 61 GiB free and its executable rustup intact.

Also found that the cache action’s post step had removed `~/.cargo/bin/rustup`, leaving the compiler/Cargo proxy
links dangling on the persistent runner. Restored rustup 1.29.3 from the official SHA-256-verified installer without
replacing the existing Rust 1.100.0 toolchain. Removing the archive action prevents its pruning post step recurring.
Five regression checks passed locally and under the runner account: actual Git cleanup preserves external output,
a changed Rust executable prints its new value, size/free-space eviction preserves installed tools, foreign paths
are refused and low space fails before building. The actual runner cache prepared successfully with 106 GiB free.

## 2026-11-18 — Full release and independent dashboard delivery

Published v0.1.1 from `02a8beb`, with the workspace crates and changelog in step. The first attempt found that
`taiki-e/install-action` cannot install the Go tool actionlint as a Rust crate; a failing workflow regression now
covers that mistake. CI installs actionlint 1.7.12 from its pinned upstream archive and checks its SHA-256 before use.
The corrected [release run](https://github.com/usersina/yo3-revival/actions/runs/44287301171) passed: 1,249 Rust
tests (5 skipped), Clippy, helper/docs checks, generated-client drift, 25 frontend unit tests, 75 browser tests,
all five bundles, the packaged v0.1.0→v0.1.1 updater gate, signed checksums, container runtime checks, automatic VPS
upgrade, the workflow-token deletion probe and protected-image retention. The published image manifest matches
the deployed receipt. Both containers are healthy; pinned-identity public game discovery reports v0.1.1, ready,
with minimum launcher 0.1.1.

| Stage | Previous release | v0.1.1 |
| --- | --- | --- |
| Full workflow | 38m46s | 51m52s |
| Rust tests, including build | 6m40s | 5m40s |
| Browser contracts | 5m40s | 6m13s |
| Bundles | 7m40s | 7m26s |
| Rust cache post action | 30s | 7m38s |
| Server image build/publish | 6m29s | 9m05s |
| Dashboard image build/publish | 2m03s | 2m55s |

This first full run is slower overall. The approximately 1.5 GB Rust cache upload over the home connection is a
measured bottleneck; the container builds also had cold layers. The preceding local identical-input cache
rehearsal is not evidence of a faster real release. Packaging sampled 56 GiB of guest disk use, leaving 84 GiB free;
small swap allocation occurred. No out-of-memory or disk-capacity failure occurred.

Then pushed `bd434ee`, a dashboard-only appearance-hint fix with a failing-then-passing browser regression.
The [automatic delivery run](https://github.com/usersina/yo3-revival/actions/runs/44295287323) reconciled latest main,
passed eligibility, frontend checks, exact-runtime comparison and released-server browser tests, then published and
deployed the asset-only image in 3m35s including cleanup. Its own token probe and retention passed. The server's
container ID, image, start timestamp and healthy state stayed identical; only nginx/dashboard was replaced.
The receipt and public dashboard-version metadata identify `bd434ee`, and the previous release dashboard remains
recorded for rollback. No server rebuild, server restart or additional player update was needed for this UI change.

## 2026-11-18 — First home-runner Actions check

Pushed the 13 pending commits through `227da49` to main. [Release run 44282183488](https://github.com/usersina/yo3-revival/actions/runs/44282183488)
passed in 26 seconds; its already-published v0.1.0 gate skipped verification/builds, publication, deployment and
retention. [Dashboard run 44282262648](https://github.com/usersina/yo3-revival/actions/runs/44282262648) followed
automatically and passed in 23 seconds on `home-yo3`. Checkout v7 and the restricted SSH state query worked.
The reconciliation step took one second; private job files were removed.

The API contract matches the deployed release. Accumulated nginx, Docker, deployment and frontend configuration
changes correctly require a full release, so no image was built/published and no player upgrade was imposed.
Both live containers retained their v0.1.0 digests and original start times and remained healthy; the public
sign-in page returned HTTP 200. These successful runs prove the skip path, not the full publication/deployment path
or workflow-token deletion. Rechecked the delivery/workflow/retention fixtures: 36 passed.

The runner has 6 vCPUs, about 11.2 GiB usable RAM, 112 GiB free disk and no swap in use. The preceding full release
on the previous runner took 38m46s: bundles 7m40s, Rust tests 6m40s, server image 6m29s and browser contracts 5m40s
were its largest steps. Keep those gates and benchmark the retained cache in a real release before claiming a
full-release speedup from the runner change.

## 2026-11-18 — Dashboard automation and home runner (#62)

Implemented the final delivery slice: `Deploy dashboard` follows successful main-branch Release runs, including
ordinary pushes, and supports a manual retry. It checks latest `main` against the authoritative VPS receipt, tests
the candidate against the released server/runtime, then publishes an asset-only commit tag and performs the existing
compare-and-swap transaction. Release publication, UI delivery and cleanup share one non-cancelling FIFO queue.
Cleanup validates both release trees and active/previous UI manifest trees before deletion; a uniquely tagged tiny
probe first checks that the workflow token can delete exactly its disposable package version. Early UI deliveries
are described in the next release notes when the previous receipt is available.

Added separate server/build versions to the footer, uncached periodic/focus metadata checks and explicit reload
recovery for missing lazy modules. Tests cover silent network failures, preserved form drafts and no forced reload.
The published v0.1.0 server/nginx digests were pulled for local compatibility checks with synthetic test data.

The existing Ubuntu `home-runner` VM had two stopped Mashroomies registrations. Left those alone and installed a
separate repository runner, `home-yo3`, under its own account with label `home`, checksum-verified runner 2.338.2,
boot-enabled service, Docker access, Rust and the existing release's OS prerequisites. GitHub reports it online.
Linux jobs use `[self-hosted, home]`; credentials use per-job temporary paths. No pull-request trigger was added.
The first real Actions run and workflow-token deletion proof remain pending; no image was published locally.
Installed the tested restricted updater on the VPS without restarting services. Its state query, actual running
image IDs and HTTPS health matched the v0.1.0 release receipt. The previous updater was retained privately for recovery.

## 2026-11-18 — Windows 7 with VxKex (#5)

On a 64-bit Windows 7 SP1 VM (6.1.7601, no other updates) Desktop v0.1.0 stopped before any of its code ran:
`yo3-revival.exe`, `yo3-launcher.exe`, `yo3-server.exe` and `yo3-engine.exe` import Windows 8+ functions (Rust since
1.78: `WaitOnAddress`, `ProcessPrng`, `GetSystemTimePreciseAsFileTime`). The 32-bit C connection DLLs and injector
import none. A nightly `x86_64-win7-windows-gnu` build of `yo3-launcher` failed to link (`ring` leaves out its C and
assembly for that target), so building for Windows 7 was set aside.

With VxKex 1.2.2.2316 enabled on `yo3-revival.exe` (child programs inherit it) the launcher opened. Setup then said
`d3dx9_40.dll` was missing although DirectX June 2010 was installed: the runtime check (`tools/mod/launch.c`) probed
with `LOAD_LIBRARY_SEARCH_*` flags, which Windows 7 rejects with error 87 without KB2533623 (no longer offered alone
in Microsoft's catalog for Windows 7, only in rollup KB3125574). On that error the check now loads the DLL as the
game's loader does. With that checker in v0.1.0 (its hash updated in `bundle.json`): Setup passed, PLAY started the
game (SwiftShader's `d3d9.dll`, the VM has no Direct3D acceleration), and an NPC duel against Kaiba ran with a summon
from each side. Multiplayer reached the VPS by address. The official list stayed empty: the VM's root store lacks
USERTrust ECC (github.com) and Let's Encrypt Root YR (the download host), and `official_list` drops the error silently.
The C checker for this test was built with Ubuntu's mingw-w64 (msvcrt); Arch's links the Universal CRT, which
Windows 7 lacks.

## 2026-11-17 — Restricted dashboard replacement (#62, slice 2)

Added the asset-only Dockerfile on the released dashboard digest, with a temporary root switch, complete static-file
removal (including hidden files), root-owned replacement and restoration of UID/GID 10001. Runtime checks compare
filesystem contents/ownership/permissions/links/xattrs outside the web root and the full process configuration, with
only three provenance labels permitted to differ. Unsafe or missing assets and altered runtime/configuration fail.
The same verifier runs in the restricted updater, not only the image test tool.

The JSON dashboard mode shares the release lock and state file, checks expected revisions and actual running image
IDs, and updates only the dashboard with `--no-deps`. Success records current/released/previous dashboard revisions.
Failures restore dashboard images, override and records without stopping the server or touching the database.
Tests cover stale/foreign inputs, runtime/label/pull refusal, concurrent duplicates, state-fsync failure, health/start
rollback and release retries preserving a later UI. A new full release resets the UI to its tested pair.

A real local rehearsal passed using frozen optimized images with test-only metadata, an isolated loopback registry,
disposable Compose volumes and synthetic game records. The candidate passed all three production browser checks.
A forced transient health failure rolled back; retries and stale requests behaved as expected. The server container,
accounts and game identity remained unchanged. Runtime image tests also passed negative file/permission/user/env/
entrypoint cases and proved stale hidden assets were removed. No production deployment or GHCR publication occurred.
Automatic triggering, release reconciliation, version/reload UI and dashboard-aware retention remain for slice 3.

## 2026-11-17 — Dashboard delivery compatibility gate (#62)

The first slice of #62 checks accumulated frontend inputs against the deployed dashboard commit, with an explicit
allowlist and exact spec/generated-client comparison against the deployed server tag. Unknown inputs defer;
unrelated Rust/docs do not block. Real Git-history tests cover skipped runs, stale candidates, renamed/deleted
files, symlinks, dependency changes and mismatched release state. A fixed read-only state request through the
existing forced command exposes no credentials or arbitrary filesystem access.

A separate browser gate starts existing images in a disposable Compose project, without compiling Rust. Its
synthetic archive contains invented records only, not Konami data. Test accounts are created through the normal
bootstrap, authenticated registration and host CLI. Three browser checks passed against the fixed local optimized
images, with both synthetic and real game data: all production pages through real nginx/HTTPS with the actual
schema, a committed BP grant retried after a lost response, and moderator/session restrictions. The project's
containers and volumes were removed afterwards. Release CI runs the eligibility regression tests.
This is local fixed-image evidence, not a published v0.1.0-image or production-deployment check. The VPS and release
deployment path were not changed. Asset replacement, independent deployment/rollback, workflow reconciliation and retention
remain for the following slices.

## 2026-11-17 — Automatic release deployment and launcher version floor

The v0.1.0 PR now makes matching Cargo/changelog versions on main run the existing release checks, publish both
GHCR images and automatically deploy their exact digests through a pinned, restricted SSH key. The one-time
Ansible access setup creates a deploy-only account, without a shell, forwarding or general sudo. Repository
secrets hold the address, key and verified SSH host key; no runner agent is installed on the VPS.

Release retention keeps the newest two published stable versions and their complete GHCR image manifest trees,
then removes older releases/downloads and package versions only after healthy deployment. Git tags remain. Image
builds verify that the latest published tag resolves to their source commit. The packaged-updater gate now selects
the latest published archive rather than depending permanently on v0.0.21. Fixture tests cover numeric ordering,
annotated tags, retained platform/provenance manifests, orphan cleanup, missing metadata, pagination and retry;
the selector and tag guard also passed read-only checks against the actual v0.0.26 release. No live releases or
packages were deleted during development; first live cleanup remains part of the next release pipeline.

The server image is now a scratch filesystem assembled from the compiler image's exact runtime libraries/loader,
with certificates, NSS/UTC data and the shell/cat/id/curl tools needed by existing host scripts. Package identity and
copyright metadata remain for scanners and attribution. It runs as UID/GID 10001, with root-owned executables,
private data/socket directories, a 077 startup umask and hardened temporary mounts. The local uncompressed image
decreased from 155,539,228 to 84,869,046 bytes (about 45%). The dashboard remains about 64 MB on nginx Alpine.
Pinned cargo-chef caches compiled dependencies in a normal exported layer; an isolated source/version edit reused
that layer, and a separate override-only edit reused the native compilation layer. Card overrides are packaged after compilation. Dockerfiles run no Rust tests, and duplicate frontend
API drift checking moved to release CI.

Five image checks cover runtime ownership, setuid/setgid absence, privileges, temporary mounts, resolution,
certificates, real engine cards and duel startup. The exact built images passed an isolated Compose rehearsal:
HTTPS, real account/staff sign-in, nginx spoofing/route checks, CSRF, grants and retry receipts, saved state,
backup/offline restore, identity preservation, ACME and CLI. An outbound curl request also verified real DNS and CA
trust. Release CI runs the image checks against exact registry digests before emitting deployment references.
The existing VPS was not changed by this local image rehearsal.

The updater validates both images before shutdown, snapshots the stopped data volume, checks the actual running
release and HTTPS, and restores previous images/data on failure. Receipts make duplicate releases a health check;
older releases and reused versions are refused. The production host keeps its domain, assets, data and identity.

Versioned servers require launchers at least as new as their own release. Discovery advertises the floor;
password/device requests reject missing, invalid and old versions, and protocol 3 adds a bounded release to key
admission. Hosts can raise the floor but cannot lower it. Desktop/Scripts/direct-start preflight explains updates
before opening the game. The original game version remains 1.153. Cargo was still 0.0.21 in the release PR; it
is now 0.1.0, and a release guard prevents future Cargo/changelog mismatches.

TDD regressions first reproduced the admission bypass and missing release guard. All 1,248 Rust tests passed
(five skipped), Clippy was clean, and generated-client drift, frontend format/lint/typecheck, deployment and
provisioning checks, certificate tests, workflow syntax and documentation links passed. The browser suite
passed 52 cases and exposed a stale lowercase expectation after the PR's User ID case-preservation fix; the
corrected remaining case passed on its own.

On an isolated VPS Compose project, the release Docker build was pushed/pulled through a private local registry.
The actual updater passed upgrade, identical-release retry without restart, old/current client admission, HTTPS
staff sign-in, and automatic rollback of an image whose advertised version disagreed with its running binary.
Accounts and game identity survived both paths. Private fixtures were removed and public container IDs stayed
unchanged. Restricted SSH refused arbitrary commands; the final Ansible rerun made no changes.

The first actual GitHub release-to-GHCR-to-VPS run remains a publication-time check; the PR is not merged by
these tests. Signing and a year of ongoing hosting still need funding; the coupon VPS is for testing.

## 2026-11-17 — Public VPS deployment and recovery

Deployed the separate Compose services on an Ubuntu 24.04 VPS with two vCPUs, 4 GB RAM and 60 GB storage.
The domain's A record was corrected and explicitly saved; all four authoritative nameservers returned the VPS.
Let's Encrypt issued a real certificate, and Certbot's staging renewal with deploy hooks passed, including nginx
configuration validation and reload. The provider's recursive DNS cache still held the previous address. Setup now
probes local nginx using the real domain/SNI and normal CA validation; its regression accepts the trusted fixture
and refuses both a wrong hostname and an untrusted certificate. The DNS-based hourly monitor still reports this
temporary propagation problem rather than hiding it.

Public browser sign-in, Overview, Accounts and the disabled-public-download Backups view passed. Public probes
refused the local host API, restore, raw backups and unexpected Host headers; nginx sanitized forged forwarding
headers. An ordinary Ansible rerun finished with zero changes, preserving the containers and original credentials.
After a VPS reboot both containers became healthy automatically; container/image identities, database row counts,
the bootstrap receipt and both game identity files matched the pre-reboot record. HTTPS and game-port TLS checks
passed before and after reboot.

The release-build protocol soak used 100 password accounts, 40 fuzzing connections and 30 duel pairs for 300 seconds:
9,255 plans, 382,651 messages, 211 canary rounds, zero failures and zero stalls. Canary p99 was 1,572 ms, maximum
2,441 ms against a 4,000 ms threshold; server peak RSS was 157 MB with 618 file descriptors. The test controller had
a 65,536 descriptor limit while the server kept the container's 1,024 soft limit. It ran without an artificial CPU
quota. This corpus-free run began no actual duels, so it does not establish native-engine duel capacity. Earlier
debug-generator timeouts and an incomplete streamed SSH run are not counted as passes; the successful report was
recorded directly on the VPS.

The isolated Compose/off-machine restore rehearsal is recorded below. Workspace tests passed (1,223, five skips),
Clippy was clean, all six provisioning tests passed, and docs links were checked. Staff MFA, actual gameplay/engine
load, isolated hash timing, off-machine backup scheduling and the first GitHub container publication remain open.
No changes were pushed.

## 2026-11-17 — First VPS checks and portable image exports

The first Ubuntu 24.04 VPS run exposed a real image-transfer failure: exporting by bare local IDs omitted repository
names from `manifest.json`, and the fresh Docker 29 containerd store did not register usable images. Setup now assigns
versioned tags before export and uses those names with automatic pulls disabled. Its partial-run stop uses Compose's
actual stop command, which does not create containers or pull images. A regression test executes the real controller
prepare/tag/export tasks with tiny images and checks the resulting archive; it fails against the original playbook.

The corrected archive imported successfully on the VPS. An isolated Compose rehearsal there passed HTTPS sign-in,
proxy/route/CSRF boundaries, retry-safe grants, backup/restore, identity retention, read-only mounts and ACME. A VPS test
snapshot and its identity were copied off-machine and restored into a fresh local volume: table counts and both
identity files matched, and the account CLI opened the restored database. These were disposable test accounts, not a
production database. The 10-player baseline protocol soak passed with zero failures. A larger 100-player run under
an artificial CPU quota hit its safety timeout; it is not counted as a pass and is being investigated separately.
Workspace tests (1,223, five skips), Clippy, provisioning tests and doc links passed after the fix.

Full public setup is paused before certificate issuance: authoritative DNS still points elsewhere. Real CA issuance,
renewal, completed rerun and deployment reboot remain unverified. No production admin or public game server has been
started, and no changes were pushed.

## 2026-11-17 — Compose hosting and local VPS setup

Added separate server/native-engine and React/nginx containers with read-only roots, non-root users, persistent SQLite
and read-only user game assets. A permission-restricted Unix staff socket keeps host-token authority container-local;
nginx allowlists routes and overwrites proxy headers, and Rust checks exact origin/CSRF. Public password access is
approved for VPS testing before MFA; public backup downloads remain disabled. Added checked certificate export/reload
and expiry monitoring, plus offline atomic first-admin bootstrap with permanent retry receipts.

The one-time Ansible command builds locally, transfers images/game assets and bootstraps from a VPS IP and DNS name.
It generates a private local password file and preserves existing credentials/identity on retry. Release CI publishes
version/commit-tagged GHCR images after the existing release succeeds; automated VPS deployments are deferred. Taskfile
has only build, start, stop, status and logs. No VPS credentials were configured and nothing was pushed or deployed.

Verified 1,223 workspace tests (five skips), clean Clippy, 20 dashboard unit tests, 53 browser tests, generated-client
drift, frontend lint/format/typecheck/build and documentation links. Real disposable Compose checks passed HTTPS game
registration/staff sign-in, nginx spoofing/route/error handling, CSRF, grant receipts, offline restore, identity retention,
read-only mounts and ACME. A real nginx browser check found/fixed missing font/logo routes and passed accessibility
checks. Certificate-hook tests cover invalid certificates/keys and retry reload. Local image-reference startup and Ansible
syntax/templates/password handling passed. Fresh-VPS setup, real CA renewal, reboot, off-machine restore and load/soak
remain unverified; MFA/recovery and incremental schema normalization remain open.

## 2026-11-17 — Checked Overview and moderation-list parity

Added actual engine/memory information, backup health, online players and recent problems to the connected Overview.
Backup IO failures are shown separately from an empty directory. Account lists reuse details' effective standing/mute
projection and expose filters; online-player links open numeric, reloadable account detail URLs. Added contract and
browser checks for these states. Separately fixed build metadata watching a nonexistent `.git/HEAD` inside linked
worktrees/source archives; real Git-layout tests and two unchanged Cargo checks confirm incremental builds stay fresh.
The private HTML panel remains available during the MFA/public-access transition.
One parallel browser run returned a maintenance-save refusal; it did not recur in the logged focused rerun or the
subsequent full 52-case run. The cancellation test now attaches recent server problems if its save fails again;
the original refusal's underlying cause remains unconfirmed.

## 2026-11-17 — Real dashboard navigation and production entry

The default app now signs in to real server data and separates its management areas using the approved sidebar and
phone navigation. Preview fixtures are development-only; production assets were checked to contain no sample pages.
Account forms and standalone pages load on demand, reducing the entry bundle from 567 KB to 469 KB before gzip.
Navigation/accessibility tests cover every real page. Screenshot review found a mobile header squeezing its
caption beside controls and missing Overview insets; added a failing readability check and corrected both layouts.
The private HTML panel remains while detailed Overview/moderation-list parity and the security transition are open.

## 2026-11-17 — Checked backups and audited streaming downloads

Reproduced the legacy backup reporting success despite an audit failure. Creation now commits audit/receipt/intent
before a checked, synced SQLite copy is atomically published. Retry receipts survive pruning, rotation and restart;
failed/unknown outcomes are explicit. Partial folders do not count toward retention. Downloads require an admin's
recent private sign-in and a committed access audit before any streamed bytes. Added generated Blob clients,
confirmation/recovery UI, failure/migration/concurrency tests and browser download proof. Schema 6 preserves older
stop/disconnect effects; restore remains offline. Public management still awaits MFA and the nginx gate.

## 2026-11-17 — Connected audit and server logs

Added real staff-only audit/log routes after reproducing the missing API path. Audit pages use string IDs and keyset
pagination/search; log reads reuse the existing secret-filtered process capture. Added generated clients/validators,
keyboard-accessible inspection, clear stale/error/empty states and mobile browser checks. Regression tests cover
IDs above JavaScript's safe integer limit, new inserts while paging and malformed/database failures.

## 2026-11-17 — Durable graceful stop and checked live status

Reproduced a stop signalling/reporting success after its audit write failed. The stop now commits audit/receipt/
intent before signalling and binds input to a fresh per-process identity. Even an uncommitted old request cannot
stop a replacement process. Schema 5 preserves schema 4 disconnects and records interrupted stop outcomes at startup.
CLI retries carry both IDs; Desktop and generated React API use the same boundary. Added live version/count/health
snapshots and a confirmation/recovery dialog. Final saves and backups are explicitly distinguished from signal acceptance.

## 2026-11-17 — Transactional account deletion in the connected dashboard

Reproduced deletion reporting success after a refused audit write. Account/domain cleanup, duel-log and audit
removal now commit with the deletion audit, receipt and disconnect intent. Live state and notifications wait for
commit. Added failure/commit/later-save tests, concurrent/restart/name-reuse retries, last-admin and permission
checks, plus generated API/client and a typed-number confirmation dialog that resumes uncertain requests.
The old HTML panel and CLI share the boundary; CLI deletion supports `--request-id`. Graceful stop remains next.

## Status

2026-11-17, transactional moderation and recorded disconnect outcomes: failure tests reproduced a ban reporting
success after audit failure and a verified password snapshot bypassing later moderation. Moderation now commits
account changes, audit, receipt and disconnect intent before publication; only then are live sessions ended and
the outcome recorded. Outcome-recording failures leave a visible pending state; real server startup marks unfinished
effects interrupted. Retries never repeat a disconnect or reapply older standing/mute values after reconnect, lift,
restart or audit pruning. Schema 3 migration preserves accounts/audit/receipts. Staff restrictions revoke cookie
revisions, and both key/password admission preserve account -> session order. The React form uses generated hooks,
explicit effects/confirmation, role checks and retained request IDs; CLI and old panel share the operations.

2026-11-17, transactional settings and maintenance: failing tests reproduced false success after an audit failure
and a maintenance message saved before an invalid deadline. Settings now prepare one snapshot and commit it with
audit and receipt before publication. Concurrent changes preserve each other; retries survive restart/pruning,
never restore older values, move a deadline or repeat game pushes. CLI and both panels share the boundary; old
HTML forms retain their hidden request IDs. The generated registry supplies the React controls, including structured
news editing, reset-to-default, checked maintenance status and safe retry after a lost response and reload.
Failure tests include real deferred-COMMIT failure and a subsequent successful save. Public access remains disabled.

2026-11-17, transactional player gifts: an audit-failure test first reproduced false success and premature game
notifications. Card, deck-recipe and title grants now commit player state, associated D-Mail, audit and a minimal
receipt before publishing. Card/recipe mail also survives an offline grant. Concurrent/lost-response retries never
give duplicates, send another letter or enqueue another present; receipts survive restart and audit pruning. Counts
are checked before changing any row, including repeated cards in a recipe. The generated staff API and React gift
form search game metadata by name/ID, choose artwork explicitly and confirm a specific player; CLI commands retain
request IDs. Contract and browser coverage includes rollback at every write/commit, permissions, search/error states
and mobile layout. The disposable dashboard example now serves the actual API with a clearly sample gift catalogue,
SQLite and a private hub, without opening game listeners.

2026-11-17, key accounts: a failing audit regression reproduced false success before the fix. Creation and explicit
key disclosure now commit account, audit and durable retry receipt together, then return the credential. Receipts
hold a key digest and account ID rather than credentials or player names; replay cannot recreate deleted accounts.
CLI `add-account`, `key` and `profile` retain retry IDs. The generated staff API and React dialog require admin
permission and confirm passwordless access. The tab retains only uncertain input/ID, clears revealed keys on close,
and supports safe recovery after a lost answer/reload. Failure, concurrency, restart, CLI, HTTP and browser tests cover it.

2026-11-17, password-account setup/reset: an audit-failure regression first reproduced false success. Creation
and reset issuance now commit the account, audit and receipt together. Caller-generated one-time codes stay out
of durable receipts and logs, and retries return the original confirmation plus live availability. The connected
dashboard retains an uncertain code only in the tab, verifies it after reload, and clears confirmed expired codes.
Initial setup uses recovery to atomically save the owner’s password and private recovery code. Recovery consumes
a still-current code once after hashing; a stale password change is refused. Roles invalidate pending resets and
wait for initial setup; sign-out everywhere revokes staff cookies. Scripts `--recover` completes setup without
Desktop or game files. Contract, real TLS, CLI and browser tests cover the paths.

2026-11-17, staff role administration: the original audit-failure and unobserved demotion/promotion cookie tests both
failed first. Role changes now prepare a copy and commit account, audit and durable receipt together, including
a persisted session revision that changes only with the role. Both management interfaces reject old cookies even
after the role is restored. The generated profile-edit API and React account dialog share the operation with the
CLI and old panel. Confirmation, self-demotion warnings, lost response/reload/retry and moderator refusal were
checked in the browser. Credential provisioning remains a separate slice.

2026-11-16, connected account profiles: audit-failure and old-name retry tests first failed on the original operations.
Add player, rename and country edits now prepare copies and commit profile, audit and receipt before publishing.
Dashboard edits use numeric IDs; the CLI and old panel share them. Detail DTOs exclude authentication material and
separate saved statistics from checked live presence/records. Countries come from the archive (a synthetic archive
covers the contract without game files); automatic works when choices are unavailable. Regression checks cover save,
audit, receipt and COMMIT failures, later saves/ID allocation, concurrency, slots/names, role/target rechecks, restart,
pruning, minimal receipts and account-deletion audit cleanup. Browser checks cover lost responses, reload/CSRF/safe
retry, actual rename/country changes, permissions, missing/deleted data and narrow-screen accessibility. Public access,
account creation/roles/password operations and the remaining management pages are still pending.

2026-11-16, transactional registration invites: audit failure and same-ID retry tests first reproduced a falsely
successful creation and a second generated code. Invite creation now commits the prepared invite, audit and receipt
before publishing, for the CLI (including `share --invite`), old panel and generated staff API. Admins/moderators are
recorded as the real issuer in the invite and audit, without retaining display names in permanent receipts.
Save/receipt/COMMIT failures, concurrency, restart/pruning, consumed invites, role changes
and subsequent saves are covered. The connected React section shows remaining uses, expiry, issuer and claims;
browser checks cover lost responses, reload, a CSRF refusal and the same-ID retry, validation, failed refreshes and
mobile accessibility. Expiry is checked against RFC 3339's four-digit range. Public access and the remaining screens
are still pending.

2026-11-16, standalone dashboard branch: Give BP now prepares copies and commits balance, D-Mail, audit and a
separate retry receipt before publishing. The first audit/mail failure regressions failed on the original code;
`grant_contract.rs` now covers all four write failures (including a deferred constraint that fails at COMMIT),
concurrency with duel rewards, restart, audit pruning, role rechecks, CLI `--by` changes and a real discarded HTTP
answer followed by a server restart and retry. Schema 3 adds receipts, without player names, independently of the
audit's retention. Public management and the rest of the React connection remain pending: [accepted plan](dashboard.md).

2026-11-16, generated dashboard API: Axum/utoipa-axum collect the real staff routes without server state; a pure
export binary, Rust drift test, pinned Orval fetch/hooks/types/Zod and a separate non-writing client drift gate are
in place. The `/connected` page signs staff in, lists real accounts and gives BP by stable account number. Browser
checks deliberately discard a committed grant's response, reload the page and retry the same retained key. The
HTTP migration also preserved half-closed CLI requests (the existing discarded-response regression caught Hyper's
default) and EOF-delimited asset downloads, and password/recovery changes invalidate staff cookies. The other pages
remain labelled samples; no public listener, MFA, nginx or Compose is claimed by this slice.

2026-11-16, separate dashboard listener: the staff JSON API and schema moved off the management socket onto an
opt-in `--dashboard-port`, disabled by default and bound only to loopback regardless of the game's `--bind`.
The initial management-route regression failed before implementation. Real-socket contracts now prove that a
valid host token, even with a staff cookie and loopback peer, cannot reach host commands, restore, backups, the old
HTML panel or game assets on this listener. CLI discovery still selects the management port; bind conflicts fail
before opening storage, and shutdown closes every listener. The disposable example and connected browser tests use
the separate socket. Public binding, MFA, nginx and Compose remain pending.

2026-11-16, typed BOOSTERPASS code management: failing creation/removal audit regressions led to prepared copies and
one code/audit/receipt transaction, shared by the CLI, old panel and generated staff API. Shared actor and retry
helpers preserve Give BP's receipt format and prevent cross-operation ID reuse. Code tests cover write/COMMIT
failures, subsequent saves, concurrency, permission changes, restart, pruning and CLI retries. Repeated HTML forms
retain their hidden ID. The connected React page lists real codes and claims, permits admin-only creation/removal,
keeps uncertain changes across reloads, and distinguishes definite refusals from unknown results. Browser checks
discard committed creation/removal responses and retry safely, plus expired sessions and duplicate-code feedback.
Pending BP and code requests also survive a rejected CSRF/session retry; its refusal does not undo an earlier commit.

Platform scope: **64-bit Windows 10/11** and **Linux with Wine**. **Windows 7 support is out of scope for now**,
for both Desktop and Scripts. Current compatibility and native Windows verification work targets Windows 10/11.

Launcher icon: the Duel Disk / Monster Reborn badge is embedded in the native window and Windows executable, and drawn
in the app itself (sidebar, Normal header, About).
Linux and Windows release builds pass; live X11 icon pixels and all nine embedded Windows icon sizes match the assets.
Desktop archives also carry `yo3-revival.ico` and `yo3-revival.png` for custom shortcuts, checked byte-for-byte in
both platform archives. The in-game login news no longer includes the deck-onboarding notice; a front contract
checks its removal alongside the existing news-format and engine-warning coverage.

v0.0.21 release preparation (2026-11-15):

- [x] The workspace package version and the local lockfile entries are `0.0.21`. The changelog describes a token's
  position window no longer freezing the duel (Gorz the Emissary of Darkness, reproduced and checked live) and Sweet
  Corn's Grain Corn Token appearing. `tests/tokens.rs` checks the 60 tokens client cards make; the duel check flags a
  position window without a card. Same connection interface (3).

v0.0.20 release preparation (2026-11-15):

- [x] The workspace package version and the local lockfile entries are `0.0.20`. The changelog describes Fusion
  Summons from the hand no longer crashing the game (#40) and two copies of a card counted as two materials. The duel
  check holds every summon to the order rules, which Konami's 228 duel logs keep. Same connection interface (3).

v0.0.19 release preparation (2026-11-15):

- [x] The workspace package version and the local lockfile entries are `0.0.19`. The changelog describes saves that
  are refused and rolled back when they cannot be written, one server per data folder (an OS lock), direct start
  following a game-folder change, and the watch, duel-entry and avatar checks. Same connection interface (3). The
  roadmap is split into roadmap, features and history. Every release workflow step was run locally first.

v0.0.18 release preparation (2026-11-15):

- [x] The workspace package version and the local lockfile entries are `0.0.18`. The changelog describes titles,
  the website links, Auto Card Placing and automatic direct start. Same connection interface (3). Each checked live on
  the private client; the full test suite, clippy and the DLL and loader tests pass.

v0.0.17 release preparation (2026-11-15):

- [x] The workspace package version and the local lockfile entries are `0.0.17`. The changelog describes the original
  summon animations: Tribute, Fusion (Polymerization and Contact), Synchro and Flip Summons. Server-only changes, same
  connection interface (3). Checked live on the private client; the duel check and the full card sweep pass.

v0.0.16 release preparation (2026-11-14):

- [x] The workspace package version and the local lockfile entries are `0.0.16`. The changelog describes Avatar
  Settings' filled part lists, a new look reaching others at once, and Pegasus blind against a Millennium Eye wearer.
  Server-only changes, same connection interface (3): players of v0.0.13 and later can still join. Checked live on two
  private clients (Avatar Settings, a purchase, an Auto Duel, Pegasus with and without the Eye).

v0.0.15 release preparation (2026-11-14):

- [x] The workspace package version and the local lockfile entries are `0.0.15`. The changelog describes the 38 cards
  that now play by their 2010–2012 text (#7) and the Rental Card List's Return button (#13). Same connection interface
  (3) as v0.0.13: players of v0.0.13 and v0.0.14 can still join. The Return button was checked on two Linux clients and
  on native Windows 11; duel music already changes with the LP gap (#14, checked live, docs corrected).

v0.0.14 release preparation (2026-11-14):

- [x] The workspace package version and the local lockfile entries are `0.0.14`. The changelog describes Season 16 as
  the default banlist with Desktop's Banlist setting (#15) and the solid dropdown menus. Same connection interface (3)
  as v0.0.13: players of v0.0.13 can still join. Checked live in Desktop (Normal mode's line, the Hosting dropdown) and
  in the game (Edit Deck's Forbidden and Limited marks).

v0.0.13 release preparation (2026-11-14):

- [x] The workspace package version and the local lockfile entries are `0.0.13`. The changelog describes the duel
  dialogs in the card's words (#10), NPC duel logs (#12), the clock signal (#11), the higher resolution (#1, first
  half), the shop's Trade Card and Rental (#8), Goyo Guardian and Double Spell (#7, first slice) and the Brain
  Research Lab and Card Trooper fixes (#9). Connection interface 3: hosts and friends update together.
- [x] Windows 11 VM (build 22000, the Windows Scripts bundle, private writable game copy): see "Connection DLL wave"
  and "Higher resolution" below; the two problems the resolution showed there (an exit crash mid-duel, the `auto`
  window under the taskbar) were fixed and re-checked before this release.

v0.0.12 release preparation (2026-11-13):

- [x] The workspace package version and the local lockfile entries are `0.0.12`. The changelog describes Edit Deck's
  saves reaching the server, the Official tab, and the fixes for the janken stall, the game closing when the host goes
  away, an opponent who never connects, an unknown NPC and each server's own local decks. All workspace tests pass;
  workspace Clippy is clean; documentation links pass.
- [x] Windows 11 VM (build 22000, the Desktop bundle built from this commit, private writable game copy): the game
  started with every new hook's byte check passing; Edit Deck's overwrite save reached the server (`0x1F4F`,
  `update_type` 1, no `duel_id`); Load Deck's Official tab listed the nine character decks and CONCEALERS DECK; the
  first server claimed the original Documents folder (`revival-server.txt`, the existing decks kept); an NPC duel
  against Kaiba ran a summon, then the server was killed mid-duel: "You have been disconnected from the Duel Server.",
  then "…from the server.", then the title screen, with no crash (no Application Error event) and Desktop reporting
  the stopped local connection. No process was left over.

v0.0.11 release preparation (2026-11-13):

- [x] The workspace package version and the local lockfile entries are `0.0.11`. The changelog describes NPC duels
  hiding the NPC's face-down cards. All workspace tests pass; workspace Clippy is clean; documentation links pass. The
  change was checked live against Pegasus with the duel check (see the v0.0.10 section's fixed item below).

v0.0.10 release preparation (2026-11-13):

- [x] The workspace package version and the local lockfile entries are `0.0.10`. The changelog describes the native
  rules engine (no Node.js), the duel bot, the NPCs' characters, the heroes' Heart of the Cards and the NPCs' lines.
- [x] All workspace tests pass; workspace Clippy is clean; documentation links pass; the packaged-update test passes
  on the Linux Desktop archive.
- [x] Linux, from the v0.0.10 bundles: the Scripts server run by its path from another directory (found its engine
  after the fix below); a 3000 LP NPC duel against Pegasus with the duel check, 18 turns, no error, his lines (hand
  reads, a Set named, a heavy hit), Threatening Roar and a negated attack from the bot; its 563 engine calls replayed
  exactly with the bundle's engine; an Auto Duel between two accounts (Swords of Concealing Light, Sets, phases), both
  views in step; Desktop starts and checks.
- [x] Windows 11 VM, from the Desktop zip: unpacked into a scratch folder with its own app data, "Ready to play"
  (the engine check loads its card data), Play hosted locally and opened the game; an NPC duel against Pegasus with
  the Yusei deck (Max Warrior's battle effect, his Toons, his hand read in the chat); closing the game and the app left
  no process, listener or error line.
- [x] The first release run failed its tests before publishing: Cargo 1.100 (the workflow's stable Rust) runs
  integration tests from `target/debug/build/<package>/<hash>/out/`, and the server's tests looked for the engine
  program only one directory above (`target/debug/deps/` until 1.99). It now looks up to four directories up; the
  workspace tests and Clippy (`-D warnings`) pass with Rust 1.100 as well as 1.98. CI runs the tests only for a new
  version, which is why the native engine's first CI test run was the release's.
- [x] Found on the way (fixed after the release, 2026-11-13): in NPC duels the client was sent the NPC's cards unhidden,
  so the attack-target window and the card panel showed his face-down monsters. NPC duels now hide them as player
  duels do (`duel::npc_translator`; the duel check learns their rows from a translator that hides nothing). Live: a
  card back with no stats in both, the card itself once flipped in battle, his cut-ins unchanged.
- [x] Not reproduced, watched. Found on the way, not new in this release: a monster's switch to Defense Position at the end of the Battle Phase (Goblin Attack Force) stays drawn upright on
  its owner's screen, though the duel check agrees with the engine. Not reproduced on 2026-11-13 in five tries (an NPC
  duel with `--duel-deck 307`, and an Auto Duel through the opponent's turn, a discard window right after the switch,
  a manual switch back to Attack and a second Goblin): the switch showed sideways every time. The v0.0.10 case came
  after a battle with Pegasus' Toons and a Lei Lei trade; the trigger is still unknown. A sixth try the same day, with
  Kaiba's Call of the Haunted going off at the end of the Battle Phase, also showed it sideways, and the UI probe read
  the client's own card going from `up ATK` to `up DEF` (a pending switch stays upright until the phase really ends).

v0.0.9 release preparation (2026-11-12):

- [x] The workspace package version and the local lockfile entries are `0.0.9`. The changelog describes the
  presentation from Konami's logs, the card check and sweeps with their fixes, choices returned to the player
  (two-effect cards, unlabeled options, sums), replays with every card, the stricter deck check, and the pinned
  engine data (the release workflow now checks the bundle's own engine).
- [x] All workspace tests pass; workspace Clippy is clean; documentation links pass. The full card sweep (4,684
  cards) and the real-deck sweep (2,270 duels) pass; the presentation commands, the sum window and cancelling were
  checked live in the client on Linux.

v0.0.8 release preparation (2026-11-12):

- [x] The workspace package version and the local lockfile entries are `0.0.8`. The changelog describes the new
  Desktop look, live BP and the gift D-Mail, BOOSTERPASS codes in the app, coloured logs and duel logs in SQLite.
- [x] All 776 workspace tests pass; workspace Clippy is clean on Linux and the Windows target; documentation links
  pass. The v0.0.8 Desktop bundle passed natively on Windows 11 (every page, Play to the map, clean close) and the
  earlier full retest covered Linux Scripts/Desktop and a native Windows duel with a mid-duel BP gift.

v0.0.7 release preparation (2026-11-12):

- [x] The workspace package version and all seven local lockfile entries are `0.0.7`. The changelog describes the
  new Play flow, recovery, startup fixes and GitHub bug reports, with Desktop/Scripts update links.
- [x] All 761 workspace tests pass, including 240 self-played duels and the original Yusei-deck checks. Strict
  workspace Clippy, Python helper checks and documentation links pass. DLL/injector and automatic-loader checks
  pass in an isolated Wine prefix on a private display.
- [x] Release CI exposed a timeout fixture that assumed Node could finish cold startup within 500 ms. Injecting
  a one-second Node delay reproduced the missing PID file. A minimal waiting process now records its PID before
  `exec`, preserving the timeout and reaping assertions; 20 repeated runs pass with the delayed Node on PATH.
- The release workflow builds all four bundles and requires the packaged Desktop activation check before publishing.
  Real GitHub publishing and native Windows verification of the new Desktop UI were left as player checks; both were
  done later (releases publish from CI; the v0.0.8 Desktop bundle passed natively on Windows 11, above).

Desktop UI refinement (2026-11-12):

- [x] Both modes use one dynamic **Play** button with checking/starting progress and contextual retry. Choosing a
  game folder starts verification automatically; pasted edits wait briefly. Verification leaves preferences and direct
  launch unchanged. Successful checks save one at a time; stale results cannot approve a newer folder. Play rechecks
  critical requirements, and imported invitations automatically verify the server, compatibility and account.
- [x] Field errors appear beside the affected input, with consistent colors for progress, success, required actions
  and failures. Contextual guidance covers play, joining, hosting, activity and updates. **Help & support** groups
  log export and recovery; Add/Edit server group connection actions, dialogs retain visible confirmations, and
  unchanged forms hide Save controls. Notices retain a short title and visible cause, including filenames, failure
  stages and available native codes from the error chain. Background checks preserve the original launch failure.
- [x] Update notes render formatted Markdown in a bounded scroll area, with restart warnings and confirmation buttons
  always visible. A geometry regression guards table layout against infinite bounds. Real release notes, long notes,
  tables and link errors each remain usable through 60 scroll actions at 900×640 on a private display.
- [x] Direct launch is automatic (2026-11-15): Play sets it up, or refreshes it, before it starts the game
  (`Backend::auto_direct`: never asks for permission, never replaces another mod; Game setup offers **Set up with
  permission** and **Remove from game folder**). Delete Login Data's Yes (`0x4CA486`, the save after blanking
  `lastLogin`; the game deletes no file there) deletes the saved sign-in (`tools/mod/signout.h`, `signout-test.c`), and
  the loader then asks for one Play. Live (private prefix, a copy of the game): Play installed it, `yo3.exe` opened
  directly reached the title, Delete Login Data removed `direct.json`, the next direct start showed the signed-out
  message, and Play signed the PC in again.
- [x] Direct launch used a checkbox with contextual repair, installed-state feedback and prerequisite explanations.
  Removal remains possible after failed validation or a removed connection; enabling requires verified settings and
  a running local server or saved remote connection. Normal/Advanced stay text-only with hover help and fit the
  sidebar. Busy server/account selectors show their saved values without offering ignored interactions.
- [x] Missing required files appear together as exact paths, with a short conditional antivirus/exclusion hint.
  A direct Desktop download action replaces the recovery dialog. Error notices show their cause/code directly, with
  a copy icon for the full report and no details expander. Direct-launch repair states which
  loader/configuration it restores.
  Missing-path collection runs in background checks, ignores stale results and distinguishes absent files from
  existing invalid files. Copied errors and exported diagnostics preserve the complete list and original failure.
  Local Play/hosting recheck the server checksum, packaged Node, engine anchors and bounded sidecar startup even
  when hosting is already live (since v0.0.10: the `yo3-engine` program and its data files, with a bounded start). Four focused Desktop backend checks and 11 engine checks pass, including deleted
  imports, multiple missing files, non-regular files and timeout cleanup. Individual card scripts are not exhaustively
  verified, and remote hosts' later file changes are not monitored by Desktop.
- [x] Normal logs use a compact panel, group consecutive repeated messages and hide Wine `fixme` output with a count.
  Errors, native codes and filenames remain visible. Advanced Activity retains technical output. Focused tests verify
  full errors survive dismissal and ZIP export, including output filtered from the display; following and paused views
  remain covered. Both modes were inspected with a sample crash and recorded diagnostic lines.
- [x] Short logs and release notes fit their contents; Normal's footer and connection-editor actions follow the
  content. Removed empty feedback/save-row gaps, centred mode labels and tightened About spacing. Inspected 21
  private-display states, including minimum-size forms, dialogs, errors and empty/long logs. Native scrolling checks
  confirm that scrolling up stops following, returning to the bottom resumes it, and error-page footers remain reachable.
- [x] Twenty-nine new regression checks bring focused UI coverage to 67 checks: 60 flow checks, six error presentation
  checks and one Markdown geometry check. The three direct-launch regressions pass; nine UI states were inspected
  at 900×640. Four additional missing-file cache regressions pass; actual two-file deletion lists and direct download
  controls were inspected in both modes at the same size. Repeat selection of the same invalid folder remains covered. Eight error
  cases were inspected at 900×640; actual missing-helper failures are visible in both modes. Desktop lint and
  Linux/Windows builds pass; private-display checks also cover automatic verification, forms/dialogs, account creation
  and shutdown. Rendering a native crash error does not establish a crash fix;
  native Windows GUI verification of this refinement was open then; the v0.0.8 Desktop bundle later passed natively on
  Windows 11 (every page, Play to the map, clean close).

Local game-data recovery (2026-11-12):

- [x] Both modes offer **Help & support → Reset local game data… → Back up & reset** with a reviewed local
  folder and explicit scope. The default moves only `options.y3o` and cached stock logins into a dated backup,
  preserving the entire player tree, including local decks, `.y3p` selection and `revival-starter.initialized`.
  An explicit full reset moves the original client folder to `backup/data`; server accounts/cards/BP and Revival
  connections stay separate. Completion keeps an **Open backup folder** action, with restoration steps in the guide.
- [x] The actual Windows Documents location is resolved through the same API as the client, including redirects.
  Linux queries that API in the selected Wine prefix using a read-only injector flag. Running games, stale
  confirmations, protected folder overlaps and symlink/reparse entries are refused. Partial failures roll back;
  a failed rollback retains the backup and reports its recovery path without overwriting newly appeared files.
- [x] Focused TDD: 16 Linux backend/platform checks, eight UI flow checks and 13 native Windows filesystem checks
  pass. Native discovery and running-game refusal pass with a disposable process. Private Wine GUI checks complete
  both reset scopes and restore their backups with identical player-file hashes; a simulated external game produces
  an actionable visible error with no changed files. Linux/Windows release builds, focused Desktop Clippy and doc
  links pass. Real user Documents were not reset; native Windows GUI confirmation/reset remains a separate check.

Windows startup investigation (2026-11-12):

- [x] Reproduced intermittent authentication resets on native Windows 11 with unmodified v0.0.6: eight explicit
  socket-10054 failures in 40 attempts, separate from the reported native game crash. The client now accepts a fully
  validated reply despite a later close-alert failure; the server gives the peer a bounded opportunity to close.
  Truncation, credential rejection and certificate/compatibility checks remain enforced. Focused TLS regressions
  went red/green. The patched client passed 60/60 against the original server; the original client passed 60/60
  against the patched server. Combined checks passed 199/200, including a clean repeat of 100; one discovery
  handshake hit the unchanged 10-second deadline, with no socket reset. The final rebuilt binaries passed another
  50/50. The cause of that timeout remains open; new diagnostics identify the stalled connection/response stage.
  Native regressions pass: 50 repeated framing/rejection checks, two deterministic cleanup-failure cases and three
  timeout-stage cases. Successful-reply fixtures use orderly TLS closure because immediate TCP resets can discard
  unread response bytes on Windows; cleanup failure is injected after validation in the focused regression.
- [x] Desktop startup timeout now stops/reaps its owned unfinished child, preserves diagnostics and allows retry.
  Stop waits for the captured server endpoint to close and any owned child to exit, including servers attached
  after reopening Desktop. Real child/manager regressions cover retry and the acknowledgement-before-exit race.
  Native closed-port/attached regressions and nine actual starts pass, including retry after timeout. Windows takes
  about two seconds to report loopback refusal, so shutdown probes allow up to three seconds within the remaining
  deadline. The deliberate startup timeout took 13 seconds including blocking status probes; that polling limit
  is not a strict wall-clock deadline. All private test processes and listeners were stopped afterward.
- [ ] The Discord recording's native game exit `0xc0000005` is a separate failure. No faulting address is present
  in the submitted logs. Repeated authentication success does not establish that this access violation is fixed;
  seven fresh native Windows 11 launches with the patched binaries reached the main map and exited normally, each
  monitored through exit by a temporary debugger with unique capture files. A crash dump/faulting address from a
  failing machine is still needed. Debugger attachment can change timing, so these runs do not rule out the crash.

v0.0.6 release preparation (2026-11-11):

- [x] The shared workspace package version and all seven local lockfile entries are `0.0.6`; external dependencies
  are unchanged. Release notes include the log viewer fixes below and the package-version alignment.

Desktop log viewer (2026-11-11):

- [x] Normal and Advanced logs fill their panels, placing the scrollbar on the right. Views open at the newest line
  and follow output only at the bottom; scrolling up preserves the older viewport and returning down resumes following.
  Unchanged polls no longer force scrolling. Activity's explicit Pause control remains independent of following.
- [x] Four regressions cover unchanged polls, following in both modes during startup, pause/resume and reopening or
  changing the log view. All 594 workspace tests pass (one packaged-window release gate remains skipped), strict
  Clippy and documentation links pass. Private Xvfb checks confirm both modes open/follow at the bottom, keep the same
  older rows visible during appends and resume following after scrolling down; their scrollbars sit at the right edge.

v0.0.5 release preparation (2026-11-11):

- [x] Release notes cover Normal/Advanced mode, Desktop/Scripts editions, Windows startup repairs, protected-monster
  fixes and automatic diagnostic capture with optional personal filtering at export. Setup and support guides use
  the current UI. Dated entries below retain the evidence and limitations from their original checks.
- [x] All seven crates inherit shared versions, package metadata, dependencies and lints from the root workspace.
  Linux and Windows resolved dependency/feature graphs match the pre-refactor graphs exactly; `Cargo.lock` is
  unchanged. Four test fixtures were made portable after native Windows failures, preserving their assertions.
- [x] Current verification: 590 workspace tests pass, including the 240-duel check; the one packaged-window test
  stays reserved for the release gate. Strict Clippy passes for Linux and Windows, both release builds pass,
  DLL/loader harnesses pass under Wine, and documentation/helper/edition checks pass.
- [x] Native Windows 11: 111 tests across 16 test binaries pass, including all 13 engine contracts with bundled
  dependencies. The actual Desktop validates the game, starts its isolated server, confirms DLL readiness and
  authenticates through player selection to the main map. Linux Desktop/Wine also reaches the main map.
  Test processes were stopped and the VM's original game Documents restored with matching hashes.
- [x] The first release attempt passed all 590 tests and lints, then failed linking a synthetic mod fixture:
  CI's MinGW runtime exceeded its fixed 12 KiB code reservation. The hook section now follows the actual aligned
  code end while preserving guarded RVAs and the callback relocation. A regression reproduces the failure with
  larger code at both image bases, checks contiguous PE sections, and rejects code overlapping the first hook.
  Both larger fixtures pass the real DLL contract under Wine; all four archives build and the packaged Desktop
  updater passes locally. Release CI runs the layout check before bundling; no production DLL or game-hook behavior changes.
- [x] The next CI attempt built all four archives, then its real-window gate caught missing X11 runtime libraries.
  An isolated Ubuntu 26.04 reproduction failed loading Xcursor/XInput. Installing the complete Iced X11 runtime
  set makes the same packaged-updater test pass; CI and the Linux guides now list those dependencies explicitly.
- [x] Published [v0.0.5](https://github.com/usersina/yo3-revival/releases/tag/v0.0.5) from `7007ccd` after the
  [release workflow](https://github.com/usersina/yo3-revival/actions/runs/43074266729) passed all 590 tests, lints,
  PE layout checks, four bundles and the actual packaged-updater startup gate. All four uploaded asset digests
  match the release-note SHA-256 checksums; the latest-release endpoint returns v0.0.5 and its tag names that commit.
- [ ] Native Windows 10, protected-folder direct-start installation, runtime reinstallation and separate-machine
  network checks remain open; Windows 11 evidence does not close those items.

Startup feedback (2026-11-11):

- [x] Automatic bounded diagnostics replace the capture checkbox: normal game launches retain client stdout/stderr,
      mod messages and decoded nested server packets; engine stderr also reaches retained diagnostics in Scripts mode.
      Full exports are the default, with optional best-effort personal filtering applied only to the ZIP. Credentials
      remain scrubbed in every mode. Ordinary viewers hide verbose payloads; advanced searches and full exports retain
      them. Expensive duel validation/replay stays under `--duel-check`. Direct-start game stdout and a remote host's
      server logs still require separate collection; these limits are explicit in the support guide.
- [x] Normal hosting refuses missing/corrupt game archives and empty card/deck data before player-storage migration
      or accepting players. Only explicit in-process protocol fixtures retain the empty-world path. CLI regressions
      preserve existing files and the server key. Live A/B: absent data refuses startup; the complete installation gives
      the same scratch account 218 distinct cards, 498 total. This addresses a reproduced path relevant to
      [#4](https://github.com/usersina/yo3-revival/issues/4); the reporter's exact cause remains unconfirmed.
- [x] Desktop validation and script startup check the supported v1.153 executable's four existing hook signatures.
      A separate 32-bit runtime probe uses the game's VC90 manifest and checks DirectX/VC90 dependencies without
      invoking the game or its WINMM loader. Wine regressions cover missing runtimes, guarded hooks, Unicode paths,
      both manifest/no-manifest fixtures and direct start. The direct fixture includes synthetic guarded hook sites.
- [x] Native startup failures retain their stage, real Win32 error where available and child exit status. Plain
      repair instructions lead; details/export retain the diagnostics. Bounded stderr discards cut first lines before
      credential redaction, protecting even truncated account-key suffixes. Executable fingerprint and mod version/ABI
      identify the components being tested.
- [x] Private Desktop checks: missing DirectX fails validation, disables Start and creates no player storage;
      valid setup starts its scratch server, reaches the real game's main screen and opens the deck editor with the
      selected starter and all 498 cards. The Windows direct-start helper also passes under Wine.
- [x] 582 workspace tests pass at bounded concurrency (one archive/window-dependent update test is skipped),
      including the 240-duel check; strict Clippy, Linux/Windows release builds, native/Wine mod and loader harnesses,
      documentation links and offline-edition tests pass. An engine-identity timeout during concurrent builds did
      not repeat in either bounded full-suite run. The Windows CLI also passes its runtime probe under Wine.
- [x] Release CI explicitly runs the packaged Desktop updater test after bundling and before publishing, on owned
      Xvfb with fresh application storage. The shared `tools/test-packaged-update.sh` helper fails if no test matches.
      Local proof: the current unpublished `v0.0.5` archive opened and activated successfully; a checksum-consistent
      fixture whose launcher exits immediately failed the same command and remained inactive. No updater version
      checks were relaxed; native Windows testing remains separate. CI setup, lints/tests and packaging run only
      before publishing a new version; other pushes stop after the changelog check.
- [ ] Native Windows 10, installing direct start in protected folders and reinstalling missing runtimes still need
      platform evidence. Windows 11 standard-user checks below used a writable private game copy, with Defender active;
      they do not establish reputation with every security product. The app does not change antivirus/firewall policy.
- [x] Native Windows 11 build 22000.2538: reproduced the supported game's runtime check passing with a normal
      drive path but failing with Rust's canonical extended-path prefix. Compatible native path handling now covers
      runtime probes, injection and direct-loader configuration. The Windows path regression went red/green with
      spaces/Japanese text, and the actual Desktop validation passed; Linux workspace tests and strict Clippy pass.
- [x] Native Windows ASLR: observed the supported game at `0x006D0000`; the old DLL rejected it. Code, data,
      vtables and the absolute duel-update callback now use the actual image base, retaining byte guards. Linked
      full-size/relocated fixtures are valid Windows PE images (the old section-gap fixture was accepted only by Wine).
      The same native fixture failed with the old DLL and passed with the fix at randomized bases; Wine's forced
      `0x600000` fixture also passes. The native client reaches login/map/deck editing with 498 cards. Standard-user
      game launch is still being checked separately; no ASLR/security policy was disabled.
- [x] Native Windows standard-user startup: reproduced the original game's UAC request followed by injection
      error 5. Scoped `RunAsInvoker` on the injector/game tree fixes normal Desktop Start without elevating the app or
      server. The Windows regression went red/green; live token checks show every component non-elevated. A fresh
      player received its starter automatically and entered matchmaking before ever opening Deck Edit.
- [x] Native Windows diagnostic I/O: a second duel's dependency fingerprint hit the 30-second engine-call deadline
      during archive extraction. Separate native probes measured 61.4 seconds and 7.5 seconds for valid identities.
      Fingerprinting now has its own bounded two-minute budget; a delayed-fixture regression went red/green and still
      proves that stalled duel steps retain their shorter deadline. Recording errors continue to fail the report without
      being mislabeled as a proven engine/model mismatch.
- [x] Native Windows 11 completion: Normal Start authenticates and prepares a fresh starter; Scripts wrappers host
      with their bundled engine and launch the real client. A complete NPC duel ended with a battle win, all five native
      checkpoints matching, no checker errors and all 59 recorded calls replaying exactly. The earlier PvP recording's
      31 calls also replay exactly. Four native engine contracts cover opening, complete self-play, battle move reasons
      and field stats; native Rust identity checks pass for absolute and relative engine paths.
- [x] The rebuilt Windows package passed native updater activation; the deliberately broken update remained
      inactive. Both archive component inventories verify. Native current/all-retained exports contain 7/21 entries,
      pass ZIP integrity and credential/home-path checks. A missing Desktop DLL disables Start with repair guidance;
      restoring it permits revalidation. Linux workspace: 583 tests, strict Clippy and docs checks pass.
- [x] Initial Windows window sizing: the old 1080×760 window hid its footer on the 1280×800 VM. A centered
      1000×640 default now keeps Version, GitHub and Help visible without maximizing; native DWM bounds fit the
      1280×752 work area. Desktop state tests and strict Clippy pass; Iced's own sizing/position controls are used.

v0.0.4 release preparation (2026-11-10):

- [x] README and illustrated launcher guide lead with release downloads and the current four-page UI. Fresh Windows
      screenshots under Wine show v0.0.4, automatic starter setup, settings, independent hosting and diagnostic export.
      Obsolete browser-join/login-field pictures are removed; all four GUI images ship in both application bundles.
- [x] The old-release upgrade path explains complete backups, selecting the existing data folder before hosting,
      transactional SQLite import, preserved accounts/credentials, private invitations and the single public TLS port.
      CLI instructions, issue-help links and report forms point to the appropriate GUI guidance.
- [x] 523 workspace tests, strict Clippy, four headless-helper tests and documentation checks pass. Both archives build;
      component hashes, archive integrity and every bundled guide link/image are checked. The Windows GUI under Wine
      started its own scratch server and launched the real game; a fresh player received a selected 40-card starter.
      Close game kept hosting alive. Native Windows UAC/protected-folder and separate-machine checks remain open.
- [x] Published [v0.0.4](https://github.com/usersina/yo3-revival/releases/tag/v0.0.4) from `d0f482f` after approval;
      the [release workflow](https://github.com/usersina/yo3-revival/actions/runs/42868619870) passed. Downloaded both
      public archives and verified release-note SHA-256 checksums, integrity, component manifests, guide links and
      screenshots. The latest-release endpoint returns v0.0.4; its tag still points to the verified release commit.

Launcher scope and consistency (2026-11-10):

- [x] Four pages: Play, My server, Activity and Settings. Server selection/Add server share one section; connection
      editing is inline. Headings/dividers replace nested panels; hosting status, logs and modals retain useful boundaries.
      Native help tooltips explain accounts, keys, sharing, interfaces, game installation and direct launch. Wine prefix
      controls appear only on Linux; private :90 checked Linux at 900×650 and the actual Windows build under Wine.
- [x] Hosting accounts/invitations are separate from the Play account. Per-section Save/Cancel cannot apply unrelated
      drafts; Start uses saved configuration. Live: an unsaved port change did not affect the listener, and creating,
      selecting and exporting UXGuest left Play on UXHost. Advanced hosting Save/Cancel stay visible while scrolling.
- [x] Complete game/component readiness, first-setup Continue, actionable setup help and visible direct-launch state.
      Missing/updated owned loaders can be repaired without replacing foreign mods. Bundled helpers must exist and match
      their release manifest; no developer fallback for a packaged direct helper. Regression tests first reproduced that
      fallback. Live: missing loader repair, changed-DLL fail-fast, repaired original-executable login and managed Play
      reached the game main screen; cleanup confirmed unchanged executable/INI hashes.
- [x] Saved connection discovery/trust/test/edit/removal pass live. Loopback/listener addresses are not offered to
      friends; local play remains available. Local process status does not claim remote reachability. Firewall automation
      and manual certificate controls are removed from the GUI; OS guidance and automatic identity maintenance remain.
- [x] One current/all-retained log-export dialog with scope/size/date preview. The final Windows GUI exported a private
      invitation and both ZIP scopes through native dialogs; ZIP integrity, different inventories, credential exclusions
      and home-path redaction passed. Hosting survived manager exit/reopen and Windows GUI reattachment. The final
      Windows bundle also started its own server and launched the real game to main as UXHost; Close game kept hosting.
- [x] 518 workspace tests (including 240 duels), desktop flow regressions, Clippy, workspace check, four headless-helper
      tests and documentation checks pass. Linux/Windows bundles build; actual staged-window activation succeeds on both
      Linux and Windows under Wine. Local test tags are not published releases.
- [ ] Native Windows protected-folder/UAC behavior, friends on separate machines and the first published GUI-to-GUI
      automatic update still need platform/release verification. Firewall mutation is outside the launcher's scope.

Launcher refinement and updates (2026-11-10, `feat/launcher-ux-updates`):

- [x] Retain Iced with standard widgets, Lucide SVG icons/notices, grouped primary actions and collapsed advanced
      options. Private display :89 verified the normal layout and 900×650 minimum; the overview screenshot is refreshed.
      Navigation stays usable while jobs run; modal guards and account/connection refreshes preserve unfinished input.
- [x] Visible version/build, GitHub link and asynchronous startup/manual release checks. Stable semantic versions,
      platform assets, bounded metadata and HTTPS origins are checked; development builds are never auto-downgraded.
      Live GitHub lookup reports v0.0.3; no test release was published. Offline/rate-limit/slow/oversized responses have tests.
- [x] Explicit review → Download & restart, cancellable streaming progress and SHA-256 verification. Complete bundles
      are unpacked into private version folders with path/link/size checks and component manifests; original files and
      user data stay in place. SQLite records the active/previous version only after the new window acknowledges readiness.
      Failed, missing or mismatched readiness cannot activate; verified installs can be retried and shortcuts route forward.
- [x] Both local `v0.1.1+local` review bundles pass actual packaged window/activation checks on private :89 (Linux and
      Windows under Wine). These are local test versions, not published releases. Managed Play reached the real game's main
      screen as UXYugi and Close game ended its authenticated session. One cold Wine start under build load timed out before
      mod readiness; retry reached main, and the failure remained visible in Activity. Default displays/data were untouched.
- [x] Workspace check/Clippy, the full contract/240-duel suite, focused updater/UI regressions, four headless-helper
      tests and documentation links pass. Archive tests cover changed hashes, traversal, Windows aliases, links, retries,
      original data preservation and failed startup. Both bundles include the icon and dependency license notices.
- [ ] Native Windows update/UAC behavior and a future published GUI release's full GitHub download still need
      platform/release verification. Live release discovery, bounded download fixtures and full local bundle activation
      are covered separately; Wine does not establish native Windows firewall behavior.

Launcher usability phase (2026-11-10, implemented on `feat/desktop-launcher`):

- [x] Address-first discovery and remembered identities; existing invitation/profile credentials preserved. Private
      display :88 showed discovery and first-use identity confirmation by IP with no certificate file; metadata contracts
      cover expiry, key changes, same-key renewal, wrong names and bounded responses.
- [x] Shared build/protocol/DLL requirements, preflight and DLL readiness before game login. Static preflight rejects
      wrong/missing/changed files before authentication; injector readiness precedes account login and game resume.
      Live: private :88 game reached the main screen as UsabilityYugi after readiness interface 2 was acknowledged.
- [x] Reversible direct-start loader; `yo3.exe` and INI hashes stay unchanged. Private :88 reached the main screen
      from the original executable, and a missing DLL showed its expected path, accepted a matching file and required
      restart before login. Named/ordinal imports, Unicode paths, stale readiness and foreign-mod refusal are covered.
      Gate callback `0x4699B0` reads only host/port;
      login dispatcher `0x469C00` uses error codes and `0x46D050` selects fixed local UI strings. A custom requirements
      dialog/file picker needs local code; do not invent a server message field.
- [x] Advanced interface binding (new GUI setups default all IPv4), one public port, retained local-only upgrades and
      optional firewall elevation (removed in the scope refinement below). Live: selected eno1 listener and local game main screen on :88; key retained during
      automatic identity maintenance. Windows helper cross-checks and pure command/argument tests pass; native UAC and
      real firewall mutation remain untested, so the user's host policy stays untouched.
- [x] Session-indexed diagnostic logs, bounded retention and redacted current/all-retained ZIP exports. Private
      checks verified continued server logging after manager exit, reattachment, different current/all inventories and
      valid ZIPs without saved account keys, private keys or home paths. Wine helpers use a cross-platform heartbeat.
- [x] 493 Rust tests and four headless-helper tests pass; workspace check/Clippy and documentation checks are clean.
      Both review bundles build, their component hashes match, and game files/credentials are absent. The packaged
      launcher reached the real client's main screen on private :88; offline-server and missing-DLL paths blocked login.
      The Windows GUI exported both current and retained-history ZIPs through its native file picker under Wine; CRCs,
      exclusions and redaction passed. Loader removal restored the original game folder's executable/INI hashes.
- [ ] Native Windows UAC/protected-folder installation and separate friends' machines
      still need platform/user-driven verification. Firewall mutation is no longer an application feature. Wine and cross-compilation do not establish those results.

Next DLL candidates, after launcher usability:

- [x] Skip the unused original login form: **ONLINE** opens player selection through the same native connection
      and reply handlers. The mod guards the one-shot `StartLogin` call at `0x46964B`, keeps saved fields untouched,
      and leaves the original executable/Flash files unchanged. The faster flow exposed premature local gate EOF
      (null logger at `0x535210`); the proxy now retains that socket until client close or launcher shutdown.
      Shared C/32-bit Wine contracts and a proxy lifetime regression protect this path. Fresh Documents data reached
      player selection, Back/re-entry and the main screen on private Xvfb without a form click; starter setup still works.
      Direct launch of the original executable also reached the main screen using the installed loader and Windows
      helper under Wine; executable/INI hashes stayed unchanged. All 525 workspace tests and strict Clippy pass.
      Native Windows gameplay was verified later (Windows 11 native completion, above: a complete NPC duel).
- [x] Initialize a legal starting deck after player login only for a fresh local profile; preserve existing
      files and selections. The first trunk reply supplies legal candidates after collection/rentals; the required mod
      uses native validation, serialization and cache reload, then sets an empty default selection. Any existing deck
      or saved selection blocks setup, even an invalid one; a durable per-player marker prevents regeneration after manual deletion. Contract tests and
      the portable DLL policy protect ordering, ownership/banlists, repeat login and preservation. A fresh private Wine
      player reached a live NPC duel without opening Edit Deck; the selected starter had 40 cards.
      Live checks also preserve a custom selection and an unfinished deck, isolate the second player, and retain an
      intentional deletion after reconnect even with an empty selection. All 523 workspace tests pass; check/Clippy,
      DLL/loader contracts and Linux/Windows cross-builds pass. Native Windows gameplay was verified later (Windows 11,
      above: a fresh player received its starter and entered matchmaking).
- [x] Sync editor saves without requiring a duel selection (2026-11-13). The connection DLL (`tools/mod/deck-upload.h`)
      redirects the editor save's call to `0x415610` (`0x415A4D`, inside `0x4159B0`) and sends the record it makes as
      Select Deck does, `0x1F4F {update_type 1}` with the deck and no `duel_id`; the server keeps it unchecked and
      unanswered (the editor reloads its list on `0x22CA` and opens a dialog on `0x22CB`). Live on two headless clients
      of one account: New and Save → overwrite reached the server, and the other machine's Load Deck listed and loaded
      the deck, also after a server restart. A machine that already has a deck of that name keeps its own copy.
- [x] Diagnose the client black-screen wait when the server hangs, then add bounded failure feedback (2026-11-13). A
      dropped connection crashed the game: every failed receive logs through the client's network error logger
      (`0x82D214`), which this build never creates (`0xC0000005` at `0x535210`, live with the server killed mid-duel;
      the "black screen" was the crash). The connection DLL now fills it with a logger that writes nothing
      (`tools/mod/netlog.h`): live, "You have been disconnected from the Duel Server.", OK, "You have been
      disconnected from the server.", OK, the title screen. A host gone without closing (asleep, its network lost)
      now drops too: the launcher's connections use TCP keepalive (45 s, then 4 probes 10 s apart; not checked
      live, it needs a dead network path). A server process that hangs but keeps its connections open still leaves
      the duel waiting with no message (live with SIGSTOP); the client has no timeout of its own.
      Fixed 2026-11-16 (the roadmap's item, moved here): the launcher's relay asks the server's discovery every 15 s
      while the game is connected and closes the game's connections after 3 unanswered in a row
      (`yo3_launcher::Liveness`); live with SIGSTOP in an NPC duel, the disconnect dialogs came between 60 and 90 s
      later and the game reached the title. The same on the Windows 11 VM (Desktop, an NPC duel on a host server joined
      with an invite link), and ONLINE reached the map again once the server was resumed.
- [x] Local profile collisions for identically named players on different servers (2026-11-13). Local decks, `.y3p`
      and the starter marker live in `Documents/Yu-Gi-Oh! ONLINE 3/players/<name>/` (`tools/mod/starter.h`
      `starter_local_path`), and every server's players start as "Duelist". The client looks Documents up only with
      `SHGetFolderPathW/A(CSIDL_PERSONAL)` then appends the folder name (`0x52B93F` and its narrow twin); the DLL
      answers those per server (`tools/mod/documents.h`): the launcher passes `YO3_SERVER_ID` (16 hex digits of the
      host's key, `Endpoint::server_id`, kept across certificate renewals and address changes; the direct loader gets it
      in its ready file). The first server played on claims the original folder (`revival-server.txt`), others get
      `Documents/YO3 Revival/servers/<id>/` with `options.y3o` copied. Live (isolated prefix and Documents copy): server
      A claimed the original folder and kept its decks, server B got a new folder with only its starter deck, and A
      logged in again to the original. Desktop's reset and backup still act on the original folder only.

Desktop manager (2026-11-10): `yo3-desktop` supplies an Iced `yo3-revival` application with game-folder setup,
local play, saved remote connections, independent server controls, live account creation/add-player/export,
single-file private invitations, certificate updates and activity logs. Server state uses SQLite with a transactional
one-time JSON import; preferences and connections use a separate launcher database. Workspace tests cover
migration retry/preservation, live manager operations, certificate identity and game-control lifecycle.
On private Xvfb :88, the GUI started its server, created two accounts while running and launched the real client to
the main screen. The GUI also joined a second server as RemotePlayer while its own server stayed hosted. Keeping
hosting across manager exit/reopen passes after separating the server's process group. Unicode game and DLL paths
have injector regression checks. Windows cross-build and GUI checks under Wine succeed, including the embedded
font, native invitation picker/import, saved connection and TLS connection check. Native Windows GUI testing passed
later on Windows 11 (above); separate friends' machines remain open. The Linux bundle also starts its server with the
bundled engine (Node and the sidecar then, `yo3-engine` since v0.0.10) from outside the checkout; both platform
archives exclude private credentials, databases and game files.

Desktop bug reporting (2026-11-12):

- [x] One review dialog publishes an issue and linked text diagnostics through the registered GitHub App, with device
      sign-in, automatic version/system/error evidence, optional filtering and a visible public-sharing notice.
- [x] OS credential storage and token refresh; private SQLite receipts, restart recovery, cancellation and concurrent
      posting guards prevent blind duplicate uploads/issues. Oversized evidence fails before upload.
- [x] 83 focused regressions pass; Desktop Clippy is clean. Native Iced layout checks cover sign-in, review, progress,
      uncertain results and recovery at 900×640 and 1000×700. Linux and Windows release builds pass.
- [ ] Player verification of real GitHub sign-in and issue/Gist publishing, including native Windows credential storage.
      HTTP/vault checks used mocks; no player diagnostics were uploaded during development.

Headless display fix (2026-11-10): cold Xvfb startup releases captured pipes immediately, keeps diagnostics in
its instance log and reuses an existing display. Regression tests cover cold startup, reuse and failed startup;
they run in the release checks without an X server or game. Live: the UI monkey's capture path on private `:88`
returned in 1.02 s, then reused that display in 0.19 s, with no timeout.

Authenticated launcher milestone (2026-11-10): the server accepts game connections only over validated TLS. The
required DLL redirects the original client through private launcher endpoints without changing its binary or INI.
Two real clients on one IP logged in to different accounts, matched, reached the field and displayed the win/loss
results when the turn clock expired. Both downloaded their duel logs through TLS. Named/ordinal Wine hook tests pass; a failed injection prevents game startup.
Regression coverage includes ticket expiry/replay/roles, certificate/name failures, logout and cross-launcher duel
claims. The full suite passed 454 tests; clippy is clean. A 200-plan authenticated fuzz run, including restart,
reported no failures. Linux and Windows bundles build; the Windows launcher authenticated under Wine.
Setup and migration: [authentication.md](authentication.md). This completes the login milestone of
[issue #1](https://github.com/usersina/yo3-revival/issues/1); visual mods remain separate work.

Documentation review (2026-11-10): all ten tracked Markdown files checked for navigation and current setup.
README routes joining, local play and hosting to complete platform-specific commands. Corrected certificate setup,
source paths, backup coverage and stale milestone/protocol descriptions. A fresh Linux bundle authenticated its
launcher on alternate ports; 454 tests and clippy passed. Local links, anchors, image paths and table structure pass.

Review fixes (2026-11-10), each with a failing regression test before the implementation:

- [x] Trade confirmations belong to the current offers: an offer change clears both approvals, and final answers
      before both Ready marks are refused. Tests: `trade_contract` `changing_an_offer_withdraws_every_confirmation`,
      `a_final_answer_before_both_ready_marks_is_refused`. Live TCP: the stale answer was refused, both collections
      stayed unchanged, then two fresh approvals executed the changed offer once.
- [x] A refused player deletion leaves friends, ignores, waiting mail, rentals and team membership intact. Eligibility
      is checked against the current accounts before cleanup. Tests: `player_contract`
      `a_refused_last_player_deletion_preserves_their_social_data`, `a_team_leader_cannot_be_deleted_even_with_another_player`.
      Live TCP: the last-player deletion was refused and fresh friend, ignore, mail and rental replies were unchanged.
- [x] Key-only accounts use the same saved collections as address accounts: trades complete, rental offers are
      checked for ownership, and trunk requests refresh cards changed by another session. Three red-to-green tests
      in `trade_contract` and `rental_contract`. Live TCP: two `/join` accounts traded, an older session refreshed its
      trunk, and a rental refused an unowned card before accepting an owned one.
- [x] Duel ids do not grant membership: outsiders cannot upload a deck, cancel another pair's match with an invalid
      deck, or receive its duel-server handoff. Three red-to-green tests in `regulation_contract`. Live TCP: outsider
      uploads were refused without cancellation or handoff; both matched players still entered normally.
- [x] Hosted duels retain their chosen banlist after acceptance, in the match push, handoff and server deck check.
      Tests cover both a restricted duel under an unlimited login and the reverse. Live TCP: both clients received
      the chosen regulation in the match and handoff; the same starter was refused under banlist 4, accepted under 3.

Server-hardening verification (before the launcher migration): 451 workspace tests passed, clippy clean, and no
broken documentation links. The traced stock client on private display `:78` logged in, opened Edit Deck, selected a deck for Seto Kaiba, received
`0x22CA` and the `0x22C4` handoff, and reached turn 2 without an exception. The handoff's host, port and match type
were found by the tracer. This was an opening-turn check; no full manual duel was played in this fix session.

As of 2026-11-10 the server covers the client's game features: M0 to M2 (research, a stable world, an instrumented
client) and M5 (duels) are done, M3 (social) and M6 (play with friends) are done apart from checking on real friends'
machines. M4 (accounts, collection and economy) is implemented; the connection DLL sends Edit Deck's saves to the
server, so decks follow a player without a duel. Two duel problems found in the screenshot session are settled (one fixed, one hardened and watched). What is left is
tracked as `[ ]` boxes in the sections below and in "Open questions and guesses".

| Where                                                                                                                   | What it is                                                               |
| ----------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| The dated sections (overnight plan, Windows VM test, robustness review, monkey testing, screenshot session, duel check) | What each work session did and found                                     |
| M0 to M6                                                                                                                | The milestones, each ending in something checked against the real client |
| Open questions and guesses                                                                                              | Every value we picked without client evidence, to revisit                |
| Leads                                                                                                                   | Ideas outside the code                                                   |

The dated work sessions below are historical snapshots. Their old raw ports, IP-based accounts and join-page
instructions were superseded by the TLS launcher migration in M4; use [the guide](guide.md) for current setup.

## ▶ Overnight plan (2026-11-07): everything left, end to end

Goal: finish what the client can use, then hand over for the real friend test. Each slice goes the usual way
(evidence, failing test, code, live check on the headless clients, docs, its own commit fast-forwarded into `main`),
most valuable first. Research for the later slices runs ahead in parallel (read-only).

1. [x] Duels: an extra deck summon seen live (Synchro, materials picked in the card list); [x] the Number, Type and Attribute declarations
       (dialog kinds 11, 5, 7) and card name declarations (the card list's searchable kind `0x4C`); [x] options that
       are a card's own strings (the prompt table's 400–495 labels)
2. [x] Duels: a spectator through a match's later duels (live, no change needed); settled without code: chain
       chances outside timely ones (EDOPro's "always chain" asks with no card able to respond, which this client's
       Activation Message option has no setting for) and a server-side deck check (done later, see M5; the client checks sizes,
       ownership and the banlist itself; only a modified client gets past it, out of scope for friends)
3. [x] NPC experience (`npcbin`): wins against an NPC unlock its higher levels; every NPC enabled (`premium`), on
       its series tab, the four gated ones willing to duel
4. [x] D-Mail between players, kept for players offline
5. [x] Main Menu screens: Card Album, Rental Card List, My Profile, Duel Log, Leaderboard, BOOSTERPASS, each with
       what the server knows (collection, records, duels played)
6. [x] Teams (create, join, leave, members, team chat, Create Duel's Team limit) and user events (create, join, a
       knockout of event duels)
7. [x] Player search criteria: language, manner level, status, event, chat room, country (the account's setting)
8. [x] Shop: protectors and avatar items for BP; card trade and card rental between players
9. [x] A Windows server build (cross-compiled) in the release bundle, with the friends' guide updated
10. [x] Final: full test run (250 tests, clippy clean), every flow seen live during the night on the final code paths
        (and a last Auto Duel match and single duel, which caught the 0x1785 re-queue), the release bundles rebuilt
        (Linux and Windows); [ ] then the real friend test (M6 exit)

Not possible in the stock game protocol: logins with a user id and password (the client never sends
credentials; the required revival launcher now authenticates accounts over TLS; the delete dialog's password prompt is local too). (Corrected later: the client does have Create Player and
Delete on Select Player, `0x1F4A`/`0x1F4B`, now answered.)

## ▶ Windows VM test (2026-11-08): what a real Windows client turned up

The user played the real client natively on a Windows 11 VM (its own address, its own account) against a headless
client, through the Linux release bundle's `run.sh`. Findings, in the order they came:

- [x] `yo3.ini`: only the gate line was changed, so the patch check went to Konami and the game never connected. The
      friends' guide now says all five lines change, how to edit a file in Program Files, and a browser check.
- [x] The host's firewall (firewalld's `libvirt` zone) blocked the VM; friends over the VPN (trusted zone) aren't
      affected. Noted in AGENTS.md.
- [x] No banlist by default (the user's choice); `--regulation` picks one.
- [x] The required mod prepares a legal local starting deck after login automatically (2026-11-10), and
      the login news describes this behavior.
- [x] When the rules engine can't run (then: Node.js missing or older than 22.18 or the engine not fetched; since
      v0.0.10: the `yo3-engine` program or its data files missing, or the program not running), the server logs an ERROR
      at start, the login news and the join page say duels are unavailable, and the launchers (`run.sh`, `run.cmd`,
      `engine/fetch.sh`) stop before starting a server whose duels would all end as draws.
- [x] Attacks and activations from any field slot but the first were ignored and the duel stalled: the client sends
      a field card's command as (zone slot, index 0).
- [x] Set Spells/Traps lay sideways like set monsters (ocgcore's face-down defense position).
- [x] No way back from an attack's or a card's target, or a chain list: cancelable lists now need no pick (kind 1),
      and the list's own script then takes a right-click as "decide with nothing picked", which cancels (its OK
      button never shows; a click on a card still decides at once when one is allowed). Live: right-click withdrew an
      attack and the monster could still attack.
- [x] The opponent's Set Spell/Trap showed blank white once activated: it now moves onto its own slot with its row.
      Live: Spellbinding Circle and Magic Drain showed their art on the other client.
- [x] The Graveyard pile showed a card back on both clients, even with cards moved in face up: a pile draws its top
      card's face only when that card's table entry has the flag of command 1000's uid top byte. Graveyard and
      banished cards now carry it. Live: both Graveyards showed their top card on both clients, also after a card left
      from under the top, and hovering one previews it.
- [x] An attack position monster offered "to Attack Position" too: a position change now offers only the entry that
      fits (to Defence in attack, to Attack in face-up defense, Flip Summon face down). Live: Giant Orc in attack
      position offered only "Change to Defence Position".
- [x] An attack on an empty field asked nothing (EDOPro asks only when a monster could be attacked instead): a direct
      attack now asks the original's "Attack your opponent directly?" first (**guess**: the original asked every
      time). Live: No went back to the battle commands (the question came again on the next click), Yes dealt 2700.
- [x] The Graveyard couldn't be opened. Now Confirm (the menu's bit 11, which highlights a pile) sits on both
      players' Graveyards and banished piles and the player's own extra deck, and opens a view-only card list under
      the original's own titles ("Opponent's Graveyard", "Your Extra Deck", ...); a right-click closes it and gives
      the field back. Live on both clients.
- [x] Card target lists had no message: EDOPro's HINTMSG_* hints for destroy, equip, face-up (Spellbinding Circle's
      target), discard, return, Set, control, show and position changes now read as the client's own prompts. Live:
      "Select card to destroy." (MST), "Select a monster to equip." (Gravity Axe).
- [x] Found while checking: an opponent's Set card in a target list drew nothing and couldn't be clicked (MST couldn't
      hit a Set card; an attack on a Set monster would have been stuck the same way). Such lists now open as the
      client's card-back kind (`0x4A`). Live: MST listed and destroyed a Set Spellbinding Circle. **Limitation**: that
      kind shows every card of the list as a back and can't be backed out of, so in a list of face-up and Set cards
      the player can't tell them apart.
- [x] Found while checking: a pile's commands were looked up at index 0 only, so an extra deck summon or Graveyard
      effect of any card but the pile's first was unreachable. They now sit at index 0, and with several cards able the
      card list asks which (the original's "Select the monster(s) to Special Summon from your Extra Deck.").
- [x] Found while checking: tokens never showed (Scapegoat's Sheep Tokens were invisible, so they couldn't be seen,
      attacked knowingly or used). EDOPro's tokens have no Konami id; the engine now names them and the server shows
      the client's own token card of that name. Live: four coloured Sheep Tokens on both clients; one destroyed by an
      attack shattered and left the field.
- [x] Testing aid: `--duel-time 0,0` turns the clocks of duels between players off (live checks run slower than
      180 s a turn).
- [x] Checked live in three more duels between the headless clients (to the end at 4000 LP): Pot of Greed, Change of
      Heart on a Set monster (it moved to the taker's side; its menu offered only Flip Summon), Man-Eater Bug's flip
      effect, Book of Moon, an attack on a Set monster (the card-back list), Dark Hole, Black Rose Dragon's wipe with a
      chained Spellbinding Circle, Monster Reborn from either Graveyard, Mirror Force, Witch of the Black Forest's
      deck search, a three-link chain, and WINNER / LOSER with the records on both clients.
- [x] Cards an effect reveals (EDOPro's MSG_CONFIRM_CARDS, e.g. Witch of the Black Forest's "show it to your opponent")
      weren't shown to the opponent: they are now, through HandShow (`0x13`): a hand card shows at once, a searched
      card when it reaches the hand. Live: the new card flipped to its face in the opponent's hand row and the info
      panel named it (recorded frames). Revealed Set cards and Deck tops still aren't shown (open).
- [x] A target list of face-up and Set cards opened as the card-back kind `0x4A` (every card a back, no way out): it now
      opens as kind 4 with per-card table flags, so face-up cards keep their faces, Set cards are backs and a right-click
      backs out. Live: Giant Orc's attack list showed a back and a face; right-click withdrew it; a click on the back
      attacked the Set card.
- [x] A monster whose position an effect changes right after its summon (Stumbling) stayed upright on its owner's
      screen. Reproduced live on the VM round (2026-11-08, Yugi headless against the VM): Goblin Elite Attack Force and
      Giant Orc, summoned under the VM player's Stumbling, stood upright on Yugi's screen (and stayed so through later
      changes: Enemy Controller to attack, Goblin's own change to defense) while the VM showed them right. Their batch
      was the summon move (attack), RunSummon `0x38`, ChainSet, ChainRun and `0x1C` to defense, in one burst; `0x1C`
      waits only for the card manager, so it ran while the summoner's summon effect played (`0x4FB7F0` keeps a pending
      effect mode per card, `+0xDC`). Now, within a batch, the summon move carries the position its card turns to
      (`settle_positions`), so no turn overlaps the effect. Test: `a_monster_turned_right_after_its_summon_lands_in_its_new_position`.
      Then the same round showed more: the VM player's own monsters (Lily, Reflect Bounder, Giant Orc) turned by their
      own Stumbling stayed upright on the VM too, even with a question splitting the batch, while Yugi saw them turn.
      So a player's own summoned monster ignores in-place turns on its owner's screen, whatever the timing; a card that
      arrives by a move is drawn in its position. A monster's turn now also moves it onto its own slot in the new
      position (with its row) before the 0x1C. Test: `a_monster_that_changes_position_moves_onto_its_own_slot`.
      Live check pending.
- [x] The summon effect played at the leftmost monster zone, not the summoned monster's: RunSummon / RunSpSummon's
      first value is the card's place (`player | zone << 1`, `0x514E5A`), not only the player.
- [x] The swords over the possible attackers stayed after a Battle Phase with no attack: BattleEnd now goes whenever a
      Battle Phase ends (`0x4F8E40` takes them down).
- [x] A direct attack showed no sword (the user, VM round): BattleAttack's target zone `0xFFFFFFFF` plays nothing, while
      any zone from 5 plays the direct cut-in and the strike `0xCB` (`0x4F8430` state 3). Direct attacks now go at the
      defending player, zone 16. Live check pending; an attack on a monster plays the cut-in and strike already.

## ▶ Robustness review (2026-11-08): what three code reviews found, and the fixes

Three reviews of the server looked for what one client (or one bug) could do to everyone. Each item was checked against
the code first, then fixed test first (`crates/yo3-server/tests/robustness_contract.rs` and the unit tests beside the
code); the evidence is the test named in each line.

P0, crashes and stalls:

- [x] 1 Nesting depth: `Message::decode` stops at 16 levels (`Error::TooDeep`); one 1 MB frame of 200,000 nested
      messages overflowed the stack and aborted the process before login. Tests: `codec.rs`
      `deeply_nested_messages_are_refused_not_a_stack_overflow`, `robustness_contract` `wire::a_crafted_…`. Live: the
      crafted frame sent to the running server, which went on answering a login.
- [x] 2 Poisoned locks: every hub, table and directory lock goes through `lock.rs` (`Locked::locked`, recovering from a
      panic). The clock pass runs in `spawn_blocking` (a panic in a pass is logged, not the end of the clock) and a table
      that panicked, under its lock or in its tick, ends its duel as a draw and goes. Tests: `duel.rs`
      `a_poisoned_hub_…`, `a_table_that_panicked_…`.
- [x] 3 Engine failure: when the engine process (the Node sidecar then, `yo3-engine` since v0.0.10) dies, hangs or
      can't start, both seats (and the NPC duel's player) get a draw
      end (command 2 {3, 0}), the match is reported once as a draw and the engine is dropped. Tests:
      `an_engine_that_dies_mid_duel_…`, `…cannot_open_the_duel…`, `…in_an_npc_duel…` (a proxy sidecar that dies on
      cue).
- [x] 4 Blocking: engine calls time out after 30 s (`engine.rs`, a reader thread; the hung engine is killed, then 3
      applies); connection handlers run under `block_in_place`, the clock on a blocking thread, and a table whose lock
      is busy is skipped (`try_lock`). Tests: `engine.rs` `a_sidecar_that_never_answers_…`, `duel.rs`
      `a_table_that_is_busy_is_skipped_…`.
- [x] 5 Prompts with no answer: `MSG_SELECT_SUM` is answered (the smallest set of cards that makes the sum, exact or
      "at least with none to spare", counting a card's two levels; the client's card list for it is not made: it takes the
      automatic answer), and a client's card name declaration with no dialog is answered; the other prompt types all
      had answers. A prompt that comes back identical 8 times, or more than 10,000 answers between two client choices,
      ends the duel as in 3. Tests: `translate_contract` `a_sum_prompt_is_answered_…`, `robustness_contract`
      `a_prompt_the_core_keeps_refusing_…`, `the_same_goes_for_an_npc_duel`.
- [x] 6 A player leaving before the engine started (janken, turn order, deck select, between a match's duels after a
      draw) now sends the other seat command 2 {1 won, 14 disconnected} and its result screen (`0x2009`) with the records
      unchanged; only a duel that began is counted. Tests: `a_player_leaving_before_the_duel_started_…`,
      `…in_the_turn_order_choice_…`.
- [x] 6b (2026-11-13) Live, that wasn't enough: the janken screen ignores command 2 and `duel_end` 1, so the player
      whose opponent left at the janken stayed there for good (a hand picked got no answer). Its `0x2009` now has
      `duel_end` 4 (`front::duel_left`): "Bob has disconnected.", OK, the WINNER panel with the records unchanged, Next,
      the map. The turn order choice is the same scene (`0x518631`) but wasn't checked live; a player arriving after its
      match ended still gets `duel_end` 1 (not reproduced live). Test: `an_opponent_leaving_at_the_janken_…`.
- [x] 7 A duel connection arriving after its match ended gets no table: it is told (command 2) and closed
      (`Hub::ended`). Test: `a_second_player_arriving_after_the_first_left_…`.
- [x] 8 `Hub::leave` ends a match of the leaving player that has no table (the other player is sent out as at a
      refused deck, `0x2009` duel_end 3, and an event's round goes on with them as the winner). Test:
      `a_matched_player_whose_client_dies_before_the_duel_frees_the_match`. Not done: removing an offline entrant from an
      event's list on leave (the round start already forfeits a player who is gone).
- [x] 9 The turn order (0xD) is taken once per janken, at the table and against the CPU (a second 0xD, or a janken
      after it, opened another engine process each time). Test: `the_turn_order_is_taken_once`.

P1, data integrity and stuck state:

- [x] 10 A side file that doesn't parse (friends, mail, teams, rentals, records, events) is renamed
      `NAME.corrupt-<time>` and logged as an error, and the server starts empty; the start-up backup skips files that don't
      parse (so repeated bad starts never rotate the last good copy out). `accounts.json` still stops the start with the
      parse error, as before. Tests: `store.rs`, `a_corrupt_side_file_is_kept_aside_…`.
- [x] 11 `next_player` and `next_user` are saved with the accounts; deleting a player also clears them from the friend,
      ignore and request lists, waiting mail, rentals (as lender or borrower), team invites and the team. Tests:
      `accounts.rs` `player_ids_are_never_reused_…`, `player_contract` `a_deleted_player_leaves_the_friends_…`.
- [x] 12 Team invitations (made and received) end when the player disconnects. Test: `team_contract`
      `a_team_invitation_ends_with_a_player_who_disconnects`.
- [x] 13 Trade and rental: a player in either scene can't invite or be invited, an acceptance refuses (a "no" to the
      inviter, `0x2BDC`/`0x2D55`) when either side is in a scene now, and ending a scene removes every one of the
      player's. Tests in `trade_contract` and `rental_contract`.
- [x] 14 A trade's four updates are one `Directory::update_players` (one save, all or none). Test: `accounts.rs`
      `several_players_change_together_or_not_at_all`.
- [x] 15 A purchase debits the stored BP under the directory lock (`Directory::charge`). Test: `accounts.rs`
      `a_charge_takes_from_the_stored_bp_…` (the race itself can't be made in a single thread).
- [x] 16 The engine is dropped when a duel is reported, abandoned, left or timed out (also covered by 3 and 6).

P1, network hygiene:

- [x] 17 Accept loops back off (50 ms doubling to 2 s) after an error; a connection silent for 180 s is closed (the
      client heartbeats every 30 s; `Config::idle_timeout`) and so is one that stalls inside a frame; a frame's buffer
      grows 16 KiB at a time as its bytes arrive (at most the 1 MiB frame cap per connection). The HTTP endpoint gives
      a request line 10 s. Test: `wire::a_connection_that_goes_silent_…`. Not done: a limit on the number of connections.
- [x] 18 The packet log writes at most 2048 bytes of a packet in hex (plus `raw_len`), 256 characters of a text, 64
      fields and 32 items per message. Test: `log.rs` `a_huge_packet_is_logged_in_part`.
- [x] 19 `0x1F4F`: any update that names a duel passes the deck check; update_type 1 is refused as before, any other is
      ignored (nothing kept, answer `0x22CA`) so a Card Swap can't bring a deck the check refuses (it only takes a deck of
      the same cards in the match anyway). Each deck list is cut at 100 rows and a deck name at 64 bytes. Tests:
      `regulation_contract` `the_deck_check_applies_to_every_update_that_names_a_duel`, `a_decks_row_counts_are_capped`.
- [x] 20 A failed `0x1F4C` takes the old registration offline, and until a player is selected only the login and
      Select Player requests (`0x1F47`-`0x1F4C`) and the heartbeat are answered. Test:
      `a_failed_reselect_drops_the_old_registration_…`.
- [x] 21 A deck entry remembers the address of the front connection that brought it and a duel connection from another
      address that names the player is closed (`DuelSession::with_peer`). Test: `a_duel_entry_is_claimed_only_from_…`.
      Friends behind one NAT share an address, but each entry still belongs to its own player id.
- [x] 22 Caps: an avatar blob 256 bytes (else `0x2CF6`), speech lines and comments 200 bytes, a mail's title 128 and
      body 2048, a form's fields (user event, hosted duel, NPC duel rule) 64 fields of 256 bytes, one unfinished event per
      host (`0x33F5` for a second) and 100 on the server, one hosted duel per player, 32 rule sets per session, 256 card
      list picks. Tests: `what_a_client_can_make_the_server_keep_is_capped`, `mail_contract`,
      `translate.rs` `the_picks_of_a_card_list_are_capped`.
- [x] 23 `price * count` is `checked_mul` (refused with `0x1C25`); the language and manner level shifts in player search
      are `checked_shr`. Tests: `shop_contract`, `search_contract`.

Skipped as the review allowed: mail deleted before the client fetched it; accounts made for any address (how friends
join). Live (release build, two headless clients, scratch data directory): the crafted nested frame left the server
answering; an Auto Duel between the two clients went from the match through Select Deck and the janken to the result
screens and the evaluation dialog (Chiron's direct attack at 1000 LP); a trade between two more accounts (raw protocol
from `127.0.0.2` and `127.0.0.3`, the real clients being busy in the duel) invited, accepted, refused a second scene
for the inviter (`0x2BD8` 106), both OK, both yes, `0x2BCA` and the trunks. Not done live: the trade scene on the real
client (unchanged by this work), a sidecar that really hangs (covered by the engine test).

## ▶ Monkey testing (2026-11-08): two monkeys, what they covered and found

Tools: `crates/yo3-monkey` (protocol monkey, run through `tools/monkey/protocol-monkey.sh`) and
`tools/monkey/ui-monkey.py` (the two real headless clients); how to run them is in AGENTS.md (Commands).

Protocol monkey (a supervised server on a scratch data dir; plans from a seed and the packet logs' real requests,
replayed in order and shuffled, fields mutated, random and garbage frames, drips, reconnects, plans as the clients of
four accounts, floods, HTTP junk; a canary logging in and listing players; rss/fds/threads/data-dir sampling; panic and
ERROR scan; Auto Duel pairs and NPC duels played with random commands, picks, dialog results, phase buttons, leaving at
random moments; SIGKILL and restart on the same data):

- fuzz seeds 1-1500: 49,464 messages; http-only 400 plans; 1500 client addresses (`addrs`); a flood of 400 connections
  every 12 s in every soak.
- soaks (24 or 20 connections plus duel pairs): 300 s x2 (about 0.9 M messages each), 600 s multi-account (79,423 plans,
  3.1 M messages, 99 duel pairs, 58 duel results), 2400 s (131,160 plans, 5.1 M messages, 237 duel pairs, 81 results),
  180 s with 7 SIGKILLs (1.2 M messages). Duel-only: 40 pairs (71 duel connections, 54 began, 33 results, 4,207 random
  actions). Peak server rss 205 MB, 455 fds, which fall back to 14 fds; canary p99 under 175 ms (a 24-connection load).
- Result: no panic, no ERROR, no death, no stall, no fd leak, no corrupt data file after crashes, clean restarts.

UI monkey: 40 min (seed 3): 4,845 actions (clicks, random clicks, right clicks, drags, keys, typing), 6 Auto Duel rounds,
12 duel connections, 8 duel results, clients killed mid-duel and logged in again; no crash, no dialog, no server
trouble, no stall. A second pass of 20 min (seed 4): 2,249 actions, 3 Auto Duel rounds, 6 duel results, no failure. The
Documents folder was restored and verified identical after each run.

Findings:

- [x] 1 The packet log grew without limit (2.6 GB in five minutes of a client that only sends). It now rotates at
      128 MB and keeps four files per run. Test: `log.rs` `the_packet_log_rotates_and_keeps_only_its_newest_files`.
- Monkey-side, not server bugs: Delete Player and Create Player (`0x1F4A/B`) changed the account the canary logged in
  as (a deleted Kaiba: no reply to `0x1F4C`, as designed), so the monkey leaves them out; a canary refused while the
  monkey itself kills the server is expected.
- Historical issue, resolved by required TLS profiles: one account per client address meant new addresses kept making accounts (about 2 KB of file and 40 KB
  of memory each; 1500 addresses were fine). Only a spoofing client could do this over TCP. Rotation is per run: a
  server restarted often keeps four files each time.
- Open, client (crash fixed 2026-11-13, see "Diagnose the client black-screen wait"): with the server frozen (SIGSTOP)
  the client shows no "no response" dialog within 60 s; the UI monkey's OCR check for that dialog was not exercised live because the server answered every
  request. OCR itself reads the client's text (tested on the Duel Menu).
- Real-client requests the server answers with nothing: duel `0x200A` (the first seat waits for the second, by design)
  and `0x200C` (duel messages that only produce commands). Nothing else was UNHANDLED.

## ✅ Screenshot session (2026-11-08): two things seen playing NPC duels

Found while playing Kaiba Corporation duels on the headless client for the README's screenshots (Elemental Heroes
and Miracle Magic official decks). Both are traced below.

- [x] Magical Hats (a Trap, chained to an attack) "stalled" the duel: after "Yes", the target pick works, then a
      list of 17 Spell/Traps shows; picking one only marked it and no OK button showed. Traced live (2026-11-08):
      the engine asks MSG_SELECT_CARD min 2 max 2, the list is right (kind 6, max 2) and the second pick decides at
      once; the hint never says two picks are needed. Fixed by naming the count on every list that needs two or more
      picks ("Select 2 card(s)."). See "Card lists" in the protocol notes.
- [x] A card's art went wrong once (Mystical Space Typhoon with Call of the Haunted, then a Normal Summon of
      Elemental Hero Sparkman showing the Typhoon's art). Not reproduced: the move streams of this chain replay
      consistently in a contract test and the packet logs of the session show no move whose row differs from its
      table entry. One way the mirror can go wrong was closed anyway: a card leaving a hand, Graveyard or banished
      pile was taken at the engine's sequence without checking its id; it is now taken by its id when another card
      sits there (a warning logs "mirror out of step" if it ever happens). If the art goes wrong again, look for
      that line in the server log.

## ▶ Duel check (2026-11-09): the client's view checked against the engine

After the client crash at `0x516185` (an engine hand shuffle the server didn't follow put the client's hand out of step,
and a card left it by the wrong index; see the crash history in
[client-internals](client-internals.md#crash-history-and-the-rule-each-one-taught)), a program now looks for that class
of bug instead of a list of cases:

- **A model of the client** (`crates/yo3-server/src/duelcheck.rs`): the hand lists, field slots, pile counts, card
  table and each card's place word, as DuelCardManager keeps them after the commands the server sends, built only from
  the client's code (each rule cites its address; see "Moves out of a hand go by index" and the paragraphs after it in
  [protocol](protocol.md)). It notes the client going wrong as it happens (a hand card taken out by an index holding
  another card, a HandShuffle with an empty index) and compares every hand, slot and pile with the engine's real field
  (the engine's read-only `state` op) after each engine step.
- **Self-play** (`duelcheck::selfplay`, `tests/duel_check.rs`): two seeded random players (any summon, Set, activation,
  attack, chain, pick or answer the engine offers) duel through the engine and a translator, decks drawn from a pool of
  searches, discards, hand and deck churn, control changes, swaps, flips, hats, tokens, Synchro and Xyz Summons; one
  duel in three as against a player (the opponent's hidden cards without rows), every fourth starting at 2000 LP. 240
  duels run in `cargo nextest run --workspace` (`YO3_CHECK_DUELS=n` per test for more); 400 more seeds were played
  while fixing. `tests/duelcheck_model.rs` checks the model alone.
- **In the server** (`--duel-check`, a testing aid): every NPC duel and table checks each step and logs `ERROR duel
check` with the difference (once per duel). The protocol monkey's `duel` and `soak` runs start the server with it.
  Proved by a server built with a translator broken on purpose (the opponent's draws dropped): ERRORs in every table and
  NPC duel, reported by the monkey as failures. The GUI's detailed diagnostics also enables it on the next server start.

What it found (covered by `translate_contract.rs` and the dedicated regressions below):

- [x] Preserve counters on control changes (Breaker/Snatch Steal, confirmed on both running clients) and dynamic
      stats on field moves/swaps (engine-discovered contract regression). Counters remain on their card object;
      moving it must not erase them or reset displayed values to printed ones.

- [x] Expanded validation (2026-11-10): independently query LP, current/base monster stats and counters; compare
      turn/phase events with translated commands. Unknown messages fail, while known unsupported mechanics are
      explicitly recorded as `[YO3 GAP]` rather than silently treated as covered. New regressions prove detection
      of dropped LP/stat/counter/turn/phase changes.
- [x] Actual-client snapshots: the required DLL independently reads slots, visibility, ordered hand UIDs, pile
      counts, cached LP/stats and per-card counters after card/battle/chain activity settles. Shared schema vectors
      and a synthetic-memory mutation harness run in workspace tests; 32-bit Wine tests also check hook guards.
      The report requires an acknowledgement for every checkpoint; absent, duplicate, superseded, unreadable and
      timed-out snapshots fail validation. This establishes cached state/visibility, not every pixel or legal menu.
- [x] Deterministic engine recordings under `--duel-check`: final deck order, seed, every input/answer and state
      query, plus SHA-256 fingerprints of sidecar/core/bindings/scripts/database/card IDs and the Node version (since
      v0.0.10 the `yo3-engine` identity: the program, its core commit, scripts, database and card ids).
      Existing bounded diagnostic sessions hold chunked recordings. `duel-replay.py` verifies exact replay with
      matching dependencies and rejects incomplete recordings. This replays the engine, not game UI actions.
- [x] Live proof on two isolated Wine clients: 35 native checkpoints through Fortress protection and
      Debris/Fortress/Quillbolt → Stardust; another 15 through Breaker's counter, Snatch Steal and a lethal direct
      attack to the result screen, including the final 0-LP checkpoint. No missing/failed acknowledgements,
      engine/model errors or crashes in those runs. All 61 engine calls of the counter duel replay exactly from
      the redacted indexed server session. Workspace: 547 passed, 1 skipped; check, strict Clippy, release build,
      mod/loader harnesses, helper tests and documentation links pass. Executable/INI hashes stayed unchanged.
- [ ] Complete menu/effect coverage and automatic native UI replay/minimization. Known reveal/reversal/disabled-zone
      gaps remain visible; neither the random corpus nor matching state hashes proves all card interactions.

- [x] Yusei battle protection (2026-11-10): Fortress Warrior and Shield Wing survived in the core but vanished in
      the client, leaving occupied, targetable slots. MSG_BATTLE's destroy flag precedes limited protection;
      BattleRun no longer hides from that provisional flag. Confirmed destruction moves now shatter through
      CardVanish. The model now follows BattleRun's hide bits, closing the gap that missed this issue.
      Real-core regressions cover both views, face-up/Set Fortress Warrior, Shield Wing's two protections and later
      destruction, plus legal Debris/Fortress/Quillbolt → Stardust and correctly rejected Debris/Max Warrior.
      The three original Yusei decks are loaded from installed game data for 24 seeded checks across both seats
      (28 battles), alongside the ordinary 240 mixed-deck checks. All 533 workspace tests and strict Clippy pass.
      Live on two private Wine clients: Regained Bonds PvP finished at 0 LP with Shield Wing still visible after
      protected attacks; a controlled duel kept Fortress Warrior visible with no battle damage, then used it with
      Debris Dragon and Quillbolt to summon Stardust. Both views showed all three materials in the graveyard and
      Stardust's subsequent battle destruction of Debris correctly. Both duels reached the result screen at 0 LP,
      with no duel-check differences or client crashes.
      Detailed GUI diagnostics also starts the hosted server with `--duel-check` on its next start.

- [x] Magical Hats (MSG_SHUFFLE_SET_CARD 36) ignored: the client showed the cards under the wrong hats. ocgcore-wasm also
      misreads the message; the engine now reads the shuffled zones back. CardSwap `0x1B` trades the cards.
- [x] Creature Swap (MSG_SWAP 55) ignored: each monster stayed on its old side. CardSwap `0x1B`; **confirmed live**.
- [x] A token whose control changed (Snatch Steal on a Sheep Token) vanished instead of moving.
- [x] Xyz materials read as moving into the Extra Deck (ocgcore-wasm gives the Xyz Monster's location), and a detached
      one as leaving its monster's zone (which would clear the monster's slot on the client). Now off the field with
      CardVanish and moved on from an empty slot (shape; see "Xyz materials" in protocol).
- [x] Exchange of the Spirit (MSG_SWAP_GRAVE_DECK 35) ignored: both piles kept their old counts.
- [x] (Before the checker, the crash itself: MSG_SHUFFLE_HAND 33 ignored, and moves out of a hand named the engine's
      index; fixed in ac0afd8.)

The engine message types the translator leaves alone, and why (the audit):

- No card changes place: hints, waits, relations (CREATE/RELEASE_RELATION; targets and equips are followed, as hover
  markers), coin and dice, chain negations and disables, MSG_SET (the move that follows does the work), RPS results, AI
  names. Disabled zones (FIELD_DISABLED 56) are shown since 2026-11-13 (1006, see "Duel windows" below).
- Only the Deck's or Extra Deck's order changes, which the client never sees (the Deck is a count; cards leaving the
  Deck or Extra Deck are found by id): SHUFFLE_DECK 32, REFRESH_DECK 34, SHUFFLE_EXTRA 39. A face-up Deck (REVERSE_DECK
  37, DECK_TOP 38: Convulsion of Nature) and revealed top cards (CONFIRM_DECKTOP 30) are shown since 2026-11-13.
  CONFIRM_EXTRATOP 42 is not: no card of the client's makes it.
- [x] Places change, not followed, and never will be with this client: no card of the client's 4,702 scripted cards
      calls Duel.RemoveCards (REMOVE_CARDS 190) or Duel.ReloadField (RELOAD_FIELD 162), TAG_SWAP 161 belongs to tag
      duels (not played here), and the client has no Xyz Monster (an Xyz material attached from a hand or pile is
      logged). They still fail the duel check if they ever come.
- [x] Equips and lasting targets (EQUIP 93, CARD_TARGET 96, CANCEL_TARGET 97) shown as hover markers between the
      cards (1017, see "Card relations" in protocol); the duel check holds them to occupied slots.
- [x] Hovering a Spell/Trap shows its markers too (checked live 2026-11-13, `--duel-deck 807,581`: hovering the equipped
      Axe of Despair drew the yellow ∞ on Vorse Raider, and the other way round). The hover pick (`0x50B510`) gives a
      Spell/Trap slot as `zone << 8` like a monster's; the earlier failure was before the relations' places were fixed.
- [x] Magical Hats live (2026-11-13, against Joey): activated in his Battle Phase, its target and two Deck cards picked,
      the shuffle sent as CardSwap, the Battle Phase ended with no warning or crash. Exchange of the Spirit (15 cards in
      each Graveyard) is held by the self-played duels only. Xyz can't come up: the client has no Xyz Monster (0 of the
      4,702 scripted cards).

## ▶ Connection DLL wave (2026-11-14): issues #10–#13

The four player-facing items the stock client can't do but our required connection DLL can, shipped together with one
mod interface bump (`MOD_ABI` 3), so friends update once. Each has contract tests and a live check on the private
clients.

- [x] #10 Duel dialogs show the server's own text: `0x7A12 {slot, text}` on the duel connection, named as duel prompt
      ids `0x3F00 + slot`, which the DLL answers past the end of the prompt table (`tools/mod/dialog-text.h`). Option
      labels (the Select dialog, up to four), the Synchro, Xyz and Link Material prompts and EDOPro's other hints
      without a client text, a card's own string as a hint, a card's own Yes/No question. Live: Pyramid Energy's two
      options as labels (the ATK one answered right), Gaia Knight's materials under "Select the monster(s) to use as
      Synchro Material.". Not seen live: a card's string as a hint, a Yes/No question's line, Xyz/Link (the client has
      none). Kept for Destiny Draw (#1): any text in a dialog's message or labels.
- [x] #12 NPC duel logs: the server keeps them (from whoever went first's side), the DLL lets DuelResult fetch them
      (`tools/mod/npc-duel-log.h`). Live: fetched after a duel against Seto Kaiba, listed, replayed to the end.
- [x] #11 The client says when a batch's animations have played: the server ends the waited-on player's batch with
      `0x5F1 {seq}` before its prompt, the DLL's duel observer answers `0x7A13 {seq}` once the scene has settled after
      it, and that player's clocks count from the answer; the allowance stays the fallback (no answer, or one more than
      30 s late). Live (Auto Duel, two private clients): a summon's answer came 4.4 s after its batch against a 1.45 s
      allowance, and both clients' clocks were re-counted from it; the opening took 16 s against 8.7 s.
- [x] Native Windows 11 (VM build 22000, 2026-11-14, the Windows Scripts bundle from main against a scratch server on
      the host; ASLR put the game at `0x00b60000`): "mod interface 3 ready" with every hook installed; Pyramid Energy's
      choice window showed both options in the card's words and the ATK one gave 2400; the NPC duel's log downloaded
      (`GET /duellogs/…dlog 200`) and was saved under the player's `duellogs\myduels`; in an Auto Duel against a Linux
      client every `0x5F1` was answered (3 of 3, the Windows player's own prompts among them) while the turn clock ran.
- [x] #13 Early rental return: the Borrowed tab's Return button. The shipped `rentalrecord.swf` wires `borrow_btn1` to
      `BorrowReturan` but never places it, and RentalRecord registers no such callback. `tools/mod/rental-return.h`
      attaches the movie's own `btn_main01` (a return arrow) as `borrow_btn1` through GFx on the Borrowed frames, adds
      its click to the frame's `click_return`, registers `BorrowReturan` (wrapping Accept `0x481D70`), which sends
      `0x7A14 {rental_id}` and greys the row, and keeps rental pushes from the open screen, which would otherwise
      store its re-asked lists past its vectors. Three vtable entries, no code or movie bytes; `MOD_ABI` stays 3, so
      v0.0.13+ servers take it unchanged. No confirmation (the client has no question text; 14282 "Return these cards
      now." is the help line). Live (2026-11-14, two private clients): Bravo returned Alpha's rental ("rental 1:
      returned early by its borrower"), Alpha lent the same cards again, the row greyed, a second press and a press with
      no row sent nothing, a shop rental returned the same way, the button hid on the Lent tab and came back, and
      Alpha's open Lent tab survived both pushes. Native Windows 11 (VM build 22000, the Windows Scripts bundle from
      main, ASLR): "mod interface 3 ready" with the three slots guarded; a shop rental's row, its Return button under
      the list with its help line, "rental 1: returned early by its borrower", a second press sent nothing, the button
      hid on the Lent tab, the reopened list showed the rental over with no cards, and closing the game left no crash.
      A Deck rental's three lists are still not seen live.

## ▶ Website links, titles and official events (planned 2026-11-15)

From the UI survey (every map tile and menu, 2026-11-15): what works is recorded above; these never did. Split by what
they need: anything a host's own server can do now, and what only makes sense on a public server with many players.

**Now, on any server:**

- [x] The old website links. Leaderboard (`http://www.yugioh-online.net/v3/events/rank_info?country=`, opened at
      `0x46FC14` with ShellExecute), team ranking (`…/v3/events/ranking/team/?country=`), the BOOSTERPASS page
      (`…/v3/bpass/index/`) and the title screen's Official Website open Konami's domain, which no longer resolves; if
      someone registered it, every click would go to them. The connection DLL wraps the game's `ShellExecuteA` import
      (`tools/mod/web-links.h`, logic tested by `web-links-test.c`) and sends any link to Konami's old sites to the
      host's server, `/web/` plus the old path, through the launcher's local relay; the server's `web.rs` has a page for
      each (what this server has, nothing to fill in yet), and the TLS transport allows `/web/` (`public_http`). Same
      interface (MOD_ABI 3): a player who updates gets the pages, the host needs v0.0.18. Live (2026-11-15, the test
      prefix's browser a recording script): Leaderboard opened `…/web/v3/events/rank_info?country=GB` ("There is no
      leaderboard on this server yet."), Official Website `…/web/`, both served by the scratch server.
- [x] Titles earned on any server (catalogue kind 10, 160 titles; before, only BEGINNER DUELIST). `titles.rs` holds the
      rules (thresholds are ours, the client says only "many"; listed in playing.md); each side's translator collects
      a duel's stats (`Translator::stats`: summons, Spells and Traps by card kind, the lowest LP, the win's reason; a
      match's duels merged); the hub counts them per player (`Player::counters`, kept in the accounts) and
      `award_titles` adds new titles to the player's items at a duel's end and after an Avatar Settings save, announced
      in chat; the client's refresh `0x2CEE` takes the player from the accounts. Tests: `titles.rs`,
      `titles_contract.rs`. Live (2026-11-15): a loss to Syrus earned RECKLESS DUELIST ("You earned the title…"), listed
      in Avatar Settings with GAME MASTER from `grant-title`. Not earned yet: KING OF DESTRUCTION (meaning unclear),
      MR. 1 TURN SURRENDER, MARITIME PILOT (invites), the second Jaden titles (TRUE JADEN FAN, MAGNET FOR DESTRUCTION,
      THE SEEKER OF TRUTH), Téa's and Jim's (not NPCs here), and the event and Championship ones (below).
- [x] A host command to grant the staff and promotion titles by hand: `yo3-server grant-title PLAYER TITLE`, `titles`
      lists them (guide.md).
- [x] Research only (2026-11-15, read in the client, nothing run): what the official events and the Championship expect.
      Three scenes, not one (`0x46FA60`, MenuSelect 20/21/22 to main states `0xA`/`0xB`/`0xC`): Championship is
      TournamentScene (`0x4CB570`, `+0x2D8`=0), Official Event is OfficialEventScene (`0x4B0110`), User Event is
      UserEventScene, which opens TournamentScene with `+0x2D8`=1.
      - Official Events: five kinds (texts 15211–15276), each premium, Special Pack prizes: GUNSLINGER (single, win
        streak), DUELIST TRIAL (single, wins), EVOLUTION MATCH (match, stars), ULTIMATE MATCH (match, stars), ANNIVERSARY
        TRIAL (single, wins). The `0x177B` list (`0x4B1060`) keeps items with `official`≠0; `event_name_type` 1–5 is
        Gunslinger, Trial, Evolution, Anniversary, Ultimate; it reads `status` (10/11 coming soon, 12 running, 13
        running and joinable), `event_start`, `event_end`, `player_num`, `event_id`. Joining: `0x1784`→`0x1785` needs
        `join_id`, `server_id` (non-zero, or Participate never matches: `0x4A3F70`), `event_score` and the echoed
        `event_id`; Participate `0x1798 {event_id, join_id}`, cancel `0x17A2`, leave `0x178E`; the match arrives as the
        usual `0x1978`. The lobby polls `0x1780 {event_id}` every 60 s (`0x4B0B70`). After a duel, `0x2009`'s
        `score_<player_id>` becomes `event_score` (DuelResult's star effect). My Profile shows `tp`, players `tprank`:
        neither is sent today.
      - Championship: setup (`0x4CBD70`) takes the first `0x177B` item with `event_type` 10 and `status` 12, then the same
        bracket requests as user events (`0x1784`, `0x32C9`, `0x32CA`, `0x32D5`, `0x32CB`). Without one the MC
        (`champ_mc.swf`, speech sets at `0x78FCD8`, texts 31000–31039) says it has not started: our state today.
        `0x32FB.tournament_id` < 17 is a 512-seat preliminary (the 64 blocks of 8 of `0x32D5`), ≥ 17 the 16-seat Final;
        `0x32FB` also carries `championship_id`, `year`, `season`. Extra pushes: `0x32D0 {phase, status}` (the entry draw,
        text 15360), `0x32D1 {lot}` (15361 in, 15362 not). The Y.O.C titles follow 512 → 16 → 8 → 4 → 2 → 1.
      - Konami's 227 readable duel logs: `event_type` 10 (`official` 1) is the Championship, 5 (`official` 0) a user
        event; 11 (match) probably Evolution Match, 4 (on the anniversary weekends) probably Anniversary Trial, 3 Trial
        or Gunslinger (guesses).
      - Unknown: prizes and Special Pack contents, the formats' thresholds, `status` 10 versus 11, the official kinds'
        `event_type` numbers, the entry draw's rules.

**Later, with a public server and enough players:**

- [x] A leaderboard and team ranking page from real wins and losses (2026-11-19, see [Official Events and the real leaderboard](#2026-11-19--official-events-the-stadium-and-the-real-leaderboard-18-16)).
- [x] Official Events (Stadium, 2026-11-19): the Duelist Trial and Gunslinger formats (wins, win streaks over a period), host
      scheduled, much of it on the User Event code; their titles (TRIALIST … ULTIMATE GUNSLINGER, the CHAMPION ones).
- [x] Official Events, smallest slice first: the Stadium list and lobby (`0x177B`, `0x1785` with `server_id`, `0x1780`),
      then Trial and Gunslinger matching on the Auto Duel queue with per-player counters as `event_score`, then the
      Match formats with stars.
- [ ] The Championship (Tournament Map): a host-scheduled `event_type` 10 event on the user-event bracket code, with the
      `0x32FB` Championship fields and the draw pushes; a 512-seat preliminary needs far more players than a small
      server has (a smaller block count, guess). Y.O.C WINNER / FINALIST.
- Not possible: the map's Arcade and Team Meeting Place tiles (`btn5`, `btn6` have no handler in `main.swf` and no screen in the game).

## ✅ Summon animations (2026-11-15): Tribute, Fusion and Synchro as the original showed them

A player asked for the original's summoning effects. The client's DuelSummon component (Tribute, Material and Tuning
commands `0x2A`–`0x32`) and the Fusion and Synchro animations (RunFusion `0x3A`, material list 1015/1016) were never fed.
Details in protocol.md, "Tribute, Fusion and Synchro Summons".

- [x] Tribute, Material and Tuning effects before the materials' moves, Konami's parameters (Tuning's level and Tuner
      flag, the Tuners first). Tests: `a_tribute_summon_plays_its_tribute`, `a_synchro_summon_tunes_its_materials`,
      `a_synchro_summon_tunes_its_tuner_first`, `a_fusion_summon_plays_its_materials_and_the_fusion` (translate_contract).
- [x] The Fusion and Synchro animations as the Extra Deck monster arrives, with its material list; the summon line's
      kinds 1, 6 and 8. The Tuners come from the client's card kinds (`Card::tuner`, golden test).
- [x] Live on the private client: Polymerization (Flame Swordsman), a Synchro Summon (Gaia Knight from Krebons and
      Giant Orc) and a Tribute Summon (Summoned Skull); the duel check and the full card sweep pass. Two crashes found
      live and fixed on the way: the Synchro animation needs the Tuner tuned first and the material list.
- [x] Flip Summons (the line with kind 4, RunSummon with 1) and Contact Fusions (RunFusion kind 1, no Material commands),
      as Konami's logs show them. Tests: `a_flipped_card_of_the_opponent_shows_its_row_first`,
      `a_contact_fusion_plays_the_fusion`. Live: Bestiari's Flip Summon cut-in, Gyzarus' Fusion animation.
- [x] Looked into and left out, with reasons in protocol.md: Reset (Konami's server marked materials during the choice),
      the variant-1 tribute effect (never sent), `0x45` (no handler), kind 5 against 6 for other Special Summons (the
      engine doesn't say which came by their own procedure), Ritual Summons (none in Konami's logs).

## ✅ Avatars (2026-11-14): Avatar Settings' parts, and the Millennium Eye against Pegasus

Every avatar feature checked end to end on the two private clients: Avatar Settings, buying an item, wearing it,
saving it, and what the other player sees.

- [x] Avatar Settings' part lists were empty but for the colours: it lists only owned parts and titles (pbin bits), and
      the free ones were never owned. Every player's own record now owns the catalogue's free entries (`sub` 1 and 2 of
      kinds 1, 2 and 10: 53, with the BEGINNER DUELIST title). Tests: `every_player_owns_the_free_avatar_parts_and_titles`
      (contract) and the catalogue's golden test. Live: 6 hair styles, 6 eyes, 3 clothes, the duel disk and the title
      listed; Spiky Hair, Rough and Bakura's Accessories worn and saved, the title shown.
- [x] A changed look reaches what others see at once: the hub's copy of an online player's record (an opponent's
      vsPlayerData, a user event's bracket, a duel log's side) was made at login only. Test:
      `a_new_look_is_what_others_see_at_once`.
- [x] Checked working, unchanged: buying an avatar item ("You have acquired Bakura's Accessories!", 100 BP), the shop's
      preview model, the Dialogue, Greeting and Animation lists, and the new look on the janken screen and the duel
      field for both players (Auto Duel).
- [x] The game has no Millennium Puzzle item (no character outfit carries it), but "Bakura's Accessories" (84 male,
      342 female, Facial Accessory 2) is the Millennium Eye over the left eye. Pegasus can't read a player wearing it:
      his bot plays without `sees` (`npc::against`), and his chat says so (`blind_greet`, `blind`, `blind_lose` in
      `npc_lines.txt`). Tests in `npc.rs` and `banter.rs`. Live: against Alpha wearing it, "Is that... my Millennium
      Eye? Where did you get that, Alpha-boy?" and "I can't read a thing!"; against Bravo without it, his usual greeting
      and "My Millennium Eye tells me you're holding Enemy Controller."
- [ ] Titles other than BEGINNER DUELIST (159 in the catalogue, "THE AFRO KAISER", "THE CARD ENTHUSIAST", …) are
      earned by something the server would decide; none is awarded yet.

## ✅ Duel windows (2026-11-13): every choice and reveal the client can show

Every choice the server used to make for the player and every engine event the client wasn't shown, measured with the
card sweep (`YO3_CARD_SWEEP`, the duel check's round trip now covering positions, declarations and orders), researched
in the client and Konami's own logs, then built where the client can show it and live-checked on the private client.
Across 1,200 self-played duels of 600 cards, the only choice still made for the player is where a summoned, Set or
activated card goes, which Konami's server made too.

- [x] Placement centre out (2, 3, 1, 4, 0), as in all 129 placements of Konami's logs (was: first free from the left).
- [x] DUEL OPTIONS' Auto Card Placing OFF (2026-11-15): the player picks the zone of a summoned, Set or activated card
      (the server ignored the option before; the client only reports it). Live and tested; see "Places" in protocol.md.
- [x] Zones an effect takes (Ground Collapse, Seismic Shockwave, Ojama King and Knight, Mystical Cards of Light,
      Numbing Grub, Senet Switch): the client's own prompt, then a click per zone. Live: the clicked zones came back.
- [x] Unusable zones shown (1006, a red cross): live, Ground Collapse's two zones.
- [x] Chain order and card order (Big Eye, Gishki Chain, Fruits of Kozaky's Studies): the card list's ordered pick.
      Live: Big Eye's first click became the next draw. The engine answer had a stray count byte, never sent before.
- [x] Revealed Set cards, a Deck's revealed top cards (Ancient Telescope, Reversal Quiz, A Cat of Ill Omen and 21 more)
      and a face-up Deck (Convulsion of Nature), with Konami's own sequences. Live: Ancient Telescope, Convulsion.
- [x] Changed Types and Attributes (13 and 17 of the client's cards: Zombie World, DNA Surgery, Scroll of Bewitchment):
      the monster's record. Live: Scroll of Bewitchment's LIGHT on the label and in the panel.
- [x] Synchro material lists under "Select the card to send to the Graveyard."; two more selection hints in the
      client's words. Live: Gaia Knight from Krebons and Giant Orc.
- [x] A card's option texts the client has no label for, in the chat window (unit-tested with the real card
      database; not seen live).
- [x] The avatar's reveal line (`0x46`) for a Set card flipped to activate and a hand card's effect.
- [x] Duel clocks start after an allowance for the animations just sent (**guess**, see the guesses table; contract
      and table tests, not seen live between two players).
- [x] The number dialog's "Declare monster level." only for a Level (Big Eye's count read as a level).
- [x] Found on the way: a token equipped as a card (Allure Queen LV3) stayed shown after leaving; the sweep can now
      replay one card's duel alone (`YO3_CARD_SWEEP_OFFSET`).
- [x] Found on the way, and ours after all (2026-11-14, issue #9): Brain Research Lab's extra Normal Summon stopped
      the duel with a script error. The core stops after the summon's hint with the Lab's operation already queued, its
      argument (the summoned monster) waiting; the engine's field report then queried the monsters, a value function
      (Insect Queen's ATK) took that argument, and the operation ran without its card. Queries now set the queue aside
      (`crates/yo3-engine/src/query.cpp`); engine test `the_steps_queries_leave_the_cores_pending_arguments_alone`.
- [x] A wider card sweep (2026-11-14, every card with three seeds, 14,052 duels) found two more. Card Trooper's "how
      many cards" lists its numbers largest first (3, 2, 1), and the number dialog's answer took the first option at
      least as large, so 2 was sent as 3; it now takes the smallest such option (translate_contract). Double Spell's
      script recurses forever when the opponent's Graveyard holds two Double Spells (each one's activation check asks
      the other's): ProjectIgnis' current script, not ours; fixed by an override, below.
- [x] Card script overrides (2026-11-14, the first slice of issue #7, cards played by their 2010–2012 text): the engine
      loads a script from `engine/overrides/` (tracked, AGPL like the scripts) before ProjectIgnis' of the same name;
      both release editions ship it (`tools/engine-files.sh`, checked by `tools/test_package_editions.py`) and the
      engine's `identity` fingerprints it with the scripts, so a recorded duel replays only on the same overrides.
      Goyo Guardian takes any Tuner, as the client's own text (CARD_Desc, golden test) says; EDOPro's script wants an
      EARTH Tuner (sweep, 10 seeds: summoned in 0 duels before, 2 after). Double Spell's activation check no longer
      copies another Double Spell while one is being checked: before, the two in the Graveyard checked each other until
      Lua's C stack overflowed, and with one in hand the idle prompt didn't come in ten minutes. Engine tests
      `goyo_guardian_takes_any_tuner_as_its_2010_text_says`, `double_spells_in_the_graveyard_dont_check_each_other_forever`.
- [x] Errata overrides (2026-11-14, issue #7's second slice): 21 more cards play by the client's CARD_Desc where
      today's text (and ProjectIgnis' script) changed it. No once-per-turn limit: Sangan, Witch of the Black Forest
      (nor the lock on the added card's name), Sinister Serpent (nor the later banish), Rescue Cat (nor the negation),
      Dark Strike Fighter (nor the Main Phase 1 condition), Catapult Turtle, Goddess of Whim, Brionac (which takes
      either player's cards) and Mind Master (which can't Tribute a Mind Master). Once per turn for each copy, not by
      name: Ancient Fairy Dragon, Dewloren, Second Coin Toss. Dark Magician of Chaos adds its Spell when summoned, and
      what it destroys by battle is redirected; Disk Commander's draw is mandatory, every time; Exchange of the Spirit
      needs 15 in your own Graveyard, with no once-per-Duel limit; Makyura's Traps-from-hand is not an effect that
      activates, from any sending, for any number of Traps; Ring of Destruction takes any face-up monster in either
      turn, both players taking its ATK at once; Chaos Emperor Dragon counts every card sent, with no lock or limit;
      Temple of the Kings allows every Trap the turn it is Set, and any Extra Deck monster; Mausoleum of the Emperor is
      a summon procedure (pay as you Normal Summon/Set), not an effect the turn player activates; Imperial Custom's
      Continuous Traps can't be destroyed by anything. Each override is today's script with those parts changed and a
      `yo3-revival override:` comment quoting the client's words, listed in `engine/overrides/README.md`. Engine tests
      in `crates/yo3-engine/src/session/errata.rs` (a small scripted-duel driver, `Play`): 21 tests, each checked to
      fail with only its own override removed (Imperial Custom has none: it differs only for destruction by a rule or
      cost). Full card sweep (one seed of every card): 4,684 duels, 0 failures. The 11 changed cards whose effect
      wasn't activated there got 10 seeds more (40 for Ancient Fairy Dragon, Dewloren and Dark Strike Fighter): 0
      failures, and each effect activated in 1-5 duels except Makyura's (it doesn't activate; summoned in 9),
      Dewloren (never summoned: its Synchro wants WATER non-Tuners) and Mind Master (its only other Psychics in the
      sweep's Deck are Mind Masters, which its 2010 text won't Tribute).
      Left as they are, the client's text matching today's: Spiritual Energy Settle Machine, Ultimate Offering,
      Blue-Eyes Ultimate Dragon, Allure of Darkness, Spiritual Earth Art - Kurogane; and Rampaging Rhynos, Storm
      Shooter, Alien Infiltrator and Senet Switch, whose ProjectIgnis pre-errata scripts differ only in when the zone
      is chosen (a ruling, not the text).
- [x] Errata overrides, third slice (2026-11-14): the cards a scripted pass found (CARD_Desc against the database's
      text and ProjectIgnis' `(Pre-Errata)` entries in `cards-unofficial.cdb`). Crush Card Virus checks the opponent's
      draws until the end of their 3rd turn, with no Deck destruction or damage shield; Brain Control takes any face-up
      monster; Necrovalley lets a Graveyard card use its own effects ("except for their own effects"); Darkness
      Approaches keeps the battle position; Imperial Order is paid, optionally, in your own Standby Phase only; Future
      Fusion sends its materials on activation; Ultimate Tyranno must attack first and attack every monster (from
      ProjectIgnis' `pre-errata/c511003009.lua`, flagged only in face-up Attack Position at your Battle Phase's
      start); Red-Eyes Darkness Metal Dragon has no limit on its own Special Summon and a per-copy "Once per turn";
      Twin-Headed Behemoth's End Phase summon is mandatory; Night Assailant can return another Night Assailant. The
      Union cards share one fix, `aux.AddUnionProcedure`'s own old-rule switches: Y-Dragon Head, Z-Metal Tank and
      W-Wing Catapult (`true`: Attack Position, 1 Union per monster, battle-only protection), Heavy Mech Support
      Platform, Armored Cybern, Machina Gearframe and Machina Peacekeeper (`true, false`: the same, protecting from
      any destruction, as their "would be destroyed" says); every other Union in the client already used the old
      rules. 13 more engine tests (`session/errata.rs`), each failing with only its card's override removed (each
      Union in its loop). Checking Necrovalley showed a loop: under ProjectIgnis' Necrovalley, a Sinister Serpent with
      no limit at all was negated and triggered again forever (the Standby Phase's event comes again after each
      chain), so Serpent keeps a per-copy once per turn, which is what one Standby Phase a turn gave in 2010.
      Full card sweep (one seed of every card): 4,684 duels, 0 failures; 10 more seeds of the 10 changed cards not
      activated there: 0 failures, Machina Gearframe, Machina Peacekeeper, Heavy Mech Support Platform and Red-Eyes
      Darkness Metal Dragon activated in 2-6 duels each. The sweep's Decks hold no X-Head Cannon, V-Tiger Jet, Cyber
      Dragon or Fusion materials, so Y-Dragon Head, Z-Metal Tank, W-Wing Catapult, Armored Cybern and Future Fusion
      can't be used there (summoned in 9-10 duels, the Unions); Ultimate Tyranno's effects don't activate (summoned in
      9). The engine tests cover those.
      Left as they are: Gilasaurus (the same effect; whether the opponent's summon starts a chain isn't in the text),
      Wulf, Lightsworn Beast (today's "Must be Special Summoned by a card effect" only rules out summons that aren't
      card effects, a Fusion or Synchro Summon, which it can't get anyway), Sorciere de Fleur (the client's "can only be activated once per turn" is already by name).
- [ ] Issue #7 stays open for whatever players find next: the scripted pass catches limits, numbers and ProjectIgnis'
      known pre-errata cards, not every ruling. The shop's exchange, Special Packs and card rental are issue #8 (done
      2026-11-14, see M4).

## ▶ Higher resolution (2026-11-14): issue #1's sharp 4:3

[Issue #1](https://github.com/usersina/yo3-revival/issues/1) asks for the game drawn larger and sharp, 4:3, e.g.
1440×1080 on a 1920×1080 screen. Destiny Draw, the issue's other half, waits for its own rules.

- [x] Research: the Direct3D 9 device and back buffer, the window and its procedure, the viewport and 3D camera,
      Scaleform's per-movie viewports and the mouse paths, in [client internals](client-internals.md#rendering-the-window-and-the-mouse).
- [x] The connection DLL's opt-in mode (`tools/mod/resolution.h`, `YO3_RESOLUTION`): the game keeps its 1024×768
      frame; the window and back buffer are larger, the game's viewports, scissor and cleared rectangles are scaled
      into them, and the mouse, cursor and IME are mapped back. Byte-guarded; a bad value or an unsupported game
      stops startup (`stage=mod-resolution`). Tests: `resolution-test.c` and `tools/mod/test.sh`.
- [x] Settings: `yo3-launcher --resolution` (Scripts' `play` passes it through), Desktop's Game setup → Display.
      Tests: `resolution_reaches_the_game_only_when_asked`, `resolution_is_saved_in_its_normal_form_and_old_settings_mean_off`,
      `resolution_choices_show_the_saved_size_even_one_set_by_hand`.
- [x] Live under Wine with DXVK (private Xvfb 1920×1080): 1440×1080, 1600×900 with bars, `auto`, the game's Full
      (a borderless 1920×1080 window) and 1024×600; map, deck editor, dialogs, NPC talk, janken and duel field drew
      and answered clicks where they should (details in client internals).
- [x] Native Windows 11 (VM, 1280×800 screen, `--resolution auto`, 2026-11-14): the game chose its 1024×600 frame and
      drew it at 1233×723, sharp; title, login, map (hover labels and the game's cursor under the pointer), NPC talk,
      deck choice, janken and the 3D duel field drew right on native Direct3D 9, and a summon by click worked.
- [x] Exit crash, native Windows: closing the window mid-duel with the higher resolution on faulted in DuelManager's
      destructor (`0x50E639`, flagging its duel component `+0x70` whose pool was already decommitted; 2 of 2 runs, 0 of
      2 with the resolution off). A temporary exception logger in the DLL showed the region `MEM_RESERVE`/no access and
      the stack back to WinMain's end. Fixed by `tools/mod/teardown.h`, always on: the flag is written only while the
      memory is there (`teardown-test.c`). Live: 0 of 2 after, and none under Wine.
- [x] `auto` window placement: Irrlicht centres its window on the whole screen and moves it there again after showing
      it, so one sized for the work area reached under the taskbar. `WM_WINDOWPOSCHANGING` now keeps the game's moves
      in the monitor's work area (`yo3_keep_inside`, `resolution-test.c`), leaving the player's drags alone. Live on
      the VM: the window's top at the screen's top, its bottom just above the taskbar, the map's bottom bar visible.
- [ ] A Japanese or Korean IME, a second monitor.
- [ ] Direct start: the DLL loads after the window exists, so `yo3.exe` opened directly stays 1024×768. The WINMM
      loader would have to install the window and Direct3D hooks itself.
- Out of scope: true 16:9 (every screen laid out again).

## ✅ M0: Research and tooling

- [x] Feasibility study ([research.md](research.md))
- [x] Wire crypto and message format; the client's data files decode with the same codec
- [x] Headless client on Xvfb with a virtual mouse; the client's own debug trace captured
- [x] Annotated disassembly, RTTI map, reply-dispatch router, Ghidra headless export
- [x] GhidraMCP (headless) registered for the project

## ✅ M1: Stable world

- [x] Gate redirect, version check, auth, login, player list, player select
- [x] World entry (`0x1FA4` → `9000`)
- [x] Every main-screen poll answered; news list; player search; regulations
- [x] Rust server (`crates/`), test-first, at parity on the real client
- **Exit:** a cold start reaches a stable main screen with no crash and no timeout dialog (met 2026-11-06)

## ✅ M2: An instrumented client

Stop finding missing fields one crash at a time.

- [x] Field-read tracer: a 32-bit DLL (mingw-w64) hooking the one lookup behind every field getter
      (`std::map::find` at `0x41A980`) and list-item reads (`0x410D60`). It logs the reply being parsed, field,
      getter type, found/missing, value type (from RTTI), the asking function and top/sub level.
- [x] Loaded by `vclient.sh start --trace` through an injector, so the game folder is never modified
- [x] `tools/tracer/summarize.py`: per reply, the fields read and the ones missing, with the asking function
- [x] First catch: `0x2775` (its reply later corrected to `0x2778`), `0x2CF7.result_number`, and the read-but-absent
      fields in `docs/protocol.md`
- [x] Code hits: `YO3_TRACE_HITS=0x…,0x…` logs when chosen client addresses run (int3 and a vectored handler); it
      found the startup step that kept the map locked
- [x] UI probe (2026-11-13): `vclient.sh ui` prints the open screens and dialogs (the client's component tree), the
      UI texts just looked up, the game's calls into its Flash screens (NPC talk, dialogs, janken) and the duel field
      as the client holds it, so most checks need no screenshot
      ([client internals](client-internals.md#the-ui-probe); every tool's view and blind spots:
      [development](development.md#which-tool-sees-what))
- Standing practice (moved to AGENTS.md): name functions in GhidraMCP as we understand them
- **Exit:** one session prints every field each reply was asked for, with the missing ones flagged (met 2026-11-06)

## ▶ M3: A social world

- [x] Answer `0x2775` (next present: `0x2778` = none, which closes PresentWindow and unlocks the map and menu)
- [x] Chat rooms (the chat panel's top-left button) and chat messages: room list, enter, leave, room chat
      with echo, whispers
- [x] Sessions registry: who is online, in which room (`Hub`); sessions leave on disconnect
- [x] Accounts support up to four players each. The original address-based login and self-service `/join` page
      are retired; the host now creates accounts and exports private TLS launcher profiles (M4).
      `tests/join.rs` protects the removed page returning 404.
- [x] Two clients at once: `YO3_INSTANCE=b` with its own display and reflinked Wine prefix
- [x] Player search returns the players online, filtered by name, level or id; both clients list each other
      (needed the friend and black list pushes, `0x251C`/`0x252A`)
- [x] Map locations: the map unlocks, and each of its six facilities opens and returns to the map (rooms are the
      chat rooms above; the DUEL panel belongs to duels, M5)
  - [x] Shop: opens to the Shop Menu with empty shelves and returns to the map (rental records pushed at entry)
  - [x] NPC duel: opens (Kaiba Corporation), says there are no valid decks, returns to the map (the trunk now has
        `cards`/`noTrade` arrays, all zero)
  - [x] Character settings: Avatar Settings opens with a default avatar and returns to the map (`avatar1` needs
        41 entries); saving changes is now handled (see Avatar Settings below)
  - [x] Official Event (Stadium) and Championship (tournament map): open, report no valid decks, return
  - [x] User event (Satellite Plaza): events created, listed, joined, started and run as a knockout
- [x] Friends and the ignore list: friend requests through the bell, accepting or declining, withdrawing, removing,
      the ignore list, both lists at login and on request, friends' online state pushed as they come and go, kept in
      `server.db` (the friends document, once `friends.json`); player search's friend, ignore and team tabs. Live: Yugi and Kaiba became friends, stayed so
      after a restart, and Yugi removed Kaiba
- [x] Main Menu's Friend List and Ignore List views: their search reply comes before their list, so the rows draw.
      Live: Kaiba listed with the friend icon, online and after logging out
- [x] D-Mail: Write Mail to a friend (`0x2580` → `0x2584`), the recipient's bell (`0x2581`), the fetch (`0x2583` →
      `0x2588`, `0x2582` → `0x2586`); mail waits in `server.db` (once `data/mail.json`) for players offline. Live: Yugi to Kaiba
- [x] Teams: form, invite, answer, leave, remove, authority, disband; the team in records, search and Player
      Information; team chat, team mail and Create Duel's Team limit; kept in `server.db` (once `data/teams.json`). Live: Millennium formed,
      Kaiba invited and joined, team chat, Set as subleader
- [x] Player search criteria: language (from the login), status (duelling, hosting by rule), chat room, manner level
      (from the manner ratings), events (nobody). Live: the waiting tab listed only the host
- [x] Manner ratings: after a duel between players the server pushes `0x2CEC {eval_id}`, DuelResult opens "Please
      evaluate NAME." (`dlg_manner.swf`), the answer `0x2CED {eval_id, eval_data}` (-10..10) is kept in the accounts
      and the average sets `evallevel` (search entries, Player Information, the player records). The client has no
      ratings for trades. Live: Yugi rated Kaiba +10, Kaiba rated Yugi -10; each saw the other's face icon change
- [x] Country: no request carries the client's country, so it is a setting per account (`yo3-server set-country`, kept in
      the accounts in `server.db`; default from the login's language), sent in the login item, player records, search entries (and
      the search's country criterion) and the bracket. Live: Player Information showed the UK flag, then Japan's
- [x] Main menu screens: Rental Card List (`0x2C34`/`0x2C35` chain), My Profile (wins and losses against players),
      Duel Log (`0x1793`, `0x19C8`), BOOSTERPASS (codes refused); Card Album, Leaderboard (a Konami
      web page) and Duel Options need nothing. Live: each opened; Team is with teams
- [x] Local duel logs: the client keeps no log by itself: after a duel against a player it downloads the `dlogURL`
      of the `0x2009` result (`0x512070`; never against an NPC), a `.dlog` the server builds (`duellog.rs`: header,
      both players, the spectator's command stream). Latest Duel Logs lists it and Play replays the duel. Live: Yugi
      and Kaiba's duel, listed, replayed to "Save this duel log?"; a match keeps its last duel only
- [x] Saving character settings: Avatar Settings' Confirm sends `0x2CEF` {avatar1, speech00–22, comment00–01,
      title} → `0x2CF5`; kept with the account and sent back in the player record. Live: purple hair after a restart
- [x] User events: Create, the list and details, Participate and leave, the lobby and its Event Menu (Start, Cancel),
      the event's duels paired round by round through the match push. Live: "Friday Cup", Yugi beat Kaiba in it
- [x] User events, the lobby: the bracket's names, faces and advances (`0x32FF` blocks, `0x32FD` entries), the round
      banner and status, a wait between rounds with the TIME countdown, the winner; open events kept across restarts
      (`server.db`, once `events.json`; a running event ends at a restart). Live with three players, a bye and a final. Ready/Standby:
      the client builds no such request (docs/protocol.md), so none exists to answer
- **Exit:** two headless clients log in as different players, find each other and chat (met 2026-11-06:
  Yugi and Kaiba chat in the Lobby; the room list shows the other player)

## M4: Accounts, collection and economy

- [x] Per-connection authentication through the launcher and connection DLL. TLS 7443 is the sole game listener;
      IP-based account selection and the HTTP join page are retired. Session capabilities last 12 hours and role-
      scoped tickets last 30 seconds, are single-use, and bind front decks to the same launcher's duel connection.
      Logout revokes tickets and active connections. Tests: `auth_flow`, `auth_contract`, `auth::tests`, launcher
      `proxy` and local-cookie tests; native/Wine tests cover the real WSOCK32 ordinal imports and named imports.
- [x] Existing account ids, cards, BP and other state keep their JSON schema. `profile PLAYER FILE --advertise HOST`
      exports a private profile using its current key (or assigns a key to an address-only account). The host creates
      accounts with `add-account`; there is no legacy-client fallback. See the authenticated setup guide.
- [x] Player creation and deletion: Select Player's Create Player and Delete (`0x1F4A {pindex, pname}` → `0x2262`/`0x2263`,
      `0x1F4B {player_id}` → `0x2264`/`0x2265`; `CharMake.cpp`'s `0x2CF5/6` is only the appearance editor), within four
      slots kept with the account. Live: Joey made in slot 3 (name, then Avatar Settings, then the main screen), deleted
      with its password prompt (local, nothing sent), the slot empty again
- [x] Trunk contents: the card collection (the starter deck's cards and the player's bought cards, `0x1FA4` → `9000`)
- [x] Deck list, deck editor saves (`HolderSelect.cpp` "deck list")
  - [x] Every player owns a starter deck's cards and gets it in the deck list (`0x1F4E` → `0x22C8`, tag-6
        items); Edit Deck saves it locally and the NPC duel accepts it
  - [x] Official character decks: every player also gets Yami Yugi's, Jaden's and Yusei's three decks each (the
        client's own NPC decks 120-122, 147-149, 171-173) and owns their cards. Since 2026-11-13 they are on Load Deck's
        Official tab, with the starter's recipe and the bought structure decks: the server sets their recipes' items
        (`pbin_no`) in the player's own record, and the tab reads the client's own `data/recipe/` files (`0x43D8D0`).
        The deck list (`0x22C8`) keeps only the starter and the player's own decks. Live: the tab listed the nine and
        CONCEALERS DECK; Yugi's "Miracle Magic" loaded with its 42 + 3 cards and saved as the player's deck.
  - [x] Deleting a deck (`0x1F50` → `0x22CC`); the stock editor saves only local files, so the connection DLL sends
        its saves itself (below)
  - [x] Decks on the server, so they follow a player to another machine: a duel's Select Deck sends the whole deck
        (`0x1F4F` update_type 1), and the connection DLL sends Edit Deck's saves the same way without a `duel_id`; the
        server keeps them per player and lists them in `0x22C8`. Live: a deck used in a duel came back after its local
        file was deleted; a deck saved in Edit Deck appeared in the other machine's Load Deck
- [x] Shop: every booster pack of the client's pack files on the shelves (`0x1C22`), bought with BOOSTERPASS Points
      (`0x1B68` → `0x1C24`), opened as presents (`0x2775` → `0x2777` with the cards); BP and bought cards kept per
      account and player in the accounts (`server.db`, once `data/accounts.json`). Live: three Collection Pack vol.1 opened card by card, and after a
      server restart the shop showed 4700 BP and the pack 21.4% collected
- [x] BP from duels: each counted result pays into the account (win 100, draw 50, loss 30), which the login replies
      and every purchase re-read. Live: a lost NPC duel took 5000 to 5030, shown at the next login; a pack then left 4930
- [x] Structure decks: SD001–SD005 (the art-carrying `deck_type` 1 recipes) on the STRUCTURE DECK tab, bought as
      type-1 presents with the deck id; the deck's cards join the collection. Live: GADGET BOX (deck 502) for 500 BP,
      shown as its 40-card grid, then 41 cards (with its extra deck) in the account
- [x] Bought structure decks in the deck list (`0x22C8`), under their names from the client's text table
- [x] Blister's Trade Card (issue #8): the client's exchange pools, pack files 264–268, listed at 10 cards a card
      (`0x1B6F` → `0x1C26`); `0x1B6A {sale_id, item_id, kaban}` takes the cards given (checked on the stored player) and
      sends the card as a present named after its first booster pack. Live: Armored Starfish for 10 cards, trunk 498 →
      489; the present reads "Pack 5" under Armored Lizard
- [x] Shop rental (issue #8): 5 cards of the client's rental pool (pack file 10000) for 100 BP for 7 days (`0x2D75`);
      `0x2C41 {main_list}` → `0x2D77 {dpoint}`, lent like a rental between players with the shop as lender ("`<Shop>`"),
      a new one replacing the last. Live: "Rental Completed.", 6000 → 5900 BP, Rental Record "`<Shop>`", Free
- [x] Special Packs (issue #8): decided to keep the list empty. They were event prizes whose contents were never in
      the client ("check the official website"), and the server holds no events
      (`data/text/txttbl_E.bin`, now read by `yo3-data`), kept per player. Live: GADGET BOX was saved locally as
      "GADGET BOX.y3d", listed in Load Deck and loaded with its 40 + 1 cards
- [x] The login banlist (issue #15): Season 16 (regulation 20) by default, as Konami's server sent its current list
      (its players' saved Create Duel settings mostly "Latest Regulation"); Desktop's Hosting → Overview → Banlist
      passes `--regulation`, an older `--regulation` server flag moving to it. The starter deck passes Season 16, the
      nine character decks don't (`the_default_banlist_still_lets_a_new_player_duel`)
- [x] Protectors and avatar items for BP: their shelves from the item catalogue, presents type 7 and 6, owned ids kept
      with the player in the record's pbin. Live: P-01K and Domino: Red bought
- [x] Card trade between players: invitation, the trade scene's offers, OKs and confirmation; ownership checked and
      the cards moved in the accounts; a new trunk after. Live: Tainted Wisdom for Windstorm of Etaqua
- [x] Card rental between players: invitation, the rental scene (conditions, cards, Confirm), the records `0x2D6C` the
      client counts its trunk from, the Rental Card List, terms of 1/3/7/14 days that end by themselves, kept in
      `server.db` (once `data/rentals.json`). Live: Yugi lent two cards to Kaiba, both trunks changed, a restart kept it and the term's end
      gave the cards back with both online. Not seen live: a Deck rental (three lists); the client has no early return
- [x] Presents between players: not possible, the client has no way to send one. PresentWindow only asks for the next
      present (`0x2775`); no screen builds a send request (docs/protocol.md, "Presents between players"). Cards
      move between players by trade and rental, both done
- **Exit:** create a player, open packs, build a deck, restart the server, everything is still there

## ✅ M5: Duels

- [x] The main screen's DUEL panel: the menu bar's duel button opens the Duel Menu (`0x17FC` counts); Auto Duel asks
      for a match (`0x1798`), and the server pairs two players waiting for the same rule format (push `0x1978` with
      the opponent and the duel). Live: two clients matched and saw each other
- [x] Create Duel: a hosted duel shows on its host in player search (Duel Conditions, Send Duel Request); the
      offer reaches the host, who accepts or declines; passwords, a busy host and a withdrawn offer are handled; the
      duel starts with the host's LP. Live: Kaiba challenged Yugi's hosted duel and both reached the janken
- [x] Match Mode: best of three on one duel connection (1500 starts the next duel's janken, `0x2009` carries the
      match result); Auto Duel's Both matches either rule format. Live: Kaiba won a hosted match 2–0
- [x] Duel clocks between players: the timers message (`0x14`) drives each side's turn and total clocks; the server
      runs them while the engine waits on a player and ends the duel when one runs out (reason 11). Live: in an Auto
      Duel Kaiba's clock ran down from 180 while Yugi's stood still, and an idle player lost: "Yugi has ran out of
      time.", then the match went on to its next duel
- [x] Watching duels: Player Information's Watch Duel on a duelling player (mode 4): the front sends the duel
      server and both players (`0x1838` → `0x1839`), the duel server catches the spectator up from seat 0's side
      (janken, setup, the duel so far, both hands hidden) and then sends every event, and at the match's end 1505
      with the result. Live: Joey watched Yugi and Kaiba's Auto Duel and went back to the map when Kaiba quit, and
      watched a whole Match Mode match (the pre-duel screen between duels, the second duel, the map at the end)
- [x] Card Swap between a match's duels: a player with a side deck gets 1504 (DeckReplace), the swapped deck comes
      back through the front (`0x1F4F` update_type 2) and the duel connection's `0xE` starts the next janken. Live:
      Yugi swapped Danipon in for Crass Clown and duel 2 was dealt from the swapped deck
- [x] Create Duel's Opponent's Limits: Friend lets only the host's friends challenge (the client hides the button,
      the server refuses with 201); Team accepts only the host's team members. Live: Joey had no Send Duel Request, Kaiba
      did and his request reached Yugi
- [x] NPC roster and duel start: 25 named NPCs (ids 120–194 from the NPC deck presets; unnamed 195–197 omitted) listed by name with their
      levels; picking one runs `0x1784` → `0x17AC` → Select Deck (`0x1F4F`) → `0x17D4`, and the duel screen opens
      with both players. The client builds the NPC duel metadata (DuelManager `0x50ECF0`); the authenticated duel server runs the rules engine
- [x] Duel server handoff: after `0x17D4` the server pushes `0x22C4` (`duelData {host, port}` + `rule`), the
      client connects through the launcher's loopback duel proxy and TLS role 2 and sends `0x200A {player_id, autoSet}`
- [x] Duel connection mapped (both directions' `duelRequestName`s, the engine command pump) and the janken played
      against the server as the CPU (commands 1500–1503): the duel field opens, Turn 1
- [x] Duel opening: setup `0x15` with both decks' sizes, duel start, LP 8000 (`0xF`), the first player's Draw Phase
      (5); the engine commands are mapped to the components that handle them (docs/protocol.md)
- [x] Cards: both shuffled decks go into the engine's card table (command 1000) and each player draws five (1000 +
      the card move `0x1A`); the opening hand shows, the CPU's face down
- [x] Player actions mapped: phases, the command map `0x12`, the input wait 4, the menu's 14 command bits and the
      client's card command (`duelRequestName` 2), confirmed live with a test build
- [x] Rules engine: EDOPro's core (rule MR2), one process per duel; first the Node sidecar (ocgcore-wasm in
      `engine/duelcore.ts`), since v0.0.10 the native `yo3-engine` (`crates/yo3-engine`, below), JSON lines, cards as
      Konami ids (4,702 of the client's 4,771 map to passcodes through YGOProDeck's `konami_id`; the rest look like tokens); `engine/fetch.sh` fetches the core, ProjectIgnis' scripts and database
- [x] Card check (2026-11-12, `tests/card_data.rs`): every client card loads in the engine as the client shows it.
      It found three faults, now fixed: Barrel Dragon mapped to an artwork passcode the database lacks, so it had no
      data or script; the second prints of Dark Magician (5165) and Polymerization (4867), under Konami ids YGOProDeck
      doesn't list, never reached the engine and vanished from the deck (now found by name, each keeping its id on an
      artwork passcode of its own); Red-Eyes Darkness Metal Dragon's script is in `pre-errata/`. The 12 game
      exclusives EDOPro lacks are refused by the deck check
- [x] Card sweep (2026-11-12, `tests/card_sweep.rs`, `YO3_CARD_SWEEP=all`): every card the engine plays (4,684)
      self-played in both decks with the duel check. The first full run failed 74 cards, now all fixed: the duel
      check read the wrapper's counters the wrong way round (it gives `{count: type}`); zone prompts named only the
      player's own zones (Give and Take, Black Garden) and one zone where two were asked (Ground Collapse); a counter
      removal across cards took all from the first (Cloudian - Altus); a sum with `max` 0 (no bound) picked nothing
      (Machina Fortress); tokens with Konami ids (Doomsday Token) never reached the client; the CPU named cards the
      effect's filter refuses (Prohibition, Mind Crush). Default runs sweep 24 cards
- [x] Round trip in the duel check (2026-11-12): every answer the engine offers must be one the client's windows can
      give (each command map click, pile list pick, chain chance, card choice, question, option), and a choice the
      server makes for the player is counted. It found a card offering two effects at once could only use the first
      (now the card list asks which), and options without client labels were taken as the first for the player (now
      the card list shows the option's card once per option), and sums are the player's in the card list too. Zone
      choices stay automatic (the client's own "auto
      place" option, on in every saved player config of the 2010–2012 data). The full sweep with it: 4,684 cards, no
      failure; choices made for the player: zones, two chain orders, three card orders, ten disabled zones
- [x] Konami's own duel logs (2026-11-12, 227 from a 2010–2012 client folder, `tools/re/dlog.py`): the log file's
      header and body fields, replays with every card shown, card table Konami ids, move kinds, surrender 12,
      summon places with face bits, ChainRun's place; and what the original showed that we didn't: LP changes shown
      with their number and sound, the Set and activation effects, Field Spell backgrounds, the avatars' speech
      (draw, summon, activation, Set, turn end, damage). See "Presentation from Konami's logs" in protocol.md for
      what is still open (CardBreak, music). Live (NPC duel against Kaiba, `--duel-deck 1408,550,557,120`):
      Necrovalley turned the field into its canyon (back after the Battle Phase's own board), Gemini Elf's summon and
      Trap Hole's Set played the avatar's cut-ins, Kaiba shouted his damage line, "-1240" counted his LP down from
      7000 to 5100 (applied once), and the duel went on
- [x] Engine data pinned (2026-11-12): `engine/fetch.sh` installs the card scripts and database at pinned commits and
      the Konami ids from `engine/card-ids.json`; `tests/engine_cards.rs` checks the pins and, without game files,
      that every card of the client's era loads; CI runs that on the release bundle's engine. It found the bundles
      shipped only `official/` scripts and trimmed the artwork ids, which lost Red-Eyes Darkness Metal Dragon and
      Barrel Dragon in v0.0.8; `release.sh` now ships `pre-errata/`, `pre-release/` and the pinned ids whole
- [x] Real-deck sweep (2026-11-12, `tests/original_decks.rs`): the 227 deck pairs of Konami's own logs, self-played
      with the duel check. It found that a deck with a Fusion or Synchro Monster in its main deck split the client's
      view from the engine (which moves the card to the Extra Deck): the deck check now refuses such decks (the card
      kind is CARD_Prop's second word, bits 3-7). All 681 duels (3 seeds) pass
- [x] The heroes draw what they need (2026-11-13): Yami Yugi, Yugi Muto, Jaden Yuki and Yusei Fudo have the Heart of
      the Cards, a hidden skill (`crates/yo3-engine/src/skills.lua`, given by `npc.rs` through `new`'s `skills`):
      before each of their draws they pick which card of their Deck is on top, and the bot picks by playing each
      candidate ahead. Moving a card within the Deck sends no message, so the client simply sees the draw; the duel
      check with the skill on the opponent's side (`YO3_CHECK_SKILLS=1`) keeps all 240 duels in step. In copies the
      bot now activates what it can after summoning, so a Spell drawn or held counts. A hero beats the same bot with
      the same deck 17 of 20 (11 of 20 before that fix). Live: Yami Yugi's first turn put Summoned Skull and a second
      monster on the field and hit for 3,800
- [x] A server started from another directory finds its rules engine (2026-11-13): `engine/` beside the program
      after `engine/` under the current directory (`YO3_ENGINE_DIR` still first). The v0.0.10 Scripts bundle's
      `yo3-server`, run by its path from elsewhere, had no engine and ended every duel as a draw
- [x] Bot and banter polish (2026-11-13): a decision has a time budget (700 ms, then 300 ms more for a try under
      way; doing nothing more is always tried first) and one ready copy per thread. Seed 9001's late turns (five
      monsters a side, each engine step up to 80 ms as the core checks every Extra Deck summon) took up to 2.7 s a
      decision, now 1.1 s; 30 ms on average. It still won 34 of 40 against the old CPU with mixed decks, all 40 at
      once. The duel replay no longer replays `think` (its answer depends on time). An NPC's taunt no longer uses the
      turn's two reactions (Yami Yugi's winning direct attack went unsaid)
- [x] The NPCs talk (2026-11-13): each NPC has its own lines (`crates/yo3-server/src/npc_lines.txt`, ours, in each
      character's voice) in the duel's chat window, since the client's own speech for NPCs is fixed. `banter.rs`
      reads the engine's messages: the duel's start and end, its turns now and then, a summon of 2400+ ATK (named,
      once per card), its direct attacks, 2000+ damage it takes, a hero's draw (Heart of the Cards), and Pegasus'
      Millennium Eye naming a card in your hand (the engine's state) or the card you just Set. At most two lines a
      turn and one of a kind; each is sent when the client should be showing its moment (a pace per message, 1.5
      times `pace()` and a 3 s opening, measured live). Live: Pegasus named the Dark Mirror Force in our hand and the
      one we Set as it landed; Yami Yugi's win line showed with YOU LOSE
- [x] The duel bot looks through the opponent's turn (2026-11-13): a copy plays the option, the rest of the bot's turn
      by its rules, then the opponent's next turn with only its public cards (face-up monsters attack, nothing from the
      hand, no chains), and is judged when the bot's next turn begins. The two most promising idle actions are also
      tried with each follow-up action (Tuner, then Synchro). Four copies are kept in step with the duel and rebuilt in
      the background, so an NPC thinks in about 8 ms an answer (at most a quarter of a second) when it plays alone.
      Against the first version: 30 of 40 mirror duels won; against the old placeholder: 38 of 40. Each NPC has a
      character (`crates/yo3-server/src/npc.rs`: Kaiba and Jack attack hard, Syrus and Luna hold back) and Pegasus'
      Millennium Eye sees your face-down monsters and Set cards. Seeing alone tied the fair bot (10 of 20); assuming
      every Set card springs made it timid (16 of 40), so his copies still expect only your public cards
- [x] A duel bot for the NPCs (2026-11-13): `yo3-engine`'s `think` answers the NPC's prompts. At a decision that
      matters (summon, activate, Set, chain, a card pick, yes/no) it tries each option in a copy of the duel (the
      core rebuilt from the same seed and every answer so far, one copy per thread), plays the action out, and keeps
      the option worth most by LP, cards, board strength and what the opponent's next battle would cost; attacks,
      positions, places and costs follow rules. It plays fair: in a copy its opponent never responds, it values the
      position only by what a player could see, and it never simulates an attack into a face-down monster. Against
      the old placeholder CPU (`tests/npc_bot.rs`, the client's 75 NPC decks): 35 of 40 mirror duels won, 31 of 40
      with mixed decks; about 50 ms an answer on average. Live: Kaiba Ritual Summoned Blue-Eyes White Dragon with
      Advanced Ritual Art on turn 1, set two cards, and attacked over our Blade Rabbit. It also found a loop the old
      CPU had (finishing a pick list with nothing picked cancelled Panther Warrior's attack, declared again forever),
      now fixed in both
- [x] A native rules engine, no Node.js (2026-11-13, issue #3): `yo3-engine` (`crates/yo3-engine`, AGPL like the core)
      compiles EDOPro's core and Lua from the commits ocgcore-wasm 0.1.6 was built from and answers the server's
      JSON lines exactly as `engine/duelcore.ts` did, so the translator is unchanged. `tools/engine/parity.py` ran both
      engines request by request: the duel check's duels (480, twice the usual seeds), the full card sweep (4,684
      cards) and the 227 real-deck pairs gave the same answers. The only difference is the order within a run of card
      and player hints, which follows the memory allocator (the core walks those effects by address). The bundles drop
      Node.js and ocgcore-wasm; the Windows build is one self-contained `.exe` and answers byte for byte like Linux's (Wine).
      Desktop 0.0.9 and older check an update for the sidecar's files, so the bundles keep short notes at those paths
      Since then the native engine also reports fields the sidecar never had (each monster's attribute and race, a
      card's own words for options, questions and hints): `parity.py` skips those where the sidecar lacks them
      (2026-11-14; the duel check through it, 8 duels a test, passes)
- [x] Translator, first part: the engine drives the duel session; its draws, turns and phases become engine commands,
      the client's idle prompt a command map of the legal commands, the client's card commands its responses; the CPU
      ends its turns at once (a placeholder bot, later replaced: see the placeholder CPU below) and other prompts are answered with defaults
- [x] Card moves: the engine's MOVE becomes a card-table entry plus `0x1A`; place prompts are answered for the client
      (first free zone; since 2026-11-13 centre out, as Konami's server did). Live: a Normal Summon from the hand
- [x] Phase buttons: Main Phase prompts enable BP and EP as the engine allows (command 4 mode 2 + other flags); a
      pressed button ends the phase. Live: summon, EP, the CPU's turn, our Turn 3 with BP and EP lit
- [x] Battle: the battle prompt offers the attackers (Attack) and M2/EP; damage, costs and recovery change the LP
      shown. Live: a direct attack, 8000 → 5700
- [x] A placeholder CPU: it Normal Summons (or Sets) the first monster it may, attacks with everything, never chains;
      other prompts get simple answers (first cards, yes, first option), also for the client's prompts without a window.
      Two such AIs play a full engine duel to a win (test). Live: the CPU summoned, attacked and destroyed our monster
      (LP 8000 → 7350; it went to the graveyard pile). Since replaced by the duel bot (`crates/yo3-engine/src/bot/`,
      look-ahead in copies of the duel) with each NPC's style in `npc.rs`
- [x] Field stats: a monster entering a monster zone gets its record (data commands `0x3E9`–`0x3EB`) with CARD_Prop's
      ATK/DEF, level, attribute and race; the field label and card info show them
- [x] The duel's end on screen: command 2 {result, reason} plays the win/lose/draw movie with its reason; the front
      push `0x2009` (duel data, tag 7) ends the match, so the result screen shows the record against this opponent and
      Next returns to the map. Live: "YOU LOSE", LOSER/WINNER panels, back at Kaiba Corporation
- [x] Players kept across server restarts (accounts and records in `data/`, M6)
- [x] The client's own card choices: targets, tributes, attack targets and other card selections open the card list
      (command `0x37` and its data commands) with a message from the client's duel prompts. Live: an attack target
- [x] Yes/no and effect questions: the Yes/No dialog (command `0x36` kind 2) with the card's name. Live: Marauding
      Captain's optional effect, then its Special Summon choice. Testing aid `--duel-deck ROWS`
- [x] Positions, options and chains: the position dialog (kind 8), the option list (kind 4) for options the client has
      labels for (coin calls, card types), and the chain question (kind 3, with the cards) then the card list. Live:
      Marauding Captain's Special Summon in Defence, Time Wizard's coin call, two Trap Holes chained to the CPU's summon
- [x] Declarations: types, attributes and numbers in their dialogs, card names in the card list's searchable kind.
      Live: Abyssal Designator (DARK, Fiend), Prohibition (Giant Orc), Star Blast (1000 LP)
- [x] Options that are a card's own strings: EDOPro's `code << 20 | n` paired with the prompt table's per-card labels
      (110 options of 44 cards). Live: Card Shuffle's "Your Deck" / "Opponent's Deck"
- [x] Places and chains outside timely chances, settled: the client has no place window (the server takes the first
      free zone), and EDOPro's "always chain" (asking when no card can respond) has no setting in the client
- [x] Position changes and flips on the field: command `0x1C` (CardFlipTurn) for MSG_POS_CHANGE and flip summons; the
      command ids named after Konami's view types (Master Duel's `DuelViewType`). Live: Giant Orc to defense after
      attacking, a Set Trap Hole turning face-up
- [x] Battle and summon animations: BattleInit/Attack/Run/End (`0xA`–`0xE`, figures and destruction per player)
      and RunSummon/RunSpSummon (`0x38`/`0x39`). Live: the NPC's attack cut-in, the hit, the destroyed card going,
      summon sparkles
- [x] Chain link animations: ChainSet `0x33` {player, zone, link} at each MSG_CHAINING and ChainRun `0x34` {_, _,
      link} at each MSG_CHAIN_SOLVING. Live: two Trap Holes chained to the CPU's summon showed links 1 and 2, the
      chain banner (`duel_chain.swf`), and each number fading as its link resolved
- [x] Confirmed destruction: CardVanish `0x1F` {player, zone | index << 8} before the card's move, for MSG_MOVE's
      reason DESTROY, including battle (the engine reads the reason back, since ocgcore-wasm's parse, whose shape it keeps, drops it). CardBreak `0x20`
      only hides a card's label. Live: Trap Hole shattered Sangan, then the duel went on
- [x] Stat changes from effects: the engine reports the monster zones after each engine step when they changed, and
      a face-up monster's record (`0x3E9`–`0x3EB`) goes again, which the client re-reads after every command. Live: Axe
      of Despair took Giant Orc's label and card info to ATK 3200 (in blue)
- [x] Attack targets: the original used dialogs too (its dialog texts have the target list, "Attack your opponent
      directly?" and the replay question; the client has no field target step), so the card list stays, and EDOPro's
      direct-attack and replay questions read as the client's own (225, 223). Live: Jinzo #7's attack asked "Attack
      your opponent directly?"
- [x] Counters: EDOPro's counters on a field card become `0x27` in the client's own counter kinds (the icon on
      the card's label, "Spell Counters 1" in the card info); a card leaving the field drops its counts first. Live:
      Breaker the Magical Warrior's Spell Counter
- [x] Deck piles on the field: DeckReset (`0x16`) for each deck and extra deck after the opening's LP; extra decks
      join the card table so their summons move from the pile. Live: deck piles of 34 and 35 counting down with the
      draws, and a one-card extra deck pile on both clients
- [x] Extra deck summons: commands on extra deck, Graveyard and banished cards at their pile; Synchro and Fusion
      materials one at a time in the card list. Live: Junk Synchron and Giant Orc into Ancient Fairy Dragon. Testing
      aid `--duel-extra ROWS`
- [x] NPC experience (`npcbin`) so higher levels unlock: wins, losses, draws and experience per NPC level id from
      the duel records; `need_ex` 100/200/300, the series tabs, `premium` and the gated NPCs' pbin bits. `0x17D4` only
      signals ready. Live: beating Seto Kaiba opened his level 2 and showed "Wins 1 / Losses 0"
- [x] Online 3's duel stream is Konami's engine family but renumbered (turn change 6, LP set `0xF`; docs/protocol.md)
- [x] Regulations enforced: Select Deck's deck is checked for sizes, cards owned (rentals counted) and the duel's
      regulation (`deckcheck.rs`), refused with `0x22CB`. Live (testing aid `--duel-regulation 4`): both Auto Duel
      players saw "You have been disconnected from the Duel Server." and the map; a legal deck reached the janken. A
      stock client checks first, so only a modified one gets refused. The refused player's opponent gets a non-result `0x2009` (`duel_end` 3) and leaves for the map, live
- [x] PvP on the duel connection: both matched clients share one table (`table.rs`): the janken between their hands,
      the winner's turn order, one engine with a translator per client (each sees itself as player 0), each prompt to
      the client it asks, the opponent's hidden cards without rows, a player leaving loses. Results reach both front
      connections. Live: Yugi against Kaiba, Giant Orc's direct attack, WINNER / LOSER screens, both back on the map
- [x] Players' records written back (`server.db`, once `data/records.json`, M6)
- **Exit:** two clients play a full duel with real decks to a finish (met 2026-11-07: two headless clients matched
  through Auto Duel and played their starter decks to a win)

## ▶ M6: Play with friends

- [x] LAN/VPN hosting: `--bind 0.0.0.0`, a certificate covering the reachable name/IP, a private profile per account
      exported with `--advertise HOST`, and TCP 7443 through the firewall. Gate/front/duel/asset traffic uses TLS.
      The earlier raw LAN-versus-loopback duel check predates this transport; new-launcher remote-machine checks remain open.
- [x] Accounts and duel records kept in `data/` (then `accounts.json` and `records.json`; now `server.db`, the JSON
      files only imported once), backed up at each start; new
      players' names made unique (Duelist, Duelist2…)
- [x] Admin commands: `accounts`, `add-player WHO NAME` (add a player to an existing account), `rename`
- [x] Linux and Windows bundles (`tools/release.sh`): server, TLS launcher, connection DLL/injector, complete
      rules engine (with Node then; `yo3-engine` since v0.0.10), `run.sh` / `run.cmd` and
      [the setup guide](guide.md). No game files or credentials ship.
      Windows executables are cross-compiled with mingw-w64; the new Windows launcher authenticated under Wine.
- [x] Chain questions follow the player's Activation Message option (Manual / Semi Auto Cancel / Auto Cancel): the
      server sends a level per chance (3 after an event, 1 at a phase, 0 when nothing fits). Live: no question at the
      CPU's phases, the question at its summon
- **Exit:** friends connect from their own machines and duel (the network path is verified on one machine: a client
  through the LAN address against one through loopback, 2026-11-07; real friends' machines not tried yet)
