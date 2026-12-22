#!/usr/bin/env python3
"""Tests of the game view (gameview.py) in Blender, on a small character file made here (no game files): whatever the panel
shows, a save writes the file as designed and gives the view back, and the check and the export see the design. A save in the
Picker view had written the view's height into the file, and the export then made Dartz twice as tall (2026-11-30).
Needs Blender on the PATH (tools/check.py lists it under OTHER)."""
import json, os, shutil, struct, subprocess, sys, tempfile, unittest
HERE = os.path.dirname(os.path.abspath(__file__))

SCRIPT = r'''
import bpy, json, os, sys
sys.path.insert(0, %(here)r)
import gameview
out = %(out)r
res = {}
bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene
sc['yo3_npc'] = 'Test'; sc['yo3_scale'] = 1.12; sc['yo3_width'] = 0.95
# the rig, a face on it with a neutral and a smile picture, and a set playing
arm = bpy.data.armatures.new('rig'); rig = bpy.data.objects.new('rig', arm); sc.collection.objects.link(rig)
bpy.context.view_layer.objects.active = rig; bpy.ops.object.mode_set(mode='EDIT')
b = arm.edit_bones.new('neck_face'); b.head = (0, 0, 150); b.tail = (0, 0, 160)
bpy.ops.object.mode_set(mode='OBJECT')
col = bpy.data.collections.new('face'); sc.collection.children.link(col)
me = bpy.data.meshes.new('face'); me.from_pydata([(-5, -8, 150), (5, -8, 150), (0, -8, 160)], [], [(0, 1, 2)]); me.uv_layers.new()
face = bpy.data.objects.new('face', me); col.objects.link(face); face.parent = rig
face.modifiers.new('rig', 'ARMATURE').object = rig
g = face.vertex_groups.new(name='neck_face'); g.add([0, 1, 2], 1.0, 'REPLACE')
m = bpy.data.materials.new('fleshFace'); m.use_nodes = True; me.materials.append(m)
neutral = bpy.data.images.new('face.png', 4, 4); neutral.pack()
smile = bpy.data.images.new('x_face_smile.png', 4, 4); smile.pack()
tex = m.node_tree.nodes.new('ShaderNodeTexImage'); tex.image = neutral
bsdf = next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
m.node_tree.links.new(tex.outputs['Color'], bsdf.inputs['Base Color'])
act = bpy.data.actions.new('46 posture_00a'); act['yo3_motion'] = 'rig'
gameview.play(rig, act)
rig.pose.bones['neck_face'].location = (0, 2, 0)
# a janken hand the set hides, as its show: action does
hands = bpy.data.collections.new('hands'); sc.collection.children.link(hands)
hm = bpy.data.meshes.new('opt11_goo_L'); hm.from_pydata([(30, 0, 100), (32, 0, 100), (31, 0, 104)], [], [(0, 1, 2)]); hm.uv_layers.new()
hm.materials.append(m)
hand = bpy.data.objects.new('opt11_goo_L', hm); hands.objects.link(hand); hand.parent = rig
hand.modifiers.new('rig', 'ARMATURE').object = rig
hand.vertex_groups.new(name='neck_face').add([0, 1, 2], 1.0, 'REPLACE')
show = bpy.data.actions.new('46 posture_00a opt11_goo_L'); show['yo3_motion'] = 'show:opt11_goo_L'
gameview.play(hand, show); hand.hide_viewport = hand.hide_render = True
gameview.register()
# what the Picker view does to the file: the game's size, a set playing, the smile picture
gameview.game_size(sc, True); gameview.expression('smile'); sc['yo3_view'] = 1; sc['yo3_expression'] = 1
res['view_scale'] = list(rig.scale)
with gameview.designed():
    res['designed_scale'] = list(rig.scale); res['designed_world'] = list(face.matrix_world.to_scale())
    res['designed_picture'] = gameview.base_image_node(m).image.name; res['designed_action'] = bool(rig.animation_data.action)
    res['designed_hand'] = [hand.hide_viewport, hand.hide_render, bool(hand.animation_data.action)]
res['after_designed'] = [list(rig.scale), gameview.base_image_node(m).image.name, bool(rig.animation_data.action),
                         hand.hide_viewport, hand.animation_data.action.name]
path = os.path.join(out, 'saved.blend')
bpy.ops.wm.save_as_mainfile(filepath=path)
res['after_save'] = [list(rig.scale), gameview.base_image_node(m).image.name, rig.animation_data.action and rig.animation_data.action.name,
                     list(rig.pose.bones['neck_face'].location)]
# a file saved before this fix, with the view in it: the export and the check must still see the design
gameview.unregister()
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out, 'old.blend'))
bpy.ops.wm.open_mainfile(filepath=path)
rig = bpy.data.objects['rig']; m = bpy.data.materials['fleshFace']; sc = bpy.context.scene
res['reopened'] = [list(rig.scale), gameview.base_image_node(m).image.name, bool(rig.animation_data and rig.animation_data.action),
                   sc.get('yo3_view', 0), sc.get('yo3_expression', 0), sorted(i.name for i in bpy.data.images)]
# the face repainted into a new picture after an expression was once shown: the note of the old neutral picture is stale
new = bpy.data.images.new('x_face_cel', 4, 4); new.pack(); gameview.base_image_node(m).image = new
with gameview.designed(): res['repainted'] = [gameview.base_image_node(m).image.name]
gameview.expression('smile')
with gameview.designed(): res['repainted'].append(gameview.base_image_node(m).image.name)
gameview.expression('neutral'); res['repainted'].append(gameview.base_image_node(m).image.name)
hand = bpy.data.objects['opt11_goo_L']
res['reopened_hand'] = [hand.hide_viewport, hand.hide_render, bool(hand.animation_data and hand.animation_data.action)]
print('RESULT ' + json.dumps(res))
'''


LAYERS = r'''
import bpy, json, math, os, sys
from mathutils import Quaternion
sys.path.insert(0, %(here)r)
import gameview
out = %(out)r
res = {}
bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene; sc.render.fps = 30
arm = bpy.data.armatures.new('rig'); rig = bpy.data.objects.new('rig', arm); sc.collection.objects.link(rig)
bpy.context.view_layer.objects.active = rig; bpy.ops.object.mode_set(mode='EDIT')
up = arm.edit_bones.new('upper_02'); up.head = (0, 0, 120); up.tail = (0, 0, 140)
ra = arm.edit_bones.new('R_arm_01'); ra.head = (-20, 0, 140); ra.tail = (-45, 0, 140); ra.parent = up
bpy.ops.object.mode_set(mode='OBJECT')
for pb in rig.pose.bones: pb.rotation_mode = 'QUATERNION'
col = bpy.data.collections.new('outfit'); sc.collection.children.link(col)
me = bpy.data.meshes.new('body'); me.from_pydata([(-20, 0, 135), (-45, 0, 135), (-45, 0, 145)], [], [(0, 1, 2)]); me.uv_layers.new()
body = bpy.data.objects.new('body', me); col.objects.link(body); body.parent = rig
body.modifiers.new('rig', 'ARMATURE').object = rig
body.vertex_groups.new(name='R_arm_01').add([0, 1, 2], 1.0, 'REPLACE')
m = bpy.data.materials.new('bodyX'); m.use_nodes = True; me.materials.append(m)
tex = m.node_tree.nodes.new('ShaderNodeTexImage'); tex.image = bpy.data.images.new('b.png', 4, 4); tex.image.pack()
m.node_tree.links.new(tex.outputs['Color'], next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED').inputs['Base Color'])
def keyed(name, bone, frames):
    a = bpy.data.actions.new(name); a.use_fake_user = True
    slot = a.slots.new(id_type='OBJECT', name='rig'); cb = a.layers.new('L').strips.new(type='KEYFRAME').channelbag(slot, ensure=True)
    for i in range(4):
        fc = cb.fcurves.new('pose.bones["%%s"].rotation_quaternion' %% bone, index=i)
        for f, q in frames: fc.keyframe_points.insert(f, q[i])
    return a
qz = lambda deg: tuple(Quaternion((0, 0, 1), math.radians(deg)))
# the game's motion of a set: the arm turning 30 degrees about z over 20 frames
game = keyed('03 summon_00c', 'R_arm_01', [(0, qz(0)), (20, qz(30))]); game['yo3_motion'] = 'rig'
rig['yo3_motion_sets'] = json.dumps([['03 summon_00c', 21]])
# the file's layer for it: 20 degrees more about the bone's x
layer = keyed('summon_00c', 'R_arm_01', [(0, tuple(Quaternion((1, 0, 0), math.radians(20)))), (20, tuple(Quaternion((1, 0, 0), math.radians(20))))])
gameview.register()
gameview.play_set('03 summon_00c'); sc.frame_set(10)
pb = rig.pose.bones['R_arm_01']
want = Quaternion(qz(15)) @ Quaternion((1, 0, 0), math.radians(20))
res['played'] = [list(pb.matrix_basis.to_quaternion()), list(want)]
res['tracks'] = [(t.name, [st.blend_type for st in t.strips]) for t in rig.animation_data.nla_tracks]
res['active'] = [rig.animation_data.action.name, rig.animation_data.action_blend_type]
# posing and keying goes into the layer as a change: the pose shown is the pose keyed
target = Quaternion(qz(15)) @ Quaternion((0, 1, 0), math.radians(40))
pb.rotation_quaternion = target
pb.keyframe_insert('rotation_quaternion', frame=10)
sc.frame_set(0); sc.frame_set(10)
stored = Quaternion([next(fc for fc in gameview.action_curves(layer) if fc.array_index == i).evaluate(10) for i in range(4)])
res['keyed'] = [list(pb.matrix_basis.to_quaternion()), list(target), list(stored), list(Quaternion((0, 1, 0), math.radians(40)))]
with gameview.designed():
    res['designed'] = [list(pb.matrix_basis.to_quaternion()), rig.animation_data.use_nla, rig.animation_data.action is None]
res['after'] = [rig.animation_data.use_nla, rig.animation_data.action.name]
res['shots'] = gameview.layered_shots(['46@0', 'layers'])
path = os.path.join(out, 'layers.blend'); bpy.ops.wm.save_as_mainfile(filepath=path)
print('RESULT ' + json.dumps(res))
'''


def glb_json(path):
    with open(path, 'rb') as f: data = f.read()
    n = struct.unpack('<I', data[12:16])[0]
    return json.loads(data[20:20 + n])


@unittest.skipUnless(shutil.which('blender'), 'needs Blender')
class GameView(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.mkdtemp(prefix='yo3-gameview-')
        script = os.path.join(cls.tmp, 'make.py')
        with open(script, 'w') as f: f.write(SCRIPT % {'here': HERE, 'out': cls.tmp})
        r = subprocess.run(['blender', '--background', '--factory-startup', '--python-exit-code', '1', '--python', script],
                           capture_output=True, text=True, timeout=300)
        line = next((l for l in r.stdout.splitlines() if l.startswith('RESULT ')), None)
        if line is None: raise AssertionError((r.stdout + r.stderr)[-3000:])
        cls.res = json.loads(line[7:])

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.tmp, ignore_errors=True)

    def close(self, a, b):
        self.assertEqual(len(a), len(b)); [self.assertAlmostEqual(x, y, places=4) for x, y in zip(a, b)]

    def test_a_repainted_face_is_the_neutral_one(self):
        # Dartz's new face went out with the old picture on its new layout: no pupils, a blue cheek (2026-12-22)
        self.assertEqual(self.res['repainted'], ['x_face_cel'] * 3)

    def test_inside_designed_the_file_is_as_designed_and_the_view_comes_back_after(self):
        r = self.res
        self.close(r['view_scale'], [1.12 * 0.95, 1.12 * 0.95, 1.12])
        self.close(r['designed_scale'], [1, 1, 1]); self.close(r['designed_world'], [1, 1, 1])
        self.assertEqual((r['designed_picture'], r['designed_action']), ('face.png', False))
        self.assertEqual(r['designed_hand'], [False, False, False])
        self.close(r['after_designed'][0], r['view_scale'])
        self.assertEqual(r['after_designed'][1:], ['x_face_smile.png', True, True, '46 posture_00a opt11_goo_L'])

    def test_a_save_in_a_game_view_writes_the_design_and_keeps_showing_the_view(self):
        r = self.res
        self.close(r['reopened'][0], [1, 1, 1])
        self.assertEqual(r['reopened'][1:], ['face.png', False, 0, 0, ['face.png', 'x_face_smile.png']])
        self.close(r['after_save'][0], r['view_scale'])
        self.assertEqual(r['after_save'][1:3], ['x_face_smile.png', '46 posture_00a'])
        self.close(r['after_save'][3], [0, 2, 0])
        self.assertEqual(r['reopened_hand'], [False, False, False])

    def test_the_export_of_a_file_saved_in_a_game_view_has_the_rig_at_its_own_size_the_neutral_face_and_every_hand(self):
        out = os.path.join(self.tmp, 'face.glb')
        r = subprocess.run(['blender', '--background', '--factory-startup', os.path.join(self.tmp, 'old.blend'), '--python',
                            os.path.join(HERE, 'export-part.py'), '--', '--collection', 'face', '--out', out], capture_output=True, text=True, timeout=300)
        self.assertTrue(os.path.isfile(out), (r.stdout + r.stderr)[-2000:])
        doc = glb_json(out)
        rig = next(n for n in doc['nodes'] if n.get('name') == 'rig')
        self.close(rig.get('scale', [1, 1, 1]), [1, 1, 1])
        self.assertEqual([i.get('name') for i in doc.get('images', [])], ['face'])
        out = os.path.join(self.tmp, 'hands.glb')
        r = subprocess.run(['blender', '--background', '--factory-startup', os.path.join(self.tmp, 'old.blend'), '--python',
                            os.path.join(HERE, 'export-part.py'), '--', '--collection', 'hands', '--out', out], capture_output=True, text=True, timeout=300)
        self.assertTrue(os.path.isfile(out), (r.stdout + r.stderr)[-2000:])
        self.assertIn('opt11_goo_L', [n.get('name') for n in glb_json(out)['nodes']], 'a hand the Picker view hid is still exported')

    def test_the_check_of_a_file_saved_in_a_game_view_measures_the_design(self):
        js = os.path.join(self.tmp, 'summary.json')
        subprocess.run(['blender', '--background', '--factory-startup', os.path.join(self.tmp, 'old.blend'), '--python',
                        os.path.join(HERE, 'charfile.blender.py'), '--', '--json', js], capture_output=True, text=True, timeout=300)
        with open(js) as f: face = next(o for o in json.load(f)['objects'] if o['name'] == 'face')
        self.close([face['box'][0][0], face['box'][1][0], face['box'][1][1]], [-5, 5, 160])


@unittest.skipUnless(shutil.which('blender'), 'needs Blender')
class Layers(unittest.TestCase):
    """The file's own motion: each action a layer on the game's (Combine), played in the game view, keyed as a change, off in the
    design, and exported alone."""
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.mkdtemp(prefix='yo3-layers-')
        script = os.path.join(cls.tmp, 'make.py')
        with open(script, 'w') as f: f.write(LAYERS % {'here': HERE, 'out': cls.tmp})
        r = subprocess.run(['blender', '--background', '--factory-startup', '--python-exit-code', '1', '--python', script],
                           capture_output=True, text=True, timeout=300)
        line = next((l for l in r.stdout.splitlines() if l.startswith('RESULT ')), None)
        if line is None: raise AssertionError((r.stdout + r.stderr)[-3000:])
        cls.res = json.loads(line[7:])

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.tmp, ignore_errors=True)

    def same_turn(self, a, b):
        self.assertAlmostEqual(abs(sum(x * y for x, y in zip(a, b))), 1.0, places=4, msg='%s vs %s' % (a, b))

    def test_the_set_plays_the_games_motion_with_the_layer_on_top(self):
        played, want = self.res['played']
        self.same_turn(played, want)
        self.assertEqual(self.res['tracks'], [['YO3 game', ['REPLACE']]])
        self.assertEqual(self.res['active'], ['summon_00c', 'COMBINE'])

    def test_a_pose_keyed_goes_into_the_layer_as_the_change_from_the_games_motion(self):
        shown, target, stored, change = self.res['keyed']
        self.same_turn(shown, target)
        self.same_turn(stored, change)

    def test_the_design_has_no_motion_and_the_layer_comes_back(self):
        basis, nla, none = self.res['designed']
        self.same_turn(basis, [1, 0, 0, 0])
        self.assertEqual((nla, none), (False, True))
        self.assertEqual(self.res['after'], [True, 'summon_00c'])

    def test_the_match_shoots_the_layered_set(self):
        self.assertEqual(self.res['shots'], ['46@0', 'summon_00c@0.3', 'summon_00c@0.5'])

    def test_the_export_carries_the_layer_and_never_the_games_motion(self):
        out = os.path.join(self.tmp, 'outfit.glb')
        r = subprocess.run(['blender', '--background', '--factory-startup', os.path.join(self.tmp, 'layers.blend'), '--python',
                            os.path.join(HERE, 'export-part.py'), '--', '--collection', 'outfit', '--out', out], capture_output=True, text=True, timeout=300)
        self.assertTrue(os.path.isfile(out), (r.stdout + r.stderr)[-2000:])
        self.assertEqual([a['name'] for a in glb_json(out).get('animations', [])], ['summon_00c'])


if __name__ == '__main__':
    unittest.main()
