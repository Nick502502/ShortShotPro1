#!/usr/bin/env python3
"""Which firmware took this photo? Usage: python3 photo_version.py PHOTO.JPG [...]      Reads the EXIF data of a JPG or RAF, changes nothing."""
import re, sys


def look(path):
    data = open(path, 'rb').read(4 << 20)
    if b'X-Pro1' not in data: return 'NOT A PHOTO FROM AN X-PRO 1, or the EXIF data is gone (use the original file, not one sent through a chat app)'
    found = sorted({v.decode() for v in re.findall(rb'X-Pro1\s+Ver(\d\.\d\d)', data)})
    if len(found) != 1: return 'NO VERSION FOUND (is this the original file from the camera?)'
    return {'3.82': 'Ver3.82: the normal firmware', '3.89': 'Ver3.89: one of our cards was running'}.get(found[0], f'Ver{found[0]}: ANOTHER FIRMWARE. Stop, our cards do not fit')


if __name__ == '__main__':
    if len(sys.argv) < 2: sys.exit(__doc__)
    for p in sys.argv[1:]: print(f'{p}: {look(p)}')
