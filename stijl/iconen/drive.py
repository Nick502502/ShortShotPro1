"""De acht iconen van de DRIVE-lijst (kolom links, FUN_01471224) als eigen beelden: ongeveer de maat van stock (30 hoog, 38 breed), midden in de zwarte kolom (x 0-100) en midden in de rij (48 hoog).
De firmware zet daar lettertekens (FONT_ICON); hook_teller zet op die ene plaats het eigen beeld in de plaats. Dezelfde lettertekens in teksten en menu's blijven dus zoals ze zijn.
Tekent zonder cairo, dus gewoon bij het bouwen; niets in set.json. Hoort bij groep 1."""
import picto as P, kunst as Q
from kunst import schuif, kader
from beknopt import Gv
B,H,D=64,40,1.6          # vak om het icoon; lijndikte
KOLOM,RIJ=100,48         # breedte van de zwarte kolom, hoogte van een rij
# tekst van de firmware -> eigen beeldnummer. De nummers zijn hele diafragmawaarden (F13, F3.2 ...) die 3.82 nergens meer noemt (ze zet losse cijfers), zie proef/vrijnummers.py
NR={0x263:0x4a9,0x276:0x4ab,0x26c:0x4ad,0x271:0x4af,0x269:0x4b1,0x266:0x4b3,0x27d:0x4b5,0x260:0x4b7}
def nul(V):
    k=[kader(v) for v in V]; x,y=min(a[0] for a in k),min(a[1] for a in k); return schuif(V,-x,-y),max(a[2] for a in k)-x,max(a[3] for a in k)-y
def op(f,k):
    """pictogram op schaal k, met de lijndikte van deze lijst"""
    P.K,P.D=k,D/1.4
    try: return nul(f())
    finally: P.K=P.D=1.0
def stapel(q):
    """reeks: kader van 33 x 25 met een tweede erachter; q = (tekening, breedte, hoogte) in het voorste kader"""
    V,w,h=q; return [Q.kaderrond(0,5,33,25,2,D),Q.rect(5,0,33,D),Q.rect(38-D,0,D,25)]+schuif(V,(33-w)/2,round(5+(25-h)/2))
def woord(s,px): return nul(Q.letters(s,px,gew='R')[0])
def panorama():
    r=((0,0),(9,3.4),(45,3.4),(54,0),(54,26),(45,22.6),(9,22.6),(0,26)); return P.keten(*r,dicht=True)+[P.lijn(18,3.4,18,22.6),P.lijn(36,3.4,36,22.6)]
def tekeningen():
    return {0x263:op(P.camera,1.6)[0],0x276:stapel(op(P.camera,.86)),0x26c:stapel(op(P.berg,.92)),0x271:stapel(woord('ISO',16)),0x269:stapel(op(P.filmrol,.86)),0x266:stapel(woord('DR',17.5)),0x27d:op(panorama,1)[0],0x260:op(P.filmcamera,1.5)[0]}
def beelden():
    K={}
    for t,V in tekeningen().items():
        V,w,h=nul(V); g=Gv(B,H); g.vormen(schuif(V,round((B-w)/2),round((H-h)/2)),g.kleur(0,0,0)); K[NR[t]]=(g,B,H,1)
    return K
