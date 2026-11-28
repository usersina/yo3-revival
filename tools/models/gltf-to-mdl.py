#!/usr/bin/env python3
"""Converts a glTF 2.0 binary (.glb) modelled in Blender on the donor's reference rig into a part file of the game's
`.mdl` format plus its texture, ready to name in a figure (`avatar:own:NAME,...`, crates/yo3-data/assets/parts/).

    python3 tools/models/gltf-to-mdl.py IN.glb [OUT_DIR] [--name NAME] [--rig RIG.glb | --no-rig-check] [--rename a=b,...] [--frame FRAME]
                                                                       [--expressions DIR]
                                                                       writes OUT_DIR/NAME.mdl and OUT_DIR/NAME.png (OUT_DIR: crates/yo3-data/assets/parts)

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

Checking against the rig: with `--rig rig-np005.glb` (or $YO3_RIG, or logs/designer-pack/blender/rig-np005.glb when it
exists) every weighted joint must be a bone of that rig, in its place, or the conversion stops naming the bone and the
nearest bone names; `--no-rig-check` skips it. The rig is made by tools/models/export-rig.py from your game files."""
import json, os, struct, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 're'))
import yo3mdl

# The biggest texture side the converter takes on a part: 1024, proven live (2026-11-28: 512 and 1024 faces in the picker, the
# talk, the janken face and the duel's cut-ins, docs/designer-guide.md, "Textures"). The game's own parts are 256 or less.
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

EXPRESSIONS = ('smile', 'angry', 'shocked', 'closed')    # yo3_data::figure::EXPRESSIONS: the duel faces 1 to 4 after the neutral one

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
    if rig is not None:
        check_joints(weighted, rig, {n: (pos[node_named[n]][0], pos[node_named[n]][1], -pos[node_named[n]][2]) for n in weighted if n in node_named})
    items, tops = [], []
    seen_materials = {}
    out_textures = []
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
            tfile = (name if len(meshes) == 1 else '%s_%d' % (name, mi)) + '.png'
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
    frame = dict(name=frame_name.encode(), items=[(0xc, None)] + items)
    out_textures += [('%s_%s.png' % (name, k), png) for k, png in sorted((expressions or {}).items(), key=lambda kv: EXPRESSIONS.index(kv[0]))]
    return yo3mdl.encode(tops + [(10, skeleton(nodes, pos, parent_of, node_named, weighted, {k for sk in j['skins'] for k in sk['joints']}, rename)), (10, frame), (0xff, None)]), out_textures

def find_rig(argv):
    """The rig .glb to check against: --rig, $YO3_RIG, or the designer pack's, else None."""
    if '--no-rig-check' in argv: return None
    path = argv[argv.index('--rig') + 1] if '--rig' in argv else os.environ.get('YO3_RIG')
    if path is None:
        for cand in (os.path.join(HERE, '..', '..', 'logs', 'designer-pack', 'blender', 'rig-np005.glb'),):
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
    out = argv[1] if len(argv) > 1 and not argv[1].startswith('--') else os.path.join(HERE, '..', '..', 'crates', 'yo3-data', 'assets', 'parts')
    rename = dict(a.split('=', 1) for a in argv[argv.index('--rename') + 1].split(',')) if '--rename' in argv else None
    frame = argv[argv.index('--frame') + 1] if '--frame' in argv else None
    name = argv[argv.index('--name') + 1] if '--name' in argv else os.path.splitext(os.path.basename(src))[0].replace('-', '_')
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
