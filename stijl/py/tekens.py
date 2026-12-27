"""Tekendekking per taal: welke tekens gebruikt elke taalbank, zitten ze in het stockfont van die taal en in Lato?  -> out/tekens.json"""
import os,sys,json,struct,unicodedata; sys.path[:0]=['py','ref']; import fdl
INV=open(fdl.INV,'rb').read(); BT=json.load(open(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))+'/basis/banktables.json')); FT=('ARABIC','BIG5','GB','JIS','KSC','LATIN','THAI')
def bank(t):
    o=0x104025c+t['bank_index']*0x20000; return INV[o:o+0x20000]
def teksten(t):
    b=bank(t); T=int(t['table_bank_offset'],16)
    for i in range(1,0x69d):
        w,n,p=struct.unpack_from('<HHI',b,T+i*8)
        for k in range(n):
            q,sx,sy,al=struct.unpack_from('<IHHI',b,p-0x4f0000+12*k); q-=0x4f0000; e=q
            while b[e:e+2]!=b'\0\0': e+=2
            yield i,k,w,sx,al,b[q:e].decode('utf-16le','replace')
def tekens(t): return {ord(c) for r in teksten(t) for c in r[5]}
if __name__=='__main__':
    lat=json.load(open('out/outline_codes.json')) if len(sys.argv)>1 else []; lat=set(lat); L=fdl.load('LATIN'); R=[]; al=set()
    for t in BT:
        s=tekens(t); f=FT[t['font_type']]; pr={c for c in s if 0xe000<=c<0xf900}; g=s-pr
        st=fdl.load(f) if f in('LATIN','ARABIC','THAI') else None
        mis=sorted(c for c in g if st and not (c<st.n-1 and st.entry(c))); 
        ld=sorted(c for c in g if lat and c not in lat)
        if f=='LATIN': al|=g
        naam=[x[5] for x in teksten(t) if x[0]==0xc][:1]
        R.append(dict(taal=t['lang_index'],bank=t['bank_index'],font=f,n=len(g),icoon=len(pr),niet_in_stock=[hex(c) for c in mis],niet_in_lato=[hex(c) for c in ld])); print(R[-1]|{'niet_in_lato':len(ld),'x':[chr(c) for c in ld[:12]]},naam)
    print('alle LATIN-talen samen',len(al),'tekens; niet in Lato',[hex(c) for c in sorted(al) if lat and c not in lat],'kleine letters',sum(unicodedata.category(chr(c))=='Ll' for c in al))
    json.dump(dict(talen=R,latin=sorted(al)),open('out/tekens.json','w'))
