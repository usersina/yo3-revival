#!/usr/bin/env python3
"""The characters made from code (tools/models/figures): their figure.json, the head's weights, a child's head."""
import glob
import json
import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
sys.path.insert(0, HERE)
try:
    import animehead
    import garment
except ImportError:         # numpy and scipy are on development machines only
    animehead = None


def read(path):
    with open(path) as fh:
        return json.load(fh)


class Figures(unittest.TestCase):
    def setUp(self):
        self.figures = {os.path.basename(os.path.dirname(p)): read(p) for p in glob.glob(os.path.join(HERE, 'figures', '*', 'figure.json'))}
        self.npcs = {n['name']: n for n in map(read, glob.glob(os.path.join(ROOT, 'engine/added/npcs/custom/*.json')))}

    def test_each_figure_is_a_whole_character_on_a_body_it_can_start_from(self):
        self.assertTrue(self.figures)
        for name, f in self.figures.items():
            with self.subTest(name):
                for script in ('shape.py', 'paint.py'):
                    self.assertTrue(os.path.exists(os.path.join(HERE, 'figures', name, script)))
                self.assertIn(self.npcs[f['base']]['body'], (3, 5), 'the mannequin and the head were tried on these two')
                self.assertEqual({p[0] for p in f['put']}, {'outfit', 'accessory', 'hair', 'face'})
                self.assertTrue(all(len(c.split(':')) == 7 for c in f['cut']), 'name:triangles:out and four planes')

    def test_no_two_figures_share_a_prefix(self):
        prefixes = [f['prefix'] for f in self.figures.values()]
        self.assertEqual(len(prefixes), len(set(prefixes)))


@unittest.skipUnless(animehead, 'needs numpy and scipy')
class Head(unittest.TestCase):
    def test_the_lids_never_hang_on_the_joint_the_womens_bodies_fling(self):
        rows = [(143, 4, -4, 4), (149, 5, -8, 5), (152, 7, -9, 7), (158, 9, -9.5, 9), (163, 9.5, -9.5, 9.5), (168, 8, -8, 8)]
        eye = [(2.0, 157), (3.0, 158.6), (4.8, 158.8), (5.6, 157.6), (4.6, 156.2), (3.0, 156.2)]
        head = animehead.Head(rows, eye)
        used = set()
        for z in range(1430, 1680, 5):
            for s in range(-130, 131, 5):
                w = head.weight(s / 10, z / 10)
                self.assertAlmostEqual(sum(w.values()), 1, places=6)
                used |= set(w)
        self.assertNotIn('mabuta_upper', used)
        self.assertTrue({'matuge', 'mejiri', 'mabuta_lower'} <= used)

    def test_a_fixed_eye_follows_the_head_alone(self):
        rows = [(143, 4, -4, 4), (149, 5, -8, 5), (152, 7, -9, 7), (158, 9, -9.5, 9), (163, 9.5, -9.5, 9.5), (168, 8, -8, 8)]
        eye = [(2.0, 157), (3.0, 158.6), (4.8, 158.8), (5.6, 157.6), (4.6, 156.2), (3.0, 156.2)]
        bones = ['neck_face', 'neck', 'upper_02', 'ago', 'matuge', 'mejiri', 'mabuta_lower', 'mayu_inner', 'mayu_outer', 'L_pupil', 'R_pupil'] + ['lip_%s_s' % n for n in (
            'up_cent', 'low_cent', 'up_mid_L', 'up_mid_R', 'low_mid_L', 'low_mid_R', 'end_L', 'end_R')]
        for still in (False, True):
            g = garment.Garment(bones, 512, {k: (0, 0, 64, 64, *u) for k, u in animehead.Head.CELLS.items()})
            animehead.Head(rows, eye, still=still).build(g)
            self.assertEqual(sum(w[bones.index('L_pupil')] for w in g.W) == 0, still)

    def test_a_childs_head_grows_and_the_body_stays(self):
        import figurekit
        g = garment.Garment(['neck_face'], 64, {})
        for p in ((0, 0, 140), (0, -10, 160)): g.point(p, {'neck_face': 1})
        figurekit.bigger_head(1.25, g)
        self.assertEqual(g.V[0].tolist(), [0, 0, 140])
        self.assertAlmostEqual(g.V[1][2], 147.5 + 12.5 * 1.25)


if __name__ == '__main__':
    unittest.main()
