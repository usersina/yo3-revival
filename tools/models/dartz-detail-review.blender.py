"""Offline detail review and diffuse texture bake; never opens the game."""
import bpy,math,json,subprocess,os
from pathlib import Path
from mathutils import Vector
OUT=Path(os.environ.get('DARTZ_DETAIL_DIR',Path(__file__).resolve().parents[2]/'logs/models/dartz-detail-study'))
bpy.ops.wm.open_mainfile(filepath=str(OUT/'dartz-detail-bind.blend'))
scene=bpy.context.scene
for ob in list(bpy.data.objects):
 if ob.type in ('LIGHT','CAMERA'): bpy.data.objects.remove(ob,do_unlink=True)
 elif ob.type!='MESH' or not ob.name.startswith('dartz_sf_'): ob.hide_render=True
materials={}
for part in ('hair','face','outfit','collar','pendant','disk'):
 ob=bpy.data.objects['dartz_sf_'+('outfit' if part=='collar' else part)];mat=bpy.data.materials.new({'face':'flesh','hair':'hair','outfit':'body','collar':'bodyCollar','pendant':'accessory','disk':'ddisk'}[part]+'DartzDetail');mat.use_nodes=True;materials[part]=mat
 nodes=mat.node_tree.nodes;shader=next(n for n in nodes if n.type=='BSDF_PRINCIPLED')
 shader.inputs['Roughness'].default_value=1;shader.inputs['Specular IOR Level'].default_value=0
 tex=nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(OUT/('dartz_sf_'+part+'-albedo.png')));tex.image.pack()
 mat.node_tree.links.new(tex.outputs['Color'],shader.inputs['Base Color'])
 if part!='collar':
  ob.data.materials.clear();ob.data.materials.append(mat)
  for p in ob.data.polygons:p.material_index=0
 else:
  ob.data.materials.append(mat)
  for i in json.loads((OUT/'collar-atlas.json').read_text())['polygon_indices']:ob.data.polygons[i].material_index=1
scene.render.engine='CYCLES';scene.cycles.samples=48;scene.cycles.use_denoising=True
scene.world=bpy.data.worlds.new('Neutral studio');scene.world.use_nodes=True
bg=next(n for n in scene.world.node_tree.nodes if n.type=='BACKGROUND');bg.inputs['Color'].default_value=(.55,.64,.75,1);bg.inputs['Strength'].default_value=.35
def light(name,loc,power,size):
 d=bpy.data.lights.new(name,'AREA');d.energy=power;d.shape='DISK';d.size=size
 o=bpy.data.objects.new(name,d);scene.collection.objects.link(o);o.location=loc;o.rotation_euler=(Vector((0,-5,155))-o.location).to_track_quat('-Z','Y').to_euler()
light('Key',(-55,-80,215),100000,65)
light('Fill',(60,-60,165),35000,70)
light('Rim',(0,45,195),80000,45)
cam=bpy.data.objects.new('Face review camera',bpy.data.cameras.new('Face review camera'));scene.collection.objects.link(cam);scene.camera=cam;cam.data.type='ORTHO';cam.data.ortho_scale=37
scene.render.resolution_x=900;scene.render.resolution_y=900;scene.render.resolution_percentage=100
scene.render.image_settings.file_format='PNG';scene.render.film_transparent=False
scene.view_settings.view_transform='Standard';scene.view_settings.look='None';scene.view_settings.exposure=0
def render(name,pos):
 cam.location=pos;cam.rotation_euler=(Vector((0,-2,157))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(OUT/name);bpy.ops.render.render(write_still=True)
render('detail-studio-front.png',(0,-165,159))
render('detail-studio-three-quarter.png',(55,-160,159))
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'dartz-detail-studio.blend'))
# Preserve measured source geometry. Material work must never deform the face.
d=json.loads((OUT/'face-atlas.json').read_text());face=bpy.data.objects['dartz_sf_face']
err=max((v.co-(Vector(p)*168+Vector((0,0,1.35)))).length for v,p in zip(face.data.vertices,d['vertices']))
assert err<.0001,err
(OUT/'geometry-restoration.json').write_text(json.dumps({'source_face_vertices':len(d['vertices']),'maximum_basis_error_game_units':err,'basis_local_geometry_changes':False,'expression_shape_key':bool(d.get('expression',False))},indent=2))
# Bake the real sculpt's diffuse lighting for the game's unlit material model.
scene.cycles.samples=192;scene.render.bake.margin=8;scene.render.bake.use_clear=True
for part in ('face','hair','outfit','pendant','disk'):
 ob=bpy.data.objects['dartz_sf_'+part];images=[]
 for key in ([part,'collar'] if part=='outfit' else [part]):
  nodes=materials[key].node_tree.nodes;size=512 if key in ('face','hair','outfit') else 256
  image=bpy.data.images.new('dartz_sf_'+key+' baked',width=size,height=size,alpha=False);images.append(image)
  image.filepath_raw=str(OUT/('dartz_sf_'+key+'-baked.png'));image.file_format='PNG'
  target=nodes.new('ShaderNodeTexImage');target.image=image
  for node in nodes:node.select=False
  target.select=True;nodes.active=target
 bpy.ops.object.select_all(action='DESELECT');ob.hide_set(False);ob.select_set(True);bpy.context.view_layer.objects.active=ob
 bpy.ops.object.bake(type='DIFFUSE',pass_filter={'COLOR','DIRECT','INDIRECT'})
 for image in images:image.save();image.pack()
 print('BAKED',part,flush=True)
subprocess.run(['python',str(OUT.parents[2]/'tools/models/dartz-detail-clean-bake.py')],check=True)
# Switch all parts together only after all the baking has completed, so bounce and
# cast shadows remain consistent during each bake.
for part,mat in materials.items():
 nodes=mat.node_tree.nodes
 baked=next(n for n in nodes if n.type=='TEX_IMAGE' and n.image.name.endswith(' baked'))
 baked.image.unpack(method='REMOVE');baked.image.source='FILE';baked.image.filepath=str(OUT/('dartz_sf_'+part+'-baked.png'));baked.image.reload();baked.image.pack()
 output=next(n for n in nodes if n.type=='OUTPUT_MATERIAL');em=nodes.new('ShaderNodeEmission')
 mat.node_tree.links.new(baked.outputs['Color'],em.inputs['Color']);mat.node_tree.links.new(em.outputs[0],output.inputs['Surface'])
scene.cycles.samples=16
render('detail-unlit-front.png',(0,-165,159))
render('detail-unlit-three-quarter.png',(55,-160,159))
render('detail-unlit-side.png',(150,-55,159))
render('detail-unlit-back.png',(0,165,159))
cam.data.ortho_scale=64
cam.location=(45,-200,147);cam.rotation_euler=(Vector((0,-2,143))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(OUT/'detail-unlit-bust.png');bpy.ops.render.render(write_still=True)
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'dartz-detail-unlit.blend'))
