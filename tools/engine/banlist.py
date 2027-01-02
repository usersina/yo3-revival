#!/usr/bin/env python3
"""The project's banlist, Revival Season: engine/added/banlist.tsv (a card, its copies, its group and why) made into
the EDOPro list the server builds in (crates/yo3-server/src/revival-season.conf, a host banlist every server has and
its default) and the players' page (docs/banlist.md).

    tools/engine/banlist.py           write both from the table
    tools/engine/banlist.py --check   fail if either is not what the table makes

Each card is named as the pinned card data names it: a printed card by its English name (its original, not an
artwork), an added card by its row's name. Copies are 0 (Forbidden: only Butterfly Dagger - Elma, Magical Scientist and
Victory Dragon, the owner's choice, 2026-12-13), 1 (Limited, and the anime's one-of-a-kind cards at exactly one), 2 (Semi-Limited) or 3
(free: the row only says why another list's restriction doesn't apply here, and the file leaves it out).

A row's `without_more` (blank: the same) is its copies while the server has More Cards off (#146): a row that exists only
because of the printed cards the game never had goes back to what it was without them. The list carries these as
`#more-off passcode copies --name` lines, comments to EDOPro, which the server reads (banlists.rs).
"""
import argparse
import csv
import json
import os
import sqlite3
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'))
ENGINE = os.path.join(ROOT, 'engine')
TABLE = os.path.join(ENGINE, 'added', 'banlist.tsv')
CONF = os.path.join(ROOT, 'crates', 'yo3-server', 'src', 'revival-season.conf')
PAGE = os.path.join(ROOT, 'docs', 'banlist.md')
NAME = 'Revival Season'
GROUPS = [
    ('forbidden', 'Forbidden (0)', 'Only the three cards that break the duel or the match itself: an endless loop, a two-card kill and a '
     'win of the whole Match.'),
    ('one-of-a-kind', 'Exactly one: the anime\'s one-of-a-kind cards', 'In the story each of these exists once: the gods, the Signer Dragons and the Crimson Dragon\'s forms, the villains\' bosses. One copy, '
     'printed and anime version alike: an anime version is the same card of the game.'),
    ('limited', 'Limited (1)', 'The strongest cards: free card advantage, board wipes, the searches and engines every deck '
     'of their kind would run three of, locks that can be answered.'),
    ('semi', 'Semi-Limited (2)', 'Strong but fair cards that would warp duels at three.'),
    ('free', 'Free, though other lists restrict them', 'Their restriction elsewhere is for Xyz, Link or later decks, or '
     'they are good without warping a duel.'),
]
COPIES = {'forbidden': 0, 'one-of-a-kind': 1, 'limited': 1, 'semi': 2, 'free': 3}


def read_table(path=TABLE):
    """[(name, copies, group, reason, without_more)] from the table, checked: a known group, its copies, each card once,
    copies without More 0 to 3 and different from the row's (None: the same)."""
    rows, seen, bad = [], set(), []
    with open(path, newline='', encoding='utf-8') as f:
        for n, r in enumerate(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE), 2):
            group, copies = r['group'], r['copies']
            if group not in COPIES or not copies.isdigit() or int(copies) != COPIES[group]:
                bad.append('line %d (%s): group %r with %r copies' % (n, r['name'], group, copies))
            if r['name'] in seen:
                bad.append('line %d: %s twice' % (n, r['name']))
            seen.add(r['name'])
            off = (r.get('without_more') or '').strip()
            if off and (not off.isdigit() or int(off) > 3 or off == copies):
                bad.append('line %d (%s): without_more %r (0 to 3, not its copies)' % (n, r['name'], off))
            rows.append((r['name'], int(copies) if copies.isdigit() else 3, group, r['reason'], int(off) if off.isdigit() else None))
    if bad:
        sys.exit('%s:\n  %s' % (os.path.relpath(path, ROOT), '\n  '.join(bad)))
    return rows


def passcodes():
    """{name: passcode}: the added cards' (engine/added-cards.json), then the database's originals (alias 0)."""
    db = sqlite3.connect(os.path.join(ENGINE, 'vendor', 'BabelCDB', 'cards.cdb'))
    out = {}
    for code, name in db.execute('select d.id, t.name from datas d join texts t on t.id = d.id where d.alias = 0 order by d.id'):
        out.setdefault(name, code)
    with open(os.path.join(ENGINE, 'added-cards.json'), encoding='utf-8') as f:
        for c in json.load(f)['cards']:
            out[c['name']] = c['passcode']
    return out


def conf(rows, codes):
    """The EDOPro list: `!Revival Season`, then each restricted card's `passcode copies --name`."""
    missing = [name for name, *_ in rows if name not in codes]
    if missing:
        sys.exit('cards the data has no passcode for: ' + ', '.join(missing))
    lines = ['#[%s]' % NAME, '!%s' % NAME, '# Written by tools/engine/banlist.py from engine/added/banlist.tsv: edit the table.']
    for group, title, _ in GROUPS:
        listed = [(name, copies) for name, copies, g, _, _ in rows if g == group and copies < 3]
        if listed:
            lines.append('#%s' % title)
            lines += ['%d %d --%s' % (codes[name], copies, name) for name, copies in listed]
    off = [(name, n) for name, _, _, _, n in rows if n is not None]
    if off:
        lines.append('#With More Cards off (#146): the server reads these, EDOPro skips them')
        lines += ['#more-off %d %d --%s' % (codes[name], n, name) for name, n in off]
    return '\n'.join(lines) + '\n'


def page(rows):
    """docs/banlist.md: each group's cards, with why."""
    out = ['# Revival Season: the banlist', '',
           'The server\'s default banlist since the release after v0.1.60: one list for every card of the game, the Duel '
           'Monsters, GX and 5D\'s cards it shipped with and the ones this project added, judged on what each card does '
           'here (the Synchro, Fusion and Ritual era, without Xyz, Pendulum or Link). It forbids only three cards, the ones that '
           'break the duel or the match itself; the other strong cards are Limited. A card with an anime version is judged '
           'by the stronger of the two, as one entry: with anime cards on, the anime one plays. '
           '`tools/engine/banlist-review.py` shortlists the anime cards worth a look. A host can still pick another (`login-regulation`, [guide](guide.md#live-settings)) and a player '
           'their own (Edit Deck → Change Regulations). Its table is `engine/added/banlist.tsv`.', '']
    for group, title, intro in GROUPS:
        listed = [(name, reason) for name, _, g, reason, _ in rows if g == group]
        out += ['## %s' % title, '', intro, '', '| Card | Why |', '| --- | --- |']
        out += ['| %s | %s |' % (name.replace('|', '\\|'), reason.replace('|', '\\|')) for name, reason in listed]
        out.append('')
    off = [(name, copies, n) for name, copies, _, _, n in rows if n is not None]
    if off:
        out += ['## With More Cards off', '',
                'A host can keep the cards the game never had out of play (both Boosters groups off, [added cards](added-cards.md#the-card-switches)). '
                'These rows exist only because of those cards, so they go back to their copies without them.', '',
                '| Card | Copies | Without More Cards |', '| --- | --- | --- |']
        out += ['| %s | %d | %d |' % (name.replace('|', '\\|'), copies, n) for name, copies, n in off]
        out.append('')
    return '\n'.join(out)


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('--check', action='store_true', help='fail if the list or the page is not what the table makes')
    a = p.parse_args(argv)
    if not os.path.isfile(os.path.join(ENGINE, 'vendor', 'BabelCDB', 'cards.cdb')):
        raise SystemExit('the pinned data is missing: run engine/fetch.sh')
    rows = read_table()
    made = {CONF: conf(rows, passcodes()), PAGE: page(rows)}
    if a.check:
        stale = [os.path.relpath(f, ROOT) for f, text in made.items() if not os.path.isfile(f) or open(f, encoding='utf-8').read() != text]
        if stale:
            sys.exit('out of date (run tools/engine/banlist.py): ' + ', '.join(stale))
        print('the banlist is current')
        return
    for f, text in made.items():
        with open(f, 'w', encoding='utf-8') as h:
            h.write(text)
    print('wrote %s and %s: %d cards' % (os.path.relpath(CONF, ROOT), os.path.relpath(PAGE, ROOT), len(rows)))


if __name__ == '__main__':
    main()
