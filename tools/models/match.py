#!/usr/bin/env python3
"""Proves a character file looks in the game as it does in Blender: the same shots rendered by Blender's game view
(tools/models/gameview.py) and by the launcher's own renderer from the exported parts, side by side, with the difference.

    python3 tools/models/match.py FILE.blend [--shots 46@0,summon_00c@0.5,...] [--size 480x360] [--out DIR] [--max 1.0]
    task models:match -- FILE.blend

1. Blender renders each shot through the set's own camera at the game's size (`46@0` the picker; `NAME@F` a set at frame F,
   or at that fraction of its length under 1; `layers` adds shots of each set the file's own motion layers change).
2. The file's parts are exported as `task models:character` exports them (`--no-rules`: whatever the rules say, nothing installed), converted
   under scratch names and worn on the character's figure (engine/added/npcs/, with the file's height and width).
3. The launcher's renderer draws the same sets at the same frames (`part_preview --views match`).
4. Each pair is compared where either shows the figure: the share of those pixels that differ visibly (any channel by more
   than 48 of 255 from every pixel within one of it in the other picture, in a patch of at least 2x2 such pixels: edge
   smoothing and hairline strokes land half a pixel apart in the two renderers, which nobody sees). Writes DIR/match.png (Blender | game | difference, a row per shot) and prints `match sheet: PATH` and a
   line per shot. Exit status 1 when a shot differs on more than `--max` percent (default 1.0; a right export stays near 0.1, and a face with the wrong picture on it was 1.97).
DIR: logs/models/match/NPC. Needs Blender, the game's files, the Rust toolchain and Pillow."""
import json, os, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import modelkit as mk
import charspec as spec

SHOTS = '46@0,draw_00c@0.5,summon_00c@0.5,attack_00d@0.5,damage_00b@0.5,layers'     # layers: the sets the file's own motion changes (gameview.layered_shots)


def run(args, **kw):
    r = subprocess.run(args, capture_output=True, text=True, cwd=mk.ROOT, **kw)
    return r.returncode, r.stdout + r.stderr


def compare(a, b, bg):
    """(share of the figure's pixels that differ visibly, in percent; the difference picture)."""
    import numpy as np
    from PIL import Image
    A = np.asarray(a.convert('RGB'), np.int16); B = np.asarray(b.convert('RGB'), np.int16)
    bgc = np.array(bg, np.int16)
    figure = (np.abs(A - bgc).max(-1) > 6) | (np.abs(B - bgc).max(-1) > 6)
    # a pixel differs when nothing within a pixel of it in the other picture is close: the two renderers smooth edges each
    # their own way (half a pixel), and that is not a difference anyone sees
    def nearest(X, Y):
        best = None
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                d = np.abs(X - np.roll(Y, (dy, dx), (0, 1))).max(-1)
                best = d if best is None else np.minimum(best, d)
        return best
    d = np.maximum(nearest(A, B), nearest(B, A))
    bad = (d > 48) & figure
    # and is part of a 2x2 patch that differs: a hairline ink stroke lands on the next pixel in one renderer and not the
    # other, which nobody sees; a hand, a piece or a colour that differs covers patches
    block = lambda m: m & np.roll(m, 1, 0) & np.roll(m, 1, 1) & np.roll(np.roll(m, 1, 0), 1, 1)
    b = block(bad)
    bad = b | np.roll(b, -1, 0) | np.roll(b, -1, 1) | np.roll(np.roll(b, -1, 0), -1, 1)
    share = 100.0 * bad.sum() / max(figure.sum(), 1)
    heat = np.zeros(A.shape, np.uint8); heat[..., :] = 30
    heat[figure] = (A[figure] // 3).astype(np.uint8)
    heat[bad] = (255, 40, 200)
    return share, Image.fromarray(heat)


def main(argv):
    if not argv or '-h' in argv or '--help' in argv:
        print(__doc__); return 0 if argv else 2
    blend = os.path.abspath(argv[0])
    opt = lambda k, d=None: argv[argv.index(k) + 1] if k in argv else d
    shots = opt('--shots', SHOTS); size = opt('--size', '480x360'); limit = float(opt('--max', 1.0))
    # 1. Blender
    tmp = os.path.join(mk.WORK, 'match', '.blender-%d' % os.getpid())       # its own: two characters can be compared at once
    if os.path.isdir(tmp): shutil.rmtree(tmp)
    code, out = run(['blender', '--background', blend, '--python', os.path.join(HERE, 'gameview.py'), '--', '--shots', tmp, '--list', shots, '--size', size])
    if not os.path.isfile(os.path.join(tmp, 'shots.json')): print(out[-2500:], file=sys.stderr); shutil.rmtree(tmp, ignore_errors=True); return 1
    doc = json.load(open(os.path.join(tmp, 'shots.json')))
    who, _ = mk.npc(doc['npc'])
    work = os.path.join(mk.WORK, 'match', who['name'].replace(' ', '_'))
    if os.path.isdir(work): shutil.rmtree(work)
    shutil.move(tmp, work)
    # 2. the parts, exported as the game gets them
    code, out = run([sys.executable, os.path.join(HERE, 'character.py'), blend, '--no-rules'])
    if code: print(out[-2500:], file=sys.stderr); return 1
    exported = os.path.join(mk.WORK, 'character', who['name'].replace(' ', '_'))
    parts = os.path.join(work, 'parts'); os.makedirs(parts)
    figure = who['figure']
    for kind in spec.COLLECTIONS:
        glb = os.path.join(exported, spec.part_name(doc['prefix'], kind) + '.glb')
        if not os.path.isfile(glb): continue
        name = 'mx_' + spec.SUFFIX[kind]
        args = [sys.executable, os.path.join(HERE, 'gltf-to-mdl.py'), glb, parts, '--name', name, '--no-rig-check']   # the rules check the rig
        if kind == 'disk': args += ['--frame', ('duel_disc_' + name)[:30]]
        code, out = run(args)
        if code: print(out[-1500:], file=sys.stderr); return 1
        if kind == 'hands': figure = ','.join([i for i in figure.split(',') if not i.startswith('hands=')] + ['hands=own:' + name])
        else: figure, _ = mk.swap_part(figure, kind, 'own:' + name, 'add' if kind == 'accessory' else 'replace')
    figure = ','.join([i for i in figure.split(',') if not i.startswith(('scale=', 'width='))] + ['scale=%g' % doc['scale'], 'width=%g' % doc['width']])
    # 3. the launcher's renderer, the same sets and frames
    env = dict(os.environ, YO3_GAME_DIR=mk.game_dir() or '')
    code, out = run(['cargo', 'run', '-q', '--release', '-p', 'yo3-data', '--example', 'part_preview', '--', work, '--spec', figure,
                     '--donor', str(doc['donor']), '--parts-dir', parts, '--views', 'match', '--size', size,
                     '--shots', ','.join('%d:%d' % (s['set'], s['frame']) for s in doc['shots']), '--bg', ','.join(str(c) for c in doc['background'])], env=env)
    if code: print(out[-2500:], file=sys.stderr); return 1
    # 4. compare
    from PIL import Image, ImageDraw
    w, h = doc['size']
    sheet = Image.new('RGB', (w * 3, h * len(doc['shots']) + 24), (20, 20, 24))
    d = ImageDraw.Draw(sheet)
    for i, t in enumerate(('Blender (game view)', 'game (launcher renderer)', 'difference (pink: differs)')): d.text((i * w + 8, 6), t, fill=(230, 230, 230))
    worst = 0.0
    for k, s in enumerate(doc['shots']):
        a = Image.open(os.path.join(work, 'blender_%d.png' % k)); b = Image.open(os.path.join(work, 'match_%d.png' % k))
        share, heat = compare(a, b, doc['background'])
        worst = max(worst, share)
        y = 24 + k * h
        for i, im in enumerate((a.convert('RGB'), b.convert('RGB'), heat)): sheet.paste(im, (i * w, y))
        d.text((8, y + 6), '%s frame %d: %.2f%% differ' % (s['name'], s['frame'], share), fill=(255, 255, 120))
        print('match %-14s frame %3d: %5.2f%% of the figure differs' % (s['name'], s['frame'], share))
    path = os.path.join(work, 'match.png'); sheet.save(path)
    print('figure:', figure)
    print('match sheet:', path)
    if worst > limit:
        print('the game differs from Blender on %.2f%% of a shot (more than %.1f%%): see the sheet' % (worst, limit), file=sys.stderr); return 1
    print('match: the game shows what Blender shows (worst shot %.2f%%)' % worst)
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
