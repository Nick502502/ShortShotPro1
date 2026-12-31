#!/usr/bin/env python3
"""windows.py: the flat panels, bars and frames behind the menus (484 picture numbers).
Nothing of them is stored in this package. This program looks at the pictures in YOUR OWN firmware file, measures where their areas are, and
writes plain rectangles in our own colours. All other icons are drawings of our own and are in the patch (see wild/src/icons)."""
import collections, math, os, struct, sys
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__)) + '/'; sys.path[:0] = [HERE + '../stijl/ref', HERE + '../stijl/py']
from gvff import parse
from beknopt import Gv
from kunst import rect
NUMBERS = [n for a, e in ((0x3,0xe),(0x4c,0x5e),(0x70,0x75),(0x76,0x7b),(0x7c,0x81),(0x82,0x87),(0x88,0x89),(0x8b,0x97),(0xa4,0xa6),(0xa8,0xa9),(0xab,0xaf),(0xb1,0xbf),(0xc0,0xc2),(0xc3,0xc6),(0xc7,0xc8),(0xc9,0xca),(0xcf,0xd1),(0xd2,0xd3),(0xd4,0xd6),(0xd7,0xe7),(0xea,0xf0),(0xf4,0xf6),(0xff,0x10e),(0x110,0x114),(0x115,0x116),(0x118,0x119),(0x11b,0x122),(0x125,0x12b),(0x12c,0x13a),(0x145,0x17b),(0x17c,0x17f),(0x183,0x19b),(0x1af,0x1c2),(0x20c,0x213),(0x239,0x24e),(0x28a,0x293),(0x29f,0x2a0),(0x2be,0x2c0),(0x2e2,0x2e3),(0x2e9,0x2ea),(0x2ec,0x2f1),(0x2f2,0x2f8),(0x2f9,0x2fa),(0x304,0x305),(0x323,0x327),(0x32a,0x32b),(0x339,0x348),(0x36f,0x371),(0x38a,0x390),(0x3a7,0x3a9),(0x42d,0x431),(0x43a,0x43d),(0x45c,0x462),(0x463,0x467),(0x468,0x46b),(0x46c,0x475),(0x476,0x47b),(0x47c,0x47d),(0x483,0x48b),(0x599,0x5a1),(0x5a3,0x5ae),(0x5b0,0x5b1),(0x5b2,0x5b3),(0x5b5,0x5b6),(0x5b7,0x5ba),(0x5cb,0x5cc),(0x5e2,0x5ea),(0x630,0x631),(0x6d9,0x6dd),(0x6e8,0x6eb),(0x727,0x729),(0x80e,0x80f),(0x83a,0x83b),(0x83d,0x83e),(0x83f,0x841),(0x842,0x843),(0x845,0x84d),(0x84e,0x86c),(0x880,0x881)) for n in range(a, e)]
PAN=(1/15,1/15,1/15,1); BAR=(.24,.24,.24,1); LN=(.4,.4,.4,1); WIT=(.93,.93,.93,1); GR=(.7,.7,.7,1); ZW=(0,0,0,1)
VOOR,ACHTER,RAND,VL=(0,0,0,1),(1,1,1,1),(1,0,0,1),(0,0,0,.6)
def klasse2(r,g,b,a):
    if a<80: return None
    r,g,b=r/255,g/255,b/255; m,l=max(r,g,b),(r+g+b)/3
    if m-min(r,g,b)>.2 and m>.3: return 'BAR'
    if a<235: return 'T' if l<.35 else 'WIT'
    return 'ZW' if l<.045 else 'PAN' if l<.15 else 'BAR' if l<.33 else 'LN' if l<.58 else 'GR' if l<.8 else 'WIT'
def klasse1(r,g,b,a):
    if a<100: return None
    if max(r,g,b)<60: return 'VL' if a<235 else None
    return min((abs(r-u)+abs(g-v)+abs(b-w),k) for k,(u,v,w) in dict(VOOR=(0,255,255),ACHTER=(255,0,255),RAND=(255,255,0)).items())[1]
def klasse1v(r,g,b,a):
    q=klasse1(r,g,b,a); return q if q in(None,'VL') or min(abs(r-u)+abs(g-v)+abs(b-w) for u,v,w in((0,255,255),(255,0,255),(255,255,0)))<60 else 'BAR' if max(r,g,b)-min(r,g,b)>30 else klasse2(r,g,b,a)
def klasse_t(r,g,b,a):
    q=klasse2(r,g,b,a); return q if q in(None,'ZW','PAN') else 'BAR'
VERLOOP=set(range(0x45c,0x47b))|set(range(0x483,0x48b)); ROND_V={0x2ec,0x2ee,0x2ef,0x2f3,0x2f4,0x2f6,0x2f7,0x2f9,0x59a,0x59c,0x38b,0x38c,0x38e,0x38f,0x42f,0x430,0x43b,0x43c,0x5b0,0x5b5,0x42d}; ROND_L={0x325,0x326,0x2be,0x2bf,0x2ed,0x2f0,0x2f2,0x2f5}
KL=dict(ZW=ZW,PAN=PAN,BAR=BAR,LN=LN,GR=GR,WIT=WIT,T=(0,0,0,.6),VOOR=VOOR,ACHTER=ACHTER,RAND=RAND,VL=VL)
GLAD={**{n:'PAN' for n in (8,9,0xa,0x4c,0x4d,0x4e,0xc0,0xc1,0xc3,0x134,0x18b,0x191,0x197,0xd4,0xd8,*range(0xb1,0xbf))},0xa5:'GR',0xa8:'WIT',0xad:'WIT',0x85:'GR',0x304:'GR',0xa4:'LN',0xac:'GR',0xae:'LN'}

def recolour(k, colours):
    """as the camera does: only opaque black, white and red are replaced by the colours of the drawing style"""
    c = tuple(round(v, 2) for v in k); return colours[{(0,0,0,1):0,(1,1,1,1):1,(1,0,0,1):2}[c]] if colours and c in ((0,0,0,1),(1,1,1,1),(1,0,0,1)) else k
def outline(q, L, T, z):
    """path -> polygons in pixels (y down), curves cut into short lines"""
    co = q['co']; i = 0; x = y = sx = sy = 0.; pc = None; P = []; c = []
    N = {2:2,4:2,6:1,8:1,10:4,12:6,14:2,16:4}
    def curve(p):          # halve until the hull is within 0.1 pixel of the straight line
        def err(b):
            dx, dy = p3[0] - p0[0], p3[1] - p0[1]; x, y = b[0] - p0[0], b[1] - p0[1]; v = dx * dx + dy * dy; u = x * dx + y * dy
            if v and u > 0: f = min(1, u / v); x -= f * dx; y -= f * dy
            return x * x + y * y
        p0, p1, p2, p3 = p
        if max(err(p1), err(p2)) * z * z < .01: c.append(tuple(p3)); return
        half = lambda a, b: ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2); a, m, e = half(p0, p1), half(p1, p2), half(p2, p3); f, g = half(a, m), half(m, e); k = half(f, g); curve((p0, a, f, k)); curve((k, g, e, p3))
    for s in q['segs']:
        r = s & 1; s &= 0x1e
        if s == 0:
            if len(c) > 2: P.append(c)
            x, y = sx, sy; c = [(x, y)]; continue
        v = list(co[i:i + N[s]]); i += N[s]
        if s == 6: v = [v[0] + (x if r else 0)]
        elif s == 8: v = [v[0] + (y if r else 0)]
        elif r: v = [a + (x if k % 2 == 0 else y) for k, a in enumerate(v)]
        if s == 2:
            if len(c) > 2: P.append(c)
            x, y = sx, sy = v; c = [(x, y)]
        elif s in (4, 6, 8): x, y = v if s == 4 else (v[0], y) if s == 6 else (x, v[0]); c.append((x, y))
        elif s in (10, 14):
            m = v[:2] if s == 10 else [2*x-pc[0], 2*y-pc[1]] if pc else [x, y]; e = v[-2:]; curve(((x, y), (x+2/3*(m[0]-x), y+2/3*(m[1]-y)), (e[0]+2/3*(m[0]-e[0]), e[1]+2/3*(m[1]-e[1])), e)); pc = m; x, y = e; continue
        else:
            a = v[:2] if s == 12 else [2*x-pc[0], 2*y-pc[1]] if pc else [x, y]; e = v[-4:]; curve(((x, y), a, e[:2], e[2:])); pc = e[:2]; x, y = e[2:]; continue
        pc = None
    if len(c) > 2: P.append(c)
    return [[((a - L) * z, (T - b) * z) for a, b in p] for p in P]
SUB = 15
def cover(P, W, H, evenodd):
    """how much of every pixel is inside, 0..1"""
    A = np.zeros((H, W + 2)); E = [(a, b) if a[1] < b[1] else (b, a) for p in P for a, b in zip(p, p[1:] + p[:1]) if a[1] != b[1]]; D = [1 if a[1] < b[1] else -1 for p in P for a, b in zip(p, p[1:] + p[:1]) if a[1] != b[1]]
    rows = collections.defaultdict(list)
    for ((x0, y0), (x1, y1)), d in zip(E, D):
        for j in range(max(0, math.ceil(y0 * SUB - .5)), min(H * SUB, math.ceil(y1 * SUB - .5))): rows[j].append((x0 + (x1 - x0) * ((j + .5) / SUB - y0) / (y1 - y0), d))
    for j, l in rows.items():
        l.sort(); w = 0; r = A[j // SUB]
        for (a, d), (b, _) in zip(l, l[1:]):
            w += d
            if (w & 1 if evenodd else w):
                a, b = min(max(a, 0), W), min(max(b, 0), W)
                for x, s in ((a, 1), (b, -1)): k = int(x); f = x - k; r[k] += s * (1 - f); r[k + 1] += s * f          # running sum below
    return np.clip(np.cumsum(A, 1)[:, :W] / SUB, 0, 1)
def line(P, d):
    """outline of a line of thickness d along closed polygons with rounded joins"""
    r = []
    for p in P:
        for (x0, y0), (x1, y1) in zip(p, p[1:] + p[:1]):
            l = math.hypot(x1 - x0, y1 - y0)
            if l: a, b = (x1 - x0) / l * d / 2, (y1 - y0) / l * d / 2; r.append([(x0 + b, y0 - a), (x1 + b, y1 - a), (x1 - b, y1 + a), (x0 - b, y0 + a)])
            r.append([(x0 + d / 2 * math.cos(k * math.pi / 8), y0 + d / 2 * math.sin(k * math.pi / 8)) for k in range(16)])
    return [p if sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(p, p[1:] + p[:1])) > 0 else p[::-1] for p in r]
def draw(d, w, h, colours):
    """picture -> average colour (0..255) and alpha of each of its w x h pixels; drawn 4 times larger in 8 bits per colour, then averaged"""
    g = parse(d); L, B, R, O = g['box']; z = 4; W, H = w * z, h * z; T = h + min(B, O); I = np.zeros((H, W, 4)); X, Y = np.meshgrid((np.arange(W) + .5) / z + L, T - (np.arange(H) + .5) / z)
    for q in g['paths']:
        for bit, wie in ((2, 'fill'), (1, 'stroke')):
            if not q['mode'] & bit: continue
            p = g['paints'][q[wie]]; a = p['rgba']; P = outline(q, L, T, z)
            if p['type'] == 'color': k = np.broadcast_to(np.array(recolour(a, colours)), (H, W, 4))
            else:
                dx, dy = a[2] - a[0], a[3] - a[1]; t = ((X - a[0]) * dx + (Y - a[1]) * dy) / (dx * dx + dy * dy); S = sorted(g['ramps'][p['ramp']]); k = np.stack([np.interp(t, [s[0] for s in S], [s[c] for s in S]) for c in range(1, 5)], -1)
            m = np.rint((cover(P, W, H, q['rule'] == 0x1900) if bit == 2 else cover(line(P, q['lw'] * z), W, H, False)) * 255) / 255
            k = np.rint(np.concatenate([k[..., :3] * k[..., 3:], k[..., 3:]], -1) * 255); k = np.rint(k * m[..., None]); I = k + np.rint(I * (255 - k[..., 3:]) / 255)
    a = I[..., 3:]; I = np.concatenate([np.where(a > 0, np.floor(I[..., :3] * 255 / np.maximum(a, 1)), 0), a], -1); I[..., :3] = np.rint(I[..., :3] * a / 255)
    J = np.floor(I.reshape(h, z, w, z, 4).mean((1, 3)) + .5); a = J[..., 3:]; return np.concatenate([np.where(a > 0, np.minimum(255, np.floor(J[..., :3] * 255 / np.maximum(a, 1))), 0), a], -1)
def gvff(w, h, layers):
    g = Gv(w, h)
    for v, k in layers: g.vormen(v, g.kleur(*k))
    return g.gvff()
def panel(n, w, h, s, picture):
    """number, width, height, kind and bytes of the original picture -> bytes of our picture"""
    J = draw(picture, w, h, ((0,1,1,1),(1,0,1,1),(1,1,0,1)) if s == 1 else None).astype(int).tolist(); K=(klasse1v if n in VERLOOP else klasse1) if s==1 else klasse_t if 0x84e<=n<=0x86b else klasse2
    R=[[K(*J[y][x]) for x in range(w)] for y in range(h)]
    # kleurverloop in een balk = een kleur per kolomstuk: meest voorkomende klasse, enkel echte lijnen van 1-3 px boven of onder blijven
    if n in GLAD:
        R=[[v and GLAD[n] for v in r] for r in R]
    elif s==2:
        for x in range(w):
            y=0
            while y<h:
                if R[y][x] is None: y+=1; continue
                e=y
                while e<h and R[e][x] is not None: e+=1
                c=collections.Counter(R[k][x] for k in range(y,e)); top=c.most_common(1)[0]
                if c.get('BAR',0)>.45*(e-y): 
                    for k in range(y,e): R[k][x]='BAR'
                elif top[1]>.5*(e-y) and len(c)>2:
                    for k in range(y,e): R[k][x]=top[0]
                y=e
    L=[]; vak=lambda x0,y0,x1,y1:(x0,y0,x1-x0,y1-y0)
    ROND=n in ROND_V or n in ROND_L
    if ROND and any('ACHTER' in r for r in R): L.append(('ACHTER',(0,0,w,h),1))
    for k in sorted({v for r in R for v in r if v and (not ROND or v=='VOOR')}):
        M={(x,y) for y in range(h) for x in range(w) if R[y][x]==k}
        while M:                                   # samenhangende vlekken
            st=[M.pop()]; C=set(st)
            while st:
                x,y=st.pop()
                for q in ((x+1,y),(x-1,y),(x,y+1),(x,y-1)):
                    if q in M: M.discard(q); C.add(q); st.append(q)
            xs=[x for x,_ in C]; ys=[y for _,y in C]; x0,y0,x1,y1=min(xs),min(ys),max(xs)+1,max(ys)+1
            if len(C)>=.72*(x1-x0)*(y1-y0) or n in ROND_V: L.append((k,vak(x0,y0,x1,y1),1)); continue
            t=0; vol=(x1-x0)*(y1-y0); C0=set(C); L0=len(L)
            while C and t<12:                      # L-vormen en ramen: telkens de grootste rechthoek
                best=(0,)
                H_=[0]*(w+1)
                for y in range(y0,y1):
                    for x in range(x0,x1): H_[x]=H_[x]+1 if (x,y) in C else 0
                    q=[]
                    for x in range(x0,x1+1):
                        v=H_[x] if x<x1 else 0; b=x
                        while q and q[-1][1]>=v:
                            b,z=q.pop(); A_=z*(x-b); 
                            if A_>best[0]: best=(A_,b,y-z+1,x,y+1)
                        q.append((b,v))
                if best[0]<3: break
                _,a0,b0,a1,b1=best; L.append((k,vak(a0,b0,a1,b1),0)); C-={(x,y) for x in range(a0,a1) for y in range(b0,b1)}; t+=1
            if (t>4 and vol<4000) or n in ROND_L:                   # ronde hoek: recht in plaats van rond
                del L[L0:]
                if len(C0)>.6*vol and n not in ROND_L: L.append((k,vak(x0,y0,x1,y1),1)); continue
                tv=lambda x:sum((x,y) in C0 for y in range(y0,y1)); th=lambda y:sum((x,y) in C0 for x in range(x0,x1)); best=(0,)
                for cx in (0,1):
                    for cy in (0,1):               # L met de hoek in (cx,cy): dikte = wat de boog aan de overkant heeft
                        a=max(1,th(y0 if cy else y1-1)); b=max(1,tv(x0 if cx else x1-1)); a,b=min(a,x1-x0),min(b,y1-y0); q1=(x1-a if cx else x0,y0,a,y1-y0); q2=(x0,y1-b if cy else y0,x1-x0,b)
                        U={(x,y) for u in (q1,q2) for x in range(u[0],u[0]+u[2]) for y in range(u[1],u[1]+u[3])}; i=len(U&C0)/len(U|C0); best=max(best,(i,q1,q2))
                for u in best[1:]: L.append((k,u,1))
    L.sort(key=lambda q:-q[1][2]*q[1][3]); P=[]
    for k,q,_ in L:
        if P and P[-1][1]==KL[k]: P[-1][0].append(rect(*q))
        else: P.append(([rect(*q)],KL[k]))
    b = bytearray(gvff(w, h, P)); o = 0x38 + 36 * struct.unpack_from('<I', b, 0x18)[0]          # a lone rectangle keeps the fill rule of the lowest area: the camera stretches it, and 0x1901 then fails
    if parse(picture)['paths'][0]['rule'] == 0x1900 and struct.unpack_from('<I', b, o + 44)[0] == 5: struct.pack_into('<I', b, o + 24, 0x1900)
    return bytes(b)
