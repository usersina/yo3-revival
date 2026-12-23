#!/usr/bin/env python3
"""Builds a character made from code into its character file (docs/3d/pieces.md, "Clothes from code").

    python3 tools/models/figure.py linden OUT.blend [--work DIR]
    then: task models:eyes, task models:sleeves -- OUT.blend

The character is a folder, tools/models/figures/NAME:

- figure.json: the name, the character whose starter it begins from (`base`: only its body counts, np003 for a woman, np005 for a man or a
  child), the parts' prefix, a child's `scale`, the skin's two tones, what is cut from the mannequin, and which piece goes where
- shape.py: the pieces (garment.py, animehead.py), written as NPZ files in the working folder
- paint.py: their pictures (clothpaint.py), and the face's `smile`, `angry` and `closed`

The four there are references, not opponents in the game: copy the one nearest to what you make. To put a character in the game, write its file in
engine/added/npcs/custom/ under the same name (docs/custom-npcs.md), then run character.py. DIR (default
logs/models/figures/NAME) keeps the pieces and pictures: look there first when something is off. Needs Blender, pycairo, scipy, Pillow."""
import argparse
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
SETUP = '''
import bpy, glob, os
for o in list(bpy.data.objects):
    if o.type == 'MESH' and any(c.name == 'outfit' for c in o.users_collection): bpy.data.objects.remove(o)
sc = bpy.context.scene; sc['yo3_npc'], sc['yo3_prefix'], sc['yo3_scale'], sc['yo3_width'] = %r, %r, %r, 1.0
bpy.ops.wm.save_as_mainfile(filepath=%r)
'''
FACE = '''
import bpy, os
for o in bpy.data.objects:
    if o.type == 'MESH' and any(c.name == 'face' for c in o.users_collection): o['yo3_face'] = 'rigged'
for look in ('smile', 'angry', 'shocked', 'closed'):
    path = os.path.join(%r, 'paint_face_%%s.png' %% look)
    if os.path.exists(path):
        im = bpy.data.images.load(path); im.name = 'face_' + look; im.use_fake_user = True; im.pack()
bpy.ops.wm.save_mainfile()
'''


def run(cmd, cwd=ROOT, env=None):
    """Runs a step; Blender ends with 0 after a Python error, so its output is read too."""
    r = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True)
    text = r.stdout + r.stderr
    if r.returncode or 'Traceback (most recent call last)' in text:
        sys.exit('figure: failed: %s\n%s' % (' '.join(cmd[:6]), text[-3000:]))
    return text


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('name', help='a folder of tools/models/figures')
    p.add_argument('out', help='the character file to write')
    p.add_argument('--work', help='the working folder')
    a = p.parse_args(argv)
    source = os.path.join(HERE, 'figures', a.name)
    if not os.path.exists(os.path.join(source, 'figure.json')):
        p.error('no %s; there are: %s' % (source, ', '.join(sorted(os.listdir(os.path.join(HERE, 'figures'))))))
    with open(os.path.join(source, 'figure.json')) as fh:
        spec = json.load(fh)
    work = os.path.abspath(a.work or os.path.join(ROOT, 'logs', 'models', 'figures', a.name))
    out = os.path.abspath(a.out)
    os.makedirs(work, exist_ok=True)
    starter, bare = os.path.join(work, 'starter.blend'), os.path.join(work, 'bare.blend')
    tool = lambda name: os.path.join(HERE, name)
    blender = lambda file, *rest: run(['blender', '--background', file, *rest])
    env = dict(os.environ, PYTHONPATH=HERE)
    print('figure: the mannequin', flush=True)
    run([sys.executable, tool('new-character.py'), '--npc', spec['base'], '--prefix', spec['prefix'], '--out', starter, '--force'])
    blender(starter, '--python', tool('garment.blender.py'), '--', '--cut', os.path.join(work, 'cut.npz'), *spec['cut'])
    print('figure: the pieces and their paint', flush=True)
    for step in ('shape.py', 'paint.py'):
        run([sys.executable, os.path.join(source, step)], cwd=work, env=env)
    print('figure: the character file', flush=True)
    blender(starter, '--python-expr', SETUP % (spec['name'], spec['prefix'], float(spec.get('scale', 1)), bare))
    put = [x for where, ob, material, piece in spec['put'] for x in (where, ob, material, os.path.join(work, piece + '.npz'), os.path.join(work, 'paint_%s.png' % piece))]
    blender(bare, '--python', tool('garment.blender.py'), '--', '--put', *put, '--out', out)
    blender(out, '--python', tool('helpers.blender.py'), '--', '--do', 'hands', '--skin', spec['skin'], '--save')
    blender(out, '--python-expr', FACE % work)
    print('figure: wrote %s' % out)


if __name__ == '__main__':
    main()
