"""plaats14.py: legt de beelden van beelden14.py in ons compacte formaat (XVG1): vormen (letters) eenmaal, in de plaats van vormen die enkel de vervangen beelden gebruikten -> module/beelden.json {schrijf:[adres,oud-som,bytes], tabel:..}"""
import sys; sys.path.insert(0,sys.path[0])
import re,struct,json,zlib,base64,collections; import beelden14 as B; from beknopt import Gv; import uitbeeld as U
s=U.S2(U.H+'tmp/sec2-w13.bin'); b=None; DB=U.DB; VB=s.vorm+DB
def vormen(a):
    p=a-DB; assert b[p:p+4]==b'XVG1',hex(a); nv,np=b[p+4],b[p+5]; q=p+12+4*nv; r=[]
    for _ in range(np):
        ni=b[q+1]; r+=[struct.unpack_from('<H',b,q+4+6*j)[0] for j in range(ni)]; q+=4+(ni*6+3&~3)
    return r,q-p
def lengte(e): z=s.vorm+4*e; ns,nc=struct.unpack_from('<2H',b,z); n=4+(ns+1&~1)+2*nc; return n+3&~3
KOPIE={(B.X['SCHAAL']|0xc000):0x6fd,(B.X['WIJZER']|0xc000):0x79a,**{B.X[n]|0xc000:B.X[n]|0x8000 for n in ('STREEP','AUTO','ISO','EEN','PLUS','MIN')}}          # de rechte schaal van STANDARD, ook te kiezen in CUSTOM; en de zes tekens die beide schermen delen
def leg(sleutels,uit):
    global b
    b=bytearray(s.b)
    # wie gebruikt welke vorm (alle beelden in de keuzelijst en in de gewone tabel)
    ptr=collections.defaultdict(set)
    for k,e in s.K.items(): ptr[e[3]].add(('K',k))
    for n in range(U.N): ptr[struct.unpack_from('<HHII',b,U.RIJ-DB+12*n)[3]].add(('T',n))
    nieuw={k:g for k,g in B.K.items() if k in sleutels}; gebruikt=collections.Counter(); weg=set(); oudb=set()
    for a,w in ptr.items():
        if not DB<=a<DB+len(b) or b[a-DB:a-DB+4]!=b'XVG1': continue
        v,n=vormen(a); alle=all((t=='K' and k in nieuw) or (t=='T' and k in nieuw) for t,k in w)
        if alle: weg|=set(v); oudb.add((a,n))
        else: gebruikt.update(set(v))
    vrij=sorted(e for e in weg if e not in gebruikt); G=[]
    for e in vrij:
        n=lengte(e)
        if G and G[-1][0]+G[-1][1]==4*e: G[-1][1]+=n
        else: G.append([4*e,n])
    print('vormen vrij',len(vrij),sum(n for _,n in G),'stukken',len(G),'grootste',max(n for _,n in G),'oude beelden',len(oudb),sum(n for _,n in oudb))
    nodig={}; tel=collections.Counter()
    for g in nieuw.values():
        for v,L in g.paden:
            for i,x,y in L: nodig[i]=len(Gv.LIJST[i]); tel[i]+=1
    print('nieuwe vormen',len(nodig),sum(nodig.values()),'grootste',max(nodig.values()),'grootste uitgepakt',max(len(g.gvff()) for g in nieuw.values()))
    # vormen: eerst de grootste, in het eerste stuk waar ze passen
    for a,n in G: b[a+s.vorm:a+s.vorm+n]=b'\xff'*n
    for a,n in oudb: b[a-DB:a-DB+n]=b'\xff'*n
    plek={}; R=[[a,n] for a,n in G]
    for i in sorted(nodig,key=lambda i:(-tel[i],-nodig[i])):
        v=Gv.LIJST[i]; assert len(v)%4==0
        r=next((r for r in R if r[1]>=len(v)),None)
        if r is None: continue          # past niet meer: de beelden met deze vorm worden gewone GVFF
        plek[i]=r[0]; b[s.vorm+r[0]:s.vorm+r[0]+len(v)]=v; r[0]+=len(v); r[1]-=len(v)
    los=0
    S0,S1=0x31774c+0x34,0x31774c+100532; assert b[S0-DB:S1-DB].strip(b'\xff')==b''; p=S0; adr={}
    # het compacte formaat wordt enkel uitgepakt binnen ons blok (0x366000 + K_LEN, hook_beeld): dus op de plaats van oude beelden of overgebleven vormen; de rest als gewone GVFF
    V=[]
    for a,n in sorted([[a,n] for a,n in oudb]+[[VB+r[0],r[1]] for r in R]):
        if V and V[-1][0]+V[-1][1]==a: V[-1][1]+=n
        else: V.append([a,n])
    for k in sorted(nieuw,key=lambda k:-len(nieuw[k].gvff())):
        g=nieuw[k]; q=None
        if len(g.gvff())<=6144 and all(i in plek for v,L in g.paden for i,x,y in L):          # 6.144 = uitpakbuffer van ons compacte formaat
            q=g.spec(plek); q+=bytes(-len(q)%4); r=next((r for r in V if r[1]>=len(q)),None)
            if r: adr[k]=r[0]; b[r[0]-DB:r[0]-DB+len(q)]=q; r[0]+=len(q); r[1]-=len(q); continue
        q=g.gvff(); los+=1; adr[k]=p; b[p-DB:p-DB+len(q)]=q; p+=len(q)
    idx={struct.unpack_from('<H',b,s.key+2*j)[0]:j for j in range(s.n)}
    for k,g in nieuw.items():
        w0,h0,so0,_=s.K[k] if k in s.K else struct.unpack_from('<HHII',s.b,U.RIJ-DB+12*k); assert so0==1,(hex(k),so0)
        if k in idx: struct.pack_into('<HHII',b,s.tab+16*idx[k],g.w,g.h,1,adr[k])
        if k<0x4000:
            r=U.RIJ-DB+12*k; oudp=struct.unpack_from('<I',b,r+8)[0]; assert k not in s.K or oudp==s.K[k][3]; struct.pack_into('<HHII',b,r,g.w,g.h,1,adr[k])
            for q,j in idx.items():
                if q&0x3fff==k: assert struct.unpack_from('<I',b,s.tab+16*j+12)[0]==oudp,hex(q); struct.pack_into('<I',b,s.tab+16*j+12,adr[k])
    for k,q in KOPIE.items():
        if k in sleutels: assert k not in nieuw; b[s.tab+16*idx[k]:s.tab+16*idx[k]+12]=b[s.tab+16*idx[q]:s.tab+16*idx[q]+12]
    W=[]; o=s.b; i=0; n=len(o)
    d=bytes(x^y for x,y in zip(o,b))
    for m in re.finditer(rb'[^\0](?:\0{0,15}[^\0])*',d): a,e=m.start()&~3,(m.end()+3)&~3; W.append([DB+a,zlib.crc32(o[a:e]),base64.b64encode(b[a:e]).decode()])
    json.dump(dict(uitleg='sectie 2: [adres, crc32 van de oude bytes, nieuwe bytes]',schrijf=W),open(U.H+'module/'+uit+'.json','w')); open(U.H+'tmp/sec2-'+uit+'.bin','wb').write(b)
    assert p<=S1; print(uit,'beelden',len(nieuw),'als GVFF',los,'uitgeschreven tot',hex(p),'stukken',len(W),'bytes',sum(len(base64.b64decode(w[2])) for w in W))

A={k for k in B.K if k<0xc000}; leg(A,'beelden-standaard'); leg(set(B.K)|set(KOPIE),'beelden-alles')
json.dump(B.X,open(U.H+'module/extra.json','w'))
# de nummers in de code moeten kloppen met de tekeningen
r=open(U.H+'crate/src/indeling.rs').read(); assert f"RECHTE_SCHAAL: u32 = {B.X['SCHAAL']};" in r and f"RECHTE_WIJZER: u32 = {B.X['WIJZER']};" in r and all(f"({B.X[n]}, " in r for n in ('STREEP','AUTO','ISO','EEN','PLUS','MIN')),'nummers in indeling.rs anders dan in beelden14.py'
