"""Give the small collar its own UV density without changing any geometry."""
import bpy,bmesh,json,math
from pathlib import Path
OUT=Path(__file__).resolve().parents[2]/'logs/models/dartz-detail-study'
bpy.ops.wm.open_mainfile(filepath=str(OUT/'dartz-adapted-bind.blend'))
ob=bpy.data.objects['dartz_sf_outfit'];d=json.loads((OUT/'outfit-atlas.json').read_text())
indices=[i for i,t in enumerate(d['triangles']) if t['island'] in (19,20,35,36)]
bpy.ops.object.select_all(action='DESELECT');ob.select_set(True);bpy.context.view_layer.objects.active=ob
bpy.ops.object.mode_set(mode='EDIT');bpy.ops.mesh.select_all(action='DESELECT')
bpy.context.tool_settings.mesh_select_mode=(False,False,True)
bm=bmesh.from_edit_mesh(ob.data);bm.faces.ensure_lookup_table()
for i in indices:bm.faces[i].select_set(True)
bmesh.update_edit_mesh(ob.data)
bpy.ops.uv.smart_project(angle_limit=math.radians(66),island_margin=.025);bpy.ops.object.mode_set(mode='OBJECT')
uv=ob.data.uv_layers.active.data;triangles=[]
unchanged=max(abs(uv[j].uv[k]-t['uv'][a][k]) for p,t in zip(ob.data.polygons,d['triangles']) if t['island'] not in (19,20,35,36) for a,j in enumerate(p.loop_indices) for k in (0,1))
assert unchanged<1e-7,unchanged
for i in indices:
 t=dict(d['triangles'][i]);t['uv']=[list(uv[j].uv) for j in ob.data.polygons[i].loop_indices];triangles.append(t)
(OUT/'collar-atlas.json').write_text(json.dumps(dict(d,part='collar',name='dartz_sf_collar',size=256,triangles=triangles,polygon_indices=indices)))
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'dartz-detail-bind.blend'))
print('Dedicated collar UV:',len(indices),'triangles, 256px')
