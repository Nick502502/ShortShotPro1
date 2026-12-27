//! Leeskopie-kaart voor de X-Pro 1 (firmware 3.82): zet het hele interne geheugen in stukken op de SD-kaart.
//! Leest het interne geheugen enkel (nand.rs), schrijft enkel op de SD-kaart (kopie.rs), toont de stand op het opnamescherm (scherm.rs).
#![no_std]
#![no_main]
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
mod kopie;
mod nand;
mod scherm;
core::arch::global_asm!(include_str!("ingang.s"), options(raw));
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }

pub const ONG: u32 = 0x4000_0000;              // zelfde DRAM, buiten de datacache om
const MAXW: usize = 8;
const START_NA: u32 = 10_000;                  // ms na het eerste opnamescherm
const STIL_MAX: u32 = 90_000;
pub mod reden { pub const FIRMWARE: u32 = 1; pub const GEHEUGEN: u32 = 2; pub const NAND: u32 = 3; pub const KAART: u32 = 4; pub const SCHRIJF: u32 = 5; pub const VOL: u32 = 6; pub const UIT: u32 = 7; pub const STIL: u32 = 8; pub const SLOT: u32 = 9; }

/// Statusblok; ook van buiten te lezen (emulator).
#[repr(C, align(64))]
pub struct Stand {
    pub magic: [u8; 4], pub versie: u32,
    pub fase: u32,         // +08 0 niets, 1 haken staan, 2 kopieren, 3 tweede keer lezen, 4 klaar, 5 gestopt
    pub totaal: u32,       // +0c aantal blokken (1024; de proeven zetten het lager)
    pub blok: u32,         // +10 blokken op de kaart
    pub nagekeken: u32,    // +14 blokken een tweede keer gelezen
    pub nummer: u32,       // +18 nummer van deze kopie
    pub reden: u32,        // +1c waarom gestopt
    pub code: u32,         // +20
    pub leeg: u32,         // +24 lege bladzijden
    pub hersteld: u32,     // +28 bladzijden waar de foutcorrectie bits herstelde
    pub ruw: u32,          // +2c bladzijden die niet te herstellen waren (ruwe inhoud bewaard)
    pub niet: u32,         // +30 bladzijden die niet gelezen konden worden
    pub extrafout: u32,    // +34
    pub anders: u32,       // +38 blokken die de tweede keer anders waren
    pub bezet: u32,        // +3c keren dat de firmware zelf het interne geheugen gebruikte en wij wachtten
    pub ram: u32,          // +40 controlegetal van onze buffer bij het starten
    pub woorden: u32,      // +44 woorden van de firmware die onverwacht waren
    pub eerst_ms: u32,     // +48 eerste opnamescherm
    pub begin_ms: u32,     // +4c
    pub laatst_ms: u32,    // +50 laatste vooruitgang
    pub eind_ms: u32,      // +54
    pub langst: u32,       // +58 langste blok in ms
}
#[no_mangle]
#[link_section = ".mod_stand"]
pub static mut STAND: Stand = Stand { magic: *b"XPB1", versie: 1, fase: 0, totaal: 1024, blok: 0, nagekeken: 0, nummer: 0, reden: 0, code: 0, leeg: 0, hersteld: 0, ruw: 0, niet: 0, extrafout: 0, anders: 0,
    bezet: 0, ram: 0, woorden: 0, eerst_ms: 0, begin_ms: 0, laatst_ms: 0, eind_ms: 0, langst: 0 };
#[macro_export]
macro_rules! st { ($v:ident) => { core::ptr::read_volatile(core::ptr::addr_of!($crate::STAND.$v)) }; ($v:ident = $x:expr) => { { let x = $x; core::ptr::write_volatile(core::ptr::addr_of_mut!($crate::STAND.$v), x) } }; }
/// Te wijzigen woorden in het RAM {adres, oud, nieuw}: bij stage B, en als module 0x41 geladen is. Vult de bouwer in.
#[no_mangle]
#[link_section = ".mod_stand"]
pub static mut WOORDEN: [[[u32; 3]; MAXW]; 2] = [[[0; 3]; MAXW]; 2];
/// Stukken firmwarecode die wij aanroepen {adres, lengte, CRC-32}: klopt er een niet, dan is dit niet de gewone 3.82 en doen we niets.
#[no_mangle]
#[link_section = ".mod_stand"]
pub static mut KEUR: [[u32; 3]; 24] = [[0; 3]; 24];
static mut CRCTAB: [u32; 256] = [0; 256];

pub unsafe fn fw<T: Copy>(adres: usize) -> T { core::mem::transmute_copy(&adres) }
pub unsafe fn r32(a: u32) -> u32 { read_volatile(a as *const u32) }
pub unsafe fn w32(a: u32, v: u32) { write_volatile(a as *mut u32, v) }
/// Milliseconden sinds het starten van de kernel (kern 0).
pub unsafe fn ms() -> u32 { r32(0x4004_e928) }
/// Cacheregels van dit stuk wegschrijven en vergeten; daarna gebruiken wij het enkel nog buiten de cache om.
pub unsafe fn spoel(a: u32, e: u32) { let mut p = a & !31; while p < e { core::arch::asm!("mcr p15, 0, {0}, c7, c14, 1", in(reg) p); p += 32; } core::arch::asm!("dsb") }
/// CRC-32 (zoals zip), verder rekenen met `c`; begin met !0 en keer het einde om. Adres en lengte zijn veelvouden van 4.
pub unsafe fn crc(mut c: u32, a: u32, n: u32) -> u32 {
    let t = addr_of!(CRCTAB) as *const u32; let mut p = a; let e = a + n;
    while p < e { c ^= r32(p); let mut k = 0; while k < 4 { c = *t.add(c as usize & 255) ^ c >> 8; k += 1; } p += 4; }
    c
}
unsafe fn crc_tabel() { let t = addr_of_mut!(CRCTAB) as *mut u32; let mut i = 0; while i < 256 { let mut c = i; let mut k = 0; while k < 8 { c = if c & 1 != 0 { 0xedb8_8320 ^ c >> 1 } else { c >> 1 }; k += 1; } *t.add(i as usize) = c; i += 1; } }
pub unsafe fn vrij_som() -> u32 { spoel(kopie::BUF_A, kopie::BUF_E); !crc(!0, kopie::BUF_A | ONG, kopie::BUF_E - kopie::BUF_A) }
pub unsafe fn firmware_goed() -> bool {
    if st!(woorden) != 0 { return false; }
    let mut i = 0;
    while i < 24 { let k = read_volatile(addr_of!(KEUR).cast::<[u32; 3]>().add(i)); if k[0] == 0 { return i > 0; } if !crc(!0, k[0], k[1]) != k[2] { return false; } i += 1; }
    true
}
/// Woorden aanpassen, enkel waar nog het verwachte oude woord staat.
unsafe fn pas_toe(k: usize) {
    let mut i = 0;
    while i < MAXW {
        let w = read_volatile(addr_of!(WOORDEN[k & 1][i]));
        if w[0] == 0 { break; }
        if r32(w[0]) == w[1] { w32(w[0], w[2]); core::arch::asm!("mcr p15, 0, {0}, c7, c10, 1", in(reg) w[0]); } else { st!(woorden = st!(woorden) + 1); }
        i += 1;
    }
    core::arch::asm!("dsb", "mcr p15, 0, {0}, c7, c5, 0", "dsb", "isb", in(reg) 0);
}
/// Stage B: de lader heeft alles geladen, de firmware loopt nog niet.
#[no_mangle]
pub unsafe extern "C" fn vroeg() { if st!(fase) != 0 { return; } crc_tabel(); st!(ram = vrij_som()); pas_toe(0); }
#[no_mangle]
pub unsafe extern "C" fn module_start(functie: u32) { if functie == 0x143_0170 && st!(fase) == 0 { pas_toe(1); st!(fase = 1); } }
/// In plaats van FUN_014267d8 (schermtaak verwerkt een gebeurtenis; 0x10xx = teken hoofdscherm xx).
#[no_mangle]
pub unsafe extern "C" fn gebeurtenis() {
    let i = read_volatile(0x12a_f06a as *const u8) as u32 & 1; let v = read_volatile((0x12a_ef50 + 12 * i) as *const u16) as u32; let t = ms();
    if v & 0x3c00 == 0x1000 && st!(eerst_ms) == 0 { st!(eerst_ms = t); }
    match st!(fase) {
        1 => if st!(eerst_ms) != 0 && t.wrapping_sub(st!(eerst_ms)) > START_NA && r32(0x9c_f4b0) == 3 && r32(0x9d_16b8) == 0 && kopie::kaart_goed() { kopie::begin(); },
        2 | 3 => if t.wrapping_sub(st!(laatst_ms)) > STIL_MAX && t > st!(laatst_ms) { kopie::te_lang(); },
        _ => {}
    }
    let f: unsafe extern "C" fn() = fw(0x142_67d8); f();
}
#[no_mangle]
pub unsafe extern "C" fn tekst_tekenen() { scherm::teken() }

#[no_mangle]
pub unsafe extern "C" fn memset(d: *mut u8, v: i32, n: usize) -> *mut u8 { let mut i = 0; while i < n { write_volatile(d.add(i), v as u8); i += 1; } d }
#[no_mangle]
pub unsafe extern "C" fn memcpy(d: *mut u8, s: *const u8, n: usize) -> *mut u8 { let mut i = 0; while i < n { write_volatile(d.add(i), read_volatile(s.add(i))); i += 1; } d }
