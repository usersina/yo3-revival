"""Refine Dartz's lower cheek sculpture in the single character source file.

Runs in background Blender. Painted eyes, all packed pictures, UVs, topology,
face weights and rig remain untouched. The upper hair is anchored to the head,
blending into its existing swinging chains below. No conversion or install.
Pass --save only after inspecting the Blender review renders.
"""
import bpy, hashlib, json, math, re, sys, runpy
from pathlib import Path
import numpy as np
from mathutils import Vector

ROOT=Path(__file__).resolve().parents[2]
SOURCE=ROOT/'logs/models/characters/Dartz/dartz.blend'
OUT=ROOT/'logs/models/dartz-blender-refinement';OUT.mkdir(parents=True,exist_ok=True)
args=sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else []
SAVE='--save' in args
BEFORE='--before' in args
bpy.ops.wm.open_mainfile(filepath=str(SOURCE))
scene=bpy.context.scene;rig=bpy.data.objects['rig']
face=next(o for o in bpy.data.collections['face'].objects if o.type=='MESH' and not o.name.startswith('REF_'))
assert not face.get('dartz_cheek_refinement'), 'Already refined; use Blender Undo or its .blend1 backup before reapplying.'

def digest(value):return hashlib.sha256(json.dumps(value,separators=(',',':')).encode()).hexdigest()
def snapshot(o):
 m=o.data
 return {'vertices':[list(v.co) for v in m.vertices],
 'polygons':[list(p.vertices) for p in m.polygons],
 'uvs':[[list(v.uv) for v in uv.data] for uv in m.uv_layers],
 'weights':[[(o.vertex_groups[g.group].name,g.weight) for g in v.groups] for v in m.vertices],
 'normals':[list(n.vector) for n in m.corner_normals],
 'transform':[list(row) for row in o.matrix_world]}
others={o.name:digest(snapshot(o)) for o in bpy.data.objects if o.type=='MESH' and o!=face}
images={im.name:hashlib.sha256(bytes(im.packed_file.data)).hexdigest() for im in bpy.data.images if im.packed_file}
old=snapshot(face);coords=np.array(old['vertices'])

def smooth(a,b,x):
 t=min(1.,max(0.,(x-a)/(b-a)));return t*t*(3-2*t)
def deform(p):
 x,y,z=p
 # A local cheek cage: no eye, lip/nose centre, skull or neck changes.
 vertical=smooth(147.5,149.3,z)*(1-smooth(149.8,155.7,z))
 lateral=smooth(1.8,3.8,abs(x))
 front=smooth(1.5,5.5,-y)
 amount=vertical*lateral*front
 return np.array([x*(1-.28*amount), y+.16*amount, z])
def jacobian(p):
 e=1e-4
 return np.array([(deform(p+np.eye(3)[i]*e)-deform(p-np.eye(3)[i]*e))/(2*e) for i in range(3)]).T

if not BEFORE:
 new=np.array([deform(p) for p in coords])
 normal_mats=[np.linalg.inv(jacobian(p)).T for p in coords]
 for v,p in zip(face.data.vertices,new):v.co=Vector(p)
 face.data.update()
 ns=[normal_mats[l.vertex_index]@np.asarray(n) for l,n in zip(face.data.loops,old['normals'])]
 face.data.normals_split_custom_set([(n/np.linalg.norm(n)).tolist() for n in ns])
 after=snapshot(face)
 for k in ['polygons','uvs','weights','transform']:assert old[k]==after[k],k
 assert np.array_equal(new[coords[:,2]>=155.7],coords[coords[:,2]>=155.7])
 assert np.array_equal(new[coords[:,2]<=147.5],coords[coords[:,2]<=147.5])
 assert np.array_equal(new[abs(coords[:,0])<=1.8],coords[abs(coords[:,0])<=1.8])
 assert np.min([np.linalg.det(jacobian(p)) for p in coords])>.15
 assert {o.name:digest(snapshot(o)) for o in bpy.data.objects if o.type=='MESH' and o!=face}==others
 assert {im.name:hashlib.sha256(bytes(im.packed_file.data)).hexdigest() for im in bpy.data.images if im.packed_file}==images
 face['dartz_cheek_refinement']='2026-11-29: lower cheek cage; eyes, mask, neck and rig preserved'
 report={'source':str(SOURCE),'saved':SAVE,'scope':'lower cheeks only, beneath the approved eyes',
 'changed_vertices':int((np.linalg.norm(new-coords,axis=1)>1e-6).sum()),
 'maximum_displacement':float(np.linalg.norm(new-coords,axis=1).max()),
 'eye_region_unchanged_above_z':155.7,'neck_unchanged_below_z':147.5,
 'all_packed_images_sha256':images,'other_meshes_sha256':others,
 'topology_uvs_weights_transform':'unchanged','original_face_vertices':coords.tolist(),
 'new_face_vertices':new.tolist()}
 # The supplied motion revealed that the bangs' tips were skinned to swinging
 # side-hair joints while their roots rode the head. Keep that rigid silhouette
 # intact; retain the longer hair's existing motion with a gradual transition.
 hair=next(o for o in bpy.data.collections['hair'].objects if o.type=='MESH' and not o.name.startswith('REF_'))
 hair_before=snapshot(hair);head=hair.vertex_groups.get('neck_face') or hair.vertex_groups.new(name='neck_face')
 changed=0
 for v in hair.data.vertices:
  anchor=smooth(130,145,v.co.z)
  if not anchor:continue
  before={hair.vertex_groups[g.group].name:g.weight for g in v.groups if g.weight>0}
  weights={name:w*(1-anchor) for name,w in before.items()}
  weights['neck_face']=weights.get('neck_face',0)+anchor
  weights=dict(sorted(((n,w) for n,w in weights.items() if w>1e-7),key=lambda p:-p[1])[:4])
  total=sum(weights.values());weights={n:w/total for n,w in weights.items()}
  if max([abs(weights.get(n,0)-before.get(n,0)) for n in set(weights)|set(before)] or [0])<1e-7:continue
  for group in hair.vertex_groups:group.remove([v.index])
  for name,w in weights.items():hair.vertex_groups[name].add([v.index],w,'REPLACE')
  changed+=1
 hair_after=snapshot(hair)
 for k in ['vertices','polygons','uvs','normals','transform']:assert hair_before[k]==hair_after[k],k
 report['hair']={'scope':'head anchoring above z145, blend into original chains from z130 to145',
 'changed_weight_vertices':changed,'original_weights':hair_before['weights'],
 'geometry_uv_normals_transform':'exactly unchanged'}
 # Use precisely the check embedded in the new source-of-truth workflow.
 checked=runpy.run_path(str(ROOT/'tools/models/charfile.blender.py'))
 assert checked['status']==0, 'Character rules failed; not saved.'
 (OUT/'sculpt-audit.json').write_text(json.dumps(report,indent=2))
 if SAVE:
  bpy.context.preferences.filepaths.save_version=1
  bpy.ops.wm.save_mainfile()
  print('SAVED AUTHORITATIVE CHARACTER',SOURCE,flush=True)
 print('SCULPT',report['changed_vertices'],report['maximum_displacement'],flush=True)
 if '--no-render' in args:
  print('PASS: source sculpt, hair weights, protected data and character rules verified.',flush=True)
  sys.exit(0)

# From here on, render-only state. Never save the staging cameras or materials.
text=bpy.data.texts['yo3_motion.py'].as_string()
def motion(selector):
 exec(re.sub(r'^SET\s*=.*$',f'SET = {selector!r}',text,flags=re.M),{})
def unlit():
 for m in bpy.data.materials:
  if not m.node_tree:continue
  out=next((n for n in m.node_tree.nodes if n.type=='OUTPUT_MATERIAL' and n.is_active_output),None)
  sh=next((n for n in m.node_tree.nodes if n.type=='BSDF_PRINCIPLED'),None)
  if not out or not sh:continue
  em=m.node_tree.nodes.new('ShaderNodeEmission')
  if sh.inputs['Base Color'].links:m.node_tree.links.new(sh.inputs['Base Color'].links[0].from_socket,em.inputs['Color'])
  else:em.inputs['Color'].default_value=sh.inputs['Base Color'].default_value
  m.node_tree.links.new(em.outputs[0],out.inputs['Surface'])
scene.render.engine='CYCLES';scene.cycles.samples=8;scene.render.image_settings.file_format='PNG'
scene.view_settings.view_transform='Standard';scene.view_settings.look='None';scene.view_settings.exposure=0;scene.view_settings.gamma=1
if scene.world is None:scene.world=bpy.data.worlds.new('Review background')
scene.world.color=(.16,.18,.21)
scene.render.film_transparent=False
scene.render.resolution_x=850;scene.render.resolution_y=850;scene.render.resolution_percentage=100
for o in bpy.data.objects:
 if o.name.startswith('REF_') or o.type=='LIGHT':o.hide_render=True
unlit();motion('')
for o in bpy.data.objects:
 if o.name.startswith('REF_'):o.hide_render=True
cd=bpy.data.cameras.new('review');cam=bpy.data.objects.new('review',cd);scene.collection.objects.link(cam);scene.camera=cam;cd.type='ORTHO';cd.ortho_scale=32;cd.clip_end=2000
prefix='before' if BEFORE else 'after'
if '--audit-motion' in args:
 sets=json.loads(rig['yo3_motion_sets']);samples=[];max_face=max_fringe=0.
 face_bind=np.array([list(v.co) for v in face.data.vertices]);hair_bind=np.array([list(v.co) for v in bpy.data.objects['dartz_sf_hair'].data.vertices]);fixed=hair_bind[:,2]>=145
 for label,count in sets:
  motion(label.split(' ',1)[1]);frames=sorted({0,round((count-1)*.25),round((count-1)*.5),round((count-1)*.75),count-1})
  for frame in frames:
   scene.frame_set(frame);bpy.context.view_layer.update();dg=bpy.context.evaluated_depsgraph_get()
   head=rig.pose.bones['neck_face'];D=rig.matrix_world@head.matrix@head.bone.matrix_local.inverted()@rig.matrix_world.inverted()
   def error(ob,points,mask=None):
    eo=ob.evaluated_get(dg);mesh=eo.to_mesh()
    try:
     actual=np.array([list(eo.matrix_world@v.co) for v in mesh.vertices]);expected=np.array([list(D@(ob.matrix_world@Vector(p))) for p in points]);delta=np.linalg.norm(actual-expected,axis=1)
     return float(delta.max() if mask is None else delta[mask].max())
    finally:eo.to_mesh_clear()
   fe=error(face,face_bind);he=error(bpy.data.objects['dartz_sf_hair'],hair_bind,fixed)
   max_face=max(max_face,fe);max_fringe=max(max_fringe,he)
   samples.append({'set':label,'frame':frame,'face_rigid_error':fe,'fringe_rigid_error':he})
 assert max_face<.001 and max_fringe<.001,(max_face,max_fringe)
 (OUT/'motion-audit.json').write_text(json.dumps({'sets':len(sets),'sampled_frames':len(samples),'samples_per_set':'start, quarter, midpoint, three quarters, end','maximum_face_error':max_face,'maximum_fringe_error':max_fringe,'samples':samples},indent=2))
 print('PASS: all 53 sets sampled; rigid face/fringe errors',max_face,max_fringe,flush=True)
 motion('');scene.camera=cam
 for o in bpy.data.objects:
  if o.name.startswith('REF_'):o.hide_render=True
for name,loc in [('front',(0,-170,158)),('quarter',(65,-170,159)),('opposite',(-65,-170,159)),('profile',(170,-2,157.5)),('left-profile',(-170,-2,157.5)),('high',(45,-160,185))]:
 cam.location=loc;cam.rotation_euler=(Vector((0,-2,157.5))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(OUT/f'{prefix}-{name}.png');bpy.ops.render.render(write_still=True)
if '--expressions' in args:
 mat=face.data.materials[0];shader=next(n for n in mat.node_tree.nodes if n.type=='BSDF_PRINCIPLED');tex=shader.inputs['Base Color'].links[0].from_node;original=tex.image
 for name in ['smile','angry','shocked','closed']:
  tex.image=bpy.data.images['dartz_face_'+name+'.png'];cam.location=(0,-170,158);cam.rotation_euler=(Vector((0,-2,157.5))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(OUT/f'{prefix}-expression-{name}.png');bpy.ops.render.render(write_still=True)
 tex.image=original
if '--motion' in args:
 for selector,frame in [('draw_00c',32),('summon_00c',60),('attack_00d',35),('damage_00b',36),('46',45)]:
  motion(selector);scene.frame_set(frame)
  for o in bpy.data.objects:
   if o.name.startswith('REF_'):o.hide_render=True
  scene.render.resolution_x=1024;scene.render.resolution_y=768
  scene.render.filepath=str(OUT/f'{prefix}-motion-{selector}.png');bpy.ops.render.render(write_still=True)
# Sculpt-only comparison in clay.
motion('');scene.camera=cam
for o in bpy.data.objects:
 if o.name.startswith('REF_'):o.hide_render=True
scene.render.engine='BLENDER_WORKBENCH';scene.render.resolution_x=850;scene.render.resolution_y=850
scene.display.shading.light='STUDIO';scene.display.shading.color_type='SINGLE';scene.display.shading.single_color=(.6,.6,.6);scene.display.shading.show_shadows=True;scene.display.shading.show_cavity=True
for name,loc in [('front',(0,-170,158)),('quarter',(65,-170,159))]:
 cam.location=loc;cam.rotation_euler=(Vector((0,-2,157.5))-cam.location).to_track_quat('-Z','Y').to_euler();scene.render.filepath=str(OUT/f'{prefix}-clay-{name}.png');bpy.ops.render.render(write_still=True)
print('PASS: Blender sculpt review complete; no export, install or game run.',flush=True)
