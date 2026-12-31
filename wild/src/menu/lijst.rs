//! De keuzelijst rechts van een rij: vak, balk, teksten, pijlen, merkje bij de geldende keuze en de voetregels.
use crate::{*, tabel::*, blad::{v, Vak}};
/// plaats en soort van het vak (FUN_01475030)
unsafe fn vak(t: u32, nr: u32) -> (Vak, u32) {
    const ROL: Vak = v(0xc, 2, 0x20, 0x11); const SMAL: Vak = v(0x1b, 4, 0x20, 0x11); const MIDDEL: Vak = v(0xd, 4, 0x20, 0xf);
    let (mut m, s) = match (t, nr) {
        (0, 8 | 9) | (1, 0) | (0x15, 3) => (SMAL, 6), (0, 0x18) | (1, 5) | (0x15, 4) | (0x18 | 0x1a, _) => (SMAL, 1), (0, 0x35 | 0x38) => (v(0x1b, 3, 0x20, 0x10), 4), (0, 0x37) => (v(0xd, 2, 0x20, 0xb), 3),
        (0 | 1 | 4 | 6, _) => (ROL, 7), (2, 0xb | 0xc) => (v(0x1b, 4, 0x20, 0xd), 6), (0x19, _) => (v(0x19, 4, 0x20, 0xf), 2),
        (0x1c, 3) => (SMAL, 10), (0x1c, 4) => (SMAL, 9), (0x1c, 1) => (v(0x15, 4, 0x20, 0x11), 8), (0x1c, _) => (v(0x15, 4, 0x20, 0xf), 8), (0x1d, _) => (MIDDEL, 0xb), (0x24, _) => (v(0xd, 4, 0x20, 0x11), 0), _ => (MIDDEL, 0),
    };
    if t == 0 && r32(0x128_b0a8) != 0 { let d = match nr { 0 | 5 | 7 | 0x11 | 0x14 | 0x1c | 0x31 => 2, 1 | 4 => 1, _ => 0 }; m.y0 += d; m.y1 += d; }          // rechtstreeks met Fn geopend: onder een titelbalk
    (m, s)
}
/// lijst met een eigen beeld als achtergrond (over het hele blad), of een klein vak met randen
fn groot(t: u32, nr: u32) -> bool { match t { 0 => !matches!(nr, 8 | 9 | 0x18 | 0x35 | 0x37 | 0x38), 1 => nr >= 1 && nr != 5, 4 | 6 => true, _ => false } }
fn met_merk(t: u32, nr: u32) -> bool { match t { 0 => nr != 0x1b, 1..=3 | 6 | 0xb..=0xe | 0x15 | 0x18..=0x1a | 0x1c | 0x1d | 0x23..=0x25 | 0x27 | 0x29 => true, _ => false } }
// Begin van FUN_014812ac: het receptenblad tekent hier eerst zijn voetregel (zelfde haak als in 4.6, op dezelfde plaats in het verloop).
core::arch::global_asm!(".section .text.in, \"ax\", %progbits", ".arm", ".balign 4", ".global keuzelijst", "keuzelijst:", ".word 0xe7f000f0", ".global keuzelijst_door", "keuzelijst_door:", "pop {{r4, r5, r6, r7, r8, r10, r11, lr}}", "b keuzelijst_teken");
#[no_mangle]
unsafe extern "C" fn keuzelijst_teken(t: u32, stand: u32, blad: u32, rij: u32, gekozen: u32, eerste: u32) {
    if stand & 0xff != 2 { return; }
    let _l = Laag::nu(); let (blad, rij, gekozen, eerste) = (blad & 0xff, rij & 0xff, gekozen & 0xff, eerste & 0xff);
    let nr = rijnummer(t, blad, rij); let (m, s) = vak(t, nr); let g = groot(t, nr); let n = keus_zicht(t, blad, rij) as i8 as i32; let y0 = keus_rij(t, blad, rij, 0);
    let fn_ = r32(0x128_b0a8) != 0; let (x0, x1) = (m.x0, m.x1);
    if g {
        laag(0xe); cel(x0, m.y0, ICN | 0xbf); if !fn_ { laag(0xd); kleur(0x5f); cel(x0, m.y0 + 7, ICN | 0x310); }
    } else {
        vlak(x0, m.y0, x1, m.y1, 0xe, 0x61, 0xff);
        if s != 3 {          // randen; bij soort 4 zonder linkerrand
            let l = if s == 4 { x0 } else { x0 - 1 }; laag(0xe); let (a, b) = (m.y0 - 1, m.y1 + 1);
            cel(l, a, ICN | 0x124); cel(l, b, ICN | 0x122); strek(l + 1, x1, a, 1, ICN | 0x11a); strek(l + 1, x1, b, 1, ICN | 0x10f);
            if s != 4 { stijl(0x62, 0xff, 0x62, 0xff); strek(l, l, m.y0, m.y1 - m.y0 + 1, ICN | 0x123); }
        }
        laag(0xd); for i in 0..n { stijl(0, 0, 0x62, 0xff); strek(x0, x1, y0 + 2 * i, 2, ICN | 0xd6); }
        if s != 3 && s != 4 { let hoog = matches!(s, 1 | 6); if !hoog || !fn_ { kleur(0x5f); cel(x0 - 1, m.y0 + if hoog { 6 } else { 5 }, ICN | 0x310); } }
    }
    let i = gekozen as i32 - eerste as i32; let yk = if i >= 0 && i < n { y0 + 2 * i } else { 0 };          // gekozen regel
    if g { laag(0xc); cel(x0 + 1, yk, r32(0x142_d918 + schermkleur() * 8)); } else {
        laag(0xc); fw!(0x145_b204; i32, i32, i32, i32 => ())(x0, yk, x1, yk + 1);
        if match t { 0x15 => nr == 4 && r32(0x128_b5f8) == 10, 0x18 | 0x1a | 0x21 => true, 0x19 => r32(0x12a_f5b0) == 0x33, 0x1c => nr == 4 && gekozen == 2, _ => false } { laag(0xb); cel(x1, yk, ICN | 0x311); }
    }
    let x = if g { x0 + 1 } else { x0 };
    for i in 0..n {
        let p = (eerste + i as u32) & 0xff; let dit = eerste as i32 + i == gekozen as i32; let y = y0 + 2 * i;
        kleur(if dit { 7 } else if t != 0x19 && grijs(t, blad, rij, p, 2) { 0x5b } else { 0x5a }); laag(0xb);
        if t == 0x19 { achter(false); fw!(0x145_5aec; i32, i32, u32 => ())(x + 1, y, r32(0x142_8ef8 + 4 * p)); achter(true); continue; }          // kleurtemperaturen
        let w = keuze(t, blad, rij, p);
        if !bijzonder(t, nr, gekozen, p, x, y, w) { if g { regel(x + 1, 0x20, y, 0, w); } else { achter(false); cel(x + 1, y, w); achter(true); } }
        if dit { voet(t, nr, p); }
    }
    let r = keus_aantal(t, blad, rij) as i8 as i32; laag(0xd); kleur(0x63);          // pijltjes als niet alles past
    let (px, meer, d) = match s { 0 | 0xb => (0x13, 6, 1), 1 => (0x1d, 7, 1), 2 => (0x1b, 6, 1), 4 | 9 | 10 => (0x1d, 6, 1), 6 => (0x1d, 8, 1), 7 => (0x17, 7, 0), 8 => (0x17, 6, 1), _ => (0, 127, 0) };
    if r > meer { cel(px, m.y0 - d, ICN | 0x5c9); cel(px, m.y1 + d, ICN | 0x58b); }
    let nu = r32(0x128_b08c); if met_merk(t, nr) && nu >= eerste && nu < eerste.wrapping_add(n as u32) { merk(x, y0 + 2 * (nu - eerste) as i32, gekozen == nu, if gekozen == nu { 0xb } else { 0xd }); }
    crate::voet::voet_opgelegd(t, nr);
}
const PIJL: u32 = ICN | 0x5a1;
/// keuzes met iets extra op hun regel; false: gewone tekst
unsafe fn bijzonder(t: u32, nr: u32, gekozen: u32, p: u32, x: i32, y: i32, w: u32) -> bool {
    let dit = p == gekozen; let gewoon = |los: bool| { if los { achter(false); } cel(x + 1, y, w); achter(true); };
    match (t, nr) {
        (0, 1) | (0x15, 1) => { cel(x + 1, y, w); if dit && p == 0x13 { achter(false); kleur(100); regel(0x20, 0x20, y, 0, PIJL); achter(true); } }          // ISO: AUTO gaat verder open
        (0, 4 | 0x3d | 0x3e) | (2, 7..=9) => {          // beeldmaat, met het aantal foto's dat er nog op kan
            if dit { achter(false); } cel(x + 1, y, w);
            if r32(0x128_b45c) != 3 { let mut s = crate::voet::Tekst::nieuw(); s.getal(beelden_over(p, nr), 5); s.cel(if in_(r32(0x12a_f298), 0x4440_0000) { x + 1 } else { x + 13 }, y); } achter(true);
        }
        (0, 0x14) => { gewoon(dit); film(dit, 0x18, p, y); }
        (0, 0x15) => { verder(dit, x, y, w); film(dit, 0x1b, p, y); }
        (0, 0x16) => verder(dit, x, y, w),
        (0, 0x1b) => crate::voet::knoppen(dit, x, p, y, w),
        (0, 0x3b | 0x3c) | (2, 5 | 6) => {
            if dit { achter(false); } cel(x + 1, y, w); let d = r32(0x128_b184);
            let e = if matches!((t, nr), (0, 0x3b) | (2, 5)) { match (d, p) { (0 | 1, 4) => 0x714, (0, 5) => 0x70a, _ => 0 } } else { match (d, p) { (0 | 1, 0) | (0, 1) => 0x714, _ => 0 } };
            if e != 0 { cel(x + 6, y, ICN | e); } achter(true);
        }
        (0, 0x44) | (1, 3) | (3, 0) => { if dit { achter(false); } cel(x + 1, y, w); let k = w.wrapping_sub(0x39c); regel(x + 1, 0x20, y, 0, if k < 5 { r32(0x148_3a10 + 4 * k) } else { 0 }); achter(true); }
        (1, 4) => return true,
        (6, 1) => { gewoon(dit); if p == 1 { fw!(0x143_24a0; u32 => ())(0); fw!(0x143_2480; u32 => ())(0); if gekozen == 1 { cel(0x1f, y, PIJL); } } }
        _ => return false,
    }
    true
}
unsafe fn verder(dit: bool, x: i32, y: i32, w: u32) { if dit { achter(false); } cel(x + 1, y, w); achter(true); if dit { kleur_los(100); cel(0x1f, y, PIJL); } }
/// enkel de kleur: de dekking blijft die van de regel, de rand gaat weg
unsafe fn kleur_los(k: u32) { voorgrond(k); fw!(0x143_24a0; u32 => ())(0); fw!(0x143_2480; u32 => ())(0); }
unsafe fn film(dit: bool, x: i32, p: u32, y: i32) { kleur(if dit { 0x67 } else { 0x68 }); cel(x, y, fw!(0x147_0310; u32 => u32)(p)); }
/// voetregel bij de gekozen waarde
unsafe fn voet(t: u32, nr: u32, p: u32) {
    match (t, nr) {
        (0, 4 | 0x3d | 0x3e) => crate::voet::beeldmaat(nr, p), (2, 7..=9) => crate::voet::beeldmaat(nr, p),
        (0, 0x44) | (1, 3) => crate::voet::filmmaat(p), (0, 1) | (0x15, 1) if p == 0x13 => iso_auto(), _ => {}
    }
}
unsafe fn iso_auto() {
    vlak(1, 0x13, 0x20, 0x14, 0x10, 17, 0xcc); achter(false); kleur(7);
    let punt = |x: i32, n: u32| fw!(0x143_33f0; i32, i32, u32 => ())(x, 0x1b4, n);
    cel(2, 0x13, ICN | 0x86c); punt(100, fw!(0x147_a270; => u32)()); cel(0xc, 0x13, ICN | 0x86d); punt(300, fw!(0x147_a30c; => u32)()); cel(0x16, 0x13, ICN | 0x86e); punt(500, fw!(0x147_a3a8; => u32)()); achter(true);
}
