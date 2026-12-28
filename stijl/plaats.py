#!/usr/bin/env python3
"""plaats.py UIT.json : waar komen code en gegevens van STIJL.BIN, en hoeveel mag het zijn? Begin en grens = STIJL en STIJL_EINDE in gedeeld/plaatsen.rs, de rest staat in keten/instellingen.json.
UIT: {"eigen_code": {basis, maximum}, "data": {basis, maximum}}, gelezen door py/bouwdata.py en pipeline.py (omgevingsvariabele INSTELLINGEN)."""
import json, os, sys
H = os.path.dirname(os.path.abspath(__file__)) + '/'
I = json.load(open(H + 'keten/instellingen.json')); sys.path.insert(0, H + '../gedeeld/py'); import plaatsen as P
sys.path.insert(0, H + '../onze'); import schakelaars as S
code, data = I['eigen_code'], I['data']
if S.OPNAME or S.SNEL_SOM or S.SNEL_GEHEUGEN: code['maximum'], data['basis'] = I['opname']['maximum'], I['opname']['basis']          # nieuw opnamescherm (K3): 4 KB meer code (zonder K3 ook nodig met de versnellingen)
assert int(code['basis'], 0) == P.STIJL; data['maximum'] = hex(P.STIJL_EINDE - int(data['basis'], 0)); json.dump(dict(eigen_code=code, data=data), open(sys.argv[1], 'w'), indent=1)
