#!/usr/bin/env python3
"""A shortlist for the banlist's review (docs/banlist.md): the anime-only added cards and the anime versions of the
game's cards whose text holds what makes a card strong at three copies (draws, searches, burn, negation, wipes, ∞,
another way to win), each card not yet in engine/added/banlist.tsv, the riskiest first.

    tools/engine/banlist-review.py                  the shortlist as a table (TSV) on stdout
    tools/engine/banlist-review.py --min 3          only cards scoring at least 3 (default 2)
    tools/engine/banlist-review.py --all            the cards already in the table too

An anime version is scored by what its anime text adds to the printed one (a signal both texts carry doesn't count):
the list holds one entry per card, judged by its stronger version. Signals are a reading aid, not a verdict: each card
on the list still gets a decision and a reason in the table.
"""
import argparse
import csv
import json
import os
import re
import sqlite3
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'))
ENGINE = os.path.join(ROOT, 'engine')
CDB = os.path.join(ENGINE, 'vendor', 'BabelCDB')

# (name, weight, pattern): case-blind, over a card's text.
SIGNALS = [
    ('win', 4, r'\bwin the (duel|match)|\blose[sd]? the duel|\bcannot lose the duel'),
    ('infinite', 4, r'∞|infinite'),
    ('draw', 3, r'(?<!cannot )(?<!not )\bdraw (\d+|a card|cards|until|1 card|2 cards|3 cards)'),
    ('draw-each', 2, r'draw .*(each|every) time|each time .* draw'),
    ('search', 2, r'from your deck to your hand|add .{0,60} from your deck'),
    ('deck-summon', 2, r'special summon .{0,60} from your (hand or )?deck'),
    ('burn', 2, r'inflict (\d{4}|[2-9]\d{2,3}) damage|damage equal to|inflict .* damage .* each'),
    ('negate', 2, r'\bnegate'),
    ('wipe', 3, r'destroy all|banish all|send all .{0,40} (to the|on the field)|return all'),
    ('lock', 2, r'your opponent cannot|neither player can|cannot (activate|attack|special summon|normal summon)'),
    ('lp', 2, r'life points? become|lp become|gain lp equal|double your'),
    ('steal', 3, r'take control|gain control'),
    ('protect', 1, r'unaffected by|cannot be destroyed|cannot be targeted'),
    ('free', 1, r'^(?!.*once per turn)'),
]


def signals(text):
    t = (text or '').replace('\r', ' ').replace('\n', ' ').lower()
    found = {n for n, _, p in SIGNALS if re.search(p, t)}
    # "free" (no once per turn) only matters with something worth repeating.
    if found <= {'free', 'protect'}:
        found.discard('free')
    return found


def score(found):
    return sum(w for n, w, _ in SIGNALS if n in found)


def texts(path, codes):
    if not os.path.isfile(path):
        return {}
    db = sqlite3.connect(path)
    out = {}
    for i in range(0, len(codes), 500):
        part = codes[i:i + 500]
        out.update(db.execute('select id, desc from texts where id in (%s)' % ','.join('?' * len(part)), part).fetchall())
    return out


def rows(include_listed=False):
    listed = set()
    with open(os.path.join(ENGINE, 'added', 'banlist.tsv'), newline='', encoding='utf-8') as f:
        listed = {r['name'] for r in csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE)}
    out = []
    with open(os.path.join(ENGINE, 'added-cards.json'), encoding='utf-8') as f:
        for c in json.load(f)['cards']:
            if not c.get('anime_only'):
                continue
            found = signals(c['desc'])
            out.append((c['name'], 'anime-only', found, c['desc']))
    with open(os.path.join(ENGINE, 'anime-cards.json'), encoding='utf-8') as f:
        anime = json.load(f)
    rebuilt = {r['code']: r.get('text') for r in anime['records']}
    mapped = [c for c in anime['cards'] if c.get('status') == 'mapped']
    animes = texts(os.path.join(CDB, 'cards-unofficial.cdb'), [c['anime'] for c in mapped])
    animes.update(texts(os.path.join(CDB, 'cards.cdb'), [c['anime'] for c in mapped if c['anime'] not in animes]))
    printed = texts(os.path.join(CDB, 'cards.cdb'), [c['official'] for c in mapped if c.get('official')])
    for c in mapped:
        text = rebuilt.get(c['anime']) or animes.get(c['anime'])
        if not text:
            continue
        found = signals(text) - signals(printed.get(c.get('official'), ''))
        found.discard('free') if found <= {'free'} else None
        out.append((c['name'], 'anime version', found, text))
    out = [r for r in out if include_listed or r[0] not in listed]
    out.sort(key=lambda r: (-score(r[2]), r[0]))
    return out


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('--min', type=int, default=2, help='the lowest score listed (default 2)')
    p.add_argument('--all', action='store_true', help='the cards already in the banlist table too')
    a = p.parse_args(argv)
    if not os.path.isfile(os.path.join(CDB, 'cards.cdb')):
        raise SystemExit('the pinned data is missing: run engine/fetch.sh')
    w = csv.writer(sys.stdout, delimiter='\t', lineterminator='\n')
    w.writerow(['score', 'name', 'kind', 'signals', 'text'])
    for name, kind, found, text in rows(a.all):
        if score(found) >= a.min:
            w.writerow([score(found), name, kind, ','.join(sorted(found)), ' '.join((text or '').split())])


if __name__ == '__main__':
    main()
