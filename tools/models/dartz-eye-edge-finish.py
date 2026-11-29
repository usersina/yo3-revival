"""Slightly widen Dartz's outer ink edge and clean its obsolete baked crease.

Uses only our preceding Dartz pigment maps. All coordinates, iris details and
geometry remain fixed. The cleanup interpolates our skin irradiance between
two narrow rails either side of the old crease in head space, across UV seams.
"""
import json
from pathlib import Path

import numpy as np
from PIL import Image

ROOT=Path(__file__).resolve().parents[2]
SRC=ROOT/'logs/models/dartz-eye-contours'
OUT=ROOT/'logs/models/dartz-eye-edge-finish'
OUT.mkdir(parents=True,exist_ok=True)
d=json.loads((SRC/'face-atlas.json').read_text())
pos=np.array(d['paint_vertices']);size=d['size'];n=size*3
old_a=np.array(Image.open(SRC/'dartz_sf_face-albedo.png'),float)/255
old_b=np.array(Image.open(SRC/'dartz_sf_face-baked.png'),float)/255
def linear(x):return np.where(x<=.04045,x/12.92,((x+.055)/1.055)**2.4)
def srgb(x):return np.where(x<=.0031308,x*12.92,1.055*np.maximum(x,0)**(1/2.4)-.055)
field=np.clip(linear(old_b)/np.maximum(linear(old_a),.00001),0,1.5)
def cross(a,b):return a[...,0]*b[...,1]-a[...,1]*b[...,0]
def sample_field(points):
    out=np.zeros((len(points),3));depth=np.full(len(points),np.inf)
    for tri in d['triangles']:
        if tri['kind'] not in ['skin','eyelid']:continue
        v=pos[tri['v']];q=v[:,[0,2]];den=cross(q[1]-q[0],q[2]-q[0])
        if abs(den)<1e-12:continue
        b=cross(points-q[0],q[2]-q[0])/den;c=cross(q[1]-q[0],points-q[0])/den;a=1-b-c
        W=np.stack((a,b,c),-1);dep=W@v[:,1]
        hit=(a>=-.0001)&(b>=-.0001)&(c>=-.0001)&(dep<depth)&(dep<-.031)
        if not hit.any():continue
        uv=W[hit]@np.array(tri['uv']);xy=uv*[size,-size]+[-.5,size-.5]
        x=np.clip(xy[:,0],0,size-1);y=np.clip(xy[:,1],0,size-1);ix=x.astype(int);iy=y.astype(int);fx=(x-ix)[:,None];fy=(y-iy)[:,None]
        rgb=field[iy,ix]*(1-fx)*(1-fy)+field[iy,np.minimum(ix+1,size-1)]*fx*(1-fy)+field[np.minimum(iy+1,size-1),ix]*(1-fx)*fy+field[np.minimum(iy+1,size-1),np.minimum(ix+1,size-1)]*fx*fy
        out[hit]=rgb;depth[hit]=dep[hit]
    assert np.isfinite(depth).all(),'Skin sampling rail must stay on the visible face'
    return out

A=np.array(d['feature_landmarks']['lower'][3]);B=np.array(d['feature_landmarks']['upper'][-1]);L=np.linalg.norm(B-A);T=(B-A)/L;N=np.array([T[1],-T[0]])
# Exclude the extreme tips where hair hides the crease and atlas triangles fold.
rail_s=np.linspace(.0003,L-.0014,128)
rails={}
for side in [-1,1]:
    rails[side]=[]
    for offset in [.00065,.00265]:
        points=A+rail_s[:,None]*T+offset*N;points[:,0]*=side
        rails[side].append(sample_field(points))

albedo=np.zeros((n,n,3),np.uint8);baked=np.zeros_like(albedo);support=np.zeros((n,n),np.uint8);valid=np.zeros((n,n),bool)
for tri in d['triangles']:
    if tri['kind'] not in ['skin','eyelid','eye']:continue
    v=pos[tri['v']]
    if v[:,2].max()<.918 or v[:,2].min()>.937 or abs(v[:,0]).max()<.030 or abs(v[:,0]).min()>.041:continue
    q=np.array(tri['uv'])*[n,-n]+[0,n];lo=np.maximum(0,np.floor(q.min(0)).astype(int));hi=np.minimum(n-1,np.ceil(q.max(0)).astype(int));yy,xx=np.mgrid[lo[1]:hi[1]+1,lo[0]:hi[0]+1];Q=np.stack((xx+.5,yy+.5),-1);den=cross(q[1]-q[0],q[2]-q[0])
    if abs(den)<1e-9:continue
    b=cross(Q-q[0],q[2]-q[0])/den;c=cross(q[1]-q[0],Q-q[0])/den;a=1-b-c;inside=(a>=0)&(b>=0)&(c>=0);p=np.stack((a,b,c),-1)@v
    x,depth,z=np.moveaxis(p,-1,0);head=np.stack((abs(x),z),-1);rel=head-A;s=rel@T;offset=rel@N
    # Feather the cleanup into the adjacent original skin tone. Ink stays crisp.
    along=np.clip((s-.00005)/.0005,0,1)*np.clip((L-.0007-s)/.0007,0,1)
    cleanup=along*np.clip((offset-.00042)/.00030,0,1)*np.clip((.00275-offset)/.00035,0,1)*(depth<-.031)
    h=np.clip((offset-.00065)/.002,0,1)
    side=1 if x.mean()>0 else -1
    c0=np.stack([np.interp(s,rail_s,rails[side][0][:,k]) for k in range(3)],-1)
    c1=np.stack([np.interp(s,rail_s,rails[side][1][:,k]) for k in range(3)],-1)
    clean_field=c0*(1-h[...,None])+c1*h[...,None]
    # Outward extension only: around 0.00025 head units, roughly 2 render pixels.
    width=np.interp(s,[0,.001,L*.6,L-.001,L],[.00036,.00061,.00061,.00020,0])
    ink=np.clip((width-offset)/.00012+.5,0,1)*np.clip((offset-.00020)/.00010,0,1)*np.clip((s+.00015)/.00025,0,1)*np.clip((L-s)/.0002,0,1)*(depth<-.031)
    mask=np.maximum(cleanup,ink)
    # Sample our own existing maps at the corresponding supersampled UV pixel.
    xa=np.clip(((xx+.5)/3).astype(int),0,size-1);ya=np.clip(((yy+.5)/3).astype(int),0,size-1)
    ca=old_a[ya,xa].copy();cb=old_b[ya,xa].copy()
    cb=cb*(1-cleanup[...,None])+np.clip(srgb(linear(ca)*clean_field),0,1)*cleanup[...,None]
    dark=np.array([20,29,34])/255
    ca=ca*(1-ink[...,None])+dark*ink[...,None]
    cb=cb*(1-ink[...,None])+dark*ink[...,None]
    sl=np.s_[lo[1]:hi[1]+1,lo[0]:hi[0]+1]
    albedo[sl][inside]=np.uint8(np.clip(ca[inside],0,1)*255+.5);baked[sl][inside]=np.uint8(np.clip(cb[inside],0,1)*255+.5)
    support[sl][inside]=np.uint8(mask[inside]*255);valid[sl]|=inside

# Dilate only a few texels to cover bilinear filtering at isolated UV seams.
for _ in range(9):
    changed=valid.copy()
    for axis,step in [(0,1),(0,-1),(1,1),(1,-1)]:
        take=~changed&np.roll(valid,step,axis)
        for array in [albedo,baked,support]:array[take]=np.roll(array,step,axis)[take]
        changed[take]=True
    valid=changed
mask=np.array(Image.fromarray(support).resize((size,size),Image.Resampling.LANCZOS))>0
for name,array,base in [('albedo',albedo,old_a),('baked',baked,old_b)]:
    target=np.array(Image.fromarray(array).resize((size,size),Image.Resampling.LANCZOS))
    original=np.uint8(base*255+.5);original[mask]=target[mask]
    Image.fromarray(original).save(OUT/f'dartz_sf_face-{name}.png')
Image.fromarray(np.uint8(mask)*255).save(OUT/'edge-edit-mask.png')
(OUT/'edge-finish.json').write_text(json.dumps({'scope':'small outward outer-lid widening and obsolete baked crease cleanup','geometry_changed':False,'iris_pupil_gaze':'retained','widening_head_units':.00025,'reference_pixels_reused':False,'changed_area_texels':int(mask.sum())},indent=2))
print('PASS: original outer-edge finish painted; saved as separate candidate.')
