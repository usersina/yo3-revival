#!/usr/bin/env python3
"""Every added card through the real game: decks holding all of them are previewed one by one in Edit Deck's Load Deck,
which reads a deck as Edit Deck and Select Deck do (0x415310). The server's tests never run the game, so a card the game
itself can't hold (#151, #152: rows past its fixed tables) shows only here. Run it before a release that adds cards.

    tools/client/card-sweep.py [--from-row N] [--dir SCRATCH]      about 15 minutes for every card

Needs YO3_INSTANCE (b, c...: a private display and prefix, never the default one), the release builds and the fetched
engine data. Starts a scratch server of its own and stops it (or uses --dir's, with at least the accounts needed).
Exit 1 names each deck whose preview ended the game or didn't show all its cards; the game's log has the rest.
"""
import argparse
import glob
import json
import os
import re
import sqlite3
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VCLIENT = ROOT / 'tools/client/vclient.sh'
SCRATCH = ROOT / 'tools/dev/scratch-server.py'
CURRENT = Path('/tmp/yo3-dev.current')
TOKEN = 0x4000        # never in a deck
EXTRA = 0x40 | 0x2000 | 0x800000 | 0x4000000  # Fusion, Synchro, Xyz, Link
MAIN_SIZE, EXTRA_SIZE = 60, 15
DECKS = 9           # an account's decks: on a PC's first start Edit Deck takes the starter and nine more (0x43FC60)
ROW_X, ROW_Y, ROW_H = 400, 96, 27  # its rows (1024x768)


def decks(cards, types):
    """(main, extra) passcode lists that hold every card but the Tokens once, in row order."""
    cards = [c for c in cards if not types.get(c, 0) & TOKEN]
    main = [c for c in cards if not types.get(c, 0) & EXTRA]
    extra = [c for c in cards if types.get(c, 0) & EXTRA]
    out = []
    while main or extra:
        out.append((main[:MAIN_SIZE], extra[:EXTRA_SIZE]))
        main, extra = main[MAIN_SIZE:], extra[EXTRA_SIZE:]
    return out


def listed(calls):
    """{deck name: row} of the newest Load Deck list in the UI probe's Flash calls (`respond(ID, FILE, ROW, "NAME", HOLDER)`)."""
    rows = {}
    for call in calls:
        m = re.fullmatch(r'respond\(\d+, \d+, (\d+), "([^"]+)", \w+\)', call)
        if m:
            rows[int(m[1])] = m[2]
    return {name: row for row, name in rows.items()}


def previewed(calls):
    """(call id, (main, extra)): the newest deck preview's card counts in the UI probe's Flash calls (`respond(ID, TOTAL,
    kind counts x5)`), or None. A new preview has a new id, so an old one is never taken for it."""
    for i in range(len(calls) - 1, -1, -1):
        m = re.fullmatch(r'respond\((\d+), (\d+), \d+, \d+, \d+, \d+, \d+\)', calls[i])
        if m:
            after = [re.fullmatch(r'respond\(\d+, (\d+), \d+, \d+\)', c) for c in calls[i + 1:]]
            extra = next((int(a[1]) for a in after if a), None)
            return None if extra is None else (int(m[1]), (int(m[2]), extra))
    return None


def run(*args, env=None, timeout=300):
    return subprocess.run([str(a) for a in args], capture_output=True, text=True, env=env, timeout=timeout, check=False)


class Client:
    def __init__(self, folder, account):
        out = run(sys.executable, SCRATCH, 'env', folder, '--account', account).stdout
        self.env = {**os.environ, **dict(re.findall(r'^export (\w+)=(.*)$', out, re.M))}
        self.folder = Path(folder)

    def __call__(self, *args):
        return run(VCLIENT, *args, env=self.env)

    def ui(self):
        try:
            return json.loads(self('ui', '--raw').stdout)
        except ValueError:
            return {}

    def calls(self):
        return [c['call'] for c in self.ui().get('flash', [])]

    def click_until(self, x, y, there, what, seconds=90):
        """Clicks until `there` (of the UI probe's state) holds; a slow machine only takes longer."""
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            self('click', x, y)
            for _ in range(8):
                time.sleep(1)
                if there(self.ui()):
                    return
        raise SystemExit(f'{what} never opened')

    def crash(self):
        logs = sorted(self.folder.glob('logs/sessions/game*.log'), key=os.path.getmtime)
        found = re.search(r'crash: [^"\\]*', logs[-1].read_text(errors='replace')) if logs else None
        return found and found[0][:200]

    def open_load_deck(self):
        self('stop')
        started = self('start')
        if not re.search(r'^window \d', started.stdout, re.M):  # vclient.sh start ends well without one too
            raise SystemExit("the game's window never opened: see client-wine.log in the instance's folder of logs/")
        self('login', 0)
        self('click', 60, 752)
        time.sleep(2)
        self.click_until(120, 338, lambda ui: any('DeckEditTest' in c['class'] for c in ui.get('components', [])), 'Edit Deck')
        time.sleep(8)
        self.click_until(20, 75, lambda ui: any(t.get('id') == 14050 for t in ui.get('texts', [])), 'Load Deck')
        time.sleep(3)
        return listed(self.calls())


def sweep(client, wanted, names):
    """Previews each deck by its name in the list; the problems found, as text."""
    problems = []
    rows = client.open_load_deck()
    for name, (main, extra) in zip(names, wanted):
        want, problem = (len(main), len(extra)), None
        if name not in rows:
            problem = f'not in Load Deck: {sorted(rows)}'
        else:
            before, shown = previewed(client.calls()), None
            client('click', ROW_X, ROW_Y + ROW_H * rows[name])
            for _ in range(30):
                time.sleep(0.7)
                now = previewed(client.calls())
                if now and now != before:
                    shown = now[1]
                if client.crash() or shown:
                    break
            if client.crash():
                problem = f'the game ended: {client.crash()}'
                rows = client.open_load_deck()
            elif shown != want:
                problem = f'{want[0]} + {want[1]} cards, the preview shows {shown}'
        print(f'{name}: {want[0]} + {want[1]}', f'PROBLEM: {problem}' if problem else 'ok', flush=True)
        if problem:
            problems.append(f'{name}: {problem}')
    return problems


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('--from-row', type=int, default=0, help='only the added cards from this row on')
    p.add_argument('--dir', help='a running scratch server to use (left running)')
    p.add_argument('--port', type=int, default=19643)
    p.add_argument('--http', type=int, default=19680)
    args = p.parse_args(argv)
    if not os.environ.get('YO3_INSTANCE'):
        p.error('set YO3_INSTANCE (b, c...): the default display may be somebody\'s game')
    cards = [c for c in json.loads((ROOT / 'engine/added-cards.json').read_text())['cards'] if c['row'] >= args.from_row]
    types = {}
    for file in sorted(glob.glob(str(ROOT / 'engine/vendor/BabelCDB/*.cdb'))):
        for code, kind in sqlite3.connect(f'file:{file}?mode=ro', uri=True).execute('select id, type from datas'):
            types.setdefault(code, kind)
    wanted = decks([c['passcode'] for c in cards], types)
    groups = [wanted[i:i + DECKS] for i in range(0, len(wanted), DECKS)]
    count = sum(len(m) + len(e) for m, e in wanted)
    print(f'{count} cards ({len(cards) - count} Tokens left out) in {len(wanted)} decks, {len(groups)} account(s)')
    folder = args.dir
    current = CURRENT.read_text() if CURRENT.is_file() else None
    if not folder:
        out = run(sys.executable, SCRATCH, 'start', '--accounts', len(groups), '--port', args.port, '--http', args.http)
        found = re.search(r'Scratch server (\S+)', out.stdout)
        if current:  # scratch-server.py's default folder: somebody else's server may be it
            CURRENT.write_text(current)
        if not found:
            sys.exit(out.stdout + out.stderr)
        folder = found[1]
    problems = []
    try:
        for g, group in enumerate(groups, 1):
            names = [f'{(g - 1) * DECKS + i:02d} sweep' for i in range(len(group))]
            with tempfile.TemporaryDirectory() as tmp:
                for name, (cards_in, extra) in zip(names, group):
                    ydk = Path(tmp, f'{name}.ydk')
                    ydk.write_text('\n'.join(['#main', *map(str, cards_in), '#extra', *map(str, extra), '!side', '']))
                    made = run(sys.executable, SCRATCH, 'admin', '--dir', folder, 'import-deck', ydk, '--player', f'TestPlayer{g}')
                    if made.returncode:
                        sys.exit(made.stdout + made.stderr)
            client = Client(folder, g)
            problems += sweep(client, group, names)
            client('stop')
    finally:
        if not args.dir:
            run(sys.executable, SCRATCH, 'stop', folder)
    print('\n'.join(problems) or f'PASS: the game read every one of the {count} added cards')
    if problems:
        print(f'logs: {folder}/logs/sessions')
    return bool(problems)


if __name__ == '__main__':
    sys.exit(main())
