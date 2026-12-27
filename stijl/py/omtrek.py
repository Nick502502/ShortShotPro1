"""Omtrekken (contouren) van Lato bewerken en omzetten naar FDL-strepen met echte kwadratische krommen.

Segmenten: ['M',x,y] ['L',x,y] ['C',x1,y1,x2,y2,x,y] ['Z'], y omlaag. Lato is TrueType: elke 'C' uit cairo is een
opgehoogde kwadratische kromme en gaat zonder verlies terug naar een controlepunt.
FDL: een glyph is een reeks strepen; elke streep loopt van boven naar beneden en heeft twee flanken (links, rechts)."""
import struct, math


def kwad(segs):
    """-> lijst contouren; contour = lijst (p0, c, p1); rechte lijn: c is None"""
    K = []; k = []; p = s = None
    def sluit():
        nonlocal k, p
        if k:
            if math.dist(p, s) > 1e-9: k.append((p, None, s))
            K.append(k)
        k = []
    for t in segs:
        if t[0] == 'M':
            sluit(); p = s = tuple(t[1:3])
        elif t[0] == 'L':
            q = tuple(t[1:3])
            if math.dist(p, q) > 1e-9: k.append((p, None, q))
            p = q
        elif t[0] == 'C':
            a, b, q = t[1:3], t[3:5], tuple(t[5:7])
            c = tuple((3 * a[i] - p[i] + 3 * b[i] - q[i]) / 4 for i in (0, 1)); k.append((p, c, q)); p = q
        elif t[0] == 'Z':
            sluit(); p = s
    sluit()
    return K


def zet(K, sx, sy, dx, dy):
    f = lambda p: None if p is None else (p[0] * sx + dx, p[1] * sy + dy)
    return [[tuple(f(p) for p in s) for s in k] for k in K]


def punt(s, t):
    a, c, b = s
    if c is None: return tuple(a[i] + (b[i] - a[i]) * t for i in (0, 1))
    return tuple((1 - t) ** 2 * a[i] + 2 * t * (1 - t) * c[i] + t * t * b[i] for i in (0, 1))


def deel(s, t0, t1):
    """stuk van een kwadratische kromme tussen t0 en t1"""
    a, c, b = s; p, q = punt(s, t0), punt(s, t1)
    if c is None: return (p, None, q)
    u0, u1 = 1 - t0, 1 - t1
    m = tuple(u0 * u1 * a[i] + (u0 * t1 + t0 * u1) * c[i] + t0 * t1 * b[i] for i in (0, 1))
    return (p, m, q)


def t_bij_y(s, y):
    a, c, b = s
    if c is None: return min(1, max(0, (y - a[1]) / (b[1] - a[1])))
    lo, hi = 0.0, 1.0
    for _ in range(40):
        m = (lo + hi) / 2
        if (punt(s, m)[1] < y) == (b[1] > a[1]): lo = m
        else: hi = m
    return (lo + hi) / 2


def monotoon(K):
    """randen van boven naar beneden: (stuk, richting), eindpunten op hele getallen, y-monotoon"""
    E = []; rr = lambda p: (round(p[0]), round(p[1]))
    for k in K:
        for s in k:
            a, c, b = s; ts = [0.0, 1.0]
            if c is not None:
                n = a[1] - 2 * c[1] + b[1]
                if abs(n) > 1e-9:
                    t = (a[1] - c[1]) / n
                    if 1e-6 < t < 1 - 1e-6: ts = [0.0, t, 1.0]
            for t0, t1 in zip(ts, ts[1:]):
                p, m, q = deel(s, t0, t1); p, q = rr(p), rr(q)
                if p[1] == q[1]: continue
                if m is not None:                            # controlepunt binnen het y-bereik houden: blijft monotoon
                    m = (m[0], min(max(m[1], min(p[1], q[1])), max(p[1], q[1])))
                    d = abs((m[0] - p[0]) * (q[1] - p[1]) - (m[1] - p[1]) * (q[0] - p[0])) / math.dist(p, q)
                    if d < 0.6: m = None
                E.append(((p, m, q), 1) if p[1] < q[1] else ((q, m, p), -1))
    return E


def strepen(K):
    """-> [(linkerflank, rechterflank)], flank = lijst stukken van boven naar beneden"""
    E = monotoon(K); ys = sorted({p[1] for s, _ in E for p in (s[0], s[2])}); actief = []; klaar = []
    X = lambda i, y: punt(E[i][0], t_bij_y(E[i][0], y))[0]
    for y0, y1 in zip(ys, ys[1:]):
        r = sorted((X(i, (y0 + y1) / 2), i) for i, (s, _) in enumerate(E) if s[0][1] <= y0 and s[2][1] >= y1)
        w = 0; iv = []
        for x, i in r:
            if w == 0: st = i
            w += E[i][1]
            if w == 0: iv.append((st, i))
        nieuw = []
        for a, b in iv:
            for g in actief:
                la, lb = g[0][-1][0], g[1][-1][0]
                if (la == a or (E[la][0][2] == E[a][0][0] and E[a][0][0][1] == y0)) and (lb == b or (E[lb][0][2] == E[b][0][0] and E[b][0][0][1] == y0)):
                    for f, i in ((g[0], a), (g[1], b)):
                        if f[-1][0] == i: f[-1][2] = y1
                        else: f.append([i, y0, y1])
                    actief.remove(g); nieuw.append(g); break
            else: nieuw.append(([[a, y0, y1]], [[b, y0, y1]]))
        klaar += actief; actief = nieuw
    def flank(f):
        r = []
        for i, y0, y1 in f:
            s = E[i][0]; p, m, q = deel(s, t_bij_y(s, y0) if s[0][1] != y0 else 0.0, t_bij_y(s, y1) if s[2][1] != y1 else 1.0)
            p = (round(p[0]), y0); q = (round(q[0]), y1); r.append((p, m, q))
        u = [r[0]]                                          # rechte stukken in elkaars verlengde samenvoegen
        for s in r[1:]:
            v = u[-1]
            if s[1] is None and v[1] is None and abs((v[2][0] - v[0][0]) * (s[2][1] - v[0][1]) - (v[2][1] - v[0][1]) * (s[2][0] - v[0][0])) <= 0.75 * max(1, s[2][1] - v[0][1]):
                u[-1] = (v[0], None, s[2])
            else: u.append(s)
        return u
    return [(flank(a), flank(b)) for a, b in klaar + actief]


def fdl_blok(K):
    """K in glyphcoordinaten (y omlaag, geheel getal straks) -> bytes 'fa 00 len ...' of b''"""
    b = b''; r = lambda p: (max(0, round(p[1])), max(0, round(p[0])))     # volgorde y, x
    for L, R in strepen(K):
        P0, P1 = r(L[0][0]), r(L[-1][2]); f0 = []; f1 = []
        if L[0][0] != R[0][0]: f1 += [r(R[0][0])] * 2
        for f, s in ((f0, L), (f1, R)):
            for p, m, q in s: f += [r(m if m is not None else q), r(q)]
        if L[-1][2] != R[-1][2]: f1 += [P1, P1]
        groot = max(v for p in [P0, P1] + f0 + f1 for v in p) > 255; t = 0 if groot else 0x80
        c = lambda p: struct.pack('<2h', *p) if groot else bytes(p)
        s = bytes([0x35 | t, 0]) + c(P0) + bytes([0x35 | t, 0x10]) + c(P1)
        for op, f in ((0x1b, f0), (0x1f, f1)):
            assert len(f) // 2 <= 40, len(f)
            f = f[:-1]                                      # laatste eindpunt = P1, bestaat al
            s += bytes([op | t, 1, len(f)]) + (b'\0' if groot else b'') + b''.join(map(c, f))
        b += s + b'\x70\0'
    return b'\xfa\0' + struct.pack('<H', len(b)) + b if b else b''


def fdl_glyph(K, adv, lsb=0):
    b = fdl_blok(K); return struct.pack('<hHH', lsb, round(adv), len(b)) + b


def gvff_segs(K, tol=0.0):
    """kwadratisch -> segmenten voor gvffw.Gvff.pad ('Q' = kwadratisch)"""
    r = []
    for k in K:
        r.append(('M', *k[0][0]))
        for p, m, q in k[:-1] + ([k[-1]] if k[-1][1] is not None else []):
            r.append(('L', *q) if m is None else ('Q', *m, *q))
        r.append(('Z',))
    return r


def kader(K):
    P = [punt(s, t) for k in K for s in k for t in (0, .25, .5, .75, 1)]
    return min(p[0] for p in P), min(p[1] for p in P), max(p[0] for p in P), max(p[1] for p in P)


def _snij(p, dp, q, dq):
    """snijpunt van raaklijn in p (richting dp) en in q (richting dq), of None"""
    d = dp[0] * dq[1] - dp[1] * dq[0]
    if abs(d) < 1e-12: return None
    u = ((q[0] - p[0]) * dq[1] - (q[1] - p[1]) * dq[0]) / d; v = ((q[0] - p[0]) * dp[1] - (q[1] - p[1]) * dp[0]) / d
    return (p[0] + u * dp[0], p[1] + u * dp[1]) if u > 0 and v < 0 else None


def _richt(s, eind):
    a, c, b = s; c = c if c is not None and math.dist(c, b if eind else a) > 1e-9 else (a if eind else b)
    return (b[0] - c[0], b[1] - c[1]) if eind else (c[0] - a[0], c[1] - a[1])


def _afst(s, P, n=16):
    Q = [punt(s, i / n) for i in range(n + 1)]
    def seg(p):
        r = 1e9
        for a, b in zip(Q, Q[1:]):
            l = (b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2; t = 0 if l == 0 else max(0, min(1, ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / l))
            r = min(r, math.hypot(a[0] + t * (b[0] - a[0]) - p[0], a[1] + t * (b[1] - a[1]) - p[1]))
        return r
    return max(map(seg, P))


def vereenvoudig(K, tol):
    """opeenvolgende vloeiende krommen samenvoegen zolang de afwijking onder tol blijft (eenheden van K)"""
    R = []
    for k in K:
        r = []; i = 0
        while i < len(k):
            j = i; best = k[i]
            if k[i][1] is not None:
                P = []
                for e in range(i, min(len(k), i + 6)):
                    s = k[e]
                    if s[1] is None: break
                    if e > i:
                        u, v = _richt(k[e - 1], 1), _richt(s, 0); lu, lv = math.hypot(*u), math.hypot(*v)
                        if lu * lv == 0 or (u[0] * v[0] + u[1] * v[1]) / (lu * lv) < 0.97: break
                    P += [punt(s, t) for t in (.25, .5, .75, 1)]
                    if e > i:
                        m = _snij(k[i][0], _richt(k[i], 0), s[2], _richt(s, 1))
                        if m is None: continue
                        q = (k[i][0], m, s[2])
                        if _afst(q, P) <= tol: best = q; j = e
            r.append(best); i = j + 1
        R.append(_kort(r, tol))
    return R


def _kort(r, tol):
    """heel korte stukjes (afgeronde hoekjes) weg en rechte stukken in elkaars verlengde samenvoegen"""
    i = 0
    while i < len(r) and len(r) > 3:
        a, c, b = r[i]
        if math.dist(a, b) < 2.2 * tol:
            j = (i + 1) % len(r); r[j] = (a, r[j][1], r[j][2]); r.pop(i); i = max(0, i - 1)
        else: i += 1
    i = 0
    while i < len(r) and len(r) > 3:
        j = (i + 1) % len(r); a, c, b = r[i]; b2, c2, d = r[j]
        if c is None and c2 is None and math.dist(a, d) > 1e-9 and abs((d[0] - a[0]) * (b[1] - a[1]) - (d[1] - a[1]) * (b[0] - a[0])) / math.dist(a, d) < tol and (b[0] - a[0]) * (d[0] - b[0]) + (b[1] - a[1]) * (d[1] - b[1]) > 0:
            r[i] = (a, None, d); r.pop(j); i = 0 if j == 0 else i
        else: i += 1
    return r
