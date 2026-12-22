#!/usr/bin/env python3
"""Lists the printed cards of the game's archetypes that the game never had: candidates to add (#75).

    tools/engine/archetype-cards.py                  every candidate, one name per line (a --find-file for added-cards.py)
    tools/engine/archetype-cards.py --by-archetype   the same, grouped under each archetype with its count
    tools/engine/archetype-cards.py --archetype 0x3008 [0xdd...]   only these archetypes' candidates
    tools/engine/archetype-cards.py --named [--by-name]   the support cards that name a game card, outside any archetype
    tools/engine/archetype-cards.py --supporters [--by-archetype]   the cards that work with an archetype, outside it
    tools/engine/archetype-cards.py --generic [--later]   the cards in no archetype, of the game's era (or after it)

The scope is the owner's (2026-12-07): the cards of the Duel Monsters, GX and 5D's archetypes, printed in any year. An
archetype is an EDOPro set code that at least one of the game's cards carries; engine/added/archetypes.tsv decides each
one: `in` (its newer cards are candidates), `out` (a generic name group such as "Fusion" or "Synchro", or a later series
that the game's cards only share a name with, such as Photon or Pendulum), or `block` (a later series inside an `in`
archetype: its cards are never candidates, Speedroid inside -roid). A card belongs to an archetype as EDOPro's
IsSetCard reads it: one of its four set codes has the archetype's low 12 bits and all of its bits.

A candidate is a printed card (the official database, no alternative artwork) that the game doesn't have, isn't already
added, belongs to an `in` archetype and to no `block` one, and is not an Xyz, Link or Pendulum Monster or a Token (the
client can't show those), and not a monster of a Type it can't show (Cyberse). Whether it can really be added (its script, its stand-in id) is added-cards.py --find's to say.

--named lists the other half: printed cards whose text names one of the game's cards in quotes ("Dark Magician")
without carrying its archetype (Dark Magical Circle, Kaibaman the Legend). engine/added/named.tsv decides each named
card: `in` (its namers are candidates), `out` (a staple or generic card such as Polymerization, whose namers are mostly
other series), and `skip` rows name a card that is never a candidate in any list: one the client could show whose
effects need what the game never had (Xyz Energy, Astral Kuriboh, The Six Shinobi's sixth monster). A namer in a `block` archetype or a later series
(an `out` archetype whose reason starts with "later") is left out, as are the kinds the client can't show.

--supporters lists the third kind: printed cards in none of the `in` archetypes that work with one, by its script's
`listed_series` or by its name in quotes in their text ("a "Blue-Eyes" monster": The White Stone of Ancients, Sage with
Eyes of Blue). A quoted name counts when ProjectIgnis has a SET_ constant of that spelling. Supporting a later series
inside an `in` archetype (Speedroid) doesn't count, and the kinds the client can't show are left out.

--generic lists the fourth: printed cards in no archetype at all (Maxx "C", Droll & Lock Bird, Promotion), of the game's
era: before ZEXAL, whose first Xyz Monster's Konami id is the cut (9575; the game's newest card is 9448). Cards in a
generic name group (an `out` archetype not marked later: Fusion Gate) count as in none. With --later it lists the ones
from the cut on (Tour Guide From the Underworld): thousands, for the owner to pick from one by one. Konami ids come
from the pinned engine/card-ids.json; a card without one (never printed in English) is left out.

Needs the pinned data (engine/fetch.sh).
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
XYZ, PENDULUM, LINK, TOKEN = 0x800000, 0x1000000, 0x4000000, 0x4000
NEVER = XYZ | PENDULUM | LINK | TOKEN
# Races the client has no Type for (the game's 1-24 and the DLL's 25-28 are shown: added-cards.py's NEW_RACES): Cyberse.
UNSHOWN_RACES = 0x1000000


def shown(rows):
    """The database's rows (id, alias, setcode, type, race, name) as cards (id, alias, setcode, type, name), less the
    monsters of a Type the client can't show (Cyberse: Cyberse Magician, which only shares a set code with Armored Cybern)."""
    return [(cid, alias, setcode, kind, name) for cid, alias, setcode, kind, race, name in rows if not race & UNSHOWN_RACES]


def never(named):
    """The names named.tsv's `skip` rows keep out of every list: cards the client could show but whose effects need what
    the game never had (Xyz Monsters, Link Monsters, Pendulum Zones, a sixth Monster Zone)."""
    return {name for name, d in named.items() if d[0] == 'skip'}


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


def read_named(path):
    """{name: (decision, example, reason)} from named.tsv."""
    out = {}
    with open(path, newline='') as f:
        for r in csv.DictReader(f, delimiter='\t'):
            if r['decision'] not in ('in', 'out', 'skip'):
                raise SystemExit(f"{path}: {r['name']}: decision {r['decision']!r} (in, out or skip)")
            out[r['name']] = (r['decision'], r['example'], r['reason'])
    return out


def named_candidates(cards, game, added, decisions, named, texts):
    """({named card: [namer...]} for the `in` named cards, [named game cards the table doesn't decide])."""
    later = [g for g, d in decisions.items() if d[0] == 'block' or (d[0] == 'out' and d[2].startswith('later'))]
    names = {name for cid, _, _, _, name in cards if cid in game}
    found, undecided = {}, set()
    for cid, alias, setcode, kind, name in cards:
        if alias or kind & NEVER or cid in game or name in added or named.get(name, ('',))[0] == 'skip':
            continue
        if any(is_set(c, g) for c in set_codes(setcode) for g in later):
            continue
        for q in set(re.findall(r'"([^"]+)"', texts.get(cid, ''))):
            if q == name or q not in names:
                continue
            decision = named.get(q, ('',))[0]
            if decision == 'in':
                found.setdefault(q, []).append(name)
            elif not decision:
                undecided.add(q)
    return {q: sorted(set(v)) for q, v in found.items()}, sorted(undecided)


def read_set_constants(path):
    """{SET_NAME: setcode} from ProjectIgnis' archetype_setcode_constants.lua."""
    out = {}
    with open(path) as f:
        for line in f:
            m = re.match(r'\s*(SET_\w+)\s*=\s*(0x[0-9a-fA-F]+|\d+)', line)
            if m:
                out[m.group(1)] = int(m.group(2), 0)
    return out


def listed_series(script, constants):
    """The set codes a card script's `s.listed_series={...}` names: the archetypes its effects work with."""
    m = re.search(r'listed_series\s*=\s*\{([^}]*)\}', script)
    if not m:
        return []
    return [constants[w] if w in constants else int(w, 0) for w in re.findall(r'SET_\w+|0x[0-9a-fA-F]+', m.group(1))
            if w in constants or w.startswith('0x')]


def constant_of(quoted):
    """The SET_ constant a quoted archetype name would have: "Blue-Eyes" -> SET_BLUE_EYES, "T.G." -> SET_TG."""
    return 'SET_' + re.sub(r'[^A-Z0-9]+', '_', quoted.upper().replace('.', '')).strip('_')


def supporter_candidates(cards, game, added, decisions, scripts, texts, constants):
    """{archetype: [name...]}: cards in none of the `in` archetypes that work with one: their script lists it
    (`listed_series`), or their text names it in quotes ("a "Blue-Eyes" monster": The White Stone of Ancients, whose script
    lists it, and Sage with Eyes of Blue, whose script doesn't). A later series inside an `in` one (Speedroid in -roid) counts
    as that series, so its supporters stay out. `scripts` is {id: [set codes]}, `texts` {id: text}."""
    ins = [g for g, d in decisions.items() if d[0] == 'in']
    later = [g for g, d in decisions.items() if d[0] == 'block' or (d[0] == 'out' and d[2].startswith('later'))]
    found = {}
    for cid, alias, setcode, kind, name in cards:
        if alias or kind & NEVER or cid in game or name in added:
            continue
        codes = set_codes(setcode)
        if any(is_set(c, g) for c in codes for g in later + ins):
            continue
        supported = list(scripts.get(cid, []))
        supported += [constants[k] for k in (constant_of(q) for q in re.findall(r'"([^"]+)"', texts.get(cid, ''))) if k in constants]
        supported = [s for s in supported if not any(is_set(s, g) for g in later)]
        for g in ins:
            if any(is_set(s, g) for s in supported):
                found.setdefault(g, []).append(name)
    return {g: sorted(set(names)) for g, names in found.items()}


def generic_candidates(cards, game, added, decisions, konami, later=False):
    """(first Xyz's Konami id, [name...] in Konami id order): printed cards in no `in` or `block` archetype and no later
    series (Tour Guide From the Underworld, Maxx "C"), printed before ZEXAL's first Xyz Monster, which is the cut: the first
    Xyz Monster's Konami id. `later` lists the ones from the cut on instead. `konami` is {id: Konami id}; a card without one
    (not printed in English) is left out, as are the kinds the client can't show."""
    taken = [g for g, d in decisions.items() if d[0] in ('in', 'block') or (d[0] == 'out' and d[2].startswith('later'))]
    cut = min(konami[cid] for cid, alias, _, kind, _ in cards if kind & XYZ and not alias and cid in konami)
    found = []
    for cid, alias, setcode, kind, name in cards:
        if alias or kind & NEVER or cid in game or name in added or cid not in konami or (konami[cid] >= cut) != later:
            continue
        if any(is_set(c, g) for c in set_codes(setcode) for g in taken):
            continue
        found.append((konami[cid], name))
    return cut, [name for _, name in sorted(found)]


def read_konami():
    """{id: Konami id} from the pinned engine/card-ids.json."""
    with open(os.path.join(ENGINE, 'card-ids.json'), encoding='utf-8') as f:
        data = json.load(f)['data']
    return {c['id']: m['konami_id'] for c in data for m in c.get('misc_info', []) if 'konami_id' in m}


def read_scripts(constants):
    """{id: [set codes]} of every official script that lists archetypes."""
    out = {}
    folder = os.path.join(ENGINE, 'vendor', 'CardScripts', 'official')
    for f in os.listdir(folder):
        m = re.fullmatch(r'c(\d+)\.lua', f)
        if m:
            with open(os.path.join(folder, f), encoding='utf-8', errors='replace') as h:
                listed = listed_series(h.read(), constants)
            if listed:
                out[int(m.group(1))] = listed
    return out


def unknown(cards, game, decisions):
    """The game's archetypes the table doesn't decide yet (after a data update)."""
    seen = set()
    for cid, alias, setcode, _, _ in cards:
        if cid in game and not alias:
            seen.update(set_codes(setcode))
    return sorted(seen - set(decisions))


def load():
    db = sqlite3.connect(os.path.join(ENGINE, 'vendor', 'BabelCDB', 'cards.cdb'))
    cards = shown(db.execute('select d.id, d.alias, d.setcode, d.type, d.race, t.name from datas d join texts t on t.id = d.id').fetchall())
    added = set()
    for group in ('legacy-boosters', 'future-boosters', 'legacy-episodes', 'future-episodes'):
        with open(os.path.join(ENGINE, 'added', f'{group}.tsv'), newline='') as f:
            added |= {r['name'] for r in csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE)}
    # The game's own cards: engine/anime/cards.tsv also lists the added ones, whose set codes are not the game's archetypes.
    with open(os.path.join(ENGINE, 'anime', 'cards.tsv'), newline='') as f:
        game = {int(r['edopro_id']) for r in csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE) if r['edopro_id'] and r['name'] not in added}
    return cards, game, added


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('--by-archetype', action='store_true', help='group the candidates under each archetype')
    p.add_argument('--archetype', nargs='+', metavar='SETCODE', help='only these archetypes (hex set codes)')
    p.add_argument('--named', action='store_true', help='the cards naming a game card in quotes, by named.tsv')
    p.add_argument('--by-name', action='store_true', help='with --named: group them under the card they name')
    p.add_argument('--supporters', action='store_true',
                   help="the cards in no `in` archetype whose script works with one (listed_series): The White Stone of Ancients")
    p.add_argument('--generic', action='store_true',
                   help='the cards in no archetype printed before the first Xyz Monster, in Konami id order: Maxx "C"')
    p.add_argument('--later', action='store_true', help='with --generic: the ones from the first Xyz Monster on')
    p.add_argument('--named-table', default=os.path.join(ENGINE, 'added', 'named.tsv'), help=argparse.SUPPRESS)
    p.add_argument('--table', default=os.path.join(ENGINE, 'added', 'archetypes.tsv'), help=argparse.SUPPRESS)
    a = p.parse_args(argv)
    if not os.path.isfile(os.path.join(ENGINE, 'vendor', 'BabelCDB', 'cards.cdb')):
        raise SystemExit('the pinned data is missing: run engine/fetch.sh')
    decisions = read_decisions(a.table)
    cards, game, added = load()
    named = read_named(a.named_table)
    added = added | never(named)
    for g in unknown(cards, game, decisions):
        print(f'note: archetype {g:#06x} is not in {os.path.relpath(a.table, ROOT)}: decide it', file=sys.stderr)
    if a.generic:
        cut, names = generic_candidates(cards, game, added, decisions, read_konami(), a.later)
        print('\n'.join(names))
        print(f'{len(names)} candidates in no archetype, {"from" if a.later else "before"} Konami id {cut} (the first Xyz Monster)',
              file=sys.stderr)
        return
    if a.named:
        db = sqlite3.connect(os.path.join(ENGINE, 'vendor', 'BabelCDB', 'cards.cdb'))
        texts = dict(db.execute('select id, desc from texts'))
        found, undecided = named_candidates(cards, game, added, decisions, named, texts)
        for q in undecided:
            print(f'note: {q!r} is named but not in {os.path.relpath(a.named_table, ROOT)}: decide it', file=sys.stderr)
        if a.by_name:
            for q in sorted(found, key=lambda q: (-len(found[q]), q)):
                print(f'{len(found[q]):3}  "{q}"')
                for name in found[q]:
                    print(f'        {name}')
        else:
            print('\n'.join(sorted({n for ns in found.values() for n in ns})))
        total = len({n for ns in found.values() for n in ns})
        print(f'{total} candidates naming {len(found)} of the game\'s cards', file=sys.stderr)
        return
    if a.supporters:
        consts = read_set_constants(os.path.join(ENGINE, 'vendor', 'CardScripts', 'archetype_setcode_constants.lua'))
        db = sqlite3.connect(os.path.join(ENGINE, 'vendor', 'BabelCDB', 'cards.cdb'))
        texts = dict(db.execute('select id, desc from texts'))
        found = supporter_candidates(cards, game, added, decisions, read_scripts(consts), texts, consts)
    else:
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
