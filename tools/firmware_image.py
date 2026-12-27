#!/usr/bin/env python3
"""Turns your own copy of the official X-Pro 1 firmware 3.82 (FPUPDATE.DAT) into the two images the build reads.

Usage: firmware_image.py FPUPDATE.DAT OUTDIR
Writes OUTDIR/inverted.bin (the update file with its bits inverted, as the camera sees it) and OUTDIR/stock-image.bin (memory of the camera
after the loader has unpacked everything). Both contain Fujifilm's firmware: do not share them. This repository contains no firmware.
"""
import hashlib, os, struct, sys

SHA256 = '709e26f6dd77e922660010628fb20937b269be871b188b8810eb2cb4d5d33236'          # official 3.82, 38,274,200 bytes
IMAGE_SIZE = 0x16a0000
SHIFT = 0x25c                                                                        # the update file has a 0x25c byte header in front of the flash contents
# name, address in RAM, offset in flash, packed, size in RAM, sha256 of the unpacked section
SECTIONS = [
    ('loader', 0x0, 0x40000, False, 0x40000, 'ff31ef67c7b024a33ea3757cbff3d9564618c9660a90bbbbfecffaf6a31f24a7'),
    ('section-table', 0x770000, 0xe0000, False, 0x400, '4ba2d8b9656570b73e0cb0b7b488088cb6f0a8e611de104454ba4f50df098429'),
    ('section-0', 0x40000, 0x80000, False, 0xd7a0, 'bfdb29ecd090878289db26944cddfc2d7bf6ea832dd16e41e032213693e08e0a'),
    ('section-1', 0xd0000, 0xa0000, False, 0xd760, '14cea1290e2e69c60e052df0c52d9af7b26be4e203e091c7ebc002d057e80290'),
    ('section-2', 0x130000, 0xc80000, False, 0x215a54, 'cf5e91f4a28f0c716742dc4ae1e9ddc408e1b3db14ad871ec25e2f8e6c798779'),
    ('section-3', 0x510000, 0x1540000, False, 0x81134, '87f3e8794e1613e78cefa24dea5dc2cb22a8c855bcae689ed1b15ea1bb604984'),
    ('section-4', 0x774000, 0x100000, True, 0x2549c0, 'be5e61a562270c12e9c90fc98ea1ec2c262d7da3f5c40504c15a4eb512964c19'),
    ('section-5', 0xe0ec80, 0x240000, True, 0x3dbb00, '76d474a607a1a6c95bb69b7f82a6d7d8599dedd2a7b7de6d17f1cfe5fe5844a8'),
    ('section-6', 0x1420000, 0x460000, False, 0x280000, 'ae1f3fde820ecbee0787f994b2ad8b1812c9988f9bc697d5d619e2144b0dd1a8')]
BSS = [('section-4', 0x9c89c0, 3615680), ('section-5', 0x11ea780, 2276160)]          # zeroed by the loader; name, address, size


def unpack(flash, at):
    """Packed section: header of five words (size, packed size with header, blocks, block size, 4), then runs. A control byte below 0x80 is a count
    of plain bytes; otherwise two bytes hold a distance (11 bits) and a length (4 bits) to repeat from what was already written."""
    size, packed = struct.unpack_from('<2I', flash, at)
    src, end, out = at + 20, at + packed, bytearray()
    while len(out) < size and src < end:
        c = flash[src]
        if c < 0x80:
            out += flash[src + 1:src + 1 + c]
            src += 1 + c
            continue
        pair = c << 8 | flash[src + 1]
        src += 2
        back, count = pair >> 4 & 0x7ff, pair & 15
        if not 0 < back <= len(out): sys.exit(f'packed section at {at:#x} is damaged')
        chunk = out[len(out) - back:][:count]
        out += (chunk * (count // len(chunk) + 1))[:count]
    if len(out) != size: sys.exit(f'packed section at {at:#x}: {len(out)} bytes instead of {size}')
    return bytes(out)


def images(dat):
    if hashlib.sha256(dat).hexdigest() != SHA256:
        sys.exit('This is not the official X-Pro 1 firmware 3.82 (wrong SHA-256). Nothing was built.')
    inverted = dat.translate(bytes(b ^ 0xff for b in range(256)))
    ram = bytearray(IMAGE_SIZE)
    for name, address, offset, packed, size, digest in SECTIONS:
        at = offset + SHIFT
        data = unpack(inverted, at) if packed else inverted[at:at + size]
        if len(data) != size or hashlib.sha256(data).hexdigest() != digest: sys.exit(f'{name}: unexpected contents')
        ram[address:address + size] = data
    return inverted, bytes(ram)


if __name__ == '__main__':
    if len(sys.argv) != 3: sys.exit(__doc__)
    inverted, ram = images(open(sys.argv[1], 'rb').read())
    os.makedirs(sys.argv[2], exist_ok=True)
    for name, data in (('inverted.bin', inverted), ('stock-image.bin', ram)):
        with open(os.path.join(sys.argv[2], name), 'wb') as f: f.write(data)
    print('firmware 3.82 recognised')
