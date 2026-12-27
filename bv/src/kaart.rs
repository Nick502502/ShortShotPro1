//! \SHOTPRO\VERHOUD.BIN: onze stand onthouden. 32 bytes: 'XPRV', versie 1, stand, 5 x 0, controlegetal over de eerste 28 bytes.
//! Niemand wacht: elke stap is een bericht aan bestandstaak 0x15 (gedeeld/bestand.rs).
use crate::{r32, st, w32};
use crate::bestand::{afbreken, grootte, inlezen, openen, sluiten, wegschrijven, wek, ONG};
use core::ptr::addr_of_mut;
const N: u32 = 32;
#[repr(C, align(64))]
struct Blok([u8; 64]);
#[repr(C, align(64))]
struct Maat([u8; 128]);
static mut PAD: [u8; 24] = crate::pad::pad("VERHOUD.BIN");
static mut BUF: Blok = Blok([0; 64]);
static mut MAAT: Maat = Maat([0; 128]);
static mut HANDVAT: u32 = 0;
static mut OPKAART: u32 = 0;             // stand die op de kaart staat (0 = geen bruikbaar bestand of stock)
static mut GEPROBEERD: u32 = 0xff;       // stand waarvan het wegschrijven mislukte: niet blijven proberen
static mut SCHRIJF: u32 = 0;
unsafe fn pad() -> *mut u8 { addr_of_mut!(PAD) as *mut u8 }
unsafe fn maat() -> usize { addr_of_mut!(MAAT) as usize }
pub use crate::bestand::klaar as vrij;
unsafe fn buf() -> usize { addr_of_mut!(BUF) as usize | ONG }
unsafe fn som() -> u32 {
    let (mut c, mut i) = (!0u32, 0);
    while i < N as usize - 4 { c ^= r32(buf() + i); let mut k = 0; while k < 32 { c = if c & 1 != 0 { c >> 1 ^ 0xedb8_8320 } else { c >> 1 }; k += 1; } i += 4; }
    !c
}

pub unsafe fn lezen() { st!(loopt = 1); OPKAART = 0; GEPROBEERD = 0xff; openen(in_open, pad(), 0); }
unsafe extern "C" fn in_open(fout: u32, h: u32) {
    if fout != 0 { st!(fout = fout); return klaar(); }
    HANDVAT = h;
    if grootte(h, maat()) != N { return sluiten(in_dicht, h); }
    inlezen(in_in, h, N, buf());
}
unsafe extern "C" fn in_in(fout: u32, n: u32) {
    if fout != 0 { st!(fout = fout); return afbreken(in_dicht, HANDVAT); }
    if n == N && r32(buf()) == 0x5652_5058 && r32(buf() + 4) == 1 && r32(buf() + 28) == som() && r32(buf() + 8) <= 2 { OPKAART = r32(buf() + 8); }
    sluiten(in_dicht, HANDVAT);
}
unsafe extern "C" fn in_dicht(_: u32, _: u32) { klaar() }
unsafe fn klaar() { st!(loopt = 2); wek(); }
pub unsafe fn gelezen() -> u32 { OPKAART }

/// Schrijft de stand weg als ze anders is dan op de kaart. Nooit gekozen en geen bestand: niets schrijven.
pub unsafe fn vastleggen(s: u32) {
    if s == OPKAART || s == GEPROBEERD { return }
    let b = buf(); let mut i = 0; while i < N as usize { w32(b + i, 0); i += 4; }
    w32(b, 0x5652_5058); w32(b + 4, 1); w32(b + 8, s); let c = som(); w32(b + 28, c);
    SCHRIJF = s; GEPROBEERD = s; st!(fout = 0); st!(loopt = 4);
    openen(uit_open, pad(), 1);
}
unsafe extern "C" fn uit_open(fout: u32, h: u32) {
    if fout != 0 { st!(fout = fout); st!(loopt = 3); return wek(); }        // een ander deel kan op ons wachten
    HANDVAT = h;
    wegschrijven(uit_weg, h, N, buf());
}
unsafe extern "C" fn uit_weg(fout: u32, _: u32) { if fout != 0 { st!(fout = fout); afbreken(uit_dicht, HANDVAT) } else { sluiten(uit_dicht, HANDVAT) } }
unsafe extern "C" fn uit_dicht(fout: u32, _: u32) {
    if fout != 0 && st!(fout) == 0 { st!(fout = fout); }
    if st!(fout) == 0 { OPKAART = SCHRIJF; GEPROBEERD = 0xff; st!(geschreven = st!(geschreven) + 1); }
    st!(loopt = 3); wek();
}
