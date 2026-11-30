#!/usr/bin/env python3
"""Builds the designer's starter file: the reference rig (open `rig-np005.blend`, made by export-rig.py) plus what a part needs
to be modelled to scale and exported, all made from the player's own game files and never committed.

    blender --background rig-np005.blend --python tools/models/make-starter.py -- --out yo3-starter-np005.blend [--game-dir DIR] [--donor N]
    task models:starter [-- --donor N]                   (makes the rig first when it is missing; logs/models/starter/)

`--donor N` is another of the game's 25 bodies (open its `rig-npNNN.blend`): the picker camera is that donor's own (animation
set 46's keys) and REF_body and REF_face are that donor's own body and head meshes, not np005's `mb001`/`mf001`.

In the file (Blender 4.2+; the game's axes are Blender's (x, z, y): the figure faces -y, +x is its left, 172 units tall):
  * `rig`            the armature of 100 joints. Never move or rename a bone: only weights matter.
  * `reference`      objects named REF_*, not exported: REF_body and REF_face (the game's `mb001` body and `mf001` face in the bind
                     pose, for scale; wire display, not selectable), REF_head (the avatar's head size), REF_ground, REF_mark_*
                     (heights: the neck joint 153, the crown of a standard head 171, the figure's 172) and the picker's camera.
  * `REF_picker_camera`  the real picker camera of animation set 46 (position, target, field of view 24.6 degrees), the scene's
                     camera at 1024x768: press Numpad 0 and the passepartout is the frame the game shows. The head must fit;
                     a figure above scale 1.0 has the camera taken out with it, a smaller one does not (limits 0.6-1.3).
  * collections `face`, `hair`, `outfit`, `cape`, `accessory`, `disk`, `hands`: put each mesh in the one of its kind
                     (docs/3d/character-file.md, "The character file"); export-part.py exports one collection (or each non-empty
                     one) with the rig into a .glb, `task models:character` the whole file.
  * `REF_opt11_goo_L` ... `REF_opt16_par_R`  the donor's own six janken hands (fist, scissors, open; left, right): the cards in
                     hand are placed for them, so hands of your own are modelled over them, named without `REF_`.
  * `REF_wrist_L`, `REF_wrist_R`  the planes where the game's hands begin (x = +-64.5): an outfit ends there.
  * scene properties `yo3_npc`, `yo3_prefix`, `yo3_donor` (Scene > Custom Properties): which character the file is.
  * materials with a 256x256 painted-texture image each (`hair_main`, `body_main`, `body_cape`, `accessory_main`, `ddisk_main`):
                     the name's prefix is the game's material kind. The game's lighting is OFF for figures: paint the shading
                     into the image (cel tones, highlight band, darker tips). A Base Color image on a Principled BSDF is all
                     that is exported; use UVMap, v from the top as glTF writes it.
  * a text `README_YO3` with the rules, `yo3_check.py` (Text > Run Script: the character file's check, as
                     `task models:character` runs it), `yo3_helpers.py` (optional fixes for a model made elsewhere, one step
                     at a time) and `export_part.py` (Text > Run Script exports the collection)."""
import math, os, struct, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 're'))
import importlib.util
import yo3mdl

# The picker camera of animation set 46 of np005 (position, target, field of view 0.715 x 0.6: `AnimationItem::Camera`).
EYE, TARGET, FOV = (58.482, 136.398, -184.819), (0.0, 132.476, -18.272), 0.715045 * 0.6

README = """YO3 designer starter (np%(donor)03d rig)
=================================
The figure is 172 units tall, feet at z=0 (Blender), facing -y, its left at +x. Do not change the scene units, move or rename bones.

0. Say which character this is: Scene > Custom Properties, yo3_npc (the name in engine/added/npcs.json) and yo3_prefix (the
   parts' names: own:PREFIX_hair...). Run yo3_check.py (Text editor > Run Script) any time: it lists what the tool will do.
1. Model in the collection of the part's kind: face, hair, outfit, cape, accessory, disk or hands. Parent each mesh to `rig` with an Armature
   modifier; vertex groups are named for bones (Weights > Assign Automatic from Bones, then paint). At most 4 groups a vertex.
   A cape uses mant_*; hair the hair* and hair_L/R* joints (the game keys them, so they swing); a collar eri_*, a skirt skirt_*.
2. One material per mesh named with the game's prefix (hair, body, accessory, ddisk) with an Image Texture in Base Color:
   a power of two up to 256. Lighting is off in the game: PAINT THE SHADING INTO THE TEXTURE. Alpha under 0.5 is cut out.
3. Normals outward (the game culls back faces): Overlays > Face Orientation shows blue on the outside.
4. Look at it through REF_picker_camera (Numpad 0): the head and hair must fit the passepartout frame.
5. Export: Text editor > export_part.py > Run Script (writes <collection>.glb next to this file), or
   blender --background FILE.blend --python export_part.py -- --collection hair --out hair.glb
6. Check and look at it on a figure without the game running:
   task models:check -- hair.glb%(donorflag)s          task models:preview -- hair.glb --npc Dartz
   task models:install -- hair.glb --npc Dartz   (or --item hair --item-name "...")
7. Bones and animation of your own: add bones as CHILDREN of rig bones (wings, a tail: new names, not the game's), weight
   meshes to them, and keyframe them in actions named for the game's animation set (`summon_00c`, or its number `3`) or
   `all` (a loop for every set). Scene frame rate 30; Blender frame N is game frame N. docs/3d/pieces.md, "Bones and animation of your own".
8. The game's hands are separate meshes: end the outfit's sleeves at REF_wrist_L/R, closed. The hands go in `hands`: six
   meshes named as the game's, over REF_opt1N_*: opt11_goo_L opt12_goo_R (fists), opt13_choki_L opt14_choki_R (scissors),
   opt15_par_L opt16_par_R (open), each rigid on L_hand / R_hand, painted like the face's skin.
9. A face with its eyes and mouth painted on moves with the head only (all on neck_face); pack its expression pictures in
   the file as images named face_smile, face_angry, face_shocked, face_closed (same UVs and size). A face with eyes and lids
   modelled as pieces says so: object property yo3_face = "rigged".
10. See it move: Text editor > yo3_motion.py, SET = "summon_00c" (or any set), Run Script, Numpad 0 for the cut-in camera.
11. Make it: task models:character -- THIS.blend   (check, export, install, preview; it never changes the design). A model
   made elsewhere: yo3_helpers.py has optional steps (wire, wrists, arms, face, hands) to run, look at and keep.
The REF_* objects are references only and are never exported.
"""


def argv():
    a = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    o = {'out': None, 'game-dir': os.path.expanduser('~/.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3'), 'body': 'mb001', 'face': 'mf001', 'donor': '5'}
    i = 0
    while i < len(a):
        if a[i] in ('-h', '--help'): print(__doc__); sys.exit(0)
        k = a[i].lstrip('-')
        if k not in o: sys.exit('unknown option ' + a[i])
        o[k] = a[i + 1]; i += 2
    if not o['out']: sys.exit('--out FILE.blend is required')
    return o


def game_model(ex, game, name):
    files = ex.game_files(game, lambda n: n == 'data/avatar/%s.mdl' % name)
    return yo3mdl.parse(files['data/avatar/%s.mdl' % name])


def picker_camera(ex, game, donor):
    """(eye, target, field of view) of the donor's animation set 46 (`posture_00a`, what the picker and the talk play), from
    its first camera keys; np005's constants when the donor has none."""
    try:
        sets = [v for t, v in yo3mdl.parse(ex.read_game(game, 'data/model/np%03d.mdl' % donor)) if t == 0x28]
        keys = {kt: ks[0] for it in sets[46]['items'] if it[0] == 0x32 for kt, ks in it[1]}
        f = lambda raw, n: struct.unpack_from('<%df' % n, raw, 2)
        return f(keys[0], 3), f(keys[1], 3), f(keys[2], 1)[0] * 0.6
    except (KeyError, IndexError, struct.error):
        return EYE, TARGET, FOV


def donor_reference(ex, game, donor):
    """(body meshes, head meshes) of the donor's own model for the reference objects, as dicts of `pos` and `face_sizes`: a mesh
    weighted to the head's joints alone (face, hair, eyes, mouth) is the head, any other mesh weighted to something besides
    the duel's props (disk, cards, hands) is the body; the props are left out."""
    model = yo3mdl.parse(ex.read_game(game, 'data/model/np%03d.mdl' % donor))
    skel = ex.skeleton_root(model)
    head_names = set()
    def walk(nd, inside):
        here = inside or nd['name'] in (b'neck_face', b'face')
        if here: head_names.add(nd['name'])
        for t, c in nd['items']:
            if t == 10: walk(c, here)
    if skel is not None: walk(skel, False)
    body, head = [], []
    def visit(nd):
        for t, v in nd['items']:
            if t == 10: visit(v)
            elif t == 0x14:
                joints = [d['name'] for st, d in v['sub'] if st == 0x46]
                if not joints or all(j.startswith((b'disc_', b'disk_', b'card_', b'R_hand', b'L_hand')) for j in joints): continue
                (head if all(j in head_names or j.startswith((b'hair', b'kami')) for j in joints) else body).append(dict(pos=v['pos'], face_sizes=v['face_sizes']))
    for t, v in model:
        if t == 10 and v is not skel: visit(v)
    return body, head


HAND_FRAMES = (b'opt11_goo_L', b'opt12_goo_R', b'opt13_choki_L', b'opt14_choki_R', b'opt15_par_L', b'opt16_par_R')


def donor_hands(ex, game, donor):
    """{name: meshes} of the donor's six janken hands (frames `opt11_goo_L`...), as dicts of `pos` and `face_sizes`."""
    model = yo3mdl.parse(ex.read_game(game, 'data/model/np%03d.mdl' % donor))
    out = {}
    def visit(nd, under):
        here = nd['name'] if nd['name'] in HAND_FRAMES else under
        for t, v in nd['items']:
            if t == 10: visit(v, here)
            elif t == 0x14 and here: out.setdefault(here.decode(), []).append(dict(pos=v['pos'], face_sizes=v['face_sizes']))
    for t, v in model:
        if t == 10: visit(v, None)
    return out


def reference_mesh(bpy, bmesh, ex, game, part, name, colour, meshes=None):
    """The part's meshes as one Blender object in the bind pose (game axes -> Blender's), unskinned, grey. `meshes`
    (dicts of `pos` and `face_sizes`) stand in for the part's own."""
    bm = bmesh.new()
    for me in (meshes if meshes is not None else meshes_of(game_model(ex, game, part))):
        pos = struct.unpack('<%df' % (len(me['pos']) // 4), me['pos'])
        at = 0
        for size in me['face_sizes']:
            vs = [bm.verts.new((pos[(at + k) * 3], pos[(at + k) * 3 + 2], pos[(at + k) * 3 + 1])) for k in range(size)]
            at += size
            try: bm.faces.new(vs)
            except ValueError: pass
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=0.001)
    # Game corners are clockwise from outside; the (x, z, y) swap reverses handedness, so the order is kept as it is only if the
    # normals come out outward: make them so, by the sign of their dot with the direction from the middle.
    bm.normal_update()
    import mathutils
    mid = sum((v.co for v in bm.verts), mathutils.Vector()) / max(len(bm.verts), 1)
    outward = sum(1 for f in bm.faces if f.normal.dot(f.calc_center_median() - mid) > 0)
    if outward < len(bm.faces) / 2:
        for f in bm.faces: f.normal_flip()
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh); bm.free()
    obj = bpy.data.objects.new(name, mesh)
    mat = bpy.data.materials.new(name + '_mat'); mat.diffuse_color = colour
    mesh.materials.append(mat)
    obj.display_type = 'SOLID'; obj.show_wire = True; obj.hide_select = True
    return obj


def main():
    o = argv()
    import bpy, bmesh, mathutils
    spec = importlib.util.spec_from_file_location('export_rig', os.path.join(HERE, 'export-rig.py'))
    ex = importlib.util.module_from_spec(spec); spec.loader.exec_module(ex)
    if 'rig' not in bpy.data.objects:
        sys.exit('open rig-np005.blend first (blender --background rig-np005.blend --python ...): `task models:starter` does')
    scene = bpy.context.scene
    rig = bpy.data.objects['rig']
    bl = lambda p: mathutils.Vector((p[0], p[2], p[1]))

    # collections: reference (locked, never exported) and one per part kind
    ref = bpy.data.collections.get('reference') or bpy.data.collections.new('reference')
    if ref.name not in scene.collection.children: scene.collection.children.link(ref)
    ref.color_tag = 'COLOR_04'
    for ob in list(ref.objects):
        if ob.name in ('REF_head', 'REF_ground'): ob.hide_select = True
    for name, tag in (('face', 'COLOR_07'), ('hair', 'COLOR_01'), ('outfit', 'COLOR_02'), ('cape', 'COLOR_06'), ('accessory', 'COLOR_03'),
                      ('disk', 'COLOR_05'), ('hands', 'COLOR_08')):
        c = bpy.data.collections.get(name) or bpy.data.collections.new(name)
        if c.name not in scene.collection.children: scene.collection.children.link(c)
        c.color_tag = tag

    # the game's own body and face in the bind pose, for scale (np005: the avatar's `mb001` and `mf001`; another donor: its own)
    donor = int(o['donor'])
    own = donor_reference(ex, o['game-dir'], donor) if donor != 5 else None
    for k, (part, name, colour) in enumerate(((o['body'], 'REF_body', (0.75, 0.78, 0.85, 1)), (o['face'], 'REF_face', (0.95, 0.8, 0.7, 1)))):
        obj = reference_mesh(bpy, bmesh, ex, o['game-dir'], part, name, colour, own[k] if own and own[k] else None)
        ref.objects.link(obj)

    # height marks
    for label, y in (('neck_153', 153.1), ('crown_171', 171.0), ('height_172', 172.0)):
        e = bpy.data.objects.new('REF_mark_' + label, None)
        e.empty_display_type = 'ARROWS'; e.empty_display_size = 3; e.location = (-30, 0, y)
        e.hide_select = True
        ref.objects.link(e)

    # the donor's six janken hands, to model hands of your own over (the cards in hand are placed for them)
    for hname, meshes in sorted(donor_hands(ex, o['game-dir'], donor).items()):
        obj = reference_mesh(bpy, bmesh, ex, o['game-dir'], None, 'REF_' + hname, (0.95, 0.8, 0.7, 1), meshes)
        ref.objects.link(obj)
        # carried by its hand bone, so it moves with the rig in the game's animations (yo3_motion.py); a bone parent hangs
        # from the bone's tail, so the inverse of that at rest keeps the mesh where it is
        bone = rig.data.bones[hname[-1] + '_hand']
        obj.parent, obj.parent_type, obj.parent_bone = rig, 'BONE', bone.name
        obj.matrix_parent_inverse = (rig.matrix_world @ bone.matrix_local @ mathutils.Matrix.Translation((0, bone.length, 0))).inverted()
    # where the game's hands begin: an outfit's sleeves end there
    for side, sign in (('L', 1), ('R', -1)):
        e = bpy.data.objects.new('REF_wrist_' + side, None)
        e.empty_display_type = 'CIRCLE'; e.empty_display_size = 9; e.location = (sign * 64.5, 2.1, 141.3)
        e.rotation_euler = (0, math.pi / 2, 0); e.hide_select = True
        e['note'] = 'the wrist: the outfit ends here; the janken hands (REF_opt1N_*) begin'
        ref.objects.link(e)

    # which character the file is (tools/models/charspec.py SCENE): filled in by the designer
    scene['yo3_npc'] = ''
    scene['yo3_prefix'] = ''
    scene['yo3_donor'] = donor

    # the picker's camera: set 46, as the client plays it, at the 3D view's 1024x768
    eye, target, fov = picker_camera(ex, o['game-dir'], donor)
    cam = bpy.data.cameras.new('REF_picker_camera')
    cam.sensor_fit = 'VERTICAL'; cam.angle_y = fov; cam.clip_start = 1; cam.clip_end = 2000
    cam.show_passepartout = True; cam.passepartout_alpha = 0.9
    cam['note'] = ('the picker and the talk scene show this view; a figure above scale 1.0 has the camera taken out with it (scale 1.3 is the '
                   'most), a smaller one does not; the head and hair must stay inside the frame')
    cobj = bpy.data.objects.new('REF_picker_camera', cam)
    cobj.location = bl(eye)
    tgt = bpy.data.objects.new('REF_picker_target', None)
    tgt.empty_display_type = 'PLAIN_AXES'; tgt.location = bl(target); tgt.hide_select = True
    con = cobj.constraints.new('TRACK_TO'); con.target = tgt; con.track_axis = 'TRACK_NEGATIVE_Z'; con.up_axis = 'UP_Y'
    for ob in (cobj, tgt): ref.objects.link(ob)
    scene.camera = cobj
    scene.render.resolution_x, scene.render.resolution_y = 1024, 768
    scene.render.fps = 30; scene.render.fps_base = 1.0; scene.frame_start = 1      # the game's rate; Blender frame N is game frame N
    scene.unit_settings.system = 'NONE'
    scene.render.engine = 'BLENDER_WORKBENCH'
    # the 3D views show it as the game draws it: no lighting, the painted pictures as they are
    scene.display.shading.light = 'FLAT'; scene.display.shading.color_type = 'TEXTURE'
    for screen in bpy.data.screens:
        for area in screen.areas:
            for space in area.spaces:
                if space.type == 'VIEW_3D':
                    space.shading.type = 'SOLID'; space.shading.light = 'FLAT'; space.shading.color_type = 'TEXTURE'

    # material slots with painted-texture images: the name's prefix is the game's material kind
    for mname, tint in (('hair_main', (0.95, 0.95, 0.95)), ('body_main', (0.8, 0.8, 0.85)), ('body_cape', (0.6, 0.5, 0.8)),
                        ('accessory_main', (0.9, 0.9, 0.6)), ('ddisk_main', (0.35, 0.35, 0.4))):
        img = bpy.data.images.new('tex_' + mname, 256, 256, alpha=True)
        px = []
        for yy in range(256):
            for xx in range(256):
                g = 0.12 if (xx // 32 + yy // 32) % 2 else 0.0
                grid = 0.25 if (xx % 32 == 0 or yy % 32 == 0) else 0.0
                px += [min(1.0, tint[0] - g + grid), min(1.0, tint[1] - g + grid), min(1.0, tint[2] - g + grid), 1.0]
        img.pixels = px
        img.pack(); img.file_format = 'PNG'; img.use_fake_user = True
        mat = bpy.data.materials.new(mname); mat.use_fake_user = True
        if bpy.app.version < (5, 0, 0):
            mat.use_nodes = True  # always on from Blender 5 (the property goes in 6)
        nt = mat.node_tree
        tex = nt.nodes.new('ShaderNodeTexImage'); tex.image = img; tex.interpolation = 'Closest'
        nt.links.new(tex.outputs['Color'], nt.nodes['Principled BSDF'].inputs['Base Color'])
        mat['note'] = 'Replace the image with your painted texture (256x256 max, power of two); shading is painted in: the game has no lights for figures.'

    t = bpy.data.texts.new('README_YO3'); t.write(README % dict(donor=donor, donorflag='' if donor == 5 else ' --donor %d' % donor)); t.use_fake_user = True
    chk = bpy.data.texts.new('yo3_check.py')
    chk.write('# The character file\'s check (docs/3d/character-file.md, "The character file"): Text > Run Script.\n'
              '# It runs the repository\'s own rules; set YO3_MODELS_TOOLS to tools/models if the repository moved.\n'
              'import os, runpy\n'
              'TOOLS = os.environ.get("YO3_MODELS_TOOLS", %r)\n'
              'runpy.run_path(os.path.join(TOOLS, "charfile.blender.py"), run_name="__main__")\n' % HERE)
    chk.use_fake_user = True
    hlp = bpy.data.texts.new('yo3_helpers.py')
    hlp.write('# Optional helpers for a model made elsewhere (docs/3d/character-file.md, "The character file", "Helpers"). Each step\n'
              '# changes this file the way the game needs; look at the result, keep it or undo (Ctrl+Z), then save. The pipeline\n'
              '# never runs them. Steps: wire, wrists, arms, face, hands. Set STEPS, then Text > Run Script.\n'
              'STEPS = "wire"\n'
              'import os, runpy, sys\n'
              'TOOLS = os.environ.get("YO3_MODELS_TOOLS", %r)\n'
              'sys.argv = ["blender", "--", "--do", STEPS]\n'
              'runpy.run_path(os.path.join(TOOLS, "helpers.blender.py"), run_name="__main__")\n' % HERE)
    hlp.use_fake_user = True
    exp = bpy.data.texts.new('export_part.py')
    with open(os.path.join(HERE, 'export-part.py'), encoding='utf-8') as f: exp.write(f.read())
    exp.use_fake_user = True

    out = os.path.abspath(o['out'])
    os.makedirs(os.path.dirname(out), exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=out)
    print('wrote', out)


def meshes_of(model):
    """Every mesh of a parsed model (frames nested)."""
    out = []
    def walk(nd):
        for t, v in nd['items']:
            if t == 10: walk(v)
            elif t == 0x14: out.append(dict(pos=v['pos'], face_sizes=v['face_sizes']))
    for t, v in model:
        if t == 10: walk(v)
    return out


if __name__ == '__main__':
    main()
