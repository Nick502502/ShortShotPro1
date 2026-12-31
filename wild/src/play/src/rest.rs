//! Kleinere stukken: het hulpvakje bij inzoomen, de meldingsbalk, het kader in het overzicht, de diavoorstelling en het weergavemenu.
use crate::{camera::*, Rij, I};
const GROOT: u32 = 0x9d5a10;          // 1 = beeld naar een groot scherm: alles dubbel en verschoven
unsafe fn u16_(a: u32) -> u32 { r16(a) as u32 }
unsafe fn kader(x: u32, y: u32, x2: u32, y2: u32, k: u32) {
    if r32(GROOT) == 1 { rechthoek_vast(1, (x + 0xa0) * 2, (y + 0x1e) * 2, (x2 + 0xa0) * 2, (y2 + 0x1e) * 2, 8, k) } else { rechthoek_vast(1, x, y, x2, y2, 4, k) }
}
/// waar het vakje valt binnen [a, b], minstens 4 punten van de rand; m = midden, n = lengte
fn vak(a: u32, b: u32, m: u32, n: u32) -> (u32, u32) {
    let w = |v: u32| v & 0xffff; let i = |v: u32| v as i32; let (mut l, mut r) = (w(m.wrapping_sub(n / 2)), 0);
    if i(a + 2) < i(l) - 2 { r = w(n / 2 + m); } else { l = w(a + 4); r = w(n + l - 1); if i(b) - 2 <= i(r + 2) { r = w(b - 4); } }
    if i(b) - 2 <= i(r + 2) { r = w(b - 4); l = w((r + 1).wrapping_sub(n)); if i(l) - 2 <= i(a + 2) { l = w(a + 4); } } (l, r)
}
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_zoomhulp(p: u32) {
    let p = p & 0xff; let l0 = laag_nu(); if !matches!(p, 1 | 2 | 3 | 6) { laag(l0); return; }
    let (d, a, g) = if p == 1 { let d = r32(0x9d597c); (d, d + 0x144, d + 0x168) } else { let d = d5984(); (d, d + 0x104, d + 0x110) };
    let (w0, h, stap, beeld) = (u16_(g), u16_(g + 2), u16_(g + 4), r32(g + 8)); let (cw, ch, cx, cy, fw, fh) = (u16_(g + 12), u16_(g + 14), u16_(g + 16), u16_(g + 18), u16_(g + 20), u16_(g + 22)); let w = w0 & 0xfffe;
    let pijl = [r8(a), r8(a + 1), r8(a + 2), r8(a + 3)]; if beeld == 0 { return; }
    let deel = |v: u32, f: u32| if f == 0 { 1000 } else { v * 1000 / f };
    let (x0, y0, x1, y1);
    if w < h { let x = (0x1cc + ((0x78u32.wrapping_sub(w)) >> 1)) & 0xfffe; x0 = x; x1 = x + w - 1; y0 = 0xfc; y1 = h + 0xfb; } else { x0 = 0x1cc; x1 = w + 0x1cb; y0 = ((0x78 - h as i32) / 2 + 0xfc) as u32 & 0xffff; y1 = (y0 + h).wrapping_sub(1) & 0xffff; }
    let (mut b, mut o) = (w * deel(cw, fw) / 1000 & 0xffff, h * deel(ch, fh) / 1000 & 0xffff);
    if cw < ch { if o < 12 && ch != 0 { b = cw * 12000 / ch / 1000; o = 12; } } else if b < 12 && cw != 0 { o = ch * 12000 / cw / 1000; b = 12; }
    let (mx, my) = (x0 + w * deel(cx + (cw >> 1) & 0xffff, fw) / 1000 & 0xffff, y0 + h * deel(cy + (ch >> 1) & 0xffff, fh) / 1000 & 0xffff);
    let ((l, r), (t, u)) = (vak(x0, x1, mx, b), vak(y0, y1, my, o));
    let k = themakleur(5); kader(x0, y0, x1, y1, 7); kader(l, t, r, u, k);
    let mut nieuw = 0; if p == 2 { let (q, s) = (0x12b9778u32, d + 0x20); for i in (0..0x40).step_by(4) { let v = core::ptr::read_unaligned((s + i) as *const u32); if r32(q + i) != v { nieuw = 1; w32(q + i, v); } } }
    bitmap(1, beeld, x0, y0, w, h, stap, nieuw); laag(0xf); stijl(10); teken_breed(0x16, 0x1f, 10, 8, 1, I | 0x370);
    if p != 6 {
        let m = x0 + (w0 >> 1); let zet = |x: u32, y: u32, t: u32| punt_kleur(x & 0xffff, y & 0xffff, 7, 0xff, 0, 0, 0, I | t);
        if pijl[0] != 0 { zet(m.wrapping_sub(beeld_breedte(I | 0x7d5) >> 1), y0.wrapping_sub(0x20), 0x7d5); } if pijl[1] != 0 { zet(m.wrapping_sub(beeld_breedte(I | 0x7d2) >> 1), y1 + 8, 0x7d2); }
        if pijl[2] != 0 { zet(x0 - 0x2a, 0x120, 0x7d3); } if pijl[3] != 0 { zet(x1 + 2, 0x120, 0x7d4); }
    }
    laag(l0);
}
/// balk in het midden met een melding, bijvoorbeeld READ ERROR of NO IMAGE
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_balk(id: u32, voor: u32, icoon: u32) {
    let id = id & 0xffff; let l = laag_nu(); let f = fout(); if balk_mag() == 0 { laag(l); return; }
    let n = (bericht_rijen(id) & 0x1ff) >> 1; let (mut y, mut y2) = (11u32.wrapping_sub(n) & 0xff, (n + 10) & 0xff); let breed = if voor == 0 { 0 } else { bericht_cellen(voor) };
    let s = scherm_nr() & 0x3ff; let dag = (s == 0x6c || s == 0x6d || (s == 0x5f && stand() == 7)) && id == 0x665 && r32(0x12af758) == 0;
    let x = if dag { y -= 1; y2 -= 1; 8 } else { 1 }; let (vx, vx2, tx, ix) = if dag { (8, 10, 11, if icoon == 0 { 9 } else { 8 }) } else { (2, 4, 5, if icoon == 0 { 3 } else { 2 }) };
    vlak_stijl(x, y, 0x20, y2, 0xc, 0x12); laag(0xb); stijl_zet(7, 0xff, 0, 0);          // wit: stijl 0x17 is zwart, en de haak van onze menustijl herkende enkel de oude plaats
    if voor == 0 { teken(tx, y, id); } else { teken(tx, y, voor); teken(tx + breed, y, id); }
    let (k, t) = if icoon != 0 { (8, icoon) } else if matches!(f, 0x3c..=0x3f | 0x37) || id == 0x64b { (0x16, I | 0x328) } else { (5, I | 0x328) };
    vlak_stijl(vx, y, vx2, y2, 0xc, k); stijl(k); teken(ix, y, t); w32(0x12af254, 1); laag(l);
}
/// kader rond het gekozen vakje in het overzicht van honderd
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_raster() {
    let l = laag_nu(); let n = r32(d5978() + 0x50a4) as i32; if n >= 0 {
        let (r, k) = ((n / 10) as u32, (n % 10) as u32); let c = themakleur(8);
        if r32(GROOT) == 1 { rechthoek(1, k * 0x90 + 0xf0, r * 0x6c, k * 0x90 + 0x17f, r * 0x6c + 0x6b, 8, c) } else { rechthoek(1, k * 0x40, r * 0x30, k * 0x40 + 0x3f, r * 0x30 + 0x2f, 4, c) }
    } laag(l);
}
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_dia_blokjes() {
    let n = r32(0x12af274); let k = themakleur(4);
    for i in 0..9 { if r8(0x1427e70 + i + n * 9) == 0 { stijl(0x10); } else { stijl_zet(k, 0xcc, 0, 0); } teken(2 * (i % 3 + 1), [2, 3, 5][i as usize / 3], I | if i / 3 == 1 { 0x7e5 } else { 0x7e4 }); }
}
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_klok() {
    let (mut dag, mut tijd) = ([0u32; 4], [0u8; 8]); stijl(0x4c); let v = [dag.as_mut_ptr() as u32, tijd.as_mut_ptr() as u32]; klok(v.as_ptr()); stijl(0xd);
    let (u, m) = (tijd[0] as i32, tijd[1] as i32); let mut r = Rij::new(); if u < 10 { r.c(b' '); } r.g(u); cijfers_groot(0x1b, 2, r.p()); teken(0x1d, 2, I | 0x48d);
    let mut r = Rij::new(); if m < 10 { r.c(b'0'); } r.g(m); cijfers_groot(0x1e, 2, r.p());
}
/// het weergavemenu; de rijen zelf tekent het gewone menu
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn sbc() {
    if af250() == 1 { return; } menu_variant(4); let (o, n) = (r32(0x12af30c), r32(0x12af308));
    match o { 1 => overgang(2), 8 => overgang(3), 7 | 9 | 0x11 | 0x12 => overgang(o), _ => {} }
    let b = |a: u32| r8(a) as u32; let (stap, blad, rij, keuze, eerste) = (b(0x128b054), b(0x128b058), b(0x128b05c) % 7, r32(0x128b060), b(0x128b064)); let s = if matches!(n, 1 | 7 | 9) { 2 } else { stap };
    menu_achtergrond(4, blad); blad_tekenen(4, s, blad, rij); menu_tabbladen(4, s, blad); if matches!(n, 7 | 9) { keuzelijst(4, 2, blad, rij, r32(0x12af31c), 0); } else { keuzelijst(4, s, blad, rij, keuze & 0xff, eerste); }
    if !matches!(n, 1 | 7 | 9) { if s < 2 { onderschrift_b(0x210, 1, 0x13); } } if !matches!(n, 7 | 9) { w32(0x12af31c, keuze); }
}
/// foto's kiezen om te wissen of te beveiligen: vakjes en vinkjes in het overzicht van negen
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_merken() {
    let (hier, a, b, aan) = (r32(0x128bac8), r16(0x128bac0), r16(0x128babe), r16(0x128babc)); let l = laag_nu(); let groot = r32(GROOT) != 0;
    for i in 0..9u32 {
        let t = if groot { 0x142aa78 } else { 0x142fc9c } + 4 * i; let (x, y) = (core::ptr::read_volatile(t as *const i16) as i32, core::ptr::read_volatile((t + 2) as *const i16) as i32); let (dx, dy, dv) = if groot { (0xc, 0x30, 0x5c) } else { (0, 0x24, 0x50) };
        let zet = |y: i32, id: u32| { laag(0x11); teken_punt((x + dx) as i16 as u32, y as i16 as u32, id); laag(l); };
        if (a | b) >> i & 1 != 0 { zet(y + dy, I | 2); }
        if aan >> i & 1 != 0 { let k = (r8(d5988() + 0x1f) >> 5) as u32; zet(y + dv, if hier & 0xff == i { if k < 6 { r32(0x146dd60 + 4 * k) } else { I | 0x18 } } else { I | 0x14 }); }
    }
}
