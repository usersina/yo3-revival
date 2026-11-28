#!/usr/bin/env python3
"""Tests of gltf-to-mdl.py on a glb built here by hand (no Blender, no game files): a small closed box skinned to two joints."""
import importlib.util, json, os, struct, sys, unittest, zlib
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 're'))
import yo3mdl
spec = importlib.util.spec_from_file_location('g2m', os.path.join(HERE, 'gltf-to-mdl.py'))
g2m = importlib.util.module_from_spec(spec); spec.loader.exec_module(g2m)

def png(w, h):
    raw = b''.join(b'\0' + b'\x20\xc0\xb0\xff' * w for _ in range(h))
    chunk = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
    return b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 6, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw)) + chunk(b'IEND', b'')

def box_glb(size=16, material='hairBox', bad_weights=False, flip=False):
    """A unit-ish box (glTF axes, front +z) of 12 counter-clockwise triangles, the lower half on joint `under`, the upper on `neck_face`."""
    c = [(x, y, z) for z in (-1, 1) for y in (0, 2) for x in (-1, 1)]       # index = x + 2y + 4z bits
    quads = [(0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (1, 3, 7, 5)]   # outward by the right-hand rule, checked below
    # orient each quad outward
    centre = (0, 1, 0)
    tris = []
    for q in quads:
        a, b, d = (c[q[0]], c[q[1]], c[q[2]])
        n = [(b[i] - a[i]) for i in range(3)], [(d[i] - a[i]) for i in range(3)]
        cr = (n[0][1] * n[1][2] - n[0][2] * n[1][1], n[0][2] * n[1][0] - n[0][0] * n[1][2], n[0][0] * n[1][1] - n[0][1] * n[1][0])
        mid = [sum(c[k][i] for k in q) / 4 - centre[i] for i in range(3)]
        if sum(cr[i] * mid[i] for i in range(3)) < 0: q = q[::-1]
        tris += [(q[0], q[1], q[2]), (q[0], q[2], q[3])]
    if flip: tris = [(a, c_, b_) for a, b_, c_ in tris]
    pos = b''.join(struct.pack('<3f', *p) for p in c)
    uv = b''.join(struct.pack('<2f', (p[0] + 1) / 2, (p[1]) / 2) for p in c)
    joints = b''.join(struct.pack('<4H', 0 if p[1] == 0 else 1, 1 if p[1] == 0 else 0, 0, 0) for p in c)
    wts = b''.join(struct.pack('<4f', 0.75, 0.25, 0, 0) if not bad_weights else struct.pack('<4f', 0.5, 0.2, 0, 0) for p in c)
    idx = b''.join(struct.pack('<3H', *t) for t in tris)
    image = png(size, size)
    blobs = [pos, uv, joints, wts, idx, image]
    offs, bin_ = [], b''
    for b in blobs:
        offs.append(len(bin_)); bin_ += b + b'\0' * (-len(b) % 4)
    j = {'asset': {'version': '2.0'}, 'scene': 0, 'scenes': [{'nodes': [0, 3]}],
         'nodes': [{'name': 'rig', 'children': [1], 'translation': [0, 0, 0]},
                   {'name': 'under', 'children': [2], 'translation': [0, 100, 0]},
                   {'name': 'neck_face', 'translation': [0, 50, 0]},
                   {'name': 'boxnode', 'mesh': 0, 'skin': 0}],
         'skins': [{'joints': [2, 1]}],        # joint 0 = neck_face, 1 = under
         'meshes': [{'primitives': [{'attributes': {'POSITION': 0, 'TEXCOORD_0': 1, 'JOINTS_0': 2, 'WEIGHTS_0': 3}, 'indices': 4, 'material': 0}]}],
         'materials': [{'name': material, 'pbrMetallicRoughness': {'baseColorTexture': {'index': 0}}}],
         'textures': [{'source': 0}], 'images': [{'bufferView': 5, 'mimeType': 'image/png'}],
         'accessors': [
             {'bufferView': 0, 'componentType': 5126, 'count': 8, 'type': 'VEC3'},
             {'bufferView': 1, 'componentType': 5126, 'count': 8, 'type': 'VEC2'},
             {'bufferView': 2, 'componentType': 5123, 'count': 8, 'type': 'VEC4'},
             {'bufferView': 3, 'componentType': 5126, 'count': 8, 'type': 'VEC4'},
             {'bufferView': 4, 'componentType': 5123, 'count': 36, 'type': 'SCALAR'}],
         'bufferViews': [{'buffer': 0, 'byteOffset': o, 'byteLength': len(b)} for o, b in zip(offs, blobs)],
         'buffers': [{'byteLength': len(bin_)}]}
    js = json.dumps(j).encode(); js += b' ' * (-len(js) % 4)
    body = struct.pack('<II', len(js), 0x4E4F534A) + js + struct.pack('<II', len(bin_), 0x004E4942) + bin_
    return b'glTF' + struct.pack('<II', 2, 12 + len(body)) + body

def parts(mdl):
    top = yo3mdl.parse(mdl)
    meshes, mats = [], {}
    def walk(n):
        for t, v in n['items']:
            if t == 10: walk(v)
            if t == 0x14: meshes.append(v)
    for t, v in top:
        if t == 10: walk(v)
        if t == 2: mats[v[0]] = v[1]
    return top, meshes, mats

class Convert(unittest.TestCase):
    def test_a_skinned_box_becomes_a_part_that_reads_back(self):
        mdl, textures = g2m.convert(box_glb(), 'box_part')
        self.assertEqual(yo3mdl.encode(yo3mdl.parse(mdl)), mdl)
        top, meshes, mats = parts(mdl)
        self.assertEqual(len(meshes), 1)
        m = meshes[0]
        self.assertEqual(len(m['face_sizes']), 12)
        self.assertEqual(len(m['pos']) // 12, 36)
        self.assertIn(b'hairBox', mats)
        self.assertEqual(mats[b'hairBox']['textures'], [b'.\\\\box_part.png'])
        self.assertEqual([t for t, _ in textures], ['box_part.png'])

    def test_z_is_flipped_and_the_closed_mesh_has_a_negative_signed_volume(self):
        mdl, _ = g2m.convert(box_glb(), 'box_part')
        _, meshes, _ = parts(mdl)
        p = struct.unpack('<%df' % (len(meshes[0]['pos']) // 4), meshes[0]['pos'])
        pts = [p[i:i + 3] for i in range(0, len(p), 3)]
        self.assertEqual(sorted(set(q[2] for q in pts)), [-1.0, 1.0])
        # signed volume of the triangles by the divergence formula
        vol = sum((a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) for a, b, c in zip(pts[0::3], pts[1::3], pts[2::3])) / 6
        self.assertLess(vol, 0)

    def test_weights_name_the_donors_joints_and_sum_to_one_per_corner(self):
        mdl, _ = g2m.convert(box_glb(), 'box_part')
        _, meshes, _ = parts(mdl)
        w = {}
        for t, d in meshes[0]['sub']:
            if t == 0x46:
                ids = [s + k for s, r in d['idruns'] for k in range(r)]
                for i, v in zip(ids, d['vals']): w.setdefault(i, []).append(struct.unpack('<f', v)[0])
                self.assertEqual(len(d['mat']), 64)
        self.assertEqual({d['name'] for t, d in meshes[0]['sub'] if t == 0x46}, {b'neck_face', b'under'})
        self.assertEqual(len(w), 36)
        for i, vs in w.items(): self.assertAlmostEqual(sum(vs), 1.0, places=5)

    def test_a_joint_can_be_written_under_another_name_for_a_player_items_head(self):
        mdl, _ = g2m.convert(box_glb(), 'box_part', rename={'neck_face': 'face'})
        top, meshes, _ = parts(mdl)
        self.assertEqual({d['name'] for t, d in meshes[0]['sub'] if t == 0x46}, {b'face', b'under'})
        names = []
        def walk(n):
            names.append(n['name'])
            for t, c in n['items']:
                if t == 10: walk(c)
        for t, v in top:
            if t == 10 and v['name'] == b'body_sk': walk(v)
        self.assertIn(b'face', names); self.assertNotIn(b'neck_face', names)

    def test_a_disk_names_its_frame_as_the_figure_builder_looks_for(self):
        mdl, _ = g2m.convert(box_glb(), 'box_part', frame_name='duel_disc_box')
        top = yo3mdl.parse(mdl)
        self.assertEqual([v['name'] for t, v in top if t == 10 and v['name'] != b'body_sk'], [b'duel_disc_box'])

    def test_weights_that_do_not_sum_to_one_are_normalised(self):
        mdl, _ = g2m.convert(box_glb(bad_weights=True), 'box_part')
        _, meshes, _ = parts(mdl)
        total = {}
        for t, d in meshes[0]['sub']:
            if t == 0x46:
                ids = [s + k for s, r in d['idruns'] for k in range(r)]
                for i, v in zip(ids, d['vals']): total[i] = total.get(i, 0) + struct.unpack('<f', v)[0]
        self.assertTrue(all(abs(v - 1) < 1e-5 for v in total.values()))

    def test_a_texture_that_is_not_a_power_of_two_up_to_1024_is_refused(self):
        for size in (300, 100, 2048):
            with self.assertRaises(ValueError): g2m.convert(box_glb(size=size), 'x')
        for size in (256, 512, 1024): g2m.convert(box_glb(size=size), 'x')

    def test_the_part_carries_the_chain_of_frames_down_to_its_weighted_joints(self):
        mdl, _ = g2m.convert(box_glb(), 'box_part')
        top, _, _ = parts(mdl)
        sk = [v for t, v in top if t == 10 and v['name'] == b'body_sk']
        self.assertEqual(len(sk), 1)
        def chain(nd, out):
            m = [struct.unpack('<16f', v) for t, v in nd['items'] if t == 0xb]
            out.append((nd['name'], m[0][12:15] if m else None))
            for t, c in nd['items']:
                if t == 10: chain(c, out)
        out = []
        for t, c in sk[0]['items']:
            if t == 10: chain(c, out)
        # under is at y 100 and neck_face 50 below it in the glb; z would flip, y does not
        self.assertEqual([n for n, _ in out], [b'under', b'neck_face'])
        self.assertEqual(out[0][1], (0.0, 100.0, 0.0))
        self.assertEqual(out[1][1], (0.0, 50.0, 0.0))

    def test_a_joint_the_rig_does_not_have_is_refused_by_name_with_a_suggestion(self):
        rig = {'under': (0.0, 100.0, 0.0), 'neck_face': (0.0, 150.0, 0.0), 'mant_root': (0.0, 147.0, 2.7)}
        g2m.convert(box_glb(), 'x', rig)            # a rig that has both bones: fine
        with self.assertRaises(ValueError) as e: g2m.convert(box_glb(), 'x', {'under': (0.0, 100.0, 0.0), 'neck_fac': (0.0, 150.0, 0.0)})
        self.assertIn("'neck_face'", str(e.exception)); self.assertIn("neck_fac", str(e.exception))
        with self.assertRaises(ValueError) as e: g2m.convert(box_glb(), 'x', {'under': (0.0, 100.0, 0.0), 'neck_face': (0.0, 160.0, 0.0)})
        self.assertIn('moved', str(e.exception))

    def test_the_rig_is_read_from_a_glb_as_joint_positions_in_the_games_axes(self):
        rig = g2m.rig_joints(box_glb())
        self.assertEqual(rig['neck_face'], (0.0, 150.0, -0.0))
        self.assertEqual(g2m.convert(box_glb(), 'x', rig)[0], g2m.convert(box_glb(), 'x')[0])

    def test_the_command_line_writes_the_files_and_has_help(self):
        import tempfile, io, contextlib
        with tempfile.TemporaryDirectory() as d:
            src = os.path.join(d, 'box.glb')
            with open(src, 'wb') as f: f.write(box_glb())
            out = io.StringIO()
            with contextlib.redirect_stdout(out): self.assertEqual(g2m.main([src, d, '--name', 'box_part']), 0)
            self.assertTrue(os.path.exists(os.path.join(d, 'box_part.mdl')) and os.path.exists(os.path.join(d, 'box_part.png')))
            with contextlib.redirect_stdout(io.StringIO()) as h: self.assertEqual(g2m.main(['--help']), 0)
            self.assertIn('Converts a glTF', h.getvalue())

if __name__ == '__main__':
    unittest.main()
