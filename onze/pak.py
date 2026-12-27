"""De gewone lader inpakken voor ffboot.bin (deflate zonder kop, zoals de uitpakker op de kaart het leest). Zo klein mogelijk: de boot-ROM leest hoogstens 65.535 bytes.
Uitgepakt is het resultaat altijd byte voor byte dezelfde lader; enkel de verpakking verschilt. PAK=0 ./bouw.sh: inpakken zoals tot V4.4 ronde 2 (zlib, stand 9), dus ffboot.bin byte-gelijk aan toen.
7z zoekt langer naar de kortste vorm (ongeveer 5 KB kleiner dan zlib). Is 7z er niet, dan de beste stand van zlib: iets groter, verder gelijk."""
import os, shutil, struct, subprocess, zlib
AAN = os.environ.get('PAK', '1') != '0'
ZEVEN = ['7z', 'a', '-tgzip', '-mx=9', '-mfb=200', '-mpass=7', '-mmt=1', '-si', '-so', 'lader']          # een draad: elke bouw geeft dezelfde bytes


def _zlib(b, geheugen):
    c = zlib.compressobj(9, zlib.DEFLATED, -15, geheugen); return c.compress(b) + c.flush()


def _gzip_inhoud(g):
    """Kop (met naam en tijd) en staart van een .gz-bestand eraf."""
    assert g[:3] == b'\x1f\x8b\x08', 'geen gzip van 7z'
    v, p = g[3], 10
    if v & 4: p += 2 + struct.unpack_from('<H', g, p)[0]
    for bit in (8, 16):
        if v & bit: p = g.index(b'\0', p) + 1
    return g[p + (2 if v & 2 else 0):-8]


def pak(b):
    if shutil.which('7z'): uit = _gzip_inhoud(subprocess.run(ZEVEN, input=b, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, check=True).stdout)
    else: print('LET OP: 7z niet gevonden, ingepakt met zlib (ffboot.bin wordt groter)'); uit = min((_zlib(b, g) for g in range(1, 10)), key=len)
    d = zlib.decompressobj(-15); assert d.decompress(uit) + d.flush() == b and d.eof and not d.unused_data, 'inpakken mislukt'
    return uit
