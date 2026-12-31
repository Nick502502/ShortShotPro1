#!/usr/bin/env python3
"""Compares the files on your SD card with the ones you built. Usage: check_card.py build/card /path/to/card      Changes nothing."""
import os, sys

if len(sys.argv) != 3: sys.exit(__doc__)
built, card = sys.argv[1:]; bad = 0
names = sorted(os.path.relpath(os.path.join(d, f), built) for d, _, fs in os.walk(built) for f in fs)
if not names: sys.exit(f'{built}: nothing here. Build the card first')
for n in names:
    p = os.path.join(card, n); ok = os.path.isfile(p) and open(p, 'rb').read() == open(os.path.join(built, n), 'rb').read(); bad += not ok
    print(f"  {'good     ' if ok else 'DIFFERENT' if os.path.isfile(p) else 'MISSING  '}  {n}")
for f in os.listdir(card):
    if f.upper() == 'FPUPDATE.DAT': bad += 1; print('  FPUPDATE.DAT is on this card. REMOVE IT before you put the card in a camera')
print('DO NOT USE THIS CARD YET' if bad else 'THE CARD IS GOOD'); sys.exit(bool(bad))
