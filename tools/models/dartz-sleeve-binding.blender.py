"""Complete the blue armhole binding, preserving the accepted clothing geometry.
Static Blender review only. Repaint collar first with DARTZ_PAINT_PARTS=collar.
"""
import bpy,json,hashlib,math
from pathlib import Path
from mathutils import Vector
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'logs/models/dartz-sleeve-binding-refinement';SRC=P.parent/'dartz-clothing-refinement'
from PIL import Image
import numpy as np
# Retain the previous contact lighting, changing only the pigment colour.
def linear(a):return np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
def srgb(a):return np.where(a<=.0031308,a*12.92,1.055*np.maximum(a,0)**(1/2.4)-.055)
old_a=linear(np.asarray(Image.open(SRC/'dartz_sf_collar-albedo.png').convert('RGB'),float)/255)
old_b=linear(np.asarray(Image.open(SRC/'dartz_sf_collar-baked.png').convert('RGB'),float)/255)
new_a=linear(np.asarray(Image.open(P/'dartz_sf_collar-albedo.png').convert('RGB'),float)/255)
ratio=np.clip(old_b/np.maximum(old_a,.00001),0,1.5);new_b=np.uint8(np.clip(srgb(new_a*ratio),0,1)*255+.5)
# Outside repainted texels, preserve the exact previous baked values.
changed=np.any(abs(new_a-old_a)>1e-10,axis=-1);previous=np.asarray(Image.open(SRC/'dartz_sf_collar-baked.png').convert('RGB')).copy();previous[changed]=new_b[changed]
Image.fromarray(previous).save(P/'dartz_sf_collar-baked.png')
report={'offline_only':True,'geometry_changed':False,'uv_changed':False,'weights_changed':False,'recoloured_islands':[15,16,17,18,30,31,32,33],'recoloured_triangles':28,'changed_albedo_texels':int(changed.sum()),'unchanged_baked_texels_preserved_exactly':True,'references':['https://www.yugioh.com/characters/dartz','https://static.fandomspot.com/images/12/11239/19-dartz-yu-gi-oh-anime-screenshot.jpg','https://tillyandthebuttons.com/blogs/sewing/how-to-sew-bias-binding-video-tutorial']}
(P/'sleeve-binding-change.json').write_text(json.dumps(report,indent=2))
for kind in ['studio','unlit']:
 bpy.ops.wm.open_mainfile(filepath=str(SRC/('dartz-clothing-'+kind+'.blend')))
 mat=bpy.data.materials['bodyCollarDartzDetail'];output=next(n for n in mat.node_tree.nodes if n.type=='OUTPUT_MATERIAL');shader=output.inputs['Surface'].links[0].from_node
 key='Base Color' if kind=='studio' else 'Color';tex=mat.node_tree.nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(P/('dartz_sf_collar-'+('albedo' if kind=='studio' else 'baked')+'.png')),check_existing=False);tex.image.pack();mat.node_tree.links.new(tex.outputs['Color'],shader.inputs[key])
 bpy.ops.wm.save_as_mainfile(filepath=str(P/('dartz-sleeve-binding-'+kind+'.blend')))
 if kind!='unlit':continue
 s=bpy.context.scene;s.cycles.samples=8;cam=s.camera
 views=[('bust-front',(0,-190,144),(0,-1,139),78),('bust-quarter',(85,-185,148),(0,-1,139),78),('shoulder-front',(70,-125,150),(17,-4,137),38),('shoulder-underarm',(95,-115,112),(18,2,137),34),('shoulder-rear',(100,105,132),(18,3,137),36),('opposite-underarm',(-95,-115,112),(-18,2,137),34),('figure-front',(0,-250,93),(0,0,88),190),('figure-back',(0,250,93),(0,0,88),190)]
 for name,pos,target,scale in views:
  cam.location=pos;cam.rotation_euler=(Vector(target)-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=scale;s.render.resolution_x=s.render.resolution_y=1100;s.render.filepath=str(P/('after-'+name+'.png'));bpy.ops.render.render(write_still=True)
 cam.location=(85,-185,148);cam.rotation_euler=(Vector((0,-1,139))-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=78;bpy.ops.wm.save_as_mainfile(filepath=str(P/'dartz-sleeve-binding-unlit.blend'))
print('Completed full blue sleeve-binding static review')
