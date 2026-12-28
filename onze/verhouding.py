"""Beeldverhoudingen 4:3 en XPan als deel (Part) van de ketenkaart. Code: bv/ (Rust), vaste plaats 0x1b000-0x1f000 in het
vulgebied van de lader. Raakt geen enkel adres van de andere delen; twee haken zitten bewust op de tweede instructie van een functie waar de recepten op de eerste zitten."""
import os, struct
import plaatsen as P
from classic_chrome.engine.card import Part
from elf import een as lees_elf
H = os.path.dirname(os.path.abspath(__file__)) + '/'
ELF = H + '../uit/code/xp1bv'
GEBIED = (P.VERHOUDING, P.VERHOUDING_EINDE)
B, BL, BEQ = 0xea000000, 0xeb000000, 0x0a000000
# adres: (oud woord, ingang, soort sprong)
BLOB1 = {0x9b25d4: (0xe8bd8830, 'h_stempel', B), 0x7838bc: (0xe28db008, 'h_kopie', B), 0x965054: (0xe28db020, 'h_kaart', B)}
BLOB2 = {0x1080bb0: (0xea000050, 'h_uitsnede', B), 0x101ec48: (0xe30c637c, 'h_mini', B), 0xf23ff4: (0xe30b4c08, 'h_kies', B), 0xf1ef20: (0x0a000405, 'h_cursor', BEQ),
         0xe2e834: (0xe3a00000, 'h_lus', B), 0x11d36c8: (0xebb9c114, 'h_venster', BL), 0x11d07f4: (0xe52db004, 'h_livemaat', B), 0x11d3b24: (0xebfbeb4d, 'h_laag', BL), 0xf985a4: (0xebffe849, 'h_terugkijk', BL),
         0x101bdd4: (0xeb13fc3d, 'h_maat_a', BL), 0x101bb14: (None, 'h_maat_b', BL), 0x101be00: (None, 'h_maat_b', BL), 0x1096b78: (None, 'h_maat_b', BL)}      # None = bl naar 0x151ae74
MOD41 = {0x148c450: (0xe92d4810, 'h_tekst', B), 0x147a440: (0xe52db004, 'h_aantal', B), 0x147fb9c: (0xe3510000, 'h_menumaat', B), 0x1461d9c: (0xebffbf13, 'h_kader', BL), 0x1460a18: (0xebaf8c40, 'h_raster', BL), 0x145f010: (0xe24bd01c, 'h_afmidden', B),
         0x14542a0: (0xe51b113c, 'h_afmaat', B)}
WAARDE4 = 0x146ef7c + 16                                  # sprongtabel van FUN_0146ef68, punt 4
import preview as PV
if PV.AAN: MOD41[0x1454d40] = (0xe3a04040, 'h_mfkader', BL)          # AF-kader bij M op het vergrote beeld (bv/src/preview.rs)
KNOPEN = ((0x7765a4, 0x7775d4), (0x778d10, 0x776774))       # menuknopen van IMAGE SIZE en hun optielijst (+0x14)
VELDEN = ((0x142999c, 0x1427574, 'KORT'), (0x14299a0, 0x142ca34, 'LANG'), (0x142bd38, 0x1427574, 'KORT'), (0x142bd3c, 0x142ca34, 'LANG'))
TEGELVELD, TEGELS = 0x142f330, 0x14275f0                    # tegel in het Q-menu
WEERGAVE = ((0x1429af8, 4352, 3264), (0x1429b10, 3072, 2304), (0x1429b28, 2208, 1656))      # tabel met maten bij weergave: de rijen "4:3" staan er al, met maat 0x0

EIGENMATEN = ((0x16006b4, 4352, 3264), (0x16006b8, 4896, 1808))     # module 0x44: lijst van maten die de camera als eigen foto herkent (FUN_0160277c). De plaatsen voor 4:3 staan er leeg (0x0). Zonder: RAW CONVERSION grijs


class Verhouding(Part):
    wie = 'verhouding'
    @staticmethod
    def spr(van, naar, op): return op | (naar - van - 8 >> 2) & 0xffffff

    def __init__(self, vol=True): self.vol = vol             # 4:3 beeldvullend op het scherm, of met zwarte randen

    def check(self, fw):
        self.basis, self.blob, self.sym = lees_elf(ELF); s = self.sym
        assert self.basis == GEBIED[0] and self.basis + len(self.blob) <= GEBIED[1] and bytes(self.blob[:4]) == b'XP3V', hex(len(self.blob))
        maak = lambda d: [(a, self.spr(a, 0x151ae74, BL) if o is None else o, self.spr(a, s[n], t)) for a, (o, n, t) in d.items()]
        self.b1, self.b2, self.m41 = maak(BLOB1), maak(BLOB2), maak(MOD41)
        for a, o, _ in self.b1 + self.b2 + self.m41: fw.expect(a, o, 'haak verhouding')
        for k, l in KNOPEN:
            assert fw.words(k + 4, 1) == [0x3a]; fw.expect(k + 0x14, l, 'IMAGE SIZE')
            assert fw.words(l, 20) == [x for i in range(9) for x in (i, 0)] + [0x7ffffffe, 0]
            self.b1.append((k + 0x14, l, s['OPTIES']))
        for v, t, n in VELDEN:
            fw.expect(v, t, 'teksten IMAGE SIZE'); w = struct.unpack_from('<12I', self.blob, s[n] - self.basis); assert list(w[:9]) == fw.words(t, 9)
            self.m41.append((v, t, s[n]))
        fw.expect(TEGELVELD, TEGELS, 'tegel IMAGE SIZE'); w = struct.unpack_from('<12I', self.blob, s['TEGELS'] - self.basis); assert list(w[:9]) == fw.words(TEGELS, 9)
        self.m41.append((TEGELVELD, TEGELS, s['TEGELS']))
        g = open(H + '../bv/xpan.gvff', 'rb').read(); assert g[:4] == b'GVFF' and len(g) <= 5120; i = s['XPANBEELD'] - self.basis; self.blob[i:i + len(g)] = g
        oud = fw.word(WAARDE4); assert 0x146ef68 < oud < 0x1470000; self.m41.append((WAARDE4, oud, s['h_waarde4']))
        struct.pack_into('<I', self.blob, s['WAARDE4_OUD'] - self.basis, oud)
        struct.pack_into('<I', self.blob, 0x24, int(self.vol))
        for a, w, h in WEERGAVE: assert fw.words(a, 4)[::3] == [0, 0xff00025c]; self.m41.append((a, 0, h << 16 | w))
        assert fw.words(EIGENMATEN[0][0], 5) == [0, 0, 0, 0, 3264 << 16 | 4896]; self.m44 = [(a, 0, h << 16 | w) for a, w, h in EIGENMATEN]

    def write(self, L, asm, bl):
        assert all(x == 0xff for x in L[GEBIED[0]:GEBIED[1]]), 'vulgebied van de lader niet vrij'
        L[self.basis:self.basis + len(self.blob)] = self.blob

    def nummers(self):
        w = lambda n: struct.unpack_from('<12I', self.blob, self.sym[n] - self.basis); beeld = w('TEGELS')[10] & 0xffffff
        return ([('beeld', beeld, 'tegel "L XPan" in het Q-menu')] + [('tekst', t, f'naam van regel {9 + i % 2} van IMAGE SIZE') for i, t in enumerate(w('KORT')[9:11] + w('LANG')[9:11])]
                + [('bestand', 'VERHOUD.BIN', 'stand onthouden')])
    def markers(self): return self.b1
    def blob2_words(self): return [(a, o, n, 0) for a, o, n in self.b2]
    def module_words(self): return {0x41: self.m41, 0x44: self.m44}
