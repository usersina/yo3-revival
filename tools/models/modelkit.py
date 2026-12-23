"""What the designer tools of tools/models share: where the game, the rig, the part files and the NPC roster are, the
converter and the rig tool loaded by file name, the rules a part answers to (the kinds of material, which joints the donor
has, the game's own parts' sizes) and a small PNG reader. No Blender, no game files needed to import it."""
import importlib.util, json, os, re, struct, subprocess, sys, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, '..', '..'))
sys.path.insert(0, os.path.join(HERE, '..', 're'))

PARTS = os.path.join(ROOT, 'crates', 'yo3-data', 'assets', 'parts')
KONAMI_BASED = os.path.join(ROOT, 'crates', 'yo3-data', 'assets', 'konami-based')


def part_dirs():
    """Every folder of own parts: assets/parts, then each character's in assets/konami-based (a folder that may be deleted)."""
    based = sorted(os.listdir(KONAMI_BASED)) if os.path.isdir(KONAMI_BASED) else []
    return [PARTS] + [d for d in (os.path.join(KONAMI_BASED, c) for c in based) if os.path.isdir(d)]


def part_dir(name):
    """The folder part NAME is kept in: where it is, else where the other parts of its character are (dz_cape beside dz_hair), else assets/parts."""
    dirs = part_dirs()
    for d in dirs:
        if os.path.exists(os.path.join(d, name + '.mdl')): return d
    prefix = name.split('_')[0] + '_'
    for d in dirs[1:]:
        if any(f.startswith(prefix) and f.endswith('.mdl') for f in os.listdir(d)): return d
    return PARTS
NPCS = os.path.join(ROOT, 'engine', 'added', 'npcs')     # one file per NPC (tools/engine/npcs.py)
ITEMS = os.path.join(ROOT, 'engine', 'added', 'avatar-items.json')
ADDED = os.path.join(ROOT, 'engine', 'added-cards.json')
WORK = os.path.join(ROOT, 'logs', 'models')           # ignored by git: the rig and the starter file are made from the player's game
DEFAULT_GAME = os.path.expanduser('~/.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3')


def load(name, filename):
    """A tool of this folder by its file name (they have hyphens)."""
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, filename))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def converter():
    return load('gltf_to_mdl', 'gltf-to-mdl.py')


def game_dir(arg=None):
    """The game folder: `--game-dir`, $YO3_GAME_DIR, the usual Wine place; None when it has no `package` folder."""
    for cand in (arg, os.environ.get('YO3_GAME_DIR'), DEFAULT_GAME):
        if cand and os.path.isdir(os.path.join(cand, 'package')):
            return cand
    return None


def rig_stem(donor=5):
    """The rig's file stem for a donor body: `rig-np005`, `rig-np016`."""
    return 'rig-np%03d' % int(donor)


def find_rig(arg=None, donor=5):
    """The rig .glb: `--rig`, $YO3_RIG, logs/models/rig/rig-npNNN.glb of the donor (`task models:rig`, np005 by default); else
    None. (An older rig handed out by hand, such as a designer pack's, is not looked for: it may predate joints the tools now
    expect, and the starter needs the .blend made beside the generated .glb.)"""
    cands = [arg, os.environ.get('YO3_RIG') if int(donor) == 5 else None, os.path.join(WORK, 'rig', rig_stem(donor) + '.glb')]
    for cand in cands:
        if cand and os.path.isfile(cand):
            return cand
    return None


def ensure_rig(game=None, quiet=False, donor=5):
    """The rig .glb of a donor, made with Blender from the player's game files when none exists yet (`logs/models/rig`)."""
    rig = find_rig(None, donor)
    if rig:
        return rig
    out = os.path.join(WORK, 'rig')
    cmd = ['blender', '--background', '--python', os.path.join(HERE, 'export-rig.py'), '--']
    if game:
        cmd += ['--game-dir', game]
    cmd += ['--donor', str(int(donor)), '--out', out]
    r = subprocess.run(cmd, capture_output=True, text=True)
    glb = os.path.join(out, rig_stem(donor) + '.glb')
    if r.returncode or not os.path.isfile(glb):
        raise SystemExit('could not make the rig (is Blender installed and the game found?):\n' + (r.stdout + r.stderr)[-1500:])
    if not quiet:
        print('made the rig in', out, file=sys.stderr)
    return glb


def rig_joints(path):
    with open(path, 'rb') as f:
        return converter().rig_joints(f.read())


# The kinds of material the game picks by name prefix (docs/client-internals.md, 3D models): the part's kind, and a part's
# meaning for the tools.
MATERIAL_KINDS = ('flesh', 'hair', 'eye', 'body', 'ddisk', 'accessory', 'glass')

# The joints np005 (the rig's donor) lacks that the avatar master has: a part weighted to them gets them from its own
# skeleton and the master's keys (`motion=a`). Measured on the game's files (export-rig.py: 75 donor joints, 25 more).
MASTER_ONLY = ('mant_root', 'mantC_1', 'mantC_2', 'mantL_01', 'mantL_02', 'mantL_03', 'mantR_01', 'mantR_02', 'mantR_03',
               'eri_L', 'eri_R', 'eri_Rrim', 'hair4')
MASTER_ONLY_PREFIX = ('mant', 'eri_', 'skirt_', 'group1')

# The five joints the game classifies a body by (`CSkinnedMesh_classifyBodyType`, 0x5ABDC0): a model with none weighted
# loses every animation. A part is worn on a donor that has them.
CLASSIFY = ('under', 'disc_root', 'neck', 'neck_face', 'hair_root')

# Triangles of the game's own avatar parts by kind: (file prefixes, smallest, median, largest). Measured on the retail
# `data/avatar/*.mdl` (2026-11-28): the budget a part should stay near.
GAME_TRIANGLES = {
    'hair': ('mh/fh', 276, 800, 3113),
    'outfit': ('mb/fb', 4982, 5700, 7843),
    'cape': ('mh/fh', 276, 800, 3113),
    'accessory': ('ma/fa/gl', 32, 300, 1520),
    'disk': ('dd', 941, 1140, 1287),
    'face': ('mf/ff', 598, 950, 1042),
}
MAX_TRIANGLES_PER_MESH = 65535 // 3     # the format's u16 corner count: three corners per triangle


def part_kind(material_names, joints=()):
    """What a part is, from its materials' prefixes and joints: hair, outfit, cape, accessory, disk, face, or None."""
    names = [m.lower().replace('alpha_', '').replace('add_', '') for m in material_names]
    if joints and all(j.startswith(('disc_', 'disk_')) for j in joints): return 'disk'
    if any(n.startswith('ddisk') for n in names): return 'disk'
    if any(n.startswith('hair') for n in names): return 'hair'
    if any(n.startswith(('accessory', 'glass')) for n in names): return 'accessory'
    if any(n.startswith(('flesh', 'eye')) for n in names): return 'face'
    if any(n.startswith('body') for n in names):
        mant = [j for j in joints if j.startswith('mant')]
        others = [j for j in joints if not j.startswith('mant')]
        if mant and len(mant) >= len(others): return 'cape'
        return 'outfit'
    return None


def game_part_kind(model):
    """The kind of one of the game's avatar parts by its file name (`mh001`, `fb004`, `dd001`, `gl003`, `mf001`)."""
    stem = model.replace('own:', '')
    if stem.startswith(('mh', 'fh')): return 'hair'
    if stem.startswith(('mb', 'fb')): return 'outfit'
    if stem.startswith(('ma', 'fa', 'gl')): return 'accessory'
    if stem.startswith(('mf', 'ff')): return 'face'
    if stem.startswith('dd'): return 'disk'
    return None


def own_part_kind(name):
    """The kind of one of our own parts (assets/parts/NAME.mdl) from the materials and weights its file carries."""
    import yo3mdl
    path = os.path.join(part_dir(name), name + '.mdl')
    if not os.path.isfile(path): return None
    top = yo3mdl.parse(open(path, 'rb').read())
    mats = [v[0].decode() for t, v in top if t == 2]
    joints = []
    def walk(nd):
        for t, v in nd['items']:
            if t == 10: walk(v)
            if t == 0x14: joints.extend(d['name'].decode() for st, d in v['sub'] if st == 0x46)
    for t, v in top:
        if t == 10 and v['name'] != b'body_sk': walk(v)
    return part_kind(mats, joints)


def spec_kind(item):
    """The kind of one entry of a figure's part list (`mh001+mh0100`, `own:dartz_cape`, `mb012~ff0000`)."""
    model = re.split(r'[+~]', item)[0]
    if model.startswith('own:'): return own_part_kind(model[4:])
    return game_part_kind(model)


def swap_part(spec, kind, new, mode='replace'):
    """The figure spec with the part `new` (an entry like `own:NAME`) in place of the first part of the same kind
    (`replace`, the default), or added (`add`) when there is none or the mode says so. Disks go in `disk=`. Returns
    (spec, replaced entry or None)."""
    if not spec.startswith('avatar:'): raise ValueError('only an avatar figure (avatar:...) can wear a part, not %r' % spec)
    items = spec[len('avatar:'):].split(',')
    if kind == 'disk':
        old = next((i for i in items if i.startswith('disk=')), None)
        items = [i for i in items if not i.startswith('disk=')]
        items.append('disk=' + new)
        return 'avatar:' + ','.join(items), old
    old = None
    if mode == 'replace':
        for k, i in enumerate(items):
            if '=' in i: continue
            if spec_kind(i) == kind:
                old, items[k] = i, new
                break
    if old is None:
        # Added after the last part (before the options), the way the cape follows the hair in Dartz's figure.
        at = max([k for k, i in enumerate(items) if '=' not in i] or [-1]) + 1
        items.insert(at, new)
    return 'avatar:' + ','.join(items), old


def npc(name, root=None):
    """(npc dict, its file) of the custom NPC called `name` (case-insensitive, or its slot), under engine/added/npcs/."""
    spec = importlib.util.spec_from_file_location('npcs', os.path.join(ROOT, 'tools', 'engine', 'npcs.py'))
    npcs = importlib.util.module_from_spec(spec); spec.loader.exec_module(npcs)
    return npcs.find(name, root or NPCS)


# A PNG, enough to read the pixels of what a designer paints: 8-bit grey, grey+alpha, RGB or RGBA, not interlaced.
def read_png(data):
    """(width, height, [(r, g, b, a)]) of an 8-bit non-interlaced PNG; ValueError for the rest (indexed, 16-bit, interlaced)."""
    if data[:8] != b'\x89PNG\r\n\x1a\n': raise ValueError('not a PNG')
    p, idat, hdr = 8, b'', None
    while p < len(data):
        n, kind = struct.unpack('>I4s', data[p:p + 8])
        body = data[p + 8:p + 8 + n]
        if kind == b'IHDR': hdr = struct.unpack('>IIBBBBB', body)
        elif kind == b'IDAT': idat += body
        p += 12 + n
    w, h, depth, color, _, _, inter = hdr
    if depth != 8 or inter or color not in (0, 2, 4, 6): raise ValueError('only 8-bit non-interlaced grey, RGB or RGBA PNGs are read here')
    bpp = {0: 1, 2: 3, 4: 2, 6: 4}[color]
    raw = zlib.decompress(idat)
    stride = w * bpp
    prev = bytearray(stride)
    rows = []
    for y in range(h):
        f = raw[y * (stride + 1)]
        line = bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for i in range(stride):
            a = line[i - bpp] if i >= bpp else 0
            b = prev[i]
            c = prev[i - bpp] if i >= bpp else 0
            if f == 1: line[i] = (line[i] + a) & 255
            elif f == 2: line[i] = (line[i] + b) & 255
            elif f == 3: line[i] = (line[i] + (a + b) // 2) & 255
            elif f == 4:
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                line[i] = (line[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(line); prev = line
    px = []
    for line in rows:
        for x in range(w):
            q = line[x * bpp:(x + 1) * bpp]
            px.append((q[0], q[0], q[0], 255) if color == 0 else (q[0], q[0], q[0], q[1]) if color == 4 else (q[0], q[1], q[2], 255) if color == 2 else tuple(q))
    return w, h, px
