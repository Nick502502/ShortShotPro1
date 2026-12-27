"""Bakt de iconenset naar set.json (vormen, plaatsingen, groep per beeld), zodat bouwen geen cairo nodig heeft. bak.py [--keur]: enkel kijken of set.json bij de tekeningen past.
Indeling per groep volgt uit de rondgang van fase A en uit de functies die een beeld noemen: 0x145a000-0x1467fff tekent het opnamebeeld (groep 2 en 4)."""
import os, sys, json, base64, collections; W=os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))+'/'; sys.path[:0]=[W+'stijl/iconen']
import maak; from beknopt import Gv; H=W+'stijl/iconen/'
def groep_teken(c): return 2 if c in (0xf107,0xf1fb,0xf1fc) else 3 if c in WEERT else 1       # pijl van panorama en hulpregels bij scherpstellen staan in het opnamebeeld
WEERT={0xf09d,0xf0a1,0xf0a6,0xf0b8,0xf0b9,0xf0ba,0xf0bf,0xf0c0,0xf0c1,0xf112,0xf123,0xf127,0xf129,0xf12a,0xf1a6,0xf1ab,0xf1ba,0xf1bb,0xf1ac}
def inhoud():
    I_=json.load(open(H+'indeling.json')); K,I=maak.nieuw(); T=maak.tekens(); nr={}; V=[]; B={}
    def ix(i):
        if i not in nr: nr[i]=len(V); V.append(base64.b64encode(Gv.LIJST[i]).decode())
        return nr[i]
    for n in sorted(K):
        g,w,h,s=K[n]; B[n]=dict(groep=I_[str(n)],naam=I[n][1],soortnaam=I[n][0],w=w,h=h,soort=s,verven=[list(v) for v in g.verven],paden=[[v,[[ix(i),x,y] for i,x,y in L]] for v,L in g.paden])
    return dict(_uitleg='gebakken door bak.py, niet met de hand wijzigen',vormen=V,beelden=B,tekens={c:dict(groep=groep_teken(c),naam=maak.L.T[c][1],soort=T[c][0],b=base64.b64encode(T[c][1]).decode()) for c in sorted(T)})
if __name__=='__main__':
    if '--zonder-plaat' in sys.argv: maak.plaat=lambda n: False          # tegenproef: zo was de set van fase A, met zwart op zwart in de optische zoeker
    n=json.loads(json.dumps(inhoud()))
    if '--naar' in sys.argv: json.dump(n,open(sys.argv[sys.argv.index('--naar')+1],'w')); sys.exit(0)
    if '--keur' in sys.argv: ok=n==json.load(open(H+'set.json')); print('set.json past bij de tekeningen:',ok); sys.exit(not ok)
    json.dump(n,open(H+'set.json','w'),separators=(',',':'),ensure_ascii=False); c=collections.Counter(b['groep'] for b in n['beelden'].values()); print('beelden per groep',dict(c),'tekens per groep',dict(collections.Counter(b['groep'] for b in n['tekens'].values())),'vormen',len(n['vormen']))
