#!/usr/bin/env python3
"""Adds the recipe "Reggie's Portra" to the list, read from your checkout of rjcalow's project (re/classic_chrome/config/film_sims.py).
It is not part of this repository because its values were taken from there. Usage: reggies_portra.py CHECKOUT RECIPES.TXT OUT.TXT"""
import sys

checkout, source, target = sys.argv[1:4]
sys.dont_write_bytecode = True
sys.path.insert(0, checkout + '/re')
from classic_chrome.config.film_sims import MENU_RECIPES

r = MENU_RECIPES['reggie_portra']
number = lambda v: f'{v:+d}' if v else '0'
block = f"""[Reggie's Portra]
film = {r.base.replace('_', ' ')}
dr = {r.dr.lower()}
wb = {r.wb.lower()}
wb red = {number(r.red)}
wb blue = {number(r.blue)}
color = {number(r.color)}
sharpness = {number(r.sharp)}
highlight = {number(r.hi)}
shadow = {number(r.lo)}
noise reduction = {number(r.nr)}

"""
text = open(source, encoding='utf-8').read()
before = '[Chrome Street]\n'
if text.count(before) != 1: sys.exit(f'{source}: place for the recipe not found')
open(target, 'w', encoding='utf-8').write(text.replace(before, block + before))
