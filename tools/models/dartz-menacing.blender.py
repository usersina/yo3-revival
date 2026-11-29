"""A reversible, restrained expression on the intact restored head."""
import bpy,json,math,shutil
from pathlib import Path
from mathutils import Vector
ROOT=Path(__file__).resolve().parents[2];SRC=ROOT/'logs/models/dartz-detail-study';OUT=ROOT/'logs/models/dartz-menacing-study';OUT.mkdir(exist_ok=True)
for f in SRC.glob('*-atlas.json'):shutil.copy2(f,OUT/f.name)
for f in ('README.txt','ATTRIBUTION.txt'):shutil.copy2(SRC/f,OUT/f)
bpy.ops.wm.open_mainfile(filepath=str(SRC/'dartz-detail-bind.blend'))
ob=bpy.data.objects['dartz_sf_face'];d=json.loads((OUT/'face-atlas.json').read_text())
ob.shape_key_add(name='Basis');key=ob.shape_key_add(name='Calculating gaze and slight smirk')
def clamp(x,lo=0,hi=1):return max(lo,min(hi,x))
def interp(x,xs,ys):
 if x<=xs[0]:return ys[0]
 for i in range(len(xs)-1):
  if x<=xs[i+1]:return ys[i]+(ys[i+1]-ys[i])*(x-xs[i])/(xs[i+1]-xs[i])
 return ys[-1]
paint=[];max_delta=0
for v,p in zip(key.data,d['vertices']):
 x,depth,z=p;ax=abs(x);delta=0
 if depth<-.025:
  upper=interp(ax,[.011,.01648,.02225,.02971,.03649],[.92342,.92746,.93064,.93255,.9331])
  lower=interp(ax,[.01104,.01568,.02122,.02901,.03328,.03649],[.91916,.91905,.9191,.9204,.92389,.9331])
  horizontal=clamp((ax-.006)/.004)*clamp((.043-ax)/.004)
  top=clamp((z-lower)/max(.002,upper-lower))
  fade=math.exp(-(max(0,z-upper)/.008)**2)
  delta-=.0021*clamp((.040-ax)/.012,.25,1)*horizontal*top*fade
  delta+=.0013*math.exp(-((x-.012)/.006)**2-((z-.8935)/.004)**2)
 v.co.z+=delta*168;paint.append([x,depth,z+delta]);max_delta=max(max_delta,abs(delta*168))
key.value=1
d['paint_vertices']=paint;d['expression']=True
(OUT/'face-atlas.json').write_text(json.dumps(d))
(OUT/'expression.json').write_text(json.dumps({'shape_key':key.name,'value':1,'maximum_displacement_game_units':max_delta,'basis':'unaltered restored source face','changes':'upper lids lowered with continuous surrounding falloff; one lip corner lifted'},indent=2))
bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'dartz-detail-bind.blend'))
print('Expression maximum displacement:',max_delta)
