"""Bram Tidewell, a lighthouse keeper (an original character): shape."""
import math, numpy as np
from garment import Garment; from animehead import Head
from figurekit import Kit, blade, finish, smooth, cast, ip, pi
kit=Kit('cut.npz'); A,U=kit.A,kit.U; one={'neck_face':1}
CL={'suit':(0,0,300,200,0,36,82,148),'leg':(0,204,300,340,0,1,26,100),'coat':(304,0,420,330,0,38,106,148),'skirt':(304,334,420,210,0,1,82,110),'sleeve':(0,548,560,280,12,66,0,1),'boot':(564,548,300,330,0,1,0,44),'collar':(728,0,290,130,0,1,0,1),'knit':(728,134,290,90,0,1,0,1),'cuff':(728,228,290,60,0,1,0,1),'belt':(728,292,290,60,0,1,0,1),'top':(728,356,200,60,0,1,0,1),'wrist':(728,420,60,60,0,1,0,1),'in':(792,420,60,60,0,1,0,1)}
AC={'wool':(0,0,256,130,0,1,0,1),'brim':(0,134,256,50,0,1,0,1),'brass':(0,188,64,64,0,1,0,1),'glass':(68,188,64,64,0,1,0,1)}
HR={'cap':(0,0,256,256,0,1,0,1),'lock':(260,0,250,256,0,1,0,1),'beard':(0,260,300,250,-13,13,143,158)}
FA={'skin':(0,0,512,400,-13,13,143,168),'iris':(4,408,96,96,-1,1,-1,1),'mouth':(108,408,60,60,-1,1,-1,1),'lid':(176,408,40,40,0,1,0,1)}
COL=dict(suit='3a4250',leg='3a4250',coat='e0b03c',skirt='e0b03c',sleeve='e0b03c',boot='2c3440',collar='6a4a38',knit='e9e2d2',cuff='6a4a38',belt='4a3428',top='c9c2b0',wrist='d8a07c',brass='d8a840',glass='fff0a8',wool='8a3038',brim='6a242c',cap='b4b9bf',lock='b4b9bf',beard='c4c9ce',skin='d8a07c',iris='4a78a0',mouth='5a2a2a',lid='2a1a1a',**{'in':'8a6a28'})
g=Garment(kit.rig,1024,CL); h=Garment(kit.rig,256,AC); r=Garment(kit.rig,512,HR); f=Garment(kit.rig,512,FA)
half=lambda p,k=11.4:float(np.clip(abs(math.atan2(p[0],-(p[1]+2.6)))*k,0,38))
# trousers, the coat's upper part, boots
with g.mirrored(): kit.legged(g,'suit',lambda p:(min(36,half(p)),float(np.clip(p[2],82,148))),'suit','leg','trousers')
c=kit.points('jack'); body=c[:,0]<16; low=np.clip((122-c[:,2])/14,0,1)*body; c[:,1]=-2.6+(c[:,1]+2.6)*(1+.05*low); W=kit.weights('jack')
rr=np.hypot(c[:,0],c[:,1]+.4); tk=np.clip((11.5-rr)/3,0,1)*np.clip((c[:,2]-139)/3,0,1); c[:,2]-=1.0*tk; c[:,1]+=.6*tk*(c[:,1]<0); fr=np.clip((7.5-np.hypot(c[:,0],c[:,1]+.4))/2,0,1)*(c[:,2]>142); c[:,2]-=2.2*fr
hid=(np.clip((9.4-np.hypot(c[:,0],c[:,1]+.4))/1.5,0,1)*(c[:,2]>139))[:,None]; col=np.zeros(W.shape[1]); col[kit.bones.index('upper_02')]=.8; col[kit.bones.index('neck')]=.2; W=W*(1-hid)+col*hid       # under the collar the coat moves as the collar does
with g.mirrored(): kit.sleeved(g,'jack',lambda p:(half(p),float(np.clip(p[2],106,148))),'coat','sleeve','coat',W)
with g.mirrored(): kit.boots(g,'boot','boot','boot')
with g.mirrored(): kit.band(g,(kit.points('boot'),kit.tris('boot')),[(40.4,-.3),(40.6,.5),(43.7,.8),(44.0,.6),(43.0,-1.8)],'top',kit.near('boot'),'boot top',[0,.1,.8,.95,1],cy=-.5,cx=7.4,within=(38,43.4))
# the coat's skirt: from under the belt to the middle of the thigh, its share of each leg's swing blended across the middle
SB=kit.whole('suit')
def hang(p):
    t=float(ip(p[2],[82,96,108],[.72,.45,.08])); s=smooth((p[0]+6)/12); return {'under':1-t,'L_leg_01':t*s,'R_leg_01':t*(1-s)}
wave=lambda p,i:p+np.array([p[0],p[1]+2.6,0])/np.hypot(p[0],p[1]+2.6)*(.35*math.cos(9*math.atan2(p[0],-(p[1]+2.6)))*i/5)
kit.band(g,SB,[(108.8,1.0),(105,1.9),(100,2.7),(94,3.6),(88,4.4),(83,5.0)],'skirt',hang,'skirt',[110,105,100,94,88,82],within=(99,121),shape=wave,lined='in')
kit.band(g,kit.whole('jack'),[(105.8,-.6),(106.0,1.9),(110.2,1.6),(110.4,-.6)],'belt',lambda p:kit.near('suit')((p[0],p[1],108)),'belt',[0,.1,.9,1],within=(109,121))
with g.mirrored(): kit.cuff(g,'cuff',((55.6,3.4),(55.8,4.7),(62.8,4.4),(63.2,3.9)))
with g.mirrored(): kit.wrist(g)
# a rolled jumper neck, and the coat's big collar turned up behind
neckw={'upper_02':.35,'neck':.65}
KN=[(5.4,5.4,145.2),(6.3,6.3,146.4),(6.4,6.4,148.0),(5.9,5.9,149.1),(5.0,5.0,148.9)]; P=[[np.array([a_*math.sin(a),-.3-b_*math.cos(a),z-1.5*max(0,math.cos(a))]) for a in A] for a_,b_,z in KN]; g.grid(P,neckw,'knit',U,[0,.3,.6,.9,1],'jumper neck',(0,-.3,146.6),closed=True)
FC=[(0,6.2,6.4,148.9),(.22,7.4,7.4,150.6),(.5,9.4,8.8,149.2),(.8,11.6,10.4,145.2),(1,11.7,10.6,142.4)]
def lapel(k,a):
    x,y,z=(ip(k,[t[0] for t in FC],[t[i] for t in FC]) for i in(1,2,3)); fr=max(0,math.cos(a)); return np.array([x*math.sin(a),-.2-y*math.cos(a),z-5.2*fr*smooth(1.3*fr)*(1-.45*k)-1.2*fr])*(1,1-.13*(math.cos(a)<0)*-math.cos(a)*k,1)
onc=kit.near('jack'); P=[[lapel(t[0],a) for a in A] for t in FC]; g.grid(P,[[{'upper_02':.8,'neck':.2}]*26 if i<3 else [onc(p) for p in t] for i,t in enumerate(P)],'collar',U,[1-t[0] for t in FC],'collar',(0,-.2,141),closed=True)
print('clothes',g.save('clothes.npz'))
# head: a broad jaw, a heavy brow, a big nose, narrow eyes
HD=[(144,5.0,-3.2,5.2),(147.2,4.8,-4.2,5.0),(148.4,4.9,-6.4,5.0),(149.0,3.9,-9.6,5.1),(149.9,5.3,-10.5,5.2),(151.4,6.6,-10.7,5.4),(152.8,7.3,-10.6,5.7),(154.2,7.7,-10.3,5.9),(155.6,7.8,-10.0,6.1),(157,7.8,-9.7,6.3),(158.4,7.8,-9.9,6.5),(160,7.9,-10.8,6.6),(161.6,7.7,-10.7,6.5),(163.2,7.2,-9.9,6.3),(164.6,6.3,-8.6,5.6)]
EYE=[(1.8,156.85),(2.2,157.5),(3.0,157.95),(3.9,158.1),(4.8,158.0),(5.5,157.5),(5.2,156.9),(4.4,156.45),(3.4,156.35),(2.5,156.5)]
HEAD=Head(HD,EYE,nose=3.45,nose_z=(153.5,154.7,159.0),mouth=(1.2,152.3),iris=(3.55,157.25,2.2),still=True); HEAD.build(f); print('face',f.save('face.npz'))
# hair: grey, under a knit cap; full sides that run into the beard
CP=[(168.0,5.0,6.0),(165.0,8.0,9.2),(161.6,8.9,9.8),(158.4,8.8,9.2),(155.2,8.5,8.4),(152.0,7.6,7.2),(149.4,6.4,6.0)]; reach=[180,120,112,104,100,98,96]; J=[-1+2*j/22 for j in range(23)]
P=[[np.array([w*math.sin(math.radians(q)*j),-1+d*math.cos(math.radians(q)*j),z]) for j in J] for (z,w,d),q in zip(CP,reach)]; r.grid(P,[one]*6+[{'neck_face':.75,'neck':.25}],'cap',[(j+1)/2 for j in J],[1-i/6 for i in range(7)],'cap',lambda m:(0,-1,min(m[2],162)),lined='cap')
hx=lambda q,o:tuple(ip(q,[t[0] for t in CP[::-1]],[t[k] for t in CP[::-1]])+o for k in(1,2))
for row,(top,n,ln,out) in enumerate(((156,8,8.6,1.4),(161.4,9,9.0,2.0))):
    for i in range(n):
        a=math.radians(-104+(i+.5*(row%2)+.25)*208/n); at=lambda q,o,da=0:np.array([hx(q,o)[0]*math.sin(a+da),-1+hx(q,o)[1]*math.cos(a+da),q]); e=(i*7%4)*.6
        blade(r,(at(top+1.4,-.6),at(top-2.2,.4+.3*row),at(top-5.4,.9+.4*row),at(top-ln-e,out,.10*(-1)**i)),2.7,.8,.25*((i+row)%4))
# the beard: a shell on the jaw from the sideburns to under the chin, its edge in points; it moves with the jaw. Then a moustache
S=[-12.0,-10.6,-9.2,-7.8,-6.4,-5.0,-3.7,-2.4,-1.2,0,1.2,2.4,3.7,5.0,6.4,7.8,9.2,10.6,12.0]
btop=lambda s:float(ip(abs(s),[0,1.4,2.3,3.4,5.0,7.8,10.6,12.0],[151.45,151.5,152.2,153.3,153.7,154.9,157.6,158.2]))
bbot=lambda i,s:float(ip(abs(s),[0,3.7,7.8,12.0],[144.6,145.6,148.2,150.6]))+(.9 if i%2==0 else -.5)*(abs(s)<8.5)
OUT=[(0,-.12),(.10,.55),(.35,1.15),(.65,1.5),(.88,1.15),(1,.35)]
def bp(k,o,i,s):
    z=btop(s)+(bbot(i,s)-btop(s))*k; q=HEAD.at(s,max(z,150.4),o); fr=max(0,1-abs(s)/9); q[2]=z; q[1]-=.9*fr*math.sin(pi*min(1,k*1.1))-1.6*fr*max(0,k-.75)*2; return q
bw=lambda i,s:{'ago':.55*max(0,1-abs(s)/8),'neck_face':1-.55*max(0,1-abs(s)/8)}
P=[[bp(k,o,i,s) for i,s in enumerate(S)] for k,o in OUT]; P.append([np.array([q[0]*.72,q[1]*.45+.6,q[2]+1.6]) for q in P[-1]]); W=[[bw(i,s) for i,s in enumerate(S)]]*7
r.grid(P,W,'beard',S,[[min(158,max(143,q[2])) for q in t] for t in P[:-1]]+[[143.2]*len(S)],'beard',lambda m:(0,0,max(149.5,min(m[2],152))))
for s in(1,-1): blade(r,((s*.05,-12.5,153.75),(s*1.4,-12.3,153.6),(s*2.7,-11.4,152.8),(s*3.5,-10.9,151.2)),.85,.55,.25*(s>0),middle=(0,-6,153))
print('hair',r.save('hair.npz'))
# a knit cap with a rolled brim, a brass buckle, a lantern at the right hip
KC=[(161.2,9.2,10.6),(164.0,9.6,11.0),(167.4,8.9,10.3),(170.2,6.7,7.9),(171.8,3.4,4.2)]; tilt=lambda q:q+np.array([0,0,-.16*(q[1]+1)*(q[2]>0)*.6])
P=[[tilt(np.array([w*math.sin(a),-.9-d*math.cos(a),z])) for a in A] for z,w,d in KC]; I=h.grid(P,one,'wool',U,[0,.3,.6,.85,1],'cap',(0,-1,162),closed=True); h.cap(I[-1],'wool',(.5,.98),'cap',(0,-1,160),lift=(0,0,.6))
P=[[tilt(np.array([(w)*math.sin(a),-.9-(d)*math.cos(a),z])) for a in A] for z,w,d in((161.6,8.6,10.0),(160.6,9.6,11.0),(161.0,10.3,11.7),(164.0,10.4,11.8),(164.9,9.8,11.2),(164.4,9.2,10.6))]; h.grid(P,one,'brim',U,[0,.1,.25,.75,.9,1],'brim',lambda m:(0,-1+(m[1]+1)*.88,162.8) if abs(m[2]-162.8)<9 else (0,-1,162),closed=True)
yb=-2.6-(cast(*kit.whole('jack'),0,110,0,-2.6)+1.75); bw_=kit.near('suit')((0,yb,108)); T=[(-2.3,106.1),(2.3,106.1),(2.3,110.1),(-2.3,110.1)]; at=lambda x,y,l:np.array([x,yb-.1-l+.02*x*x,y]); h.plate(T,'brass',lambda x,y:(.5+x/5,.5+(y-108.1)/5),bw_,'buckle',at,.7,(0,0,108))
lw={'under':.55,'R_leg_01':.45}; o=np.array([-14.6,-9.4,0]); ring=lambda z,R:[o+np.array([R*math.sin(t),-R*math.cos(t),z]) for t in np.arange(8)*pi/4]; u8=[i/8 for i in range(9)]
for cell,rows in(('brass',((93.2,.05),(93.2,2.1),(94.4,2.1),(94.5,1.5))),('glass',((94.4,1.5),(96.4,1.85),(98.6,1.5))),('brass',((98.5,1.5),(98.6,2.1),(99.5,1.9),(101.4,.05)))): h.grid([ring(*t) for t in rows],lw,cell,u8,[i/(len(rows)-1) for i in range(len(rows))],'lantern',lambda m,z=(rows[0][0]+rows[-1][0])/2:o+np.array([0,0,z]),closed=True)
B=[o+np.array([1.5*math.cos(t)*.7,-1.5*math.cos(t)*.7,101+4.6*math.sin(t)]) for t in np.linspace(0,pi,7)]; h.grid([[b+np.array([.28*x,.28*x,.28*y]) for x,y in((1,0),(0,1),(-1,0),(0,-1))] for b in B],lw,'brass',[0,.25,.5,.75,1],[i/6 for i in range(7)],'handle',lambda m:B[int(np.argmin([((b-m)**2).sum() for b in B]))],closed=True)
print('gear',h.save('gear.npz'))
finish({'clothes':CL,'gear':AC,'hair':HR,'face':FA},HEAD,COL,{'clothes':1024,'gear':256,'hair':512,'face':512})
