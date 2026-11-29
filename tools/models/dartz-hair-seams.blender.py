"""Original fitted inner scalp surface closes Dartz's hair joins from all angles.

The clipped scalp follows the authorized source head under the bangs. Original
hair vertices, topology, UVs, weights, normals and texture remain untouched.
"""
import bpy,bmesh,json
from pathlib import Path
from mathutils import Vector
ROOT=Path(__file__).resolve().parents[2];SRC=ROOT/'logs/models/dartz-final-eye-corner';OUT=ROOT/'logs/models/dartz-polished';OUT.mkdir(parents=True,exist_ok=True)
def clip(poly,normal,value):
 out=[]
 for a,b in zip(poly,poly[1:]+poly[:1]):
  da=a.dot(normal)-value;db=b.dot(normal)-value;ia=da>=-1e-8;ib=db>=-1e-8
  if ia:out.append(a)
  if ia!=ib:out.append(a+(b-a)*(da/(da-db)))
 return out
# Lower edge of the inner scalp: follows the V hairline at the front and
# descends behind the locks at the temples. There are no rectangular patch ends.
line=[(2.65,164.10),(3.25,162.60),(4.21,162.40),(4.82,161.80),(6.41,159.70),(7.09,157.40),(7.65,157.45),(8.90,158.00),(10.20,158.30)]
report={'source':'dartz-final-eye-corner','scope':'continuous fitted inner scalp beneath the existing fringe','game_animation_tests':False,'hairline_world':line,'modes':{}}
for mode in ['unlit','studio']:
 bpy.ops.wm.open_mainfile(filepath=str(SRC/f'dartz-final-eye-corner-{mode}.blend'));bpy.context.preferences.filepaths.save_version=0
 ob=bpy.data.objects['dartz_sf_hair'];m=ob.data;old_faces=[list(p.vertices) for p in m.polygons];old_normals=[tuple(n.vector) for n in m.corner_normals];old_uv=[tuple(v.uv) for v in m.uv_layers.active.data];old_v=len(m.vertices)
 bm=bmesh.new();bm.from_mesh(m);uv_layer=bm.loops.layers.uv.active;deform=bm.verts.layers.deform.active
 im=bpy.data.images.new('dartz-hair-inner.png',width=128,height=128);pixels=[]
 for y in range(128):
  t=y/127;pixels.extend([(65*(1-t)+95*t)/255,(106*(1-t)+144*t)/255,(128*(1-t)+162*t)/255,1]*128)
 im.pixels=pixels;im.filepath_raw=str(OUT/'dartz-hair-inner.png');im.file_format='PNG';im.save();im.pack()
 mat=bpy.data.materials.new('hairDartzInner')
 if mat.node_tree is None:mat.use_nodes=True
 nodes=mat.node_tree.nodes;nodes.clear();tex=nodes.new('ShaderNodeTexImage');tex.image=im;shader=nodes.new('ShaderNodeEmission' if mode=='unlit' else 'ShaderNodeBsdfPrincipled');output=nodes.new('ShaderNodeOutputMaterial');mat.node_tree.links.new(tex.outputs['Color'],shader.inputs['Color' if mode=='unlit' else 'Base Color']);mat.node_tree.links.new(shader.outputs[0],output.inputs['Surface'])
 if mode=='studio':shader.inputs['Roughness'].default_value=1
 m.materials.append(mat);slot=len(m.materials)-1;face=bpy.data.objects['dartz_sf_face'];cache={}
 for sign in [-1,1]:
  offset=Vector((sign*.16,-.12,.04))
  for (xa,za),(xb,zb) in zip(line,line[1:]):
   slope=(zb-za)/(xb-xa);intercept=za-slope*xa
   for poly in face.data.polygons:
    points=[face.matrix_world@face.data.vertices[i].co for i in poly.vertices]
    for normal,value in [(Vector((sign,0,0)),xa),(Vector((-sign,0,0)),-xb),(Vector((-slope*sign,0,1)),intercept),(Vector((0,0,-1)),-166.0)]:
     points=clip(points,normal,value) if points else []
    if len(points)<3:continue
    verts=[]
    for p in points:
     co=ob.matrix_world.inverted()@(p+offset);key=tuple(round(c,6) for c in co)
     if key not in cache:
      v=bm.verts.new(co);v[deform][ob.vertex_groups['neck_face'].index]=1;cache[key]=v
     verts.append(cache[key])
    verts=list(dict.fromkeys(verts))
    for i in range(1,len(verts)-1):
     vs=[verts[0],verts[i],verts[i+1]]
     if (vs[1].co-vs[0].co).cross(vs[2].co-vs[0].co).length<1e-8:continue
     try:f=bm.faces.new(vs)
     except ValueError:continue
     f.material_index=slot;f.smooth=True
     for loop in f.loops:
      p=ob.matrix_world@loop.vert.co;loop[uv_layer].uv=((p.x+10)/20,(p.z-155)/11)
 bm.to_mesh(m);bm.free();m.update()
 assert [list(p.vertices) for p in m.polygons[:len(old_faces)]]==old_faces
 assert [tuple(v.uv) for v in m.uv_layers.active.data[:len(old_uv)]]==old_uv
 m.normals_split_custom_set(old_normals+[tuple(n.vector) for n in m.corner_normals[len(old_normals):]])
 report['modes'][mode]={'old_vertices':old_v,'added_vertices':len(m.vertices)-old_v,'old_triangles':len(old_faces),'added_triangles':len(m.polygons)-len(old_faces),'moved_hidden_rim_vertices':[],'original_uvs_weights_vertices_face_topology':'exactly retained as prefix','original_corner_normals':'restored exactly','inner_cap_vertices_shared_at_clipped_seams':True}
 bpy.ops.wm.save_as_mainfile(filepath=str(OUT/f'geometry-{mode}.blend'))
(OUT/'hair-seam-changes.json').write_text(json.dumps(report,indent=2));print('PASS: continuous fitted inner scalp saved separately; original hair untouched.')
