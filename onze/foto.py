"""Halation en Grain op een gewone foto. Schakelaars bij het bouwen:
    EFFECT_FOTO=0    alles weg: kaart byte-gelijk aan die zonder dit deel
    RECEPT_EFFECT=0  Halation en Grain in een recept doen niets op een foto: enkel de pagina Extra telt (kaart byte-gelijk aan die zonder deze koppeling)
    EFFECT_KERNEN=2  het rekenwerk over beide kernen verdelen (standaard 1: eerst meten)
Het vaste deel (ef/, kenmerk foto) is klein; het rekenwerk is een los blok (foto/) dat achter de gegevens van de menustijl in STIJL.BIN hangt. Adres = einde van die gegevens,
dus het blok wordt hier voor precies dat adres gelinkt. Zonder goedgekeurd STIJL.BIN gebeurt er bij een foto niets."""
import os, struct, subprocess
H = os.path.dirname(os.path.abspath(__file__)) + '/'
AAN = os.environ.get('EFFECT_FOTO', '1') != '0'
KERNEN = int(os.environ.get('EFFECT_KERNEN', '1')); assert KERNEN in (1, 2)
RECEPT = AAN and os.environ.get('RECEPT_EFFECT', '1') != '0' and os.environ.get('RECEPT_BEWERK', '1') != '0'          # de velden bestaan pas met recepten bewerken (onze/bewerken.py)
PEAK = AAN and os.environ.get('PEAK_ROOD', '1') != '0'
KENMERK = ['recept'] * RECEPT + ['snelkorrel'] * (os.environ.get('SNEL_KORREL', '1') != '0') + ['peak'] * PEAK          # snelkorrel:; peak:
B = 0xea000000
LIJST = (0x108d13c, 0xe0854108, 'h_lijst')                  # processlijsten: volgende stap (add r4, r5, r8, lsl #2)
TOETS = (0x859a78, 0xe28db00c, 'h_toets')                   # toetsenpost FUN_00859a74, tweede instructie (add fp, sp, #0xc)
OOG = (0xf0abe8, 0xe1a04000, 'h_oog')                       # FUN_00f0abe0, derde instructie (mov r4, r0): de firmware zet het scherm zelf gelijk met de oogsensor
INSTELLING, RIJ, PUNT = 0x194, 0x53, 104                    # vrije nummers, zoals 0x192 en 0x193
MENURIJ = (RIJ, PUNT, 'T_FOTO', 12)                          # zie RIJEN in onze/effecten.py


def haken(ef):
    """Drie haken meer, de instelling, en de adressen die pas bij het bouwen vastliggen."""
    s, z = ef.sym, lambda a, v: struct.pack_into('<I', ef.blob, a - ef.basis, v)
    for (a, o, n), lijst in ((TOETS, ef.b1), (LIJST, ef.b2), (OOG, ef.b2)): lijst.append((a, o, ef.spr(a, s[n], B)))
    ef.b1.append((0x78ba10 + 4 * INSTELLING, 0, s['EF_OMREKEN'])); z(s['EF_KNOPEN'] + 24 * 2 + 20, s['EF_LIJST2']); z(s['FOTO_BLOK'], ef.blok)


def menu_klasse(Pagina):
    """De pagina Extra (onze/effecten.py) heeft de rij al; hier enkel wat anders is dan bij Halation en Grain: twee keuzes, Off en On."""
    from classic_chrome.features import cc_menu as CM
    CM.ROOT_GAP = CM.GAP + 0xa50                             # een menupunt meer: de kopie van de paginalijst schuift 16 bytes op (blijft binnen 0x14bb000-0x14bbb00)
    class MetFoto(Pagina):
        def write(self, L, asm, bl):
            super().write(L, asm, bl); s = self.ef.sym; i = 0
            while struct.unpack_from('<I', L, self.REC + 24 * i)[0] != RIJ: i += 1; assert i < 8
            assert struct.unpack_from('<2I', L, self.REC + 24 * i + 16) == (s['EF_LABELS'],) * 2; struct.pack_into('<2I', L, self.REC + 24 * i + 16, *(s['EF_LABELS2'],) * 2)
            n = i + 1
            while struct.unpack_from('<I', L, self.REC + 24 * n)[0] in (0x54, 0x55, 0x56): n += 1          # rijen van onze/peak.py en onze/preview.py erachter
            m = self.REC + 24 * n + 3 * i; assert bytes(L[m:m + 3]) == bytes([3, 3, CM.POPUP_TOP[3]]); L[m:m + 3] = bytes([2, 2, CM.POPUP_TOP[2]])
    return MetFoto


def hang_aan(st):
    """Bouwt foto/ voor het adres vlak achter STIJL.BIN en hangt het eraan. Geeft (adres, bytes)."""
    from elf import een as elf
    import geheugenkaart as GK
    a = st.basis + len(st.bestand); assert a % 64 == 0
    W = os.path.abspath(H + '..'); doel = W + '/uit/doel-foto'
    r = subprocess.run(['bash', '-c', 'cd "$1/foto"; export FOTO_BASIS=$2 CARGO_TARGET_DIR=$3 RUSTFLAGS="--remap-path-prefix=$1=."; nice cargo build -q --release --target armv7r-none-eabi --offline $4',
                        'foto', W, hex(a), doel, '--features=' + ','.join(KENMERK) if KENMERK else ''], capture_output=True, text=True)
    assert r.returncode == 0, r.stderr[-3000:]
    va, blob, sym = elf(doel + '/armv7r-none-eabi/release/xp1foto'); assert va == a == sym['KOP'] and bytes(blob[:4]) == b'XP3F', hex(va)
    struct.pack_into('<I', blob, 8, KERNEN)
    if RECEPT:
        from recepten import lees_elf, ELF
        blob = bytearray(blob); assert blob[36:40] == bytes(4); struct.pack_into('<I', blob, 36, lees_elf(ELF + '-bewerk')[2]['KEUZE'])          # zelfde receptencode op elke kaart met effecten
    st.bestand = (st.bestand + bytes(blob)).ljust(-(-(len(st.bestand) + len(blob)) // 512) * 512, b'\0'); assert a + len(blob) <= GK.STIJL_EINDE
    st.foto = (a, len(blob), sym); return st.foto
