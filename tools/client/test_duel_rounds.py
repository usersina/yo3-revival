#!/usr/bin/env python3
"""tools/client/duel-rounds.py: what it reads of the UI probe and the game's log (no game)."""
import importlib.util
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location('duel_rounds', Path(__file__).with_name('duel-rounds.py'))
rounds = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(rounds)


class FakeClient:
    """A game that shows `states` one after the other and has `log`."""
    def __init__(self, states, log=''):
        self.states, self.text, self.did = list(states), log, []

    def __call__(self, *args):
        self.did.append(args)

    def ui(self):
        return self.states.pop(0) if len(self.states) > 1 else self.states[0]

    def log(self):
        return self.text

    def crash(self):
        return 'crash: exception 0xc0000005' if 'crash: ' in self.text else None


def flash(*calls):
    return {'flash': [{'call': c, 'ago_ms': ago} for c, ago in calls]}


class DuelRounds(unittest.TestCase):
    def setUp(self):
        rounds.time.sleep = lambda s: None

    def test_a_call_from_before_the_step_does_not_count(self):
        state = flash(('Janken.beginJanken()', 9000), ('Janken.selectFirst()', 200))
        self.assertFalse(rounds.called(state, 'beginJanken', 5000))
        self.assertTrue(rounds.called(state, 'beginJanken', 9500))
        self.assertEqual(rounds.newest(state, 'Janken.', 9500), 'Janken.selectFirst()')
        self.assertEqual(rounds.newest(state, 'Janken.', 100), '')

    def test_the_janken_is_answered_and_the_loading_duel_clicked(self):
        for call, at in (('Janken.beginJanken()', rounds.ROCK), ('Janken.selectJanken()', rounds.ROCK), ('Janken.selectFirst()', rounds.FIRST),
                         ('Janken.endScene()', rounds.PILE)):
            client = FakeClient([{}])
            rounds.Rounds(client).janken(flash((call, 10)))
            self.assertEqual(client.did, [('click', *at)], call)

    def test_a_pick_the_lobby_missed_is_made_again(self):
        client = FakeClient([{}])
        lobby = rounds.Rounds(client)
        lobby.picks = iter([1, 1, 2]).__next__
        lobby.add((1, 2), (3, 4))
        self.assertEqual(client.did, [('click', 1, 2), ('click', 3, 4)] * 2)
        lobby.picks = lambda: 1
        with self.assertRaisesRegex(rounds.Failed, 'never picked'):
            lobby.add((1, 2), (3, 4))

    def test_a_crash_and_a_step_that_never_comes_fail(self):
        with self.assertRaisesRegex(rounds.Failed, 'the game ended'):
            rounds.Rounds(FakeClient([{}], 'crash: exception')).wait('it', lambda s: True, 5)
        with self.assertRaisesRegex(rounds.Failed, 'it never came'):
            rounds.Rounds(FakeClient([{}])).wait('it', lambda s: False, 0.01)

    def test_a_partner_left_on_the_stage_fails(self):
        made, gone = "[YO3 MOD] tag hall: a partner's model made", "[YO3 MOD] tag hall: the partner's model goes with Kaiba Corporation's scene"
        rounds.Rounds(FakeClient([{}], '\n'.join([made, gone] * 2))).partner_gone()
        for log in ('', '\n'.join([made, made, gone])):
            with self.assertRaises(rounds.Failed):
                rounds.Rounds(FakeClient([{}], log)).partner_gone()

    def test_a_select_deck_that_shows_fails(self):
        confirmed, shown = '[YO3 MOD] tag hall: your deck confirmed', '[YO3 MOD] tag hall: Select Deck shown, the deck was not taken'
        rounds.Rounds(FakeClient([{}], confirmed)).deck_hidden()
        for log in ('', confirmed + shown):
            with self.assertRaises(rounds.Failed):
                rounds.Rounds(FakeClient([{}], log)).deck_hidden()

    def test_the_newest_jankens_partner_is_read(self):
        log = ('"msg":"tag: janken partner 1: Mai Valentine, face img://data/face/np004f0.png\\r"}\n'
               '"msg":"tag: janken partner 0: Joey Wheeler, face img://data/face/np003f0r.png\\r"}\n'
               '"msg":"tag: janken partner 1: Maximillion Pegasus, face img://data/face/np005f0.png\\r"}\n')
        self.assertEqual(rounds.janken_partner(log), ('Maximillion Pegasus', 'img://data/face/np005f0.png'))
        self.assertIsNone(rounds.janken_partner(''))


if __name__ == '__main__':
    unittest.main()
