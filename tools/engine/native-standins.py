#!/usr/bin/env python3
"""The native stand-ins (#146): for each card that leaves play while the server has More Cards off (a printed card the
game never had, or an anime-only card built on them), the game's own cards that take its place in the NPC and official
decks then, best first: engine/added/native.tsv. The game's own cards Revival Season limits, with or without the added cards, have a row too: what a
deck plays for its copies past the limit. tools/engine/added-cards.py carries both to the server (`Added::resolve`).

    tools/engine/native-standins.py            write the table (rows marked `checked` are kept as they are)
    tools/engine/native-standins.py --check    fail if a card has no row, or a row names a card that isn't the game's

A stand-in is one of the game's own cards of the same kind: a monster of the same frame (Normal, Effect, Ritual, Fusion,
Synchro; a Tuner for a Tuner), a Spell or Trap of the same subtype. Among those it prefers, in order of weight, the same
archetype, the same effect categories (destroy, draw, search, Special Summon...: EDOPro's category bits), the same
Level, Attribute and Type, the closest ATK, and then the cards our own NPC and official decks play most (a staple
before a card nobody runs). Forbidden cards are never stand-ins. A row marked `checked` is a person's
choice and the tool leaves it alone; edit a row and mark it so.

Needs the game (its card table) and the pinned data (engine/fetch.sh).
"""
import argparse
import csv
import importlib.util
import json
import os
import sqlite3
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, '..', '..'))
ENGINE = os.path.join(ROOT, 'engine')
TABLE = os.path.join(ENGINE, 'added', 'native.tsv')
SEP = '; '
RANKS = 8

MONSTER, SPELL, TRAP = 0x1, 0x2, 0x4
NORMAL, EFFECT, FUSION, RITUAL, TUNER, SYNCHRO, TOKEN = 0x10, 0x20, 0x40, 0x80, 0x1000, 0x2000, 0x4000
QUICK, CONTINUOUS, EQUIP, FIELD, COUNTER = 0x10000, 0x20000, 0x40000, 0x80000, 0x100000


def kind(t):
    """The frame a stand-in must share: what a deck's slot holds (an Extra Deck kind stays in the Extra Deck)."""
    if t & MONSTER:
        frame = 'fusion' if t & FUSION else 'synchro' if t & SYNCHRO else 'ritual' if t & RITUAL else 'normal' if t & NORMAL else 'effect'
        return ('monster', frame, bool(t & TUNER))
    sub = next((name for bit, name in ((QUICK, 'quick'), (CONTINUOUS, 'continuous'), (EQUIP, 'equip'), (FIELD, 'field'),
                                       (RITUAL, 'ritual'), (COUNTER, 'counter')) if t & bit), 'normal')
    return ('spell' if t & SPELL else 'trap', sub)


def families(setcode):
    return {(setcode >> (16 * i)) & 0xFFF for i in range(4)} - {0}


def score(card, other, played=0):
    """Lower is closer; `played`: how often our decks play `other`."""
    s = -min(played, 30) / 2 - 100 * len(families(card['setcode']) & families(other['setcode']))
    shared, either = bin(card['category'] & other['category']).count('1'), bin(card['category'] | other['category']).count('1')
    s += 40 * (1 - shared / either) if either else 0
    if card['type'] & MONSTER:
        s += 10 * abs(card['level'] - other['level'])
        s += 15 * (card['attribute'] != other['attribute']) + 15 * (card['race'] != other['race'])
        s += abs(max(card['atk'], 0) - max(other['atk'], 0)) / 100
    return s


def load():
    spec = importlib.util.spec_from_file_location('added_cards', os.path.join(HERE, 'added-cards.py'))
    ac = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(ac)
    query = 'select d.id, d.type, d.atk, d.level, d.race, d.attribute, d.setcode, d.category, t.name from datas d join texts t on t.id = d.id'
    data = {}
    for name in ('cards-unofficial.cdb', 'cards.cdb'):  # the printed database's record wins
        for r in sqlite3.connect(os.path.join(ENGINE, 'vendor', 'BabelCDB', name)).execute(query):
            data[r[0]] = {'type': r[1], 'atk': r[2], 'level': r[3] & 0xFF, 'race': r[4], 'attribute': r[5], 'setcode': r[6], 'category': r[7], 'name': r[8]}
    db = sqlite3.connect(os.path.join(ENGINE, 'vendor', 'BabelCDB', 'cards.cdb'))
    passcode = ac.passcodes({r[0]: r[1] for r in db.execute('select id, alias from datas')})
    # Keyed by the client's own spelling, as the deck files name cards (CARD_Name_E: "Falchionβ").
    rows = ac.client_rows()
    native = {}
    for name, row in ac.client_card_names(rows).items():
        code = passcode.get(rows[row][0] & 0x3FFF)
        if code in data and not data[code]['type'] & TOKEN:
            native.setdefault(name, dict(data[code], name=name))
    with open(os.path.join(ENGINE, 'added-cards.json'), encoding='utf-8') as f:
        added = json.load(f)['cards']
    out = [c for c in added if not c.get('token') and (not c.get('anime_only') or any(g.endswith('-boosters') for g in c.get('needs', [])))]
    leaving = {c['name']: data[c['passcode']] for c in out if c['passcode'] in data}
    # The game's own cards with fewer than three copies, with the added cards or without, under the client's spelling.
    names = ac.client_card_names(rows)
    name_of = {row: name for name, row in names.items()}
    limited = [name_of[row] for row in {r for limits in ac.banlist_limits(added, rows, names) for r in limits} if row in name_of]
    leaving.update({n: native[n] for n in limited if n in native})
    forbidden = set()
    with open(os.path.join(ENGINE, 'added', 'banlist.tsv'), encoding='utf-8', newline='') as f:
        for r in csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE):
            if (r.get('without_more') or r['copies']).strip() == '0':
                forbidden.add(r['name'])
    played = {}
    for folder in ('npcs/custom', 'npcs/game', 'decks'):
        for name in sorted(os.listdir(os.path.join(ENGINE, 'added', folder))):
            if name.endswith('.json'):
                with open(os.path.join(ENGINE, 'added', folder, name), encoding='utf-8') as f:
                    doc = json.load(f)
                for level in doc.get('levels', [doc]):
                    for key in ('deck', 'extra', 'anime_deck', 'anime_extra'):
                        for card in level.get(key) or []:
                            played[card] = played.get(card, 0) + 1
    return native, leaving, forbidden, played


def read(path=TABLE):
    if not os.path.isfile(path):
        return {}
    with open(path, encoding='utf-8', newline='') as f:
        return {r['card']: r for r in csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE)}


def build(native, leaving, forbidden, played, kept):
    rows = []
    for name, card in sorted(leaving.items()):
        if kept.get(name, {}).get('source') == 'checked':
            rows.append(kept[name])
            continue
        same = [(score(card, n, played.get(n['name'], 0)), n['name']) for n in native.values()
                if kind(n['type']) == kind(card['type']) and n['name'] not in forbidden and n['name'] != name]
        ranked = [n for _, n in sorted(same)[:RANKS]]
        rows.append({'card': name, 'source': 'auto', 'stand_ins': SEP.join(ranked)})
    return rows


def write(rows, path=TABLE):
    with open(path, 'w', encoding='utf-8', newline='') as f:
        f.write('card\tsource\tstand_ins\n')
        for r in rows:
            f.write('%s\t%s\t%s\n' % (r['card'], r['source'], r['stand_ins']))


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('--check', action='store_true', help='fail if a leaving card has no row or a row names no game card')
    a = p.parse_args(argv)
    native, leaving, forbidden, played = load()
    kept = read()
    # Formula Synchron, the game's only Synchro Tuner, has nothing of its kind: an extra copy is left out of the deck.
    alone = {n for n in leaving if n in native and not any(kind(c['type']) == kind(leaving[n]['type']) and c['name'] not in forbidden | {n} for c in native.values())}
    leaving = {n: c for n, c in leaving.items() if n not in alone}
    if a.check:
        bad = ['%s: no row' % n for n in sorted(leaving) if n not in kept]
        bad += ['%s: %s is no card of the game' % (r['card'], s) for r in kept.values() for s in r['stand_ins'].split(SEP) if s and s not in native]
        bad += ['%s: no stand-in' % r['card'] for r in kept.values() if not r['stand_ins'].strip()]
        if bad:
            sys.exit('engine/added/native.tsv:\n  ' + '\n  '.join(bad))
        print('the native stand-ins are current: %d cards' % len(kept))
        return
    if any(SEP in n for n in native):
        sys.exit('a game card name holds %r: pick another separator' % SEP)
    rows = build(native, leaving, forbidden, played, kept)
    write(rows)
    empty = [r['card'] for r in rows if not r['stand_ins']]
    print('wrote %s: %d cards (%d kept as checked)%s' % (os.path.relpath(TABLE, ROOT), len(rows), sum(r['source'] == 'checked' for r in rows),
          '; no stand-in for ' + ', '.join(empty) if empty else ''))


if __name__ == '__main__':
    main()
