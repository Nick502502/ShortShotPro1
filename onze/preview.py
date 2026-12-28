"""Altijd een 4:3-preview op het scherm. Schakelaar PREVIEW_43, standaard aan; 0 = kaart byte-gelijk aan die zonder. De optie zelf staat bij de gebruiker op Off.
Geen enkele haak meer: het livebeeld loopt langs de haken van L 4:3 (bv/src/menu.rs: livemaat, laag, raster), de lijnen en pijltjes tekent bv/src/preview.rs. Hier enkel de rij op de pagina Extra.
Met deze rij is die pagina vol: zeven regels en 0x14bb000-0x14bbb00."""
import os, struct
import peak as PK
AAN = PK.AAN and os.environ.get('PREVIEW_43', '1') != '0'          # de rij hangt achter die van de peaking
INSTELLING = 0x197
MENURIJ = (0x56, 179, 'T_PREVIEW', 12)                       # zie RIJEN in onze/effecten.py

def haken(ef):
    s = ef.sym; ef.b1.append((0x78ba10 + 4 * INSTELLING, 0, s['EF_OMREKEN'])); struct.pack_into('<I', ef.blob, s['EF_KNOPEN'] - ef.basis + 24 * 5 + 20, s['EF_LIJST2'])

def menu_klasse(Pagina):
    from classic_chrome.features import cc_menu as CM
    CM.INFO_GAP = CM.GAP + 0x828                             # een rij meer; de andere kopieen passen nog waar ze staan (einde 0x14bbaf8)
    class MetPreview(Pagina):
        def write(self, L, asm, bl):
            super().write(L, asm, bl); s = self.ef.sym; R = [struct.unpack_from('<I', L, self.REC + 24 * i)[0] for i in range(7)]; i = R.index(MENURIJ[0]); assert sorted(R) == list(range(0x50, 0x57))
            w = self.REC + 24 * i + 16; assert struct.unpack_from('<2I', L, w) == (s['EF_LABELS'],) * 2; struct.pack_into('<2I', L, w, *(s['EF_LABELS2'],) * 2)
            m = self.REC + 24 * 7 + 3 * i; assert bytes(L[m:m + 3]) == bytes([3, 3, CM.POPUP_TOP[3]]); L[m:m + 3] = bytes([2, 2, CM.POPUP_TOP[2]])
    return MetPreview
