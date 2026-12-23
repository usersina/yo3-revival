#!/usr/bin/env python3
"""tools/client/card-sweep.py: the decks it makes and the preview it reads (no game)."""
import importlib.util
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location('card_sweep', Path(__file__).with_name('card-sweep.py'))
sweep = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(sweep)


class CardSweep(unittest.TestCase):
    def test_every_card_but_the_tokens_is_in_one_deck(self):
        types = {**{c: 0x21 for c in range(1, 131)}, **{c: 0x41 for c in range(131, 148)}, 148: 0x4011}
        made = sweep.decks(list(range(1, 149)), types)
        self.assertEqual([(len(m), len(e)) for m, e in made], [(60, 15), (60, 2), (10, 0)])
        self.assertEqual(sorted(c for m, e in made for c in m + e), list(range(1, 148)))

    def test_the_newest_preview_is_read_with_its_call(self):
        calls = ['respond(97, 14, -1, "", 0, 0, 0, 0)', 'respond(98, 40, 2, 24, 0, 5, 9)', 'respond(99, 7)', 'respond(100, 0, 0, 0)',
                 'respond(198, 60, 2, 44, 0, 5, 9)', 'respond(199, 7)', 'respond(200, 7, 3, 4)']
        self.assertEqual(sweep.previewed(calls), (198, (60, 7)))
        self.assertEqual(sweep.previewed(calls[:4]), (98, (40, 0)))
        self.assertIsNone(sweep.previewed(calls[:1]))
        self.assertIsNone(sweep.previewed(calls[:-1]), 'the Extra Deck has not come yet')

    def test_the_decks_are_found_by_name(self):
        """The game lists ten decks on a first start, whatever the account has: a row's number says nothing."""
        calls = ['respond(2, 10)', 'respond(3, 0, 0, "11 sweep", true)', 'respond(4, 1, 1, "Starter Deck", true)',
                 'respond(0, 7145, 1, 0)', 'respond(90, 0, 7145, "9704_1", 0, 1, 0, false)']
        self.assertEqual(sweep.listed(calls), {'11 sweep': 0, 'Starter Deck': 1})


if __name__ == '__main__':
    unittest.main()
