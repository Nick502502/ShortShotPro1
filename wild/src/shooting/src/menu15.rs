//! Display custom setting per weergave: eerst kiezen (Standard view, Custom view, Optical finder), dan enkel de rijen van die weergave, met haar naam bovenaan. Het zijn echte bladen in het menu van de camera:
//! zij doet zelf BACK (een stap terug), de cursor en het onthouden van de plaats. De bladen en lijsten zet module.py klaar (0x8f3400); de volgorde hier moet dezelfde zijn.
//! De keuze zelf is de lijst OVF | EVF/LCD van 3.82 met drie regels; enkel het tekenen is van ons. Bij film toont Custom view wat 3.82 daar toont.
use crate::basis::*;
use crate::keus::*;
use crate::menu::*;
const KNOOP: u32 = 0x9d1254; const CURSOR: u32 = 0x9d1258;
/// bladen: keuze (was de lijst OVF | EVF/LCD), Standard (nieuw), Custom (was EVF/LCD), Optical finder (was OVF)
const BLAD: [u32; 4] = [0x77924c, 0x8f3400, 0x77454c, 0x778c3c];
/// nummer van de eerste eigen rij van elk blad in de lijst van de camera
const EERSTE: [u32; 4] = [0x30, 0x40, 0x50, 0x70];
/// zonder dit merk is de rij Lens name onzichtbaar, zoals in deze versie
const LENS: u32 = 0x8d2b00; const LENS_MERK: u32 = 0x534e_454c;
unsafe fn blad() -> Option<usize> { let k = r32(KNOOP); (0..4).find(|i| core::ptr::read_volatile(&BLAD[*i]) == k) }
macro_rules! rij { ($n:expr, $s:expr) => { Rij { naam: w!($n), s: $s } } }
unsafe fn rijen(b: usize) -> &'static [Rij] {
    macro_rules! uit_aan { () => { &[w!("Off"), w!("On")] } }
    static KIES: [Rij; 3] = [rij!("Standard view", Soort::Open), rij!("Custom view", Soort::Open), rij!("Optical finder", Soort::Open)];
    static STD: [Rij; 4] = [rij!("Exposure scale", Soort::Bit(S_SCHAAL, uit_aan!())), rij!("Electronic level", Soort::Bit(S_LEVEL, uit_aan!())), rij!("Battery level", Soort::Bit(S_BAT, uit_aan!())), rij!("Text size", Soort::Bit(S_MAAT, &[w!("Medium"), w!("Small"), w!("Large")]))];
    static CUST: [Rij; 30] = [rij!("Layout", Soort::Indeling), rij!("Shutter speed", Soort::Bit(TIJD, uit_aan!())), rij!("Aperture", Soort::Bit(DIAF, uit_aan!())), rij!("ISO", Soort::Bit(ISO, uit_aan!())), rij!("Values place", Soort::Bit(MIDDEN, &[w!("Left"), w!("Centre")])),
        rij!("Values size", Soort::Bit(KLEIN, &[w!("Large"), w!("Small")])), rij!("Exposure value", Soort::Bit(EV, uit_aan!())), rij!("Exposure scale", Soort::Bit(SCHAAL, &[w!("Off"), w!("Bottom"), w!("Left")])),
        rij!("Shooting mode", Soort::Bit(LETTER, uit_aan!())), rij!("Metering", Soort::Nat(METING)), rij!("Film simulation", Soort::Nat(N_FILM)), rij!("Image quality", Soort::Bit(KWAL, uit_aan!())),
        rij!("White balance", Soort::Nat(WB)), rij!("Dynamic range", Soort::Nat(DR)), rij!("Image size", Soort::Nat(MAAT)), rij!("Frames remaining", Soort::Nat(BEELDEN)), rij!("Battery level", Soort::Nat(BATTERIJ)),
        rij!("Frames and battery", Soort::Bit(BOVEN, &[w!("Bottom"), w!("Top")])), rij!("Histogram", Soort::Hist), rij!("Histogram place", Soort::Bit(H_PLAATS, &[w!("Top right"), w!("Top left"), w!("Bottom right"), w!("Bottom left")])),
        rij!("Framing guideline", Soort::Nat(LIJNEN)), rij!("Electronic level", Soort::Nat(LEVEL)), rij!("MF scale", Soort::Nat(MF_SCHAAL)), rij!("AF scale", Soort::Nat(AF_SCHAAL)), rij!("MF sign", Soort::Bit(MF, uit_aan!())),
        rij!("AF frame", Soort::Bit(KADER, &[w!("Half press"), w!("On")])), rij!("Flash", Soort::Nat(FLITS)), rij!("Drive and macro", Soort::Bit(DRIVE, uit_aan!())), rij!("Lens name", Soort::Bit(LENSNAAM, uit_aan!())), rij!("Reset custom view", Soort::Reset)];
    // instellingen 0x83 tot 0x91 van 3.82: wat CUSTOM in de optische zoeker toont (0 = tonen)
    static ZOEK: [Rij; 17] = [rij!("Frame distance", Soort::Bit(O_AFSTAND, &[w!("Auto"), w!("1 m"), w!("1.5 m"), w!("2 m"), w!("3 m"), w!("5 m"), w!("Infinity"), w!("Off")])), rij!("Focus aid", Soort::Hulp),
        rij!("Framing guideline", Soort::Zoeker(0x85)), rij!("Electronic level", Soort::Zoeker(0x87)), rij!("Histogram", Soort::Zoeker(0x88)), rij!("Shutter, aperture, ISO", Soort::Zoeker(0x86)), rij!("Exposure scale", Soort::Zoeker(0x91)),
        rij!("Metering", Soort::Zoeker(0x8d)), rij!("Film simulation", Soort::Zoeker(0x8f)), rij!("White balance", Soort::Zoeker(0x89)), rij!("Dynamic range", Soort::Zoeker(0x90)), rij!("Image size and quality", Soort::Zoeker(0x84)),
        rij!("Frames remaining", Soort::Zoeker(0x83)), rij!("Battery level", Soort::Zoeker(0x8c)), rij!("MF scale", Soort::Zoeker(0x8b)), rij!("AF scale", Soort::Zoeker(0x8a)), rij!("Flash", Soort::Zoeker(0x8e))];
    match b { 0 => &KIES, 1 => &STD, 2 => &CUST, _ => &ZOEK }
}
const LENSRIJ: usize = 28;
unsafe fn lens_er() -> bool { r32(LENS) == LENS_MERK }
/// rij i zoals ze op het blad staat; Lens name is onzichtbaar, dan schuift Reset op
unsafe fn rij_nr(b: usize, i: usize) -> &'static Rij { let r = rijen(b); &r[(if b == 2 && i >= LENSRIJ && !lens_er() { i + 1 } else { i }) % r.len()] }
unsafe fn aantal(b: usize) -> usize { let n = rijen(b).len(); if b == 2 && !lens_er() { n - 1 } else { n } }
unsafe fn zoeker_aan(n: u32) -> bool { camera!(0x793048, fn(u32, u32) -> u32)(n, 0) == 0 }

/// OK of rechts
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn menu15_ok() {
    let b = match blad() { Some(b) => b, None => { camera!(0xf1423c, fn())(); return; } };
    let id = r32(r32(r32(KNOOP) + 0x14) + 8 * r32(CURSOR)); let i = id.wrapping_sub(EERSTE[b]) as usize;
    if i >= aantal(b) { if b == 2 { camera!(0xf1423c, fn())(); } return; }
    match rij_nr(b, i).s {
        Soort::Open => {}
        Soort::Bit(b, t) => volgende(b, t.len()), Soort::Hulp => volgende(hulp_plek(), 2), Soort::Nat(i) => { zet_nat(i, !nat(i)); if r32(0x9cafb4) == 0 { bewaar(woord()); } }
        Soort::Hist => if !nat(HIST) { let v = woord(); zet_nat(HIST, true); bewaar(v & !(1 << H_GROOT.0)); } else if !aan(H_GROOT) { bewaar(woord() | 1 << H_GROOT.0); } else { zet_nat(HIST, false); },
        Soort::Indeling => zet_indeling(match indeling() { 3 => 0, i => (i + 1) % 3 }), Soort::Reset => zet_indeling(0),
        Soort::Zoeker(n) => { let v = zoeker_aan(n) as u32; camera!(0x79ac60, fn(u32, u32, u32))(n, v, 0); }
    }
    camera!(0xf0c288, fn(u32))(0x50c); camera!(0xf0bbf8, fn(u32))(9);
}
/// welke rijen van het blad zichtbaar zijn (0 = ja, 2 = nee)
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn menu15_rijen() {
    let zet = |id: u32, v: u32| camera!(0xf0f2c8, fn(u32, u32, u32))(0x6b, id, v); let film = film_stand();
    let b = match blad() { Some(b) if b > 0 => b, _ => { camera!(0xf0f680, fn())(); return; } }; let n = aantal(b);
    if b == 2 { if film { camera!(0xf0f680, fn())(); } else { for i in 0..0x16 { zet(i, 2); } } }
    for i in 0..rijen(b).len() { zet(EERSTE[b] + i as u32, if i >= n || film && b == 2 { 2 } else { 0 }); }
}
/// scherm van het gewone menu: staat de keuze open, dan ons blad, anders het menu zelf (in de plaats van het adres op 0x1430758)
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn menu15_hoofd() { if r32(KNOOP) == BLAD[0] { menu15_scherm(); } else { camera!(0x157117c, fn())(); } }
/// hetzelfde voor het menu van film (adres op 0x1430760)
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn menu15_film() { if r32(KNOOP) == BLAD[0] { menu15_scherm(); } else { camera!(0x1570bc4, fn())(); } }
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn menu15_scherm() {
    let b = match blad() { Some(b) if !(b == 2 && (toestand(0x5b1c) != 0 || r32(0x128b5d8) == 0x29)) => b, _ => { camera!(0x1443104, fn())(); return; } };
    let v = laag(0x11); #[allow(non_snake_case)] let ICN = 0xff00_0000u32; let n = aantal(b); let k = (r32(if b == 0 { CURSOR } else { 0x128b05c }) as usize).min(n - 1); let q0 = k / 7;
    vlak_cel(1, 1, 0x20, 0x14, 0x12, 0, 0xff); kleur(0x5d); if b == 0 { cel(5, 1, 0x129); } else { laag(0xd); kleur(0x5d); zin(rijen(0)[b - 1].naam, 80, 1); } laag(0x11); cel(4, 3, ICN | 0xaa);
    laag(0xf); let y = 4 + 2 * (k - 7 * q0) as i32; cel(5, y, r32(0x142d914 + camera!(0x1450bf4, fn(u32) -> u32)(0) * 8)); laag(0xd); kleur(100); cel(5, y, ICN | 0x5a2); cel(0x20, y, ICN | 0x5a1);
    for i in 0..7 {
        let j = 7 * q0 + i; if j >= n { break; } let q = rij_nr(b, j); let y = 4 + 2 * i as i32; laag(0xd); kleur(if j == k { 7 } else { 0x5a });
        zin(q.naam, 100, y); let oa = |v: bool| -> &'static [u16] { if v { w!("On") } else { w!("Off") } };
        let t: &[u16] = match q.s {
            Soort::Bit(b, t) => { let i = keus(b) as usize; t[if i < t.len() { i } else { 0 }] } Soort::Nat(i) => oa(nat(i)), Soort::Hist => if !nat(HIST) { w!("Off") } else if aan(H_GROOT) { w!("Large") } else { w!("Small") }, Soort::Hulp => oa(aan(hulp_plek())),
            Soort::Indeling => match indeling() { 0 => w!("Full"), 1 => w!("Info"), 2 => w!("Quiet"), _ => w!("Own") }, Soort::Zoeker(n) => oa(zoeker_aan(n)), Soort::Open => w!(">"), Soort::Reset => continue,
        };
        zin(t, -620, y);
    }
    laag(0xd); kleur(0x63); if q0 > 0 { cel(0x12, 3, ICN | 0x5c9); } if 7 * q0 + 7 < n { cel(0x12, 0x12, ICN | 0x58b); }
    laag(0xf);
    camera!(0x1459acc, fn(u32, u32, u32))(0x13a, 1, 0x13); laag(v);
}
