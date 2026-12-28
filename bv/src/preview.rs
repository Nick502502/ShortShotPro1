//! Altijd een 4:3-preview op het scherm (pagina Extra, "4:3 preview";). Het livebeeld gaat dan bij elke verhouding naar 720x480, zoals bij L 4:3 (menu.rs, livemaat en
//! laag), en het scherm toont het midden: 640 van de 720 punten breed, de volle hoogte. Op de foto verandert niets. Hier staat wat er dan anders getekend wordt: dunne lijnen net buiten wat
//! op de foto komt, twee pijltjes als de foto links en rechts verder loopt, en de hulplijnen van de firmware op hun nieuwe plaats.
use crate::menu::{geldt, groot, vol, LIVE, MODE, VAST};
use crate::{r32, st, w32};
/// Staat de optie aan en geldt ze voor deze instellingen? Niet bij film (0x29), panorama (0x1d) en meervoudige belichting (+0x140: daar legt de firmware de vorige foto over het beeld).
pub unsafe fn aan(b: usize) -> bool { st!(vol) != 0 && crate::anderen::preview() && !matches!(r32(b + MODE), 0x29 | 0x1d) && r32(b + 0x140) == 0 }
/// Wordt het beeld nu ook echt zo getoond? Enkel op het scherm: 0x13f4158 = 2 of 3 is de elektronische zoeker, +0x1b0 = 2 de optische. 0x13f41ac = 1: HDMI.
unsafe fn toont() -> bool { vol() && aan(VAST) && r32(0x13f_4158).wrapping_sub(2) >= 2 && r32(VAST + 0x1b0) != 2 && r32(0x13f_41ac) != 1 }

/// Vak waarvan het AF-kader een deel is: 3.82 neemt 640x426, 640x360 (16:9) of 426x426 (1:1); vergroot met 480 / 426. Breedte << 16 | hoogte, 0 = laten zoals het is.
#[no_mangle]
unsafe extern "C" fn af_maat() -> u32 {
    if !vol() { return 0 }
    match r32(VAST + 0x108) { 2 => 720 << 16 | 406, 3 => 480 << 16 | 480, _ => 720 << 16 | 480 }
}

/// Hetzelfde voor het vaste AF-kader van 3.82 (scherpstelling M): 64x42 met een vaste hoek voor 640x426. Geldt ook voor L 4:3 zonder de optie: daar stond het 27 punten te hoog.
#[no_mangle]
unsafe extern "C" fn mf_kader(fp: usize) -> bool {
    if !vol() { return false }
    let (x, y) = (r32(fp - 0x50) as i32 + 32, r32(fp - 0x54) as i32 + 21);
    w32(fp - 0x50, (320 + (x - 320) * 480 / 426 - 36) as u32); w32(fp - 0x54, (y * 480 / 426 - 23) as u32); true
}

static mut WAS: bool = false;
static mut ACTIEF: bool = false;          // de optie staat aan, of ging net uit en het beeld is nog niet terug
/// Elke ronde van hoofdtaak 1. 3.82 vraagt de maat van het livebeeld pas opnieuw als er een instelling van de camera wijzigt; de onze kent ze niet (gekozen in het menu, of van de kaart
/// gelezen na het aanzetten). Dan vragen wij het zoals haar eigen FUN_011d0f48: 0x13f40fc = 1, taak 40 doet het bij het volgende beeld. Enkel in de gewone toestand livebeeld (4).
pub unsafe fn bijhouden() {
    if st!(vol) == 0 || r32(0x13f_22c0) != 4 { return }
    let is = vol(); let pv = crate::anderen::preview(); if pv { ACTIEF = true; } if !ACTIEF { return }          // optie Off: hier gebeurt niets
    if r32(0x13f_4158).wrapping_sub(2) >= 2 && r32(0x13f_41ac) != 1 && is != groot() && r32(0x13f_40fc) == 0 { w32(0x13f_40fc, 1); }
    // het beeld is van maat veranderd: het opnamescherm opnieuw laten tekenen (AF-kader, lijnen), met een gebeurtenis van de firmware zelf
    if is != WAS && r32(0x9d_16b8) == 0 { WAS = is; let f: unsafe extern "C" fn(u32, u32) -> u32 = core::mem::transmute(0xfa_45f8usize); f(0x82b, 0); }
    if !pv && is == groot() && is == WAS { ACTIEF = false; }
}

/// Einde van het klaarzetten in FUN_01460984 (hulplijnen), die bij elk hertekenen van het opnamescherm loopt, ook zonder hulplijnen.
#[no_mangle]
unsafe extern "C" fn raster(fp: usize) {
    crate::menu::raster(fp);
    if !toont() || r32(r32(0x9d_5978) as usize + 0x3470) != 3 { return }          // 3 = opnamescherm
    let (s, v) = (geldt(VAST), r32(0x128_b610) as usize);          // onze stand; verhouding van de camera: 1 = 3:2, 2 = 16:9, 3 = 1:1
    if s == 1 || v.wrapping_sub(1) > 2 { return }
    // hulplijnen: {x, y, breedte, hoogte} voor het scherm, telkens op een even plaats (oneven = optische zoeker); van 640x426 naar het vergrote beeld, liggende lijnen tot de rand
    for (t, n, ligt) in [(0xa0, 4, false), (0x260, 10, false), (0x120, 4, true), (0x320, 6, true), (0x3a0, 4, true)] {
        let mut k = 0;
        while k < n {
            let p = fp - t + (v * n + k) * 8; let (a, b) = (r32(p), r32(p + 4)); let g = |x: u32| (x & 0xffff) as i32 * 480 / 426;
            let mut x = 320 + ((a & 0xffff) as i32 - 320) * 480 / 426; let mut w = g(b);
            if ligt { let e = if x + w > 640 { 640 } else { x + w }; if x < 0 { x = 0 } w = e - x; }
            w32(p, x as u32 & 0xffff | (g(a >> 16) as u32) << 16); w32(p + 4, w as u32 & 0xffff | (g(b >> 16) as u32) << 16);
            k += 2;
        }
    }
    if r32(VAST + 0x17c) == 4 { return }                               // INFO: geen livebeeld, enkel gegevens
    if r32(LIVE + 0x3ec) != 0 { return }                               // loep open: het beeld is vergroot, de randen van de foto liggen dan elders
    // hoogte van de foto in dit beeld: 3264 regels = 480 punten
    if v == 3 { lijn(78, 0, 78, 479, 0); lijn(79, 0, 79, 479, 7); lijn(560, 0, 560, 479, 7); lijn(561, 0, 561, 479, 0); return }
    let h = if s == 2 { 266 } else if v == 2 { 406 } else { 480 };
    if h < 480 { let b = (480 - h) / 2; lijn(0, b - 2, 639, b - 2, 0); lijn(0, b - 1, 639, b - 1, 7); lijn(0, b + h, 639, b + h, 7); lijn(0, b + h + 1, 639, b + h + 1, 0); }
    // zoals de firmware haar hulplijnen tekent: laag 0x12; stijl 2 = wit op 60 % zwart, zoals de donkere stroken; daarna de vorige laag terug
    let (oud, laag, wit) = (r32(0x12a_f19c), core::mem::transmute::<usize, unsafe extern "C" fn(u32)>(0x143_2574), core::mem::transmute::<usize, unsafe extern "C" fn(u32)>(0x145_d250));
    laag(0x12); wit(2); pijl(4, 0xff00_02fb); pijl(616, 0xff00_02fc); laag(oud);
}
/// Gevulde rechthoek van de firmware: hoeken, laag, kleur, dekking.
unsafe fn lijn(x0: i32, y0: i32, x1: i32, y1: i32, kleur: u32) { let f: unsafe extern "C" fn(i32, i32, i32, i32, u32, u32, u32) = core::mem::transmute(0x143_25a8usize); f(x0, y0, x1, y1, 0x12, kleur, 0xff); }
unsafe fn pijl(x: i32, beeld: u32) { let f: unsafe extern "C" fn(i32, i32, i32, i32, u32) = core::mem::transmute(0x143_2cacusize); f(x, 140, 20, 24, beeld); }
