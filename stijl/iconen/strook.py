"""Strook onderaan in STANDARD en CUSTOM: 40 % zwart, zodat het livebeeld bij 4:3 erdoor te zien is, en elk teken in de strook krijgt een donkere rand van 1 punt (hoort bij groep 2).
De rand is de omtrek van de tekening zelf, een punt naar buiten geschoven, in vast zwart van 80 %. Een vaste, doorschijnende kleur volgt de tekenstijl van de firmware niet: de rand blijft donker als de waarde rood of geel wordt."""
import math, struct
from beknopt import Gv
DEKKING,OUD,RAND,DIK=.4,.8,.8,1.0          # strook nu, strook in V4.2, dekking van de rand, dikte in punten
def contouren(k):
    """vorm uit Gv.LIJST -> gesloten veelhoeken in punten (krommen in rechte stukjes, afwijking hoogstens ongeveer 0,1 punt)"""
    ns,nc=struct.unpack_from('<2H',k); sg=k[4:4+ns]; c=[v/32 for v in struct.unpack_from(f'<{nc}h',k,4+(ns+1&~1))]; R=[]; p=[]; i=0
    for s in sg:
        if s in (2,4):
            if s==2 and p: R.append(p); p=[]
            p.append((c[i],c[i+1])); i+=2
        elif s==10:
            a,m,b=p[-1],(c[i],c[i+1]),(c[i+2],c[i+3]); i+=4; bocht=math.hypot(a[0]-2*m[0]+b[0],a[1]-2*m[1]+b[1])/4; n=max(1,math.ceil(math.sqrt(bocht/.12)))
            p+=[tuple((1-t)**2*a[j]+2*t*(1-t)*m[j]+t*t*b[j] for j in (0,1)) for t in (q/n for q in range(1,n+1))]
        elif s==0 and p: R.append(p); p=[]
        elif s: raise ValueError(f'segment {s}')
    if p: R.append(p)
    return R
opp=lambda p:sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(p,p[1:]+p[:1]))/2
def buiten(p,d):
    """veelhoek d punten naar buiten (d < 0: naar binnen), hoeken hoogstens 1,5 d ver; schuine lijnen iets dikker, anders blijven er in de rand gaatjes van een beeldpunt"""
    q=[]
    for v in p:
        if not q or math.dist(v,q[-1])>.12: q.append(v)
    while len(q)>1 and math.dist(q[0],q[-1])<=.12: q.pop()
    if len(q)<3: return None
    r=[]
    for a,b,c in zip(q[-1:]+q[:-1],q,q[1:]+q[:1]):
        n=[]
        for u,v in ((a,b),(b,c)): l=math.dist(u,v); n.append(((v[1]-u[1])/l,-(v[0]-u[0])/l))
        x,y=n[0][0]+n[1][0],n[0][1]+n[1][1]; l2=x*x+y*y; f=min(2/l2,1.5/math.sqrt(l2)) if l2>1e-3 else 0; f*=1+.6*max(abs(u*v) for u,v in n); r.append((b[0]+d*f*x,b[1]+d*f*y))
    return r
def rand(k,dik=DIK,verf=((0,0,0,255),)):
    """beeld (g, w, h, soort) -> zelfde beeld met een donkere rand rond alles wat de voorgrondkleur krijgt; een oude rode schaduw vervalt"""
    g,w,h,s=k; q=Gv(w,h); q.verven=list(g.verven); vg=[i for i,v in enumerate(q.verven) if v in verf]; rood={i for i,v in enumerate(q.verven) if v[:3]==(255,0,0)}; S=[]
    for v,L in g.paden:
        if v not in vg: continue
        for i,x,y in L:
            P=contouren(Gv.LIJST[i])
            if not P: continue
            om=1 if opp(max(P,key=lambda p:abs(opp(p))))>0 else -1; sg=[]
            for p in P:
                r=buiten(p,om*dik)
                if r and opp(r)*opp(p)>0: sg+=[('M',r[0][0]+x/32,r[0][1]+y/32)]+[('L',a+x/32,b+y/32) for a,b in r[1:]]+[('Z',)]
            if sg: S.append(q._vorm(sg))
    assert S; z=q.kleur(0,0,0,RAND); q.paden=[(z,S)]+[(v,L) for v,L in g.paden if v not in rood]; assert len(q.gvff())<=4*1536,(w,h,len(q.gvff())); return q,w,h,s
