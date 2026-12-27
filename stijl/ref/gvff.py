#!/usr/bin/env python3
"""GVFF-decoder (Fujifilm X-Pro 1 3.82, tabel 0x20e190 + n*12 in sec2) + eigen rasterizer -> PNG.
Het formaat is geserialiseerde OpenVG-data (zie)."""
import struct
HDRLEN = 0x38
VG = {0x1b00: 'color', 0x1b01: 'linear', 0x1b02: 'radial', 0x1b03: 'pattern'}
NCOORD = {0: 0, 2: 2, 4: 2, 6: 1, 8: 1, 10: 4, 12: 6, 14: 2, 16: 4, 18: 5, 20: 5, 22: 5, 24: 5}


class GvffError(Exception): pass


def parse(d):
    """d = bytes vanaf 'GVFF'. Geeft dict; gooit GvffError bij elk onverwacht veld."""
    if d[:4] != b'GVFF': raise GvffError('geen GVFF-kop')
    w = struct.unpack_from('<14I', d, 0)
    if w[2] != 0x10002 or w[4] != HDRLEN: raise GvffError(f'versie/koplengte {w[2]:#x} {w[4]:#x}')
    npath, npaint, w7 = w[5], w[6], w[7]
    box = struct.unpack_from('<4f', d, 0x28)          # links, boven, rechts, onder (y omhoog)
    o = HDRLEN; ramps = []; paints = []
    for i in range(w7):                               # kleurverlopen: aantal stops, dan stops van 5 floats
        n = struct.unpack_from('<I', d, o)[0]
        if not 1 <= n <= 64: raise GvffError(f'verloop {i}: {n} stops')
        ramps.append([struct.unpack_from('<5f', d, o + 4 + 20 * k) for k in range(n)]); o += 4 + 20 * n
    for i in range(npaint):
        z, typ = struct.unpack_from('<II', d, o)
        if typ not in VG: raise GvffError(f'paint {i} type {typ:#x} @+{o:#x}')
        if typ == 0x1b03: raise GvffError(f'paint {i} soort pattern niet ondersteund')
        f4 = struct.unpack_from('<4f', d, o + 8)      # kleur: RGBA; lineair: x0,y0,x1,y1; radiaal: cx,cy,fx,fy
        r, k = struct.unpack_from('<fI', d, o + 24)   # radiaal: straal; verlopen: index van het verloop
        if typ != 0x1b00 and k >= w7: raise GvffError(f'paint {i}: verloopindex {k} van {w7}')
        paints.append(dict(type=VG[typ], z=z, rgba=f4, r=r, ramp=k if typ != 0x1b00 else None))
        o += 36
    paths = []
    for i in range(npath):
        mode, a, b, stroke, fill, tag, rule, join, cap = struct.unpack_from('<9I', d, o)
        lw, miter = struct.unpack_from('<2f', d, o + 36)
        nseg, nb = struct.unpack_from('<2I', d, o + 44)
        if rule not in (0x1900, 0x1901) or join not in (0x1800, 0x1801, 0x1802) or cap not in (0x1700, 0x1701, 0x1702):
            raise GvffError(f'pad {i} @+{o:#x}: rule {rule:#x} join {join:#x} cap {cap:#x} w7={w7}')
        o += 52
        segs = d[o:o + nseg]; o += (nseg & ~3) + 4      # altijd 1..4 opvulbytes
        need = 0
        for s in segs:
            if (s & 0x1e) not in NCOORD or s > 0x19: raise GvffError(f'pad {i} segment {s:#x}')
            need += NCOORD[s & 0x1e]
        if need * 4 != nb: raise GvffError(f'pad {i}: {need*4} coordbytes nodig, {nb} opgegeven')
        co = struct.unpack_from(f'<{nb//4}f', d, o); o += nb
        paths.append(dict(mode=mode, a=a, b=b, stroke=stroke, fill=fill, tag=tag, rule=rule, join=join, cap=cap,
                          lw=lw, miter=miter, segs=segs, co=co))
    return dict(npath=npath, npaint=npaint, w7=w7, w1=w[1], w3=w[3], w8=w[8], w9=w[9], box=box, ramps=ramps, paints=paints, paths=paths, end=o)
