"""Schakelaar per groep van V4.3 en de indeling van de iconenset. Aan of uit: stijl/iconen/schakelaars.json, of tijdelijk met GROEPEN="1,3" (GROEPEN=geen = alles uit).
1 = menu, Q, DRIVE, MACRO, DISP, vensterranden, datum; 2 = opnamebeeld; 3 = weergave; 4 = optische zoeker (eigen varianten, zoeker.json).
De tekeningen staan gebakken in set.json (bak.py; tekenen heeft cairo nodig, bouwen niet). Alles uit = STIJL.BIN byte-gelijk aan V4.2."""
import json, os, base64
H=os.path.dirname(os.path.abspath(__file__))+'/'
def aan():
    v=os.environ.get('GROEPEN')
    if v is None: return {int(k) for k,x in json.load(open(H+'schakelaars.json')).items() if k.isdigit() and x}
    return {int(x) for x in v.split(',') if x.isdigit()}
_S=None
def set_():
    global _S
    if _S is None: _S=json.load(open(os.environ.get('ICONENSET',H+'set.json')))          # ICONENSET: enkel voor de tegenproef (rondgang.sh --tegenproef)
    return _S
def beelden(G=None):
    """-> {nummer: (Gv, w, h, soort)} van de groepen die aan staan"""
    G=aan() if G is None else G; K={}
    if not G: return K
    from beknopt import Gv
    if 2 in G: G=G|{4}          # groep 4 in set.json: beelden die ook buiten de optische zoeker kunnen staan (cijfers van de beeldteller); de zoeker zelf volgt schakelaar 4, zie zoekervarianten()
    S=set_(); vorm=[base64.b64decode(v) for v in S['vormen']]; zelfde={}
    def ix(i):
        k=vorm[i]
        if k not in Gv.VORM: Gv.VORM[k]=len(Gv.LIJST); Gv.LIJST.append(k)
        return Gv.VORM[k]
    for n,b in S['beelden'].items():
        if b['groep'] not in G or int(n) in NIET: continue
        sl=json.dumps([b[k] for k in ('w','h','soort','verven','paden')])
        if sl not in zelfde:
            g=Gv(b['w'],b['h']); g.verven=[tuple(v) for v in b['verven']]; g.paden=[(v,[(ix(i),x,y) for i,x,y in L]) for v,L in b['paden']]; zelfde[sl]=(g,b['w'],b['h'],b['soort'])
        K[int(n)]=zelfde[sl]
    return K
LIVE=0x8000
NIET={0x68d,          # is RAW, niet ISO 200 (fout in lijst.py; nergens gebruikt)
      0x3a7,0x3a8}   # kruis en hoeken bij AF-C in INFO DISPLAY: die houden de tekening van de firmware. Weghalen uit deze lijst = nieuwe tekening
def hudvarianten(G=None):
    """-> {nummer + LIVE: ..}: bracketingtekens van STANDARD en CUSTOM (hud/hudset.json had ze nog met 8 px letters)"""
    G=aan() if G is None else G; K=beelden({2}) if 2 in G else {}
    V={n+LIVE:K[n] for n in (0x4ff,0x51d,0x51e,0x51f) if n in K}
    if 0x7b5 in K:          # pijl van Panorama: op het livebeeld een rand in plaats van het donkere vlak dat hij bij weergave heeft
        import copy; g,w,h,s=K[0x7b5]; q=copy.copy(g); q.paden=[p for p in g.paden if g.verven[p[0]]!=(0,0,0,153)]; assert len(q.paden)==len(g.paden)-1
        from strook import rand; r=rand((q,w,h,s),1.3); p=[x for x in r[0].paden if r[0].verven[x[0]]==(255,255,255,255)]; r[0].paden=p+[x for x in r[0].paden if x not in p]; V[0x7b5+LIVE]=r          # dunne donkere rand: zonder was de pijl op een lichte lucht 1,7 op 1
    return V
ZOEK=0x4000          # nummer + ZOEK = variant die hook_icoon enkel in de optische zoeker kiest; None = daar het beeld van Fujifilm houden
def zoekervarianten(G=None):
    """-> {nummer + ZOEK: (Gv, w, h, soort) of None}. Schakelaar 4 aan: eigen varianten. Uit terwijl 2 aan staat: alles wat groep 2 vervangt blijft in de optische zoeker van Fujifilm."""
    G=aan() if G is None else G; K={}
    if 4 not in G: return {n+ZOEK:None for n in beelden({2})} if 2 in G else K
    from beknopt import Gv
    S=json.load(open(H+'zoeker.json')); vorm=[base64.b64decode(v) for v in S['vormen']]
    def ix(i):
        k=vorm[i]
        if k not in Gv.VORM: Gv.VORM[k]=len(Gv.LIJST); Gv.LIJST.append(k)
        return Gv.VORM[k]
    for n,b in S['beelden'].items(): g=Gv(b['w'],b['h']); g.verven=[tuple(v) for v in b['verven']]; g.paden=[(v,[(ix(i),x,y) for i,x,y in L]) for v,L in b['paden']]; K[int(n)+ZOEK]=(g,b['w'],b['h'],b['soort'])
    return K
def tekens(G=None):
    """-> {code: (soort, bytes)} voor FONT_ICON"""
    G=aan() if G is None else G
    return {int(c):(t['soort'],base64.b64decode(t['b'])) for c,t in set_()['tekens'].items() if t['groep'] in G} if G else {}
