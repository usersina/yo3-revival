"""Odo Pell's pictures: a sky-striped jumper, drill shorts, green boots, an orange kite and scarf. Light from the child's right."""
import json,math,numpy as np
from clothpaint import Canvas,rgb
C=json.load(open('cells.json')); H=json.load(open('holes.json')); X=np.linspace; F=(0,0); INK=rgb('211d2b')
A0,A1,A2=map(rgb,('74bbdf','4a8bb4','2c5b80')); W0,W1,W2=map(rgb,('f7f1e2','cfc6b4','988f80')); T0,T1,T2=map(rgb,('b89a68','8a6f46','5f4a2e')); G0,G1,G2,GH=map(rgb,('5f8a4c','3f6236','263f24','a4cc88')); O0,O1,O2,OH=map(rgb,('f58d3d','c4602a','86391c','ffc890')); H0,H1,H2,HH=map(rgb,('3a3850','262436','171522','6d7a9e')); S0,S1,S2=map(rgb,('c98f66','9a6243','6b3f2c')); B0,B1=map(rgb,('8a6444','5c3f2a'))
c=Canvas(C['clothes'],1024)
with c.cell('suit') as s: s.fill(T2)
with c.cell('leg') as s:                    # the leg's skin; under the shorts it is dark
    s.fill(S0); s.poly([(-.1,25),(.18,25),(.15,45),(.19,56),(.16,70),(-.1,70)],S1); s.poly([(1.1,25),(.76,25),(.80,44),(.74,54),(.79,70),(1.1,70)],S1); s.poly([(-.1,60),(1.1,60),(1.1,101),(-.1,101)],S2); s.ink([(.42,49.6),(.5,48.8),(.58,49.6)],1.8,S1); s.poly([(.42,55.6),(.5,57),(.58,55.8),(.5,54.8)],S1); s.poly([(.55,51.6),(.63,53.4),(.66,52.4),(.58,50.6)],W0,edge=1.4,ink=S2)
with c.cell('shorts') as s:
    s.fill(T0); s.poly([(-.1,55),(.18,55),(.15,75),(.19,101),(-.1,101)],T1); s.poly([(1.1,55),(.74,55),(.78,72),(.73,101),(1.1,101)],T1); s.poly([(1.1,55),(.92,55),(.94,101),(1.1,101)],T2); s.poly([(-.1,55),(.05,55),(.04,101),(-.1,101)],T2); s.poly([(-.1,82),(1.1,82),(1.1,101),(-.1,101)],T2)
    for a,b,t,k in(((.36,57),(.41,57),(.44,70),.05),((.62,57),(.67,57),(.60,72),-.05),((.50,57),(.53,57),(.52,65),.03),((.80,57),(.84,57),(.80,74),.04),((.20,57),(.24,57),(.26,72),.04)): s.fold(a,b,t,T1 if .2<a[0]<.7 else T2,k,1.5)
    s.ink([(0,60.4),(1,60.4)],1.5,T2,taper=F); s.poly([(.70,66),(.90,66),(.90,78),(.70,78)],T1,edge=2); s.poly([(.69,75),(.91,75),(.91,79),(.69,79)],T0,edge=2); s.disc((.80,76.4),(.014,.7),W1,edge=1.2)
BANDS=[(z,z+4.6) for z in np.arange(85,120,9.2)]+[(126.4,150)]       # the yoke is plain: stripes would meet the sleeve's in teeth
def striped(s,u0,u1,shade,deep):
    s.fill(A0); [s.poly([(u0,a),(u1,a),(u1,b),(u0,b)],W0) for a,b in BANDS]
    for area,(p,q) in((shade,(A1,W1)),(deep,(A2,W2))):
        for poly in area:
            s.poly(poly,p)
            for a,b in BANDS: clipped=clip(poly,a,b); (len(clipped)>2 and s.poly(clipped,q))
def clip(poly,lo,hi,k=1):
    for lim,sg in((lo,1),(hi,-1)):
        out=[]
        for p,q in zip(poly,poly[1:]+poly[:1]):
            a,b=sg*(p[k]-lim),sg*(q[k]-lim)
            if a>=0: out.append(p)
            if a*b<0: t=a/(a-b); out.append(tuple(np.array(p)+(np.array(q)-np.array(p))*t))
        poly=out
        if len(poly)<3: return []
    return poly
with c.cell('top') as s:
    striped(s,0,39,[[(39,105),(22,105),(19,113),(21.5,122),(18,131),(20.5,140),(19,149),(39,149)],[(5,149),(8,141.6),(15,140.8),(20,142),(20,149)]]+[[(19,134),(19.4,128.4),(8.6,125.4)]],[[(39,105),(33,105),(31.5,120),(33.5,134),(32,149),(39,149)]]+[[(19.6,126),(19.6,122),(11.4,119.6)]])
    s.poly([(7.2,105),(9.6,105),(9.2,149),(6.8,149)],B0,edge=2); s.poly([(7.2,118),(9.6,118),(9.5,121),(7.1,121)],rgb('d8c08a'),edge=1.8)          # the kite's harness
with c.cell('hem') as s:
    striped(s,0,1,[[(.07,82),(.10,95),(.08,113),(.60,113),(.57,96),(.60,82)]]+[[(u-.02,83),(u+.02,83),(u+.01,100)] for u in(.72,.80,.90,.97,.03)],[[(.22,82),(.24,96),(.23,113),(.47,113),(.45,94),(.48,82)]]+[[(u-.02,83),(u+.02,83),(u+.01,102)] for u in(.13,.19,.53)])
    s.poly([(0,82),(1,82),(1,89.2),(0,89.2)],W0); s.poly([(.07,82),(.60,82),(.60,89.2),(.07,89.2)],W1); s.poly([(.23,82),(.47,82),(.47,89.2),(.23,89.2)],W2); [s.ink([(u,83.8),(u,88.6)],1.3,W2,taper=F) for u in X(0,1,56)]; [s.ink([(0,z),(1,z)],2.2,taper=F) for z in(83.6,89.3)]
with c.cell('sleeve') as s:
    s.fill(A0); BX=[(11,21.4)]+[(x,x+4.6) for x in np.arange(26,66,9.2)]; [s.poly([(a,0),(a,1),(b,1),(b,0)],W0) for a,b in BX]
    for poly,(p,q) in(([(11,-.1),(11,.22),(18,.14),(26,.22),(32,.14),(38,.20),(46,.13),(54,.21),(67,.16),(67,-.1)],(A1,W1)),([(11,1.1),(11,.76),(20,.83),(28,.75),(37,.82),(47,.76),(57,.82),(67,.78),(67,1.1)],(A1,W1)),([(11,1.1),(11,.92),(30,.94),(48,.91),(67,.93),(67,1.1)],(A2,W2)),([(35.2,0),(37.4,0),(33.8,.42)],(A2,W2)),([(37.8,0),(39.6,0),(39.4,.36)],(A2,W2)),([(54,.34),(54,.44),(47,.40)],(A1,W1)),([(54,.58),(54,.68),(48.6,.63)],(A1,W1)),([(12,.27),(12,.35),(20,.33)],(A1,W1)),([(12,.52),(12,.60),(19,.57)],(A1,W1))):
        s.poly(poly,p)
        for a,b in BX: q_=clip(poly,a,b,0); (len(q_)>2 and s.poly(q_,q))
    for a,b in(((35.2,.02),(33.9,.40)),((37.8,.02),(39.4,.34)),((54,.34),(47.4,.40)),((54,.58),(48.8,.63))): s.ink([a,b],1.5,taper=(0,1))
with c.cell('boot') as s:
    s.fill(G0); s.poly([(.60,2),(.64,37),(1.1,37),(1.1,0),(.5,0)],G1); s.poly([(-.1,37),(.14,37),(.12,14),(-.1,12)],G1); s.poly([(-.1,-1),(1.1,-1),(1.1,2.6),(-.1,2.6)],W1); s.ink([(0,2.7),(1,2.7)],2.4,taper=F); s.poly([(-.1,33),(1.1,33),(1.1,37),(-.1,37)],G1); s.ink([(0,33),(1,33)],2,taper=F)
    for a,b,t in(((.16,20),(.16,22.5),(.52,24)),((.74,17),(.74,20),(.45,19)),((.18,12.2),(.18,14.4),(.5,14.6))): s.fold(a,b,t,G2,.05,1.5)
    s.poly([(.30,20),(.36,20),(.38,31),(.31,31)],GH); s.poly([(.05,5.2),(.24,7.8),(.28,6.6),(.1,4.2)],GH)
for n in('cuff','sock'):
    with c.cell(n) as s: s.fill(W0); s.poly([(0,0),(.34,0),(.34,1),(0,1)] if n=='cuff' else [(.6,0),(1,0),(1,1),(.6,1)],W1); [s.ink([(u,.05),(u,.95)],1.2,W2,taper=F) for u in X(0,1,24)]; [s.ink([(0,v),(1,v)],2.4,taper=F) for v in(.06,.94)]
with c.cell('scarf') as s:                  # u across the roll (.25 its top), v round the neck from the front to the left
    s.fill(O0); s.poly([(.42,-.1),(1.1,-.1),(1.1,1.1),(.42,1.1)],O1); s.poly([(.62,-.1),(.95,-.1),(.95,1.1),(.62,1.1)],O2); s.poly([(-.1,.10),(1.1,.13),(1.1,.55),(-.1,.58)],O1); [s.fold((.0,v),(.0,v+.03),(.7,v+.02+.02*(-1)**i),O2,.05,1.4) for i,v in enumerate(X(.02,.95,13))]
with c.cell('tail') as s: s.fill(O0); s.poly([(.52,0),(1.1,0),(1.1,1),(.62,1)],O1); s.poly([(0,.08),(1,.08),(1,.20),(0,.20)],W0); s.poly([(.5,.08),(1,.08),(1,.20),(.5,.20)],W1); [s.ink([(u,0),(u,.07)],1.6,taper=F) for u in X(.05,.95,9)]; s.ink([(.04,0),(.04,1)],2.4,taper=F); s.ink([(.96,0),(.96,1)],2.4,taper=F)
with c.cell('wrist') as s: s.fill(S0); s.poly([(.5,0),(1,0),(1,1),(.5,1)],S1)
with c.cell('in') as s: s.fill(rgb('24455c'))
c.save('paint_clothes.png')
c=Canvas(C['gear'],256)
for n,(p,q,l) in(('kite',(O0,W0,INK)),('back',(O2,W2,INK))):
    with c.cell(n) as s:
        s.fill(p); s.poly([(0,0),(0,1.1),(1.1,0)],q); s.poly([(0,0),(0,-1.1),(-1.1,0)],q)
        if n=='kite': s.poly([(0,0),(1.1,0),(0,-1.1)],O1); s.poly([(0,0),(0,1.1),(.38,.7),(.2,.2)],W1); s.disc((0,0),(.3,.3),A0,edge=2); s.disc((0,0),(.14,.14),W0,edge=1.6)
        s.ink([(0,1),(1,0),(0,-1),(-1,0),(0,1)],4.4,taper=F,smooth=False)
with c.cell('wood') as s: s.fill(B0); s.poly([(.5,0),(1,0),(1,1),(.5,1)],B1)
with c.cell('bow') as s: s.fill(A0); s.poly([(.5,.5),(1,0),(1,.4)],A1); s.ink([(.5,.5),(1,1),(1,0),(.5,.5)],4,taper=F,smooth=False)
c.save('paint_gear.png')
c=Canvas(C['hair'],512)
with c.cell('cap') as s: s.fill(H0); s.poly([(0,0),(1,0),(1,.55),(0,.55)],H1); [s.fold((u,-.05),(u+.03,-.05),(u*.92+.04,(.8,.55,.92)[i%3]),H2,.05*(-1)**i,1.5,H2) for i,u in enumerate(X(0,.97,20))]
with c.cell('lock') as s:
    for i in range(4):
        a=.25*i; s.poly([(a,-.1),(a+.155,-.1),(a+.155,1.1),(a,1.1)],H0); s.poly([(a+.155,-.1),(a+.26,-.1),(a+.26,1.1),(a+.155,1.1)],H1); s.poly([(a+.10,-.1),(a+.155,-.1),(a+.155,.9),(a+.12,.6)],H1); s.poly([(a,.82),(a+.26,.82),(a+.26,1.1),(a,1.1)],H1); s.poly([(a+.03,.50),(a+.06,.47),(a+.075,.66),(a+.05,.71)],HH); s.ink([(a+.085,.98),(a+.08,.5),(a+.075,.1)],1.6,H2); [s.ink([(a+e,0),(a+e,1)],2.4,H2,taper=F) for e in(.003,.15)]
c.save('paint_hair.png')
CX,CZ,IR=3.75,157.15,2.9
EX0,EX1=min(p[0] for p in H[0]),max(p[0] for p in H[0]); ARC=[(EX0-.2+(EX1-EX0+.5)*k,156.5-1.0*math.sin(math.pi*k)) for k in X(0,1,15)]
for LOOK in('','smile','angry','closed'):
    c=Canvas(C['face'],512)
    with c.cell('skin') as s:
        s.fill(S0); s.poly([(14,142),(14,169),(8.6,169),(7.6,163),(8.4,159),(7.4,156),(7.0,154),(5.0,151.4),(3.0,149.6),(3.0,142)],S1); s.poly([(-14,142),(-14,169),(-10,169),(-9.4,160),(-8.8,155),(-6.2,151.4),(-4.4,149.6),(-4.4,142)],S1); s.poly([(-14,149.8),(0,149.6),(14,149.8),(14,142),(-14,142)],S1); s.poly([(1.2,149.6),(14,149.8),(14,142),(2,142)],S2)
        s.poly([(-14,163.6),(-8.6,161.6),(-6.4,162.8),(-4.4,160.6),(-2.4,162.2),(.2,160.2),(2.4,162.2),(4.6,160.6),(6.6,162.4),(8.6,160.6),(14,161),(14,169),(-14,169)],S1)
        s.poly([(.05,155.4),(.05,154.4),(.5,154.05),(.9,154.15),(.62,154.8)],S1); s.ink([(-.3,154.0),(.05,153.85),(.45,154.0)],1.7,S2)
        for sx in(1,-1): s.poly([(sx*4.4,154.5),(sx*5.6,154.8),(sx*6.6,154.5),(sx*6.2,153.7),(sx*5.0,153.6)],rgb('d08058') if sx<0 else rgb('a2593c'),smooth=True); [s.ink([(sx*(4.9+.7*i),154.5),(sx*(4.7+.7*i),153.9)],1.2,S2) for i in range(2)]
        for a,sx in((H[0],1),(H[1],-1)):
            q=sorted([(sx*u,v) for u,v in a],key=lambda p:math.atan2(p[1]-157.1,p[0]-3.8)); ln=156.7; up=sorted([p for p in q if p[1]>ln]); lo=sorted([p for p in q if p[1]<=ln]); m=lambda Q:[(sx*u,v) for u,v in Q]; x1=max(p[0] for p in q); x0=min(p[0] for p in q)
            if LOOK=='closed': s.ink(m(ARC),4.0,INK); s.ink(m([(x0+.7,158.4),(x0+2.1,158.8),(x1-.4,158.5)]),1.3,S2)
            else: s.poly(m([(x0-.15,157.0)]+[(u,v+.42) for u,v in up]+[(x1+.75,157.7)]+[(u,v+.02) for u,v in up[::-1]]),INK); s.poly(m(q),INK); s.ink(m([(u,v-.14) for u,v in lo]),1.6,S2); s.ink(m([(x0+.8,159.75),(x0+2.2,160.1),(x1-.2,159.7)]),1.2,S2)
            u_={'smile':.5}.get(LOOK,0); i_=-.95 if LOOK=='angry' else 0; s.poly(m([(x0+.1,160.75+u_+i_),(x0+1.9,161.5+u_+i_*.4),(x1-.1,161.3+u_),(x1+.6,160.5+u_),(x1-.5,160.85+u_),(x0+1.8,160.95+u_+i_*.5)]),H1)
        L=rgb('5a2a20')
        if LOOK=='smile': s.poly([(-1.9,153.0),(0,152.5),(1.9,153.0),(1.2,151.4),(0,150.95),(-1.2,151.4)],rgb('7a2c30'),edge=1.8,ink=L); s.poly([(-1.6,152.88),(0,152.44),(1.6,152.88),(1.3,152.3),(.35,152.05),(.35,152.4),(-.1,152.4),(-.1,152.03),(-1.3,152.3)],rgb('f8f2e8')); s.poly([(-.7,151.2),(0,151.6),(.7,151.2),(0,151.0)],rgb('d07a78'))       # a missing tooth
        elif LOOK=='angry': s.ink([(-1.5,151.6),(-.7,152.3),(0,152.45),(.7,152.3),(1.5,151.6)],3.6,L); s.ink([(1.9,152.6),(2.3,152.0)],1.4,S2); s.ink([(-1.9,152.6),(-2.3,152.0)],1.4,S2)
        else: s.ink([(-1.5,152.55),(-.7,152.25),(0,152.2),(.8,152.3),(1.6,152.75)],2.4,L)
    with c.cell('iris') as s:
        s.fill(rgb('f6f4ee')); s.poly([(-1.1,1.1),(1.1,1.1),(1.1,.36),(-1.1,.30)],rgb('b9bcc6')); V=lambda a,b,k=1.:[(.42*k*math.cos(t),-.04+.55*k*math.sin(t)) for t in X(a,b,24)]
        s.disc((0,-.04),(.48,.61),INK); s.disc((0,-.04),(.42,.55),rgb('a86a34')); s.poly(V(math.pi*1.05,math.pi*1.95)+[(.22,-.16),(0,-.24),(-.22,-.16)],rgb('eebc6c')); s.poly(V(.05,math.pi-.05)+[(-.22,.16),(0,.1),(.22,.16)],rgb('5c3218')); s.disc((0,-.04),(.18,.25),INK); s.disc((-.18,.20),(.13,.15),rgb('ffffff')); s.disc((.19,-.28),(.07,.07),rgb('fff2d8'))
    with c.cell('mouth') as s: s.fill(rgb('5a2024')); s.poly([(-.6,-1),(.6,-1),(.4,-.45),(-.4,-.45)],rgb('b9606a'))
    with c.cell('lid') as s: s.fill(INK)
    if LOOK=='closed':
        with c.cell('iris') as s: s.fill(S0); s.ink([((u-CX)/IR,(v-CZ)/IR) for u,v in ARC],7.4,INK,taper=(0,0))
        with c.cell('lid') as s: s.fill(S0)
    c.save('paint_face%s.png'%('_'+LOOK if LOOK else ''))
