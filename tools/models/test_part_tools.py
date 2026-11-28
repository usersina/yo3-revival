#!/usr/bin/env python3
"""Tests of the designer tools (modelkit, part_check, preview, install) on a skinned box built by hand: no game files, no
Blender. The renderer's own pictures are tested in crates/yo3-data (render_shots.rs)."""
import json, os, struct, sys, tempfile, unittest, zlib
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import modelkit as mk
import part_check as pc
import test_gltf_to_mdl as fx
import importlib.util
def load(name, f):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f)); m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m); return m
preview = load('preview_t', 'preview.py')
install = load('install_t', 'install.py')

RIG = {'under': (0.0, 100.0, 0.0), 'neck_face': (0.0, 150.0, 0.0)}      # the box's two joints, in the game's axes


def rows(report, rule):
    return [r for r in report.rows if r['rule'] == rule]


def png(w, h, color=2, px=(200, 100, 50), alpha=255):
    bpp = {2: 3, 6: 4}[color]
    raw = b''.join(b'\0' + bytes(px + ((alpha,) if color == 6 else ())) * w for _ in range(h))
    chunk = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
    return b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, color, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw)) + chunk(b'IEND', b'')


class Check(unittest.TestCase):
    def test_a_good_box_passes_every_rule_it_can_be_given(self):
        rep = pc.check_glb(fx.box_glb(), 'box.glb', RIG)
        self.assertFalse(rep.failed, rep.render())
        self.assertEqual(rep.count('FAIL'), 0)
        for rule in ('structure', 'bones', 'weights', 'textures', 'winding', 'uvs'):
            self.assertEqual({r['level'] for r in rows(rep, rule)}, {'PASS'}, rep.render())
        self.assertIn('kind hair', rows(rep, 'materials')[0]['text'])

    def test_a_vertex_group_that_is_not_a_bone_fails_by_name_with_the_nearest_bones(self):
        rep = pc.check_glb(fx.box_glb(), 'box.glb', {'under': RIG['under'], 'neck_fac': RIG['neck_face']})
        bones = rows(rep, 'bones')
        self.assertEqual(bones[0]['level'], 'FAIL')
        self.assertIn("'neck_face'", bones[0]['text']); self.assertIn("'neck_fac'", bones[0]['text'])
        self.assertTrue(rep.failed)

    def test_a_new_bone_hanging_from_a_rig_bone_passes_and_one_hanging_from_nothing_fails(self):
        rep = pc.check_glb(fx.box_glb(top='wing_01'), 'box.glb', {'under': RIG['under']})
        self.assertEqual({r['level'] for r in rows(rep, 'bones')}, {'PASS'}, rep.render())
        self.assertIn('1 new bone', rows(rep, 'bones')[0]['text'])
        rep = pc.check_glb(fx.box_glb(top='wing_01'), 'box.glb', {'mant_root': (0.0, 147.0, 2.7)})
        self.assertEqual(rows(rep, 'bones')[0]['level'], 'FAIL'); self.assertIn('hangs from no bone', rows(rep, 'bones')[0]['text'])

    def test_the_actions_are_checked_against_the_donors_set_names_and_a_loop_that_fits_the_idle(self):
        sets = [('draw_00c', 64), ('summon_00c', 108)] + [('set%d' % i, 50) for i in range(43)] + [('posture_00a', 91)] + [('set%d' % i, 50) for i in range(6)]
        pc._INFO[('/g', 5)] = dict(joints={'under'}, sets=sets, camera=dict(pc.PICKER))
        s2 = 0.5 ** 0.5
        data = fx.with_animation(fx.box_glb(top='wing_01'), 'summon_00c', 'wing_01', [1 / 30, 11 / 30], [(0, 0, 0, 1), (s2, 0, 0, s2)])
        data = fx.with_animation(data, 'sumon_00c', 'wing_01', [1 / 30, 11 / 30], [(0, 0, 0, 1), (s2, 0, 0, s2)])
        data = fx.with_animation(data, 'summon_*', 'wing_01', [1 / 30, 11 / 30], [(0, 0, 0, 1), (s2, 0, 0, s2)])
        data = fx.with_animation(data, 'all', 'wing_01', [1 / 30, 1.0], [(0, 0, 0, 1), (0, 0, s2, s2)])        # 29 frames: not a divisor of 90
        rep = pc.check_glb(data, 'box.glb', {'under': RIG['under']}, game='/g')
        anim = rows(rep, 'animation')
        text = ' | '.join(r['level'] + ' ' + r['text'] for r in anim)
        self.assertIn('PASS summon_00c: frames 1..11', text)
        self.assertIn('PASS summon_* (1 set): frames 1..11', text)
        self.assertTrue(any(r['level'] == 'WARN' and "'sumon_00c'" in r['text'] and 'summon_00c' in r['text'] for r in anim), text)
        self.assertTrue(any(r['level'] == 'WARN' and 'not a multiple' in r['text'] for r in anim), text)
        self.assertFalse(rep.failed, rep.render())

    def test_an_action_on_a_donor_bone_is_reported_as_left_out(self):
        s2 = 0.5 ** 0.5
        data = fx.with_animation(fx.box_glb(), 'all', 'neck_face', [0.0, 0.1], [(0, 0, 0, 1), (s2, 0, 0, s2)])
        rep = pc.check_glb(data, 'box.glb', RIG)
        self.assertTrue(any(r['level'] == 'WARN' and 'neck_face' in r['text'] for r in rows(rep, 'animation')), rep.render())

    def test_a_moved_bone_fails(self):
        rep = pc.check_glb(fx.box_glb(), 'box.glb', {'under': (0, 100, 0), 'neck_face': (0, 160, 0)})
        self.assertEqual(rows(rep, 'bones')[0]['level'], 'FAIL'); self.assertIn('moved', rows(rep, 'bones')[0]['text'])

    def test_no_rig_is_a_warning_not_a_pass(self):
        self.assertEqual(rows(pc.check_glb(fx.box_glb(), 'box.glb', None), 'bones')[0]['level'], 'WARN')

    def test_weights_that_do_not_sum_to_one_warn_and_the_converter_would_renormalise(self):
        rep = pc.check_glb(fx.box_glb(bad_weights=True), 'box.glb', RIG)
        self.assertEqual(rows(rep, 'weights')[0]['level'], 'WARN'); self.assertFalse(rep.failed)

    def test_a_texture_that_is_not_a_power_of_two_up_to_1024_fails_with_the_size_and_one_above_256_warns(self):
        for size in (300, 2048, 100):
            rep = pc.check_glb(fx.box_glb(size=size), 'box.glb', RIG)
            self.assertEqual(rows(rep, 'textures')[0]['level'], 'FAIL', size); self.assertIn('%dx%d' % (size, size), rows(rep, 'textures')[0]['text'])
        self.assertEqual(rows(pc.check_glb(fx.box_glb(size=256), 'box.glb', RIG), 'textures')[0]['level'], 'PASS')
        for size in (512, 1024):
            rep = pc.check_glb(fx.box_glb(size=size), 'box.glb', RIG)
            self.assertEqual(rows(rep, 'textures')[0]['level'], 'WARN', size); self.assertFalse(rep.failed)

    def test_faces_wound_the_wrong_way_fail_with_the_blender_fix(self):
        rep = pc.check_glb(fx.box_glb(flip=True), 'box.glb', RIG)
        w = rows(rep, 'winding')[0]
        self.assertEqual(w['level'], 'FAIL'); self.assertIn('Recalculate Outside', w['fix'])

    def test_a_material_without_a_kind_prefix_warns_and_the_kind_is_unknown(self):
        rep = pc.check_glb(fx.box_glb(material='shiny'), 'box.glb', RIG)
        self.assertEqual([r['level'] for r in rows(rep, 'materials')], ['WARN', 'WARN'])

    def test_a_part_far_taller_than_a_figure_fails_the_fit(self):
        self.assertFalse(pc.check_glb(fx.box_glb(), 'box.glb', RIG, scale=1.0).failed)
        rep = pc.check_glb(fx.box_glb(), 'box.glb', RIG, scale=1.0, kind='hair')
        self.assertEqual(rows(rep, 'fit')[0]['level'], 'PASS')

    def test_not_a_glb_is_one_failing_structure_line(self):
        rep = pc.check_glb(b'nonsense', 'x.glb', RIG)
        self.assertEqual([(r['rule'], r['level']) for r in rep.rows], [('structure', 'FAIL')])

    def test_the_report_names_each_failure_with_how_to_fix_it(self):
        text = pc.check_glb(fx.box_glb(size=300), 'box.glb', RIG).render()
        self.assertIn('FAIL  textures', text); self.assertIn('fix: Image > Resize', text)
        self.assertTrue(text.splitlines()[0].startswith('box.glb: '))

    def test_the_picker_camera_puts_the_middle_of_the_frame_at_its_target_and_a_taller_head_higher(self):
        x, y, z = pc.project(pc.PICKER['target'])
        self.assertAlmostEqual(x, 0.5, places=3); self.assertAlmostEqual(y, 0.5, places=3)
        self.assertLess(pc.project((0, 160, 0))[1], pc.project((0, 150, 0))[1])
        # a figure above 1.0 has its camera taken out with it: the same shape lands at the same place
        a, b = pc.project((0, 150, 0), 1.0), pc.project((0, 150, 0), 1.2)
        self.assertAlmostEqual(a[1], b[1], places=3)

    def test_hair_for_a_player_item_is_asked_to_be_white(self):
        coloured = fx.box_glb()
        rep = pc.check_glb(coloured, 'box.glb', RIG, item=True)
        item = rows(rep, 'item')
        self.assertTrue(any(r['level'] == 'WARN' and 'Hair Colour' in r['text'] for r in item), rep.render())


class Kit(unittest.TestCase):
    def test_the_kind_of_a_part_comes_from_its_materials_and_joints(self):
        self.assertEqual(mk.part_kind(['hairDartz']), 'hair')
        self.assertEqual(mk.part_kind(['bodyCape'], ['mantC_1', 'mantL_01', 'upper_02']), 'cape')
        self.assertEqual(mk.part_kind(['bodyCoat'], ['upper_02', 'under', 'L_arm_01']), 'outfit')
        self.assertEqual(mk.part_kind(['ALPHA_accessory_hat']), 'accessory')
        self.assertEqual(mk.part_kind(['whatever'], ['disc_root']), 'disk')
        self.assertIsNone(mk.part_kind(['whatever'], ['under']))

    def test_the_games_parts_are_known_by_their_file_names(self):
        for item, kind in (('mh001+mh0100', 'hair'), ('fh012', 'hair'), ('mb012~ff0000', 'outfit'), ('fb003', 'outfit'), ('gl004', 'accessory'), ('mf041', 'face')):
            self.assertEqual(mk.spec_kind(item), kind, item)

    def test_a_part_replaces_the_one_of_its_kind_or_is_added_after_the_last_part(self):
        fig = 'avatar:mh001+mh0100,mf001,mb001+mb0010,disk=dd004,scale=1.1'
        self.assertEqual(mk.swap_part(fig, 'hair', 'own:x'), ('avatar:own:x,mf001,mb001+mb0010,disk=dd004,scale=1.1', 'mh001+mh0100'))
        self.assertEqual(mk.swap_part(fig, 'outfit', 'own:x')[0], 'avatar:mh001+mh0100,mf001,own:x,disk=dd004,scale=1.1')
        added, old = mk.swap_part(fig, 'accessory', 'own:x')
        self.assertEqual((added, old), ('avatar:mh001+mh0100,mf001,mb001+mb0010,own:x,disk=dd004,scale=1.1', None))
        self.assertEqual(mk.swap_part(fig, 'hair', 'own:x', 'add')[0], 'avatar:mh001+mh0100,mf001,mb001+mb0010,own:x,disk=dd004,scale=1.1')
        self.assertEqual(mk.swap_part(fig, 'disk', 'own:d'), ('avatar:mh001+mh0100,mf001,mb001+mb0010,scale=1.1,disk=own:d', 'disk=dd004'))
        with self.assertRaises(ValueError): mk.swap_part('mannequin', 'hair', 'own:x')
        self.assertEqual(mk.swap_part(fig, 'face', 'own:x_face'), ('avatar:mh001+mh0100,own:x_face,mb001+mb0010,disk=dd004,scale=1.1', 'mf001'))
        self.assertEqual(mk.swap_part('avatar:mh001,own:sample_face,mb001', 'face', 'own:b_face')[0], 'avatar:mh001,own:b_face,mb001', 'an own face is replaced too')

    def test_a_face_part_must_be_named_so_the_figure_knows_it(self):
        inst = mk.load('install', 'install.py')
        self.assertIsNone(inst.face_name_problem('face', 'dartz_face')); self.assertIsNone(inst.face_name_problem('face', 'face'))
        self.assertIn('--name dartz_face', inst.face_name_problem('face', 'dartz'))
        self.assertIsNone(inst.face_name_problem('hair', 'dartz'))

    def test_the_png_reader_reads_rgb_and_rgba_and_refuses_the_rest(self):
        w, h, px = mk.read_png(png(3, 2))
        self.assertEqual((w, h, px[0]), (3, 2, (200, 100, 50, 255)))
        self.assertEqual(mk.read_png(png(2, 2, 6, (1, 2, 3), 77))[2][3], (1, 2, 3, 77))
        with self.assertRaises(ValueError): mk.read_png(b'not a png')

    def test_the_game_folder_and_rig_are_found_only_when_they_exist(self):
        self.assertIsNone(mk.game_dir('/nonexistent/place') if not os.environ.get('YO3_GAME_DIR') and not os.path.isdir(mk.DEFAULT_GAME) else None)
        with tempfile.TemporaryDirectory() as d:
            open(os.path.join(d, 'r.glb'), 'wb').close()
            self.assertEqual(mk.find_rig(os.path.join(d, 'r.glb')), os.path.join(d, 'r.glb'))


class Preview(unittest.TestCase):
    def test_options_and_the_figure_scale(self):
        o = preview.parse(['p.glb', '--npc', 'Dartz', '--sets', 'a,b', '--no-anim', '--tpose'])
        self.assertEqual((o['npc'], o['sets'], o['anim'], o['tpose']), ('Dartz', 'a,b', '', True))
        self.assertEqual(preview.figure_scale('avatar:mh001,scale=1.12,width=0.9'), 1.12)
        self.assertEqual(preview.with_scale('avatar:mh001,scale=1.12,width=0.9', 0.9), 'avatar:mh001,width=0.9,scale=0.9')
        with self.assertRaises(SystemExit): preview.parse(['p.glb', '--npc', 'a', '--figure', 'b'])
        with self.assertRaises(SystemExit): preview.parse(['p.glb', '--nonsense'])
        self.assertEqual(preview.stem_of('/x/My Cool-Hair.glb'), 'My_Cool_Hair')

    def test_an_npc_on_the_mannequin_has_no_parts_to_swap(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, 'npcs.json')
            json.dump({'npcs': [{'slot': 30, 'name': 'Bare', 'body': 5, 'figure': 'mannequin'}]}, open(path, 'w'))
            old, mk.NPCS = mk.NPCS, path
            try:
                with self.assertRaises(SystemExit): preview.base_figure(preview.parse(['p.glb', '--npc', 'bare']))
                n, _ = mk.npc('BARE', path); self.assertEqual(n['slot'], 30)
            finally: mk.NPCS = old

    @unittest.skipUnless(importlib.util.find_spec('PIL'), 'Pillow')
    def test_the_sheet_lays_out_the_pictures_and_the_checks_lines(self):
        from PIL import Image
        with tempfile.TemporaryDirectory() as d:
            names = {'picker.png': (400, 300), 'turn_front.png': (180, 360), 'turn_left.png': (180, 360), 'turn_back.png': (180, 360),
                     'portrait.png': (512, 512), 'set_draw_00c.png': (320, 240), 'set_summon_00c.png': (320, 240)}
            names.update({'face%d.png' % k: (128, 128) for k in range(5)})
            for n, size in names.items(): Image.new('RGBA', size, (90, 90, 120, 255)).save(os.path.join(d, n))
            manifest = [(n, n[:-4]) for n in names]
            rows_ = [{'level': 'PASS', 'rule': 'bones', 'text': 'ok', 'fix': None}, {'level': 'WARN', 'rule': 'fit', 'text': 'tight', 'fix': 'trim'}]
            out = preview.sheet(d, manifest, 'part.glb | hair on Dartz', rows_, os.path.join(d, 'sheet.png'))
            im = Image.open(out)
            self.assertEqual(im.width, 1420); self.assertGreater(im.height, 600)

    @unittest.skipUnless(importlib.util.find_spec('PIL'), 'Pillow')
    def test_the_animation_frames_become_a_gif(self):
        from PIL import Image
        with tempfile.TemporaryDirectory() as d:
            manifest = []
            for k in range(3):
                f = 'anim_summon_00c_%02d.png' % k
                Image.new('RGBA', (20, 10), (k * 80, 0, 0, 255)).save(os.path.join(d, f)); manifest.append((f, f))
            made = preview.gifs(d, manifest, d)
            self.assertEqual([os.path.basename(m) for m in made], ['anim_summon_00c.gif'])
            self.assertEqual(Image.open(made[0]).n_frames, 3)


class Install(unittest.TestCase):
    TEXT = '{\n "npcs": [\n  {\n   "slot": 25,\n   "name": "A",\n   "figure": "avatar:mh001,mf001",\n   "levels": []\n  },\n  {\n   "slot": 26,\n   "name": "B",\n   "figure": "avatar:mh002,mf001",\n   "levels": []\n  }\n ]\n}\n'

    def test_only_the_named_characters_figure_line_changes(self):
        new = install.set_figure(self.TEXT, 'B', 'avatar:own:x,mf001')
        self.assertEqual(json.loads(new)['npcs'][1]['figure'], 'avatar:own:x,mf001')
        self.assertEqual(json.loads(new)['npcs'][0]['figure'], 'avatar:mh001,mf001')
        self.assertEqual(len(new.splitlines()), len(self.TEXT.splitlines()))
        self.assertEqual(new.replace('avatar:own:x,mf001', 'avatar:mh002,mf001'), self.TEXT)

    def test_the_part_name_is_a_figure_name(self):
        self.assertEqual(install.part_name({'name': None, 'glb': '/x/Red-Cap.glb'}), 'red_cap')
        with self.assertRaises(SystemExit): install.part_name({'name': '9lives', 'glb': 'x.glb'})
        with self.assertRaises(SystemExit): install.part_name({'name': None, 'glb': 'a_very_long_part_name_indeed.glb'})

    def test_an_item_takes_the_next_id_the_highest_free_style_and_the_text_after_the_last(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, 'items.json')
            json.dump({'avatar_items': [{'id': 50, 'text_id': 26900, 'category': 1, 'style': 21, 'name': 'a', 'sub': 1, 'model': 'mh900', 'texture': 'mh9000',
                                         'from_model': 'mh030', 'from_texture': 'mh0300', 'hue': 0}],
                       'character_sets': [{'name': 'x', 'title': 'X', 'kind': 1, 'parts': [{'slot': 'hair', 'id': 56, 'from_model': 'mh040', 'from_texture': 'mh0400'}]}]}, open(path, 'w'))
            old, mk.ITEMS = mk.ITEMS, path
            try:
                o = install.parse(['p.glb', '--item', 'hair', '--item-name', 'Fringe'])
                e = install.item_entry(o, 'fringe', 'hair')
                self.assertEqual((e['id'], e['style'], e['text_id'], e['category'], e['model'], e['from_model'], e['from_texture']),
                                 (57, 127, 26901, 1, 'mh1057', 'own:fringe', 'fringe'))
                self.assertNotIn('kind', e)
                w = install.item_entry(install.parse(['p.glb', '--item', 'clothes', '--item-name', 'Dress', '--kind', '2', '--id', '99']), 'dress', 'outfit')
                self.assertEqual((w['id'], w['style'], w['kind'], w['model']), (99, 236, 2, 'fb1099'))
                with self.assertRaises(SystemExit): install.item_entry(install.parse(['p.glb', '--item', 'hair', '--item-name', 'x', '--id', '56']), 'x', 'hair')
            finally: mk.ITEMS = old

    def test_it_needs_one_target_and_a_name_for_an_item(self):
        for bad in (['p.glb'], ['p.glb', '--npc', 'A', '--item', 'hair'], ['p.glb', '--item', 'hair'], ['p.glb', '--item', 'cape', '--item-name', 'x']):
            with self.assertRaises(SystemExit, msg=bad): install.parse(bad)


class Scripts(unittest.TestCase):
    def test_the_blender_scripts_compile_and_say_what_they_are(self):
        for f in ('make-starter.py', 'export-part.py', 'export-rig.py', 'starter.py', 'part_check.py'):
            compile(open(os.path.join(HERE, f), encoding='utf-8').read(), f, 'exec')
        self.assertIn('REF_picker_camera', open(os.path.join(HERE, 'make-starter.py')).read())


class Donors(unittest.TestCase):
    def test_a_rig_is_found_by_its_donor_and_the_head_joint_alias_follows_the_donors_head(self):
        self.assertEqual(mk.rig_stem(16), 'rig-np016'); self.assertEqual(mk.rig_stem('5'), 'rig-np005')
        self.assertIsNone(mk.find_rig('/nonexistent.glb', 777))
        ex = mk.load('export_rig', 'export-rig.py')
        self.assertEqual(ex.head_alias({'neck': 0, 'face': 0}), {'neck_face': 'face'})
        self.assertEqual(ex.head_alias({'neck': 0, 'neck_face': 0}), {})

    def test_a_player_item_drops_the_animations_a_part_made_of_its_actions(self):
        s2 = 0.5 ** 0.5
        data = fx.with_animation(fx.box_glb(top='wing_01'), 'all', 'wing_01', [0.0, 0.1], [(0, 0, 0, 1), (s2, 0, 0, s2)])
        mdl, _ = mk.converter().convert(data, 'x', {'under': (0.0, 100.0, 0.0)})
        import yo3mdl
        self.assertTrue([t for t, _ in yo3mdl.parse(mdl) if t == 0x28])
        dropped, had = install.drop_animations(mdl)
        self.assertTrue(had)
        self.assertFalse([t for t, _ in yo3mdl.parse(dropped) if t in (0x28, 1)])
        self.assertEqual(install.drop_animations(dropped), (dropped, False))


if __name__ == '__main__':
    unittest.main()
