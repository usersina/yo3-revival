"""Original surface-coordinate clothing paint. Reference artwork is never sampled."""
from pathlib import Path
import json,sys,os
import numpy as np
from PIL import Image
P=Path(os.environ.get('DARTZ_CLOTHING_DIR',str(Path(__file__).resolve().parents[2]/'logs/models/dartz-clothing-refinement')))
WHITE=(239,241,237);BLUE=(112,144,184);INK=(53,66,82);PALE=(187,202,225)
def linear(x):return np.where(x<=.04045,x/12.92,((x+.055)/1.055)**2.4)
def srgb(x):return np.where(x<=.0031308,x*12.92,1.055*np.maximum(x,0)**(1/2.4)-.055)
def cross(a,b):return a[...,0]*b[...,1]-a[...,1]*b[...,0]
def sample(im,uv):
 h,w=im.shape[:2];x=np.clip(uv[...,0]*w-.5,0,w-1);y=np.clip((1-uv[...,1])*h-.5,0,h-1);ix=x.astype(int);iy=y.astype(int);fx=(x-ix)[...,None];fy=(y-iy)[...,None]
 return ((1-fx)*im[iy,ix]+fx*im[iy,np.minimum(ix+1,w-1)])*(1-fy)+((1-fx)*im[np.minimum(iy+1,h-1),ix]+fx*im[np.minimum(iy+1,h-1),np.minimum(ix+1,w-1)])*fy
if '--finish-bake' in sys.argv:
 for part in ['outfit','collar']:
  a=linear(np.array(Image.open(P/('dartz_sf_'+part+'-albedo.png')).convert('RGB'),float)/255);b=linear(np.array(Image.open(P/('dartz_sf_'+part+'-baked.png')).convert('RGB'),float)/255)
  ratio=np.clip(b/np.maximum(a,.006),.12,1.3)
  # Leave dense contact shadows; brighten large planes whose grey came merely
  # from their distance to the head-focused light rig.
  light=.78+.22*ratio
  pigment=a*light
  if part=='outfit':
   h,w=a.shape[:2];yy,xx=np.mgrid[:h,:w];u=(xx+.5)/w;v=1-(yy+.5)/h;coat=(u>.755)&(u<.985)&(((v>.515)&(v<.975))|((v>.02)&(v<.48)));pigment[coat]=a[coat]
  result=np.clip(srgb(pigment),0,1)*255
  Image.fromarray(np.uint8(result+.5)).save(P/('dartz_sf_'+part+'-baked.png'))
 raise SystemExit

def blend(c,m,target):
 w=np.clip(m,0,1)[...,None];c[:]=c*(1-w)+np.array(target)*w
def stroke(x,z,points):
 q=np.stack((x,z),-1);dist=np.full(x.shape,10.)
 for A,B in zip(points,points[1:]):
  a=np.array(A);v=np.array(B)-a;w=q-a;t=np.clip((w@v)/(v@v),0,1);dist=np.minimum(dist,np.linalg.norm(w-t[...,None]*v,axis=-1))
 return dist
def polygon(x,z,points):
 inside=np.zeros(x.shape,bool)
 for (a,b),(c,d) in zip(points,points[1:]+points[:1]):inside^=((b>z)!=(d>z))&(x<(c-a)*(z-b)/(d-b+1e-15)+a)
 return inside
L=np.array([-.35,-.70,.62]);L/=np.linalg.norm(L)
for part in os.environ.get('DARTZ_PAINT_PARTS','outfit,collar').split(','):
 d=json.loads((P/(part+'-atlas.json')).read_text());n=d['size']*3;pos=np.array(d['vertices']);world=np.array(d['world_vertices']);norm=np.array(d['world_normals']);ts=d['triangles']
 base=P.parent/'dartz-accessory-refinement'/('dartz_sf_'+part+'-albedo.png');original=np.array(Image.open(base).convert('RGB'),float);canvas=np.zeros((n,n,3),np.uint8);valid=np.zeros((n,n),bool)
 edges={};fn=[]
 for ti,t in enumerate(ts):
  q=pos[t['v']];normal=np.cross(q[1]-q[0],q[2]-q[0]);normal/=max(np.linalg.norm(normal),1e-12);fn.append(normal)
  for a,b in zip(t['v'],t['v'][1:]+t['v'][:1]):edges.setdefault(tuple(sorted((a,b))),[]).append(ti)
 for ti,t in enumerate(ts):
  isl=t['island'];kind=t['kind']
  if part=='outfit' and t.get('material',0)==1:continue
  q=np.array(t['uv'])*[n,-n]+[0,n];lo=np.maximum(0,np.floor(q.min(0)).astype(int));hi=np.minimum(n-1,np.ceil(q.max(0)).astype(int));yy,xx=np.mgrid[lo[1]:hi[1]+1,lo[0]:hi[0]+1];p=np.stack((xx+.5,yy+.5),-1);den=cross(q[1]-q[0],q[2]-q[0])
  if abs(den)<1e-9:continue
  w1=cross(p-q[0],q[2]-q[0])/den;w2=cross(q[1]-q[0],p-q[0])/den;w0=1-w1-w2;inside=(w0>=0)&(w1>=0)&(w2>=0);W=np.stack((w0,w1,w2),-1);surface=W@pos[t['v']];xyz=W@world[t['v']];N=W@norm[t['v']];N/=np.maximum(np.linalg.norm(N,axis=-1,keepdims=True),1e-9)
  x,dep,z=np.moveaxis(surface,-1,0);ax=abs(x);wx,wy,wz=np.moveaxis(xyz,-1,0);lit=N@L;colour=np.empty((*x.shape,3),float)
  if isl>=200:lit=np.full(x.shape,np.dot(fn[ti],L))
  if isl in [9,25]:
   pigment=sample(original,W@np.array(t['original_uv']));canvas[lo[1]:hi[1]+1,lo[0]:hi[0]+1][inside]=np.uint8(pigment[inside]);valid[lo[1]:hi[1]+1,lo[0]:hi[0]+1]|=inside;continue
  colour[:]=WHITE if kind=='white' else BLUE if kind=='blue' else (174,187,196)
  if kind in ['white','trousers']:
   blend(colour,(lit<.04)*.76,(187,197,201) if kind=='white' else (121,140,158));blend(colour,(lit>.78)*.38,(250,250,244))
  elif kind=='blue':
   blend(colour,(lit<.10)*.62,(66,88,120));blend(colour,(lit>.75)*.32,(154,180,208))
  if isl in [38,39,43]:
   colour[:]=(235,238,234);blend(colour,(lit<.10)*.72,(168,179,186));blend(colour,(lit>.78)*.18,(249,249,241))
  if isl in [40,41,42,44,45,46]:
   colour[:]=(77,113,148);blend(colour,(lit<.10)*.55,(40,70,103));blend(colour,(lit>.72)*.35,(110,145,174))
   if isl in [42,46]:colour[:]=(44,67,91)
   if isl in [40,44]:
    bands=(abs(wz-36.4)<.60)|(abs(wz-31.1)<.60);blend(colour,bands*.65,(55,87,119))
    cuff=wz>40.1;blend(colour,cuff.astype(float),(234,237,233));blend(colour,(cuff&(lit<.12))*.55,(178,190,197))
  # Long tabard: blue outer frame was incorrectly white in the earlier material.
  if isl==1:
   colour[:]=BLUE;blend(colour,(lit<.10)*.55,(72,94,128))
  if isl==0:
   colour[:]=WHITE;blend(colour,(dep>-.080)*.35,(198,207,211))
  if isl in [2,3,4,5,47]:colour[:]=BLUE
  # Broad pale blue cuffs, darker inset strap, clean dark outer lip.
  if isl in [7,23]:
   colour[:]=PALE
  if isl in [8,24]:colour[:]=(164,183,211)
  if isl in [90,91,92,93,94]:
   colour[:]=BLUE
  # Front collar tabs are white frames around blue rectangular insets.
  if isl in [35,36]:
   colour[:]=WHITE;u=np.arctan2(ax,-dep)
   border=(u>.62)&(u<1.43)&(z>.8450)&(z<.8668)
   inset=(u>.69)&(u<1.36)&(z>.8472)&(z<.8646)
   blend(colour,border.astype(float),INK);blend(colour,inset.astype(float),BLUE)
  if isl==19:
   front=(dep<-.02)&(ax<.003);dist=stroke(x,z,[(0,.8781),(0,.8193)]);blend(colour,np.clip((.0006-dist)/.00022,0,1)*front,INK)
  if isl==20:
   colour[:]=BLUE;blend(colour,(lit<.1)*.6,(70,88,120))
  # Placket and restrained triangular cloth creases from the official drawing.
  if isl==12:
   front=dep<-.034
   seam=stroke(x,z,[(0,.867),(0,.805),(-.0015,.76),(.001,.742),(-.002,.726),(.0005,.712),(0,.655)])
   blend(colour,np.clip((.00066-seam)/.00028,0,1)*front*.90,INK)
   shapes=[([(-.092,.739),(-.056,.728),(-.015,.725),(-.065,.720)],(186,195,199)), ([(.018,.720),(.075,.738),(.091,.767),(.086,.733),(.062,.713)],(190,199,201)),([(-.078,.686),(-.034,.698),(-.006,.689),(-.047,.678)],(203,210,209)),([(.02,.690),(.079,.703),(.062,.683)],(206,212,212))]
   for poly,c in shapes:blend(colour,polygon(x,z,poly)*front*.84,c)
  if isl in [6,22]:
   # Tucked folds sit at the sleeve root; no decorative seams are invented.
   colour[:]=WHITE
   blend(colour,(wz<135.0+.025*(abs(wx)-25))*.72,(184,196,203))
   blend(colour,(wy>4.0)*.35,(202,212,217))
  if isl==37:
   # Blue cloth sash, matching the complete armhole binding.
   colour[:]=BLUE;blend(colour,(lit<.1)*.42,(72,94,128))
  if isl==141:
   # Blue binding follows the actual opening and tail rim; grey is the lining.
   colour[:]=WHITE;blend(colour,(lit<.10)*.62,(182,193,200));blend(colour,((lit>=.10)&(lit<.35))*.45,(216,222,223))
   # Long folds fan out from the waist and follow the coat's true surface.
   ang=np.arctan2(x,dep-.025);taper=np.clip((.60-z)/.38,0,1)
   shade=np.maximum.reduce([np.exp(-((ang-a)/(.018+.060*taper))**2) for a in [-2.05,-.72,.72,2.05]])
   blend(colour,shade*taper*.22,(161,175,186))
   if t.get('lining'):colour[:]=(116,125,135);blend(colour,(lit<.1)*.5,(84,96,111))
   edge=np.full(x.shape,1000.0)
   triangle=world[t['v']];center=triangle.mean(0);radius=max(np.linalg.norm(triangle-center,axis=1))
   for A,B in np.array(d['coat_edge_segments']):
    segment=B-A
    if np.linalg.norm((A+B)*.5-center)>radius+np.linalg.norm(segment)*.5+1.5:continue
    delta=xyz-A;fraction=np.clip((delta@segment)/max(segment@segment,1e-12),0,1);edge=np.minimum(edge,np.linalg.norm(delta-fraction[...,None]*segment,axis=-1))
   binding=np.maximum(np.clip((2.1-edge)/.55,0,1),float(t.get('hem_cap',False) or t.get('opening_cap',False)))
   blend(colour,binding,(88,124,160))
  if isl==210:
   colour[:]=(181,197,210);blend(colour,(lit<.05)*.85,(77,101,124));blend(colour,(lit>.6)*.85,(233,242,246))
  # Outline only genuine part rims and sharp sculpted creases. Coplanar mesh
  # diagonals never receive lines.
  outlined=isl in [0,1,2,3,4,5,13,14,15,16,17,18,19,20,21,28,29,30,31,32,33,34,35,36,42,46,47]
  if outlined:
   for va,vb in zip(t['v'],t['v'][1:]+t['v'][:1]):
    neighbours=edges[tuple(sorted((va,vb)))];boundary=len(neighbours)==1;hard=any(np.dot(fn[ti],fn[j])<.35 for j in neighbours if j!=ti)
    colour_join=False
    if not (boundary or hard or colour_join):continue
    # The inner white shoulder attaches to the white tunic; outlining its
    # hidden thickness would falsely turn the cloth into a separate lapel.
    a=pos[va];v=pos[vb]-a;w=surface-a;f=np.clip((w@v)/max(v@v,1e-15),0,1);dist=np.linalg.norm(w-f[...,None]*v,axis=-1)
    width=.00060 if isl not in [0,1,37] else .00046
    edge_colour=INK;edge_strength=.9 if isl not in [0,37] else .60
    cap_neighbours=[j for j in neighbours if ts[j]['island'] in [21,34]]
    if part=='collar' and cap_neighbours and any(ts[j]['kind']=='blue' for j in neighbours):
     # The narrow folded edge belongs to the white sleeve-cap lining, too.
     # Match that fabric's cel shade instead of drawing a dark seam here.
     cap_normal=norm[ts[cap_neighbours[0]]['v']].mean(0);cap_normal/=max(np.linalg.norm(cap_normal),1e-9)
     cap_lit=cap_normal@L;edge_colour=np.array(WHITE,dtype=float)
     if cap_lit<.04:edge_colour=edge_colour*.24+np.array((187,197,201))*.76
     if cap_lit>.78:edge_colour=edge_colour*.62+np.array((250,250,244))*.38
     edge_strength=1.
    blend(colour,np.clip((width-dist)/(width*.6),0,1)*edge_strength,edge_colour)
  canvas[lo[1]:hi[1]+1,lo[0]:hi[0]+1][inside]=np.uint8(np.clip(colour[inside],0,255));valid[lo[1]:hi[1]+1,lo[0]:hi[0]+1]|=inside
 for _ in range(24):
  a=canvas.copy();v=valid.copy()
  for axis,step in [(0,1),(0,-1),(1,1),(1,-1)]:
   take=~v&np.roll(valid,step,axis);a[take]=np.roll(canvas,step,axis)[take];v[take]=True
  canvas,valid=a,v
 Image.fromarray(canvas).resize((d['size'],d['size']),Image.Resampling.LANCZOS).save(P/('dartz_sf_'+part+'-albedo.png'));print('Painted clothing:',part,flush=True)
