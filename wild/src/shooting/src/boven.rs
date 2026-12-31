//! Pictogrammen van CUSTOM, STANDARD en INFO: stand, flits, macro, DRIVE, witbalans, film, DR, beeldteller, beeldmaat, scherpstelwijze.
//! In de plaats van 0x1464f34, 0x145d8bc, 0x1464f14, 0x1466abc, 0x14667c8, 0x146604c, 0x1464e80, 0x145f8d0, 0x145f268, 0x145f494, 0x1460ea8, 0x1460e1c, 0x1460830 en alles wat enkel zij gebruikten.
use crate::basis::*;
use crate::onderbalk::iso;
use crate::onderdeel::{film_extra, onderdeel};
const TABEL: u32 = 0xffff_ffff;          // kleurstijl uit de tabel
/// pictogram zonder verschuiving; in STANDARD, CUSTOM en de zoeker kiest de camera een andere tekening dan in INFO
unsafe fn icoon(e: u32, n: u32, st: u32) { onderdeel(0, e, omzet(0xff00_0000 | n), 0, 0, 0, st) }
unsafe fn omzet(n: u32) -> u32 { camera!(0x145a260, fn(u32) -> u32)(n) }
unsafe fn wis(a: u32, n: u32) { for i in 0..n { core::ptr::write_volatile((a + i) as *mut u8, 0) } }
/// INFO staat uit tijdens een vraag of op scherm 0x11
unsafe fn info_dicht(s: u32) -> bool { info() && (s == 0x11 || sch(0x12af308) == 0xe) }
const DRIVE: u32 = 0xc;

/// donkere strook onderaan, balk bovenaan (CUSTOM) en het pictogram van de stand
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn strook_met_stand(s: u32, n: u32) { strook_en_stand(s, n, false) }
unsafe fn strook_en_stand(s: u32, n: u32, letter: bool) {
    let rechts = matches!(s, 0x1f | 0x20 | 0x24 | 0x26); let (inf, opt) = (info(), optisch());
    if !opt && !inf {
        laag(0x10); stijl(0x1a);
        if strook() {
            if if crate::keus::nieuw() { false } else { custom() && sch(0x12af868) | sch(0x12af858) | sch(0x12af844) | sch(0x12af86c) != 0 } { beeld(0, 0, 674); }
            beeld_cel(1, 0x12, 2045);
        } else { beeld_cel(5, 0x13, 0x4a5); }
    }
    laag(0xf);
    if letter && crate::onderdeel::zonder_letter() { return; }
    if !opt && (rechts || !inf) { onderdeel(0, 1, 0xff00_0087, 0, 0, 0, 0x52); }
    onderdeel(0, if rechts { 2 } else { 0 }, omzet(n), 0, 0, 0, TABEL);
}
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn stand_bewaard(s: u32) { if s != 0x59 { strook_met_stand(s, 0xff00_05ee); } }
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn stand_beeld(s: u32) {
    if s == 0xb || s == 0x15 || sch(0x12af870) == 0 { return; }
    let st = stand(); let kiezer = matches!(s, 0x12 | 0x13);
    let n = match r32(0x128b3a8) {
        3 | 4 => match st { 2 => 0x39c, 3 => 0x398, 4 => 0x302, P => 0x5dd, S => 0x5df, A => 0x5d8, M => 0x5db, _ => return },
        5 => if r8(r32(0x9d59a4) + 0x75) == 0 { 0x362 } else { 0x2c4 },
        8 => match st { 0x1a => 0x7de, 0x19 => 0x7e1, PANORAMA if !kiezer => 0x6ef, _ => return },
        _ => match st { PANORAMA if !kiezer => 0x6ef, P => 0x5dc, S => 0x5de, A => 0x5d7, M => 0x5da, _ => return },
    };
    strook_en_stand(s, 0xff00_0000 | n, matches!(st, P..=M) && r32(0x128b3a8) != 5);          // enkel de letters P, S, A en M; panorama, film, meervoudige belichting en de andere tekens blijven
}

/// flits, macro, IS, DRIVE, bracketing, dubbele belichting, witbalans, zelfontspanner, AE/AF-vergrendeling
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn rij_boven(s: u32) {
    if matches!(s, 0x12 | 0x13) || sch(0x12af750) == 1 || !info() && s == 0x22 { return; }
    let (inf, opt, dicht) = (info(), optisch(), sch(0x12af308) == 0xe);
    if flits_tonen(s) { flits(); }
    if !(inf && s == 0x11) && s != 0xb && !opt && sch(0x12af878) != 0 { let n = match inst(0x10) { 1 => 0x579, 2 => 0x5fd, _ => 0 }; if n != 0 { icoon(0x14, n, TABEL); w32(0x12af2c0, 0); } }          // macro
    if (s != 0x14 && !inf || !dicht && s != 0x11) && !opt { if s == 0xb { return; } if sch(0x12af874) != 0 { let n = match r32(0x128b688) { 1 => 0x803, 2 => 0x804, _ => 0 }; if n != 0 { icoon(0x15, n, TABEL); } } }
    if matches!(s, 0xb | 0x10 | 0x14 | 0x15 | 0x19) || inf && (dicht || s == 0x11) { return; }
    if sch(0x12af860) == 1 && matches!(r32(0x128b5d8), 2..=4 | 0x1e..=0x22) { let n = match r32(0x128b5f0) { 0 => 0x7d9, 1 => 0x7da, 2 => 0x7dc, _ => 0 }; if n != 0 { icoon(0x19, n, TABEL); } }          // lichtmeting
    if !opt && sch(0x12af89c) != 0 && !matches!(stand(), 0xf | PANORAMA) { let n = match inst(DRIVE) { 1 => 0x7a3, 5 => 0x2c1, 6 => 0x7ae, 7 => 0x7ad, 13 => 0x44c, _ => 0 }; if n != 0 { icoon(0x1a, n, TABEL); } }
    flits_klaar();
    if sch(0x12af844) == 1 { witbalans(); }
    if s != 0x11 && sch(0x12af894) == 1 { zelfontspanner(); }
    if sch(0x12af8a0) == 1 && stand() != PANORAMA && inst(0x3cc) == 1 { icoon(0x3b, 0x600, TABEL); }
}
unsafe fn flits_tonen(s: u32) -> bool {
    let (inf, drive) = (info(), inst(DRIVE)); let aan = r8(0x128b55d) & 0x20 != 0; let (a, b) = (r32(0x128b3c8), r32(0x128b6b8));
    if (s == 0x10 || inf) && (s == 0x11 || sch(0x12af308) == 0xe) || sch(0x12af864) == 0 || optisch() && matches!(s, 0xb | 0x10) || s == 0x22 && inf && r32(meting(0xf8)) == 0 { return false; }
    let uit_en_geen_panorama = !aan && stand() != PANORAMA;
    if inf && uit_en_geen_panorama && drive == 0 && s == 0x22 && (a != 1 || b != 1) { return false; }
    if !aan && drive == 0 { a == 1 && b == 1 } else { !(a == 1 && b == 0) }
}
/// flitsstand: de keuze komt van de camera (0x146ef68), wij tekenen enkel
unsafe fn flits() {
    if stand() == PANORAMA || sch(0x12af864) == 0 { return; }
    let k = camera!(0x146ef68, fn(u32) -> u32)(camera!(0x1476aa4, fn() -> u32)()); if k == 0 { return; }
    let n = r32(0x142a6f0 + 4 * k); if n == 0 { return; }
    let (soort, wacht) = (toestand(0x4f8c), toestand(0x4f88));
    if wacht == 0x2f && soort == 1 { camera!(0x142321c, fn())(); } else if wacht > 0x2f && soort == 1 || soort == 0 { camera!(0x1423260, fn())(); }
    if sch(0x12af8c0) == 1 { onderdeel(0, 0x13, omzet(n), 0, 0, 0, if inst(0x1b0) < 2 && r8(0x128b55d) & 0x20 != 0 { 0x33 } else { TABEL }); }
}
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn flits_klaar() -> u32 {
    if r8(0x128b55d) & 0x20 == 0 || sch(0x12af890) != 1 { return 0; }
    if toestand(0x3470) == 4 { stijl(0x30); beeld_cel(0xf, 2, 0x586); } else { icoon(0x1b, 0x586, TABEL); } 1
}
unsafe fn witbalans() {
    if sch(0x12af750) == 1 || sch(0x12af844) == 0 { return; }
    let k = r32(0x128b5f8) as usize; if k > 10 || k == 0 && !custom() { return; }          // AUTO tonen we enkel in ons CUSTOM-scherm
    icoon(0x25, [0x393u32, 0x393, 0x48f, 0x47d, 0x47e, 0x47f, 0x391, 0x839, 0x834, 0x835, 0x837][k], TABEL);
}
unsafe fn zelfontspanner() {
    if sch(0x12af750) == 1 || stand() == PANORAMA || toestand(0x3804) != 1 { return; }
    let n = match r32(0x128b62c) { 2 | 4 => return, _ => 0x812 }; icoon(0x27, n, TABEL);
}

/// beeldteller en beeldmaat, ISO, film en de merkjes ernaast
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn teller_en_film(s: u32) { if !matches!(s, 0xb | 0x12 | 0x13) { wis(0x12af6a3, 8); teller_en_maat(s); iso(s); film(s); effect(s); } }
static LETTER_F: [u16; 2] = [0x46, 0]; static LETTER_N: [u16; 2] = [0x4e, 0];
unsafe fn teller_en_maat(s: u32) {
    if sch(0x12af750) == 1 || s == 0x22 && !info() || info_dicht(s) { return; }
    let inf = info();
    if r32(0x128b45c) != 3 && sch(0x12af854) == 1 {
        let mut over = 0u32; camera!(0xf7ac10, fn(*mut u32))(&mut over); over = core::ptr::read_volatile(&over);
        if s != 0x15 && !matches!(r32(0x128b458), 2..=4) {
            let n = over.min(if inf { 999_999 } else { 99_999 }); let vak = if inf { 6 } else { 5 }; let mut macht = if inf { 100_000 } else { 10_000 };
            for i in 0..vak {          // rechts gelijk; INFO toont de nullen vooraan in grijs
                let voor = n < macht && macht > 1; let c = n / macht % 10; macht /= 10;
                if !voor || inf { onderdeel(0, 0x1d, 0xff00_06b3 + c, 0, i, 0, if !inf { TABEL } else if voor { 0x27 } else { 2 }); }
            }
        }
    }
    if matches!(s, 0x12..=0x15 | 0x19) || s == 0x10 && !optisch() || sch(0x12af858) != 1 { return; }
    let (maat, kwal, raw) = (inst(0xf8) as usize, inst(0x100), inst(0x10c));
    if raw == 1 { return onderdeel(0, 0x20, omzet(0xff00_0712), 0, if optisch() { 1 } else { 3 }, 0, TABEL); }
    let mut n = if maat < 3 { [0xff00_0706, 0xff00_070a, 0xff00_0714][maat] } else { 0u32 };
    if raw == 2 && inf {
        onderdeel(0, 0x21, if maat < 3 { [0xff00_03dc, 0xff00_03dd, 0xff00_03df][maat] } else { 0 }, 0, 2, 0, TABEL); kwaliteit(kwal); return onderdeel(0, 0x20, 0xff00_03de, 0, 3, 0, TABEL);
    }
    if raw != 2 && stand() == PANORAMA { n = match inst(0x3a4) { 0 => 0xff00_070a, 1 => 0xff00_0706, _ => 0 }; }
    onderdeel(0, 0x21, omzet(n), 0, 0, 0, TABEL); kwaliteit(kwal);
    if raw == 2 { onderdeel(0, 0x20, omzet(0xff00_0712), 0, 0, 0, TABEL); }
}
unsafe fn kwaliteit(k: u32) { let t = match k { 0 => &LETTER_N, 1 => &LETTER_F, _ => return }; onderdeel(1, 0x22, TABEL, t.as_ptr() as u32, 0, 0, TABEL); }
unsafe fn film(s: u32) {
    if matches!(s, 0x10 | 0x12..=0x15 | 0x19) || info_dicht(s) || sch(0x12af210) != 0 || sch(0x12af750) != 0 || optisch() && s == 0xb || s == 0x22 && !info() || inst(DRIVE) == 6 || sch(0x12af868) != 1 { return; }
    let f = inst(0x128) as usize; if f >= 13 { return; }
    let n = match film_extra() { 0 => match FILMS[f] { 0 if f == 0 && custom() => 0xff00_0367, 0 => return, n => 0xff00_0000 | n as u32 }, n => n };
    onderdeel(0, 0x23, omzet(n), 0, 0, 0, TABEL);
}
/// film van de camera -> beeld; 0 = toont ze niet
static FILMS: [u16; 13] = [0, 0x363, 0, 0x368, 0, 0x366, 0x7a9, 0x32e, 0x330, 0x331, 0x32f, 0x365, 0x364];
unsafe fn effect(s: u32) {
    if stand() == PANORAMA || sch(0x12af8a8) == 0 || info_dicht(s) || sch(0x12af750) == 1 || s == 0x22 && !info() || r32(0x128b6c0) != 1 { return; }
    let v = laag(0xf); onderdeel(0, 0x3c, 0xff00_0513, 0, 0, 0, if r8(0x128b3d4) == 0 { TABEL } else { 0x32 }); laag(v);
}
/// dezelfde merkjes op de schermen van een lopende opname (0x1465e84)
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn rij_opname(s: u32) {
    if s == 0x59 { return; }
    wis(0x12af63d, 14); rand(true); zelfontspanner(); if s != 0x5c { flits_klaar(); }
    camera!(0x1485554, fn(u32, u32, u32))(s, 6, 2); witbalans(); iso(s); film(s); rand(false);
}

/// dynamisch bereik
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn bereik(s: u32) {
    if matches!(s, 0xb | 0x10 | 0x12..=0x15 | 0x19) || sch(0x12af750) == 1 || inst(DRIVE) == 7 || info_dicht(s) || sch(0x12af86c) == 0 || s == 0x22 && !info() { return; }
    if !matches!(stand(), 4 | PANORAMA..=0x22) || inst(0x12c) > 4 { return; }
    for a in [0x12af1fc, 0x12af200, 0x12af20c, 0x12af5f8, 0x12af210, 0x12af750, 0x12af744, 0x12af760] { if sch(a) != 0 { return; } }
    let n = [0, 0x31c, 0x31e, 0x31f, 0x320u32][inst(0x12c) as usize]; if n == 0 { return; }
    icoon(0x24, n, match (r8(0x128b200) == 1, optisch()) { (true, true) => 0x34, (true, false) => 0x33, (false, true) => 0, _ => 10 });
}
/// AF-S, AF-C, MF: INFO toont ze alle drie, elders enkel het teken voor MF
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn scherpstelwijze(s: u32) {
    if sch(0x12af880) == 0 || matches!(s, 0xb | 0x10 | 0x12..=0x15 | 0x19 | 0x2b) || sch(0x12af750) == 1 || stand() == PANORAMA { return; }
    let w = inst(0xf4);
    if info() {
        if info_dicht(s) { return; }
        let k = |aan| if aan { 0xc } else { 0x2c };
        onderdeel(0, 0x37, 0xff00_03da, 0, 0, 0, if w == 0 { if s == 0x27 { 0x38 } else { 0xc } } else { 0x2c }); onderdeel(0, 0x39, 0xff00_03a9, 0, 0, 0, k(matches!(w, 1 | 2))); onderdeel(0, 0x38, 0xff00_03a6, 0, 0, 0, k(w == 6));
    } else if s != 0x22 && w == 0 && !(crate::keus::deel(256) && weergave() == 0) { icoon(0x29, 0x50e, if s == 0x27 { 0x39 } else if optisch() { 0 } else { 10 }); }
}
/// waarschuwing voor bewogen beelden bij half indrukken; geeft terug of ze er staat
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn beweging() -> u32 {
    if stand() == PANORAMA || inst(DRIVE) != 0 || r8(0x128b55d) & 0x20 != 0 || r32(0x128b3c8) != 1 || r32(0x128b6b8) != 1 || r32(meting(0xf8)) != 0 { return 0; }
    icoon(0x13, 0x7f5, TABEL); 1
}
