import bpy,math,json
from pathlib import Path
from mathutils import Vector,Matrix
OUT=Path(__file__).resolve().parents[2]/"logs/models/dartz-adapted"
bpy.ops.wm.open_mainfile(filepath=str(OUT/'dartz-adapted-bind.blend'))
rig=bpy.data.objects['rig']
for part in ('hair','face','outfit','pendant','disk'):
 name='dartz_sf_'+part;ob=bpy.data.objects[name]
 mat=bpy.data.materials.new({'hair':'hair','face':'flesh','outfit':'body','pendant':'accessory','disk':'ddisk'}[part]+'DartzAdapted')
 nodes=mat.node_tree.nodes;nodes.clear();tex=nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(OUT/(name+'.png')));tex.image.pack()
 shader=nodes.new('ShaderNodeBsdfPrincipled');shader.inputs['Roughness'].default_value=1;output=nodes.new('ShaderNodeOutputMaterial');mat.node_tree.links.new(tex.outputs['Color'],shader.inputs['Base Color']);mat.node_tree.links.new(shader.outputs[0],output.inputs['Surface'])
 ob.data.materials.clear();ob.data.materials.append(mat)
 for p in ob.data.polygons:p.material_index=0
# Editable bind master remains neutral. The study pose is saved separately.
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'dartz-adapted.blend'))
for ob in bpy.data.objects:
 if ob.type=='MESH' and ob.name.startswith('dartz_sf_'):
  for mat in ob.data.materials:
   tex=next(n for n in mat.node_tree.nodes if n.type=='TEX_IMAGE');output=next(n for n in mat.node_tree.nodes if n.type=='OUTPUT_MATERIAL');emission=mat.node_tree.nodes.new('ShaderNodeEmission');mat.node_tree.links.new(tex.outputs['Color'],emission.inputs['Color']);mat.node_tree.links.new(emission.outputs[0],output.inputs['Surface'])
for side in ('L','R'):
 pb=rig.pose.bones[side+'_arm_01'];M=pb.matrix.copy();pivot=M.translation.copy();sign=1 if side=='L' else -1
 pb.matrix=Matrix.Translation(pivot)@Matrix.Rotation(sign*math.radians(55),4,'Y')@Matrix.Translation(-pivot)@M
bpy.context.view_layer.update()
scene=bpy.context.scene;scene.render.engine='CYCLES';scene.cycles.samples=8
scene.render.film_transparent=True;scene.view_settings.view_transform='Standard';scene.render.image_settings.file_format='PNG';scene.render.image_settings.color_mode='RGBA'
for ob in bpy.data.objects:
 if ob.type!='MESH' or not ob.name.startswith('dartz_sf_'):ob.hide_render=True
cam=bpy.data.objects.new('DesignReviewCamera',bpy.data.cameras.new('DesignReviewCamera'));scene.collection.objects.link(cam);scene.camera=cam;cam.data.type='ORTHO'
(OUT/'views').mkdir(exist_ok=True)
def render(name,pos,target,height,size):
 cam.location=pos;cam.rotation_euler=(Vector(target)-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=height
 scene.render.resolution_x,scene.render.resolution_y=size;scene.render.resolution_percentage=100;scene.render.filepath=str(OUT/'views'/name);bpy.ops.render.render(write_still=True)
render('head.png',(0,-150,155),(0,0,155),39,(1000,1000))
render('head-three-quarter.png',(50,-150,158),(0,-2,155),39,(1000,1000))
render('front.png',(0,-400,88),(0,0,88),190,(1000,1500))
render('three-quarter.png',(150,-400,103),(0,0,88),190,(1000,1500))
render('back.png',(0,400,88),(0,0,88),190,(1000,1500))
# Save the viewable posed study independently of the export master.
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'dartz-design-review.blend'))
