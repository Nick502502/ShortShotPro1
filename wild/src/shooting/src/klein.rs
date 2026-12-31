//! Kleine onderdelen en meldingen van het opnamescherm. In de plaats van 0x145162c, 0x144a6e0, 0x145ff88, 0x146004c, 0x1460210, 0x145f088, 0x1460c8c, 0x1462680, 0x1465478, 0x146372c, 0x14638d4, 0x1464dd8, 0x1464e38,
//! 0x1460ea8, 0x1460e1c, 0x146034c, 0x1460830, 0x145f01c, 0x1461194.
use crate::basis::*;
use crate::onderdeel::onderdeel;
const TABEL: u32 = 0xffff_ffff;
const MIDDEN: i32 = -20;
const KNOPPEN: u32 = 0x9d5988;          // bewaarde menukeuzes
unsafe fn keuze(o: u32) -> u32 { r8(r32(KNOPPEN) + o) }
/// tekst of teken uit de taalbank op cel (x, y)
unsafe fn bank(x: i32, y: i32, n: u32) { camera!(0x1433604, fn(i32, i32, u32))(x, y, n) }
unsafe fn vaag_vlak(y: i32) { vlak_cel(1, y, 0x20, 0xc, 0xc, if optisch() { 7 } else { 3 }, 0x99); }
unsafe fn los(x: i32, y: i32, n: u32) { rand(true); beeld_cel(x, y, n); rand(false); }

/// INFO: witte achtergrond zolang een effect loopt
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn achtergrond_effect() { if info() && r8(0x128b3d4) != 0 && r32(0x128b6c0) == 1 { vlak_cel(1, 1, 0x20, 0x14, 0x12, 0, 0xff); } }
/// zandloper midden in beeld
pub unsafe fn bezig() {
    let v = r32(0x12af19c); if optisch() { camera!(0x1423310, fn())(); camera!(0x1423364, fn())(); return; }
    let n = if sch(0x12af8d0) == 1 { 0x574 } else if sch(0x12af8d8) == 1 { 0x573 } else { laag(v); return };
    camera!(0x14232bc, fn())(); laag(1); inkt(7, 0xff, 0, 0xff); los(0xe, 8, n); laag(v);
}
/// melding bij het wisselen van de hulp bij manueel scherpstellen
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn hulp_melding() {
    let v = r32(0x12af19c); let w = inst(0x440);
    if sch(0x12af820) == 1 && inst(0xf4) == 0 { laag(1); camera!(0x145acb8, fn(i32, i32, i32, i32, u32, u32))(1, 10, 0x20, 0xb, 2, 0x12); inkt(0, 0xff, 0, 0); match w { 0 => bank(MIDDEN, MIDDEN, 0x157), 2 => bank(MIDDEN, MIDDEN, 0x158), _ => {} } }
    laag(v);
}
pub unsafe fn melding_custom() {
    let v = r32(0x12af19c);
    if sch(0x12af250) != 1 && sch(0x12af818) != 1 && sch(0x12af8e0) != 0 { vaag_vlak(7); laag(0xb); stijl(0x17); bank(MIDDEN, MIDDEN, 0x69d); }
    laag(v);
}
/// 'Customize disp. info.' in CUSTOM
pub unsafe fn uitleg_custom(s: u32) {
    if !matches!(s, 1 | 2 | 0x54 | 0x55) || sch(0x12af250) == 1 || sch(0x12af818) == 1 || keuze(0x6f) & 0x20 != 0 || weergave() != 6 || stand() == PANORAMA || toestand(0x32a0) == 0 { return; }
    if optisch() { vaag_vlak(9); } else { vlak_cel(1, 9, 0x20, 0xc, 0xc, 17, 0xcc); }
    laag(0xb); if optisch() && toestand(0x3470) == 3 { stijl(0x17); } else { inkt(7, 0xff, 0, 0); }          // wit op donker
    bank(MIDDEN, 9, 0x64e); laag(0xf);
}
pub unsafe fn ae_af_vast(s: u32) {
    let v = r32(0x12af19c);
    if sch(0x12af750) != 1 && (r32(0x128b448) != 0 || r32(0x128b444) != 0) && matches!(s, 0x54 | 0x55 | 0x5c) {
        laag(0xf); onderdeel(0, 0x3d, if r32(r32(KNOPPEN) + 0x58) & 0x40 != 0 { 0xff00_0881 } else { 0xff00_0881 }, 0, 0, 0, if s == 0x5c { 0x32 } else { TABEL });
    }
    laag(v);
}
pub unsafe fn merk_4a1(s: u32) { if sch(0x12af8a4) != 0 && !matches!(s, 0xb | 0x10 | 0x12..=0x15 | 0x19) && inst(1000) == 1 { laag(0xf); rand(true); onderdeel(0, 0x2b, 0xff00_04a1, 0, 0, 0, TABEL); rand(false); } }
pub unsafe fn geen_kaart() { let v = r32(0x12af19c); if sch(0x12af264) == 1 { return; } if sch(0x12af5e0) == 1 { camera!(0x1540ca4, fn(u32, u32, u32))(0x64b, 0, 0); } laag(v); }
pub unsafe fn preview_aan() { let k = inst(0x210); rand(true); if sch(0x12af744) == 1 && k == 1 { camera!(0x1459f04, fn(i32, i32, i32, i32, u32))(6, 4, 0x20, 7, 0xf); stijl(0x38); bank(6, 4, 0x469); } rand(false); }
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn zelfontspanner_balk() { let f = camera!(0x1459148, fn(u32)); if sch(0x12af1f8) != 0 { f(5) } else if sch(0x12af1ec) == 1 { f(0) } }

/// panorama: grootte en richting
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn panorama_maat(s: u32) { if stand() == PANORAMA && !matches!(s, 0x12 | 0x13) && sch(0x12af750) != 1 { if let Some(n) = [0x180u32, 0x17f].get(inst(0x3a4) as usize) { laag(0xd); rand(true); stijl(2); beeld_cel(5, 3, *n); rand(false); } } }
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn panorama_richting(s: u32) { if stand() == PANORAMA && !matches!(s, 0x11..=0x13) && sch(0x12af750) != 1 { if let Some(n) = [0x826u32, 0x31a, 0x56e, 0x7b5].get(inst(0x3a8) as usize) { laag(0xd); rand(true); stijl(2); beeld_cel(6, 8, *n); rand(false); } } }
pub unsafe fn panorama_uitleg(s: u32) { w32(0x12af1dc, 0); if matches!(s, 1 | 2) && stand() == PANORAMA && r32(0x128b13c) != 1 && sch(0x12af30c) == 0 && sch(0x12af308) == 0 { laag(0xf); stijl(10); bank(5, 0x13, 0x218); w32(0x12af1dc, 1); } }

/// INFO: donkere balk onderaan, lichtmeting-lijst en AF-kader linksboven
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn info_vlakken(s: u32) {
    let v = r32(0x12af19c); if !info() { return; }
    achtergrond_effect(); if s == 0xb { return; } laag(0x11);
    if s != 0x17 { beeld_maat(0, 0x168, 0x280, 0x48, 0xff00_008a); if matches!(s, 0x10..=0x13 | 0x19) { return; } }
    if sch(0x12af750) == 1 { return; }
    beeld_cel(1, 1, 0x89); if matches!(s, 1 | 2) { stijl(0x25) } else if matches!(s, 0x22 | 4) { stijl(0x2c) }
    match inst(0xf4) { 0 | 2 => beeld_cel(10, 5, 0x3aa), 6 | 1 => beeld_cel(10, 5, 0x3a8), _ => {} }
    laag(v);
}
/// afstand of loepstand rechts
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn merk_36a() { let v = r32(0x12af19c); if camera!(0xeebe4c, fn() -> u32)() != 0 { laag(0xf); onderdeel(0, 0x3e, camera!(0x145a260, fn(u32) -> u32)(0xff00_036a), 0, 0, 0, TABEL); laag(v); } }
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn merk_824() { if inst(0x1a8) != 0 && sch(0x12af2b0) == 1 && sch(0x12af760) != 1 { rand(true); stijl(0x35); beeld_cel(0x1d, 10, 0x824); rand(false); } }

// ---------- AF-kader en film ----------
/// zichtbaar zolang er geen vraag, zandloper of kaartmelding staat
unsafe fn kader_dicht() -> bool { [0x12af264, 0x12af8c8, 0x12af8d0, 0x12af8d8, 0x12af818, 0x12af5e0].iter().any(|a| sch(*a) == 1) || sch(0x12af884) == 0 }
/// gezichten: 1 = getekend door de gezichtsherkenning, anders de merkjes leeg
unsafe fn gezichten(film: u32, s: u32) { if camera!(0x14859e0, fn(u32, u32) -> u32)(film, s) == 1 { camera!(0x1484d98, fn(u32, u32))(film, s); } else { for a in [0x12af7c0, 0x12af7b4, 0x12af7b8, 0x12af7bc] { w32(a, 0); } } }
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn kaders(s: u32, tonen: u32) {
    if kader_dicht() || matches!(s, 0x11..=0x15) || matches!(s, 0xb | 0x10) && !optisch() { return; }
    if crate::keus::nieuw() && !crate::keus::aan(crate::keus::KADER) && !matches!(s, 0x21 | 0x22 | 0x26 | 0x27) && !(inst(0xf4) == 0 && !crate::keus::deel(32) && crate::keus::ovf_er() && crate::keus::aan(crate::keus::O_HULP)) { return; }          // AF frame: enkel bij half indrukken; in M blijft het kader staan zolang Focus aid aan is, want het balkje hoort erbij (wild-14; in wild-15 staat het balkje niet meer op lcd en EVF)
    if camera!(0x1483f70, fn(u32) -> u32)(s) != 0 { return gezichten(0, s); }
    if sch(0x12af2ac) == 1 || sch(0x12af750) == 1 { return; }
    camera!(0x1489efc, fn())(); if tonen != 0 { camera!(0x146329c, fn(u32))(s); }
}
pub unsafe fn kaders_film(s: u32, tonen: u32) {
    if kader_dicht() || sch(0x12af2ac) == 1 || sch(0x12af750) == 1 { return; } let g = r32(0x128b638);
    if inst(0xf4) == 0 && s != 0x5c && tonen != 0 { camera!(0x146329c, fn(u32))(s); }
    if g != 0 && s != 0x59 { gezichten(1, s); }
}
pub unsafe fn film_merk(s: u32) {
    rand(true);
    match s { 0x5c if sch(0x12af1b0) == 1 => onderdeel(0, 0x31, 0xff00_07ba, 0, 0, 0, TABEL), 0x54 | 0x55 | 0x58 | 0x5a | 0x5b if sch(0x12af264) != 1 && toestand(0x348c) == 0 && sch(0x12af210) != 1 => onderdeel(0, 0x30, 0x46d, 0, 0, 0, TABEL), _ => {} }
    rand(false);
}
/// resterende opnametijd (minuten en seconden) en de filmmaat
pub unsafe fn film_tijd(s: u32) {
    if s == 0x59 || s == 0x27 { return; } let stil = sch(0x12af750) == 1;
    if !matches!(r32(0x128b458), 2..=4) && r32(0x128b434) != 0x20 && r32(0x128b45c) != 3 && !stil {
        let t = match s { 0x54 | 0x55 | 0x57 | 0x58 | 0x5a | 0x5b => Some(r32(0x128b6f8)), 0x5c => Some(r32(0x128b6f8).saturating_sub(r32(0x128b6f0))), _ => None };
        if let Some(t) = t {
            let mut c = [0u8; 16]; let mut n = 0; let mut bij = |k: u8| { if n < 15 { core::ptr::write_volatile(&mut c[n], k); n += 1; } }; let getal = |v: u32, bij: &mut dyn FnMut(u8)| { let mut m = 1; while v / m >= 10 { m *= 10; } while m > 0 { bij(0x30 + (v / m % 10) as u8); m /= 10; } };
            let (m, sec) = (t / 60, t % 60);
            if m == 0 { getal(sec, &mut bij); } else { getal(m, &mut bij); bij(b'm'); bij(if sec < 10 { b' ' } else { 0x30 + (sec / 10) as u8 }); bij(0x30 + (sec % 10) as u8); }
            bij(b's');
            onderdeel(1, 0x2f, TABEL, c.as_ptr() as u32, if n < 7 { 6 - n as u32 } else { 0 }, 2, TABEL);
        }
    }
    if (r32(0x128b434) != 0x20 || toestand(0x31e4) & 0x100 != 0) && !stil { if let Some(n) = [0x711u32, 0x824, 0x70e, 0x824].get(r32(0x128b608).wrapping_sub(3) as usize) { onderdeel(0, 0x1f, camera!(0x145a260, fn(u32) -> u32)(0xff00_0000 | *n), 0, 0, 0, TABEL); } }
}
