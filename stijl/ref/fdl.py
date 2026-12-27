#!/usr/bin/env python3
"""FDL-fontdecoder (FONT_*.FDL en FONT_ICON) voor X-Pro 1 3.82. Zelf ontcijferd uit leesgedrag + glyphdata.

Kop (little endian, ongealigneerd): 'FDL Font', +0x1c u16 aantal codes, +0x22 u32 begin glyphdata,
+0x2e u32 begin offsettabel; tabel = u32 per Unicode-code: laag 24 bits offset, hoog byte vlag/klasse.
Glyph = een reeks strepen (strokes); elke streep heeft twee flanken van punt 0 naar punt 1.
Coordinaten: 1 byte y, 1 byte x (y omlaag), em = 256.
"""
import os, struct


class FdlError(Exception): pass


class Fdl:
    def __init__(self, data):
        if data[:8] != b'FDL Font': raise FdlError('geen FDL Font')
        self.d = data
        self.n = struct.unpack_from('<H', data, 0x1c)[0]
        self.data0, self.table = struct.unpack_from('<I', data, 0x22)[0], struct.unpack_from('<I', data, 0x2e)[0]

    def entry(self, code):
        if code >= self.n: return None
        a, b = struct.unpack_from('<2I', self.d, self.table + 4 * code)
        s, e = a & 0xffffff, b & 0xffffff
        return None if e <= s else (a >> 24, self.d[self.data0 + s:self.data0 + e])

    def glyph(self, code):
        """dict(kind, adv(1/1000 em of None), strokes=[[flank1, flank2]]) ; flank = [(type, punten...)]"""
        r = self.entry(code)
        if r is None: return None
        kind, b = r
        adv = None; o = 0
        lsb = 0; ext = None
        if kind in (1, 2):                  # s16 beginverschuiving | u16 breedte/1000 | u16 lengte
            lsb, adv, ln = struct.unpack_from('<hHH', b, 0); o = 6
        elif kind == 3:                     # idem met 2 extra velden (Thai/Arabisch; betekenis vermoed: hoogte/positie)
            lsb, adv, e1, e2, ln = struct.unpack_from('<hHHHH', b, 0); o = 10; ext = (e1, e2)
        elif kind != 0: raise FdlError(f'soort {kind}')
        if kind and ln + o != len(b): raise FdlError(f'lengte {ln}+{o} != {len(b)}')
        return dict(kind=kind, lsb=lsb, adv=adv, ext=ext, blocks=blocks(b[o:]))


def blocks(b):
    """Een glyph bestaat uit 0..n blokken 'fa 00 <u16 len>' + strepen (meestal 1)."""
    o = 0; r = []
    while o < len(b):
        if b[o] != 0xfa or b[o + 1]: raise FdlError(f'begin {b[o:o+4].hex()}')
        ln = struct.unpack_from('<H', b, o + 2)[0]
        if o + 4 + ln > len(b): raise FdlError(f'blok loopt over {ln}')
        r.append(strokes(b[o:o + 4 + ln])); o += 4 + ln
    return r


def strokes(b):
    """Ontleed een blok strepen; streng: alle bytes moeten kloppen."""
    if b[0] != 0xfa: raise FdlError(f'begin {b[:4].hex()}')
    ln = struct.unpack_from('<H', b, 2)[0]
    if ln + 4 != len(b): raise FdlError(f'fa-lengte {ln}+4 != {len(b)}')
    o = 4; out = []; P = {}; F = ([], [])
    def pt(op):                             # bit 7: 1 byte per coordinaat, anders s16; volgorde y, x
        nonlocal o
        if op & 0x80: y, x = b[o], b[o + 1]; o += 2
        else: y, x = struct.unpack_from('<2h', b, o); o += 4
        return (x, y)
    while o < len(b):
        op, ix = b[o], b[o + 1]; o += 2
        i, j = ix >> 4, ix & 15
        if op == 0x70:                      # einde streep
            out.append((P, F)); P = {}; F = ([], []); continue
        if op in (0xb5, 0x35):              # streeppunt i (0 = begin, 1 = eind)
            P[i] = pt(op); continue
        # segment: bit0 eindpunt bestaat al, bit1 altijd 1, bit2 flank, bit3 kromme, bit4 data volgt, bit7 8-bits
        if op & 0x62 != 0x02: raise FdlError(f'op {op:#x} @+{o-2} {b[o-2:o+6].hex()}')
        side, curve, exist, data = (op >> 2) & 1, op & 8, op & 1, op & 0x10
        if curve:
            if not data: raise FdlError(f'op {op:#x} kromme zonder data')
            n = b[o]; o += 1 if op & 0x80 else 2      # 16-bits: 1 opvulbyte na het aantal
            pts = [pt(op) for _ in range(n)]
            if exist: pts.append(P[j])
            else: P[j] = pts[-1]
            if len(pts) & 1: raise FdlError(f'oneven kromme {op:#x} n={n}')
            F[side].append((i, j, pts))
        else:
            if bool(exist) == bool(data): raise FdlError(f'op {op:#x}')
            if data: P[j] = pt(op)
            F[side].append((i, j, [P[j]]))   # index is maar 4 bits en loopt rond: punt meteen vastleggen
    if P: out.append((P, F))
    if o != len(b): raise FdlError('restbytes')
    return [[flank(P, f) for f in F] for P, F in out]


def flank(P, segs):
    cur = 0; r = [('M', P[0])]
    for i, j, pts in segs:
        if i != cur: raise FdlError(f'keten {cur}->{i}')
        if len(pts) == 1: r.append(('L', pts[0]))
        else:
            for k in range(0, len(pts), 2):
                r.append(('Q', pts[k], pts[k + 1]))
        cur = j
    if cur != 1: raise FdlError(f'flank eindigt op {cur}')
    return r


INV = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))) + '/basis/inverted.bin'
FONTS = {'ARABIC': (0x15e025c, 0x5fda4), 'BIG5': (0x164025c, 0x15fda4), 'GB': (0x17a025c, 0xdfda4), 'JIS': (0x188025c, 0xdfda4),
         'KSC': (0x196025c, 0xdfda4), 'LATIN': (0x1a4025c, 0x3fda4), 'THAI': (0x1a8025c, 0x5fda4), 'ICON': (0x154025c, 0x81134)}


def load(name):
    o, n = FONTS[name]
    with open(INV, 'rb') as f: f.seek(o); return Fdl(f.read(n))


if __name__ == '__main__':
    import collections
    for nm in FONTS:
        try: F = load(nm)
        except Exception as e: print(nm, 'KOP', e); continue
        nb = collections.Counter(); ok = collections.Counter(); bad = collections.Counter(); ex = {}; codes = []
        for c in range(F.n - 1):
            try:
                g = F.glyph(c)
                if g: ok[g['kind']] += 1; codes.append(c); nb[len(g['blocks'])] += 1
            except Exception as e:
                k = type(e).__name__ + ' ' + str(e)[:14]; bad[k] += 1; ex.setdefault(k, (hex(c), F.entry(c)[0], str(e), F.entry(c)[1][:24].hex()))
        rng = []; 
        for c in codes:
            if rng and rng[-1][1] == c - 1: rng[-1][1] = c
            else: rng.append([c, c])
        if nm in ('BIG5', 'GB', 'JIS', 'KSC'): print(nm, 'CJK-font: ANDER glyphformaat, niet ontcijferd; mislukt', sum(bad.values()), 'gelukt', sum(ok.values())); continue
        print(nm, 'codes', hex(F.n), 'tabel', hex(F.table), 'data', hex(F.data0), 'gelukt', dict(ok), 'blokken', dict(nb), 'mislukt', bad.most_common(6), list(ex.values())[:6], 'bereiken', [f'{a:x}-{b:x}' for a, b in rng if b - a > 8][:12])
