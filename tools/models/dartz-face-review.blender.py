"""Offline review of the unwarped supplied head with simple pigment materials."""
import bpy,math
from pathlib import Path
from mathutils import Vector
OUT=Path(__file__).resolve().parents[2]/'logs/models/dartz-face-correction'
bpy.ops.wm.open_mainfile(filepath=str(OUT/'dartz-adapted-bind.blend'))
scene=bpy.context.scene
for ob in list(bpy.data.objects):
 if ob.type in ('LIGHT','CAMERA'): bpy.data.objects.remove(ob,do_unlink=True)
 elif ob.type!='MESH' or not ob.name.startswith('dartz_sf_'): ob.hide_render=True
for part in ('hair','face','outfit','pendant','disk'):
 ob=bpy.data.objects['dartz_sf_'+part];mat=bpy.data.materials.new('Dartz pigment '+part);mat.use_nodes=True
 nodes=mat.node_tree.nodes;shader=next(n for n in nodes if n.type=='BSDF_PRINCIPLED')
 shader.inputs['Roughness'].default_value=1;shader.inputs['Specular IOR Level'].default_value=0
 tex=nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(OUT/(ob.name+'-albedo.png')));tex.image.pack()
 mat.node_tree.links.new(tex.outputs['Color'],shader.inputs['Base Color']);ob.data.materials.clear();ob.data.materials.append(mat)
 for p in ob.data.polygons:p.material_index=0
scene.render.engine='CYCLES';scene.cycles.samples=24;scene.cycles.use_denoising=True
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
render('restored-colour-front.png',(0,-165,159))
render('restored-colour-three-quarter.png',(55,-160,159))
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'dartz-face-review.blend'))
