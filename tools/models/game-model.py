#!/usr/bin/env python3
"""Opens one of the game's own 25 characters in Blender, to study how the game builds and paints its characters: the body's
starter (its rig, the game's 53 animations with their cut-in cameras, yo3_motion.py) with the game's whole model of that
character in it, every mesh textured and weighted as the game has it (docs/designer-guide.md, "Study the game's own characters").

    python3 tools/models/game-model.py --body 5            (Pegasus)
    python3 tools/models/game-model.py --npc Dartz          (the body a custom character stands on)
    task models:game -- --body 0                            (Yami Yugi)

Writes logs/models/game/npNNN.blend. It is made from your game install and holds Konami's meshes and pictures: it stays in
logs/ (ignored by git) and is never committed or shared. `--force` makes it again."""
import os, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import modelkit as mk


def main(argv):
    if not argv or '-h' in argv or '--help' in argv:
        print(__doc__); return 0 if argv else 2
    opt = lambda k, d=None: argv[argv.index(k) + 1] if k in argv else d
    if opt('--npc'):
        body = int(mk.npc(opt('--npc'))[0].get('body', 5))
    elif opt('--body') is not None:
        body = int(opt('--body'))
    else:
        print('give --body N (0-24) or --npc NAME', file=sys.stderr); return 2
    if not 0 <= body <= 24: print('the game has bodies 0 to 24', file=sys.stderr); return 2
    game = mk.game_dir(opt('--game-dir'))
    if not game: print('the game folder was not found (--game-dir, or $YO3_GAME_DIR)', file=sys.stderr); return 1
    out = os.path.join(mk.WORK, 'game', 'np%03d.blend' % body)
    if os.path.exists(out) and '--force' not in argv:
        print('%s exists: open it, or --force to make it again' % out); return 0
    starter = os.path.join(mk.WORK, 'starter', 'yo3-starter-np%03d.blend' % body)
    if not os.path.isfile(starter):
        r = subprocess.run([sys.executable, os.path.join(HERE, 'starter.py'), '--donor', str(body), '--game-dir', game], capture_output=True, text=True)
        if r.returncode: print((r.stdout + r.stderr)[-2500:], file=sys.stderr); return 1
    os.makedirs(os.path.dirname(out), exist_ok=True)
    shutil.copyfile(starter, out)
    r = subprocess.run(['blender', '--background', out, '--python', os.path.join(HERE, 'gamemodel.blender.py'), '--', '--body', str(body),
                        '--game-dir', game, '--save'], capture_output=True, text=True)
    lines = [l for l in (r.stdout + r.stderr).splitlines() if l.startswith(('game:', 'saved'))]
    if r.returncode or not any(l.startswith('saved') for l in lines): print((r.stdout + r.stderr)[-2500:], file=sys.stderr); return 1
    print('\n'.join(lines))
    print('open it in Blender; Text editor > yo3_motion.py plays the game\'s sets on it (Numpad 0: the cut-in camera)')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
