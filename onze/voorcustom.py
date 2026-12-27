"""Recepten in plaats van CUSTOM 1-7 van Fujifilm in de menu's. klasse(Bewerken) legt deze wijzigingen erbij; uitzetten: RECEPT_C=0 ./bouw.sh
- Opnamemenu, bladzijde 3: SELECT CUSTOM SETTING wordt Recipes (onze lijst), EDIT/SAVE CUSTOM SETTING wordt Edit recipes (dezelfde lijst, OK opent het blad).
- Q 3 s ingedrukt houden zoekt punt 0x15 en opent dus Edit recipes; de Fn-keuze zoekt punt 0x16 (of 100 met onze/fnknop.py).
- Q-menu: het eerste vak wisselt recepten met het instelwiel.
Enkel verwijzingen in het RAM van de camera: CUSTOM 1-7 zelf (RAM 0x9cafec, NAND) wordt nergens gelezen of geschreven, en zonder kaart is alles weer van Fujifilm."""
import struct
from classic_chrome.features import cc_menu as CM
Q_KNOOP, Q_LIJST = 0x7761cc, 0x77839c
Q_VAK = ((0x142f2e0, 0x142833c), (0x142f2e8, 0x142d18c))        # tabellen van het eerste vak: teken C of BASIC, en het nummer
Q_TEKEN = 0x147db18                                             # bl 0x1433604: de waarde in een vak
Q_TITEL = 0x14494a8                                            # titel boven Q voor rij 0x14 (tekst 0x1f5)
BLADZIJDE = [CM.LAYOUT + 0x60 * v + 2 * 15 for v in CM.VARIANTS]     # bladzijde 3 van het opnamemenu, eerste twee rijen {rij, 1}
GRIJS, GRIJS_FN = (0xf12184, 0xf12184 + 6408), 0xf0f2c8


def klasse(Bewerken):
    class VoorCustom(Bewerken):
        voorc = True
        def check(self, fw):
            super().check(fw); w = lambda a: fw.word(a)
            self.punt = {}
            for i, (v, p) in enumerate(self.shoot):
                if v in (0x15, 0x16): self.punt[v] = (CM.SHOOT_LIST + 8 * i + 4, p); assert w(p) == 1 and w(p + 4) == {0x15: 0x92, 0x16: 0xa3}[v]
            assert len(self.punt) == 2
            assert fw.words(Q_KNOOP, 6) == [0x3c, 0xa3, 7, 0, 0x776214, Q_LIJST]
            for a, o in Q_VAK: fw.expect(a, o, 'eerste vak van Q')
            fw.expect(Q_TEKEN, self._bl_word(Q_TEKEN, CM.DRAW_FN), 'waarde in een vak van Q')
            # FUN_00f0f2c8(0xa3, 7, 1): in deze stand kan er in Q niets gekozen worden
            self.grijs = [a for a in range(*GRIJS, 4) if w(a) == self._bl_word(a, GRIJS_FN) and {0xe3a000a3, 0xe3a01007, 0xe3a02001} <= set(fw.words(a - 12, 3))]
            assert len(self.grijs) == 2, [hex(a) for a in self.grijs]
            fw.expect(Q_TITEL, 0x1f5, 'titel boven Q')
            self.blz = [(a, w(a)) for a in BLADZIJDE]; assert all(o == 0x01150114 for _, o in self.blz), [(hex(a), hex(o)) for a, o in self.blz]
        def markers(self):
            s = self.sym
            return super().markers() + [(*self.punt[0x16], self.NODE), (*self.punt[0x15], s['KNOOP2']), (Q_KNOOP + 0x14, Q_LIJST, s['LIJST'])]
        def blob2_words(self):
            return super().blob2_words() + [(a, self._bl_word(a, GRIJS_FN), self.bl(a, self.sym['a_grijs']), 0) for a in self.grijs]
        def module_words(self):
            m, s = super().module_words(), self.sym
            w = [(x, o, self._spring(x, s['h_waarde2'])) if x == 0x146ef68 else (x, o, n) for x, o, n in m[0x41]]
            w += [(a, o, 0x01000100 | 0x4f << 16 | CM.REC_NEW) for a, o in self.blz] + [(Q_TITEL, 0x1f5, s['NAMEN'] + 24 * 66)]
            w += [(Q_VAK[0][0], Q_VAK[0][1], s['KNOOP2'] + 12), (Q_VAK[1][0], Q_VAK[1][1], s['LABEL_PAGINA']), (Q_TEKEN, self._bl_word(Q_TEKEN, CM.DRAW_FN), self.bl(Q_TEKEN, s['h_q']))]
            m[0x41] = w; return m
    return VoorCustom
