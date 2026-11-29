import bpy,math
from pathlib import Path
from mathutils import Vector
OUT=Path(__file__).resolve().parents[2]/"logs/models/dartz-adapted"
bpy.ops.wm.open_mainfile(filepath=str(OUT/'dartz-design-review.blend'))
scene=bpy.context.scene;cam=scene.camera
cam.location=(0,-150,155);cam.rotation_euler=(Vector((0,0,155))-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=39
scene.render.resolution_x=600;scene.render.resolution_y=600
mat=bpy.data.objects['dartz_sf_face'].data.materials[0];tex=next(n for n in mat.node_tree.nodes if n.type=='TEX_IMAGE')
for look in ('neutral','smile','angry','shocked','closed'):
 suffix='' if look=='neutral' else '_'+look
 tex.image=bpy.data.images.load(str(OUT/('dartz_sf_face'+suffix+'.png')),check_existing=True)
 scene.render.filepath=str(OUT/'views'/('expression-'+look+'.png'));bpy.ops.render.render(write_still=True)
