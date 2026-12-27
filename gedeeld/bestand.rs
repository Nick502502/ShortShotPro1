//! Bestanden op de kaart met de functies van de firmware (3.82), voor de receptencode, de verhoudingen en de effecten. Niemand wacht: elke stap is een bericht aan
//! bestandstaak 0x15 en haar terugmelding zet de volgende stap in gang. Functies en volgorde zijn die van FUN_010cc490 (lezen) en FUN_010cc674 (schrijven).
use core::ptr::{read_volatile, write_volatile};
pub type Klaar = unsafe extern "C" fn(u32, u32);          // (foutcode, bestand of aantal bytes)
/// Zelfde geheugen zonder cache: buffers waar de kaart zelf in schrijft of uit leest, gaan enkel langs hier.
pub const ONG: usize = 0x4000_0000;
unsafe fn fw<T: Copy>(a: usize) -> T { core::mem::transmute_copy(&a) }
/// stand: 0 = lezen, 1 = schrijven. De eerste letter van het pad is de stationsletter van de gekoppelde kaart.
pub unsafe fn openen(cb: Klaar, pad: *mut u8, stand: u32) {
    let l: unsafe extern "C" fn() -> u8 = fw(0x96_4c8c); write_volatile(pad, l());
    let f: unsafe extern "C" fn(Klaar, *mut u8, u32) -> u32 = fw(0x96_29fc); f(cb, pad, stand);
}
/// Lengte van een open bestand; maat = 128 bytes werkruimte, op 64 uitgelijnd.
pub unsafe fn grootte(h: u32, maat: usize) -> u32 { let f: unsafe extern "C" fn(u32, usize) = fw(0x96_197c); write_volatile((maat + 0x34) as *mut u32, 0); f(h, maat); read_volatile((maat + 0x34) as *const u32) }
pub unsafe fn inlezen(cb: Klaar, h: u32, n: u32, buf: usize) { let f: unsafe extern "C" fn(Klaar, u32, u32, usize) = fw(0x96_2798); f(cb, h, n, buf | ONG); }
pub unsafe fn wegschrijven(cb: Klaar, h: u32, n: u32, buf: usize) { let f: unsafe extern "C" fn(Klaar, u32, u32, usize) = fw(0x96_25a8); f(cb, h, n, buf | ONG); }
pub unsafe fn sluiten(cb: Klaar, h: u32) { let f: unsafe extern "C" fn(Klaar, u32, u32, u32) = fw(0x96_23d0); f(cb, h, 0, 0); }
pub unsafe fn afbreken(cb: Klaar, h: u32) { let f: unsafe extern "C" fn(Klaar, u32) = fw(0x96_1ff0); f(cb, h); }
/// Is er een kaart die nu mag gebruikt worden?
pub unsafe fn klaar() -> bool { let f: unsafe extern "C" fn(u32) -> u32 = fw(0x96_2f60); f(0) == 0 }
/// Laat hoofdtaak 1 een ronde maken; pas als de firmware haar eigen eerste ronde deed, anders kijkt onze hoofdlus er vanzelf naar.
/// (De receptencode heeft haar eigen wek(): die weet het via STAND.loopt.)
#[allow(dead_code)] pub unsafe fn wek() {
    if read_volatile(0xee_7164 as *const u8) == 0xff { return }
    let b = [0x82bu32, 0, 0, 0]; let f: unsafe extern "C" fn(*const u32) = fw(0x96_f7fc); f(b.as_ptr());
}
