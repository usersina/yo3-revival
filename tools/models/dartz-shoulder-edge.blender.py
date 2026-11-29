"""White sleeve-cap folded edge, preserving the blue border and approved belt.
Offline material correction only; no game or animation tests.
"""
import bpy,json,hashlib
from pathlib import Path
from mathutils import Vector
import numpy as np
from PIL import Image
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'logs/models/dartz-shoulder-edge-refinement';SRC=P.parent/'dartz-shoulder-lining-refinement'
def linear(a):return np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
def srgb(a):return np.where(a<=.0031308,a*12.92,1.055*np.maximum(a,0)**(1/2.4)-.055)
a=linear(np.asarray(Image.open(SRC/'dartz_sf_collar-albedo.png').convert('RGB'),float)/255);b=linear(np.asarray(Image.open(SRC/'dartz_sf_collar-baked.png').convert('RGB'),float)/255);n=linear(np.asarray(Image.open(P/'dartz_sf_collar-albedo.png').convert('RGB'),float)/255)
changed=np.any(abs(a-n)>1e-10,axis=-1);out=np.asarray(Image.open(SRC/'dartz_sf_collar-baked.png').convert('RGB')).copy();new=np.uint8(np.clip(srgb(n*np.clip(b/np.maximum(a,.00001),0,1.5)),0,1)*255+.5);out[changed]=new[changed];Image.fromarray(out).save(P/'dartz_sf_collar-baked.png')
(P/'edge-change.json').write_text(json.dumps({'offline_only':True,'white_inner_surface_islands':[21,34],'white_inner_surface_triangles':22,'outer_blue_binding_preserved':True,'blue_belt_preserved':True,'geometry_uv_weights_normals_changed':False,'changed_albedo_texels':int(changed.sum()),'unchanged_baked_texels_preserved_exactly':True,'reference':'https://www.yugioh.com/characters/dartz','interpretation':'The narrow folded seam adjoining the white inner sleeve-cap is white on both shoulders; broad binding remains blue.'},indent=2))
for kind in ['studio','unlit']:
 bpy.ops.wm.open_mainfile(filepath=str(SRC/('dartz-shoulder-lining-'+kind+'.blend')))
 mat=bpy.data.materials['bodyCollarDartzDetail'];output=next(n for n in mat.node_tree.nodes if n.type=='OUTPUT_MATERIAL');shader=output.inputs['Surface'].links[0].from_node;tex=mat.node_tree.nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(P/('dartz_sf_collar-'+('albedo' if kind=='studio' else 'baked')+'.png')),check_existing=False);tex.image.pack();mat.node_tree.links.new(tex.outputs['Color'],shader.inputs['Base Color' if kind=='studio' else 'Color']);bpy.ops.wm.save_as_mainfile(filepath=str(P/('dartz-shoulder-edge-'+kind+'.blend')))
 if kind!='unlit':continue
 s=bpy.context.scene;s.cycles.samples=8;cam=s.camera
 for name,pos,target,scale in [('shoulder-front',(70,-125,150),(17,-4,137),38),('shoulder-underarm',(95,-115,112),(18,2,137),34),('shoulder-rear',(100,105,132),(18,3,137),36),('opposite-underarm',(-95,-115,112),(-18,2,137),34),('bust-quarter',(85,-185,148),(0,-1,139),78),('figure-front',(0,-250,93),(0,0,88),190),('figure-back',(0,250,93),(0,0,88),190)]:
  cam.location=pos;cam.rotation_euler=(Vector(target)-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=scale;s.render.resolution_x=s.render.resolution_y=1100;s.render.filepath=str(P/('after-'+name+'.png'));bpy.ops.render.render(write_still=True)
 cam.location=(85,-185,148);cam.rotation_euler=(Vector((0,-1,139))-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=78;bpy.ops.wm.save_as_mainfile(filepath=str(P/'dartz-shoulder-edge-unlit.blend'))
print('Completed white folded shoulder-edge review')
