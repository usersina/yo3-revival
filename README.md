<h1 align="center">
  <img src="screenshots/logo.png" alt="" width="112"><br>
  YO3 Revival
</h1>

<p align="center">
  The retired <b>Yu-Gi-Oh! ONLINE 3 (Duel Accelerator)</b>, playable again: duel the computer on your own PC, or
  play with friends, in the original game client.
</p>

<p align="center">
  <a href="https://github.com/usersina/yo3-revival/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/usersina/yo3-revival?label=download&color=1f6feb"></a>
  <img alt="Windows 10/11 and Linux" src="https://img.shields.io/badge/Windows%2010%2F11%20%C2%B7%20Linux%20(Wine)-555">
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-555"></a>
  <a href="https://donatr.ee/usersina/"><img alt="Donate on donatr.ee" src="https://img.shields.io/badge/%E2%9D%A4%20donate-donatr.ee-ff69b4"></a>
</p>

![Stardust Dragon on the field in the original game client, running on Revival](screenshots/duel.png)

Revival is a private server and launcher for the game Konami closed in 2012, and it goes past the game as it closed:

- **Cards printed since**, starting with Shooting Quasar Dragon, and **the anime's cards** with their anime effects.
- **New opponents** at Kaiba Corporation: Dartz and 33 more characters from the anime and its films, each with their
  own decks.
- **Tag duels** against the computer, **Destiny Draw**, a **Championship**, official events and more.

All of it inside the original client, which you install yourself.

## Start playing

You need the original game **v1.153**, installed separately: Revival does not include it
([where to get it](docs/launcher.md#getting-the-original-game)). It runs on **64-bit Windows 10/11** or **Linux with
Wine**. Windows 7 is not supported ([at your own risk](docs/launcher.md#windows-7)).

1. [Download the latest release](https://github.com/usersina/yo3-revival/releases/latest): **Desktop** for your
   system. Extract the whole archive and open **`yo3-revival`** (`.exe` on Windows) in `yo3-revival-desktop/`.
2. **Setup** finds your game folder and checks it. Click **Done**.
3. Click **PLAY**, choose **ONLINE** in the game, then your player. Your starting deck is ready.

| Singleplayer: your own server, one click                      | Multiplayer: our server is listed already                                                 |
| ------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| ![Singleplayer with the PLAY button](screenshots/desktop.png) | ![Multiplayer with the YO3 Revival server listed and online](screenshots/multiplayer.png) |

**Singleplayer** needs no account: visit **Kaiba Corporation** on the map for your first duel
([playing guide](docs/playing.md)). For **Multiplayer**, pick our server or add a friend's with their invite link,
then create an account with an invite code and sign in ([joining a server](docs/launcher.md#join-another-server)).

| Dartz and 33 more opponents at Kaiba Corporation                                | Build your deck                                                                            |
| ------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| ![Dartz chosen in Kaiba Corporation's list of opponents](screenshots/dartz.png) | ![Elemental Hero Shining Flare Wingman selected in the deck editor](screenshots/decks.png) |

Antivirus warning? [Check the download and what to allow](docs/antivirus.md). Something else wrong?
[Troubleshooting](docs/launcher.md#troubleshooting).

## Host a server

- **For friends, from the launcher:** turn on **Open to friends** under Singleplayer's Your own server, like Open to LAN,
  and send each friend an invite link ([hosting guide](docs/launcher.md#host-friends)).
- **On a Linux VPS:** [one-time setup](docs/deployment.md), or [Docker Compose with HTTPS](docs/docker.md).
- **From a terminal:** the Scripts edition ([terminal setup](docs/scripts.md#host-friends),
  [commands](docs/guide.md)).

## What's next

The next release, **v0.2.0**, is planned in one issue:
[the v0.2.0 plan](https://github.com/usersina/yo3-revival/issues/111): one place to manage your own server and hosted
ones, and the end of the beta. Everything else planned (tag duels between players, card tags with your own ace monster
and trump card, Riding Duels with Speed Counters, presents between players…) is in the [backlog](https://github.com/usersina/yo3-revival/issues/138). What works today, and how it was checked: [features](docs/features.md).

## Support the project

Revival is free, and nothing in it is for sale. It's made in spare time, and some of what it needs costs money: a year
of hosting for the official server, Windows code signing, and the time to build v0.2.0
([what support pays for](https://github.com/usersina/yo3-revival/issues/110)).

<p>
  <a href="https://donatr.ee/usersina/"><img alt="Donate on donatr.ee" src="https://img.shields.io/badge/%E2%9D%A4%20Donate%20on%20donatr.ee-ff69b4?style=for-the-badge"></a>
</p>

Report what breaks, and say hello in [Discussions](https://github.com/usersina/yo3-revival/discussions).

## Help

- **Something wrong?** In Desktop, **Help → Report a problem** saves or sends a report with your logs
  ([how](docs/launcher.md#logs-and-support)), then [open an issue](https://github.com/usersina/yo3-revival/issues/new/choose).
- **Questions and ideas:** [Discussions](https://github.com/usersina/yo3-revival/discussions).
- **Guides:** [playing](docs/playing.md), [the launcher](docs/launcher.md),
  [troubleshooting](docs/launcher.md#troubleshooting), [all documentation](docs/README.md).
- **What works today:** [features and limits](docs/playing.md#features-and-limitations), and
  [their status](docs/features.md).

## For developers

The server is written in Rust, reverse-engineered from the game client, and runs duels on
[EDOPro](https://github.com/edo9300/edopro)'s rules engine. Start with [the docs](docs/README.md) and
[AGENTS.md](https://github.com/usersina/yo3-revival/blob/main/AGENTS.md).

## License

[MIT](LICENSE) · [Project and credits](docs/about.md) · [Code signing policy](docs/code-signing.md). Unaffiliated with
Konami.
