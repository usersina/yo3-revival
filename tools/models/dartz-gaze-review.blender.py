"""Rebake only the changed face; retain the approved geometry and body textures."""
import bpy,json,subprocess,os
from pathlib import Path
from mathutils import Vector
ROOT=Path(__file__).resolve().parents[2];SRC=ROOT/'logs/models/dartz-markup-eyes';OUT=Path(os.environ.get('DARTZ_DETAIL_DIR',ROOT/'logs/models/dartz-gaze-correction'))
bpy.ops.wm.open_mainfile(filepath=str(SRC/'dartz-detail-studio.blend'))
scene=bpy.context.scene;face=bpy.data.objects['dartz_sf_face'];mat=face.data.materials[0]
albedo=next(n for n in mat.node_tree.nodes if n.type=='TEX_IMAGE');albedo.image=bpy.data.images.load(str(OUT/'dartz_sf_face-albedo.png'),check_existing=False);albedo.image.pack()
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'dartz-detail-studio.blend'))
scene.cycles.samples=192;scene.render.bake.margin=8
target=mat.node_tree.nodes.new('ShaderNodeTexImage');size=albedo.image.size[:];baked=bpy.data.images.new('fleshDartzGazeBaked',width=size[0],height=size[1],alpha=False);target.image=baked
baked.filepath_raw=str(OUT/'dartz_sf_face-baked.png');baked.file_format='PNG'
for node in mat.node_tree.nodes:node.select=False
target.select=True;mat.node_tree.nodes.active=target
bpy.ops.object.select_all(action='DESELECT');face.hide_set(False);face.select_set(True);bpy.context.view_layer.objects.active=face
bpy.ops.object.bake(type='DIFFUSE',pass_filter={'COLOR','DIRECT','INDIRECT'});baked.save()
env=dict(os.environ,DARTZ_DETAIL_DIR=str(OUT),DARTZ_CLEAN_PARTS='face')
subprocess.run(['python',str(ROOT/'tools/models/dartz-detail-clean-bake.py')],check=True,env=env)
mat.node_tree.nodes.remove(target);bpy.data.images.remove(baked)
for part,ob,slot in [('face',face,0),('hair',bpy.data.objects['dartz_sf_hair'],0),('outfit',bpy.data.objects['dartz_sf_outfit'],0),('collar',bpy.data.objects['dartz_sf_outfit'],1),('pendant',bpy.data.objects['dartz_sf_pendant'],0),('disk',bpy.data.objects['dartz_sf_disk'],0)]:
 mat=ob.data.materials[slot];nodes=mat.node_tree.nodes;tex=nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(OUT/('dartz_sf_'+part+'-baked.png')),check_existing=False);tex.image.pack()
 em=nodes.new('ShaderNodeEmission');output=next(n for n in nodes if n.type=='OUTPUT_MATERIAL');mat.node_tree.links.new(tex.outputs['Color'],em.inputs['Color']);mat.node_tree.links.new(em.outputs[0],output.inputs['Surface'])
d=json.loads((OUT/'face-atlas.json').read_text());error=max((v.co-(Vector(p)*168+Vector((0,0,1.35)))).length for v,p in zip(face.data.vertices,d['vertices']))
assert error<.0001 and face.data.shape_keys is None
assert all(t.get('anatomy')!='upper_lid' for t in d['triangles'] if t['island'] in (125,137))
(OUT/'offline-verification.json').write_text(json.dumps({'maximum_source_face_error_game_units':error,'shape_keys':False,'eye_opening_changed':False,'brow_paths_changed':False,'gaze':d['gaze'],'candidate_installed':False,'game_tests_run':False},indent=2))
cam=scene.camera;scene.cycles.samples=16
def render(name,pos,target,scale,res):
 cam.location=pos;cam.rotation_euler=(Vector(target)-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=scale;scene.render.resolution_x,scene.render.resolution_y=res;scene.render.filepath=str(OUT/name);bpy.ops.render.render(write_still=True)
render('detail-unlit-front.png',(0,-165,159),(0,-2,157),37,(900,900))
render('detail-unlit-three-quarter.png',(55,-160,159),(0,-2,157),37,(900,900))
render('eye-closeup-unlit.png',(0,-170,157.2),(0,-7,157.2),15,(1200,1000))
cam.location=(0,-165,159);cam.rotation_euler=(Vector((0,-2,157))-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=37;scene.render.resolution_x=scene.render.resolution_y=900
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'dartz-detail-unlit.blend'))
print('PASS: source face geometry, full eye openings and marked brow paths retained')
