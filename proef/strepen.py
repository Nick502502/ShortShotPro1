"""Leest alle vectorbeelden uit een klare STIJL.BIN en tekent ze zoals de tekenchip in de emulator (gpu.c): een beeldpunt is aan als zijn midden binnen de vorm ligt, zonder kantverzachting.
mis() zegt hoeveel van een vorm verdwijnt: het stuk dat verder dan een heel punt van elk beeldpunt ligt dat aan is. Gebruikt door proef/streepjes.py en stijl/py/punten_bak.py; heeft numpy nodig (ccpy.sh)."""
import struct, math
import numpy as np
def beelden(d):
    """-> {nummer: (w, h, soort, verven, [(verf, [(contouren in 1/32 punt, bytes van de vorm, x, y)])])}"""
    d = d[d.index(b'XUI1'):]; k = lambda o: struct.unpack_from('<I', d, o)[0]; basis = k(16); n = k(28); nrs = struct.unpack_from(f'<{n}H', d, k(32)); vv = k(48); R = {}; al = {}
    def vorm(o):
        if o not in al:
            ns, nc = struct.unpack_from('<2H', d, o); m = 4 + (ns + 1 & ~1) + 2 * nc; b = d[o:o + (m + 3 & ~3)]; al[o] = contouren(b), b
        return al[o]
    for i, q in enumerate(nrs):
        w, h, s, p, _ = struct.unpack_from('<HHIII', d, k(36) + 16 * i)
        if not p: continue
        o = p - basis; assert d[o:o + 4] == b'XVG1'; nv, np_ = struct.unpack_from('<2B', d, o + 4); o += 12; V = [tuple(d[o + 4 * j:o + 4 * j + 4]) for j in range(nv)]; o += 4 * nv; P = []
        for _ in range(np_):
            v, m, _ = struct.unpack_from('<2BH', d, o); o += 4; L = [struct.unpack_from('<Hhh', d, o + 6 * j) for j in range(m)]; o += (6 * m + 3) & ~3; P.append((v, [(*vorm(vv + 4 * a), x, y) for a, x, y in L]))
        R[q] = (w, h, s, V, P)
    return R
def contouren(b):
    ns, nc = struct.unpack_from('<2H', b); c = struct.unpack_from(f'<{nc}h', b, 4 + (ns + 1 & ~1)); R = []; p = []; i = 0
    for s in b[4:4 + ns]:
        if s in (2, 4):
            if s == 2 and p: R.append(p); p = []
            p.append((c[i], c[i + 1])); i += 2
        elif s == 10: a, m, e = p[-1], c[i:i + 2], c[i + 2:i + 4]; i += 4; p += [tuple((1 - t) ** 2 * a[j] + 2 * t * (1 - t) * m[j] + t * t * e[j] for j in (0, 1)) for t in (q / 12 for q in range(1, 13))]
        elif s == 0 and p: R.append(p); p = []
        elif s: raise ValueError(f'segment {s}')
    return R + [p] if p else R
def raster(C, W, H, s, dx, dy):
    M = np.zeros((H, W), bool); E = []
    for p in C:
        for a, b in zip(p, p[1:] + p[:1]):
            a, b = (a[0] * s + dx, a[1] * s + dy), (b[0] * s + dx, b[1] * s + dy)
            if a[1] != b[1]: E.append((a, b))
    for y in range(H if E else 0):
        c = y + .5; X = sorted((a[0] + (c - a[1]) * (b[0] - a[0]) / (b[1] - a[1]), 1 if b[1] > a[1] else -1) for a, b in E if (a[1] < c) != (b[1] < c)); w = 0
        for (x, q), (x2, _) in zip(X, X[1:]):
            w += q
            if w: M[y, max(0, math.ceil(x - .5)):max(0, min(W, math.ceil(x2 - .5)))] = True
    return M
def mis(C, s=1, ox=0., oy=0., F=8, G=1.0):
    """(vierkante punten van de vorm die verdwijnen, waar); C in 1/32 punt, (ox, oy) = plaats in punten, s = schaal. Een rand die precies op het midden van een beeldpunt ligt, mag niet beslissen:
    vier keer getekend, telkens 1/100 punt verschoven, de slechtste telt."""
    C = [[(x / 32 + ox, y / 32 + oy) for x, y in p] for p in C]; X = [q[0] for p in C for q in p]; Y = [q[1] for p in C for q in p]
    x0, y0 = math.floor(min(X) * s) - 2, math.floor(min(Y) * s) - 2; W, H = math.ceil(max(X) * s) + 2 - x0, math.ceil(max(Y) * s) + 2 - y0
    f = raster(C, W * F, H * F, s * F, -x0 * F, -y0 * F); r = int(G * F); erg = 0, (); gezien = set()
    for ex, ey in ((.01, .01), (-.01, .01), (.01, -.01), (-.01, -.01)):
        a = raster(C, W, H, s, ex - x0, ey - y0); k = a.tobytes()
        if k in gezien: continue
        gezien.add(k); u = np.zeros((H * F + 1, W * F + 1), int)
        for y, x in np.argwhere(a):          # vak van G punt rond het midden van elk beeldpunt dat aan is
            y, x = int((y + .5) * F), int((x + .5) * F); t, l, b, q = max(0, y - r), max(0, x - r), min(H * F, y + r), min(W * F, x + r); u[t, l] += 1; u[b, l] -= 1; u[t, q] -= 1; u[b, q] += 1
        P = np.argwhere(f & ~(u.cumsum(0).cumsum(1)[:-1, :-1] > 0)); n = round(len(P) / F / F, 2)
        if n > erg[0]: erg = n, tuple(float(v) for v in (((P.mean(0) + .5) / F + (y0, x0)) / s).round(1))[::-1]
    return erg
