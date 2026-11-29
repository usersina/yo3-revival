from pathlib import Path
from PIL import Image,ImageDraw
import numpy as np,json,collections,shutil,argparse
P=Path(__file__).resolve().parents[2]/'logs/models/dartz-face-proportions';parser=argparse.ArgumentParser();parser.add_argument('--markup',type=Path,required=True);source=parser.parse_args().markup;shutil.copy2(source,P/'reference-red-green-markup.png');a=np.array(Image.open(source).convert('RGB'))[:,:480];h,w=a.shape[:2];yy,xx=np.mgrid[:h,:w];q=np.stack((xx,yy),-1);corners=np.array([[50,201],[37,270],[384,263],[469,22]],float);dist=np.full((h,w),1000.)
for A,B in zip(corners,np.roll(corners,-1,axis=0)):
 v=B-A;t=np.clip(((q-A)@v)/(v@v),0,1);dist=np.minimum(dist,np.linalg.norm(q-A-t[...,None]*v,axis=-1))
mask=(a[:,:,0]>90)&(a[:,:,0]<225)&(a[:,:,1]<35)&(a[:,:,2]<35)&(dist>3.5)
pixels=set(zip(*np.where(mask)));components=[]
while pixels:
 start=pixels.pop();todo=[start];ids=[start]
 while todo:
  y,x=todo.pop()
  for dy in [-1,0,1]:
   for dx in [-1,0,1]:
    other=(y+dy,x+dx)
    if other in pixels:pixels.remove(other);todo.append(other);ids.append(other)
 if len(ids)>30:components.append(np.array([[x,y] for y,x in ids],float))
components.sort(key=len,reverse=True);print('Components:',[(len(c),c.min(0).tolist(),c.max(0).tolist()) for c in components])
def ellipse(points):
 origin=points.mean(0);scale=100.;p=(points-origin)/scale;x,y=p.T;D=np.column_stack((x*x,x*y,y*y,x,y));a,b,c,d,e=np.linalg.lstsq(D,np.ones(len(x)),rcond=None)[0];A=np.array([[a,b/2],[b/2,c]]);v=np.array([d,e]);center=-.5*np.linalg.solve(A,v);F=center@A@center+v@center-1;E,U=np.linalg.eigh(A);radius=np.sqrt(-F/E)
 assert np.isfinite(radius).all(),(radius,E)
 return {'center_pixels':(origin+center*scale).tolist(),'radii_pixels':(radius*scale).tolist(),'axes':U.tolist(),'fitted_pixel_count':len(points)}
fit={name:ellipse(c) for name,c in zip(['iris','pupil'],components[:2])};print(json.dumps(fit,indent=2))
scale=(.03649-.01117)/(469-50);fit['mapping']={'source_inner_upper':[50,201],'target_inner_upper':[.01117,.92342],'units_per_pixel':scale};fit['eye_corners_pixels']=corners.tolist()
for name in ['iris','pupil']:
 c=fit[name]['center_pixels'];fit[name]['center_head']=[.01117+(c[0]-50)*scale,.92342+(201-c[1])*scale];fit[name]['radii_head']=(np.array(fit[name]['radii_pixels'])*scale).tolist();fit[name]['axes_head']=(np.diag([1,-1])@np.array(fit[name]['axes'])).tolist()
(P/'markup-measurements.json').write_text(json.dumps(fit,indent=2))
# Inspection overlay: recovered vector curves are drawn over the user's mark.
im=Image.open(source).convert('RGB');draw=ImageDraw.Draw(im)
for name,col in [('iris','cyan'),('pupil','yellow')]:
 f=fit[name];C=np.array(f['center_pixels']);U=np.array(f['axes']);R=np.array(f['radii_pixels']);p=[tuple(C+U@(R*[np.cos(t),np.sin(t)])) for t in np.linspace(0,2*np.pi,240)];draw.line(p,fill=col,width=1)
im.crop((0,0,480,300)).resize((960,600)).save(P/'markup-fit-check.png')
