"""Refine lid/brow line weights using the already verified face lightfield."""
import bpy,subprocess,json
from pathlib import Path
from mathutils import Vector
import numpy as np
from PIL import Image
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'logs/models/dartz-face-proportions'
def linear(x):return np.where(x<=.04045,x/12.92,((x+.055)/1.055)**2.4)
def srgb(x):return np.where(x<=.0031308,x*12.92,1.055*np.maximum(x,0)**(1/2.4)-.055)
a=linear(np.array(Image.open(P/'dartz_sf_face-albedo.png'),float)/255);old_b=np.array(Image.open(P/'dartz_sf_face-baked.png'));b=linear(old_b/255)
subprocess.run(['python',str(ROOT/'tools/models/dartz-face-proportions-paint.py')],check=True)
n=linear(np.array(Image.open(P/'dartz_sf_face-albedo.png'),float)/255);changed=np.any(n!=a,axis=-1);new=np.uint8(np.clip(srgb(n*np.clip(b/np.maximum(a,.00001),0,1.5)),0,1)*255+.5);old_b[changed]=new[changed];Image.fromarray(old_b).save(P/'dartz_sf_face-baked.png')
for mode in ['studio','unlit']:
 path=P/('dartz-face-proportions-'+mode+'.blend');bpy.ops.wm.open_mainfile(filepath=str(path));mat=bpy.data.objects['dartz_sf_face'].data.materials[0];output=next(n for n in mat.node_tree.nodes if n.type=='OUTPUT_MATERIAL');shader=output.inputs['Surface'].links[0].from_node;tex=mat.node_tree.nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(P/('dartz_sf_face-'+('albedo' if mode=='studio' else 'baked')+'.png')),check_existing=False);tex.image.pack();mat.node_tree.links.new(tex.outputs['Color'],shader.inputs['Base Color' if mode=='studio' else 'Color']);bpy.ops.wm.save_as_mainfile(filepath=str(path))
 if mode=='studio':continue
 scene=bpy.context.scene;scene.cycles.samples=8;cam=scene.camera
 for name,pos,target,scale in [('face-front',(0,-170,158),(0,-2,157.5),32),('face-quarter',(60,-170,160),(0,-2,157.5),32),('eyes',(0,-170,157.5),(0,-2,157.5),18),('face-profile',(145,-75,160),(0,-2,157.5),32),('bust',(65,-185,148),(0,-1,139),78)]:
  cam.location=pos;cam.rotation_euler=(Vector(target)-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=scale;scene.render.filepath=str(P/('after-'+name+'.png'));bpy.ops.render.render(write_still=True)
 cam.location=(0,-170,158);cam.rotation_euler=(Vector((0,-2,157.5))-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=32;bpy.ops.wm.save_as_mainfile(filepath=str(path))
print('Completed lid/brow pigment polish; all geometry preserved')
