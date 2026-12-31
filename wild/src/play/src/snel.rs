//! Vlotter bladeren: het hele bestand al laten lezen terwijl het voorbeeld nog op zijn beeldwissel wacht (vroeger pas erna, ongeveer 35 ms later).
//! Machine 30 van de weergaveregie ("losse foto"); 0x1408 = "je laag staat op het scherm", 0x1409 = "de jpegchip is klaar".
use crate::camera::*;
const TOESTAND: u32 = 0x1208ef4; const AFBREKEN: u32 = 0x120984c; const BERICHT: u32 = 0x1209048; const SOORT: u32 = 0x1209edc; const VRAAG: u32 = 0x1209344;
/// hoeveel voorbeelden nog op hun beeldwissel wachten terwijl er al verder gewerkt wordt
#[link_section = ".data"] static mut WACHT: u32 = 0;
unsafe fn wacht() -> u32 { core::ptr::read_volatile(&raw const WACHT) }
unsafe fn zet(v: u32) { core::ptr::write_volatile(&raw mut WACHT, v) }
unsafe fn toestand() -> u16 { core::ptr::read_volatile(TOESTAND as *const u16) }
/// nooit in een beeldbuffer tekenen die nog zichtbaar is: is het uitpakken al klaar en de wissel nog niet gemeld (heel klein bestand), dan eerst twee beelden wachten
unsafe fn veilig() { if wacht() != 0 && r16(BERICHT) == 0x1409 { pauze(40); } }
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn n_klein_klaar() -> u32 {
    veilig(); let r = f_klein_klaar();
    if r != 0 || toestand() != 2 || r32(AFBREKEN) != 0 || matches!(r32(SOORT), 0x10 | 0x48 | 0x49) { return r; }
    zet(wacht() + 1); f_vol_klaarzetten(); f_vol_vraag();
    let s = if f_sub() == 0 { 4u16 } else { f_fout_a(10); f_fout_b(); f_fout_c(); 3 }; core::ptr::write_volatile(TOESTAND as *mut u16, s); 0
}
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn n_vol_uitgepakt() -> u32 { veilig(); f_vol_uitgepakt() }
/// elk bericht aan de weergave: de uitgestelde melding van het voorbeeld halen we eruit; de bediening krijgt ze zoals vroeger
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn n_bericht() -> u32 {
    if r16(BERICHT) == 0x100 { zet(0); }          // PLAY gaat open: niets meer uitstaan van de vorige keer
    let w = wacht(); if w == 0 || r16(BERICHT) != 0x1408 { return f_bericht(); }
    zet(w - 1); if w == 1 && (3..=12).contains(&toestand()) && r32(AFBREKEN) == 0 { let g = [0x81du32, r32(VRAAG), 0, 0]; gebeurtenis(g.as_ptr()); } 0
}

/// n woorden kopieren (32 bytes per keer) en n woorden vullen
unsafe fn kopie(mut d: u32, mut s: u32, mut n: u32) {
    while n >= 8 { core::arch::asm!("ldm {s}!, {{r2, r3, r4, r5}}", "stm {d}!, {{r2, r3, r4, r5}}", "ldm {s}!, {{r2, r3, r4, r5}}", "stm {d}!, {{r2, r3, r4, r5}}", s = inout(reg) s, d = inout(reg) d, out("r2") _, out("r3") _, out("r4") _, out("r5") _, options(nostack, preserves_flags)); n -= 8; }
    while n > 0 { w32(d, r32(s)); d += 4; s += 4; n -= 1; }
}
unsafe fn vul(mut d: u32, v: u32, mut n: u32) {
    while n >= 4 { core::arch::asm!("stm {d}!, {{r2, r3, r4, r5}}", d = inout(reg) d, in("r2") v, in("r3") v, in("r4") v, in("r5") v, options(nostack, preserves_flags)); n -= 4; }
    while n > 0 { w32(d, v); d += 4; n -= 1; }
}
const STOP: u32 = 0x121c480;
/// rand van de uitgepakte foto aanvullen met haar buitenste beeldpunten, zodat het schalen er niets vreemds bij neemt. p: 0 begin, 9 rijen boven, 10 onder, 11 punten links, 12 rechts, 13 punten per rij, 14 rijen
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn n_rand(p: *const u32) {
    let q = |i: usize| core::ptr::read_volatile(p.add(i)); let (b, boven, onder, l, r, n) = (q(0), q(9), q(10), q(11), q(12), q(13)); let rijen = q(14).wrapping_sub(boven).wrapping_sub(onder); let (stap, woorden) = (n * 2, n >> 1);
    let punt = |a: u32| { let v = r32(a); v & 0xffff_0000 | (v & 0xff) << 8 | v >> 8 & 0xff }; let stop = || if r32(STOP) != 0 { w32(STOP, 0); true } else { false };
    for i in 0..rijen { let a = b + i * stap; vul(a, punt(a + l * 2), l >> 1); if i & 0xff == 0 && stop() { return; } } if stop() { return; }
    for i in 0..rijen { let a = b + i * stap + (n - r) * 2; vul(a, punt(a - 4), r >> 1); if i & 0xff == 0 && stop() { return; } } if rijen != 0 && stop() { return; }
    for i in 0..boven { kopie(b - (boven - i) * stap, b, woorden); if i & 0xff == 0 && stop() { return; } } if boven != 0 && stop() { return; }
    for i in 0..onder { kopie(b + (rijen + i) * stap, b + (rijen - 1) * stap, woorden); if i & 0xff == 0 && stop() { return; } }
}
