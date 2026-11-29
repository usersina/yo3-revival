"""Original local pigment fillet at the lower outer lids, plus fuller brows.

Starts from the committed visual checkpoint. No mesh/UV/iris edits and no
reference pixels: the corner is a quadratic vector fillet, shaded from our
own adjacent skin texture. Both eyes receive the same head-space treatment.
"""
import json
from pathlib import Path

import numpy as np
from PIL import Image

ROOT=Path(__file__).resolve().parents[2]
SRC=ROOT/'logs/models/dartz-eye-edge-finish'
OUT=ROOT/'logs/models/dartz-final-eye-corner'
OUT.mkdir(parents=True,exist_ok=True)
d=json.loads((SRC/'face-atlas.json').read_text());pos=np.array(d['paint_vertices']);size=d['size'];n=size*3
old_a=np.array(Image.open(SRC/'dartz_sf_face-albedo.png'),float)/255
old_b=np.array(Image.open(SRC/'dartz_sf_face-baked.png'),float)/255
def cross(a,b):return a[...,0]*b[...,1]-a[...,1]*b[...,0]
def linear(x):return np.where(x<=.04045,x/12.92,((x+.055)/1.055)**2.4)
def srgb(x):return np.where(x<=.0031308,x*12.92,1.055*np.maximum(x,0)**(1/2.4)-.055)
def sample_field(points):
    out=np.zeros((len(points),3));depth=np.full(len(points),np.inf)
    for tri in d['triangles']:
        if tri['kind'] not in ['skin','eyelid']:continue
        v=pos[tri['v']];q=v[:,[0,2]];den=cross(q[1]-q[0],q[2]-q[0])
        if abs(den)<1e-12:continue
        b=cross(points-q[0],q[2]-q[0])/den;c=cross(q[1]-q[0],points-q[0])/den;a=1-b-c;W=np.stack((a,b,c),-1);dep=W@v[:,1]
        hit=(a>=0)&(b>=0)&(c>=0)&(dep<depth)&(dep<-.031)
        if not hit.any():continue
        uv=W[hit]@np.array(tri['uv']);xy=uv*[size,-size]+[-.5,size-.5];x=np.clip(xy[:,0],0,size-1);y=np.clip(xy[:,1],0,size-1);ix=x.astype(int);iy=y.astype(int);fx=(x-ix)[:,None];fy=(y-iy)[:,None]
        field=np.clip(linear(old_b)/np.maximum(linear(old_a),.00001),0,1.5)
        out[hit]=field[iy,ix]*(1-fx)*(1-fy)+field[iy,np.minimum(ix+1,size-1)]*fx*(1-fy)+field[np.minimum(iy+1,size-1),ix]*(1-fx)*fy+field[np.minimum(iy+1,size-1),np.minimum(ix+1,size-1)]*fx*fy;depth[hit]=dep[hit]
    assert np.isfinite(depth).all()
    return out
def stroke(x,z,points,widths):
    q=np.stack((x,z),-1);ink=np.zeros(x.shape)
    for i,(A,B) in enumerate(zip(points,points[1:])):
        a=np.array(A);v=np.array(B)-a;t=np.clip(((q-a)@v)/(v@v),0,1);distance=np.linalg.norm(q-a-t[...,None]*v,axis=-1);radius=widths[i]*(1-t)+widths[i+1]*t
        ink=np.maximum(ink,np.clip((radius-distance)/.00012+.5,0,1))
    return ink
def inside_polygon(x,z,points):
    inside=np.zeros(x.shape,bool)
    for A,B in zip(points,points[1:]+points[:1]):
        inside^=((z>A[1])!=(z>B[1]))&(x<(B[0]-A[0])*(z-A[1])/(B[1]-A[1]+1e-20)+A[0])
    return inside

lower=d['feature_landmarks']['lower'];upper=d['feature_landmarks']['upper'];brow=d['feature_landmarks']['brow']
C=np.array(lower[3]);prev=np.array(lower[2]);next_=np.array(lower[4]);fillet=.00165
P=C+(prev-C)/np.linalg.norm(prev-C)*fillet;Q=C+(next_-C)/np.linalg.norm(next_-C)*fillet
ts=np.linspace(0,1,33);curve=[list((1-t)**2*P+2*t*(1-t)*C+t*t*Q) for t in ts]
rounded=lower[:3]+curve+lower[4:];polygon=upper+list(reversed(rounded[:-1]))
# The skin field is fitted locally from three unpainted skin samples below and
# outside the corner; the rounded sclera keeps its existing unlit pigment.
anchors=C+np.array([[-.0024,-.0019],[.0029,-.0019],[.0029,.0028]])
skin_fields={}
for side in [-1,1]:
    points=anchors.copy();points[:,0]*=side
    skin_fields[side]=np.linalg.solve(np.column_stack((anchors-C,np.ones(3))),sample_field(points))
field=np.clip(linear(old_b)/np.maximum(linear(old_a),.00001),0,1.5)
canvas_a=np.zeros((n,n,3),np.uint8);canvas_b=np.zeros_like(canvas_a);support=np.zeros((n,n),np.uint8);valid=np.zeros((n,n),bool)
for tri in d['triangles']:
    if tri['kind'] not in ['skin','eyelid','eye']:continue
    v=pos[tri['v']]
    if v[:,2].max()<.915 or v[:,2].min()>.940 or abs(v[:,0]).max()<.006 or abs(v[:,0]).min()>.041:continue
    uv=np.array(tri['uv'])*[n,-n]+[0,n];lo=np.maximum(0,np.floor(uv.min(0)).astype(int));hi=np.minimum(n-1,np.ceil(uv.max(0)).astype(int));yy,xx=np.mgrid[lo[1]:hi[1]+1,lo[0]:hi[0]+1];r=np.stack((xx+.5,yy+.5),-1);den=cross(uv[1]-uv[0],uv[2]-uv[0])
    if abs(den)<1e-9:continue
    b=cross(r-uv[0],uv[2]-uv[0])/den;c=cross(uv[1]-uv[0],r-uv[0])/den;a=1-b-c;inside=(a>=0)&(b>=0)&(c>=0);surface=np.stack((a,b,c),-1)@v;x,depth,z=np.moveaxis(surface,-1,0);ax=abs(x)
    xa=np.clip(((xx+.5)/3).astype(int),0,size-1);ya=np.clip(((yy+.5)/3).astype(int),0,size-1);ca=old_a[ya,xa].copy();cb=old_b[ya,xa].copy()
    distance=np.sqrt((ax-C[0])**2+(z-C[1])**2)
    corner=np.clip((.00325-distance)/.00040,0,1)*(depth<-.031)
    eye=inside_polygon(ax,z,polygon)
    skin=np.empty_like(ca);skin[:]=np.array([232,199,157])/255
    clean_field=np.clip(np.stack((ax-C[0],z-C[1],np.ones_like(ax)),-1)@skin_fields[1 if x.mean()>0 else -1],0,1.5)
    new_a=skin.copy();new_b=np.clip(srgb(linear(skin)*clean_field),0,1)
    new_a[eye]=np.array([249,249,242])/255;new_b[eye]=new_a[eye]
    # A smooth, modestly weighted stroke follows the curve through the corner.
    curved_path=[lower[2]]+curve+[lower[4]]
    widths=[.00020]+list(np.linspace(.00038,.00050,len(curve)))+[.00049]
    line=stroke(ax,z,curved_path,widths)
    dark=np.array([20,29,34])/255
    new_a=new_a*(1-line[...,None])+dark*line[...,None]
    new_b=new_b*(1-line[...,None])+dark*line[...,None]
    # Retain the approved short corner accents where the local fillet overlaps.
    for flick in [
        [[.03320,.92525],[.03605,.92595],[.03295,.92450]],
        [[.03255,.92310],[.03535,.92375],[.03225,.92245]],
        [[.03183,.92125],[.03405,.92170],[.03155,.92078]]]:
        take=inside_polygon(ax,z,flick);new_a[take]=dark;new_b[take]=dark
    ca=ca*(1-corner[...,None])+new_a*corner[...,None];cb=cb*(1-corner[...,None])+new_b*corner[...,None]
    # A slight increase in brow weight, with the same slope and tapered tips.
    brow_distance=np.full(ax.shape,10.)
    for A,B in zip(brow,brow[1:]):
        aa=np.array(A);vv=np.array(B)-aa;t=np.clip(((np.stack((ax,z),-1)-aa)@vv)/(vv@vv),0,1);brow_distance=np.minimum(brow_distance,np.linalg.norm(np.stack((ax,z),-1)-aa-t[...,None]*vv,axis=-1))
    u=np.clip((ax-.008)/.030,0,1);taper=np.sin(np.pi*u)**.55
    brow_ink=np.clip((.00046*taper-brow_distance)/.00015+.3,0,1)*(depth<-.031)
    # Darkening existing pigment avoids lightening or moving its old edge.
    ca=ca*(1-brow_ink[...,None])+(np.array([33,42,46])/255)*brow_ink[...,None]
    cb=cb*(1-brow_ink[...,None])+(np.array([25,32,36])/255)*brow_ink[...,None]
    mask=np.maximum(corner,brow_ink)
    sl=np.s_[lo[1]:hi[1]+1,lo[0]:hi[0]+1]
    canvas_a[sl][inside]=np.uint8(np.clip(ca[inside],0,1)*255+.5);canvas_b[sl][inside]=np.uint8(np.clip(cb[inside],0,1)*255+.5);support[sl][inside]=np.uint8(mask[inside]*255);valid[sl]|=inside
for _ in range(9):
    changed=valid.copy()
    for axis,step in [(0,1),(0,-1),(1,1),(1,-1)]:
        take=~changed&np.roll(valid,step,axis)
        for array in [canvas_a,canvas_b,support]:array[take]=np.roll(array,step,axis)[take]
        changed[take]=True
    valid=changed
mask=np.array(Image.fromarray(support).resize((size,size),Image.Resampling.LANCZOS))>0
for name,array,base in [('albedo',canvas_a,old_a),('baked',canvas_b,old_b)]:
    target=np.array(Image.fromarray(array).resize((size,size),Image.Resampling.LANCZOS));original=np.uint8(base*255+.5);original[mask]=target[mask];Image.fromarray(original).save(OUT/f'dartz_sf_face-{name}.png')
Image.fromarray(np.uint8(mask)*255).save(OUT/'corner-brow-edit-mask.png')
(OUT/'corner-changes.json').write_text(json.dumps({'checkpoint_commit':'3d90a68','geometry_changed':False,'fillet_head_units':fillet,'fillet_points':curve,'brow_width_before':.00035,'brow_width_after':.00046,'scope':'both lower outer corners and modestly fuller tapered brows','reference_pixels_sampled':False},indent=2))
print('PASS: separate original corner-fillet and brow candidate painted.')
