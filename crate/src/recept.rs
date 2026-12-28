//! Receptbank (kop van 64 bytes + 64 plaatsen van 64 bytes). Versie 2: kop +8 = CRC-32 van alles achter de kop. 3.82 kan bij een kaartfout
//! 'goed' melden met foute inhoud, daarom telt het bestand alleen als het helemaal klopt.
use core::ptr::read_volatile;
pub const REC: usize = 64;
pub const MAXN: usize = 64;
pub const BANKGROOTTE: usize = 64 + REC * MAXN;
pub const LAAT: i8 = 0x7f;

#[derive(Clone, Copy)]
pub struct Recept { pub film: i8, pub dr: i8, pub wb: i8, pub kelvin: i8, pub wbr: i8, pub wbb: i8, pub kleur: i8, pub scherpte: i8, pub licht: i8, pub schaduw: i8, pub ruis: i8, pub iso: i8 }

pub unsafe fn b(a: usize) -> u8 { read_volatile(a as *const u8) }
/// CRC-32 (zelfde als zlib) zonder tabel.
pub unsafe fn crc(a: usize, n: usize) -> u32 { !crc_deel(!0, a, n) }
#[cfg(feature = "snelsom")] static NIB: [u32; 16] = [0, 0x1db71064, 0x3b6e20c8, 0x26d930ac, 0x76dc4190, 0x6b6b51f4, 0x4db26158, 0x5005713c, 0xedb88320, 0xf00f9344, 0xd6d6a3e8, 0xcb61b38c, 0x9b64c2b0, 0x86d3d2d4, 0xa00ae278, 0xbdbdf21c];
/// Tussenstand, om over losse stukken door te rekenen.
#[cfg(feature = "snelsom")] pub unsafe fn crc_deel(begin: u32, a: usize, n: usize) -> u32 {
    let mut c = begin; let mut i = 0; let t = core::ptr::addr_of!(NIB) as *const u32;
    while i < n { c ^= b(a + i) as u32; c = *t.add((c & 15) as usize) ^ c >> 4; c = *t.add((c & 15) as usize) ^ c >> 4; i += 1; }
    c
}
#[cfg(not(feature = "snelsom"))] pub unsafe fn crc_deel(begin: u32, a: usize, n: usize) -> u32 {
    let mut c = begin; let mut i = 0;
    while i < n { c ^= b(a + i) as u32; let mut k = 0; while k < 8 { c = if c & 1 != 0 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }; k += 1; } i += 1; }
    c
}
pub unsafe fn crc_ok(a: usize) -> bool { crc(a, 60) == u32::from_le_bytes([b(a + 60), b(a + 61), b(a + 62), b(a + 63)]) }

/// Aantal plaatsen in de bank op adres `a`. Err(true) = andere versie, Err(false) = geen of kapotte bank.
pub unsafe fn aantal(a: usize) -> Result<usize, bool> {
    if b(a) != b'X' || b(a + 1) != b'P' || b(a + 2) != b'R' || b(a + 3) != b'B' { return Err(false); }
    if b(a + 4) != 2 { return if crc_ok(a) { Err(true) } else { Err(false) }; }
    let n = b(a + 6) as usize;
    if b(a + 5) as usize != REC || n > MAXN || !crc_ok(a) || crc(a + 64, BANKGROOTTE - 64) != u32::from_le_bytes([b(a + 8), b(a + 9), b(a + 10), b(a + 11)]) { Err(false) } else { Ok(n) }
}
/// Vraagt dit recept een halation of grain? Dan is het niet leeg.
#[cfg(feature = "bewerk")] unsafe fn effect(a: usize) -> bool { b(a + 42) | b(a + 44) != 0 }
#[cfg(not(feature = "bewerk"))] unsafe fn effect(_a: usize) -> bool { false }
#[cfg(feature = "ruisuit")] const RUIS_MIN: i8 = RUIS_UIT;
#[cfg(not(feature = "ruisuit"))] const RUIS_MIN: i8 = -2;
fn tussen(v: i8, lo: i8, hi: i8) -> bool { v == LAAT || (v >= lo && v <= hi) }

/// NOISE REDUCTION van een recept. Off = -2 met een 1 op byte 36: een kaart die Off niet kent, neemt dan gewoon -2.
#[cfg(feature = "ruisuit")] pub const RUIS_UIT: i8 = -3;
#[cfg(feature = "ruisuit")] pub unsafe fn ruis(a: usize) -> i8 { let v = b(a + 34) as i8; if v == RUIS_UIT { i8::MIN } else if v == -2 && b(a + 36) == 1 { RUIS_UIT } else { v } }          // -3 zelf bestaat niet in een bestand: afgekeurd, zoals altijd
#[cfg(not(feature = "ruisuit"))] unsafe fn ruis(a: usize) -> i8 { b(a + 34) as i8 }
/// Film van een recept. De onze: byte 24 = de film van de camera waarop ze steunt, byte 37 = nummer 1 tot 9; een kaart die ze niet kent, neemt dan die film.
#[cfg(feature = "films")] pub const FILM_C: i8 = crate::film::CODE as i8;
#[cfg(feature = "films")] pub unsafe fn film(a: usize) -> i8 { let (c, v) = (b(a + 24), b(a + 37)); if v == 0 { if c < 16 || c == LAAT as u8 { c as i8 } else { i8::MIN } } else if v < 10 && crate::film_echt(crate::film::CODE + v) == c { FILM_C + v as i8 } else { i8::MIN } }
/// Leest en controleert het recept op adres `a`; `films` = bit per opslagcode die deze kaart kent (stock + Classic Chrome).
pub unsafe fn lees(a: usize, films: u32) -> Option<Recept> {
    if b(a) != 0x52 || b(a + 1) != 1 || b(a + 2) != 1 || b(a + 3) != 0 || b(a + 4) == 0 || !crc_ok(a) { return None; }
    let v = |o: usize| b(a + o) as i8;
    #[cfg(feature = "films")] let film = film(a);
    #[cfg(not(feature = "films"))] let film = v(24);
    let r = Recept { film, dr: v(25), wb: v(26), kelvin: v(27), wbr: v(28), wbb: v(29), kleur: v(30), scherpte: v(31), licht: v(32), schaduw: v(33), ruis: ruis(a), iso: v(35) };
    #[cfg(feature = "films")] let onze = r.film > FILM_C && r.film <= FILM_C + 9;
    #[cfg(not(feature = "films"))] let onze = false;
    if !onze && r.film != LAAT && (r.film < 0 || r.film > 15 || films >> r.film as u32 & 1 == 0) { return None; }
    if !tussen(r.dr, 0, 3) || !tussen(r.wb, 0, 9) || !tussen(r.kelvin, 0, 30) || !tussen(r.iso, 0, 15) { return None; }
    if r.wbr < -9 || r.wbr > 9 || r.wbb < -9 || r.wbb > 9 { return None; }
    if !tussen(r.kleur, -2, 2) || !tussen(r.scherpte, -2, 2) || !tussen(r.licht, -2, 2) || !tussen(r.schaduw, -2, 2) || !tussen(r.ruis, RUIS_MIN, 2) { return None; }
    if r.wb == 8 && r.kelvin == LAAT { return None; }
    #[cfg(feature = "bewerk")] if b(a + 42) > 3 || b(a + 44) > 3 { return None; }          // halation en grain: 0 = keep, 1 = weak, 2 = strong, 3 = off
    if r.wb == LAAT && (r.wbr != 0 || r.wbb != 0) { return None; }
    if r.film == LAAT && r.dr == LAAT && r.wb == LAAT && r.kelvin == LAAT && r.kleur == LAAT && r.scherpte == LAAT
        && r.licht == LAAT && r.schaduw == LAAT && r.ruis == LAAT && r.iso == LAAT && !effect(a) { return None; }
    Some(r)
}

pub const KLEUR: [u8; 5] = [5, 6, 0, 4, 3];     // -2..+2 -> opslagcode, eigen onderzoek par. 3.2
pub const SCHERPTE: [u8; 5] = [1, 2, 0, 4, 3];
fn tabel(t: &[u8; 5], v: i8) -> u8 { match t.get((v + 2) as usize) { Some(x) => *x, None => 0 } }

/// De 14 instellingen die een CUSTOM-geheugen van de camera bevat (nummer in de getter).
pub const N: usize = 14;
pub const PAR: [u16; N] = [0x48, 0x131, 0x49, 0xfc, 0x4b, 0x103, 0x3d, 0x130, 0xf8, 0x39, 0x100, 0x43, 0x4a, 0xfe];
/// Opslagcode die het recept voor instelling i vraagt; None = laten zoals ze is.
pub fn code(r: &Recept, i: usize) -> Option<u8> {
    let f = |v: i8, c: u8| if v == LAAT { None } else { Some(c) };
    match i {
        0 => f(r.kleur, tabel(&KLEUR, r.kleur)),
        1 => f(r.kelvin, r.kelvin as u8),
        2 => f(r.scherpte, tabel(&SCHERPTE, r.scherpte)),
        4 => f(r.schaduw, 2i8.wrapping_sub(r.schaduw) as u8),
        5 => f(r.iso, r.iso as u8),
        6 => f(r.film, r.film as u8),
        7 => f(r.wb, r.wb as u8),
        8 => f(r.iso, 1),
        #[cfg(feature = "ruisuit")] 9 if r.ruis == RUIS_UIT => Some(crate::ruis::UIT),
        9 => f(r.ruis, r.ruis.wrapping_add(2) as u8),
        11 => f(r.dr, r.dr as u8),
        12 => f(r.licht, 2i8.wrapping_sub(r.licht) as u8),
        _ => None,
    }
}
