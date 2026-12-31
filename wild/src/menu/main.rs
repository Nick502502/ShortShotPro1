//! MENU van 5.0.wild: tabbladen, rijen, keuzelijsten, pijlen en kop, volledig in eigen code. Vervangt FUN_0145c360..0145cd58 en FUN_01472a1c..014835a0.
//! De tabellen met rijen, waarden en plaatsen en de code die de stand van de camera leest blijven van de firmware.
//! Kleuren staan hier meteen goed (donkere stijl van 4.6); er is geen verbetering achteraf op grond van de oproeper meer nodig.
#![no_std]
#![no_main]
#![allow(clippy::missing_safety_doc)]
use core::ptr::{read_volatile, write_volatile};
#[panic_handler] fn paniek(_: &core::panic::PanicInfo) -> ! { loop {} }
mod tabel; mod blad; mod lijst; mod overgang; mod q; mod scherm; mod uitleg; mod voet; mod zes;
#[inline(always)] pub unsafe fn r32(a: u32) -> u32 { read_volatile(a as *const u32) }
#[inline(always)] pub unsafe fn r8(a: u32) -> u32 { read_volatile(a as *const u8) as u32 }
#[inline(always)] pub unsafe fn r16(a: u32) -> u32 { read_volatile(a as *const u16) as u32 }
#[inline(always)] pub unsafe fn w32(a: u32, v: u32) { write_volatile(a as *mut u32, v) }
#[macro_export] macro_rules! fw { ($a:expr; $($t:ty),* => $r:ty) => { core::mem::transmute::<usize, unsafe extern "C" fn($($t),*) -> $r>($a) } }

// ---------- stand ----------
/// d(x) = woord uit de momentopname van de instellingen (0x128b054 + ..), voluit geschreven adressen
pub unsafe fn stand(o: u32) -> u32 { r32(r32(0x9d_5978) + o) }

// ---------- tekenen: de basis van de schermmodule ----------
pub unsafe fn laag(n: u32) { fw!(0x143_2574; u32 => ())(n) }
/// onthoudt de laag en zet ze op het einde terug
pub struct Laag(u32);
impl Laag { pub unsafe fn nu() -> Laag { Laag(r32(0x12a_f19c)) } }
impl Drop for Laag { fn drop(&mut self) { unsafe { laag(self.0) } } }
/// kleur en dekking van de voorgrond, dan van de rand
pub unsafe fn stijl(k: u32, d: u32, rk: u32, rd: u32) { fw!(0x145_b270; u32, u32, u32, u32 => ())(k, d, rk, rd) }
pub unsafe fn kleur(k: u32) { stijl(k, 0xff, 0, 0) }
pub const MIDDEN: i32 = -20;
pub const ICN: u32 = 0xff00_0000;
/// tekst of pictogram op kolom x (20 punten), rij y (24 punten)
pub unsafe fn cel(x: i32, y: i32, n: u32) { fw!(0x143_3604; i32, i32, u32 => ())(x, y, n) }
pub unsafe fn cel_basis(x: i32, y: i32, n: u32) { fw!(0x143_3480; i32, i32, u32, u32 => ())(x, y, n, 0) }
/// links op x0 (of rechts tegen 580 als x0 = MIDDEN) in een rij van twee cellen hoog; h = 1: midden in het vak
pub unsafe fn regel(x0: i32, x1: i32, y: i32, h: u32, n: u32) { fw!(0x143_324c; i32, i32, i32, i32, u32, u32, u32 => ())(x0, x1, y, y + 1, h, 2, n) }
pub unsafe fn strek(x0: i32, x1: i32, y: i32, hoog: i32, n: u32) { fw!(0x143_2ec4; i32, i32, i32, i32, u32 => ())(x0, y, x1 - x0 + 1, hoog, n) }
pub unsafe fn vlak(x0: i32, y0: i32, x1: i32, y1: i32, l: u32, k: u32, d: u32) { fw!(0x143_27ec; i32, i32, i32, i32, u32, u32, u32 => ())(x0, y0, x1, y1, l, k, d) }
pub unsafe fn balk(x0: i32, x1: i32, y: i32) { fw!(0x145_b120; i32, i32, i32, u32, u32, u32 => ())(x0, x1, y, 0, 0, 0) }
pub unsafe fn achter(aan: bool) { if aan { fw!(0x143_232c; => ())() } else { fw!(0x143_234c; => ())() } }
pub unsafe fn bewaar() { fw!(0x143_2284; => ())() }
pub unsafe fn terug() { fw!(0x143_2274; => ())() }
pub unsafe fn voorgrond(k: u32) { fw!(0x143_24e0; u32 => ())(k) }
/// gekozen schermkleur (0 of 1)
pub unsafe fn schermkleur() -> u32 { fw!(0x145_0bf4; u32 => u32)(0) }
pub unsafe fn thema(n: u32) -> u32 { r32(0x142_c448 + (n + schermkleur() * 10) * 4) }
pub unsafe fn breedte(n: u32) -> i32 { fw!(0x145_53e0; u32 => u32)(n) as i8 as i32 }
pub unsafe fn grijs(t: u32, blad: u32, rij: u32, plaats: u32, wat: u32) -> bool { fw!(0x147_2dac; u32, u32, u32, u32, u32 => u32)(t, blad, rij, plaats, wat) != 0 }
pub unsafe fn rood(t: u32, blad: u32, rij: u32) -> bool { fw!(0x147_283c; u32, u32, u32 => u32)(t, blad, rij) == 1 }
/// merkje van 1 bij 2 cellen bij de keuze die nu geldt: licht onder de balk, anders donker
pub unsafe fn merk(x: i32, y: i32, gekozen: bool, l: u32) { let k = if gekozen { 105 } else { let t = thema(8); if t == 111 { 19 } else { t } }; vlak(x, y, x, y + 1, l, k, 0xff); }
pub const fn in_(t: u32, m: u32) -> bool { t < 32 && m >> t & 1 != 0 }
