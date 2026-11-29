#!/usr/bin/env python3
"""Prepare czeak6464's CC-BY-4.0 Dartz as a privately stored YO3 design candidate.

The third-party mesh is never claimed as original or put in git. Source attribution remains
in the candidate folder. UV-island IDs refer to the inspected, welded download, not game meshes.
Run in Blender; then paint-dartz-atlas.py and render-dartz-adapted.py from the candidate folder.
"""
import bpy,json,math,sys,os
from pathlib import Path
from mathutils import Vector,Matrix
ROOT=Path(__file__).resolve().parents[2]
SRC=ROOT/'logs/models/dartz-sketchfab-reference'
OUT=Path(os.environ.get('DARTZ_WORK_DIR',ROOT/'logs/models/dartz-adapted'));OUT.mkdir(parents=True,exist_ok=True)
sys.path.insert(0,str(ROOT/'tools/models'));import blender_part as bp

# Preserve the source mesh and its exact UV seams before opening the game's rig-only starter.
bpy.ops.wm.open_mainfile(filepath=str(SRC/'welded-analysis.blend'))
source=next(o for o in bpy.data.objects if o.type=='MESH')
mesh=source.data
islands=json.loads((SRC/'uv-islands.json').read_text())
island_of={p:d['id'] for d in islands for p in d['polys']}
vertices=[tuple(v.co) for v in mesh.vertices]
normals=[tuple(v.normal) for v in mesh.vertices]
uv=mesh.uv_layers.active.data
polys=[{'v':list(p.vertices),'uv':[list(uv[i].uv) for i in p.loop_indices],'island':island_of[p.index]} for p in mesh.polygons]

bpy.ops.wm.open_mainfile(filepath=str(ROOT/'logs/models/starter/yo3-starter-np005.blend'))
rig=bpy.data.objects['rig'];rig.animation_data_clear()
for ob in list(bpy.data.objects):
 if ob.type=='MESH':bpy.data.objects.remove(ob,do_unlink=True)
for pb in rig.pose.bones:pb.matrix_basis=Matrix.Identity(4)

HEIGHT=[(.000439,1.0),(.2332,46),(.49,83),(.6345,103),(.79,133),(.835,141.35),(.871,147),(.925,158.4),(1.024112,173.4)]
def height(z):
 for (a,h),(b,j) in zip(HEIGHT,HEIGHT[1:]):
  if z<=b:return h+(z-a)/(b-a)*(j-h)
 return HEIGHT[-1][1]
def arm_source(island):return island in set(range(6,12))|set(range(22,28))|set(range(55,95))
def transform(p,island):
 x,d,z=p;h=height(z);xx=x*168;dd=d*168
 if 95<=island<=140 or island in (19,20,35,36):
  # Preserve the supplied head's exact proportions. A uniform scale and translation
  # retain the sculpted jaw, muzzle, eye sockets and nose, including their depth.
  h=z*168+1.35
 if arm_source(island):
  side=1 if x>=0 else -1
  # Rotate A-pose arms up, preserve the shoulder pivot and fit the wrist span to the rig.
  pivot=Vector((side*12.35,0,141.35))
  v=Vector((xx,dd,h))-pivot
  v=Matrix.Rotation(-side*math.radians(55),3,'Y')@v
  xx,dd,h=pivot+v
  if island in (9,25):
   # Source fingers are oversized; retain their shape while shortening the hand.
   xx=side*(64.5+(abs(xx)-64.5)*.64)
 return (xx,dd,h)

def part_for(i):
 if 95<=i<=112 and i!=99:return 'hair'
 if 113<=i<=140 or i==99:return 'face'
 if 48<=i<=54:return 'pendant'
 if 55<=i<=89:return 'disk'
 return 'outfit'

def kind_for(i,p):
 if part_for(i)=='hair':return 'hair_dark' if i==102 else 'hair'
 if i==99:return 'gem'
 if 113<=i<=140:
  return 'eye' if i in (125,137) else ('eyelid' if i in tuple(range(119,125))+(126,127)+tuple(range(131,137))+(138,139) else 'skin')
 if i in (9,25):return 'skin'
 if i in (2,3,4,5,47):return 'blue'
 if i in (13,14,21,28,29,34):return 'blue'
 if i in (35,36):return 'white'
 if i==19:return 'white'
 if i==20:return 'blue'
 if i in (38,39,43):return 'trousers'
 if i in (40,41,42,44,45,46):return 'blue'
 if 48<=i<=54:return 'gold' if i!=51 else 'seal'
 if 55<=i<=89:
  if 69<=i<=73:return 'disk_slot'
  if 74<=i<=79:return 'disk_jewel'
  return 'disk'
 return 'white'

def weights(p,kind,part):
 x,d,h=p;side='L' if x>=0 else 'R';ax=abs(x)
 if part=='face':
  sx,sd,sz=sourcepoint;axsrc=abs(sx)
  if kind=='gem':return {'neck_face':1}
  w={}
  def add(bone,amount):
   if amount>.001:w[bone]=w.get(bone,0)+amount
  front=sd<-.028
  if front and .010<axsrc<.038 and .917<sz<.936:
   if sz>.929:add('mabuta_upper',.23)
   elif sz<.922:add('mabuta_lower',.20)
   else:add(side+'_eye',.22)
  if front and .008<axsrc<.037 and .935<sz<.947:
   t=bp.smooth(.012,.032,axsrc);add('mayu_inner',.18*(1-t));add('mayu_outer',.18*t)
  if front and axsrc<.017 and .883<sz<.895:
   t=bp.smooth(.003,.012,axsrc);up=sz>.889
   add(('lip_up_cent_s' if up else 'lip_low_cent_s'),.20*(1-t))
   add('lip_end_'+side+'_s',.20*t)
  if front and sz<.883:add('ago',.16)
  w['neck_face']=1-sum(w.values())
  w=dict(sorted(w.items(),key=lambda v:-v[1])[:4]);total=sum(w.values())
  return {j:a/total for j,a in w.items()}
 if part=='hair':
  if h>154:return {'neck_face':1}
  if d>0:return bp.chain_weights(h,[('neck_face',164),('hair02',155),('hair03',140),('hair4',119)])
  return bp.chain_weights(h,[('neck_face',161),('hair_'+side+'02',151),('hair_'+side+'rim',138)])
 if part=='pendant':return {'upper_02':1}
 if part=='disk':return {'L_arm_02':1}
 if kind=='skin':return {side+'_hand':1}
 if arm_source(sourceisland):
  return bp.chain_weights(-ax,[(side+'_arm_01',-28),(side+'_arm_02',-40),(side+'_hand',-64)])
 if h>148:return {'neck':1}
 if h>103:return bp.chain_weights(h,[('neck',146),('upper_02',134),('upper_01',118),('under',105)])
 if sourceisland in (0,1,2,3,4,5,47,141):
  front='1' if d<0 else ('3' if abs(x)<15 else '2')
  first='skirt_'+side+front+'_01';second='skirt_'+side+front+'_02'
  if front=='3':first='skirt_'+side+'3' if side=='R' else first;second=first
  return bp.chain_weights(h,[('under',105),(first,98),(second,65)])
 return bp.chain_weights(h,[(side+'_leg_01',90),(side+'_leg_03',56),(side+'_foot_01',17)])

PALETTE={'hair':(.52,.69,.76,1),'hair_dark':(.22,.36,.46,1),'skin':(.87,.70,.51,1),'white':(.92,.93,.91,1),'blue':(.36,.49,.65,1),'trousers':(.60,.66,.69,1),'gem':(.12,.17,.22,1),'eyelid':(.12,.16,.19,1),'eye':(.94,.94,.87,1),'gold':(.78,.64,.26,1),'seal':(.24,.60,.49,1),'disk':(.22,.39,.43,1),'disk_slot':(.47,.68,.64,1),'disk_jewel':(.93,.72,.14,1)}
for part in ('hair','face','outfit','pendant','disk'):
 selected=[p for p in polys if part_for(p['island'])==part]
 collname={'pendant':'accessory'}.get(part,part)
 collection=bpy.data.collections.get(collname)
 if not collection:collection=bpy.data.collections.new(collname);bpy.context.scene.collection.children.link(collection)
 name='dartz_sf_'+('face' if part=='face' else part)
 ids=sorted({v for p in selected for v in p['v']});mapping={v:i for i,v in enumerate(ids)}
 # Keep a source vertex duplicated where a material island needs a different limb classification.
 points=[transform(vertices[v],next(p['island'] for p in selected if v in p['v'])) for v in ids]
 me=bpy.data.meshes.new(name);me.from_pydata(points,[],[[mapping[v] for v in p['v']] for p in selected]);me.update()
 ob=bpy.data.objects.new(name,me);collection.objects.link(ob);ob.parent=rig;ob.modifiers.new('YO3 rig','ARMATURE').object=rig
 uvnew=me.uv_layers.new(name='UVMap')
 kindnames=list(PALETTE)
 for k in kindnames:
  mat=bpy.data.materials.new('study_'+k);mat.diffuse_color=PALETTE[k];me.materials.append(mat)
 for poly,orig in zip(me.polygons,selected):
  k=kind_for(orig['island'],vertices[orig['v'][0]]);poly.material_index=kindnames.index(k);poly.use_smooth=True
  for li,xy in zip(poly.loop_indices,orig['uv']):uvnew.data[li].uv=xy
 if part in ('face','hair'):
  me.normals_split_custom_set_from_vertices([normals[v] for v in ids])
 for i,v in enumerate(ids):
  sourcepoint=vertices[v];sourceisland=next(p['island'] for p in selected if v in p['v']);k=kind_for(sourceisland,sourcepoint)
  w=weights(points[i],k,part);w={j:a for j,a in w.items() if a>.0001};total=sum(w.values())
  for j,a in w.items():
   if j not in rig.data.bones:raise ValueError(j)
   group=ob.vertex_groups.get(j) or ob.vertex_groups.new(name=j);group.add([i],a/total,'REPLACE')
 bpy.context.view_layer.objects.active=ob
 for o in bpy.context.selected_objects:o.select_set(False)
 ob.select_set(True);bpy.ops.object.mode_set(mode='EDIT');bpy.ops.mesh.select_all(action='SELECT')
 # The download mirrors and overlaps its UVs. New paint needs a unique layout.
 bpy.ops.uv.smart_project(angle_limit=math.radians(66),island_margin=.015,area_weight=.3)
 bpy.ops.uv.pack_islands(rotate=True,margin=.015);bpy.ops.object.mode_set(mode='OBJECT')
 uvnew=me.uv_layers.active.data
 data={'part':part,'name':name,'size':512 if part in ('face','hair','outfit') else 256,'vertices':[vertices[v] for v in ids],'normals':[normals[v] for v in ids],
       'triangles':[{'v':list(poly.vertices),'uv':[list(uvnew[i].uv) for i in poly.loop_indices],'kind':kind_for(orig['island'],vertices[orig['v'][0]]),'island':orig['island']} for poly,orig in zip(me.polygons,selected)]}
 (OUT/(part+'-atlas.json')).write_text(json.dumps(data))
 ob['source']='Dartz by czeak6464, CC-BY-4.0';ob['source_url']='https://sketchfab.com/3d-models/dartz-393c67a4de29412ca9b094e97575ff52'
 print(part,len(me.vertices),sum(len(p.vertices)-2 for p in me.polygons),flush=True)
# Leave the production rig in the unmodified bind pose.
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'dartz-adapted-bind.blend'))
