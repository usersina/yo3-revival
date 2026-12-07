"""archetype-cards.py: which printed cards of the game's archetypes are candidates (hermetic: no pinned data)."""
import importlib.util
import os
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('archetype_cards', os.path.join(os.path.dirname(__file__), 'archetype-cards.py'))
ac = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ac)

HERO, E_HERO, ROID, SPEEDROID, FUSION = 0x8, 0x3008, 0x16, 0x2016, 0x46
DECISIONS = {HERO: ('in', 'HERO', ''), ROID: ('in', 'roid', ''), FUSION: ('out', 'Polymerization', 'generic'),
             SPEEDROID: ('block', '', 'ARC-V')}


def card(cid, name, *codes, alias=0, kind=0x21):
    setcode = 0
    for k, c in enumerate(codes):
        setcode |= c << (16 * k)
    return (cid, alias, setcode, kind, name)


class Candidates(unittest.TestCase):
    def test_an_archetypes_newer_cards_and_its_sub_archetypes(self):
        cards = [card(1, 'Elemental HERO Avian', E_HERO), card(2, 'Elemental HERO Brave Neos', E_HERO),
                 card(3, 'Destiny HERO - Decider', 0xc008)]
        found = ac.candidates(cards, game={1}, added=set(), decisions=DECISIONS)
        self.assertEqual(found, {HERO: ['Destiny HERO - Decider', 'Elemental HERO Brave Neos']})

    def test_out_archetypes_bring_nothing_and_blocked_ones_take_cards_away(self):
        cards = [card(1, 'Super Polymerization', FUSION), card(2, 'Drillroid', ROID),
                 card(3, 'Hi-Speedroid Chanbara', SPEEDROID), card(4, 'Fusion of the HEROes', FUSION, HERO)]
        found = ac.candidates(cards, game=set(), added=set(), decisions=DECISIONS)
        self.assertEqual(found, {ROID: ['Drillroid'], HERO: ['Fusion of the HEROes']})

    def test_cards_the_client_cant_show_alternative_art_and_added_cards_are_left_out(self):
        cards = [card(1, 'Xyz HERO', HERO, kind=0x800021), card(2, 'Link HERO', HERO, kind=0x4000021),
                 card(3, 'Pendulum HERO', HERO, kind=0x1000021), card(4, 'HERO Token', HERO, kind=0x4011),
                 card(5, 'Neos art', HERO, alias=6), card(7, 'Added HERO', HERO), card(8, 'Masked HERO Anki', 0xa008)]
        found = ac.candidates(cards, game=set(), added={'Added HERO'}, decisions=DECISIONS)
        self.assertEqual(found, {HERO: ['Masked HERO Anki']})

    def test_the_low_twelve_bits_must_match(self):
        # 0x1008 shares the HERO bit pattern's high bits but not its low twelve: not a HERO.
        self.assertTrue(ac.is_set(0x3008, 0x8))
        self.assertFalse(ac.is_set(0x3009, 0x8))
        self.assertFalse(ac.is_set(0x8, 0x3008))

    def test_archetypes_the_table_doesnt_decide_are_reported(self):
        cards = [card(1, 'A', HERO, 0x99), card(2, 'B', 0x77)]
        self.assertEqual(ac.unknown(cards, game={1}, decisions=DECISIONS), [0x99])

    def test_the_table_refuses_an_unknown_decision(self):
        with tempfile.NamedTemporaryFile('w', suffix='.tsv', delete=False) as f:
            f.write('setcode\tdecision\texample\treason\n0x0008\tmaybe\tHERO\t\n')
        try:
            with self.assertRaises(SystemExit):
                ac.read_decisions(f.name)
        finally:
            os.unlink(f.name)


if __name__ == '__main__':
    unittest.main()


class Named(unittest.TestCase):
    NAMED = {'Dark Magician': ('in', '', ''), 'Polymerization': ('out', '', 'staple'), 'Witchcrafter Seed': ('skip', '', '')}

    def find(self, cards, texts, game={1, 2, 3}):
        return ac.named_candidates(cards, game, set(), DECISIONS, self.NAMED, texts)

    def test_a_card_naming_an_in_card_is_a_candidate_and_an_out_card_brings_nothing(self):
        cards = [card(1, 'Dark Magician'), card(2, 'Polymerization'), card(10, 'Dark Magical Circle'),
                 card(11, 'Fluffal Bear')]
        found, undecided = self.find(cards, {10: 'Add 1 "Dark Magician".', 11: 'Add 1 "Polymerization".'})
        self.assertEqual((found, undecided), ({'Dark Magician': ['Dark Magical Circle']}, []))

    def test_skipped_namers_later_series_and_unshowable_kinds_are_left_out(self):
        cards = [card(1, 'Dark Magician'), card(10, 'Witchcrafter Seed'), card(11, 'Hi-Speedroid DM', SPEEDROID),
                 card(12, 'Xyz Magician', kind=0x800021)]
        texts = {10: '"Dark Magician"', 11: '"Dark Magician"', 12: '"Dark Magician"'}
        self.assertEqual(self.find(cards, texts), ({}, []))

    def test_named_game_cards_the_table_doesnt_decide_are_reported_and_other_names_ignored(self):
        cards = [card(3, 'Kuriboh'), card(10, 'Generation Next'), card(11, 'Odd')]
        found, undecided = self.find(cards, {10: 'a "Kuriboh"', 11: '"Not a game card" or "Odd"'})
        self.assertEqual((found, undecided), ({}, ['Kuriboh']))
