"""glief.py: onze nieuwe tekeningen voor het opnamescherm in Lato Regular (OFL-1.1). Elke tekening = (Gv, b, h, soort 1): voorgrond in de kleur van de camera, donkere rand vast zwart.
Een woord is een beeld; cijfers zijn losse beelden met een vaste breedte (de cijfers van Lato zijn allemaal 0,58 em breed)."""
import sys; X='../../../stijl/'; sys.path[:0]=[X+'iconen',X+'py',X+'ref']; sys.dont_write_bytecode=True
from beknopt import Gv; import kunst as Q, strook
from kunst import letters,rect,schuif,kaderrond,ring,schijf,poly,lijn
GEW='R'
_L=letters
def letters(s,px,x=0.0,y=0.0,gew='R',sx=1.0,tol=.16):
    """zoals kunst.letters, maar elke letter op een veelvoud van 1/32 punt: dan is dezelfde letter overal dezelfde vorm en staat ze maar een keer in het geheugen"""
    V=[]; x0=x; q=lambda v: round(v*32)/32
    for c in s: v,w=_L(c,px,0,0,gew,sx,tol); V+=schuif(v,q(x),q(y)); x+=w
    return V,x-x0
# de grens van 6.144 bytes in strook.rand geldt voor het compacte formaat (uitpakbuffer); wij leggen gewone GVFF neer, dus die toets vervalt
_b=open(strook.__file__).read().replace('bocht/.12','bocht/.2').replace('assert len(q.gvff())<=4*1536,(w,h,len(q.gvff())); ',''); exec(compile(_b,'strook14','exec'),strook.__dict__)
def gv(V,b,h,dik=1.0,dek=.8):
    g=Gv(b,h); g.vormen(V,g.kleur(0,0,0)); strook.RAND=dek
    return strook.rand((g,b,h,1),dik)[0]
def breed(s,px): return letters(s,px,gew=GEW)[1]
def woord(s,px,basis,h=48,b=None,dik=1.0,sp=0,x=1.5):
    """tekst links in een beeld, 1,5 punt van de rand (plaats voor de donkere rand); sp = extra ruimte per letter"""
    V=[]; p=x
    for c in s: v,w=letters(c,px,p,basis,GEW,tol=.22); V+=v; p+=w+sp
    w=b or round(p-sp+x+.5); return gv(V,w,h,dik)

def zacht(V,b,h,lagen):
    """letters met een zachte rand: lagen = [(dikte, dekking), ..] van buiten naar binnen, elk een omtrek in zwart; de letter zelf erbovenop"""
    g=Gv(b,h); g.vormen(V,g.kleur(0,0,0)); S=[]
    for dik,dek in lagen: strook.RAND=dek; q=strook.rand((g,b,h,1),dik)[0]; S.append((q.paden[0][1],dek))
    u=Gv(b,h); u.verven=list(g.verven); u.paden=[(u.kleur(0,0,0,dek),L) for L,dek in S]+list(g.paden); return u
