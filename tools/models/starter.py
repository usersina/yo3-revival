#!/usr/bin/env python3
"""Makes the designer's starter file from the player's own game files: the reference rig, a reference body and face in the bind
pose, the picker's camera frame, the part collections and material slots (tools/models/make-starter.py says what is in it).

    python3 tools/models/starter.py [--out FILE.blend] [--game-dir DIR]          task models:starter

Writes logs/models/starter/yo3-starter-np005.blend (ignored by git: it holds Konami's skeleton and meshes) and the rig beside it
(logs/models/rig). Needs Blender 4.2+ on the PATH and the game installed."""
import os, subprocess, sys
import modelkit as mk


def main(argv):
    if '-h' in argv or '--help' in argv:
        print(__doc__); return 0
    out = argv[argv.index('--out') + 1] if '--out' in argv else os.path.join(mk.WORK, 'starter', 'yo3-starter-np005.blend')
    game = mk.game_dir(argv[argv.index('--game-dir') + 1] if '--game-dir' in argv else None)
    if not game: sys.exit('the game folder was not found (--game-dir, or $YO3_GAME_DIR)')
    mk.ensure_rig(game)
    blend = os.path.join(mk.WORK, 'rig', 'rig-np005.blend')
    r = subprocess.run(['blender', '--background', blend, '--python', os.path.join(mk.HERE, 'make-starter.py'), '--', '--out', out, '--game-dir', game],
                       capture_output=True, text=True)
    if r.returncode or not os.path.isfile(out):
        sys.exit('blender failed:\n' + (r.stdout + r.stderr)[-2500:])
    print('starter:', out)
    print('rig:    ', os.path.join(mk.WORK, 'rig', 'rig-np005.glb'))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
