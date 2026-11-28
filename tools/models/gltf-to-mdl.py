#!/usr/bin/env python3
"""Converts a glTF 2.0 binary (.glb) modelled in Blender on the donor's reference rig into a part file of the game's
`.mdl` format plus its texture, ready to name in a figure (`avatar:own:NAME,...`, crates/yo3-data/assets/parts/).

    python3 tools/models/gltf-to-mdl.py IN.glb OUT_DIR [--name NAME]    writes OUT_DIR/NAME.mdl and OUT_DIR/NAME.png

What it reads: every skinned mesh node not named REF_* (positions, UV 0, joints and weights, triangle indices), the skin's
joint names (the donor's: `neck_face`, `upper_02`, ...), and the base colour image of each material (a PNG, a power of
two up to 256 on a side). What it writes: one mesh per primitive in a frame called NAME, faces with their own corners,
positions in the game's axes, UVs as stored (v from the top in both), each joint's weights (the four largest, summing to
1), the material named as in Blender (keep its `hair`, `body`, `accessory` prefix: the game picks the material kind by it).

Axes: glTF is y-up, the figure facing +z, +x its left (right-handed); the game's models are y-up, facing -z, +x its left.
So game = (x, y, -z), and the triangles keep their order: a glTF triangle counter-clockwise seen from outside becomes
the game's clockwise-from-outside (a closed mesh then has a negative signed volume, as the loader expects).

The inverse bind matrices written are translations by minus each joint's position, a stand-in: yo3_data::figure replaces
them with the donor body's own when it wears the part (the joints' bind orientations are the donor's, not Blender's)."""
import json, os, struct, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 're'))
import yo3mdl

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

def convert(data, name):
    """The part's .mdl bytes and its textures [(file name, PNG bytes)]."""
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
                if w > 256 or h > 256 or w & (w - 1) or h & (h - 1): raise ValueError('texture %dx%d: a power of two up to 256' % (w, h))
                tex = png
            meshes.append((node.get('name', name), P, T, J, W, tris, joints, mname, tex))
    if not meshes: raise ValueError('no skinned mesh in the file')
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
            subs.append((0x46, dict(name=jn.encode(), n=len(lst), idruns=idruns, vals=vals, vruns=vruns, mat=ibm)))
        items.append((0x14, dict(name=mn.encode(), pos=pos_b, face_ctl=runs, face_sizes=[3] * faces, sub=subs)))
    frame = dict(name=name.encode(), items=[(0xc, None)] + items)
    top = tops + [(10, frame), (0xff, None)]
    return yo3mdl.encode(top), out_textures

def main(argv):
    if not argv or argv[0] in ('-h', '--help') or len(argv) < 2:
        print(__doc__); return 0 if argv and argv[0] in ('-h', '--help') else 2
    src, out = argv[0], argv[1]
    name = argv[argv.index('--name') + 1] if '--name' in argv else os.path.splitext(os.path.basename(src))[0].replace('-', '_')
    try:
        with open(src, 'rb') as f: mdl, textures = convert(f.read(), name)
    except ValueError as e:
        print('%s: %s' % (src, e), file=sys.stderr); return 1
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, name + '.mdl'), 'wb') as f: f.write(mdl)
    for tf, png in textures:
        with open(os.path.join(out, tf), 'wb') as f: f.write(png)
    print('wrote %s (%d bytes)%s' % (os.path.join(out, name + '.mdl'), len(mdl), ''.join(', ' + t for t, _ in textures)))
    return 0

if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
