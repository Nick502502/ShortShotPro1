//! Instelwiel in de optische zoeker. Kort tikken = de loep blijft staan (zoals Fujifilm). Vasthouden = de loep zolang je drukt.
//! Verschil met 4.6 en wild-13: een loslaten dat valt terwijl de zoeker nog aan het wisselen is, gaat niet meer verloren, en de volgende wissel wacht tot het zoekergordijn stilstaat.
use crate::*;
use core::ptr::{addr_of, addr_of_mut};
const POST: u32 = 0x85_9a74; const NEER: u32 = 0x29; const LOS: u32 = 0xa9;
const KORT: u32 = 30;            // korter dan 0,3 s = tikken
const GEDULD: u32 = 250;         // na 2,5 s zonder de verwachte stand: loslaten, de camera is de baas
// fase: 0 niets, 1 loep gevraagd, 2 loep open en wiel nog neer, 3 terug gevraagd
unsafe fn post(k: u32) -> u32 { camera!(POST, fn(u32, u32) -> u32)(k, 0) }
unsafe fn klik() { post(NEER); post(LOS); }
unsafe fn naar(f: u32) { w!(fase = f); w!(sinds = klok()); w!(vlag = 0); }
/// het zoekergordijn staat stil en de camera heeft geen antwoord meer te goed (0x77cd54: bit 13 staat aan zolang de zoeker wisselt; 3.82 slikt het wiel dan in, 0xe96498)
unsafe fn vrij() -> bool { r32(0xa8_64e4) == 0 && r32(r32(0x77_cd54)) & 0xf_ffff == 0 }
unsafe fn loep_open() -> bool { inst(0x1b0) == 1 && loep_stand() == 3 }
/// in de plaats van bl POST(toets, 0) in 0x859d3c
#[no_mangle]
pub unsafe extern "C" fn toets(k: u32, x: u32) -> u32 {
    if k == NEER {
        let f = w!(fase);
        if f == 0 {
            if !rust() || loep_stand() != 0 { w!(door = 1); return post(k) }
            w!(door = 0); w!(neer = 1); w!(t0 = klok());
            if vrij() { naar(1); klik(); } else { naar(3); }                     // net terug: de zoeker wisselt nog; volg() opent zodra dat klaar is
        } else { w!(door = 0); w!(neer = 1); w!(t0 = klok()); }
        return 0;
    }
    if k == LOS && w!(door) == 0 && w!(neer) != 0 {
        w!(neer = 0);
        let kort = klok().wrapping_sub(w!(t0)) < KORT;
        if kort { if w!(fase) == 2 { naar(0); } }                                  // tik terwijl de zoeker wisselt: telt niet, het gordijn beweegt er niet extra voor
        else if w!(fase) == 1 { w!(vlag = 1); }                                    // losgelaten voor de loep er staat: terug zodra dat kan
        return 0;
    }
    camera!(POST, fn(u32, u32) -> u32)(k, x)
}
/// elke 8 ms, zelfde taak als toets()
unsafe fn volg() {
    let f = w!(fase); if f == 0 { return }
    if !opname() || klok().wrapping_sub(w!(sinds)) > GEDULD && f != 2 { naar(0); return }
    if !vrij() { return }
    match f {
        1 => if loep_open() { naar(if w!(neer) != 0 || w!(vlag) != 0 { 2 } else { 0 }) },
        2 => if !loep_open() { naar(0) } else if w!(neer) == 0 { naar(3); klik(); },          // niet meer open: half indrukken bracht hem al terug, loslaten doet dan niets
        _ => if rust() && loep_stand() == 0 { if w!(neer) == 0 { naar(0) } else if klok().wrapping_sub(w!(t0)) >= KORT { naar(1); klik(); } },
    }
}
#[no_mangle]
pub unsafe extern "C" fn tik(a: u32, b: u32) -> u32 {
    let r = camera!(read_volatile(addr_of!((*STAND).vorige)), fn(u32, u32) -> u32)(a, b);          // wat er stond: de toetsen doorsturen (of de PLAY-herstelling daarvoor)
    volg(); r
}
