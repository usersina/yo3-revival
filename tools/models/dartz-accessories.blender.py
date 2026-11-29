"""Dartz accessory refinement. Offline only; preserves the approved non-jewellery meshes."""
import bpy,bmesh,math,json,os,subprocess,collections,shutil
from pathlib import Path
from mathutils import Vector,Quaternion
from mathutils.bvhtree import BVHTree
ROOT=Path(__file__).resolve().parents[2];P=Path(os.environ.get('DARTZ_DETAIL_DIR',ROOT/'logs/models/dartz-accessory-refinement'));P.mkdir(exist_ok=True)
SRC=ROOT/'logs/models/dartz-eye-refinement';MODE=os.environ.get('DARTZ_JEWELRY_MODE','build')

def tree(ob):return BVHTree.FromPolygons([ob.matrix_world@v.co for v in ob.data.vertices],[p.vertices[:] for p in ob.data.polygons],all_triangles=False)
def remove_islands(ob,part,islands):
 d=json.loads((SRC/(part+'-atlas.json')).read_text());old=ob.data
 keep=[i for i,t in enumerate(d['triangles']) if t['island'] not in islands]
 vertices=[tuple(v.co) for v in old.vertices];weights=[[(g.group,g.weight) for g in v.groups] for v in old.vertices];groupnames=[g.name for g in ob.vertex_groups]
 uv=[[tuple(old.uv_layers.active.data[j].uv) for j in old.polygons[i].loop_indices] for i in keep]
 normals=[tuple(old.corner_normals[j].vector) for i in keep for j in old.polygons[i].loop_indices]
 polys=[tuple(old.polygons[i].vertices) for i in keep];mats=list(old.materials)
 me=bpy.data.meshes.new(old.name+' jewelry removed');me.from_pydata(vertices,[],polys);me.update();ob.data=me
 for mat in mats:me.materials.append(mat)
 layer=me.uv_layers.new(name='UVMap')
 attr=me.attributes.new('approved_polygon_index','INT','FACE')
 for poly,xy,idx in zip(me.polygons,uv,keep):
  poly.use_smooth=old.polygons[idx].use_smooth;poly.material_index=old.polygons[idx].material_index;attr.data[poly.index].value=idx
  for li,q in zip(poly.loop_indices,xy):layer.data[li].uv=q
 me.normals_split_custom_set(normals)
 ob.vertex_groups.clear()
 for name in groupnames:ob.vertex_groups.new(name=name)
 for i,groups in enumerate(weights):
  for gid,w in groups:ob.vertex_groups[gid].add([i],w,'REPLACE')
 assert max((v.co-Vector(q)).length for v,q in zip(me.vertices,vertices))==0
 return {'removed_triangles':len(d['triangles'])-len(keep),'kept_triangles':len(keep),'maximum_vertex_change':0,'retained_uvs_and_corner_normals':True}

class Mesh:
 def __init__(self):self.v=[];self.f=[];self.uv=[];self.region=[]
 def add(self,points,faces,uvs=None,region='gold'):
  base=len(self.v);self.v.extend([tuple(p) for p in points]);self.f.extend([tuple(base+i for i in f) for f in faces]);self.uv.extend(uvs or [None]*len(points));self.region.extend([region]*len(points))
 def tube(self,path,r,region='gold',sides=4,closed=False,uvs=None):
  path=[Vector(p) for p in path];v=[];f=[];n=len(path);frames=[];tangents=[]
  for i in range(n):
   T=(path[(i+1)%n]-path[(i-1)%n]).normalized() if closed else (path[min(n-1,i+1)]-path[max(0,i-1)]).normalized();tangents.append(T)
   if i==0:
    hint=min([Vector((1,0,0)),Vector((0,1,0)),Vector((0,0,1))],key=lambda a:abs(a.dot(T)));U=T.cross(hint).normalized()
   else:U=tangents[i-1].rotation_difference(T)@frames[-1];U=(U-T*U.dot(T)).normalized()
   frames.append(U.copy())
  twist=0
  if closed:
   end=tangents[-1].rotation_difference(tangents[0])@frames[-1];twist=math.atan2(tangents[0].dot(end.cross(frames[0])),end.dot(frames[0]))
  for i,p in enumerate(path):
   tangent=tangents[i];U=Quaternion(tangent,twist*i/n)@frames[i];V=tangent.cross(U).normalized()
   for j in range(sides):v.append(p+r*(U*math.cos(j*math.tau/sides)+V*math.sin(j*math.tau/sides)))
  for i in range(n if closed else n-1):
   for j in range(sides):f.append((i*sides+j,i*sides+(j+1)%sides,((i+1)%n)*sides+(j+1)%sides,((i+1)%n)*sides+j))
  if not closed:f.extend([tuple(reversed(range(sides))),tuple((n-1)*sides+j for j in range(sides))])
  self.add(v,f,uvs,region)
 def ring(self,C,U,V,rx,rz,wire,region='gold',n=24,sides=4):
  normal=U.cross(V).normalized();points=[];faces=[]
  for i in range(n):
   a=i*math.tau/n;P=C+U*(rx*math.sin(a))+V*(rz*math.cos(a));radial=(U*math.sin(a)/rx+V*math.cos(a)/rz).normalized()
   for j in range(sides):points.append(P+wire*(radial*math.cos(j*math.tau/sides)+normal*math.sin(j*math.tau/sides)))
  for i in range(n):
   for j in range(sides):faces.append((i*sides+j,i*sides+(j+1)%sides,((i+1)%n)*sides+(j+1)%sides,((i+1)%n)*sides+j))
  self.add(points,faces,region=region)
 def object(self,name,bone,mat):
  me=bpy.data.meshes.new(name);me.from_pydata(self.v,[],self.f);me.update();ob=bpy.data.objects.new(name,me);bpy.data.collections['accessory'].objects.link(ob)
  # Orient each disconnected closed shell outwards and preserve intentionally sharp rim profiles.
  bm=bmesh.new();bm.from_mesh(me);bmesh.ops.recalc_face_normals(bm,faces=bm.faces);bm.to_mesh(me);bm.free();me.update()
  ob.parent=bpy.data.objects['rig'];ob.modifiers.new('YO3 rig','ARMATURE').object=ob.parent;g=ob.vertex_groups.new(name=bone);g.add(list(range(len(me.vertices))),1,'REPLACE');me.materials.append(mat)
  for p in me.polygons:p.use_smooth=True
  layer=me.uv_layers.new(name='UVMap');L=Vector((-.42,-.65,.62)).normalized()
  regions={'gold':(.075,.055),'silver':(.24,.055),'cord':(.40,.055)}
  for poly in me.polygons:
   fixed=all(self.uv[vi] is not None for vi in poly.vertices)
   wrap=fixed and all(self.uv[vi][1]<.05 for vi in poly.vertices) and max(self.uv[vi][0] for vi in poly.vertices)>.9
   for li in poly.loop_indices:
    vi=me.loops[li].vertex_index;reg=self.region[vi];q=self.uv[vi] if fixed else None
    if q is None:
     vv,amp=regions[reg];brightness=max(0,me.vertices[vi].normal.dot(L));q=(.10+.85*brightness+.002*math.sin(vi*2.4),vv+.002*math.cos(vi*2.4))
    elif wrap and q[0]<.1:q=(q[0]+1,q[1])
    layer.data[li].uv=q
  return ob

if MODE=='build':
 for source in SRC.glob('*-albedo.png'):
  if 'pendant' not in source.name:shutil.copy2(source,P/source.name)
 bpy.ops.wm.open_mainfile(filepath=str(SRC/'dartz-detail-studio.blend'))
 face=bpy.data.objects['dartz_sf_face'];hair=bpy.data.objects['dartz_sf_hair'];outfit=bpy.data.objects['dartz_sf_outfit'];oldpendant=bpy.data.objects['dartz_sf_pendant']
 # Extract the existing necklace centreline; the tube has four vertices per cross-section.
 d=json.loads((SRC/'pendant-atlas.json').read_text());ids=set(i for t in d['triangles'] if t['island']==48 for i in t['v']);coords={i:oldpendant.data.vertices[i].co.copy() for i in ids};adj={i:set() for i in ids}
 for i in ids:
  for j in ids:
   if i!=j and (coords[i]-coords[j]).length<.65:adj[i].add(j)
 groups=[];remaining=set(ids)
 while remaining:
  todo=[min(remaining)];group=set()
  while todo:
   i=todo.pop()
   if i in group:continue
   group.add(i);todo.extend(adj[i]-group)
  remaining-=group;groups.append(group)
 assert len(groups)==24 and all(len(g)==4 for g in groups),[len(g) for g in groups]
 centres=[sum((coords[i] for i in g),Vector())/len(g) for g in groups];gid={v:k for k,g in enumerate(groups) for v in g};edges=set()
 for t in d['triangles']:
  if t['island']!=48:continue
  for a,b in zip(t['v'],t['v'][1:]+t['v'][:1]):
   if gid[a]!=gid[b]:edges.add(tuple(sorted((gid[a],gid[b]))))
 neighbours=collections.defaultdict(set)
 for a,b in edges:neighbours[a].add(b);neighbours[b].add(a)
 order=[min(range(24),key=lambda i:centres[i].z)]
 while len(order)<24:order.append(next(i for i in sorted(neighbours[order[-1]]) if i not in order))
 chain=[centres[i] for i in order]
 preservation={'face':remove_islands(face,'face',{99}),'hair':remove_islands(hair,'hair',{100})}
 bpy.data.objects.remove(oldpendant,do_unlink=True)
 headtree=tree(face);coattree=tree(outfit)
 def skin(x,z):
  hit,n,idx,dist=headtree.ray_cast(Vector((x,-50,z)),Vector((0,1,0)))
  if hit is None:raise ValueError(('No forehead surface',x,z))
  return hit,n
 def headpath(theta):
  x=7.6*math.sin(theta);z=162.55-.90*math.cos(theta)
  radial=Vector((math.sin(theta),-math.cos(theta),0));origin=Vector((20*math.sin(theta),-2-20*math.cos(theta),z))
  hit,n,idx,dist=headtree.ray_cast(origin,-radial)
  if hit is None:hit=Vector((x,-2-7.8*math.cos(theta),z));n=radial
  if n.dot(radial)<0:n=-n
  return hit+n*.18,n
 def coat_fit(p,r=.115):
  # The nearest garment surface stays local to the neck. A radial cast from far
  # outside would hit the T-pose arms before reaching the shoulder/neckline.
  hit,n,idx,dist=coattree.find_nearest(p)
  if hit is None:raise ValueError(('No coat under cord',tuple(p)))
  return hit+n*(r+.115)
 def catmull(points,samples):
  result=[];n=len(points)
  for i in range(samples):
   f=i*n/samples;j=int(f);t=f-j;p0,p1,p2,p3=[points[k%n] for k in [j-1,j,j+1,j+2]]
   result.append(.5*((2*p1)+(-p0+p2)*t+(2*p0-5*p1+4*p2-p3)*t*t+(-p0+3*p1-3*p2+p3)*t*t*t))
  return result
 if not (P/'dartz-jewelry-albedo.png').exists() or os.environ.get('DARTZ_REPAINT_JEWELRY')=='1':subprocess.run(['python',str(ROOT/'tools/models/dartz-jewelry-paint.py')],check=True,env=dict(os.environ,DARTZ_DETAIL_DIR=str(P)))
 mat=bpy.data.materials.new('accessoryDartzJewelry');mat.use_nodes=True;nodes=mat.node_tree.nodes;bsdf=next(n for n in nodes if n.type=='BSDF_PRINCIPLED');bsdf.inputs['Roughness'].default_value=1;bsdf.inputs['Specular IOR Level'].default_value=0
 tex=nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(P/'dartz-jewelry-albedo.png'));tex.image.pack();mat.node_tree.links.new(tex.outputs['Color'],bsdf.inputs['Base Color'])
 H=Mesh();X=Vector((1,0,0));Z=Vector((0,0,1))
 # Silver forehead links sit clear of the actual skin, rather than being painted on the hair.
 link_centres=[];chain_frames=[headpath(-.57+k*1.14/18) for k in range(19)]
 for k in range(19):
  t=-.57+k*1.14/18;C,N=chain_frames[k];T=(headpath(t+.002)[0]-headpath(t-.002)[0]).normalized();N=(N-T*N.dot(T)).normalized();U=N.cross(T).normalized()
  angle=math.pi/2 if k%2 else 0;V=U*math.cos(angle)+N*math.sin(angle)
  pitch=max((C-chain_frames[j][0]).length for j in [max(0,k-1),min(18,k+1)]);major=pitch*.5+.145
  H.ring(C,T,V,major,.105,.018,'silver',8,3);link_centres.append(list(C))
 # The back run is hidden beneath the hair; retain a closed, skin-fitted silver strand there.
 hidden=[headpath(t)[0] for t in [.59,.64,.69,.75,.83,.95,1.15,1.5,1.95,2.5,math.pi,3.78,4.33,4.78,5.13,5.33,5.45,5.53,5.59,5.64,math.tau-.59]]
 H.tube(hidden,.025,'silver',3)
 centre_hit,normal=skin(0,159.2);C=Vector((0,centre_hit.y-.20,159.2));N=Vector((0,-1,0))
 # Closed cabochon: a smooth oval outline, domed central surface and closed back.
 v=[];uv=[];f=[];n=24
 for radius,depth in [(1,0),(.72,.14),(1,-.09)]:
  for j in range(n):
   a=j*math.tau/n;x=.72*radius*math.sin(a);z=1.12*radius*math.cos(a);v.append(C+X*x+Z*z+N*depth);uv.append((.25+.23*x/.72,.75+.23*z/1.12))
 for A,B in [(0,1),(2,0)]:
  for j in range(n):f.append((A*n+j,A*n+(j+1)%n,B*n+(j+1)%n,B*n+j))
 v.extend([C+N*.22,C-N*.09]);uv.extend([(.25,.75),(.25,.75)])
 for j in range(n):f.extend([(3*n,n+j,n+(j+1)%n),(3*n+1,2*n+(j+1)%n,2*n+j)])
 H.add(v,f,uv,'silver')
 H.ring(C+N*.035,X,Z,.785,1.19,.065,'silver',24,4)
 # Four small retaining claws.
 for a in [0,math.pi/2,math.pi,3*math.pi/2]:
  p=C+X*(.76*math.sin(a))+Z*(1.17*math.cos(a))+N*.08
  H.tube([p,p-X*(.13*math.sin(a))-Z*(.16*math.cos(a))+N*.04],.045,'silver',4)
 diamond=[]
 for x,z in [(0,161.58),(.27,161.03),(0,160.48),(-.27,161.03)]:
  h,norm=skin(x,z);diamond.append(Vector((x,h.y-.23,z)))
 H.tube(diamond,.048,'silver',4,True)
 head=H.object('dartz_head_jewelry','neck_face',mat)
 # Necklace: a dark cord, smoothly resampled then individually fitted to the garment.
 cord=[coat_fit(q) for q in catmull(chain,72)]
 for q in cord:q.y-=.32*math.exp(-(q.x/2.5)**2-((q.z-133.6)/2.8)**2)
 B=Mesh();B.tube(cord,.105,'cord',4,True)
 anchor=min(cord,key=lambda p:p.z);zc=129.8;angle=math.radians(16);V=Vector((0,math.sin(angle),math.cos(angle)));N=Vector((0,-math.cos(angle),math.sin(angle)))
 hit,_,_,_=coattree.ray_cast(Vector((0,-80,zc)),Vector((0,1,0)));C=Vector((0,hit.y-.20,zc));R=3.12
 # Fit the rigid back of the medallion to the coat folds, with a small physical clearance.
 required=0
 for ri in [0,.5,1]:
  for j in range(64):
   a=j*math.tau/64;q=C+X*(R*ri*math.sin(a))+V*(R*ri*math.cos(a));h,_,_,_=coattree.ray_cast(Vector((q.x,-80,q.z)),Vector((0,1,0)))
   if h:required=max(required,q.y-h.y+.14)
 C.y-=required
 # Bevelled circular setting; front radial UVs supply the engraved circumferential band.
 n=48;v=[];uv=[];f=[]
 for rr,depth,kind in [(3.12,0,'back'),(3.18,.16,'edge'),(3.10,.52,'outer engraving'),(2.64,.55,'inner engraving'),(2.49,.44,'edge'),(2.49,.05,'back')]:
  for j in range(n):
   a=j*math.tau/n;v.append(C+X*(rr*math.sin(a))+V*(rr*math.cos(a))+N*depth)
   uv.append((j/n,.042 if kind=='outer engraving' else .003) if 'engraving' in kind else None)
 for k in range(5):
  for j in range(n):f.append((k*n+j,k*n+(j+1)%n,(k+1)*n+(j+1)%n,(k+1)*n+j))
 f.append(tuple(reversed(range(n))));f.append(tuple(5*n+j for j in range(n)));B.add(v,f,uv,'gold')
 # The flat enamel insert has a separate, uninterrupted planar UV island.
 v=[];uv=[]
 for depth in [.455,.07]:
  for j in range(n):
   a=j*math.tau/n;x=2.47*math.sin(a);z=2.47*math.cos(a);v.append(C+X*x+V*z+N*depth);uv.append((.75+.23*x/2.47,.75+.23*z/2.47))
 v.extend([C+N*.455,C+N*.07]);uv.extend([(.75,.75),(.75,.75)]);f=[]
 for j in range(n):f.extend([(2*n,j,(j+1)%n),(2*n+1,n+(j+1)%n,n+j),(j,n+j,n+(j+1)%n,(j+1)%n)])
 B.add(v,f,uv,'gold')
 # Open bail, oriented across the cord so the cord passes through its centre.
 bailC=anchor.copy();U=Vector((.7071068,.7071068,0));B.ring(bailC,U,Z,.38,.49,.10,'gold',12,4)
 top=C+V*3.1+N*.28;bottom=bailC-Z*.48;B.tube([top,(top+bottom)*.5,bottom],.12,'gold',5)
 necklace=B.object('dartz_necklace','upper_02',mat)
 # Give the hair a small local clearance where it lies over the hidden chain.
 # Moving the hair rather than burying the chain preserves both skin clearance
 # and an uninterrupted headband, without altering the approved face at all.
 base_hair=[v.co.copy() for v in hair.data.vertices];headjewel_tree=tree(head);moved=set()
 for attempt in range(12):
  pairs=headjewel_tree.overlap(tree(hair))
  if not pairs:break
  affected={vi for _,pi in pairs for vi in hair.data.polygons[pi].vertices}
  for vi in affected:
   v=hair.data.vertices[vi];h,norm,idx,dist=headtree.find_nearest(v.co)
   radial=Vector((v.co.x,v.co.y+2,0))
   if norm.dot(radial)<0:norm=-norm
   if (v.co-base_hair[vi]).length<.60:v.co+=norm*.045;moved.add(vi)
  hair.data.update()
 assert not headjewel_tree.overlap(tree(hair)),'Headband/hair clearance remains unresolved'
 preservation['hair']['maximum_vertex_change']=max((v.co-p).length for v,p in zip(hair.data.vertices,base_hair));preservation['hair']['clearance_adjusted_vertices']=sorted(moved)
 (P/'construction.json').write_text(json.dumps({'preserved':preservation,'head_chain_link_centres':link_centres,'necklace_cord_centres':[list(p) for p in cord],'medallion_center':list(C),'medallion_normal':list(N),'source_necklace_centreline_rings':len(chain),'motif':'unicursal hexagram; path 0-4-1-3-5-2-0','animated_or_game_tested':False},indent=2))
 bpy.ops.wm.save_as_mainfile(filepath=str(P/'dartz-accessories-studio.blend'))
 # Fast unlit geometry review with existing approved bakes and the new painted jewellery.
 for ob in bpy.data.objects:
  if ob.type!='MESH' or not ob.name.startswith('dartz_'):continue
  for mat in ob.data.materials:
   output=next(n for n in mat.node_tree.nodes if n.type=='OUTPUT_MATERIAL');nodes=mat.node_tree.nodes
   tex=next(n for n in nodes if n.type=='TEX_IMAGE')
   if mat.name!='accessoryDartzJewelry':
    part={'fleshDartzDetail':'face','hairDartzDetail':'hair','bodyDartzDetail':'outfit','bodyCollarDartzDetail':'collar','ddiskDartzDetail':'disk'}[mat.name]
    tex.image=bpy.data.images.load(str(SRC/('dartz_sf_'+part+'-baked.png')),check_existing=True)
   em=nodes.new('ShaderNodeEmission');mat.node_tree.links.new(tex.outputs['Color'],em.inputs['Color']);mat.node_tree.links.new(em.outputs[0],output.inputs['Surface'])
 bpy.ops.wm.save_as_mainfile(filepath=str(P/'dartz-accessories-preview.blend'))
else:
 bpy.ops.wm.open_mainfile(filepath=str(P/('dartz-accessories-studio.blend' if MODE=='bake' else 'dartz-accessories-unlit.blend')))

if MODE=='bake':
 s=bpy.context.scene;s.cycles.samples=128;s.render.bake.margin=12;s.render.bake.use_clear=True;made=[]
 selected=os.environ.get('DARTZ_BAKE_PARTS','face,hair,outfit').split(',');clean=[]
 for name in ['dartz_sf_'+p for p in selected]:
  ob=bpy.data.objects[name];targets=[]
  for mat in ob.data.materials:
   if mat.name=='accessoryDartzJewelry' and name=='dartz_necklace':continue
   size=1024 if mat.name.startswith('flesh') else 512 if mat.name.startswith(('hair','bodyDartz','accessory')) else 256
   key={'fleshDartzDetail':'face','hairDartzDetail':'hair','bodyDartzDetail':'outfit','bodyCollarDartzDetail':'collar'}[mat.name]
   clean.append(key)
   nodes=mat.node_tree.nodes;im=bpy.data.images.new(mat.name+' Bake',width=size,height=size,alpha=False);im.filepath_raw=str(P/('dartz_sf_'+key+'-baked.png'));im.file_format='PNG';node=nodes.new('ShaderNodeTexImage');node.image=im
   for nd in nodes:nd.select=False
   node.select=True;nodes.active=node;targets.append((mat,node,im));made.append((mat,node,im))
  # Bake the two disjoint jewellery pieces together onto their shared atlas.
  bpy.ops.object.select_all(action='DESELECT');ob.hide_set(False);ob.select_set(True);bpy.context.view_layer.objects.active=ob
  if name=='dartz_head_jewelry':bpy.data.objects['dartz_necklace'].select_set(True)
  if not targets:continue
  bpy.ops.object.bake(type='DIFFUSE',pass_filter={'COLOR','DIRECT','INDIRECT'})
  for mat,node,im in targets:im.save();im.pack()
  print('BAKED',name,flush=True)
 subprocess.run(['python',str(ROOT/'tools/models/dartz-detail-clean-bake.py')],check=True,env=dict(os.environ,DARTZ_DETAIL_DIR=str(P),DARTZ_CLEAN_PARTS=','.join(clean)))
 for mat,node,im in made:
  im.unpack(method='REMOVE');im.source='FILE';im.reload();im.pack()
  em=mat.node_tree.nodes.new('ShaderNodeEmission');output=next(n for n in mat.node_tree.nodes if n.type=='OUTPUT_MATERIAL');mat.node_tree.links.new(node.outputs['Color'],em.inputs['Color']);mat.node_tree.links.new(em.outputs[0],output.inputs['Surface'])
 mat=bpy.data.materials['accessoryDartzJewelry'];nodes=mat.node_tree.nodes;tex=next(n for n in nodes if n.type=='TEX_IMAGE');em=nodes.new('ShaderNodeEmission');output=next(n for n in nodes if n.type=='OUTPUT_MATERIAL');mat.node_tree.links.new(tex.outputs['Color'],em.inputs['Color']);mat.node_tree.links.new(em.outputs[0],output.inputs['Surface'])
 for name,key in [('bodyDartzDetail','outfit'),('bodyCollarDartzDetail','collar')]:
  mat=bpy.data.materials[name]
  if any(m==mat for m,node,im in made):continue
  nodes=mat.node_tree.nodes;tex=nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(P/('dartz_sf_'+key+'-baked.png')));tex.image.pack();em=nodes.new('ShaderNodeEmission');output=next(n for n in nodes if n.type=='OUTPUT_MATERIAL');mat.node_tree.links.new(tex.outputs['Color'],em.inputs['Color']);mat.node_tree.links.new(em.outputs[0],output.inputs['Surface'])
 # Disk shading is unchanged.
 mat=bpy.data.objects['dartz_sf_disk'].data.materials[0];nodes=mat.node_tree.nodes;tex=nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(SRC/'dartz_sf_disk-baked.png'));tex.image.pack();em=nodes.new('ShaderNodeEmission');output=next(n for n in nodes if n.type=='OUTPUT_MATERIAL');mat.node_tree.links.new(tex.outputs['Color'],em.inputs['Color']);mat.node_tree.links.new(em.outputs[0],output.inputs['Surface'])
 bpy.ops.wm.save_as_mainfile(filepath=str(P/'dartz-accessories-unlit.blend'))
if os.environ.get('DARTZ_SKIP_RENDER')=='1':raise SystemExit(0)
s=bpy.context.scene;cam=s.camera;s.cycles.samples=8
prefix='preview' if MODE=='build' else 'after'
def render(name,pos,target,scale):
 cam.location=pos;cam.rotation_euler=(Vector(target)-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=scale;s.render.resolution_x=s.render.resolution_y=1000;s.render.filepath=str(P/(prefix+'-'+name+'.png'));bpy.ops.render.render(write_still=True)
render('bust-front',(0,-190,144),(0,-1,139),78)
render('bust-quarter',(85,-185,148),(0,-1,139),78)
render('head-front',(0,-180,162),(0,-5,160.7),12)
render('head-side',(50,-65,164),(0,-5,161),15)
render('pendant-front',(0,-190,130),(0,-13,130),15)
render('pendant-side',(40,-55,132),(0,-13,131),16)
if MODE!='build':
 render('figure-front',(0,-250,93),(0,0,88),190)
 render('figure-side',(230,-70,100),(0,0,88),190)
 render('figure-back',(0,250,93),(0,0,88),190)
 # Save with a useful review camera rather than the final back view.
 cam.location=(0,-190,144);cam.rotation_euler=(Vector((0,-1,139))-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=78
 bpy.ops.wm.save_as_mainfile(filepath=str(P/'dartz-accessories-unlit.blend'))
 bpy.ops.wm.open_mainfile(filepath=str(SRC/'dartz-detail-unlit.blend'));s=bpy.context.scene;cam=s.camera;s.cycles.samples=8;prefix='before'
 render('head-front',(0,-180,162),(0,-5,160.7),12)
 render('pendant-front',(0,-190,130),(0,-13,130),15)
