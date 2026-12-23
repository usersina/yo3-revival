#!/usr/bin/env python3
"""Tests of blender_part.py's weight helpers (no Blender) and of our committed parts: each reads back, carries the skeleton
chain down to its weighted joints and names only joints the rig has (no game files needed: the cape joints are listed here)."""
import os, struct, sys, unittest
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE); sys.path.insert(0, os.path.join(HERE, '..', 're'))
import blender_part as bp
import yo3mdl
PARTS = os.path.join(HERE, '..', '..', 'crates', 'yo3-data', 'assets', 'parts')
sys.path.insert(0, HERE)
import modelkit

class Weights(unittest.TestCase):
    CHAIN = [('a', 100.0), ('b', 80.0), ('c', 40.0)]
    def test_the_top_joint_above_its_height_and_the_last_below_its(self):
        self.assertEqual(bp.chain_weights(120, self.CHAIN), {'a': 1.0})
        self.assertEqual(bp.chain_weights(10, self.CHAIN), {'c': 1.0})
    def test_neighbours_blend_between_their_heights_and_sum_to_one(self):
        w = bp.chain_weights(60, self.CHAIN)
        self.assertEqual(set(w), {'b', 'c'}); self.assertAlmostEqual(w['b'], 0.5); self.assertAlmostEqual(sum(w.values()), 1.0)
        for y in range(0, 130, 7): self.assertAlmostEqual(sum(bp.chain_weights(y, self.CHAIN).values()), 1.0)
    def test_mix_adds_by_factor_and_drops_dust(self):
        self.assertEqual(bp.mix((0.5, {'a': 1.0}), (0.5, {'a': 1.0, 'b': 0.0001})), {'a': 1.0})
    def test_smooth_is_a_step(self):
        self.assertEqual((bp.smooth(1, 2, 0), bp.smooth(1, 2, 3)), (0.0, 1.0)); self.assertAlmostEqual(bp.smooth(1, 2, 1.5), 0.5)

def skeleton(mdl):
    top = yo3mdl.parse(mdl)
    out = {}
    def walk(nd, parent):
        out[nd['name'].decode()] = parent
        for t, c in nd['items']:
            if t == 10: walk(c, nd['name'].decode())
    for t, v in top:
        if t == 10 and v['name'] == b'body_sk': walk(v, None)
    weighted = set()
    def meshes(nd):
        for t, v in nd['items']:
            if t == 0x14: yield v
            elif t == 10: yield from meshes(v)
    for t, v in top:
        if t == 10 and v['name'] != b'body_sk':
            for m in meshes(v):
                weighted |= {d['name'].decode() for st, d in m['sub'] if st == 0x46}
    return out, weighted

class Committed(unittest.TestCase):
    def test_every_part_has_its_skeleton_chain_to_the_root(self):
        parts = sorted((f[:-4], d) for d in modelkit.part_dirs() for f in os.listdir(d) if f.endswith('.mdl'))
        names = [n for n, _ in parts]
        self.assertIn('dartz_cape', names); self.assertIn('dartz_hair', names)
        self.assertEqual(len(names), len(set(names)), 'a part is in two folders')
        for n, folder in parts:
            with open(os.path.join(folder, n + '.mdl'), 'rb') as f: data = f.read()
            self.assertEqual(yo3mdl.encode(yo3mdl.parse(data)), data, n)
            chain, weighted = skeleton(data)
            self.assertTrue(weighted, n)
            for j in weighted:
                self.assertIn(j, chain, '%s weights %s, which its skeleton lacks' % (n, j))
                k, seen = j, 0
                while chain[k] is not None: k = chain[k]; seen += 1; self.assertLess(seen, 40)
                self.assertEqual(chain['sk'], 'body_sk'); self.assertEqual(k, 'body_sk', '%s: %s does not hang from the skeleton root' % (n, j))
            self.assertTrue(os.path.exists(os.path.join(folder, n + '.png')), n)
    def test_the_cape_weights_the_cape_joints_and_the_hair_the_hair_ones(self):
        with open(os.path.join(PARTS, 'dartz_cape.mdl'), 'rb') as f: chain, weighted = skeleton(f.read())
        self.assertTrue({'mant_root', 'mantC_1', 'mantC_2', 'mantL_03', 'mantR_03'} <= weighted)
        self.assertEqual(chain['mant_root'], 'upper_02')
        with open(os.path.join(PARTS, 'dartz_hair.mdl'), 'rb') as f: chain, weighted = skeleton(f.read())
        self.assertTrue({'neck_face', 'hair02', 'hair03', 'hair4', 'hair_L12', 'hair_R1rim'} <= weighted)
        self.assertEqual(chain['hair4'], 'hair03')

if __name__ == '__main__':
    unittest.main()
