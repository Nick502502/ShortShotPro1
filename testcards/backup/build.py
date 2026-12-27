#!/usr/bin/env python3
"""Bouwt de leeskopie-kaart voor een X-Pro 1 met ONGEWIJZIGDE firmware 3.82. Gebruik: build.py UITMAP (via build.sh)
De startweg (stub, haken op 0x9000, Ver3.89 in de EXIF) is die van kaart 1; daar komt onze code op 0x15000-0x1b000 bij. Er wordt nooit geflasht."""
import hashlib, json, os, struct, sys, zlib
H = os.path.dirname(os.path.abspath(__file__)) + '/'
RE = os.environ['RJCALOW_REPO'] + '/re'
sys.dont_write_bytecode = True
sys.path[:0] = [H, RE, RE + '/tools']
from classic_chrome.engine.firmware import Firmware
from classic_chrome.engine import chain, sdcard
FW, ELF = os.environ['FPUPDATE'], os.environ['OUT'] + '/xp1back'
EIGEN = (0x14c80, 0x1b000)
# firmwarecode die wij aanroepen (rechtstreeks, en wat de leesweg zelf gebruikt): {begin: lengte}
KEUR = {0x93d1f8: 68, 0x93d338: 28, 0x940d94: 72, 0x940ddc: 244, 0x933ad4: 52, 0x933468: 1644, 0x932e10: 344, 0x932c6c: 84, 0x8a5290: 0x140, 0x93dd70: 68, 0x93ddb4: 72,
        0x930028: 72, 0x930070: 96, 0x93e358: 96, 0x93e3b8: 60, 0x96c120: 184, 0x96bf50: 160, 0x9627b8: 544, 0x9623f0: 384, 0x962234: 356, 0x962f60: 220, 0x964f9c: 56, 0x953674: 124}


def elf(pad):
    d = open(pad, 'rb').read(); assert d[:4] == b'\x7fELF' and struct.unpack_from('<H', d, 18)[0] == 40
    phoff, shoff = struct.unpack_from('<II', d, 28); phn, shn = struct.unpack_from('<H', d, 44)[0], struct.unpack_from('<H', d, 48)[0]
    (_, off, va, _, fs, ms, _, _), = [p for p in (struct.unpack_from('<8I', d, phoff + 32 * i) for i in range(phn)) if p[0] == 1]
    S = [struct.unpack_from('<10I', d, shoff + 40 * i) for i in range(shn)]; sym = {}
    assert not any(s[1] in (4, 9) for s in S), 'relocaties'
    for s in S:
        if s[1] == 2:
            st = S[s[6]][4]
            for k in range(s[4], s[4] + s[5], 16):
                n, v = struct.unpack_from('<II', d, k); sym[d[st + n:d.index(b'\0', st + n)].decode()] = v
    return va, bytearray(d[off:off + fs] + bytes(ms - fs)), sym


def bouw(uit):
    fw = Firmware(FW, FW); L = bytearray(fw.loader); basis, B, s = elf(ELF)
    assert EIGEN[0] < basis and basis + len(B) <= EIGEN[1]
    assert all(x == 0xff for x in L[EIGEN[0]:EIGEN[1]])
    tab = []

    def extra(L, asm, bl):
        spring = lambda van, naar: struct.unpack('<I', asm(f'b {naar:#x}', van))[0]
        tab.extend([[(0x9717b8, 0xe12fff33, bl(0x9717b8, s['a_module']))],
                    [(0x1427278, bl(0x1427278, 0x14267d8), bl(0x1427278, s['a_scherm'])), (0x1467264, 0xe30e3f50, spring(0x1467264, s['h_hud'])), (0x1437f5c, 0xe1a00007, spring(0x1437f5c, s['h_half']))]])
        for a, o, n in sum(tab, []): fw.expect(a, o, f'woord {a:#x}')
        return s['a_vroeg'], {}
    chain.patch(L, fw.section0, extra=extra)
    einde = max(i for i in range(0x9000, 0xd000) if L[i] != 0xff) + 1
    z = lambda a, v: struct.pack_into('<I', B, a - basis, v)
    for k, t in enumerate(tab):
        for i, w in enumerate(t): struct.pack_into('<3I', B, s['WOORDEN'] - basis + 96 * k + 12 * i, *w)
    image = open(os.environ['STOCK_IMAGE'], 'rb').read()                                       # your own firmware as it sits in RAM (tools/firmware_image.py)
    assert len(KEUR) < 24
    for i, (a, n) in enumerate(KEUR.items()): struct.pack_into('<3I', B, s['KEUR'] - basis + 12 * i, a, n, zlib.crc32(image[a:a + n]))
    assert struct.unpack_from('<I', B, s['STAND'] - basis + 12)[0] == 1024
    L[basis:basis + len(B)] = B

    anders = {i & ~3 for i in range(len(L)) if L[i] != fw.loader[i]}
    assert all(a == 0x405c or 0x9000 <= a < 0xa000 or EIGEN[0] <= a < EIGEN[1] for a in anders) and einde <= 0xa000
    st = bytearray(open(sdcard.STUB_DEFAULT, 'rb').read()); assert hashlib.sha256(st).hexdigest() == sdcard.STUB_SHA256       # op een camera beproefde stub
    c = zlib.compressobj(9, zlib.DEFLATED, -15, 9); pl = c.compress(bytes(L)) + c.flush()
    m = bytes(st).find(struct.pack('<I', 0x4e494843)); cfg = m - 0x14; assert m > 0 and st[cfg:m] == bytes(20)
    st += bytes(-len(st) % 4); off = len(st); tot = off + len(pl); tot += -tot % 4
    struct.pack_into('<5I', st, cfg, tot, off, len(pl), len(L), zlib.crc32(bytes(L)))
    boot = bytes(st) + pl + bytes(tot - off - len(pl)); assert len(boot) < 0x10000
    sysb = bytearray(fw.ffsys); sysb[16:20] = struct.pack('<I', 0x301)
    os.makedirs(uit, exist_ok=True)
    for n, b in (('ffboot.bin', boot), ('ffsys.bin', bytes(sysb))): open(f'{uit}/{n}', 'wb').write(b); print(n, len(b), hashlib.sha256(b).hexdigest())
    u = os.environ['OUT'] + '/'
    open(u + 'lader.bin', 'wb').write(L)
    json.dump({n: v for n, v in s.items() if n and not n.startswith('$')}, open(u + 'symbolen.json', 'w'), indent=0)
    json.dump([[list(w) for w in t] for t in tab], open(u + 'woorden.json', 'w'))
    print(f'code {basis:#x}-{s["VAST_EINDE"]:#x}, gegevens tot {basis + len(B):#x} (grens {EIGEN[1]:#x}); startcode tot {einde:#x}; {sum(map(len, tab))} woorden')


if __name__ == '__main__': bouw(sys.argv[1])
