#!/usr/bin/env python3
"""Checks a Blender .glb against what the game and our converter need, before it is converted: one PASS, WARN or FAIL line per
rule, each with how to fix it. Exit status 1 when anything FAILs (`--strict`: or WARNs).

    python3 tools/models/part_check.py PART.glb [--rig RIG.glb] [--donor N] [--kind hair|outfit|cape|accessory|disk] [--scale 1.0]
                                       [--item] [--standalone] [--game-dir DIR] [--json] [--strict]

The rules (docs/custom-npcs.md, "Checking a part"):
  structure   at least one skinned mesh (REF_* and unskinned meshes are not exported)
  bones       every weighted vertex group is a bone of the rig (the donor's, made from your game files), none moved, or a new bone
              of your own that hangs from a rig bone (wings, a tail)
  animation   the file's actions: `all`, a game animation set's name or number; their frames at 30 a second, the joints they move
  weights     at most 4 influences a vertex, sums near 1, every vertex weighted
  textures    PNG, a power of two up to 1024 each way (above 256 warns), one per material
  polygons    triangles against the game's own parts of that kind and the format's 21,845 a mesh
  fit         the part's size against the picker camera (animation set 46) at --scale: nothing cut off, the head in frame
  winding     faces counter-clockwise seen from outside (the game culls back faces)
  uvs         inside 0-1
  materials   the game picks a material's kind by its name's prefix (hair, body, accessory, ddisk, flesh, eye, glass)
  under       the joints the game classifies a body by (`--standalone`: a part that is the whole body must weight one)
  motion      each weighted joint's keys: the donor's, the avatar master's, or none (a rigid piece)
  item        (`--item`) the rules of a player item: file stems, the head joint, hair painted white for the client's colour

`--donor N` (0-24, default 5) checks against that body's rig (`logs/models/rig/rig-npNNN.glb`, made by `task models:rig -- --donor N`),
its picker camera and its animation sets' names. `--kind` is guessed from the materials and joints. `--game-dir` (or $YO3_GAME_DIR) lets the motion rule count the keys the
game has; without the game it says what it could not check."""
import difflib, json, math, os, re, struct, sys
import modelkit as mk

# The picker's camera for np005 (animation set 46: position, target, field of view 0.715 x 0.6) and its view's shape: the
# 3D view takes the render target's size, 1024x768 (docs/client-internals.md "The 3D camera"). A taller figure's keys are
# taken out from the feet by its scale (`figure::scale_cameras`).
PICKER = dict(eye=(58.482, 136.398, -184.819), target=(0.0, 132.476, -18.272), fov=0.715045 * 0.6, aspect=4 / 3)


def project(p, scale=1.0, cam=PICKER):
    """Where a game-axes point of a figure of height `scale` falls in the picker's picture: (x, y) in 0-1 (y down), depth."""
    k = max(scale, 1.0)
    eye = [c * k for c in cam['eye']]; tgt = [c * k for c in cam['target']]
    f = [tgt[i] - eye[i] for i in range(3)]; n = math.sqrt(sum(c * c for c in f)); f = [c / n for c in f]
    r = [f[2], 0.0, -f[0]]; n = math.hypot(r[0], r[2]); r = [r[0] / n, 0.0, r[2] / n]          # cross((0,1,0), f)
    u = [f[1] * r[2] - f[2] * r[1], f[2] * r[0] - f[0] * r[2], f[0] * r[1] - f[1] * r[0]]
    d = [p[i] * scale - eye[i] for i in range(3)]
    z = sum(f[i] * d[i] for i in range(3))
    t = math.tan(cam['fov'] / 2)
    x = 0.5 + sum(r[i] * d[i] for i in range(3)) / z / t / 2 / cam['aspect']
    y = 0.5 - sum(u[i] * d[i] for i in range(3)) / z / t / 2
    return x, y, z


class Report:
    def __init__(self, name):
        self.name, self.rows = name, []

    def add(self, level, rule, text, fix=None):
        self.rows.append(dict(level=level, rule=rule, text=text, fix=fix))

    def count(self, level):
        return sum(r['level'] == level for r in self.rows)

    @property
    def failed(self):
        return self.count('FAIL') > 0

    def render(self):
        out = ['%s: %d checks, %d FAIL, %d WARN' % (self.name, len(self.rows), self.count('FAIL'), self.count('WARN'))]
        for r in self.rows:
            out.append('%-4s  %-9s %s' % (r['level'], r['rule'], r['text']))
            if r['fix'] and r['level'] != 'PASS':
                out.append('      fix: ' + r['fix'])
        return '\n'.join(out)


_INFO = {}

def donor_info(game, donor=5):
    """What the check needs of a donor body's own file: `joints` (its skeleton's names), `sets` ([(name, last frame)] of its 53
    animation sets) and `camera` (the picker's `eye`, `target`, `fov`, from set 46's first camera keys; np005's when it has none).
    None when the game's file cannot be read."""
    if (game, donor) not in _INFO:
        try:
            import yo3mdl
            ex = mk.load('export_rig', 'export-rig.py')
            top = yo3mdl.parse(ex.read_game(game, 'data/model/np%03d.mdl' % donor))
            sets = [a for t, a in top if t == 0x28]
            last = lambda a: max([struct.unpack_from('<H', k)[0] for it in a['items'] if it[0] == 0x29 for kt, ks in it[2] if kt != 9 for k in ks] or [1])
            cam = dict(PICKER)
            keys = {kt: ks[0] for it in sets[46]['items'] if it[0] == 0x32 for kt, ks in it[1]}
            if len(keys) == 3:
                cam.update(eye=struct.unpack_from('<3f', keys[0], 2), target=struct.unpack_from('<3f', keys[1], 2), fov=struct.unpack_from('<f', keys[2], 2)[0] * 0.6)
            _INFO[(game, donor)] = dict(joints={n for n, _, _ in ex.skeleton(top)}, sets=[(a['name'].decode(), last(a)) for a in sets], camera=cam)
        except (OSError, KeyError, ValueError, IndexError, struct.error, SystemExit):
            _INFO[(game, donor)] = None
    return _INFO[(game, donor)]


def motion_table(game, donor=5):
    """{joint: (donor sets keyed, master sets keyed)}: how many of the 53 animation sets of the donor (np005 unless `donor`) and
    of the avatar master (`mmaster_a`) move each joint (a rotation or position track with two or more keys). Cached in
    logs/models/motion.json (motion-npNNN.json for another donor)."""
    cache = os.path.join(mk.WORK, 'motion.json' if donor == 5 else 'motion-np%03d.json' % donor)
    stamp = max(os.path.getmtime(os.path.join(game, 'package', f)) for f in os.listdir(os.path.join(game, 'package')) if f.endswith('.ypk'))
    try:
        c = json.load(open(cache))
        if c.get('stamp') == stamp: return {k: tuple(v) for k, v in c['joints'].items()}
    except (OSError, ValueError):
        pass
    import yo3mdl
    ex = mk.load('export_rig', 'export-rig.py')
    files = ex.game_files(game, lambda n: n in ('data/model/np%03d.mdl' % donor, 'data/avatar/mmaster_a.mdl'))
    out = {}
    for slot, name in enumerate(('data/model/np%03d.mdl' % donor, 'data/avatar/mmaster_a.mdl')):
        for t, a in yo3mdl.parse(files[name]):
            if t != 40: continue
            for it in a['items']:
                if it[0] == 50: continue
                joint, tracks = it[1].decode(), it[2]
                if any(kind in (0, 2) and any(k[2:] != keys[0][2:] for k in keys[1:]) for kind, keys in tracks):
                    out.setdefault(joint, [0, 0])[slot] += 1
    os.makedirs(mk.WORK, exist_ok=True)
    json.dump(dict(stamp=stamp, joints=out), open(cache, 'w'))
    return {k: tuple(v) for k, v in out.items()}


def read_meshes(g):
    """The skinned, non-REF mesh primitives of a glb: dicts with name, positions (game axes), uvs, joints, weights, triangles,
    the joint names of the skin, the material (name, png bytes or None, error)."""
    j = g.j
    nodes = j['nodes']
    out = []
    for node in nodes:
        if 'mesh' not in node or 'skin' not in node or node.get('name', '').startswith('REF_'): continue
        names = [nodes[k].get('name', 'joint%d' % k) for k in j['skins'][node['skin']]['joints']]
        for prim in j['meshes'][node['mesh']]['primitives']:
            at = prim['attributes']
            if 'POSITION' not in at: continue
            mat = j['materials'][prim['material']] if 'material' in prim else {}
            png = None
            ti = mat.get('pbrMetallicRoughness', {}).get('baseColorTexture')
            if ti is not None:
                img = j['images'][j['textures'][ti['index']]['source']]
                png = g.view(img['bufferView']) if 'bufferView' in img else None
            idx = [r[0] for r in g.accessor(prim['indices'])] if 'indices' in prim else list(range(g.j['accessors'][at['POSITION']]['count']))
            out.append(dict(name=node.get('name', '?'), pos=[(x, y, -z) for x, y, z in g.accessor(at['POSITION'])],
                            uv=g.accessor(at['TEXCOORD_0']) if 'TEXCOORD_0' in at else None,
                            joints=g.accessor(at['JOINTS_0']) if 'JOINTS_0' in at else None,
                            weights=g.accessor(at['WEIGHTS_0']) if 'WEIGHTS_0' in at else None,
                            more='JOINTS_1' in at, skin=names, tris=[tuple(idx[k:k + 3]) for k in range(0, len(idx) - 2, 3)],
                            material=mat.get('name', ''), png=png, has_tex=ti is not None))
    return out


def signed_volume(pos, tris):
    """The volume the triangles enclose (game axes, so a closed outward-wound-in-glTF mesh is negative) and whether the surface is closed."""
    vol, edges = 0.0, {}
    key = lambda p: tuple(round(c, 4) for c in p)
    for a, b, c in tris:
        pa, pb, pc = pos[a], pos[b], pos[c]
        vol += (pa[0] * (pb[1] * pc[2] - pb[2] * pc[1]) - pa[1] * (pb[0] * pc[2] - pb[2] * pc[0]) + pa[2] * (pb[0] * pc[1] - pb[1] * pc[0])) / 6
        for u, v in ((a, b), (b, c), (c, a)):
            e = tuple(sorted((key(pos[u]), key(pos[v]))))
            edges[e] = edges.get(e, 0) + 1
    return vol, all(n == 2 for n in edges.values())


def check_glb(data, name='part', rig=None, kind=None, scale=1.0, game=None, item=False, standalone=False, donor_joints=None, donor=5):
    """A Report of the rules above for the .glb bytes. `rig` is `rig_joints()` of the rig (None: the bone rule cannot run); `donor`
    the body it was made for (the picker camera, the set names and the motion are that body's)."""
    info = donor_info(game, donor) if game else None
    R = Report(name)
    conv = mk.converter()
    try:
        g = conv.Glb(data)
        meshes = read_meshes(g)
    except (ValueError, KeyError, struct.error) as e:
        R.add('FAIL', 'structure', 'not a readable .glb (%s)' % e, 'export glTF 2.0 Binary (.glb) from Blender, with Skinning on')
        return R
    if not meshes:
        R.add('FAIL', 'structure', 'no skinned mesh in the file',
              'parent the mesh to the armature with an Armature modifier, select it with the armature and export with "Selected Objects" and Skinning on; meshes named REF_* are skipped on purpose')
        return R
    tri_total = sum(len(m['tris']) for m in meshes)
    R.add('PASS', 'structure', '%d mesh%s (%s), %d triangles' % (len(meshes), '' if len(meshes) == 1 else 'es',
          ', '.join(sorted({m['name'] for m in meshes})), tri_total))

    # bones ---------------------------------------------------------------------------------------------------------
    new = set()
    weighted = {}
    for m in meshes:
        if m['joints'] is None or m['weights'] is None: continue
        for jv, wv in zip(m['joints'], m['weights']):
            for k in range(4):
                if wv[k] > 0: weighted[m['skin'][jv[k]]] = weighted.get(m['skin'][jv[k]], 0) + 1
    if not weighted:
        R.add('FAIL', 'bones', 'no vertex has a weight', 'give every vertex a vertex group named for a bone of the rig (Weights > Assign Automatic from Bones, then clean up)')
    elif rig is None:
        R.add('WARN', 'bones', '%d weighted joints, not compared with the rig (none found)' % len(weighted), 'run `task models:rig` (Blender and the game needed) or pass --rig rig-np005.glb')
    else:
        nodes = g.j['nodes']
        parent_of = {c: i for i, n in enumerate(nodes) for c in n.get('children', [])}
        node_named = {n.get('name'): i for i, n in enumerate(nodes)}
        joint_nodes = {k for sk in g.j.get('skins', []) for k in sk['joints']}
        pos = conv.world_positions(g.j)
        at = {n: (pos[i][0], pos[i][1], -pos[i][2]) for n, i in node_named.items() if n}
        try:
            new = conv.new_bones(set(weighted), rig, rig, {n: at[n] for n in weighted if n in at}, nodes, parent_of, node_named, joint_nodes)
        except ValueError as e:
            R.add('FAIL', 'bones', str(e), "a bone of your own must hang from a rig bone (`upper_02`, `under`...) and have a name the rig does not use; rig bones may not be moved or renamed (a rig made before the cape, skirt and collar joints existed lacks them: remake it with `task models:rig`; the mesh's vertex groups must be named for bones)")
        else:
            moved = []
            for j in sorted(set(weighted) - new):
                if j in at:
                    d = max(abs(a - b) for a, b in zip(rig[j], at[j]))
                    if d > 0.75: moved.append((j, d))
            if moved:
                R.add('FAIL', 'bones', 'bone%s moved from the rig: %s' % ('s' if len(moved) > 1 else '', ', '.join('%s (%.1f units)' % m for m in moved)),
                      'undo the move: only weights matter, the rig stays as `task models:rig` made it (apply no transforms to the armature, never edit bones)')
            else:
                have = len(weighted) - len(new)
                mine = '%d new bone%s of your own, each hanging from a rig bone: %s' % (len(new), '' if len(new) == 1 else 's', ', '.join(sorted(new)))
                R.add('PASS', 'bones', ('all %d weighted joints are bones of the rig, in place' % have if have else '') + (', and ' if have and new else '') + (mine if new else ''))

    # weights -------------------------------------------------------------------------------------------------------
    if any(m['more'] for m in meshes):
        R.add('FAIL', 'weights', 'more than 4 influences a vertex (the file has JOINTS_1)', 'Weights > Limit Total to 4 in Weight Paint mode, then Normalize All; export again')
    unweighted = sum(1 for m in meshes if m['weights'] for w in m['weights'] if sum(w) <= 0) + sum(1 for m in meshes if m['weights'] is None for _ in m['pos'])
    off = [abs(sum(w) - 1) for m in meshes if m['weights'] for w in m['weights'] if sum(w) > 0]
    if unweighted:
        R.add('FAIL', 'weights', '%d vertices have no weight (they would stay where the bind pose puts them, or the conversion stops)' % unweighted,
              'in Weight Paint mode use Weights > Normalize All, and assign every stray vertex a group (select by Select > Select All by Trait > Ungrouped Vertices)')
    elif off and max(off) > 0.05:
        R.add('WARN', 'weights', '%d vertices have weights summing to more or less than 1 (worst %.2f); the converter renormalises them, which can change the bend' % (sum(o > 0.05 for o in off), 1 + max(off)),
              'Weights > Normalize All before exporting')
    elif not any(m['more'] for m in meshes):
        R.add('PASS', 'weights', 'at most 4 influences, sums within 5%, every vertex weighted')

    # textures ------------------------------------------------------------------------------------------------------
    seen = set()
    for m in meshes:
        key = (m['material'], m['png'] is None, len(m['png'] or b''))
        if key in seen: continue
        seen.add(key)
        label = 'material %r' % m['material']
        if not m['has_tex'] or m['png'] is None:
            R.add('WARN', 'textures', '%s has no embedded base-colour image: the part would show untextured' % label,
                  'in the material wire an Image Texture into Principled BSDF > Base Color (a flat colour is not exported), export images as PNG')
            continue
        try:
            w, h = conv.png_size(m['png'])
        except ValueError as e:
            R.add('FAIL', 'textures', '%s: %s' % (label, e), 'export with Images set to PNG/Auto and an image with an alpha channel only where needed')
            continue
        if w > conv.MAX_TEXTURE or h > conv.MAX_TEXTURE or w & (w - 1) or h & (h - 1):
            R.add('FAIL', 'textures', '%s is %dx%d: a power of two up to %d each way is the most the converter takes (untested above)' % (label, w, h, conv.MAX_TEXTURE),
                  'Image > Resize (Scale) to 256x256 (or 512, 128...), keeping the UVs')
        elif w > 256 or h > 256:
            R.add('WARN', 'textures', '%s is %dx%d PNG: the game takes it (a face, hair and glasses were checked live at 512 and 1024) but the game\'s own parts are 256 or less, '
                  'and at 1024x768 an NPC shows no more than 256 of it (the client filters it down: a one-pixel stripe pattern came out a flat grey) while it costs 4 to 16 times the memory' % (label, w, h),
                  'keep 256 unless the part is drawn large (a cape across the screen) or the game runs at a higher resolution')
        else:
            R.add('PASS', 'textures', '%s is %dx%d PNG' % (label, w, h))

    # kind and polygons ---------------------------------------------------------------------------------------------
    guess = mk.part_kind([m['material'] for m in meshes], list(weighted))
    if all(JANKEN.match(m['name']) for m in meshes): guess = 'hands'    # the six janken hands: their own part
    kind = kind or guess
    if kind is None:
        R.add('WARN', 'materials', 'cannot tell what kind of part this is (no hair, body, accessory, ddisk material name)', 'name the material starting with `hair`, `body`, `accessory` or `ddisk`')
    for mname in sorted({m['material'] for m in meshes}):
        base = mname.lower().replace('alpha_', '').replace('add_', '')
        if not base.startswith(mk.MATERIAL_KINDS):
            R.add('WARN', 'materials', 'material %r does not start with one of %s: the game picks the material kind by that prefix' % (mname, ', '.join(mk.MATERIAL_KINDS)),
                  'rename it, e.g. `hair_main`, `body_coat`, `accessory_hat`; `ALPHA_` in front blends')
    if len({m['material'] for m in meshes}) > 2:
        R.add('WARN', 'materials', '%d materials: each is a mesh and a texture the game loads' % len({m['material'] for m in meshes}), 'merge materials and textures into one atlas where you can (hair and clothes need one each)')
    elif kind:
        R.add('PASS', 'materials', 'kind %s from the materials (%s)' % (kind, ', '.join(sorted({m['material'] for m in meshes}))))
    worst = max(len(m['tris']) for m in meshes)
    if worst > mk.MAX_TRIANGLES_PER_MESH:
        R.add('FAIL', 'polygons', 'a mesh has %d triangles: the format takes at most %d a mesh (u16 corners, unshared)' % (worst, mk.MAX_TRIANGLES_PER_MESH), 'decimate or split it into two meshes with their own materials')
    elif kind in mk.GAME_TRIANGLES:
        pre, lo, mid, hi = mk.GAME_TRIANGLES[kind]
        if tri_total > hi:
            R.add('WARN', 'polygons', '%d triangles; the game\'s biggest %s (%s) has %d' % (tri_total, kind, pre, hi), 'Decimate (collapse, ratio 0.5) or retopologise; the client draws every figure in a duel in software-friendly budgets')
        else:
            R.add('PASS', 'polygons', '%d triangles (the game\'s %s: %d to %d, typically %d)' % (tri_total, kind, lo, hi, mid))
    else:
        R.add('PASS', 'polygons', '%d triangles' % tri_total)

    # fit -----------------------------------------------------------------------------------------------------------
    allp = [p for m in meshes for p in m['pos']]
    lo = [min(p[i] for p in allp) for i in range(3)]; hi = [max(p[i] for p in allp) for i in range(3)]
    size = 'x %.0f..%.0f, y %.0f..%.0f, z %.0f..%.0f' % (lo[0], hi[0], lo[1], hi[1], lo[2], hi[2])
    if not (all(math.isfinite(c) for c in lo + hi)):
        R.add('FAIL', 'fit', 'a vertex position is not a number', 'check the mesh for NaN transforms (Object > Apply > All Transforms)')
    elif kind == 'disk':
        R.add('PASS', 'fit', 'size %s (a disk rides the arm joints; the check is the preview)' % size)
    else:
        pr = [project(p, scale, info['camera'] if info else PICKER) for p in allp]
        if min(p[2] for p in pr) < 1:
            R.add('WARN', 'fit', 'size %s: part of it is behind the picker camera' % size, 'the units are the game\'s (a figure is 172 tall, feet at y 0): check the scale of the armature (Apply All Transforms) and that you are in the rig\'s units')
        else:
            top, left, right = min(p[1] for p in pr), min(p[0] for p in pr), max(p[0] for p in pr)
            msg = 'size %s; in the picker at scale %.2f its highest point is %.0f%% of the frame\'s height from the top edge (negative: outside), %.0f%%..%.0f%% across' % (size, scale, top * 100, left * 100, right * 100)
            tall = hi[1] > 250 or lo[1] < -30
            if tall:
                R.add('FAIL', 'fit', msg + '; a figure is 172 units tall, feet at y 0, so this is out of scale', 'scale the armature and meshes together to the rig\'s size (the REF_body in the starter file is the reference), then Apply All Transforms')
            elif kind in ('hair', 'accessory', 'outfit') and top < -0.05:
                R.add('FAIL', 'fit', msg + ': cut off at the top of the picker', 'make the part shorter, or give the figure a lower scale (the picker camera follows a figure above 1.0, not one below)')
            elif kind in ('hair', 'accessory') and top < 0.02:
                R.add('WARN', 'fit', msg + ': at the top edge', 'the real picker shows this frame (assumed 4:3); trim a little height or use scale=0.97')
            else:
                R.add('PASS', 'fit', msg)

    # winding and uvs -----------------------------------------------------------------------------------------------
    bad_wind, degenerate = [], 0
    for m in meshes:
        pos, tris = m['pos'], m['tris']
        # `pos` is in the game's axes (z mirrored): a triangle counter-clockwise in glTF is clockwise here, outward faces have
        # a negative signed volume and a normal (by the left-hand rule of the game's order) that points inward.
        for a, b, c in tris:
            u = [pos[b][i] - pos[a][i] for i in range(3)]; v = [pos[c][i] - pos[a][i] for i in range(3)]
            if sum(x * x for x in (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])) < 1e-9: degenerate += 1
        vol, closed = signed_volume(pos, tris)
        if closed and vol > 0:
            bad_wind.append('%s (closed, volume %+.0f)' % (m['name'], vol))
        elif not closed and tris:
            cx = [sum(p[i] for p in pos) / len(pos) for i in range(3)]
            out = 0
            for a, b, c in tris:
                u = [pos[b][i] - pos[a][i] for i in range(3)]; v = [pos[c][i] - pos[a][i] for i in range(3)]
                n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
                mid = [(pos[a][i] + pos[b][i] + pos[c][i]) / 3 - cx[i] for i in range(3)]
                # game order is clockwise from outside: the (right-hand) cross product points inward
                out += sum(n[i] * mid[i] for i in range(3)) < 0
            if out < len(tris) * 0.3 and m['name'].lower().find('cape') < 0 and kind != 'cape':
                bad_wind.append('%s (open shell, only %d%% of faces point away from its middle)' % (m['name'], 100 * out // len(tris)))
    if bad_wind:
        R.add('FAIL', 'winding', 'faces point inward: ' + '; '.join(bad_wind), 'in Edit mode select all, Mesh > Normals > Recalculate Outside (Shift+N); check with Overlays > Face Orientation (blue is outside)')
    else:
        R.add('PASS', 'winding', 'faces point outward%s' % ('' if not degenerate else ' (%d zero-area triangles: Mesh > Clean Up > Degenerate Dissolve)' % degenerate))
    nouv = [m['name'] for m in meshes if m['uv'] is None]
    if nouv:
        R.add('FAIL', 'uvs', 'no UV map on %s' % ', '.join(nouv), 'Mesh > UV Unwrap (Smart UV Project) and paint the texture on it')
    else:
        outside = sum(1 for m in meshes for u, v in m['uv'] if not (-0.002 <= u <= 1.002 and -0.002 <= v <= 1.002))
        if any(not (math.isfinite(u) and math.isfinite(v)) for m in meshes for u, v in m['uv']):
            R.add('FAIL', 'uvs', 'a UV is not a number', 'unwrap again')
        elif outside:
            R.add('WARN', 'uvs', '%d of %d corners have UVs outside 0-1 (the game\'s addressing past the edge is untested)' % (outside, sum(len(m['uv']) for m in meshes)), 'in the UV editor move islands inside the square (UVs > Pack Islands)')
        else:
            R.add('PASS', 'uvs', 'all UVs inside 0-1')

    # under rule and motion -----------------------------------------------------------------------------------------
    cls = [j for j in mk.CLASSIFY if j in weighted]
    if cls:
        R.add('PASS', 'under', 'weights on %s: the game can classify a body by them' % ', '.join(cls))
    elif standalone:
        R.add('FAIL', 'under', 'none of %s carries a weight: the game drops every animation of a body like that' % ', '.join(mk.CLASSIFY), 'weight at least the hips to `under` (a part worn on a donor does not need this)')
    else:
        R.add('PASS', 'under', 'none of the five classification joints is weighted; fine for a part (the donor\'s body brings `under`)')
    motion = None
    if game:
        try: motion = motion_table(game, donor)
        except (OSError, KeyError, ValueError, SystemExit) as e: R.add('WARN', 'motion', 'could not read the game\'s keys (%s)' % e)
    keyed, still = [], []
    for j in sorted(weighted):
        if motion is None: break
        if j in new: continue                       # a bone of the designer's own: the animation rule below
        extra = (j in mk.MASTER_ONLY or j.startswith(mk.MASTER_ONLY_PREFIX)) and not (info and j in info['joints'])
        d, mst = motion.get(j, (0, 0))
        n = mst if extra else d
        (keyed if n else still).append((j, n, extra))
    props = [x for x in still if x[0].startswith(('disc_', 'disk_'))]
    still = [x for x in still if x not in props]
    if props:
        R.add('PASS', 'motion', '%s: a prop joint the arm carries (no keys of its own, it follows its parent)' % ', '.join(j for j, _, _ in props))
    if keyed:
        R.add('PASS', 'motion', '%d joint%s move: %s' % (len(keyed), '' if len(keyed) == 1 else 's', ', '.join('%s %d/53%s' % (j, n, ' (master)' if x else '') for j, n, x in keyed)))
    if still:
        R.add('WARN', 'motion', '%d joint%s no keys of its own in any animation set, so %s rigid on %s parent: %s' % (len(still), ' has' if len(still) == 1 else 's have', 'it stays' if len(still) == 1 else 'they stay', 'its' if len(still) == 1 else 'their', ', '.join(j for j, _, _ in still)),
              'fine for cloth the game never animates (part of a cape); weight those vertices to a joint that moves if the piece should follow the body')
    body_rules(R, meshes, kind)
    animation_rules(R, g, rig, new, info)
    if motion is None and weighted:
        miss = sorted(j for j in weighted if (j in mk.MASTER_ONLY or j.startswith(mk.MASTER_ONLY_PREFIX)) and j not in new)
        R.add('PASS' if not miss else 'WARN', 'motion', 'joints the donor lacks: %s (their keys come from the avatar master; give --game-dir to count them)' % (', '.join(miss) if miss else 'none'),
              None if not miss else 'run with the game folder to see how many sets key each')
    if item:
        item_rules(R, meshes, kind, weighted)
    return R


# The faults a mesh made outside the starter brings (Dartz, 2026-11-29: a Sketchfab model, weighted by transfer), each seen
# live: docs/3d/character-file.md, "The character file". Game axes: x out along the left arm, y up.
JANKEN = re.compile(r'^opt1[1-6]_(goo|choki|par)_[LR]$')   # the game's janken hands (gltf-to-mdl.py JANKEN)
FACE_DETAIL = ('L_eye', 'R_eye', 'mabuta_upper', 'mabuta_lower', 'mayu_inner', 'mayu_outer', 'ago', 'matuge', 'mejiri')
WRIST_X = 64.5        # the game's wrist joint; its janken hands reach about 15 past it
HAND_PAST = 2.0       # an outfit vertex this far past the wrist is a hand or a glove
FINGERS_PAST = 7.0    # this far, fingers: the figure would show two hands
ARM_REGION = (16.0, 126.0)   # |x| past this and above this height is the shoulder's top and the arm


def body_rules(R, meshes, kind):
    """Rules for a face and an outfit that keep them whole when the animations move them."""
    def weighted_to(m, names):
        """Indices of `m`'s vertices with a weight on a joint in `names`."""
        if m['joints'] is None or m['weights'] is None: return []
        return [i for i, (jv, wv) in enumerate(zip(m['joints'], m['weights'])) if any(wv[k] > 0.01 and m['skin'][jv[k]] in names for k in range(4))]
    if kind == 'face':
        moving = sum(len(weighted_to(m, FACE_DETAIL)) for m in meshes)
        if moving:
            R.add('WARN', 'face', '%d vertices of the face follow the eye, lid, brow or jaw joints: the animations turn the eyes in 33 sets and blink '
                  'in 7, and on eyes painted on the skin that drags the paint into slits (live 2026-11-29)' % moving,
                  'with the eyes painted on, put the whole face on `neck_face` (the `face` helper, tools/models/helpers.blender.py; the expression textures give '
                  'the expressions). Keep the weights only for eyes and lids modelled as pieces of their own, as the game\'s faces are')
        else:
            R.add('PASS', 'face', 'the face moves with the head (expressions from its textures)')
    if kind not in ('outfit', 'cape'): return
    reach = [abs(p[0]) - WRIST_X for m in meshes for p in m['pos'] if p[1] > ARM_REGION[1]]
    far = max(reach) if reach else 0.0
    if far > FINGERS_PAST:
        R.add('FAIL', 'hands', 'the outfit reaches %.0f units past the wrist (x = +-%.1f): it has hands, and the game\'s own hand meshes '
              '(fist, scissors, open) show beside them in every cut-in' % (far, WRIST_X),
              'end the sleeves at the wrist, closed (or the `wrists` helper, tools/models/helpers.blender.py), and model the six janken '
              'hands in the `hands` collection (docs/3d/character-file.md, "The character file")')
    elif far > HAND_PAST:
        R.add('WARN', 'hands', 'the sleeves reach %.1f units past the wrist (x = +-%.1f): the janken hands come out of the cuff there' % (far, WRIST_X),
              'fine for a wide cuff; a narrow one hides the hand\'s base: end it at the wrist')
    else:
        R.add('PASS', 'hands', 'the sleeves end at the wrist; the game\'s janken hands are the hands')
    held = 0
    for m in meshes:
        for i in weighted_to(m, ('neck', 'neck_face', 'face')):
            x, y, _ = m['pos'][i]
            if abs(x) > ARM_REGION[0] and y > ARM_REGION[1]: held += 1
    if held:
        R.add('WARN', 'arms', '%d vertices of the shoulders\' top or the arms follow the neck or head: a raised arm leaves them behind and '
              'stretches the sleeve into a tube (live 2026-11-29)' % held,
              'weight the shoulders and arms as the game does (the `arms` helper, tools/models/helpers.blender.py: shoulder and shoulder_exp to 18 units out, '
              'arm_01 to the elbow, arm_02 to the wrist)')


def animation_rules(R, g, rig, new, info):
    """The part's own animations (docs/3d/pieces.md, "Bones and animation of your own"): the actions of the file, by the
    set they are for, and what each moves. `new` are the weighted new bones, `info` the donor's (`donor_info`) or None."""
    conv = mk.converter()
    if not g.j.get('animations') and not new: return
    try:
        anims, notes, ignored = conv.part_animations(g, rig)
    except (ValueError, KeyError, IndexError, struct.error) as e:
        R.add('WARN', 'animation', 'could not read the file\'s animations (%s)' % e, 'export with Animation on (Actions), the armature selected with the meshes'); return
    if not anims:
        if new:
            R.add('PASS', 'animation', '%d new bone%s, no animation: rigid on %s parent (add an action named `all`, or for a set, to move %s)' % (len(new), '' if len(new) == 1 else 's', 'its' if len(new) == 1 else 'their', 'it' if len(new) == 1 else 'them'))
        elif g.j.get('animations') and not ignored:
            R.add('WARN', 'animation', 'the file has actions but they move no new bone and no cape, skirt, collar or hair joint', 'key the new bones you added (the pose, not the rest pose), or a rig bone `mant*`, `skirt*`, `eri_*`, `hair*`')
    names = [n for n, _ in info['sets']] if info else None
    lengths = dict(info['sets']) if info else {}
    for n in notes: R.add('WARN', 'animation', n, 'set the scene to 30 fps (Output properties > Frame Rate) before keying: one Blender frame is one game frame')
    for name in sorted(anims):
        joints = anims[name]
        frames = [f for tracks in joints.values() for _, ks in tracks for f, _ in ks]
        span = '%d..%d' % (min(frames), max(frames))
        low = name.lower()
        if low == 'all':
            period = max(frames) - min(frames)
            line = 'all: a loop of %d frames (%s) over every set, %d joint%s: %s' % (period, span, len(joints), '' if len(joints) == 1 else 's', ', '.join(sorted(joints)))
            R.add('PASS', 'animation', line)
            idle = lengths.get('posture_00a') or (info and dict(info['sets']).get(names[46]) if info else None)
            if period and info and (idle - 1) % period:
                R.add('WARN', 'animation', 'the loop is %d frames and the picker\'s idle (%s, %d frames) is not a multiple of it: the loop jumps when the idle repeats' % (period, names[46], idle - 1),
                      'make the loop %s frames (a divisor of %d)' % (' or '.join(str(d) for d in range(10, idle) if (idle - 1) % d == 0 and d >= 10)[:40], idle - 1))
            continue
        if low.isdigit():
            ok = int(low) < 53
            where = ' (%s)' % names[int(low)] if ok and names else ''
        else:
            where = ''
            stem = lambda n: n[:-1] if len(n) > 1 and n[-1].isalpha() and (n[-2].isdigit() or n[-2] == '_') else n     # the donors end some set names with another letter
            if low.endswith('*'):                   # a prefix of the stems: `summon_*`, `summon_0*`
                hit = [n for n in names or [] if len(low) > 1 and stem(n.lower()).startswith(low[:-1])]
                ok, where = names is None or bool(hit), ' (%d set%s)' % (len(hit), '' if len(hit) == 1 else 's')
            else:
                ok = names is None or stem(low) in [stem(n.lower()) for n in names]
        if not ok:
            near = difflib.get_close_matches(low, [n.lower() for n in names or []], n=3, cutoff=0.5)
            R.add('WARN', 'animation', 'action %r is not the name or number of one of the 53 sets%s: no set takes it' % (name, '; did you mean ' + ' or '.join(near) if near else ''),
                  'name it for a set (`summon_00c`, `attack_00d`...) or its number 0-52, or `all`; `part_preview` lists the names')
        else:
            R.add('PASS', 'animation', '%s%s: frames %s, %d joint%s: %s' % (name, where, span, len(joints), '' if len(joints) == 1 else 's', ', '.join(sorted(joints))))
    if ignored:
        R.add('WARN', 'animation', 'actions move the rig bone%s %s: the donor\'s own keys move those, so these tracks are left out' % ('' if len(ignored) == 1 else 's', ', '.join(ignored[:8]) + ('...' if len(ignored) > 8 else '')),
              'key only your new bones (and the rig\'s cape, skirt, collar and hair joints); delete the other bones\' keys from the action')


def item_rules(R, meshes, kind, weighted):
    """The rules of a player item (docs/avatar-items.md): the file stems, the head joint, hair painted white."""
    if kind in ('hair', 'accessory') and 'neck_face' in weighted and 'face' not in weighted:
        R.add('PASS', 'item', 'the head joint is `neck_face`; the install renames it to `face` as the game\'s own hair and glasses weight it')
    if kind == 'hair':
        for m in meshes:
            if not m['png']: continue
            try: w, h, px = mk.read_png(m['png'])
            except (ValueError, Exception) as e:
                R.add('WARN', 'item', 'could not read the hair texture to test its colour (%s)' % e); continue
            vis = [p for p in px if p[3] > 127] or px
            luma = sum(0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2] for p in vis) / len(vis) / 255
            sat = sum((max(p[:3]) - min(p[:3])) / max(max(p[:3]), 1) for p in vis) / len(vis)
            if sat > 0.25 or luma < 0.55:
                R.add('WARN', 'item', 'hair texture is %s (mean brightness %.0f%%, saturation %.0f%%): the client multiplies a hair texture by the player\'s Hair Colour, so a coloured or dark one ends dull or black' % ('coloured' if sat > 0.25 else 'dark', luma * 100, sat * 100),
                      'paint hair near white with grey shading (the game\'s own are one light orange picture) so the colour bars tint it; a fixed colour for an NPC is better as a figure `~RRGGBB` tint')
            else:
                R.add('PASS', 'item', 'hair texture is light and neutral (brightness %.0f%%, saturation %.0f%%): the player\'s Hair Colour tints it' % (luma * 100, sat * 100))
    if kind == 'accessory':
        for m in meshes:
            if m['png']:
                try: w, h = mk.converter().png_size(m['png'])
                except ValueError: continue
                if w > 64 or h > 64:
                    R.add('WARN', 'item', 'accessory texture %dx%d: the game\'s accessories use 8x8 to 32x32' % (w, h), 'shrink it: larger works but costs memory per avatar in a duel')


def main(argv):
    if not argv or argv[0] in ('-h', '--help'):
        print(__doc__); return 0 if argv else 2
    opts = {'--rig': None, '--kind': None, '--scale': '1.0', '--game-dir': None, '--donor': '5'}
    flags, files, i = set(), [], 0
    while i < len(argv):
        if argv[i] in opts: opts[argv[i]] = argv[i + 1]; i += 2
        elif argv[i] in ('--json', '--strict', '--item', '--standalone'): flags.add(argv[i]); i += 1
        elif argv[i].startswith('--'): print('unknown option', argv[i], file=sys.stderr); return 2
        else: files.append(argv[i]); i += 1
    if len(files) != 1:
        print('one .glb file, please'); return 2
    donor = int(opts['--donor'])
    rigp = mk.find_rig(opts['--rig'], donor)
    rig = mk.rig_joints(rigp) if rigp else None
    with open(files[0], 'rb') as f:
        rep = check_glb(f.read(), os.path.basename(files[0]), rig, opts['--kind'], float(opts['--scale']), mk.game_dir(opts['--game-dir']),
                        '--item' in flags, '--standalone' in flags, donor=donor)
    print(json.dumps(rep.rows, indent=1) if '--json' in flags else rep.render())
    return 1 if rep.failed or ('--strict' in flags and rep.count('WARN')) else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
