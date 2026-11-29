#!/usr/bin/env python3
"""Puts the game's motion into a character file (a .blend on the rig): each of the donor's 53 animation sets as an action on
`rig`, the cut-in camera keyed to each, and which janken hand the game shows frame by frame. Then the model is seen moving in
Blender as the game moves it (the text `yo3_motion.py` switches sets). docs/designer-guide.md, "See it move".

    python3 tools/models/motion.py FILE.blend [--npc NAME] [--donor N] [--out NEW.blend]
    task models:motion -- FILE.blend --npc Dartz

The motion comes from the game's files through the preview's own code (`cargo run -p yo3-data --example figure_motion`): the
donor's animations, the avatar master's for the cape, skirt, collar and hair joints, and the baked follow-through that swings
them. `--npc` takes the character's figure from engine/added/npcs.json at height and build 1 (the rig you model on is the
standard figure; the game scales the whole figure later); without it the figure is the doll with a cape, robe skirt, collar
and long hair, so every chain moves. FILE.blend is saved in place (Blender keeps the old one as FILE.blend1) unless `--out`.
Needs the game installed, Blender and the Rust toolchain. The motion files go in logs/models/motion/ (made from the game:
never committed)."""
import os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import modelkit as mk

# Every chain the rig has, moving: the doll's body and hands, a cape (mant_), a robe skirt (skirt_), a collar (eri_), long hair.
DEFAULT = 'avatar:own:doll,own:dartz_cape,own:robe_skirt,own:high_collar,own:dartz_hair,hands=own:doll'
SIZING = ('scale=', 'width=', 'head=')


def standard(figure):
    """The figure at the rig's own size: without its height, build and head size (the game applies them to the whole figure)."""
    return ','.join(i for i in figure.split(',') if not i.startswith(SIZING))


def main(argv):
    if not argv or '-h' in argv or '--help' in argv:
        print(__doc__); return 0 if argv else 2
    blend = os.path.abspath(argv[0])
    if not os.path.isfile(blend): print('no such file: ' + blend, file=sys.stderr); return 2
    opt = lambda k, d=None: argv[argv.index(k) + 1] if k in argv else d
    if opt('--npc'):
        who, _ = mk.npc(opt('--npc'))
        spec, donor, name = standard(who['figure']), int(who.get('body', 5)), who['name'].replace(' ', '_')
    else:
        spec, donor, name = DEFAULT, int(opt('--donor', 5)), 'np%03d' % int(opt('--donor', 5))
    game = mk.game_dir(opt('--game-dir'))
    if not game: print('the game folder was not found (--game-dir, or $YO3_GAME_DIR)', file=sys.stderr); return 1
    out = os.path.join(mk.WORK, 'motion', name)
    env = dict(os.environ, YO3_GAME_DIR=game)
    r = subprocess.run(['cargo', 'run', '-q', '--release', '-p', 'yo3-data', '--example', 'figure_motion', '--', out, '--spec', spec,
                        '--donor', str(donor)], cwd=mk.ROOT, env=env, capture_output=True, text=True)
    if r.returncode: print((r.stdout + r.stderr)[-2500:], file=sys.stderr); return 1
    print('motion:', r.stdout.strip().splitlines()[-1])
    save = ['--out', os.path.abspath(opt('--out'))] if opt('--out') else ['--save']
    r = subprocess.run(['blender', '--background', blend, '--python', os.path.join(HERE, 'motion.blender.py'), '--', '--motion', out] + save,
                       capture_output=True, text=True)
    lines = [l for l in (r.stdout + r.stderr).splitlines() if l.startswith(('motion:', 'saved'))]
    if r.returncode or not lines: print((r.stdout + r.stderr)[-2500:], file=sys.stderr); return 1
    print('\n'.join(lines))
    print('in Blender: Text editor > yo3_motion.py, set SET (e.g. "summon_00c"), Run Script; Numpad 0 looks through the cut-in camera')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
