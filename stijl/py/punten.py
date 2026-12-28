"""Dunne strepen op hele beeldpunten. Een streep van 1 punt of dunner die net tussen twee beeldpunten valt, wordt op het lcd (640x480, zonder kantverzachting) helemaal niet getekend:
+1 zag er in Q uit als -1. punten.json zegt per letter of teken (som van de vorm + plaats binnen het beeldpunt) hoeveel 1/32 punt het moet opschuiven, altijd minder dan een half punt.
De lijst is gebakken door punten_bak.py (leest een klare STIJL.BIN); proef/streepjes.py keurt elk beeld van de klare kaart, dus een nieuw beeld dat niet in de lijst staat valt daar op. PUNTEN=0: niets verschoven, byte-gelijk aan V4.3 kandidaat 3; PUNTEN=kaal: enkel de basislijn van de filmnamen (daaruit bakt punten_bak.py). Nieuwe beelden: `punten_bak.py bij` vult de lijst enkel aan, zodat geen bestaand beeld wijzigt."""
import json, os, sys, hashlib
from beknopt import Gv
H=os.path.dirname(os.path.abspath(__file__))+'/'
sys.path.append(H+'../../onze'); import schakelaars as S; WIJZE=S.PUNTEN
FILMLIJN=30 if WIJZE=='0' else 30-14/32          # filmnamen op het opnamescherm: op deze hoogte vallen de dwarsstrepen (e, a, H) op het lcd en in de zoeker op een beeldpunt
QLIJN=32 if WIJZE=='0' else 30-26/32          # de extra films in Q, zelfde kleine letters: enkel rond deze hoogte blijft op het lcd en in de zoeker elke streep staan
som=lambda k:hashlib.sha256(k).hexdigest()[:16]
def zet(K):
    if WIJZE in ('0','kaal'): return K
    T=json.load(open(H+'punten.json')); S=[som(k) for k in Gv.LIJST]; gezien=set()
    for v in K.values():
        if v is None or id(v[0]) in gezien: continue
        g=v[0]; gezien.add(id(g)); P=[]
        for verf,L in g.paden: P.append((verf,[(i,x+d[0],y+d[1]) for i,x,y in L for d in (T.get(f'{S[i]}.{x%32}.{y%32}',(0,0)),)]))
        g.paden=P
    return K
