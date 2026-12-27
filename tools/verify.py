#!/usr/bin/env python3
"""Compares the cards in a folder with the cards that were tested in the emulator (tools/expected.json).

Usage: verify.py CARDS [NAME ...]      also works on a memory card: verify.py --card MOUNTPOINT NAME
Exit code 0: every file is identical. 3: the camera code is identical, only packed by another version of 7-Zip. 1: different, do not use.
"""
import hashlib, json, os, struct, sys, zlib

sha = lambda b: hashlib.sha256(b).hexdigest()


def loader(b):
    m = b.find(struct.pack('<I', 0x4e494843)) - 0x14
    if m < 0: return None
    _, off, n, size, crc = struct.unpack_from('<5I', b, m)
    try: data = zlib.decompress(b[off:off + n], -15)
    except zlib.error: return None
    return (sha(data), sha(b[:m] + b[m + 0x14:off])) if len(data) == size and zlib.crc32(data) == crc else None


def main(args):
    one = args[:1] == ['--card']
    if one: args = args[1:]
    if not args or one and len(args) != 2: sys.exit(__doc__)
    expected = json.load(open(os.path.dirname(os.path.abspath(__file__)) + '/expected.json'))
    folder, names = args[0], args[1:] or list(expected['cards'])
    worst = 0
    for name in names:
        if name not in expected['cards']: sys.exit(f"unknown card {name}; choose from {', '.join(expected['cards'])}")
        card, verdict = expected['cards'][name], 0
        for f, h in card['files'].items():
            p = os.path.join(folder, *([] if one else [name]), *f.split('/'))
            if not os.path.isfile(p): print(f'  MISSING    {name}/{f}'); verdict = 1; continue
            data = open(p, 'rb').read()
            if sha(data) == h: print(f'  identical  {name}/{f}')
            elif f == 'ffboot.bin' and (l := loader(data)) and l == (card['loader'], card['stub']) and len(data) < 65535: print(f'  same code  {name}/{f} (packed differently, {len(data)} bytes)'); verdict = verdict or 3
            else: print(f'  DIFFERENT  {name}/{f}'); verdict = 1
        print(f"{name}: " + {0: 'IDENTICAL to the tested card', 3: 'SAME CODE as the tested card', 1: 'NOT the tested card. Do not use it in a camera'}[verdict])
        worst = 1 if 1 in (worst, verdict) else max(worst, verdict)
    return worst


if __name__ == '__main__': sys.exit(main(sys.argv[1:]))
