//! Gegevens van de camera (enkel lezen) en de tekenlaag: vakken, beelden, teksten en vlakken op het scherm.
#![allow(dead_code)]
use core::ptr::{read_volatile, write_volatile};
pub unsafe fn r32(a: u32) -> u32 { read_volatile(a as *const u32) }
pub unsafe fn r16(a: u32) -> u32 { read_volatile(a as *const u16) as u32 }
pub unsafe fn r8(a: u32) -> u32 { read_volatile(a as *const u8) as u32 }
pub unsafe fn w32(a: u32, v: u32) { write_volatile(a as *mut u32, v) }

/// momentopname van de instellingen, de lichtmeting en de toestand waarmee dit beeld getekend wordt
pub unsafe fn inst(o: u32) -> u32 { r32(r32(0x9d59e4) + o) }
pub unsafe fn meting(o: u32) -> u32 { r32(0x9d597c) + o }
pub unsafe fn toestand(o: u32) -> u32 { r32(r32(0x9d5978) + o) }
/// schakelaars van het scherm (0x12aef50 + o)
pub const SCH: u32 = 0x12aef50;
pub unsafe fn sch(a: u32) -> u32 { r32(a) }

pub const PANORAMA: u32 = 0x1d; pub const P: u32 = 0x1e; pub const S: u32 = 0x1f; pub const A: u32 = 0x20; pub const M: u32 = 0x21; pub const FILM: u32 = 0x29;
pub unsafe fn stand() -> u32 { inst(4) }
pub unsafe fn weergave() -> u32 { inst(0x17c) }          // 0 STANDARD, 4 INFO, 6 CUSTOM
pub unsafe fn info() -> bool { weergave() == 4 }
pub unsafe fn optisch() -> bool { inst(0x1b0) == 2 }
/// opnamebeeld in STANDARD of CUSTOM, op het lcd of in de elektronische zoeker (niet bij film)
pub unsafe fn strook() -> bool { toestand(0x3470) == 3 && matches!(weergave(), 0 | 6) && inst(0x1b0) < 2 && stand() != FILM }
/// ons CUSTOM-scherm
pub unsafe fn custom() -> bool { strook() && weergave() == 6 && stand() != PANORAMA }
/// geen contact met een objectief: het diafragma is onbekend
pub unsafe fn kaal() -> bool { toestand(0x37c4) == 0 }
/// automatische ISO?
pub unsafe fn iso_auto() -> bool { matches!(inst(0x124), 0..=4 | 0x1c) }

/// Adres van een functie van Fujifilm als los woord in onze code: zet een ander module die functie over naar eigen code, dan volgt de onze vanzelf (module.py, omzetten).
macro_rules! adres { ($a:expr) => { { #[link_section = ".rodata.camera"] static A: usize = $a; core::ptr::read_volatile(core::ptr::addr_of!(A)) } } }
macro_rules! camera { ($a:expr, fn($($t:ty),*) $(-> $r:ty)?) => { core::mem::transmute::<usize, unsafe extern "C" fn($($t),*) $(-> $r)?>(adres!($a)) } }
/// laag waarop getekend wordt; geeft de vorige terug
pub unsafe fn laag(n: u32) -> u32 { let v = r32(0x12af19c); camera!(0x1432574, fn(u32))(n); v }
pub unsafe fn inkt(k: u32, d: u32, r: u32, rd: u32) { camera!(0x145b270, fn(u32, u32, u32, u32))(k, d, r, rd) }
/// een van de 113 kleurstijlen (kleur, dekking, rand, dekking van de rand)
pub unsafe fn stijl(n: u32) { camera!(0x145d250, fn(u32))(n) }
pub unsafe fn beeld(x: i32, y: i32, n: u32) { camera!(0x1433110, fn(i32, i32, u32, u32))(x as i16 as i32, y as i16 as i32, 0xff00_0000 | n, 1) }
pub unsafe fn beeld_maat(x: i32, y: i32, b: i32, h: i32, n: u32) { camera!(0x1432cac, fn(i32, i32, i32, i32, u32))(x, y, b, h, n) }
pub unsafe fn beeld_cel(x: i32, y: i32, n: u32) { camera!(0x1433604, fn(i32, i32, u32))(x, y, 0xff00_0000 | n) }
pub unsafe fn tekst(p: u32, x: i32, y: i32, b: i32, h: i32) { camera!(0x14328fc, fn(u32, i32, i32, i32, i32))(p, x, y, b, h) }
/// gevuld vlak van (x0, y0) tot en met (x1, y1)
pub unsafe fn vlak(x0: i32, y0: i32, x1: i32, y1: i32, laag: u32, kleur: u32, dekking: u32) { camera!(0x14325a8, fn(i32, i32, i32, i32, u32, u32, u32))(x0, y0, x1, y1, laag, kleur, dekking) }
/// hetzelfde in cellen van 20 x 24
pub unsafe fn vlak_cel(x0: i32, y0: i32, x1: i32, y1: i32, laag: u32, kleur: u32, dekking: u32) { camera!(0x14327ec, fn(i32, i32, i32, i32, u32, u32, u32))(x0, y0, x1, y1, laag, kleur, dekking) }
/// donkere rand rond wat volgt (los op het beeld) of niet (op een vlak)
pub unsafe fn rand(aan: bool) { if aan { camera!(0x143234c, fn())() } else { camera!(0x143232c, fn())() } }
pub unsafe fn pen_bewaar() { camera!(0x1432284, fn())() }
pub unsafe fn pen_terug() { camera!(0x1432274, fn())() }
pub unsafe fn breedte(n: u32) -> i32 { camera!(0x148c4b0, fn(u32) -> i32)(0xff00_0000 | n) as i16 as i32 }
pub unsafe fn hoogte(n: u32) -> i32 { camera!(0x148c51c, fn(u32) -> i32)(0xff00_0000 | n) as i16 as i32 }

/// Beelden van Fujifilm waarvoor STANDARD en CUSTOM een eigen tekening hebben. De eerste 14: cijfers 0-9, seconden, punt tijd, punt diafragma, F.
pub static PAREN: [[u16; 2]; 27] = [[1351, 1684], [1352, 1685], [1353, 1686], [1354, 1687], [1355, 1688], [1356, 1689], [1357, 1691], [1358, 1695], [1359, 1712], [1360, 1713], [1361, 647], [1362, 675], [1363, 679], [1214, 681],
    [1295, 682], [1296, 683], [1297, 687], [1298, 1482], [135, 1491], [1312, 1787], [1174, 1789], [1313, 1946], [2063, 2031], [2064, 2032], [1209, 2033], [1294, 2034], [1292, 2035]];
pub fn eigen(n: u32) -> u32 { for p in &PAREN { if p[0] as u32 == n { return p[1] as u32; } } n }

/// Adressen van onze andere modules (verhoudingen, 4:3 preview, films). Als losse woorden, zodat module start ze kan verhuizen.
#[no_mangle]
#[link_section = ".ingang.adressen"]
static ANDERE: [u32; 3] = [0x8e0c00, 0x8e0f80, 0x8cd340];
pub unsafe fn ander(i: usize) -> u32 { read_volatile((core::ptr::addr_of!(ANDERE) as *const u32).add(i)) }
