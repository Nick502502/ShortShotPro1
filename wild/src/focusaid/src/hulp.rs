//! Scherptehulp: contrast in het scherpstelveld (0x4ffefaf8, meet 3.82 in elke stand), vergeleken met het hoogste dat je net voorbijdraaide.
use crate::*;
use core::ptr::{addr_of, addr_of_mut};
const N: i32 = 16;               // stappen van de balk
const GROEN: u32 = 59; const GEEL: u32 = 0x55;
use crate::afstel::*;
/// In M meet 3.82 altijd in het midden (venster 0xfff22300 blijft staan), ook als je het scherpstelveld verplaatst. Dan zou de hulp iets anders beoordelen dan wat in het kader staat: geen hulp.
/// 0x9caf68: y en x van het veld, 1 tot 7; 4,4 = midden
unsafe fn midden() -> bool { read_volatile(0x9c_af68 as *const u16) == 0x0404 }
/// scherpstelling M, opnamescherm, ontspanknop los, en de schakelaar van deze zoeker aan. MF ASSIST doet er niet toe
unsafe fn mag() -> bool {
    if half() || !opname() || inst(0xf4) != 0 || !midden() { return false }
    let e = read_volatile(addr_of!((*STAND).hulp_evf));                 // een keuze voor alles (hulp); hulp_evf 0 = niet op lcd en EVF, 2 = enkel daar
    read_volatile(addr_of!((*STAND).hulp)) == 1 && if optisch() { e != 2 } else { e != 0 }
}
unsafe fn aan() -> bool { mag() && loep_stand() == 0 }
/// in de plaats van bl 0x11111e0: na elke lichtmeting
#[no_mangle]
pub unsafe extern "C" fn meting(a: u32, b: u32, c: u32, d: u32) -> u32 {
    let r = camera!(0x111_11e0, fn(u32, u32, u32, u32) -> u32)(a, b, c, d);
    let nu = klok(); let gat = nu.wrapping_sub(w!(tijd)); w!(tijd = nu);
    let loep = !half() && opname() && inst(0xf4) == 0 && loep_stand() != 0;
    if loep || r32(r32(0x77_cd54)) & 0x2000 != 0 { w!(stil = 12); if w!(getoond) != -1 { w!(getoond = -1); } }          // loep of wissel van zoeker: de top onthouden, niets meten
    else if !aan() { if w!(n) != 0 { w!(n = 0); w!(getoond = -1); } }                                                      // half indrukken, menu, AF: opnieuw beginnen
    else {
        let z = inst(0x1b0); if z != w!(waar) { w!(waar = z); w!(n = 0); w!(getoond = -1); }                                // elke zoeker meet apart
        if gat > 30 && w!(stil) == 0 { w!(n = 0); w!(getoond = -1); }                                                      // bij half indrukken meet 3.82 even niet: ook dan opnieuw beginnen
        let k = w!(stil); let v = (r32(0x4ffe_faf8) & 0xffff) as i32;
        if k > 0 {
            w!(stil = k - 1);
            if k == 1 && w!(n) != 0 { let g = v << 8; if g < w!(hoog) / 2 { w!(n = 0); } else { w!(vorig = [v as u32; 2]); w!(glad = g); } }          // terug van de loep: verder met dezelfde top
        } else { reken(v) }
    }
    r
}
/// grof helderheidsbeeld uit de lichtmeting van de camera (0x4ffed834: vlakken van 16 x 16 sommen, hier het tweede = groen): 16 vakken in delen van 1024, en het geheel
unsafe fn merk() -> ([u32; 16], u32) {
    let mut m = [0u32; 16]; let mut i = 0;
    while i < 256 { m[(i >> 6) * 4 + (i >> 2 & 3)] += r32(0x4ffe_d834 + 0x400 + 4 * i as u32) >> 4; i += 1; }
    let t: u32 = m.iter().sum(); let d = (t >> 10).max(1); for v in m.iter_mut() { *v /= d; } (m, t)
}
/// 0 zelfde beeld, 1 licht wisselt, 2 ander beeld of ander licht
unsafe fn beeld(top: bool) -> u32 {
    let k = w!(tel) + 1; w!(tel = k); if k & 3 != 0 && !(top && w!(ref_t) == 0) { return w!(licht) }
    let (m, t) = merk(); if t < 1024 { return 0 }                    // geen lichtmeting: niets te vergelijken
    if top || w!(ref_t) == 0 { w!(ref_m = m); w!(ref_t = t); w!(anders = 0); w!(licht = 0); return 0 }
    let r = w!(ref_m); let mut d = 0; let mut i = 0; while i < 16 { d += m[i].abs_diff(r[i]); i += 1; }
    let l = t.abs_diff(w!(ref_t)) / (w!(ref_t) >> 10).max(1);
    if d > BEELD || l > LICHT { let a = w!(anders) + 1; w!(anders = a); if a >= ANDERS { return 2 } } else { w!(anders = 0); }
    w!(licht = (l > LICHT_STIL) as u32); w!(licht)
}
unsafe fn reken(v: i32) {
    if v == 0 { return }
    let mut n = w!(n); let [p, q] = w!(vorig); w!(vorig = [q, v as u32]);
    if n < 2 { w!(vorig = [v as u32; 2]); }
    let (p, q) = (p as i32, q as i32);
    let m = if n < 2 { v } else { p.min(q).max(p.max(q).min(v)) } << 8;                     // middelste van drie: een losse uitschieter telt niet
    if n >= 6 && beeld(w!(voorbij) == 0 && w!(glad) >= w!(hoog)) == 2 { n = 0; }                                 // ander beeld: opnieuw beginnen, groen mag niet op een oud onderwerp slaan
    if n == 0 { w!(glad = m); w!(hoog = m); w!(laag = m); w!(ruis = m / 50); w!(voorbij = 0); w!(bekend = 0); w!(groen = 0); w!(onder = 0); w!(dicht_n = 0); w!(vol = 0); w!(ref_t = 0); w!(anders = 0); w!(licht = 0); }
    w!(n = (n + 1).min(1000));
    let mut g = w!(glad); let mut ru = w!(ruis); if n > 3 { ru += ((m - g).abs() - ru) / 24; w!(ruis = ru); }
    g += (m - g) / GLAD; w!(glad = g); ru = ru.min(g / RUIS_MAX);
    if n < 6 { w!(hoog = g); w!(laag = g); if n == 0 && w!(getoond) != -1 { w!(getoond = 0); } return }       // eerst tot rust komen
    let vol = w!(vol); let vol = if v as u32 >= VOL { (vol + 1).min(12) } else { vol.saturating_sub(1) }; w!(vol = vol);
    let (mut h, mut l) = (w!(hoog), w!(laag));
    h -= (h - g) / VERGEET; l += (g - l) / VERGEET;                                          // heel traag vergeten
    if g > h { if g - h > (h / HOGER).max(3 * ru / 2) { w!(voorbij = 0); } h = g; }          // duidelijk hoger dan ooit: de top is nog niet voorbij
    if g < l { l = g; }
    w!(hoog = h); w!(laag = l);
    let ver = h - l; let klaar = ver >= (h / MIN).max(MIN_RUIS * ru / 2);
    if klaar && g < h - (h / WEG).max(ver / WEG_R).max(WEG_RUIS * ru / 2) { w!(voorbij = 1); w!(bekend = 1); }
    let mut gr = w!(groen);
    if vol > 6 || w!(voorbij) == 0 || !klaar || w!(licht) != 0 { gr = 0; w!(onder = 0); w!(dicht_n = 0); }          // onzeker = niet groen
    else if g >= h - (h / AAN).max(ver / AAN_R).max(AAN_RUIS * ru / 2) { let k = w!(dicht_n) + 1; w!(dicht_n = k); if k >= 2 { gr = 1; w!(onder = 0); } }
    else if g < h - (h / UIT).max(ver / UIT_R) { w!(dicht_n = 0); let o = w!(onder) + 1; w!(onder = o); if o >= NA { gr = 0; } }
    else { w!(dicht_n = 0); w!(onder = 0); }
    w!(groen = gr);
    // wat er moet staan: bit 8 groen, bit 9 vol, bit 10 top gekend, onderaan de stap
    let oud = w!(getoond);
    let x = if w!(bekend) != 0 {                                                              // de top is al eens gezien: hoe ver zit je eronder
        let bereik = (h - l).max(h / 8).min(h / 3); (((g - h + bereik).max(0) >> 8) * (N * 8)) / (bereik >> 8).max(1)
    } else { ((g - l) >> 8) * 112 / (((g - l) + h / 12) >> 8).max(1) };                       // nog niet: vol lopen naarmate het contrast stijgt boven het laagste, tot hoogstens 14 van 16
    let o = oud & 0xff; let mut s = if oud >= 0 && (x - o * 8).abs() < 8 { o } else { (x + 4) / 8 };          // pas verspringen als het een hele stap scheelt
    s = if gr != 0 { N } else { s.max(0).min(N - 1) };                                        // helemaal vol is enkel voor groen
    s |= (gr as i32) << 8 | ((vol > 6) as i32) << 9 | (w!(voorbij) as i32) << 10;
    let k = w!(wacht); if k > 0 { w!(wacht = k - 1); return }
    if s != oud { w!(getoond = s); w!(wacht = 5); camera!(0xfa_45f8, fn(u32, u32))(0x82b, 0); }   // zo vraagt 3.82 zelf een nieuw beeld als de lichtmeting verandert
}
unsafe fn doos(x0: i32, y0: i32, x1: i32, y1: i32, dikte: u32, kleur: u32) { camera!(0x143_39b8, fn(u32, i32, i32, i32, i32, u32, u32))(1, x0, y0, x1, y1, dikte, kleur) }
/// in de plaats van bl 0x14339b8: het scherpstelveld bij M
#[no_mangle]
pub unsafe extern "C" fn veld(aanw: u32, mut x0: i32, mut y0: i32, mut x1: i32, mut y1: i32, mut dikte: u32, mut kleur: u32) {
    if optisch() { let [dx, dy] = crate::kader::schuif(); x0 += dx; x1 += dx; y0 += dy; y1 += dy; }
    let s = if aan() { w!(getoond) } else { -1 };
    if s >= 0 { dikte += 1; if s & 0x200 != 0 { kleur = GEEL } else if s & 0x100 != 0 { kleur = GROEN; dikte += 1; } }
    camera!(0x143_39b8, fn(u32, i32, i32, i32, i32, u32, u32))(aanw, x0, y0, x1, y1, dikte, kleur);
    if s < 0 { return }
    let bx = (x0 + x1) / 2 - 2 * N; let by = if y1 > 366 { y0 - 17 } else { y1 + 11 };
    doos(bx - 4, by - 4, bx + 4 * N + 3, by + 11, 2, kleur);
    let v = s & 0xff; if v > 0 { doos(bx, by, bx + 4 * v - 1, by + 7, 4, kleur); if v > 1 { doos(bx + 3, by + 3, bx + 4 * v - 4, by + 4, 2, kleur); } }
    if s & 0x400 != 0 { doos(bx + 4 * N + 8, by - 7, bx + 4 * N + 9, by + 14, 2, kleur); }          // de top is gevonden: streep aan het einde, daar moet je weer naartoe
}
