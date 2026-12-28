"""Herstel van een fout in de gewone firmware 3.82: zelden loopt de camera vast bij half indrukken; enkel de batterij eruit helpt dan.
De schermpuls (FUN_00887b60) werkt haar boekhouding bij terwijl een belangrijker onderbreking ertussen mag komen. Vraagt de sensorpuls net dan een vaste schermpuls aan
(FUN_00887888), dan wordt die aanvraag gewist en komt het vervolg van het scherpstellen nooit. Twee plaatsen, allebei ter plaatse herschikt: geen extra geheugen, geen sprong naar eigen code.
1 afmelden     "blijf" lezen, de lijn uitzetten en het handvat wissen gaan samen, met onderbrekingen uit (zoals de andere tak van dezelfde functie, 0x887be0, het zelf al doet)
2 "blijf" = 0  na het wissen kijken of er intussen toch een aanvraag in de lijst kwam; zo ja, "blijf" weer op 1
Schakelaar HALF_HERSTEL, standaard uit: de kaart is dan byte-gelijk aan die zonder dit bestand. 
De HDMI-variant van de schermpuls (0x887da4, lijn 40, eigen handvat 0xa43594, zelfde lijst en zelfde "blijf") heeft dezelfde fout op dezelfde twee plaatsen en krijgt dezelfde 16 woorden.
Schakelaar HALF_HERSTEL_HDMI, werkt enkel samen met HALF_HERSTEL=1; uit: byte-gelijk aan de kaart met enkel HALF_HERSTEL."""
import os
AAN = os.environ.get('HALF_HERSTEL', '0') == '1'
AAN_HDMI = AAN and os.environ.get('HALF_HERSTEL_HDMI', '0') == '1'
WOORDEN = [   # (adres, stock, nieuw); r3 = 0xa43590, r0 = handvat, r8 = 0xa43590 (gezet op 0x887c98)
    (0x887bb4, 0xe593300c, 0xf10c0080),   # cpsid i
    (0x887bb8, 0xe3530000, 0xe593300c),   # ldr r3, [r3, #0xc]        "blijf"
    (0x887bbc, 0x1a000031, 0xe3530000),   # cmp r3, #0
    (0x887bc0, 0xebfc6df1, 0x0bfc6df1),   # bleq 0x7a338c             lijn uit; r0 = 0 als het lukt
    (0x887bc8, 0x1a00002e, 0x03033590),   # movweq r3, #0x3590        (0x887bc4 blijft cmp r0, #0; zonder afmelding is r0 het handvat, dus niet 0)
    (0x887bcc, 0xe3033590, 0x034030a4),   # movteq r3, #0xa4
    (0x887bd0, 0xe34030a4, 0x05830000),   # streq r0, [r3]            handvat = 0
    (0x887bd8, 0xe5836000, 0xf1080080),   # cpsie i                   (0x887bd4 blijft mov r6, #0; 0x887bdc blijft b 0x887c8c)
    (0x887d54, 0xe3033590, 0xe3a02000),   # mov r2, #0
    (0x887d58, 0xe34030a4, 0xe588200c),   # str r2, [r8, #0xc]        "blijf" = 0
    (0x887d5c, 0xe3a02000, 0xe5982014),   # ldr r2, [r8, #0x14]       eerste vaste aanvraag
    (0x887d60, 0xe583200c, 0xe3520000),   # cmp r2, #0
    (0x887d64, 0xea00000a, 0x0a00000a),   # beq 0x887d94              klaar
    (0x887d68, 0xe3033590, 0xe3a02001),   # mov r2, #1                (ook doel van 0x887d48 en 0x887d50, zoals in stock)
    (0x887d6c, 0xe34030a4, 0xe588200c),   # str r2, [r8, #0xc]        "blijf" = 1
    (0x887d70, 0xe3a02001, 0xea000007)]   # b 0x887d94                (0x887d74 en 0x887d78 worden niet meer bereikt)
def _hdmi():
    """dezelfde code staat 0x244 (eerste plaats) en 0x240 (tweede plaats) verder; enkel de sprongafstanden en de plaats van het handvat ([r3, #4]) zijn anders"""
    for a, oud, nieuw in WOORDEN:
        d = 0x244 if a < 0x887c00 else 0x240
        if a in (0x887bbc, 0x887bc8): oud -= 1                               # bne 0x887ec8: de sprong is hier een woord korter
        if a == 0x887bc0: oud, nieuw = oud - d // 4, nieuw - d // 4          # bl(eq) 0x7a338c van 0x244 verder
        if a == 0x887bd0: nieuw |= 4                                         # streq r0, [r3, #4]
        if a == 0x887bd8: oud |= 4                                           # str r6, [r3, #4]
        yield a + d, oud, nieuw
WOORDEN_HDMI = list(_hdmi())
BUREN = ((0x887bac, 0xe3033590), (0x887bb0, 0xe34030a4), (0x887bc4, 0xe3500000), (0x887bd4, 0xe3a06000), (0x887bdc, 0xea00002a), (0x887c98, 0xe3038590), (0x887c9c, 0xe34080a4))
BUREN_HDMI = tuple((a + (0x244 if a < 0x887c00 else 0x240), w - (a == 0x887bdc)) for a, w in BUREN)          # 0x887e20 springt naar 0x887ecc, ook een woord korter
try: from classic_chrome.engine.card import Part
except ImportError: Part = object        # de proeven lezen enkel WOORDEN


class HalfHerstel(Part):
    wie, woorden, buren = 'half-herstel', WOORDEN, BUREN
    def check(self, fw):
        for a, oud, _ in self.woorden: fw.expect(a, oud, 'schermpuls')
        for a, oud in self.buren: fw.expect(a, oud, 'schermpuls, buurwoord')
    def markers(self): return list(self.woorden)
class HalfHerstelHdmi(HalfHerstel): wie, woorden, buren = 'half-herstel-hdmi', WOORDEN_HDMI, BUREN_HDMI
