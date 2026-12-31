# Hosting a server

For the separate React dashboard and container deployment, use [Docker Compose and HTTPS](docker.md).
That option (v0.1.0) supports public HTTPS staff sign-in with a password and an authenticator code (staff MFA, since v0.1.4; see
[Staff sign-in with an authenticator](#staff-sign-in-with-an-authenticator)). This page
covers the server bundle and its existing private HTML panel.

How to run `yo3-server` as an always-on service on a Linux server (a VPS, or a spare PC) from the **server bundle**,
and how to look after it: the admin panel through an SSH tunnel, backups on and off the machine, monitoring and
alerts, and updates (#36, #37). The server bundle ships with each release; Desktop and Scripts host from a PC instead
([Desktop](launcher.md), [Scripts](scripts.md#host-friends)).

The guide doesn't name a provider. Replace the placeholders with your own values:

| Placeholder | What it is |
| --- | --- |
| `<server-address>` | The address players and you reach the server at: a domain name such as `play.example.org`, or its IP |
| `<server-ip>` | The server's public IP address |
| `<admin>` | Your own login on the server, for SSH |

- [Hosting a server](#hosting-a-server)
  - [What you need](#what-you-need)
  - [The server bundle](#the-server-bundle)
  - [Set up a fresh server](#set-up-a-fresh-server)
  - [The admin panel through an SSH tunnel](#the-admin-panel-through-an-ssh-tunnel)
  - [Staff sign-in with an authenticator](#staff-sign-in-with-an-authenticator)
  - [Admin commands on the server](#admin-commands-on-the-server)
  - [Backups](#backups)
  - [Monitoring and alerts](#monitoring-and-alerts)
  - [Logs and privacy](#logs-and-privacy)
  - [Updates](#updates)

## What you need

- **A 64-bit (x86-64) Linux server with systemd**: Debian 12, Ubuntu 22.04 or newer, or
  another with glibc 2.35 or newer (up to v0.1.75 the server needed 2.39: Ubuntu 24.04). A 4 GB, 2–4 vCPU server
  covers twice the beta's expected peak of 50 players and 15 duels ([capacity](development.md#capacity-r7-27)).
  About 2 GB of disk for the bundle, the game data and backups.
- **Your own copy of the game's data:** `package/data002.ypk` and `yo3.idx` from an installed Yu-Gi-Oh! ONLINE 3
  v1.153. The server reads its cards, decks and banlists from them. They are Konami's files: they are never in the
  repository or a release, and you copy them from your own installation.
- **SSH access** to the server, with a user that may use `sudo`.

Only the game's TLS port (7443) is open to the internet. The admin panel and the admin API stay on the server's
loopback address; you reach them through SSH.

## The server bundle

`yo3-revival-server-VERSION-linux-x86_64.tar.gz` extracts to `yo3-revival-server/`:

| File | What it is |
| --- | --- |
| `yo3-server` | The server; `yo3-server --help` lists its options and admin commands |
| `yo3-engine`, `engine/` | The rules engine, the card scripts it can load (about 5,700: no Rush Duel, Speed Duel, Skill or unmapped anime scripts) and its database (`engine/THIRD-PARTY.md` says whose they are) |
| `server.toml.example` | The [server file](guide.md#the-server-file) for this layout |
| `systemd/yo3-server.service` | The service |
| `systemd/yo3-monitor.service`, `.timer`, `yo3-monitor.sh`, `alerts.env.example` | The [monitor and its alerts](#monitoring-and-alerts) |
| `systemd/yo3-offsite-backup.service`, `.timer`, `yo3-offsite-backup.sh`, `offsite.env.example` | The [off-machine backup](#off-machine-backups) |
| `README.md`, `docs/` | This guide and the others |

It has no launcher, no connection DLL and no game files: players use the Desktop or Scripts edition.

## Set up a fresh server

The paths below are the ones the unit and the example file use: the bundle in `/opt/yo3-revival`, the game's data in
`/opt/yo3-game`, the configuration in `/etc/yo3`, the server's data in `/var/lib/yo3` and its logs in
`/var/log/yo3`.

1. **A user for the server, and the folders.** The server never runs as root.

   ```bash
   sudo useradd --system --home-dir /var/lib/yo3 --shell /usr/sbin/nologin yo3
   sudo install -d -o yo3 -g yo3 -m 0700 /var/lib/yo3 /var/log/yo3
   sudo install -d -m 0755 /etc/yo3 /opt/yo3-game/package
   ```

2. **The bundle**, from the release page, into `/opt/yo3-revival` (owned by root: the server can't change itself):

   ```bash
   sudo tar -xzf yo3-revival-server-VERSION-linux-x86_64.tar.gz -C /opt
   sudo mv /opt/yo3-revival-server /opt/yo3-revival
   ```

3. **The game's data**, copied from your own installation (from your PC: `scp`, then move them into place):

   ```bash
   scp "Yu-Gi-Oh! ONLINE 3/package/data002.ypk" "Yu-Gi-Oh! ONLINE 3/yo3.idx" <admin>@<server-address>:
   sudo install -m 0644 data002.ypk /opt/yo3-game/package/
   sudo install -m 0644 yo3.idx /opt/yo3-game/
   ```

4. **The server file.** Copy the example and put your address in `advertise`:

   ```bash
   sudo cp /opt/yo3-revival/server.toml.example /etc/yo3/server.toml
   sudoedit /etc/yo3/server.toml
   ```

5. **The server's identity**, once, with every name players will use (the domain and the IP):

   ```bash
   sudo -u yo3 /opt/yo3-revival/yo3-server --config /etc/yo3/server.toml init-auth <server-address> <server-ip>
   ```

   It writes `server.crt` and `server.key` into `/var/lib/yo3`. Players' launchers pin this identity: keep
   `server.key` (it is in the [off-machine backup](#off-machine-backups)) and never run `init-auth` again on a server
   players already use.

6. **The service:**

   ```bash
   sudo cp /opt/yo3-revival/systemd/yo3-server.service /etc/systemd/system/
   sudo systemctl daemon-reload
   sudo systemctl enable --now yo3-server
   systemctl status yo3-server        # active (running)
   journalctl -u yo3-server -f        # its log; Ctrl+C to leave
   ```

   The unit runs the server as `yo3` with a read-only system (`ProtectSystem=strict`): it may write only its data and
   log folders. It restarts the server if it fails. `systemctl stop yo3-server` stops it gracefully, as
   `yo3-server stop` does: no new logins, duels between players end as draws, and a last backup.

7. **The firewall:** SSH and the game's port only. With `ufw`:

   ```bash
   sudo ufw allow OpenSSH
   sudo ufw allow 7443/tcp
   sudo ufw enable
   ```

   With `firewalld`: `sudo firewall-cmd --permanent --add-port=7443/tcp && sudo firewall-cmd --reload`. Many
   providers also have a firewall in their control panel: allow the same there. Never open the HTTP port (8080):
   it serves the admin panel and API, on loopback only.

8. **Your admin account**, a password account with the admin role:

   ```bash
   sudo -u yo3 /opt/yo3-revival/yo3-server --config /etc/yo3/server.toml add-user <your-user-id>
   ```

   `add-user` prints a one-time setup code, valid for 24 hours. On your own computer, add the server in Desktop
   and use **Forgot password** with your User ID and that code to choose a password. Save the recovery code it
   gives you. Terminal-only users can use `yo3-launcher --recover LINK USER --profile client.json` instead
   ([Scripts](scripts.md#password-setup-and-recovery)); the host’s `share` command prints LINK. No game files are needed
   for that command. Complete setup **before** assigning a staff role:

   ```bash
   sudo -u yo3 /opt/yo3-revival/yo3-server --config /etc/yo3/server.toml set-role <your-user-id> admin
   ```

   Sign in to the panel with the password you chose. Moderators get `set-role USER moderator`.
   Role changes invalidate outstanding setup/reset codes; an account awaiting its first password cannot be promoted.

9. **Players** sign up in the launcher with an invite code (`registration` is `invite` by default). Make codes in the
   panel's **Invites and codes**, or with `invite --uses 5 --days 7`.

## The admin panel through an SSH tunnel

The existing HTML panel is served on the loopback HTTP port (D7). The separate
[React dashboard](dashboard.md) now supports public HTTPS through [nginx/Compose](docker.md), with an authenticator
required of staff. It does not expose this panel or the host-token CLI API. To use the existing private panel from your
own PC, open a tunnel to the server and leave it open while you use the panel:

```bash
ssh -N -L 8080:localhost:8080 <admin>@<server-address>
```

Then open **<http://localhost:8080/panel/>** in your browser and sign in with your admin or moderator account. Close
the tunnel with Ctrl+C when you are done. On Windows the same `ssh` command works in PowerShell or Command Prompt
(Windows 10 and 11 have OpenSSH); PuTTY calls it Connection → SSH → Tunnels, source port 8080, destination
`localhost:8080`.

- **The newer dashboard, the same way:** add `dashboard_port = 7480` to `server.toml`, restart, and forward that port instead:
  `ssh -N -L 7480:localhost:7480 …`, then open `http://localhost:7480/`. The bundle has its pages (unreleased).
- **Port 8080 is busy on your PC:** forward another local port, `ssh -N -L 18080:localhost:8080 …`, and open
  `http://localhost:18080/panel/`.
- **A server on your own PC** (a spare machine at home): no tunnel; open `http://localhost:8080/panel/` there.
- The panel refuses any address but `localhost`, `127.0.0.1` and `[::1]`: open it through the tunnel, not by the
  server's name.

[The admin panel](guide.md#the-admin-panel) lists its pages and what a moderator may do. An admin gives a player cards
no pack hands out, another artwork of a card or a deck recipe from the player's account page (**Give cards**, **Give
deck recipe**): pick the player, then the card by its name or Konami id, or the deck by its title. The player gets a D-Mail
from "Host" saying what they got, and the game shows the cards with their pictures, like an opened pack, the next time
they come back to the map. A recipe with its cards comes the same way; a recipe alone shows at their next login or
after their next duel.

## Staff sign-in with an authenticator

The React dashboard (public HTTPS, see [Docker Compose](docker.md)) needs **two steps** from every admin and moderator:
the account's password, then a six-digit code from an authenticator app (Aegis, 2FAS, Google Authenticator, 1Password…).

1. **Enroll.** Sign in with the password. An account with no authenticator reaches only a setup screen: scan the QR code
   (or type the key), enter the code the app shows, and save the ten **recovery codes** it displays once, somewhere
   other than the phone. The setup session lasts 20 minutes and can do nothing else. Enroll a new staff account
   straight after `set-role`: until it does, anyone who knows its password could enroll first, and the audit log
   (`staff-mfa-enrolled`) would show it.
2. **Sign in.** Password, then the code (or a recovery code; each works once). The browser is then trusted for 30
   days: signing in there again takes the password alone. A session stays open while you use it and ends after 4 idle
   hours (or 30 days); restarting or updating the server keeps it. Changing a role, replacing the authenticator, new
   recovery codes and downloading a backup ask for a fresh code if the last one is older than five minutes.
3. **Look after it.** *Settings → Two-step sign-in* shows the state, makes new recovery codes, replaces the
   authenticator and signs the account out everywhere, which also forgets every trusted browser (do it after losing a
   laptop). A password change or reset does the same.
4. **A lost phone and lost recovery codes** are fixed on the server, never on the web:

   ```bash
   yo3-server staff-mfa-reset USER    # works while the server runs; audited as staff-mfa-reset
   ```

   It removes USER's authenticator and recovery codes and ends their sessions; they sign in with their password and
   enroll again. A forgotten password is `reset-code USER`, as before.
5. **Back up `data/staff-mfa.key`** with your other secrets (it is in the data folder, mode 0600, and not in `server.db`
   backups). It seals the authenticator seeds; without it every enrolled account needs `staff-mfa-reset`.
   `data/model-provider.key` likewise seals the language-model provider's API token, if one is set
   ([NPC minds](npc-minds.md#the-api-key)); without it the token must be set again.

**The local boundary stays.** `staff-mfa-reset`, the admin API with its host token (`data/admin.json`) and this HTML panel
are reachable only on the server's loopback port: the dashboard and nginx never proxy them, and no staff session, even
an admin's, can run them. This HTML panel asks for the authenticator code too when the account has one. A server that
is not yet ready for this can start with `--staff-mfa optional` (`staff_mfa = "optional"` in `server.toml`, or
`YO3_STAFF_MFA=optional` for Compose) while staff enroll: accounts that have enrolled always need their code, the rest
keep a password-only session. Remove it afterwards. Backups are not downloadable through the public dashboard unless the
server runs with `--dashboard-public-backups` behind a proxy that forwards them; then an admin needs a code checked in the
last five minutes and every download is audited. The shipped nginx configuration refuses downloads whatever the flag (404), so with Compose a backup is copied on the host. More: [Staff MFA and recovery](dashboard.md#staff-mfa-and-recovery).

## Admin commands on the server

Every admin command works on the running server through its admin API, as the panel does. Run them as the `yo3`
user, with the server file, so they find the server's data folder:

```bash
alias yo3='sudo -u yo3 /opt/yo3-revival/yo3-server --config /etc/yo3/server.toml'
yo3 accounts
yo3 --by <your-user-id> ban Someone --reason "cheating" --days 7
yo3 maintenance --in 15 --message "Updating, back in 20 minutes"
yo3 audit --limit 20
yo3 give-bp Someone 500 --request-id <the-id-printed-by-the-first-try>  # only to retry that exact grant after a lost answer
yo3 delete-account Someone --yes      # a player asked for their account to go: everything kept for it, for good
yo3 delete-player Someone --yes       # one player only; the account keeps its other players (never its last one)
```

Give BP prints a retry ID before sending. Reuse it with the same target and amount after an uncertain answer;
changing the audit name (`--by`) does not permit a second grant. Details: [account commands](guide.md#account-commands).

### Linked accounts and fair play

**Since v0.1.5 (2026-11-20).** The launcher can run several games ([Play as another account](launcher.md#several-games-at-once)), so the
server needs a way to keep one person's accounts from earning from each other. It remembers, for each account, the devices
and addresses it was seen on: the launcher sends a random install id with its sign-ins (the server keeps only a digest of
it), and the address a sign-in and a game connection came from is noted too (devices for 90 days, addresses for 14). Two
accounts that share one are **linked**, and with `linked-accounts` at `fair` (the default):

- a **duel between them is played** but pays no BP and counts no record, rating or title, and both players are told in the
  chat; duels against NPCs and against other players are unchanged;
- they **can't trade or rent to each other**: the invitation is refused with a note in the inviter's chat. (Holding them for
  staff review was the other option; refusing is the safer one, and there is no review queue to forget.);
- **staff see them** on the account's page in the dashboard (**Linked accounts**, with what they share) and in the admin API's account view (`linked`).

`yo3 set linked-accounts off` treats them as strangers (a household that plays together on one network may want that).
An address that more than eight accounts were seen at is taken for a gateway or a proxy and links nobody; devices still do.

`games-per-device` (default **1**) caps the games one install runs at once, counting open game connections; admins and
moderators are exempt. With 1 nothing changes for players until a host raises it: a second game from the same PC is
refused at its sign-in ("This server lets one PC run 1 game at once…"). Raise it (`yo3 set games-per-device 2`) to let
friends who share a PC play together.

This is fair play among friends, not anti-cheat: the install id is the launcher's to send, an address can change, and a
player who wants two unrelated accounts to earn from each other can get around either. Players on the Scripts launcher
send no install id, so only their address links them.

### Clean game

`yo3 set clean-game on` makes the launcher refuse to start the game on this server while another program's `.dll` or `.asi`
is in the game folder, a Winsock provider isn't Microsoft's, or a network function is detoured, with no **Continue
anyway** ([the dialog](launcher.md#other-programs-inside-the-game)). The setting is in the server's status, which the
launcher reads before PLAY (and the helper reads again when it starts, so Scripts' `play` stops too). It is a tidiness
policy for friends' games, **not anti-cheat**: the check runs on the player's PC, which can hide anything from it, and a
game opened [directly](launcher.md#open-the-game-directly) isn't held. Use it when stray mods have been breaking players'
connections, and say so to your players: they are asked to remove files from their own game folder.

### The Championship

`yo3 create-championship NAME --entry-close TIME --start TIME` schedules the map's Tournament tile
([guide](guide.md#the-championship-the-maps-tournament-tile), or the dashboard's **Championship** page): players enter by
opening the tile while entries are open, and at the start the server draws up to 16 of them and plays a single-day
knockout. Tell your players the day, the entry window and the minimum number of duels (`--min-duels`); give the server
time to be running at the start (a Championship the server missed by more than an hour is cancelled). BP prizes are optional.

### Player reports, banlists and the shop's prices

- **Reports.** Players report each other in the game's chat (`/p Server report PLAYER reason`;
  [playing guide](playing.md#chat-commands)). The dashboard's **Reports** page lists them, newest first, with links to
  the players' accounts. A moderator or admin marks one handled or dismissed, with a note. `yo3 reports`,
  `yo3 --by <your-user-id> handle-report 3 --note "warned"` and `--dismiss` do the same, and each change is audited.
  A player can send `report-limit` (5) an hour; `yo3 set report-limit 0` turns reports off. The reported player is
  never told. Reports live in the server's database, so they are in its backups, and go when their account is deleted.
- **Banlists.** `login-regulation` is the banlist everyone logs in with until they choose their own with `/p Server
  banlist NAME`: [Revival Season](banlist.md), the project's own, unless you set another (`yo3 set login-regulation "Season 16"`). Auto Duel only pairs players on the same list. An account's page shows its list, and any staff may set
  it (`yo3 set-banlist Someone unlimited`, or `default`); it applies at the player's next login.
- **Anime card versions.** `yo3 set anime-effects on` (a [live setting](guide.md#live-settings), off by default, at the
  next duel) makes NPC and player duels play 421 cards by their anime effects, the others as the game has them, and the
  game show them as the anime cards (the [card profile](anime-cards.md#the-card-profile): the server's `/web/card-profile`, which
  each game fetches once at start, so **a change needs the players to restart their games** (Desktop offers RESTART THE GAME while a game runs the old cards, and until they do
  the server refuses every duel of an open game that loaded another profile, with a chat line saying why; a server restart
  applies the saved setting, and the games that were open must be restarted anyway); `yo3 card-profile FILE` writes the
  file for a check). Artwork is not shipped or hosted: each player gets the pictures through Desktop (Settings → Game → Card pictures:
  downloaded from ProjectIgnis automatically or on their click, or from a zip; [how](anime-cards.md#artwork)). What changes for players: [playing](playing.md#anime-card-versions); the list of cards:
  [anime cards](anime-cards.md).
- **The card groups.** The cards the game never had come in four groups, each a [live setting](guide.md#live-settings):
  `legacy-boosters` and `future-boosters` (the printed ones, of the game's era and of later series),
  `legacy-episodes` and `future-episodes` (the anime-only ones). A new server starts with all four off, the game as it
  closed in 2011; a server from before the groups keeps its printed cards on. `yo3 set legacy-boosters on` adds the
  game's era's printed cards, `future-boosters` those of later series. A group's cards off are Forbidden in every
  banlist and refused at Select Deck with a chat line naming the card and its group, and so are the cards built on them.
  Nothing is deleted: players keep them in their trunks and decks, and turning the group back on restores everything.
  NPC and official decks play stand-ins (the game's own cards) in their place (a few built mostly on them sit out), a
  pack of added cards deals only the cards in play, and with both Boosters groups off Revival Season goes back to its
  limits from before them. As with the anime effects, players see the Forbidden marks after restarting their games
  (Desktop offers RESTART THE GAME). Turning a group off tells you how many players' saved decks hold its cards
  ([how it works](added-cards.md#the-card-switches)). `anime-cards` and `more-cards`, the settings before the groups,
  still work.
- **Destiny Draw.** `yo3 set destiny-draw on` (a [live setting](guide.md#live-settings), off by default, at the next
  duel) lets each player draw one of their cards tagged Destiny, at random, once per duel when they are in danger at their
  Draw Phase: against the computer and between players, not in events or the Ultimate Match. One setting since the release
  after v0.1.63: `destiny-draw-players` is gone, and a server that had it on starts with `destiny-draw` on.
  [Playing](playing.md#destiny-draw).
- **Presents.** Players can send each other cards and BP ([playing](playing.md)), up to 20 cards and 2,000 BP a day
  each, and not between linked accounts. Every present is in `yo3 audit` as `player-present`, with both players' counts before and
  after. `yo3 set presents off` turns them off.
- **Debug duels.** `yo3 set debug-duels on` (a [live setting](guide.md#live-settings), off by default, at the next
  duel) lets admins (the Admin role, or a key account on Desktop's own server) type `!dev` commands in NPC duels: any card
  anywhere, summons, LP, draws, the board as a `--duel-field` line. Such a duel counts for nothing unless
  `debug-duels-count` is on. `yo3 dev WHO COMMAND` does the same from a terminal.
- **Revival rule.** `yo3 set revival-rule ignoring-means-all` (a [live setting](guide.md#live-settings), `official` by
  default, at the next duel) chooses how far revival reaches past "must first be properly Summoned": the official
  ruling, cards that say "ignoring its Summoning conditions" too, or every revival from the Graveyard
  (`graveyard-is-graveyard`). [House rules](rules-privacy.md#house-rules).
- **Face-up Defense summons.** `yo3 set face-up-defense-summons on` (a [live setting](guide.md#live-settings), off by
  default, at the next duel) lets a Normal Summon put the monster in face-up Defense Position, as in the anime: the
  game asks its position. [House rules](rules-privacy.md#house-rules).
- **Prices.** `pack-cost`, `anime-pack-cost` (the Anime Collection, 300 BP), `special-pack-cost` (the Special Packs, 200 BP; `special-packs off` takes them out), `deck-cost`, `trade-cards` and the Rental's `rental-cards`, `rental-bp` and `rental-days`
  are [live settings](guide.md#live-settings), like `yo3 set pack-cost 150`.

A deleted account still sits in the backups until they are replaced: the newest 24 on the server (a day), and the
off-machine copies for as long as they keep them (below). [Moderation](guide.md#moderation-and-maintenance) and [account commands](guide.md#account-commands) list them all.

## Backups

**On the server.** The server copies its database into `/var/lib/yo3/backups/` at start, every hour and at stop, and
keeps the newest 24. The panel's **Backups** page lists them, takes one now, and lets an admin download one; the
dashboard shows the newest one's age. To restore one, stop the server first:

```bash
sudo systemctl stop yo3-server
sudo -u yo3 /opt/yo3-revival/yo3-server --config /etc/yo3/server.toml backups
sudo -u yo3 /opt/yo3-revival/yo3-server --config /etc/yo3/server.toml restore latest
sudo systemctl start yo3-server
```

### Off-machine backups

A server that is lost takes its backups with it, so the bundle has a daily job that copies the newest backup, with
the server's identity (`server.crt`, `server.key`), to storage elsewhere. It uses [restic](https://restic.net)
(encrypted, deduplicated; any object storage it supports, or an SFTP server), or [rclone](https://rclone.org) to copy
the files to any remote rclone supports. Install one of them, then:

```bash
sudo cp /opt/yo3-revival/systemd/offsite.env.example /etc/yo3/offsite.env
sudo chmod 600 /etc/yo3/offsite.env
sudoedit /etc/yo3/offsite.env      # the destination and its credentials
sudo cp /opt/yo3-revival/systemd/yo3-offsite-backup.{service,timer} /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now yo3-offsite-backup.timer
sudo systemctl start yo3-offsite-backup   # once now; journalctl -u yo3-offsite-backup says how it went
```

With restic it keeps 14 daily and 8 weekly copies. Each run that succeeds writes the time to
`/var/lib/yo3-offsite/last-success`, which the monitor checks. A restore is the reverse: `restic restore latest
--target /tmp/restore` (or `rclone copy`), then stop the server, put `server.db` into a new folder under
`/var/lib/yo3/backups/` and `restore` it as above. Rehearse a restore before players depend on the server (#39).

**The keys are not in it.** The job copies the database and the server's identity, never `staff-mfa.key` or
`model-provider.key`: a stolen backup then reveals no authenticator seed or API token. Keep an encrypted copy of both
keys yourself, apart from the backups (a password manager, or `gpg --symmetric`), and update it if a key is ever
replaced. A full recovery on a new host is:

1. Install the bundle and `server.toml`, and restore `server.db` as above (server stopped).
2. Put `server.crt`, `server.key`, `staff-mfa.key` and `model-provider.key` back into `/var/lib/yo3/`, owned by `yo3`
   with mode 0600.
3. Start the server, then sign in to the dashboard as an enrolled staff account **with its existing authenticator**.
   If the code is refused as unreadable, the key is wrong or missing: put the right one back, or `staff-mfa-reset`
   each staff account so they enroll again.

## Monitoring and alerts

The server answers `GET http://localhost:8080/health` on loopback with its state as JSON: status 200 when it is
healthy, 503 when saving fails or the rules engine is missing. The bundle's monitor checks it every minute, with the
disk and the backups, and sends an alert when a problem starts and when it ends:

| Alert | When |
| --- | --- |
| Server down | The health check doesn't answer (systemd restarts a server that failed; this says it stayed down) |
| Saving fails | The server can't save (a full disk, a broken database): logins pause until it can |
| Duels don't work | The rules engine can't start |
| Backup stale | The newest backup is older than 2 hours (`YO3_BACKUP_MAX_AGE`) |
| Off-machine backup stale | The last off-machine copy is older than 26 hours (`YO3_OFFSITE_MAX_AGE`; only once one has run) |
| Disk filling | The data folder's disk is over 90 % full (`YO3_DISK_MAX_PERCENT`) |
| Errors repeat | 5 or more errors in the server's log in 10 minutes (`YO3_ERRORS_MAX`) |

Where alerts go is yours to choose, in `/etc/yo3/alerts.env`: a Discord webhook (`YO3_ALERT_WEBHOOK`), or any
command that takes the message as its argument (`YO3_ALERT_COMMAND`: mail, ntfy, another chat's webhook). With
neither, alerts only go to the journal (`journalctl -u yo3-monitor`).

```bash
sudo cp /opt/yo3-revival/systemd/alerts.env.example /etc/yo3/alerts.env
sudo chmod 600 /etc/yo3/alerts.env
sudoedit /etc/yo3/alerts.env
sudo cp /opt/yo3-revival/systemd/yo3-monitor.{service,timer} /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now yo3-monitor.timer
sudo systemctl start yo3-monitor && journalctl -u yo3-monitor -n 5   # "all clear", or the alerts it sent
```

The monitor runs on the server itself, so it can't report the whole machine going down. Add an **external uptime
check** too: any uptime service's TCP check on `<server-address>:7443`, alerting the same channel.

## Logs and privacy

- The server logs to the journal (`journalctl -u yo3-server`) and keeps session logs in `/var/log/yo3/sessions`,
  pruned by size and age. The journal's own size limit applies (`SystemMaxUse=` in `/etc/systemd/journald.conf`).
- **Packet logs are off** in the example server file (`packet_log = false`): no raw packet files and no packet
  traces (which carry chat lines and names) in the session logs. Turn them on only to investigate a problem, and off
  again after.
- The panel's **Logs** page shows the newest lines since the server started, with credentials masked.
- **Problem reports.** When a player's game breaks (its connection drops, or it closes with an error) their launcher
  sends that game's log here with a report ID, and a player signed in here can send their Report a problem here too
  (**Since v0.1.32 (2026-12-01)**: what they wrote, how to reach them and their recent logs; the player's window says that the
  host reads it). Each one is
  kept in `reports/` in the data folder with the server's own lines about that account from the 15 minutes before.
  `problem-reports [--who WHO]` lists them, `problem-report ID [--out FILE]` shows one; the dashboard's **Problem
  reports** page has both. Kept 30 days (2,000 reports, 256 MB at most); 20 a day per account. `set problem-reports
  off` refuses them. Each game connection's end is now logged with what it carried and its last messages each way.

## Updates

1. Plan a short maintenance, so players see the countdown (panel: **News and maintenance**, or
   `yo3 maintenance --in 10 --message "Updating"`).
2. When it starts, stop the server, replace the bundle and start it again:

   ```bash
   sudo systemctl stop yo3-server
   sudo tar -xzf yo3-revival-server-NEW-linux-x86_64.tar.gz -C /tmp
   sudo rm -rf /opt/yo3-revival.old && sudo mv /opt/yo3-revival /opt/yo3-revival.old
   sudo mv /tmp/yo3-revival-server /opt/yo3-revival
   sudo systemctl start yo3-server
   yo3 maintenance --off
   ```

3. Compare the new bundle's `systemd/` files with yours in `/etc/systemd/system/` and the example server file with
   `/etc/yo3/server.toml`; the changelog says when they change. `/opt/yo3-revival.old` is the way back: the stop took
   a backup first.
