//! Pijl links en pijl rechts als instelbare knoppen (module knop15). Eerste opzet van module wiel15.
//! Op het opnamescherm lopen ze langs de code van Fn van de camera zelf, met onze keuze als antwoord op "welke functie?". Off doet niets, Shutter speed laat de camera begaan.
//! De keuze staat in een vrij woord van de instellingen van de camera; die bewaart ze zelf bij het uitzetten. Alles loopt in hoofdtaak 1, enkel tekst en pictogram in de schermtaak.
#![no_std]
#![no_main]
#![allow(static_mut_refs)]
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
#[panic_handler] fn paniek(_: &core::panic::PanicInfo) -> ! { loop {} }
macro_rules! fw { ($a:expr; $($t:ty),* => $r:ty) => { core::mem::transmute::<usize, unsafe extern "C" fn($($t),*) -> $r>($a as usize) } }
unsafe fn r32(a: u32) -> u32 { read_volatile(a as *const u32) }
unsafe fn r16(a: u32) -> u32 { read_volatile(a as *const u16) as u32 }
unsafe fn r8(a: u32) -> u32 { read_volatile(a as *const u8) as u32 }
unsafe fn w32(a: u32, v: u32) { write_volatile(a as *mut u32, v) }
macro_rules! g { ($v:ident) => { read_volatile(addr_of!(NU.$v)) }; ($v:ident = $x:expr) => { write_volatile(addr_of_mut!(NU.$v), $x) } }
mod haken;

/// Door module.py ingevuld: knop_toets van wild-focus en 4.6; wens is hier altijd 0.
#[repr(C)] pub struct Vast { macro_toets: u32, wens: u32 }
#[no_mangle] #[link_section = ".gegevens"] pub static mut KNOP_VAST: Vast = Vast { macro_toets: 1, wens: 0 };
macro_rules! v { ($x:ident) => { read_volatile(addr_of!(KNOP_VAST.$x)) } }

const TOETS: u32 = 0x9c_c040; const ACTIE: u32 = 0x9c_c048; const STAND: u32 = 0x9c_b300; const TOESTAND: u32 = 0x11f_2c48; const KNOOP: u32 = 0x9d_1254; const MENU_OPEN: u32 = 0x9d_16b8;
const LINKS: u32 = 4; const RECHTS: u32 = 5; 
const IN: u32 = 0; const LOS: u32 = 0x80;
const RUST: u32 = 4; const FN: u32 = 5; const HALF: u32 = 0xa; const LOEP: u32 = 0x15;
const PANORAMA: u32 = 0x1d; const FILM: u32 = 0x29;
// keuzes: de codes van de MACRO-knop, met twee erbij
const MACRO: u32 = 4; const FOCUS: u32 = 16; const LENS: u32 = 17; pub const UIT: u32 = 18; pub const TIJD: u32 = 19;
unsafe fn toestand() -> u32 { r16(TOESTAND) }
/// laat het opnamescherm (machine 0x4a) een gebeurtenis verwerken
unsafe fn gebeurtenis(e: u16) -> u32 { write_volatile(0x11f_2b14 as *mut u16, e); fw!(0xe0_ed88; u32 => u32)(0x4a) }

// ---------- keuzes: het woord op +0xac van de instellingen van de camera (0x9caf04) ----------
const PLEK: u32 = 0x9c_afb0;
/// 0x9cafb0: links, rechts, en dezelfde 16 bits omgekeerd als controle. Klopt die niet (nooit gekozen, of na RESET: 0), dan staan ze allebei op Off.
unsafe fn paar() -> u32 { let w = r32(PLEK); if (w >> 16 ^ w & 0xffff) == 0x57a5 { w & 0xffff } else { UIT | UIT << 8 } }
unsafe fn keuze(kant: u32) -> u32 { let p = paar(); let k = if kant == LINKS { p & 0xff } else { p >> 8 }; if k > TIJD || k == LENS && v!(wens) == 0 { UIT } else { k } }

// ---------- toetsen ----------
/// kant die nu als Fn-knop ingedrukt is (0 = geen); kant die het laatst een functie uitvoerde; de code van Fn loopt nu voor ons
struct Nu { neer: u32, laatst: u32, loopt: u32 }
static mut NU: Nu = Nu { neer: 0, laatst: 0, loopt: 0 };
const D4: u32 = 0x9c_f7d4; const D8: u32 = 0x9c_f7d8;             // er is een Fn-knop ingedrukt; welke (0 = Fn, 1 = pijl omlaag)

/// pijltoetsen vergrendeld (OK lang)? Zelfde vraag en zelfde melding als pijl omlaag
unsafe fn vergrendeld() -> bool { if fw!(0x79_3048; u32, u32 => u32)(0x181, 0) != 0 { return false; } let m = fw!(0xf0_c288; u32 => ()); m(0x93e); m(0x50c); true }
unsafe fn klaar(uit: *mut u32, r: u32) -> u32 { write_volatile(uit, r); 1 }
/// klok van lang indrukken stil en terug naar rust, zoals de camera bij een geweigerde functie
unsafe fn naar_rust() { write_volatile(TOESTAND as *mut u16, RUST as u16); fw!(0xee_80e8; => ())(); w32(D4, 0); }
/// losgelaten: onze keuze uitvoeren langs de weg van Fn (0xe98338), met onze keuze als antwoord op "welke functie?"
unsafe fn doe(k: u32) -> u32 {
    w32(D8, 0);
    match k { UIT | TIJD => { naar_rust(); return 0; } MACRO => { naar_rust(); return gebeurtenis(0x2c); } _ => {} }
    let w = waarde(k);
    if w != 13 && w != LENS { return gebeurtenis(5); }
    // keuze 17 bestaat in deze versie niet; p is dan 0
    if fw!(0xef_e4d8; u32 => u32)(0) == 0 { naar_rust(); fw!(0xf0_d558; => ())(); return u32::MAX; }
    let p = v!(wens); if p != 0 { w32(p, (w == LENS) as u32); }
    w32(0x9c_f7ec, 0); fw!(0xf1_0df0; u32, u32 => ())(1, 0x26); fw!(0xe2_70b8; => u32)()
}
unsafe fn pijl(kant: u32, uit: *mut u32) -> u32 {
    let (st, actie) = (toestand(), r32(ACTIE) & 0xffff); let k = keuze(kant);
    if actie != IN && g!(neer) == kant {                                                   // nog vast sinds het indrukken: zolang ze niet los is, hoort de toets bij ons (anders is links in de net geopende lijst "terug")
        if actie != LOS { return klaar(uit, 0); }
        g!(neer = 0); if st != FN { return klaar(uit, 0); }
        g!(laatst = if k == MACRO || k >= UIT { 0 } else { kant }); g!(loopt = kant); let r = doe(k); g!(loopt = 0); return klaar(uit, r);
    }
    if actie == IN && st != FN { g!(neer = 0); }
    if actie == LOS || matches!(r32(STAND), PANORAMA | FILM) || k == TIJD { return 0; }      // zoals Fujifilm
    match st {
        RUST if actie == IN => {
            if vergrendeld() { return klaar(uit, 0); }
            let r = gebeurtenis(4); if toestand() == FN { g!(neer = kant); w32(D8, 1); }      // Fn ingedrukt. D8 = 1: bij lang indrukken komt de camera langs h_regel
            klaar(uit, r)
        }
        RUST | HALF | FN => klaar(uit, 0),
        LOEP if actie == IN && k == FOCUS => {                                              // dezelfde knop sluit de loep weer: wild-focus denkt dat het Fn is
            w32(TOETS, 0xc); g!(loopt = kant); let r = fw!(v!(macro_toets); *mut u32 => u32)(uit); g!(loopt = 0); w32(TOETS, kant); r
        }
        _ => 0,
    }
}
/// Elk bericht op het opnamescherm, voor de MACRO-knop en de camera ernaar kijken. 1 = wij deden het, *uit = antwoord.
#[no_mangle] unsafe extern "C" fn knop_toets(uit: *mut u32) -> u32 {
    let t = r32(TOETS);
    match t {
        LINKS | RECHTS => pijl(t, uit),
        2 | 3 | 0xc => {
            if g!(neer) != 0 && toestand() == FN { return klaar(uit, 0); }                  // de onze is nog ingedrukt
            if r32(ACTIE) & 0xffff == IN && toestand() == RUST { g!(laatst = 0); g!(neer = 0); } 0
        }
        _ => 0,
    }
}
/// 0xeeb15c vraagt welke functie een knop heeft. Terwijl de code van Fn voor ons loopt, en als een menu dicht gaat dat met onze knop geopend is, antwoorden wij; anders 0xffffffff.
#[no_mangle] unsafe extern "C" fn knop_functie(knop: u32, lr: u32) -> u32 {
    if !(g!(loopt) != 0 && knop == 0 || lr == 0xe9_99dc && g!(laatst) != 0) { return u32::MAX; }
    let k = if g!(loopt) != 0 { g!(loopt) } else { g!(laatst) }; match waarde(keuze(k)) { LENS => 13, FOCUS => 4, x => x }          // 4 = FOCUS CHECK op Fn
}
/// code -> waarde in de keuzelijst
unsafe fn waarde(k: u32) -> u32 { if k >= 16 { k } else { fw!(0x78_a9ec; u32, u32, u32, u32 => u32)(0xe, k, 1, 0) } }
/// 0xf20ff0: lang indrukken zet de cursor op onze regel van FUNCTION SETTING. Zoveel regels onder Fn; 0 = niet onze knop.
#[no_mangle] unsafe extern "C" fn knop_regels() -> u32 { let n = g!(neer); if n == 0 { 0 } else { n - LINKS + 3 } }

// ---------- menu ----------
#[repr(transparent)] pub struct Knoop([u32; 6]);
/// twee knopen en het blad (vijf regels); lijst en teksten vult module.py in
#[no_mangle] #[link_section = ".gegevens"] pub static mut KNOP_KNOOP: [Knoop; 2] = [Knoop([1, 0xe, 7, 0, 0x77_9c94, 0]), Knoop([1, 0xe, 7, 0, 0x77_9c94, 0])];
#[no_mangle] #[used] #[link_section = ".tekst"] pub static mut KNOP_BLAD: [u32; 12] = [1; 12];
#[no_mangle] #[link_section = ".gegevens"] pub static mut KNOP_REGELS: [u32; 6] = [1; 6];
#[no_mangle] #[link_section = ".gegevens"] pub static mut KNOP_LIJST: [u32; 2 * 21] = [1; 42];
#[no_mangle] #[link_section = ".gegevens"] pub static mut KNOP_RIJEN: [u32; 20] = [1; 20];
#[no_mangle] #[link_section = ".gegevens"] pub static mut KNOP_CODES: [u32; 3 * 21] = [1; 63];
#[no_mangle] #[link_section = ".gegevens"] pub static mut KNOP_AANTAL: u32 = 1;
#[repr(transparent)] pub struct T16([u8; 16]);
const fn t16(s: &[u8]) -> T16 { let mut t = [0; 16]; let mut i = 0; while i < s.len() { t[i] = s[i]; i += 1; } T16(t) }
#[used] #[no_mangle] #[link_section = ".tekst"] pub static KNOP_TEKST: [T16; 5] = [t16(b"Selector left"), t16(b"Selector right"), t16(b"Shutter speed"), t16(b"         S.S."), t16(b"Off")];
/// hoort deze menuknoop bij ons? 0 of de kant
unsafe fn van_ons(knoop: u32) -> u32 { let b = addr_of!(KNOP_KNOOP) as u32; if knoop == b { LINKS } else if knoop == b + 24 { RECHTS } else { 0 } }
unsafe fn open() -> u32 { if r32(MENU_OPEN) == 0 { 0 } else { van_ons(r32(KNOOP)) } }
/// 0x793814: de lijst bewaart haar keuze. De camera zet daarna zelf het blok weg, een keer (0x79ac60).
#[no_mangle] unsafe extern "C" fn knop_zet(p: u32, k: u32, bank: u32) -> u32 {
    if p != 0xe || bank != 0 || k > TIJD { return 0; }
    let p = match open() { LINKS => paar() & 0xff00 | k, RECHTS => paar() & 0xff | k << 8, _ => return 0 };
    w32(PLEK, p | (p ^ 0x57a5) << 16); 1
}
/// 0x78fb50: welke keuze geldt er? 0xffffffff = niet onze lijst
#[no_mangle] unsafe extern "C" fn knop_lees(p: u32, bank: u32, standaard: u32) -> u32 { if p != 0xe || bank != 0 || standaard == 1 { return u32::MAX; } match open() { 0 => u32::MAX, k => keuze(k) } }
/// 0xf1e248: op welke waarde komt de cursor als de lijst opengaat?
#[no_mangle] unsafe extern "C" fn knop_cursor(p: u32, knoop: *const u32) -> u32 { if p != 0xe { return u32::MAX; } match van_ons(read_volatile(knoop)) { 0 => u32::MAX, k => waarde(keuze(k)) } }
/// laatste rij van dit blad van de lijst (0x143dcbc), of 0
#[no_mangle] unsafe extern "C" fn knop_laatste(eerste: u32) -> u32 { if open() == 0 { 0 } else { (eerste + 5).min(read_volatile(addr_of!(KNOP_AANTAL)) - 1) } }
/// teksten van de rijen (0x143dce8), of 0
#[no_mangle] unsafe extern "C" fn knop_rijen() -> u32 { if open() == 0 { 0 } else { addr_of!(KNOP_RIJEN) as u32 } }
/// wat er rechts op de regels van links en rechts staat (wild-menu, knoppen()); y = 13 of 15
#[no_mangle] unsafe extern "C" fn knop_icoon(oud: u32, y: u32) -> u32 {
    let k = match y { 13 => keuze(LINKS), 15 => keuze(RECHTS), _ => return oud };
    match k { UIT => 5, TIJD => addr_of!(KNOP_TEKST[3]) as u32, MACRO => 0x35d, FOCUS => 0x39d, LENS => 0xff00_0571, _ => r32(0x142_a720 + 4 * r8(0x148_3a00 + k)) }
}
/// titel van onze lijsten in plaats van tekst 0x97: het teken van Fn en dan de naam (UTF-16)
const fn titel(s: &[u8]) -> [u16; 24] { let mut t = [0; 24]; t[0] = 0xf19a; t[1] = 0x20; let mut i = 0; while i < s.len() { t[i + 2] = s[i] as u16; i += 1; } t }
#[link_section = ".gegevens"] static TITEL: [[u16; 24]; 2] = [titel(b"Selector left setting"), titel(b"Selector right setting")];
#[no_mangle] unsafe extern "C" fn knop_titel() -> u32 { match open() { 0 => 0, k => addr_of!(TITEL) as u32 + 48 * (k - LINKS) } }
