"""Original painted cel skin and five coherent Dartz expression atlases.

The approved neutral eye/iris/ink pixels are retained. All other pigment is
authored from source-space vector shapes; no reference-game pixels are used.
"""
import json,hashlib
from pathlib import Path
import numpy as np
from PIL import Image

ROOT=Path(__file__).resolve().parents[2];SRC=ROOT/'logs/models/dartz-final-eye-corner';OUT=ROOT/'logs/models/dartz-polished';OUT.mkdir(parents=True,exist_ok=True)
d=json.loads((SRC/'face-atlas.json').read_text());pos=np.array(d['paint_vertices']);size=d['size'];S=2;n=size*S
coords=np.zeros((n,n,3),np.float32);valid=np.zeros((n,n),bool);eye_chart=np.zeros((n,n),bool)
def cross(a,b):return a[...,0]*b[...,1]-a[...,1]*b[...,0]
for tri in d['triangles']:
    if tri['island']==99:continue
    q=np.array(tri['uv'])*[n,-n]+[0,n];lo=np.maximum(0,np.floor(q.min(0)).astype(int));hi=np.minimum(n-1,np.ceil(q.max(0)).astype(int));yy,xx=np.mgrid[lo[1]:hi[1]+1,lo[0]:hi[0]+1];Q=np.stack((xx+.5,yy+.5),-1);den=cross(q[1]-q[0],q[2]-q[0])
    if abs(den)<1e-9:continue
    b=cross(Q-q[0],q[2]-q[0])/den;c=cross(q[1]-q[0],Q-q[0])/den;a=1-b-c;inside=(a>=0)&(b>=0)&(c>=0);W=np.stack((a,b,c),-1);sl=np.s_[lo[1]:hi[1]+1,lo[0]:hi[0]+1]
    coords[sl][inside]=(W@pos[tri['v']])[inside];valid[sl]|=inside;eye_chart[sl][inside]=tri['island'] in [125,137]
xyz=coords[valid];x,depth,z=xyz.T;ax=abs(x);front=depth<-.031
SKIN=np.array([237,205,168]);SHADE=np.array([203,166,130]);DARK=np.array([20,29,34]);WHITE=np.array([249,249,242])
old=np.asarray(Image.open(SRC/'dartz_sf_face-baked.png').convert('RGB'))
olda=np.asarray(Image.open(SRC/'dartz_sf_face-albedo.png').convert('RGB'))
old_hi=np.repeat(np.repeat(old,S,axis=0),S,axis=1)[valid]
old_a_hi=np.repeat(np.repeat(olda,S,axis=0),S,axis=1)[valid]
upper=np.array(d['feature_landmarks']['upper']);lower0=d['feature_landmarks']['lower'];brow=np.array(d['feature_landmarks']['brow'])
fillet=json.loads((SRC/'corner-changes.json').read_text())['fillet_points']
lower=np.array(lower0[:3]+fillet+lower0[4:])
def blend(c,mask,tone):
    w=np.clip(mask,0,1)[...,None];c[:]=c*(1-w)+np.asarray(tone)*w
def dist_path(q,points):
    out=np.full(len(q),10.)
    for A,B in zip(points,points[1:]):
        a=np.array(A);v=np.array(B)-a;t=np.clip(((q-a)@v)/(v@v),0,1);out=np.minimum(out,np.linalg.norm(q-a-t[:,None]*v,axis=-1))
    return out
def polygon(q,points):
    points=np.asarray(points);inside=np.zeros(len(q),bool);x,z=q.T
    for A,B in zip(points,np.roll(points,-1,axis=0)):
        inside^=((z>A[1])!=(z>B[1]))&(x<(B[0]-A[0])*(z-A[1])/(B[1]-A[1]+1e-20)+A[0])
    return inside
def ink(q,path,width):return np.clip((width-dist_path(q,path))/.00015+.5,0,1)

base=np.empty((len(x),3),np.float32);base[:]=SKIN
# Broad, stable planes instead of a diffuse/AO lightfield or tiny facet shadows.
blend(base,(depth>-.022)*.65,SHADE)
side_edge=.034-.30*np.maximum(0,.915-z)
side=np.clip((ax-side_edge)/.0007+.5,0,1)*(z<.932)*(z>.874)
blend(base,side*np.where(x>0,.85,.38),SHADE)
neck=(z<.885)&(depth>-.040)
blend(base,neck*.95,(187,149,116))
hair_shadow=np.clip((z-(.957-.32*ax))/.0007+.5,0,1)*front
blend(base,hair_shadow*.75,(211,176,139))
# Confined nose side plane, a lit ridge, and an understated tip shadow.
nose=np.flatnonzero(front&(ax<.009)&(z>.901)&(z<.924))
q=np.stack((x[nose],z[nose]),-1);c=base[nose].copy()
blend(c,polygon(q,[[.0006,.9215],[.0039,.9097],[.0048,.9046],[.0006,.9028],[.0018,.9095]])*.85,(196,155,119))
blend(c,polygon(q,[[0,.921],[-.0018,.910],[-.0047,.9055],[0,.9066]])*.62,(249,223,185))
blend(c,polygon(q,[[.0008,.9088],[.0048,.9043],[.0010,.9035]])*.65,(151,110,82))
blend(c,ink(q,[[.0009,.9180],[.0013,.9070],[.0048,.9043]],.00011)*.35,(121,85,64))
base[nose]=c
mouth_region=np.flatnonzero(front&(ax<.017)&(z>.882)&(z<.900))
eyes=np.flatnonzero(front&(ax>.008)&(ax<.0395)&(z>.916)&(z<.9415))
looks=['neutral','smile','angry','shocked','closed'];hashes={}
for look in looks:
    colour=base.copy()
    # All expression mouths use the same pigment family and anatomical area.
    ii=mouth_region;xx=x[ii];zz=z[ii];aa=ax[ii];q=np.stack((xx,zz),-1);c=colour[ii].copy()
    lip_shadow=np.exp(-((xx/.0048)**2+((zz-.8906)/.00055)**2))
    blend(c,lip_shadow*.35,(190,147,113))
    if look in ['neutral','closed']:
        path=[[-.0098,.8938],[-.0061,.89335],[-.0031,.8929],[0,.8929],[.0031,.8929],[.0061,.89335],[.0098,.8938]]
        blend(c,ink(q,path,.00022),(99,70,55))
    elif look=='smile':
        # Restrained confident smile: a thin tooth sliver, raised corners.
        top=.8933+.0017*(xx/.011)**2;bottom=.8919+.0031*(xx/.011)**2
        opening=(aa<.0108)&(zz<top)&(zz>bottom)
        blend(c,opening,(89,52,45));blend(c,opening&(zz>bottom+.00035),(248,237,215))
        path=[[float(t),float(.8933+.0017*(t/.011)**2)] for t in np.linspace(-.011,.011,31)]
        blend(c,ink(q,path,.00022),(91,62,51))
    elif look=='angry':
        opening=polygon(q,[[-.0102,.8913],[-.0088,.8941],[.0088,.8941],[.0102,.8913]])
        blend(c,opening,(82,48,43));blend(c,opening&(zz>.8920)&(zz<.8937),(246,233,208))
        path=[[-.0102,.8913],[-.0088,.8941],[.0088,.8941],[.0102,.8913]]
        blend(c,ink(q,path,.00019),(85,53,43))
    else:
        r=(xx/.0046)**2+((zz-.8918)/.0048)**2
        blend(c,r<1,(94,57,49));blend(c,r<.78,(54,37,39));blend(c,(r<.73)&(zz<.8903),(157,91,83))
    colour[ii]=c
    # Eye surface pigments are original approved art, not sampled from Pegasus.
    ii=eyes;xx=x[ii];zz=z[ii];aa=ax[ii];q=np.stack((aa,zz),-1);c=colour[ii].copy();up=np.interp(aa,*upper.T)
    neutral_pigment=(np.linalg.norm(old_a_hi[ii].astype(float)-[232,199,157],axis=1)>35)&(zz<up+.0016)
    if look in ['neutral','smile','angry']:
        c[neutral_pigment]=old_hi[ii][neutral_pigment]
    if look=='smile':
        low=lower.copy();low[:,1]+=.00065*np.sin(np.linspace(0,np.pi,len(low)))
        new_low=np.interp(aa,*low.T);old_low=np.interp(aa,*lower.T)
        repaint=(zz<new_low+.00025)&(zz>old_low-.0008)&(aa<.0338)
        c[repaint]=base[ii][repaint]
        blend(c,ink(q,low,.00026),DARK)
    elif look=='angry':
        top=upper.copy();top[:,1]-=.0010*(1-(top[:,0]-.01117)/(.03649-.01117))
        new_up=np.interp(aa,*top.T);repaint=(zz>new_up-.00065)&(zz<up+.0014)
        c[repaint]=base[ii][repaint];blend(c,ink(q,top,.00067),DARK)
    elif look=='closed':
        ts=np.linspace(0,1,49);A=np.array([.0112,.9230]);B=np.array([.024,.9187]);C=np.array([.0362,.9323]);path=[(1-t)**2*A+2*t*(1-t)*B+t*t*C for t in ts]
        width=.00018+.00040*np.maximum(0,np.sin(np.pi*np.clip((aa-.011)/.025,0,1)))**.6
        blend(c,ink(q,path,width),DARK)
    elif look=='shocked':
        top=upper.copy();top[:,1]+=.0022;low=lower.copy();low[:,1]-=.0009
        opening=polygon(q,list(top)+list(reversed(low[:-1])))
        c[opening]=WHITE
        gap=np.maximum(0,np.interp(aa,*top.T)-zz);blend(c,opening*np.clip((.0022-gap)/.0011,0,1)*.6,(153,168,181))
        fit=d['traced_iris'];e=np.stack((aa-fit['center_head'][0],zz-fit['center_head'][1]),-1)@np.array(fit['axes_head']);r=np.sqrt((e[:,0]/(fit['radii_head'][0]*.82))**2+(e[:,1]/(fit['radii_head'][1]*.82))**2)
        blend(c,opening*np.clip((1.01-r)*55,0,1),DARK)
        iris=opening*np.clip((.95-r)*55,0,1);pigment=np.where((xx>0)[:,None],np.array([208,179,75]),np.array([66,151,131])).astype(float)
        blend(pigment,np.clip((.73-r)/.12,0,1),np.where((xx>0)[:,None],[151,119,48],[34,101,93]));blend(c,iris,pigment)
        pf=d['traced_pupil'];pe=np.stack((aa-pf['center_head'][0],zz-pf['center_head'][1]),-1)@np.array(pf['axes_head']);pr=np.sqrt((pe[:,0]/(pf['radii_head'][0]*.72))**2+(pe[:,1]/(pf['radii_head'][1]*.72))**2)
        blend(c,iris*np.clip((1.01-pr)*45,0,1),DARK)
        gx=fit['center_head'][0]+np.where(xx>0,.0019,-.0019);gz=np.interp(gx,*top.T)-.0015;glint=np.sqrt(((aa-gx)/.0008)**2+((zz-gz)/.00042)**2)
        blend(c,iris*np.clip((1-glint)*7,0,1),(251,255,250));blend(c,ink(q,top,.00065),DARK);blend(c,ink(q,low,.00029),DARK)
    # Preserve the tapered outer-corner language in each open expression.
    if look!='closed':
        for shape in [[[.03320,.92525],[.03605,.92595],[.03295,.92450]],[[.03255,.92310],[.03535,.92375],[.03225,.92245]],[[.03183,.92125],[.03405,.92170],[.03155,.92078]]]:blend(c,polygon(q,shape),DARK)
    brow_path=brow.copy()
    if look=='angry':brow_path[:,1]-=.0010*(1-np.clip((brow_path[:,0]-.0085)/.0285,0,1))
    elif look=='shocked':brow_path[:,1]+=.0022
    elif look=='smile':brow_path[:,1]+=.00035
    u=np.clip((aa-.008)/.030,0,1);width=.00046*np.maximum(0,np.sin(np.pi*u))**.55
    blend(c,ink(q,brow_path,width),(25,32,36));colour[ii]=c
    assert np.isfinite(colour).all(),look
    canvas=np.zeros((n,n,3),np.uint8);canvas[valid]=np.uint8(np.clip(colour,0,255)+.5);v=valid.copy()
    for _ in range(12):
        a=canvas.copy();nv=v.copy()
        for axis,step in [(0,1),(0,-1),(1,1),(1,-1)]:
            take=~nv&np.roll(v,step,axis);a[take]=np.roll(canvas,step,axis)[take];nv[take]=True
        canvas,v=a,nv
    result=np.array(Image.fromarray(canvas).resize((size,size),Image.Resampling.LANCZOS))
    if look=='neutral':
        # Exact original pigment at the neutral eye cores, including glints.
        p=coords[1::S,1::S];xx=p[...,0];aa=abs(xx);zz=p[...,2];dep=p[...,1];up=np.interp(aa,*upper.T)
        protect=(dep<-.031)&(aa>.008)&(aa<.0395)&(zz>.916)&(zz<up+.0016)&(np.linalg.norm(olda.astype(float)-[232,199,157],axis=-1)>35)
        result[protect]=old[protect];Image.fromarray(np.uint8(protect)*255).save(OUT/'neutral-eye-protection.png')
    name='dartz_face'+('' if look=='neutral' else '_'+look)+'.png';Image.fromarray(result).save(OUT/name);hashes[look]=hashlib.sha256((OUT/name).read_bytes()).hexdigest();print('Painted',look,flush=True)
for alias in ['dartz_sf_face-albedo.png','dartz_sf_face-baked.png']:(OUT/alias).write_bytes((OUT/'dartz_face.png').read_bytes())
assert len(set(hashes.values()))==5
(OUT/'face-paint-changes.json').write_text(json.dumps({'scope':'clean authored cel skin, localized nose/lip planes, five coherent expressions','approved_neutral_eye_pigments':'retained inside neutral-eye-protection.png','source_geometry_changed':False,'reference_pixels_reused':False,'palette':{'skin':SKIN.tolist(),'shade':SHADE.tolist()},'expression_hashes':hashes},indent=2))
print('PASS: five distinct original face maps written, same UVs and dimensions.')
