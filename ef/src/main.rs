//! Halation en korrel op een gekozen foto: enkel bij RAW CONVERSION (weergave), nooit bij een opname. X-Pro 1, firmware 3.82.
//!. Een eigen smaakkeuze: geen meting van echte film of van Fujifilms Grain Effect.
//! De conversie loopt als processlijst 0x3a in een eigen taak. Vlak voor stap 0x29 staat het volle beeld klaar (YCbCr 4:2:2) en zijn thumbnail, voorbeeld
//! en JPEG nog niet gemaakt; daar rekenen wij, in dezelfde taak, op lage prioriteit, langs het venster zonder cache dat Fujifilms eigen vullus ook gebruikt.
#![no_std]
#![no_main]
#[cfg(not(feature = "foto"))]
use core::ptr::addr_of_mut;
use core::ptr::{read_volatile, write_volatile};
#[cfg(not(feature = "foto"))] #[macro_use] #[path = "../../gedeeld/klok.rs"] mod klok;
#[path = "../../gedeeld/anderen.rs"]
mod anderen;
#[path = "../../gedeeld/plaatsen.rs"] #[allow(dead_code)] mod plaatsen;
#[path = "../../gedeeld/pad.rs"] mod pad;
#[path = "../../gedeeld/bestand.rs"]
mod bestand;
mod kaart;
#[cfg(not(feature = "foto"))]
mod kern;                                                            // met het kenmerk foto rekent het blok foto/ in STIJL.BIN, ook bij RAW CONVERSION: scheelt hier ruim 2 KB
mod menu;
#[cfg(not(feature = "foto"))]
core::arch::global_asm!(".equ AANTAL, 2", include_str!("../../gedeeld/roep.s"), include_str!("hooks.s"), options(raw));
#[cfg(feature = "foto")]
#[cfg(not(feature = "peak"))]
core::arch::global_asm!(".equ AANTAL, 3", include_str!("../../gedeeld/roep.s"), include_str!("hooks.s"), include_str!("hooks-foto.s"), options(raw));
#[cfg(all(feature = "peak", not(feature = "preview")))]          // rode peaking: twee rijen en drie ingangen meer
core::arch::global_asm!(".equ AANTAL, 5", include_str!("../../gedeeld/roep.s"), include_str!("hooks.s"), include_str!("hooks-foto.s"), include_str!("hooks-peak.s"), options(raw));

#[cfg(feature = "preview")]          // nog een rij: altijd een 4:3-preview
core::arch::global_asm!(".equ AANTAL, 6", include_str!("../../gedeeld/roep.s"), include_str!("hooks.s"), include_str!("hooks-foto.s"), include_str!("hooks-peak.s"), options(raw));

/// Statusblok op 0xd000; van buiten af te lezen.
#[repr(C, align(64))]
pub struct Stand {
    pub magic: [u8; 4],
    pub versie: u32,
    pub halation: u32,       // +08 0 uit, 1 zwak, 2 sterk
    pub korrel: u32,         // +0c idem
    pub loopt: u32,          // +10 bestand: 0 nog niet gelezen, 1 bezig met lezen, 2 gelezen, 3 verwerkt, 4 bezig met schrijven
    pub fout: u32,           // +14 laatste foutcode van de kaart
    pub geschreven: u32,     // +18 aantal keer dat het bestand goed weggeschreven is
    pub kaart_nieuw: u32,    // +1c er is een kaart gekoppeld die nog niet gelezen is
    pub hersteld: u32,       // +20 1 = stand kwam terug van de kaart
    pub keren: u32,          // +24 aantal bewerkte foto's
    pub ms: u32,             // +28 duur van de laatste bewerking in ms (tikken van 10 ms)
    pub rijen: u32,          // +2c afgewerkte rijen van de laatste bewerking
    pub geweigerd: u32,      // +30 waarom de laatste keer niets gedaan werd: 1 maat of adres, 2 geen SIMD, 3 al bezig
    pub klok: u32,           // +34 klokregister van kern 0 tijdens de laatste bewerking
    pub bezig: u32,          // +38 er wordt gerekend
    pub gestopt: u32,        // +3c 1 = schakelaar ging uit tijdens het rekenen
    #[cfg(feature = "foto")]
    pub foto: u32,           // +40 "Effects on photos": 1 = Halation en Grain ook op een gewone foto
    #[cfg(feature = "foto")]
    pub blok: u32,           // +44 tabel van het blok foto/ in STIJL.BIN, 0 zolang dat bestand niet goedgekeurd is
    #[cfg(feature = "peak")]
    pub wit: u32,            // +48 kleur van de peaking: 0 = rood (begin), 1 = wit (zoals 3.82)
    #[cfg(feature = "preview")]
    pub preview: u32,        // +4c altijd een 4:3-preview op het scherm (0 = uit, begin); bv/ leest dit (gedeeld/anderen.rs)
    #[cfg(feature = "zwartwit")]
    pub zwartwit: u32,       // +50 livebeeld in zwart-wit (0 = uit, begin); crate/src/film.rs leest dit (gedeeld/anderen.rs)
}
#[no_mangle]
#[link_section = ".mod_stand"]
pub static mut STAND: Stand = Stand { magic: *b"XP3E", versie: 1, halation: 0, korrel: 0, loopt: 0, fout: 0, geschreven: 0, kaart_nieuw: 0, hersteld: 0, keren: 0, ms: 0, rijen: 0, geweigerd: 0, klok: 0, bezig: 0, gestopt: 0,
    #[cfg(feature = "foto")] foto: 0, #[cfg(feature = "foto")] blok: 0, #[cfg(feature = "peak")] wit: 0, #[cfg(feature = "preview")] preview: 0, #[cfg(feature = "zwartwit")] zwartwit: 0 };
const _: () = { use core::mem::offset_of as o; use plaatsen::*; assert!(o!(Stand, halation) == EF_HALATION && o!(Stand, korrel) == EF_KORREL && o!(Stand, loopt) == EF_LOOPT && o!(Stand, keren) == EF_KEREN && o!(Stand, ms) == EF_MS && o!(Stand, rijen) == EF_RIJEN
    && o!(Stand, geweigerd) == EF_GEWEIGERD && o!(Stand, klok) == EF_KLOK && o!(Stand, bezig) == EF_BEZIG && o!(Stand, gestopt) == EF_GESTOPT); };
#[cfg(feature = "foto")] const _: () = assert!(core::mem::offset_of!(Stand, foto) == plaatsen::EF_FOTO && core::mem::offset_of!(Stand, blok) == plaatsen::EF_BLOK);          // blok: ook hooks-peak.s
#[cfg(feature = "peak")] const _: () = assert!(core::mem::offset_of!(Stand, wit) == plaatsen::EF_WIT);
#[cfg(feature = "preview")] const _: () = assert!(core::mem::offset_of!(Stand, preview) == plaatsen::EF_PREVIEW);
#[cfg(feature = "zwartwit")] const _: () = assert!(core::mem::offset_of!(Stand, zwartwit) == plaatsen::EF_ZWARTWIT);
/// Adres van dat blok, ingevuld door onze/effecten.py (0 = kaart zonder menustijl: dan blijven foto's altijd zoals ze zijn).
#[cfg(feature = "foto")]
#[no_mangle]
pub static mut FOTO_BLOK: u32 = 0;
/// Aanroep langs de tabel van het blok; 0 zolang het er niet is. plaats: 0x10 begin, 0x14 reken, 0x18 toets, 0x1c oog.
#[cfg(feature = "foto")]
#[no_mangle]
pub unsafe extern "C" fn via(a: u32, b: u32, plaats: usize) -> u32 { let k = st!(blok) as usize; if k == 0 { return 0 } let f: unsafe extern "C" fn(u32, u32) -> u32 = fw(r32(k + plaats) as usize); f(a, b) }
#[macro_export]
macro_rules! st { ($v:ident) => { core::ptr::read_volatile(core::ptr::addr_of!($crate::STAND.$v)) }; ($v:ident = $x:expr) => { core::ptr::write_volatile(core::ptr::addr_of_mut!($crate::STAND.$v), $x) }; }

pub unsafe fn r32(a: usize) -> u32 { read_volatile(a as *const u32) }
pub unsafe fn w32(a: usize, v: u32) { write_volatile(a as *mut u32, v) }
pub unsafe fn fw<T: Copy>(a: usize) -> T { core::mem::transmute_copy(&a) }

#[cfg(not(feature = "foto"))]
mod reken {
use super::*;
const WERK: usize = plaatsen::WERK;                                      // werkgeheugen van de rekenkern, 0x4cc000-0x4ec000
const _: () = assert!(core::mem::size_of::<kern::Werk>() <= 0x2_0000);
extern "C" { fn kopie8(naar: *mut u32, van: *const u32, n: usize); }
unsafe fn kopie(naar: *mut u32, van: *const u32, n: usize) { kopie8(naar, van, n) }

/// Prioriteit van een taak zetten (FUN_0096c120; zo doet Fujifilms vullus FUN_01076624 het ook).
unsafe fn prioriteit(taak: u32, p: u32) { let f: unsafe extern "C" fn(u32, u32) -> i32 = fw(0x96_c120); f(taak, p); }
unsafe fn tijd() -> u32 { tikken!(t); t }
unsafe fn sinds(t: u32) -> u32 { sinds!(t) }
/// Heeft de kern de SIMD-opdrachten op bytes? ID_ISAR3 bits 7:4 = 3 (verplicht in ARMv7-R; hier voor alle zekerheid nagekeken).
unsafe fn simd() -> bool { let v: u32; core::arch::asm!("mrc p15, 0, {0}, c0, c2, 3", out(reg) v, options(nomem, nostack)); v >> 4 & 15 >= 3 }

/// Vlak voor FUN_0108040c (stap 0x29). p = parameterblok van de processlijst: [0] context, [1] lijst, [0xb] taak, [0xd] haar gewone prioriteit.
#[no_mangle]
unsafe extern "C" fn stap(p: usize) {
    if r32(p + 4) != 0x3a { return }                                 // enkel RAW CONVERSION
    let (hal, kor) = (st!(halation), st!(korrel));
    if hal | kor == 0 { return }
    st!(rijen = 0); st!(ms = 0); st!(gestopt = 0); st!(geweigerd = 0);
    if st!(bezig) != 0 { st!(geweigerd = 3); return }
    if !simd() { st!(geweigerd = 2); return }
    // beschrijving van het beeld zoals FUN_01076624 ze leest: {?, adres, bytes, regellengte, 2 x breedte, hoogte}
    let r = r32(p) as usize + 0x1198;
    let (adres, regel, breed2, h) = (r32(r + 4), r32(r + 12), r32(r + 16), r32(r + 20));
    let (taak, gewoon) = (r32(p + 0x2c), r32(p + 0x34));
    let laag = adres & 0x0fff_ffff; let eind = laag as u64 + regel as u64 * h as u64;
    if adres >> 28 != 4 || adres & 7 != 0 || regel & 7 != 0 || breed2 > regel || h > 4096 || laag < 0x0242_0000 || eind > 0x0fff_0000 || taak != 0xc || gewoon == 0 || gewoon > 14 { st!(geweigerd = 1); return }
    let e = &mut *(WERK as *mut kern::Werk);
    e.w = breed2 / 2; e.h = h; e.halation = hal; e.korrel = kor; e.zaad = 1;
    if !e.begin() { st!(geweigerd = 1); return }
    st!(bezig = 1); st!(klok = r32(0xfff8_8000));
    prioriteit(taak, 0xe);                                           // alles wat de camera zelf wil doen gaat voor
    let t = tijd();
    // Schakelaar uit (P2.10 = 0): ophouden. De camera wacht met uitgaan tot deze lijst klaar is en bewaart de foto toch niet.
    let n = kern::beeld(e, adres as *mut u32, regel as usize / 4, kopie, |_| { let uit = r32(0xfff8_9094) & 0x400 == 0; if uit { write_volatile(addr_of_mut!(STAND.gestopt), 1); } uit });
    core::arch::asm!("dsb", options(nostack));                       // alles echt in het geheugen voor de beeldchip leest
    let d = sinds(t);
    prioriteit(taak, gewoon);
    st!(ms = d); st!(rijen = n as u32); st!(keren = st!(keren) + 1); st!(bezig = 0);
}

}
/// Kenmerk foto: gewone opname (0x34) en RAW CONVERSION (0x3a) gaan naar het blok; dat beslist zelf of er iets te doen is.
#[cfg(feature = "foto")]
#[no_mangle]
unsafe extern "C" fn stap(p: usize) { via(p as u32, 0, 0x14); }

/// memset/memcpy voor de compiler (geen libc).
#[no_mangle]
pub unsafe extern "C" fn memset(d: *mut u8, v: i32, n: usize) -> *mut u8 { let mut i = 0; while i < n { write_volatile(d.add(i), v as u8); i += 1; } d }
#[no_mangle]
pub unsafe extern "C" fn memcpy(d: *mut u8, s: *const u8, n: usize) -> *mut u8 { let mut i = 0; while i < n { write_volatile(d.add(i), read_volatile(s.add(i))); i += 1; } d }
#[no_mangle]
pub unsafe extern "C" fn __aeabi_memclr4(d: *mut u8, n: usize) { memset(d, 0, n); }
#[no_mangle]
pub unsafe extern "C" fn __aeabi_memcpy4(d: *mut u8, s: *const u8, n: usize) { memcpy(d, s, n); }
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }
