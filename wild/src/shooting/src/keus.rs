//! Onze eigen keuzes voor STANDARD en CUSTOM. Ze staan in het instellingenblok van de camera (0x9caf04), op acht bytes die geen enkele lezer of zetter van 3.82 gebruikt (0xb0-0xb7);
//! de camera bewaart dat blok zelf (0x9caf14, 0xc0 bytes). Geen kaart nodig. De vinkjes van DISP. CUSTOM SETTING zelf blijven de bits van Fujifilm: 0 = tonen.
use crate::basis::*;
use core::ptr::{addr_of, read_volatile, write_volatile};
/// welke delen van deze module aan staan (module.py vult dit in): 1 CUSTOM instelbaar, 2 balk weg in STANDARD, 4 level en batterij in STANDARD, 8 standletter weg in STANDARD;
/// custom15: 16 balk doorzichtig met waterpas, 32 scherptebalkje enkel in de optische zoeker en begint Off, 64 sluitertijd altijd, 128 ISO A+bovengrens, 256 MF weg in STANDARD, 512 batterij bij half indrukken, 1024 letters van STANDARD kleiner, 2048 instellijst per weergave
#[no_mangle]
#[link_section = ".ingang.adressen"]
static DELEN: u32 = 4095;
pub unsafe fn deel(n: u32) -> bool { read_volatile(addr_of!(DELEN)) & n != 0 }

const BLOK: u32 = 0x9caf04; const MERK: u32 = 0xb0; const WAARDE: u32 = 0xb4; const TEKEN: u32 = 0x3134_4343;          // 'CC41'
// plaats van elke keuze in het woord: (bit, aantal bits)
pub type Bit = (u32, u32);
pub const S_LEVEL: Bit = (0, 1); pub const S_BAT: Bit = (1, 1); pub const TIJD: Bit = (2, 1); pub const DIAF: Bit = (3, 1); pub const ISO: Bit = (4, 1); pub const MIDDEN: Bit = (5, 1); pub const KLEIN: Bit = (6, 1);
pub const EV: Bit = (7, 1); pub const SCHAAL: Bit = (8, 2); pub const LETTER: Bit = (10, 1); pub const KWAL: Bit = (11, 1); pub const H_GROOT: Bit = (12, 1); pub const H_PLAATS: Bit = (13, 2); pub const BOVEN: Bit = (15, 1);
pub const KADER: Bit = (17, 1); pub const DRIVE: Bit = (18, 1); pub const MF: Bit = (19, 1); pub const O_AFSTAND: Bit = (20, 3); pub const O_HULP: Bit = (23, 1); pub const S_SCHAAL: Bit = (24, 1); /// OVF focus aid van wild-15: een nieuwe plaats, want op bit 23 bewaarde wild-14 bij iedereen On, ook zonder dat iemand dat koos
pub const O_HULP15: Bit = (25, 1); /// letters van de onderbalk van STANDARD: 0 Medium (28, ook voor wie van wild-14 komt), 1 Small (26), 2 Large (32)
pub const LENSNAAM: Bit = (16, 1); pub const S_MAAT: Bit = (26, 2);          // bit 16 was de donkere strook bovenaan (gewoon weg)
const fn z(b: Bit, v: u32) -> u32 { v << b.0 }
/// indeling waarmee CUSTOM begint en die Reset teruggeeft: Full, de plaatsen van nu
pub const BEGIN: u32 = z(S_BAT, 1) | z(TIJD, 1) | z(DIAF, 1) | z(ISO, 1) | z(EV, 1) | z(SCHAAL, 1) | z(KWAL, 1) | z(KADER, 1) | z(DRIVE, 1) | z(MF, 1) | z(O_HULP, 1);
/// wat niet bij de indeling van CUSTOM hoort: STANDARD en de optische zoeker
pub const APART: u32 = z(S_SCHAAL, 1) | z(S_LEVEL, 1) | z(S_BAT, 1) | z(O_AFSTAND, 7) | z(O_HULP, 1) | z(O_HULP15, 1) | z(S_MAAT, 3) | z(LENSNAAM, 1);
pub unsafe fn hulp_plek() -> Bit { if deel(32) { O_HULP15 } else { O_HULP } }
/// de drie indelingen: ons woord (zonder APART) en de vinkjes van Fujifilm die aan staan (bit i = NAT[i])
pub static INDELING: [[u32; 2]; 3] = [[BEGIN & !APART, 0x3fff],
    [z(TIJD, 1) | z(DIAF, 1) | z(ISO, 1) | z(MIDDEN, 1) | z(KLEIN, 1) | z(EV, 1) | z(H_PLAATS, 2) | z(BOVEN, 1) | z(KADER, 1) | z(DRIVE, 1) | z(MF, 1), 1 << N_FILM | 1 << BEELDEN | 1 << BATTERIJ | 1 << HIST | 1 << FLITS],
    [z(TIJD, 1) | z(DIAF, 1) | z(ISO, 1) | z(MIDDEN, 1) | z(KLEIN, 1) | z(KADER, 1), 0]];
/// vinkjes van EVF/LCD in DISP. CUSTOM SETTING: (byte in het blok, bit, instelling)
pub static NAT: [(u8, u8, u8); 14] = [(0x5c, 7, 0x6e), (0x5b, 7, 0x70), (0x5a, 5, 0x73), (0x5b, 6, 0x74), (0x5c, 6, 0x71), (0x5a, 7, 0x76), (0x5d, 6, 0x77), (0x59, 7, 0x72), (0x5d, 5, 0x78), (0x5e, 5, 0x79), (0x5b, 5, 0x6c), (0x5a, 6, 0x6d), (0x5e, 6, 0x75), (0x5c, 5, 0x6f)];
pub const LIJNEN: usize = 0; pub const LEVEL: usize = 1; pub const AF_SCHAAL: usize = 2; pub const MF_SCHAAL: usize = 3; pub const HIST: usize = 4; pub const METING: usize = 5; pub const FLITS: usize = 6; pub const WB: usize = 7;
pub const N_FILM: usize = 8; pub const DR: usize = 9; pub const BEELDEN: usize = 10; pub const MAAT: usize = 11; pub const BATTERIJ: usize = 12; pub const WAARDEN: usize = 13;

pub unsafe fn nat(i: usize) -> bool { let n = &NAT[i % 14]; r8(BLOK + n.0 as u32) >> n.1 & 1 == 0 }
/// het woord met onze keuzes; nog nooit gekozen = BEGIN, en dan tellen de oude vinkjes voor sluitertijd/diafragma/ISO en belichtingscorrectie mee
pub unsafe fn woord() -> u32 {
    if r32(BLOK + MERK) == TEKEN { return r32(BLOK + WAARDE); }
    let mut v = BEGIN; if !nat(WAARDEN) { v &= !(z(TIJD, 1) | z(DIAF, 1) | z(ISO, 1)); } if r8(BLOK + 0x5d) & 0x80 != 0 { v &= !(z(EV, 1) | z(SCHAAL, 3)); } v
}
pub const fn uit(v: u32, b: Bit) -> u32 { v >> b.0 & ((1 << b.1) - 1) }
pub unsafe fn keus(b: Bit) -> u32 { uit(woord(), b) }
pub unsafe fn aan(b: Bit) -> bool { keus(b) != 0 }
/// het blok opnieuw lezen, ons woord erin en bewaren, zoals 0x79ac60 het voor een instelling van de camera doet
pub unsafe fn bewaar(v: u32) {
    let blok = (BLOK + 0x10) as usize; camera!(0x793704, fn(u32) -> u32)(blok as u32);
    w32(BLOK + MERK, TEKEN); w32(BLOK + WAARDE, v); camera!(0x7935ec, fn(u32) -> u32)(blok as u32);
    zoeker(v);
}
/// twee keuzes van module ovf14; enkel als zijn module erin zit
const OVF: u32 = 0x8ebc00;
pub unsafe fn ovf_er() -> bool { r32(OVF) == 0x4649_564f }
pub unsafe fn zoeker(v: u32) { if ovf_er() { let zet = |a: u32, n: u32| if r8(a) != n { write_volatile(a as *mut u8, n as u8) }; zet(OVF + 4, uit(v, O_AFSTAND)); /* byte 6: niet op lcd en EVF */ zet(OVF + 5, uit(v, hulp_plek())); if deel(32) { zet(OVF + 6, 0); } } }
/// CUSTOM op het lcd of in de elektronische zoeker, met onze instelbare indeling
pub unsafe fn nieuw() -> bool { deel(1) && custom() }
pub unsafe fn standaard() -> bool { weergave() == 0 && toestand(0x3470) == 3 }
/// STANDARD met de nieuwe onderbalk: getal van de belichting, sluitertijd, diafragma, ISO op een regel. Niet bij film en panorama: daar blijft links het teken van de stand.
pub unsafe fn nieuwe_balk() -> bool { deel(8) && standaard() && matches!(stand(), P..=M) }

/// Na 0x1422520, dat bij elke schermvraag uit de instellingen kiest wat er getoond wordt (in de plaats van de oproep op 0xf7cc94)
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn onderdelen(s: u32) {
    camera!(0x1422520, fn(u32))(s); let v = woord(); if r32(0x128b098) == 4 { return; } if deel(1) { zoeker(v); }
    let s = s & 0xffff; let w = weergave(); let film = stand() == crate::basis::FILM;
    if w == 0 {
        if deel(2) { w32(0x12af840, 0); }
        if deel(4) && !film && sch(0x12af848) != 0 && !matches!(s, 0x11..=0x15 | 0x19 | 0x23..=0x27) { w32(0x12af83c, uit(v, S_LEVEL)); w32(0x12af85c, uit(v, S_BAT)); }
    }
    if deel(1) && w == 6 && !film && stand() != PANORAMA && inst(0x1b0) < 2 {
        if s == 0x27 && !nat(MF_SCHAAL) { w32(0x12af840, 0); }
        if sch(0x12af848) != 0 || !matches!(s, 0xb | 0x17) { w32(0x12af848, 1); }
        if !matches!(s, 0xb | 0x23..=0x27) { w32(0x12af84c, (v & (z(EV, 1) | z(SCHAAL, 3)) != 0) as u32); if s != 0x17 { w32(0x12af858, (nat(MAAT) || uit(v, KWAL) != 0) as u32); } }
        if uit(v, DRIVE) == 0 { w32(0x12af89c, 0); w32(0x12af874, 0); w32(0x12af878, 0); }
    }
}
