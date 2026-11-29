"""Paint new cel-colour atlases onto the downloaded mesh's packed source UV islands.
No reference pixels or game textures are sampled. Input includes source surface coordinates.
"""
from pathlib import Path
import json,math
import numpy as np
from PIL import Image,ImageDraw,ImageFilter
ROOT=Path(__file__).resolve().parents[2]/"logs/models/dartz-adapted"
PAL={'hair':[(82,124,147),(134,176,193),(155,196,210)],'hair_dark':[(42,63,80),(62,86,104),(94,121,144)],
 'skin':[(184,146,109),(231,195,151),(241,211,170)],'white':[(183,194,198),(230,234,231),(249,249,241)],
 'blue':[(51,70,98),(101,133,170),(147,176,202)],'trousers':[(105,124,142),(175,187,192),(215,220,214)],
 'eyelid':[(31,42,49)]*3,'gem':[(19,29,43),(37,49,65),(109,135,152)],'eye':[(247,246,228)]*3,'gold':[(119,91,37),(212,187,100),(249,230,154)],
 'seal':[(36,87,77),(77,155,133),(146,206,173)],'disk':[(30,62,74),(61,106,120),(111,155,167)],
 'disk_slot':[(53,101,108),(105,161,166),(170,207,196)],'disk_jewel':[(165,103,22),(246,199,51),(255,236,122)]}
def cross2(a,b):return a[...,0]*b[...,1]-a[...,1]*b[...,0]
LIGHT=np.array([-.45,-.72,.55]);LIGHT/=np.linalg.norm(LIGHT)

def paint(part,look='neutral'):
 d=json.loads((ROOT/(part+'-atlas.json')).read_text());n=d['size']*2
 pos=np.array(d['vertices']);norm=np.array(d['normals'])
 canvas=np.zeros((n,n,3),dtype=np.uint8);mask=np.zeros((n,n),dtype=np.uint8)
 eye_edges=[];hair_edges=[]
 # Shared geometric edges determine real creases; triangulation diagonals don't get drawn.
 edgefaces={}
 for i,t in enumerate(d['triangles']):
  for a,b in zip(t['v'],t['v'][1:]+t['v'][:1]):edgefaces.setdefault(tuple(sorted((a,b))),[]).append(i)
 for t in d['triangles']:
  ix=np.array(t['v']);uv=np.array(t['uv']);xy=np.column_stack((uv[:,0]*n,(1-uv[:,1])*n))
  if len(ix)!=3:raise ValueError('expected triangles')
  xmin=max(0,int(np.floor(xy[:,0].min())));xmax=min(n-1,int(np.ceil(xy[:,0].max())))
  ymin=max(0,int(np.floor(xy[:,1].min())));ymax=min(n-1,int(np.ceil(xy[:,1].max())))
  yy,xx=np.mgrid[ymin:ymax+1,xmin:xmax+1];points=np.stack((xx+.5,yy+.5),axis=-1)
  a,b,c=xy;den=cross2(b-a,c-a)
  if abs(den)<1e-8:continue
  w1=cross2(points-a,c-a)/den;w2=cross2(b-a,points-a)/den;w0=1-w1-w2
  inside=(w0>=-1e-6)&(w1>=-1e-6)&(w2>=-1e-6)
  W=np.stack((w0,w1,w2),axis=-1);p=W@pos[ix];N=W@norm[ix];N/=np.maximum(np.linalg.norm(N,axis=-1,keepdims=True),1e-9)
  lit=N@LIGHT;kind=t['kind'];pal=np.array(PAL[kind]);tone=np.where(lit<.10,0,np.where(lit>.75,2,1));colour=pal[tone].copy()
  if kind=='skin' and part!='face':
   colour[:]=PAL['skin'][1];colour[lit<.15]=PAL['skin'][0]
  if part=='face' and kind in ('skin','eyelid','eye'):
   x=p[:,:,0];ax=np.abs(x);z=p[:,:,2];depth=p[:,:,1]
   colour[:]=PAL['skin'][1]
   # Clean, deliberate facial planes. The sculpt's tiny lip facets must not become a moustache.
   side=(x>np.maximum(.019,.032-(.920-z)*.38))&(z<.922)&(z>.877)&(depth<-.025)
   colour[side]=(214,177,132)
   nose_shadow=(x>.0007)&(x<.008)&(z>.903)&(z<.920)&(x<(.921-z)*.6)&(depth<-.050)
   colour[nose_shadow]=(215,179,135)
   front=depth<-.029
   brow=.9358+.36*(ax-.009)
   if look=='angry':brow-=.0018
   if look=='shocked':brow+=.004
   eyebrows=(ax>.0085)&(ax<.036)&(np.abs(z-brow)<.00070)&front
   colour[eyebrows]=(49,65,71)
   # Redraw the opening within the existing eye surfaces as a narrow rising wedge.
   upper=np.interp(ax,[.011,.0165,.02225,.0297,.0365],[.9234,.92746,.93064,.93255,.9331])
   lower=np.interp(ax,[.011,.020,.029,.0365],[.9227,.9235,.9270,.9328])
   if look=='angry':upper-=.0010*(1-(ax-.011)/.0255)
   if look=='smile':lower+=.0010
   if look=='shocked':upper+=.002;lower-=.0028
   zone=(ax>.0106)&(ax<.037)&(z>.917)&(z<.936)&front
   if look=='closed':
    lid=(upper+lower)/2
    colour[zone&(np.abs(z-lid)<.00065)]=(31,42,49)
   else:
    eye=zone&(z>lower)&(z<upper)
    colour[eye]=(249,247,229)
    radius=.0028 if look=='shocked' else .0046
    dx=ax-.024;dz=z-.9271
    r=(dx/radius)**2+(dz/(radius*1.3))**2
    colour[eye&(r<1.08)]=(36,57,57)
    iris=eye&(r<.8)
    colour[iris&(x>0)]=(197,177,62);colour[iris&(x<0)]=(65,150,130)
    colour[eye&(r<.13)]=(23,37,38)
    glint=(dx+.0014)**2+(dz-.0018)**2<.0000009
    colour[eye&glint]=(255,255,238)
    line=zone&((np.abs(z-upper)<.00075)|(np.abs(z-lower)<.00055))
    colour[line]=(29,40,47)
   # One angular nose stroke; no symmetric nostril outline.
   nosepath=[(.0018,.921),(.001,.914),(-.002,.908),(.0035,.904)]
   for a,b in zip(nosepath,nosepath[1:]):
    a=np.array(a);b=np.array(b);v=b-a;w=np.stack((x,z),axis=-1)-a;f=np.clip((w@v)/(v@v),0,1);dist=np.linalg.norm(w-f[:,:,None]*v,axis=-1)
    colour[(dist<.00040)&(depth<-.049)]=(132,100,71)
   mouth=.8887+.0005*x/.013
   if look=='angry':mouth+=.0010*(1-(x/.013)**2)
   if look=='smile':mouth-=.0018*(1-(x/.014)**2)
   lips=(ax<.0125)&(np.abs(z-mouth)<.00043)&(depth<-.041)
   if look!='shocked':colour[lips]=(85,65,52)
   if look=='shocked':
    colour[((x/.0055)**2+((z-.8875)/.0048)**2<1)&(depth<-.04)]=(81,48,44)
   if look=='angry':
    snarl=(x/.0105)**2+((z-.8884)/.0023)**2<1
    colour[snarl&(depth<-.04)]=(82,58,48)
    colour[snarl&(z>.8882)&(z<.8896)&(depth<-.04)]=(248,238,212)
   if look=='smile':
    teeth=(ax<.010)&(z>mouth+.00045)&(z<mouth+.0016*(1-(ax/.010)**2))&(depth<-.04)
    colour[teeth]=(252,244,222)
  if part=='face' and t['island']==113:
   colour[p[:,:,2]<.899]=(190,151,112)
  if kind=='seal':
   # Six-point Orichalcos seal projected onto the medallion's existing front surface.
   x=p[:,:,0]/.015;z=(p[:,:,2]-.7684)/.015;front=p[:,:,1]<-.086
   for sign in (-1,1):
    tri=np.array([[0,sign*.75],[-.65,-sign*.375],[.65,-sign*.375],[0,sign*.75]])
    for a,b in zip(tri,tri[1:]):
     v=b-a;w=np.stack((x,z),axis=-1)-a;f=np.clip((w@v)/(v@v),0,1);dist=np.linalg.norm(w-f[:,:,None]*v,axis=-1)
     colour[(dist<.045)&front]=(25,59,53)
   r=np.sqrt(x*x+z*z);colour[(np.abs(r-.84)<.04)&front]=(229,209,119)
  if kind=='white' and t['island']==12:
   trim=(np.abs(p[:,:,0])>.101)&(p[:,:,2]>.817)
   colour[trim]=np.array(PAL['blue'])[tone[trim]]
  canvas[ymin:ymax+1,xmin:xmax+1][inside]=colour[inside];mask[ymin:ymax+1,xmin:xmax+1][inside]=255
 im=Image.fromarray(canvas);draw=ImageDraw.Draw(im)
 # Draw actual hard creases, never the triangulation diagonals.
 if part in ('hair','outfit','disk'):
  for ti,t in enumerate(d['triangles']):
   P=pos[t['v']];fn=np.cross(P[1]-P[0],P[2]-P[0]);fn/=max(np.linalg.norm(fn),1e-12)
   for k,(a,b) in enumerate(zip(t['v'],t['v'][1:]+t['v'][:1])):
    neighbours=edgefaces[tuple(sorted((a,b)))];crease=False
    for oi in neighbours:
     if oi==ti:continue
     Q=pos[d['triangles'][oi]['v']];on=np.cross(Q[1]-Q[0],Q[2]-Q[0]);on/=max(np.linalg.norm(on),1e-12)
     if np.dot(fn,on)<.45:crease=True
    if crease:
     A=t['uv'][k];B=t['uv'][(k+1)%3]
     colour=(56,87,107) if part=='hair' else ((110,132,145) if part=='outfit' else (31,58,69))
     draw.line(((A[0]*n,(1-A[1])*n),(B[0]*n,(1-B[1])*n)),fill=colour,width=2)
 # Eye outlines are painted in source surface coordinates above.
 # Extend colours into padding to avoid black texture seams under filtering.
 array=np.array(im);valid=mask>0
 for iteration in range(12):
  result=array.copy();new=valid.copy()
  for axis,step in ((0,1),(0,-1),(1,1),(1,-1)):
   nb=np.roll(valid,step,axis);take=(~new)&nb
   result[take]=np.roll(array,step,axis)[take];new[take]=True
  array,valid=result,new
 im=Image.fromarray(array).resize((d['size'],d['size']),Image.Resampling.LANCZOS)
 suffix='' if look=='neutral' else '_'+look
 im.save(ROOT/(d['name']+suffix+'.png'))
 print(part,look,flush=True)
for part in ('hair','face','outfit','pendant','disk'):
 paint(part)
 if part=='face':
  for look in ('smile','angry','shocked','closed'):paint(part,look)
