#!/usr/bin/env python3
"""Lists the printed cards of the game's archetypes that the game never had: candidates to add (#75).

    tools/engine/archetype-cards.py                  every candidate, one name per line (a --find-file for added-cards.py)
    tools/engine/archetype-cards.py --by-archetype   the same, grouped under each archetype with its count
    tools/engine/archetype-cards.py --archetype 0x3008 [0xdd...]   only these archetypes' candidates

The scope is the owner's (2026-12-07): the cards of the Duel Monsters, GX and 5D's archetypes, printed in any year. An
archetype is an EDOPro set code that at least one of the game's cards carries; engine/added/archetypes.tsv decides each
one: `in` (its newer cards are candidates), `out` (a generic name group such as "Fusion" or "Synchro", or a later series
that the game's cards only share a name with, such as Photon or Pendulum), or `block` (a later series inside an `in`
archetype: its cards are never candidates, Speedroid inside -roid). A card belongs to an archetype as EDOPro's
IsSetCard reads it: one of its four set codes has the archetype's low 12 bits and all of its bits.

A candidate is a printed card (the official database, no alternative artwork) that the game doesn't have, isn't already
added, belongs to an `in` archetype and to no `block` one, and is not an Xyz, Link or Pendulum Monster or a Token (the
client can't show those). Whether it can really be added (its script, its stand-in id) is added-cards.py --find's to say.

Needs the pinned data (engine/fetch.sh).
"""
import argparse
import csv
import os
import sqlite3
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'))
ENGINE = os.path.join(ROOT, 'engine')
XYZ, PENDULUM, LINK, TOKEN = 0x800000, 0x1000000, 0x4000000, 0x4000
NEVER = XYZ | PENDULUM | LINK | TOKEN


def set_codes(setcode):
    """The up to four 16-bit set codes packed in a card's `setcode`."""
    return [(setcode >> (16 * k)) & 0xffff for k in range(4) if (setcode >> (16 * k)) & 0xffff]


def is_set(code, archetype):
    """EDOPro's IsSetCard for one of a card's codes: the archetype's low 12 bits, and all its bits."""
    return (code & 0xfff) == (archetype & 0xfff) and (code & archetype) == archetype


def read_decisions(path):
    """{setcode: (decision, example, reason)} from archetypes.tsv."""
    out = {}
    with open(path, newline='') as f:
        for r in csv.DictReader(f, delimiter='\t'):
            if r['decision'] not in ('in', 'out', 'block'):
                raise SystemExit(f"{path}: {r['setcode']}: decision {r['decision']!r} (in, out or block)")
            out[int(r['setcode'], 16)] = (r['decision'], r['example'], r['reason'])
    return out


def candidates(cards, game, added, decisions):
    """{archetype: [name...]} for the `in` archetypes. `cards` is [(id, alias, setcode, type, name)]."""
    ins = [g for g, d in decisions.items() if d[0] == 'in']
    blocks = [g for g, d in decisions.items() if d[0] == 'block']
    found = {}
    for cid, alias, setcode, kind, name in cards:
        if alias or kind & NEVER or cid in game or name in added:
            continue
        codes = set_codes(setcode)
        if any(is_set(c, b) for c in codes for b in blocks):
            continue
        for g in ins:
            if any(is_set(c, g) for c in codes):
                found.setdefault(g, []).append(name)
    return {g: sorted(set(names)) for g, names in found.items()}


def unknown(cards, game, decisions):
    """The game's archetypes the table doesn't decide yet (after a data update)."""
    seen = set()
    for cid, alias, setcode, _, _ in cards:
        if cid in game and not alias:
            seen.update(set_codes(setcode))
    return sorted(seen - set(decisions))


def load():
    db = sqlite3.connect(os.path.join(ENGINE, 'vendor', 'BabelCDB', 'cards.cdb'))
    cards = db.execute('select d.id, d.alias, d.setcode, d.type, t.name from datas d join texts t on t.id = d.id').fetchall()
    with open(os.path.join(ENGINE, 'anime', 'cards.tsv'), newline='') as f:
        game = {int(r['edopro_id']) for r in csv.DictReader(f, delimiter='\t') if r['edopro_id']}
    with open(os.path.join(ENGINE, 'added', 'cards.tsv'), newline='') as f:
        added = {r['name'] for r in csv.DictReader(f, delimiter='\t')}
    return cards, game, added


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('--by-archetype', action='store_true', help='group the candidates under each archetype')
    p.add_argument('--archetype', nargs='+', metavar='SETCODE', help='only these archetypes (hex set codes)')
    p.add_argument('--table', default=os.path.join(ENGINE, 'added', 'archetypes.tsv'), help=argparse.SUPPRESS)
    a = p.parse_args(argv)
    if not os.path.isfile(os.path.join(ENGINE, 'vendor', 'BabelCDB', 'cards.cdb')):
        raise SystemExit('the pinned data is missing: run engine/fetch.sh')
    decisions = read_decisions(a.table)
    cards, game, added = load()
    for g in unknown(cards, game, decisions):
        print(f'note: archetype {g:#06x} is not in {os.path.relpath(a.table, ROOT)}: decide it', file=sys.stderr)
    found = candidates(cards, game, added, decisions)
    if a.archetype:
        want = {int(s, 16) for s in a.archetype}
        found = {g: n for g, n in found.items() if g in want}
    if a.by_archetype:
        for g in sorted(found, key=lambda g: (-len(found[g]), g)):
            print(f'{g:#06x}  {len(found[g]):3}  ({decisions[g][1]})')
            for name in found[g]:
                print(f'        {name}')
    else:
        names = sorted({n for ns in found.values() for n in ns})
        print('\n'.join(names))
    total = len({n for ns in found.values() for n in ns})
    print(f'{total} candidates in {len(found)} archetypes', file=sys.stderr)


if __name__ == '__main__':
    main()
