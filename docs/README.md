# Documentation

## Play and host

| I want to…                                       | Read                                                                                                                                     |
| ------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------- |
| Set up the Desktop app, join a friend or host    | [Desktop guide](launcher.md)                                                                                                             |
| Learn the game controls and start duelling       | [Playing guide](playing.md)                                                                                                              |
| Use terminal scripts instead of the app          | [Scripts edition](scripts.md)                                                                                                            |
| Find a server command or change network settings | [Command-line reference](guide.md)                                                                                                       |
| Host a server on a VPS, or use the admin panel     | [Hosting guide](hosting.md) (beta)                                                                                                       |
| Let a language model play and speak for the NPCs | [NPC minds](npc-minds.md)                                                                                                                |
| Fix a setup problem or report a bug              | [Troubleshooting](launcher.md#troubleshooting)                                                                                           |
| Deal with an antivirus warning or check a download | [Antivirus warnings](antivirus.md)                                                                                                     |
| Update or back up an existing setup              | [Desktop updates](launcher.md#application-updates), [backups](launcher.md#your-data-and-upgrades), [Scripts updates](scripts.md#updates) |
| Read the rules, or what a server keeps about you | [Rules and privacy](rules-privacy.md)                                                                                                    |
| Understand the project, credits or license       | [About YO3 Revival](about.md)                                                                                                            |

- [One-time VPS setup](deployment.md): local Ansible bootstrap using an IP and domain; container images published after successful releases.
- [Docker Compose on a VPS](docker.md): repeatable server/dashboard builds, HTTPS issuance and renewal, backups and restore.

## Build and contribute

- [Adding cards](added-cards.md): adding cards the game never had (Shooting Quasar Dragon first), one or a batch: what fits, testing, pictures, how they reach the game.
- [Custom NPCs](custom-npcs.md): characters the game never had as Kaiba Corporation opponents (Dartz first): their decks for both card modes, lines, art, and their bodies (a game NPC's or our mannequin), with authoring a 3D body.
- [NPC decks and difficulty](npc-decks.md): how hard each NPC is (`task check:difficulty`), the three levels, and the plan and method for the Boss decks.
- [Avatar items](avatar-items.md): player items the game never had (every Avatar Settings category, men's and women's, and character sets): the item tables, the connection DLL's extension, adding an item, room per category, motion sets, Blender's role.
- [3D characters](3d/README.md): the one guide for 3D work, for the artist and for agents: how the game builds a figure, the character file (one Blender file per character, `task models:new`), the game view and its proof against the game, faces (eyes, mouth, the face joints, a game head reshaped to the character), heads and hair (closing the head, the picker's limit), painting, pieces and motion of your own, donors and figures, checking (the see-through test), export, limits and decisions, and Dartz as the worked example.
- [Problem report file](report-format.md): what Report a problem's ZIP holds (format 4): the report, the PC, the logs and Singleplayer's duel recordings.
- [Log format](logs.md): yo3-log/1, the one JSON Lines schema of every log, and reading them with `tools/logs/yo3log.py` or lnav.
- [Anime cards still to add](anime-left-out.md): the Duel Monsters, GX and 5D's anime cards not in the game yet, each with why and what adding it takes: Riding Duels (Speed Duels), placeholder scripts and the others are planned for v0.2.0; the cards ProjectIgnis lacks wait.
- [Revival Season](banlist.md): the server's default banlist, every card of the game and the added ones, with why each is restricted.
- [Anime card versions](anime-cards.md): which cards play by their anime effects with the host's setting on, and which are held back and why.
- [Development guide](development.md): source builds, checks, duel diagnostics and release packaging.
- [Standalone dashboard](dashboard.md): current preview, transactional admin operations and the accepted public-management/nginx plan.
- [Code signing policy](code-signing.md): proposed signing scope, release approval, privacy and current unsigned status.
- [Working guide](https://github.com/usersina/yo3-revival/blob/main/AGENTS.md): repository rules, tools and live-test safety.
- [Features](features.md): what works today, area by area, with status and how each row was verified.
- [Guesses](guesses.md): the server's choices where the client leaves them open, to revisit. What is next is the [release plan](https://github.com/usersina/yo3-revival/issues?q=is%3Aissue%20is%3Aopen%20label%3Aepic) on GitHub, and everything else open the [backlog](https://github.com/usersina/yo3-revival/issues/138).
- [Launcher style guide](launcher-style.md): the beta launcher's colours, fonts and components (the `yo3-skin` kit).
- [History](history.md): dated records of releases, investigations and milestones M0 to M6.
- [Authentication](authentication.md): password and key accounts, how each way of playing signs in, TLS, the required
  connection DLL and session binding.
- [Security review](security.md): what was reviewed for the beta, what was fixed, and what is known and open.
- [Protocol](protocol.md): wire format and request/reply shapes, with client evidence.
- [Client internals](client-internals.md): executable addresses, native hooks, data formats and crash history.
- [Research](research.md): the original feasibility study, retained as history.
- [Screenshots](../screenshots/): the real Desktop app and game, used throughout these guides.

The client binary is the protocol spec. Technical claims carry client evidence and a status:
**confirmed**, **shape**, **guess** or **open**. Historical notes describe the project at the time;
use the Desktop or Scripts guide for current setup.

## Check documentation

From a source checkout:

```bash
tools/docs/docs-check.py                         # repository links and anchors
tools/docs/docs-check.py --toc docs/launcher.md  # generate a table of contents
tools/docs/docs-check.py --root /path/to/bundle  # check an extracted release
```

Release packaging checks its copied documentation too, so screenshots and links must work both here and offline
inside the extracted bundle.
