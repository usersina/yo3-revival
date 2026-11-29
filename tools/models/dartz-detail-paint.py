"""Surface-aligned pigment details for the preserved Sketchfab Dartz sculpt."""
import json,os
from pathlib import Path
import numpy as np
from PIL import Image

OUT=Path(os.environ.get('DARTZ_DETAIL_DIR',Path(__file__).resolve().parents[2]/'logs/models/dartz-detail-study'))
PAL={'hair':(139,181,198),'hair_dark':(62,83,108),'skin':(232,199,157),
 'white':(231,235,234),'blue':(103,131,168),'trousers':(180,193,205),
 'eyelid':(232,199,157),'gem':(44,57,75),'eye':(248,245,229),
 'gold':(216,184,92),'seal':(68,146,127),'disk':(57,102,121),
 'disk_slot':(104,155,165),'disk_jewel':(246,201,62)}
def cross(a,b):return a[...,0]*b[...,1]-a[...,1]*b[...,0]
def blend(colour,mask,target):
 weight=np.clip(mask,0,1)[...,None];colour[:]=colour*(1-weight)+np.array(target)*weight
def stroke(x,z,points):
 dist=np.full(x.shape,10.)
 for A,B in zip(points,points[1:]):
  a=np.array(A);v=np.array(B)-a;w=np.stack((x,z),axis=-1)-a
  t=np.clip((w@v)/(v@v),0,1);dist=np.minimum(dist,np.linalg.norm(w-t[...,None]*v,axis=-1))
 return dist

for part in os.environ.get('DARTZ_PAINT_PARTS','face,hair,outfit,collar,pendant,disk').split(','):
 d=json.loads((OUT/(part+'-atlas.json')).read_text());n=d['size']*3
 pos=np.array(d.get('paint_vertices',d['vertices']));expression=d.get('expression',False);norm=np.array(d['normals']);a=np.zeros((n,n,3),np.uint8);valid=np.zeros((n,n),bool)
 edges={};face_normals=[]
 for ti,t in enumerate(d['triangles']):
  q=pos[t['v']];fn=np.cross(q[1]-q[0],q[2]-q[0]);fn/=max(np.linalg.norm(fn),1e-12);face_normals.append(fn)
  for va,vb in zip(t['v'],t['v'][1:]+t['v'][:1]):edges.setdefault(tuple(sorted((va,vb))),[]).append(ti)
 for ti,t in enumerate(d['triangles']):
  if part=='outfit' and t['island'] in (19,20,35,36):continue
  uv=np.array(t['uv']);q=np.column_stack((uv[:,0]*n,(1-uv[:,1])*n))
  lo=np.maximum(0,np.floor(q.min(0)).astype(int));hi=np.minimum(n-1,np.ceil(q.max(0)).astype(int))
  yy,xx=np.mgrid[lo[1]:hi[1]+1,lo[0]:hi[0]+1];p=np.stack((xx+.5,yy+.5),axis=-1);den=cross(q[1]-q[0],q[2]-q[0])
  if abs(den)<1e-9:continue
  w1=cross(p-q[0],q[2]-q[0])/den;w2=cross(q[1]-q[0],p-q[0])/den;w0=1-w1-w2
  inside=(w0>=0)&(w1>=0)&(w2>=0);W=np.stack((w0,w1,w2),axis=-1);surface=W@pos[t['v']]
  x,depth,z=np.moveaxis(surface,-1,0);ax=np.abs(x);island=t['island'];kind=t['kind']
  colour=np.empty((*inside.shape,3),float);colour[:]=PAL[kind]
  if part=='face':
   colour[:]=PAL['skin']
   if island==99:
    # A restrained inset slate stone: bevel shading comes from the actual sculpt.
    colour[:]=(37,49,67)
    blend(colour,np.clip((depth+.0669)/.0011,0,1)*.65,(17,28,42))
    shine=np.exp(-((x+.0015)/.0015)**2-((z-.943)/.004)**2)
    blend(colour,shine*.45,(125,154,177))
   elif island in (125,137):
    colour[:]=PAL['eye'];dx=ax-.024;dz=z-.926
    rx,rz=.0051,.0067
    if d.get('mesh_eye_geometry'):
     anchor=d['mesh_eye_geometry'][str(island)];offset=surface-np.array(anchor['center'])
     dx=offset@np.array(anchor['horizontal']);dz=offset@np.array(anchor['vertical']);rx,rz=anchor.get('iris_radius',[.0058,.0065])
    gaze=d.get('gaze',{})
    if gaze:
     dx=x-np.where(x>=0,gaze['center_x'],-gaze['center_x']);dz=z-gaze['center_z'];rx,rz=gaze['iris_radius']
    r=np.sqrt((dx/rx)**2+(dz/rz)**2);theta=np.arctan2(dz/rz,dx/rx)
    blend(colour,np.clip((gaze.get('iris_outer_edge',1.04)-r)*30,0,1),(30,49,47))
    iris=np.clip((gaze.get('iris_colour_edge',.91)-r)*35,0,1);fibres=(np.sin(theta*31+r*12)+np.sin(theta*53-r*9))*.5
    base=np.empty_like(colour);base[:]=(203,172,65) if x.mean()>0 else (54,139,115)
    base+=fibres[...,None]*gaze.get('fibre_contrast',9);base+=(np.clip(-dz/rz,-1,1)*gaze.get('iris_gradient',13))[...,None]
    colour[:]=colour*(1-iris[...,None])+base*iris[...,None]
    blend(colour,np.exp(-((r-.58)/.07)**2)*gaze.get('inner_ring_strength',.35),(232,208,127) if x.mean()>0 else (97,184,152))
    prx,prz=gaze.get('pupil_radius',[.00135,.0052]);pupil=np.sqrt((dx/prx)**2+(dz/prz)**2)
    blend(colour,np.clip((1.04-pupil)*20,0,1)*np.clip((.95-r)*20,0,1),(23,34,35))
    highlight=gaze.get('highlight_radius',.00085)
    hx,hz=gaze.get('highlight_offset',[-.0012,.0020])
    blend(colour,np.clip((highlight-np.hypot(dx-hx,dz-hz))/.0002,0,1)*iris,(255,255,244))
    blend(colour,np.clip((highlight*.47-np.hypot(dx-.0015,dz+.0025))/.00015,0,1)*gaze.get('secondary_highlight_strength',.75)*iris,(234,246,221))
    # Shade beneath the actual upper lid, without changing the eye opening.
    upper=np.interp(ax,[.011,.01648,.02225,.02971,.03649],[.92342,.92746,.93064,.93255,.9331])
    if expression:upper-=.0021*np.clip((.040-ax)/.012,.25,1)
    blend(colour,np.exp(-np.maximum(0,upper-z)/gaze.get('lid_shadow_depth',.0016))*gaze.get('lid_shadow_strength',.25),(73,83,76))
   else:
    front=(depth<-.031)
    # Pigment on the sculpted brow ridge; separate from the eyelid opening.
    brow_points=[(.008,.9315),(.015,.937),(.024,.942),(.035,.9452)] if expression else [(.008,.934),(.015,.939),(.024,.943),(.035,.9452)]
    brow=stroke(ax,z,brow_points)
    taper=np.clip((ax-.0075)/.004,0,1)*np.clip((.037-ax)/.005,0,1)
    brow_width=.00075
    if d.get('marked_brow_paths'):
     brow=np.minimum.reduce([stroke(x,z,path) for path in d['marked_brow_paths']])
     side_path=d['marked_brow_paths'][1 if x.mean()>=0 else 0]
     xs=np.abs([point[0] for point in side_path]);u=np.clip((ax-xs.min())/(xs.max()-xs.min()),0,1)
     taper=np.sin(np.pi*u)**.45;brow_width=.00038
    blend(colour,np.clip((brow_width*taper-brow)/.00020+.5,0,1)*front,(58,77,82))
    # Subtle lip colour and the sculpt's real mouth seam, not the previous invented mouth.
    lip_points=[(0,.8927),(.0039,.8926),(.0078,.8931),(.0126,.8936)]
    seam_points=[(0,.8922),(.0039,.8923),(.0078,.8931),(.0126,.8936)]
    if expression:
     def smirk(points):
      full=[(-px,pz) for px,pz in points[:0:-1]]+points
      return [(px,pz+.0013*np.exp(-((px-.012)/.006)**2-((pz-.8935)/.004)**2)) for px,pz in full]
     lip_points=smirk(lip_points);seam_points=smirk(seam_points)
    lip=stroke(x if expression else ax,z,lip_points)
    blend(colour,np.exp(-(lip/.0012)**2)*.20*(depth<-.05),(156,108,83))
    seam=stroke(x if expression else ax,z,seam_points)
    blend(colour,np.clip((.00025-seam)/.00014,0,1)*(depth<-.05),(108,77,59))
    # Warmth only: nose and cheek depth remain geometry-driven.
    blend(colour,np.exp(-((ax-.018)/.012)**2-((z-.907)/.008)**2)*.07*front,(220,156,124))
    nostril=stroke(ax,z,[(.0029,.9030),(.0046,.9035),(.0065,.9046)])
    blend(colour,np.exp(-(nostril/.0005)**2)*.20*(depth<-.058),(135,99,74))
    if kind=='eyelid':
     upper_points=[(.01117,.92342),(.01648,.92746),(.02225,.93064),(.02971,.93255),(.03649,.9331)]
     if expression:upper_points=[(px,pz-.0021*np.clip((.040-px)/.012,.25,1)) for px,pz in upper_points]
     upper=stroke(ax,z,upper_points)
     lower=stroke(ax,z,[(.01104,.91916),(.01568,.91905),(.02122,.91910),(.02901,.92040),(.03328,.92389),(.03649,.9331)])
     blend(colour,np.clip((.0006-upper)/.00023,0,1),(36,48,50))
     blend(colour,np.clip((.00025-lower)/.00016,0,1)*.75,(81,74,60))
  if part=='hair':
   # Keep pigment quiet; occlusion and shaped highlights are baked from geometry.
   if island in (97,98,107,110):blend(colour,np.ones_like(x)*.26,(74,113,139))
   if island==100:blend(colour,np.clip((.950-z)/.0012,0,1)*.75,(53,77,100))
  if part in ('outfit','collar'):
   if island in (35,36):colour[:]=(230,234,230)
   if island==12:
    blend(colour,((ax>.101)&(z>.817)).astype(float),(104,132,171))
  if part=='pendant' and kind=='seal':
   sx=x/.015;sz=(z-.7684)/.015;front=depth<-.086
   for sign in (-1,1):
    dist=stroke(sx,sz,[(0,sign*.75),(-.65,-sign*.375),(.65,-sign*.375),(0,sign*.75)])
    blend(colour,np.clip((.043-dist)/.015,0,1)*front,(24,55,52))
   blend(colour,np.clip((.035-np.abs(np.hypot(sx,sz)-.84))/.015,0,1)*front,(227,202,120))
  # Accent true part borders and major creases, never triangle diagonals.
  if part in ('hair','outfit','collar'):
   for va,vb in zip(t['v'],t['v'][1:]+t['v'][:1]):
    neighbours=edges[tuple(sorted((va,vb)))];boundary=len(neighbours)==1
    hard=any(np.dot(face_normals[ti],face_normals[j])<.25 for j in neighbours if j!=ti)
    eligible=part=='collar' and island in (19,20,35,36) and (boundary or hard)
    if eligible:
     A=pos[va];v=pos[vb]-A;w=surface-A;f=np.clip((w@v)/max(v@v,1e-15),0,1);dist=np.linalg.norm(w-f[...,None]*v,axis=-1)
     width=.00032 if part=='hair' else .00065
     blend(colour,np.clip((width-dist)/(width*.5),0,1)*(.35 if part=='hair' else .85),(58,91,113) if part=='hair' else (58,77,105))
  a[lo[1]:hi[1]+1,lo[0]:hi[0]+1][inside]=np.clip(colour[inside],0,255).astype(np.uint8)
  valid[lo[1]:hi[1]+1,lo[0]:hi[0]+1]|=inside
 for _ in range(20):
  b=a.copy();v=valid.copy()
  for axis,step in ((0,1),(0,-1),(1,1),(1,-1)):
   take=~v&np.roll(valid,step,axis);b[take]=np.roll(a,step,axis)[take];v[take]=True
  a,valid=b,v
 Image.fromarray(a).resize((d['size'],d['size']),Image.Resampling.LANCZOS).save(OUT/(d['name']+'-albedo.png'))
 print('Painted',part,flush=True)
