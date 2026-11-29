#!/usr/bin/env python3
"""Starts a character's Blender file: the one file you model, paint and test it in, and make it from
(docs/designer-guide.md, "Start a character").

    python3 tools/models/new-character.py --npc NAME [--prefix P] [--from OLD.blend] [--force]
    task models:new -- --npc Dartz --prefix dz

Writes logs/models/characters/NAME/NAME.blend (lowercase file name): a copy of the starter for the character's body (the rig,
the game's reference body, face and hands, the picker camera, the game's 53 animations with their cut-in cameras and the hands'
visibility, the texts yo3_check.py, yo3_motion.py and yo3_helpers.py), with the scene properties filled in from
engine/added/npcs.json (yo3_npc, yo3_prefix, yo3_donor, and its height and build), and to start from either

  * the doll (default): its body in `outfit` and its six game-shaped janken hands in `hands`. It passes every rule of the
    character file and moves as the game moves it: replace and reshape it piece by piece; or
  * `--from OLD.blend`: the pieces of an earlier model on the same rig (its part collections, materials, pictures and the
    face's expression pictures).

Then it runs the character file's check. The file holds the game's skeleton and reference meshes, so it stays out of git
(logs/ is ignored): keep your own backups. What goes into the repository is what `task models:character` makes from it.
`--prefix` (the parts' names, own:PREFIX_hair...) defaults to the name in lowercase; `--force` replaces an existing file."""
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
    name, donor = who['name'], int(who.get('body', 5))
    prefix = opt('--prefix') or ''.join(c for c in name.lower().replace(' ', '_') if c.isalnum() or c == '_')[:9]
    folder = os.path.join(mk.WORK, 'characters', name.replace(' ', '_'))
    out = os.path.join(folder, name.lower().replace(' ', '_') + '.blend')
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
    if opt('--from'): args += ['--from', os.path.abspath(opt('--from'))]
    r = subprocess.run(['blender', '--background', out, '--python', os.path.join(HERE, 'newchar.blender.py'), '--'] + args + ['--save'],
                       capture_output=True, text=True)
    lines = [l for l in (r.stdout + r.stderr).splitlines() if l.startswith(('new:', 'saved'))]
    if r.returncode or not any(l.startswith('saved') for l in lines): print((r.stdout + r.stderr)[-2500:], file=sys.stderr); return 1
    print('\n'.join(lines))
    r = subprocess.run(['blender', '--background', out, '--python', os.path.join(HERE, 'charfile.blender.py')], capture_output=True, text=True)
    print('\n'.join(l for l in r.stdout.splitlines() if l[:4] in ('PASS', 'WARN', 'FAIL', '    ') or ' FAIL, ' in l))
    print('open it in Blender: %s\n  model and paint in the part collections; Text editor > yo3_check.py (the rules), yo3_motion.py (see it move)\n'
          '  then: task models:character -- %s' % (out, out))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
