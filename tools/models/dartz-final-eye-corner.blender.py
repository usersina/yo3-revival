"""Save a separate packed eye-only Dartz candidate and static review renders."""
import json
import shutil
from pathlib import Path

import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / 'logs/models/dartz-eye-edge-finish'
OUT = ROOT / 'logs/models/dartz-final-eye-corner'
OUT.mkdir(parents=True, exist_ok=True)
for f in SRC.glob('*.png'):
    if ('albedo' in f.name or 'baked' in f.name) and '-raw' not in f.name and not f.name.startswith('dartz_sf_face-'):
        shutil.copy2(f, OUT/f.name)
for name in ['face-atlas.json', 'markup-measurements.json', 'ATTRIBUTION.txt']:
    shutil.copy2(SRC/name, OUT/name)

def geometry_snapshot():
    result = {}
    for ob in bpy.data.objects:
        if ob.type != 'MESH' or not ob.name.startswith('dartz_'): continue
        m = ob.data
        result[ob.name] = {
            'vertices':[list(v.co) for v in m.vertices],
            'polygons':[list(p.vertices) for p in m.polygons],
            'material_indices':[p.material_index for p in m.polygons],
            'normals':[list(n.vector) for n in m.corner_normals],
            'uv_layers':{u.name:[list(v.uv) for v in u.data] for u in m.uv_layers},
            'weights':[[(ob.vertex_groups[g.group].name,g.weight) for g in v.groups] for v in m.vertices],
            'matrix':[list(row) for row in ob.matrix_world]
        }
    return result

report = {'offline_only':True, 'game_duel_animation_install_tests_run':False, 'modes':{}}
for mode in ['studio', 'unlit']:
    bpy.ops.wm.open_mainfile(filepath=str(SRC/f'dartz-eye-edge-finish-{mode}.blend'))
    bpy.context.preferences.filepaths.save_version = 0
    before = geometry_snapshot()
    face = bpy.data.objects['dartz_sf_face']
    mat = face.data.materials[0]
    output = next(n for n in mat.node_tree.nodes if n.type=='OUTPUT_MATERIAL')
    shader = output.inputs['Surface'].links[0].from_node
    image_input = shader.inputs['Base Color' if mode=='studio' else 'Color']
    tex = image_input.links[0].from_node
    tex.image = bpy.data.images.load(str(OUT/f"dartz_sf_face-{'albedo' if mode=='studio' else 'baked'}.png"),check_existing=False)
    tex.image.pack()
    assert before == geometry_snapshot()
    report['modes'][mode] = {'all_dartz_geometry_normals_uv_weights_transforms':'exactly preserved'}
    # Make external path fallbacks point to the self-contained review directory.
    for im in bpy.data.images:
        local = OUT/Path(im.filepath).name
        if local.is_file(): im.filepath = str(local)
    path = OUT/f'dartz-final-eye-corner-{mode}.blend'
    if mode=='unlit':
        scene = bpy.context.scene
        scene.cycles.samples = 8
        cam = scene.camera
        for name, location, target, scale in [
            ('face-front',(0,-170,158),(0,-2,157.5),32),
            ('face-quarter',(60,-170,160),(0,-2,157.5),32),
            ('eyes',(0,-170,157.5),(0,-2,157.5),18),
            ('face-profile',(145,-75,160),(0,-2,157.5),32),
            ('bust',(65,-185,148),(0,-1,139),78)
        ]:
            cam.location = location
            cam.rotation_euler = (Vector(target)-cam.location).to_track_quat('-Z','Y').to_euler()
            cam.data.ortho_scale = scale
            scene.render.filepath = str(OUT/f'after-{name}.png')
            bpy.ops.render.render(write_still=True)
        cam.location = (0,-170,158)
        cam.rotation_euler = (Vector((0,-2,157.5))-cam.location).to_track_quat('-Z','Y').to_euler()
        cam.data.ortho_scale = 32
    bpy.ops.wm.save_as_mainfile(filepath=str(path))
(OUT/'build-audit.json').write_text(json.dumps(report,indent=2))
print('PASS: saved separate eye-only revision; all Dartz geometry exactly preserved.')
