"""module.py van module wiel15: de sluitertijd met het instelwiel, in derden, precies zoals pijl links en rechts.
Toepassen na ovf14; de haak geeft door aan wat er al op stond, dus de volgorde met knop15 maakt niet uit. Schakelaar uit = niets gewijzigd."""
import struct, os
HIER = os.path.dirname(os.path.abspath(__file__)) + '/'
AAN = {'wiel': 1}
BAS = {2: 0x130000, 4: 0x774000, 5: 0xe0ec80, 6: 0x1420000}
CODE, EIND, HAAK = 0x8ebc40, 0x8ec140, 0xe29900
WISSEL = {4: [(CODE, EIND)], 5: [(HAAK, HAAK + 4)]}
def elf():
    d = open(HIER + 'wiel.elf', 'rb').read(); sh, = struct.unpack_from('<I', d, 32); se, sn, _ = struct.unpack_from('<HHH', d, 46); S = [struct.unpack_from('<10I', d, sh + i * se) for i in range(sn)]
    code = [d[s[4]:s[4] + s[5]] for s in S if s[2] & 2 and s[5]]; assert len(code) == 1 and [s[3] for s in S if s[2] & 2 and s[5]] == [CODE]; sym = {}
    for s in S:
        if s[1] == 2:
            n0 = S[s[6]][4]
            for o in range(s[4], s[4] + s[5], 16): n, v = struct.unpack_from('<II', d, o); e = d.index(b'\0', n0 + n); sym[d[n0 + n:e].decode()] = v
    assert CODE + len(code[0]) <= EIND; return bytearray(code[0]), sym
def pas_toe(m, sym=None):
    if not AAN['wiel']: print('wiel15: uit, niets gewijzigd'); return
    plek = lambda a: next((m[k], a - b) for k, b in sorted(BAS.items(), reverse=True) if a >= b)
    def u(a): d, o = plek(a); return struct.unpack_from('<I', d, o)[0]
    code, s = elf(); d, o = plek(CODE); assert not bytes(d[o:o + EIND - CODE]).replace(bytes.fromhex('f000f0e7'), b'').strip(b'\0'), 'wiel15: plaats 0x8ebc40 is niet vrij'
    assert u(0xe2ae18) == 0xe1a00004 and u(0xe298e8) >> 16 == 0xe92d and u(0xe0ed88) >> 16 == 0xe92d and u(0xf0c9d4) >> 16 == 0xe92d, 'wiel15: het opnamescherm van 3.82 is anders'
    w = u(HAAK); assert w >> 24 == 0xea, f'wiel15: op {HAAK:#x} staat geen sprong maar {w:#x}'; oud = HAAK + 8 + (((w & 0xffffff) ^ 0x800000) - 0x800000 << 2)
    p = s['WIEL_OUD'] - CODE; assert code[p:p + 4] == bytes(4); struct.pack_into('<I', code, p, oud); d[o:o + len(code)] = code
    e, q = plek(HAAK); struct.pack_into('<I', e, q, 0xea000000 | (s['h_toets'] - HAAK - 8) >> 2 & 0xffffff); print('wiel15: code', len(code), 'bytes, daarna naar', hex(oud))
