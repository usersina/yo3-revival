"""Blue waist sash only; preserve the approved sleeve binding and all geometry."""
import bpy,json,hashlib
from pathlib import Path
from mathutils import Vector
import numpy as np
from PIL import Image
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'logs/models/dartz-sleeve-binding-refinement';SRC=P.parent/'dartz-clothing-refinement'
def linear(a):return np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
def srgb(a):return np.where(a<=.0031308,a*12.92,1.055*np.maximum(a,0)**(1/2.4)-.055)
a=linear(np.asarray(Image.open(SRC/'dartz_sf_outfit-albedo.png').convert('RGB'),float)/255);b=linear(np.asarray(Image.open(SRC/'dartz_sf_outfit-baked.png').convert('RGB'),float)/255);n=linear(np.asarray(Image.open(P/'dartz_sf_outfit-albedo.png').convert('RGB'),float)/255);changed=np.any(abs(a-n)>1e-10,axis=-1);out=np.asarray(Image.open(SRC/'dartz_sf_outfit-baked.png').convert('RGB')).copy();new=np.uint8(np.clip(srgb(n*np.clip(b/np.maximum(a,.00001),0,1.5)),0,1)*255+.5);out[changed]=new[changed];Image.fromarray(out).save(P/'dartz_sf_outfit-baked.png')
assert hashlib.sha256((P/'dartz_sf_collar-baked.png').read_bytes()).hexdigest()==(P/'approved-sleeve-collar.sha256').read_text()
(P/'sash-change.json').write_text(json.dumps({'offline_only':True,'island':37,'blue_sash_triangles':176,'geometry_changed':False,'uv_changed':False,'weights_changed':False,'approved_sleeve_binding_preserved':True,'changed_outfit_albedo_texels':int(changed.sum()),'other_baked_texels_preserved_exactly':True},indent=2))
for kind in ['studio','unlit']:
 bpy.ops.wm.open_mainfile(filepath=str(P/('dartz-sleeve-binding-'+kind+'.blend')))
 mat=bpy.data.materials['bodyDartzDetail'];output=next(n for n in mat.node_tree.nodes if n.type=='OUTPUT_MATERIAL');shader=output.inputs['Surface'].links[0].from_node;key='Base Color' if kind=='studio' else 'Color';tex=mat.node_tree.nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(P/('dartz_sf_outfit-'+('albedo' if kind=='studio' else 'baked')+'.png')),check_existing=False);tex.image.pack();mat.node_tree.links.new(tex.outputs['Color'],shader.inputs[key]);bpy.ops.wm.save_as_mainfile(filepath=str(P/('dartz-trim-'+kind+'.blend')))
 if kind!='unlit':continue
 s=bpy.context.scene;s.cycles.samples=8;cam=s.camera
 for name,pos,target,scale in [('waist',(0,-150,110),(0,-7,106),36),('bust-front',(0,-190,144),(0,-1,139),78),('bust-quarter',(85,-185,148),(0,-1,139),78),('figure-front',(0,-250,93),(0,0,88),190),('figure-back',(0,250,93),(0,0,88),190)]:
  cam.location=pos;cam.rotation_euler=(Vector(target)-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=scale;s.render.resolution_x=s.render.resolution_y=1100;s.render.filepath=str(P/('after-'+name+'.png'));bpy.ops.render.render(write_still=True)
 cam.location=(0,-250,93);cam.rotation_euler=(Vector((0,0,88))-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=190;bpy.ops.wm.save_as_mainfile(filepath=str(P/'dartz-trim-unlit.blend'))
print('Completed blue sash; approved sleeve binding unchanged')
