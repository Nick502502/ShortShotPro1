"""Bouwt de nieuwe iconenset. nieuw() -> {nummer: (Gv, w, h, soort)} (zelfde vorm als gvffkunst.kunst(), dus zo in STIJL.BIN te bouwen); tekens() -> {code: (soort, bytes)} voor FONT_ICON.
Uit het stockbeeld komt enkel: maat van het vak, plaats en grootte van de tekening, en of er een vlak of rand bij hoort. Geen vormen van Fujifilm."""
import os,sys; W=os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))+'/'; sys.path[:0]=[W+'stijl/iconen',W+'stijl/py',W+'stijl/ref']
from gvf import *; import lijst as L, picto as P, passen as A, kunst as Q; from beknopt import Gv
from kunst import schuif
# tekens die bij weergave los over de foto staan: eigen donker vlak, want de firmware kiest er een stijl zonder tweede kleur bij (gemeten: 1,6 op 1 op een lichte lucht)
MET_VLAK={0x7b5,0x7d2,0x7d3,0x7d4,0x7d5,0x459,0x6f7,0x72e,0x457,0x584,0x394,0x357,0x358,0x7b1,0x7b2,0x7b3,0x7c2}
HOGER={0x572:3}          # sleutel in MOUNT ADAPTOR SETTING: de onderkant van het kader stak 3 beeldpunten onder het keuzevenster uit (stock dekt dat af met een dikkere vensterrand)
PLAATVRIJ={0x521,0x687,0x7e8,0x7e9,0x83e,0x841,0x843}          # wijzers: de plaat zou de schaal eronder wissen (V4.2 zag dat bij stock)
def plaat(n):
    """heeft het stockbeeld een vol wit vlak onderaan? De firmware geeft dat vlak de tweede kleur van de tekenstijl. In de optische zoeker is de letter ZWART en dat vlak WIT:
    zonder plaat stond er zwart op zwart (M en F5.6 verdwenen, fout van fase A). Is het vlak in een stijl doorzichtig, dan verandert de plaat niets aan wat stock doet."""
    w,h,s,_=rij(n)
    if s!=1 or n in PLAATVRIJ: return False
    g=parse(ruw(n)); q=g['paths'][0]; k=g['paints'][q['fill']]
    if not q['mode']&2 or k['type']!='color' or min(k['rgba'])<.99: return False
    x,y,b,c=omvang(q,h,g); return x<=.6 and y<=.6 and b>=w-1.2 and c>=h-1.2
def smal(s,b,h):
    """kleinste vak (40 px): '+1' en daarnaast een grote breuk met streep, zodat 1/3 en 2/3 uit elkaar te houden zijn"""
    kop,fr=s[:-1],s[-1]; V=[]; x=0
    if kop: V,x=Q.letters(kop,18 if len(kop)>1 else 21,0,-9.6 if len(kop)>1 else -8.6,'R'); x+=1
    q=22; a,w1=Q.letters('1' if fr=='⅓' else '2',q,0,0,'R'); c,w2=Q.letters('3',q,0,0,'R'); w=max(w1,w2); V+=schuif(a,x+(w-w1)/2,-19)+[Q.rect(round(x),-17,round(w),1.3)]+schuif(c,x+(w-w2)/2,0); return A.nul(V)
def breuk(s,b,h):
    """'−1⅓ EV' met een kleine gestapelde breuk"""
    if b<=40 and s[-1] in '⅓⅔' and h>=30: return smal(s,b,h)
    kop,ev=(s[:-3],True) if s.endswith(' EV') else (s,False); fr=kop[-1] if kop[-1] in '⅓⅔' else None; kop=kop[:-1] if fr else kop; p=min(h/.72,30)
    while 1:
        V=[]; x=0; q=max(12,p*.6); g='L' if p>=24 else 'R'
        if kop: v,w=Q.letters(kop,p,gew=g); V+=v; x=w+1
        if fr:
            z=.72*p; v,w=Q.letters('1' if fr=='⅓' else '2',q,x,-z+.72*q,'R'); V+=v; V.append(Q.lijn(x+w*.35,0.6,x+w+q*.42,-z-.6,1.1)); v,w2=Q.letters('3',q,x+w+q*.12,0,'R'); V+=v; x+=w+q*.12+w2
        if ev: v,w=Q.letters('EV',max(11,p*.7),x+p*.25,0,'R'); V+=v
        V,w,hh=A.nul(V)
        if w<=b or p<=12: return V,w,hh
        p=max(12,p*.94)
def streepjes(s,b,h):
    p=min(h/.72,40); V,x=Q.letters(s,p) if s else ([],0); d=(b-x)/3; return A.nul(V+[Q.rect(x+2+i*d,-p*.36,d*.72,1.6) for i in range(3)])
def omvang(q,h,g):
    c=cairo.Context(cairo.ImageSurface(cairo.FORMAT_ARGB32,8,8)); pad(c,q); a,b,X,Y=c.path_extents(); L_,B_,R_,O_=g['box']; y0=min(B_,O_); return a-L_,h-(Y-y0),X-a,Y-b
def inkt(n):
    """vak van de tekening in het stockbeeld (voorgrond), of er een doorschijnend vlak achter zit, en of er een rand om hoort"""
    w,h,s,_=rij(n); d=ruw(n); g=parse(d); chip=None; rand=False
    for q in g['paths']:
        if q['mode']&2:
            c=g['paints'][q['fill']]['rgba']
            if g['paints'][q['fill']]['type']=='color' and .4<c[3]<.9 and max(c[:3])<.1: chip=omvang(q,h,g)
        if q['mode']&1 and g['paints'][q['stroke']]['type']=='color' and g['paints'][q['stroke']]['rgba'][:3]==(1,0,0) and q['mode']&2 and g['paints'][q['fill']]['rgba'][:3]!=(1,0,0): rand=True
        if q['mode']&3==1 and g['paints'][q['stroke']]['type']=='color' and g['paints'][q['stroke']]['rgba'][:3]==(1,0,0): rand=True
    if s==1: I=teken(d,w,h,((1,1,1,1),(0,0,0,0),(0,0,0,0)))
    else: I=teken(d,w,h)
    M=I.convert('RGBA').split(); m=M[3].point(lambda v:255 if v>110 else 0) if s==1 else I.convert('RGB').convert('L').point(lambda v:255 if v>140 else 0)
    if chip:   # vlak telt niet als tekening
        J=teken(d,w,h,((1,1,1,1),(0,0,0,0),(0,0,0,0))).convert('RGBA'); m=Image.eval(J.convert('L'),lambda v:255 if v>150 else 0)
    return m.getbbox() or (w*.15,h*.2,w*.85,h*.8),chip,rand
def een(n,maker):
    w,h,s,_=rij(n); pl=plaat(n); (x0,y0,x1,y1),chip,rand=inkt(n); k=2 if min(w,h)<=48 else 4
    if (x1-x0<6 or y1-y0<4) and not getattr(maker,"vast",0): x0,y0,x1,y1=min(x0,w*.15),min(y0,h*.2),max(x1,w*.85),max(y1,h*.8)
    if chip:
        cx,cy,cw,ch=chip; cx,cy=max(0,cx),max(0,cy); cw,ch=min(cw,w-cx),min(ch,h-cy); x0,y0,x1,y1=max(x0,cx+4),max(y0,cy+5),min(x1,cx+cw-4),min(y1,cy+ch-5)
        if x1-x0<cw*.5: x0,x1=cx+4,cx+cw-4
        if y1-y0<ch*.4: y0,y1=cy+6,cy+ch-6
    if isinstance(maker,tuple) and maker[0]=='ev' and not maker[1].endswith('EV') and not chip: x0,x1=1,w-1          # breuken krijgen de volle breedte van het vak
    b,q=min(x1-x0,w-2),min(y1-y0,h-2.5); V,vw,vh=breuk(maker[1],b,q) if isinstance(maker,tuple) and maker[0]=='ev' else streepjes(maker[1],b,q) if isinstance(maker,tuple) else maker(b,q)
    l,r=x0,w-x1; dx=x0 if l+6<r and not chip else x1-vw if r+6<l and not chip else x0+(b-vw)/2; dy=y0+(q-vh)/2; dx=max(.5,min(dx,w-vw-.5)); dy=max(.5,min(dy,h-vh-.5)); dx,dy=max(0,min(round(dx),int(w-vw))),max(0,min(round(dy),int(h-vh))-HOGER.get(n,0)); V=schuif(V,dx,dy); g=Gv(w,h)
    if s==2:
        if chip: g.rechthoek(*chip,g.kleur(0,0,0,.6))
        g.vormen(V,g.kleur(.93,.93,.93)); return g,w,h,2
    if pl: g.rechthoek(0,0,w,h,g.kleur(1,1,1))
    if n in MET_VLAK: g.rechthoek(0,0,w,h,g.kleur(0,0,0,.6))
    if chip: g.rechthoek(cx,cy,cw,ch,g.kleur(0,0,0,.6))
    elif rand: g.vormen(schuif(V,1,1),g.kleur(1,0,0))
    g.vormen(V,g.kleur(0,0,0)); return g,w,h,1
def voeg_plaat(k):
    g,w,h,_=k; g.kleur(1,1,1); g.rechthoek(0,0,w,h,len(g.verven)-1); g.paden.insert(0,g.paden.pop())
def nieuw():
    K={}; I={}
    for groep,nrs,maker,wat in L.G:
        for n in nrs:
            assert n<N,hex(n); K[n]=een(n,maker); I[n]=(groep,wat)
    import vlakken as X
    for n,(k,i) in X.V.items(): assert rij(n)[:2]==(k[1],k[2]),hex(n); K[n],I[n]=k,i; plaat(n) and i[0]!='vlak' and voeg_plaat(k)
    # lichtmeting uit V4.1: zelfde tekening, met de plaat van stock erbij; in de optische zoeker kiest de firmware ook in de AE-strook zwart op wit
    import os, gvffkunst; v=os.environ.get('GROEPEN'); os.environ['GROEPEN']='geen'; oud=gvffkunst.kunst(); os.environ.pop('GROEPEN') if v is None else os.environ.__setitem__('GROEPEN',v)
    for n,t in ((0x7d9,'meervelds'),(0x7da,'spot'),(0x7dc,'gemiddeld')):
        g,w,h,s=oud[n]; q=Gv(w,h); q.verven=list(g.verven); q.paden=list(g.paden); K[n]=(q,w,h,s); I[n]=('meting','lichtmeting '+t+' (tekening van V4.1, met plaat)'); plaat(n) and voeg_plaat(K[n])
    return K,I
def tekens():
    import fontkunst as F; R={}
    for c,(f,wat) in L.T.items():
        w=F.stockbreedte(c)
        if isinstance(f,tuple): V,vw,vh=A.onder(f[1],f[2])(min(w-3,30),26); V=schuif(V,1.5,-22.5)
        else:
            V=f(); x,y,X,Y=A.vak(V); V=schuif(V,1.5-x,0); vw=X-x
            if vw+3>w: k=(w-3)/vw; V=schuif(A.op(f,k),0,0); x,y,X,Y=A.vak(V); V=schuif(V,1.5-x,-(20-20*k)/2); vw=X-x
        R[c]=F.glyph(V,min(vw+3,w),c)
    return R
if __name__=='__main__':
    import json; K,I=nieuw(); print(len(K),'beelden,',len({id(v[0]) for v in K.values()}),'; GVFF samen',sum(len(v[0].gvff()) for v in K.values()))
    T=tekens(); print(len(T),'icoontekens',sum(len(b) for _,b in T.values()),'bytes'); plek=[]; o=0
    for q in Gv.LIJST: plek.append(o); o+=len(q)
    sp=sum(len(v[0].spec(plek)) for v in K.values()); print('beknopt: vormen',o,'plaatsingen',sp,'tabel',18*len(K),'samen',o+sp+18*len(K))
