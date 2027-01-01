#!/usr/bin/env python3
"""Two tag duels in a row through the real game, from the lobby to Next and back, the way players break them: a start left
by the Back arrow, OK pressed at once on Select Deck, clicks while the duel loads, another partner in the second duel.
Everything that crashed a released version of the connection DLL so far needed one of these, and no test played a duel to
its end. Run it before a release, on the DLL as the release builds it (tools/release/game-check.py does both).

    YO3_MOD_BUILD=tools/mod/build-ci tools/client/duel-rounds.py       about 4 minutes

Needs YO3_INSTANCE (b, c...: a private display and prefix, never the default one), the release builds and the game. Starts
a scratch server of its own and stops it. It fails when the game ends, a step never comes, a partner's 3D model outlives
its stage, the second duel shows the first one's partner or the server's duel check finds a difference. Screenshots of each
janken and duel: logs/<instance>/shots/rounds-*.png.
"""
import argparse
import os
import re
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from game_client import Client, admin, scratch_server  # noqa: E402

# The 1024x768 frame's positions.
HALL, START, BACK = (880, 200), (512, 583), (270, 27)
MY_PARTNER, LEADER, THEIR_PARTNER = (188, 512), (836, 245), (836, 512)  # an empty seat's "add a computer"
CHANGE_THEIRS = (794, 512)
JOEY, KAIBA, MAI, PEGASUS = (400, 243), (400, 203), (400, 283), (400, 363)  # the character list's rows
TALK, YES, DECK_OK = (315, 200), (270, 277), (393, 533)
ROCK, FIRST, PILE = (350, 470), (510, 293), (930, 385)
END_PHASE, NEXT = (797, 240), (600, 513)
EMPTY_ZONE = (420, 300)
PLAYER = 'TestPlayer1'


class Failed(Exception):
    pass


def called(state, text, within_ms):
    """Whether a Flash call containing `text` was made in the last `within_ms`."""
    return any(text in c['call'] and c['ago_ms'] <= within_ms for c in state.get('flash', []))


def newest(state, prefix, within_ms):
    """The newest Flash call of the last `within_ms` that starts with `prefix`, or ''."""
    return next((c['call'] for c in reversed(state.get('flash', [])) if c['call'].startswith(prefix) and c['ago_ms'] <= within_ms), '')


def has(state, component):
    return any(component in c['class'] for c in state.get('components', []))


def janken_partner(log):
    """The opponents' partner at the newest janken: (name, face picture)."""
    found = re.findall(r'janken partner 1: ([^,"]+), face ([^\\"]+)', log)
    return found[-1] if found else None


def models(log):
    """How many partner models were put on Kaiba Corporation's stage, and how many went with it."""
    return log.count("a partner's model made"), log.count("the partner's model goes with")


class Rounds:
    def __init__(self, client):
        self.client, self.mark, self.duels = client, time.monotonic(), 0

    def step(self, what):
        print(what, flush=True)
        self.mark = time.monotonic()

    def since(self):
        return int((time.monotonic() - self.mark) * 1000) + 300

    def wait(self, what, there, seconds, meanwhile=None):
        """Waits for `there` (of the UI probe's state, since the step began), doing `meanwhile` between two looks."""
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if crash := self.client.crash():
                raise Failed(f'the game ended: {crash}')
            state = self.client.ui()
            if there(state):
                return
            if meanwhile:
                meanwhile(state)
            time.sleep(0.5)
        raise Failed(f'{what} never came ({seconds} s)')

    def click(self, at, *times):
        self.client('click', *at, *times)

    def picks(self):
        """How many computers the lobby asked the server for."""
        return Path(self.client.folder, 'server.log').read_text(errors='replace').count('"tag":"npc|')

    def add(self, seat, row):
        """A computer picked for a seat. The lobby takes no click while it fades in, longer on a busy machine: again then."""
        before = self.picks()
        for _ in range(8):
            for at in (seat, row):
                self.click(at)
                time.sleep(1.5)
            if self.picks() > before:
                return
        raise Failed(f'the computer at {row} was never picked for the seat at {seat}')

    def lobby(self):
        self.wait('the lobby, ready to start', lambda s: called(s, 'Ready to start.', self.since()), 60,
                  lambda s: has(s, 'SelectNpcScene') and self.click(TALK))
        time.sleep(1)

    def stage(self):
        """START, again every few seconds while the lobby stands: it takes no click while it fades in (see `add`)."""
        self.click(START)
        pressed = time.monotonic()

        def again(state):
            nonlocal pressed
            if not has(state, 'SelectNpcScene') and time.monotonic() - pressed > 6:
                print('  START took no click; again', flush=True)
                self.click(START)
                pressed = time.monotonic()
        self.wait('Kaiba Corporation', lambda s: has(s, 'SelectNpcScene') and called(s, 'setSpeech', self.since()), 60, again)
        time.sleep(1)

    def janken(self, state):
        call = newest(state, 'Janken.', self.since())
        if call.startswith(('Janken.beginJanken', 'Janken.selectJanken')):
            self.click(ROCK)
        elif call.startswith('Janken.selectFirst'):
            self.click(FIRST)
        else:
            self.click(PILE)  # the duel loads: a click there reached the last duel's scene (v0.1.84)

    def duel(self, name, quick):
        self.step(f'{name}: start')
        self.stage()
        self.wait('the Start Duel? question', lambda s: called(s, 'showDialog', self.since()), 60, lambda s: self.click(TALK))
        self.step(f'{name}: Select Deck, OK ' + ('at once' if quick else 'left to the add-on'))
        self.click(YES)
        if quick:
            self.click(DECK_OK, 25)  # its screen was gone when the DLL pressed OK too (v0.1.86)
        self.wait('the janken', lambda s: called(s, 'Janken.beginJanken', self.since()), 60)
        self.deck_hidden()
        time.sleep(1)
        self.client('shot', f'rounds-{name}-janken')
        self.wait('the duel', lambda s: has(s, 'DuelScene') and called(s, 'ModeChange', self.since()), 180, self.janken)
        self.step(f'{name}: the duel')
        time.sleep(3)
        self.client('shot', f'rounds-{name}-duel')
        admin(self.client.folder, 'dev', PLAYER, 'lp 0 opp')
        self.wait("the opponents' LP at 0", lambda s: called(s, 'setLp(1, 0)', self.since()), 240,
                  # The server takes the command between two questions: "Activate the effect of a card?" is passed.
                  lambda s: self.client('rclick', *EMPTY_ZONE))
        self.step(f'{name}: won, then Next')
        self.wait('the result', lambda s: called(s, f'"{PLAYER}", 0, 1', self.since()), 90, lambda s: self.click(END_PHASE))
        time.sleep(3)
        self.wait('Kaiba Corporation after Next', lambda s: has(s, 'SelectNpcScene'), 60, lambda s: self.click(NEXT))
        self.lobby()

    def play(self):
        self.step('the lobby: Joey with you, Kaiba and Mai against you')
        self.click(HALL)
        time.sleep(5)
        for seat, row in ((MY_PARTNER, JOEY), (LEADER, KAIBA), (THEIR_PARTNER, MAI)):
            self.add(seat, row)
        self.lobby()
        self.step('a start left by the Back arrow')
        self.stage()
        self.mark = time.monotonic()
        self.click(BACK)
        self.wait('the lobby after the Back arrow', lambda s: not has(s, 'SelectNpcScene'), 30)
        self.lobby()
        self.partner_gone()
        self.duel('first', quick=True)
        self.step('Pegasus instead of Mai')
        self.add(CHANGE_THEIRS, PEGASUS)
        self.lobby()
        self.duel('second', quick=False)
        name, face = janken_partner(self.client.log()) or (None, '')
        if name != 'Maximillion Pegasus' or 'np005' not in face:
            raise Failed(f"the second janken's partner is {name} with {face}, not Pegasus with np005")
        self.partner_gone()

    def deck_hidden(self):
        """The deck was chosen in the lobby: the game's Select Deck stayed under its black cover."""
        self.duels += 1
        log = self.client.log()
        if 'Select Deck shown' in log or log.count('your deck confirmed') != self.duels:
            raise Failed(f"Select Deck showed, or its OK was not the add-on's, by duel {self.duels}")

    def partner_gone(self):
        made, gone = models(self.client.log())
        if not made or made != gone:
            raise Failed(f"{made} partner models were made and {gone} went with their stage: one stays in the 3D scene")


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('--port', type=int, default=19743)
    p.add_argument('--http', type=int, default=19780)
    args = p.parse_args(argv)
    if not os.environ.get('YO3_INSTANCE'):
        p.error('set YO3_INSTANCE (b, c...): the default display may be somebody\'s game')
    began = time.monotonic()
    with scratch_server(1, args.port, args.http, '--duel-lp', '1000', '--duel-check') as folder:
        admin(folder, 'set', 'debug-duels', 'on')
        client = Client(folder, 1)
        try:
            client.start()
            Rounds(client).play()
            drift = [line for line in Path(folder, 'server.log').read_text(errors='replace').splitlines()
                     if 'ERROR' in line or 'panicked' in line]
            if drift:
                raise Failed(f'the server: {drift[0][:300]}')
        except Failed as why:
            client('shot', 'rounds-failed')
            print(f'FAILED: {why}\nlogs: {folder} (server.log, logs/sessions), screenshot rounds-failed', file=sys.stderr)
            return 1
        finally:
            client('stop')
    print(f'PASS: two tag duels in a row, to Next and back ({time.monotonic() - began:.0f} s)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
