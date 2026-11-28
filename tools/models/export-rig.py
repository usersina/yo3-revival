#!/usr/bin/env python3
"""Builds the reference rig of a donor body for Blender: its skeleton (joint names, parents, bind positions) as an armature,
saved as `rig-npNNN.blend` and `rig-npNNN.glb`, made from the player's own game files (the skeleton is Konami's data, so the
rig is generated here and never committed). Run it with Blender:

    blender --background --python tools/models/export-rig.py -- [--game-dir DIR] [--donor 5] --out DIR

The axes: the game's models are y-up, the figure facing -z, +x its left (a left-handed system); Blender is z-up, front
view looking along +y, so the figure faces -y with +x its left. Game (x, y, z) is Blender (x, z, y): swap y and z, no
sign changes. glTF (the exporter's y-up) is (x, y, -z_game): the figure faces +z, +x still its left. A bone's head is
the joint; its tail points at its first child (a leaf's 2 units along its parent's direction)."""
import os, sys, math
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 're'))
import struct, zlib
import yo3mdl

def argv():
    a = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else sys.argv[1:]
    o = {'game-dir': os.path.expanduser('~/.wine/drive_c/Program Files (x86)/Konami/Yu-Gi-Oh! ONLINE 3'), 'donor': '5', 'out': None}
    i = 0
    while i < len(a):
        if a[i] in ('-h', '--help'): print(__doc__); sys.exit(0)
        k = a[i].lstrip('-')
        if k not in o: sys.exit('unknown option ' + a[i])
        o[k] = a[i + 1]; i += 2
    if not o['out']: sys.exit('--out DIR is required')
    return o

def game_files(game, wanted):
    """{name: bytes} of the files of the game's .ypk archives that `wanted(name)` accepts."""
    pk = os.path.join(game, 'package')
    out = {}
    for f in sorted(os.listdir(pk)):
        if not f.endswith('.ypk'): continue
        d = open(os.path.join(pk, f), 'rb').read(); p = 0
        while p + 30 <= len(d) and d[p:p+4] == b'YO\x03\x04':
            _, _, meth, _, _, _, csz, usz, nl, el = struct.unpack_from('<HHHHHIIIHH', d, p + 4)
            n = d[p+30:p+30+nl].decode('latin1'); off = p + 30 + nl + el
            if wanted(n) and n not in out:
                raw = d[off:off+csz]; out[n] = raw if meth == 0 else zlib.decompress(raw, -15)
            p = off + csz
    return out

def read_game(game, name):
    """A file of the game's .ypk archives."""
    got = game_files(game, lambda n: n == name)
    if name not in got: raise SystemExit('the game has no ' + name)
    return got[name]

def inverse_affine(m):
    """The inverse of a 4x4 affine matrix (row vectors, translation last) by its 3x3 block's adjugate."""
    a, b, c, d, e, f, g, h, i = (m[0], m[1], m[2], m[4], m[5], m[6], m[8], m[9], m[10])
    det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)
    r = [(e * i - f * h) / det, (c * h - b * i) / det, (b * f - c * e) / det,
         (f * g - d * i) / det, (a * i - c * g) / det, (c * d - a * f) / det,
         (d * h - e * g) / det, (b * g - a * h) / det, (a * e - b * d) / det]
    t = [-(m[12] * r[0 + k] + m[13] * r[3 + k] + m[14] * r[6 + k]) for k in range(3)]
    return (r[0], r[1], r[2], 0., r[3], r[4], r[5], 0., r[6], r[7], r[8], 0., t[0], t[1], t[2], 1.)

def meshes(nd):
    for t, v in nd['items']:
        if t == 0x14: yield v
        elif t == 10: yield from meshes(v)

def skeleton_root(model):
    """The model's skeleton frame: the top frame with the hips `under` somewhere below it (`body_sk` in np000-np008 and np024,
    `jyudai02_sk`, `yohan01_sk`... in the GX bodies and the twins: one per character), or None."""
    def has(nd):
        return nd['name'] == b'under' or any(t == 10 and has(c) for t, c in nd['items'])
    return next((v for t, v in model if t == 10 and has(v) and not any(m for m in meshes(v))), None)

def face_positions(game):
    """{joint: bind position} of the face-detail joints (eyes, pupils, eyelids, brows, lips, jaw) from the avatar faces `mf001` and
    `ff000`: the inverse of their inverse bind matrices. The donor's own face weights only some of these joints (np005's has no
    `L_eye`, `L_pupil` or `mabuta_upper`), and a joint no mesh of the donor weights has no position of its own to read: the avatar
    faces are worn on the donor and skin to the same joints, so their bind pose is the joints' place (live: the eyes sit right)."""
    out = {}
    files = game_files(game, lambda n: n in ('data/avatar/mf001.mdl', 'data/avatar/ff000.mdl'))
    for n in ('data/avatar/mf001.mdl', 'data/avatar/ff000.mdl'):
        for t, v in yo3mdl.parse(files[n]):
            if t != 10: continue
            for me in meshes(v):
                for st, d in me['sub']:
                    if st == 0x46: out.setdefault(d['name'].decode(), tuple(inverse_affine(struct.unpack('<16f', d['mat']))[12:15]))
    return out

def skeleton(model, placed=None):
    """[(name, parent, bind position in game axes)]: the frames give the hierarchy (their own matrices are not the bind
    pose); a weighted joint's position is the inverse of its inverse bind matrix; a joint only the avatar faces weight takes
    theirs (`placed`, `face_positions`), an `L_` joint the donor lacks the mirror of its `R_` twin; the others (a root, a helper) take their parent's, plus their frame's offset when the
    frame has no rotation (a hair joint no mesh weights)."""
    placed = placed or {}
    ibm = {}
    for t, v in model:
        if t != 10: continue
        for me in meshes(v):
            for st, d in me['sub']:
                if st == 0x46: ibm.setdefault(d['name'].decode(), struct.unpack('<16f', d['mat']))
    out = []
    def walk(nd, parent, at):
        name = nd['name'].decode()
        twin = 'R_' + name[2:]
        if name in ibm: pos = tuple(inverse_affine(ibm[name])[12:15])
        elif name.startswith('L_') and twin in ibm:     # np005's face weights `R_eye` and not `L_eye`: the other eye mirrors it
            r = inverse_affine(ibm[twin]); pos = (-r[12], r[13], r[14])
        else: pos = placed.get(name, at)
        if name not in ibm and name not in placed and not (name.startswith('L_') and twin in ibm):
            m = [struct.unpack('<16f', v) for t, v in nd['items'] if t == 0xb]
            if m and all(abs(m[0][i] - (1.0 if i % 5 == 0 else 0.0)) < 1e-3 for i in (0, 1, 2, 4, 5, 6, 8, 9, 10)) and parent is not None and name != 'sk':
                pos = tuple(at[i] + m[0][12 + i] for i in range(3))     # an unrotated frame: its offset from the parent is in the world's axes
        if nd is not root: out.append((name, parent, pos))
        for t, c in nd['items']:
            if t == 10: walk(c, name if nd is not root else None, pos)
    root = skeleton_root(model)
    if root is not None: walk(root, None, (0.0, 0.0, 0.0))
    return out

def frame_tree(model):
    """[(name, parent, local translation in game axes)] of the model's body_sk frames, parents first."""
    out = []
    def walk(nd, parent):
        name = nd['name'].decode()
        m = [struct.unpack('<16f', v) for t, v in nd['items'] if t == 0xb]
        if nd is not root: out.append((name, parent, tuple(m[0][12:15]) if m else (0.0, 0.0, 0.0)))
        for t, c in nd['items']:
            if t == 10: walk(c, name if nd is not root else None)
    root = skeleton_root(model)
    if root is not None: walk(root, None)
    return out

def head_alias(have):
    """{'neck_face': 'face'} for a donor whose head joint is `face` (the GX bodies and the twins), else {}: the avatar master's
    joints that hang under its `neck_face` hang under the donor's head, and its `neck_face` is not a second head."""
    return {'neck_face': 'face'} if 'face' in have and 'neck_face' not in have else {}

def extra_joints(game, have):
    """The avatar master's joints the donor lacks (cape `mant_*`, skirt `skirt_*`/`group1`, collar `eri_*`, hair the donor
    has not, ...) as [(name, parent, bind position)], parents first. A joint some avatar part weights has its bind position
    from that part's inverse bind matrix (the same for every part that uses it); the others sit at their parent's position
    plus their frame's own offset (the master's joints under `upper_02`, `neck_face` and `sk` have no rotation at bind)."""
    files = game_files(game, lambda n: n.startswith('data/avatar/') and n.endswith('.mdl') and n[12:].startswith(('mmaster_a', 'mb', 'mh', 'dd')))
    master = yo3mdl.parse(files['data/avatar/mmaster_a.mdl'])
    known = {}
    for n, data in files.items():
        for t, v in yo3mdl.parse(data):
            if t != 10: continue
            for me in meshes(v):
                for st, d in me['sub']:
                    if st == 0x46: known.setdefault(d['name'].decode(), tuple(inverse_affine(struct.unpack('<16f', d['mat']))[12:15]))
    where = dict(have)
    out = []
    alias = head_alias(have)
    for name, parent, local in frame_tree(master):
        if name in have or name == 'card_single_sk' or name in alias: continue
        parent = alias.get(parent, parent)
        if name in known: pos = known[name]
        elif parent in where: pos = tuple(where[parent][i] + local[i] for i in range(3))
        else: continue
        where[name] = pos
        out.append((name, parent, pos))
    return out

def main():
    o = argv()
    import bpy, mathutils
    model = yo3mdl.parse(read_game(o['game-dir'], 'data/model/np%03d.mdl' % int(o['donor'])))
    joints = skeleton(model, face_positions(o['game-dir']))
    joints += extra_joints(o['game-dir'], {n: p for n, _, p in joints})
    print('%d joints' % len(joints))
    bl = lambda p: mathutils.Vector((p[0], p[2], p[1]))     # game (x, y, z) -> Blender (x, z, y)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.fps = 30; bpy.context.scene.render.fps_base = 1.0      # the game's animation rate
    arm = bpy.data.armatures.new('rig'); obj = bpy.data.objects.new('rig', arm)
    bpy.context.scene.collection.objects.link(obj)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.mode_set(mode='EDIT')
    kids = {}
    for n, par, p in joints: kids.setdefault(par, []).append(n)
    where = {n: bl(p) for n, _, p in joints}
    parent = {n: par for n, par, _ in joints}
    for n, par, p in joints:
        b = arm.edit_bones.new(n); b.head = where[n]
        c = kids.get(n)
        if c:
            tail = sum((where[k] for k in c), mathutils.Vector()) / len(c)
            if (tail - b.head).length < 0.5: tail = b.head + mathutils.Vector((0, 0, 1.0))
        else:
            d = (b.head - where[par]) if par else mathutils.Vector((0, 0, 1))
            tail = b.head + (d.normalized() * 2.0 if d.length > 1e-6 else mathutils.Vector((0, 0, 2.0)))
        b.tail = tail
    for n, par, _ in joints:
        if par: arm.edit_bones[n].parent = arm.edit_bones[par]
    bpy.ops.object.mode_set(mode='OBJECT')
    # Reference objects (not skinned, named REF_*): a head the size of the donor's, and the ground.
    col = bpy.data.collections.new('reference'); bpy.context.scene.collection.children.link(col)
    head = where['neck_face'] if 'neck_face' in where else where['face']
    bpy.ops.mesh.primitive_uv_sphere_add(radius=1, location=(head.x, head.y + 0.8, head.z + 7.5))
    h = bpy.context.active_object; h.name = 'REF_head'; h.scale = (7.6, 8.8, 10.2); h.display_type = 'WIRE'
    bpy.ops.mesh.primitive_plane_add(size=80, location=(0, 0, 0)); g = bpy.context.active_object; g.name = 'REF_ground'
    for ob in (h, g):
        for c in ob.users_collection: c.objects.unlink(ob)
        col.objects.link(ob)
    os.makedirs(o['out'], exist_ok=True)
    stem = os.path.join(o['out'], 'rig-np%03d' % int(o['donor']))
    bpy.ops.wm.save_as_mainfile(filepath=stem + '.blend')
    bpy.ops.export_scene.gltf(filepath=stem + '.glb', export_format='GLB', export_yup=True, export_skins=True, use_selection=False)
    print('wrote', stem + '.blend', stem + '.glb')

if __name__ == '__main__':
    main()
