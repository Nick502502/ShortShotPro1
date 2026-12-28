//! \\SHOTPRO\\EFFECT.BIN: onze stand onthouden. 32 bytes: XPRE, versie 1, halation, korrel, dan de meting van de laatste bewerking (ms, rijen, klokregister), controlegetal over de eerste 28 bytes.
//! Niemand wacht: elke stap is een bericht aan bestandstaak 0x15 (gedeeld/bestand.rs).
use crate::{r32, st, w32};
use crate::bestand::{afbreken, grootte, inlezen, openen, sluiten, wegschrijven, wek, ONG};
use core::ptr::addr_of_mut;
const N: u32 = 32;
/// Woorden die bepalen of er iets te schrijven is; met foto/ telt ook het aantal bewerkingen in haar lijst mee.
#[cfg(not(feature = "foto"))]
const W: usize = 5;
#[cfg(feature = "foto")]
const W: usize = 6;
#[cfg(feature = "foto")]
const LANG: u32 = 288;                    // met de lijst van foto/ erachter; een oudere kaart kent enkel 32 bytes en ziet dan "geen bestand" (alles Off)
#[cfg(feature = "foto")]
unsafe fn lengte() -> u32 { if st!(blok) != 0 { LANG } else { N } }
#[cfg(feature = "foto")]
unsafe fn past(n: u32) -> bool { n == N || (n == LANG && st!(blok) != 0) }
#[cfg(not(feature = "foto"))]
unsafe fn lengte() -> u32 { N }
#[cfg(not(feature = "foto"))]
unsafe fn past(n: u32) -> bool { n == N }
#[repr(C, align(64))]
struct Blok([u8; 64]);
#[repr(C, align(64))]
struct Maat([u8; 128]);
static mut PAD: [u8; 24] = crate::pad::pad("EFFECT.BIN");
static mut BUF: Blok = Blok([0; 64]);
static mut MAAT: Maat = Maat([0; 128]);
static mut HANDVAT: u32 = 0;
static mut OPKAART: [u32; W] = [0; W];    // wat er op de kaart staat (alles 0 = geen bruikbaar bestand)
static mut GEPROBEERD: [u32; W] = NOOIT; // stand waarvan het wegschrijven mislukte: niet blijven proberen
static mut SCHRIJF: [u32; W] = [0; W];
const NOOIT: [u32; W] = [0xff; W];
unsafe fn pad() -> *mut u8 { addr_of_mut!(PAD) as *mut u8 }
unsafe fn maat() -> usize { addr_of_mut!(MAAT) as usize }
pub use crate::bestand::klaar as vrij;
unsafe fn buf() -> usize {
    #[cfg(feature = "foto")]
    if st!(blok) != 0 { return r32(st!(blok) as usize + 0x20) as usize | ONG }
    addr_of_mut!(BUF) as usize | ONG
}
unsafe fn som() -> u32 {
    let (mut c, mut i) = (!0u32, 0);
    while i < N as usize - 4 { c ^= r32(buf() + i); let mut k = 0; while k < 32 { c = if c & 1 != 0 { c >> 1 ^ 0xedb8_8320 } else { c >> 1 }; k += 1; } i += 4; }
    !c
}

pub unsafe fn lezen() { st!(loopt = 1); OPKAART = [0; W]; GEPROBEERD = NOOIT; openen(in_open, pad(), 0); }
unsafe extern "C" fn in_open(fout: u32, h: u32) {
    if fout != 0 { st!(fout = fout); return klaar(); }
    HANDVAT = h;
    let n = grootte(h, maat()); if !past(n) { return sluiten(in_dicht, h); }
    inlezen(in_in, h, n, buf());
}
unsafe extern "C" fn in_in(fout: u32, n: u32) {
    if fout != 0 { st!(fout = fout); return afbreken(in_dicht, HANDVAT); }
    if past(n) && r32(buf()) == 0x4552_5058 && r32(buf() + 4) == 1 && r32(buf() + 28) == som() && r32(buf() + 8) <= 2 && r32(buf() + 12) <= 2 { let mut i = 0; while i < 5 { if let Some(d) = (*addr_of_mut!(OPKAART)).get_mut(i) { *d = r32(buf() + 8 + 4 * i); } i += 1; } 
        #[cfg(feature = "foto")]
        { OPKAART[5] = if st!(blok) != 0 && n == LANG { r32(buf() + 36) } else { 0 }; }
    }
    sluiten(in_dicht, HANDVAT);
}
unsafe extern "C" fn in_dicht(_: u32, _: u32) { klaar() }
unsafe fn klaar() { st!(loopt = 2); wek(); }
#[cfg(not(feature = "foto"))]
pub unsafe fn gelezen() -> Option<(u32, u32)> { if OPKAART[0] | OPKAART[1] == 0 { None } else { Some((OPKAART[0], OPKAART[1])) } }
/// Bit 31 van het klokwoord = "Effects on photos"; in oude bestanden is dat 0 = Off.
#[cfg(feature = "foto")]
pub unsafe fn gelezen() -> Option<(u32, u32, u32)> { let f = OPKAART[4] >> 31; if OPKAART[0] | OPKAART[1] | f == 0 { None } else { Some((OPKAART[0], OPKAART[1], f)) } }

/// Bit 30 van datzelfde woord = peaking in wit; in oude bestanden is dat 0 = rood.
#[cfg(feature = "peak")]
pub unsafe fn wit() -> u32 { OPKAART[4] >> 30 & 1 }

/// Bit 31 van het woord met de duur (ms) = 4:3-preview aan; een duur wordt nooit zo lang, dus in oude bestanden is dat 0 = Off.
#[cfg(feature = "preview")]
pub unsafe fn preview() -> u32 { OPKAART[2] >> 31 }

/// Bit 30 van datzelfde woord = livebeeld in zwart-wit; in oude bestanden is dat 0 = Off.
#[cfg(feature = "zwartwit")]
pub unsafe fn zwartwit() -> u32 { OPKAART[2] >> 30 & 1 }

/// Schrijft de stand weg als ze anders is dan op de kaart. Nooit gekozen en geen bestand: niets schrijven.
pub unsafe fn vastleggen(halation: u32, korrel: u32, ms: u32, rijen: u32, klok: u32) {
    // de meting gaat mee als er gerekend is; anders blijft de vorige staan
    let s = if rijen != 0 { [halation, korrel, ms, rijen, klok] } else { [halation, korrel, OPKAART[2], OPKAART[3], OPKAART[4]] };
    #[cfg(feature = "peak")]
    let s = [s[0], s[1], s[2], s[3], s[4] & 0x3fff_ffff | st!(wit) << 30];
    #[cfg(feature = "preview")]
    let s = [s[0], s[1], s[2] & 0x7fff_ffff | st!(preview) << 31, s[3], s[4]];
    #[cfg(feature = "zwartwit")]
    let s = [s[0], s[1], s[2] & 0xbfff_ffff | st!(zwartwit) << 30, s[3], s[4]];
    #[cfg(feature = "foto")]
    let s = [s[0], s[1], s[2], s[3], s[4] & 0x7fff_ffff | st!(foto) << 31, if st!(blok) != 0 { r32(buf() + 36) } else { 0 }];
    if s == OPKAART || s == GEPROBEERD { return }
    let b = buf(); let mut i = 0; while i < N as usize { w32(b + i, 0); i += 4; }
    w32(b, 0x4552_5058); w32(b + 4, 1); i = 0; while i < 5 { if let Some(v) = s.get(i) { w32(b + 8 + 4 * i, *v); } i += 1; } let c = som(); w32(b + 28, c);
    SCHRIJF = s; GEPROBEERD = s; st!(fout = 0); st!(loopt = 4);
    openen(uit_open, pad(), 1);
}
unsafe extern "C" fn uit_open(fout: u32, h: u32) {
    if fout != 0 { st!(fout = fout); st!(loopt = 3); return wek(); }        // een ander deel kan op ons wachten
    HANDVAT = h;
    wegschrijven(uit_weg, h, lengte(), buf());
}
unsafe extern "C" fn uit_weg(fout: u32, _: u32) { if fout != 0 { st!(fout = fout); afbreken(uit_dicht, HANDVAT) } else { sluiten(uit_dicht, HANDVAT) } }
unsafe extern "C" fn uit_dicht(fout: u32, _: u32) {
    if fout != 0 && st!(fout) == 0 { st!(fout = fout); }
    if st!(fout) == 0 { OPKAART = SCHRIJF; GEPROBEERD = NOOIT; st!(geschreven = st!(geschreven) + 1); }
    st!(loopt = 3); wek();
}
