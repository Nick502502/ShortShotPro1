//! Kop, tabbladen en rijen. stand: 0 = keuze op de tabbladen, 1 = keuze in de rijen, 2 = keuzelijst open.
use crate::{*, tabel::*};
/// soorten met een hoofdblad (opname, film, weergave, set-up)
const HOOFD: u32 = 0x53;
/// blad: kolom en rij van de hoeken
#[derive(Clone, Copy)] pub struct Vak { pub x0: i32, pub y0: i32, pub x1: i32, pub y1: i32 }
pub const fn v(x0: i32, y0: i32, x1: i32, y1: i32) -> Vak { Vak { x0, y0, x1, y1 } }
unsafe fn maat(t: u32) -> Vak {
    match t {
        0 | 1 | 4 | 6 | 0x1a => v(5, 3, 0x20, 0x11), 2 | 3 | 5 | 0x10..=0x12 => v(4, 4, 0x20, 0x11), 10 => v(2, 5, 0x20, 0xc), 0x13 => v(5, 6, 0x1e, 0xd), 0x1c => v(0xc, 4, 0x1f, 0x11),
        9 | 0xb..=0xd | 0xf | 0x14..=0x17 | 0x1d | 0x20 | 0x22..=0x24 | 0x27..=0x29 => v(5, 4, 0x1e, 0x11), 0xe => if r32(0x12a_f4f8) == 0 { v(5, 8, 0x1e, 0xf) } else { v(5, 8, 0x1e, 0x11) }, _ => v(0, 0, 0, 0),
    }
}
#[no_mangle] #[link_section = ".text.in"]
pub unsafe extern "C" fn menu_achtergrond(t: u32, blad: u32) {
    if r8(0x12a_f5ab) == 1 && stand(0x5c74) != 0 { return; }          // serviceschermen
    let _l = Laag::nu(); laag(0x11); vlak(1, 1, 0x20, 0x14, 0x12, 0, 0xff);
    let titel = match t { 0 | 1 => if blad & 0xff == 5 { 0x3_d30c } else { 0x20e }, 2 | 3 | 5 => 0x47b, 4 => 0x47a, 6 => 0xc, _ => return };          // 0x3d30c = Extra
    let (x, k) = match t { 2 | 3 | 5 => { laag(0xf); vlak(1, 2, 0x20, 3, 0x10, thema(4), 0xcc); (3, 7) } _ => (9, 0x5d) };
    let y = if x == 3 { 2 } else { 1 };
    if t == 4 || t == 6 { cel(5, 1, ICN | if t == 4 { 0xa1 } else { 0xa3 }); }
    kleur(k); cel(x, y, titel);
    if t < 2 { laag(0xf); kleur(7); cel(5, 1, fw!(0x145_e35c; => u32)()); }          // beeldje van de opnamestand
}
#[no_mangle] #[link_section = ".text.in"]
pub unsafe extern "C" fn blad_tekenen(t: u32, stand: u32, blad: u32, rij: u32) {
    let _l = Laag::nu(); let (stand, blad, rij) = (stand & 0xff, blad & 0xff, rij & 0xff); let n = aantal_rijen(t, blad); let m = maat(t);
    if in_(t, HOOFD) { laag(0x11); cel(m.x0 - 1, m.y0, match stand { 0 => ICN | 0xa7, 1 => ICN | 0xaa, 2 => ICN | 0xb0, _ => 0 }); } else { kader(t, stand, blad, rij, n, m); }
    if rij < n { keuze(t, stand, blad, rij, m); }
    if t == 0x27 && stand == 1 { merken(n, rij, m); }
    if stand == 1 && aantal_bladen(t) > 1 {          // pijlen naar het vorige en volgende blad
        let (x, onder, boven) = pijlplaats(t);
        laag(0xd); kleur(0x63); cel(x + m.x0, onder, ICN | 0x58b); cel(x + m.x0, boven, ICN | 0x5c9);
    }
    for r in 0..n { een_rij(t, stand, blad, rij, r, m); }
}
#[inline(never)] unsafe fn pijlplaats(t: u32) -> (i32, i32, i32) {
    let k = t.wrapping_sub(2) as usize; if k > 0x20 { return (0xd, 0x12, 3); }
    let p = PIJL.get_unchecked(k); ((p >> 10) as i32, (p >> 5 & 31) as i32, (p & 31) as i32)
}
/// kolom << 10 | onderste rij << 5 | bovenste rij, vanaf soort 2 (0x1483bc6, 0x14838ce, 0x14838aa)
static PIJL: [u16; 33] = PIJLEN;
include!("gen.rs");
/// gekozen rij zonder dat ze open is
unsafe fn keuze(t: u32, stand: u32, blad: u32, r: u32, m: Vak) {
    if t == 0 || in_(t, HOOFD | 1 << 0x1a) {
        let y = plaats(t, r); if stand == 1 { laag(0xf); cel(m.x0, y, r32(0x142_d914 + schermkleur() * 8)); laag(0xd); kleur(100); cel(m.x0, y, ICN | 0x5a2); cel(m.x1, y, ICN | 0x5a1); }
        else if stand == 2 { laag(0x10); cel(m.x0, y, ICN | 0xca); }
    } else if stand == 1 {
        let y = plaats(t, r); laag(0xf); let lijst = || keus_aantal(t, blad, r) != 0; let half = |x: i32, tot: i32| { balk(m.x0, x - 1, y); vlak(x, y, tot, y + 1, 0xf, thema(5), 0xff) };
        match t {
            2 | 3 => if lijst() { half(0x19, 0x20) } else { balk(m.x0, 0x20, y) }, 0xb..=0xd if lijst() => half(0x18, 0x1e), 0xe if r < 3 => half(0x10, 0x1e), 0x14 => { balk(m.x0, m.x0, y); balk(m.x0 + 4, 0x1e, y) }
            5 | 10 | 0x10..=0x12 => balk(m.x0, 0x20, y), 0x1c => balk(m.x0, 0x1f, y), 9 | 0xb..=0xf | 0x13 | 0x15..=0x17 | 0x1d | 0x20 | 0x22..=0x24 | 0x27..=0x29 => balk(m.x0, 0x1e, y), _ => {}
        }
    } else if stand == 2 { let y = plaats(t, r); vlak(m.x0, y, m.x1, y + 1, 0x10, 0x66, if t >= 9 && VOL2 >> (t - 9) & 1 != 0 { 0xff } else { 0x99 }); }
}
/// soort 0x27: merkje bij de rij die nu geldt
unsafe fn merken(n: u32, _r: u32, m: Vak) {
    let (gekozen, eerste, nu) = (r8(0x128_b060), r8(0x128_b064), r8(0x128_b08c));
    for r in 0..n { if (eerste + r) & 0xff == nu { merk(m.x0, plaats(0x27, r), gekozen == nu, 0xd); } }
}
/// blad van een submenu: vlak, lijnen, randen, tab links en pijlen
unsafe fn kader(t: u32, stand: u32, blad: u32, rij: u32, n: u32, m: Vak) {
    let vol = |b: u64| t >= 9 && t < 0x2a && b >> (t - 9) & 1 != 0; let v1 = vol(VOL1);
    let (k, d) = match stand { 1 => (0x61, if v1 { 0xff } else { 0xcc }), 2 => if vol(VOL2V) { (0x61, 0xff) } else { (0x2e, 0x99) }, _ => (0, 0) };
    if t == 0x14 { vlak(m.x0, m.y0 + 1, m.x0, m.y1 - 1, 0x11, k, d); vlak(m.x0 + 4, m.y0 + 1, m.x1, m.y1 - 1, 0x11, k, d); } else { vlak(m.x0, m.y0 + 1, m.x1, m.y1 - 1, 0x11, k, d); }
    if stand == 1 && n != 0 {
        let deel = if t >= 2 && t < 0x13 { *WAARDE_X.get_unchecked(t as usize - 2) as i32 } else { 0 }; let y = plaats(t, 0); laag(0x10);
        for r in 0..n {
            let y = y + 2 * r as i32; stijl(0x61, d, 0x5b, d); let l = |a, b| strek(a, b, y, 2, ICN | 0xd6);
            if keus_aantal(t, blad, r) != 0 && m.x0 <= deel && deel <= m.x1 && heeft_waarde(t, blad, r) { l(m.x0, deel - 1); stijl(0x13, d, 0x5b, d); l(deel, m.x1); }
            else if t == 0x14 { l(m.x0, m.x0); l(m.x0 + 4, m.x1); } else { l(m.x0, m.x1); }
        }
    }
    laag(0x11); let (x0, y0, x1, y1) = (m.x0, m.y0, m.x1, m.y1);
    if in_(t, 0x7_042c) {
        if stand == 1 { strek(x0, x1, y0, 1, ICN | 0x11a); strek(x0, x1, y1, 1, ICN | 0x10f); } else { stijl(0x2e, 0x99, 0, 0); strek(x0, x1, y0, 1, ICN | 0x5a5); strek(x0, x1, y1, 1, ICN | 0x5a4); }
    } else if in_(t, 0x30f8_fa00) || matches!(t, 0x20 | 0x22..=0x24 | 0x27..=0x29) {
        if stand == 1 || stand == 2 { kleur(0x61); }
        strek(x0 + 1, x1 - 1, y0, 1, ICN | 0x5b3); strek(x0 + 1, x1 - 1, y1, 1, ICN | 0x5ae);
        cel(x0, y0, ICN | 0x5b4); cel(x1, y0, ICN | 0x5b6); cel(x0, y1, ICN | 0x5af); cel(x1, y1, ICN | 0x5b1);
    }
    if in_(t, 0x7_002c) && (stand == 1 || stand == 2) {          // tab links van het blad
        let x = x0 - 1; let (a, b, c) = if stand == 1 { (0x124, 0x123, 0x122) } else { (0x1b6, 0x5a3, 0x1b2) };
        cel(x, y0, ICN | a); if stand == 1 { stijl(0x39, 0xff, 0x1e, 0xff) } else { stijl(0x2f, 0x99, 0x2e, 0x99) } strek(x, x, y0 + 1, y1 - y0 - 1, ICN | b); cel(x, y1, ICN | c);
    }
    laag(0xd);
    if stand < 2 && (in_(t, 0x0078_ba00) || matches!(t, 0x20 | 0x22..=0x24 | 0x27..=0x29) || t == 0xe && matches!(crate::stand(0x636c), 0 | 2) || t == 0x1d && r32(0x128_b0a8) == 0) { kleur(0x5f); cel(2, 10, ICN | 0x310); }
    if stand == 1 {          // pijl rechts: deze rij gaat verder open
        let nr = rijnummer(t, blad, rij);
        let x = match t { 10 | 0xf | 0x13 | 0x14 => x1 - 1, 0x10 if nr == 3 => return, 0x11 => if nr == 1 { return } else { x1 - 1 }, 0x15 | 0x1c | 0x27 if nr == 0 => return, 0x16 | 0x17 | 0x22 => return, 0x20 if crate::stand(0x37f8) != 1 && rij < 4 => return, _ => x1 };
        achter(false); kleur(100); laag(0xd); cel(x, plaats(t, rij), ICN | 0x5a1); achter(true);
    }
}
/// kleur van een rij: gewoon, gekozen, niet beschikbaar
unsafe fn rijkleur(t: u32, stand: u32, blad: u32, rij: u32, r: u32, gekozen: u32) {
    if r == rij && stand != 0 { return kleur(gekozen); }
    let g = grijs(t, blad, rij, r, 1);
    match (stand, g) { (0, _) => kleur(if g { 0x69 } else { 0x65 }), (1, false) => kleur(0x5a), (_, false) => kleur(0x65), (1, true) => kleur(0x5b), _ => stijl(0x5b, 0x4c, 0, 0) }
}
unsafe fn een_rij(t: u32, stand: u32, blad: u32, rij: u32, r: u32, m: Vak) {
    rijkleur(t, stand, blad, rij, r, 7); let y = plaats(t, r); laag(if stand == 1 { 0xd } else { 0xf });
    let nr = rijnummer(t, blad, r); let uit = vlag(t, blad, r) == 0; let x = m.x0 + 1;
    if uit && (t == 0 && nr == 0x36 || t == 1 && nr == 2) { kleur(match stand { 1 => thema(4), 0 => 0x39, _ => 0x2e }); return cel(MIDDEN, y, fw!(0x146_fa10; => u32)()); }          // een stand zonder keuze: naam in het midden
    let klein = stand == 2 && r != rij && (t == 0 || t == 2);          // naast een open lijst: enkel pictogram en waarde
    if klein {
        let i = icoon(t, blad, r); let w = rood(t, blad, r); if w { bewaar(); voorgrond(8); } regel(x, 0, y, 1, i); if w { terug(); }
        if t == 0 || t == 2 { if heeft_waarde(t, blad, r) { let w = waarde(t, stand, blad, r); let k = rood_(t, blad, r); if k { bewaar(); voorgrond(8); } cel_basis(x + 3, y, w); if k { terug(); } } }
    } else {
        let n = titel(t, blad, r);
        if in_(t, HOOFD | 1 << 0x1a) { regel(x, 0, y, 0, n) } else { cel(if matches!(t, 0x14 | 0x16 | 0x17) { x + 3 } else { x }, y, n) }
    }
    if r8(0x12a_f8e7) != 0 && r32(0x128_b0f0) == 0 { return; }
    if heeft_waarde(t, blad, r) { waarde_tekenen(t, stand, blad, rij, r, nr, y, m.x1); }
    crate::voet::als_getal(t, stand, r == rij, nr, y);
}
unsafe fn waarde_tekenen(t: u32, stand: u32, blad: u32, rij: u32, r: u32, nr: u32, y: i32, x1: i32) {
    let w = if r == rij || stand != 2 { waarde(t, stand, blad, r) } else { 0 }; let beeld = w.wrapping_sub(ICN) < 0x881;
    let kol = if beeld { (x1 - breedte(w)) as i8 as i32 } else { MIDDEN }; let teken = || regel(kol, 0, y, 0, w);
    if t == 0 && matches!(nr, 0x35 | 0x37 | 0x38) { teken() }
    else if !rood_(t, blad, r) {
        rijkleur(t, stand, blad, rij, r, if stand == 2 { 0x68 } else { 0x67 });
        if r8(0x12a_f8e7) != 0 { kleur(0); } teken()
    } else if r8(0x128_b150) == 0 { bewaar(); stijl(0x5c, 0xff, 0, 0x99); achter(false); teken(); achter(true); terug(); } else { teken() }
}
unsafe fn rood_(t: u32, blad: u32, r: u32) -> bool { fw!(0x147_283c; u32, u32, u32 => u32)(t, blad, r) != 0 }
/// tekst van de waarde van een rij; welke dat is, weet de code van de firmware per menusoort
unsafe fn waarde(t: u32, stand: u32, blad: u32, r: u32) -> u32 {
    let f = match t { 0 => 0x147_4628, 1 => 0x146_fe78, 2 => 0x146_fa78, 3 => 0x146_fef4, 6 => 0x146_ea64, 0xb => 0x146_ff84, 0xc => 0x147_0538, 0xe => 0x147_05dc, 0x15 => 0x147_0038, 0x1d => 0x147_0368, 0x23 => 0x147_06dc, 0x24 => 0x147_0828, 0x27 => 0x147_07a4,
        0x29 => { let n = rijnummer(t, blad, r); let n = if n == 0 { fw!(0x147_6aa4; => u32)() } else { 0x12 }; return r32(r32(0x14b_b004 + 12 + n * 24) + 4 * fw!(0x146_ef68; u32 => u32)(n)); }
        _ => return 0 };
    fw!(f; u32, u32, u32 => u32)(stand, blad, r)
}
#[no_mangle] #[link_section = ".text.in"]
pub unsafe extern "C" fn menu_tabbladen(t: u32, stand: u32, blad: u32) {
    let s = voetsoort(t);
    if stand & 0xff == 0 { let (x, x1, b, y1) = if r32(0x9d_5a10) == 1 { (0xf0, 0x690, 0x1e0, 0x438) } else { (0x78, 0x208, 0xf0, 0x1e0) }; fw!(0x143_38cc; u32, u32, u32, u32, u32, u32, u32 => ())(1, x, x, x1, y1 - x, b, 0); }
    if s == 4 { strook_links(t, stand & 0xff, blad & 0xff); }
}
/// kolom met de pictogrammen van alle bladen, onderaan de drie van set-up. Per pictogram drie vormen: gekozen, gewoon, niet beschikbaar
unsafe fn strook_links(t: u32, stand: u32, blad: u32) {
    let _l = Laag::nu(); laag(0xf); let s = if stand == 1 || stand == 2 { stand } else { 0 };
    let van = r32(0x128_b098); let opname = van == 3 || van == 5; let film = opname && r32(0x128_b3d0) == 0x29;          // set-up: vanwaar het geopend werd
    let n = aantal_bladen(if t != 6 { t } else if film { 1 } else if van == 4 || van == 6 { 4 } else { 0 }); let pano = r32(r32(0x9d_59e4) + 4) == 0x1d;
    for i in 0..n {
        let gewoon = (t == 6 || blad != i) as u32; let uit = pano && i > 1 && i != 4;
        let p = match t { 0 => 0x142_ebdc + (i * 3 + s * 15 + if uit { 2 } else { gewoon }) * 4, 1 => 0x142_b9f8 + (s + i) * 12 + 4 * gewoon, 4 => 0x142_d878 + s * 36 + i * 12 + 4 * gewoon,
            _ if film => 0x142_b9f8 + (s + i) * 12 + 4, _ if opname => 0x142_ebdc + (i * 3 + s * 15 + if uit { 2 } else { 1 }) * 4, _ => 0x142_d878 + s * 36 + i * 12 + 4 };
        let k = r32(p); if n < 6 { cel(1, 3 + 2 * i as i32, k) } else { tab(i, if i == 5 { ICN | 0x6ac + match k & 0xffff { 0x221 => 2, 0x22b => 1, 0x272 => 3, _ => 0 } } else { k }) }          // zesde blad = Extra
    }
    let dicht = crate::stand(0x4530) == 1 || r8(0x128_b3d4) != 0 && r32(0x128_b6c0) == 1;
    for i in 0..3 { let k = r32(0x142_96d0 + (i * 3 + s * 9 + if dicht { 2 } else { (t != 6 || blad != i) as u32 }) * 4); let y = (2 * n + 3 + 2 * i) as i32; if y < 15 { cel(1, y, k) } else { tab(n + i, k) } }
}
/// negen bladen passen enkel met 42 punten per pictogram in plaats van 48
unsafe fn tab(i: u32, k: u32) { let m = |a: usize| fw!(a; u32 => u32)(k); fw!(0x148_8808; u32, u32, u32, u32, u32, u32, u32 => ())(0, 48 + 42 * i, m(0x148_c4b0), m(0x148_c51c), 0x18, k, 1); }
