"""Offline clothing refinement, retaining the approved face, hair and jewellery.
Build/repaint, then bake only the outfit. Never installs or runs game poses.
"""
import bpy,json,os,math,shutil,subprocess
from pathlib import Path
from mathutils import Vector
from mathutils.bvhtree import BVHTree
ROOT=Path(__file__).resolve().parents[2];P=ROOT/'logs/models/dartz-clothing-refinement';SRC=P.parent/'dartz-accessory-refinement';ATLAS=P.parent/'dartz-eye-refinement'
HEIGHT=[(.000439,1),(.2332,46),(.49,83),(.6345,103),(.79,133),(.835,141.35),(.871,147),(.925,158.4),(1.024112,173.4)]
def height(z):
 for (a,b),(c,e) in zip(HEIGHT,HEIGHT[1:]):
  if z<=c:return b+(z-a)/(c-a)*(e-b)
 return HEIGHT[-1][1]
def smooth(x):
 x=max(0,min(1,x));return x*x*(3-2*x)
def add_boot_clasps(ob,d,source):
 """Four original closed chamfered metal frames, fitted to source boot surfaces."""
 import bmesh
 me=ob.data;verts=[v.co.copy() for v in me.vertices];faces=[list(p.vertices) for p in me.polygons];meta=d['triangles'];weights=[[(g.group,g.weight) for g in v.groups] for v in me.vertices];names=[g.name for g in ob.vertex_groups];uvs=[[list(me.uv_layers.active.data[i].uv) for i in p.loop_indices] for p in me.polygons];norms=[[me.corner_normals[i].vector.copy() for i in p.loop_indices] for p in me.polygons];mats=[p.material_index for p in me.polygons]
 for side,isl in [(1,40),(-1,44)]:
  fs=[p.vertices[:] for p,t in zip(me.polygons,meta) if t['island']==isl];ids={i for f in fs for i in f};tree=BVHTree.FromPolygons(verts,fs,all_triangles=True);N=Vector((side*.65,-.76,0)).normalized();U=Vector((.76,side*.65,0)).normalized();Z=Vector((0,0,1));axis=Vector((side*11.8,3.3,0))
  for z in [36.4,31.1]:
   path=[];r=1.55;c=.30
   for u,h in [(-r+c,-r),(r-c,-r),(r,-r+c),(r,r-c),(r-c,r),(-r+c,r),(-r,r-c),(-r,-r+c)]:
    origin=axis+U*u+Z*(z+h)+N*20;hit,normal,idx,dist=tree.ray_cast(origin,-N,40)
    if hit is None:raise RuntimeError(('boot frame misses boot',side,z,u,h))
    path.append(hit+N*.60)
   base=len(verts)
   for j,q in enumerate(path):
    T=(path[(j+1)%8]-path[(j-1)%8]).normalized();A=(N-T*T.dot(N)).normalized();B=T.cross(A).normalized()
    for k in range(4):
     pt=q+.20*(math.cos(k*math.pi/2)*A+math.sin(k*math.pi/2)*B);verts.append(pt);source.append(pt/168);near=min(ids,key=lambda vi:(verts[vi]-pt).length_squared);weights.append(weights[near][:])
   for j in range(8):
    for k in range(4):
     a=base+j*4+k;b=base+((j+1)%8)*4+k;c1=base+((j+1)%8)*4+(k+1)%4;e=base+j*4+(k+1)%4
     for f in [[a,b,c1],[a,c1,e]]:
      faces.append(f);meta.append({'v':f,'uv':[[0,0]]*3,'kind':'metal','island':210});uvs.append([[0,0]]*3);norms.append(None);mats.append(1)
 new=bpy.data.meshes.new('Dartz source garment and original boot clasps');new.from_pydata(verts,[],faces);new.update();ob.data=new
 for m in me.materials:new.materials.append(m)
 bm=bmesh.new();bm.from_mesh(new);bm.faces.ensure_lookup_table();bmesh.ops.recalc_face_normals(bm,faces=[f for f in bm.faces if f.index>=len(me.polygons)]);bm.to_mesh(new);bm.free();new.update();layer=new.uv_layers.new(name='UVMap');cn=[]
 for poly,t,q,ns,mat in zip(new.polygons,meta,uvs,norms,mats):
  poly.material_index=mat;poly.use_smooth=t['island']!=210
  for li in poly.loop_indices:
   k=t['v'].index(new.loops[li].vertex_index);layer.data[li].uv=q[k];cn.append(tuple(ns[k]) if ns else tuple(poly.normal))
  t['v']=list(poly.vertices)
 new.normals_split_custom_set(cn);ob.vertex_groups.clear()
 for name in names:ob.vertex_groups.new(name=name)
 for vi,groups in enumerate(weights):
  for gid,w in groups:ob.vertex_groups[gid].add([vi],w,'REPLACE')
 d['vertices']=[list(v) for v in source];return d

def unwrap_secondary(ob,d):
 # One dedicated region for collar and source shoulder rim; another for clasps.
 secondary={13,14,15,16,17,18,19,20,21,28,29,30,31,32,33,34,35,36,210}
 bpy.ops.object.select_all(action='DESELECT');ob.select_set(True);bpy.context.view_layer.objects.active=ob;bpy.context.tool_settings.mesh_select_mode=(False,False,True)
 for hardware in [False,True]:
  for p,t in zip(ob.data.polygons,d['triangles']):
   p.material_index=int(t['island'] in secondary);p.select=(t['island']==210 if hardware else t['island'] in secondary and t['island']!=210)
  bpy.ops.object.mode_set(mode='EDIT');bpy.ops.mesh.select_mode(type='FACE');bpy.ops.uv.smart_project(angle_limit=math.radians(65),island_margin=.025,area_weight=.3);bpy.ops.object.mode_set(mode='OBJECT')
  for poly,t in zip(ob.data.polygons,d['triangles']):
   chosen=t['island']==210 if hardware else t['island'] in secondary and t['island']!=210
   if chosen:
    for li in poly.loop_indices:
     q=ob.data.uv_layers.active.data[li].uv;q.x=.02+.96*q.x;q.y=(.015+.145*q.y) if hardware else .19+.79*q.y
 for p,t in zip(ob.data.polygons,d['triangles']):t['material']=p.material_index;t['uv']=[list(ob.data.uv_layers.active.data[li].uv) for li in p.loop_indices]

MODE=os.environ.get('DARTZ_CLOTHING_MODE','build');P.mkdir(exist_ok=True)
if MODE=='build':
 bpy.ops.wm.open_mainfile(filepath=str(SRC/'dartz-accessories-studio.blend'))
 for f in SRC.glob('*.png'):
  if 'albedo' in f.name or 'baked' in f.name:shutil.copy2(f,P/f.name)
 for part in ['outfit','collar']:shutil.copy2(ATLAS/(part+'-atlas.json'),P/(part+'-atlas.json'))
 ob=bpy.data.objects['dartz_sf_outfit'];d=json.loads((P/'outfit-atlas.json').read_text());source=[Vector(p) for p in d['vertices']];old=[v.co.copy() for v in ob.data.vertices];oldnorm=[n.vector.copy() for n in ob.data.corner_normals];changed=set()
 # The coloured sleeve binding continues under the arm and around the back.
 for t in d['triangles']:
  if t['island'] in [15,16,17,18,30,31,32,33,37]:t['kind']='blue'
  if t['island'] in [21,34]:t['kind']='white'
 # Keep the original curved blue shoulder rim. Blend the top of the sleeve
 # back toward the source shoulder cap instead of rotating its root into it.
 for island in [6,22]:
  ids={i for t in d['triangles'] if t['island']==island for i in t['v']}
  for vi in ids:
   v=ob.data.vertices[vi];q=source[vi];hold=smooth((q.z-.776)/.04)*smooth((.18-abs(q.x))/.04)
   if hold>0:
    target=Vector((q.x*168,q.y*168,height(q.z)));v.co=v.co.lerp(target,hold);changed.add(vi)
 # Surface-following applique: reduce the old inflated motif to shallow relief.
 base=BVHTree.FromPolygons([v.co for v in ob.data.vertices],[p.vertices[:] for p,t in zip(ob.data.polygons,d['triangles']) if t['island']==0],all_triangles=True)
 motif={vi for t in d['triangles'] if t['island'] in [2,3,4,5,47] for vi in t['v']}
 depths={i:[-source[vi].y for t in d['triangles'] if t['island']==i for vi in t['v']] for i in [2,3,4,5,47]}
 motif_island={vi:t['island'] for t in d['triangles'] if t['island'] in depths for vi in t['v']}
 for vi in motif:
  v=ob.data.vertices[vi];hit,n,idx,dist=base.ray_cast(Vector((v.co.x,-60,v.co.z)),Vector((0,1,0)),100)
  if hit is not None:
   ds=depths[motif_island[vi]];fraction=(-source[vi].y-min(ds))/max(max(ds)-min(ds),1e-7);v.co.y=hit.y-.045-.05*fraction;changed.add(vi)
 # Lengthen the pointed front tails, retaining the source's shorter back hem.
 coat={vi for t in d['triangles'] if t['island']==141 for vi in t['v']}
 hem_ids=set()
 for tri in d['triangles']:
  if tri['island']!=141:continue
  a,b,c=[source[i] for i in tri['v']];normal=(b-a).cross(c-a).normalized()
  if normal.z<-.6 and (a.z+b.z+c.z)/3<.24:hem_ids.update(tri['v'])
 hem=[old[i] for i in hem_ids]
 def angle(q):return math.atan2(q.x,q.y-5)
 def adist(a,b):return abs(math.atan2(math.sin(a-b),math.cos(a-b)))
 for vi in coat:
  v=ob.data.vertices[vi];q=old[vi]
  if q.z>=54:continue
  candidates=sorted(hem,key=lambda h:adist(angle(h),angle(q)))[:1]
  h=min(candidates,key=lambda h:h.z);hz=h.z
  back=max(0,min(1,(h.y+7)/40));target=3.0+32.0*back**.9+.6*max(0,hz-25.58)*(1-back);t=max(0,min(1,(54-q.z)/(54-hz)))
  v.co.z=q.z-(hz-target)*t**1.2;changed.add(vi)
 # White rolled boot cuffs sit outside the white trouser legs.
 for vi in {i for t in d['triangles'] if t['island'] in [40,44] for i in t['v']}:
  v=ob.data.vertices[vi];q=v.co.copy();amount=.70*smooth((q.z-39.5)/1.3)
  if amount:
   center=Vector((11.8 if q.x>0 else -11.8,3.3,q.z));rad=q-center
   if rad.length>0:v.co+=rad.normalized()*amount;changed.add(vi)
 ob.data.update()
 # Recompute only normals incident to altered garment vertices. Unchanged parts
 # keep their accepted custom normals, including the face in its separate mesh.
 ns=[]
 for poly in ob.data.polygons:
  for li in poly.loop_indices:
   vi=ob.data.loops[li].vertex_index
   if vi in changed:
    v=ob.data.vertices[vi]
    if d['triangles'][poly.index]['island'] in [2,3,4,5,47]:n=v.normal
    elif poly.normal.y<-.3 and v.co.z>140:n=Vector((0,-1,.15)).normalized()
    else:n=v.normal
    ns.append(tuple(n))
   else:ns.append(tuple(oldnorm[li]))
 ob.data.normals_split_custom_set(ns)
 d=add_boot_clasps(ob,d,source)
 unwrap_secondary(ob,d)
 # Classify the source coat shell before giving its inside and outside
 # continuous cylindrical UVs; tiny automatic islands made the trim shimmer.
 for t in d['triangles']:
  if t['island']!=141:continue
  q=[source[i] for i in t['v']];n=(q[1]-q[0]).cross(q[2]-q[0]).normalized();c=sum(q,Vector())/3
  t['hem_cap']=n.z<-.6 and c.z<.24
  t['opening_cap']=c.y<-.075 and abs(n.x)>.8 and n.x*c.x<0
  t['lining']=n.dot(Vector((c.x,c.y-.025,0)).normalized())<-.20 and not t['hem_cap'] and not t['opening_cap']
 # Reserve half the 1024 atlas for torso and tabard fronts. The previous
 # automatic packing gave the entire chest only about 100 pixels across.
 uv=ob.data.uv_layers.active.data
 for poly,t in zip(ob.data.polygons,d['triangles']):
  if poly.material_index==1:continue
  t['original_uv']=t['uv']
  front=poly.normal.y<-.45
  for li in poly.loop_indices:
   s=source[ob.data.loops[li].vertex_index];old_uv=uv[li].uv.copy()
   if t['island']==12 and front:q=(.52+(s.x+.1165)/.233*.22,.53+(s.z-.654)/.211*.44)
   elif t['island']==0 and front:
    q=(.52+(s.x+.061)/.122*.19,.025+(s.z-.246)/.389*.47)
   elif t['island']==141 and not (t['hem_cap'] or t['opening_cap']):
    a=math.atan2(s.x,s.y-.025)
    if sum(source[i].x for i in t['v'])<0 and a>math.pi*.8:a-=2*math.pi
    z=ob.data.vertices[ob.data.loops[li].vertex_index].co.z
    q=(.76+(a+math.pi)/(2*math.pi)*.22,(.025 if t['lining'] else .52)+(z-2)/103*.445)
   else:q=(old_uv.x*.49,old_uv.y)
   uv[li].uv=q
  t['uv']=[list(uv[li].uv) for li in poly.loop_indices]
 # Distances to the actual coat opening caps and bottom rim, measured after
 # reshaping, keep the new blue binding attached to the three-dimensional hem.
 segments=set()
 for t in d['triangles']:
  if t['island']!=141:continue
  q=[source[i] for i in t['v']];normal=(q[1]-q[0]).cross(q[2]-q[0]).normalized();c=sum(q,Vector())/3
  hemcap=normal.z<-.6 and c.z<.24
  opening=c.y<-.075 and abs(normal.x)>.8 and normal.x*c.x<0
  t['lining']=normal.dot(Vector((c.x,c.y-.025,0)).normalized())<-.20 and not hemcap and not opening
  if hemcap or opening:
   for a,b in zip(t['v'],t['v'][1:]+t['v'][:1]):segments.add(tuple(sorted((a,b))))
 distances=[1000.0]*len(source)
 for vi in coat:
  q=ob.data.vertices[vi].co
  for a,b in segments:
   A=ob.data.vertices[a].co;v=ob.data.vertices[b].co-A;fraction=max(0,min(1,(q-A).dot(v)/max(v.length_squared,1e-12)));distances[vi]=min(distances[vi],(q-A-v*fraction).length)
 d['coat_edge_segments']=[[list(ob.data.vertices[a].co),list(ob.data.vertices[b].co)] for a,b in sorted(segments)]
 d['coat_edge_distance']=distances;d['world_vertices']=[list(v.co) for v in ob.data.vertices];d['world_normals']=[list(v.normal) for v in ob.data.vertices];d['size']=1024
 (P/'outfit-atlas.json').write_text(json.dumps(d))
 collar=dict(d,part='collar',name='dartz_sf_collar',size=512,triangles=[t for t,p in zip(d['triangles'],ob.data.polygons) if p.material_index==1],polygon_indices=[p.index for p in ob.data.polygons if p.material_index==1])
 (P/'collar-atlas.json').write_text(json.dumps(collar))
 subprocess.run(['python',str(ROOT/'tools/models/dartz-clothing-paint.py')],check=True)
 for key,name in [('outfit','bodyDartzDetail'),('collar','bodyCollarDartzDetail')]:
  mat=bpy.data.materials[name];nodes=mat.node_tree.nodes;shader=next(n for n in nodes if n.type=='BSDF_PRINCIPLED');output=next(n for n in nodes if n.type=='OUTPUT_MATERIAL');mat.node_tree.links.new(shader.outputs[0],output.inputs[0]);tex=nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(P/('dartz_sf_'+key+'-albedo.png')));tex.image.pack();mat.node_tree.links.new(tex.outputs[0],shader.inputs['Base Color'])
 # Lift the centre-back hem toward knee level after painting, retaining the
 # continuous UV layout. The long side tails and all approved upper parts stay.
 keepnorm=[n.vector.copy() for n in ob.data.corner_normals];lifted=set()
 for vi in coat:
  v=ob.data.vertices[vi];q=v.co.copy();back=max(0,min(1,(q.y+7)/40));amount=12*back*max(0,min(1,(54-q.z)/19))
  if amount:v.co.z+=amount;lifted.add(vi);changed.add(vi)
 ob.data.update();ns=[]
 for poly in ob.data.polygons:
  for li in poly.loop_indices:
   vi=ob.data.loops[li].vertex_index;ns.append(tuple(ob.data.vertices[vi].normal if vi in lifted else keepnorm[li]))
 ob.data.normals_split_custom_set(ns)
 (P/'construction.json').write_text(json.dumps({'clothing_vertices_changed':sorted(changed),'maximum_clothing_vertex_change':max((v.co-p).length for v,p in zip(list(ob.data.vertices)[:len(old)],old)),'topology_unchanged':False,'shoulder_panels_rebuilt':False,'source_shoulder_geometry_preserved':True,'shoulder_trim_path':'original curved rim and sleeve fold restored; sleeve root conversion blended','original_boot_clasps_added':4,'coat_lower_hem_extended':True,'centre_back_hem_lifted':12,'outfit_uv_repacked_for_front_detail':True,'preserved_objects':['dartz_sf_face','dartz_sf_hair','dartz_head_jewelry','dartz_necklace','dartz_sf_disk'],'source':'https://www.yugioh.com/characters/dartz','offline_only':True},indent=2))
 bpy.ops.wm.save_as_mainfile(filepath=str(P/'dartz-clothing-studio.blend'))
 # Use approved unlit materials for a fast pigment and geometry preview.
 for mat in [m for m in bpy.data.materials if m.name in ['fleshDartzDetail','hairDartzDetail','ddiskDartzDetail','accessoryDartzJewelry','bodyDartzDetail','bodyCollarDartzDetail']]:
  nodes=mat.node_tree.nodes;output=next(n for n in nodes if n.type=='OUTPUT_MATERIAL');em=nodes.new('ShaderNodeEmission');tex=nodes.new('ShaderNodeTexImage')
  part={'fleshDartzDetail':'face','hairDartzDetail':'hair','ddiskDartzDetail':'disk','bodyDartzDetail':'outfit','bodyCollarDartzDetail':'collar'}.get(mat.name)
  path=P/('dartz-jewelry-albedo.png' if part is None else 'dartz_sf_'+part+('-albedo.png' if part in ['outfit','collar'] else '-baked.png'))
  tex.image=bpy.data.images.load(str(path),check_existing=True);tex.image.pack();mat.node_tree.links.new(tex.outputs[0],em.inputs[0]);mat.node_tree.links.new(em.outputs[0],output.inputs[0])
 bpy.ops.wm.save_as_mainfile(filepath=str(P/'dartz-clothing-preview.blend'))
elif MODE=='bake':
 bpy.ops.wm.open_mainfile(filepath=str(P/'dartz-clothing-studio.blend'));ob=bpy.data.objects['dartz_sf_outfit'];s=bpy.context.scene;s.cycles.samples=96;s.render.bake.margin=16;s.render.bake.use_clear=True;made=[]
 for mat,key,size in [(ob.data.materials[0],'outfit',1024),(ob.data.materials[1],'collar',512)]:
  nodes=mat.node_tree.nodes;im=bpy.data.images.new(key+' clothing bake',width=size,height=size,alpha=False);im.filepath_raw=str(P/('dartz_sf_'+key+'-baked.png'));im.file_format='PNG';tex=nodes.new('ShaderNodeTexImage');tex.image=im
  for n in nodes:n.select=False
  tex.select=True;nodes.active=tex;made.append(im)
 bpy.ops.object.select_all(action='DESELECT');ob.hide_set(False);ob.select_set(True);bpy.context.view_layer.objects.active=ob;bpy.ops.object.bake(type='DIFFUSE',pass_filter={'COLOR','DIRECT','INDIRECT'})
 for im in made:im.save()
 subprocess.run(['python',str(ROOT/'tools/models/dartz-detail-clean-bake.py')],env=dict(os.environ,DARTZ_DETAIL_DIR=str(P),DARTZ_CLEAN_PARTS='outfit,collar'),check=True)
 # Paint contains the anime's cel tones already. Retain modest contact lighting,
 # avoiding the old muddy-grey lower robe produced by distant studio lights.
 subprocess.run(['python',str(ROOT/'tools/models/dartz-clothing-paint.py'),'--finish-bake'],check=True)
 for name,key in [('fleshDartzDetail','face'),('hairDartzDetail','hair'),('ddiskDartzDetail','disk'),('bodyDartzDetail','outfit'),('bodyCollarDartzDetail','collar'),('accessoryDartzJewelry',None)]:
  mat=bpy.data.materials[name];nodes=mat.node_tree.nodes;output=next(n for n in nodes if n.type=='OUTPUT_MATERIAL');tex=nodes.new('ShaderNodeTexImage');tex.image=bpy.data.images.load(str(P/('dartz-jewelry-albedo.png' if key is None else 'dartz_sf_'+key+'-baked.png')),check_existing=False);tex.image.pack();em=nodes.new('ShaderNodeEmission');mat.node_tree.links.new(tex.outputs[0],em.inputs[0]);mat.node_tree.links.new(em.outputs[0],output.inputs[0])
 bpy.ops.wm.save_as_mainfile(filepath=str(P/'dartz-clothing-unlit.blend'))
else:bpy.ops.wm.open_mainfile(filepath=str(P/'dartz-clothing-unlit.blend'))
if os.environ.get('DARTZ_SKIP_RENDER')=='1':raise SystemExit(0)
s=bpy.context.scene;cam=s.camera;s.cycles.samples=8
prefix='preview' if MODE=='build' else 'after'
def render(name,pos,target,scale):
 cam.location=pos;cam.rotation_euler=(Vector(target)-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=scale;s.render.resolution_x=s.render.resolution_y=1100;s.render.filepath=str(P/(prefix+'-'+name+'.png'));bpy.ops.render.render(write_still=True)
render('figure-front',(0,-250,93),(0,0,88),190)
render('bust-front',(0,-190,144),(0,-1,139),78)
render('bust-quarter',(85,-185,148),(0,-1,139),78)
render('shoulder-close',(70,-125,150),(17,-4,142),32)
render('cuff',(-83,-90,146),(-58,0,138),27)
render('tabard',(0,-190,77),(0,-17,77),65)
render('figure-side',(230,-70,100),(0,0,88),190)
render('figure-back',(0,250,93),(0,0,88),190)
render('boots',(0,-140,27),(0,3,24),52)
if MODE!='build':
 cam.location=(0,-250,93);cam.rotation_euler=(Vector((0,0,88))-cam.location).to_track_quat('-Z','Y').to_euler();cam.data.ortho_scale=190;bpy.ops.wm.save_as_mainfile(filepath=str(P/'dartz-clothing-unlit.blend'))
