//! Het interne geheugen lezen, ENKEL LEZEN, met de leesfuncties van de firmware zelf. Dit is het enige bestand dat NAND-functies aanroept:
//!   0x93d1f8 openen, 0x93d338 sluiten, 0x933ad4 bladzijde lezen, 0x932e10 extra bytes lezen, 0x93dd70 aantal blokken, 0x93ddb4 bladzijden per blok.
//! Wissen (0x932cc0) en programmeren (0x932f68) komen in onze code niet voor; proef/statisch.py kijkt dat na op het gebouwde bestand.
//!
//! Botsen met de firmware: die opent en sluit het stuurblok rond elke bewerking, en vraagt vooraf ZONDER slot of het al open is. Zou zij dat vragen
//! terwijl wij het open hebben, dan sluiten wij het misschien midden in haar bewerking. Daarom gebeurt openen-lezen-sluiten in een ruk op de hoogste
//! voorrang van kern 0 (geen andere taak loopt dan; op kern 1 gebruikt geen enkele taak NAND), en enkel als het slot vrij is.
use crate::{fw, r32, st, ONG};
use core::ptr::{addr_of_mut, read_volatile, write_volatile};
const TAAK: u32 = 0x15;                        // bestandstaak: daarin lopen al onze stappen
const GEWOON: u32 = 10;                        // haar vaste voorrang
const VOOR: u32 = 1;
pub const BLAD: u32 = 2048;
pub const EXTRA: u32 = 16;                     // de firmware geeft per bladzijde 16 van de 64 extra bytes (0xfff46400-0f); de rest leest zij nergens
pub const PPB: u32 = 64;
const LIMIET: u32 = 50;                       // ms; een bladzijde duurt minder dan 1 ms. Kort, want zolang wij wachten loopt er niets anders op kern 0
const PER: u32 = 4;                            // bladzijden per ruk

/// Uitslag per bladzijde (in het infoblok op de kaart).
pub const LEEG: u8 = 1;                        // alles 0xff, ruw en gecorrigeerd
pub const HERSTELD: u8 = 2;                    // de foutcorrectie veranderde bits; `bits` = aantal (255 = 255 of meer)
pub const RUW: u8 = 4;                         // niet te herstellen: de RUWE inhoud staat in de kopie
pub const NIET: u8 = 8;                        // niet gelezen: de plaats is gevuld met de tekst NOT-READ
pub const EXTRAFOUT: u8 = 16;                  // extra bytes niet gelezen (gevuld met 0xee)

#[repr(C, align(64))]
pub struct Ruw(pub [u8; BLAD as usize]);
static mut KLAD: Ruw = Ruw([0; BLAD as usize]);
#[repr(C, align(64))]
struct Ext([u32; 16]);
static mut EXT: Ext = Ext([0; 16]);

unsafe fn vrij() -> bool { r32(0xa6_5c20) == 0 && r32(0x40a8_d1ec) == 0 && r32(0x40a8_d1f0) == 0 && r32(0x40a8_d1f4) == 0 && r32(0x40a8_d1f8) == 0 }
unsafe fn voorrang(v: u32) -> bool { let f: unsafe extern "C" fn(u32, u32) -> u32 = fw(0x96_c120); f(TAAK, v) == 0 }

/// Begint een ruk. 0 = open; anders een foutcode en alles is weer zoals het was.
unsafe fn begin() -> u32 {
    let zelf: unsafe extern "C" fn() -> u32 = fw(0x96_a0cc);
    if zelf() != TAAK { return 0xE0; }
    let mut keer = 0;
    loop {
        if !voorrang(VOOR) { return 0xE1; }
        if vrij() { break; }
        voorrang(GEWOON);                      // de firmware is zelf bezig: niets doen en later opnieuw
        st!(bezet = st!(bezet) + 1);
        keer += 1; if keer > 1000 { return 0xE2; }
        let slaap: unsafe extern "C" fn(u32) -> u32 = fw(0x96_bf50); slaap(10);
    }
    let vraag = [0u32, LIMIET];
    let open: unsafe extern "C" fn(*const u32) -> u32 = fw(0x93_d1f8);
    if open(vraag.as_ptr()) != 0 { voorrang(GEWOON); return 0xE3; }
    let blokken: unsafe extern "C" fn(u32) -> u32 = fw(0x93_dd70); let ppb: unsafe extern "C" fn(u32) -> u32 = fw(0x93_ddb4);
    if blokken(0) != 1024 || ppb(0) != PPB { eind(); return 0xE4; }
    0
}
unsafe fn eind() { let dicht: unsafe extern "C" fn() = fw(0x93_d338); dicht(); voorrang(GEWOON); }

/// Een bladzijde naar `doel` (buiten de cache). zonder = 1: foutcorrectie uit. Pollend, zoals de firmware haar instellingen leest.
unsafe fn lees(blad: u32, doel: u32, zonder: u32) -> u32 {
    let f: unsafe extern "C" fn(u32, u32, u32, u32, u32, u32) -> u32 = fw(0x93_3ad4);
    let mut keer = 0;
    loop { let r = f(blad, 1, doel, zonder, 0, LIMIET); keer += 1; if r == 0 || r == 10 || keer == 2 { return r; } }
}
unsafe fn vul(a: u32, n: u32, t: &[u8; 8]) { let mut i = 0; while i < n { write_volatile((a + i) as *mut u8, *t.get_unchecked(i as usize & 7)); i += 1; } }

/// Leest een heel blok: 64 x 2048 bytes naar `data`, 64 x 16 naar `extra`, en per bladzijde uitslag, code met en zonder
/// foutcorrectie en aantal bits naar `info` (4 x 64 bytes).
/// Alles buiten de cache. Geeft 0, of de code waarmee een ruk niet kon beginnen.
pub unsafe fn blok(nr: u32, data: u32, extra: u32, info: u32) -> u32 {
    let klad = addr_of_mut!(KLAD) as u32; crate::spoel(klad, klad + BLAD); let klad = klad | ONG;
    let mut p = 0;
    while p < PPB {
        let r = begin(); if r != 0 { return r; }
        let mut i = 0;
        while i < PER {
            let (blad, doel) = (nr * PPB + p + i, data + (p + i) * BLAD);
            let c = lees(blad, doel, 0); let q = lees(blad, klad, 1);
            let (mut leeg, mut bits) = (true, 0u32); let mut k = 0;
            while k < BLAD { let (a, b) = (r32(doel + k), r32(klad + k)); if b != !0 { leeg = false; } let mut x = a ^ b; while x != 0 { x &= x - 1; bits += 1; } k += 4; }
            let mut u = 0u8;
            if q != 0 && c != 0 { u |= NIET; vul(doel, BLAD, b"NOT-READ"); bits = 0; }
            else if c == 0 { if q != 0 { bits = 0; } else if bits != 0 { u |= HERSTELD; } else if leeg { u |= LEEG; } }
            else {                              // de foutcorrectie keurt af. Een lege bladzijde heeft geen geldige code en is dus gewoon leeg
                let mut k = 0; while k < BLAD { crate::w32(doel + k, r32(klad + k)); k += 4; }
                u |= if leeg { LEEG } else { RUW }; if leeg { bits = 0; }
            }
            let e = addr_of_mut!(EXT) as *mut u32; let naar = extra + (p + i) * EXTRA;
            let f: unsafe extern "C" fn(u32, *mut u32, u32, u32) -> u32 = fw(0x93_2e10);
            if f(blad, e, 0, LIMIET) == 0 { let mut k = 0; while k < 4 { crate::w32(naar + 4 * k, read_volatile(e.add(k as usize))); k += 1; } }
            else { u |= EXTRAFOUT; vul(naar, EXTRA, &[0xee; 8]); }
            let n = info + p + i;
            write_volatile(n as *mut u8, u); write_volatile((n + 64) as *mut u8, c as u8); write_volatile((n + 128) as *mut u8, q as u8); write_volatile((n + 192) as *mut u8, if bits > 255 { 255 } else { bits as u8 });
            i += 1;
        }
        eind(); p += PER;
    }
    0
}
