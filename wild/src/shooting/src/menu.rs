//! Instelscherm achter Disp. custom setting > EVF/LCD: 35 rijen, zeven per blad, in de stijl van het gewone menu. De camera beweegt de cursor (haar lijst op 0x774560 is langer gemaakt);
//! OK of rechts kiest de volgende waarde, links of BACK sluit. Bij film en voor de optische zoeker blijft de lijst van Fujifilm.
use crate::basis::*;
use crate::keus::*;
const KNOOP: u32 = 0x9d1254; const CURSOR: u32 = 0x9d1258; const EVFLCD: u32 = 0x77454c; const EIGEN: u32 = 0x40;
#[derive(Clone, Copy)]
pub enum Soort { Bit(crate::keus::Bit, &'static [&'static [u16]]), Nat(usize), Hist, Indeling, Reset, Hulp, Zoeker(u32), Open }
macro_rules! w { ($s:expr) => { { const N: usize = $s.len(); static T: [u16; N + 1] = { let b = $s.as_bytes(); let mut t = [0u16; N + 1]; let mut i = 0; while i < N { t[i] = b[i] as u16; i += 1; } t }; &T as &'static [u16] } } }
pub struct Rij { pub naam: &'static [u16], pub s: Soort }
macro_rules! rij { ($n:expr, $s:expr) => { Rij { naam: w!($n), s: $s } } }
unsafe fn rijen() -> &'static [Rij] {
    macro_rules! uit_aan { () => { &[w!("Off"), w!("On")] } }
    static R: [Rij; 35] = [rij!("Standard: level", Soort::Bit(S_LEVEL, uit_aan!())), rij!("Standard: battery", Soort::Bit(S_BAT, uit_aan!())), rij!("Standard: scale", Soort::Bit(S_SCHAAL, uit_aan!())), rij!("Standard: text size", Soort::Bit(S_MAAT, &[w!("Medium"), w!("Small"), w!("Large")])), rij!("Custom layout", Soort::Indeling),
        rij!("Shutter speed", Soort::Bit(TIJD, uit_aan!())), rij!("Aperture", Soort::Bit(DIAF, uit_aan!())), rij!("ISO", Soort::Bit(ISO, uit_aan!())), rij!("Values place", Soort::Bit(MIDDEN, &[w!("Left"), w!("Centre")])),
        rij!("Values size", Soort::Bit(KLEIN, &[w!("Large"), w!("Small")])), rij!("Exposure value", Soort::Bit(EV, uit_aan!())), rij!("Exposure scale", Soort::Bit(SCHAAL, &[w!("Off"), w!("Bottom"), w!("Left")])),
        rij!("Shooting mode", Soort::Bit(LETTER, uit_aan!())), rij!("Metering", Soort::Nat(METING)), rij!("Film simulation", Soort::Nat(N_FILM)), rij!("Image quality", Soort::Bit(KWAL, uit_aan!())),
        rij!("White balance", Soort::Nat(WB)), rij!("Dynamic range", Soort::Nat(DR)), rij!("Image size", Soort::Nat(MAAT)), rij!("Frames remaining", Soort::Nat(BEELDEN)), rij!("Battery level", Soort::Nat(BATTERIJ)),
        rij!("Frames and battery", Soort::Bit(BOVEN, &[w!("Bottom"), w!("Top")])),
        rij!("Histogram", Soort::Hist), rij!("Histogram place", Soort::Bit(H_PLAATS, &[w!("Top right"), w!("Top left"), w!("Bottom right"), w!("Bottom left")])), rij!("Framing guideline", Soort::Nat(LIJNEN)),
        rij!("Electronic level", Soort::Nat(LEVEL)), rij!("MF scale", Soort::Nat(MF_SCHAAL)), rij!("AF scale", Soort::Nat(AF_SCHAAL)), rij!("MF sign", Soort::Bit(MF, uit_aan!())),
        rij!("AF frame", Soort::Bit(KADER, &[w!("Half press"), w!("On")])), rij!("Flash", Soort::Nat(FLITS)), rij!("Drive and macro", Soort::Bit(DRIVE, uit_aan!())), rij!("Reset custom", Soort::Reset),
        rij!("OVF frame distance", Soort::Bit(O_AFSTAND, &[w!("Auto"), w!("1 m"), w!("1.5 m"), w!("2 m"), w!("3 m"), w!("5 m"), w!("Infinity"), w!("Off")])), rij!("Focus aid", Soort::Hulp)];
    if ovf_er() { &R } else { &R[..33] }
}
/// rij nummer i van de lijst; zonder deel 1024 bestaat Text size (rij 3) niet
unsafe fn rij_van(i: usize) -> Option<&'static Rij> { rijen().get(if !deel(1024) && i >= 3 { i + 1 } else { i }) }
unsafe fn aantal() -> usize { rijen().len() - !deel(1024) as usize }
/// welke van de drie indelingen staat er nu; 3 = zelf gemaakt
pub unsafe fn indeling() -> usize {
    let mut m = 0; for i in 0..13 { m |= (nat(i) as u32) << i; } let v = woord() & !APART;
    (0..3).find(|i| core::ptr::read_volatile(&INDELING[*i][0]) == v && INDELING[*i][1] & 0x1fff == m).unwrap_or(3)
}
pub unsafe fn zet_nat(i: usize, toon: bool) { if nat(i) != toon { camera!(0x79ac60, fn(u32, u32, u32))(NAT[i % 14].2 as u32, !toon as u32, 0); } }
pub unsafe fn zet_indeling(i: usize) { let q = &INDELING[i % 3]; let v = woord() & APART | core::ptr::read_volatile(&q[0]); for k in 0..13 { zet_nat(k, q[1] >> k & 1 != 0); } bewaar(v); }
pub unsafe fn volgende(b: crate::keus::Bit, n: usize) { let v = woord(); let nu = uit(v, b); let na = if nu as usize + 1 < n { nu + 1 } else { 0 }; bewaar(v & !(((1 << b.1) - 1) << b.0) | na << b.0); }
pub unsafe fn film_stand() -> bool { r32(0x9cb300) == 0x29 }

/// OK of rechts in DISP. CUSTOM SETTING (in de plaats van de oproep van 0xf1423c op 0xe8eb28)
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn menu_ok() {
    let k = r32(KNOOP); let id = r32(r32(k + 0x14) + 8 * r32(CURSOR));
    if k != EVFLCD || id < EIGEN || id >= EIGEN + 35 { camera!(0xf1423c, fn())(); return; }
    match rij_van((id - EIGEN) as usize).map(|r| r.s) {
        Some(Soort::Bit(b, t)) => volgende(b, t.len()), Some(Soort::Zoeker(_) | Soort::Open) => {} Some(Soort::Hulp) => volgende(hulp_plek(), 2), Some(Soort::Nat(i)) => { zet_nat(i, !nat(i)); if r32(0x9cafb4) == 0 { bewaar(woord()); } }
        Some(Soort::Hist) => if !nat(HIST) { let v = woord(); zet_nat(HIST, true); bewaar(v & !(1 << H_GROOT.0)); } else if !aan(H_GROOT) { bewaar(woord() | 1 << H_GROOT.0); } else { zet_nat(HIST, false); },
        Some(Soort::Indeling) => zet_indeling(match indeling() { 3 => 0, i => (i + 1) % 3 }), Some(Soort::Reset) => zet_indeling(0), None => {}
    }
    // zelfde einde als 0xf1423c (0xf14be4): zonder deze twee vroeg niemand een nieuw scherm en bleef in STANDARD de oude waarde staan (wild-14)
    camera!(0xf0c288, fn(u32))(0x50c); camera!(0xf0bbf8, fn(u32))(9);
}
/// Welke rijen zichtbaar zijn (in de plaats van de oproep van 0xf0f680 op 0xf20160): bij foto's op EVF/LCD enkel de onze, bij film en in de optische zoeker die van Fujifilm
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn menu_rijen() {
    let zet = |id: u32, v: u32| camera!(0xf0f2c8, fn(u32, u32, u32))(0x6b, id, v); let ons = r32(KNOOP) == EVFLCD; let film = film_stand(); let n = aantal() as u32;
    if !ons || film { camera!(0xf0f680, fn())(); if ons { for i in 0..35 { zet(EIGEN + i, 2); } } return; }
    for i in 0..0x16 { zet(i, 2); } for i in 0..35 { zet(EIGEN + i, if i < n { 0 } else { 2 }); }
}

pub unsafe fn kleur(k: u32) { inkt(k, 0xff, 0, 0) }
/// eigen tekst in het lettertype en de maat van het menu; x < 0 = rechts gelijk op -x. Zo tekent onze receptenlijst ook.
pub unsafe fn zin(t: &[u16], x: i32, rij: i32) {
    const STIJL: u32 = 0x12b9830; const PROC: i32 = 84; let p = t.as_ptr(); let mut b = 0u16;
    if x < 0 { let f = camera!(0x1487c1c, fn(*const u16, i32, i32, i32, i32, i32, u32, u32, u32, u32, *mut u16, u32) -> i32); if f(p, 36 * PROC / 100, 36, 0, 0, 0, 0, 0, 0, 0, &mut b, 0) == 0 { return; } }
    let x = if x < 0 { -x - core::ptr::read_volatile(&b) as i32 } else { x };
    camera!(0x14872cc, fn())(); let zet = camera!(0x14872f0, fn(u32, i32, u32)); zet(0x1433aa8, x, 0); zet(0x1433aa4, (rij - 1) * 24, 0);
    core::ptr::write_volatile((STIJL + 0x16) as *mut u16, PROC as u16); camera!(0x14892f4, fn(*const u16, u32, u32, u32) -> i32)(p, 2, 0xffff, 0xffff); camera!(0x14872a8, fn())();
}
pub unsafe fn cel(x: i32, y: i32, n: u32) { camera!(0x1433604, fn(i32, i32, u32))(x, y, n) }
/// het scherm (in de plaats van 0x1443104); de lijst van Fujifilm tekent wild-menu zelf
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn menu_scherm() {
    if toestand(0x5b1c) != 0 || r32(0x128b5d8) == 0x29 { camera!(0x1443104, fn())(); return; }
    let v = laag(0x11); #[allow(non_snake_case)] let ICN = 0xff00_0000u32; let n = aantal(); let k = (r32(0x128b05c) as usize).min(n - 1); let blad = k / 7;
    vlak_cel(1, 1, 0x20, 0x14, 0x12, 0, 0xff); kleur(0x5d); cel(5, 1, 0x129); laag(0x11); cel(4, 3, ICN | 0xaa);
    laag(0xf); let y = 4 + 2 * (k - 7 * blad) as i32; cel(5, y, r32(0x142d914 + camera!(0x1450bf4, fn(u32) -> u32)(0) * 8)); laag(0xd); kleur(100); cel(5, y, ICN | 0x5a2); cel(0x20, y, ICN | 0x5a1);
    for i in 0..7 {
        let q = match rij_van(7 * blad + i) { Some(q) => q, None => break }; let y = 4 + 2 * i as i32; laag(0xd); kleur(if 7 * blad + i == k { 7 } else { 0x5a });
        zin(if matches!(q.s, Soort::Hulp) && deel(32) { w!("OVF focus aid") } else { q.naam }, 100, y);
        let t: &[u16] = match q.s {
            Soort::Bit(b, t) => t[(keus(b) as usize).min(t.len() - 1)], Soort::Nat(i) => if nat(i) { w!("On") } else { w!("Off") }, Soort::Hist => if !nat(HIST) { w!("Off") } else if aan(H_GROOT) { w!("Large") } else { w!("Small") },
            Soort::Indeling => match indeling() { 0 => w!("Full"), 1 => w!("Info"), 2 => w!("Quiet"), _ => w!("Own") }, Soort::Reset | Soort::Zoeker(_) | Soort::Open => continue, Soort::Hulp => if aan(hulp_plek()) { w!("On") } else { w!("Off") },
        };
        zin(t, -620, y);
    }
    laag(0xd); kleur(0x63); if blad > 0 { cel(0x12, 3, ICN | 0x5c9); } if 7 * blad + 7 < n { cel(0x12, 0x12, ICN | 0x58b); }
    laag(0xf);
    camera!(0x1459acc, fn(u32, u32, u32))(0x13a, 1, 0x13); laag(v);
}
