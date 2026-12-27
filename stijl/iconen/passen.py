"""Zet een pictogram, woord of combinatie passend in het vak dat het stockicoon innam (zelfde plaats en uitlijning, eigen tekening)."""
import os,sys; sys.path[:0]=[os.path.dirname(os.path.abspath(__file__))]
import picto as P, kunst as Q
from kunst import kader, schuif
def vak(V): k=[kader(v) for v in V]; return min(a[0] for a in k),min(a[1] for a in k),max(a[2] for a in k),max(a[3] for a in k)
def nul(V):
    import math
    x,y,X,Y=vak(V); x,y=math.floor(x+.02),math.floor(y+.02); return schuif(V,-x,-y),X-x,Y-y
def op(f,k):
    P.K=k; P.D=max(.86,k**.35) 
    try: return f()
    finally: P.K=P.D=1.0
def pic(f):
    """pictogram zo groot als past"""
    def g(b,h):
        _,w,q=nul(op(f,1)); k=min(b/w,h/q)
        for _ in range(3): V,w,q=nul(op(f,k)); k*=min(1,b/w,h/q)
        return nul(op(f,k))
    return g
def txt(s,gew=None,maxpx=40):
    """woord: kapitaalhoogte = hoogte van het vak, smaller zetten als het niet past, nooit onder 11 px"""
    def g(b,h):
        p=max(11,min(maxpx,h/.72)); 
        for _ in range(6):
            v,w=Q.letters(s,p,gew=gew or ('L' if p>=20 else 'R'))
            if w<=b*1.02 or p<=11: break
            p=max(11,p*b/w)
        if w>b: v,w=Q.letters(s,p,gew=gew or ('L' if p>=20 else 'R'),sx=max(.72,b/w))
        return nul(v)
    return g
def onder(f,s,px=12):
    """pictogram met een woordje eronder"""
    def g(b,h):
        if h<25: return naast(f,s[0] if s!='OFF' else 'x',1,.5)(b,h)          # te laag voor twee regels: eerste letter ernaast
        p=max(11,min(h*.36/.72,18)); v,w=Q.letters(s,p,gew='R'); 
        if w>b: v,w=Q.letters(s,p,gew='R',sx=max(.75,b/w))
        t,tw,th=nul(v); a,aw,ah=pic(f)(b,h-th-max(2,h*.07)); m=max(aw,tw); return nul(schuif(a,round((m-aw)/2),round(h-th-max(2,h*.07)-ah))+schuif(t,(m-tw)/2,h-th))
    return g
def naast(f,s,dx=2,hoogte=.62):
    """pictogram met een cijfer of woord rechtsonder"""
    def g(b,h):
        p=max(12,h*hoogte/.72); v,w=Q.letters(s,p,gew='L' if p>=20 else 'R'); t,tw,th=nul(v); a,aw,ah=pic(f)(max(9,b-tw-dx),h); return nul(a+schuif(t,aw+dx,ah-th if ah>th else 0))
    return g
def paar(f,q,dx=2):
    def g(b,h): a,aw,ah=pic(f)(b*.56-dx,h); c,cw,ch=pic(q)(b*.44,h); H=max(ah,ch); return nul(schuif(a,0,round((H-ah)/2))+schuif(c,round(aw+dx),round((H-ch)/2)))
    return g
def twee(a,s,verh=.30):
    """klein woord boven een getal of groter woord (ISO 200)"""
    def g(b,h):
        p=max(11,h*verh/.72); t,tw,th=nul(Q.letters(a,p,gew='R',sx=1)[0]); r=txt(s)(b,h-th-max(3,h*.1)); v,w,q=r; m=max(tw,w); return nul(schuif(t,m-tw,0)+schuif(v,m-w,th+max(3,h*.1)))
    return g
def cijfer(c,hoogte=None):
    """los cijfer of leesteken: maat enkel uit de hoogte van een 0 in dat vak, zodat 1, punt en aanhalingsteken bij de rest passen"""
    def g(b,h): p=(hoogte or h)/.72; v,w=Q.letters(c,p,gew='L' if p>=20 else 'R'); return nul(v)
    g.vast=True; return g
