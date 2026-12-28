"""FORMAT in de camera behoudt de mod. FORMAT_HOUDT=0: byte-gelijk aan de kaart zonder.
De code (formaat/) hangt achteraan in STIJL.BIN; het vaste deel is een doorgeefluik van enkele woorden in het gebied van de kaartmotor. Zonder goedgekeurd STIJL.BIN doet FORMAT wat 3.82 doet.
Achter ffboot.bin komt een merk met controlegetal, zodat de camera kan nakijken of ze dat bestand juist gelezen heeft."""
import glob, os, re, struct, subprocess, zlib
import plaatsen as P
import schakelaars as S
from classic_chrome.engine.card import Part
AAN = S.FORMAT_HOUDT
H = os.path.dirname(os.path.abspath(__file__)) + '/'
from stijl import som as SOM_STIJL          # zo keurt formaat/src/main.rs (keur, Soort::Stijl) STIJL.BIN tegen het woord ST_CRC van de starter; onze/bouw.py kijkt na dat de starter hetzelfde getal draagt
FFSYS_SOM = 2192274879                       # ffsys.bin is op elke kaart hetzelfde; staart() keurt dat
STAP, STAP_OUD = 0x10abd40, 0x10ab490           # tabel van de kaartmenu's: stap "formatteren"
REGEL, TEKST = 0x1444c38, 0x14515ec             # bl FUN_014515ec(0x189), "ERASE ALL DATA", in de vraag van FORMAT
BL = lambda van, naar: 0xeb000000 | (naar - van - 8) >> 2 & 0xffffff
CODE = """
regel:                          @ r0 = 0x189
    movw r12, #0x{tekst_l:x}
    movt r12, #0x{tekst_h:x}
    mov r1, #0
    b kies
stap:
    movw r12, #0x{stap_l:x}
    movt r12, #0x{stap_h:x}
    mov r1, #4
kies:
    movw r2, #0x{stand_l:x}            @ starter van STIJL.BIN: 2 of 3 = goedgekeurd
    movt r2, #0x{stand_h:x}
    ldr r2, [r2]
    sub r2, r2, #2
    cmp r2, #1
    movwls r12, #0x{blok_l:x}
    movtls r12, #0x{blok_h:x}
    ldrls r12, [r12, r1]
    bx r12
"""

class Formaat(Part):
    wie, N = 'FORMAT behoudt de mod', 4 * 16
    def __init__(self, blok): super().__init__(); self.blok = blok
    def check(self, fw):
        fw.expect(STAP, STAP_OUD, 'FORMAT: stap in de tabel'); fw.expect(REGEL, BL(REGEL, TEKST), 'FORMAT: tweede regel van de vraag')
        for a, w in ((0x1444c34, 0xe3000189), (STAP_OUD, 0xe92d4810), (0x10ab4b0, BL(0x10ab4b0, 0x10ad53c)), (0x10ab4d0, BL(0x10ab4d0, 0x9618f4)), (0x10accf0, 0xe92d4800), (0x9416d8, fw.word(0x9416d8))): fw.expect(a, w, 'FORMAT')
    def allocate(self, alloc): self.a = alloc(self.N, 4)
    def write(self, L, asm, bl):
        d = lambda n, a: {n + '_l': a & 0xffff, n + '_h': a >> 16}
        c = asm(CODE.format(**d('tekst', TEKST), **d('stap', STAP_OUD), **d('blok', self.blok), **d('stand', P.STARTER + P.ST_STAND)), self.a); assert len(c) == self.N, len(c); L[self.a:self.a + self.N] = c
    def markers(self): return []
    def blob2_words(self): return [(STAP, STAP_OUD, self.a + 16, 0)]
    def module_words(self): return {0x41: [(REGEL, BL(REGEL, TEKST), BL(REGEL, self.a))]}

def bestanden():
    """Elk bestand dat onze code op de kaart gebruikt, moet in formaat/src/main.rs staan: anders zou FORMAT het wissen."""
    W = H + '../'; naam = lambda p: set(re.findall(r'pad\("([A-Z0-9.]+)"\)', open(p).read()))
    ons = naam(W + 'formaat/src/main.rs'); alle = set().union(*(naam(p) for m in ('crate/src', 'bv/src', 'ef/src', 'foto/src', 'stijl/keten/starter/src') for p in glob.glob(W + m + '/*.rs')))
    assert alle <= ons, f'FORMAT zou deze bestanden wissen, zet ze in formaat/src/main.rs: {sorted(alle - ons)}'

UIT = H + '../uit/doel-formaat/armv7r-none-eabi/release/xp1formaat'
def hang_aan(st):
    """Bouwt formaat/ voor het adres vlak achter STIJL.BIN en hangt het eraan. Geeft (adres, bytes)."""
    from elf import een as elf
    import geheugenkaart as GK
    bestanden(); a = st.basis + len(st.bestand); assert a % 64 == 0; W = os.path.abspath(H + '..'); doel = W + '/uit/doel-formaat'
    r = subprocess.run(['bash', '-c', 'cd "$1/formaat"; export FORMAAT_BASIS=$2 FFSYS_SOM=$4 CARGO_TARGET_DIR=$3 RUSTFLAGS="--remap-path-prefix=$1=."; nice cargo build -q --release --target armv7r-none-eabi --offline --features=$5',
                        'formaat', W, hex(a), doel, str(FFSYS_SOM), S.K_FORMAAT], capture_output=True, text=True); assert r.returncode == 0, r.stderr[-3000:]
    va, blob, sym = elf(UIT); assert va == a == sym['KOP'] and bytes(blob[8:12]) == b'XPFM', hex(va)
    blob = bytearray(blob); assert blob[12:16] == bytes(4); struct.pack_into('<I', blob, 12, GK.STIJL_EINDE)
    st.bestand = (st.bestand + bytes(blob)).ljust(-(-(len(st.bestand) + len(blob)) // 512) * 512, b'\0'); assert a + len(blob) <= GK.STIJL_EINDE
    # de kopie van alle bestanden moet tussen STIJL.BIN en STIJL_EINDE passen: elke KB in STIJL.BIN telt dus dubbel
    nodig = -(-len(st.bestand) // 512) * 512 + 65536 + 2 * 4608 + 5 * 512 + 512 + 0x4000 + 1024; vrij = GK.STIJL_EINDE - (st.basis + len(st.bestand)) - nodig; print('formaat: nog', vrij, 'bytes over voor RECIPES.TXT en groei (STIJL.BIN telt dubbel)')
    assert vrij >= 32768, f'FORMAT kan de mod niet meer in het geheugen houden: {vrij} bytes over, 32768 nodig'
    st.formaat = (a, len(blob), sym); return a, len(blob)

def staart(files):
    """Merk 'XPFK' en controlegetal achter ffboot.bin; telt mee in de lengte die de uitpakker kent (proef stub)."""
    assert zlib.crc32(files['ffsys.bin']) == FFSYS_SOM, hex(zlib.crc32(files['ffsys.bin']))
    b = bytearray(files['ffboot.bin']); b += bytes(-len(b) % 4) + b'XPFK'
    m = b.find(struct.pack('<I', 0x4e494843)) - 0x14; assert struct.unpack_from('<I', b, m)[0] == len(files['ffboot.bin']); struct.pack_into('<I', b, m, len(b) + 4)          # instelblok van de uitpakker: lengte van het hele bestand
    files['ffboot.bin'] = bytes(b) + struct.pack('<I', zlib.crc32(b))
