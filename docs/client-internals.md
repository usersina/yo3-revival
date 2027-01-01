# Client internals

What we know about `yo3.exe` and its data. Addresses are virtual addresses in the unpacked exe (image base
`0x400000`); Windows ASLR may map the running image elsewhere. Decompiled C for every function is in
`re/yo3_decompiled.c` (git-ignored; regenerate with the Ghidra
export, see [AGENTS.md](https://github.com/usersina/yo3-revival/blob/main/AGENTS.md)).

**Contents**

- [Client internals](#client-internals)
  - [The binary](#the-binary)
  - [Key objects and functions](#key-objects-and-functions)
  - [The connection mod](#the-connection-mod)
    - [Skipping the stock login form](#skipping-the-stock-login-form)
    - [Automatic local deck initialization](#automatic-local-deck-initialization)
    - [Editor saves reach the server](#editor-saves-reach-the-server)
    - [What else runs in the game (#68)](#what-else-runs-in-the-game-68)
    - [Native duel observer](#native-duel-observer)
    - [A side's hand, open or closed](#a-sides-hand-open-or-closed)
    - [Tag duels: the Hall and Kaiba Corporation](#tag-duels-the-hall-and-kaiba-corporation)
    - [The tag duel lobby](#the-tag-duel-lobby)
    - [The patcher](#the-patcher)
  - [The field tracer](#the-field-tracer)
  - [The UI probe](#the-ui-probe)
  - [Rendering, the window and the mouse](#rendering-the-window-and-the-mouse)
    - [Higher resolution](#higher-resolution)
    - [Types the game never had](#types-the-game-never-had)
  - [Data formats](#data-formats)
  - [Behaviours worth knowing](#behaviours-worth-knowing)
  - [Crash history (and the rule each one taught)](#crash-history-and-the-rule-each-one-taught)

## The binary

- Window title "Yu-Gi-Oh! ONLINE 3 ver.1.153". Built 2011-07-01 with MSVC 2008, 32-bit, unpacked, no anti-cheat.
  Irrlicht 3D, Scaleform GFx (Flash UI), Konami's statically linked EasyMultiPlay networking.
- MSVC RTTI is intact, so classes have names: `python3 tools/re/rtti.py ClassName` lists a class's vtable.
- Source paths are embedded: `.\src\App\Test\kunieda\LoginWindow.cpp`, `InfoWindow.cpp`, `ChatWindow.cpp`,
  `shopmain.cpp`, `HolderSelect.cpp`, `CharMake.cpp`, `PresentWindow.cpp`, …
- Debug trace: the helper `0x4020C0` does `printf("%s L%d : ", file, line)` plus the message. Running
  `wine yo3.exe` from a shell sends it to stdout, so `tools/client/vclient.sh` keeps it in
  `logs/client-stdout.log`. Received packets are dumped there too (`<-------- … request = N`).

## Key objects and functions

| Address                                                                     | What                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| --------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `0x40F320`                                                                  | `UserData` singleton getter; the object is static at `0x82EC78`, built by `0x51CCB0`                                                                                                                                                                                                                                                                                                                                                                                                      |
| `UserData+0x28`                                                             | the selected `PlayerData` (vtable `0x7B385C`); a second one sits at `+0x430`                                                                                                                                                                                                                                                                                                                                                                                                              |
| `PlayerData+0x40`                                                           | pointer into the player record's `pbin` bytes                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `UserData+0x838…+0x8C8`                                                     | datasets, `0x24` apart; `+0x8C8` is the trunk (`YO3Trunk`, a plain `YO3NetObject`)                                                                                                                                                                                                                                                                                                                                                                                                        |
| `0x51C260`                                                                  | PlayerData loader: `pname`, `title`, `avatar1`/`avatar`, `pbin`, `speech%02d` ×23, `comment%02d` ×2, `n_win/lose/draw`                                                                                                                                                                                                                                                                                                                                                                    |
| `0x40F290`                                                                  | read the `request` id of a received message                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `0x408F50` / `0x409020` / `0x4090F0` / `0x40F1D0`                           | typed field getters: uint / int / string / raw value (NULL when missing); all call `0x41A980`                                                                                                                                                                                                                                                                                                                                                                                             |
| `0x41A980`                                                                  | `std::map<std::string, Value*>::find`: ESI = tree (map+4), `[esp+4]` iterator out, `[esp+8]` key, `ret 8`; end node at `tree+0x18`, value at `node+0x28`                                                                                                                                                                                                                                                                                                                                  |
| `0x408640` / `0x4084A0`                                                     | setters (set-int / set-value): `find`, then insert if absent; the client uses them to build its own messages                                                                                                                                                                                                                                                                                                                                                                              |
| `0x51E6C0`                                                                  | UI text-table lookup `(table, text id)`. Text ids overlap message ids (e.g. `0x2774`)                                                                                                                                                                                                                                                                                                                                                                                                     |
| `0x410D60`                                                                  | `item[edi]` of a message (NULL when out of range)                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `0x469C00`                                                                  | login dispatcher (`LoginWindow.cpp`)                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| `0x4F4A00`                                                                  | global front dispatcher; its switch starts at `0x4F4A4F` (route ids with `tools/re/dispatch.py`)                                                                                                                                                                                                                                                                                                                                                                                          |
| `0x458410`                                                                  | InfoWindow reply handler: news (`0x21FC`, from `0x458475`), player search (`0x2CF7`), friend list (`0x251C`)                                                                                                                                                                                                                                                                                                                                                                              |
| `0x472EDC…0x473A3A`                                                         | main-screen startup-step reply handlers (each waits on its request through `obj+0xE8`)                                                                                                                                                                                                                                                                                                                                                                                                    |
| `0x46D8A0`                                                                  | MainGamen constructor: loads `main.swf`, `sisetu_block.swf`, `main_menubar.swf`, queues the startup steps (see the protocol's main-screen section)                                                                                                                                                                                                                                                                                                                                        |
| `0x472230`                                                                  | MainGamen lock bits `(this = ESI, bits)`: bit 0 facilities (`_root.sisetuEnable`), bit 1 menu (`menubtnEnable`), bit 2 duel button (`duelbtnEnable`)…; `0x3F` locks all, `0` unlocks                                                                                                                                                                                                                                                                                                      |
| `0x4725B0`                                                                  | startup step that unlocks the main screen (reads `event_id`, `npc_type`; event players take another path)                                                                                                                                                                                                                                                                                                                                                                                 |
| `0x476240` / `0x476DE0`                                                     | PresentWindow constructor / reply handler (window id `0xFFFFD90C` in the factory `0x4EEB90`)                                                                                                                                                                                                                                                                                                                                                                                              |
| `0x48AA60` / `0x48F080`                                                     | shop (`shopmain.cpp`) reply handler / open routine; the open routine reads slot 8 unchecked                                                                                                                                                                                                                                                                                                                                                                                               |
| `0x531B90`                                                                  | item factory: builds a received item's object by its tag (6 → `YO3Deck` `0x414240`)                                                                                                                                                                                                                                                                                                                                                                                                       |
| `0x43FC60`                                                                  | deck editor (`DeckEditTest`) reply handler; `0x22C8` saves missing decks locally (`0x52EE60`); `0x22CA` asks for the list again, `0x22CB` opens a dialog                                                                                                                                                                                                                                                                                                                                  |
| `0x4BD880`                                                                  | NPC duel deck check: regulation (`0x52DB30`), collection (`0x4F6340`), decks (`0x51AB00`); fails with text `0x295B`                                                                                                                                                                                                                                                                                                                                                                       |
| `0x51AA80` / `0x51AC50` / `0x51A9A0` / `0x51A930`                           | validate one deck / sizes / regulation / per-card limit                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| `0x410DB0`                                                                  | a card's count from the trunk: `cards` (or `noTrade`) byte at index row − 1, bounds-checked                                                                                                                                                                                                                                                                                                                                                                                               |
| `0x4F6340`                                                                  | builds the playable collection `(conn, flags)`: copies the trunk (slot 18), subtracts cards lent in rental records (slot 8, flag 4), and with flag `0x10` zeroes cards 5280, 5434 and 6276 (table `0x7878A0`) in `cards`/`noTrade` unchecked                                                                                                                                                                                                                                              |
| `0x4BEB40` / `0x4BFBA0` / `0x4C0C80` / `0x4BE390`                           | SelectNpcScene: builds the tab lists from the roster (slot 4, three items per NPC) / `getNpcInfo` / `decideNpc (tab, index, level)` / duel start step (agent mode 3)                                                                                                                                                                                                                                                                                                                      |
| `0x4A0B50`                                                                  | `DuelMatchingAgent` start (`EBX` = mode: 0 DUEL panel, 1 password, 2, 3 NPC, 4 duel server); steps `0x4A0E90` deck check, `0x4A1090` `0x1784`, `0x4A1790` `0x17AC`, `0x4A3340` `0x1838`                                                                                                                                                                                                                                                                                                   |
| `0x50E470` / `0x50ECF0` / `0x50F030` / `0x50F690` / `0x50F320`              | `DuelManager` (scene `0xFFFFD8FD`): constructor / Select Deck (`0x1F4F`) / avatars and `0x17D4` / waits for `0x22C4`, connects the duel server, sends `0x200A` / mode 4: connect, then `0x1838`                                                                                                                                                                                                                                                                                           |
| `0x5233A0` / `0x5201A0`                                                     | duel stream pump (pops a duel-connection message, switches on `duelRequestName` 0x10–0x15) / reads `duelRequestName`                                                                                                                                                                                                                                                                                                                                                                      |
| `0x522A50`                                                                  | pops one engine command `{id, request, param1..param4}` for a scene; handles a few itself (2, 4, 6, `0x1A`, 1000…)                                                                                                                                                                                                                                                                                                                                                                        |
| `0x49F990`                                                                  | client duel message header: `request 0x200C`, `duelRequestName` = the argument                                                                                                                                                                                                                                                                                                                                                                                                            |
| `0x517C80` / `0x518400`                                                     | `JankenScene` constructor / update (pops commands 1500–1505 when idle; 1505 there is the match's end)                                                                                                                                                                                                                                                                                                                                                                                     |
| `0x513370`                                                                  | `DuelScene` constructor (`duel_setup.swf`)                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `0x515A30` / `0x515D30` / `0x515E10`                                        | `DuelScene` step: pops commands until command 2, then opens the result / result step (`DuelResult` in slot `0x13`) / leaves the scene                                                                                                                                                                                                                                                                                                                                                     |
| `0x5083A0` / `0x5084D0`                                                     | `DuelEndEffect` constructor `(result, reason, …)` / update: plays `duel_win/lose/draw.swf`, done when the movie ends                                                                                                                                                                                                                                                                                                                                                                      |
| `0x510950` / `0x510B70` / `0x510D50`                                        | `DuelResult` constructor / its nine steps (`0x512070` waits for 1500/1504 or front flag `0x20000`, `0x512430` match movie…) / Flash callbacks (`requestData`, `getResult` `0x511200`, `requestStarCount`, `finish`)                                                                                                                                                                                                                                                                       |
| `0x4FF000` / `0x50007C` / `0x4FB7F0` / `0x4FC520` / `0x5000E0`              | `DuelCardManager` (DuelScene `+0xBC`): card commands `0x12`–`0x29` / its switch by command id − `0x12` / a card's effect modes (0 move, 3 vanish, …: queues of card states via `0x516180`) / the vanish state: label off, effect `0x33` (the shatter), card hidden (`0x4FB220`) / a card's move (always mode 0; a pile it leaves counts down)                                                                                                                                             |
| `0x500470` / `0x5003A0` / `0x4F8240` / `0x5005D0` / `0x52A400` / `0x500640` | `DuelCardManager`'s card objects: by uid (a map at `+0x2C`) / made for a uid when missing (0x138 bytes) / the object at a place (field zones: the slot array at `+0x4C + (zone + player·0x11)·4`; the hand: by index) / a hand card taken out by index (the hand lists: `+0xD4 + side·0x18`, a vector at `+0xE0`) / a card put at a hand's end (push_back) / a hand renumbered by position (each card's index into `+0x82`, then `0x4FB7F0`). What the duel check (`duelcheck.rs`) models |
| `0x4FF3A5` / `0x5240F0` / `0x4FE4D0`                                        | `DuelCardManager`: DeckReset `0x16` {player, pile zone} / the engine's count for a player's zone (setup `MainDeckNum`, `ExtraDeckNum`) / a pile's count: shown, hidden at 0, the field label's count (`0x50BED0`)                                                                                                                                                                                                                                                                         |
| `0x4FEE70` / `0x4FFF14` / `0x4FBAA0` / `0x4FFD8E`                           | `DuelCardManager`: event entry (every `0x2001` command, whatever its id) / the tail after each command: monster records re-read (`0x5222D0`), a face-up card whose record changed takes it and flags its label (`+0xD5`) / the label redraw (fields 6 ATK, 7 DEF, 4 and 5 from record values 7 and 8) / `0x27`: a card's counters (map at `+0x130`, by kind; shown by effect mode 5 `0x4FC7E0`, icons `0x789020`, names UI text 200 + kind)                                               |
| `0x501560` / `0x501250` / `0x4E5410` / `0x4E7990`                           | `DuelChain` (DuelScene `+0xC0`): commands `0x33`/`0x34` / its states (1–2 a new link, 3–4 the `data/gfx/duel_chain.swf` banner, 5–6 a link resolving) / an effect at a field place (none past place 16) / place → field position from the table at `0x81AE38` (17 places, turned for the opponent)                                                                                                                                                                                        |
| `0x5165A0` / `0x506FA0` / `0x507750` / `0x507940`                           | `DuelSummon` (DuelScene `+0xB4`): commands `0x2A`–`0x32`, Tribute / Material / Tuning Set, Reset, Run {player, zone, uid, variant}; Tuning Run's variant keeps the level sums (`+0x64` Tuners, `+0x6C` their count, `+0x68` the others) / `DuelFusion` (`duel_fusion.swf`) and `DuelSynchro` (`duel_synchro.swf`), made by RunFusion `0x3A` by its kind / DuelSynchro's steps: it walks the material list (engine state `+0x1330`, command 1015/1016) from the Tuner count on             |
| `0x50FC00` / `0x50FDF0` / `0x510220`                                        | `DuelManager` after a duel: match result set → leave (`0x510220`), else 1504 → Card Swap (`0x50FDF0`), 1500 → next duel (`0x50F690`)                                                                                                                                                                                                                                                                                                                                                      |
| `0x790C50`                                                                  | DuelMenu's Rule Format table: `match_type` by button, 1 Single Mode, 3 Match Mode, 6 Both                                                                                                                                                                                                                                                                                                                                                                                                 |
| `0x46FEB0`                                                                  | `GoDuel` (menu bar `go_duel`): the matching agent (`0xFFFFD8F7`) idle → DuelMenu (component `0xFFFFD908`); waiting (`0x4A1D10`) → cancel (`0x4A0BD0`)                                                                                                                                                                                                                                                                                                                                     |
| `0x49D070` / `0x49D310` / `0x49D8F0`                                        | `DuelMenu` constructor / its first step (`0x17FC` → `0x17FD` counts) / Flash callbacks (`requestDataPlayers` `0x49DB30`, `requestDataAuto` `0x49DD10`, `decideAuto` `0x49DF50` → agent mode 2, `requestDataDuel` `0x49E210`, `decideDataDuel` `0x49EE90`, `cancelMenu`, `openRegSelect`)                                                                                                                                                                                                  |
| `0x4A0B50` / `0x4A0E90`                                                     | `DuelMatchingAgent` start (mode in EBX: 0 DUEL panel, 1 a player's duel, 2 auto, 3 NPC, 4 `0x1838`) / deck check: regulation by the record's `regulation_id`, `duel_regulation_id`, else the login one (connection `+0xC8`), loaded from `data/regulation/` (`0x52DB30`), then `0x51AB00` over the local decks                                                                                                                                                                            |
| `0x4A1380` / `0x4A15D0` / `0x4A1D10` / `0x4A2D30` / `0x4A2FB0`              | agent steps: auto match `0x1798` / its cancel `0x17A2` / the wait (`0x17B6` offers answered by `0x17CA`, `0x1978` → next) / the match push `0x1978` (`vsPlayerData` → MainGamen `+0x408`, `duelData` → `+0x88C`) / the opponent dialog ("LV1 Kaiba", match type), then the duel scene                                                                                                                                                                                                     |
| `0x4C8CD0`                                                                  | duel dialog factory by kind (command `0x36`; table `0x4C9178`): 0 OK, 1 Info, 2 Yes/No, 3 Effect, 4 Select, 5–6 Type, 7 Attribute, 8 Position, 9 Coin, 10 Dice, 11 Number, 13 Discard, 14 Ritual; ECX = param3, EDX = param2                                                                                                                                                                                                                                                              |
| `0x4C2090` / `0x4C29D0` / `0x4C6410`                                        | every duel dialog's Flash `decide` → vtable 16 (keeps the Flash result at `+0x38`) → vtable 15, which sends it as `duelRequestName 4 {DLGResult}` (`0x521A70`)                                                                                                                                                                                                                                                                                                                            |
| `0x4C5120` / `0x4C51A0` / `0x4C5560`                                        | `DuelEffectDialog` (kind 3) constructor / show (`dlg_yesno.swf`, or `dlg_yesno_card.swf` with up to five rows from `+0x9BC` when `+0x2A0` is `0xFF`) / whether to show: level param3 ≥ 4, else the `invoke_conf` duel option                                                                                                                                                                                                                                                              |
| `0x4C5750` / `0x4C5880` / `0x4C5B20`                                        | `DuelSelectDialog` (kind 4) constructor / show (`dlg_select.swf`: labels from the `0x3F0` values with bit 15, text = low 14 bits, at most four) / result: the label's value index                                                                                                                                                                                                                                                                                                         |
| `0x4C5E50` / `0x4C5FC0`                                                     | `DuelSelectStandDialog` (kind 8) constructor (param3: uid, bit 16 face-up defense) / show (`dlg_selstand.swf`, `dialog.faceType`, `dialog.cardId` from the uid's row)                                                                                                                                                                                                                                                                                                                     |
| `0x4C72D0` / `0x4C73A0` / `0x4C74F0`                                        | `DuelCardListDialog` (command `0x37`) init (kind → picks OK needs) / show (`dlg_cardlist.swf`, message `0x519870`) / close: sends `6`, `7` per pick, `4`                                                                                                                                                                                                                                                                                                                                  |
| `0x4C76B0` / `0x4C78A0`                                                     | the card list's Flash callbacks `getListInfo` (count, max, accept) / `getCardInfo(i)` (row from `+0x9BC`, mark from `+0xE6C`, image id, attribute, ATK/DEF)                                                                                                                                                                                                                                                                                                                               |
| `0x50B700`                                                                  | DuelFieldManager mouse handler: left click on a card → its menu / card command (`0x4F9510`); right click with other-flag 6 set → `duelRequestName 5`; event {0 move, 1 press, 2 release; button 0 left, 1 right; x, y}, acting on the release                                                                                                                                                                                                                                                                                                                                      |
| `0x4E55A0` / `0x78A608` / `0x809380`                                        | the effect manager's spawn (its vtable `+0x68`: id or -1, 0, parent node, effect, from, to, flags) / the effects (24 bytes: duration, kind, picture, …) / their pictures (`0x30` bytes: size, …, colour `+0x24`, texture `+0x28`, material `+0x2C`); for picture `0x59` the flags are a mask of field places, zone + 16 * side |
| `0x50B3C0` / `0x50B46F`                                                     | moves the pointer to the first lit card as a choice begins (through the mouse's `SetCursorPos`, `0x53A480`) / its read of the duel option `auto_focus`, which `chain-field.h` answers for chain questions |
| `0x531B90`                                                                  | item factory by tag: 3 record, 4 request, 5 `YO3PasswordKey`, 6 deck, 7 `YO3DuelData` (children by name: `gameServer`, `regulation`, `rule`, `players`, `result`; `0x5315C0`)                                                                                                                                                                                                                                                                                                             |
| `0x4EEB90`                                                                  | object factory by id: `0xFFFFD8F5` FrontServerConnection, `0xFFFFD8F6` DuelServerConnection, `0xFFFFD8F7` DuelMatchingAgent, `0xFFFFD8F8` AutoMatchingAgent, `0xFFFFD8F9` CommunicationAgent, `0xFFFFD8FD` DuelManager                                                                                                                                                                                                                                                                    |
| `0x4A523F`, `0x4A551E`, `0x4A5D05`                                          | `CommunicationAgent` switches (195/106/102 cases)                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `0x413FE0`                                                                  | address of front dataset slot `EDI` (vector at `+0x16C`); the global dispatcher keeps some replies there: `0x2711` → 4, `0x251C` friend list → 6, `0x252A` black list → 7, `0x2D6C` rental records → 8, `0x21FC` news → 10, `9000` trunk → 18, `0x22C4` duel data → 20 (flag `0x8000`), `0x2009` duel's end → 21 (flag `0x20000`), `0x2774` → 23, `0x24BA` → 24                                                                                                                           |
| `0x45E6D0` / `0x45E810`                                                     | "is this player a friend / ignored?": read slots 6 / 7 with no NULL check, for every player listed                                                                                                                                                                                                                                                                                                                                                                                        |
| `0x45F390`                                                                  | player search request builder (Detailed Search criteria → `search_flag` bits)                                                                                                                                                                                                                                                                                                                                                                                                             |
| `0x475A20`                                                                  | fills a list entry (`ppInfo`) from an item; ECX picks the kind: 0 player, 1 NPC, 2 friend, 3 ignored, 4 team member                                                                                                                                                                                                                                                                                                                                                                       |
| `0x435950`                                                                  | ChatWindow dispatcher: `0x2455` push, then a jump table for `0x2456 + n` (send / list / enter / exit)                                                                                                                                                                                                                                                                                                                                                                                     |
| `0x434D20`                                                                  | reads one chat room item (`id`, `name`, `capacity`, `num`, `region`, `status`, `type`)                                                                                                                                                                                                                                                                                                                                                                                                    |
| `0x4F3C10`, `0x4F3CF0`, `0x4F4280`                                          | chat requests `0x2135` (list), `0x2136` (enter), `0x2137` (leave)                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `0x4F17DF`, `0x4F45A5`                                                      | heartbeat `0x2724` builders (30 s / 120 s)                                                                                                                                                                                                                                                                                                                                                                                                                                                |

## The connection mod

The authenticated launcher injects `tools/mod/auth.c` before resuming the game. Its import hooks
for `GetPrivateProfileStringA`/`GetPrivateProfileIntA` supply local endpoints, `InternetOpenUrlA`
redirects asset downloads, and Winsock connect/send/close restrict sockets to the launcher and add its local cookie.
The import table of this ver.1.153 client uses WSOCK32 ordinals: connect 4 at `0x7587D0`, send 19 at `0x7587F4`,
closesocket 3 at `0x7587EC`. Both named and ordinal layouts have a native/Wine test executable. A missing import
or environment value rejects DLL initialization; the injector terminates the suspended process instead of resuming.
Account credentials remain in the Rust TLS launcher. No binary or INI file is patched on disk.

See [authentication.md](authentication.md) for the session binding and [protocol.md](protocol.md#authenticated-transport)
for the outer protocol. These hooks describe our mod, not claims about Konami's authentication.

Before injection, `yo3-launcher::components::inspect_game` maps executable RVAs through the PE section table and
checks the same four byte signatures used by the native hooks: `0x46964B`, `0x4F44BD`, `0x514212` and `0x5159EA`.
Each must lie in file-backed executable section bytes. The SHA-256 fingerprint and mod release/commit/ABI are logged
for identifying builds; the supported layout remains the contract, rather than trusting a version string.

The original executable imports `d3dx9_40.dll`, `MSVCR90.dll` and `MSVCP90.dll`; its manifest requests the x86
`Microsoft.VC90.CRT` assembly, version `9.0.21022.8`. The 32-bit injector's `--check-runtime GAME.exe` reads that
manifest as data, activates its context and probes only these known dependencies from the game/system runtime
locations. It then reads the executable's import table as data and looks up every imported function where the
game's loader would find it (the game folder, then Windows; WINMM in Windows' copy, which our loader forwards to). A
missing one is `stage=runtime-import windows_error=127`, naming the function, the DLL and which copy lacks it. It does
not invoke the game or its local WINMM loader. Desktop validation and script startup both run this check before
connecting. This covers dependency loadability, not graphics initialization or UAC consent.

Windows loads a suspended game's DLLs when its first thread runs, and that is the injector's `LoadLibraryW` thread. A
missing DLL or function ends the process there, and the thread's exit code is the process's, `0xc0000139`, not a
module address ([#41](https://github.com/usersina/yo3-revival/issues/41), Windows 10 LTSC 2019: the injector used it
as the DLL's base and reported `stage=mod-ready-thread windows_error=5`). The injector now checks the process after
the loader thread and reports `stage=game-startup process_exit_code=…` with what the code means (`0xc0000139` entry
point not found, `0xc0000135` DLL not found, `0xc0000142` DLL initialization failed, `0xc000007b` wrong architecture);
Desktop shows "Windows stopped the game while loading its DLLs." Wine resolves the executable's imports before any
injected thread runs, so only native Windows reproduces this; `yo3-missing-import-test.exe` (built by
`tools/mod/build.sh`, it imports a function KERNEL32 lacks) is the fixture for both checks.

Native Windows 11 (build 22000.2538) exposed a path-boundary failure: the same supported executable passed the
32-bit checker with a normal drive path and failed `stage=runtime-image windows_error=2` with the `\\?\` form
returned by Rust's `canonicalize`. `yo3-launcher::runtime::native_path` uses `dunce::canonicalize` on Windows,
preserving file identity while choosing the compatible spelling where possible. Runtime checks, injection paths
and Desktop's direct-loader configuration share this boundary. The Windows-only `native_paths` regression failed
before the fix and passed afterward with spaces and Japanese characters; actual Desktop validation also passed.

Native failures log stable `stage=...` labels, Win32 errors where available and process exit codes. DLL hook
rejections distinguish launch state, imports, login, starter and duel hooks, retaining fail-closed behavior.
The Rust helper includes a bounded, redacted native stderr tail in startup errors so Desktop details and exported
logs preserve the cause instead of reporting only EOF. Full native Windows play/elevation checks remain separate
from these dependency and path checks.

Native Windows 11 also mapped the supported game at `0x006D0000`, exposing the DLL's old fixed-base guard.
`tools/mod/game-image.h` resolves preferred evidence addresses through the actual module base. Login string
imports, starter code/data/vtables and duel callbacks/globals all use that mapping. Relative CALL signatures stay
exact; the MOV update-callback guard checks its relocated operand. ASLR remains enabled. Synthetic full-size
fixtures contain real PE callback relocations and also link at `0x600000`: the old DLL failed and the corrected DLL
passed on native Windows and Wine. The real native client reached player selection, the main map and a deck editor
showing a selected 40-card starter and 498 Trunk cards.

The original executable's administrator manifest also caused native startup to prompt for UAC, then fail injection
with `VirtualAllocEx` error 5 when the game ran above the standard-user injector. The Windows launcher now appends
`RunAsInvoker` to the injector child's `__COMPAT_LAYER`, preserving inherited compatibility flags and leaving the
launcher/server environment unchanged. A Windows-only regression went red/green for that boundary. Actual Desktop
Normal mode then resumed the game without a UAC prompt; token inspection confirmed the app, helper, server and
game were all non-elevated. A fresh NativeSmoke player received its selected starter before entering matchmaking,
without opening Deck Edit. No executable manifest or machine UAC policy is changed.

### Skipping the stock login form

The launcher authenticates before the game resumes. The original form adds no authentication: **ONLINE** can go
straight to player selection. `tools/mod/login.h` redirects only the verified native `CALL` at `0x46964B`
(`E8 50 6C 08 00`, originally `0x4F02A0`, invoking the movie's `StartLogin`). `LoginWindow`'s frame handler
`0x469440` reaches it once, after its startup countdown and normal scene preparation.

The replacement performs the gate-connect step of native `goLogin` (`0x46B5FF…0x46B62C`): copy the window's
gate host (`+0x10DC`) into its gate connection (`+0xB0`, string at `+0x78`), set port `+0x94` from window
`+0x10F8`, then call the connection's virtual slot `+0x38`. String assignment uses the game's own import
`0x7583B4`. The call-site bridge takes the window in ESI, preserves callee-saved registers and matches `ret 4`.
Saved login strings, remember flags and native error state stay untouched; no password or account key is supplied.

The original `login.swf` frame 1 starts with a fully transparent login form and stops. Avoiding `StartLogin` leaves
the form hidden. The normal successful player-list handler still invokes `StartPSelect`; its frame check accepts any frame
below 12 and enters player selection. Native failure dialogs, player creation and Cancel remain responsible for
their own transitions. No stock files are patched, and an unexpected call instruction refuses mod readiness.

The shared C fixture checks both fresh and saved login data, preservation of unrelated native state, and byte-guard
rejection. `tools/mod/test-dll.sh` also runs it as 32-bit Windows code under Wine and independently checks changed
login and starter hook sites. Live verification is recorded in [the history](history.md).

### The game's own login form (#34, research R1)

The required mod skips the form at ONLINE (above), except when the helper has no saved sign-in for the server: then
`login.h` sends the one call at `0x46964B` on to `StartLogin` (`0x4F02A0`) itself, registers and stack as they were, and
`login.swf` shows "Welcome to the world of Yu-Gi-Oh! ONLINE!" with User ID, Password, Save User ID and Save Password
(texts 10300–10305). It asks the helper first (`login-form.h`, `GET …/revival/login-state`: "form" or "ready").

- **goLogin** (`0x46B550`, the form's OK) stores the User ID and Password boxes in the LoginWindow's std::strings at
  `+0x4C` and `+0x68` and copies them to UserData `+0x338`/`+0x354`, starts the gate connection (`+0xB0`, slot
  `+0x38`), then reads the checkboxes `login_win.isbtn.Checkd` and `login_win.psbtn.Checkd` into `+0x88` and `+0x8C`
  (1 = ticked). The strings are MSVC 2008 `std::string`s: text inline at `+4` while the capacity (`+0x18`) is under 16,
  else a pointer there; size at `+0x14`.
- **The hand-over.** When the game then connects to the front, the DLL posts the User ID, the password and Save Password
  to the helper on the local HTTP port and blanks `+0x68`. The helper signs in (account operation `login`, `stay` with
  Save Password, the device token into the credential vault) and the front answers the game's `0x1F47` with the result
  or a refusal (protocol, "Direct start's sign-in"). After a refusal the game returns to the title screen; its next
  ONLINE shows the form again.
- **What the game saves.** On `0x219A` the handler `0x469C00` writes options.y3o's `lastLogin` (the User ID with Save
  User ID, else empty) and a `users\<md5>.y3u` record with `isSavePassword`, `uname` and `password`, the last from the
  window's `+0x68` **whatever Save Password says** (`0x46A2C7…0x46A33A`). With `+0x68` blanked first, the record holds an
  empty password; Save User ID keeps working as the game's own. Live (2026-11-16): after a login with both boxes ticked,
  `{"isSavePassword": 1, "password": "", "uname": "formtester"}` and `lastLogin` "formtester"; the password appears in no
  file of the game folder, Documents or the Wine prefix. UserData `+0x354` keeps it in memory, as the stock client did.
- **The form's limits** (`login.swf` sprite 67): `uid.restrict` and `pwd.restrict` are `"A-Z a-z 0-9"`, and the boxes
  take 16 characters (live: 16 asterisks for 17 typed). So the server takes User IDs of 3–16 and
  passwords of 8–16 letters or digits only (`logins.rs`), and every account can sign in through the form.
- **Delete Player's prompt** (R4, #23) compares locally in Flash: `login.swf` frame 60 checks
  `_root.passWord == _root.delpassword` and sends only `goDelete(player)`. `passWord` is the form's password, so with the
  form it is the real one; when the form was skipped it is empty.
  So after a sign-in through the launcher the real password was refused and an empty box accepted. Revival asks for the
  player's name instead (`tools/mod/delete-name.h`, movie `flash/delete-name`, loaded into `login.swf` on the FxDelegate
  call `StartPSelect`): the label of `delwin01` (frames 51 to 60) says `Type "NAME" to delete this player.`, Confirm
  (`okbtn.onRelease`, set on frame 54) checks the name, capitals aside, and tells a wrong one in the same window, and
  `passWord` is only then what frame 60 compares equal; it is the game's again once the window closes. A name with
  characters outside plain ASCII is confirmed with the word DELETE. Live 2026-12-31: wrong, empty, right, cancelled.

Tests: `tools/mod/login-test.c` (native through `login_flow.rs`, and under Wine in `test.sh`: the strings, the blanking,
the requests), launcher `direct_start.rs`, and `tools/mod/test-direct.sh`'s #34 rows (form, wrong password, Save
Password, ban).

### A Documents folder per server (#35, research R5)

The client finds its folder in two places only, both `SHGetFolderPath(CSIDL_PERSONAL | CSIDL_FLAG_CREATE)` (`0x8005`)
followed by `PathAppend` "Yu-Gi-Oh! ONLINE 3": the wide call at `0x52B93F` (in `0x52B8E0`, run once at startup from
`0x40B800`; its result is cached behind `0x82D2C8` and becomes the file component's root) and the narrow one in
`0x52BF40` (the duel-log paths, `%s\players\%s\duellogs\%s\%s` at `0x52BF40`'s caller). Everything else is built on
those roots: `options.y3o` (read at startup, written on a login and at exit), `users\<md5>.y3u` (written on `0x219A`),
and per player `players\<pname>\` with `<pname>.y3p`, `decks\*.y3d` (Edit Deck saves, our starter deck), `mail`,
`avatars`, `regulations`, `duellogs\cache` and `duellogs\myduels` (after a duel). The executable imports no other
folder lookup (no `SHGetSpecialFolderPath`, Known Folder or environment call; its registry reads are the OS version,
CPU and keyboard layouts). Answering those two calls is therefore enough, and it touches no other path: `documents.h`
does it per server (`YO3_SERVER_ID`, from the launcher, the Desktop's Play and direct start's ready file alike). The
first server played on keeps the original folder (`revival-server.txt`); every other gets `Documents\YO3 Revival\
servers\<id>\Yu-Gi-Oh! ONLINE 3`, starting with `options.y3o` copied. **D13: yes.** Live (2026-11-16, a fresh
Documents, two scratch servers each with a player "Duelist"): server A claimed the original folder; with a second deck
"Only On A" in it, A's Select Deck listed both decks and B's only its own Starter Deck, kept under
`YO3 Revival/servers/35b82924973c0938/`; A's folder was unchanged. An extra game of the Desktop's Play as… (#64) is given a
derived id the same way (`yo3_launcher::game_data_id`: the server's id and the account, 16 hex digits, via the helper's `--data-key`),
so each account's game has a data folder of its own without any change to the DLL; the main game keeps the server's.

### Direct start (#33)

`yo3.exe` opened directly loads our `winmm.dll` from its folder (the game imports seven WINMM functions, which it
forwards). Its import hooks wait for the game's first `[Yo3]` INI read, then start the helper named by the private
configuration (`HKCU\Software\YO3 Revival\LoaderConfig`), load the connection DLL once the helper's ports are ready,
and let the game go on; the helper signs in meanwhile (protocol, "Direct start's sign-in"). What the player sees when
that fails is the game's own: the helper answers the front's login with one of LoginWindow's refusals.

- **No helper** (missing files, a changed DLL, a helper that exits early). The loader keeps the game offline: it
  redirects `0x46964B` itself (the same login skip as the DLL, `login.h`), answers `GateServerAddress` with 127.0.0.1,
  refuses the game's connects and WinInet requests, and shows one line once. The stock client's patch check runs at
  start, so ONLINE then shows "You will need an active Internet connection to play ONLINE." and the client closes
  itself after OK (live, 2026-11-16). A DLL that loaded but failed its readiness check still stops the game: it has
  already hooked the imports.
- **Delete Login Data** (`signout.h`, the Yes branch's save call `0x4CA488`) asks the helper over the local HTTP
  port to revoke the device's saved sign-in. The DLL's own Winsock imports carry no launch-cookie preface (only the
  game's imports are hooked), which the local HTTP port expects.
- **Wine** runs a Linux program started by a Windows one (the helper starting your own server) through a double fork:
  its parent becomes the session's init, its standard input `/dev/null`, its environment Wine's own, not the one asked
  for, and its exit code meaningless. The launcher therefore starts the Linux server as `/bin/sh -c WRAPPER` with
  `/usr/bin/env` for the variables; the wrapper feeds the server's input while the helper touches a heartbeat file
  (`yo3-launcher` `direct::WRAPPER`). A Windows program started under Wine reads Wine's own credential store, so the
  Linux launcher copies a saved device token there (`yo3-launcher --vault-set`).

### Automatic local deck initialization

`tools/mod/starter.h` also redirects the verified CALL at `0x4F44BD` to a wrapper around the original global
front dispatcher `0x4F4A00`. The expected bytes are `E8 3E 05 00 00`; an unexpected game-sized executable rejects
DLL readiness before login. Only the in-memory displacement changes. Native/Wine fixtures cover changed bytes
and the suspended-process failure path. This targets ver.1.153; the executable and INI on disk remain unchanged.

The wrapper observes `0x22C8` after native dispatch, on the game thread. Player selection at `0x46BDB0` already
loads the local cache through `0x52F240`. The front connection retains player id at `+0xD4`, regulation at `+0xC8`
and dataset pointers at `+0x16C`/`+0x170`; collection slot 18 and rentals slot 8 must exist before initialization.
FileManager is `*(0x82D2C8)`, its root string is `+0x50`, deck-map tree `+0x1000D8`, reload flag `+0x1000F8`.
`0x51AB00` checks cached decks; `0x51AA80` checks one candidate with EAX=deck, EBX=three pointers: card table
`*(0x82EBA8)`, regulation from `0x52DB30` (parsed by `0x414630` with ESI=regulation), collection from
`0x4F6340(connection, 0x1D)`. Both collection/regulation objects are released with their native virtual destructor.

The native serializer `0x52C320` is thiscall(FileManager, deck, by-value GameString), returns zero on success and
consumes 32 stack bytes. The 28-byte MSVC string has proxy at `+0`, inline buffer/heap pointer at `+4`, length at
`+0x14` and capacity at `+0x18`; constructor/destructor imports are `0x7583CC`/`0x7583D4`. We serialize to a unique
staging file, atomically move without replacement, then reload the native cache; reply objects are never retained.
The player's name comes from the user-data map at `0x82ECA4`. Profile config `*(0x82EC10)` contains `deckInfo`;
only an empty `cursor_deck_name` is set through its native string setter and saved by `0x52E200`.

### Editor saves reach the server

`tools/mod/deck-upload.h` redirects the verified CALL at `0x415A4D` (bytes `56 E8 BE FB FF FF` from `0x415A4C`: `push
esi; call 0x415610`) to a stdcall wrapper. `0x4159B0` is reached only from the deck editor's save `0x4442E0`
(`DeckEditTest`: Save, its overwrite confirmation and New); it stores the name in the editor's deck model, makes the
record with `0x415610(model)` (stdcall, a new `YO3Deck`, vtable `0x794BEC`, type byte `+0x34` = 6) and writes it with
`0x52EE60` before deleting it. The wrapper sends that record before the write, built as Select Deck builds its upload
(`0x50EEAD`-`0x50EF8C`): `0x40A190` (stdcall, the 0x6C-byte request), YO3Request vtable `0x7955F4`, type byte 4,
`0x41BCA0(0x1F4F)` (thiscall), `update_type` 1 through the map at `+0x60` (vtable `+0x14`: by-value key string, then
the int), the item with `0x40A320`, ownership byte `+0x50` of the item list at `+0x68` cleared (as `0x50EF63`), send
`(*(front+0x74))->vtable[0x50](request)`, destroy with `0x40A210`; the record's parent pointer `+0xC` is restored.
The front connection is the one the editor finds at `0x441340`: UserData (`0x40A500`) `+0x60` registry, vtable `+0x30`,
id `0xFFFFD8F5`. Like `netlog.h`, the hook treats an image smaller than `0x42E000` as a contract fixture (their code
occupies these low addresses); in the game an unexpected byte refuses DLL readiness (`stage=mod-deck-hook`).
Names and paths are bounded and checked before filesystem operations. This changes local behavior, not the deck
wire format or exported mod ABI. Any existing local deck or nonempty saved selection prevents setup, regardless of validity. A per-player
`revival-starter.initialized` file records setup or discovered existing decks/selection; automatic setup never undoes subsequent manual edits or deletions. Existing selections take precedence; no legal candidate leaves the profile untouched. See the [deck protocol](protocol.md#decks-deck-editor-deckedittest-handler-0x43fc60).

### Card search (issue #54)

Edit Deck's Search Text (`deck_sort_text.swf`: `TextSearchExecute(text, Card Name, Card Text)`, both boxes ticked by
default) and the card lists at Blister's both register `TextSearchExecute` (`0x4955C0`, `0x466FA0`), which converts the
text from UTF-8 and filters **the list shown** with `0x416C10`: a card stays when the text is in its reading
(`0x537570`, only when `0x406680()+4` is 0) or name (`0x5374B0`), or, with Card Text ticked, its text (`0x537510`).
Neither box ticked keeps the list. Live (2026-11-19, 498-card trunk): "Red" found 2, "red" 0; "Dragon" found 12, then
"Red" 1 of those 12; after a search with no result every search finds 0 until Reset (`KabanSearchReturn(5, false)`).
The comparisons are msvcrt's `wcsstr`, loaded into `edi` at `0x416D40` and `0x416DDD` (`8B 3D 80 85 75 00`, `mov edi,
[0x758580]`; the operand is relocated under ASLR). `tools/mod/card-search.h` replaces both with `mov edi, imm32; nop`
pointing at `yo3_wcsistr` (case-blind, `card-search-logic.h`); `0x416C10` has no other caller. An unexpected byte refuses
DLL readiness (`stage=mod-card-search`); a contract fixture's small image is left alone, as `deck-upload.h` does.

Since 2026-12-14 `yo3_wcsistr` is a word matcher in wcsstr's place: the query is split at spaces and every word must
occur, in any order, ignoring case and punctuation (hyphens, dots, apostrophes, quotes, brackets, the Japanese middle
dot) on both sides; a word of punctuation alone is matched as written, so the game's own `wcsstr(L"$R", query)` tests
still see `$`. The game only tests the answer against NULL.

Words count across a card's fields ("champion fierce": Gaia the Dragon Champion by its name and its text "Gaia The
Fierce Knight" + …). Per card `0x416C10` tests the reading (`0x537570`, the call returning to `0x416DB1`), then on a
miss the name (`0x5374B0`, back at `0x416E83`), then on a miss and with Card Text ticked the text (`0x537510`, back at
`0x416E03`). With Card Name ticked the text's test reuses the `edi` the first load set: a miss jumps to `0x416DE3`,
past the second load at `0x416DDD`, so the two loads can't tell the tests apart. Both point at `card_search_match`,
which tells them by its return address: the name tests add the words they found to a note (`yo3_search_name`), the
text test counts them as found and ends the note (`yo3_search_text`), and anything else (the game's `$R`, `$`, `(`, `)`
tests of the query) gets the plain matcher. A match ends the note too; each search's start forgets it. Words past the
31st count only when found together in one field. Live (2026-12-14, `:79`): "champion fierce" found Gaia the Dragon
Champion (and Spiral Spear Strike, by its text), "champion destroy" nothing.

Every trunk filter (Type, Attribute, Tag, Text…) narrows the list shown (`[trunk+0x64]`), and Reset is
`KabanSortExec(13)` (`0x465D50`, cdecl(params): the trunk at `params+0x10`, the arguments at `+0x18`; case 13 copies
the master list `[trunk+0x68]` over the shown one with `0x4166F0`, EAX the destination and EDI the source, and clears
each filter dialog's saved choices). `card-search.h` detours Edit Deck's `TextSearchExecute` (`0x466FA0`) to call
`0x465D50` with `[13, false, 0, 0]` first, then `0x4685E0` (stdcall(trunk, id, on), the button bar's
`KabanSearchReturn`) with `on` false for ids 0–13, as the Reset button leaves the bar; the search then lights its own.
So a search always looks at the whole trunk (an empty result no longer makes every later search empty), and any
other filter is off, as after Reset.

A chosen sort survives a search: KabanSortExec is detoured too and keeps the last pure sort's arguments (ids 1, 3 and
9–12; 0, 7 and 8 also filter by a range, which a search clears as Reset does), and the search sorts again by it after
its Reset. Card Name's sort dialog sends `[1, ascending]` alone; the rest are padded with zeros. The button bar's
`KabanSort` (`0x465A30`, `[id]`) with id 13 is the Reset button, which brings back the default order: it forgets the
sort. Live (2026-12-14, `:79`): names sorted Z to A, then "dragon" listed Stardust Dragon/Assault Mode first; after
Reset, "dragon" listed the default order (Buster Blader first).

Blister's lists (Trade Card, Rental) start from the full list too: their `TextSearchExecute` (`0x4955C0`, opening
`push -1; push 0x747BCE`, the unwind table relocated with the image) filters the screen's shown list `[screen+0x68]`;
their Reset is their own `KabanSort` (`0x494190`, registered at `0x48A2E8`): case 13 copies the master list
`[screen+0x6C]` over it (`0x48F280`), clears their filters' choices and redraws (`TradeUpDate`), and `0x494E80`
(stdcall(screen, id, on)) is their buttons' `KabanSearchReturn`. The detour runs case 13 and unlights ids 0–13 first.
Live (2026-12-14, `:79`, Trade Card): "dragon" then "clown" listed the ten clowns. Without the expected bytes
(`55 8B EC 83 E4 F8 6A FF` at the trunk's three, the same at `0x494190`) the DLL logs it and that search narrows as
before.

**The duel's card name search** (The True Name: DuelCardListDialogEx, `dlg_cardlistex.swf`) filters only when Filter or
Enter is pressed (`onSearchClick` → `search`, `0x4C8B90`), with a CardTextFilter (vtable `0x7A9E64`, made only at
`0x4C8220`) whose slot 1 (`0x497760`, thiscall(index), the query at `+8`, the card data at `+4`) takes the card's id
(`0x5371E0`: ecx the data, eax the list index), its name (`0x5374B0`: esi the data, eax the id) and msvcrt's `wcsstr`:
the name alone, case and all. `revert` (`0x4C8C40` → `0x4C8030`) rebuilds the whole list for the dialog's kind. The
DLL puts its own test in slot 1 (`card-search.h`): name and effect text (`0x537510`, as the name) to
`yo3_name_search`, and our movie (`flash/name-search`, loaded as `_root.dialog.yo3Name` when the dialog gets its list)
runs `revert` then `search` five frames (about 0.17 s) after the last keystroke or at once on Enter (Filter, with
nothing left to do, is hidden and the text box widened to the switch), starting the query with character 1 while its Fuzzy
switch is on: every word in any order, in the name or the text, or in the name with a typo (from 4 letters one edit,
from 8 two, a word's start enough). Off, the name contains the text as typed, case aside. The cards' ATK/DEF line
(`txAtk`, `txDef`, `txSlash`) uses font 34, which the movie neither defines nor imports, so it drew boxes: the movie
gives those fields the message line's font. The text box (`TextInputEx`, no `setSize`) is scaled to the room Filter left, so the movie scales its
two text fields back (the placeholder, `guideTextField`, left-aligned); the placeholder is the DLL's words for the mode
(`yo3_name_search_hint`, set as `yo3HintFuzzy`/`yo3HintExact`), and the switch reads "Aa", lit for the exact search as editors light their stricter one (since v0.1.71; unlit, the
default, is Fuzzy). Live (2026-12-20, headless client): "obleisk" found Obelisk the Tormentor
while typed, nothing with Fuzzy off; "paladin ritual" found Paladin of White Dragon by its name and text; the ATK/DEF
showed as "500 / 2000".

### Edit Deck's Tags (card tags research, 2026-12-14)

The game has its own per-card **Tag** in Edit Deck's trunk (UI texts 14140–14149: "Tag", "Tag A"–"Tag D", "No Tag",
"Filter by user inserted Tag.", "Right-click to insert a Tag.", "New Card", "Filter by Newly Acquired Card."). Our card
tags (Destiny, Ace, Trump) build on it.

- **Setting one:** each trunk row (`kaban.swf` `DefineSprite_261`) has a Mouse listener: a right-click on an enabled row
  cycles its `mark.mark` 0→4 and calls `MarkSet(cardid, mark)`. Native `MarkSet` (registered at `0x4638ED` in
  `KabanSelect`, vtable `0x7A60B4`; handler `0x465040`) stores the number in a byte per card row at `object+0x457E`
  (`0x2000` bytes) with no range check. The row's mark clip (`DefineSprite_221`, a 20×10 pill at x 237, y 47 of a
  ~269×70 row) polls `mark.mark` each frame: 1 red, 2 blue, 3 green, 4 yellow; other values show nothing.
- **Showing it:** `KabanGet` (`0x464140`) passes each row's byte as `respond`'s 13th argument (`mrk`), unchanged.
- **The filter** ("Filter by Tag.", the trunk's top-right button): `deck_sort_tag.swf` sends a string of 0/1 flags
  (Tag A–D, New Card, No Tag in `tileid` order 0,1,2,3,5,4) to `TagSearchExecute` (`0x463A91`, handler `0x467900`),
  which copies the bytes into list entries (`0x4650B0`: mark at `+0x1C`, new at `+0x28`) and filters with `0x417E40`:
  a card stays when the flag of its mark is set (`cmp [edi+eax*4], 1` at `0x417EDA`, a 6-int array indexed by the
  byte) or it is new and New Card is ticked. Ticked flags combine as "any of". Edit Deck only (the shop has none).
- **Saved locally, per server and player:** `0x465400` (on leaving the trunk, from `0x463F19`, and from `0x4407AF`)
  writes `Documents\YO3 Revival\servers\<id>\Yu-Gi-Oh! ONLINE 3\players\<name>\local\cardtags.y3t`: a y3 file
  (`tools/re/y3dec.py`'s format) holding one key/value blob `cards`, 0x2000 bytes, byte *n* = card row *n*'s mark
  (14-byte header). `0x465210` loads it when the trunk opens.

Live (2026-12-14, scratch server, `:78`): one to four right-clicks on four rows showed red, blue, green and yellow and
ran `0x465040` each time; Tag B with Tag D kept exactly the blue and the yellow card; the file held rows 31=1, 112=4,
184=2, 249=3 (the rows `respond` named). Searching "anime" with `anime-cards` on found 37 of 500 cards, all with
anime versions (each text starts with `[Anime]`, `profile.rs` `ANIME_TAG`); an anime-only added card's text shows
`[Anime]` too. Leaving Edit Deck sends no player refresh (`0x2CEE`): the player's record reaches the game at login
(`0x2260`) and after a duel (`0x2CF3`), so a record field changed by Edit Deck reaches duels only after one of those.
Status: confirmed.

### Card tags in Edit Deck (phase 3)

The game's own Tag pieces carry the server's tags (`tools/mod/card-tags.h`, the movies `flash/card-tags` and
`flash/tag-filter`); a server without `/web/card-tags` leaves the game's own Tag A–D on the PC.

- **The byte.** After `0x465210` loads the PC's bytes, the DLL replaces them with the server's: bit 7 marks a byte as
  ours, then Tag A–D 1, 2, 4, 8, Destiny 16, Ace 32, Trump 64. A byte of 1 to 4 from before goes to the server once as
  Tag A–D. The game saves the bytes to `cardtags.y3t` as ever; the next load replaces them again.
- **Showing them.** Our movie in the Edit Deck movie (`_root.yo3CardTags`, loaded at the trunk's first `respond`) hides
  a row's own pill (`DefineSprite_221` keeps its last frame for a value above 4) and stacks a copy of it per tag
  (`duplicateMovieClip`, its `mark` 1 to 4). Destiny, Ace and Trump are the blue, blue and red pill with colour added
  (`Color.setTransform` offsets; a `ColorMatrixFilter` draws nothing in this player).
- **Tagging a card.** The row's own right-click listener is taken off; ours calls `MarkSet(cardid, 512)` (513 for a
  Spell or Trap, race 23 or above) and then `KabanSort(6)`, the trunk's own callback (`0x465A30` → `0x466180` case 6)
  that opens `deck_sort_tag.swf`. `cardid` is the card's place in the trunk's list, as the game's MarkSet takes it:
  the list is `object+0x64`, entries of 0x30 bytes from `+0x38` to `+0x3C`, the row the first word (`0x418530`).
  While a card is picked, GFx's translator (`GFxTranslatorImpl::Translate`, `0x406740`, thiscall, its argument's
  first field the `$id` key) reads `$14150` "Tag / New" as `$14140` "Tag" and `$14104` "Filter" as `$10102` "OK";
  the dialog's first `setHelpText` (new-types.h's hook) sets `_root.GenreFlag` to the card's tags and loads our helper,
  which hides No Tag and New Card and adds Destiny, Ace (not for a Spell or Trap) and Trump as the game's own
  `listbtn`s with a game tile (`setImage`) in their colour. OK sends 9 flags to `TagSearchExecute`: the DLL's detour
  of `0x467900` sets the card's tags (`/web/card-tags/set?row=R&mask=M`) instead of filtering, and the helper closes
  the dialog with `RReadCansel(6)` (`0x4687D0`, whose detour forgets the card, as Cancel does).
- **Filtering.** Filter by Tag gets the same three buttons and sends 9 flags; the game reads its 6, the detour of
  `0x467900` the last three. The test at `0x417EDA` becomes a jump to `card_tags_keeps`: a byte of ours stays when any
  of its tags is ticked (No Tag: none of Tag A–D), a game byte as before.

Live (2026-12-14, scratch server, `:78`): Tag B, Destiny and Ace on Gaia The Fierce Knight from its dialog (mask 50;
three pills, still there after a restart), Trump on Heavy Storm (its dialog had no Ace), Filter by Tag with Ace left
Gaia alone, and Filter by Tag after a cancelled card dialog showed the game's own title, button and rows. Status:
confirmed.

**The deck's cards.** Edit Deck's Main, Extra and Side Deck are a movie of their own (`deck_edit.swf`), without the
trunk's pill. Its cards are `_root.md{n}`, `_root.ed{n}` and `_root.sd{n}` (symbol `d_card`), kept in
`_root.main_deck`, `extr_deck` and `side_deck`, laid out from `MainDeckGet`'s answers (which come as `respond`, as the
trunk's do) at x = 266 + n%15·29, y = 65 + int(n/15)·70; each shows a 29 px strip (the last 44), 64 px tall. A card's
`card_num` is its CARD_Prop row (live: a deck card's right-click tagged Crass Clown's row). Its own right-click is
unused; a left double-click within 300 ms sends it back (`KabanDrop`).
- **Showing them.** Our movie `flash/deck-tags` goes into that movie (`_root.yo3DeckPills`, at its first `respond`)
  and draws each tag as a small tab with the drawing API, in the game's pill and tile colours, stacked up the card's
  left strip. The pill's shapes (`kaban.swf` sprite 221) are not exported and this player's `BitmapData` has no
  `draw`, so they are not copies.
- **Speaking to the DLL.** The deck movie can reach only its own delegate callbacks, so it uses the deck editor's
  `CardSelect` (`0x4414C0`, the info panel's card: the game sends `[card, 0 or 1]`): the DLL's detour takes a second
  argument of 512 and above. 516 asks for every tagged row (set into `_root.yo3DeckTags`, again after each change);
  514 names row R and opens the Tag dialog through the trunk movie's `yo3OpenTag` (`KabanSort(6)` is the trunk's).
  While a dialog tags a card it is named by row, from either movie.
- **Lifetime.** KabanSelect's destructor (vtable `0x7A6074` slot 0, `0x463250`, thiscall) is patched to clear the
  DLL's note of the live trunk first, so nothing is sent to a movie that has gone.
- **The info panel.** The card details panel is `infowin.swf`; the game fills it with `setCardText(text, name, picture,
  level, colour, attribute, type, atk, def)` through FxDelegate's `call` invoke (the function's name the first
  argument), after `0x455E00` fetched the text from `0x537510` (wrapped by card-profile.h, which notes the Konami id:
  `setCardText` names none). While a trunk is open (Edit Deck, the shop) the DLL sets `_root.yo3InfoTagsMask` to that
  card's tags (the bytes of every tagged row with its id) and `flash/info-tags` (`_root.yo3InfoTags`) draws them as
  pills with their names, in the ATK/DEF field's own text format, in the free row above `_root.infwin.atkdef`, ending
  at its right edge; too many for the row, only the pills.
- **Help line.** Over a trunk card the game itself says `$14147` "Right-click to insert a Tag." (kaban's rollover);
  the deck movie says the same over a deck card. An Ace or Trump that left another card is said there once the
  dialog has closed (its closing clears the line).
- **The game's language.** Tag A–D are the game's own texts 14141–14144, which the DLL reads from its table
  (`0x51E6C0`, stdcall(table, id), on the game object's `0x406680()+0xC`, then `+0x10`, as its translator `0x40DC20`
  does) and hands the panel and the Tag dialog with ours in `_root.yo3TagWords` (`card-tag-words.h`: Destiny, Ace and
  Trump have no text of the game's, so they are ours in Japanese, English, German, French, Italian, Spanish and Korean;
  Chinese shows English, as the new Types). A `$14141` set as a text field's text is translated by the game too, but in
  its own default font, not the panel's. The moved note is the DLL's in that language with the game's own name of the
  card it left: the trunk's bytes before and after the save say where the Ace or Trump was, and `0x5374B0` (EAX the
  Konami id, ESI the card table, which card-profile.h's text wrapper keeps as the game reads a text) names it
  (`0x537570` is its Japanese reading). The server's English `#` line for that tag is then left out; an older DLL still
  shows it. Live (2026-12-14, `:79`, English): "Ace" and "Tag A" in the panel's font, and Ace moved to Giant Orc said
  "Ace moved from Crass Clown: a player has one." (the DLL's log: "its note in language 1").

Live (2026-12-14, scratch server, `:78`): the hint over Crass Clown in the Main Deck; its right-click opened the Tag
dialog, Destiny and Ace set it (`card-tags` admin read: "Crass Clown: Destiny, Ace"), two tabs on the card; Ace given to Gaia in the trunk took Crass Clown's teal tab off, and given back from the deck
card the help line said "Ace moved from Gaia The Fierce Knight: a player has one." The panel showed Destiny, Tag A and Tag C
above Crass Clown's ATK/DEF and Ace and Trump above The Unhappy Girl's, nothing for an untagged card. Status: confirmed.

### Ace and Trump in duels (card tags phase 4)

A duel reads each side's `ace_monster` and `trump_card` from its PlayerData (`0x409020`, 0 when absent; card rows): the
ace's own summon effect (`0x514E5C`: `0x21`, any other card `0x23`) and summon motion (moment 23, `summon_30`), its
attack line (24, `0x4F8430`), the trump card's activation (17) and the surprise when either leaves (`0x514A15`). The
server puts the player's Ace and Trump tags in every record of theirs (`Hub::signed`: the player list `0x2260`, the
refresh `0x2CF3`, an opponent's `vsPlayerData` and `playerInfo`), absent when untagged.

The player's own side is copied at each duel's start from the game's record of the selected player: UserData (static
at `0x82EC78`) `+0x28` is its PlayerData, whose data set (`EasyMultiPlayDataSet`, vtable `0x793B5C`) is at `+4`. That
record reaches the game only at login and after a duel (leaving Edit Deck or returning to the map sends no `0x2CEE`),
so after a tag change in Edit Deck the DLL (`card_tags_set_record`, from the save's `=ACE TRUMP` line) sets both fields with
the data set's own set-int (`0x408640`, its vtable slot 5: thiscall, a `std::string` by value then the int, `ret 0x20`;
it finds the field, else inserts an `EasyMultiPlayDataInt`), the key built through the game's import of msvcp90's
`std::string(const char *)` at `0x7583CC`, as `0x514DFD` builds "ace_monster". It checks the setter's bytes and the data
set's vtable first.

Live (2026-12-14, scratch server, `:78`, `--duel-deck 1449`): Ace put on Giant Orc in Edit Deck, then an NPC duel
without signing in again (the game had asked for its record once, at login): its summon played the long close-up
cut-in with the raised hand and the card shown full-size; with Ace on another card, Giant Orc's summon played the
short full-body one. Status: confirmed.

### Card profiles (issue #60)

The client draws a card's kind, type, level, attribute, race, ATK, DEF, text and picture from its own files; a *card profile*
(the server's `profile.rs`, served at `/web/card-profile`, or a file in `YO3_CARD_PROFILE`)
tells `tools/mod/card-profile.h` what to show instead. The format (`card-profile-logic.h`, v1) is `yo3-card-profile 1`, then
`profile NAME`, `hash 16-hex`, `card ROW CID A_HEX B_HEX GENRE_HEX64 ATK DEF` (ATK/DEF a number, `?` or `-`), `text ROW "json"`
and `art CID`; unknown lines are skipped, every list is bounded, a line whose row does not hold that CID is refused.

- **The table.** The game loads `CARD_Prop`, `CARD_Genre`, `CARD_Indx`... into one object, `env+8` with `env = 0x406680()`,
  in `0x40DEE0` (fastcall, ECX env), called only from `0x4AC30E` (`E8 CD 1B F6 FF`, the load state of `0x4AC2C0`). The DLL redirects that
  CALL to `card_profile_load`, which runs the load and then patches the profile's rows in place: `CARD_Prop` rows are 8 bytes at
  `DB+0x24` (begin) / `DB+0x28` (end), `CARD_Genre` rows 8 bytes at `DB+0x3C` / `DB+0x40`. Every reader (`0x537230` row by Konami id,
  `0x537B30` row by index, the inlined `shr eax, 0xE` ATK and `shr eax, 0x17` DEF readers at `0x4565CB`, `0x4C795A`, `0x4C8772`...) then sees the
  patched row, so the deck editor's Main/Extra rule, the Edit Deck and trunk lists, the card panels and the card search follow the profile
  with no further hook. The load is once per process: **a different profile needs a client restart.**
- **What the bits mean** (measured on all 4,834 rows against the official database, `tools/mod/genre-bits.txt`): word `a` is the Konami
  id (bits 0-13), ATK/10 (14-22) and DEF/10 (23-31); `0x1FF` shows `?` (`0xFFFF` in the getters `0x5373C0`/`0x5373F0`, 0 in the deck
  editor's ATK/DEF filter). Word `b`: kind (bits 3-7), attribute (8-11), level (12-15), spell/trap subtype (16-18), race (19-23), artwork
  (27-29). Monster kinds carry Normal/Effect and the families (0 Normal, 1 Effect, 2/3 Fusion, 4/5 Ritual, 6 Toon, 7 Spirit, 8 Union, 9 Gemini,
  10 Token, 15/16 Tuner, 17/18 Synchro, 19 Tuner Synchro); 13 is a Spell and 14 a Trap, with attribute 8/9 and race 23/24. Subtype: Spell 0 Normal,
  2 Field, 3 Equip, 4 Continuous, 5 Quick-Play, 6 Ritual; Trap 0 Normal, 1 Counter, 4 Continuous. "Special Summon only" and Flip are not
  kinds (Flip is genre bit 22): the client cannot show Special Summon only. Bits 24-26 are the card's **rarity**, the same for every artwork
  of a card: 0 Common, 4 Rare, 3 Super Rare, 2 Ultra Rare (as the pack files' tiers place them), 1 and 5 the top tiers, 6 and 7 a few
  promotional cards. `0x418890` reads them for the new-card reveal and the pack opening (`0x4784f0`, `0x479690`), which hand the Flash screen a
  glow of 0 (0, 5), 1 (4: silver), 2 (3) or 3 (2, 1, 6, 7: gold). Bits 0-2 have no reader among the card table's getters (every
  `0x537230` caller and `0x537420`); they are 1 on most rows and 0 on the newest. `CARD_Genre` is **not** a type bitmap: it holds the effect categories
  the card panel names (`0x4529F0`, `0x417A10` test one bit per category through `0x5372A0`).
- **Exact ATK/DEF.** An `a` word holds tens (0-5100) and `?`; the profile's number is only exact when it is such a value. The getters
  `0x5373C0`/`0x5373F0` (prologue `sub esp, 0xC; call 0x537230`) and the trunk list's `0x418600`/`0x418660` (a stub on their `CALL 0x537230`
  notes the id) are also wrapped. The card panels that do the math themselves (each `call 0x537230`, `shr eax, 0xE`/`0x17`, then `lea R, [eax+eax*4]; add R, R`)
  are patched at six sites, and the deck editor's range filters at four more (`card-profile-logic.h` `yo3_card_mul_sites`: ATK `0x4565C6`, `0x4C7955`, `0x4C876D`, DEF `0x4565F4`, `0x4C7982`, `0x4C879A`, the register R being eax,
  ecx or edx): the CALL becomes a stub that notes the id, the five bytes of `ten times` become a CALL to a stub that answers the profile's number (any integer, so
  1) or, with none, ten times the nine bits. The deck editor's four ATK/DEF range-filter reads (`0x418AB7` and `0x418ADE` the ATK minimum and maximum, `0x418CBF` and `0x418CE1` the DEF ones: a card is kept
  when min <= stat <= max, "?" is 0 and is taken before the multiplication) are the same pattern with R = eax, so they are the last four rows of that table (`call`, then the `lea; add` at the jump target of the "?" test),
  and a card with 1 ATK is found by a range that starts at 1. All ten are checked before any is written (a game whose bytes differ refuses readiness). The range filters' "?" is 0 for a profile's own "?" too (their stubs, `card_cb_filter_atk`/`def`, answer 0 for it; the getters answer `0xFFFF`).
- **Sorting and range search** (Edit Deck's ATK and DEF dialogs: a minimum and a maximum field, Sort Up, Sort Down). The dialog's handler (`0x465ED0` family, and its twin at `0x495332`) reads the fields with `0x6D6CB0`, a blank minimum is 0 and a blank
  maximum is 5000 (`mov eax, 0x1388` at `0x465F73`, `0x465FBC`, `0x4953AC`, `0x4953ED`; the search with the fourth argument 9 has its own `0x100`), calls the filter `0x418930` (its fourth argument 0 ATK, 1 DEF) and then the sort `0x419050`
  (EAX the sort kind, one stack word the direction). The filter walks the list and drops what is not a Monster (`0x416340`: id nonzero and kind not `0xD`/`0xE`) or is outside min <= stat <= max, the stat
  read by the four sites above. The sort writes a key at `+0x18` of every list entry and then orders by it (the entries stay in their list order for equal keys): for ATK/DEF the key is
  `(movsx16(getter) - 2 * isMonster) * 10000 + place` going up and `(0xFFFF - 2 * isMonster - movsx16(getter)) * 10000 + place` going down (`0x41926E`/`0x4192A5` call the ATK getter `0x5373C0`, `0x419362`/`0x419399` the DEF
  getter `0x5373F0`; the other kinds read the `b` word: attribute `>> 8`, Level `>> 12`, race `>> 19`, Spell/Trap kind `>> 16`). So the sort needs no hook of its own: the getters are
  the wrapped ones, and the keys hold the profile's numbers; `?` (the word `0xFFFF`, read as -1) is the lowest key going up and the last going down, 1 ATK sorts before 9 and 2501 after 2500, and equal numbers keep the list's order. A
  number above 32767 would read as negative there, so a profile's numbers are shown as 32767 at most (`YO3_STAT_MAX_SHOWN`). The one thing the profile had wrong was the blank maximum: a card of 5100 or 6000 ATK (the anime has them) was dropped by an
  open search, so with such a card in the profile the four immediates become 100000 (`card_open_max`, bytes checked first; nothing is touched without such a card or without a profile). Proof: `card-profile-test.c` and
  `card-profile-hook-test.c` (the real wrappers and stubs of `card-profile.h` over synthetic code, every pair of bounds and both sort directions, with and without a profile), and live (`tools/client/trunk-scan.py`,
  `trunk-range-check.py`; `tools/mod/make-sort-profile.py` makes a profile that gives the game's Monsters 0, 1, 9, 10, 2500, 2501, 5100, 6000 and `?`; `YO3_CARD_PROFILE` points the client at it).
- **Effect text.** `0x537510` (EAX the Konami id, ESI the table, answers the text's address) is wrapped (prologue `push ecx; mov ecx, [esi+0xD0]`); the
  card panel, the card search (Card Text) and the lists read the profile's text. The card name and reading are the game's.
- **Artwork.** Faces (`data/card/<cid>_<art>.png`) and thumbnails (`data/mini/...`) are opened, in the Flash screens and as the duel's Irrlicht textures,
  by the file system's `createAndOpenFile` `0x5505E0` (thiscall, ECX the file system, one `char *` argument, prologue `push ebp; mov ebp, esp; and
  esp, -8; sub esp, 0x24`): it asks its archives (the `.ypk` files) first and opens a name they do not hold as a file on disk, so a loose file at
  `data/card/` is ignored (live: it was) while an absolute path works. The DLL wraps it: for a card the profile lists with `art`, whose
  `card/<cid>.png` (200x290) or `mini/<cid>.png` (50x72) is in the art folder (`YO3_ANIME_ART`, else `<game folder>\anime-art`; one picture per Konami
  id for all its artworks), the name becomes that file's path. A missing file leaves the original picture (a missing thumbnail keeps the original thumbnail, so
  the launcher makes a `mini/` from each face). No image is shipped or fetched.
- **Where the profile comes from.** `YO3_CARD_PROFILE` (an absolute path, for checks), else `GET /session/<cookie>/web/card-profile` on the launcher's local relay (as
  `web-links.h`; the launcher forwards `/web/` to the server's `/web/card-profile`), else none. A game whose bytes differ at a hook refuses readiness
  (`stage=mod-card-profile`); a contract fixture is left alone; a bad profile changes nothing (`not a profile`, logged with its first bytes).
- **Live (2026-11-19, headless client, private prefix and game copy, scratch server).** A hand-made profile (`tools/mod/make-test-profile.py`):
  Mystical Elf showed `[Spellcaster/Effect]`, the profile's text, an orange (Effect) trunk bar and `1/?` in the trunk list; Flame Swordsman
  showed `[Warrior]` with a yellow (Normal) bar, counted as a Normal monster in the deck editor's Main row after it was added (the Extra row stayed 0);
  Negate Attack showed `[SPELL/Quick-Play]`, the Spell colours and icon. The text search found each by the profile's text. With generated placeholder
  pictures (`tools/mod/make-placeholder-art.py`) the face and the thumbnail of each listed card were the placeholder, the card without one the original. With the
  server's own `anime` profile (320 cards, 319 texts) over the launcher's relay: `card profile anime (hash): 320 cards patched, 0 refused`, and Flame Swordsman
  read `[Warrior]` with the anime Normal Monster text. Not proven here: a duel's field cards (the engine sends their stats), Windows, saved decks.
- **Live, round 2 (2026-11-19, private prefix, scratch server, the server's real `anime` profile over the relay, a copy of the user's image pack in `YO3_ANIME_ART`).**
  With a hand profile giving Earthbound Immortal Wiraqocha Rasca 1/1 and Mystical Elf 37/1: the trunk list, Edit Deck's card panel (`ATK 1/DEF 1`), the present
  dialog's panel and the duel's hand-card panel all read 1/1 (the picture's printed `ATK/ 100 DEF/ 100` is the card face, the pack replaces it). With the real profile
  and pack: Flame Swordsman (anime Normal Monster face, `[Warrior]`, the anime text, Main Deck), Mystical Elf (`ATK 800/DEF 2000`, anime text) and Card of Sanctity
  (`[SPELL/Normal]`, "Each player draws until they have 6 cards in their hand.") read the anime data and art in Edit Deck, the trunk list, the present dialog and the duel's hand
  panel and hover. Negate Attack read the anime art and text, but its type line said `[TRAP/Quick-Play]`: the server's profile row had kind Spell and subtype Quick-Play
  but kept the Trap's attribute (9) and race (24), which the line prints; a Spell row needs attribute 8 and race 23 (the hand profile did and read `[SPELL/Quick-Play]`).
- **Saved decks.** The DLL does not move cards between a deck's lists (the lists are the game's `std::vector`s). A local deck file (`.y3d`) is best adapted by the
  launcher before the game starts (the same rule as the server's: a card whose profile kind is Fusion or Synchro goes to the Extra Deck, any other to the Main Deck).

### Server texts and NPC duel logs (issues #10 and #12)

`tools/mod/dialog-text.h` lets duel dialogs show the server's own text. Two byte-guarded hooks: the duel pump's call
to its `duelRequestName` reader (`0x523411`, `E8 8A CD FF FF` → `0x5201A0`, ESI the message) is redirected to a thunk
that calls the reader and, for `0x7A12`, keeps the message's `text` (UTF-8, 512 UTF-16 units at most) for its `slot`;
the id still reaches the pump's default case, which drops it. And `0x40BB20` (`55 8B EC 83 E4 F8`, the duel prompt
table's `vector::at`: EDI the vector, EBX the id, returns a pointer to the entry the caller adds to the string base) is
detoured: for EBX in `0x3F00`–`0x3FFF`, EDI the vector at data manager (`0x82EBA0`) +8 `+0x84`, and the id past the
vector's end, it returns a pointer to `kept text − *(+8 +0x9C)`; every other call runs the original. Texts are kept on
the game's thread (the pump) and read there (dialogs).

`tools/mod/npc-duel-log.h` NOPs the six-byte `jne 0x5123BD` at `0x5122E6`, after `cmp dword [eax+0x804],0` at
`0x5122DF` (13 bytes checked), so DuelResult's `dlogURL` step also runs for NPC duels. Both headers fail closed like
the others (the mod refuses the game). The launcher's preflight (`yo3-launcher::components::inspect_game`) still checks
only the four original sites; the DLL checks every site it patches.

### Animation settle answers (issue #11)

`tools/mod/duel-observer.h` also takes engine command `0x5F1 {seq}` at the duel dispatcher (keeping it from the stock
`0x514290`) and, after each scene update, tests the same settlement as the snapshot (battle `+0x74`, chain `+0x58`,
every card's `+0x114`); once settled it sends `duelRequestName 0x7A13 {seq}`: a `YO3Request` (`0x40A190`, vtable
`0x7955F4`, type 4) with `request 0x200C` (`0x41BCA0`) and its fields set through the map's vtable `+0x14`, sent by the
duel connection `[0x82D2C4]`'s vtable `+0x50`, as the phase button does (`0x521180`). It skips a replay (engine
`[0x82D2C0]` `+0` is 1) but not the player's input flag `+0x284`, which the input wait 4 and a card list `0x37` set
(`0x523062`): the marker comes before them. Unsettled after 30 s it gives up (the server's allowance stands).

The same update hook runs `tools/mod/chain-stop.h`: on its first run it installs a `WH_GETMESSAGE` hook on the game
thread, which counts the left button's presses while the scene updates and the engine's input flag `+0x284` is clear;
three quick ones send `duelRequestName 0x7A17` from the next update through the same request path
(`duel_request_send`), the stop docs/protocol.md describes under "Activation Message". (The Activation Message check
`0x4C5560` reads the buttons from `0x40A500()` `+0x770`, an input object: thiscall vtable `+4` with the button, 0 left,
1 right, returning 1 while held. Sampled once per frame it misses quick clicks under software rendering.) The duel
dispatcher also takes Revival's pause marker `0x5F3 {seq}` (an NPC duel waiting at the player's empty chance) and the
update answers `duelRequestName 0x7A18 {seq}` once the snapshot test says settled, it can't read the field, or 5 s after
the marker popped.

### Rental Card List's Return button (issue #13)

`tools/mod/rental-return.h` (pure parts in `rental-return-logic.h`, tested by `rental-return-test.c`) gives the Borrowed
tab the Return button its movie wires but never places. It writes no code bytes and no movie bytes: it replaces three
RentalRecord vtable entries in `.rdata`, after checking each still holds the game's own function at the actual base
(else the mod refuses the game, stage `mod-rental-return`):

- **Accept** (FxDelegateHandler vtable `0x7A7A54` slot 1, `0x7A7A58` → `0x481D70`, thiscall `(handler, processor)`):
  after the original registers ExitRental … AdjustRental, the wrapper registers `BorrowReturan` the same way: a
  `GString` (`0x5C8C90`, thiscall, one argument; released as the game does, refcount at node `+4`, freed by stdcall
  `0x5BBC90`) and the processor's vtable `+4` `(name, callback)`. Callbacks are cdecl `(FxDelegateArgs *)`: `+0x10` the
  handler (RentalRecord `+0x2C`), `+0x14` the movie, `+0x18` the GFx arguments, `+0x1C` their count.
- **The callback** takes argument 0 (a number, the absolute row) and the borrowed list at RentalRecord `+0x90`/`+0x94`.
  Its entries are field maps, not records: the `0x2D6E` handler stores each item's `+0x68` map's `+4` copy
  (`0x48217C`–`0x4821A2`; reading them as records faulted in the map lookup `0x41A980`). It reads `rental_id` and
  `confirm_to`, sends `0x7A14 {rental_id}` as the screen sends `0x2C34` (`0x482870`: a `YO3Request`, the front
  connection RentalRecord `+0x34`, its sender `+0x74`, vtable `+0x50`) and asks the next tick to grey the row.
- **The tick** (main vtable `0x7A7A14` slot 14, `0x7A7A4C` → `0x482250`, thiscall `(this, event)`, the step that
  builds the movie at state `+0x40` 2): once built (state 3 on), the movie view is `*(*(RentalRecord+0x5C)+0x48)+4`.
  GFxMovie's `SetVariable` is vtable `+0x40` `(path, value *, set type)` and `GetVariable` `+0x44` `(value *, path)`
  (the game's `_root.canbtn.disabled`, `_root.xpos`); the movie root's Invoke `0x5CB1B0` `(name, args, count)` takes a
  path. On `_root._currentframe` 3–8 (the Borrowed tab; 9–14 are Lent) with no `_root.borrow_btn1`, it calls
  `_root.attachMovie("btn_main01", "borrow_btn1", 1000)` (the library's SoundButton with a return arrow, ~40 px),
  sets `_x` 470, `_y` 470, `helpText` "$14282", `clickSound` "SE_DECIDE", `overSound` "SE_CURSOR", and adds the click
  to `_root.click_return` (`addEventListener` with `_root` from GetVariable; managed values released with
  `0x5C98C0`). Attached clips outlive the timeline's frames, so `_visible` follows the tab. A pending row gets
  `call("BorrowSetFlag", row)`, the movie's own greying: invoked inside the callback it changed nothing (live).
- **Events** (main vtable slot 6, `0x7A7A2C` → `0x482030`): a front `0x2D6C` reaching RentalRecord makes it ask for
  its lists again (`0x482760`), and each `0x2D6E` answer is stored at `+0x6C + 0x18 × state` (`0x48211B`), counting the
  state up: past the two lists into the card view's vectors and, from state 5, past them. So once the screen
  asked for its lists (state ≠ 0) the wrapper keeps `0x2D6C` from it; the global dispatcher has already stored it
  (dataset slot 8). Without this a return, or any rental's term ending, while the screen is open would corrupt it.

Like the other wave hooks, the launcher's preflight (`inspect_game`) doesn't check these slots; the DLL does.

### The chat joins the Lobby

`tools/mod/chat-lobby.h` (pure parts in `chat-lobby-logic.h`, tested by `chat-lobby-test.c`) makes the chat window
enter room 1, the Lobby, by itself once per login, as a click in its room list would. Without it the first tab reads
"----" and a line typed on the map goes nowhere until the player picks a room. The server can't do it alone: ChatWindow's
`0x245A {room_id}` case acts only while its pending choice `+0x58` (an index into its room list) is ≥ 0,
else it just closes the list. It writes no code bytes: it replaces two ChatWindow vtable entries (`0x7A48DC`) in
`.rdata`, after checking each still holds the game's own function at the actual base (another build: nothing changes,
never a reason to refuse the game).

- **Armed** by the player-select reply `0x2266` (the global dispatch hook, `starter.h`): once per login.
- **The reset** (slot 14, `0x7A4914` → `0x435710`, thiscall `(window)`: clears the tabs and prints the three welcome
  lines when the map's chat appears) asks for the room list, `0x4F3C10` (`0x2135`, the chat agent `+0x12C` in EDI, plain
  `ret`), when the window is in no room (`+0x55` 0 or `+0x50` < 0) and picking none (`+0x58` < 0).
- **Events** (slot 6, `0x7A48F4` → `0x4358F0`, thiscall `(window, event)`, `ret 4`; the agent's `0x1004` events go to
  the dispatcher `0x435950`): once the `0x2458` case has filled the room list (`+0x13C`/`+0x140`, `0x34`-byte entries:
  `id` `+0`, `name` `+4`, `type` `+0x30`; it fills it with or without the list's movie at `+0x128`), the wrapper finds
  room 1 (type 0) and does what the click callback `0x437300` does: `+0x58` = its index, then `0x4F3CF0` (`0x2136
  {room_id}`, EDI the agent, the id on the stack, `ret 4`). The game's own `0x245A` case prints "In>>Lobby", names the
  tab and adds TRADE (live, 2026-11-22).
- A player already in a room, picking one, or who leaves or switches rooms later is left alone: it acts once per login.

### A card's owner is its uid's parity (#99)

The field's hover frame (DuelFieldManager `0x50AC20`) is blue on the player's cards and red on the opponent's, and it
takes the side from the card object (`0x4F8240` the slot's object, `0x4FB7B0` face up): `(object+0x30 ^ the player's
side) & 1`, where `+0x30` is the card's uid (set by `0x5003A0` when a move makes the object). So the client reads a
card's owner from its uid's parity; Konami's server numbered each side's cards so (the duel logs: even uids the first
player's, odd the second's). Ours numbered both decks 1, 2, 3… in turn, and half of anyone's monsters hovered red; each
side's cards (deck, Extra Deck, tokens, cards a debug duel makes) now take their own parity (`moves::uid_for`).

### The hover frame and the lock-on, for a random pick

The hover frame is a scene node, not a flag on the card. DuelFieldManager (scene+0x90) keeps the hovered place word at
fm+0x1EC (bit 0 the side, bits 1-5 the zone, bits 6-13 the index, 0x4000 hovering), kept by every mouse move, whether it takes clicks (the input wait) at fm+0x1E3, the shown
frame at fm+0x80, and one hand frame per side at fm+0x84 + side*4. For a hand card `0x50AC20` hides the shown frame
(node vtable +0x2C with 0), makes the side's frame a child of the card's node (card+0x14, vtable +0x38), shows it,
lifts it to the card node's +0x100 less 0.1 (+0xFC) and keeps it at fm+0x80. Only a mouse move to another place
(`0x50B700`) or the input wait's start and end (`0x50ABA0`) redo it, so the connection DLL can place the frame itself
each frame (`tools/mod/hand-roulette.h`, the random pick's roulette, 2026-12-12; static analysis, then live).

A lock-on (DuelCardManager `0x4FF000` case 0x19) pushes the card's step `0x4FD650` (state 0xE of `0x4FB7F0`, the card
in EAX, the state in EDX), which spawns effect 0xD6 (`0x4E5540` for a hand card) and ends when the effect does, about
half a second. The scene's command step waits while any card's step queue (card+0x114) is not empty, or a pile's
lock-on effect (manager+0x110) lives (`0x5004E0`): so lock-ons run one after another, never quickly. Effects are
removed by `0x4E6F50` (the effect manager on the stack, the effect's id in EBX; a negative id removes all of them).

### The chat's word filter is off

The game stars out every word of four lists compiled into it (the counts at `0x792550`, the wide-string tables at
`0x7FAC90`) wherever it appears in a line, even inside another word: `0x434A10` (cdecl, the line as a wide string;
returns whether it starred anything) runs on what a player sends (ChatWindow's send `0x439D20`, before the `0x2134`
request `0x4F3E00`) and on the lines it shows (`0x437DF0` and four more callers). "Blue-Eyes White Dragon" went out as
"Blue-Eyes White ****on" (the lists hold "DRAG"). `data/taboo/taboo_*.txt` in the archives is the same kind of list,
but nothing in the executable names it. `tools/mod/chat-filter.h` makes the function's first instruction
`xor eax,eax; ret` (after checking its opcodes), so nothing is starred; moderation stays the server's (mute, report).
Live 2026-11-30: `!dev place blue-eyes white dragon` reached the server whole.

### Select Player waits for its model (#132)

A player on a slow Android emulator froze on Select Player after clicking a name; waiting for the character's model to
show before clicking avoided it. Not reproduced here (2026-12-11, under CPU throttling, slow reads and slow frames), so
the guard is preventive and the log says where a screen stops. Mapped:

- login.swf calls LoginWindow (vtable `0x7A684C`) itself: a hover calls `goROverS` (`0x46BBE0`) at once and, 30 frames
  later, `goROver` (`0x46BBB0`), whose call at `0x46BBD1` loads that slot's model (`0x46C130`, ESI the window, EDI the
  slot) into the window's one AvatarViewer (`+0xA4`; every slot loads into it). A click runs the movie's `btn_erase`,
  which empties the buttons' handlers but not the hover's frame counter, then `goSelect` (`0x46B840`), `hideAvator`
  (`0x46C030`, an empty slot), `goCansel`/`goMain` (`0x46BB60`), `goAvatar` (`0x46BC70`) or later `goDelete`
  (`0x46B980`). Each handler takes the call's arguments at `[esp+4]`; the window is `[[esp+4]+0x10] - 0x2C`.
- The viewer loads a model in parts, each on its own thread of the resource service (group `0x85`); `+0x8C` holds the
  pending request (non-zero while one loads), `+0x88` the load step (9 shown, `0xB` failed).
- LoginWindow's frame handler (`0x469440`) closes the window once the select reply came and the fade is done: at
  `0x46967D` it sets its own and the viewer's close flags (`+0x28`). The manager's sweep (`0x404160`) then deletes both;
  the viewer's destructor (`0x4DCA00`) cancels a pending request and spins on the main thread until the loader thread
  ends (`0x4E9160`, `0x4E8DE0`). The loader checks the cancel only between its slow steps (reading the archive,
  making the mesh and textures), so on a slow PC the game stops drawing there. Hovering another name while a model
  loads waits the same way (`0x4DCDF0` releases the old request first).

The connection DLL (`player-select.h`, logic in `player-select-logic.h`, tested by `player-select-test.c`):

- **the close waits for the model**: at `0x46967D` the two flags are set only when the viewer has no pending request,
  so the load finishes while the game keeps drawing and the destructor has nothing to wait for; after 20 s it closes
  anyway;
- **no model load after a click**: a `goROver` after a pick is skipped until a new hover shows the list is live again
  (after a cancelled player creation or a deletion). Live, the movie's fade-out came before a late `goROver`, so this
  is the second line;
- **the log**: each click and model load with the viewer's state, the close (and how long it waited), a screen still
  open 20 s after a pick (its fade, the select reply, the flags), and a watchdog thread's line when the game drew no
  frame for 5 s on this screen, then when it drew again.

Live 2026-12-11 under Wine: a click while the model loaded (`model LOADING (step 1)`) closed 0.3 s later with it shown;
a build pretending each load takes 3 s held the close 2.7 s, then reached the map.

### What else runs in the game (#68)

Evidence for a player whose shop disconnected them (#65): the game's own connection was aborted on their PC (Windows
error 10053) while the server and the helper's connection to it were fine, and a `winmm.dll` that wasn't ours sat in their
game folder. Windows loads anything the game imports from its own folder before Windows' copy, and any module in the process
can redirect the same network functions. The connection DLL therefore **looks, and changes nothing** (`tools/mod/survey.h`,
decisions and outputs in `survey-logic.h`, tested without Windows by `survey-test.c`):

- **Before it hooks anything** (`DllMain`, `survey_scan_imports`): for each import of `WSOCK32` (the game imports it by ordinal:
  `connect` 4, `send` 19, `closesocket` 3, and the rest of 1 to 23, `yo3_wsock32_name`), `WS2_32`, and the three
  functions the DLL redirects besides (`GetPrivateProfileStringA`/`IntA`, `InternetOpenUrlA`), where the game's import table
  points. In a module of Windows' folder it is as Windows made it; in another module, or in no module at all, another
  program has redirected it (`how: "import"`); in a Windows function whose first bytes jump (`E9`, `EB`, `FF 25`, the hot
  patch's `8B FF`, push+ret, mov+jmp eax: `yo3_jump_target`) into such a module, it is a detour (`"detour"`). Our own
  loader's redirects (a module exporting `Yo3LoaderInfo`) and this DLL's are not findings.
- **From `Yo3ModReady`** (outside the loader lock, before the game runs; `survey_run`): the modules loaded from outside
  Windows' folders with file size and SHA-256 (the DLL's own implementation: no CryptoAPI under the lock), the game folder's other
  `.dll` and `.asi` files whether loaded or not, and the 32-bit Winsock providers (`WSAEnumProtocolsW` and
  `WSCGetProviderPath` from this 32-bit process: the game goes through that catalog, the 64-bit helper never does).
  A provider is Microsoft's when its DLL is one of Windows' own (`mswsock.dll`, `rsvpsp.dll`, …) or, with no path, by name.
  Under Wine nothing is flagged (its own providers, and its `WSCGetProviderPath` answers with another text).
- **Outputs.** One log line each, on the game's standard error, which the helper keeps in the game's session log and so in a
  report (`[YO3 MOD] Survey: …`; the SHA-256 in groups of 16 with colons, because the log's credential filter hides 20 or more
  letters and digits in a row; paths are masked at export like the rest), and, when the helper names `YO3_SURVEY_FILE`, a JSON
  summary (`hooked`, `modules`, `providers`, `providers_known`).
- **The launcher judges** (`yo3-launcher` `survey.rs`), after the DLL says it is ready and before the game is released:
  an `import` redirect, or a SHA-256 on `KNOWN_BAD` (empty for now), **stops the start** with no way past; another
  program's `.dll`/`.asi` in the game folder, a detour (a security product named when its DLL's name is known,
  `yo3_security_product`) or a non-Microsoft provider **holds** it until the player chooses (`--accept-foreign`: Continue
  anyway); an overlay's DLL and the like are in the report only. The helper writes its `decision` back into the survey file;
  Desktop reads that when the helper ends, and shows its dialog (`foreign.rs`) instead of an error.
- **Tests.** `test-dll.sh` runs the test executable in a folder of its own with a fixture DLL (`survey-fixture.c`) and an
  `.asi` file beside it, then with the fixture's function patched into the executable's `send` import, then with a jump to it
  written at the start of ws2_32's `closesocket`: the report must name each (module, size, SHA-256) and nothing for the clean run.
  Not tested: a real non-Microsoft Winsock provider (Wine has none), security software.
- **Direct start**: the loader sets `YO3_SURVEY_FILE` beside the helper's ready file (`direct-PID-NONCE.survey.json`); the
  helper logs what it finds (`Survey: …`) after the DLL's acknowledgement and removes the file. Nothing stops or holds a game
  opened directly: there is no window of ours to tell the player in. The DLL's own log lines go nowhere there (no console).
- Not done: a host's "clean game" setting (the server's status naming what it refuses), the issue's slice 4.

### Diagnostics in the session log (#108)

`tools/mod/diagnostics.h`: what a report needs to show how far a game got. Nothing in it can refuse the game.

- **The game's trace, line by line.** The trace (`0x4020C0`: `"%s L%d : "`, the message, `"\n"`) and Irrlicht's printer
  (`0x53C9A0`: `OutputDebugStringA`, then `printf`) go through MSVCR90.DLL's `printf`/`vprintf` (IAT `0x7585C4`/`0x7585C8`).
  The CRT is the DLL, not linked in, and stdout into the helper's pipe is fully buffered, so lines came in 4 KiB chunks,
  and a hang lost the last ones. `Yo3ModReady` calls MSVCR90's own `fflush` and `setvbuf(_IONBF)` on its `__iob_func()[1]`
  (a FILE is 32 bytes), resolved by name: the game imports neither `setvbuf` nor the DLL's CRT's stdout. `_IOLBF` is
  full buffering in MSVCR.
- **Every Flash movie**: `0x5BC830` (`__thiscall`, the loader in ecx; path, flags, a third argument; `ret 0xC`) is the
  only caller of the real loader (`0x5BF660`) and returns 0 when it can't make the movie. Its callers: `0x4068D0`
  (`data/gfx/gfxfontlib.swf`), the screens' `0x4EFE60` (no check of the result) and the cursor's `0x474840`. Detoured on
  its first 6 bytes (`mov edx,[esp+4]; test edx,edx`); `flash: PATH loaded` or `FAILED to load`, the first 400, failures
  always. A start's order: `gfxfontlib`, `mouse_cursol`, (the update check), `loading`, `intro_logo`, then at the title
  `info_window`, `chatwindow_00`, `manu_bar00`, `title_main`.
- **The language.** With no `lang` in its saved settings (`options.y3o`, `0x40B86A`), the game takes
  `0x40DE50`: `GetUserDefaultLangID() & 0x3FF` Japanese 0, German 2, French 3, Italian 4, Spanish 5, Korean 6, Chinese
  (any) 7, anything else English 1. The table `0x74E820` fills (`0x82D4B0`, `0x40` a row) gives each a letter (J E G F I S
  K C), code page and font (MS Gothic; Arial for the European ones; Dotum; MingLiU for Chinese). The letter picks the
  files: `txttbl_E.bin`, `CARD_Name_E.bin` … from `package/lang00N_X.ypk`; the released game has J, E, K (`lang000`) and
  E, F, G, I, J, K, S (`lang001`), nothing for C. The font provider (`0x5C1D10`, Korean also `0x5C1AD0`) is Unicode only
  (`CreateFontW` and `EnumFontFamiliesExW` with `DEFAULT_CHARSET`; names decoded from UTF-8 by `0x5D51C0`): the code page
  doesn't matter, a missing face does (`0x5C22F0` makes no font). The DLL logs `system: the game's default language …`
  with both packages present or MISSING and the font installed or not.
- **#108 reproduced**: under Wine with `LANG=zh_CN.UTF-8` and no `options.y3o`, the game picks C, loads no `CARD_*_E`
  files, opens `title_main.swf` and shows a black screen with the cursor. With a saved English `lang` the same locale
  starts normally.
- **The fix** (`tools/mod/language.h`, rules in `language-logic.h`, tested by `language-test.c`): the setting `lang` is
  read through two getters of the settings (`0x40A420`), both stdcall (settings, `std::string` key by value, 0x1C bytes:
  allocator, 16 inline or a pointer, size, capacity; `ret 0x20`), the index in eax: `0x408F50` (from `0x40B7C3`,
  `0x40B87D`, `0x4CAC14`, `0x4CB0B8`: startup, the files and fonts, the Options screen) and `0x409020` (from `0x436311`
  the chat window, `0x49E30F`, `0x4D51C5`, `0x4D81A6`: the duel and event requests). Live: -1 before the setting is
  saved, 7 on a Chinese Windows from both. Both are detoured on `push -1; push 0x734AD9` (the handler's address
  relocated with the image: a fixed byte pattern failed under ASLR). A `lang` whose `package/lang001_X.ypk` is missing
  answers English (1), when English's is there; the saved setting stays. Live under `LANG=zh_CN.UTF-8`: a first start
  and a saved Chinese setting both reach the title (`_E` files), the map, the chat Lobby and an NPC duel with English
  card texts; an English Windows is unchanged. The login's `0x1F48 {lang}` then says 1, so the server's default flag
  is the UK's ([protocol](protocol.md)).
- **Its font too** (Windows 11 VM, 2026-12-04, each Windows format set with `Set-Culture` and no saved settings): Japanese,
  German, French, Italian and Spanish play in their own language; both Chinese formats fall back as above. A Korean
  format on a Windows without Korean fonts (Windows installs Dotum with the Korean language, not with the region's
  format) started a Korean game whose every text, the server's English lines too, was an empty box. A language whose
  font (the table's) isn't installed now answers English as well: `language: Dotum, the font of language 6 (K), is not
  installed; it plays in English`, and the same Windows reached the map, the Lobby and the chat in English. The font is
  looked up as the diagnostics do (`EnumFontFamiliesExW`); a lookup that can't run leaves the game's choice.
- **A game folder Windows' code page can't spell** (Windows 11 VM, 2026-12-04, the game copied to `C:\游戏\游戏王 ONLINE
  3` on an English Windows, code page 1252): the game opens its files with ANSI paths, so `gfxfontlib.swf` failed to
  load and the game crashed (`0xC0000005`); the original `yo3.exe` started alone did the same. Started through the
  folder's short name (`C:\DD68~1\ONLINE~1`, ASCII), the original game reached its online check. The injector
  (`tools/mod/launch.c`, `game_path`) now starts the game through its short name when `WideCharToMultiByte(CP_ACP)`
  loses a character of the path and the short name is spelled, and logs `game folder: …` either way; with no short
  name (8.3 names turned off for the drive) the log says to move the game. Live: the same folder reached the map, the
  Lobby and the chat. A game opened from its own shortcut (direct start) is restarted the same way by the loader
  (`loader-start.h`, `short_restart`; the check in `path-spell.h`): its hook is the game's first call after every DLL
  is loaded. The entry point (`0x6D6C87`) runs `__security_init_cookie` (`0x6D7638`), which calls nothing when the
  loader has set the cookie (Windows and Wine do), then `__tmainCRTStartup` (`0x6D69C7`), whose first call (`0x6D69DF`)
  is the only one of `GetStartupInfoA`. There the loader starts the game again through its short name with the game's
  own `/waitterminate PID` (`0x404990`: the new game waits up to 10 s for this one, the restart the game does itself)
  and exits; `YO3_SHORT_START` stops a second restart, and a drive without short names gets a message to move the game.
  Live under Wine (code page 1252, `C:\游戏\游戏王 ONLINE 3`): the original game crashed (page fault); with the
  loader it restarted as `C:\__~~~4ZK\____~PBN\yo3.exe /waitterminate 296` and reached the title.
- **Windows' UTF-8 option** ("Beta: Use Unicode UTF-8 for worldwide language support": ANSI and OEM code page 65001,
  same VM after a restart): v0.1.39 and the fixed build both play from Program Files; a Chinese format falls back to
  English as above; the Chinese-named folder plays without the short name, as UTF-8 spells it.
- **A Documents folder outside the code page** (same VM, English Windows, Documents moved with `SHSetKnownFolderPath` to
  `C:\用户\文档`, as a Chinese user name puts it): v0.1.39 signed in and reached the Lobby and the chat; the game wrote
  its settings, the player, its starter deck and the user file there. It reads Documents with `SHGetFolderPathW`
  (`0x52B8E0`), so nothing needs a short name.
- **The game's error boxes**: `MessageBoxW` (IAT `0x75873C`; the Direct3D failure at `0x40A93B`) logged with its title and
  text, and the answer.
- **Not captured: Scaleform's own log.** The font search texts (`0x67B410`, `0x67B310`, "Searching GFxFontLib") are
  appended to a string builder only when a log object is present; `0x4068D0` sets loader states 1, 0x0A, 5, 3, 0x15,
  0x13, 0x14, 0x0C, 0x21 and 0x1B, none a log (likely). ActionScript's `trace` has no route found.

In a filtered report (`crates/yo3-desktop/src/reports.rs`) the game's lines and the DLL's are all kept: a personal
packet field's value (names, players' ids, chat, mail, comments, profile texts, country) becomes `<omitted>` in the
three shapes the trace prints (`  key = value`, `key : [value]`, `key=value` words), names learned from those fields are
`<name>` wherever else they appear, a binary field's hex rows are left out, and free text that is neither a field nor a
`File.cpp Lnnn :` step gets the general word check.

### How the client receives a frame (#65)

The front and duel connections are non-blocking sockets read by EasyMultiPlayPacketBase::recv_nonblock (`0x535190`,
called from Yo3Client's slot 21, `0x51FD70`) into a 1 MiB packet buffer (`0x100000`, set up at `0x51FBD0` and
`0x535900`; free room is EasyMultiPlayPacketBuffer `0x533F00`). Each call: `select` (ordinal 18), peek 1 byte (EOF or
error there: log `0x813`, print `disconnect`, return -1); while the buffer holds under 4 bytes, peek 4 and read them
(a short peek: log `0x84C`, return 0 and try later; a short read: log, return -1); the body's length (`^ 0x77777777`)
must fit the room left, else `recv_nonblock length error` on stdout and -1; then **peek the whole body**, and only when
the peek returns all of it read it (a short peek: log `0x83A`, return 0; a short read: -1). -1 closes the connection.

- **It waits for a whole frame visible to a peek.** Microsoft's KB 192599 warns that peeking for a complete message on
  Winsock "might never succeed". The helper therefore writes each server frame to the game in one write
  (`yo3-launcher` `relay`), with a 2 MiB send buffer on its side, and the connection DLL gives the game's front and duel
  sockets a 2 MiB receive buffer before they connect, room for the largest frame the game takes.
- **Its socket reads check the CRT's `errno`, not Winsock's error** (`0x534C10` read, `0x534CE0` peek): `errno` 4 retries
  and drops what that `recv` returned, 11 returns early. Winsock never sets `errno`, so only a stale value from another
  CRT call could trigger either. Neither has been seen; the logs below would show it (`recv errno=%d`, `recv EINTR`).
- **Every failure logs through EasyMultiPlayWriteLog** (global `0x82D214`), which this build never creates, so the DLL
  supplies one (`netlog.h`). It writes the game's own message to the session log: `[YO3 MOD] Game network:
  EasyMultiPlay PacketBase::recv_nonblock 2067 (at 0x535227)` (2067 = `0x813`; the space keeps the log's credential
  filter, which hides 20 letters in a row, off the name); the waiting ones (`0x83A`, `0x84C`) five
  times at most, the rest forty. The DLL also logs each time the game closes its front or duel connection, with the bytes
  it left unread, the last socket error and the game code that called `closesocket`, found by scanning the stack for return
  addresses (the game has no frame pointers). Live, 2026-11-21, the server stopped under a game in the shop: `recv_nonblock
  2067`, then `The game closed its front connection: 0 bytes unread, last socket error 0; called from 0x534dc5 0x4f78c6
  0x401e95`.
- The server never sends a frame the buffer can't take: a body past `0x100000 - 4` is logged as an error and left out
  (`net.rs`, `CLIENT_FRAME_MAX`). The largest in a session is the shop's avatar items, about 60 KB.

### Native duel observer

`tools/mod/duel-observer.h` installs two byte-guarded hooks for ver.1.153: the CALL at `0x514212`
(`E8 79 00 00 00` → fastcall dispatcher `0x514290`, ECX=id, EDX=params, scene on stack, `ret 4`) and the callback
assignment at `0x5159EA` (`B8 30 5A 51 00` → thiscall update `0x515A30`). Ordinary dispatch and updates call the
original functions. A mismatched site rejects DLL readiness before login. Our checkpoint `0x5F0` only records
expectations; the update wrapper reads state after the original callback. No game state is written by the observer.

The independently compiled reader in `duel-snapshot.h` accepts a checked read callback (`ReadProcessMemory` of this
process in the DLL). DuelScene has card manager `+0xBC`, cockpit `+0x8C`, battle `+0xA8` and chain `+0xC0`.
Battle `+0x74`, chain `+0x58` and every card's `+0x114` gate settlement, including cards travelling to piles.
The card-manager map has sentinel `+0x44`, root sentinel `+4`, nodes left `+0`, right `+8`, card object `+0x10`.
Traversal is bounded (512 cards, stack 64); unreadable or oversized structures refuse a snapshot. It never calls
`0x515300`, whose busy check also clears effects and can hide cards.

Card-manager slots start at `+0x4C`, 17 pointers per physical player. Hand vectors are begin/end `+0xE0/+0xE4`,
24 bytes per player. Card UID is `+0x30`, place u16 `+0x82`, visible mode `+0x44`, displayed monster stats
`+0xB8..+0xC8`. The per-card counter tree is `+0x130` (node kind `+0xC`, amount `+0x10`; getter `0x4FB6C0`).
Pile counts are `+0x14` for zones 12–14 (`0x4FE4D0`); banished zone 15 is a different class, count `+0xC`
(`0x4FE8A0`). Cockpit LP is `+0x50/+0x54`. Logical/physical player numbering XORs the local player at
`*(0x82D2C0)+0x1B0`. Every offset is from the local binary and is covered by synthetic-memory tests; live checks
remain necessary to establish that the selected fields match the running game's behavior.

The DLL writes `[YO3 CHECK]` records to stderr, already captured by the launcher's normal session logger and both
diagnostic ZIP scopes. Busy state waits at most 15 seconds; failures and superseded checkpoints are explicit.
The schema and comparison limits are in [the protocol](protocol.md#duel-connection). The reader fixture mutates
visibility, LP, stats, counters, busy flags and invalid pointers, and asserts that its reads never change memory.

### A side's hand, open or closed

MainGamen (`*0x82D2BC`) `+0x830 + side * 0x2C` says whether the player sees that side's cards. The duel's setup sets it
once (`0x515790`): 1 for the player's own side, 0 for the opponent's (both 0 when `+0x8B8` is 5, both 1 when it is 6). A hand card is textured by it
(`0x4FB220`, mode 2: the back when the flag is 0 and the card isn't face up, bit `0x4000` of `+0x82`; else its face, white
without a row), and `0x4FB7B0` (is this card seen), the moves (`0x4FF000`, `0x5000E0`) and the hover panel (`0x50B9C0`) read
it too. The connection DLL changes side 0's in a tag duel among people, closed while the partner's cards are in play
(`tag_hand_open`). The team's Set cards still read in the panel then: `seen-cards.h` shows any face-down card that has a row.
Live 2026-12-24.

### Tag duels: the Hall and Kaiba Corporation

What the Tag Duel Hall (#97) uses of the client, found 2026-11-30 to 2026-12-01; the requests and the server's side are in
[protocol](protocol.md#tag-duels-97-tagrs-toolsmodtag-duelh-toolsmodtag-hallh). Every item was checked live unless it
says otherwise.

**Our Flash screens are made on the player's machine.** The hall tile (`tools/mod/flash/tag-hall`) is our own movie,
compiled by `tools/mod/make-flash.py` into the DLL (`flash-movies.h`) and loaded into the map's `_root.yo3Hall` on the
map's `sisetuStart` invoke. The tile is drawn under `bg_menu` (`_root` depths below it), so that the game's hover,
`bg_menu.sw` (sprite 98: per tile a frame with the tile's shape at 1.5 times and its name balloon, sprites 69-97 with a
`comment` field), covers it as it covers the other tiles; `bg_menu.gray` (sprite 58) greys only the eight tiles, so the
hall greys its own. The hall's hover is a copy of `sw` inside `bg_menu` at frame `btn4` (Kaiba Corporation's), moved
one column right and one row up, with our picture and the balloon's text over it. The team screen and Kaiba Corporation's tag start are the game's own movies with our script:
`yo3_data::swf::with_timeline` keeps `kaiba_main.swf`'s definitions, exports and classes and makes our script its whole
timeline (`data/gfx/yo3_tag_team.swf`), `with_script` appends ours to its first frame (`yo3_kaiba_main.swf`). The
launcher writes both among its added files (`added::screen_files`); the DLL's file redirect (`yo3_added_screen_path`)
serves `data/gfx/yo3_*.swf` and, for `data/gfx/kaiba_main.swf`, our copy. A movie loads others relative to `data/gfx`
(`loadMovie("duel_janken.swf")`; `data/gfx/...` fails). Our clips get no mouse events on the map (inside `bg_menu` or
over it): the hall polls `hitTest` with a Mouse listener. The map tells its movie the 1024×600 frame with `setH600(true)`,
which moves `bg_menu` to y 38; the team screen reads that for its 600-pixel layout.

**Edit Deck's Save dialog** (`deck_edit_regist.swf`, New and Save's name and comment) defines the deck name as a
DefineEditText (character 178, variable `_root.deck_name_s`, placed unnamed in sprite 181) with MaxLength 15, so the
dialog cut names such as "Blue-Eyes Chaos MAX Dragon Deck"; the comment takes 240. The field has no instance name, so the
DLL can't reach it as a path: since v0.1.61 the launcher writes the game's movie with that MaxLength at 32
(`yo3_data::swf::with_text_limit`, `added::DECK_NAME_MAX`, among `screen_files`) and the DLL's file redirect serves it for
`data/gfx/deck_edit_regist.swf`. Live (2026-12-13, a scratch server): New took the 31-character name, the game wrote
`Blue-Eyes Chaos MAX Dragon Deck.y3d`, and its upload reached the server whole (the wire reads 64 bytes, `MAX_DECK_NAME`).
The game's own code takes the longer name; the Save and Load Deck lists draw it cut at their column ("Blue-Eyes Chaos MAX
Dragon D"), as text only. A name of wide characters can pass the server's 64 bytes, which then cuts it.

**The two tiles the game never finished**, `btn5` (the Arcade: text 11004, help 11024 "Play a minigame.") and `btn6`
(the Team Meeting Place: 11007, help 11027 "Exchange information with a team member."): `sisetuStart` wires only
`btn0`-`btn4` and `btn7`, their `sw` frames `btn5`/`btn6` have the larger tile and an empty balloon, and the game
ships no screen for either. The hall's movie gives these game buttons the handlers `sisetuStart` would (they are the
game's clips, so they get mouse events, unlike ours inside `bg_menu`): `gray` frame 2, `sw` at `btnN` with the balloon's
`comment` named each frame, the sounds and a help line; a click opens our "Coming Soon (ish)" note, `_root.yo3Soon` at
depth 9050: the owner's "ARTWORK NOT FOUND" card (`yo3_budget-went-to-blue-eyes.png`, written by the launcher among the
screen files, `added::MAP_PICTURES`, 300×435 shown at half), a joke, Donate and Maybe later, drawn as Desktop's dialogs
are (`docs/launcher-style.md`: the chrome frame with bolts, the navy title strip with its close control, the light body,
the kit's chamfered navy and silver buttons, the web mark on Donate) with the game's `$DefaultFont`, Barlow not being
in the game. A clip that high on `_root`
gets mouse events (live: its buttons' `onRelease`, a dimming clip whose empty `onRelease` takes the clicks around the
panel). Donate calls the FxDelegate callback `YO3Donate` (`tag-hall.h`), which opens the fixed donation page with
`ShellExecuteA` (never an address from the movie). While the note shows, the other tiles' handlers are set aside (as
the game blanks a tile's while its screen opens) and put back when it closes (its buttons, the close control, Escape, or
`bg_menu.enabled` going false when the menu bar opens a screen). To try Donate on a private client without a browser
reaching the desktop, point that prefix's `HKCU\Software\Wine\WineBrowser` `Browsers` value at a script that logs its
argument.

**The team screen's pictures** (the owner's design, 2026-12-04: `tools/mod/art/tag-duel/`) are PNGs a movie loads by a
relative name, as it loads faces (`../face/...`): the launcher writes them as `data/gfx/yo3_NAME.png` among the screen
files, and the DLL's screen redirect serves `data/gfx/yo3_*.png` as it serves our `.swf`. Scaleform's `loadMovie` of a PNG
keeps its alpha, and AS2's `Color.setTransform` multiplies its colours (the order badges are tinted to the team that way).
The alternatives were heavier: bitmaps embedded in our SWF would need `with_timeline` to carry their definitions and
exports, and `img://` needs a texture the game has loaded. `$DefaultFont` has the middle dot (U+00B7) for the rules line.
Layout at 1024×768: the title (420×70) at y 64, the two-line rules under it, the teams' headers at y 96 (the right one
just under the timer disc), the seats' frames at y 136 and 382 with the plates under them, the hint at y 544 and the
button (112%) at y 598, above the bottom bar (y 668). At 1024×600 the title shows at 70%, the portraits and badges at
80%, the button at 90% (y 492, above the folded chat's tabs at y 545); the name and deck plates keep their size, as a
scaled `gfx.controls.Label` cuts its text off at the bottom. The picker (Kaiba Corporation's list, y 60 to 560 or 550)
covers the middle, so the title, rules, VS, hint and button hide while it is open. A 1024×600 check on a private display
needs the game's Options → Screen on the usual 1280×960 Xvfb: on a display of 1024×600 or 1024×640 Wine fits the window
to the screen (1018×580, 1018×620) and stretches the frame, which moves every click.

**Select Deck's protocol** (`deck_holder_d.swf`, frames 1 and 4), as the team screen answers it for a computer's decks:
it calls `GameDelegate.call` with `HolderCount` → `(cnt)`, `HolderList(i, pos)` → `(num, pos, name)`, `HolderIdSet(id)` →
`PreviweDeck(fname)`, `PrevMainDeckGet(i, 0, 0)` for i < 60, `PrevExtrDeckGet(i)` and `PrevSideDeckGet(i)` for i < 15 →
`(id, num, fname, kin, use)` (num 0: no card; `kin` 3 unlimited, 0-2 the banlist's limits; a card with `use > kin` is
shaded; its picture `../mini/<fname>.png`), `PrevMainCountGet` → `(total, normal, effect, ritual, spell, trap)`,
`PrevExtrCountGet` → `(total, fusion, synchro)`, `PrevSideCountGet` → `(total)`, `HolderOk(sel)` (-1: none) and
`CardSelect(num, 1)` for the card under the pointer. GameDelegate is one class for every movie (`_global`) and its call
answers synchronously, so a movie can wrap it while Select Deck is open; Select Deck brings its own copy of the class,
defined only where missing. The game starts it with its `HolderUpDate(deck)` callback; its `lastTime` counts down from
30 and calls `outproc` (OK) at 0. It uses `_root` throughout (`_lockroot` when loaded into a clip).

**The card window (InfoWindow).** The game's registry (`FUN_0040A500()+0x60`, vtable `+0x30` lookup) has it under key
`0xFFFFD8FB` (-9989), class InfoWindow (vtable `0x7A5B98`; the lookup returns it uncast). `+0x44` is the CARD_Prop row to
show: its update (`0x4573B0`, vtable entry 6) redraws through `0x455E00` when `+0x44` differs from `+0x48`; screens write
`+0x44` (`0x4FD270`). Its layout is `0x452610` (stdcall, one argument, the window in EBX): the game's Select Deck sets 2
when it opens (`0x448EA0`, with `+0x5C` 0 and `+0x88` -1) and 1 when it closes (`0x4496C0`); the map's is 5. `+0x38` holds
the mode. The movie's `mode_set` (`infowin.swf`, frame 1) sets the layout numbers (`open_ypos`, `close_ypos`,
`card_text_height`, the card's place) only for modes 0-4, so mode 5 keeps the previous mode's: going back from 2 to 5
leaves the card showing unless they are put back. `0x452140` is the sleeve (setProtector), not the card. Edit Deck and the other card screens set 2 or 3 as they
open; from the tag lobby, which folds this window, that is where the DLL opens it again (`tag-hall.h`).

**The Premium Duelist emblem** at the map's top left is `info_icon.swf` (its `mcdp` icon; a click calls `premHelp`),
with the mail and trade notices. The game invokes `enableIcon(0, …)` on it at sign-in, which is how the DLL finds its
movie. Each frame it places its icons by `posx`/`posy`: the emblem's slot 0 at (16, 20), the waiting notices from (65, 20)
on, 49 px apart, five to a row (the second row at y 67). The tag duel lobby's title plate starts there, so the DLL writes
slots 1-10 to one row from x 380 while the lobby is up (`tag_notices_place`).
Each map loads its own `info_icon.swf`, and after a duel the lobby opens before the game hands the new one an icon: the DLL
forgets the old movie as the new file loads (2026-12-24: a crash writing to the freed one).

**Kaiba Corporation's 3D model.** SelectNpcScene is registry key `0xFFFFD902` (-9982). Its constructor makes the model
at `0x4BD22F`: `new effect::CutinForNPC` (0xF4 bytes, `0x6D67C4`), constructor `0x4E3B90` (stdcall
`(this, app+0xC8 the device, 1)`, EDI 0, `ret 0xC`; vtable `0x7AF694`), kept at the scene's `+0x6C`; `0x4BD4DF` attaches
it as the scene's child (scene vtable `+0x38`, key 0) and the loading step readies it with `+0x58(0x12, 0, 0, 0)`
(`0x4BD830`; `+0x6C` says when it is ready). `showNpcModel(true, id)` (handler `0x4C0DF0`) calls `+0x90(character)` with
`(id - 120) / 3`, `+0x88(2)`, `+0x64(0)` and `+0x5C(1)` (show); `showNpcModel(false)` calls `+0x60` (hide). `+0x88` is
the view (`0x4E4730`): 0 the whole frame, 1 (448, 0)-(1024, 593), 2 (649, 66)-(1024, 591). The model updates through
its member pointer `+0xD0` (`0x4E4180`), called each frame by `+0x48` (`0x4E3CD0`); its Irrlicht scene node is `+0x90`
(node vtable `+0x6C` getPosition, `+0x70` setPosition, as `0x4E78C0` uses them). The DLL makes a second CutinForNPC the
same way (child key 1), shows the opposing partner in view 1 (view 2 would cut them off at x 649) while the leader's
model shows (`+0x74` showing), and, from a wrapped `+0xD0`, places both nodes each frame: the leader at (-14, 0, 0), the
partner a step behind on the right at (16, 0, 35) (the leader's model stands at the origin). The scene is gone by the
janken but our model isn't: its node would stay in the 3D scene every duel cut-in draws. At the janken
(`call("Janken.beginScene")`) the DLL takes it out as the game takes a model's node out when it changes character
(`0x4E4640`: node `+0x40`, `+0x44`, then the model forgets it) and puts the leader's back at the origin.

### The tag duel lobby

What the lobby (`tools/mod/tag-lobby.h`, `tag-hall.h`, #97) uses of the client; read and checked live 2026-12-24.

- **Taking a match without the Auto Duel window.** DuelMatchingAgent (registry key `0xFFFFD8F7`; `+0x2C` its step, `+0x60` the match
  type, `+0x64` its result) is begun by `0x4A0B50` (ESI the agent, EBX the mode 2, one argument) as `decideAuto` (`0x49DF50`) does,
  and put at once on its last wait, `0x4A2D30`, which takes the push `0x1978` whenever it comes. Its steps before that (deck check,
  `0x1784`, `0x1798`) are the server's in the lobby. A start that is off ends it as its own failures do (`0x4A35F0`) without their
  message; `0x4A0DB0` (EAX the agent) lights or greys the menu bar's Duel button.
- **The match's box.** The agent's last step, `0x4A2FB0` (`+0x3C` its state), puts up dialog `0xFFFFD912` with the opponent's name
  and "Single Mode" (`0x4A0C80`; `dlg_message.swf`, its text `dialog.message` set by `0x4C32B0`): the DLL writes both teams there.
- **Names on the janken, intro and result.** `_root.playerName0`/`1` (a field's `.text` in `duel_janken.swf`, placeholders until a
  moment after `Janken.beginScene`; a variable in `duel_versus.swf`) and `_root.mcResult0`/`1.mcBody.tfName` (`duel_result.swf`,
  after its `respond`).
- **The Duel Menu's button.** DuelMenu's FxDelegateHandler is vtable `0x7A88CC`, slot 1 (`0x49D8F0`) its Accept, wrapped for
  `YO3TagOpen` and `YO3TagMenu`; the button is a script the launcher adds to a copy of `duel_kind_menu.swf`.
- **Folding the native windows.** The info window's movie folds with `_root.infwin.oc_btn.WinClose2()` and opens with `WinOpen2()`
  (`_root.winopen` says which, `_root.infwin._y` its top). The chat's is `_root.ChatWindowMove(n)`, `_root.win_mode` 0 folded, 1 open, 2
  tall. The map's own start after a duel opens the info window, before or after the lobby is up. A duel's start takes the map
  away without the lobby closing, so the DLL opens both again at the cockpit's first `setActivePlayer`.
- **A person's face.** `AvatarViewer` (0x6F8 bytes, constructor `0x4DC320(this, mode)`, vtable `0x7AF0AC`, state at `+0x130`: 2 done,
  -1 failed; `+0x28` = 1 has the scene remove it) in mode 3 draws five 128x128 faces for each of two looks (vtable `+0x64`, two avatar
  objects) into textures `game/face<side><n>`, side 1's first, then side 0's. `0x4DE86D` pushes that name: the DLL
  (`tools/mod/tag-faces.h`) gives another person's faces names of their own, `game/tag<look>f<side><n>`. A movie that names a
  texture not there yet crashes the game at `0x4EFB56`, so a face is used only once all ten are. It works on the map and in a duel's
  scene alike (0.4 to 1.9 s, live 2026-12-26): a duel tells its partners' avatars by `0x5FA`, and each duel scene update looks whether
  one is there and then shows the side's last `0x5F2` again.
- **The janken's countdown.** `Janken.selectJanken` and `selectFirst` are called in a replay of the janken too, at 0 seconds, with the
  result right after; with a server before the live janken the DLL shows a waiting partner's countdown only for a choice still open after 1.2 s.
- **A partner's janken, live.** JankenScene pops its commands at `0x518517` (`0x522A50`, thiscall: the command's place, the engine), and the DLL
  reads 1500's param1 there: 1 is a screen that only watches. `duel_janken.swf`'s frames: 27–29 the hands to choose (`selectJanken`),
  30 a hand thrown, 40 `resolveJanken`, 95–102 `beginFirst`, whose bubble at depth 29 (frame 102, no name) is the opponent thinking. Our movie
  `flash/janken-watch` shadows the cards' mouse handlers (`CardEffect`, `myHand.card0`–`2`) and dims `myHand` as a whole: a property set on one
  card stops its timeline animation, and the cards never came in (live 2027-01-01).
- **The chat's tabs by name.** `_root.tabParamArray[i]` is tab `i`'s bit in ChatWindow's mask (2 the Opponent tab), its label
  `_root.win.tab.tab_0<i>.tabName`: "Opponents" in a duel against two.
- **Hover under another movie.** A movie gets no mouse moves while the pointer is on one above it, so a hover would stay lit: the DLL
  hands the lobby the pointer's place in the game's frame.
- **Player Information's window** names its player in `strPlayerName`; Invite to Tag Duel takes the first of its buttons (`btn0` to
  `btn7`) the game leaves hidden, before Send a Present (`flash/present-send`).

- **Drawn with the game's own parts.** The kit (`tools/mod/flash_kit.py`, `flash/kit.swf`) holds no picture: `ImportAssets2` tags name
  the bitmaps of the game's libraries (`dlg_lib.swf`, `lang_lib.swf`, `scroll_bar.swf`, `main_menubar.swf`) and shapes cut them into the
  metal window, title bars, buttons and icon buttons. The launcher merges it into the lobby's movie (`swf::with_library`; an attached
  symbol must be in the movie that attaches it) and serves it as `yo3_kit.swf`, in which the map's dialogs are made. `shared/dialog.as` and
  `shared/icons.as` put the pieces together.
- **The deck and banlist windows are the game's movies**, loaded into the lobby with `_lockroot` and answered by it: `GameDelegate.call` is
  replaced while one is open. Change Regulations (`deck_edit_reg.swf`) asks `OfsRegCount`, `OfsRegFile(i, index)` → `(i, id, name,
  selected)`, `OfsRegRead(id)` (a row pressed), `RegModeSet(0..3)` (a tab, by copies allowed), `CardScroll(top)`, `CardSelect(row, over)` and
  `ExitRegDisp(confirmed)`; it is told `RegTypeSet(0 or 1)` (1 names what is allowed), `ScrollSet(max, min, pos)`, `CardDisp(pos, row, thumbnail,
  count)` (15 a line, 6 lines on screen) and `CardHide(pos)`. Its own handlers: `0x480D10`, `0x481190`, `0x480050`, `0x4819F0`.
- **A map tile pointed at when a dialog opens** never gets its roll-out, as the dialog sets the tiles' handlers aside: the dialog clears
  the highlight (`map.gray`, `map.sw` back to frame 1).
- **The side window and the chat lie over the map and all on it**: a map dialog stays right of x 248, and in the 1024×600 frame above y 432.

### The tag swap's slide (#97, phase 2)

What the slide around a partner swap uses of the client, read 2026-12-11 and checked live (`tools/mod/tag-slide.h`,
`tag-slide-logic.h`).

- **The hand and the piles are 3D scene nodes, placed only when a command moves them.** A card is a DuelCard (0x138
  bytes, `0x5003A0`): its scene node `+0x20`, its place `+0x82` (bit 0 the side, bits 1-5 the zone: 11 the hand, 12 the
  Extra Deck, 13 the Deck; bits 6-13 the index; `0x4000` face up), placed by `0x4FB3F0` (the position at `+0x48`, node
  vtable `+0x70` setPosition; `+0x6C` getPosition) and by a move's tween state `0x4FC1D0`. Every card is in the card
  manager's map (`scene+0xBC`, `+0x44`, an MSVC tree, the card at node `+0x10`); the hands are also lists at `+0xE0` /
  `+0xE4` + side × 24. A pile is a DuelDeckNew at the manager's slot `+0x4C + (side × 17 + zone) × 4`, its
  DuelDeckSceneNode `+0x20`, placed once at the duel's start (`0x4FE400`: `±table[zone]`, the table at `0x7888E8`, the
  sign by the side: the table is (x, z) pairs, side 0's half at negative z, the camera's side) and hidden at count 0
  (`0x4FE4D0`, node vtable `+0x2C`). No group node or base position exists, so the DLL moves each node, along z: towards
  side 0's edge of the screen is more negative z, side 1's more positive, as Tag Force moves a leaving duelist's cards.
- **The card manager animates its cards in its own frame**: its event handler (vtable `0x7B24E8`, slot 6 `0x4FEE70`)
  runs, for event 1, `0x4FEEB0`, which runs each card's state (`+0x110`), the moves' tweens among them. The scene's
  command step `0x515A30` is a task (registered by `0x5161E0`), and a tween run after it put a moving card back on
  the screen every frame; the DLL wraps slot 6 and applies the offset after the game's own frame. Each node takes the
  game's new place as its base whenever a command moved it, so an offset never adds up. The swap frees the leaving
  hand's cards (they go into the Deck), so the slide's end places the live nodes once more without the offset and
  touches nothing else.
- **The commands wait** while a slide plays: the DLL doesn't call `0x515A30` (which pops one command a frame once the
  last one's animation is over, `0x515300`), as it waits for an animation anyway.
- **The swap's own moves are fast-forwarded** while the cards are away. A move's tween advances by the frame's
  milliseconds each time its card's state runs (`0x4FD990`: progress `+0xF4`, the clock at card `+0x10`, its `+0x38`),
  not by the time since it began, so running the command step and the manager's frame (slot 6, event 1) many times in
  one frame plays the hand back onto the Deck and the partner's draws within a few frames. Tag Force 3 has no pause
  there either: measured frame by frame, about 0.1 s out, 0.13 s away and 0.1 s in.
- **The piles' counts are Flash**: text fields `tfDeck<side × 4 + pile>` (pile 0 the Extra Deck, 1 the Deck, 2 the
  Graveyard) of `duel_fieldinfo.swf`, set by its `setDeckCount(side, pile, count, x, y)` (FxDelegate `call`, from
  `0x50BED0` through `0x539760`), which sets their text and `_visible` but never `_alpha`: the DLL fades them with the
  slide.

**The duel's cut-ins.** DuelManager (component `0xFFFFD8FD`, vtable `0x7B317C`) makes them: its setup task `0x50F450`
(queued at `0x50FB9A`, state at `+0xBC`) builds in state 0 a model a side from the duel's player blocks (`+0x58`, 0x408
bytes a side: `+0x400` the NPC id, 0 for the player; `+0x3C4` the name; `+0x44` thirty speech strings 0x1C apart),
`effect::CutinForAvatar` for the player and `effect::CutinForNPC` (ctor `0x4E3B90`, EDI the slot) for an NPC, adds each
as its child (vtable `+0x38` = `0x403C00`, key = side: a component ticks only as a child, through its parent's forward
`0x403B40`) and keeps them at `+0x7C`/`+0x80`; DuelScene (key 200) copies the two pointers into its DuelCutin's
`+0x7C`/`+0x80` once (`0x51382B`). DuelCutin (vtable `0x7B29D8`) is no container: its `+0x38` is data, and adding a
child to it crashed the game. A cut-in is set up by `0x505EA0` (stdcall, DuelCutin; `+0x34` the side, `+0x38` the
situation), which reads the speaker's block then and there (the line `block+0x44+0x1C*situation`, `+0x44` = slot + 1 for
the background `cutin_bg_npc%02d`, the frequency counters) and hands `[+0x7C + 4*side]` to the queued task `0x5061C0`
(`+0x84`): its state 0 starts the model (`+0x58`), state 1 waits for it to be ready (`+0x6C`) and shows it, state 2 waits
for its animation to end (`+0x70`), so a model that doesn't tick hangs the duel. A model loads at its first `+0x58` or
`+0x90` (state `+0x74`: 4 loaded and hidden, 5 showing). In a tag duel the DLL makes each side's partner's
CutinForNPC in DuelManager's state 0, the same way, adds it under key `0x5F2 + side` and starts it once hidden
(`+0x58(0x12, 0, 0, 0)`) so its body is loaded by its first turn; then, during each `0x505EA0` on a side while its
partner plays, the partner is the speaker: their model at `+0x7C + 4*side`, their NPC id, line (text `(id + 500) * 100
+ situation`) and name (text `21000 + 2 * slot`), all put back after the call (the queued task keeps what it took). On
the player's side that is also what keeps it safe: other code reads the player block's `+0x400` (`0x501F63`,
`0x4F818D`) and the opponent's lines name it ("@@s"), and none of that sees the partner. The player's partner gets
the NPC cut-in background (`cutin_bg_npc%02d`) and the frequency option stays `my_effect`. Any NPC id works, custom
ones too. Checked live (2026-12-01): Joey's turns play his model, motions and lines, Mai's on the player's side hers.
A partner without a model (a person) has no cut-in: the hook returns 0, `0x505EA0`'s own answer for one the frequency
option skips (`0x50612D`).
**An idle partner is put away.** The duel's cut-ins draw every model of DuelManager's scene whatever its state (the stock
models hide themselves between cut-ins), so a partner made in the setup stood in its first posture (`+0x58(0x12)`) in
every cut-in, stiff beside the performing model: Joey behind each of Kaiba's cut-ins and, in his own, a second Joey
behind the one performing (live, 2026-12-18, `tag-duel.h`). The partner's update (`+0xD0`, the game's `0x4E4180` first)
now puts its scene node (`+0x90`, node vtable `+0x70` setPosition) far away (100000, 0, 0) unless it is the model whose
cut-in started last (the models' `+0x58`, which the DLL already hooks: `tag_performing`), and brings it back to the
origin when its own cut-in starts. After the duel the partner's Kaiba Corporation model is shown only with the leader's
(its update, `tag-hall.h`): it was shown at the leader's first line, before the leader's model and the scene's picture
came up, and stood alone on black for about two seconds, then alone on the screen.
The game's own 2D figure mode (`showCharacter`, `npcFigure`) is code without a clip: the movie no longer has it.

**Your decks.** The game keeps the player's decks in FileManager (`*0x82D2C8`): a `std::map<std::string, YO3Deck *>`
at `+0x1000d4` (head `+0x1000f0`, size `+0x1000f4`; nodes: left `+0`, parent `+4`, right `+8`, value `+0x28`, isnil
`+0x2D`; the game's own walk is `0x533730`), filled at player selection by `0x52F240` from the server folder's
`players/<pname>/decks/*.y3d` (one entry per deck id). A deck (`0xC0` bytes, vtable `0x794BEC`) has its `deck_name` in
its map (`+0x68`) and its rows in three `std::vector<ushort>` (begin `+0xC`, end `+0x10` of the parts at `+0x6c` main,
`+0x84` side, `+0x9c` extra). `YO3TagMyDecks` reads it on the game thread when the team screen asks, never keeping the
pointers (the store is rebuilt when decks change), and lists every deck, one whose sizes no duel takes (the game's check, `0x51AC50`) with a
`bad|WHY` line: the team screen shows it in red, says why in the help bar and doesn't take it. Select Deck (`0x44B540`, its list built by `0x44CCD0` in the map's order, without the decks the game can't duel
with) starts on `deckInfo`'s `cursor_deck_name`, row 0 if no deck has that name; it calls the movie's `HolderUpDate`,
and its OK is the movie's `outproc(false)`, which calls `HolderOk` (that writes `cursor_deck_name` itself).

#### Hiding Select Deck in a tag duel

HolderSelect (`0xD0` bytes, constructor `0x44ABC0`, vtable `0x7A50BC`, made only by DuelManager's `0x50ECF0`) sends the deck,
so it can't be left out where the deck was chosen in the lobby. Its update (slot 14, `0x44B540`, one stack argument) counts `+0x34`
down from 7: at 3 the movie loads, at 0 it asks for the list and starts its ScreenEffect (`+0x44`; drawn over everything,
the chat too, by `0x4F0B80`). That effect's `+0x40` is `{+0 mode, +4 colour, +8 frames, +0xC frames left}`: mode 0 all
black, 1 fading in, 2 fading out, 3 nothing. `HolderOk` (`0x44BDE0`) sets `+0x68` and mode 2, and the update sets `+0x69`,
which DuelManager waits for, once `+0x68` is set and the mode is 0. `tag-hall.h` wraps the update: it keeps the mode at 0
and calls the movie's `outproc(false)` once frame 4 has defined it. A deck the game doesn't take (`+0x68` still 0), or a
movie not there after 5 s, starts the fade in, and the player picks. A duel with no deck chosen before is untouched.

**The Select Deck's header** (`deck_holder_d.swf`'s background `mc_bg`, sprite 105 at 248,0) holds two boxes drawn as
shapes (its depths 3 and 18): the banlist's (holder x 530-777: a forbidden sign, then the text field bound to
`_root.regName` at 569,9) and the countdown's (778-1018: sprite 97, the counter `tcnt` and bar `tbar`, from
`_root.lastTime`, 30 s; at 0 it calls `outproc(true)`, picking the deck). The team screen keeps `lastTime` full and
replaces the sprite's `onEnterFrame` with one that shows 0 over a full bar: no time limit. `regName` names the lobby's banlist (the roster's
`mine` until its first `room`). Your seat's box opens a list of the roster's banlists drawn by the team screen (12
rows, the wheel scrolls): the game's own picker (Create Duel's `openRegSelect`, `0x49F770`) is an event on
duel_kind_menu's screen queue (`+0x84`) answered by `setRegulationName`, not something another movie can open. A
card's mark is the `kin` its `Prev*DeckGet` answer gives (sprite 22 plays `kinsi1`-`kinsi3` or `nasi`).

**Replays.** A replay (the duel engine `*0x82D2C0`'s `+0` is 1) runs DuelManager's setup (`0x50F450`) and the same
duel scene, so the DLL's `0x5F2` handler and cut-in hooks run in it. Its player blocks are the singleton `*0x82D2BC`
(`0x46D820`; side 0 at `+0`, side 1 at `+0x408`: `+0x3C4` the name, `+0x400` the NPC id), not inside DuelManager. The
replay builder `0x524330` never sets `npc_id` (protocol, "Duel log files"), and in a replay side 0 is whoever went
first, the NPC as often as the player: the strips' pictures follow the side's NPC id, not its index. A partner's cut-in
model added to DuelManager during the replay (at a `0x5F2`) loaded (state 4) and started its first motion but never
finished it, holding the replay on the cut-in's background; the models are made in the setup instead, from the ids the
NPC block carries. The setup no longer makes the Hall's team's models in a replay (they were the last live duel's).

**Portraits.** A duel loads the player's faces from the textures `game/face<side><n>` (the avatar rendered at the duel's
start), else `data/face/av%03d%1d.png` (`0x4F7FC0`), an NPC's from `data/face/np%03df%d.png`,
which it then renames `data/game/face1<n>` (`0x4F8080`). The rename (Irrlicht's `renameTexture`, `0x53DC10`) lets an earlier duel's
NPC keep that name too, and a lookup by it finds either (names are looked up in a sorted list, which a rename sorts only while
the manager's `+0x19` is 0, and nothing clears that after one: until something else does, a renamed texture is found by neither name). The DLL gives the last NPC's their
files' names back before the next's take it, and sorts (`npc_faces_hook`). Before that the strip under a portrait showed Dartz for Yami Yugi (a player's
report, 2026-12-28), so the DLL asks for the character's own file, from the side's NPC id. The map has no
`game/face00`, and `img://` of it in a movie of ours broke the movie; the team screen shows the generic `av0000.png` for
the player. The janken (`duel_janken.swf`) has no partners: once its names are up the DLL copies each leader's frame
(`playerFlame0/1`, 126 px, the face inset 8 px) and name plate (`playerName0/1`, a `gfx.controls.Label` 250×34) beside
the leader's, both at 60% and laid out as the leader's (`tag_janken_partner`: yours above, where a 1024×600 frame has room, theirs under),
the partner's face in the frame, when both names are of the lobby's teams (`tag-names-logic.h`). The copied Label draws no text it is given
(neither `text` set nor its `__set__text` called), so its `textField` is hidden and the name is a text field of ours
where the Label's sits (30,7, `$DefaultFont`). In the duel the cockpit's strips show the partners' faces only, each in a
copy of its side's portrait box (`avater0/1`, sprite 118: a 128 px frame bitmap with the face 110 px inside, and the
glow sprite 117 on its `active` frames), scaled to the 32 px face (`tag_box`); `setActivePlayer` plays each copy as its
side's own box (`tag_box_active`, from the DLL's invoke hook). The strip is where `thinking0/1` ("Now Thinking", y 208 to 237) fades in,
so `flash/tag-think`, a movie of ours in the cockpit, hides those clips and shows a three-dot bubble at their `_alpha`. The top name plate names whoever plays the turn. `game/face00` is made by a renderer object's state machine during the duel's setup (`0x4DD640`, mode 3
`game/face`, mode 4 `game/facel`); the map has no such object, which is why the team screen can't show your face yet. After the duel the game reopens Kaiba Corporation with `showAfterDuel`, the
leader's lines (`setSpeech`) at once, then the character list for a rematch (`showNpcSelect`). After a hall's tag duel
the DLL makes the partner's model again at `showAfterDuel` and gives it its character once the model has loaded (one
set before that is lost: the default character stood there), and at that `showNpcSelect` leaves through the screen's
own `exit` (kaiba-tag's `yo3TagLeave`); the map's next `sisetuStart` sets `_root.yo3HallReopen`, and the hall's movie
opens its team screen once the map is usable. Fourteen of the game's 25 NPC portraits (`data/npc/npcsel%03d.png`, slots 3-6, 12-16, 20-24) are one shared
"coming soon" picture; the launcher writes the doll's portrait for them (`added::placeholder_portraits`), and the DLL's
NPC file rule serves a launcher-written `npcsel` for the game's slots too (its models stay the game's). The faces all look
left; a computer partner on the player's side looks right, at the opponents: the launcher writes every NPC's faces
mirrored as `data/face/np%03df%dr.png` (`added::mirrored_faces`), the DLL serves them for the game's slots too, and the
duel loads them for side 0's partner (portrait and strip); the team screen flips that box in Flash.

### The patcher

The stock client checks for updates at start (`PatchUpdateScene`, constructor `0x4B35E0`, `patch_main.swf`). It reads
`PatchUpdateUrl` and `PatchDataUrl` from `yo3.ini`, which the connection DLL answers with `…/session/<cookie>/yo3/`
and `…/ygoda/patch/` on the launch's local HTTP port (`tools/mod/auth.c`, `override`); every other WinINet URL is
rewritten under the same prefix, and any URL holding `/yo3.idx` becomes `…/yo3/yo3.idx`. It fetches `yo3.idx` first
(the first WinINet request), and the downloader `0x497090` writes whatever a URL answers to a stream. What the patch
component (`patch::PatchComponent`) then does with a patch archive in `temp\` (`????????.ypt`, ZIP local headers
`PK\3\4` or `0x4034F59`), from the code (security review, #39):

- `0x4EA470` creates each entry under **its own name**, relative to the game folder (`CreateFileW(name, GENERIC_WRITE,
  …, CREATE_ALWAYS)`), and writes its bytes. No check on the name was found: a name with `..\` or a DLL beside
  `yo3.exe` would be written as given.
- `0x4EAA50` takes the entry for `yo3.exe`, writes it to `yo3Temp.swap` and moves it over `yo3.exe` (`MoveFileW`, the
  old one kept as `yo3Temp.back`, or `MoveFileExW` with replace).
- `0x4EAE30` moves files under `package\` into place (`MoveFileW`) and writes `merge.log`.

So whoever answers the index and the patch files can write into the game folder, including the executable and DLLs it
loads: code execution on the player's PC. The launcher's proxy therefore answers `yo3/yo3.idx` from the game folder's
own `yo3.idx` on every Play (normal and direct start, `Proxy::local_index_from`), so the game has nothing to update,
and carries only `web/`, `duellogs/` and `app/` to the server; `ygoda/patch/…` and anything else get a local 404
(`yo3-launcher` `relayed`; test `proxy.rs`
`the_patch_check_gets_the_games_own_index_and_no_server_reaches_the_patcher`). Without the game's own index the check
gets a 404 and ONLINE says it needs an Internet connection, as with no helper. A patched index was not tried on the
private client: the code was enough to close the path. **Status: code (the write path), live (the local index reaching
the map).**

## The field tracer

`tools/tracer/` builds `yo3trace.dll` (32-bit, mingw-w64) and `yo3trace-launch.exe`. The launcher starts `yo3.exe`
suspended, loads the DLL with `CreateRemoteThread(LoadLibraryA)` and resumes it, so the game folder is untouched.
The DLL patches two entry points, and only if their original bytes match:

- **`0x41A980` (`find`):** the hook runs the real lookup through a trampoline to learn found/missing. It reads the
  key from the MSVC 2008 `std::string`: 28 bytes, the text inline at `+4` when the capacity at `+0x18` is under 16,
  otherwise a pointer at `+4`, with the size at `+0x14`. It names the value's class from the game's RTTI and reads
  the value itself when the key is `request`. For getter calls the key is the getter's by-value argument, so the
  asking code is the return address at `key − 8`.
- **`0x410D60` (`item[n]`):** logs the index, the list size and the caller.

Each line carries the dataset (tree) pointer. A lookup on the same dataset as the message's `request` field is a
top-level field (`top`); anything else is an item or local data (`sub`). Lookups that happen with no message being
parsed (local settings such as `bgm`, `se`, `lastLogin`, the saved login, `yo2Succession`) appear as
"outside any reply".

## The UI probe

`tools/mod/ui-probe.h` (in the connection DLL) answers `tools/client/vclient.sh ui`: what the client shows, as text,
so a check doesn't need a screenshot. It is off unless `YO3_UI_PROBE` names an existing folder; `vclient.sh` sets it to
`logs/<instance>/ui` for its private clients, and the launchers never set it. Its own thread checks that folder for a
`request` file every 200 ms, then writes `ui.json` (a temporary file renamed into place). `vclient.sh ui` prints it
readably, `vclient.sh ui --raw` as JSON. Its readers (`ui-state.h`) take a checked read callback and are tested on
synthetic memory (`ui-state-test.c`, run by `tools/mod/test-dll.sh`); it writes no game memory.

- **Components.** Every screen, window and dialog is a component made by the factory `0x4EEB90` and added to its
  parent with the parent's vtable slot 14 (`+0x38`). For a container (`BroadcastComponent`, add-child `0x403C00`,
  remove `0x403C50`) the child's parent goes to child `+4` and the child into the parent's `std::map`: head node
  pointer at `+0x44`; nodes left `+0`, parent `+4`, right `+8`, key `+0xC`, child `+0x10`, nil flag `+0x15`
  (iterator `0x404570`). The root is Yo3App's component part, `0x82F7C0` (Yo3App is the static `0x82F760`). The
  probe opens only components whose slot 14 is `0x403C00` (others, such as `TitleScene` and `InfoWindow`, keep other
  data at `+0x44`), names each one from its MSVC RTTI (vtable `-4` → locator, `+0xC` → type descriptor, `+8` →
  `.?AVName@@`), and leaves a subtree it can't read closed (`unreadable_children`) instead of failing the walk.
- **Texts.** The text lookup `0x51E6C0` (stdcall `(table, id)` → `wchar_t *`, `ret 8`) is detoured when its nine
  prologue bytes are `55 8B EC 83 E4 F8 83 EC 0C`; the last 40 lookups are kept with their id and age, newest last.
  They show the dialogs, labels and menus that just appeared ("#1109: Change card position", "#0: Attack"). A
  mismatch leaves the lookup alone and reports `text_hook: false`.
- **Flash calls.** The screens are Flash (GFx) movies, and the game's code talks to them through one invoke,
  `0x5CB1B0` (thiscall `(movie, name, args, count)`, `ret 0xC`), detoured when its first six bytes are
  `83 EC 38 56 8B F1`. Its name is `"call"` for an ActionScript method, which `0x539760` (234 callers) passes as the
  first argument (`setButtonLabel` from `0x4C35C0`), or `"respond"` for data the movie asked for. Each argument is a
  16-byte GFx value (copied by `0x40F0F0`): `+4` type, `+8` value; 2 bool, 3 number (double), 4 `char *`,
  5 `wchar_t *`, bit `0x40` managed (`0x44`: `char **`). The last 60 calls are kept as `method(arguments)`, a call
  repeated straight after itself counted instead of kept again; `MousePos`, sent every frame, is left out.
  `flash_hook: false` reports a mismatch, and `YO3_UI_PROBE_HOOKS=0` leaves both hooks out.
- **Duel.** When a `DuelScene` is in the tree, each side's 11 field slots from its card manager (`+0xBC`), as the
  [native duel observer](#native-duel-observer) reads them: uid `+0x30`, place `+0x82` (`0x4000` face up, `0x8000`
  defense). `you` is the local player (`*(0x82D2C0)+0x1B0`).

Live (2026-11-13, NPC duel): the map showed `MainGamen` with its menu labels, the NPC screen `SelectNpcScene` and
`CutinForNPC`, the duel `DuelScene` with `DuelFieldManager`, `DuelCockpit`, `DuelBattle` and the others; after
Goblin Attack Force attacked, the probe showed it `up ATK`, then `up DEF` once the Battle Phase ended, as drawn.
The Flash calls showed Zigzix's and Kaiba's talk (`respond(1, "Zigzix", …)`, `setSpeech("Seto Kaiba", …)`, every
line at once), the hovered opponent's record, the "Start Duel?" box opening (`showDialog()`), the chosen deck's
counts (`respond(93, 40, 0, 18, 0, 9, 13)`), the janken (`Janken.resolveJanken("guuuu", "choki", "win")`) and the
duel's opening draws (`setDeckCount`).

Limits: words written into a movie itself never pass through the probe: the "Start Duel?" box shows as
`showDialog()`, its wording only on screen or in the extracted movie (ffdec). A talk's lines come all at once, so
which one is showing still needs a click count or a screenshot; the card info panel's hover text uses neither path.
A text id or a call seen means it happened, not that it is still on screen (read `ago_ms`). The duel field is the
card manager's data, not the rendered card's rotation or animation.

## Rendering, the window and the mouse

The client draws one fixed frame, 1024×768 (or 1024×600, the third **Screen** choice in the title screen's
**Options**), with Irrlicht's Direct3D 9 driver; Scaleform (GFx 3) draws the Flash screens through the same device.
Everything below lays out, draws and hit-tests in that frame's pixels.

- **Startup and the frame.** `0x40B370` refuses screens smaller than 1024×600 (`GetSystemMetrics`), then builds up to
  three Irrlicht creation parameters from the `screen` option (`0x40B280`), `0x24` bytes each: driver type 4
  (Direct3D 9) `+0`, width 1024 `+4`, height 768 or 600 `+8`, 32 bits `+0xC`, fullscreen `+0xE`, vsync `+0x10`.
  `0x53C270` makes the first device that works; the mode it got goes back into `screen` (0 Full, 1 1024×768, 2
  1024×600). Live (Xvfb, which offers no 1024×768 display mode): Full failed at 768, then at 600, and the game opened a
  1024×600 window. Changing **Screen** in Options and confirming ends the game; the mode applies at the next start
  (live, with and without the mod).
- **The window.** `CIrrDeviceWin32` (`0x53AF30`) registers the class `CIrrDeviceWin32` with the window procedure
  `0x53A720` (`0x53B05A`), sizes the window from the client size with `AdjustWindowRect` (`0x53B0F1`; style `WS_POPUP`
  for fullscreen, else `0x06C80000`, captioned and not resizable), centres it, creates it (`0x53B158`) and moves it
  there. `0x53BE20` (Irrlicht's `setResizable`) recomputes the same with the screen size. The window procedure's
  `WM_SIZE` forces any client size other than the driver's screen size back to 1024 wide (`SetWindowPos`); Irrlicht's
  own resize (`0x53B600`, "Resizing window") ignores sizes while the screen is 1024 wide.
- **Direct3D 9.** `yo3.exe` doesn't import `d3d9.dll` (only `d3dx9_40.dll`, for `D3DXAssembleShader` and
  `D3DXLoadSurfaceFromMemory`): the driver's init loads it (`0x5441CC`) and asks `GetProcAddress` for
  `Direct3DCreate9` (`0x5441FF`). Present parameters sit at driver `+0x144` (back buffer = the screen size), the
  device at `+0x480`. Fullscreen first requires an adapter mode of exactly the screen size (`EnumAdapterModes`).
  Frames go out through `Present` at `0x544FF6`; "Resetting D3D9 device." is the reset path.
- **Viewport and drawing.** Irrlicht's `setViewPort` (`0x545680`) clips to the screen size and calls `SetViewport`
  (`0x54573F`); render-to-texture (`0x545460`) saves the back buffer with `GetRenderTarget`, draws into a texture
  and restores the saved pointer. Only transformed vertex formats are set (`0x152`, `0x252`, `0x140352`, around
  `0x547000`): no pre-transformed (`XYZRHW`) vertices, so the viewport places every 3D and 2D draw. 2D drawing uses
  Irrlicht's orthographic mode, built from the screen size.
- **The 3D camera.** The camera (`0x585D10`) takes its view rectangle (`0x5866B0`) from the driver's current
  render-target size (vtable `+0xD4`), 1024×768 when there is none; its aspect ratio follows. The duel field's
  picking (DuelFieldManager `0x50B700`, pick areas `0x509CD0`) casts from mouse positions in the frame.
- **Scaleform.** Each Flash screen (`GFxMovieSprite`, vtable `0x7B1B3C`) sets its viewport through `0x473F10`: a
  `GViewport` with the buffer = the driver's screen size, the position = the sprite's, the size = the movie's own,
  scale and aspect 1.0, passed to the movie's `SetViewport` (vtable `+0x64`) by `0x4EFE60` (load) and `0x4F00C0` (move).
  `0x4F0650` draws it (renderer `+0x10`, movie `Display` `+0x90`, renderer `+0x14`); the renderer sets the Direct3D
  viewport itself (`0x6D56D0`, seen live). Mouse input reaches a movie through `HandleEvent` (`+0xA4`) as the position
  minus the sprite's (`0x4F04C0`); keys and text through `0x4F03A0`.
- **The mouse.** Irrlicht's events carry the client position from the messages' `lParam` (`WM_MOUSEWHEEL`: screen
  position minus the client origin, `ClientToScreen`); the game's receiver `Yo3Mouse` reads `X` `+4`, `Y` `+8`
  (`0x40ED10`). The cursor control (`CCursorControl`, vtable `0x7B5200`, made by `0x53A2C0`) works out the position
  as `GetCursorPos` minus the window rectangle and a border (`0x53A620`): `SM_CXDLGFRAME`, `SM_CYDLGFRAME` +
  `SM_CYCAPTION` for a window, none in fullscreen (`0x53A37B`); `0x53A480` moves the pointer with `SetCursorPos`
  (a duel moves it onto the card that can act). The game hides the system cursor (`WM_SETCURSOR`) and draws its own
  (`MouseCursol`), whose position it sends to Flash every frame (`MousePos`). The IME's composition window goes to
  the text cursor (`0x53C300`, `CFS_POINT`).
- **Not used.** Irrlicht's `createScreenShot` (`0x549140`, driver vtable slot 87) exists, but the game has no
  screenshot feature that writes a file.

### Higher resolution

`tools/mod/resolution.h` (in the connection DLL), off unless `YO3_RESOLUTION` is set: `WIDTHxHEIGHT` (320 to 8192 each)
for a window of that client size, `auto` for the largest the screen holds, `off`. The launcher sets it from
`--resolution`, Desktop from **Game setup → Display**. The game is told nothing: it keeps its frame, and the window and
back buffer are larger, the frame scaled to fit and centred, with black bars when the shapes differ
(`tools/mod/resolution-fit.h`, integer arithmetic; tested by `resolution-test.c`).

- `AdjustWindowRect` given a client of exactly the game's frame returns the real size: the request, or the work area
  for `auto`, or the whole screen when the game asks for its fullscreen window (`WS_POPUP`), which stays a borderless
  window.
- The window stays in the work area: Irrlicht centres it on the whole screen and moves it there again after showing it,
  so a window sized for the work area (`auto`) reached under the taskbar on the Windows 11 VM. `WM_WINDOWPOSCHANGING`
  moves each move the game makes (and the first showing) into the monitor's work area (`yo3_keep_inside`); the
  player's own drags (`WM_ENTERSIZEMOVE` to `WM_EXITSIZEMOVE`) and the fullscreen window are left alone.
- `GetProcAddress("Direct3DCreate9")` returns a wrapper whose interface has `CreateDevice` wrapped: the back buffer is
  the window's real client area, windowed. The device's `Reset`, `Present`, `SetRenderTarget`, `Clear`,
  `SetViewport`/`GetViewport`, `SetScissorRect`/`GetScissorRect` and `StretchRect` slots are wrapped: while the back
  buffer is the target, rectangles from `yo3.exe` (Irrlicht and Scaleform) are scaled into the content area and read
  back in the frame. Calls from anywhere else pass untouched: a duel at 1600×900 showed `SetViewport` and
  `SetScissorRect` called from outside `yo3.exe` (`0x759B4F0B`, `0x759B4F44`; most likely DXVK's state blocks, which
  re-apply what they captured through the same slots), and those values are already real. `Present` clears the bars.
- The class registration gets a window procedure in front of `0x53A720`: mouse messages arrive in the frame, and
  `WM_SIZE` reports the frame. Every window of the class is translated: each mode the game tries makes a new one.
- `GetCursorPos`/`SetCursorPos` give and take positions that make `0x53A620`'s sum come out in the frame;
  `ImmSetCompositionWindow`/`ImmSetCandidateWindow` place the IME in the real client area.
- Every site above is checked byte for byte first; a different executable, or a value the DLL doesn't accept, stops
  startup with `stage=mod-resolution`. Direct start loads the DLL at the first `[Yo3]` INI read, after `0x40B370`
  made the window, so the DLL logs there that it isn't used (see below for what installs it instead).

Live (2026-11-14, Wine with DXVK on a private 1920×1080 Xvfb display): `1440x1080` (Wine kept the window inside the
screen at 1440×1060: frame 1413×1060, 13-pixel bars), `1600x900` (1200×900, 200-pixel bars), `auto` (1397×1048),
the game's Full through a Wine virtual desktop (a borderless 1920×1080 window, frame 1440×1080) and its 1024×600 mode
(1788×1048). The title, Options, login, map, main menu, deck editor (hover preview, card drag), NPC talk, "Start Duel?",
deck choice, janken and duel field (hand-card menus, Summon by click, the BP button, the game moving the pointer)
drew and answered where they should. Flash shapes and text are drawn at the new size; bitmaps (card art,
backgrounds) are scaled up from their files, and render-to-texture effects keep their texture's size. Not checked:
native Windows, an IME, more than one monitor.

**Opening `yo3.exe` directly (#16).** The loader (`winmm.dll`, which Windows loads before the game runs) installs the same
hooks itself: `loader-start.h` `direct_resolution` reads `resolution` from the direct-start profile (`profiles/direct.json`,
which each Play writes from Settings' screen size, `direct.rs` `direct_resolution`) and calls `resolution_install_from`,
the function the DLL's `resolution_install` uses with `YO3_RESOLUTION`. A profile without one, a game whose bytes differ,
or a configuration the loader can't read changes nothing: the game runs at its own size, and one line (`[YO3 LOADER]
resolution … not used: …`, on a console only) says why. Later the DLL loads, finds `YO3_RESOLUTION` unset (direct start
doesn't pass it) and leaves the hooks the loader installed. The size is the last Play's, not Settings' now: changing it
needs a Play before opening `yo3.exe` alone.

### Numbers in the duel: LP and ATK (investigated 2026-11-24)

How the duel shows LP and ATK, and why only ATK and DEF can show more than 99999 (the engine's infinite ATK is 9,999,999). The field's ATK and
DEF show "∞" since 2026-11-24, and LP above 99999 since 2026-11-25 (`tools/mod/duel-numbers.h`, below). All of it is drawn by Flash movies (Scaleform GFx), which the game feeds numbers through its one invoke
(`0x5CB1B0`, see "The UI probe"):

- **LP**: DuelCockpit `0x502EB0` handles the LP commands. `0xF` stores the LP as sent and calls `0x5035A0`, which
  invokes `setLp` (with `setLpColor` and `setLpGauge`) in `data/gfx/duel_cockpit.swf`. `0x10` adds a change and clamps
  the result to 0..99999 (the only 99999 in the binary), then `0x5041D0` starts the counter's animation (frames =
  |change| / 20 + 1, at most 240, so the counter alone can't take minutes) and `0x503980` invokes `setLpAnim`. The shown
  change goes to `0x503AD0` and the movie's `showDamage`. In the movie, `setLp` sets `lpCounter.number`, a `NumberSprite`
  (ActionScript class): it clamps to its `maxNumber` and draws each digit as a clip jumping to a frame `num0`..`num9`
  or `minus` of a bitmap font sprite (`duel_font_b_00`, `duel_font_e_anim_00`...). There is no frame for "∞" or "+".
- **ATK and DEF under a field card**: `0x50C190` invokes `setProp(prop, value...)` in `data/gfx/duel_fieldinfo.swf`
  (callers such as `0x4FBAA0` send the card's ATK, card + `0xBC`, as prop 6 and DEF, + `0xC0`, as 7, orgAtk/orgDef as 4
  and 5, unclamped). The movie sets the card info's `atk`, and `txAtk` is a text field bound to that variable (right
  aligned, fixed width, no maximum length: 9,999,999 shows as its last five digits, 99999), coloured white, blue or red
  against `orgAtk`. Its font is `$DefaultFontBold`, which `0x4068D0` maps (`0x5C7850`) to a system font by language;
  `$DefaultFont` comes from `data/gfx/gfxfontlib.swf`, an embedded Arial of 7,648 glyphs, "∞" among them.

- **One card info per zone** (checked live 2026-12-18): `setCurrent(player, zone)` picks the card info the next
  setProps set, and a summon counts its ATK up through one setProp 6 a step (9990, 9991 ... 10000), each after its own
  `setCurrent`. The colour is the card info's frame script, run again at each setProp: `atk == orgAtk` white,
  `atk > orgAtk` blue, else red; the originals are only compared, never shown.

So a text field can show "∞" given a string instead of a number (the invoke takes `char *` and `wchar_t *` values, as
the connection DLL's Rental Card List Return button already passes). Since 2026-12-18 a finite ATK or DEF above 99,999
shows short in thousands ("100k" to "9999k"; Don Thousand's Numerronia has 100,000) and only the engine's infinity "∞";
while the ATK is text, the DLL sends that card info's original again as a string that makes the movie's comparison give
the numbers' colour (`duel-numbers-logic.h`). The card panel's "ATK 100000/DEF 100000" was clipped to "DEF 10000": its
ATK and DEF above 99,999 go short there too.

The LP counter and the damage pop-up draw digits only, and the client keeps LP within 99,999, so the server tells the DLL
what a finite number beyond five digits stands for: the big number marker 0x5F7 {side, kind, amount}
(`translate::BIG_NUMBER`, docs/protocol.md): kind 0 the side's LP after the commands that set it (0 once it is back
within five digits, or ∞), kind 1 the size of the next pop-up's change, which shows ±99,999. The counter or pop-up then
gets the thousands as its number ("150", "-100") and the DLL puts its own "k" picture after the digit 0
(`tools/mod/art/k-*.png`, placed from the sprite's `fontWidth`, `_figure` and `anchor` as `NumberSprite.onFigureChanged`
lays the digits; the LP counter moves left half a digit meanwhile, so "150k" stays centred). The pop-up reveals its
digits one by one, and the "k" follows its digit 0's `_visible` each frame. A pop-up between two LPs beyond five digits
(150k to 250k) has nothing to count, and the game hid it at once: the DLL holds a "k" pop-up's `hideDamage` until it has
shown 1.5 s. Live 2026-12-18: both LP discs "150k" from the start, Mystik Wok on Numerronia "100k" in the gain's cyan
digits over the card and the LP "250k".

The connection DLL does it (`tools/mod/duel-numbers.h`, logic and test in `duel-numbers-logic.h`/`duel-numbers-test.c`):
it detours the invoke `0x5CB1B0` and, in `call("setProp", prop, value)`, sends an ATK or DEF (prop 6, 7) above the
five digits the field shows (99,999; the engine's infinity is 9,999,999, and the game counts an ATK up to it through the
values between) as the string "∞" (UTF-8 `char *`, type 4). That field is then scaled to 180% through the movie's
SetVariable (`_root.current.txAtk._xscale`...) and moved to keep its middle (the text is centred: DefineEditText align 2
is centre), and back to 100% for a number; the movie never changes a field's scale or place itself. The colour compares `atk` with `orgAtk` (white equal, blue above, red
below), so the originals (prop 4, 5) always go as their decimal string: ActionScript 2 (SWF 8) then compares "∞" with
them as strings, where U+221E is above every digit, and numbers with them as numbers, as before. The movie does nothing
else with these four. The detour also reports each call to the UI probe (`ui-probe.h` observes through it instead of a
detour of its own; `detour.h` is their shared helper). Live, 2026-11-24: Geh shows "∞ / 0" and Avatar beside it "∞ / ∞",
in blue, the ∞ about the digits' height; Obelisk "4000 / 4000". Since a printed infinity is the card's original ATK too
(`guards.lua`), the anime Geh's ∞ is white (equal to its original, both sent as "∞") and an effect's blue: live,
2026-11-25, Geh "∞ / 0" in white beside Avatar's "∞ / ∞" in blue, no duel check drift.

**LP "∞" (2026-11-25).** The LP counter has no ∞ frame, so the DLL carries a picture of its own:
`tools/mod/art/lp-infinity.png` (its spec: `tools/mod/art/README.md`), compiled in as `infinity-pictures.h` by
`tools/mod/make-infinity-pictures.py`. The server sends ∞ LP as 100000 ([protocol](protocol.md), LP changes).
The detour recognises `call("setLp", player, lp, colour)`: above 99999 it passes 99999 on, and after the call makes
(once per cockpit) a clip `yo3Infinity` in `_root.cockpit<player>` (createEmptyMovieClip, depth 16000 + player), a child
`pic` in it, and loads the picture into that with the movie's own `loadMovie`, from a copy the DLL writes to the
temporary folder (`yo3-revival-lp-infinity-<bytes>.png`): the file system's createAndOpenFile opens an absolute path no
archive holds from disk, as for the card art. The clip is scaled to 25% of the counter's scale (the picture is drawn at
four times the screen) and centred on the digits by the counter's `anchor` ("center" for LP, read live: the digits
centre on `lpCounter._x`, 32 in the cockpit, `fontWidth` 13, digits 14 high), then shown and `lpCounter._visible` set
false; an LP of 99999 or less shows the counter and hides the clip. The change command clamps its LP at 99999 with `cmp
edi, 0x1869F` (`0x50301D`) and `mov edi, 0x1869F` (`0x503025`): the DLL makes both 100000 (checked bytes; a mismatch is
logged and leaves them), so a change that crosses into it lands on 100000 rather than 99999 (the server sends nothing
for a change that leaves the LP beyond: [protocol](protocol.md)). The cockpit's colour fonts
(`duel_font_b_00` white, `b_01` red for low LP) need no second picture: an LP beyond 99999 is never low. Live under Wine,
2026-11-25: both discs ∞ at 200,000 and 100,500 LP, kept through damage with nothing shown, back to "99800" after 700
damage from 100,500.

**Card panel "∞" (2026-11-25).** The card panel beside the field (`data/gfx/infowin.swf`) gets a field card's lines
through FxDelegate's `call("setDuelCardText", text, name, name colour, picture, level, original level, colour,
attribute, race, atkdef, def text)`: the game builds `atkdef` itself ("ATK 19999998/DEF 0", HTML, char*), and the
panel's `setDuelCardText` puts it in `infwin.atkdef.htmlText` as it is. The detour rewrites any number of 9,999,999 or
more in it to "∞" (`yo3_panel_call`, `yo3_panel_infinity`; a wide string the same way). Live under Wine, 2026-11-25:
the anime Geh selected on the field read "ATK ∞/DEF 0".

**Damage pop-up "∞" (2026-11-25).** The pop-up is the cockpit's `damage<player>`, a NumberAnimation of the animated
fonts `duel_font_e_anim_00` (gain, cyan) and `_01` (loss, red), 26×32 digits that drop in one by one, with a minus and
no ∞. DuelCockpit `0x503AD0` sends a shown change as `call("showDamage", player, change, x, y)` (also beside a card,
for battle damage), each frame of the applied change's count as `call("setDamage", player, left)` beside `setLp`, and
its end as `call("hideDamage", player)`: the pop-up stays up while the counter moves (live: about 7,500 LP a second).
The server sends an ∞ amount as ±100000, more than any finite change it shows (99999 at most). From such a showDamage
to the next showDamage or hideDamage the DLL passes ±99999 on, keeps one clip `yo3Infinity` (depth 16100) in the
pop-up with `art/damage-infinity-loss.png` ("-∞") or `-gain.png` ("∞") loaded (loaded and placed again when the sign
changes; the invoke's own answer is no guide: `createEmptyMovieClip` answered false and still made the clip, on
Windows 11 and once under Wine, so the DLL reads back what is there, and stops trying for that pop-up after a failure), placed at 25% on the digits' middle
(`anchor` "center", `fontWidth` 26, digits 32 high), and makes the digits `num0`…`num7` transparent (`_alpha` 0: the
pop-up shows them through `_visible`); otherwise the digits come back and the clip hides. A count the raised clamp keeps
at 100000 doesn't move the counter and the pop-up went at once (live: about a quarter second), so into or out of ∞ the
server counts 7,500 LP beside it (protocol). Live under Wine, 2026-11-25, anime cards on: the anime Geh destroying a
Warwolf showed a red "-∞" beside it while the CPU's 8000 counted down to 0; Mystik Wok on Geh showed a cyan "∞" while
the counter counted up from 8000, then the disc ∞; the game's digits hidden both times.

### Destiny Draw's moment

`tools/mod/destiny-draw.h` (#71): on the server's marker 0x5F8 the DLL makes `_root.yo3Destiny` (depth 16500) in the duel's cockpit
movie (`duel_cockpit.swf`, the one covering the whole screen; the tag slide found it) and loads `flash/destiny-draw` into it, carried by
the DLL as the card tags' movies are. The card's face and back are the game's own pictures (`../card/<Konami id>_<artwork>.png`,
`../card/0000.png`). Each frame the DLL reads `_root.yo3DestinyOver` and holds the duel's command queue until it is 1, 4.5 seconds at
most, so a movie that fails never stops a duel. The movie moves its clock by at most 100 ms a frame, so a slow first frame doesn't
swallow the card's rise. `YO3_DESTINY_MOVIE=off` (Desktop's switch; the loader sets it from `profiles/direct.json` for a game opened
directly) leaves the marker alone. Live, both sides ended by themselves after 2.1 s.

### Send a Present

`tools/mod/present-send.h` (#136): when the game shows Player Information (FxDelegate's `showWindow` in `main_playerinfo.swf`) the DLL
loads `flash/present-send` into that movie as `_root.yo3Present`. The window's class (`PlayerInfoWindow`) has eight buttons and fills
them from `requestButtonList` (`0x4B7DF0`, 16 flags from `0x4B6510`); the movie takes the first one left hidden, out of the window's
button group (whose click sends the button's number to `decide`, `0x4B9D00`), in the one layout that offers trades (type 0) and not
for an ignored player. Its screen hides the window and lives in the same movie, so the game still has its one window open, and closing
it presses the window's OK. The screen is put together from the game's own pieces (`kit.swf`, `flash/shared/dialog.as`, as the tag
duel lobby): the movie loads the kit into `_root.yo3Kit.kit` and the button appears once it is there. PlayerInfoWindow's Accept (vtable slot `0x7A96A0`, `0x4B6FB0`) is wrapped to register its two calls,
`YO3PresentCards` and `YO3PresentSend`. Two things about text: a field finds only the fonts of the movie its clip was made in, so the
screen's clips are made inside the kit's movie (which imports `$DefaultFont`), and a field typed into drops its format, given back at each change.

### Import, Export and Problems in Edit Deck

`tools/mod/deck-desk.h` with the movie `flash/deck-desk` (#154). The editor is `DeckEditTest` (vtable `0x7A4EBC`,
destructor `0x43EF70`; its FxDelegateHandler at `+0x2C`, Accept `0x43F190` at `0x7A4F0C`), the Trunk beside it
`KabanSelect` (`0x7A6074`; Accept `0x4636D0` at `0x7A60B8`). Our movie is loaded in the Trunk's, which draws over the deck's.

| Where | What |
| --- | --- |
| editor `+0x5C`/`+0x60` | the deck list, `0x40` an entry: name `+0`, comment `+0x1C`, on the server `+0x38` |
| editor `+0xBA` | the open deck has unsaved changes: leaving asks "Save changes before exiting?" (`0x442A70`). Save clears it as its window opens (`0x442D50`) |
| editor `+0xE8`, its `+0x41` | the deck's movie, whether it takes input (0 under a dialog) |
| editor `+0xF0` | the open dialog of the game's |
| editor `+0x158`, its `+0x1C` | the open deck's model, its name |
| the model's `+4`, `+8`, `+0xC` | Main, Side and Extra: each a list with its cards from `+0x38` to `+0x3C`, `0x30` bytes a card, the CARD_Prop row first |
| `0x441A60`, `0x4414C0` | KabanDrop: a card out of the deck, by place (Main from 0, Side from 60, Extra from 80); CardSelect: a row's large picture |
| `0x443850` | ReadDeckTest: opens `NAME.y3d` |
| `0x43DAB0`, `0x43DCD0` | a name into the deck list, out of it (EBX the editor) |
| `0x52F240`, `0x52F0C0` | the file manager (`0x82D2C8`) reads the player's deck folder again (its `+0x1000F8` set first), deletes a deck from the store and the disk |
| `0x43D730` | Save's check of a typed name (ECX the string, AL 1 when changed): ours instead, `deck-name.h` |
| `0x468810` | isH600: the application's `+0xBC`, method `+0xD0`, height at `+4` |

The movie asks (`YO3Desk(what, value)`), a thread asks the launcher (`decks/…` on the loopback HTTP), and the movie polls
for the answer, which is applied on the game's thread: a slow server never stops the game. An import
asks the server for the deck's rows (`preview`, nothing kept). They are written as a `.y3d` under a name no deck of this PC
has, the store reads the folder again and ReadDeckTest opens it; then `0x52F0C0` takes the file and the store's copy away,
which leaves the deck open and unsaved (`+0xBA` is set again while its name is in no list). The game's Save keeps it: New
in that window gets the name (`_root.deck_name_s`). Saved at once, the server keeps it (`import`), and its file stays and is
listed. The mouse is found over text only in our movie, not over drawn shapes, and the game's text boxes know no Ctrl keys. In the 1024×600 frame the chat's tabs lie over y 545, where the buttons are, so
they go in the Side heading. A text that starts with `$` is looked up as one of the game's own by number: a deck's name
can't start with it.

### Types the game never had

Illusion, Creator God and Wyrm (2026-12-07), and Yokai (unreleased) share the same extension hooks (`tools/mod/new-types.h`, rules in `new-types-logic.h`, tested by
`new-types-test.c`; the first three were checked live under Wine on 2026-12-07). The game knows 22 monster Types, numbered 1 (Dragon) to 22
(Divine-Beast) in its own order, and gives Spells 23 and Traps 24. A card row keeps the race in 5 bits (`CARD_Prop`'s
word `b` >> 19), so 25 to 31 fit, and the server's `TYPES` (translate) and `RACES` (profile) give Illusion 25, Creator
God 26, Wyrm 27 and Yokai 28 (EDOPro's `RACE_ILLUSION` 0x2000000, `RACE_CREATORGOD` 0x400000, `RACE_WYRM` 0x800000, and `RACE_YOKAI` 0x4000000000000000). Yokai stays 64-bit in the engine field query and server profile. Only the packed client row and display commands use 28. What the
client does with a race of 23 or more, and what the DLL changes (each patch checks the game's bytes first and leaves the
code alone when they differ):

- **The card panels treat 23 and above as a Spell or Trap.** The duel panel (`0x453740`, which the duel's `0x50B9C0`
  calls) branches at `0x453D06` (`cmp [esp+0x34],0x17; jge`) and later rewrites the race to 23 + subtype at
  `0x4553B8`; the hover panel (`0x455E00`, Edit Deck, the shop, gifts) hides ATK/DEF at `0x4565A5`, and the Trunk's
  list (`0x464500`) rewrites the race at `0x464654`. Patched: 25 to 28 stay monsters. The Flash movies (`rac < 23`) still read 25 to 28 as
  Spell subtype pictures (25 is a Continuous Spell's ∞), so the hook passes them race 0 (the empty frame the game's Type-less Tokens
  show) and draws our picture inside the movie's own race clip: `_root.infwin.race`, the Trunk row's
  `_root.kaban.kbpnl.l0<pos>.race` (its `respond` has 18 arguments, the race tenth) and the field label's
  `_root.mcCard<side × 11 + slot>.mcMonstType`.
- **The Type's name** comes from the duel text bank, entry 500 + race, which ends at 527: 525 is "[", 526 "]" and 527
  "?". The hover panel pushes it at `0x4560B6` and the duel panel looks it up through `0x5375D0`; both patched to give
  our name in the game's language (`language.h`: Japanese, English, German, French, Italian, Spanish, Korean; Chinese
  shows English).
- **The field label** (`duel_fieldinfo.swf`'s `setProp(2, race)`) is only sent when a monster's Type differs from its
  printed one (`0x4FBC75`, `0x4FD7C3`; 0 otherwise): DNA Surgery declaring Wyrm shows it on every monster but Metaphys
  Armed Dragon.
- **The attack effect** is chosen by race from a table at `0x4F8A60`: patched so Illusion plays Spellcaster's,
  Creator God plays Divine-Beast's, Wyrm plays Dragon's, and Yokai plays Fiend's.
- **The declare-a-Type dialog** (`dlg_seltype.swf`): `_root.dialog` holds `labelList` (23 labels, indexed by element),
  `typeMax` 23 and `typeFlag`, the mask the server sends (kind 5's param3: bit n for Type n); a row's `elem` is the
  answer. The client passes the whole 32-bit mask. At `showDialog` the hook adds two empty labels and the four names,
  sets `typeMax` to 29, and loads our helper movie (`flash/type-list`) beside it, which swaps each new row's picture
  (`dialog.list.renderers[i].elemSimbol`) for ours. The answer is the element, 25 to 28.
- **Edit Deck's Filter by Type** (`deck_sort_syuzoku.swf`): 22 `listbtn` buttons `_root.swin.lis.klis.l0..l21`; Filter
  sends RaceSearchExecute (`0x467BA0`, and `0x495460` on the other screen) a string of 22 "0"/"1", which the game keeps
  as `GenreFlag` and the movie reads back. The filter itself is `0x417F80` (called only from those two), whose test at
  `0x41805E` (`cmp edx,0x17; jge`) keeps a card when `flags[race - 1]` is set. Our helper movie (`flash/type-filter`,
  loaded when the movie's `setHelpText` (`0x4F08D0`) runs with the buttons on screen) adds four buttons l22-l25 with
  the names and pictures, lengthens the scroll and sends 26 characters; the detours of RaceSearchExecute read
  characters 22-25 and the patched test keeps a card of Type 25-28 when its character is set. Old saved selections
  retain their three extension flags, with Yokai unselected.

Our pictures (`tools/mod/art/type-*.svg` for the panels and lists, `field-*.svg` for the field label) are drawn at
64x64 and shown at 25%, written to `%TEMP%` as the ∞ pictures are. The Types never reach a Spell or Trap: their rows
keep 23 and 24.

In manga mode (the anime data: an Episodes group or **Anime Effects** on), the engine adds Yokai to its declaration mask even when no Yokai script
has loaded. Printed mode does not offer it. The same mask is used by the bot's replay copies.

## Data formats

- **`.ypk`**: ZIP local headers with a `YO\x03\x04` signature and no central directory; method 0 (stored) or 8 (raw
  deflate). Read with the `yo3-data` crate or `tools/re/ypk.py`.
- **`.y3d` / `.y3a` / `.y3r`** (preset decks / packs / regulations): one framed message each (see the protocol).
  - Decks and packs list **CARD_Prop rows**; regulations list **Konami card IDs**.
  - One deck ships as `data/recipe/232.y3a`.
- **`CARD_Prop.bin`**: 8 bytes per row. `a = u32 LE`: card ID = `a & 0x3FFF`, ATK = `((a >> 14) & 0x1FF) × 10`,
  DEF = `((a >> 23) & 0x1FF) × 10`. Online 3 uses 14 bits for the ID where Tag Force uses 13. 4,824 cards; IDs run
  3900–9448 (4007 = Blue-Eyes, 39xx = tokens).
- **`CARD_Indx_<lang>`**: `{u32 name offset, u32 desc offset}` per row into `CARD_Name_<lang>` / `CARD_Desc_<lang>`
  (UTF-16LE, NUL-terminated).
- **`CARD_IntID.bin`**: a row (u16) per Konami id from the table's lowest id (`base + i`); 0 for an id with no card.
  The loader computes the id bounds (`+0xD0`/`+0xD4`) from the rows (`0x536FF0`), and `0x537230` looks a row up by id.
- **`CARD_Sort_<lang>` / `CARD_Sort2_<lang>`**: the rows (u16) in two display orders: `Sort2` alphabetical by name,
  `Sort` the game's own (alternate artworks left out). Row 0 leads both.
- **`CARD_Indx_<lang>`** has one more entry than rows: the name and text files' ends.
- **Cards the game never had (#75).** The loader `0x40DEE0` reads each card file to its end into a growable array
  (`0x537770` 8-byte rows, `0x537890` 4-byte, `0x537970` 2-byte, `0x537A60` the text blobs), so longer files are all a new
  row needs: no count is fixed in the game. The connection DLL serves the launcher's extended copies through the file
  system's `createAndOpenFile` (`0x5505E0`, `data/bin#/CARD_...`, `tools/mod/added-cards-logic.h`). Edit Deck lists trunk
  rows `1 .. len - 1` (`0x4125D8`) and reads a count at `row - 1` (`0x410DB0`): the trunk's arrays hold one byte more than
  the highest row (before, the game's last card, Blue Rose Dragon, was never listed). With anime cards off the same
  folder holds the banlists with the anime-only cards Forbidden: `0x52DB30` opens `data/regulation/<id>.y3r` (the id
  as text, `0x7B442C` + `0x7B4424`) through the same `createAndOpenFile`, which the DLL sends to `regulation/<id>.y3r`.
  Edit Deck's marks (`kinsi`, `0x446990` → `0x41A510`) read a table `0x419F30` builds from the four lists, keeping a
  card only when its picture `data/card/%4d_1.png` exists (the resource manager's `+0x98`, called at `0x41A058`): the DLL
  answers that check for the added cards' pictures too (`card_exists_hook`), or an added card would never be marked.
- **Card ids: what holds them, and the ids below 3900** (investigated 2026-12-18, [below](#card-ids-the-14-bit-field-and-the-lookups-range)).
- **`DLG_Text_<lang>`**: 597 duel-engine prompt strings, indexed by `DLG_Indx_<lang>`.
- **`data/text/txttbl_<lang>.bin`**: the UI text table (the `$NNNNN` ids and every `name_id`/`discription_id`):
  `u32 count`, then `count` pairs `{u32 id, u32 byte offset}`, then 4 bytes, then UTF-16LE NUL-terminated strings
  from byte `8 + 8 × count`. English has 15,863 entries; pack names are 23000+, preset deck names 24000+ (the
  description at `name_id + 1`). Which ids are ours: [below](#our-ui-text-ids).
- **`data/extra/yo3pbininfo.bin`**: 4,096 eight-byte entries (item catalogue, text ids 26000+).
- **`data/bin#/s_cardnum.inc`**: a header left over from Konami's duel-engine source.
- The card pool ends around Storm of Ragnarok (early 2011): no Xyz.

### Our UI text ids

Investigated 2026-12-19. The client finds a text through a map: `FUN_0051E6C0(table, id)` is a `std::map` find
(`FUN_00525c20`), returning an empty string for an id it lacks, and the Japanese table isn't even in id order. So any
32-bit id works, and the only rule for ours is not to land on one of the game's: a text we write on an id the game uses
replaces the game's in that language (`with_texts`). All seven tables use the same 15,863 ids, 0 to 69,486; the large
gaps every language leaves include 16194-19999, 28210-30999, 31040-32999, 34017-39999 and 40763-50099.

| Ids | What | Where |
| --- | --- | --- |
| 23120-23121 | The Anime Collection's name and description | `ANIME_PACK_NAME` |
| 23122-23129, 23208-23299 | Our packs' names and descriptions: printed packs (23122-23129, 23208-23211), Special Packs (23212-23217), 23218 on free | `PRINTED_PACK_TEXTS`, `SPECIAL_PACKS` |
| 23130-23199 | Custom banlists' names, one each, at most 70 served | `BANLIST_NAME_TEXT`, `MAX_BANLISTS` |
| 24202-24399 | Official decks' names and descriptions (`24200 + 2 × slot`, slots 1-99) | `OFFICIAL_DECK_TEXTS` |
| 26700-26999 | New avatar items' names | `AVATAR_TEXTS` |
| `0x5208 + 2k` | NPC names and help | `NPC_NAME_TEXT`, [custom NPCs](custom-npcs.md) |
| `200000 + 2i` | Every NPC level's deck title now (the game's `0x5FB4 + 2i` stays its preset's and the recipe's) | `deck_title_text`, [deck titles](npc-decks.md#deck-titles) |
| `62000 + 300k` on, `50000 + 100·id` | NPC lines | `NPC_LINES_TEXT`, [custom NPCs](custom-npcs.md) |

`yo3-data`'s `the_text_ids_we_reserve_are_free_in_every_language` reads the game's seven tables and fails if any of the
fixed ranges holds a game text; `printed_packs_take_their_own_text_ids` keeps each printed pack inside its ranges. A new
kind of text takes a new block from the gaps above and joins both.

### Card ids: the 14-bit field and the lookup's range

Investigated 2026-12-18 for the anime-only cards of ZEXAL, ARC-V and VRAINS (about 808), when 206 stand-in ids were
left in 3900–16383. A card's id is a plain 32-bit number everywhere the client passes it (function arguments, the
duel commands' Konami ids, Flash, the id → row lookup). Only two things narrow it:

1. **The row's own id field, 14 bits.** `CARD_Prop` word a keeps the id in bits 0–13 (ATK 14–22, DEF 23–31: no free
   bit). A disassembly sweep of `yo3.exe` for the immediate `0x3FFF` finds 39 reads of it in card code, none hidden by
   the decompiler:
   - *Row → id getter* `0x5371E0` (`0x537207`, `0x537223`), with about 75 callers.
   - *Inline reads that use the id*: the picture names `"%04d_%d"` (`0x41F99F`, `0x420035` in `0x41F020`; `0x47FB87`,
     `0x48167B`, `0x484248`/`0x48496C` in `0x4837B0`; `0x4260D6`), Edit Deck's list and filters (`0x416D22`, `0x41729E`
     an id comparison, `0x4175E8` a sort key `n × 10000 + id`, `0x417AD5`, `0x417C48`, `0x418048`, `0x4181A8`,
     `0x418306`, `0x418498`, `0x453162` in the category filter `0x4529F0`), `0x4218B8`/`0x421A08` and
     `0x485158`/`0x4852A8` (a switch on `0x4147A0` after them), `0x45DA3C`, `0x487126`/`0x487228`/`0x487324` (each the
     argument of `0x487010`), `0x51A525`/`0x51A6E1`/`0x51A85D` (`0x51A4B0`).
   - *"Is there a card" tests* (`test r, 0x3FFF`; any non-zero id passes): `0x412609`, `0x412AA3` (`0x412420`),
     `0x416686`, `0x418A6F`/`0x418C7F` (`0x418930`), `0x441295`, `0x470D2F`, `0x497825`.
   - *The lookup's bounds*: `0x537142` in the loader `0x536FF0`.
   - Not card ids: `0x4C592E` (a duel dialog label's text id, `0x4C5880`), and `0x62949D`, `0x63DA2C`, `0x69CA01`,
     `0x69E278`, `0x69E77B`, `0x69EE4F`, `0x6E8153` (the renderer and libraries).
2. **The id → row lookup's range.** `0x536FF0` sets the lookup's base (`+0xD0`) to the lowest id of all rows less the
   number of empty entries at the front of `CARD_IntID`, and its top (`+0xD4`) to the highest id; `0x537230`,
   `0x5372A0` and `0x5371A0` answer 0 outside them. The rows are u16, so 65,535 rows at most (4,824 in the game).

Nothing else in the client knows where the ids start: no comparison with 3900 (`0xF3C`) or 4000 in card code (the
Tokens' 3900–3999 is the server's convention), and no Konami id is below 3901 (the pinned data's lowest). So the
ids **1–3899 are free**, and need no hook: a row with a lower id moves the lookup's base down by itself, as long as
`CARD_IntID` gains the entries in front (`yo3-data`'s `extend_files` does). The one difference is the picture's name:
the faces ask `"%04d_%d"` and Edit Deck's check that a picture exists (`0x41A058`) `"%4d_1"`, so an id under 1000 is
`0077_1.png` or `  77_1.png`; the DLL's `yo3_added_art_path` reads both as the launcher's `77.png`. Checked live with
two added cards moved to ids 1234 and 77: [the proof](#the-proof-below-3900).

**Ids above 16383** would need a side table (row → real id) served by the DLL and a detour at every site in list 1
that uses the id: the getter, about 30 inline reads each with its own registers and stack, and the loader's bounds.
The ids then pass through as 32-bit numbers, but each site is its own patch and a missed one shows the wrong card (a
picture, a filter, a sort) silently. With 3,899 ids free below 3900, that cost isn't needed.

#### The proof below 3900

On 2026-12-18 two added cards were given other ids for one run (in a scratch copy of `engine/added-cards.json`, not
kept): Ra's Disciple 11169 → **1234** and Legion the Fiend Jester 4745 → **77**, on a scratch server and the private
headless client. The server built the files (`CARD_IntID` grown 3,823 entries in front), `give-cards` found both by the
new ids, and in the game, with no other change:

- Edit Deck listed and searched both, with thumbnail (`1234_1`, `0077_1`), large picture, name, text, Level, ATK and
  DEF; the gift letter showed their faces.
- An NPC duel with both placed in hand (`--duel-field 0:hand:1234,0:hand:77`): both drawn with their faces, Ra's
  Disciple Normal Summoned on turn 1 and Legion on turn 3, each on the field with its stats and picture, and the duel
  check found no difference from the rules engine.

Before the DLL's picture fix the id under 1000 would have shown no picture (`0077` is not `77`).

### 3D models (`.mdl`)

NPC bodies (`data/model/np000.mdl`–`np024.mdl`), avatar parts (`data/avatar/*.mdl`) and duel disks are `.mdl`: Irrlicht's
DirectX `.X` loader made binary, `irr::scene::CYO3FileLoader` (`isALoadableFileExtension` `0x594BE0`: `.mdl`;
`createMesh` `0x594C00`; chunk dispatcher `0x595670`; frame `0x595B80`, mesh `0x595DD0`, skin weights `0x596180`,
material `0x596FA0`, animation set `0x597180`; named in the Ghidra project), giving a `CSkinnedMesh`.
`tools/re/yo3mdl.py` reads and writes it: all 25 NPC bodies and 285 avatar parts parse with no byte left over and
re-encode identical (2026-11-26).

- Little-endian; a string is a u8 length and its bytes (no NUL); a matrix 16 floats, translation in the last row.
- Header `89 'YO3' 0D 0A 1A 0A`, then tagged items; the file ends with `FF`.
- Top level: `01 u16` fps (30); `02 name material` a named material meshes refer to; `0A` a frame; `28` an animation set.
- Material: RGBA face colour (4 bytes), float power, RGB specular, RGB emissive, `03 string` per texture, `00`. A
  texture keeps only its name after the last slash and loads from the model's own folder. Names pick the game's
  material type by prefix (`flesh` 1, `hair` 2, `eye` 3, `body` 4, `ddisk` 6, `accessory` 7, `glass` 8, `card_omote` 9,
  `card_ura` 10, `card_side` 11); `ALPHA_` and `ADD_` prefixes blend.
- Frame `0A`: name, then `0B` matrix | `0C` identity | `0A` child frame | `14` mesh, until `00`.
- Mesh `14`: name; u16 corner count and that many vec3 (corners unshared: each face owns the next k); u16 face count and
  run bytes (low 3 bits the face's corner count 3–7, upper bits the run length − 1) until that many faces; then `16`
  UVs (u16 n, n × (u, v), v from the top), `1A`/`18` material list (u16 materials, u16 faces, `18` with a byte per face;
  `19 name` a reference or `02 name material` inline; `00`), `3C` three u16 (the weight entries' count), `46` per joint
  (name, u16 n, (u16 start, u8 length) runs of corner ids, the n weights run-coded (a byte: bit 7 every value stored,
  low 7 bits the run), the 64-byte inverse bind matrix), `00`. `15` normals and `17` colours are read but unused.
- Animation set `28`: name; a camera `32` with `33 type u16 n` tracks (0 position, 1 target: u16 frame + vec3; 2 FOV:
  frame + float); per joint `29 name` with `2A type u16 n` tracks (0 rotation frame + w x y z, 1 scale and 2 position
  frame + vec3, 9 visibility frame + u8); frames from 1.
- The duel cut-ins (`CutinForNPC`) play animations by index: `0x4E2800` maps the table at `0x78A088` (23 motions × 3
  variants) to indices 0–52, which every NPC body holds in the same order (draw, summon, attack, invokes, set, damage,
  shock, the posture and turn-call loops; loops flagged at `0x78A438`). [Which motion a cut-in plays](#which-motion-a-cut-in-plays).
- **The loader's version**: NPC bodies and avatar parts load with version 2 (both `getMesh` calls in
  `FileResource_loadThread` `0x4E1990` push 2, at `0x4E1D8B` and `0x4E1F9B`; a first pass only prefetches textures).
  Versions 2 and 4 read every animation set, 0 and 3 the first then stop, 1 none; from 3 a top-level mesh or material
  is parsed and dropped (motion-only files). Meshes in frames are always kept. The stock game uses only 2.
- **Joints by name**: only five names are in yo3.exe — `under`, `disc_root`, `neck`, `neck_face`, `hair_root` — read by
  `CSkinnedMesh_classifyBodyType` `0x5ABDC0` after each top-level frame from the joints that carry weights. With none of
  the five weighted the body type is 0 and **no animation container is made: every animation set is dropped**. So a
  body needs a weighted joint named `under` (or one of the others). Nothing else is looked up by name: names only need
  to agree between frames, weights and animation tracks (a weight or track naming no joint makes a new root joint).
  The game's 25 skeletons differ (93-167 joints; 41 names common to all). In np005 the duel disk rides `disc_root`
  (under `duel_disk_DA_sk` on `L_arm_02`), the hand of cards (`opt01`, `opt07`) is skinned to `R_hand`, the single
  card to `card_single_sk`; the janken hands (`opt11`-`16`) and the cards appear and vanish by visibility keys.
- **Materials**: names are lower-cased and matched by prefix (`0x595670`); a mesh names its materials (`19`), found by
  exact name at parse time among those already defined, so **materials come before the frames** that use them (an
  unknown name is skipped). In the NPC path only `card_omote` (9) does anything: its texture becomes the card's picture.
  `lambert1` is an ordinary material (2 of 25 bodies name it), not required.
- **`0C`** sets an identity matrix, as a frame with neither `0B` nor `0C` already has: optional.
- **Animations by index**: names are never read (the 25 bodies use four sets of names); only the order counts.
  `CutinForNPC_startAnimation` `0x4E3F30` plays a set only when the index is below the body's count (a missing one
  leaves the pose). The picker and Kaiba Corporation's talk (`SelectNpcScene` `0x4BD120`) play set 46 (`posture_00`)
  in a loop. Every game set has position, rotation, scale and visibility tracks for every joint, positions absolute
  (local translations), and each set stands alone (a joint's keys are cleared at each set's start). 30 frames a second
  by default (`0x7C1608`; the `01` item is optional).
- **The cut-in camera**: `CAnimatedMeshSceneNode_animateCamera` `0x591D00` (from OnAnimate and setCurrentFrame) takes
  the set's camera keys when it has any (position, target, the field of view × 0.6); without, the camera stays at
  (0, 100, −200) looking at (0, 100, 0).
- **Rendering**: the body's node sits at the origin, unrotated, scale 1; its materials have lighting off (bilinear and
  anisotropic filtering on), so **shading is painted into the textures**. Normals are never computed. The loader
  reverses each face's corners: a closed mesh's faces, read in file order and fan-triangulated, have a negative signed
  volume (np005's body −37302); default culling. Textures: PNG, power-of-two sizes 16-256, RGB or RGBA in the game's
  files.
- **The duel**: a body shows in the cut-ins only. `Duel_createCutins` `0x50F450` makes a `CutinForNPC` for an NPC
  opponent (id 120 on), index `(id − 120) / 3`, the same `np%03d.mdl` and sets. Its constructor `0x4E3B90` loads a body
  only below index 25 (`cmp edi,0x19` at `0x4E3C1D`, a signed `jge`), and its sound timing table (`0x78BBF8`, ten per
  NPC, read once at `0x4E3EB3` by the index at `+0xE4`) has 25 rows. Its background is
  `data/gfx/cutin_bg_npc%02d.swf` (01-10) by the number at `0x788C40 + 4 * (index + 1)` (read at `0x50627E` and, by
  `Cutin_bgSwfPath` `0x517870`, at `0x51789E`; a player's cut-in uses `cutin_bg_%02d.swf`). That table has 26 entries
  (the first unused); past them sit other tables (`0x788CA8`, `0x788D04`), so slots 25-42 read unrelated numbers and
  slots 43 on 0 (no `npc00` exists). The connection DLL raises the limit to 100 and gives both tables rows for slots
  25-99 (the timing row its donor body's; the background its `cutin_bg`, else its donor's: `model/npNNN/donor.txt`),
  as it gives the model table room for 100. It also moves every NPC's deck title (the three
  lookups at `0x4BB299`, `0x4BFE05`, `0x5174A8` read `200000 + 2 * id`, once the launcher's texts are there: `0x5FB4 + 2 * id`
  names the preset's recipe too, and is a player title from id 250) and raises the experience blob's bound (`0x51C68F`) from id 256 to 512. The limits per slot are in [custom NPCs](custom-npcs.md#how-many).
  The duel's faces (`Duel_loadNpcFaces` `0x4F8080`: `data/face/np%03df0-4.png` at the duel's start, Yami Yugi's when
  absent) become the Flash images `data/game/face1<i>`.
- **Our own bodies**: a new body keeps a game body's skeleton and its 53 animations and swaps the meshes, bound to its
  joints with their inverse bind matrices: a wooden doll of boxes, then a clothes-store mannequin (`yo3_data::doll`),
  loaded and moved in Kaiba Corporation's talk, the picker and the duel's cut-ins (live, 2026-11-26). Such a body is
  built on the player's machine from their own game's donor, so no Konami data ships. Authoring one:
  [custom NPCs](custom-npcs.md#authoring-a-3d-body).

### Which motion a cut-in plays

Mapped 2026-11-30 from the client and checked live (Seto Kaiba's draw, summon, effect and direct attack, Sartorius's draw and
Normal Summon, Dartz's draw and Set). The designer's side: [which set plays when](3d/pieces.md#bones-and-animation-of-your-own).

- **The motion table.** `effect::ICutinAnimation` (vtable `0x7B087C`; `CutinForNPC` `0x7AF694` and `CutinForAvatar` `0x7AF394`
  inherit it) slot 31 `0x4E2800(motion, variant)` returns `0x78A088[motion·3 + variant]`: motions 0–13 take three sets each
  (sets 0–41: draw, `summon_00/10/20/30`, `attack_00/10/20`, `h_invoke_00/10`, `f_invoke_00/10`, `m_set`, `set`), 14–17 one each
  (`damage_00/01/02`, `shock_00`, sets 42–45), 18 the three postures (46–48), 19–22 one each (the turn calls, 49–52). Slot 22
  `0x4E3D00(motion, variant, card, flag)` loads a cut-in, storing the motion at `+0xA4` and the set at `+0xA8`; slot 25
  `0x4E9810(variant)` changes the variant.
- **The moment.** `DuelCutin` `+0x38` holds the speech slot of the moment ([the speech lines](protocol.md)): the duel commands set
  it in `0x505A70` (draw `0x43`, summon `0x44` with its kind, activation `0x47`, Set `0x48`, turn end `0x4C`, damage `0x4D`) and
  `BattleAttack` `0xC` in `0x4F8430` (5 the finishing blow, when the attacker's ATK, or its excess over the target's, covers the
  defender's LP; else 24 the duelist's `ace_monster` attacking; else 4 a direct attack, 3 at a monster).
- **Moment to motion.** `0x505350`: draw (1, 20, 21) 0; summon (2) by kind: 4 Flip 3, above 4 (Special, an Extra Deck arrival)
  2, else 1; the ace monster's summon (23) 4; attacks 3 → 5, 4 → 6, 5 and 24 → 7; activations (6–8) 8 from the hand (`+0x40`
  2), else 10; the trump card (17) 9 from the hand, else 11; Sets 10 → 12, 11 → 13; damage 14 → 14 (1,000–1,999), 15 → 15
  (2,000+), 16 → 16 (to 0); 18 (surprise) → 17. No motion (-1): a Synchro Summon (22), a monster's effect (9), the turn's end
  (12), damage under 1,000 (13), `0x46` (19).
- **The variant.** `0x5061C0` loads the motion with variant `duel+0xB8` `+0x5C`/`+0x60`, one per duelist, which `0x5040F0` sets
  from the LP difference: 1 when 3,000 or more ahead, 2 when 3,000 or more behind, else 0 (the same value picks the draw's lines
  20 and 21).
- **How often.** `0x505440` counts each (duelist, motion) and plays the animated cut-in when the count is a multiple of a period
  (`0x788BEC` for the option value 2, `0x788D04` for 1; the option `my_effect`, `your_effect` or `npc_effect` by the duelist, 0
  none) by the motion's category (`0x788CA8`: 1 draw, Sets, `damage_00`; 2 summons, attacks on monsters, activations,
  `damage_01`; 3 the ace summon, a direct attack, the trump card; 4 the finishing blow, damage to 0, shock). Value 2 plays
  categories 1–4 every 8th, 4th, 2nd and every time, value 1 every 8th but category 4 every time; the first time always plays.
  An NPC's cut-in background is `data/gfx/cutin_bg_npc%02d.swf` by `0x788C40`.
- `0x50BCE0` is a developer mode (`+0x1EE`): keys 0–9 and A–Z play that motion for the hovered card's duelist.
- `ace_monster` and `trump_card` are read from the duelist's PlayerData (MainGamen `+0x408` per side; for an NPC its `0x2711`
  roster item) by `0x409020` (0 when absent) and compared as **card rows**: the card's Konami id goes through `0x5371A0`, its
  first CARD_Prop row. The server sends every NPC's (`engine/added/npcs/` `ace`/`trump`, the card's first row); live
  2026-11-30, Kaiba's Blue-Eyes attack played "Go! Blue-Eyes White Dragon!! … Burst Stream of Destruction!!" (24) where it had
  played "Take this!" (4). The server's own "ace" and "trump" chat lines are separate (`banter.rs`).
- **The surprise (18).** Its only writer is duel command `0x23` {player, zone, uid} (CardLose, DuelScene `0x514290`, moment
  stored at `0x5149A4`): the card by uid (`0x500470`), its cut-in (effect `0x2F`; from the hand `0x4E5540`, else `0x4E5410`),
  and when the card's row is the duelist's `ace_monster` or `trump_card` and `0x505EA0` says the cut-in may play (`0x514A15`,
  2) motion 17 (`shock_00`) or line 18. Konami's logs send it before the destroyed card's CardVanish with the same player,
  zone and uid (105 in 60 duels). The server sends it before every destruction's CardVanish since v0.1.56
  (`translate_contract.rs` `a_destroyed_card_shatters_only_when_its_actual_move_confirms_it`).

### Avatar parts

Researched 2026-11-28 from `data/avatar/*.mdl` and the exe (addresses are the preferred image base's).

- **`avatar1`'s slots** (mapped 2026-12-11: big-endian u16s, slot n at byte 2n; the field copier `0x42CA60`):

  | Slot | Holds | Status |
  | --- | --- | --- |
  | 0 | sex | confirmed |
  | 1 | Hair Front | confirmed |
  | 2 | Facial Accessory 1 | confirmed |
  | 3 | nothing found | unknown |
  | 4 | Eyes | confirmed |
  | 5 | Mouth | confirmed |
  | 6 | Clothes | confirmed |
  | 7 | Hair Back | confirmed |
  | 8 | Duel Disk | confirmed |
  | 9 | Facial Accessory 2 | confirmed |
  | 10 | skin tone 0-2 | likely |
  | 11-13 | hair colour R, G, B (to the viewer's `+0x150`, `0x42B6E0`) | likely |
  | 14-16 | eye colour R, G, B (to `+0x154`, `0x42B7D0`) | likely |
  | 17-35 | the cut-in motion picks (`0x4DBDE0` copies 19) | confirmed |
  | 36-40 | read only by `0x429210` | likely part of the picks |

- **Files.** `mh`/`fh` hair, `mf`/`ff` face (with eyes `me`, mouth), `mb`/`fb` body and clothes, `ma`/`fa` and `gl`
  accessories and glasses, `dd` duel disks; textures `mh0100.png` (style + colour digit), 256x256 for body, hair and face,
  8x8 to 32x32 for accessories. Each part is a model with 1 to 8 meshes, a full 95-104 frame skeleton and no animation;
  `mmaster.mdl`/`fmaster.mdl` (125 joints, the face, hair, eyes and disk, 58 sets `010f0`-`250f0`), and the companion files
  `_a`, `_b`, `_e` (53 sets each, the NPC bodies' sets in the NPC bodies' order and names, every joint animated; `_e` swaps
  the four turn-call sets' order), `_guts`, `Facial`, `Idle` (one set each).
- **Same skeleton as the NPC bodies.** The master's, np000-np024's (all but np018, np020 and np021, whose hips and
  shoulders sit lower: the game's own smaller skeletons) and every part's joints share names and a 172-unit bind pose
  (checked from the inverse bind matrices: `neck_face` (0, 153, 0), `under` (0, 114, -4), `L_arm_02` (38, 141, 2)); male
  and female masters have the same bind pose. A part calls the head joint `face` where the bodies say `neck_face`
  (inverse bind 0.06 units apart); parts carry the cape (`mant_`), collar (`eri_`) and skirt (`skirt_`) joints the NPC bodies
  lack. No joint name besides the five of the body classification is in the exe: nothing is simulated by name, the cape,
  skirt, collar and hair motion is keyframed in the `_a`/`_b`/`_e` sets.
- **Names to files.** One pointer table is both the precache list and the index: `data/avatar/*.mdl` names at `0x7F5BD0`
  (the master files first, male and female alternating: Idle, Facial, `_a`, `_b`, `_guts`, `_e`; then the parts from
  index 12, `mh000`) and the textures from `0x7F6040`, index 1 `mh0000.png`. The model loader (`0x4DFF00`) and the
  texture setter (`0x4DFDE0`) take an index into them. The avatar's parts come from records of two dwords (model index,
  texture index) in tables from `0x78C360` (men's hair, `0x78C580` women's, then faces, bodies, disks, accessories,
  glasses: about 45 code sites) indexed by style and colour; a part's style comes from the catalogue id by a table of
  8-byte entries at `0x78D2E8` (`0x427AA0`: ids below `0x4FA` give the second dword, -1 otherwise), checked against fixed
  ranges per category (`0x468B00` and the like: the men's hair styles 0-32, the women's 33-63). An id or file the
  tables lack never reaches the screen, so a new part needs those tables extended by the connection DLL (as for the
  25-entry NPC tables); a part's replacement only needs its table pointer pointed at another path.
- **Live, 2026-11-28 (np005 as donor, scratch server, headless client).** `avatar:mh001+mh0100,mf001,mb001+mb0010` shows in the
  Kaiba Corporation picker, the talk and the duel's cut-ins (janken pose, "My turn. I draw.") with the coat's tails
  flaring; `mb007` (the hooded cloak) with `motion=a` drapes its cape. Joints a part needs but the donor lacks must be
  added as frames: leaving the coat's skirt weights on joints that are no frame tore the tails (the vertices stay
  where the weight puts them), while a head joint called `face` left unrenamed looked right at rest. The same model
  scaled about the feet (every mesh vertex, inverse bind matrix and frame translation, and every position key, by 0.85 and
  1.12) animates and stands in the picker at the new size, disk and cards included (the picker's camera is fixed: at
  1.12 the head leaves the panel).
- **Figures live, 2026-11-28 (34 characters).** The picker frames head and chest with a fixed camera: a bare or flat head
  fits at a scale of 1.04, spiky hair and hats want 1.0, at 1.05 the head is cut. The textures of a hair style are one
  colour (`mh0000`-`mh0800` are the same orange picture) and the game's own parts files all call their body material
  `bodyMaterial` (the same as some donors'), so ours rename each part's materials; the women's parts wear on np003. The
  portrait and faces are rendered by `yo3_data::render` (a skinned software rasteriser: set 46's first keys give the
  pose; the quaternion keys are applied conjugated, which stands the figure the way the game does).
- **The picker's, the talk's and the cut-ins' camera is data (2026-11-28).** `CutinForNPC` plays animation set 46 for the picker
  and the talk, and the cut-in camera (`animateCamera` `0x591D00`, above) takes the set's keys: set 46 of np005 has position
  (58, 136, -185), target (0, 132, -18) and field of view 0.715 (x 0.6), constant over its 91 frames; np020's, a child's, sits
  at (66, 129, -346) looking at (2, 126, -18). A figure taller than the donor therefore needs no code patch: its model's
  camera keys scaled out from the feet by its height keep the head in frame (`figure::scale_cameras`), live at 1.12 in the
  picker and the talk (Dartz) and 1.06-1.1 (spiky and long hair). The earlier limit (1.04) was the donor's camera, not the
  client's.
- **Hair colour is a multiply of an orange picture.** Avatar Settings' three bars send `HairColorChange` (`0x42B6E0`; text at
  `0x796184`, registered by `0x42AD90`) with R, G and B, which the handler packs as `0xFFRRGGBB` and passes to the viewer
  (`AvatarViewer` vtable `0x7AF0AC` slot 28, `0x4DEB20`: its scene node's slot `0x100`, else a field at `+0x150`). Every
  hair texture (`mh0000`-`mh0800`, `mh3000`) is one orange picture, whose lighter strokes are the style's shading; only the
  items `mh2000`-`mh2090` and others have pictures of their own. Our figures reproduce the look in the texture
  (`figure::tint`), since an NPC body has no such colour.
- **Donor skeletons (2026-11-28).** The skeleton is the top-level frame with `under` in it: `body_sk` (np000-np008, np017,
  np019, np022-np024), `jyudai02_sk`, `thunder_blk01_sk`, `yohan01_sk`... (the GX bodies np009-np016) or `sk` itself (the
  twins np020, np021; their hips are at 90 units, the others' at 114). np005's head joint is `neck_face`, the GX bodies' and the
  twins' `face`, while the parts use both (faces `neck_face`, hair `face`); a weight on a name the donor lacks becomes a
  loose root joint and the mesh stays where its weight leaves it (a neck stretched up out of the picker, live). The GX bodies
  np013 and np016 bind their right-side joints turned half a circle about the vertical (the inverse bind matrices' 3x3
  blocks differ by 2 from the parts'), so a part's own matrix for those joints flips the leg; the donor's matrix keeps it.
  The GX bodies keep the janken hands and cards as `opt` meshes like the others, but their hair and clothes are meshes with
  other names (`kami1`, `jacket`, `karada5`) and some `opt` ones weight the whole skeleton (np016's side hair `opt30_kami_L`),
  so a donor's head and body are the meshes weighted to a joint other than the disk's, cards' and hands'.

- **Archives win.** A loose file cannot replace a name the `.ypk` holds (the resource manager asks its archives first); a
  name they lack opens from disk, or from the DLL's redirect.
- **The item tables and the new-item path** (2026-11-28, live): [avatar items](avatar-items.md) has the category map (the
  catalogue's category `a`: 1 Hair Style (Front), 2 and 9 the facial accessories, 4 eyes, 5 mouth, 6 clothes, 7 Hair
  Style (Back), 8 **Duel Disk**, the windows `0x468B00`/`B20`/`B40`/`B60`/`AE0`), the tables (`0x78D2E8` ids to
  `{category, style}`, the records, the 283 model and 435 texture names read at 12 sites), and how the connection DLL adds
  hair and disks (`tools/mod/avatar-items.h`). Two facts that matter beyond it: the style tables and the id table are
  `.rdata` (the DLL must `VirtualProtect` before writing), and a model that names a texture the folder lacks stalls the
  duel's loading screen (the loader retries a missing texture for ever; Avatar Settings overrides the texture and does
  not show it).

## Behaviours worth knowing

- Every field zone, empty or not, is a click target (pick areas `0x509CD0`; the hover place `0x50B510`); a click sends the
  card command of the command map's entry for that zone with the zone itself (`0x4F9510`: `{CommandID, player,
  position: zone, index 0}`), so a zone can be asked for with an ordinary command map (see "Places" in
  [protocol](protocol.md)). DuelInvalidZone (`FieldManager+0x34`, vtable `0x7B30D8`) draws unusable zones from the
  mask command 1006 stores at engine `+0x124`.
- The stock duel dialogs show only the client's own texts (`0x519870`); the required DLL supplies server texts for
  messages and option labels (see [Server texts and NPC duel logs](#server-texts-and-npc-duel-logs-issues-10-and-12)). The position dialog still has two
  buttons (`dlg_selstand.swf`), the type dialog one pick (`dlg_seltype.swf`), and the card list orders picks itself
  (`dlg_cardlist.swf` `onCardClick`, badges 1..N): see "What the dialogs can't do" in [protocol](protocol.md).
- `0x14` (the clocks) is handled when popped, one server message per tick (`0x4F1730`); only engine commands wait for
  the animations (`0x523541`). The stock protocol has no animation-completion request; the required DLL observes
  settle marker `0x5F1` and sends Revival request `0x7A13` after the batch settles (see
  [Animation settle answers](#animation-settle-answers-issue-11)).

- The required mod skips the stock username/password form after **ONLINE**; the revival launcher authenticates
  first. The native connection/error/player-selection flow stays in use. Up to 4 players per account.
- The client treats formatted server date/time strings as JST; duel-log epoch timestamps render in local time.
- The client keeps its own data under `<My Documents>\Yu-Gi-Oh! ONLINE 3` (`SHGetFolderPath` `0x8005`, `0x52B8E0`;
  one folder per server with the connection DLL, see "A Documents folder per server"):
  `options.y3o`, `users\`, and per player `players\<pname>\` with `decks`, `mail`, `regulations`, `duellogs`,
  `local`, `avatars` and `<pname>.y3p`. Under Wine, My Documents is usually a link to the Linux `~/Documents`, and
  every prefix made by `vclient.sh prefix` shares it.
- Startup `0x40B820` loads `options.y3o` through `0x52D9F0` (language, screen/audio settings and `lastLogin`), then
  reads the selected cached stock user through `0x52DDD0`. These files still influence startup with the login form
  skipped. Player config read/save `0x52E0B0` / `0x52E200` includes `deckInfo.cursor_deck_name`; preserve it together
  with local decks and `revival-starter.initialized`. Desktop's [local reset](launcher.md#reset-local-game-data)
  keeps the entire player tree by default. This is a recovery option; old local data has not been established as
  the cause of the reported native access violation.
- Text values are read as C strings: anything after a NUL is lost. Use binary for blobs (`avatar1`, `pbin`,
  `regulations`).
- Unanswered polls time out with a dialog naming the decimal request id, and the client then drops back to the title.
- The stock game never sends login credentials. The required launcher sends its account key inside TLS; see
  [authentication.md](authentication.md).
- Several clients can run at once (unnamed mutexes only, so no single-instance guard). Under Wine each needs its own
  prefix when it gets its own X display; otherwise Wine dies with X `BadWindow` errors.
- The player list hides the searcher's own entry and entries with `player_id` 0, and pages by 100.
- The main screen's map is eight hex buttons, `btn0`–`btn7` in `main.swf`. Its `sisetuStart` (called by the client)
  wires them to GameDelegate calls: `btn0` Shop (`GoShop`), `btn1` Official Event, `btn2` Championship, `btn3` User
  event (all three `MenuSelect`, each only if `_root.ofseve_enable` / `wcup_enable` / `ueve_enable`), `btn4` NPC duel
  (`GoCpuDuel`), `btn7` character settings (`GoCharMake`, the tent on the right; Avatar Settings, CharMake.cpp:
  update `0x51C960`, replies `0x42AC70`; its part and title lists show only owned items, and `0x433AC0` checks the
  worn ones against the pbin); `btn5` and `btn6` have no handler. While the screen is
  locked, `sisetu_block.swf` lays an invisible block over them (`sisetuEnable` false).
- In chat, the client prints its own lines only from the server's `0x2455` echo, its own name in cyan and others' in
  white.

## What the game holds a fixed number of

The game's files were final, so it checks few of the numbers in them. Anything we add to is bounded by one of these;
check it here before adding a new kind of content, and give a bound that data can reach a test.

| What grows | The game's bound | Now | What fails past it |
| --- | --- | --- | --- |
| Card rows, in the tables by row | `0x2000` (8,192) | `0x10000`, every 16-bit row ([below](#tables-by-card-row-151-152)) | memory overwritten: a crash that depends on the card |
| Card rows, in Edit Deck's tags | `0x2000` | `0x4000` (`CARD_TAGS_ROWS`) | `test_client_limits.py` fails first |
| Card rows, "new" flags after a duel | `0x2000` | the same: a later card is never marked new | nothing breaks |
| Konami ids | 14 bits (16,383) | [stand-in ids](#card-ids-the-14-bit-field-and-the-lookups-range) | `added-cards.py` refuses the card, and `test_client_limits.py` |
| NPC slots, their experience, texts, bodies and cut-ins | 25 slots, id 256 | 100 slots, id 512 ([custom NPCs](custom-npcs.md#how-many)) | `Added::parse` refuses the slot |
| Avatar items by kind | the style tables | [avatar items](avatar-items.md) | the item file's check |
| Custom banlists | their text ids 23130-23199 | 70 (`MAX_BANLISTS`) | the rest aren't served |

How it was looked for (2026-12-23): every instruction below `0x5C0000` that indexes a table at a fixed address or at a
fixed place in an object (149 fixed addresses and about 70 object offsets), each matched to what its index comes from. A
table reached through a pointer computed earlier would not show, which is why every added card also goes through the real
game before a release ([the real-game checks](development.md#the-real-game-checks)).

### Tables by card row (#151, #152)

The game had 4,834 rows; the added cards passed 8,192 in v0.1.64 (21 of them; 638 in v0.1.71). Five places count cards
by row without checking it. `tools/mod/card-rows.h` gives each room for every 16-bit row, all sites or none:

| Table | Where | Past its end | Now |
| --- | --- | --- | --- |
| A deck's copies, a word per row | `0x415310`, in its own stack frame (`[esp+edi*2+0x54]`); it reads a deck into the lists of Edit Deck, Load Deck and Select Deck | the callers' stack: saved registers, a Flash movie's address, a return address. This is the crash in the reports | in the DLL |
| Borrowed cards, a word per row | the previews' object (`0x4018` bytes, five `new`s), from `+0x16`: `0x445E70`, `0x446185` | the next heap block | the object made larger |
| Borrowed cards, a word per row | the trunk (`KabanSelect`), from `+0x57A`: `0x463270`, `0x463545`, `0x46493E` | the tag bytes after it | in the DLL |
| New cards, a byte per row | the trunk, from `+0x657E`: `0x465210`, `0x464CA1`, `0x465191` | the object's end | in the DLL |
| Tags, a byte per row | the trunk, from `+0x457E` | the "new" bytes after it | their place: `0x4000` rows |

Only some cards crashed, and always the same ones: row 8892 (Plate Salvage) and 8291 (Frightfur Repair) of twenty tried,
because it depends on what the callers keep that far above the table. The first crash address is no guide either: it was
in the Flash player (`0x5CB1B6`, `0x60CDE3`), which only met the damage later.

### Where a game that dies was (`tools/mod/crash-log.h`)

The DLL logs one line, `[YO3 MOD] crash: REASON; game calls, nearest first: 0x…`, before the game ends: an exception, a
C++ exception nobody caught, or MSVCR90's invalid parameter. The addresses are the preferred base's, as here and in Ghidra.
They are the words on the stack that follow a call in the game's code, so a few can be left over from earlier calls. A
line is a crash only if the game ended after it.

## Crash history (and the rule each one taught)

| Symptom                                                                                           | Cause                                                                                                                                                                                                                                                                                                                 | Rule                                                                                                                                                                                                                           |
| ------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Breakpoint `0x80000003` or exit code 3 in Edit Deck, Load Deck or Select Deck (#151, #152), under Wine a null read in the Flash player (`0x5CB1B6` reading `0x68`, `0x60CDE3`) | A deck with an added card past row 8,191: `0x415310` counts copies by row on its own stack, in a table of `0x2000` ([tables by card row](#tables-by-card-row-151-152)) | Data that grows meets the game's fixed tables: look the bound up before adding, and test the last row in the real game |
| Wine's `0x52C71A` signing in, a deck file cut short | The game reads the player's `decks/*.y3d` without checking their length | The launcher moves a deck file it can't read to `damaged-decks` before the game starts (`decks::set_aside_damaged`) |
| Null read at `0x535210` when a connection drops (the host stopped or crashed, the network went)    | Every failed receive logs through the error logger at `0x82D214`, which this build never creates (only `0x5339A0` makes it, and nothing runs that) | The connection DLL fills the null global with a do-nothing logger (`tools/mod/netlog.h`); the client then shows its own disconnect dialogs and returns to the title screen (live, 2026-11-13) |
| Null read at `0x535210` during automatic login                                                    | Local gate closed immediately after `0x21FE`; its EOF raced the redirect handler and the receive thread dereferenced the null error logger at `0x82D214`                                                                                                                                                              | Keep the redirect connection open until its client closes it; launcher shutdown must also release accepted sockets                                                                                                             |
| Crash at `0x46C750` after selecting a player                                                      | `avatar1` sent as text, so the array came back empty                                                                                                                                                                                                                                                                  | Blobs are binary (vtype 8)                                                                                                                                                                                                     |
| Null read at `0x4727DE` entering the main screen                                                  | player record without `pbin`                                                                                                                                                                                                                                                                                          | Send every field the loader reads                                                                                                                                                                                              |
| Crash in the 9000 handler (if no items)                                                           | it dereferences `item[0]`                                                                                                                                                                                                                                                                                             | Lists the client indexes need at least one record                                                                                                                                                                              |
| Null read at `0x4F54C8`                                                                           | `0x2398` without `regulations`                                                                                                                                                                                                                                                                                        | Check the **global** dispatcher too, not only the screen's own handler                                                                                                                                                         |
| (prevented) `0x27D9`                                                                              | item[0] read unchecked                                                                                                                                                                                                                                                                                                | Route every new reply through `dispatch.py` before shipping it                                                                                                                                                                 |
| Null read at `0x45E734` once a search listed a player                                             | friend list never pushed, so dataset slot 6 was NULL                                                                                                                                                                                                                                                                  | A reply's first non-empty list can wake code that needs other state: test with real items live                                                                                                                                 |
| Null read at `0x48F0F6` opening the shop                                                          | rental records `0x2D6C` never pushed, so dataset slot 8 was NULL                                                                                                                                                                                                                                                      | Before shipping a screen, check which dataset slots it reads (`0x413FE0`, or `[+0x16C] + 4·slot`)                                                                                                                              |
| CRT abort `0xC0000417` opening character settings (from `0x42923F`)                               | `avatar1` had 17 entries; the screen reads 17–40                                                                                                                                                                                                                                                                      | Checked-index failures show as `_invalid_parameter`: the tracer's `E` line gives the caller                                                                                                                                    |
| Write to `0x42F` at `0x4F6A82` opening the NPC duel                                               | trunk without `cards`/`noTrade`, so the collection builder wrote through NULL                                                                                                                                                                                                                                         | Per-card arrays are sized by CARD_Prop rows                                                                                                                                                                                    |
| Read past the end at `0x4652F3` on native Windows, opening Edit Deck after an NPC duel (2026-12-08) | `0x465210` compares the old and new collections' `cards` (the cards new to the trunk) `0x2000` bytes each without looking at their length, and copies `0x2000` bytes of a named player's; the trunk was `card_rows + 1` bytes long, so it read past the end, a crash only when that ran off the heap's page | The trunk's arrays hold at least `0x2000` bytes (`trade::TRUNK_MIN`); a binary field the client reads at a fixed size is sent at least that size |
| Division by zero at `0x4BFDC4`, hovering an NPC                                                   | all three levels sent with `need_ex` 0; `getNpcInfo` divides by their sum                                                                                                                                                                                                                                             | Zero is not a safe default for a divisor: read what a field feeds before choosing a value                                                                                                                                      |
| Null read at `0x516185` (TaskQueue append) in the CPU's turn, the move after a draw into its hand | MSG_SHUFFLE_HAND not translated: after the CPU's Sangan search the hands fell out of step, and a card's move out of the hand named the engine's index; the client took a hand card out by that index (`0x5005D0`), kept the moved card in its hand list, and the next renumbering (`0x500640` → `0x4FB7F0`) ran on it | The client trusts places, not uids: every engine message that reorders a zone needs translating, and a move names the place the client has the card at. The duel check (`duelcheck.rs`, `tests/duel_check.rs`) now enforces it |
| Null read at `0x485CA1` clicking the eagle at the top left, or on a BOOSTERPASS code accepted     | `premium_expire` never sent: the client parses it (`0x485B50`), `mktime` fails and `localtime` returns null (`0x485C00`)                                                                                                                                                                                              | A field a screen parses (a date, a number in text) needs a valid value, not just to be present; read where every `0x23F0`-like global case stores what other screens read later                                                |
| (no crash) only the chat answered clicks, for a player with a friend                              | the Online 2 takeover step (`0x472780`) sent `0x24C4`, which went unanswered, so the main screen's startup never reached its unlock                                                                                                                                                                                   | An `UNHANDLED` request during startup is a lock: answer every request a startup step can send, and set the flags (`pbin[0x4B]`) that skip steps we have nothing for                                                            |
| (no crash) every click on the map ignored                                                         | `0x2775` answered with `0x2774`, so PresentWindow never closed and the main screen stayed locked                                                                                                                                                                                                                      | A screen that ignores input may be waiting on a reply: `YO3_TRACE_HITS` on its steps shows where                                                                                                                               |
| Jump to a garbage address as a duel loads, `0x50D539` the nearest game call (2026-12-30, the second or a later duel of a session, v0.1.83 and v0.1.84) | Ours: See Details (`pile-look.h`) kept the last duel's scene until the next one's first update, and a press in between asked the freed scene for its dialog. The mouse reaches the new field first (its handler `0x50B700` is a tail jump from `0x404CF0`, so the DLL's frames don't show in the list). What we keep of a duel is now forgotten as its scene ends (DuelScene vtable slot 8, `0x513E00`; `duel-end.h`): never keep an object of the game's past the call that ends it |
| Read of `0x15` at `0x40458E` at Next after any duel (2026-12-31, v0.1.85 only; every duel can hit it) | Ours: the hook on the duel scene's end (`0x513E00`, `duel-end.h`) was declared without its stack argument (the parent; the function ends in `ret 4`), so it returned with the stack 4 bytes off and the caller (`0x403CD5`) gave the list's removal (`0x51AFE0`) the wrong node. A dev build did not crash: its compiler made the hook's last call a jump, the release's did not. The argument is passed on; the DLL is built without such jumps everywhere, and `tools/mod/test_hook_stack.py` compares every hook's `ret` with the game function's |
| Jump to `0x6C6565`, where there is no code, `0x5CB20F` the nearest game call, pressing OK at once on Select Deck in a tag duel against the computer (2026-12-31, up to v0.1.86) | Ours: the hall presses OK for the player 800 ms after the dialog opens (`tag-hall.h`), on a movie it had remembered. A player who pressed first had closed the screen, and the movie was freed. The press now comes from Select Deck's own update, on its own movie, once, and the screen stays black ([below](#hiding-select-deck-in-a-tag-duel)) | What the DLL remembers of the game's is in `tools/mod/kept.h`, emptied by the object's own destructor ([below](#objects-the-dll-remembers-toolsmodkepth)); `test_kept.py` fails for one that isn't |
| (no crash) the last start's second opponent stands in later duels' scenes, after leaving Kaiba Corporation by the Back arrow (2026-12-31, up to v0.1.86) | Ours: the partner's model is a component the DLL adds to `SelectNpcScene`, whose destructor (`0x4BD350`) deletes by hand only its own three (`+0x6C`, `+0x74`, `+0x7C`), so ours stayed in the 3D scene | An object of ours leaves with the game's scene it stands in (`tag_partner_stage_gone`) |
| Write at `0x50E639` on native Windows, closing the window mid-duel with the higher resolution on | At the end of WinMain DuelManager's destructor flags its duel component `[this+0x70]` for removal (`+0x28`), but that component's pool was already decommitted (eax in a `MEM_RESERVE` region; stack back to `0x401E95`). The resolution mode only changed where the component landed; the stock run can get away with it | `tools/mod/teardown.h` (always on): the write happens only while the memory is there (`teardown-guard.h`, `teardown-test.c`). Live: 2 of 2 crashed before, 0 of 2 after. The game's own memory at exit is not ours to trust |
| (open, not reproduced) Wine's "serious problem" dialog right-clicking a hand card (a Counter Trap) just after closing Your Removed Cards, turn 2 after an 11-link chain (2026-12-06, live check) | Unknown: the run was not traced and the debugger's backtrace was lost. The last packets were the pile's card list, its close (`DLGResult` 0) and a fresh command map with nothing unusual in it. Three repeats under the tracer, with the same clicks, timing and a 12-link chain before them, did not crash Replaying the duel itself with `--duel-replay` (the same deal, chain and turn-2 state) and repeating the clicks with seven different timings did not crash either: the state alone does not bring it back | Run live checks with `--trace`: a one-off crash then leaves its address in `fields.tsv` (`E` line) |

### Objects the DLL remembers (`tools/mod/kept.h`)

A class's vtable slot 0 is its deleting destructor (thiscall, one flags word, `ret 4`), and every deletion of an object with
one goes through it. The DLL puts a hook there for each class it remembers objects of, and empties every place that holds
the object before the game's destructor runs. A class derived from it has a slot of its own, so each is listed:

| Class | Vtable | Destructor |
| --- | --- | --- |
| Flash movie | `0x760690` | `0x6202D0` |
| DuelScene | `0x7B338C` | `0x513A90` |
| DuelCardManager | `0x7B24E8` | `0x4FEA10` |
| DuelFieldManager | `0x7B309C` | `0x509790` |
| CutinForNPC | `0x7AF694` | `0x4E3C80` |
| CutinForAvatar | `0x7AF394` | `0x4E2A60` |
| SelectNpcScene | `0x7A9884` | `0x4BD330` |
| HolderSelect (Select Deck) | `0x7A50BC` | `0x44AE30` |
| ChatWindow | `0x7A48DC` | `0x435580` |
| LoginWindow | `0x7A684C` | `0x469170` |
| KabanSelect (the trunk) | `0x7A6074` | `0x463250` |
| FrontServerConnection | `0x7B1CEC` | `0x4F2340` |

SelectNpcScene deletes only the three models it made. A component is taken out by the scene's `+0x28` (`0x403C50`), which
deletes it itself when the scene owns its children (`+0x50` nonzero). CutinForNPC's destructor takes its node (`+0x90`) out
of the 3D scene.

### The Opponent tab's upkeep and name colour (`tools/mod/npc-chat.h`)

- ChatWindow keeps its tabs in byte `+0xEC`; tab 2's slot is the 3-bit field at bits 2-4 (`0x439BF0`: 1 Opponent, 2 and 4
  the team's, 0 none). The mod reads it every 20 duel scene updates (and on a new scene) and opens tab 2 when empty, for an
  NPC (`MainGamen +0x808`) or a duel between players (`+0x94` is 2). Before, it opened the tab only when the scene's
  address changed, so a scene reused at the same address by the next duel never got it back (inferred, not reproduced).
  Not in a replay (`0x82D2C0`'s first byte is 1) or while watching a duel (`MainGamen +0x8B8` is 5): the server hears no
  duel tab from a watcher (live 2026-12-26: both tabs were there and led nowhere).
- The name colour patch (`0x435DFD`) now makes every chat-type-4 line left white red, not only an NPC's.
- Unread glow: `0x43A590` (ChatWindow vtable +0x5C, add a line; kind 2 for chat type 4) already calls the movie's `CallTab`
  with the tab id when the tab isn't shown and the line struct's first byte is 0; the movie turns the tab name yellow.
