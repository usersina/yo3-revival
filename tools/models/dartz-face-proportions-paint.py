"""Paint the focused anime-proportion face revision; no reference pixels sampled."""
import json,os
from pathlib import Path
import numpy as np
from PIL import Image
P=Path(os.environ.get('DARTZ_FACE_DIR',Path(__file__).resolve().parents[2]/'logs/models/dartz-face-proportions'))
d=json.loads((P/'face-atlas.json').read_text());pos=np.array(d['paint_vertices']);norm=np.array(d['normals']);n=d['size']*3;canvas=np.zeros((n,n,3),np.uint8);valid=np.zeros((n,n),bool)
SKIN=(232,199,157);DARK=(27,34,37)
def cross(a,b):return a[...,0]*b[...,1]-a[...,1]*b[...,0]
def blend(c,m,t):
 w=np.clip(m,0,1)[...,None];c[:]=c*(1-w)+np.array(t)*w
def stroke(x,z,points):
 q=np.stack((x,z),-1);out=np.full(x.shape,10.)
 for A,B in zip(points,points[1:]):
  a=np.array(A);v=np.array(B)-a;t=np.clip(((q-a)@v)/(v@v),0,1);out=np.minimum(out,np.linalg.norm(q-a-t[...,None]*v,axis=-1))
 return out
upper=[(.01117,.92342),(.01648,.92746),(.02225,.93064),(.02971,.93255),(.03649,.93310)]
lower=[(.01104,.91916),(.01568,.91905),(.02122,.91910),(.02901,.92040),(.03328,.92389),(.03649,.93310)]
brow=[(.0085,.9250),(.014,.9297),(.022,.9342),(.031,.9367),(.037,.9375)]
upper=d['feature_landmarks']['upper'];lower=d['feature_landmarks']['lower'];brow=d['feature_landmarks']['brow']
gaze=d['gaze']
for t in d['triangles']:
 if t['island']==99:continue # Supplied forehead stone was replaced with own jewellery.
 q=np.array(t['uv'])*[n,-n]+[0,n];lo=np.maximum(0,np.floor(q.min(0)).astype(int));hi=np.minimum(n-1,np.ceil(q.max(0)).astype(int));yy,xx=np.mgrid[lo[1]:hi[1]+1,lo[0]:hi[0]+1];Q=np.stack((xx+.5,yy+.5),-1);den=cross(q[1]-q[0],q[2]-q[0])
 if abs(den)<1e-9:continue
 b=cross(Q-q[0],q[2]-q[0])/den;c=cross(q[1]-q[0],Q-q[0])/den;a=1-b-c;inside=(a>=0)&(b>=0)&(c>=0);W=np.stack((a,b,c),-1);surface=W@pos[t['v']];x,depth,z=np.moveaxis(surface,-1,0);ax=abs(x);colour=np.empty((*x.shape,3),float);colour[:]=SKIN
 if t['island'] in [125,137]:
  colour[:]=(248,247,235)
  # Fit the visible contours the user drew; only vector landmarks are used.
  iris_fit=d['traced_iris'];pupil_fit=d['traced_pupil'];dx=ax-iris_fit['center_head'][0];dz=z-iris_fit['center_head'][1]
  ellipse=np.stack((dx,dz),-1)@np.array(iris_fit['axes_head']);rx,rz=iris_fit['radii_head'];r=np.sqrt((ellipse[...,0]/rx)**2+(ellipse[...,1]/rz)**2)
  blend(colour,np.clip((1.012-r)*55,0,1),(27,46,43))
  iris=np.clip((.955-r)*55,0,1);pigment=np.empty_like(colour);pigment[:]=(202,178,75) if x.mean()>0 else (58,139,120)
  pigment+=(np.clip(-dz/max(rx,rz),-1,1)*19)[...,None];blend(colour,iris,pigment)
  pdx=ax-pupil_fit['center_head'][0];pdz=z-pupil_fit['center_head'][1];pq=np.stack((pdx,pdz),-1)@np.array(pupil_fit['axes_head']);prx,prz=pupil_fit['radii_head'];pupil=np.sqrt((pq[...,0]/prx)**2+(pq[...,1]/prz)**2);blend(colour,np.clip((1.015-pupil)*45,0,1)*iris,DARK)
  # Small, restrained glint; the eyelid clips it naturally.
  glint=np.exp(-((dx+.0024)/.00055)**2-((dz+.0023)/.00065)**2);blend(colour,glint*.85*iris,(251,255,243))
  lid=np.interp(ax,*np.array(upper).T);blend(colour,np.exp(-np.maximum(0,lid-z)/.0011)*.26,(58,65,59))
 else:
  front=depth<-.031
  line=stroke(ax,z,brow);u=np.clip((ax-.008)/.030,0,1);taper=np.sin(np.pi*u)**.55
  blend(colour,np.clip((.00035*taper-line)/.00015+.3,0,1)*front,(43,52,54))
  lip=[(0,.8929),(.0031,.8929),(.0061,.89335),(.0098,.8938)]
  seam=stroke(ax,z,lip);blend(colour,np.exp(-(seam/.0007)**2)*.12*(depth<-.05),(153,111,87));blend(colour,np.clip((.00022-seam)/.00013,0,1)*(depth<-.05),(91,65,51))
  # Understated lower-lip break and narrowed nostril, with form from geometry.
  nostril=stroke(ax,z,[(.0025,.9025),(.0040,.9031),(.0056,.9042)])
  blend(colour,np.exp(-(nostril/.00042)**2)*.19*(depth<-.058),(128,92,67))
 if t['kind']=='eyelid' or t['island'] in [125,137]:
  # Follow the sculpt's actual lid seams, with a heavier upper than lower edge.
  top_distance=stroke(ax,z,upper);low=stroke(ax,z,lower)
  blend(colour,np.clip((.00055-top_distance)/.00020,0,1),DARK)
  blend(colour,np.clip((.00032-low)/.00017,0,1)*.88,(47,45,39))
  inner=stroke(ax,z,[upper[0],lower[0]]);blend(colour,np.clip((.00032-inner)/.00017,0,1)*.88,(47,45,39))
  # Short outer-corner accents remain on the actual eyelid surround.
  if t['kind']=='eyelid':
   lashes=stroke(ax,z,[(.0337,.9245),(.0357,.9248),(.0364,.9253)])
   blend(colour,np.clip((.00023-lashes)/.00015,0,1),DARK)
 # Avoid ambiguity with the texture rectangle's upper bound.
 ymax=min(n-1,int(np.ceil(q[:,1].max())));xmax=min(n-1,int(np.ceil(q[:,0].max())))
 canvas[lo[1]:ymax+1,lo[0]:xmax+1][inside]=np.uint8(np.clip(colour[inside],0,255));valid[lo[1]:ymax+1,lo[0]:xmax+1]|=inside
for _ in range(20):
 a=canvas.copy();v=valid.copy()
 for axis,step in [(0,1),(0,-1),(1,1),(1,-1)]:
  take=~v&np.roll(valid,step,axis);a[take]=np.roll(canvas,step,axis)[take];v[take]=True
 canvas,valid=a,v
Image.fromarray(canvas).resize((d['size'],d['size']),Image.Resampling.LANCZOS).save(P/'dartz_sf_face-albedo.png')
print('Painted focused face proportions')
