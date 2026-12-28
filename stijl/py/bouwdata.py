"""Bouwt het gegevensblok (font, vectorbeelden, pictogrammen, woordenlijsten) voor een basisadres. -> uit/data.bin + uit/data.json (indeling en grootte)"""
import os,sys,json,struct,zlib; W=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))+'/'; sys.path[:0]=[W+'py',W+'ref',W+'../onze']; import schakelaars as SCH
import fdl,font,tekstregels as tr, meng; from tekens import BT,bank
SOM=meng.meng if SCH.SNEL_SOM else zlib.crc32          # controlegetal van lettertype en taalbanken
KLEUREN={90:(238,238,238),93:(238,170,68),94:(187,187,187),103:(238,238,238)}
LR=[0x1474438,0x1474450,0x1480578,0x1480340,0x148104c,0x1480dc4,0x147c438,0x147c48c,0x1442650,0x143ece0,0x143ed3c,0x143de90,0x143dee0,0x143e340,0x143e390,0x147dc64,0x1480040,0x144ab54]      # terugkeeradressen: hier zet de firmware de tekst van de gekozen rij zwart
def bouw(basis,maxi,stockpad,uit,kleuren=KLEUREN,lr=LR):
    import gvffkunst,fontkunst; from beknopt import Gv
    S=open(stockpad,'rb').read(); H=bytearray(256); D=bytearray(); info={}
    def zet(naam,b,al=4):
        while (256+len(D))%al: D.append(0)
        o=256+len(D); D.extend(b); info[naam]=(o,len(b)); return o
    def kop(o,v): struct.pack_into('<I',H,o,v)
    v={}; f=font.hoofd(font.keuze(),v,basis=basis+256); o=zet('font',f,16); assert o==256; kop(20,o); kop(24,len(f))
    K=gvffkunst.kunst(); kl=struct.pack('<256f',*(i/255 for i in range(256))); zet('kleurtabel',kl); plek=[]; vb=b''
    for q in Gv.LIJST: plek.append(len(vb)); vb+=q
    kop(48,zet('vormen',vb)); assert len(vb)<0x40000
    uniek={}; sp=b''; so=zet('beelden',b'')
    for n in sorted(K):
        if K[n] is None: continue
        g=K[n][0]
        if id(g) not in uniek: uniek[id(g)]=len(sp); sp+=g.spec(plek)
    zet('beelden',sp); ks=sorted(K); kop(28,len(ks)); kop(32,zet('iconnummers',struct.pack(f'<{len(ks)}H',*ks))); tab=b''
    for n in ks:
        if K[n] is None: tab+=struct.pack('<HHIII',0,0,0,0,struct.unpack_from('<I',S,0x20e190+12*(n&0x3fff)+8)[0]); continue          # optische zoeker houdt hier stock (groepen.zoekervarianten)
        g,w,h,s=K[n]; sw,sh,ss,sp_=struct.unpack_from('<HHII',S,0x20e190+12*(n&0x3fff)); assert n>>14==3 or (sw,sh)==(w,h) or n&0x3fff in gvffkunst.VRIJ or n==0x7a9|gvffkunst.LIVE,(hex(n),sw,sh,w,h)
        tab+=struct.pack('<HHIII',w,h,s,basis+so+uniek[id(g)],sp_)
    kop(36,zet('icontabel',tab))
    P=fontkunst.alles(); I=fdl.load('ICON'); gd=b''; gt=b''; go=zet('pictogrammen',b'')
    for c in sorted(P): so_,g_=P[c]; g_+=bytes(len(g_)&1); gt+=struct.pack('<HHII',c,len(g_),struct.unpack_from('<I',I.d,I.table+4*c)[0],go+len(gd)|so_<<31); gd+=g_
    zet('pictogrammen',gd); kop(40,len(P)); kop(44,zet('pictotabel',gt)); assert len(gd)<0x5b0000-0x592000
    w=sorted(tr.WOORD); ss=b''; so=[]
    for c in w: so.append(len(ss)); ss+=(tr.WOORD[c]+'\0').encode('utf-16le')
    kop(52,len(w)); kop(56,zet('woordnummers',struct.pack(f'<{len(w)}H',*w)+struct.pack(f'<{len(w)}H',*so))); kop(60,zet('woorden',ss))
    h=sorted(tr.HOUD); kop(92,zet('houd',struct.pack(f'<{len(h)}H',*h))); kop(96,len(h))
    lat=set(font.LICHT)|{0x3000}; st=fdl.load('LATIN'); dun=0; dek={}
    for t in BT:                                        # dun alleen als ALLE tekens van de taalbank erin zitten (of ook in stock ontbreken)
        if not tr.dun(t): continue
        g={c for c in tr_tekens(t) if not 0xe000<=c<0xf900}; mis=sorted(c for c in g if c not in font.keuze()); ook=[c for c in mis if not (c<st.n-1 and st.entry(c))]
        dek[t['lang_index']]=[hex(c) for c in mis]
        if mis==ook: dun|=1<<t['lang_index']
    kop(64,dun&0xffffffff); kop(68,dun>>32); z=b''
    for t in BT:
        l=t['lang_index']
        if l not in tr.ZIN: continue
        b=bank(t); n=len(b.rstrip(b'\xff')); n=(n+3)&~3; a=zet(f'afk{l}',b''.join(x.encode()+b'\0' for x in tr.AFK[l])+b'\0'); m=zet(f'naam{l}',b''.join(x.encode()+b'\0' for x in tr.NAAM[l])+b'\0'); V=[x//2 for x in tr.vervolg(t)]; q=zet(f'vervolg{l}',struct.pack(f'<{len(V)}H',*V))
        z+=struct.pack('<8I',l,n,crc_bank(b[:n]),a,m,q,len(V),1 if l==1 else 0)
    kop(72,zet('zin',z+b'\xff'*4)); kop(76,len(kleuren)); kop(80,zet('kleuren',b''.join(bytes([i,*S[0x79ff6c+3*i:0x79ff6c+3*i+3],*c,0]) for i,c in kleuren.items())))
    kop(84,SOM(st.d[:0x30806])); kop(88,0x30806); kop(100,len(lr)); kop(104,zet('kleurplaatsen',struct.pack(f'<{len(lr)}I',*lr)))
    while len(D)%16: D.append(0)
    n=256+len(D); assert n<=maxi,(n,maxi); H[0:4]=b'XUI1'; kop(4,1); kop(8,n); kop(16,basis); kop(108,maxi); B=bytearray(H+D)
    if SCH.SNEL_SOM: assert n%4==0; struct.pack_into('<I',B,112,-sum(struct.unpack(f'<{(n-16)//4}I',B[16:]))&0xffffffff)          # K_SOM: optelsom van alles vanaf +16 wordt 0 (optelsom() in code.rs)
    struct.pack_into('<I',B,12,zlib.crc32(B[16:])); open(uit,'wb').write(B)
    J=dict(basis=hex(basis),bytes=n,kb=round(n/1024,1),delen={k:[hex(o),l] for k,(o,l) in info.items() if l},font=v,iconen=len(K),beelden=len(uniek),pictogrammen=len(P),dunne_talen=[t['lang_index'] for t in BT if dun>>t['lang_index']&1],ontbrekend=dek); json.dump(J,open(uit.replace('.bin','.json'),'w'),indent=1); return J
def crc_bank(b): v=struct.unpack(f'<{len(b)//4}I',b); return SOM(struct.pack(f'<{len(v)}I',*(0 if 0x4f0000<=x<0x510000 else x for x in v)))      # zie crc_bank in code.rs
def tr_tekens(t): from tekens import tekens; return tekens(t)
if __name__=='__main__':
    C=json.load(open(os.environ['INSTELLINGEN'])); import gvffkunst,groepen; J=bouw(int(C['data']['basis'],0),int(C['data']['maximum'],0),W+'ref/stock-ffuser.bin',sys.argv[1] if len(sys.argv)>1 else W+'out/data.bin',{**KLEUREN,91:(102,102,102),101:(102,102,106)} if groepen.aan()&{1,3} else KLEUREN,LR+[0x147e3c0] if groepen.aan()&{1,3} else LR)          # 0x147e3c0 = gekozen rij in FUNCTION (Fn) SETTING (V4.2 liet die tekst zwart op donker). 91 = rij die nu niet te kiezen is: 90 gaf 2,7 op 1 op ons donkere paneel; print({k:v for k,v in J.items() if k!='ontbrekend'}); print({k:v for k,v in J['ontbrekend'].items() if v})
