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



class Kept(unittest.TestCase):
    def test_a_type_the_client_cant_show_and_skipped_names_are_never_candidates(self):
        rows = [(1, 0, 0x93, 0x21, 0x1000000, 'Cyberse Magician'), (2, 0, 0x93, 0x21, 0x40, 'Cyber Dragon Nova')]
        self.assertEqual(ac.shown(rows), [(2, 0, 0x93, 0x21, 'Cyber Dragon Nova')])
        named = {'Xyz Energy': ('skip', '', 'Xyz'), 'Dark Magician': ('in', '', '')}
        self.assertEqual(ac.never(named), {'Xyz Energy'})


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


class Supporters(unittest.TestCase):
    CONSTANTS = {'SET_HERO': HERO, 'SET_ELEMENTAL_HERO': E_HERO, 'SET_SPEEDROID': SPEEDROID, 'SET_FUSION': FUSION}

    def find(self, cards, scripts={}, texts={}):
        return ac.supporter_candidates(cards, set(), set(), DECISIONS, scripts, texts, self.CONSTANTS)

    def test_a_card_in_no_archetype_that_works_with_an_in_one_by_script_or_by_text(self):
        cards = [card(10, 'Favorite Hero'), card(11, 'H.E.R.O. Flash!'), card(12, 'Mask Charge')]
        scripts = {10: [HERO], 11: [E_HERO]}  # Mask Charge's script lists nothing; its text names the archetype
        found = self.find(cards, scripts, {12: 'Target 1 "HERO" monster'})
        self.assertEqual(found, {HERO: ['Favorite Hero', 'H.E.R.O. Flash!', 'Mask Charge']})

    def test_archetype_members_later_series_out_archetypes_and_unshowable_kinds_are_left_out(self):
        cards = [card(10, 'Elemental HERO Neos Alius', E_HERO), card(11, 'Speedlift'), card(12, 'Fusion Gate'),
                 card(13, 'Xyz Change Tactics', kind=0x800021), card(14, 'Hi-Speedroid Kendama', SPEEDROID)]
        scripts = {10: [HERO], 11: [SPEEDROID], 12: [FUSION], 13: [HERO], 14: [HERO]}
        self.assertEqual(self.find(cards, scripts), {})

    def test_a_quoted_name_becomes_its_constant(self):
        self.assertEqual([ac.constant_of(q) for q in ('Blue-Eyes', 'T.G.', 'Six Samurai')],
                         ['SET_BLUE_EYES', 'SET_TG', 'SET_SIX_SAMURAI'])
        self.assertEqual(ac.listed_series('s.listed_series={SET_HERO,0x46}', self.CONSTANTS), [HERO, FUSION])


class Generic(unittest.TestCase):
    def find(self, cards, konami, later=False):
        return ac.generic_candidates(cards, {1}, {'Added Card'}, DECISIONS, konami, later)

    def test_a_card_in_no_archetype_from_before_the_first_xyz_in_konami_id_order(self):
        cards = [card(1, 'Game Card'), card(10, 'Maxx "C"'), card(11, 'Droll & Lock Bird'), card(12, 'Gagaga Magician', kind=0x800021),
                 card(13, 'Tour Guide From the Underworld'), card(14, 'Fusion Gate', FUSION)]
        konami = {1: 4000, 10: 9300, 11: 9200, 12: 9575, 13: 9702, 14: 9100}
        self.assertEqual(self.find(cards, konami), (9575, ['Fusion Gate', 'Droll & Lock Bird', 'Maxx "C"']))
        self.assertEqual(self.find(cards, konami, later=True), (9575, ['Tour Guide From the Underworld']))

    def test_archetype_members_later_series_added_cards_and_cards_without_a_konami_id_are_left_out(self):
        cards = [card(12, 'Gagaga Magician', kind=0x800021), card(20, 'Elemental HERO Neos Alius', E_HERO),
                 card(21, 'Hi-Speedroid Kendama', SPEEDROID), card(22, 'Added Card'), card(23, 'Anime Only'),
                 card(24, 'Alt Art', alias=10), card(25, 'Token', kind=0x4011)]
        konami = {12: 9575, 20: 5000, 21: 5001, 22: 5002, 24: 5003, 25: 5004}
        self.assertEqual(self.find(cards, konami), (9575, []))


if __name__ == '__main__':
    unittest.main()
