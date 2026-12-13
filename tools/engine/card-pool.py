#!/usr/bin/env python3
"""The cards a deck can use on our server: the game's own and the added ones (engine/added/cards.tsv), searched by
archetype or name, for designing NPC and official decks (docs/custom-npcs.md).

    tools/engine/card-pool.py --like "Blue-Eyes White Dragon"   every card of that card's archetypes (its set codes)
    tools/engine/card-pool.py --set 0xdd                        every card of one set code
    tools/engine/card-pool.py --name "Chaos"                    every card whose name holds the text (case-blind)
    tools/engine/card-pool.py --check FILE [--no-banlist]       each card name in FILE (one per line): in the pool or not
                                                                (--no-banlist: an NPC deck, three of any card;
                                                                 --printed: a printed deck, no anime-only card)

Each line: where it comes from (game / added / anime: an anime-only added card), how many the login banlist allows
(Revival Season, the server's default: 0 Forbidden, 1 Limited and the one-of-a-kind cards, 2 Semi-Limited, else 3;
--season16: the game's Season 16, the client's regulation 20), its kind (monster level and
ATK/DEF, spell, trap, extra) and its name. `--check` also flags a card that appears more often than the banlist allows. Needs the game (YO3_GAME_DIR) and engine/fetch.sh's data.
"""
import argparse
import importlib.util
import os
import sqlite3
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
def module(name, *path):
    spec = importlib.util.spec_from_file_location(name, os.path.join(ROOT, *path))
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


sys.path.insert(0, os.path.join(ROOT, 'tools', 're'))
added_cards = module('added_cards', 'tools', 'engine', 'added-cards.py')
emp = module('emp', 'tools', 're', 'emp.py')
BANLIST = 'data/regulation/20.y3r'
REVIVAL = os.path.join(ROOT, 'crates', 'yo3-server', 'src', 'revival-season.conf')
SEASON16 = False


def revival(konami):
    """Konami id -> copies allowed, for the cards Revival Season limits (its built-in lflist, by passcode)."""
    by_passcode = {pc: cid for cid, pc in konami.items()}
    out = {}
    with open(REVIVAL, encoding='utf-8') as f:
        for line in f:
            words = line.split()
            if len(words) >= 2 and words[0].isdigit() and words[1].isdigit() and int(words[0]) in by_passcode:
                out[by_passcode[int(words[0])]] = int(words[1])
    return out


def banlist():
    """Konami id -> copies allowed, for the cards the login banlist limits."""
    reg, _, _ = emp.parse(emp.decrypt(added_cards.ypk_file(BANLIST)))
    return {cid: n for n in range(3) for cid in reg.get(f'card{n}', {}).get('bin_u16be', [])}

TYPE_MONSTER, TYPE_SPELL, TYPE_TRAP = 0x1, 0x2, 0x4
EXTRA = 0x40 | 0x2000 | 0x800000 | 0x4000000  # Fusion, Synchro, Xyz, Link


def client_names():
    """Konami id -> the client's English name (CARD_Indx_E: a name offset per row into CARD_Name_E): the name the server
    knows a game card by, which may differ from the database's ("Ice barrier")."""
    import struct
    index, names = added_cards.ypk_file('data/bin#/CARD_Indx_E.bin'), added_cards.ypk_file('data/bin#/CARD_Name_E.bin')
    out = {}
    for row, (a, _) in enumerate(added_cards.client_rows()):
        cid = a & 0x3FFF
        if not cid or cid in out or row * 8 + 4 > len(index):
            continue
        at = struct.unpack_from('<I', index, row * 8)[0]
        end = at
        while end + 1 < len(names) and names[end:end + 2] != b'\0\0':
            end += 2
        out[cid] = names[at:end].decode('utf-16le', 'replace')
    return out


def pool():
    """name -> (source, kind text, set codes, copies the banlist allows) of every card a deck can hold, by the name the
    server knows it by (the client's for a game card, the database's for an added one)."""
    game = client_names()
    added, anime = {}, set()
    with open(os.path.join(ROOT, 'engine', 'added', 'cards.tsv')) as f:
        next(f)
        for line in f:
            cols = line.rstrip('\n').split('\t')
            if cols[1]:
                added[int(cols[1])] = cols[6]
            elif cols[4]:
                anime.add(cols[6])
    db = sqlite3.connect(os.path.join(ROOT, 'engine', 'vendor', 'BabelCDB', 'cards.cdb'))
    rows = {name: (setcode, kind, atk, df, level) for name, setcode, kind, atk, df, level in
            db.execute('select texts.name, setcode, type, atk, def, level from datas join texts on datas.id = texts.id where alias = 0')}
    out = {}
    konami = added_cards.passcodes({pc: 0 for (pc,) in db.execute('select id from datas where alias = 0')})
    limits = banlist() if SEASON16 else revival(konami)
    names = {pc: name for pc, name in db.execute('select id, name from texts')}
    for cid in set(game) | set(added):
        name = names.get(konami.get(cid))
        if name and name in rows:
            out[game.get(cid, name)] = ('game' if cid in game else 'added', rows[name], limits.get(cid, 3))
    anime_db = sqlite3.connect(os.path.join(ROOT, 'engine', 'vendor', 'BabelCDB', 'cards-unofficial.cdb'))
    for name, setcode, kind, atk, df, level in anime_db.execute(
            'select texts.name, setcode, type, atk, def, level from datas join texts on datas.id = texts.id'):
        if name in anime and name not in out:
            out[name] = ('anime', (setcode, kind, atk, df, level), 3)
    return {name: (src, describe(*row), sets(row[0]), limit) for name, (src, row, limit) in out.items()}


def sets(setcode):
    return {(setcode >> (16 * i)) & 0xFFFF for i in range(4)} - {0}


def describe(setcode, kind, atk, df, level):
    if kind & TYPE_SPELL:
        return 'spell'
    if kind & TYPE_TRAP:
        return 'trap'
    lv = level & 0xFF
    where = 'extra' if kind & EXTRA else 'main'
    return f'{where} L{lv} {atk}/{df}'


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument('--like', help='every card of this card\'s archetypes')
    g.add_argument('--set', help='every card of this set code (hex)')
    g.add_argument('--name', help='every card whose name holds this text')
    g.add_argument('--check', help='a file of card names, one per line')
    ap.add_argument('--no-banlist', action='store_true', help='with --check: no banlist limits (an NPC deck: three of any card)')
    ap.add_argument('--printed', action='store_true', help='with --check: a printed deck, so no anime-only card')
    ap.add_argument('--season16', action='store_true', help="the game's Season 16 limits instead of Revival Season's")
    a = ap.parse_args()
    global SEASON16
    SEASON16 = a.season16
    cards = pool()
    if a.check:
        missing = 0
        counts = {}
        for line in open(a.check):
            name = line.strip()
            if name and name not in cards:
                print(f'not in the pool: {name}')
                missing += 1
            elif name:
                counts[name] = counts.get(name, 0) + 1
                if a.printed and cards[name][0] == 'anime' and counts[name] == 1:
                    print(f'anime-only, not in a printed deck: {name}')
                    missing += 1
        for name, n in counts.items():
            allowed = 3 if a.no_banlist else cards[name][3]
            if n > allowed:
                print(f'{n} copies, {"a deck" if a.no_banlist else "the banlist"} allows {allowed}: {name}')
                missing += 1
        return 1 if missing else 0
    if a.like:
        if a.like not in cards:
            sys.exit(f'{a.like} is not in the pool')
        want = cards[a.like][2]
        hit = lambda name, c: c[2] & want
    elif a.set:
        code = int(a.set, 16)
        hit = lambda name, c: code in c[2] or any((s & 0xFFF) == code for s in c[2])
    else:
        hit = lambda name, c: a.name.lower() in name.lower()
    for name, c in sorted(cards.items(), key=lambda kv: (kv[1][1].split()[0], kv[0])):
        if hit(name, c):
            print(f'{c[0]:5}  {c[3]}  {c[1]:18}  {name}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
