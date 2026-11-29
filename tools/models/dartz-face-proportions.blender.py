"""Focused, reversible static face and forehead-chain refinement from anime stills."""
import bpy,math,json,os,subprocess,collections
from pathlib import Path
import numpy as np
from mathutils import Vector,Matrix
from mathutils.bvhtree import BVHTree
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'logs/models/dartz-face-proportions';SRC=P.parent/'dartz-shoulder-edge-refinement'
# The latest eye crop specifies a tapered four-sided opening. These are
# source-sculpt seam landmarks, mapped to straight upper/lower/outer edges.
EYE_UPPER=np.array([(.01117,.92342),(.01648,.92746),(.02225,.93064),(.02971,.93255),(.03649,.93310)])
EYE_LOWER=np.array([(.01104,.91916),(.01568,.91905),(.02122,.91910),(.02901,.92040),(.03328,.92389),(.03649,.93310)])
MARKUP=json.loads((P/'markup-measurements.json').read_text());MAP=MARKUP['mapping'];PIXEL_SCALE=MAP['units_per_pixel']
def map_pixel(q):return np.array([.01117+(q[0]-50)*PIXEL_SCALE,.92342+(201-q[1])*PIXEL_SCALE])
INNER_TOP,INNER_BOTTOM,OUTER_BOTTOM,OUTER_TOP=[map_pixel(q) for q in MARKUP['eye_corners_pixels']]
TARGET_UPPER=EYE_UPPER.copy()
for i,(x,z) in enumerate(EYE_UPPER):
 u=(x-EYE_UPPER[0,0])/(EYE_UPPER[-1,0]-EYE_UPPER[0,0]);TARGET_UPPER[i]=INNER_TOP*(1-u)+OUTER_TOP*u
TARGET_LOWER=EYE_LOWER.copy()
for i,(x,z) in enumerate(EYE_LOWER):
 if i<=3:
  u=(x-EYE_LOWER[0,0])/(EYE_LOWER[3,0]-EYE_LOWER[0,0]);TARGET_LOWER[i]=INNER_BOTTOM*(1-u)+OUTER_BOTTOM*u
 else:
  u=(z-EYE_LOWER[3,1])/(EYE_LOWER[-1,1]-EYE_LOWER[3,1]);TARGET_LOWER[i]=OUTER_BOTTOM*(1-u)+OUTER_TOP*u
EYE_CONTROLS=np.vstack((EYE_UPPER,EYE_LOWER[:-1]));EYE_TARGETS=np.vstack((TARGET_UPPER,TARGET_LOWER[:-1]))
def kernel(r):
 q=np.maximum(0,1-r);return q**4*(4*r+1)
EYE_COEFFICIENTS=np.linalg.solve(kernel(np.linalg.norm(EYE_CONTROLS[:,None]-EYE_CONTROLS[None,:],axis=-1)/.015),EYE_TARGETS-EYE_CONTROLS)
def deform(p):
 x,y,z=p;front=np.clip((-y-.030)/.015,0,1)*np.clip((.919-z)/.003,0,1);ax=abs(x)
 mouth=math.exp(-((z-.893)/.0042)**4-(ax/.018)**6)*front
 nx=x*(1-.23*mouth)
 jaw=math.exp(-((z-.886)/.009)**2)*front
 nx*=1-.035*jaw
 nose=math.exp(-((z-.906)/.008)**4-(ax/.010)**4)*front
 nx*=1-.15*nose
 ny=y+.00055*math.exp(-((z-.8917)/.0016)**2-(ax/.010)**4)*front
 tip=math.exp(-((z-.9065)/.0025)**2-(ax/.0038)**2)*front
 ny-=.00045*tip;nz=z-.00035*tip
 # Compact smooth cage deformation carries the adjoining eyelid skin along.
 eye_delta=kernel(np.linalg.norm(EYE_CONTROLS-[ax,z],axis=-1)/.015)@EYE_COEFFICIENTS
 eye_weight=np.clip((ax-.006)/.004,0,1)*np.clip((-y-.030)/.015,0,1)
 nx+=eye_delta[0]*eye_weight*(1 if x>=0 else -1);nz+=eye_delta[1]*eye_weight
 return np.array([nx,ny,nz])
def jacobian(p):
 eps=1e-6;columns=[]
 for axis in range(3):
  delta=np.zeros(3);delta[axis]=eps;columns.append((deform(p+delta)-deform(p-delta))/(2*eps))
 return np.array(columns).T

def refine_face():
 ob=bpy.data.objects['dartz_sf_face'];me=ob.data;old=np.array([list(v.co) for v in me.vertices]);source=(old-[0,0,1.35])/168;new=np.array([deform(p) for p in source]);transforms=[np.linalg.inv(jacobian(p)).T for p in source];normals=[]
 for loop,normal in zip(me.loops,me.corner_normals):
  q=transforms[loop.vertex_index]@np.array(normal.vector);normals.append((q/np.linalg.norm(q)).tolist())
 for v,p in zip(me.vertices,new):v.co=Vector(p*168+[0,0,1.35])
 me.update();me.normals_split_custom_set(normals)
 return {'vertices_before':source.tolist(),'vertices_after':new.tolist(),'max_delta_game_units':float(np.linalg.norm(new-source,axis=-1).max()*168),'changed_vertices':int((np.linalg.norm(new-source,axis=-1)>1e-8).sum())}
def tree(ob):return BVHTree.FromPolygons([ob.matrix_world@v.co for v in ob.data.vertices],[p.vertices[:] for p in ob.data.polygons],all_triangles=False)
def refine_jewellery():
 ob=bpy.data.objects['dartz_head_jewelry'];m=ob.data;skin=tree(bpy.data.objects['dartz_sf_face']);adj=collections.defaultdict(set)
 for e in m.edges:a,b=e.vertices;adj[a].add(b);adj[b].add(a)
 groups=[];remaining=set(range(len(m.vertices)))
 while remaining:
  pending=[min(remaining)];group=set()
  while pending:
   i=pending.pop()
   if i in group:continue
   group.add(i);pending.extend(adj[i]-group)
  remaining-=group;groups.append(sorted(group))
 original=[v.co.copy() for v in m.vertices];normal_before=[n.vector.copy() for n in m.corner_normals];rotations={};report=[]
 for ids in groups:
  C=sum((original[i] for i in ids),Vector())/len(ids);rot=Matrix.Identity(3)
  if len(ids)==24:
   drop=.80*math.exp(-(C.x/2.0)**2);slope=2*.80*C.x/(2.0**2)*math.exp(-(C.x/2.0)**2)
   rot=Matrix.Rotation(-math.atan(slope),3,'Y');label='chain link'
  elif len(ids)==63:continue # Concealed back strand is unchanged.
  else:
   drop=.75;label='central setting and connector'
   if len(ids)==16:rot=Matrix.Diagonal((1.5,1.,1.)) # Balanced diamond connector, matching the stills.
  points=[C+rot@(original[i]-C)+Vector((0,0,-drop)) for i in ids];clearance=0.
  for q in points:
   hit,n,idx,dist=skin.ray_cast(Vector((q.x,-50,q.z)),Vector((0,1,0)))
   if hit:clearance=max(clearance,q.y-hit.y+.035)
  for i,q in zip(ids,points):m.vertices[i].co=q-Vector((0,clearance,0));rotations[i]=rot.inverted().transposed()
  report.append({'part':label,'vertices':len(ids),'drop':drop,'forward_clearance_adjustment':clearance})
 m.update();m.normals_split_custom_set([(rotations.get(loop.vertex_index,Matrix.Identity(3))@n).normalized() for loop,n in zip(m.loops,normal_before)])
 return report

def bind_texture(mat,path,unlit):
 output=next(n for n in mat.node_tree.nodes if n.type=='OUTPUT_MATERIAL');shader=output.inputs['Surface'].links[0].from_node
 tex=mat.node_tree.nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(path),check_existing=False);tex.image.pack();mat.node_tree.links.new(tex.outputs['Color'],shader.inputs['Color' if unlit else 'Base Color'])
 return tex

bpy.ops.wm.open_mainfile(filepath=str(SRC/'dartz-shoulder-edge-studio.blend'));face_report=refine_face();jewellery_report=refine_jewellery()
d=json.loads((P.parent/'dartz-eye-refinement/face-atlas.json').read_text());d['paint_vertices']=face_report['vertices_after']
# Normal transport retains the supplied sculpt's intended smooth/sharp boundaries.
d['normals']=[(lambda q:(q/np.linalg.norm(q)).tolist())(np.linalg.inv(jacobian(np.array(p))).T@np.array(n)) for p,n in zip(face_report['vertices_before'],d['normals'])]
d['gaze']={'space':'measured red-contour ellipses, mirrored head coordinates','iris_center':MARKUP['iris']['center_head'],'pupil_center':MARKUP['pupil']['center_head']}
d['traced_iris']=MARKUP['iris'];d['traced_pupil']=MARKUP['pupil']
d['feature_landmarks']={'upper':TARGET_UPPER.tolist(),'lower':TARGET_LOWER.tolist(),'brow':[[x,float(np.interp(x,[.0085,.037],[.9262,.9380]))] for x in [.0085,.014,.022,.031,.037]]}
d['eye_outline']={'shape':'four-sided opening measured from the user red contour','source':'reference-red-green-markup.png','mapping':MAP,'inner_edge':'short, slightly slanted','upper_edge':'straight diagonal','lower_edge':'long, nearly level','outer_edge':'straight slant','source_controls':EYE_CONTROLS.tolist(),'target_controls':EYE_TARGETS.tolist()}
(P/'face-atlas.json').write_text(json.dumps(d));(P/'proportion-changes.json').write_text(json.dumps({'offline_only':True,'checkpoint_commit':'b8c9b3a','face':{k:v for k,v in face_report.items() if not k.startswith('vertices_')},'eyes':{'iris':d['traced_iris'],'pupil':d['traced_pupil']},'eye_outline':d['eye_outline'],'head_jewellery':jewellery_report,'preserved':'topology, UVs, weights, hair, clothes, necklace and disk','references':['user-supplied anime close-up A','user-supplied anime close-up B'],'no_reference_pixels_sampled':True},indent=2))
subprocess.run(['python',str(ROOT/'tools/models/dartz-face-proportions-paint.py')],check=True)
face=bpy.data.objects['dartz_sf_face'];mat=face.data.materials[0];albedo=bind_texture(mat,P/'dartz_sf_face-albedo.png',False)
bpy.ops.wm.save_as_mainfile(filepath=str(P/'dartz-face-proportions-studio.blend'))
scene=bpy.context.scene;scene.cycles.samples=64;scene.render.bake.margin=8
size=albedo.image.size[:];image=bpy.data.images.new('Dartz refined face baked',width=size[0],height=size[1],alpha=False);image.filepath_raw=str(P/'dartz_sf_face-baked.png');image.file_format='PNG';target=mat.node_tree.nodes.new('ShaderNodeTexImage');target.image=image
for node in mat.node_tree.nodes:node.select=False
target.select=True;mat.node_tree.nodes.active=target
bpy.ops.object.select_all(action='DESELECT');face.hide_set(False);face.select_set(True);bpy.context.view_layer.objects.active=face;bpy.ops.object.bake(type='DIFFUSE',pass_filter={'COLOR','DIRECT','INDIRECT'});image.save()
subprocess.run(['python',str(ROOT/'tools/models/dartz-detail-clean-bake.py')],check=True,env=dict(os.environ,DARTZ_DETAIL_DIR=str(P),DARTZ_CLEAN_PARTS='face'))
bpy.ops.wm.open_mainfile(filepath=str(SRC/'dartz-shoulder-edge-unlit.blend'));refine_face();refine_jewellery();bind_texture(bpy.data.objects['dartz_sf_face'].data.materials[0],P/'dartz_sf_face-baked.png',True)
scene=bpy.context.scene;scene.cycles.samples=8;cam=scene.camera;scene.render.resolution_x=scene.render.resolution_y=1000
for name,pos,tar,scale in [('face-front',(0,-170,158),(0,-2,157.5),32),('face-quarter',(60,-170,160),(0,-2,157.5),32),('eyes',(0,-170,157.5),(0,-2,157.5),18),('face-profile',(145,-75,160),(0,-2,157.5),32),('bust',(65,-185,148),(0,-1,139),78)]:
 cam.location=pos;cam.rotation_euler=(Vector(tar)-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=scale;scene.render.filepath=str(P/('after-'+name+'.png'));bpy.ops.render.render(write_still=True)
cam.location=(0,-170,158);cam.rotation_euler=(Vector((0,-2,157.5))-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=32;bpy.ops.wm.save_as_mainfile(filepath=str(P/'dartz-face-proportions-unlit.blend'))
print('Completed focused facial proportions and forehead-chain revision')
