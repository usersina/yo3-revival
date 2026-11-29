"""Helpers a designer runs on a character file (a .blend made on the starter), by choice, one step at a time: each changes the
file the way the game needs, and the designer looks at the result in Blender and keeps it or not. `task models:character`
never runs them: it only checks the file (tools/models/charspec.py) and names the step that fixes a failed rule.

    blender --background FILE.blend --python tools/models/helpers.blender.py -- --do STEP[,STEP...] [--save | --out NEW.blend]
    (inside Blender: the starter's `yo3_helpers.py` text, with its STEPS line set, Text > Run Script; then save)

`--save` writes FILE.blend in place (Blender keeps the old one as FILE.blend1), `--out` a new file; inside Blender nothing is
saved until you save. The steps, each from a fault seen live (docs/designer-guide.md, "The character file"):

* **wire**: a material whose look is on Emission (an unlit review set-up) gets that picture on Principled BSDF > Base Color,
  the one the exporter writes.
* **armline** (`outfit`, with `disk` and `cape`): each slice of the arms moved onto the game's arm line (140 high, 1.5 deep),
  faded in over the shoulder: the janken hands sit on that line, and a sagging sleeve came round them off-centre.
* **wrists** (`outfit`): the game's bodies have no hands: its six janken hand meshes are shown and hidden at the wrists frame by
  frame, and the cards in hand are placed for them. Each arm is cut with a straight plane at the wrist (x = +-`--wrist`, 65 by
  default; the joint is at 64.5), everything beyond goes, and each sleeve's opening is closed with a cap in its own cloth (open,
  the hollow inside showed around the hand).
* **arms** (`outfit`): the shoulders and arms weighted as the game weights its own body: the shoulder by its T-shirt's (mb001:
  the spine, `shoulder` and `shoulder_exp` to about 18 units out, the arm's joint past it, the chest's side under the arm on
  the spine), the upper arm on `arm_01` to the elbow (37.5), the forearm and cuff on `arm_02`, nothing on the hand. Weights a
  model brought (the neck on the shoulder's top, the hand from mid-forearm) stretched a raised arm into a tube.
* **face** (`face`): a painted face on `neck_face` alone: the animations turn the eyes and blink the lids, and the painted eyes
  were dragged into slits. Its expressions come from its expression pictures.
* **hands** (`hands`): the doll's six janken hands (crates/yo3-data/assets/parts/doll.mdl: shaped and sized as the game's, ours),
  named as the game's, each rigid on its hand joint, painted in the face's skin tones (`--skin LIT,SHADE` as RRGGBB to choose
  them): a start to keep or reshape. Replaces what the collection held.
"""
import json, os, sys
import bpy, bmesh
from mathutils import Vector
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
sys.path[:0] = [HERE, os.path.join(ROOT, 'tools', 're')]
import charspec

argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
STEPS_ALL = ('wire', 'armline', 'wrists', 'arms', 'face', 'hands')
def arg(name, default=None):
    return argv[argv.index(name) + 1] if name in argv else default

WRIST = float(arg('--wrist', '65'))
# The game's arm, Blender axes in game units (x out along the arm, z up): the joints' line is 141.3 high, 2.1 deep.
ARM_LINE = 139.8           # the height of np005's sleeves' centre (the doll's arms were moved there)
ELBOW, ELBOW_BLEND = 37.5, 4.0
# How the game weights a shoulder: its own T-shirt (mb001, the default avatar's), per 3 units out from the middle, the mean
# weight on each joint along the top of the shoulder and under it (`_exp` is `L_shoulder_exp`, a joint the animations move
# to keep the shoulder's shape). The arm's joint takes over only from about 18 units out; under the arm the chest's side
# stays on the spine. The same table as tools/models/doll.blender.py's.
SHOULDER = {  # |x| (a bin's middle): (top, under)
    7.5: ({'upper_02': 0.90, 'shoulder': 0.10}, {'upper_02': 0.80, 'shoulder': 0.20}),
    10.5: ({'shoulder': 0.57, '_exp': 0.27, 'upper_02': 0.16}, {'upper_02': 0.84, 'shoulder': 0.16}),
    13.5: ({'_exp': 0.58, 'shoulder': 0.42}, {'upper_02': 0.50, 'shoulder': 0.44, 'upper_01': 0.06}),
    16.5: ({'_exp': 0.57, 'shoulder': 0.39, 'arm_01': 0.04}, {'arm_01': 0.54, 'shoulder': 0.28, '_exp': 0.18}),
    19.5: ({'arm_01': 0.92, '_exp': 0.08}, {'arm_01': 0.92, '_exp': 0.08}),
    22.5: ({'arm_01': 1.0}, {'arm_01': 1.0}),
}
SHOULDER_TOP = 152.0   # above this (the collar, the neck) a model's own weights stay
SHOULDER_FROM = 126.0  # below this the body is the chest's side and belly: no arm or shoulder weight
LIMB = ('shoulder', 'shoulder_exp', 'arm_01', 'arm_02', 'hand')
FACE_HEAD = 'neck_face'


def smooth(x, a, b):
    t = min(max((x - a) / (b - a), 0.0), 1.0)
    return t * t * (3 - 2 * t)


def meshes(collection):
    col = bpy.data.collections.get(collection)
    return [o for o in (col.all_objects if col else []) if o.type == 'MESH']


def wire_materials():
    """Puts each material's Emission picture on Base Color (the exporter writes Base Color only)."""
    done = []
    for m in bpy.data.materials:
        if not m.node_tree: continue
        nt = m.node_tree
        outs = [n for n in nt.nodes if n.type == 'OUTPUT_MATERIAL' and n.is_active_output]
        if not outs or not outs[0].inputs['Surface'].links: continue
        surf = outs[0].inputs['Surface'].links[0].from_node
        if surf.type != 'EMISSION': continue
        sock = surf.inputs['Color']
        src = sock.links[0].from_node if sock.links else None
        if src is None or src.type != 'TEX_IMAGE': continue
        bsdf = next((n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED'), None) or nt.nodes.new('ShaderNodeBsdfPrincipled')
        for l in list(bsdf.inputs['Base Color'].links): nt.links.remove(l)
        nt.links.new(src.outputs['Color'], bsdf.inputs['Base Color'])
        nt.nodes.remove(surf)
        nt.links.new(bsdf.outputs['BSDF'], outs[0].inputs['Surface'])
        if src.image and not src.image.packed_file: src.image.pack()
        done.append(m.name)
    return done


def cut_hands(obj):
    """Cuts both arms with a straight plane at +-WRIST and deletes what lies beyond (a clean ring, where deleting vertices
    by their weight left half the hand's faces and the cuff's)."""
    before = len(obj.data.polygons)
    mw = obj.matrix_world
    bm = bmesh.new(); bm.from_mesh(obj.data)
    for sign in (1, -1):
        # in the object's own space: the plane x = sign*WRIST in the world
        co = mw.inverted() @ Vector((sign * WRIST, 0, 0))
        no = (mw.inverted().to_3x3() @ Vector((sign, 0, 0))).normalized()
        geom = bm.verts[:] + bm.edges[:] + bm.faces[:]
        bmesh.ops.bisect_plane(bm, geom=geom, dist=1e-4, plane_co=co, plane_no=no, clear_outer=True)
    caps = cap_cuffs(bm, mw)
    bm.to_mesh(obj.data); bm.free(); obj.data.update()
    return before - len(obj.data.polygons) + caps


def cap_cuffs(bm, mw):
    """Closes each opening the cut left: a flat cap across the sleeve's end, in the fabric next to it (one texel of the
    sleeve's cloth), facing out along the arm. Left open, the cut showed the sleeve's hollow inside and the gap
    between its outer cloth and its lining around the hand (live 2026-11-29). Returns the number of caps."""
    # every open loop at a sleeve's end (charspec.open_ends, the check's own rule): the cut's rings, with any opening the model
    # already had there (a hand's base, a cuff's lining) that joins them, filled whole
    bm.verts.index_update()
    open_edges = {(e.verts[0].index, e.verts[1].index): e for e in bm.edges if e.is_boundary}
    pos = {v.index: (lambda p: (p.x, p.z, p.y))(mw @ v.co) for v in bm.verts}
    edges = [open_edges[k] for loop in charspec.open_ends(list(open_edges), pos.__getitem__) for k in loop]
    if not edges: return 0
    new = bmesh.ops.holes_fill(bm, edges=edges, sides=0)['faces']
    uv = bm.loops.layers.uv.active
    # One cloth for every cap of a sleeve: the texel at the outer ring (its largest cap). The ring's UVs span the atlas, and
    # stretched across a cap they painted it with noise; an opening inside the sleeve (a hand's base) took skin.
    cloth = {}
    for f in sorted(new, key=lambda f: -f.calc_area()):
        side = 1 if (mw @ f.calc_center_median()).x > 0 else -1
        old = [l for v in f.verts for l in v.link_loops if l.face not in new]
        if side not in cloth and old:
            cloth[side] = (old[0].face.material_index, old[0][uv].uv.copy() if uv else None)
    for f in new:
        side = 1 if (mw @ f.calc_center_median()).x > 0 else -1
        if side in cloth:
            f.material_index, at = cloth[side]
            if uv and at is not None:
                for l in f.loops: l[uv].uv = at
        f.normal_update()
        sign = 1 if (mw @ f.calc_center_median()).x > 0 else -1
        if (mw.to_3x3() @ f.normal).x * sign < 0: f.normal_flip()
    return len(new)


def arm_weights(obj):
    """Replaces the weights of the shoulders and arms with the game's ([`SHOULDER`], then `arm_01`/`arm_02` along the arm)."""
    mw = obj.matrix_world
    changed = 0
    xs = sorted(SHOULDER)
    def row(ax, k):
        ax = min(max(ax, xs[0]), xs[-1])
        for a, b in zip(xs, xs[1:]):
            if a <= ax <= b:
                t = (ax - a) / (b - a)
                ra, rb = SHOULDER[a][k], SHOULDER[b][k]
                return {j: ra.get(j, 0.0) * (1 - t) + rb.get(j, 0.0) * t for j in set(ra) | set(rb)}
    for side, sign in (('L', 1), ('R', -1)):
        names = {'upper_02': 'upper_02', 'upper_01': 'upper_01', 'shoulder': f'{side}_shoulder', '_exp': f'{side}_shoulder_exp',
                 'arm_01': f'{side}_arm_01', 'arm_02': f'{side}_arm_02'}
        for n in names.values():
            if n not in obj.vertex_groups: obj.vertex_groups.new(name=n)
        limb = {obj.vertex_groups[f'{side}_{j}'].index for j in LIMB if f'{side}_{j}' in obj.vertex_groups}
        for v in obj.data.vertices:
            p = mw @ v.co
            ax = p.x * sign
            if ax <= xs[0] - 1.5: continue
            own = {obj.vertex_groups[g.group].name: g.weight for g in v.groups if g.weight > 0}
            if p.z < SHOULDER_FROM:
                # the chest's side and the belly (a coat's skirt): no arm or shoulder weight
                if not any(obj.vertex_groups[n].index in limb for n in own): continue
                want = {n: w for n, w in own.items() if obj.vertex_groups[n].index not in limb}
                if not want: continue
            elif p.z > SHOULDER_TOP and ax < xs[-1]:
                continue
            elif ax <= xs[-1]:
                t = smooth(p.z, ARM_LINE - 4.0, ARM_LINE + 1.0)  # 0 under the arm, 1 on top
                top, under = row(ax, 0), row(ax, 1)
                want = {names[j]: top.get(j, 0.0) * t + under.get(j, 0.0) * (1 - t) for j in set(top) | set(under)}
                blend = smooth(ax, xs[0] - 1.5, xs[0] + 1.5)  # from the body's own weights into the table's
                want = {n: own.get(n, 0.0) * (1 - blend) + want.get(n, 0.0) * blend for n in set(own) | set(want)}
            else:
                e = smooth(ax, ELBOW - ELBOW_BLEND, ELBOW + ELBOW_BLEND)
                want = {names['arm_01']: 1 - e, names['arm_02']: e}
            total = sum(want.values())
            if total <= 0: continue
            for g in list(v.groups):
                obj.vertex_groups[g.group].remove([v.index])
            for n, w in want.items():
                if w / total >= 0.01:
                    obj.vertex_groups[n].add([v.index], w / total, 'REPLACE')
            changed += 1
    return changed


def head_only(obj):
    """Every vertex of a painted face on the head joint alone."""
    moved = sum(1 for v in obj.data.vertices if any(obj.vertex_groups[g.group].name != FACE_HEAD and g.weight > 0 for g in v.groups))
    for g in [g for g in obj.vertex_groups if g.name != FACE_HEAD]:
        obj.vertex_groups.remove(g)
    head = obj.vertex_groups.get(FACE_HEAD) or obj.vertex_groups.new(name=FACE_HEAD)
    head.add([v.index for v in obj.data.vertices], 1.0, 'REPLACE')
    return moved


ARM_FROM = (4.0, 22.0)      # |x| over which the arm's move fades in: the whole shoulder takes it, gradually
ARM_FADE = (112.0, 136.0)   # and the height over which it does (a narrow band left a step on the shoulder and a dent down the side)


def arm_line():
    """Moves each slice of the outfit's arms onto the game's arm line (charspec.ARM_LINE), faded in over the shoulder; the
    disk and the cape take the same move, so what the forearm carries stays on it. Returns the largest move."""
    outfit = meshes('outfit')
    if not outfit: return 0.0
    game = lambda v: (v.x, v.z, v.y)
    pts = [game(o.matrix_world @ v.co) for o in outfit for v in o.data.vertices]
    slices = charspec.arm_slices(pts)
    moves = {x: (charspec.ARM_LINE[0] - h, charspec.ARM_LINE[1] - d) for x, (h, d) in slices.items()}
    def move(x):
        side = sorted(k for k in moves if (k > 0) == (x > 0))
        if not side: return (0.0, 0.0)
        ax = min(max(x, side[0]), side[-1]) if x > 0 else max(min(x, side[-1]), side[0])
        for a, b in zip(side, side[1:]):
            if a <= ax <= b:
                t = (ax - a) / (b - a)
                return tuple(moves[a][k] * (1 - t) + moves[b][k] * t for k in range(2))
        return moves[side[0]] if abs(ax - side[0]) < abs(ax - side[-1]) else moves[side[-1]]
    worst = 0.0
    for o in outfit + meshes('disk') + meshes('cape'):
        mw, inv = o.matrix_world, o.matrix_world.inverted()
        for v in o.data.vertices:
            p = mw @ v.co
            w = smooth(abs(p.x), *ARM_FROM) * smooth(p.z, *ARM_FADE)
            if w <= 0: continue
            dz, dy = move(p.x)
            v.co = inv @ Vector((p.x, p.y + w * dy, p.z + w * dz))
            worst = max(worst, w * (dz * dz + dy * dy) ** 0.5)
        o.data.update()
    return worst


def skin_from_face():
    """(lit, shade) of the face's Base Color picture, or of `--skin LIT,SHADE`."""
    if arg('--skin'):
        lit, shade = arg('--skin').split(',')
        rgb = lambda h: tuple(int(h.lstrip('#')[i:i + 2], 16) for i in (0, 2, 4))
        return rgb(lit), rgb(shade)
    import numpy as np
    for o in meshes('face'):
        for m in o.data.materials:
            bsdf = next((n for n in (m.node_tree.nodes if m and m.node_tree else []) if n.type == 'BSDF_PRINCIPLED'), None)
            links = bsdf.inputs['Base Color'].links if bsdf else []
            if links and links[0].from_node.type == 'TEX_IMAGE' and links[0].from_node.image:
                im = links[0].from_node.image
                px = (np.array(im.pixels[:]).reshape(-1, 4)[:, :3] * 255 + 0.5).astype(np.uint8)
                colours, counts = np.unique(px, axis=0, return_counts=True)
                return charspec.skin_tones({tuple(int(v) for v in c): int(n) for c, n in zip(colours, counts)})
    raise SystemExit('hands: no face with a Base Color picture to take the skin tones from (run `wire` first, or give --skin LIT,SHADE)')


def make_hands():
    """The doll's six janken hands into the `hands` collection, painted in the face's skin tones."""
    import struct, numpy as np
    import yo3mdl
    parts = os.path.join(ROOT, 'crates', 'yo3-data', 'assets', 'parts')
    model = yo3mdl.parse(open(os.path.join(parts, 'doll.mdl'), 'rb').read())
    textures = {v[0]: v[1]['textures'][0].decode().rsplit('\\', 1)[-1] for t, v in model if t == 2 and v[1]['textures']}
    lit, shade = skin_from_face()
    ramp = np.array(charspec.skin_ramp(lit, shade), dtype=np.float32) / 255
    rig = bpy.data.objects['rig']
    col = bpy.data.collections.get('hands') or bpy.data.collections.new('hands')
    if col.name not in bpy.context.scene.collection.children: bpy.context.scene.collection.children.link(col)
    for o in list(col.objects): bpy.data.objects.remove(o)
    images, made = {}, []
    def image(file):
        if file not in images:
            im = bpy.data.images.load(os.path.join(parts, file), check_existing=False)
            px = np.array(im.pixels[:], dtype=np.float32).reshape(-1, 4)
            grey = (px[:, :3].max(1) - px[:, :3].min(1)) < 16 / 255
            level = np.clip((px[:, 0] * 255 + 0.5).astype(int), 0, 255)
            px[grey, :3] = ramp[level[grey]]
            im.pixels[:] = px.ravel()
            im.name = 'hands_' + file[:-4]; im.pack()
            images[file] = im
        return images[file]
    materials = {}
    def material(tex):
        """One material a picture (the fist's, the scissors', the open hand's), shared by the left and right hand."""
        if tex not in materials:
            mat = bpy.data.materials.new('body_hands_' + tex[:-4] if tex else 'body_hands')
            if bpy.app.version < (5, 0, 0): mat.use_nodes = True
            bsdf = next(n for n in mat.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
            if tex:
                node = mat.node_tree.nodes.new('ShaderNodeTexImage'); node.image = image(tex); node.interpolation = 'Closest'
                mat.node_tree.links.new(node.outputs['Color'], bsdf.inputs['Base Color'])
            materials[tex] = mat
        return materials[tex]
    def walk(nd, under):
        here = nd['name'].decode() if nd['name'].decode() in charspec.HANDS else under
        for t, v in nd['items']:
            if t == 10: walk(v, here)
            elif t == 0x14 and here: made.append((here, v))
    for t, v in model:
        if t == 10: walk(v, None)
    for name, me in made:
        pos = struct.unpack('<%df' % (len(me['pos']) // 4), me['pos'])
        uvs = next((struct.unpack('<%df' % (len(d) // 4), d) for st, d in me['sub'] if st == 0x16), None)
        mats = next((d['mats'] for st, d in me['sub'] if st in (0x18, 0x1a)), [])
        bm = bmesh.new(); uvl = bm.loops.layers.uv.new('UVMap')
        at = 0
        for size in me['face_sizes']:
            vs = [bm.verts.new((pos[(at + k) * 3], pos[(at + k) * 3 + 2], pos[(at + k) * 3 + 1])) for k in range(size)]
            try:
                f = bm.faces.new(vs)
                if uvs:
                    for k, l in enumerate(f.loops): l[uvl].uv = (uvs[(at + k) * 2], 1 - uvs[(at + k) * 2 + 1])
            except ValueError:
                pass
            at += size
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
        bm.normal_update()
        mid = sum((v.co for v in bm.verts), Vector()) / max(len(bm.verts), 1)
        if sum(1 for f in bm.faces if f.normal.dot(f.calc_center_median() - mid) > 0) < len(bm.faces) / 2:
            for f in bm.faces: f.normal_flip()
        mesh = bpy.data.meshes.new(name); bm.to_mesh(mesh); bm.free()
        tex = textures.get(mats[0][1]) if mats else None
        mesh.materials.append(material(tex))
        obj = bpy.data.objects.new(name, mesh)
        col.objects.link(obj)
        obj.parent = rig
        obj.modifiers.new('rig', 'ARMATURE').object = rig
        g = obj.vertex_groups.new(name=charspec.HANDS[name] + '_hand')
        g.add([v.index for v in mesh.vertices], 1.0, 'REPLACE')
    return len(made), lit, shade


def main():
    if '-h' in argv or '--help' in argv or not arg('--do'):
        print(__doc__); return
    steps = [x.strip() for x in arg('--do').split(',') if x.strip()]
    bad = [x for x in steps if x not in STEPS_ALL]
    if bad: raise SystemExit('unknown step %s (the steps: %s)' % (', '.join(bad), ', '.join(STEPS_ALL)))
    for step in STEPS_ALL:
        if step not in steps: continue
        if step == 'wire':
            print('wire: materials with their picture now on Base Color:', ', '.join(wire_materials()) or 'none needed')
        elif step == 'armline':
            print('armline: the arms moved onto the game\'s arm line (%g high, %g deep), %.1f units at most' % (charspec.ARM_LINE + (arm_line(),)))
        elif step == 'wrists':
            for o in meshes('outfit'):
                print('wrists: %s: %d faces cut and capped at x = +-%g' % (o.name, cut_hands(o), WRIST))
        elif step == 'arms':
            for o in meshes('outfit'):
                print('arms: %s: %d shoulder and arm vertices weighted as the game\'s' % (o.name, arm_weights(o)))
        elif step == 'face':
            for o in meshes('face'):
                print('face: %s: %d vertices taken off the eye, lid, brow, lip and jaw joints' % (o.name, head_only(o)))
        elif step == 'hands':
            n, lit, shade = make_hands()
            print('hands: %d janken hands from the doll in the hands collection, lit #%02X%02X%02X, shade #%02X%02X%02X' % ((n,) + lit + shade))
    if arg('--out') or '--save' in argv:
        path = os.path.abspath(arg('--out')) if arg('--out') else bpy.data.filepath
        bpy.ops.wm.save_as_mainfile(filepath=path)
        print('saved', path)
    elif bpy.app.background:
        print('not saved (give --save or --out)')


main()
