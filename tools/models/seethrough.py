#!/usr/bin/env python3
"""The see-through test (docs/3d/checking.md, "The see-through test"): a character file's figure through the game's own cameras on
magenta, and every magenta area the figure encloses: the scene behind showing through the head or between pieces.

    python3 tools/models/seethrough.py FILE.blend [--shots 46@0,attack_00d@0.5,...] [--out DIR] [--min-px 40] [--baseline OLD/report.json]
    task models:seethrough -- FILE.blend

1. Blender renders each shot (the game view's cut-in views, 1024x768) on magenta (tools/models/seethrough.blender.py).
2. In each picture, magenta that reaches the frame's edge is open background; what is left, enclosed by the figure, is a hole.
3. Each hole of at least --min-px pixels has the camera's ray through its middle traced in that shot's pose: how far it passes from
   the head's middle (4 units up `neck_face`, or `face`). Information only: holes through the hollow inside hair and holes between a
   hanging lock and the neck pass at the same distances (Dartz, 2026-11-30), so look at the sheet to tell them apart.
4. Writes DIR/report.json, the pictures and DIR/seethrough.png (each shot with its holes boxed: yellow, red when new against the
   baseline). Prints a line per shot and per hole.
5. With --baseline (an earlier run's report.json, say before a change to the head or hair), a hole that is new, or grew by more than
   a quarter, is reported and the exit status is 1. Without one, the exit status is 0: the holes are for you to judge.

DIR: logs/models/seethrough/NPC. Needs Blender (Pillow for the sheet). The hole finder is plain Python: test_seethrough.py."""
import json, os, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
SHOTS = '46@0,attack_00d@0.5,summon_00c@0.4,damage_00b@0.5,draw_00c@0.5,turncall_00_b@0.5,f_invoke_00b@0.5,h_invoke_00c@0.5'


def find_holes(width, height, bg, min_px=40):
    """The background areas the figure encloses, largest first: [{'px', 'box': [x0, y0, x1, y1], 'centre': [x, y]}]. `bg` holds one
    byte a pixel, rows from the top: 1 background, 0 figure. Background that reaches the frame's edge (4-connected) is open."""
    seen = bytearray(len(bg))
    def fill(start):
        stack, pts = [start], []
        seen[start] = 1
        while stack:
            i = stack.pop(); pts.append(i)
            x, y = i % width, i // width
            for j, ok in ((i - 1, x > 0), (i + 1, x < width - 1), (i - width, y > 0), (i + width, y < height - 1)):
                if ok and bg[j] and not seen[j]:
                    seen[j] = 1; stack.append(j)
        return pts
    edge = [x for x in range(width)] + [(height - 1) * width + x for x in range(width)] + \
           [y * width for y in range(height)] + [y * width + width - 1 for y in range(height)]
    for i in edge:
        if bg[i] and not seen[i]: fill(i)
    holes = []
    for i in range(len(bg)):
        if bg[i] and not seen[i]:
            pts = fill(i)
            if len(pts) < min_px: continue
            xs = [p % width for p in pts]; ys = [p // width for p in pts]
            cx, cy = sum(xs) / len(xs), sum(ys) / len(ys)
            centre = min(pts, key=lambda p: (p % width - cx) ** 2 + (p // width - cy) ** 2)   # a pixel of the hole, nearest its middle
            holes.append(dict(px=len(pts), box=[min(xs), min(ys), max(xs), max(ys)], centre=[centre % width, centre // width]))
    return sorted(holes, key=lambda h: -h['px'])


def closest_approach(origin, direction, point):
    """How close the ray from `origin` along `direction` passes `point` (the origin itself when the point is behind it)."""
    n = sum(c * c for c in direction) ** 0.5
    d = [c / n for c in direction]
    v = [p - o for p, o in zip(point, origin)]
    t = max(0.0, sum(a * b for a, b in zip(v, d)))
    return sum((a - t * b) ** 2 for a, b in zip(v, d)) ** 0.5


def new_holes(holes, before, pad=6, grow=1.25):
    """The holes not in `before` (the same shot's holes in an earlier run): a hole is known when it overlaps one of them (boxes,
    `pad` pixels of slack) and is no more than `grow` times its size (plus 20 pixels of edge smoothing)."""
    def overlap(a, b):
        return a[0] - pad <= b[2] and b[0] - pad <= a[2] and a[1] - pad <= b[3] and b[1] - pad <= a[3]
    return [h for h in holes if not any(overlap(h['box'], o['box']) and h['px'] <= o['px'] * grow + 20 for o in before)]


def sheet(out, report):
    """Each shot with its holes boxed, in one picture (needs Pillow)."""
    try:
        from PIL import Image, ImageDraw
    except ImportError:
        return None
    tiles = []
    for k, shot in enumerate(report['shots']):
        im = Image.open(os.path.join(out, 'blender_%d.png' % k)).convert('RGB'); d = ImageDraw.Draw(im)
        for h in shot['holes']:
            x0, y0, x1, y1 = h['box']
            d.rectangle((x0 - 4, y0 - 4, x1 + 4, y1 + 4), outline=(230, 0, 0) if h.get('new') else (255, 220, 0), width=4)
        d.text((10, 10), '%s frame %d: %d holes' % (shot['name'], shot['frame'], len(shot['holes'])), fill=(255, 255, 255))
        tiles.append(im.resize((512, 384)))
    cols = 4; rows = (len(tiles) + cols - 1) // cols
    s = Image.new('RGB', (512 * cols, 384 * rows), (20, 20, 24))
    for i, t in enumerate(tiles): s.paste(t, ((i % cols) * 512, (i // cols) * 384))
    path = os.path.join(out, 'seethrough.png'); s.save(path)
    return path


def main(argv):
    if not argv or '-h' in argv or '--help' in argv:
        print(__doc__); return 0 if argv else 2
    blend = os.path.abspath(argv[0])
    if not os.path.isfile(blend): print('no such file: ' + blend, file=sys.stderr); return 2
    opt = lambda k, d=None: argv[argv.index(k) + 1] if k in argv else d
    shots, min_px, out, base = opt('--shots', SHOTS), int(opt('--min-px', 40)), opt('--out'), opt('--baseline')
    baseline = json.load(open(base)) if base else None
    tmp = os.path.join(ROOT, 'logs', 'models', 'seethrough', '.blender')
    if os.path.isdir(tmp): shutil.rmtree(tmp)
    os.makedirs(tmp)
    r = subprocess.run(['blender', '--background', blend, '--python', os.path.join(HERE, 'seethrough.blender.py'), '--',
                        '--out', tmp, '--shots', shots, '--min-px', str(min_px)], capture_output=True, text=True)
    path = os.path.join(tmp, 'report.json')
    if r.returncode or not os.path.isfile(path): print((r.stdout + r.stderr)[-2500:], file=sys.stderr); return 1
    report = json.load(open(path))
    added = 0
    if baseline:
        old = {s['shot']: s['holes'] for s in baseline['shots']}
        for shot in report['shots']:
            if shot['shot'] not in old: continue
            for h in new_holes(shot['holes'], old[shot['shot']]): h['new'] = True; added += 1
    with open(path, 'w') as fh: json.dump(report, fh, indent=1)
    if out is None: out = os.path.join(ROOT, 'logs', 'models', 'seethrough', (report.get('npc') or 'figure').replace(' ', '_'))
    out = os.path.abspath(out)
    if out != tmp:
        if os.path.isdir(out): shutil.rmtree(out)
        shutil.move(tmp, out)
    for shot in report['shots']:
        print('seethrough %-16s frame %3d: %d holes, %d px' % (shot['name'], shot['frame'], len(shot['holes']), sum(h['px'] for h in shot['holes'])))
        for h in shot['holes']:
            print('   %5d px at %s, passes %.1f from the head\'s middle%s' % (h['px'], h['box'], h['distance'], ' NEW' if h.get('new') else ''))
    s = sheet(out, report)
    if s: print('seethrough sheet:', s)
    print('seethrough report:', os.path.join(out, 'report.json'))
    if added:
        print('%d holes are new or bigger than in %s: see the sheet (red)' % (added, base), file=sys.stderr); return 1
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
