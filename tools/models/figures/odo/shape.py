"""Odo Pell, a child who flies kites (an original character): shape."""
import math, numpy as np
from garment import Garment; from animehead import Head
from figurekit import Kit, blade, bigger_head, finish, smooth, ip, pi
kit=Kit('cut.npz'); A,U=kit.A,kit.U; one={'neck_face':1}; BIG=1.24
CL={'suit':(0,0,60,60,0,36,82,148),'leg':(0,64,280,300,0,1,26,100),'shorts':(284,0,300,240,0,1,56,100),'top':(588,0,430,330,0,38,106,148),'hem':(588,334,430,200,0,1,83,112),'sleeve':(0,548,560,280,12,66,0,1),'boot':(564,548,300,300,0,1,0,36),'cuff':(868,548,150,60,0,1,0,1),'sock':(868,612,150,60,0,1,0,1),'scarf':(284,244,300,110,0,1,0,1),'tail':(284,358,120,180,0,1,0,1),'wrist':(868,676,60,60,0,1,0,1),'in':(932,676,60,60,0,1,0,1)}
AC={'kite':(0,0,200,200,-1,1,-1,1),'wood':(204,0,48,60,0,1,0,1),'bow':(204,64,48,60,0,1,0,1),'back':(0,204,200,50,-1,1,-1,1)}
HR={'cap':(0,0,256,256,0,1,0,1),'lock':(260,0,250,256,0,1,0,1)}
FA={'skin':(0,0,512,400,-13,13,143,168),'iris':(4,408,96,96,-1,1,-1,1),'mouth':(108,408,60,60,-1,1,-1,1),'lid':(176,408,40,40,0,1,0,1)}
COL=dict(suit='a8895c',leg='c98f66',shorts='a8895c',top='6fb4d8',hem='6fb4d8',sleeve='6fb4d8',boot='5a7a48',cuff='f2ecdc',sock='f2ecdc',scarf='f08a3c',tail='f08a3c',wrist='c98f66',kite='f08a3c',wood='8a6444',bow='6fb4d8',back='c0662a',cap='2c2a3a',lock='2c2a3a',skin='c98f66',iris='7a5230',mouth='5a2a2a',lid='2a1a1a',**{'in':'3a5a70'})
g=Garment(kit.rig,1024,CL); h=Garment(kit.rig,256,AC); r=Garment(kit.rig,512,HR); f=Garment(kit.rig,512,FA)
half=lambda p,k=11.4:float(np.clip(abs(math.atan2(p[0],-(p[1]+2.6)))*k,0,38))
with g.mirrored(): kit.legged(g,'suit',lambda p:(18,100),'suit','leg','legs')
# an oversized jumper: wider low down, its hem half way down the thigh
c=kit.points('jack'); body=c[:,0]<16; low=np.clip((130-c[:,2])/20,0,1)*body; c[:,0]*=1+.10*low; c[:,1]=-2.6+(c[:,1]+2.6)*(1+.16*low); W=kit.weights('jack'); arm=c[:,0]>20; k=1+.16*np.clip((c[:,0]-20)/12,0,1)*np.clip((60-c[:,0])/6,0,1); c[:,1]=np.where(arm,1.5+(c[:,1]-1.5)*k,c[:,1]); c[:,2]=np.where(arm,139.8+(c[:,2]-139.8)*k,c[:,2])
rr=np.hypot(c[:,0],c[:,1]+.4); tk=np.clip((11.5-rr)/3,0,1)*np.clip((c[:,2]-139)/3,0,1); c[:,2]-=1.0*tk; fr=np.clip((7.5-rr)/2,0,1)*(c[:,2]>142); c[:,2]-=2.2*fr
hid=(np.clip((9.0-np.hypot(c[:,0],c[:,1]+.4))/1.5,0,1)*(c[:,2]>139))[:,None]; col=np.zeros(W.shape[1]); col[kit.bones.index('upper_02')]=.8; col[kit.bones.index('neck')]=.2; W=W*(1-hid)+col*hid
with g.mirrored(): kit.sleeved(g,'jack',lambda p:(half(p),float(np.clip(p[2],106,148))),'top','sleeve','jumper',W)
def hang(p):
    t=float(ip(p[2],[83,96,110],[.72,.42,.08])); s=smooth((p[0]+6)/12); return {'under':1-t,'L_leg_01':t*s,'R_leg_01':t*(1-s)}
(jc,jt),(sc,st)=kit.whole('jack'),kit.whole('suit'); JS=(np.r_[jc,sc],np.r_[jt,st+len(jc)])      # the seat stands out further than the jumper
kit.band(g,JS,[(111.4,-.35),(110.8,.12),(106,.75),(100,2.2),(94,3.0),(89.4,3.4),(89.0,2.7),(83.6,2.2),(83.2,1.2)],'hem',hang,'hem',[112,111,107,101,95,90,89,84,83],within=(98.5,121),lined='in')
# shorts: a wide tube on each thigh, kept on its own side
leg=(kit.points('suit'),kit.tris('suit'))
with g.mirrored(): kit.band(g,leg,[(96,-.4),(90,.5),(80,1.5),(70,2.3),(58,2.9),(57.6,1.6)],'shorts',kit.near('suit'),'shorts',[98,90,80,70,58,56],cy=-3.0,cx=7.4,within=(58,92),shape=lambda p,i:np.array([max(p[0],.12),p[1],p[2]]),lined='in')
with g.mirrored(): kit.boots(g,'boot','boot','boot',36)
with g.mirrored(): kit.band(g,(kit.points('boot'),kit.tris('boot')),[(32.8,-.3),(33.0,.8),(35.8,1.1),(36.2,.8),(35.0,-2.2)],'boot',kit.near('boot'),'boot top',[33,34,35,36,36],cy=.2,cx=7.4,within=(30,35.4))
with g.mirrored(): kit.band(g,leg,[(35,.3),(35.4,.9),(41.6,1.1),(42.0,.5),(41.4,-.6)],'sock',kit.near('suit'),'sock',[0,.1,.85,.95,1],cy=.4,cx=7.4,within=(34,42))
with g.mirrored(): kit.cuff(g,'cuff',((53.6,3.6),(53.8,5.3),(60.6,5.0),(61.0,4.3)))
with g.mirrored(): kit.wrist(g)
# a scarf wound twice, its ends down the back like a kite's tail
def ringed(R,Y,z,rad,tilt,cell,w):
    C=np.array([[R*math.sin(a),-.2-Y*math.cos(a),z-tilt*math.cos(a)] for a in A]); rows=[]
    for i,p in enumerate(C):
        d=C[(i+1)%26]-C[i-1]; d/=np.linalg.norm(d); e1=np.cross(d,(0,0,1)); e1/=np.linalg.norm(e1); e2=np.cross(d,e1); q=rad*(1+.06*math.cos(5*A[i])); rows.append([p+e1*math.cos(t)*q*.75+e2*math.sin(t)*q for t in np.arange(8)*pi/4])
    rows.append(rows[0]); g.grid(rows,w,cell,[i/8 for i in range(9)],[i/26 for i in range(27)],'scarf',lambda m:C[np.argmin(((C-m)**2).sum(1))],closed=True)
nw={'upper_02':.7,'neck':.3}; ringed(8.0,7.5,144.8,2.9,1.5,'scarf',nw); ringed(6.8,6.4,147.7,2.4,1.0,'scarf',nw)
for x0,x1,ln in((-3.4,-6.4,21),(2.6,4.6,15)):
    Q=[(x0,7.6,144.6),(x0*1.05,10.4,142.0),((x0+x1)/2,11.2,136),(x1,11.0,143-ln)]; n=7; T=np.linspace(0,3,n); C=[np.array([ip(t,range(4),[q[i] for q in Q]) for i in range(3)]) for t in T]
    P=[[p+np.array([d*(1.7+.25*i/n),(-.35 if abs(d)<.5 else 0)+.25*math.sin(i*1.3),-1.1*abs(d)*(i==n-1)]) for d in(-1,0,1)] for i,p in enumerate(C)]; g.grid(P,{'upper_02':1},'tail',[0,.5,1],[1-i/(n-1) for i in range(n)],'scarf end',lambda m:m-np.array([0,4,0]),lined='tail')
print('clothes',g.save('clothes.npz'))
# head: round cheeks, a small chin and nose, big eyes; the whole of it grows
HD=[(144,3.6,-2.6,4.4),(147.2,3.4,-3.2,4.2),(148.8,3.7,-5.6,4.3),(149.6,3.2,-9.0,4.6),(150.4,4.5,-9.9,5.0),(151.6,5.9,-10.3,5.4),(152.8,6.9,-10.4,5.8),(154.2,7.6,-10.3,6.1),(155.6,8.0,-10.0,6.3),(157,8.1,-9.8,6.5),(158.4,8.1,-10.0,6.6),(160,8.1,-10.5,6.6),(161.6,7.9,-10.7,6.5),(163.2,7.4,-10.0,6.2),(164.6,6.4,-8.7,5.6)]
EYE=[(1.7,156.5),(1.85,157.6),(2.5,158.5),(3.6,158.95),(4.7,158.85),(5.6,158.2),(5.95,157.2),(5.6,156.2),(4.8,155.6),(3.6,155.4),(2.5,155.7)]
HEAD=Head(HD,EYE,nose=1.5,nose_z=(153.3,154.2,156.6),mouth=(1.2,152.3),iris=(3.75,157.15,2.9),still=True); HEAD.build(f)
# hair: a dark mop with a cowlick
CP=[(171.2,2.8,3.0),(169.6,6.7,7.6),(166.6,9.2,10.2),(163.0,9.7,10.6),(159.2,9.3,9.7),(155.4,8.7,8.6),(152.0,7.4,7.0),(149.6,6.0,5.6)]; reach=[180,180,180,138,110,103,98,95]; J=[-1+2*j/24 for j in range(25)]
P=[[np.array([w*math.sin(math.radians(q)*j),-1+d*math.cos(math.radians(q)*j),z]) for j in J] for (z,w,d),q in zip(CP,reach)]; r.grid(P,[one]*8,'cap',[(j+1)/2 for j in J],[1-i/7 for i in range(8)],'cap',lambda m:(0,-1,min(m[2],162)),lined='cap')
t0=r.point((0,-1,172),one); e=[r.point(p,one) for p in P[0]]
for a,b in zip(e,e[1:]): r.face([a,b,t0],[(.5,1)]*3,'cap','cap',(0,-1,160))
FR=[((-.5,-6.0,170.6),(1.6,-11.6,167.6),(1.2,-13.0,163.4),(.2,-12.3,160.0),1.9),((-3.0,-6.0,170.2),(-3.4,-11.2,167.0),(-4.6,-12.0,163.0),(-3.8,-11.4,160.4),1.9),((2.0,-6.0,170.4),(5.0,-10.4,167.0),(5.6,-11.4,163.2),(4.2,-11.6,160.6),1.9),((-5.6,-5.0,168.8),(-8.2,-8.2,165.6),(-8.8,-8.8,161.6),(-7.4,-9.0,157.6),1.8),((4.6,-4.4,169.4),(8.4,-7.4,165.8),(9.4,-7.8,161.2),(8.4,-8.0,156.4),1.8)]
for i,(a,b,c_,d,w) in enumerate(FR): blade(r,(a,b,c_,d),w,.9,.25*(i%4))
Zs=[c[0] for c in CP[::-1]]; hx=lambda q,o:(ip(q,Zs,[c[1] for c in CP[::-1]])+o,ip(q,Zs,[c[2] for c in CP[::-1]])+o)
for row,(top,n,ln,out) in enumerate(((156.4,9,7.0,1.2),(162.4,10,8.2,1.8),(168.2,9,8.4,2.2))):
    for i in range(n):
        a=math.radians(-112+(i+.5*(row%2)+.25)*224/n); at=lambda q,o,da=0:np.array([hx(q,o)[0]*math.sin(a+da),-1+hx(q,o)[1]*math.cos(a+da),q]); e_=(i*7%4)*.7; tw=.22*(-1)**(i+row)
        blade(r,(at(top+1.4,-.7),at(top-2.2,.5+.35*row),at(top-5.0,1.0+.5*row,tw*.4),at(top-ln-e_,out,tw)),2.5-.15*row,.8,.25*((i+row)%4))
for p,w in((((-1.6,1.0,170.2),(-.6,1.8,173.0),(1.8,2.2,174.4),(4.6,1.8,173.8)),2.0),(((-2.4,2.6,169.8),(-2.4,4.0,172.0),(-.8,5.0,173.2),(1.4,5.4,172.8)),1.7)): blade(r,p,w,.9,.25,middle=(0,2,164))
bigger_head(BIG,f,r); print('face',f.save('face.npz')); print('hair',r.save('hair.npz'))
# the kite on the child's back: two spars, a sheet seen from both sides, a tail with bows
kc=np.array([0,13.2,125.0]); t=math.radians(16); ex=np.array([math.cos(t),0,math.sin(t)]); ez=np.array([-math.sin(t),.10,math.cos(t)]); kw={'upper_02':1}; at=lambda x,y,l=0:kc+ex*x*15.5+ez*(y*17 if y>0 else y*24)+np.array([0,l-1.3*abs(x),0])
R=[(0,1),(1,0),(0,-1),(-1,0)]; m0=(0,0)
for a,b in zip(R,R[1:]+R[:1]):
    ids=[h.point(at(*q),kw) for q in(m0,a,b)]; h.face(ids,[m0,a,b],'kite','kite',kc-np.array([0,9,0]),lined='back')
def spar(p,q,rad=.42):
    p,q=np.array(p),np.array(q); d=(q-p)/np.linalg.norm(q-p); e1=np.cross(d,(0,1,0)); e1/=np.linalg.norm(e1); e2=np.cross(d,e1); h.grid([[c_+(e1*math.cos(u)+e2*math.sin(u))*rad for u in np.arange(4)*pi/2] for c_ in(p,q)],kw,'wood',[0,.25,.5,.75,1],[0,1],'spar',lambda m:p+d*((m-p)@d),closed=True)
spar(at(0,1.03,.35),at(0,-1.02,.35)); spar(at(-1.02,0,.35),at(0,0,.5)); spar(at(0,0,.5),at(1.02,0,.35))
e_=at(0,-1); TP=[e_+np.array([1.4*math.sin(i*1.1),.5+.25*i,-4.6*i]) for i in range(5)]
tw=lambda i:{'upper_02':1-.16*i,'under':.16*i}
P=[[p+np.array([d*.3,0,0]) for d in(-1,1)] for p in TP]; h.grid(P,[tw(i) for i in range(5)],'wood',[0,1],[i/4 for i in range(5)],'tail',lambda m:m-np.array([0,4,0]),lined='wood')
for i in(1,2,3,4):
    p=TP[i]+np.array([0,.3,0])
    for s in(1,-1): ids=[h.point(p+np.array(q),tw(i)) for q in((0,0,0),(s*2.9,.3,1.5),(s*2.9,.3,-1.5))]; h.face(ids,[(.5,.5),(1,1),(1,0)],'bow','bow',lambda m:m-np.array([0,4,0]),lined='bow')
print('gear',h.save('gear.npz'))
finish({'clothes':CL,'gear':AC,'hair':HR,'face':FA},HEAD,COL,{'clothes':1024,'gear':256,'hair':512,'face':512})
