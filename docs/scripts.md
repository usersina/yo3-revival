# Scripts edition

Choose **Scripts** if you want terminal commands without the Desktop app. It includes the same server, rules engine,
connection helper and DLL. Account/profile setup and updates are manual. For a Play button and log export,
use [Desktop](launcher.md).

You still need the original **Yu-Gi-Oh! ONLINE 3 v1.153** installation. Windows builds support **64-bit Windows 10/11**;
**Windows 7 is not supported** (Desktop [can run there](launcher.md#windows-7); Scripts was not tried). Linux needs Wine for the game
and **glibc 2.35 or newer** (Ubuntu 22.04, Debian 12, Linux Mint 21, Fedora 36 or later; `ldd --version` prints yours).
No Rust or other installation is needed for a release bundle.

[Download Scripts for your system](https://github.com/usersina/yo3-revival/releases/latest) and extract the entire
archive. Keep every file together in `yo3-revival-scripts/`. Open a terminal in that folder.

- [Scripts edition](#scripts-edition)
  - [Play on your own PC](#play-on-your-own-pc)
    - [Windows](#windows)
    - [Linux](#linux)
  - [Join a friend's server](#join-a-friends-server)
  - [Password setup and recovery](#password-setup-and-recovery)
  - [Host friends](#host-friends)
  - [Options and logs](#options-and-logs)
  - [When something fails](#when-something-fails)
  - [Updates](#updates)

## Play on your own PC

If you plan to host friends, use [Host friends](#host-friends) instead so their address is included in your initial
server identity. The commands below create a local-only setup. Run initialization and account creation **once**;
later, just run the start-server and play commands. Keep `data/` and your private profile/certificate.

### Windows

Use **Command Prompt** in the extracted folder. Adjust the game path if installed elsewhere.

```bat
yo3-server.exe init-auth localhost 127.0.0.1
yo3-server.exe add-account Duelist
yo3-server.exe profile Duelist client.json --advertise localhost
copy data\server.crt server.crt
start-server.cmd --bind 127.0.0.1 --game-dir "C:\Program Files (x86)\Konami\Yu-Gi-Oh! ONLINE 3"
```

Leave that window open. In a **second Command Prompt** in the same folder:

```bat
play.cmd --profile "%CD%\client.json" --game-dir "C:\Program Files (x86)\Konami\Yu-Gi-Oh! ONLINE 3"
```

### Linux

Adjust the game path if you use a different Wine prefix or installation location.

```bash
./yo3-server init-auth localhost 127.0.0.1
./yo3-server add-account Duelist
./yo3-server profile Duelist client.json --advertise localhost
cp data/server.crt server.crt
./start-server.sh --bind 127.0.0.1 --game-dir "$HOME/.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3"
```

Leave that terminal open. In a **second terminal** in the same folder:

```bash
./play.sh --profile "$PWD/client.json" --game-dir "$HOME/.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3"
```

Keep the play terminal open too; **Ctrl+C** closes the game and its authenticated session, including during startup.
In the game, choose **ONLINE** and select your player. The required mod skips the unused original login form and
prepares your first deck automatically. [Start your first duel](playing.md#your-first-duel).

## Join a friend's server

Ask the host for the server's **invite link** (`yo3revival://server?…`, it carries the address and the server's
identity) and an **invite code**. Make your account once, in the extracted folder, with the link in quotes:

Windows, in Command Prompt:

```bat
play.cmd --register "yo3revival://server?address=..." YourUserID --profile "%CD%\client.json"
```

Linux:

```bash
./play.sh --register "yo3revival://server?address=..." YourUserID --profile "$PWD/client.json"
```

It asks for the invite code, a password (8 to 16 letters or digits, twice; what you type isn't shown) and whether you
accept the server's rules, then prints your **recovery code**: keep it, it resets a forgotten password. It also signs
you in and writes `client.json`. That file holds no password or key: your sign-in stays in the system's credential
store (Windows Credential Manager, the Secret Service on Linux). If you already have an account, sign in instead:

```bash
./play.sh --sign-in "yo3revival://server?address=..." YourUserID --profile "$PWD/client.json"
```

Then play with that profile, as often as you like:

```bat
play.cmd --profile "%CD%\client.json" --game-dir "C:\Games\Yu-Gi-Oh! ONLINE 3"
```

```bash
./play.sh --profile "$PWD/client.json" --game-dir "/absolute/path/Yu-Gi-Oh! ONLINE 3"
```

Without a saved sign-in (no credential store on this PC, or you used **Delete Login Data** in the game), the game shows
its own login form: type your User ID and password there, and tick **Save Password** to stay signed in. A host who
gave you an address instead of a link also gives you the identity: `--sign-in ADDRESS USER --identity HEX`.

Use absolute paths. Linux users can add `--wine-prefix "/absolute/path/private-prefix"`.
**A second game on the same PC** (**Since v0.1.5 (2026-11-20)**): run `play` again with another account's profile. Give it
`--data-key NAME` (the account's User ID) so its saved settings, decks and duel logs have a folder of their own, and on
Linux its own copy of the Wine prefix (`--wine-prefix`; Wine allows one X display per prefix). Desktop's
[Play as another account](launcher.md#several-games-at-once) does both for you. The server may cap games per PC and
treats accounts on one PC or network as [linked](hosting.md#linked-accounts-and-fair-play); a Scripts game sends no install
id, so only its address links it.
Do not edit `yo3.ini` or the game executable; the connection DLL supplies the private endpoints. A key profile from an
older host (`client.json` with `server.crt`) still plays the same way.

## Password setup and recovery

If the host made your account, they give you a one-time setup code instead of a password. The same command also
accepts your saved recovery code or a moderator's reset code. It asks for the code and a new password twice;
neither is echoed in a terminal. No game folder or Desktop app is needed:

```bash
./yo3-launcher --recover "yo3revival://server?address=..." YourUserID --profile "$PWD/client.json"
```

On Windows use `yo3-launcher.exe` in Command Prompt. Use the host's real invite link (from `yo3-server share`).
Save the recovery code printed after first setup or use of a recovery code. Then play with the saved profile as
usual. An expired, used or replaced setup/reset code needs a new one from the host; retrying issuance does not
reactivate it. If a response is lost after setting the password, try `--sign-in` with your chosen password before
trying recovery again. Never put passwords or codes in arguments or shell history.

## Host friends

You need your own original game installation too, because the server reads its card/deck data.
Choose an address your friends can reach, such as your LAN/VPN IP or public hostname. Replace **192.168.1.50** below
with that address. Make the identity with the server stopped.

Windows, in Command Prompt in the extracted folder:

```bat
yo3-server.exe init-auth localhost 127.0.0.1 192.168.1.50
start-server.cmd --game-dir "C:\Program Files (x86)\Konami\Yu-Gi-Oh! ONLINE 3"
```

Linux:

```bash
./yo3-server init-auth localhost 127.0.0.1 192.168.1.50
./start-server.sh --game-dir "$HOME/.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3"
```

Then, in another terminal (the server may keep running), print what to send each friend:

```bash
./yo3-server --advertise 192.168.1.50 share --invite
```

It prints the server's address, its identity, the **invite link**, an **invite code** for one sign-up that works for
a week, and the **invite link for one friend** that carries that code (`yo3-server.exe` on Windows). Send a friend the
link for one friend: it is all they need. Each friend needs their own (run it again, or `invite --uses N` for a code
several can use, sent beside the plain link). Friends with the Desktop launcher paste the link under Multiplayer →
**⋯** → Add a server and
create their account there; friends with Scripts use [`--register`](#join-a-friends-server). Nobody needs a file from
you, and there is no account key to hand out. Who can make an account is the `registration`
[live setting](guide.md#live-settings) ([accounts](authentication.md#setting-up-a-server)). To play on it yourself,
make your own account the same way, with a link for this PC (`./yo3-server --advertise localhost share --invite`).

The scripts listen on **all interfaces (`0.0.0.0`)** by default. Friends need access to **TCP 7443** through the host's
firewall and any router/VPN. The scripts do not configure these. The internal HTTP/admin port stays on loopback;
do not forward it. [Network details](guide.md#network-settings) and [existing-data upgrades](launcher.md#your-data-and-upgrades)
cover advanced setups.

## Options and logs

`start-server` forwards server options; explicit `--bind`, `--data-dir` and `--log-dir` values override its defaults.
Paths passed to that script are relative to the extracted bundle. `play` preserves your terminal's working directory,
so absolute profile/game paths avoid ambiguity. Arguments containing spaces must be quoted.

Use `yo3-server.exe --help` on Windows or `./yo3-server --help` on Linux for every server option, including
`--duel-check`. Use `play.cmd --help` or `./play.sh --help` for game-launch options. Add `--resolution 1440x1080`
(or `--resolution auto`) to `play` to draw the game larger and sharp: [higher resolution](guide.md#higher-resolution).
[Account commands and advanced configuration](guide.md) are in the command-line reference.

Server logs default to `logs/`, with bounded diagnostic sessions under `logs/sessions/`. Game-helper sessions default
to `logs/sessions/` **beside the profile**, or the path supplied through `--diagnostics-dir`. Server packet logs may
contain player/chat/deck data. Game output, mod diagnostics, decoded server packets and engine stderr are captured
automatically. `--no-packet-log` disables the separate raw packet files, while decoded traces remain in session logs.
Desktop's [export dialog](launcher.md#logs-and-support) offers optional personal-data filtering for its indexed
sessions; manually shared Scripts logs should be reviewed before sharing. [Duel diagnostics](development.md#duel-diagnostics)
explains the optional `--duel-check` flag and replay tools.

When a game's connection breaks or it exits with an error, `play` sends that game's session log to the server it played
on, before signing out, and writes the report ID in the log (`Problem report R-XXXX-XXXX sent to HOST:PORT`): quote it in a bug
report instead of attaching the log ([problem reports](launcher.md#problem-reports)). Passwords, keys and tokens are
never in it. `play --no-problem-reports`, or an empty `problem-reports.off` file beside the profile (which also covers a
game opened without `play`), turns it off.

## When something fails

- **Missing helper or DLL:** restore the complete matching Scripts bundle, including `yo3-auth-launch.exe` and
  `yo3-auth.dll`. Check security software's protection history if a file disappeared; verify the official download
  before restoring it. For a verified false positive, allow the affected file or exclude only the extracted
  `yo3-revival-scripts/` folder. [Antivirus help and DLL locations](antivirus.md).
  Do not delete helpers or combine files from different releases.
- **Game folder rejected:** choose the complete installation with `yo3.exe`, `yo3.idx` and `package/`.
  The executable must have the supported **v1.153** hook layout. Revival is not the original game installer.
- **Missing `d3dx9_40.dll`, `MSVCR90.dll`, `MSVCP90.dll` or runtime manifest failure:** follow
  [original game runtime repair](guide.md#original-game-runtimes), then retry. The checker does not start the game.
- **Cannot load host game data / no cards:** fix the host's `--game-dir`. Current builds refuse hosting with
  missing, corrupt or unusable card/deck data. Keep existing accounts, decks and identity files.
- **Connection mod did not initialize:** keep the `stage=...`, `windows_error=...` and any process exit code from
  the terminal/session log. These identify the failed startup step; EOF by itself does not establish the cause.
- **Already initialized / profile already exists:** reuse the existing `data/` and profile. These setup commands
  deliberately refuse to overwrite them. Do not delete account data just to rerun initialization.
- **Connection refused or timed out:** check the profile address/port and whether the host is running and reachable.
- **Wrong User ID or password:** sign in again with `--sign-in`; a forgotten password takes the recovery code or a reset code from the host
  through `--recover` ([setup and recovery](#password-setup-and-recovery)).
- **TLS or account refused:** use the profile made for this host (and, for a key profile, its adjacent certificate). Confirm
  unexpected identity changes with the host; certificate checks cannot be bypassed. Check both PCs' clocks: a
  certificate is only accepted within its validity, and a new one starts just 5 minutes before it was made.
- **Duels end immediately:** restore the complete `engine/` directory and the `yo3-engine` program beside
  `yo3-server`, and inspect the server's **DUELS WON'T WORK** message.
- **Need help:** keep the exact terminal error, application version and relevant session logs. Review them before
  sharing; do not send private profiles, account keys, passwords, databases or server keys.

Windows scripts pause on errors so a double-clicked window stays readable, and preserve the program's error code.
For more, see [general troubleshooting](launcher.md#troubleshooting).

## Updates

Scripts do not install updates automatically. Download the new Scripts archive and extract it into a **separate
folder first**. Stop the old server/game, back up and carry over your `data/`, private profiles and certificates.
Keep players' local `Documents/Yu-Gi-Oh! ONLINE 3` folders too. Read [backup and upgrade details](launcher.md#your-data-and-upgrades)
before restoring an older setup.

The archive filename includes the version; the inner directory is always `yo3-revival-scripts/`. This stable name
does not make it safe to overwrite a running server. [Desktop](launcher.md#application-updates) can download and
install a complete verified update after confirmation. Both editions share the same authenticated protocol and data format.

If a multiplayer server requires a newer release, replace the complete Scripts bundle with that release before
joining again. The original game files stay in place; keep your private data and profiles. Servers require launchers
at least as new as their own release.
