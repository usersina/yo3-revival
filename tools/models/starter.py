#!/usr/bin/env python3
"""Makes the designer's starter file from the player's own game files: the reference rig, a reference body and face in the bind
pose, the picker's camera frame, the part collections and material slots (tools/models/make-starter.py says what is in it).

    python3 tools/models/starter.py [--donor N] [--out FILE.blend] [--game-dir DIR] [--no-motion]          task models:starter

`--donor N` (0-24, default 5) makes the file for another of the game's 25 bodies: its own skeleton (bind positions, face and
hair joints), the master's cape, skirt and collar joints it lacks, its picker camera and its own body and head as the
reference (docs/3d/donors-and-figures.md, "Which donor"). The files are `rig-npNNN` and `yo3-starter-npNNN.blend`.

The game's motion goes in too (tools/models/motion.py: the 53 animation sets as actions, the cut-in camera, the janken hands'
visibility; `--no-motion` leaves it out). Writes logs/models/starter/yo3-starter-npNNN.blend (ignored by git: it holds Konami's skeleton and meshes) and the rig beside it
(logs/models/rig). Needs Blender 4.2+ on the PATH and the game installed."""
import os, subprocess, sys
import modelkit as mk


def main(argv):
    if '-h' in argv or '--help' in argv:
        print(__doc__); return 0
    donor = int(argv[argv.index('--donor') + 1]) if '--donor' in argv else 5
    out = argv[argv.index('--out') + 1] if '--out' in argv else os.path.join(mk.WORK, 'starter', 'yo3-starter-np%03d.blend' % donor)
    game = mk.game_dir(argv[argv.index('--game-dir') + 1] if '--game-dir' in argv else None)
    if not game: sys.exit('the game folder was not found (--game-dir, or $YO3_GAME_DIR)')
    mk.ensure_rig(game, donor=donor)
    blend = os.path.join(mk.WORK, 'rig', mk.rig_stem(donor) + '.blend')
    r = subprocess.run(['blender', '--background', blend, '--python', os.path.join(mk.HERE, 'make-starter.py'), '--', '--out', out, '--game-dir', game, '--donor', str(donor)],
                       capture_output=True, text=True)
    if r.returncode or not os.path.isfile(out):
        sys.exit('blender failed:\n' + (r.stdout + r.stderr)[-2500:])
    if '--no-motion' not in argv:
        # the game's motion in the starter: every set as an action, the cut-in camera, the hands' visibility (motion.py)
        r = subprocess.run([sys.executable, os.path.join(mk.HERE, 'motion.py'), out, '--donor', str(donor), '--game-dir', game], capture_output=True, text=True)
        if r.returncode: sys.exit('the motion failed:\n' + (r.stdout + r.stderr)[-2500:])
        print(r.stdout.strip().splitlines()[0])
    print('starter:', out)
    print('rig:    ', os.path.join(mk.WORK, 'rig', mk.rig_stem(donor) + '.glb'))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
