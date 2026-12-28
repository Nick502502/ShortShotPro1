"""Rode peaking op het scherm en in de elektronische zoeker. Schakelaar PEAK_ROOD, standaard aan; 0 = kaart byte-gelijk aan die zonder.
De beeldchip kan randen enkel wit maken. Het rekenwerk (foto/src/peak.rs, in STIJL.BIN) zet ze rood in het livebeeld; ef/src/hooks-peak.s heeft de ingangen:
1 welk beeld     0x89142c: elke schermpuls kiest 3.82 een beeld uit de ring; wij geven het laatste dat klaar is
2 werk uitdelen  0x11d25b0: tabel van taak 40, toestand 4 (livebeeld), bericht na elke schermpuls. In elke andere toestand (half, foto, optische zoeker) loopt dit niet
3 wit uit        0x10bfb9c en 0x10bfe80: bij het instellen van de randversterking telt de vlag "peaking" niet zolang de kleur rood is
Twee rijen op de pagina Extra: Peaking color (nieuwe instelling, in EFFECT.BIN) en Peaking strength (de eigen instelling 0x111 van 3.82, ook in haar menu MF ASSIST)."""
import struct
import plaatsen as P
import schakelaars as S
AAN = S.PEAK_ROOD          # hangt aan het blok foto/
BL = 0xeb000000
TOON, NA, VLAG = (0x89142c, 0x88a4a4), (0x11d25b0, 0x11d8fd0), ((0x10bfb9c, 0xe59330a4, 'h_pk_vlag'), (0x10bfe80, 0xe59230a4, 'h_pk_vlag2'))
BUF = (P.PEAK, P.PEAK_EINDE)                                  # regelbuffer (1 KB), kaart met rode cellen (19 KB) van kern 1, en de gedeelde stand (onze/geheugenkaart.py)
INSTELLING = (P.IN_KLEUR, P.IN_STERKTE)
MENURIJEN = ((0x54, 175, 'T_KLEUR', 12), (0x55, 177, 'T_STERKTE', 12))          # zie RIJEN in onze/effecten.py. Niet 105: FUN_00f1a40c slikt OK in bij dat punt; 175 en 177 noemt de menucode nergens
LABELS = ('EF_LABELS3', 'EF_LABELS4')
ZW = S.ZWARTWIT          # View in black & white (crate/src/film.rs, onze/peak.py) krijgt de tweede rij; de eerste toont dan kleur en sterkte samen
if ZW: MENURIJEN, LABELS = ((0x54, 175, 'T_PEAK', 12), (0x55, 177, 'T_ZW', 12)), ('EF_LABELS5', 'EF_LABELS2')

def haken(ef):
    s, z = ef.sym, lambda a, v: struct.pack_into('<I', ef.blob, a - ef.basis, v)
    ef.b1.append((TOON[0], ef.spr(*TOON, BL), ef.spr(TOON[0], s['h_pk_toon'], BL)))
    ef.b2 += [(*NA, s['h_pk_na'])] + [(a, o, ef.spr(a, s[n], BL)) for a, o, n in VLAG]
    for k, i in enumerate(INSTELLING): ef.b1.append((0x78ba10 + 4 * i, 0, s['EF_OMREKEN5' if ZW and k == 0 else 'EF_OMREKEN'])); z(s['EF_KNOPEN'] + 24 * (3 + k) + 20, s['EF_LIJST5' if ZW and k == 0 else 'EF_LIJST2'])

def menu_klasse(Pagina):
    from classic_chrome.features import cc_menu as CM
    # twee menupunten meer: de kopieen van de tabellen schuiven op, alles blijft binnen 0x14bb000-0x14bbb00
    CM.INFO_GAP, CM.SHOOT_GAP, CM.ROOT_GAP = S.INFO_GAP, CM.GAP + 0x930, CM.GAP + 0xa90
    class MetPeak(Pagina):
        def write(self, L, asm, bl):
            super().write(L, asm, bl); s = self.ef.sym; n = 0
            while struct.unpack_from('<I', L, self.REC + 24 * n)[0] in range(0x50, 0x57): n += 1; assert n < 9
            for (r, *_), lab in zip(MENURIJEN, LABELS):
                i = [struct.unpack_from('<I', L, self.REC + 24 * j)[0] for j in range(n)].index(r); w = self.REC + 24 * i + 16
                assert struct.unpack_from('<2I', L, w) == (s['EF_LABELS'],) * 2; struct.pack_into('<2I', L, w, s[lab], s[lab])
                m = self.REC + 24 * n + 3 * i; assert bytes(L[m:m + 3]) == bytes([3, 3, CM.POPUP_TOP[3]]); v = 4 if ZW and r == 0x54 else 2; L[m:m + 3] = bytes([v, v, CM.POPUP_TOP[v]])
    return MetPeak
