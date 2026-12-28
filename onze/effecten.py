"""Halation en korrel bij RAW CONVERSION als deel (Part) van de ketenkaart. Code: ef/ (Rust), vaste plaats 0xd000-0x10000 in het
vulgebied van de lader, werkgeheugen 0x4cc000-0x4ec000. Alle haken zitten op andere woorden dan die van recepten, menustijl en verhoudingen.
Regels op de pagina Extra: menu_klasse(Recepten) zet Halation, Grain en Effects on photos bij de recepten; zonder die klasse blijft alles op Off."""
import os, struct
import plaatsen as P
import foto as FO                                            # Effects on photos
import peak as PK                                            # rode peaking
import preview as PV                                         # altijd een 4:3-preview
from classic_chrome.engine.card import Part
from classic_chrome.features import cc_menu as CM
H = os.path.dirname(os.path.abspath(__file__)) + '/'
ELF = H + '../uit/code/xp1ef'
GEBIED, WERK = (P.EFFECTEN, P.EFFECTEN_EINDE), (P.WERK, P.WERK_EINDE)
B, BL = 0xea000000, 0xeb000000
STAP = (0x108df78, 0x108040c)                               # processlijsten, stap 0x29: bl naar FUN_0108040c
# adres: (oud woord, ingang)
BLOB1 = {0x78fb54: (0xe28db008, 'h_getter'), 0x793814: (0xe92d48f0, 'h_setter'), 0x7838c0: (0xe1a04000, 'h_kopie'), 0x965058: (0xe24dd028, 'h_kaart')}
BLOB2 = {0xe2e838: (0xe1a01000, 'h_lus')}
MOD41 = {0x146ef6c: (0xe28db000, 'h_waarde'), 0x1433484: (0xe28db01c, 'h_cel'), 0x1433608: (0xe28db004, 'h_regel'), 0x1433250: (0xe28db020, 'h_vak')}
INSTELLING = (P.IN_HALATION, P.IN_KORREL)                            # halation, korrel. Tot 4.5 stonden onze nummers op 0x192-0x197, maar 0x195 tot 0x197 zijn van 3.82 zelf (FUN_00f22e00): kiezen schreef dan ook haar velden 0x9cb698 en 0x9cb69c
OMREKEN = 0x78ba10                                          # tabel: instelling -> omrekentabel
RIJEN = ((0x51, 102, 'T_HALATION', 12), (0x52, 103, 'T_KORREL', 8))      # rijnummer op de pagina, menupunt, titel, icoon van bestaande rij


class Effecten(Part):
    wie = 'effecten'
    blok = 0                                                # adres van foto/ in STIJL.BIN; onze/bouw.py vult het in
    @staticmethod
    def spr(van, naar, op): return op | (naar - van - 8 >> 2) & 0xffffff

    def check(self, fw):
        from elf import een as lees_elf
        self.basis, self.blob, self.sym = lees_elf(ELF); s = self.sym
        assert self.basis == GEBIED[0] and self.basis + len(self.blob) <= GEBIED[1] and bytes(self.blob[:4]) == b'XP3E', hex(len(self.blob))
        maak = lambda d: [(a, o, self.spr(a, s[n], B)) for a, (o, n) in d.items()]
        self.b1, self.b2, self.m41 = maak(BLOB1), maak(BLOB2), maak(MOD41)
        self.b2.append((STAP[0], self.spr(*STAP, BL), self.spr(STAP[0], s['h_stap29'], BL)))
        for i in INSTELLING: self.b1.append((OMREKEN + 4 * i, 0, s['EF_OMREKEN']))
        if FO.AAN: FO.haken(self)
        if PK.AAN: PK.haken(self)
        if PV.AAN: PV.haken(self)
        for a, o, _ in self.b1 + self.b2 + self.m41: fw.expect(a, o, 'haak effecten')
        for k in (0, 1): struct.pack_into('<I', self.blob, s['EF_KNOPEN'] - self.basis + 24 * k + 20, s['EF_LIJST'])
        assert fw.words(WERK[0], (WERK[1] - WERK[0]) // 4) == [0] * ((WERK[1] - WERK[0]) // 4) if hasattr(fw, 'ram') else True

    def write(self, L, asm, bl):
        assert all(x == 0xff for x in L[GEBIED[0]:GEBIED[1]]), 'vulgebied van de lader niet vrij'
        L[self.basis:self.basis + len(self.blob)] = self.blob

    def nummers(self):
        k = [struct.unpack_from('<I', self.blob, self.sym['EF_KNOPEN'] - self.basis + 24 * i + 4)[0] for i in (0, 1)]; assert tuple(k) == INSTELLING
        return ([('instelling', i, n) for i, n in zip(k, ('Halation', 'Grain'))] + [('menurij', r, t) for r, _, t, _ in RIJEN] + [('menupunt', i, t) for _, i, t, _ in RIJEN]
                + [('bestand', 'EFFECT.BIN', 'stand onthouden')] + ([('instelling', FO.INSTELLING, 'Effects on photos')] if FO.AAN else [])
                + ([('instelling', i, t) for i, t in zip(PK.INSTELLING, ('Peaking', 'View in black & white') if PK.ZW else ('Peaking color', 'Peaking strength'))] if PK.AAN else [])
                + ([('instelling', PV.INSTELLING, '4:3 preview')] if PV.AAN else []))
    def markers(self): return self.b1
    def blob2_words(self): return [(a, o, n, 0) for a, o, n in self.b2]
    def module_words(self): return {0x41: self.m41}


if FO.AAN: RIJEN += (FO.MENURIJ,)
if PK.AAN: RIJEN += PK.MENURIJEN
if PV.AAN: RIJEN += (PV.MENURIJ,)


def menu_klasse(Recepten):
    class MetEffecten(Recepten):
        """De receptenpagina met twee regels meer. Enkel de tabellen wijzigen; de code van de recepten blijft dezelfde."""
        def __init__(self, sims, bank, ef): super().__init__(sims, bank); self.ef = ef
        # volgorde op de pagina; de rijen zelf staan in de tabel op nummer. Met bewerken staat Recipes onderaan: MENU/OK, omhoog, rechts opent dan de lijst
        def records(self): b = [(r, i, None) for r, i, _, _ in RIJEN]; return b + super().records() if self.bewerk else super().records() + b
        def write(self, L, asm, bl):
            super().write(L, asm, bl)
            s = self.ef.sym; n = 1 + len(RIJEN); lab = s['EF_LABELS']
            eerste = bytes(L[self.REC:self.REC + 24]); assert struct.unpack_from('<I', eerste)[0] == CM.REC_NEW
            rijen = eerste + b''.join(struct.pack('<6I', r, s[t], self.fw.word(CM.REC0 + CM.REC_SIZE * icoon + 8), 1, lab, lab) for r, _, t, icoon in RIJEN)
            maat = bytes([1, 1, CM.POPUP_TOP[1]] + [3, 3, CM.POPUP_TOP[3]] * len(RIJEN)).ljust((3 * n + 3) & ~3, b'\0')
            punten = [struct.pack('<2I', CM.ITEM, self.NODE)] + [struct.pack('<2I', i, s['EF_KNOPEN'] + 24 * k) for k, (_, i, _, _) in enumerate(RIJEN)]
            if self.bewerk: punten = punten[1:] + punten[:1]
            bij = b''.join(punten) + struct.pack('<2I', CM.END, 0)
            wortel = struct.pack('<2I', CM.ROOT_VALUE, CM.SHOOT_NODE)
            nieuw = rijen + maat + bij + wortel; staart = self.REC + len(rijen) + len(maat)
            assert len(nieuw) == CM.REC_SIZE * n + ((CM.INFO_SIZE * n + 3) & ~3) + 8 * n + 16
            L[self.REC:self.REC + len(nieuw)] = nieuw
            op = lambda k: struct.unpack_from('<3I', L, self.OPS + 12 * k)
            assert op(5)[1] == staart and op(5)[2] == 16 and op(7)[1:] == (staart + 16, 8), [hex(x) for x in op(5) + op(7)]
            struct.pack_into('<I', L, self.OPS + 12 * 5 + 8, len(bij)); struct.pack_into('<I', L, self.OPS + 12 * 7 + 4, staart + len(bij))
            assert op(5)[0] + len(bij) <= CM.ROOT_GAP
    k = FO.menu_klasse(MetEffecten) if FO.AAN else MetEffecten
    k = PK.menu_klasse(k) if PK.AAN else k
    return PV.menu_klasse(k) if PV.AAN else k
