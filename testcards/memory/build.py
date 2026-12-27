#!/usr/bin/env python3
"""Bouwt meetkaart 2 (ketenkaart) voor een X-Pro 1 met ONGEWIJZIGDE firmware 3.82. Gebruik: build.py UITMAP (via build.sh)
De startweg (stub, haken op 0x9000, Ver3.89 in de EXIF) is die van kaart 1; daar komt onze code op 0x14c80-0x1b000 bij. Er wordt nooit geflasht."""
import hashlib, json, os, struct, sys, zlib
H = os.path.dirname(os.path.abspath(__file__)) + '/'
RE = os.environ['RJCALOW_REPO'] + '/re'
sys.dont_write_bytecode = True
sys.path[:0] = [H, RE, RE + '/tools']
from classic_chrome.engine.firmware import Firmware
from classic_chrome.engine import chain, sdcard
import build_ptpdebug as PTP
import lijst as LG
FW, ELF = os.environ['FPUPDATE'], os.environ['OUT'] + '/xp1meet'
PEEK, KOP = 0x14d00, 0x14c80                      # USB-leesroutine (rjcalow, alleen lezen) en herkenningsblok voor het pc-programma
SLOT = PTP.TABLE90 + 4 * 0x10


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


def som(b):
    s = 0
    for v in struct.unpack(f'<{len(b) // 4}I', b): s = (s << 5 | s >> 27) & 0xffffffff ^ v
    return s


def bouw(uit):
    gebieden = LG.lees(); LG.toets(gebieden, [])
    fw = Firmware(FW, FW); L = bytearray(fw.loader); basis, B, sym = elf(ELF)
    assert LG.EIGEN[0] < basis and basis + len(B) <= LG.EIGEN[1]
    for g in gebieden:                               # vulgebied van de lader: moet in stock echt 0xff zijn
        if g['soort'] in (LG.VULLING, LG.START): assert all(x == 0xff for x in L[g['begin']:g['einde']]), g
    assert all(x == 0xff for x in L[LG.EIGEN[0]:LG.EIGEN[1]])

    def extra(L, asm, bl):
        spring = lambda van, naar: struct.unpack('<I', asm(f'b {naar:#x}', van))[0]
        peek, at = PTP.handlers(base=PEEK, ops=('peek',), limit=basis); assert at['peek'] == PEEK
        L[PEEK:PEEK + len(peek)] = peek
        s = sym
        tab = [[(0x9717b8, 0xe12fff33, bl(0x9717b8, s['a_module'])), (0x972520, bl(0x972520, 0x854e48), bl(0x972520, s['a_blob2'])),
                (0x854e24, spring(0x854e24, 0x854e20), spring(0x854e24, s['a_rust'])), (0x965458, bl(0x965458, 0x965370), bl(0x965458, s['a_bestand']))],
               [(0x1427278, bl(0x1427278, 0x14267d8), bl(0x1427278, s['a_scherm'])), (0x1467264, 0xe30e3f50, spring(0x1467264, s['h_hud'])),
                (0x1437f5c, 0xe1a00007, spring(0x1437f5c, s['h_half']))],
               [(SLOT, PTP.GENERIC, PEEK), (0xe2e830, bl(0xe2e830, 0xf09014), bl(0xe2e830, s['a_hoofd']))]]
        for a, o, n in sum(tab, []): fw.expect(a, o, f'woord {a:#x}')
        assert SLOT == 0xf4c0dc and fw.module(0x41)[0x1430170 - 0x1420000 + 0:][:4]
        # wat na het starten weer stock wordt: alles in sectie 0 en de lader dat naar 0x9000-0xa000 wijst (chain.py)
        s0 = lambda a: struct.unpack_from('<I', fw.section0, a - 0x40000)[0]
        terug = [(a, None, s0(a)) for a, *_ in chain.CALLS + chain.PHASES] + [(chain.SITE_B, None, chain.BLX_R4)]
        terug += [(chain.POOL + 4 * i, None, chain.POOL_OLD[i]) for i in chain.FATAL] + [(0x405c, None, 0xe1a0f003)]
        info['tab'], info['terug'] = tab, terug
        return s['a_vroeg'], {}
    info = {}
    r = chain.patch(L, fw.section0, extra=extra)
    # nieuwe waarden van de terug-tabel: wat chain.py er zelf in zet
    asm_bl = lambda van, naar: 0xeb000000 | (naar - van - 8) >> 2 & 0xffffff
    nieuw = {a: asm_bl(a, t) for a, t in r['tramps_at'].items()} if 'tramps_at' in r else None
    if nieuw is None:                               # adressen van de tussenstukjes staan niet in de uitvoer: uit de code van PRE lezen
        import capstone; md = capstone.Cs(capstone.CS_ARCH_ARM, capstone.CS_MODE_ARM); regs, nieuw, a = {}, {}, None
        for i in md.disasm(bytes(L[chain.PRE:chain.REC]), chain.PRE):
            o = i.op_str.replace('#', '').split(', ')
            if i.mnemonic == 'movw': regs[o[0]] = int(o[1], 0)
            elif i.mnemonic == 'movt': regs[o[0]] |= int(o[1], 0) << 16
            elif i.mnemonic == 'streq': nieuw[regs['r1']] = regs[o[0]]
    nieuw[0x405c] = struct.unpack_from('<I', L, 0x405c)[0]
    assert set(nieuw) == {a for a, *_ in info['terug']}, (sorted(map(hex, nieuw)), [hex(a) for a, *_ in info['terug']])
    info['tab'].append([(a, nieuw[a], st) for a, _, st in info['terug']])
    einde = max(i for i in range(0x9000, 0xd000) if L[i] != 0xff) + 1
    assert einde <= 0xa000 and all(0x9000 <= 0x9000 + ((((n & 0xffffff) ^ 0x800000) - 0x800000) * 4 + a + 8 - 0x9000) < 0xa000 for a, n in nieuw.items() if n >> 24 in (0xea, 0xeb)), hex(einde)

    # tabellen in onze code invullen
    z = lambda a, v: struct.pack_into('<I', B, a - basis, v)
    G, W, S = sym['GEB'], sym['WOORDEN'], sym['STAND']
    for i, g in enumerate(gebieden): struct.pack_into('<3I8s', B, G - basis + 48 * i, g['begin'], g['einde'], g['soort'], g['naam'].encode())
    for k, t in enumerate(info['tab']):
        assert len(t) < 32
        for i, w in enumerate(t): struct.pack_into('<3I', B, W - basis + 384 * k + 12 * i, *w)
    z(S + 0x0c, len(gebieden)); z(S + 0x48, PEEK); z(S + 0x40, som(bytes(B[sym['VAST_BEGIN'] - basis:sym['VAST_EINDE'] - basis])))
    L[basis:basis + len(B)] = B
    struct.pack_into('<16s6I', L, KOP, b'FUJIMOD MEET 2\0\0', 2, S, G, len(gebieden), 48, W)

    anders = {i & ~3 for i in range(len(L)) if L[i] != fw.loader[i]}
    assert all(a == 0x405c or 0x9000 <= a < 0xa000 or LG.EIGEN[0] <= a < LG.EIGEN[1] for a in anders)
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
    json.dump({n: v for n, v in sym.items() if n and not n.startswith('$')}, open(u + 'symbolen.json', 'w'), indent=0)
    json.dump([[list(w) for w in t] for t in info['tab']], open(u + 'woorden.json', 'w'))
    print(f'code {basis:#x}-{sym["VAST_EINDE"]:#x}, gegevens tot {basis + len(B):#x} (grens {LG.EIGEN[1]:#x}); startcode tot {einde:#x}; {len(gebieden)} gebieden, {sum(map(len, info["tab"]))} woorden')


if __name__ == '__main__': bouw(sys.argv[1])
