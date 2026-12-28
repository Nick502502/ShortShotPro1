//! Lezen van \SHOTPRO\RECEPTEN.BIN en lezen/schrijven van \SHOTPRO\LAATSTE.BIN met de bestandsfuncties van de firmware.
//! Niemand wacht: elke stap is een bericht aan bestandstaak 0x15 en de terugmelding zet de volgende stap in gang. De functies en de volgorde
//! zijn die van FUN_010cc490 (lezen) en FUN_010cc674 (schrijven); die twee laten de aanroeper wel wachten.
use crate::{b, fw, kopie, recept, st, Blok};
#[cfg(feature = "bewerk")] use crate::r32;
use crate::bestand::{afbreken, grootte, inlezen, openen, sluiten, wegschrijven, ONG};
use core::ptr::{addr_of, addr_of_mut};
#[cfg(feature = "bewerk")] use core::ptr::write_volatile;
// uitkomst receptbestand (STAND.kaart)
pub const GOED: u32 = 1;
const GEEN: u32 = 2;
const KAPOT: u32 = 3;
const LEESFOUT: u32 = 4;
const VERSIE: u32 = 5;
pub const LAATSTE_N: usize = 128;
static mut PAD1: [u8; 24] = crate::pad::pad("RECEPTEN.BIN");
static mut PAD2: [u8; 24] = crate::pad::pad("LAATSTE.BIN");
// Buffers waar de kaart zelf in schrijft of uit leest: 64 uitgelijnd en enkel via het adres zonder cache.
static mut LEESBUF: Blok<{ recept::BANKGROOTTE + 64 }> = Blok([0; recept::BANKGROOTTE + 64]);
#[no_mangle]
pub static mut LAATBUF: Blok<128> = Blok([0; 128]);
/// Wat er nu op de kaart staat (voor zover wij weten).
#[no_mangle]
pub static mut OPKAART: Blok<128> = Blok([0; 128]);
static mut MAAT: Blok<128> = Blok([0; 128]);
static mut HANDVAT: u32 = 0;
static mut LAATSTE_OK: u32 = 0;
static mut OOK_LAATSTE: bool = false;

#[cfg(feature = "bewerk")] static mut PAD3: [u8; 24] = crate::pad::pad("RECEPTEN.BAK");
/// 0 = gewoon bestand, 1 = de kopie wordt gelezen omdat het gewone ontbreekt of niet klopt
#[cfg(feature = "bewerk")] static mut KOPIE: u32 = 0;
/// De lijst komt uit de kopie, want het gewone bestand is stuk of weg. Dan is de kopie het enige goede bestand: bewaren begint bij het gewone.
#[cfg(feature = "bewerk")] static mut UIT_KOPIE: bool = false;
pub use crate::bestand::klaar;
/// Laat hoofdtaak 1 een ronde maken, anders ziet ze de uitkomst pas bij de volgende toets. Bericht 0x82b met waarde 0 stuurt de firmware zelf ook
/// na elke stap van het opstarten en in menu's (taak 3, FUN_00fa4614). Pas als de firmware haar eigen eerste ronde deed (loopt = 2, zie hoofdlus):
/// een vroegere 0x82b laat FUN_00ee6a5c 255 optellen bij een gebruiksteller die bij het uitzetten in NAND-bladzijde 0xe5c0 belandt.
/// Overslaan verliest niets: de uitkomst staat al klaar, en na de eerste ronde kijkt hoofdlus er zelf naar. Postfunctie uit sectie 4, nooit FUN_00f794c0.
pub unsafe fn wek() { if st!(loopt) != 2 { return; } let b = [0x82bu32, 0, 0, 0]; let f: unsafe extern "C" fn(*const u32) = fw(0x96_f7fc); f(b.as_ptr()); }
/// Start het lezen; `alles` = ook LAATSTE.BIN (enkel de eerste kaart na het aanzetten).
pub unsafe fn lezen(alles: bool) {
    st!(bezig = 1); OOK_LAATSTE = alles; LAATSTE_OK = 0; #[cfg(feature = "bewerk")] { KOPIE = 0; UIT_KOPIE = false; write_volatile(addr_of_mut!(LEEST), true); }
    openen(bank_open, addr_of_mut!(PAD1) as *mut u8, 0);
}
unsafe extern "C" fn bank_open(fout: u32, h: u32) {
    if fout != 0 { st!(kaart = if fout == 6 { GEEN } else { LEESFOUT }); return daarna(); }
    HANDVAT = h;
    if grootte(h, addr_of_mut!(MAAT) as usize) != recept::BANKGROOTTE as u32 { st!(kaart = KAPOT); return sluiten(bank_dicht, h); }
    inlezen(bank_in, h, recept::BANKGROOTTE as u32, addr_of!(LEESBUF) as usize);
}
unsafe extern "C" fn bank_in(fout: u32, n: u32) {
    if fout != 0 { st!(kaart = LEESFOUT); return afbreken(bank_dicht, HANDVAT); }
    let a = addr_of!(LEESBUF) as usize | ONG;
    st!(kaart = if n != recept::BANKGROOTTE as u32 { KAPOT } else { match recept::aantal(a) { Ok(0) if LEEG_KAPOT => KAPOT, Err(false) => KAPOT, Err(true) => VERSIE, Ok(_) => GOED } });
    #[cfg(not(feature = "bewerk"))] if st!(kaart) == GOED { kopie(addr_of_mut!(crate::KAARTBANK) as usize, a, recept::BANKGROOTTE); }
    sluiten(bank_dicht, HANDVAT);          // met bewerken: blijft in LEESBUF tot hoofdtaak 1 de lijst vervangt (overnemen): zo wisselt de bank nooit onder een open menu
}
unsafe extern "C" fn bank_dicht(_fout: u32, _x: u32) { daarna() }
/// De gelezen lijst laten gelden. Enkel in hoofdlus (geen menu open); LEESBUF is tot dan van ons, want zolang er iets te verwerken is, wordt er niets bewaard (wacht).
#[cfg(feature = "bewerk")]
pub unsafe fn overnemen() { kopie(addr_of_mut!(crate::KAARTBANK) as usize, addr_of!(LEESBUF) as usize | ONG, recept::BANKGROOTTE); }
/// Komt de lijst van de kaart nog? Dan staat er een lijst op het scherm die straks vervangen wordt: niet bewerken en zeker niet bewaren.
#[cfg(feature = "bewerk")]
pub unsafe fn wacht() -> bool { core::ptr::read_volatile(addr_of!(LEEST)) || st!(gelezen) != 0 || (st!(kaart_nieuw) != 0 && klaar()) }
#[cfg(feature = "bewerk")] static mut LEEST: bool = false;
/// Een lijst zonder recepten: met bewerken gewoon een lege lijst, anders een fout.
const LEEG_KAPOT: bool = cfg!(not(feature = "bewerk"));
unsafe fn daarna() {
    #[cfg(feature = "bewerk")] {
        // Stroomuitval tijdens het schrijven: dan klopt een van de twee bestanden. Ontbreekt of faalt het gewone, dan geldt de kopie.
        if KOPIE == 0 && matches!(st!(kaart), GEEN | KAPOT | LEESFOUT) { KOPIE = 1 + st!(kaart); return openen(bank_open, addr_of_mut!(PAD3) as *mut u8, 0); }
        if KOPIE > 1 { UIT_KOPIE = st!(kaart) == GOED; if !UIT_KOPIE { st!(kaart = KOPIE - 1); } KOPIE = 1; }
    }
    if OOK_LAATSTE { OOK_LAATSTE = false; openen(laatste_open, addr_of_mut!(PAD2) as *mut u8, 0); } else { af() }
}
unsafe fn af() { st!(gelezen = 1); #[cfg(feature = "bewerk")] { write_volatile(addr_of_mut!(LEEST), false); } st!(bezig = 0); wek(); }
unsafe extern "C" fn laatste_open(fout: u32, h: u32) {
    if fout != 0 { return af(); }
    HANDVAT = h;
    if grootte(h, addr_of_mut!(MAAT) as usize) != LAATSTE_N as u32 { return sluiten(laatste_dicht, h); }
    inlezen(laatste_in, h, LAATSTE_N as u32, addr_of!(LAATBUF) as usize);
}
unsafe extern "C" fn laatste_in(fout: u32, n: u32) {
    if fout != 0 { return afbreken(laatste_dicht, HANDVAT); }
    if n == LAATSTE_N as u32 { kopie(addr_of_mut!(OPKAART) as usize, addr_of!(LAATBUF) as usize | ONG, LAATSTE_N); LAATSTE_OK = 1; }
    sluiten(laatste_dicht, HANDVAT);
}
unsafe extern "C" fn laatste_dicht(_fout: u32, _x: u32) { af() }
/// Adres van de gelezen LAATSTE.BIN, 0 = er is er geen.
pub unsafe fn laatste() -> usize { if LAATSTE_OK != 0 { addr_of!(OPKAART) as usize } else { 0 } }

/// Schrijft de huidige keuze weg als die anders is dan wat er op de kaart staat. Nooit gekozen en geen bestand: niets schrijven.
pub unsafe fn vastleggen() {
    let d = addr_of_mut!(LAATBUF) as usize | ONG;
    crate::momentopname(d);
    if crate::gelijk(d, addr_of!(OPKAART) as usize, LAATSTE_N) { return; }
    #[cfg(feature = "ruisuit")] let ruis = b(d + 54) | b(addr_of!(OPKAART) as usize + 54) != 0;
    #[cfg(not(feature = "ruisuit"))] let ruis = false;
    #[cfg(feature = "films")] let ruis = ruis || { let mut i = 55; let mut x = 0; while i < 60 { x |= b(d + i) | b(addr_of!(OPKAART) as usize + i); i += 1; } x != 0 };
    if b(d + 5) == 0 && b(addr_of!(OPKAART) as usize + 5) == 0 && !ruis { return; }
    st!(bezig = 1); st!(schrijffout = 0);
    openen(uit_open, addr_of_mut!(PAD2) as *mut u8, 1);
}
unsafe extern "C" fn uit_open(fout: u32, h: u32) {
    if fout != 0 { st!(schrijffout = fout); st!(bezig = 0); return; }
    HANDVAT = h;
    wegschrijven(uit_weg, h, LAATSTE_N as u32, addr_of!(LAATBUF) as usize);
}
unsafe extern "C" fn uit_weg(fout: u32, _n: u32) {
    if fout != 0 { st!(schrijffout = fout); afbreken(uit_dicht, HANDVAT) } else { sluiten(uit_dicht, HANDVAT) }
}
unsafe extern "C" fn uit_dicht(fout: u32, _x: u32) {
    if fout != 0 && st!(schrijffout) == 0 { st!(schrijffout = fout); }
    if st!(schrijffout) == 0 { kopie(addr_of_mut!(OPKAART) as usize, addr_of!(LAATBUF) as usize | ONG, LAATSTE_N); st!(geschreven = st!(geschreven).wrapping_add(1)); }
    st!(bezig = 0);
    #[cfg(feature = "macroknop")] wek();          // de keuze van de MACRO-toets kan nog wachten (knop.rs)
    #[cfg(not(feature = "macroknop"))] if st!(controleer) != 0 { wek(); }                          // intussen iets anders gekozen: meteen opnieuw nakijken
}

// ---------- lijst bewaren (kenmerk bewerk) ----------
// Enkel het blad roept dit aan (blad.rs), dus deze code staat bij het blad in STIJL.BIN (link-ver.ld); de tellers en buffers blijven op de vaste plaats.
/// Eerst de kopie schrijven en teruglezen, dan pas het gewone bestand. Op elk moment is minstens een van de twee een volledige, geldige lijst:
/// valt de stroom uit bij de kopie, dan staat de oude lijst er nog; bij het gewone bestand is de kopie al goed. Mislukt de kopie, dan blijft het gewone bestand onaangeroerd.
#[cfg(feature = "bewerk")]
static mut DEEL: u32 = 0;               // 0 kopie schrijven, 1 kopie nalezen, 2 gewoon bestand schrijven, 3 dat nalezen (met UIT_KOPIE eerst het gewone, dan de kopie)
#[cfg(feature = "bewerk")]
static mut GOEDGEKEURD: bool = false;
#[cfg(feature = "bewerk")]
static mut VERWACHT: u32 = 0;           // controlesom van de lijst die op de kaart moet komen
#[cfg(feature = "bewerk")]
#[link_section = ".text.blad_bewaren"] #[inline(never)]
pub unsafe fn bank_schrijven(bank: usize) {
    st!(bezig = 1); st!(schrijffout = 0); DEEL = 0; VERWACHT = r32(bank + 8);
    kopie(addr_of_mut!(LEESBUF) as usize | ONG, bank, recept::BANKGROOTTE);
    deel();
}
#[cfg(feature = "bewerk")]
#[link_section = ".text.blad_bewaren"]
unsafe fn deel() {
    GOEDGEKEURD = false;
    let pad = if (DEEL < 2) != UIT_KOPIE { addr_of_mut!(PAD3) as *mut u8 } else { addr_of_mut!(PAD1) as *mut u8 };
    openen(b_open, pad, 1 - (DEEL & 1));
}
#[cfg(feature = "bewerk")]
#[link_section = ".text.blad_bewaren"]
unsafe extern "C" fn b_open(fout: u32, h: u32) {
    if fout != 0 { return b_einde(fout); }
    HANDVAT = h; let buf = addr_of!(LEESBUF) as usize;
    if DEEL & 1 == 0 { wegschrijven(b_klaar, h, recept::BANKGROOTTE as u32, buf); }
    else { let mut i = 0; while i < recept::BANKGROOTTE { write_volatile(((buf | ONG) + i) as *mut u32, 0); i += 64; } inlezen(b_klaar, h, recept::BANKGROOTTE as u32, buf); }
}
#[cfg(feature = "bewerk")]
#[link_section = ".text.blad_bewaren"]
unsafe extern "C" fn b_klaar(fout: u32, n: u32) {
    if fout != 0 { st!(schrijffout = fout); return afbreken(b_dicht, HANDVAT); }
    GOEDGEKEURD = DEEL & 1 == 0 || (n == recept::BANKGROOTTE as u32 && r32(addr_of!(LEESBUF) as usize + 8 | ONG) == VERWACHT && recept::aantal(addr_of!(LEESBUF) as usize | ONG).is_ok());
    sluiten(b_dicht, HANDVAT);
}
#[cfg(feature = "bewerk")]
#[link_section = ".text.blad_bewaren"]
unsafe extern "C" fn b_dicht(fout: u32, _x: u32) {
    if fout != 0 || !GOEDGEKEURD { return b_einde(if fout != 0 { fout } else if st!(schrijffout) != 0 { st!(schrijffout) } else { 99 }); }
    DEEL += 1; if DEEL < 4 { deel() } else { st!(kaart = GOED); UIT_KOPIE = false; b_einde(0) }
}
#[cfg(feature = "bewerk")]
#[link_section = ".text.blad_bewaren"]
unsafe fn b_einde(fout: u32) { st!(schrijffout = fout); crate::blad::MISLUKT = fout != 0; st!(bezig = 0); wek(); }
