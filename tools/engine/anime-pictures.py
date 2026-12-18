#!/usr/bin/env python3
"""Builds engine/anime/pictures.tsv, the list of the anime card pictures Desktop can fetch (issue #60): per card its Konami
id, the anime passcode to ask ProjectIgnis' picture server for (0 when the card has none) and the official passcode whose
normal picture stands in when the server has no anime one. The list holds no image and is compiled into Desktop
(crates/yo3-launcher/src/art/get.rs). The source is engine/anime-cards.json, so the one reviewed map decides which cards
have a picture, and engine/added-cards.json: the cards the game never had (#75) have no picture of their own, so each is
asked by its official passcode (anime 0); `--check` compares the committed list with a fresh build.

It also builds engine/anime/fields.tsv: the duel field pictures Desktop fetches with them (EDOPro's `field/<passcode>.png`),
one per added Field Spell (kind 13, subtype 2 in word b: the game has none for a card it never had), by the passcode its
card picture is fetched by."""
import argparse
import json
import os
import re
import sqlite3
import sys

ENGINE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'engine')
OUT = os.path.join(ENGINE, 'anime', 'pictures.tsv')
FIELDS = os.path.join(ENGINE, 'anime', 'fields.tsv')


BOSS_DUEL = range(95000000, 95000043)  # tools/engine/added-cards.py BOSS_DUEL: EDOPro's Boss Duel cards


def stands_for(card):
    """The card a Boss Duel card stands for, by its text's "-I activate "Toon World"!-", or None."""
    m = re.search(r'-I (?:Summon|activate) "([^"]+)"', card.get('desc', ''))
    return m and m.group(1)


def boss_pictures(cards, added):
    """A Boss Duel card's picture is the card it stands for: EDOPro's own is a stand-in drawing (the Millennium Eye). By that
    card's name among the cards with a picture (the game's anime cards, the added ones), then by its anime card's name in
    ProjectIgnis' unofficial database, then the printed card's; a card found nowhere (a Token) keeps its own."""
    by_name = {}
    for c in added:
        if c['passcode'] not in BOSS_DUEL:
            by_name.setdefault(c['name'], (c['passcode'] if c.get('anime_only') else 0, c['passcode']))
    for c in cards:
        if c.get('name'):
            by_name[c['name']] = (int(c.get('anime') or 0), int(c.get('official') or 0))
    db = sqlite3.connect(os.path.join(ENGINE, 'vendor', 'BabelCDB', 'cards-unofficial.cdb'))
    official = sqlite3.connect(os.path.join(ENGINE, 'vendor', 'BabelCDB', 'cards.cdb'))
    out = {}
    for c in added:
        name = c['passcode'] in BOSS_DUEL and stands_for(c)
        if not name:
            continue
        if name in by_name:
            out[c['cid']] = by_name[name]
            continue
        row = db.execute('select id from texts where name in (?, ?)', (name, name + ' (Anime)')).fetchone()
        if row:
            out[c['cid']] = (row[0], row[0])
            continue
        row = official.execute('select id from texts where name = ?', (name,)).fetchone()
        if row:
            out[c['cid']] = (0, row[0])
    return out


def build(data, added=()):
    lines = ['cid\tanime\tofficial']
    mapped = {c['cid'] for c in data['cards']}
    # An added card with an anime version is in the map already: its anime picture, the official one standing in.
    # An anime-only added card has only its anime picture: its passcode both ways.
    cards = list(data['cards']) + [{'cid': c['cid'], 'anime': c['passcode'] if c.get('anime_only') else 0, 'official': c['passcode']}
                                   for c in added if c['cid'] not in mapped]
    boss = boss_pictures(data['cards'], added)
    for c in cards:
        if c['cid'] in boss:
            c['anime'], c['official'] = boss[c['cid']]
    for card in sorted(cards, key=lambda c: c['cid']):
        anime, official = int(card.get('anime') or 0), int(card.get('official') or 0)
        if not anime and not official:
            sys.exit('card %s has no passcode to fetch a picture by' % card['cid'])
        lines.append('%d\t%d\t%d' % (card['cid'], anime, official))
    return '\n'.join(lines) + '\n'


def field_spell(card):
    """A Field Spell by its row's word b: kind 13 (Spell), subtype 2 (Field), as the game's own Field Spells have it."""
    return (card['b'] >> 3) & 0x1F == 13 and (card['b'] >> 16) & 7 == 2


def build_fields(added, data=None):
    lines = ['cid\tpasscode']
    boss = boss_pictures(data['cards'], added) if data else {}
    for card in sorted((c for c in added if field_spell(c)), key=lambda c: c['cid']):
        lines.append('%d\t%d' % (card['cid'], (boss.get(card['cid']) or (0, card['passcode']))[0] or card['passcode']))
    return '\n'.join(lines) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--check', action='store_true', help='compare the committed list with a fresh build')
    args = parser.parse_args()
    with open(os.path.join(ENGINE, 'anime-cards.json'), encoding='utf-8') as f:
        anime = json.load(f)
    added = []
    if os.path.exists(os.path.join(ENGINE, 'added-cards.json')):
        with open(os.path.join(ENGINE, 'added-cards.json'), encoding='utf-8') as f:
            added = json.load(f)['cards']
    outputs = [(OUT, build(anime, added)), (FIELDS, build_fields(added, anime))]
    if args.check:
        for path, text in outputs:
            with open(path, encoding='utf-8') as f:
                if f.read() != text:
                    sys.exit('engine/anime/%s is out of date: run tools/engine/anime-pictures.py' % os.path.basename(path))
        return
    for path, text in outputs:
        with open(path, 'w', encoding='utf-8') as f:
            f.write(text)


if __name__ == '__main__':
    main()
