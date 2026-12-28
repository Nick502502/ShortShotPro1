"""Recepten als deel van de ketenkaart: eigen menupagina Extra met Recipes (tot 64 stuks, van SD of ingebouwd).
De pagina zelf (tab, kop, tabstrook, tekst in vakken) is die van cc_menu.py (rjcalow, op een camera gezien); lijst, laden, kaart en WB-shift
zijn onze eigen Rust-code (crate/), die in het vulgebied 0x35000-0x3f000 van de lader staat en daar ook blijft draaien."""
import os, struct, sys
H = os.path.dirname(os.path.abspath(__file__)) + '/'
from classic_chrome.features import cc_menu as CM, recipes_menu as RM
from classic_chrome.config.film_sims import MENU_RECIPES
sys.path.insert(0, H + '../py')
sys.path.insert(0, H + '../gedeeld/py')
import recept as RF
import elf
import plaatsen as P
CM.TITLE = 'EXTRA'                                      # kop van de pagina (alleen in dit proces; onze/bouw.py zet hem per kaart)
CM.SIZES['HDR'] = 0x20                                  # onze titel staat boven 0xffff: een instructie meer
ELF = H + '../uit/code/xp1rec'
GEBIED = (P.RECEPTEN, P.RECEPTEN_EINDE)
VER = "$ver"
TABS = [0x6ac, 0x6ad, 0x6ae, 0x6af]                       # beelden van de tab in STIJL.BIN; bouw.py toetst dat ze gelijk zijn aan stijl/py/gvffkunst.py
STOCK_FILMS = [0, 1, 2, 3, 4, 5, 6, 7, 0xb, 0xc]
# haken op de eerste instructie: adres -> (oud woord, ingang)
BLOB1 = {0x79e258: (0xe92d4800, 'h_shift_lezen'), 0x79e154: (0xe92d4800, 'h_shift_r'), 0x79e050: (0xe92d4800, 'h_shift_b'),
         0x965050: (0xe92d4ff0, 'h_kaart'), 0x78fb50: (0xe92d4810, 'h_getter'), 0x7838b8: (0xe92d4810, 'h_kopie')}
BLOB2 = {0xf1e248: (0xe92d48f0, 'h_cursor'), 0xf0ee38: (0xe92d48f0, 'h_stap')}
BLOB2_BL = {0xf24ee4: (0xf13e68, 'a_laden'), 0xe2e830: (0xf09014, 'a_lus')}
MOD41 = {0x14812ac: (0xe92d4df0, 'h_lijst'), 0x1433480: (0xe92d4df0, 'h_cel'), 0x146ef68: (0xe52db004, 'h_waarde')}


def lees_elf(pad):
    """(adres, bytes, namen); met bewerken staat het receptenblad als tweede stuk in het bestand (crate/link-ver.ld), dat komt als namen['$ver'] = (adres, bytes) mee: het hoort in STIJL.BIN."""
    seg, sym = elf.lees(pad); ver = [s for s in seg if s[0] >= 0x100000]; ((va, b),) = [s for s in seg if s[0] < 0x100000]; assert len(ver) < 2
    if ver: sym[VER] = ver[0]
    return va, bytearray(b), sym


class Recepten(CM.CCMenu):
    wie, samen, bewerk = 'recepten', False, False           # samen: verhoudingen of effecten staan op dezelfde kaart; bewerk: recepten bewerken op de camera (onze/bewerken.py)
    def __init__(self, sims, bank):
        super().__init__([MENU_RECIPES['reset']], sims)         # het ene recept is een plaatshouder voor de tabellen van cc_menu.py
        self.films = STOCK_FILMS + [s.stored for s in sims]
        assert len(bank) == RF.BANK
        self.bank = bank

    def check(self, fw):
        super().check(fw)
        for a, (o, n) in {**BLOB1, **BLOB2, **MOD41}.items(): fw.expect(a, o, n)
        for a, (d, n) in BLOB2_BL.items(): fw.expect(a, self._bl_word(a, d), n)
        self.basis, self.blob, self.sym = lees_elf(ELF + ('-bewerk' if self.bewerk else '-samen' if self.samen else ''))
        assert self.basis == GEBIED[0] and self.basis + len(self.blob) <= GEBIED[1], hex(len(self.blob))
        e = struct.unpack_from('<I', self.blob, 0)[0]; assert bytes(self.blob[:4]) == b'XP3R', hex(e)
        # scherm.rs schrijft de maat van onze lijst (vakmaat) in de tabel van cc_menu.py: die plaats moet kloppen, anders staan er geen rijen in de lijst
        w = CM.INFO_GAP + 3 * 0x50; B = self.blob; plek = {struct.unpack_from('<I', B, i)[0] for i in range(0, len(B) - 3, 4)}
        plek |= {0x14b0000 | (x >> 4 & 0xf000) | x & 0xfff for x in plek if x & 0x0ff00000 == 0x03000000}; assert plek & set(range(w - 3, w + 3)), 'crate is gebouwd met een andere INFO_GAP dan ' + hex(CM.INFO_GAP)

    def allocate_engine(self, alloc): self.LOADER = GEBIED[0]      # hun laadroutine en getter hebben we niet nodig; blob2_words() filtert dit adres weg
    def write_engine(self, L, asm): pass

    def write(self, L, asm, bl):
        super().write(L, asm, bl)
        self.tabicoon(L, asm)
        z = lambda a, v: struct.pack_into('<I', L, a, v)
        s = self.sym
        z(self.NODE + 0x14, s['LIJST'])                          # menuknoop -> onze lijst
        rec = struct.unpack_from('<6I', L, self.REC); assert rec[0] == CM.REC_NEW
        # woord 1 = titel van de rij (onze eigen tekst, stijl- en taalafhankelijk)
        # woord 2 = icoon van de rij achter het uitklapvak, 3 = toont een waarde, 4 = waardeteksten (naam van het recept), 5 = rijen van de lijst
        struct.pack_into('<5I', L, self.REC + 4, s['NAMEN'] + 24 * 66, self.rec_template[2], 1, s['LABEL_PAGINA'], s['LABELS'])
        B, o = self.blob, self.basis
        p = lambda n, v: struct.pack_into('<I', B, s[n] - o if isinstance(n, str) else n, v)
        p('VERDER_VAK', self.BOX); p(0x20, sum(1 << f for f in set(self.films))); p(0x24, self.NODE)
        B[s['INGEBOUWD'] - o:s['INGEBOUWD'] - o + len(self.bank)] = self.bank
        assert all(x == 0xff for x in L[GEBIED[0]:GEBIED[1]]), 'vulgebied van de lader niet vrij'
        L[o:o + len(B)] = B

    def allocate(self, alloc):
        super().allocate(alloc); self.TAB = alloc(0x68, 4)

    def s(self, k):                                              # titel van de pagina: onze tekst, zodat ze even groot is als SHOOTING MENU
        return self.sym['NAMEN'] + 24 * 67 if k == 1 else super().s(k)

    def tabicoon(self, L, asm):
        """Zesde tab in de dunne stijl: eigen beeld (schuifregelaars) in de vier standen van de andere tabs, langs hun eigen tekenstub S_GFX. Zonder stijl: het Cc-teken."""
        imm = lambda r, v: f'movw {r}, #{v & 0xffff}\n    movt {r}, #{v >> 16}'
        G = {s: self.fw.word(CM.ICON_TAB + 60 * s + 60) for s in range(3)}      # wat de strook voor een gekozen zesde tab leest: tabkolom, rijen, open lijst
        c = asm(f'''
    {imm('ip', P.STARTER)}
    ldr r6, [ip, #{P.ST_STAND}]
    cmp r6, #3
    ldreq r6, [ip]
    {imm('ip', P.MERK_STARTER)}
    cmpeq r6, ip
    bne {self.S_CC:#x}
    {imm('r6', 0xff000000 | TABS[0])}
    {imm('ip', G[0])}
    cmp r2, ip
    addeq r6, r6, #2
    {imm('ip', G[1])}
    cmp r2, ip
    addeq r6, r6, #1
    {imm('ip', G[2])}
    cmp r2, ip
    addeq r6, r6, #3
    mov r2, r6
    b {self.S_GFX:#x}''', self.TAB)
        assert len(c) <= 0x68, len(c); L[self.TAB:self.TAB + len(c)] = c
        b = next(a for a in range(self.STRIP, self.STRIP + 0x20, 4) if struct.unpack_from('<I', L, a)[0] == 0x0a000000 | (self.S_CC - a - 8 >> 2) & 0xffffff)
        struct.pack_into('<I', L, b, 0x0a000000 | (self.TAB - b - 8 >> 2) & 0xffffff)

    def _spring(self, van, naar): return struct.unpack('<I', self.asm(f'b {naar:#x}', van))[0]

    def nummers(self):
        return ([('menurij', CM.REC_NEW, 'RECIPES'), ('menupunt', CM.ITEM, 'RECIPES'), ('menupunt', CM.ROOT_VALUE, 'pagina ' + CM.TITLE)]
                + [('bestand', b, 'recepten') for b in ('RECEPTEN.BIN', 'LAATSTE.BIN')])

    def markers(self):
        return [(a, o, self._spring(a, self.sym[n])) for a, (o, n) in BLOB1.items()]

    def blob2_words(self):
        out = [w for w in CM.CCMenu.blob2_words(self) if w[0] == CM.RULE_SITE]
        out += [(a, o, self._spring(a, self.sym[n]), 0) for a, (o, n) in BLOB2.items()]
        return out + [(a, self._bl_word(a, d), self.bl(a, self.sym[n]), 0) for a, (d, n) in BLOB2_BL.items()]

    def module_words(self):
        w = [(a, o, self._spring(a, self.sym['h_vak'])) if a == CM.BOX_FN else (a, o, n) for a, o, n in CM.CCMenu.module_words(self)[0x41]]
        return {0x41: w + [(a, o, self._spring(a, self.sym[n])) for a, (o, n) in MOD41.items()]}
