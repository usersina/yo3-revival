"""Colour the supplied sculpt without drawing replacement facial features."""
import json
from pathlib import Path
import numpy as np
from PIL import Image

OUT=Path(__file__).resolve().parents[2]/'logs/models/dartz-face-correction'
PALETTE={'hair':(133,179,197),'hair_dark':(62,91,110),'skin':(234,203,166),
 'white':(238,240,236),'blue':(112,145,181),'trousers':(188,200,207),
 'eyelid':(234,203,166),'gem':(47,59,73),'eye':(250,247,229),
 'gold':(218,191,102),'seal':(71,156,129),'disk':(64,110,126),
 'disk_slot':(112,165,170),'disk_jewel':(246,201,62)}
def cross(a,b): return a[...,0]*b[...,1]-a[...,1]*b[...,0]
for part in ('face','hair','outfit','pendant','disk'):
 d=json.loads((OUT/(part+'-atlas.json')).read_text());n=d['size']*2
 positions=np.array(d['vertices']);a=np.zeros((n,n,3),np.uint8);valid=np.zeros((n,n),bool)
 for t in d['triangles']:
  uv=np.array(t['uv']);q=np.column_stack((uv[:,0]*n,(1-uv[:,1])*n))
  lo=np.maximum(0,np.floor(q.min(axis=0)).astype(int));hi=np.minimum(n-1,np.ceil(q.max(axis=0)).astype(int))
  yy,xx=np.mgrid[lo[1]:hi[1]+1,lo[0]:hi[0]+1];p=np.stack((xx+.5,yy+.5),axis=-1)
  den=cross(q[1]-q[0],q[2]-q[0])
  if abs(den)<1e-9: continue
  w1=cross(p-q[0],q[2]-q[0])/den;w2=cross(q[1]-q[0],p-q[0])/den;w0=1-w1-w2
  inside=(w0>=0)&(w1>=0)&(w2>=0);surface=np.stack((w0,w1,w2),axis=-1)@positions[t['v']]
  colour=np.empty((*inside.shape,3),np.uint8);colour[:]=PALETTE[t['kind']]
  if part=='face':
   colour[:]=PALETTE['gem'] if t['island']==99 else PALETTE['skin']
   if t['island'] in (125,137):
    colour[:]=PALETTE['eye'];x=surface[...,0];z=surface[...,2]
    dx=np.abs(x)-.024;dz=z-.926
    r=(dx/.005)**2+(dz/.0067)**2
    colour[r<1]=(37,57,54)
    colour[(r<.78)&(x>0)]=(202,175,64)
    colour[(r<.78)&(x<0)]=(54,143,118)
    colour[(dx/.0015)**2+(dz/.0057)**2<1]=(27,39,38)
    colour[((dx+.0014)**2+(dz-.002)**2<.00000065)&(r<1)]=(255,255,244)
  a[lo[1]:hi[1]+1,lo[0]:hi[0]+1][inside]=colour[inside]
  valid[lo[1]:hi[1]+1,lo[0]:hi[0]+1]|=inside
 for _ in range(14):
  b=a.copy();v=valid.copy()
  for axis,step in ((0,1),(0,-1),(1,1),(1,-1)):
   take=~v&np.roll(valid,step,axis);b[take]=np.roll(a,step,axis)[take];v[take]=True
  a,valid=b,v
 Image.fromarray(a).resize((d['size'],d['size']),Image.Resampling.LANCZOS).save(OUT/(d['name']+'-albedo.png'))
