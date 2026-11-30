"""Reads a character file (a .blend made on the starter) for tools/models/charspec.py: a summary of its scene properties, images and
part meshes, and the check of the rules on it. Inside Blender (the starter's `yo3_check.py` text: Text > Run Script) it prints the
check to the system console and in a pop-up; headless:

    blender --background FILE.blend --python tools/models/charfile.blender.py -- [--json SUMMARY.json] [--images DIR]

`--json` writes the summary, `--images DIR` saves the face's expression pictures (face_smile... in the file) there as PNG.
Without options it prints the check. The exit status is 1 when a rule fails."""
import json, os, sys
import bpy

HERE = os.path.dirname(os.path.abspath(__file__))   # run by path: blender --python, or the starter's loader (runpy)
sys.path.insert(0, HERE)
import importlib
import charspec
importlib.reload(charspec)


def game(v):
    """Blender's (x, y, z) as the game's axes (x, up, forward)."""
    return [v[0], v[2], v[1]]


def wired(m, node_type, socket):
    """Whether material `m` has an Image Texture with an image linked into `socket` of a node of `node_type`, on the active output's path."""
    if not m.node_tree: return False
    for n in m.node_tree.nodes:
        if n.type == node_type and socket in n.inputs:
            for l in n.inputs[socket].links:
                if l.from_node.type == 'TEX_IMAGE' and l.from_node.image:
                    out = next((x for x in m.node_tree.nodes if x.type == 'OUTPUT_MATERIAL' and x.is_active_output), None)
                    return bool(out and out.inputs['Surface'].links and out.inputs['Surface'].links[0].from_node == n)
    return False


def summary():
    s = {'scene': {k: (v if isinstance(v, (int, float, str)) else str(v)) for k, v in bpy.context.scene.items() if k.startswith('yo3_')},
         'images': [{'name': im.name, 'size': list(im.size)} for im in bpy.data.images if im.users or im.use_fake_user],
         'objects': []}
    rig = bpy.data.objects.get('rig')
    for o in bpy.data.objects:
        col = next((c.name for c in o.users_collection), None)
        d = {'name': o.name, 'type': o.type, 'collection': col,
             'props': {k: (v if isinstance(v, (int, float, str)) else str(v)) for k, v in o.items() if k.startswith('yo3_')}}
        if o.type == 'MESH':
            mw = o.matrix_world
            pts = [game(mw @ v.co) for v in o.data.vertices]
            d['materials'] = [m.name if m else None for m in o.data.materials]
            d['groups'] = sorted({o.vertex_groups[g.group].name for v in o.data.vertices for g in v.groups if g.weight > 0})
            d['armature'] = bool(rig) and any(m.type == 'ARMATURE' and m.object == rig for m in o.modifiers)
            d['uv'] = bool(o.data.uv_layers)
            d['base_image'] = all(wired(m, 'BSDF_PRINCIPLED', 'Base Color') for m in o.data.materials if m) and any(o.data.materials)
            d['emission_image'] = any(wired(m, 'EMISSION', 'Color') for m in o.data.materials if m)
            d['box'] = [[min(p[i] for p in pts) for i in range(3)], [max(p[i] for p in pts) for i in range(3)]] if pts else [[0] * 3, [0] * 3]
            d['reach'] = max([abs(p[0]) for p in pts if p[1] > charspec.ARM_FROM_Y] or [0.0])
            # the sleeves' ends: edges of one face only, out at the wrist
            use = {}
            for poly in o.data.polygons:
                for k in poly.edge_keys: use[k] = use.get(k, 0) + 1
            d['open_cuffs'] = sum(len(l) for l in charspec.open_ends([k for k, n in use.items() if n == 1], lambda i: pts[i]))
            # the shoulders' top and the arms held by the neck or head; which arm and shoulder joints carry weight
            names = {g.index: g.name for g in o.vertex_groups}
            head = ('neck', 'neck_face', 'face')
            d['arm_on_neck'] = sum(1 for v, p in zip(o.data.vertices, pts) if abs(p[0]) > charspec.ARM_REGION_X and p[1] > charspec.ARM_FROM_Y
                                   and any(names[g.group] in head and g.weight > 0.01 for g in v.groups))
            d['nose_ahead'] = charspec.nose_ahead(pts) if col == 'face' else None
            d['arm_slices'] = {str(k): v for k, v in charspec.arm_slices(pts).items()} if col == 'outfit' else {}
            d['arm_joints'] = any(n.endswith(('_arm_01', '_arm_02')) for n in d['groups'])
            d['shoulder_joints'] = any(n.endswith(('_shoulder', '_shoulder_exp')) for n in d['groups'])
        s['objects'].append(d)
    return s


def save_images(folder):
    """The expression pictures as PNG files named face_smile.png...; returns {expression: path}."""
    os.makedirs(folder, exist_ok=True)
    out = {}
    for k, name in charspec.expressions(summary()).items():
        im = bpy.data.images[name]
        path = os.path.join(folder, 'face_%s.png' % k)
        copy = im.copy(); copy.filepath_raw = path; copy.file_format = 'PNG'
        try:
            copy.save()
        finally:
            bpy.data.images.remove(copy)
        out[k] = path
    return out


def main():
    a = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    if '-h' in a or '--help' in a:
        print(__doc__); return 0
    import gameview
    with gameview.designed():       # the design, not the view: a rig at the Picker's height failed the sleeves' rules
        s = summary()
    if '--json' in a:
        with open(a[a.index('--json') + 1], 'w') as f: json.dump(s, f, indent=1)
    if '--images' in a:
        for k, p in save_images(a[a.index('--images') + 1]).items(): print('image', k, p)
    rows = charspec.validate(s)
    text = charspec.render(rows)
    print(text)
    if not bpy.app.background:
        lines = text.splitlines()
        def draw(menu, _):
            for l in lines: menu.layout.label(text=l)
        bpy.context.window_manager.popup_menu(draw, title='yo3 character check', icon='ERROR' if any(r[0] == 'FAIL' for r in rows) else 'CHECKMARK')
    return 1 if any(r[0] == 'FAIL' for r in rows) else 0


status = main()
if bpy.app.background and status: sys.exit(status)
