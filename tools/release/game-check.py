#!/usr/bin/env python3
"""The checks that need the real game, run before a release, and the record of them that CI asks for.

    tools/release/game-check.py run       the connection DLL's tests, then in the real game, with the DLL built as the
                                          release builds it (tools/mod/build-ci.sh, in Docker): two tag duels to Next and
                                          back (tools/client/duel-rounds.py) and every added card
                                          (tools/client/card-sweep.py). Writes tools/release/game-check.json
    tools/release/game-check.py verify    whether that record is of the files as they are now (CI, before a release)

CI has no game files, so it can't run these. What it can do is refuse a release whose cards, characters or connection DLL
changed after they last passed: commit game-check.json with the release. `run` needs YO3_INSTANCE (b, c...), the release
builds, engine/fetch.sh's data, Docker and the game. The release's own compiler matters: v0.1.85 crashed at Next with it and
not with this machine's.
"""
import argparse
import datetime
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RECORD = ROOT / 'tools/release/game-check.json'
BUILD = ROOT / 'tools/mod/build-ci'
# In this order: the ones that fail soonest first.
STEPS = [['tools/mod/test-dll.sh'], ['tools/mod/build-ci.sh'], [sys.executable, 'tools/client/duel-rounds.py'],
         [sys.executable, 'tools/client/card-sweep.py']]
# What the game loads from us: the DLL, the card and character data, the models, and the code that writes them into its
# files.
INPUTS = ['tools/mod', 'engine/added-cards.json', 'crates/yo3-data/src', 'crates/yo3-data/assets', 'crates/yo3-data/build.rs',
          'tools/client/card-sweep.py', 'tools/client/duel-rounds.py', 'tools/client/game_client.py']


def fingerprint(root=ROOT):
    """The SHA-256 of the committed or about-to-be-committed input files, names and contents."""
    listed = subprocess.run(['git', 'ls-files', '-z', '--cached', '--others', '--exclude-standard', '--', *INPUTS],
                            cwd=root, capture_output=True, check=True).stdout.decode().split('\0')
    total = hashlib.sha256()
    for name in sorted({n for n in listed if n and (Path(root) / n).is_file()}):
        total.update(f'{name}\0{hashlib.sha256((Path(root) / name).read_bytes()).hexdigest()}\n'.encode())
    return total.hexdigest()


def problem(record, now):
    """Why this record doesn't cover the files of fingerprint `now`; None when it does."""
    if not record:
        return 'the real-game checks have no record'
    if record.get('inputs') != now:
        return f"the cards, characters or connection DLL changed since the real-game checks of {record.get('date', '?')}"
    return None


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('command', choices=('run', 'verify'))
    command = p.parse_args(argv).command
    if command == 'verify':
        why = problem(json.loads(RECORD.read_text()) if RECORD.is_file() else None, fingerprint())
        if why:
            sys.exit(f'{why}: run `tools/release/game-check.py run` on a machine with the game and commit tools/release/game-check.json')
        print('The real-game checks passed on these files')
        return
    if not os.environ.get('YO3_INSTANCE'):
        p.error("set YO3_INSTANCE (b, c...): the default display may be somebody's game")
    before = fingerprint()
    for step in STEPS:
        print('==', *step, flush=True)
        if subprocess.run(step, cwd=ROOT, env={**os.environ, 'YO3_MOD_BUILD': str(BUILD)}, check=False).returncode:
            sys.exit('failed: nothing recorded')
    if fingerprint() != before:
        sys.exit('the files changed while the checks ran: nothing recorded')
    RECORD.write_text(json.dumps({'date': datetime.date.today().isoformat(), 'inputs': before}, indent=2) + '\n')
    print(f'recorded in {RECORD.relative_to(ROOT)}: commit it')


if __name__ == '__main__':
    main()
