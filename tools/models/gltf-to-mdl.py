#!/usr/bin/env python3
"""Converts a glTF 2.0 binary (.glb) modelled in Blender on the donor's reference rig into a part file of the game's
`.mdl` format plus its texture, ready to name in a figure (`avatar:own:NAME,...`, crates/yo3-data/assets/parts/).

    python3 tools/models/gltf-to-mdl.py IN.glb [OUT_DIR] [--name NAME] [--rig RIG.glb | --no-rig-check] [--rename a=b,...] [--frame FRAME]
                                                                       [--expressions DIR]
                                                                       writes OUT_DIR/NAME.mdl and OUT_DIR/NAME.png (OUT_DIR: where NAME is kept, else crates/yo3-data/assets/parts)

What it reads: every skinned mesh node not named REF_* (positions, UV 0, joints and weights, triangle indices), the skin's
joint names (the donor's: `neck_face`, `upper_02`, ...), and the base colour image of each material (a PNG, a power of
two up to 1024 on a side; the game's own are 256 or less). What it writes: one mesh per primitive in a frame called NAME, faces with their own corners,
positions in the game's axes, UVs as stored (v from the top in both), each joint's weights (the four largest, summing to
1), the material named as in Blender (keep its `hair`, `body`, `accessory` prefix: the game picks the material kind by it).

Axes: glTF is y-up, the figure facing +z, +x its left (right-handed); the game's models are y-up, facing -z, +x its left.
So game = (x, y, -z), and the triangles keep their order: a glTF triangle counter-clockwise seen from outside becomes
the game's clockwise-from-outside (a closed mesh then has a negative signed volume, as the loader expects).

The inverse bind matrices written are translations by minus each joint's position, a stand-in: yo3_data::figure replaces
them with the donor body's own when it wears the part (the joints' bind orientations are the donor's, not Blender's).

Joints of its own: a part also carries a `body_sk` skeleton, the chain of frames from the root down to every joint its
meshes are weighted to (each frame a translation by the joint's offset from its parent, no rotation). A joint the donor
body lacks (the cape's `mant_*`, a skirt's `skirt_*`, the collar's `eri_*`, hair joints the donor has not) is added from
it, under its parent, and moves as the avatar master's does (`motion=`, yo3_data::figure); the others are the donor's.

Renaming: `--rename neck_face=face` writes that joint under another name (a player item's hair and glasses weight the head
joint as `face`; the bodies and NPC figures call it `neck_face`), in the weights and the part's skeleton.

A duel disk part (`disk=own:NAME`): the figure builder wears the part's frame called `duel_disc...` that holds meshes, so
name it so: `--frame duel_disc_NAME`, with the mesh weighted to `disc_root`.

A face of its own (`avatar:own:dartz_face,...`: a part named `face` or ending `_face` is the figure's face) keeps itself in
the five duel faces. Beside the neutral texture it may bring up to four expression textures of the same size, `NAME_smile.png`,
`NAME_angry.png`, `NAME_shocked.png`, `NAME_closed.png`, painted on the same UVs: the converter takes them from the folder of
the .glb (or `--expressions DIR`) and writes them beside the part. Without them the face's joints are posed instead.

Bones of your own: a bone that is not in the rig, a descendant of rig bones through new ones only (wings from `upper_02`, a
tail from `under`), may be weighted: its frame goes in the part's skeleton and the figure builder adds it under its parent. Rig
bones still may not be moved or renamed. The glTF's animations become the part's own keys (docs/3d/pieces.md, "Bones and
animation of your own"): an action named for a game animation set (its name `summon_00c`, or its number `3`) or `all` (a loop for
every set) is written as an animation of that name, holding rotation (and position) keys per frame at 30 a second (frame N of the
Blender timeline is frame N of the game's) for every joint it keys. Each is a layer the figure builder puts on the motion under
it (`yo3_data::rigs::layer`): on a new bone its motion from rest, on the donor's own bones and the cape, skirt, collar and hair
joints a change on the game's keys (docs/3d/pieces.md, "Motion of your own"). The game's own motion in a character file (actions
`NN name`) is never written.

Checking against the rig: with `--rig rig-np005.glb` (or $YO3_RIG, or logs/models/rig/rig-np005.glb, which `task models:rig`
writes, when it exists) every weighted joint must be a bone of that rig, in its place, or the conversion stops naming the bone and the
nearest bone names; `--no-rig-check` skips it. The rig is made by tools/models/export-rig.py from your game files."""
import json, os, struct, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 're'))
import yo3mdl

# The biggest texture side the converter takes on a part: 1024, proven live (2026-11-28: 512 and 1024 faces in the picker, the
# talk, the janken face and the duel's cut-ins, docs/3d/painting.md, "Textures"). The game's own parts are 256 or less.
MAX_TEXTURE = 1024

COMPONENT = {5120: ('b', 1), 5121: ('B', 1), 5122: ('h', 2), 5123: ('H', 2), 5125: ('I', 4), 5126: ('f', 4)}
WIDTH = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}

class Glb:
    def __init__(self, data):
        if data[:4] != b'glTF': raise ValueError('not a .glb file')
        n = struct.unpack_from('<I', data, 12)[0]
        self.j = json.loads(data[20:20 + n])
        m = 20 + n
        ln, kind = struct.unpack_from('<II', data, m)
        self.bin = data[m + 8:m + 8 + ln] if kind == 0x004E4942 else b''

    def view(self, i):
        v = self.j['bufferViews'][i]
        return self.bin[v.get('byteOffset', 0):v.get('byteOffset', 0) + v['byteLength']]

    def accessor(self, i):
        """The accessor's rows (tuples), with normalized integers as floats."""
        a = self.j['accessors'][i]
        fmt, size = COMPONENT[a['componentType']]
        w = WIDTH[a['type']]
        v = self.j['bufferViews'][a['bufferView']]
        base = v.get('byteOffset', 0) + a.get('byteOffset', 0)
        stride = v.get('byteStride') or size * w
        rows = []
        for k in range(a['count']):
            row = struct.unpack_from('<%d%s' % (w, fmt), self.bin, base + k * stride)
            if a.get('normalized'):
                top = {'b': 127, 'B': 255, 'h': 32767, 'H': 65535}[fmt]
                row = tuple(max(x / top, -1.0) for x in row)
            rows.append(row)
        return rows

def world_positions(j):
    """Each node's world translation (glTF axes), by walking the node tree with full matrices."""
    nodes = j['nodes']
    parent = {}
    for i, n in enumerate(nodes):
        for c in n.get('children', []): parent[c] = i
    def local(n):
        if 'matrix' in n: return [n['matrix'][c * 4 + r] for r in range(4) for c in range(4)]   # column-major -> rows
        t, q, s = n.get('translation', [0, 0, 0]), n.get('rotation', [0, 0, 0, 1]), n.get('scale', [1, 1, 1])
        x, y, z, w = q
        r = [[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
             [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
             [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]
        m = [[r[a][b] * s[b] for b in range(3)] + [t[a]] for a in range(3)] + [[0, 0, 0, 1]]
        return [x for row in m for x in row]
    cache = {}
    def world(i):
        if i not in cache:
            l = local(nodes[i])
            if i in parent:
                p = world(parent[i])
                l = [sum(p[r * 4 + k] * l[k * 4 + c] for k in range(4)) for r in range(4) for c in range(4)]
            cache[i] = l
        return cache[i]
    return {i: (world(i)[3], world(i)[7], world(i)[11]) for i in range(len(nodes))}

def png_size(png):
    if png[:8] != b'\x89PNG\r\n\x1a\n': raise ValueError('a texture that is not a PNG (export images as PNG: Auto picks it for an opaque or alpha image)')
    return struct.unpack('>II', png[16:24])

def skeleton(nodes, pos, parent_of, node_named, weighted, joint_nodes, rename=None):
    """The `body_sk` frame holding the chain from the root to each weighted joint: a frame per joint with no rotation and
    the translation from its parent's bind position (game axes: x, y, -z), children in the order the file lists them."""
    keep = set()
    for jn in weighted:
        k = node_named[jn]
        while k is not None and k not in keep:
            keep.add(k); k = parent_of.get(k) if parent_of.get(k) in joint_nodes else None
    def game(k): return (pos[k][0], pos[k][1], -pos[k][2])
    def frame(k, at):
        here = game(k)
        mat = struct.pack('<16f', 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, here[0] - at[0], here[1] - at[1], here[2] - at[2], 1)
        kids = [(10, frame(c, here)) for c in nodes[k].get('children', []) if c in keep]
        jn = nodes[k].get('name', 'joint%d' % k)
        return dict(name=(rename or {}).get(jn, jn).encode(), items=[(0xb, mat)] + kids)
    roots = [k for k in sorted(keep) if parent_of.get(k) not in keep]
    return dict(name=b'body_sk', items=[(10, frame(k, (0.0, 0.0, 0.0))) for k in roots])

def rig_joints(data):
    """{joint name: bind position in the game's axes} of a rig .glb (export-rig.py's armature)."""
    j = Glb(data).j
    pos = world_positions(j)
    out = {}
    for sk in j.get('skins', []):
        for k in sk['joints']:
            x, y, z = pos[k]
            out[j['nodes'][k].get('name', 'joint%d' % k)] = (x, y, -z)
    return out

def check_joints(used, rig, positions):
    """Raises ValueError for the first weighted joint that is not a bone of the rig, or that moved from its place."""
    import difflib
    for jn in sorted(used):
        if jn not in rig:
            near = difflib.get_close_matches(jn, rig, n=3, cutoff=0.5)
            raise ValueError("a vertex group named %r is not a joint of the rig%s (the exporter keeps only groups named for bones; "
                             "if the rig predates cape, skirt, collar and hair joints, make it again with tools/models/export-rig.py)"
                             % (jn, '; did you mean ' + ' or '.join(repr(n) for n in near) if near else ''))
        d = max(abs(a - b) for a, b in zip(rig[jn], positions[jn]))
        if d > 0.75: raise ValueError('the bone %r moved %.1f units from the rig (do not move bones: only their weights matter)' % (jn, d))


# ---------------------------------------------------------------------------------------------------------------------
# Bones of our own and the part's own animations (docs/3d/pieces.md, "Bones and animation of your own")

FPS = 30                    # the game's animation rate: Blender frame N is game frame N, the scene at 30 fps
IDENTITY = (0.0, 0.0, 0.0, 1.0)
SWINGING = ('mant', 'skirt', 'eri_', 'hair')       # yo3_data::bake::is_swinging: joints the part's keys may override

def q_mul(a, b):
    ax, ay, az, aw = a; bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz)

def q_conj(a): return (-a[0], -a[1], -a[2], a[3])

def q_norm(a):
    n = sum(c * c for c in a) ** 0.5 or 1.0
    return tuple(c / n for c in a)

def q_slerp(a, b, t):
    d = sum(x * y for x, y in zip(a, b))
    if d < 0: b, d = tuple(-c for c in b), -d
    if d > 0.9995: return q_norm(tuple(x + (y - x) * t for x, y in zip(a, b)))
    import math
    th = math.acos(min(1.0, d)); s = math.sin(th)
    ka, kb = math.sin((1 - t) * th) / s, math.sin(t * th) / s
    return q_norm(tuple(ka * x + kb * y for x, y in zip(a, b)))

def q_rotate(q, v):
    """The vector `v` turned by the unit quaternion `q` (x, y, z, w)."""
    x, y, z, w = q
    t = (2 * (y * v[2] - z * v[1]), 2 * (z * v[0] - x * v[2]), 2 * (x * v[1] - y * v[0]))
    return (v[0] + w * t[0] + (y * t[2] - z * t[1]), v[1] + w * t[1] + (z * t[0] - x * t[2]), v[2] + w * t[2] + (x * t[1] - y * t[0]))

def node_rotation(n):
    """A node's rest rotation (x, y, z, w): its `rotation`, or the turn of its `matrix` (no shear assumed)."""
    if 'matrix' in n:
        m = n['matrix']; cols = []
        for c in range(3):
            l = (m[c * 4] ** 2 + m[c * 4 + 1] ** 2 + m[c * 4 + 2] ** 2) ** 0.5 or 1.0
            cols.append((m[c * 4] / l, m[c * 4 + 1] / l, m[c * 4 + 2] / l))
        r = [[cols[c][rr] for c in range(3)] for rr in range(3)]
        tr = r[0][0] + r[1][1] + r[2][2]
        if tr > 0:
            s = (tr + 1) ** 0.5 * 2; return q_norm(((r[2][1] - r[1][2]) / s, (r[0][2] - r[2][0]) / s, (r[1][0] - r[0][1]) / s, 0.25 * s))
        i = max(range(3), key=lambda k: r[k][k]); j, k = (i + 1) % 3, (i + 2) % 3
        s = (1 + r[i][i] - r[j][j] - r[k][k]) ** 0.5 * 2
        q = [0.0] * 4; q[i] = 0.25 * s; q[j] = (r[j][i] + r[i][j]) / s; q[k] = (r[k][i] + r[i][k]) / s; q[3] = (r[k][j] - r[j][k]) / s
        return q_norm(tuple(q))
    return q_norm(tuple(n.get('rotation', IDENTITY)))

def is_swinging_name(name): return not name.endswith('root') and name.startswith(SWINGING)

def new_bones(weighted, rig, rig_pos, positions, nodes, parent_of, node_named, joint_nodes):
    """The weighted joints that are bones of the designer's own: not in the rig, and descending from a rig bone through new
    bones only. Raises ValueError for one that does not (a bone hung from nothing the game has), a name the file format
    cannot take, or a new bone sitting in the place of a rig bone under a near name (a renamed rig bone)."""
    import difflib, re
    new = {jn for jn in weighted if jn not in rig}
    for jn in sorted(new):
        if jn == 'neutral_bone':
            raise ValueError("a vertex group named 'neutral_bone' (Blender's exporter writes it for vertices whose vertex groups match no bone of the armature: a misspelt or deleted group)")
        if not re.fullmatch(r'[A-Za-z][A-Za-z0-9_]{0,30}', jn):
            raise ValueError('new bone %r: a name of letters, digits and _ (at most 31, starting with a letter)' % jn)
        if jn not in node_named: raise ValueError('a vertex group named %r is not a bone of the armature' % jn)
        k, seen = node_named[jn], set()
        while parent_of.get(k) in joint_nodes and k not in seen:
            seen.add(k); k = parent_of[k]
            if nodes[k].get('name') in rig: break
        else:
            raise ValueError('new bone %r hangs from no bone of the rig (a new bone must be a child of a rig bone, directly or through other new bones)' % jn)
        if nodes[k].get('name') not in rig:
            raise ValueError('new bone %r hangs from no bone of the rig (a new bone must be a child of a rig bone, directly or through other new bones)' % jn)
        near = [n for n in difflib.get_close_matches(jn, rig, n=3, cutoff=0.8) if max(abs(a - b) for a, b in zip(rig_pos[n], positions[jn])) < 0.75]
        if near:
            raise ValueError('the bone %r is where the rig\'s %r is: a renamed rig bone? (do not rename bones: only weights matter; a new bone needs a name and a place of its own)' % (jn, near[0]))
    return new

import re
GAME_MOTION = re.compile(r'^\d\d ')    # the game's own motion in a character file (`03 summon_00c`, motion.blender.py): never written

def animations(g, nodes, parent_of, node_named, pos, emit):
    """The part's own animations: {action name: {joint: [(kind, [(frame, floats)])]}} from the glTF's animations, for the joints
    named in `emit`. Rotation keys are the stored form the game reads (w, then x, y, z of the inverse, in the game's axes) as
    the turn of the bone from its bind pose in the world's axes at bind, relative to its parent; position keys the joint's local
    offset in the game's axes, and beside them the change of position alone in the world's axes (track kind 3,
    `yo3_data::rigs::POSITION_CHANGE`: on a joint of the donor's own the action is a layer on the game's keys, and the figure
    adds that change to the joint's position). One key per frame at 30 a second (Blender frame N = game frame N); a joint whose
    action never leaves its bind pose has no track. The game's own motion in the file (actions `NN name`) is left out: it is
    made from the player's game files. Returns (animations, notes): notes name the sampling rates that do not fit."""
    j = g.j
    wrot = {}
    def world_rot(i):
        if i not in wrot:
            q = node_rotation(nodes[i])
            wrot[i] = q_norm(q_mul(world_rot(parent_of[i]), q)) if i in parent_of else q
        return wrot[i]
    out, notes = {}, []
    for ai, anim in enumerate(j.get('animations', [])):
        name = anim.get('name') or 'animation%d' % ai
        if GAME_MOTION.match(name): continue
        chans = {}
        for ch in anim['channels']:
            node, path = ch['target'].get('node'), ch['target']['path']
            if node is None or path not in ('rotation', 'translation'): continue
            if nodes[node].get('name') not in emit: continue
            sm = anim['samplers'][ch['sampler']]
            times = [r[0] for r in g.accessor(sm['input'])]
            vals = g.accessor(sm['output'])
            if sm.get('interpolation') == 'CUBICSPLINE': vals = vals[1::3]
            chans.setdefault(node, {})[path] = (times, vals, sm.get('interpolation', 'LINEAR') == 'STEP')
        if not chans: continue
        t_all = [t for c in chans.values() for tv in c.values() for t in tv[0]]
        off = [abs(t * FPS - round(t * FPS)) for t in t_all]
        if max(off) > 0.06: notes.append('action %r has keys between frames (not on a 30 a second timeline: set the scene to 30 fps): resampled' % name)
        f0, f1 = round(min(t_all) * FPS), round(max(t_all) * FPS)       # Blender 5.3 writes a key at frame N as N/30 seconds
        joints = {}
        for node, c in chans.items():
            jn = nodes[node]['name']
            p = parent_of.get(node)
            rest_q = node_rotation(nodes[node])
            rb = world_rot(p) if p is not None else IDENTITY
            rest_t = nodes[node].get('translation', [0.0, 0.0, 0.0])
            def at(path, t):
                times, vals, step = c[path]
                if t <= times[0]: return vals[0]
                if t >= times[-1]: return vals[-1]
                k = next(i for i in range(1, len(times)) if times[i] >= t)
                if step: return vals[k - 1]
                u = (t - times[k - 1]) / ((times[k] - times[k - 1]) or 1.0)
                if path == 'rotation': return q_slerp(tuple(vals[k - 1]), tuple(vals[k]), u)
                return tuple(a + (b - a) * u for a, b in zip(vals[k - 1], vals[k]))
            rot_keys, pos_keys, change_keys, last, moved_r, moved_p = [], [], [], None, False, False
            for f in range(f0, f1 + 1):
                t = f / FPS
                if 'rotation' in c:
                    q = q_norm(tuple(at('rotation', t)))
                    d = q_norm(q_mul(q_mul(rb, q_mul(q, q_conj(rest_q))), q_conj(rb)))       # the turn in the world's axes at bind
                    if last is not None and sum(a * b for a, b in zip(d, last)) < 0: d = tuple(-x for x in d)
                    last = d
                    gx, gy, gz, w = -d[0], -d[1], d[2], d[3]                               # glTF -> game axes: one mirror in z
                    rot_keys.append((f, (w, -gx, -gy, -gz)))                                # the key stores the inverse
                    moved_r = moved_r or abs(d[3]) < 0.99999
                if 'translation' in c:
                    tr = at('translation', t)
                    dv = q_rotate(rb, tuple(a - b for a, b in zip(tr, rest_t)))
                    here = pos[node]; up = pos[p] if p is not None else (0.0, 0.0, 0.0)
                    rest = (here[0] - up[0], here[1] - up[1], -(here[2] - up[2]))        # the part's own frame offset, game axes
                    pos_keys.append((f, (rest[0] + dv[0], rest[1] + dv[1], rest[2] - dv[2])))
                    change_keys.append((f, (dv[0], dv[1], -dv[2])))
                    moved_p = moved_p or max(abs(x) for x in dv) > 1e-3
            tracks = []
            if rot_keys and moved_r: tracks.append((0, rot_keys))
            if pos_keys and moved_p:
                tracks.append((2, pos_keys))
                tracks.append((3, change_keys))
            if tracks: joints[jn] = tracks
        if joints: out[name] = joints
    return out, notes

def part_animations(g, rig=None):
    """(animations, notes, layers) of a glb: `animations()` for every joint, and `layers`, the joints keyed that are the donor's
    own (in `rig`, `rig_joints()`, and not a cape, skirt, collar or hair joint): on those an action is a layer on the game's
    motion (`yo3_data::rigs::layer`). Without a rig, no joint is named a layer."""
    j = g.j; nodes = j['nodes']
    parent_of = {c: i for i, n in enumerate(nodes) for c in n.get('children', [])}
    node_named = {n.get('name'): i for i, n in enumerate(nodes)}
    joint_nodes = {k for sk in j.get('skins', []) for k in sk['joints']}
    pos = world_positions(j)
    names = {nodes[k].get('name', '') for k in joint_nodes}
    if not j.get('animations'): return {}, [], []
    mine, notes = animations(g, nodes, parent_of, node_named, pos, names)
    layers = sorted({jn for a in mine.values() for jn in a if rig is not None and jn in rig and not is_swinging_name(jn)})
    return mine, notes, layers

def animation_tops(anims):
    """The yo3mdl animation items (`0x28`) for `animations()`'s result, and the frame rate item that goes before them."""
    tops = [(1, FPS)] if anims else []
    for name in sorted(anims):
        items = []
        for jn, tracks in anims[name].items():
            keys = []
            for kind, ks in tracks:
                raw = [struct.pack('<H%df' % len(v), f, *v) for f, v in ks]
                keys.append((kind, raw))
            items.append((0x29, jn.encode(), keys))
        tops.append((0x28, dict(name=name.encode(), items=items)))
    return tops

EXPRESSIONS = ('smile', 'angry', 'shocked', 'closed')    # yo3_data::figure::EXPRESSIONS: the duel faces 1 to 4 after the neutral one

import re
JANKEN = re.compile(r'^opt1[1-6]_(goo|choki|par)_[LR]$')

def convert(data, name, rig=None, rename=None, frame_name=None, expressions=None):
    """The part's .mdl bytes and its textures [(file name, PNG bytes)]. `rig` is `rig_joints()` of the rig to check the
    weighted joints against, or None. `rename` {joint: name} writes a joint under another name (a player item's hair and
    glasses weight the head joint as `face`, the bodies as `neck_face`: `{'neck_face': 'face'}`), after the rig check.
    `expressions` {smile|angry|shocked|closed: PNG bytes} are a face's textures for the duel faces: the part's name must be `face`
    or end `_face`, and each picture has the neutral texture's size; they come back as `NAME_smile.png`... beside it."""
    rename = rename or {}
    frame_name = frame_name or name
    g = Glb(data); j = g.j
    nodes = j['nodes']
    pos = world_positions(j)
    meshes, materials, textures = [], [], []
    for ni, node in enumerate(nodes):
        if 'mesh' not in node or 'skin' not in node or node.get('name', '').startswith('REF_'): continue
        skin = j['skins'][node['skin']]
        joints = [nodes[k].get('name', 'joint%d' % k) for k in skin['joints']]
        for prim in j['meshes'][node['mesh']]['primitives']:
            if prim.get('mode', 4) != 4: raise ValueError('only triangle lists')
            at = prim['attributes']
            for need in ('POSITION', 'TEXCOORD_0', 'JOINTS_0', 'WEIGHTS_0'):
                if need not in at: raise ValueError('mesh %s has no %s (skin it, unwrap it)' % (node.get('name'), need))
            P, T, J, W = (g.accessor(at[k]) for k in ('POSITION', 'TEXCOORD_0', 'JOINTS_0', 'WEIGHTS_0'))
            idx = [r[0] for r in g.accessor(prim['indices'])] if 'indices' in prim else list(range(len(P)))
            tris = [idx[k:k + 3] for k in range(0, len(idx) - len(idx) % 3, 3)]
            mat = j['materials'][prim['material']] if 'material' in prim else {}
            mname = mat.get('name', 'body' + name)
            tex = None
            ti = mat.get('pbrMetallicRoughness', {}).get('baseColorTexture')
            if ti is not None:
                img = j['images'][j['textures'][ti['index']]['source']]
                png = g.view(img['bufferView']) if 'bufferView' in img else None
                if png is None: raise ValueError('the image must be embedded (export a .glb)')
                w, h = png_size(png)
                if w > MAX_TEXTURE or h > MAX_TEXTURE or w & (w - 1) or h & (h - 1): raise ValueError('texture %dx%d: a power of two up to %d' % (w, h, MAX_TEXTURE))
                tex = png
            meshes.append((node.get('name', name), P, T, J, W, tris, joints, mname, tex))
    if not meshes: raise ValueError('no skinned mesh in the file')
    if expressions:
        if not (name == 'face' or name.endswith('_face')): raise ValueError('expression textures belong to a face: name the part `face` or end its name `_face` (it is %r)' % name)
        first = next((t for m in meshes for t in [m[8]] if t is not None), None)
        if first is None: raise ValueError('expression textures need the face to have a texture of its own')
        for k, png in sorted(expressions.items()):
            if k not in EXPRESSIONS: raise ValueError('an expression is one of %s, not %r' % (', '.join(EXPRESSIONS), k))
            if png_size(png) != png_size(first): raise ValueError('%s is %dx%d, the face texture %dx%d: the same size, on the same UVs' % ((k,) + png_size(png) + png_size(first)))
    parent_of = {c: i for i, n in enumerate(nodes) for c in n.get('children', [])}
    node_named = {n.get('name'): i for i, n in enumerate(nodes)}
    used = {jn for m in meshes for jn in m[6]}
    weighted = set()
    for m in meshes:
        P, T, J, W, tris, joints = m[1], m[2], m[3], m[4], m[5], m[6]
        for tri in tris:
            for v in tri:
                for k in range(4):
                    if W[v][k] > 0: weighted.add(joints[J[v][k]])
    joint_nodes = {k for sk in j['skins'] for k in sk['joints']}
    new = set()
    if rig is not None:
        positions = {n: (pos[node_named[n]][0], pos[node_named[n]][1], -pos[node_named[n]][2]) for n in weighted if n in node_named}
        new = new_bones(weighted, rig, rig, positions, nodes, parent_of, node_named, joint_nodes)
        check_joints(weighted - new, rig, positions)
    # The part's own animations: the new bones', the cape, skirt, collar and hair joints', and the layers on the donor's own joints.
    emit = {n.get('name') for k, n in enumerate(nodes) if k in joint_nodes}
    anims, notes = animations(g, nodes, parent_of, node_named, pos, emit) if j.get('animations') and emit else ({}, [])
    for note in notes: print('note: ' + note, file=sys.stderr)
    items, tops = [], []
    seen_materials = {}
    out_textures = []
    texture_files = {}
    for mi, (mn, P, T, J, W, tris, joints, mname, tex) in enumerate(meshes):
        # one corner per triangle vertex: its position (game axes), UV and joint weights
        corners = []
        for tri in tris:
            for v in tri: corners.append(v)
        if len(corners) > 65535: raise ValueError('mesh %s: %d triangle corners, at most 65535 (the format\'s u16)' % (mn, len(corners)))
        pos_b = b''.join(struct.pack('<3f', P[v][0], P[v][1], -P[v][2]) for v in corners)
        uv_b = b''.join(struct.pack('<2f', T[v][0], T[v][1]) for v in corners)
        runs, faces = [], len(tris)
        left = faces
        while left:
            r = min(left, 32); runs.append((r - 1) << 3 | 3); left -= r
        per_joint = {}
        for ci, v in enumerate(corners):
            infl = sorted(((W[v][k], joints[J[v][k]]) for k in range(4) if W[v][k] > 0), reverse=True)[:4]
            total = sum(w for w, _ in infl)
            if total <= 0: raise ValueError('a vertex with no weight (every vertex needs a vertex group)')
            for w, jn in infl: per_joint.setdefault(jn, []).append((ci, w / total))
        subs = [(0x16, uv_b)]
        tfile = None
        if tex is not None:
            # one file per material: meshes sharing a material (a body and its hands) share its picture
            tfile = texture_files.get(mname)
            if tfile is None:
                tfile = (name if len(texture_files) == 0 else '%s_%d' % (name, len(texture_files))) + '.png'
                texture_files[mname] = tfile
                out_textures.append((tfile, tex))
        if mname not in seen_materials:
            seen_materials[mname] = True
            tops.append((2, (mname.encode(), dict(face=b'\xff\xff\xff\xff', power=struct.pack('<f', 0), specular=b'\0\0\0', emissive=b'\0\0\0',
                                                  textures=[('.\\\\' + tfile).encode()] if tfile else []))))
        subs.append((0x1a, dict(nmat=1, k=faces, idx=None, mats=[('ref', mname.encode())])))
        subs.append((0x3c, (len(per_joint),) * 3))
        # the joint's world position (glTF) -> game, for the stand-in inverse bind matrix
        by_name = {nodes[k].get('name'): k for k in j['skins'][0]['joints']} if j.get('skins') else {}
        for jn, lst in per_joint.items():
            ids, idruns = [c for c, _ in lst], []
            s = 0
            while s < len(ids):
                n = 1
                while s + n < len(ids) and ids[s + n] == ids[s] + n and n < 255: n += 1
                idruns.append((ids[s], n)); s += n
            vals = [struct.pack('<f', w) for _, w in lst]
            vruns, left = [], len(vals)
            while left: r = min(left, 127); vruns.append((1, r)); left -= r
            p = pos[by_name[jn]] if jn in by_name else (0, 0, 0)
            ibm = struct.pack('<16f', 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, -p[0], -p[1], p[2], 1)
            subs.append((0x46, dict(name=rename.get(jn, jn).encode(), n=len(lst), idruns=idruns, vals=vals, vruns=vruns, mat=ibm)))
        items.append((0x14, dict(name=mn.encode(), pos=pos_b, face_ctl=runs, face_sizes=[3] * faces, sub=subs)))
    # Meshes named as the game's janken hands (`opt11_goo_L`, `opt13_choki_L`, `opt15_par_L`, `opt12_goo_R`...) go into a
    # `hands` frame, each in a frame of that name with its mesh named `NAMEShape`, as the game's bodies hold theirs: the
    # animations show and hide those frames by name, and a figure wears them with `hands=own:NAME`. The rest then sits in
    # a child frame of its own (`body`), so the part's frame holds no mesh directly and the hands are worn only on request.
    hand_items = [it for it in items if JANKEN.match(it[1]['name'].decode())]
    if hand_items:
        body_items = [it for it in items if it not in hand_items]
        hands = []
        for it in hand_items:
            node = it[1]['name'].decode()
            it[1]['name'] = (node + 'Shape').encode()
            hands.append((10, dict(name=node.encode(), items=[(0xc, None), it])))
        children = ([(10, dict(name=b'body', items=[(0xc, None)] + body_items))] if body_items else []) + [(10, dict(name=b'hands', items=[(0xc, None)] + hands))]
        frame = dict(name=frame_name.encode(), items=[(0xc, None)] + children)
    else:
        frame = dict(name=frame_name.encode(), items=[(0xc, None)] + items)
    out_textures += [('%s_%s.png' % (name, k), png) for k, png in sorted((expressions or {}).items(), key=lambda kv: EXPRESSIONS.index(kv[0]))]
    return yo3mdl.encode(animation_tops(anims)[:1] + tops + [(10, skeleton(nodes, pos, parent_of, node_named, weighted, joint_nodes, rename)), (10, frame)] + animation_tops(anims)[1:] + [(0xff, None)]), out_textures

def find_rig(argv):
    """The rig .glb to check against: --rig, $YO3_RIG, or the generated logs/models/rig/rig-np005.glb, else None."""
    if '--no-rig-check' in argv: return None
    path = argv[argv.index('--rig') + 1] if '--rig' in argv else os.environ.get('YO3_RIG')
    if path is None:
        for cand in (os.path.join(HERE, '..', '..', 'logs', 'models', 'rig', 'rig-np005.glb'),):
            if os.path.exists(cand): path = cand
    if path is None:
        print('note: no rig to check the bone names against (--rig rig-np005.glb, made by tools/models/export-rig.py)', file=sys.stderr)
        return None
    with open(path, 'rb') as f: return rig_joints(f.read())

def expressions_beside(folder, name):
    """{expression: PNG bytes} of the files `NAME_smile.png`... in `folder` (a face's textures for the duel faces)."""
    out = {}
    for k in EXPRESSIONS:
        path = os.path.join(folder, '%s_%s.png' % (name, k))
        if os.path.isfile(path):
            with open(path, 'rb') as f: out[k] = f.read()
    return out

def main(argv):
    if not argv or argv[0] in ('-h', '--help'):
        print(__doc__); return 0 if argv else 2
    src = argv[0]
    rename = dict(a.split('=', 1) for a in argv[argv.index('--rename') + 1].split(',')) if '--rename' in argv else None
    frame = argv[argv.index('--frame') + 1] if '--frame' in argv else None
    name = argv[argv.index('--name') + 1] if '--name' in argv else os.path.splitext(os.path.basename(src))[0].replace('-', '_')
    if len(argv) > 1 and not argv[1].startswith('--'): out = argv[1]
    else:
        import modelkit
        out = modelkit.part_dir(name)
    try:
        rig = find_rig(argv)
        beside = argv[argv.index('--expressions') + 1] if '--expressions' in argv else os.path.dirname(os.path.abspath(src))
        with open(src, 'rb') as f: mdl, textures = convert(f.read(), name, rig, rename, frame, expressions_beside(beside, name) if name.endswith('face') else None)
    except (ValueError, OSError) as e:
        print('%s: %s' % (src, e), file=sys.stderr); return 1
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, name + '.mdl'), 'wb') as f: f.write(mdl)
    for tf, png in textures:
        with open(os.path.join(out, tf), 'wb') as f: f.write(png)
    print('wrote %s (%d bytes)%s' % (os.path.join(out, name + '.mdl'), len(mdl), ''.join(', ' + t for t, _ in textures)))
    return 0

if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
