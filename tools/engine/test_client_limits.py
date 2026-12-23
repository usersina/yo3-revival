#!/usr/bin/env python3
"""What we add still fits what the game (with the connection DLL) has room for: docs/client-internals.md, "What the game
holds a fixed number of". The bounds are read from the DLL's own sources, the content from the files the game's data is
made of. Hermetic: CI runs it, without the game. A new kind of growing content gets its bound here."""
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ADDED = ROOT / 'engine/added'
GROUPS = ('legacy-boosters', 'future-boosters', 'legacy-episodes', 'future-episodes')


def bound(file, name):
    """The number a `#define NAME 0x...` of the DLL has."""
    found = re.search(rf'^#define {name} (0x[0-9a-fA-F]+|\d+)u?\b', (ROOT / 'tools/mod' / file).read_text(), re.M)
    assert found, f'{file} has no #define {name}'
    return int(found[1], 0)


def card_rows():
    """(row, Konami id, file) of every added card."""
    for group in GROUPS:
        for line in (ADDED / f'{group}.tsv').read_text(encoding='utf-8').splitlines():
            cells = line.split('\t')
            if cells[0].isdigit():
                yield int(cells[0]), [int(c) for c in cells[1:3] if c.isdigit()], group


class ClientLimits(unittest.TestCase):
    def test_every_card_row_has_room(self):
        """The game's own tables stopped at 0x2000 and a card past them broke it (#151, #152)."""
        rows = [row for row, _, _ in card_rows()]
        self.assertGreater(len(rows), 4000, 'the card files were read')
        room = min(bound('card-rows-logic.h', 'YO3_ROWS'), bound('card-tags.h', 'CARD_TAGS_ROWS'))
        self.assertLess(max(rows), room, 'make room in tools/mod/card-rows.h and card-tags.h before adding more cards')
        self.assertEqual(len(rows), len(set(rows)), 'a row used twice')

    def test_every_card_has_an_id_of_14_bits(self):
        """The id the client knows: the stand-in when there is one (the last of the two columns)."""
        for row, ids, group in card_rows():
            self.assertTrue(ids and 0 < ids[-1] < 0x4000, f'{group} row {row}: {ids}')

    def test_every_character_has_a_slot_and_experience(self):
        slots = [int(p.name.split('-')[0]) for p in (ADDED / 'npcs/custom').glob('*.json')]
        self.assertGreater(len(slots), 30)
        self.assertLess(max(slots), bound('card-profile.h', 'NPC_SLOTS'))
        self.assertLessEqual(122 + 3 * max(slots), bound('card-profile.h', 'NPC_MAX_ID'))


if __name__ == '__main__':
    unittest.main()
