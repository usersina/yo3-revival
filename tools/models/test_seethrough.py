#!/usr/bin/env python3
"""Tests of seethrough.py's hole finder and baseline comparison (no Blender, no images): background the figure encloses is a hole,
background that reaches the frame's edge is not, and a hole is new against an earlier run when nothing there overlaps it."""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import seethrough as st


def mask(rows):
    """A picture from text: '.' background (magenta), '#' figure."""
    return len(rows[0]), len(rows), bytearray(1 if c == '.' else 0 for r in rows for c in r)


class Holes(unittest.TestCase):
    def test_background_the_figure_encloses_is_a_hole_and_open_background_is_not(self):
        w, h, m = mask(['........',
                        '.#####..',
                        '.#..##..',
                        '.#..##..',
                        '.#####..',
                        '........'])
        holes = st.find_holes(w, h, m, min_px=1)
        self.assertEqual(len(holes), 1)
        self.assertEqual((holes[0]['px'], holes[0]['box']), (4, [2, 2, 3, 3]))
        self.assertEqual(holes[0]['centre'], [2, 2])

    def test_a_gap_open_to_the_edge_is_not_a_hole(self):
        w, h, m = mask(['#####',
                        '#...#',
                        '#....',
                        '#####'])
        self.assertEqual(st.find_holes(w, h, m, min_px=1), [])

    def test_holes_smaller_than_the_minimum_are_left_out_and_the_rest_come_largest_first(self):
        w, h, m = mask(['#########',
                        '#.###...#',
                        '#####...#',
                        '#########'])
        holes = st.find_holes(w, h, m, min_px=2)
        self.assertEqual([x['px'] for x in holes], [6])
        self.assertEqual([x['px'] for x in st.find_holes(w, h, m, min_px=1)], [6, 1])

    def test_the_centre_is_a_pixel_of_the_hole(self):
        w, h, m = mask(['#######',
                        '#...###',
                        '###.###',
                        '###...#',
                        '#######'])
        hole = st.find_holes(w, h, m, min_px=1)[0]
        x, y = hole['centre']
        self.assertEqual(m[y * w + x], 1)


class Baseline(unittest.TestCase):
    def test_a_hole_where_the_earlier_run_had_one_of_its_size_is_known(self):
        before = [dict(px=400, box=[100, 100, 130, 120])]
        self.assertEqual(st.new_holes([dict(px=420, box=[102, 101, 131, 119])], before), [])

    def test_a_hole_elsewhere_or_much_bigger_is_new(self):
        before = [dict(px=400, box=[100, 100, 130, 120])]
        far, grown = dict(px=80, box=[500, 300, 510, 310]), dict(px=900, box=[95, 95, 140, 130])
        self.assertEqual(st.new_holes([far, grown], before), [far, grown])
        self.assertEqual(st.new_holes([far], []), [far])

    def test_the_closest_approach_of_a_ray_to_a_point(self):
        self.assertAlmostEqual(st.closest_approach((0, 0, 0), (1, 0, 0), (5, 3, 4)), 5.0)
        self.assertAlmostEqual(st.closest_approach((0, 0, 0), (2, 0, 0), (-5, 3, 4)), (25 + 9 + 16) ** 0.5, msg='behind the origin: the origin is closest')


if __name__ == '__main__':
    unittest.main()
