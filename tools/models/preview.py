#!/usr/bin/env python3
"""The designer's feedback loop: a Blender .glb in, one labelled sheet out, without the game running.

    python3 tools/models/preview.py PART.glb [--npc NAME | --figure SPEC] [--slot hair|outfit|cape|accessory|disk|face]
           [--mode replace|add] [--scale S] [--tint RRGGBB] [--donor N] [--item] [--out DIR]
           [--sets draw_00c,summon_00c,...] [--at 0.5] [--anim summon_00c,attack_00d | --no-anim] [--tpose]
           [--rig RIG.glb] [--game-dir DIR] [--no-check]
    task models:preview -- PART.glb --npc Dartz

What it does: checks the file (tools/models/part_check.py), converts it into a scratch part (named `pv_STEM`, so a part of
ours with the same name does not hide it), puts it on a figure (the NPC's current figure with the part swapped for the one of
its kind, or added; or `--figure avatar:mh001,mf001,mb001...`; with neither a plain man on np005) and renders with the
launcher's own software renderer (`cargo run -p yo3-data --example part_preview`):

  * the picker's frame: animation set 46 through its own camera (the scaled camera for a figure above 1.0), 4:3;
  * a front, left-side and back turnaround at full height (`--tpose`: in the T-pose instead of the picker's stance);
  * cut-in poses: the sets `--sets` (names or numbers of the donor's 53: draw_00c, summon_00c, attack_00d, damage_00b...)
    at `--at` of their length through their own camera, with the duel disk and cards;
  * the portrait (512 px) and the five duel faces the launcher makes for Kaiba Corporation's panel and the duel;
  * `anim_NAME.gif` for each of `--anim` (default summon_00c and attack_00d).

Writes OUT/sheet.png (OUT: logs/models/preview/STEM), OUT/check.txt, the single pictures in OUT/img/ and the GIFs, and prints
the check's lines and the sheet's path. Needs Blender's output (a .glb), the game's files, the Rust toolchain, Pillow.
`--donor N` (default: the NPC's body, else 5) is the body the figure stands on, and the one whose rig (`task models:rig -- --donor N`) the
file is checked against. `--slot` says which of the figure's parts the file replaces (default: its kind from the materials). `--item` also applies the
rules of a player item (hair painted white for the client's colour multiply)."""
import json, os, shutil, subprocess, sys, tempfile
import modelkit as mk
import part_check

SETS = 'draw_00c,summon_00c,attack_00d,damage_00b'
ANIM = 'summon_00c,attack_00d'
DEFAULT_FIGURE = 'avatar:mh001+mh0100,mf001,mb001+mb0010'


def parse(argv):
    o = dict(npc=None, figure=None, slot=None, mode='replace', scale=None, tint=None, donor=None, item=False, out=None, sets=SETS, at='0.5',
             anim=ANIM, tpose=False, rig=None, game_dir=None, check=True, name=None)
    files, i = [], 0
    flags = {'--item': 'item', '--tpose': 'tpose'}
    while i < len(argv):
        a = argv[i]
        if a in ('-h', '--help'): print(__doc__); sys.exit(0)
        if a in flags: o[flags[a]] = True; i += 1
        elif a == '--no-anim': o['anim'] = ''; i += 1
        elif a == '--no-check': o['check'] = False; i += 1
        elif a.startswith('--') and a[2:].replace('-', '_') in o:
            if i + 1 >= len(argv): sys.exit(a + ' needs a value')
            o[a[2:].replace('-', '_')] = argv[i + 1]; i += 2
        elif a.startswith('--'): sys.exit('unknown option %s (--help lists them)' % a)
        else: files.append(a); i += 1
    if len(files) != 1: sys.exit('one .glb file, please (--help)')
    o['glb'] = files[0]
    if o['npc'] and o['figure']: sys.exit('--npc or --figure, not both')
    return o


def stem_of(path):
    s = os.path.splitext(os.path.basename(path))[0].replace('-', '_').replace(' ', '_')
    return ''.join(c for c in s if c.isalnum() or c == '_')[:12] or 'part'


def with_scale(spec, scale):
    """The figure spec with `scale=` set (replacing the one it has)."""
    items = [i for i in spec[len('avatar:'):].split(',') if not i.startswith('scale=')]
    return 'avatar:' + ','.join(items + ['scale=%g' % scale])


def figure_scale(spec):
    for i in spec[len('avatar:'):].split(','):
        if i.startswith('scale='): return float(i[6:])
    return 1.0


def base_figure(o):
    """(spec, donor body, label) the part goes on."""
    if o['npc']:
        n, _ = mk.npc(o['npc'])
        fig = n.get('figure') or ''
        if not fig.startswith('avatar:'):
            sys.exit('%s wears %r, not a figure of avatar parts: give --figure avatar:... instead' % (n['name'], fig or 'the donor body'))
        return fig, int(o['donor'] or n['body']), n['name']
    return (o['figure'] or DEFAULT_FIGURE), int(o['donor'] or 5), ('figure' if o['figure'] else 'plain man')


def run_cargo(imgdir, spec, donor, parts, game, views, o):
    cmd = ['cargo', 'run', '-q', '-p', 'yo3-data', '--example', 'part_preview', '--', imgdir, '--spec', spec, '--donor', str(donor),
           '--parts-dir', parts, '--views', views, '--sets', o['sets'], '--at', o['at']]
    if os.path.isfile(mk.ADDED): cmd += ['--added', mk.ADDED]
    if o['anim']: cmd += ['--anim', o['anim']]
    if o['tpose']: cmd.append('--tpose')
    env = dict(os.environ, YO3_GAME_DIR=game)
    r = subprocess.run(cmd, cwd=mk.ROOT, env=env, capture_output=True, text=True)
    if r.returncode:
        sys.exit('the renderer failed:\n' + (r.stderr or r.stdout)[-2500:])
    return [l.split('\t') for l in r.stdout.splitlines() if l.count('\t') == 1]


def font(size):
    from PIL import ImageFont
    try: return ImageFont.load_default(size=size)
    except TypeError: return ImageFont.load_default()


def sheet(imgdir, manifest, title, rows, out, width=1420):
    """One labelled PNG of the pictures `manifest` ([(file, label)]) in `imgdir`: the title and the check's summary, the picker
    frame, the turnaround, the portrait and faces, the cut-in poses and the check's WARN and FAIL lines (`rows`)."""
    from PIL import Image, ImageDraw
    pic = {f: l for f, l in manifest}
    load = lambda f, size=None: (lambda im: im.resize(size, Image.LANCZOS) if size and im.size != size else im)(Image.open(os.path.join(imgdir, f)).convert('RGBA'))
    big, small = font(15), font(12)
    bad = [r for r in rows if r['level'] != 'PASS']
    lines = ['%s %s%s' % (r['level'], r['rule'], ': ' + r['text']) for r in bad]
    # lay out: the top row (picker, turnaround, portrait and faces), the poses, the text
    margin, lab = 8, 16
    canvas = Image.new('RGBA', (width, 2400), (24, 24, 30, 255))
    d = ImageDraw.Draw(canvas)
    d.text((margin, 6), title, fill=(255, 255, 255, 255), font=big)
    passed, warned, failed = (sum(r['level'] == k for r in rows) for k in ('PASS', 'WARN', 'FAIL'))
    summary = 'check: %d pass, %d warn, %d fail' % (passed, warned, failed) if rows else 'check: skipped'
    d.text((width - margin - 260, 6), summary, fill=(255, 90, 90, 255) if failed else (255, 210, 80, 255) if warned else (120, 230, 120, 255), font=big)
    y, x = 30, margin

    def put(f, x, y, size=None):
        if f not in pic: return x, 0
        im = load(f, size)
        canvas.alpha_composite(im, (x, y + lab))
        d.text((x, y), pic[f], fill=(255, 235, 120, 255), font=small)
        return x + im.width + margin, im.height + lab

    h = 0
    x, hh = put('picker.png', x, y); h = max(h, hh)
    for f in ('turn_front.png', 'turn_left.png', 'turn_back.png'):
        x, hh = put(f, x, y, (150, 300)); h = max(h, hh)
    px = x
    x, hh = put('portrait.png', px, y, (256, 256)); h = max(h, hh)
    fx = px
    for k in range(5):
        fx, fh = put('face%d.png' % k, fx, y + 256 + lab, (90, 90))
    h = max(h, 256 + lab + 90 + lab)
    y += h + margin
    x, hh = margin, 0
    poses = [f for f, _ in manifest if f.startswith('set_')]
    for f in poses:
        if x + 304 > width: x, y = margin, y + hh + margin; hh = 0
        x, h2 = put(f, x, y, (304, 228)); hh = max(hh, h2)
    y += hh + margin
    for ln in lines or ['no warnings or failures']:
        d.text((margin, y), ln[:190], fill=(255, 120, 120, 255) if ln.startswith('FAIL') else (255, 215, 100, 255) if ln.startswith('WARN') else (170, 220, 170, 255), font=small)
        y += 15
    canvas = canvas.crop((0, 0, width, y + margin)).convert('RGB')
    canvas.save(out)
    return out


def gifs(imgdir, manifest, outdir):
    """An animated GIF per animation of `manifest`'s anim_NAME_NN frames."""
    from PIL import Image
    names = sorted({f[len('anim_'):-len('_00.png')] for f, _ in manifest if f.startswith('anim_') and f.endswith('_00.png')})
    made = []
    for n in names:
        frames = sorted(f for f, _ in manifest if f.startswith('anim_%s_' % n))
        ims = [Image.open(os.path.join(imgdir, f)).convert('RGB') for f in frames]
        path = os.path.join(outdir, 'anim_%s.gif' % n)
        ims[0].save(path, save_all=True, append_images=ims[1:], duration=90, loop=0)
        made.append(path)
    return made


def main(argv):
    o = parse(argv)
    game = mk.game_dir(o['game_dir'])
    if not game: sys.exit('the game folder was not found (--game-dir, or $YO3_GAME_DIR): the figures are built on the player\'s own files')
    with open(o['glb'], 'rb') as f: data = f.read()
    stem = stem_of(o['glb'])
    out = o['out'] or os.path.join(mk.WORK, 'preview', stem)
    os.makedirs(out, exist_ok=True)
    imgdir = os.path.join(out, 'img')
    shutil.rmtree(imgdir, ignore_errors=True)
    spec, donor, label = base_figure(o)
    scale = float(o['scale']) if o['scale'] else figure_scale(spec)
    rigp = mk.find_rig(o['rig'], donor)
    rig = mk.rig_joints(rigp) if rigp else None
    rows = []
    if o['check']:
        rep = part_check.check_glb(data, os.path.basename(o['glb']), rig, o['slot'], scale, game, o['item'], donor=donor)
        rows = rep.rows
        with open(os.path.join(out, 'check.txt'), 'w') as f: f.write(rep.render() + '\n')
        print(rep.render())
        if rep.failed: print('\nthe check failed; fix the FAIL lines first (the preview may still show what it can)', file=sys.stderr)
    with tempfile.TemporaryDirectory() as tmp:
        parts = os.path.join(tmp, 'parts')
        name = 'pv_' + stem
        try:
            conv = mk.converter()
            beside = conv.expressions_beside(os.path.dirname(os.path.abspath(o['glb'])), stem) if stem.endswith('face') else None
            mdl, textures = conv.convert(data, name, rig, None, None, beside)
        except ValueError as e:
            sys.exit('conversion stopped: %s' % e)
        os.makedirs(parts)
        import yo3mdl
        mats = [v[0].decode() for t, v in yo3mdl.parse(mdl) if t == 2]
        joints = [d['name'].decode() for t, v in yo3mdl.parse(mdl) if t == 10 and v['name'] != b'body_sk' for d in iter_weights(v)]
        kind = o['slot'] or mk.part_kind(mats, joints)
        if not kind: sys.exit('cannot tell what kind of part this is: give --slot hair|outfit|cape|accessory|disk|face')
        if kind == 'disk':      # the figure builder wears the part's `duel_disc...` frame
            mdl, textures = mk.converter().convert(data, name, rig, None, 'duel_disc_' + name)
        open(os.path.join(parts, name + '.mdl'), 'wb').write(mdl)
        for tf, png in textures: open(os.path.join(parts, tf), 'wb').write(png)
        entry = 'own:' + name + ('~' + o['tint'] if o['tint'] else '')
        if kind == 'disk' and o['tint']: sys.exit('a disk has no tint')
        new, old = mk.swap_part(spec, kind, entry if kind != 'disk' else 'own:' + name, o['mode'])
        if o['scale']: new = with_scale(new, scale)
        print('\nfigure (%s): %s\n  %s %s' % (label, new, 'replaced ' + old if old else 'added', kind), file=sys.stderr)
        views = 'picker,turn,sets,portrait' + (',anim' if o['anim'] else '')
        manifest = [tuple(m) for m in run_cargo(imgdir, new, donor, parts, game, views, o)]
    title = '%s  |  %s on %s (np%03d, scale %g)  |  %s' % (os.path.basename(o['glb']), kind, label, donor, scale, 'replaces ' + old if old else 'added')
    path = sheet(imgdir, manifest, title, rows, os.path.join(out, 'sheet.png'))
    made = gifs(imgdir, manifest, out) if o['anim'] else []
    print('\nsheet:', path)
    for g in made: print('gif:  ', g)
    return 1 if any(r['level'] == 'FAIL' for r in rows) else 0


def iter_weights(frame):
    for t, v in frame['items']:
        if t == 10:
            yield from iter_weights(v)
        if t == 0x14:
            for st, d in v['sub']:
                if st == 0x46: yield d


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
