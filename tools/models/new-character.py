#!/usr/bin/env python3
"""Starts a character's Blender file: the one file you model, paint and test it in, and make it from
(docs/3d/setup.md, "Start a character").

    python3 tools/models/new-character.py --npc NAME [--prefix P] [--from OLD.blend | --game N] [--out FILE.blend] [--force] [--man]
    task models:new -- --npc Dartz --prefix dz
    task models:new -- --npc Dartz --game 5 --out logs/models/try/pegasus.blend     (start from the game's Pegasus)

Writes logs/models/characters/NAME/NAME.blend (lowercase file name): a copy of the starter for the character's body (the rig,
the game's reference body, face and hands, the picker camera, the game's 53 animations with their cut-in cameras and the hands'
visibility, the texts yo3_check.py, yo3_motion.py and yo3_helpers.py), with the scene properties filled in from
engine/added/npcs/ (yo3_npc, yo3_prefix, yo3_donor, and its height and build), and to start from either

  * the doll (default): its body in `outfit` and its six game-shaped janken hands in `hands`. It passes every rule of the
    character file and moves as the game moves it: replace and reshape it piece by piece. On the women's body (np003) it is
    given a woman's outline (doll-base.blender.py; `--man` leaves it); or
  * `--from OLD.blend`: the pieces of an earlier model on the same rig (its part collections, materials, pictures and the
    face's expression pictures); or
  * `--game N`: one of the game's 25 characters (body N, from your game install), every mesh in the collection of its kind,
    to see at once how a character is built and start changing it. Those meshes are Konami's (object property `yo3_game`):
    the file previews and compares, and `task models:character` installs nothing until each is replaced by your own. It
    stands on its own body: `--game` gives the file's donor (`yo3_donor`), which must be the character's (`body` in
    engine/added/npcs/) for the export and the comparison.

The file opens with the game view (`task models:open`: 3D view > sidebar > YO3).

Then it runs the character file's check. The file holds the game's skeleton and reference meshes, so it stays out of git
(logs/ is ignored): keep your own backups. What goes into the repository is what `task models:character` makes from it.
`--prefix` (the parts' names, own:PREFIX_hair...) defaults to the name in lowercase; `--out` writes another path than
logs/models/characters/NAME/; `--force` replaces an existing file."""
import os, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import modelkit as mk


def main(argv):
    if not argv or '-h' in argv or '--help' in argv:
        print(__doc__); return 0 if argv else 2
    opt = lambda k, d=None: argv[argv.index(k) + 1] if k in argv else d
    if not opt('--npc'): print('--npc NAME is required', file=sys.stderr); return 2
    who, _ = mk.npc(opt('--npc'))
    name, donor = who['name'], int(opt('--game', who.get('body', 5)))
    if opt('--game') is not None and int(opt('--game')) != int(who.get('body', 5)):
        print('note: %s stands on body %s; this file is on body %s, so its export and comparison need %s\'s body set to %s'
              % (name, who.get('body', 5), opt('--game'), name, opt('--game')), file=sys.stderr)
    prefix = opt('--prefix') or ''.join(c for c in name.lower().replace(' ', '_') if c.isalnum() or c == '_')[:9]
    folder = os.path.join(mk.WORK, 'characters', name.replace(' ', '_'))
    out = os.path.abspath(opt('--out')) if opt('--out') else os.path.join(folder, name.lower().replace(' ', '_') + '.blend')
    folder = os.path.dirname(out)
    if os.path.exists(out) and '--force' not in argv:
        print('%s exists: open it, or give --force to start it again' % out, file=sys.stderr); return 1
    starter = os.path.join(mk.WORK, 'starter', 'yo3-starter-np%03d.blend' % donor)
    if not os.path.isfile(starter):
        r = subprocess.run([sys.executable, os.path.join(HERE, 'starter.py'), '--donor', str(donor)], capture_output=True, text=True)
        if r.returncode: print((r.stdout + r.stderr)[-2000:], file=sys.stderr); return 1
    os.makedirs(folder, exist_ok=True)
    shutil.copyfile(starter, out)
    figure = dict(i.split('=', 1) for i in who.get('figure', '').split(',') if i.startswith(('scale=', 'width=')))
    args = ['--npc', name, '--prefix', prefix, '--donor', str(donor)] + [x for k in ('scale', 'width') if k in figure for x in ('--' + k, figure[k])]
    if '--man' in argv: args += ['--man']
    if opt('--from'): args += ['--from', os.path.abspath(opt('--from'))]
    if opt('--game') is not None: args += ['--game', opt('--game'), '--game-dir', mk.game_dir(opt('--game-dir')) or '']
    r = subprocess.run(['blender', '--background', out, '--python', os.path.join(HERE, 'newchar.blender.py'), '--'] + args + ['--save'],
                       capture_output=True, text=True)
    lines = [l for l in (r.stdout + r.stderr).splitlines() if l.startswith(('new:', 'saved'))]
    if r.returncode or not any(l.startswith('saved') for l in lines): print((r.stdout + r.stderr)[-2500:], file=sys.stderr); return 1
    print('\n'.join(lines))
    r = subprocess.run(['blender', '--background', out, '--python', os.path.join(HERE, 'gameview.py'), '--', '--save'], capture_output=True, text=True)
    if r.returncode or 'saved' not in r.stdout: print((r.stdout + r.stderr)[-1500:], file=sys.stderr); return 1
    r = subprocess.run(['blender', '--background', out, '--python', os.path.join(HERE, 'charfile.blender.py')], capture_output=True, text=True)
    print('\n'.join(l for l in r.stdout.splitlines() if l[:4] in ('PASS', 'WARN', 'FAIL', '    ') or ' FAIL, ' in l))
    print('open it: task models:open -- %s\n  (3D view > sidebar > YO3: the game view, Picker, Cut-in, faces, Paint face, Check, Compare with game, Export to game)\n'
          '  or: task models:character -- %s' % (out, out))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
