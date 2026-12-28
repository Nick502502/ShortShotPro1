//! NOISE REDUCTION Off: een stand onder -2, die de ruisonderdrukking zo ver mogelijk uitzet.
//! De camera zelf kent maar vijf standen en krijgt er geen bij: wie Off kiest, zet haar op -2 en onze eigen vlag erbij. Die staat enkel hier in het RAM en in LAATSTE.BIN
//! op de kaart. Zonder kaart, of met een kaart die dit niet kent, blijft er dus een gewone -2 over.
//! In de tabellen van de recepten (instelling 0x39) is Off de code 5; die gaat nooit naar de camera (zie echt()).
use crate::{fw, r32, w8, Frame};
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
/// Off als code van instelling 0x39, als waarde in de keuzelijst en als plaats in de teksttabellen (de camera heeft 0 tot 4, met 0 = -2).
pub const UIT: u8 = 5;
pub const PARAM: u16 = 0x39;
/// Koos de gebruiker of een recept Off? Telt enkel zolang de camera op -2 staat.
#[no_mangle] pub static mut RUIS_UIT: u32 = 0;
static mut K1: u32 = 0;
static mut K2: u32 = 0;
/// Lijst {waarde, 0} van de camera met Off eronder, en de teksten: +2 1 0 -1 -2 en OFF van LONG EXPOSURE NR, in elke taal van de camera (onze/ruisuit.py kijkt ze na).
#[used] #[no_mangle] pub static RUIS_LIJST: [[u32; 2]; 7] = [[4, 0], [3, 0], [2, 0], [1, 0], [0, 0], [UIT as u32, 0], [0x7fff_fffe, 0]];
/// Omrekentabel {bewaarde code, geen, stand van nu} per waarde: die van de camera, en Off = code 0 en stand 0. Terugzoeken geeft de eerste, dus -2.
#[used] #[no_mangle] pub static RUIS_CODES: [[u32; 3]; 7] = [[0, GEEN, 0], [1, GEEN, 1], [2, GEEN, 2], [3, GEEN, 3], [4, GEEN, 4], [0, GEEN, 0], [0xffff; 3]];
const GEEN: u32 = 0x7fff_fffe;
#[used] #[no_mangle] pub static RUIS_WAARDE: [u32; 6] = [0x2c4, 0x2c6, 0x2c8, 0x2ca, 0x2cc, 0x2d1];
#[used] #[no_mangle] pub static RUIS_KEUZE: [u32; 6] = [0x2c5, 0x2c7, 0x2c9, 0x2cb, 0x2cd, 0x2d2];
/// Vak in Q: het pictogram NR en de waarde; Off is het beeld van SELF-TIMER.
#[used] #[no_mangle] pub static RUIS_VAK: [u32; 6] = [0xff00_0777; 6];
#[used] #[no_mangle] pub static RUIS_CIJFER: [u32; 6] = [0xff00_0617, 0xff00_0616, 0xff00_060a, 0xff00_060d, 0xff00_060e, 0xff00_0615];

pub unsafe fn zet(uit: bool) { write_volatile(addr_of_mut!(RUIS_UIT), uit as u32) }
/// Bewaarde code van de camera -> die van ons.
pub unsafe fn code(c: u8) -> u8 { if c == 0 && read_volatile(addr_of!(RUIS_UIT)) != 0 { UIT } else { c } }
/// En terug: wat de camera mag krijgen.
pub fn echt(c: u8) -> u8 { if c == UIT { 0 } else { c } }
/// De camera bewaart (0, 2) of herstelt (1, 3) haar instellingen (main.rs, stand_kopie); de vlag gaat mee.
pub unsafe fn kopie(wat: u32) { match wat { 0 => K1 = RUIS_UIT, 1 => RUIS_UIT = K1, 2 => K2 = RUIS_UIT, _ => RUIS_UIT = K2 } }
/// Uit LAATSTE.BIN, na het aanzetten.
pub unsafe fn terug(uit: bool) { zet(uit); K1 = RUIS_UIT; K2 = RUIS_UIT; }
/// Cursor in de keuzelijst en in Q.
pub unsafe fn cursor(f: *mut Frame) -> bool { if (*f).r2 != PARAM as u32 || crate::nu(PARAM) != UIT { return false; } (*f).r0 = UIT as u32; true }

// ---------- de foto ----------
/// Eigen woord in de gegevens van een foto, naast dat van de effecten (foto/src/main.rs): de camera leest het nergens, het gaat mee in de RAF en is terug bij RAW CONVERSION.
/// Niet +0x1678: daar staat FILM 1 van FILM SIMULATION BKT (+0x1678, +0x167c, +0x1680; gelezen op 0x1018218 en 0x1062dfc)..
const MERK_PLAATS: usize = crate::plaatsen::CTX_RUIS;
const MERK: u32 = 0x4e52_0100;                                      // "NR", versie 1; bit 0 = Off
/// Geldt Off voor de foto waarvoor de camera nu haar twee instellingenblokken vult? [0] = 0x1256d98, [1] = 0x1256f6c
#[no_mangle] static mut RUIS_FOTO: [u32; 2] = [0; 2];
/// Eerste stap van een foto (processtap 0x48 van lijst 0x2a, ook voor elke foto van een reeks of bracketing): vastleggen wat er gekozen is. Een latere wijziging raakt die foto niet meer.
#[no_mangle]
unsafe extern "C" fn ruis_begin(c: usize) {
    write_volatile((c + MERK_PLAATS) as *mut u32, MERK | read_volatile(addr_of!(RUIS_UIT)));
    #[cfg(feature = "films")] if crate::blad::ver() { crate::film::film_begin(c); }          // ook de film ligt dan vast
}
/// FUN_01023f1c en FUN_01023d88 lezen de stand van foto c, in stappen; soort = 0x10 of 1: nu volgt het invullen van blok [0] of [1]. Wie Off niet koos, krijgt dan zijn nul terug, nog
/// voor de RAF gemaakt wordt: die blijft zoals altijd. c = 0 komt voor (de camera leest dan onzin, ook zonder ons).
#[no_mangle]
unsafe extern "C" fn ruis_foto(c: usize, soort: usize) {
    if soort & 0x11 == 0 { return; }
    let mut uit = 0;
    if c >= 0x10_0000 { let m = r32(c + MERK_PLAATS); if m == MERK { write_volatile((c + MERK_PLAATS) as *mut u32, 0); } uit = (m == MERK | 1) as u32; }
    if let Some(x) = (*addr_of_mut!(RUIS_FOTO)).get_mut(soort & 1) { write_volatile(x, uit); }
}
/// Op de plaats van FUN_00f34aec(o, blok) in FUN_00f2923c: de camera vult het blok met de ruisonderdrukking. Bij Off en stand -2 zetten wij daarna de twee groepen op nul die bij -2 nog
/// overblijven. Feit uit een ander project (niet openbaar), gemeten op een X-Pro 1: 18 % meer ruis dan -2, meer dan dat haalt ook het derde deel niet. Livebeeld: ander blok, nooit.
#[no_mangle]
unsafe extern "C" fn ruis_blok(o: usize, blok: usize) {
    let vul: unsafe extern "C" fn(usize, usize) = fw(0xf3_4aec); vul(o, blok);
    let plek = match o { 0x125_6d98 => 0, 0x125_6f6c => 1, _ => return };
    let uit = match (*addr_of!(RUIS_FOTO)).get(plek) { Some(x) => read_volatile(x), None => 0 };
    if uit == 0 || r32(o + 0x14c) != 0 || r32(o + 0x104) == 1 { return; }
    w8(blok + 3, 0);
    let mut i = 0x18; while i < 0x28 { let p = (blok + i) as *mut u16; write_volatile(p, if i & 2 != 0 { read_volatile(p) & 0xe000 } else { 0 }); i += 2; }
}
