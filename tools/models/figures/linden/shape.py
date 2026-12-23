"""Linden Vesper, a night beekeeper (an original character): shape only, flat colours."""
import sys,math,json,numpy as np
from garment import Garment; from animehead import Head
from PIL import Image,ImageDraw
Z=np.load('cut.npz',allow_pickle=True); BONES=[str(b) for b in Z['rig']]; pi=math.pi
sm=lambda t:(lambda t:t*t*(3-2*t))(min(max(t,0),1)); ip=np.interp; one={'neck_face':1}
def cells(names,size,n):
    k=size//n; return {c:(k*(i%n)+2,k*(i//n)+2,k-4,k-4,0,1,0,1) for i,c in enumerate(names)}
CL={'bodice':(0,0,380,420,0,36,104,148),'sleeve':(384,0,500,300,12,66,0,1),'sash':(384,304,400,112,0,1,0,1),'dress':(0,424,1020,340,0,1,0,1),'boot':(0,768,250,250,0,1,0,1),'collar':(254,768,300,120,0,1,0,1),'cuff':(254,892,150,60,0,1,0,1),'dressin':(560,768,200,100,0,1,0,1),'wrist':(408,892,60,60,0,1,0,1)}; HA=cells(['brim','under','crown','band','veil','veilin','comb'],512,3); HR=cells(['cap','braid','tie'],512,2); FA={'skin':(0,0,512,400,-13,13,143,168),'iris':(4,408,96,96,-1,1,-1,1),'mouth':(108,408,60,60,-1,1,-1,1),'lid':(176,408,40,40,0,1,0,1)}
COL=dict(wrist='f0c9a8',bodice='4f6b4a',sleeve='4f6b4a',dress='4f6b4a',dressin='2f4030',sash='e0a33a',boot='5a3a28',collar='f1e6cc',cuff='f1e6cc',brim='c9a86a',under='8d7343',crown='c9a86a',band='4b2f4f',veil='f3e8d2',veilin='c9bb9c',comb='e0a33a',cap='9a4526',braid='9a4526',tie='e0a33a',skin='f0c9a8',iris='7a5a9a',mouth='5a2a2a',lid='2a1a1a')
g=Garment(BONES,1024,CL); h=Garment(BONES,512,HA); r=Garment(BONES,512,HR); f=Garment(BONES,512,FA)
co=Z['top_co'].copy(); W=Z['top_W']; bb=[str(b) for b in Z['bones']]; co[abs(co[:,0])<1e-3,0]=0
def near(p):
    p=np.array(p,float); i=int(np.argmin(((co-np.array([abs(p[0]),p[1],p[2]]))**2).sum(1))); return {(b.replace('L_','R_',1) if p[0]<0 and b.startswith('L_') else b):w for b,w in zip(bb,W[i]) if w>0}
# top with puffed upper sleeves that gather at the elbow
q=co.copy(); x=q[:,0]; puff=np.array([1+.55*math.sin(pi*min(max((v-15)/21,0),1)) for v in x]); q[:,1]=1.5+(q[:,1]-1.5)*puff; m=x>15; q[m,2]=139.8+(q[m,2]-139.8)*puff[m]; q[~m,1]=co[~m,1]
def unit(p,m):
    if m[0]<14.5: return (float(np.clip(abs(math.atan2(p[0],-(p[1]+2.6)))*11.4,0,36)),float(np.clip(p[2],104,148)))
    k=lambda q:(math.atan2(-(q[1]-1.5),-(q[2]-139.8))/(2*pi))%1; a,b=k(p),k(m); a+=(b-a>.5)-(a-b>.5); return (float(np.clip(p[0],12,66)),float(np.clip(a,0,1)))
rr=np.hypot(q[:,0],q[:,1]+.4); tk=np.clip((10.4-rr)/3,0,1)*np.clip((q[:,2]-141)/2,0,1); q[:,2]-=1.5*tk; q[:,1]=-.4+(q[:,1]+.4)*(1-.08*tk); q[:,0]*=1-.08*tk
with g.mirrored(): g.mesh(q,Z['top_t'],W,Z['bones'],unit,lambda m:'bodice' if m[0]<14.5 else 'sleeve','top')
bc=Z['boot_co']
with g.mirrored(): g.mesh(bc,Z['boot_t'],Z['boot_W'],Z['bones'],lambda p,m:(float(np.clip((p[1]+12)/22,0,1)),float(np.clip(p[2]/20,0,1))),'boot','boot')
N=30; A=[2*pi*j/N for j in range(N)]; U=[j/N for j in range(N+1)]
def legs(p):
    z=p[2]; s=sm((p[0]+7)/14); u=ip(z,[82,92,106],[0,.3,1]); k=sm((62-z)/10); w={'under':u+1e-9}
    for S,t in(('L_',s),('R_',1-s)): w[S+'leg_01']=(1-u)*t*(1-k); w[S+'leg_03']=(1-u)*t*k
    return w
def ring(z,rx,ry,cy,fold=0,n=9,drop=0): return [np.array([(rx+fold*math.cos(n*a))*math.sin(a),cy-(ry+fold*math.cos(n*a))*math.cos(a),z+drop*math.cos(n*a)]) for a in A]
# three tiers, each tucked under the one above
for tag,R in(('tier 3',[(62,15.5,12.5,.2,0),(48,18.5,15.4,.8,.7),(30,21.5,18.2,1.6,1.1),(17,23.5,20,2.2,1.4)]),('tier 2',[(86,14.4,11,-1.6,0),(72,17.6,14,-.8,.6),(58,20.2,16.8,0,1.0),(50,21.4,18,.4,1.2)]),('tier 1',[(110,8.9,6.8,-3,0),(104.5,11.6,9.0,-2.8,.1),(100,13.6,10.6,-2.5,.3),(94,15.6,12.2,-2.0,.6),(80,18.0,14.4,-1.4,1.0)])):
    P=[ring(z,a,b,c,e) for z,a,b,c,e in R]; WW=[[legs(p) for p in t] for t in P]; g.grid(P,WW,'dress',U,[(z-R[-1][0])/(R[0][0]-R[-1][0]) for z,*_ in R],tag,lambda m:(0,-1,m[2]),closed=True)
    P2=[P[-1],[p*(.96,.96,1) for p in P[-1]],[p*(.9,.9,1)+(0,0,14) for p in P[-1]]]; g.grid(P2,[WW[-1]]*3,'dressin',U,[1,.9,0],tag+' hem',lambda m:np.array(m)*(3,3,1),closed=True)
# sash, with a bow behind
g.grid([ring(z,a,b,-3.1) for z,a,b in((105.6,10.8,8.4),(105.8,13.0,11.0),(110.5,11.7,9.9),(115.3,11.4,9.1),(115.5,9.6,7.4))],[{'under':.6,'upper_01':.4}]*5,'sash',U,[0,.05,.5,.95,1],'sash',lambda m:(0,-3.1,np.clip(m[2],108,113)),closed=True)
for s in(1,-1):
    bw={'under':.6,'upper_01':.4}; L=lambda x,h,y0:[np.array([s*x,y0+.10*x+b,111+k*h]) for k,b in((-1,0),(-.4,.9),(.4,.9),(1,0))]
    g.grid([L(x,h,y) for x,h,y in((.3,1.0,7.6),(3,3.0,8.0),(7,4.2,7.9),(9.4,3.4,7.2))],bw,'sash',[0,.33,.66,1],[.5,.6,.8,1],'bow',lambda m:m-np.array([0,6,0]),lined='sash')
    g.grid([[np.array([s*(x+w*k),y,z]) for k in(0,.5,1)] for x,w,y,z in((.2,1.6,7.8,110),(1.2,2.6,9.6,100),(2.4,3.6,13.2,88),(3.4,4.2,16.0,80))],{'under':1},'sash',[0,.5,1],[.5,.4,.2,0],'tail',lambda m:m-np.array([0,6,0]),lined='sash')
g.grid([[np.array([R*math.cos(k),y,111+R*1.1*math.sin(k)]) for k in A[::3]] for y,R in((6.6,1.7),(9.3,1.7),(9.7,.4))],{'under':.6,'upper_01':.4},'sash',[i/10 for i in range(11)],[0,.8,1],'knot',lambda m:(0,min(m[1],8.2)-.5,111),closed=True)
# round collar
def coll(a,k):
    rx,ry,z=ip(k,[0,.35,1],[3.7,6.4,10.6]),ip(k,[0,.35,1],[3.4,6.0,8.8]),ip(k,[0,.35,1],[148.3,147.4,141.4]); return np.array([rx*math.sin(a),-.4-ry*math.cos(a)*(1.0 if math.cos(a)>0 else .9),z-(1.6*k*max(0,math.cos(a)))])
P=[[coll(a,k) for a in A] for k in(0,.35,.7,1)]; g.grid(P,[[near(p) for p in t] for t in P],'collar',U,[1,.65,.3,0],'collar',(0,-.4,136),closed=True)
with g.mirrored(): g.grid([[np.array([x,1.5-(R)*math.cos(a),139.8+R*math.sin(a)]) for a in A[::2]] for x,R in((56.5,2.6),(56.9,3.7),(62.8,4.0),(63.4,3.6),(63.0,1.6))],{'L_arm_02':1},'cuff',[i/15 for i in range(16)],[0,.1,.8,.9,1],'cuff',lambda m:(np.clip(m[0],58,61),1.5,139.8),closed=True)
with g.mirrored():      # the cuff's inside, closed round the hand
    I=g.grid([[np.array([x,1.5-R*math.cos(a),139.8+R*math.sin(a)]) for a in A[::2]] for x,R in((63.1,3.5),(61.6,3.2))],{'L_arm_02':1},'cuff',[i/15 for i in range(16)],[.05,.0],'cuff inside',lambda m:np.array([m[0],1.5+(m[1]-1.5)*3,139.8+(m[2]-139.8)*3]),closed=True)
    g.cap(I[-1],'cuff',(.2,.05),'cuff inside',lambda m:m-np.array([5.,0,0]))
WR=[(60.6,.98,{'L_arm_02':1}),(63.0,1.0,{'L_arm_02':.65,'L_hand':.35}),(64.4,1.0,{'L_arm_02':.3,'L_hand':.7}),(65.9,.96,{'L_hand':1})]
with g.mirrored():      # the wrist: skin from inside the cuff to the hand, bending with it, or the cuff gapes when the hand turns
    g.grid([[np.array([x,1.58-2.26*k*math.cos(a),139.8+1.82*k*math.sin(a)]) for a in np.arange(12)*2*math.pi/12] for x,k,_ in WR],[r[2] for r in WR],'wrist',[i/12 for i in range(13)],[0,.35,.7,1],'wrist',lambda m:(np.clip(m[0],61,65),1.58,139.8),closed=True)
print('clothes',g.save('clothes.npz'))
# head
HD=[(144,4.3,-3.0,4.8),(147.2,4.0,-3.9,4.6),(148.8,4.3,-6.2,4.6),(149.4,3.7,-9.2,4.7),(150.3,4.8,-10.0,4.9),(151.4,5.7,-10.3,5.1),(152.8,6.5,-10.4,5.4),(154.2,7.1,-10.3,5.7),(155.6,7.6,-10.0,5.9),(157,7.8,-9.8,6.1),(158.4,7.9,-9.9,6.3),(160,8,-10.3,6.4),(161.6,7.9,-10.5,6.5),(163.2,7.5,-9.9,6.3),(164.6,6.6,-8.6,5.6)]
EYE=[(1.75,156.9),(1.95,157.6),(2.7,158.22),(3.7,158.5),(4.8,158.45),(5.55,158.15),(5.95,157.65),(5.6,156.95),(4.9,156.35),(3.8,156.1),(2.7,156.2),(2.0,156.45)]
if __name__=='__main__' or True: HEAD=Head(HD,EYE,nose=1.45,nose_z=(153.5,154.3,158.0)); HEAD.build(f); print('face',f.save('face.npz'))
# hair: a cap with a side-swept fringe, and one thick braid over her left shoulder
CP=[(168.4,2.6,2.8),(167.4,6.6,7.6),(165.2,8.7,10.0),(162.5,9.2,10.6),(159,9.1,9.6),(155,9.0,8.6),(151,8.2,7.6),(147.5,7.0,6.6)]; reach=[180,180,180,150,118,108,104,100]
J=[-1+2*j/24 for j in range(25)]
def cap(i,j): z,w,d=CP[i]; a=math.radians(reach[i])*j; zz=z-(2.2*sm(1-abs(j-.55)/.5) if i==3 else 0); return np.array([w*math.sin(a),-1.2+d*math.cos(a),zz])
cw=[one]*6+[{'neck_face':.7,'neck':.3},{'neck':.6,'upper_02':.4}]; P=[[cap(i,j) for j in J] for i in range(8)]; r.grid(P,cw,'cap',[(j+1)/2 for j in J],[1-i/7 for i in range(8)],'cap',lambda m:(0,-1,min(m[2],162)),lined='cap')
t0=r.point((0,-1,168.9),one); e=[r.point(p,one) for p in P[0]]
for a,b in zip(e,e[1:]): r.face([a,b,t0],[(.5,1)]*3,'cap','cap',(0,-1,160))
path=np.array([(5.6,3.0,151.5),(8.6,-1.5,149.2),(9.4,-8.2,143.5),(8.8,-13.2,134),(8.2,-14.6,126),(7.9,-13.8,118),(7.6,-13.2,110),(7.5,-13.6,104)]); T=np.linspace(0,7,43); tt=2*pi*np.arange(8)/8; rows=[];ww=[]
fine=np.array([[ip(t,range(8),path[:,k]) for k in range(3)] for t in T])
for _ in range(4): fine[1:-1]=(fine[:-2]+2*fine[1:-1]+fine[2:])/4
for i,t in enumerate(T):
    c=fine[i]; d=fine[min(i+1,42)]-fine[max(i-1,0)]; d/=np.linalg.norm(d); e1=np.cross(d,(0,1,0) if abs(d[1])<.8 else (1,0,0)); e1/=np.linalg.norm(e1); e2=np.cross(d,e1)
    rad=ip(t,[0,1,5,6.4,7],[1.6,2.2,1.8,1.2,.3])*(1+.17*abs(math.sin(t*2.4))); rows.append([c+e1*rad*math.cos(k)+e2*rad*.85*math.sin(k) for k in tt])
    m=sm((149.5-c[2])/4); n={k:v*m for k,v in near((c[0],c[1]+2,max(108,min(c[2],143)))).items()}; n['neck_face']=n.get('neck_face',0)+1-m+1e-9; ww.append(n)
cen=np.array([np.mean(x,0) for x in rows]); r.grid(rows,ww,'braid',[i/8 for i in range(9)],list(1-T/7),'braid',lambda m:cen[np.argmin(((cen-m)**2).sum(1))],closed=True)
r.grid([[np.array([7.6+R*math.cos(k),-13.3+R*math.sin(k),z]) for k in tt] for z,R in((107.2,1.2),(107.3,1.9),(109,1.9),(109.1,1.2))],near((7.6,-11,109)),'tie',[i/8 for i in range(9)],[0,.1,.9,1],'tie',(7.6,-13.3,108.2),closed=True); print('hair',r.save('hair.npz'))
# hat: a wide brim that dips in front and lifts at one side, a low crown, a honeycomb badge, a short veil behind
def tilt(p): return p+np.array([0,0,(p[1]+1)*.13+p[0]*.05])
def brim(R,a,z): return tilt(np.array([R*math.sin(a),-1-R*1.02*math.cos(a),z-.016*R*R*.22+.5*math.sin(3*a)*(R/18)]))
h.grid([[brim(R,a,z) for a in A] for R,z in((9.6,168.0),(14,168.4),(19.5,168.2),(19.7,167.8))],one,'brim',U,[1,.6,.05,0],'brim',lambda m:m-np.array([0,0,5]),closed=True)
h.grid([[brim(R,a,z) for a in A] for R,z in((19.7,167.8),(14,167.8),(9.0,167.3),(5.0,167.6))],one,'under',U,[0,.4,.8,1],'under',lambda m:m+np.array([0,0,5]),closed=True)
C=[(167.6,9.9),(171.4,9.7),(175,9.0),(177.2,7),(178.2,3.4)]; I=h.grid([[tilt(np.array([R*math.sin(a),-1-R*1.05*math.cos(a),z])) for a in A] for z,R in C],one,'crown',U,[0,.3,.6,.85,1],'crown',lambda m:(0,-1,165),closed=True); h.cap(I[-1],'crown',(.5,1),'crown',lambda m:m-np.array([0,0,5]))
h.grid([[tilt(np.array([R*math.sin(a),-1-R*1.05*math.cos(a),z])) for a in A] for z,R in((168.2,10),(168.4,10.4),(171.2,10.2),(171.4,9.7))],one,'band',U,[0,.1,.9,1],'band',lambda m:(0,-1,np.clip(m[2],169,170.5)),closed=True)
hexa=[(1.9*math.cos(pi/6+k*pi/3),1.9*math.sin(pi/6+k*pi/3)) for k in range(6)]
def badge(x,y,l,dx,dz):
    a=-.62+(x+dx)*.8/10.6; zz=169.9+(y+dz)*.8; R=10.45+l-.10*max(0,zz-171); return tilt(np.array([R*math.sin(a),-1-R*1.05*math.cos(a),zz]))
for dx,dz in((-1.75,0),(1.75,0),(0,3.05)): h.plate(hexa,'comb',lambda x,y:(.5+x/4.2,.5+y/4.2),one,'comb',lambda x,y,l,dx=dx,dz=dz:badge(x,y,l,dx,dz),.6,(0,-1,168))
VJ=[-1+2*j/22 for j in range(23)]; vw=lambda z:one if z>154 else {'neck_face':.6,'upper_02':.4} if z>148 else {'neck_face':.15,'upper_02':.85}
VR=[(166.2,12.6),(160,12.2),(153,12.4),(147.5,14.6),(139,17.6)]; P=[[(lambda a,R:(lambda p:tilt(p) if i==0 else p+np.array([0,0,(p[1]+1)*.13*(1-i/4)]))(np.array([R*math.sin(a),-1+R*ip(i,[0,2,4],[.98,.95,.62])*math.cos(a),z+(1.3*math.cos(8*pi*j) if i==4 else 0)])))(math.radians(84)*j,R+(.5*math.cos(11*pi*j) if i else 0)) for j in VJ] for i,(z,R) in enumerate(VR)]
h.grid(P,[vw(z) for z,_ in VR],'veil',[(j+1)/2 for j in VJ],[1-i/4 for i in range(5)],'veil',lambda m:(0,-1,m[2]),lined='veilin'); print('hat',h.save('hat.npz'))
json.dump({'clothes':CL,'hat':HA,'hair':HR,'face':FA},open('cells.json','w')); json.dump(HEAD.openings(),open('holes.json','w'),default=float)
if __name__=='__main__':
    for n,c,s in(('clothes',CL,1024),('hat',HA,512),('hair',HR,512),('face',FA,512)):
        im=Image.new('RGB',(s,s),'#888888'); d=ImageDraw.Draw(im); [d.rectangle([x,y,x+w,y+hh],fill='#'+COL[k]) for k,(x,y,w,hh,*_) in c.items()]; im.save(f'flat_{n}.png')
