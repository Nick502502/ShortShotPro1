//! Meetkaart 2 voor de X-Pro 1 (firmware 3.82): bewijst of het geheugen dat versie 4 wil gebruiken echt vrij is.
//! Vult de gebieden uit GEB met een patroon (adres XOR MASKER), kijkt ze daarna doorlopend na vanuit de rusttaak van kern 0, toont `MEM OK 12m` of
//! `MEM BAD 0036xxxx` op het opnamescherm en schrijft een verslag naar de SD-kaart. Schrijft nooit in NAND en herstelt nooit een patroon.
#![no_std]
#![no_main]
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
mod bestand;
mod scherm;
core::arch::global_asm!(include_str!("ingang.s"), options(raw));
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }

pub const MASKER: u32 = 0xA5C3_F00D;
pub const ONG: u32 = 0x4000_0000;              // zelfde DRAM, buiten de datacache om
const STUK: u32 = 0x8000;                      // zoveel bytes per keer
const PAUZE: u32 = 100;                        // en hoogstens een stuk per 100 ms
pub const MAXG: usize = 40;
const MAXW: usize = 32;

pub const VROEG: u32 = 0;                      // patroon bij stage B
pub const VULLING: u32 = 1;                    // idem, maar eerst nagaan of de vulling 0xff van de lader er nog helemaal staat
pub const LAAT: u32 = 2;                       // patroon bij het eerste hoofdscherm: dan pas staat de rest van sectie 3 en 6 er, net als bij versie 4
pub const START: u32 = 3;                      // idem; hier stond tot dan de startcode van de kaart zelf (eerst nagekeken tegen een kopie)
pub const MODULE: u32 = 4;                     // patroon zodra module 0x44 loopt: de modules 0x42-0x44 komen soms pas NA het eerste hoofdscherm uit de NAND, met opvulling
pub const NIET: u32 = 5;                       // module 0x44 kwam nooit: niet gevuld en niet nagekeken

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Gebied {
    pub a: u32, pub e: u32, pub soort: u32, pub naam: [u8; 8],
    pub eerst: u32,        // +14 laagste gewijzigde adres (0 = niets)
    pub laatst: u32,       // +18 hoogste gewijzigde adres
    pub bytes: u32,        // +1c hoogste aantal gewijzigde bytes in een ronde
    pub sinds: u32,        // +20 ms na het starten toen het gezien werd (1 = al voor of tijdens het vullen)
    pub waarde: u32,       // +24 wat er op dat moment op het eerste adres stond (heel woord)
    pub modus: u32,        // +28 opnamestand / scherm op dat moment
    pub nu: u32,           // +2c teller van de lopende ronde
}
/// Statusblok; ook van buiten te lezen (USB, emulator).
#[repr(C, align(64))]
pub struct Stand {
    pub magic: [u8; 4], pub versie: u32,
    pub fase: u32,         // +08 0 niets, 1 vroege gebieden gevuld, 2 ook die van het eerste scherm, 3 alles gevuld, meten loopt
    pub n: u32,            // +0c aantal gebieden
    pub rondes: u32,       // +10 volledige rondes
    pub fouten: u32,       // +14 aantal gebieden met een wijziging
    pub fout: u32,         // +18 eerste gemelde adres
    pub goed_ms: u32,      // +1c begin van de laatste volledige ronde zonder wijziging
    pub g: u32, pub p: u32,// +20 waar de controle nu is
    pub ronde_ms: u32,     // +28
    pub laatst_ms: u32,    // +2c laatste stuk
    pub scherm: u32,       // +30 laatste hoofdscherm
    pub hoofd_ms: u32,     // +34 laatste bericht van de hoofdtaak (toets, wiel, ...)
    pub kaart_ms: u32,     // +38 laatste werk van de bestandstaak
    pub gespoeld: u32,     // +3c rondes waarvan kern 1 haar datacache vooraf wegschreef
    pub som: u32,          // +40 controlegetal van onze eigen code (bouwer)
    pub vul_ms: u32,       // +44 tijdstip van het laatste patroon
    pub peek: u32,         // +48 adres van de USB-leesroutine
    pub usb: u32,          // +4c 1 = lezen via USB staat aan
    pub verslagen: u32,    // +50 aantal geschreven verslagen
    pub schrijffout: u32,  // +54
    pub nummer: u32,       // +58 nummer van het laatste verslag
    pub bezig: u32,        // +5c
    pub woorden: u32,      // +60 woorden van de firmware die onverwacht waren (dan niet aangepast)
    pub modules: u32,      // +64 1 = module 0x44 is geladen
    pub meet: u32,         // +68 1 = de rusttaak is midden in een stuk
    pub half_ms: u32,      // +6c laatste keer dat het scherm voor een half ingedrukte ontspanknop getekend werd
    pub inval: u32,        // +70 stukken die de schermtaak moest doen omdat kern 0 geen rust had
}
#[no_mangle]
#[link_section = ".mod_stand"]
pub static mut STAND: Stand = Stand { magic: *b"XPM2", versie: 2, fase: 0, n: 0, rondes: 0, fouten: 0, fout: 0, goed_ms: 0, g: 0, p: 0, ronde_ms: 0, laatst_ms: 0, scherm: 0, hoofd_ms: 0, kaart_ms: 0,
    gespoeld: 0, som: 0, vul_ms: 0, peek: 0, usb: 0, verslagen: 0, schrijffout: 0, nummer: 0, bezig: 0, woorden: 0, modules: 0, meet: 0, half_ms: 0, inval: 0 };
#[macro_export]
macro_rules! st { ($v:ident) => { core::ptr::read_volatile(core::ptr::addr_of!($crate::STAND.$v)) }; ($v:ident = $x:expr) => { { let x = $x; core::ptr::write_volatile(core::ptr::addr_of_mut!($crate::STAND.$v), x) } }; }
const LEEG: Gebied = Gebied { a: 0, e: 0, soort: 0, naam: [0; 8], eerst: 0, laatst: 0, bytes: 0, sinds: 0, waarde: 0, modus: 0, nu: 0 };
#[no_mangle]
#[link_section = ".mod_stand"]
pub static mut GEB: [Gebied; MAXG] = [LEEG; MAXG];                    // vult de bouwer in uit gebieden.json
/// Te wijzigen woorden {adres, oud, nieuw}: blob1 bij stage B, module 0x41, blob2, en wat na het starten weer stock wordt.
#[no_mangle]
#[link_section = ".mod_stand"]
pub static mut WOORDEN: [[[u32; 3]; MAXW]; 4] = [[[0; 3]; MAXW]; 4];
/// Vraag en antwoord aan de rusttaak van kern 1 (a_rust); een eigen cachelijn, enkel buiten de cache om gebruikt.
#[repr(C, align(64))]
pub struct Lijn(pub [u32; 16]);
#[no_mangle]
pub static mut SPOEL: Lijn = Lijn([0; 16]);
/// Kopie van de startcode 0x9000-0xa000, om te weten of ze tot aan het vullen onaangeroerd bleef.
const START_A: u32 = 0x9000;
const START_N: u32 = 0x1000;
static mut KOPIE: [u32; START_N as usize / 4] = [0; START_N as usize / 4];
extern "C" { static VAST_BEGIN: u8; static VAST_EINDE: u8; }

pub unsafe fn fw<T: Copy>(adres: usize) -> T { core::mem::transmute_copy(&adres) }
pub unsafe fn r32(a: u32) -> u32 { read_volatile(a as *const u32) }
pub unsafe fn w32(a: u32, v: u32) { write_volatile(a as *mut u32, v) }
/// Milliseconden sinds het starten van de kernel (kern 0, 0x4e928; de kernel zelf schrijft hem ook via +0x40000000).
pub unsafe fn ms() -> u32 { r32(0x4004_e928) }
unsafe fn dsb() { core::arch::asm!("dsb") }
/// Datacacheregels wegschrijven (en ongeldig maken) op de kern die dit uitvoert.
unsafe fn wegschrijven(a: u32, e: u32, ongeldig: bool) {
    let mut p = a & !31;
    while p < e {
        if ongeldig { core::arch::asm!("mcr p15, 0, {0}, c7, c14, 1", in(reg) p); } else { core::arch::asm!("mcr p15, 0, {0}, c7, c10, 1", in(reg) p); }
        p += 32;
    }
    dsb();
}
/// Woorden aanpassen, enkel waar nog het verwachte oude woord staat.
unsafe fn pas_toe(k: usize) {
    let mut i = 0;
    while i < MAXW {
        let w = read_volatile(addr_of!(WOORDEN[k & 3][i]));
        if w[0] == 0 { break; }
        if r32(w[0]) == w[1] { w32(w[0], w[2]); core::arch::asm!("mcr p15, 0, {0}, c7, c10, 1", in(reg) w[0]); } else { st!(woorden = st!(woorden) + 1); }
        i += 1;
    }
    core::arch::asm!("dsb", "mcr p15, 0, {0}, c7, c5, 0", "dsb", "isb", in(reg) 0);
}

/// Vult een gebied buiten de cache om. Eerst oude cacheregels weg, anders kunnen die later over het patroon heen geschreven worden.
unsafe fn vul(a: u32, e: u32) {
    wegschrijven(a, e, true);
    let mut p = a; while p < e { w32(p | ONG, p ^ MASKER); p += 4; }
    dsb();
}
unsafe fn gebied(i: usize) -> *mut Gebied { (addr_of_mut!(GEB) as *mut Gebied).add(i) }
/// Een woord dat niet klopt: bijhouden, byte voor byte.
unsafe fn anders(g: *mut Gebied, p: u32, is: u32, hoort: u32, sinds: u32) {
    let x = is ^ hoort; let (mut n, mut eerst, mut laatst) = (0, 0, 0); let mut i = 0;
    while i < 4 { if x >> (8 * i) & 0xff != 0 { if n == 0 { eerst = p + i; } laatst = p + i; n += 1; } i += 1; }
    let q = &mut *g;
    if q.eerst == 0 { q.eerst = eerst; q.laatst = laatst; q.waarde = is; q.sinds = if sinds == 0 { 1 } else { sinds }; q.modus = r32(0x9c_f4b0) & 0xff | st!(scherm) << 8; st!(fouten = st!(fouten) + 1); if st!(fout) == 0 { st!(fout = eerst); } }
    if eerst < q.eerst { q.eerst = eerst; }
    if laatst > q.laatst { q.laatst = laatst; }
    q.nu += n;
}
/// Vergelijkt met een vaste waarde of met de kopie van de startcode; enkel voor het vullen.
unsafe fn vooraf(g: *mut Gebied) {
    let (a, e, soort) = ((*g).a, (*g).e, (*g).soort);
    wegschrijven(a, e, false);
    let mut p = a;
    while p < e {
        let hoort = if soort == START { let i = (p.wrapping_sub(START_A) / 4) as usize; if i >= START_N as usize / 4 { break; } read_volatile((addr_of!(KOPIE) as *const u32).add(i)) } else { !0 };
        let is = r32(p | ONG); if is != hoort { anders(g, p, is, hoort, 1); }
        p += 4;
    }
    (*g).bytes = (*g).nu; (*g).nu = 0;
}

/// Stage B: de lader heeft alles geladen, blob1 loopt nog niet. Zelfde ogenblik als waarop versie 4 haar eerste gegevens gebruikt.
#[no_mangle]
pub unsafe extern "C" fn vroeg() {
    if st!(fase) != 0 { return; }
    let mut i = 0; while i < START_N / 4 { write_volatile((addr_of_mut!(KOPIE) as *mut u32).add(i as usize), r32(START_A + 4 * i)); i += 1; }
    let mut i = 0;
    while i < st!(n) as usize {
        let g = gebied(i);
        if (*g).soort == VULLING { vooraf(g); }
        if (*g).soort <= VULLING { vul((*g).a, (*g).e); }
        i += 1;
    }
    pas_toe(0);
    st!(fase = 1);
}
/// Module 0x41 (schermtaak) is geladen: haken op het opnamescherm en in de schermtaak.
#[no_mangle]
pub unsafe extern "C" fn module_start(functie: u32) { if functie == 0x143_0170 { pas_toe(1); } else if functie >> 16 >= 0x15c { st!(modules = 1); } }
/// Blob2 staat er: hoofdtaak en USB-lezen. Dat laatste staat in dezelfde tabel; `usb` zegt of het woord goed was.
#[no_mangle]
pub unsafe extern "C" fn blob2_start() { pas_toe(2); if r32(0xf4_c0dc) == st!(peek) { st!(usb = 1); } }
/// Eerste hoofdscherm: sectie 3 en 6 zijn geladen en de startcode op 0x9000 is klaar. Firmware weer naar de startcode laten wijzen = stock.
unsafe fn laat() {
    pas_toe(3);
    let mut i = 0;
    while i < st!(n) as usize {
        let g = gebied(i);
        if (*g).soort == START { vooraf(g); }
        if (*g).soort == LAAT || (*g).soort == START { vul((*g).a, (*g).e); }
        i += 1;
    }
    st!(fase = 2); st!(vul_ms = ms());
}
/// De gaten achter de later geladen modules; daarna begint het meten.
unsafe fn modules(t: u32) {
    let er = st!(modules) != 0;
    if !er && t.wrapping_sub(st!(vul_ms)) < 30_000 { return; }
    let mut i = 0;
    while i < st!(n) as usize { let g = gebied(i); if (*g).soort == MODULE { if er { vul((*g).a, (*g).e); } else { (*g).soort = NIET; } } i += 1; }
    let t = ms(); st!(vul_ms = t); st!(fase = 3); begin_ronde(t);
}
unsafe fn spoel(i: usize) -> u32 { r32(addr_of!(SPOEL) as u32 + 4 * i as u32 | ONG) }
unsafe fn begin_ronde(t: u32) {
    st!(g = 0); st!(p = 0); st!(ronde_ms = t);
    w32(addr_of!(SPOEL) as u32 | ONG, spoel(0).wrapping_add(1)); dsb();          // kern 1: schrijf je datacache weg zodra je niets te doen hebt
}
/// Een stuk nakijken. Eerst de cache van deze kern (0) wegschrijven, dan het echte geheugen lezen: zo telt zowel DMA als de processor.
unsafe fn stuk(t: u32) {
    st!(laatst_ms = t);
    if st!(g) == 0 && st!(p) == 0 {
        if spoel(0) == spoel(1) { st!(gespoeld = st!(gespoeld) + 1); }
        else if t.wrapping_sub(st!(ronde_ms)) < 5000 { return; }                 // kern 1 heeft het druk: even wachten, dan toch
    }
    let mut over = STUK;
    while over > 0 {
        let i = st!(g) as usize;
        if i >= st!(n) as usize { ronde_klaar(t); return; }
        let g = gebied(i); let (a, e) = ((*g).a, (*g).e);
        if (*g).soort == NIET { st!(g = i as u32 + 1); continue; }
        let p = if st!(p) == 0 { (*g).nu = 0; a } else { st!(p) };
        let q = if e - p > over { p + over } else { e };
        wegschrijven(p, q, false);
        let mut x = p; while x < q { let v = r32(x | ONG); if v != x ^ MASKER { anders(g, x, v, x ^ MASKER, t); } x += 4; }
        over -= q - p;
        if q >= e { if (*g).nu > (*g).bytes { (*g).bytes = (*g).nu; } st!(g = i as u32 + 1); st!(p = 0); } else { st!(p = q); }
    }
}
/// Klopt onze eigen code nog? (dit stuk van het vulgebied krijgt geen patroon)
pub unsafe fn eigen_som() -> u32 { let mut s = 0u32; let mut p = addr_of!(VAST_BEGIN) as u32; let e = addr_of!(VAST_EINDE) as u32; wegschrijven(p, e, false); while p < e { s = s.rotate_left(5) ^ r32(p | ONG); p += 4; } s }
unsafe fn ronde_klaar(t: u32) {
    if st!(fout) == 0 && eigen_som() != st!(som) { st!(fout = addr_of!(VAST_BEGIN) as u32); st!(fouten = st!(fouten) + 1); }
    if st!(fout) == 0 { st!(goed_ms = st!(ronde_ms)); }
    st!(rondes = st!(rondes) + 1);
    begin_ronde(t);
}
/// Rusttaak van kern 0, bij elke keer wakker worden (minstens de tik van 10 ms).
#[no_mangle]
pub unsafe extern "C" fn rust_kern0() {
    if st!(fase) != 3 { return; }
    let t = ms(); if t.wrapping_sub(st!(laatst_ms)) < PAUZE { return; }
    st!(meet = 1); stuk(t); st!(meet = 0);
}
/// In plaats van FUN_014267d8 (schermtaak verwerkt een gebeurtenis; 0x10xx = teken hoofdscherm xx).
#[no_mangle]
pub unsafe extern "C" fn gebeurtenis() {
    let i = read_volatile(0x12a_f06a as *const u8) as u32 & 1;
    let v = read_volatile((0x12a_ef50 + 12 * i) as *const u16) as u32;
    let hoofd = v & 0x3c00 == 0x1000;
    if hoofd { st!(scherm = v & 0x3ff); }
    if st!(fase) == 1 && hoofd { laat(); }
    if st!(fase) == 2 { modules(ms()); }
    if st!(fase) == 3 {
        let t = ms();
        if st!(meet) == 0 && t.wrapping_sub(st!(laatst_ms)) > 1500 { st!(inval = st!(inval) + 1); stuk(t); }      // al 1,5 s geen rusttijd: dan hier een stuk
        bestand::stap(t);
    }
    let f: unsafe extern "C" fn() = fw(0x142_67d8); f();
}
/// In plaats van FUN_00f09014 (elke ronde van hoofdtaak 1): enkel onthouden dat er iets te doen was.
#[no_mangle]
pub unsafe extern "C" fn hoofdlus() { let f: unsafe extern "C" fn() = fw(0xf0_9014); f(); st!(hoofd_ms = ms()); }
/// In plaats van FUN_00965370 (bestandstaak 0x15 wacht op een opdracht).
#[no_mangle]
pub unsafe extern "C" fn bestandstaak(x: u32) -> u32 { st!(kaart_ms = ms()); let f: unsafe extern "C" fn(u32) -> u32 = fw(0x96_5370); let r = f(x); st!(kaart_ms = ms()); r }
#[no_mangle]
pub unsafe extern "C" fn tekst_tekenen() { scherm::teken() }
/// Einde van FUN_01437e34: het scherm bij een half ingedrukte ontspanknop.
#[no_mangle]
pub unsafe extern "C" fn half_ingedrukt() { st!(half_ms = ms()); scherm::teken() }

#[no_mangle]
pub unsafe extern "C" fn memset(d: *mut u8, v: i32, n: usize) -> *mut u8 { let mut i = 0; while i < n { write_volatile(d.add(i), v as u8); i += 1; } d }
#[no_mangle]
pub unsafe extern "C" fn memcpy(d: *mut u8, s: *const u8, n: usize) -> *mut u8 { let mut i = 0; while i < n { write_volatile(d.add(i), read_volatile(s.add(i))); i += 1; } d }
