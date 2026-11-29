"""Original painted accessory atlas. References inform shapes; no sampled artwork."""
from pathlib import Path
import os,math
import numpy as np
from PIL import Image
P=Path(os.environ['DARTZ_DETAIL_DIR']);N=1536
v,u=np.mgrid[0:N,0:N];u=(u+.5)/N;v=1-(v+.5)/N
A=np.zeros((N,N,3),float);A[:]=(80,87,96)
def mix(mask,rgb,w=1):
 global A
 f=np.clip(mask*w,0,1)[...,None];A=A*(1-f)+np.asarray(rgb)*f
def stroke(x,y,points):
 D=np.full(x.shape,10.)
 for a,b in zip(points,points[1:]):
  a=np.array(a);d=np.array(b)-a;t=np.clip(((x-a[0])*d[0]+(y-a[1])*d[1])/(d@d),0,1)
  D=np.minimum(D,np.hypot(x-a[0]-d[0]*t,y-a[1]-d[1]*t))
 return D
# Top-left tile: oval slate/violet cabochon, painted with restrained anime glints.
x=(u-.25)/.23;z=(v-.75)/.23;r=np.hypot(x,z);head=(u<.5)&(v>.5)
base=np.zeros_like(A);base[:]=(43,44,62);base+=np.clip(-x*.25+z*.40,-.7,.7)[...,None]*30
A[head]=base[head]
mix(np.exp(-((x+.25)/.25)**2-((z-.34)/.42)**2)*head,(143,142,165),.82)
mix(np.exp(-((x-.36)/.11)**2-((z+.55)/.17)**2)*head,(101,118,142),.65)
mix(np.clip((r-.86)/.13,0,1)*head,(25,31,45),.6)
# Top-right: flat green enamel with a continuous, crossed six-point Orichalcos line.
x=(u-.75)/.23;z=(v-.75)/.23;r=np.hypot(x,z);seal=(u>=.5)&(v>.5)
base[:]=(72,153,137);base+=(np.clip(z*.22-x*.10,-.4,.4)*24)[...,None];A[seal]=base[seal]
# The sequence is a unicursal hexagram, not two superposed triangles.
pts=[(math.sin(i*math.pi/3)*.84,math.cos(i*math.pi/3)*.84) for i in range(6)];seq=[0,4,1,3,5,2,0]
d=stroke(x,z,[pts[i] for i in seq]);mix(np.clip((.027-d)/.009,0,1)*seal,(21,60,61))
mix(np.clip((.022-np.abs(r-.91))/.009,0,1)*seal,(23,66,66))
# Bottom half: reusable gold, silver and cord ramps, indexed by surface orientation.
for lo,hi,colour in [(0,.15,(198,166,84)),(.17,.31,(154,166,179)),(.33,.47,(45,54,65))]:
 mask=(v>lo)&(v<hi);ramp=(.60+.58*u)[...,None]*np.array(colour);A[mask]=ramp[mask]
# Engraving strip with individually drawn angular marks. These are stylised ornament,
# not a purported transcription of unreadable anime glyphs.
mask=v<.045;A[mask]=(168,137,67)
glyphs=[[(0,0),(0,1),(.7,.65),(0,.5)],[(0,0),(.7,.5),(0,1),(.7,1)],[(0,0),(.35,1),(.7,0),(.35,.35),(0,0)],[(.7,0),(0,0),(0,1),(.7,1)],[(0,0),(0,1),(.7,.5),(0,.5)],[(0,0),(.7,0),(.35,.5),(.7,1),(0,1)],[(0,0),(.35,1),(.7,0)],[(0,1),(.7,1),(.35,0),(.35,1)]]
for k in range(18):
 gx=(u-(k+.18)/18)*18/.72;gy=(v-.008)/.029
 D=stroke(gx,gy,glyphs[k%len(glyphs)]);mix(np.clip((.085-D)/.025,0,1)*mask,(68,77,62))
Image.fromarray(np.clip(A,0,255).astype('uint8')).resize((512,512),Image.Resampling.LANCZOS).save(P/'dartz-jewelry-albedo.png')
print('Painted original 512px jewellery atlas')
