"""Snelknop: Fn op SELECT CUSTOM SETTING opent onze lijst RECIPES. Vier woorden; de receptencode (kenmerk fnknop)
tekent er de titelbalk bij, want de camera kent ons rijnummer niet, en past bij het openen de rij onder de cursor toe in plaats van de laatste CUSTOM.
Fn stuurt "open menu 1, ingang 0x26" (0xe97ed0 en 0xe986a0, de enige twee afzenders). FUN_00f205f8 zoekt dan in het opnamemenu het punt 0x16
(CUSTOM 1-7) en opent dat; hier zoekt het ons punt. Het menu, Q en BASIC openen CUSTOM 1-7 langs een andere weg en blijven gelijk.
De bewaarde Fn-keuze blijft de code van stock zelf (4 bits per knop, alle 16 al in gebruik): zonder onze kaart opent Fn gewoon CUSTOM 1-7."""
from classic_chrome.engine.card import Part
from classic_chrome.features import cc_menu as CM


class FnKnop(Part):
    wie = 'fn-recepten'
    ZOEK = (0xf20c1c, 0xf2142c)                      # cmp r3, #0x16: staat de cursor al goed, en in de lus
    AFZENDERS = (0xe97ed0, 0xe986a0)                 # bl FUN_00f10df0(1, 0x26), enkel gekeurd
    NAAM, NAAM_OUD = 0x1429e9c, 0xb7                 # tekst van deze keuze in de lijst Fn BUTTON
    TOEPASSEN = 0xf251bc                             # bl FUN_00f24ecc(laatst gekozen CUSTOM), enkel op deze weg
    def __init__(self, rec): self.rec = rec
    def check(self, fw):
        fw.expect(0x1449140, self.rec._bl_word(0x1449140, 0x14812ac), 'Fn: lijst tekenen (scherm.rs, kop)')
        for a in self.ZOEK: fw.expect(a, 0xe3530016, 'Fn: punt 0x16 zoeken')
        for a in self.AFZENDERS: fw.expect(a, self.rec._bl_word(a, 0xf10df0), 'Fn: menu openen')
        fw.expect(self.TOEPASSEN, self.rec._bl_word(self.TOEPASSEN, 0xf24ecc), 'Fn: laatste CUSTOM toepassen')
        fw.expect(self.NAAM, self.NAAM_OUD, 'Fn: naam van de keuze')
        assert CM.ITEM < 256
    def blob2_words(self):
        t = self.TOEPASSEN
        return [(a, 0xe3530016, 0xe3530000 | CM.ITEM, 0) for a in self.ZOEK] + [(t, self.rec._bl_word(t, 0xf24ecc), self.rec.bl(t, self.rec.sym['a_fn_open']), 0)]
    def module_words(self): return {0x41: [(self.NAAM, self.NAAM_OUD, self.rec.sym['NAMEN'] + 24 * 66)]}       # RECIPES, dezelfde tekst als het menupunt
