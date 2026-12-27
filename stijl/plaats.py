#!/usr/bin/env python3
"""plaats.py UIT.json : waar komen code en gegevens van STIJL.BIN, en hoeveel mag het zijn? Grens = STIJL_EINDE in onze/geheugenkaart.py, de rest staat in keten/instellingen.json.
UIT: {"eigen_code": {basis, maximum}, "data": {basis, maximum}}, gelezen door py/bouwdata.py en pipeline.py (omgevingsvariabele INSTELLINGEN)."""
import json, os, re, sys
H = os.path.dirname(os.path.abspath(__file__)) + '/'
I = json.load(open(H + 'keten/instellingen.json')); einde = int(re.search(r'(?m)^STIJL_EINDE = (0x[0-9a-f]+)', open(H + '../onze/geheugenkaart.py').read())[1], 16)
code, data = I['eigen_code'], I['data']
if os.environ.get('OPNAME', '1') != '0' or (os.environ.get('SNEL_SOM', '1'), os.environ.get('SNEL_GEHEUGEN', '0')) != ('0', '0'): code['maximum'], data['basis'] = I['opname']['maximum'], I['opname']['basis']          # nieuw opnamescherm (K3): 4 KB meer code (zonder K3 ook nodig met de versnellingen)
data['maximum'] = hex(einde - int(data['basis'], 0)); json.dump(dict(eigen_code=code, data=data), open(sys.argv[1], 'w'), indent=1)
