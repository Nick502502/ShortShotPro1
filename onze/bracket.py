"""FILM SIMULATION BKT met Classic Chrome. Anders dan daar: de naam CLASSIC CHROME tekent
de receptencode (h_naam), zodat ze even groot is als de andere namen en in de dunne stijl zinskapitalen krijgt."""
import struct
from classic_chrome.config import film_sims as F
from classic_chrome.engine.card import Part
from classic_chrome.features import menus as M
END = 0x7ffffffe


class Bracket(Part):
    """FILM SIMULATION BKT: de nieuwe films ook kiesbaar als FILM 1/2/3 (instellingen 0x3f/0x40/0x41)."""
    wie = 'bracketing'
    KNOPEN = ((0x775e94, 0x77917c), (0x779fe4, 0x77a4d4), (0x778244, 0x7759e4))
    CONV = ((0x3f, 0x78f804), (0x40, 0x78d680), (0x41, 0x78c7b0))
    ICOON, NAAM, RIJ = 0x14275b0, 0x142ac5c, 0x1474a18
    TEKEN = (0x143e340, 0x143e3a0)                         # ingevuld door check(): de twee `bl 0x1433604` die de naam tekenen

    def __init__(self, sims, rec):
        self.rec = rec; assert len(sims) == 1; self.sims = sorted(sims, key=lambda s: s.row); assert 1 <= len(sims) <= 2, 'het lijstscherm kan met een instructie tot 12 rijen'

    def check(self, fw):
        for k, l in self.KNOPEN: fw.expect(k + 0x14, l, 'lijst'); assert fw.words(l, 22) == [x for r in M.STOCK_ROWS for x in (r, 0)] + [END] + fw.words(l + 84, 1)
        rijen = [fw.words(t, 33) for _, t in self.CONV]; assert rijen[0] == rijen[1] == rijen[2] and rijen[0][30:33] == [END] * 3
        for i, t in self.CONV: fw.expect(0x78ba10 + 4 * i, t, 'omzettabel')
        self.conv = rijen[0][:30]
        self.icoon, self.naam = fw.words(self.ICOON, 10), fw.words(self.NAAM, 10); assert self.icoon[0] == 648 and self.naam[9] == 667
        for f in (0x142ecac, 0x142ecc4, 0x142ecdc): fw.expect(f, self.ICOON, 'icoonveld'); fw.expect(f + 4, self.NAAM, 'naamveld')
        self.rij = struct.pack('<4I', *fw.words(self.RIJ, 4))[:13]
        for s in self.sims: self.rij = self.rij.ljust(s.stored, b'\0') + bytes([M.STOCK_ROWS.index(9) + 1 + self.sims.index(s)])
        self.plek = [a for a in range(0x143e2c0, 0x143e3f0, 4) if fw.word(a) == self._bl(fw, a, 0x1433604)]
        assert len(self.plek) == 2, [hex(x) for x in self.plek]
        self.oud = {a: fw.word(a) for a in (0x143e128, 0x143e194, 0x143e198, 0x147076c, 0x1470774, 0x1470778)}
        assert self.oud[0x143e128] == 0xc3a03009 and self.oud[0x147076c] == 0xe352000c

    @staticmethod
    def _bl(fw, a, doel): return 0xeb000000 | (doel - a - 8 >> 2) & 0xffffff

    def allocate(self, alloc):
        n = 10 + len(self.sims)
        self.L_, self.C_, self.I_, self.N_ = alloc(8 * n + 8), alloc(12 * n + 12), alloc(4 * n), alloc(4 * n)
        self.R_ = alloc(16, 4); self.T_ = self.rec.sym['h_naam']

    def write(self, L, asm, bl):
        zet = lambda a, b: L.__setitem__(slice(a, a + len(b)), b)
        w = lambda *v: struct.pack(f'<{len(v)}I', *v)
        nr = [s.row for s in self.sims]
        zet(self.L_, w(*[x for r in M.STOCK_ROWS + nr for x in (r, 0)], END, 0))
        zet(self.C_, w(*self.conv, *[x for s in self.sims for x in (s.stored, END, s.mode_fsim)], *[0xffff] * 3))
        zet(self.I_, w(*self.icoon, *[s.icon_id if s.icon_row is None else self.icoon[F.MENU_ORDER.index(s.icon_row)] for s in self.sims]))
        zet(self.N_, w(*self.naam, self.rec.sym['NAMEN'] + 24 * 68))
        zet(self.R_, self.rij.ljust(16, b'\0')); assert len(self.rij) <= 16

    def markers(self):
        return [(k + 0x14, l, self.L_) for k, l in self.KNOPEN] + [(0x78ba10 + 4 * i, t, self.C_) for i, t in self.CONV]

    def module_words(self):
        w = lambda s: struct.unpack('<I', self.asm(s, 0))[0]; o = self.oud
        laatste = 9 + len(self.sims)
        r = lambda a: o[a] & ~0xf0fff                                  # movw/movt met een andere waarde, zelfde register en voorwaarde
        im = lambda a, v: r(a) | (v >> 12 & 0xf) << 16 | v & 0xfff
        return {0x41: [(f, self.ICOON, self.I_) for f in (0x142ecac, 0x142ecc4, 0x142ecdc)] + [(f + 4, self.NAAM, self.N_) for f in (0x142ecac, 0x142ecc4, 0x142ecdc)] + [
            (0x143e128, o[0x143e128], 0xc3a03000 | laatste), (0x143e194, o[0x143e194], im(0x143e194, self.N_ & 0xffff)), (0x143e198, o[0x143e198], im(0x143e198, self.N_ >> 16)),
            (0x147076c, o[0x147076c], 0xe3520000 | len(self.rij) - 1), (0x1470774, o[0x1470774], im(0x1470774, self.R_ & 0xffff)), (0x1470778, o[0x1470778], im(0x1470778, self.R_ >> 16))]
            + [(a, self.bl(a, 0x1433604), self.bl(a, self.T_)) for a in self.plek]}
