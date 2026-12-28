"""Kleine lezer voor de ELF-bestanden van onze eigen Rust-code (32 bits ARM, vast gelinkt)."""
import struct


def lees(pad, merken=None):
    """-> ([(adres, bytes)] per geladen stuk, met nullen achteraan zoals in het geheugen; {naam: adres}). merken: lijst waar {adres, 'a' of 'd'} in komt: vanaf daar opdrachten of gegevens"""
    d = open(pad, 'rb').read(); assert d[:4] == b'\x7fELF' and struct.unpack_from('<H', d, 18)[0] == 40, pad
    phoff, shoff = struct.unpack_from('<II', d, 28); phn, shn = struct.unpack_from('<H', d, 44)[0], struct.unpack_from('<H', d, 48)[0]
    seg = [(p[2], d[p[1]:p[1] + p[4]] + bytes(p[5] - p[4])) for p in (struct.unpack_from('<8I', d, phoff + 32 * i) for i in range(phn)) if p[0] == 1]
    S = [struct.unpack_from('<10I', d, shoff + 40 * i) for i in range(shn)]; sym = {}
    assert not any(s[1] in (4, 9) for s in S), 'relocaties in ' + pad
    for s in S:
        if s[1] == 2:
            st = S[s[6]][4]
            for k in range(s[4], s[4] + s[5], 16):
                n, v = struct.unpack_from('<II', d, k); naam = d[st + n:d.index(b'\0', st + n)].decode(); sym[naam] = v
                if merken is not None and naam[:2] in ('$a', '$d'): merken.append((v, naam[1]))
    return seg, sym


def een(pad):
    """Een enkel stuk: (adres, bytearray, namen)."""
    ((va, b),), sym = lees(pad); return va, bytearray(b), sym
