# About YO3 Revival

YO3 Revival is a private server and connection app for the retired **Yu-Gi-Oh! ONLINE 3 (Duel Accelerator)**.
Play on your own computer, join a friend's server, or join the project's own server, listed in Desktop's Multiplayer tab.

It preserves the game as Konami left it and goes past it: cards printed after the game closed in 2012
([adding cards](added-cards.md)), the cards' [anime versions](anime-cards.md), and features of our own such as Destiny
Draw and the Championship, all in the original client.

The server is written in Rust and reverse-engineered from the original client. Duels use EDOPro's core, built
into the `yo3-engine` program. The [playing guide](playing.md#features-and-limitations) describes what works;
the [release plan](https://github.com/usersina/yo3-revival/issues?q=is%3Aissue%20is%3Aopen%20label%3Aepic) on GitHub records the remaining work. This is a beta, so expect bugs.

## Game ownership and credits

This is a non-commercial fan preservation project, **not affiliated with or endorsed by Konami**.
Yu-Gi-Oh!, Yu-Gi-Oh! ONLINE 3, the game client, cards and artwork belong to their respective owners.
Bring your own supported installation: Revival does not distribute the original game.

The repository contains this project's code, documentation and screenshots. It does not include game archives,
Konami data files, decompiled code or packet logs. The one exception is a folder of 3D character models reworked from the game's,
for now Dartz's: [`crates/yo3-data/assets/konami-based`](https://github.com/usersina/yo3-revival/blob/main/crates/yo3-data/assets/konami-based/README.md). Screenshots under `screenshots/` show the original game and our
own Desktop app; they do not provide the underlying game assets. The server reads game data from your installation.

Dartz's hair, clothes, disk and jewellery are adapted from ["Dartz" by czeak6464](https://sketchfab.com/3d-models/dartz-393c67a4de29412ca9b094e97575ff52)
([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)), reshaped, repainted and rigged for the game.
Those models have [a license of their own](https://github.com/usersina/yo3-revival/blob/main/crates/yo3-data/assets/konami-based/LICENSE.md), in `licenses/characters/` inside each bundle.

Release bundles also carry other people's open-source work, including EDOPro's core (in `yo3-engine`, AGPL-3.0),
Lua and ProjectIgnis' card scripts and database. Their notices are included in `THIRD-PARTY.md`, `licenses/` and `engine/THIRD-PARTY.md`
inside each bundle.

## License

[MIT](../LICENSE) covers this project's own code and documentation. It does not cover Konami's game or its content, or the
character models based on it (their own license, above), or replace the licenses of bundled third-party components. The rules engine program, `yo3-engine`
(`crates/yo3-engine`), links EDOPro's core and is therefore distributed under the core's AGPL-3.0-or-later; the server
only starts it as a separate program.

## Help and support

Read [troubleshooting](launcher.md#troubleshooting), then [open an issue](https://github.com/usersina/yo3-revival/issues/new/choose)
with the steps and a diagnostic report if needed. Questions, ideas and servers to join go in the
[discussions](https://github.com/usersina/yo3-revival/discussions). [Contributors start here](development.md).

YO3 Revival is free, and nothing in the game is for sale. To support the work (the time it takes and the server):
[donatr.ee](https://donatr.ee/usersina/), or BTC `bc1qawq699ewyq0vgyux6nmyyx29r4vhj573l77elj`. The launcher's footer
has the same under **Support**.
