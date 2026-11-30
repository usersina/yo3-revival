"""Blender's half of the see-through test (tools/models/seethrough.py runs it): each shot rendered on magenta in the game view, its
enclosed magenta found (seethrough.find_holes), and the camera's ray through each hole's middle traced in that shot's pose.

    blender --background FILE.blend --python tools/models/seethrough.blender.py -- --out DIR --shots 46@0,... [--min-px 40]

Writes DIR/blender_N.png and DIR/report.json."""
import json, os, sys
import bpy
import numpy as np
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gameview
import seethrough as st

MAGENTA = (1.0, 0.0, 1.0)


def head_centre(rig):
    """The head's middle: 4 units (at the game's size) up the head joint from its pivot."""
    pb = rig.pose.bones.get('neck_face') or rig.pose.bones.get('face')
    h, t = rig.matrix_world @ pb.head, rig.matrix_world @ pb.tail
    return h + (t - h).normalized() * 4.0 * max(rig.scale)


def pixel_ray(sc, x, y):
    cam = sc.camera
    tr, br, bl, tl = cam.data.view_frame(scene=sc)
    u, v = (x + 0.5) / sc.render.resolution_x, (y + 0.5) / sc.render.resolution_y
    p = tl.lerp(tr, u).lerp(bl.lerp(br, u), v)
    if cam.data.type == 'ORTHO':
        return cam.matrix_world @ Vector((p.x, p.y, 0.0)), (cam.matrix_world.to_3x3() @ Vector((0, 0, -1))).normalized()
    o = cam.matrix_world.translation
    return o.copy(), (cam.matrix_world @ p - o).normalized()


def magenta_mask(path, w, h):
    im = bpy.data.images.load(path, check_existing=False)
    px = np.empty(w * h * 4, dtype=np.float32); im.pixels.foreach_get(px)
    bpy.data.images.remove(im)
    px = px.reshape(h, w, 4)[::-1]          # Blender's rows run from the bottom
    bg = (px[..., 0] > 0.78) & (px[..., 1] < 0.24) & (px[..., 2] > 0.78)
    return bytearray(bg.astype(np.uint8).tobytes())


def main():
    a = sys.argv[sys.argv.index('--') + 1:]
    opt = lambda k, d=None: a[a.index(k) + 1] if k in a else d
    out, shots = opt('--out'), opt('--shots').split(',')
    min_px = int(opt('--min-px', 40))
    W, H = 1024, 768
    os.makedirs(out, exist_ok=True)
    gameview.BACKGROUND = MAGENTA
    sc = bpy.context.scene
    gameview.camera_space()
    rig = bpy.data.objects['rig']
    report = dict(npc=sc.get('yo3_npc', ''), min_px=min_px, shots=[])
    for k, shot in enumerate(shots):
        name, _, at = shot.partition('@')
        at = float(at) if at else 0.0
        label, f = gameview.view(sc, 'CUTIN', name, at if at < 1 else int(at))
        sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = W, H, 100
        sc.render.film_transparent = False
        sc.render.image_settings.file_format = 'PNG'
        path = os.path.join(out, 'blender_%d.png' % k)
        sc.render.filepath = path
        bpy.ops.render.render(write_still=True)
        holes = st.find_holes(W, H, magenta_mask(path, W, H), min_px)
        dg = bpy.context.evaluated_depsgraph_get()
        centre = head_centre(rig)
        for hole in holes:
            o, d = pixel_ray(sc, *hole['centre'])
            hit = sc.ray_cast(dg, o, d)
            hole['hits'] = 1 if hit[0] else 0
            hole['distance'] = round(st.closest_approach(tuple(o), tuple(d), tuple(centre)), 2)
        report['shots'].append(dict(shot=shot, set=int(label.split(' ', 1)[0]), name=label.split(' ', 1)[1], frame=f, holes=holes))
        print('seethrough shot', shot, len(holes), 'holes')
    gameview.view(sc, 'MODEL')
    with open(os.path.join(out, 'report.json'), 'w') as fh: json.dump(report, fh, indent=1)


main()
