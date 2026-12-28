"""Alle schakelaars van de bouw: DE ENIGE PLAATS waar ze gelezen worden, met hun beginstand, wat ze van elkaar nodig hebben, en wat eruit volgt (kenmerken van de Rust-delen, plaats van de menutabellen).
Python: import schakelaars as S; S.PEAK_ROOD (True/False, afhankelijkheden al verrekend). Shell: eval "$(python3 -I onze/schakelaars.py)". Wat elke schakelaar doet: README.md.
Een onbekende waarde (MACRO_KNOP=uit) stopt de bouw; vroeger lazen de delen ze elk op hun eigen manier: het ene nam alles behalve 0 als aan, het andere enkel 1."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)) + '/../gedeeld/py'); import plaatsen as P
class Fout(SystemExit): pass
E = os.environ
def ja(naam, begin='1'):
    v = E.get(naam, begin)
    if v not in ('0', '1'): raise Fout(f'SCHAKELAAR: {naam}={v}: enkel 0 of 1')
    return v == '1'
def keus(naam, begin, mag):
    v = E.get(naam, begin)
    if v not in mag: raise Fout(f'SCHAKELAAR: {naam}={v}: enkel {", ".join(mag)}')
    return v

# delen van de kaart
FN_RECEPTEN, MACRO_KNOP, RUIS_UIT = ja('FN_RECEPTEN'), ja('MACRO_KNOP'), ja('RUIS_UIT')
RECEPT_BEWERK = ja('RECEPT_BEWERK')
RECEPT_C = ja('RECEPT_C') and RECEPT_BEWERK
FILMS_EXTRA = ja('FILMS_EXTRA') and RUIS_UIT and RECEPT_BEWERK          # hangt aan de haak van RUIS_UIT en aan het receptenblad in STIJL.BIN
EFFECT_FOTO = ja('EFFECT_FOTO')
RECEPT_EFFECT = ja('RECEPT_EFFECT') and EFFECT_FOTO and RECEPT_BEWERK          # de velden bestaan pas met recepten bewerken
EFFECT_KERNEN = int(keus('EFFECT_KERNEN', '1', ('1', '2')))
PEAK_ROOD = ja('PEAK_ROOD') and EFFECT_FOTO          # het rekenwerk hangt aan het blok foto/
PREVIEW_43 = ja('PREVIEW_43') and PEAK_ROOD          # de rij hangt achter die van de peaking
ZWARTWIT = ja('ZWARTWIT') and FILMS_EXTRA and PREVIEW_43          # View in black & white: de haken van de films en de rijen van peaking en preview
HALF_HERSTEL, EV_IN_M, ZOEKER_MF, LENS_KAAL, FORMAT_HOUDT = ja('HALF_HERSTEL'), ja('EV_IN_M'), ja('ZOEKER_MF'), ja('LENS_KAAL'), ja('FORMAT_HOUDT')
# menustijl
OPNAME = ja('OPNAME'); PUNTEN = keus('PUNTEN', '1', ('0', '1', 'kaal')); GROEPEN = E.get('GROEPEN')          # GROEPEN: niet gezet = stijl/iconen/schakelaars.json
# versnellingen; SNEL=0 zet ze samen uit. SNEL_GEHEUGEN staat uit (besluit van de maker, 27/12)
_s = '1' if ja('SNEL') else '0'
SNEL_SOM, SNEL_HIST, SNEL_KORREL, SNEL_KLEIN, SNEL_GEHEUGEN = ja('SNEL_SOM', _s), ja('SNEL_HIST', _s), ja('SNEL_KORREL', _s), ja('SNEL_KLEIN', _s), ja('SNEL_GEHEUGEN', '0')
MAPNAAM = keus('MAPNAAM', 'SHOTPRO', ('SHOTPRO',))          # map op de kaart

# wat eruit volgt
INFO_GAP = P.MENUTAB + (0x828 if PREVIEW_43 else 0x820 if PEAK_ROOD else 0x800)          # plaats van de tabel met vakmaten (cc_menu.py); peak.py en preview.py zetten er rijen voor, crate/src/scherm.rs schrijft erin
lijst = lambda *q: ','.join(n for n, aan in q if aan)
K_RECEPT = lijst(('samen', True), ('fnknop', FN_RECEPTEN), ('macroknop', MACRO_KNOP), ('ruisuit', RUIS_UIT))                                    # crate/, recepten op de samengevoegde kaart
K_BEWERK = lijst(('samen', True), ('bewerk', True), ('fnknop', FN_RECEPTEN), ('voorc', RECEPT_C), ('snelsom', SNEL_SOM), ('macroknop', MACRO_KNOP), ('ruisuit', RUIS_UIT), ('films', FILMS_EXTRA), ('zwartwit', ZWARTWIT))
K_BV = lijst(('preview', PREVIEW_43))
K_EF = lijst(('foto', EFFECT_FOTO), ('peak', PEAK_ROOD), ('preview', PREVIEW_43), ('zwartwit', ZWARTWIT))
K_FOTO = lijst(('recept', RECEPT_EFFECT), ('snelkorrel', SNEL_KORREL), ('peak', PEAK_ROOD))
K_FORMAAT = lijst(('snelsom', SNEL_SOM))
K_STARTER = lijst(('snelsom', SNEL_SOM), ('snelgeheugen', SNEL_GEHEUGEN))
WEG = {'RODE_VRAAG', 'FW_KEUR', 'PAK', 'FONT_WACHT', 'HALF_HERSTEL_HDMI'}          # bestonden tot V4.5, sindsdien altijd aan
if (oud := sorted(WEG & set(E))): raise Fout(f'SCHAKELAAR: {", ".join(oud)} bestaat niet meer (V4.6): dat deel is altijd aan')

if __name__ == '__main__':
    for n in ('RECEPT_BEWERK',): print(f'{n}={int(globals()[n])}')
    for n in ('K_RECEPT', 'K_BEWERK', 'K_BV', 'K_EF', 'MAPNAAM'): print(f"{n}='{globals()[n]}'")
    print(f'INFO_GAP={INFO_GAP}')
