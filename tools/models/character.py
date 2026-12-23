#!/usr/bin/env python3
"""A whole character from its Blender file into the game's data, in one command. The file is the source of truth: it says which
character it is, what each part is and how each moves (docs/3d/character-file.md, "The character file"; the rules are
tools/models/charspec.py, and the starter's `yo3_check.py` checks them inside Blender).

    python3 tools/models/character.py FILE.blend [--npc NAME] [--prefix P] [--dry-run] [--force] [--no-preview] [--no-match] [--no-rules]
    task models:character -- FILE.blend

Steps, none of which changes the design:

1. **Check the file** (`charfile.blender.py`, `charspec.py`): any FAIL stops here, with the fix to make in Blender (by hand, or
   with a step of `helpers.blender.py`, saved in the file). `--npc`/`--prefix` stand in for the scene's `yo3_npc`/`yo3_prefix`.
2. **Export** each non-empty part collection (`face`, `hair`, `outfit`, `cape`, `accessory`, `disk`, `hands`) as it is to
   `logs/models/character/NPC/PREFIX_KIND.glb`; the face's expression pictures (images face_smile... in the file) beside it.
3. **Check each part** (`part_check.py`): any FAIL stops before anything is installed.
4. **Install** each as `own:PREFIX_KIND` (the accessory `PREFIX_acc`) into `crates/yo3-data/assets/parts` (a character kept in `assets/konami-based/` goes back there) and the figure
   (`install.py`); the hands are worn as `hands=own:PREFIX_hands`, and the scene's `yo3_scale` and `yo3_width` go into the figure.
5. **Preview** (`preview.py`): the sheet and the draw, summon, attack and damage cut-ins as GIFs (`logs/models/preview/`).
6. **Match** (`match.py`): the picker and four cut-ins rendered by Blender's game view and by the launcher's renderer, compared:
   the game shows what the file showed in Blender (`logs/models/match/NPC/match.png`). `--no-match` skips it.

Then rebuild and look at it live (docs/custom-npcs.md, "Live check"). `--dry-run` stops after step 3; `--no-rules` exports the
parts as they are whatever the rules say, installing nothing (what `task models:match` compares). A file holding the game's
own meshes (`task models:new -- --game N`) installs nothing until they are replaced. `--force` installs despite a part's FAIL
(step 3), to look at it live; the file's own rules (step 1) still stop it."""
import json, os, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import modelkit as mk
import charspec as spec

ANIMS = 'draw_00c,summon_00c,attack_00d,damage_00b'


def run(args):
    r = subprocess.run(args, capture_output=True, text=True, cwd=mk.ROOT)
    return r.returncode, r.stdout + r.stderr


def opt(argv, k, d=None):
    return argv[argv.index(k) + 1] if k in argv else d


def blender(blend, script, *args):
    return run(['blender', '--background', blend, '--python', os.path.join(HERE, script), '--', *args])


def set_items(figure, **items):
    """The figure line with each `KEY=VALUE` item set (None removes it)."""
    parts = [i for i in figure.split(',') if not any(i.startswith(k + '=') for k in items)]
    return ','.join(parts + ['%s=%s' % (k, v) for k, v in items.items() if v is not None])


def main(argv):
    if not argv or '-h' in argv or '--help' in argv:
        print(__doc__); return 0 if argv else 2
    blend = os.path.abspath(argv[0])
    if not os.path.isfile(blend): print('no such file: %s' % blend, file=sys.stderr); return 2
    say = lambda *a: print('character:', *a, flush=True)

    # 1. the file's own check
    tmp = os.path.join(mk.WORK, 'character', '.summary')
    if os.path.isdir(tmp): shutil.rmtree(tmp)   # an earlier file's expression pictures must never reach this one
    os.makedirs(tmp)
    code, out = blender(blend, 'charfile.blender.py', '--json', os.path.join(tmp, 'summary.json'), '--images', os.path.join(tmp, 'images'))
    if not os.path.isfile(os.path.join(tmp, 'summary.json')): print(out[-2000:], file=sys.stderr); return 1
    summary = json.load(open(os.path.join(tmp, 'summary.json')))
    for k in ('npc', 'prefix'):
        if opt(argv, '--' + k): summary['scene']['yo3_' + k] = opt(argv, '--' + k)
    rows = spec.validate(summary)
    print(spec.render(rows))
    loose = '--no-rules' in argv          # task models:match: the parts exported as they are, to compare looks, whatever the rules say
    if any(r[0] == 'FAIL' for r in rows) and not loose: print('the file breaks a rule: nothing done. Fix the FAIL lines above.', file=sys.stderr); return 1
    st = spec.settings(summary)
    who, _ = mk.npc(st['npc'])
    if int(who.get('body', 5)) != st['donor']:
        print('%s stands on body %s, the file on %d (yo3_donor)' % (who['name'], who.get('body', 5), st['donor']), file=sys.stderr); return 1
    work = os.path.join(mk.WORK, 'character', who['name'].replace(' ', '_'))
    if os.path.isdir(work): shutil.rmtree(work)
    os.makedirs(work)
    prefix = st['prefix']

    # 2. export
    kinds = [c for c in spec.COLLECTIONS if any(o['collection'] == c and o['type'] == 'MESH' and not o['name'].startswith('REF_') for o in summary['objects'])]
    glbs = {}
    for kind in kinds:
        glb = os.path.join(work, spec.part_name(prefix, kind) + '.glb')
        code, out = run([sys.executable, os.path.join(HERE, 'export.py'), blend, '--collection', kind, '--out', glb])
        if code or not os.path.isfile(glb): print(out[-1500:], file=sys.stderr); return 1
        glbs[kind] = glb
    images = os.path.join(tmp, 'images')
    if 'face' in glbs and os.path.isdir(images):
        for f in os.listdir(images):
            shutil.copyfile(os.path.join(images, f), os.path.join(work, '%s_%s' % (prefix, f)))   # face_smile.png -> dz_face_smile.png
    say('exported', ', '.join(os.path.basename(g) for g in glbs.values()))

    # 3. check each part
    scale = st['scale'] or next((i.split('=')[1] for i in who.get('figure', '').split(',') if i.startswith('scale=')), '1.0')
    failed = False
    for kind, glb in glbs.items():
        code, out = run([sys.executable, os.path.join(HERE, 'part_check.py'), glb, '--scale', str(scale), '--donor', str(st['donor'])])
        lines = out.strip().splitlines()
        say('check %s: %s' % (kind, lines[0] if lines else '?'))
        for l in lines:
            if l.startswith(('FAIL', 'WARN')) or l.startswith('      fix'): print('   ', l)
        failed |= any(l.startswith('FAIL') for l in lines)
    force = '--force' in argv            # look at it live despite a part's FAIL; the file's own rules still apply
    if failed and not loose and not force: print('a part failed its check: nothing installed (--force installs it anyway).', file=sys.stderr); return 1
    if failed and force: say('a part failed its check: installing anyway (--force)')
    if '--dry-run' in argv or loose: say('dry run: nothing installed'); return 0
    # a reference file (the doll's own: scene property yo3_reference) is for looking and checking, never installed as a character
    if summary['scene'].get('yo3_reference'):
        print('this file is a reference (yo3_reference: %s): checked and exported, nothing installed' % summary['scene']['yo3_reference'], file=sys.stderr)
        return 0
    # the game's own meshes (a file started with `task models:new -- --game N`) are Konami's: never installed into the repository
    konami = sorted(o['name'] for o in summary['objects'] if o.get('props', {}).get('yo3_game') and o['collection'] in spec.COLLECTIONS)
    if konami:
        print('these pieces are the game\'s own (object property yo3_game): replace each with your own before installing: %s. '
              'Preview, Check and Compare with game work as they are (`--dry-run`, task models:match).' % ', '.join(konami), file=sys.stderr)
        return 1

    # 4. install
    install = mk.load('install', 'install.py')
    for kind, glb in glbs.items():
        if kind == 'hands':
            code, out = run([sys.executable, os.path.join(HERE, 'gltf-to-mdl.py'), glb, '--name', spec.part_name(prefix, 'hands')])
        else:
            code, out = run([sys.executable, os.path.join(HERE, 'install.py'), glb, '--npc', who['name'], '--slot', kind,
                             '--name', spec.part_name(prefix, kind)] + (['--mode', 'add'] if kind == 'accessory' else [])
                            + (['--force'] if force else []))
        if code: print(out[-1500:], file=sys.stderr); return 1
        say('installed own:%s' % spec.part_name(prefix, kind))
    hands = spec.part_name(prefix, 'hands') if 'hands' in glbs else None
    who, who_file = mk.npc(who['name'])
    # the janken hands: the file's (the check requires them with an outfit); a figure without an outfit keeps the donor's
    item = 'own:' + hands if hands else None
    sized = {k: st[k] for k in ('scale', 'width') if st[k] is not None}
    figure = set_items(who['figure'], hands=item, **sized)
    if figure != who['figure']:
        with open(who_file, encoding='utf-8') as f: text = f.read()
        with open(who_file, 'w', encoding='utf-8') as f: f.write(install.set_figure(text, who['name'], figure))
    say(install.regenerate())
    say('figure:', figure)

    # 5. preview
    if '--no-preview' not in argv:
        first = glbs.get('face') or glbs.get('hair') or next(iter(glbs.values()))
        code, out = run([sys.executable, os.path.join(HERE, 'preview.py'), first, '--npc', who['name'], '--no-check', '--anim', ANIMS])
        for l in out.splitlines():
            if l.startswith(('sheet:', 'gif:')): say(l)
        if code: print(out[-1500:], file=sys.stderr); return 1
    # 6. the match: the game shows what Blender showed
    if '--no-match' not in argv:
        code, out = run([sys.executable, os.path.join(HERE, 'match.py'), blend])
        for l in out.splitlines():
            if l.startswith(('match', 'the game differs')): say(l) if not l.startswith('match sheet') else print(l)
        if code: print('the game does not match Blender yet: see the match sheet', file=sys.stderr); return 1
    say('next: rebuild (task build:dev) and check it live (docs/custom-npcs.md, "Live check")')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
