//! Een foto bekijken: wat eronder en eroverheen staat.
use crate::{camera::*, info::*, Rij, I};

/// een reeks (snel na elkaar genomen) die als een geheel getoond wordt
unsafe fn reeks() -> bool { reeks_n() != 0 && if b3e8() == 1 { b3f0() != 0x1c || b414() == 1 } else { (b3f4() == 1 && b3fc() == 1) || b414() == 1 || b418() == 1 } }
unsafe fn scherm() -> u32 { (scherm_nr() & 0x3ff) as u32 }
unsafe fn over(n: u32, f: impl FnOnce()) { bg_uit(); stijl(n); f(); bg_aan(); }

#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_picto(id: u32) {
    let s = scherm(); let (k, y) = if s == 0x66 || s == 0x63 { (0, 2) } else if id == I | 0x5ee { (8, 2) } else { (0, 0x13) }; stijl(k); teken(2, y, id);
}
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_leesfout() { if zoeker() != 1 { stijl(10); balk(0x665, 0, I | 0x7d0); } }
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_soort_teken() { p_picto(I | if soort() == 4 { 0x5ee } else { 0x7c1 }) }
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_teken_72e() { let v = b740(); over(2, || if v == 0 { teken(0x12, 2, I | 0x72e) }) }
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_sterren(p: u32) {
    let n = sterren_n() as u32; if zoeker() == 1 { return; } over(2, || for i in 0..n.min(5) { teken(5 + 2 * i, 4, I | 0x7e9) });
    if p == 0xab || (p == 0x5f && stand() == 8) { stijl(0x22); for i in n..5 { teken(5 + 2 * i, 4, I | 0x7e9); } }
}
/// 100-0001, of bij een foto uit een ander toestel de naam die erin staat
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_bestandsnaam(x: u32, y: u32) {
    const MAP: u32 = 0x128b748; const NAAM: u32 = 0x128b750; let v = b764(); bg_uit(); stijl(2);
    if v & 1 == 0 {
        if v & 4 == 0 { pen_x(x); pen_y(y); } else { teken(0x15, 2, I | 0x306); }
        tekst_pen(Rij::new().m(MAP, 8).p());
        if zoeker() == 0 { let mut a = d5984() + 0x20; while r8(a) != 0 { a += 1; } Rij::new().m(NAAM, 8).m(a - 4, 4).op(0x14, 4); }
    } else {
        if v & 2 == 0 { pen_kleur(0); pen_rand(7); } pen_x(x); pen_y(y);
        if v & 4 == 0 { vlak_rij(0, 0, 1, 1); tekst_pen(Rij::new().m(MAP + 2, 2).p()); } else { tekst_pen(Rij::new().m(MAP, 3).p()); }
        tekst_pen(b"-\0".as_ptr()); tekst_pen(Rij::new().m(NAAM + 4, 4).p());
    }
    bg_aan();
}
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_datum() {
    if af21c() == 1 || af220() == 1 { return; } let s = scherm(); if s == 0x5f { return; }
    let y = if matches!(s, 0x74 | 0x72 | 0x118 | 0x62) { 0x12 } else { if reeks() { return; } if s == 0xab { 0x13 } else if af7e8() == 1 || soort() == 4 || (af654() != 1 && af738() != 1) { 0x10 } else { 0xe } };
    let t = 0x128b765u32; let c = |i: u32| r8(t + i); let nul = |i: u32| if c(i) == b'0' { b' ' } else { c(i) };
    over(2, || if c(0) != 0 {
        let mut r = Rij::new(); let (mnd, dag) = ([nul(5), c(6)], [nul(8), c(9)]); let jaar = [c(0), c(1), c(2), c(3)];
        match (b558() >> 5) & 3 { 1 => r.s(&mnd).c(b'/').s(&dag).c(b'/').s(&jaar), 2 => r.s(&dag).c(b'.').s(&mnd).c(b'.').s(&jaar), _ => r.s(&jaar).c(b'.').s(&mnd).c(b'.').s(&dag) }; r.op(2, y);
        let u = (c(11).wrapping_mul(10).wrapping_add(c(12))).wrapping_sub(16); let (h, m) = if u < 12 { (u, b'A') } else { (u - 12, b'P') }; let h = if h == 0 { 12 } else { h };
        let mut r = Rij::new(); if h < 10 { r.c(b' '); } r.g(h as i32).c(b':').c(c(14)).c(c(15)).c(b' ').c(m).c(b'M').op(0xe, y);
    });
}
/// 3/12 bij een reeks
unsafe fn reeks_teller() {
    if !reeks() { return; } laag(0x11); let mut r = Rij::new(); r.g(reeks_i() as i32 + 1).c(b'/').g(reeks_n() as i32); let n = r.len();
    let k = themakleur(5); vlak(0x1b - n, 0x10, 0x20, 0x11, 0x11, k, 0xcc); laag(0xf); stijl_zet(7, 0xcc, 0, 0); teken(0x1c - n, 0x10, I | 0x7a3); r.op(0x20 - n, 0x10);
}
unsafe fn uitleg() {
    let vrij = af268() != 1 && af250() == 0 && af654() == 0; stijl(1);
    if soort() == 4 { if vrij && stand() != 9 && af738() == 0 { onderschrift_kleur(0x477, 0); } }
    else if r32(d5984() + 0x1cc) == 0x16 && is_panorama() == 1 && vrij && af21c() == 0 && af220() == 0 && af738() == 0 && (b572() & 2 != 0 || zoeker() != 1 || b55d() & 0x20 == 0) { onderschrift_kleur(0x474, 0); }
    let y = if af654() == 1 || af738() == 1 { 0xe } else { 0x10 };
    if reeks() && af250() == 0 && af21c() == 0 && af220() == 0 { voet_op(0x473, 1, y, 10, 1); }
    if af220() == 1 && af250() == 0 { voet_op(0x472, 1, y, 10, 1); }
}
/// tekens bij een foto: gezicht, panorama, multi, beveiligd. enkel_af: er is niets te tonen, enkel de vaste melding
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_tekens(goed: u32, _: u32, enkel_af: u32, _: u32) {
    for i in 0..14 { w8(0x12af63d + i, 0); }
    bg_uit(); let mut x = 6; let info = af5b0() == 0x62; let r = reeks(); let film = goed == 1 && matches!(soort(), 2 | 3 | 8 | 11 | 12);
    let een = if b82d() == 1 { 0x5f7 } else if bab8() == 1 && (info || !(reeks_n() != 0 && !r)) { 0x276 } else { 0 }; let (twee, drie) = (belstand() == 0x14, b744() == 1);
    if info {
        stijl(2); let mut zet = |t: u32| { teken(x, 2, I | t); x += 3; };
        if een != 0 { zet(een); } if twee { zet(0x29d); } if drie { zet(0x2b9); }
        if !(reeks_n() != 0 && !r) { if beveiligd() == 1 { zet(0x45a); } if film { zet(0x82f); } }
    } else {
        if toon_586(0xf, 2) == 1 { w8(0x12af643, 0xf); w8(0x12af64a, 4); }
        if enkel_af != 1 {
            stijl(2); if een != 0 { teken(x, 2, I | een); } if twee { teken(x + 3, 2, I | 0x29d); } if drie { teken(x + 6, 2, I | 0x2b9); }
            if !(reeks_n() != 0 && !r) { if beveiligd() == 1 { teken(2, 4, I | 0x45a); } if film { teken(2, 8, I | 0x82f); } }
        }
    }
    bg_aan();
}
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_gegevens(p: u32) {
    bg_uit(); stijl(2); let blijft = scherm() != 0x5f;
    match (p, soort() == 4) {
        (0x62, true) => { filmmaat(1); film_(); witbalans(1); if blijft { belichting(1); } }
        (_, true) => { filmmaat(0); p_sterren(p); }
        (0x62, _) => { beeldmaat(1); iso_(1); tijd_diafragma(1); flits_(); film_(); witbalans(1); if blijft { belichting(1); } dr_(1); }
        (0xb7, _) => { iso_(2); tijd_diafragma(0); belichting(0); }
        _ => { beeldmaat(0); iso_(0); witbalans(0); dr_(0); stabilisatie(); if p != 0x5f && af7e8() != 1 { tijd_diafragma(0); belichting(0); } p_sterren(p); }
    }
    bg_aan();
}
unsafe fn geen_foto() { if onderdelen_tonen(0) == 1 { p_picto(I | 0x7c1); } if zoeker() == 1 { return; } stijl(10); if !(2..=4).contains(&b458()) { balk(0x662, 0, I | 0x7d1); } }
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_bekijken(p: u32) {
    let s = stand();
    if fout() == 0x31 { if s == 8 || s == 0 { p_picto(I | 0x7c1); p_tekens(0, 0, 1, 0); } return; }
    if aantal() < 1 { geen_foto(); if onderdelen_tonen(0) == 1 { p_tekens(0, 0, 1, 0); melding_585(); } return; }
    if onderdelen_tonen(0) != 1 { if (s == 9 || s == 1) && fout() == 0x24 { p_leesfout(); } return; }
    p_soort_teken();
    if fout() == 0x24 { p_leesfout(); p_tekens(0, 0, 1, 0); } else {
        if af250() == 0 && af264() == 0 { if p != 0x5f { p_datum(); } p_bestandsnaam(0x18, 2); p_gegevens(p); p_teken_72e(); reeks_teller(); }
        if p != 0x5f { uitleg(); } p_tekens(1, 0, 0, 0);
    }
    melding_585();
}
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn s5d() {
    if reeks_n() != 0 && !reeks() && stand() != 9 { melding220_start(); } else { kaders_aantal(2); }
    vlag64c_uit(); vlag654_uit(); vlag651_aan(); vlag740_aan(); p_bekijken(0x5d);
}
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn s5e() { p_bekijken(0x5e) }
/// met de strook van DISP eronder; b060 is het vakje dat gekozen wordt
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn s5f() {
    let d = d5978(); if r32(d + 0x5054) == 0 { match (stand(), b060()) {
        (3, 2) | (2, 3) | (4, 4) => {}
        (6, 5) => if r32(d + 0x50b0) == 0 { raster_keuze() },
        (7, 6) => datum_lijst(),
        (8, 2) => { p_bestandsnaam(0x18, 2); p_sterren(0x5f); }
        (9, 3) => s62(),
        _ => p_bekijken(0x5f),
    } }
    strook(0x18);
}
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn s60() { if fout() != 0x31 && r32(d59ec()) as i32 >= 1 && matches!(stand(), 0 | 8 | 9) && af264() == 0 { p_bestandsnaam(0x18, 2); } }
/// infoscherm
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn s62() { if fout() == 0x24 { p_leesfout(); return; } p_gegevens(0x62); p_bestandsnaam(0x18, 2); p_datum(); histogram(); }
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn s65() { if matches!(stand(), 0 | 8 | 9) { p_picto(I | 0x5ee); p_bestandsnaam(0x18, 2); p_tekens(0, 0, 0, 0); } }
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn s9c() { melding750_start(); p_bekijken(0x9c) }
/// diavoorstelling
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn s74() {
    let l = laag_nu(); if r8(0x12af625) == 0 { dia_teller_start() } else { batterij_tonen() } let v = r32(d5978() + 0x5050); laag(0xf); dia_animatie(); klok_groot();
    if v == 1 { onderschrift_b(0x57c, 1, 0x13); } else if matches!(stand(), 0 | 8 | 9) && fout() != 0x24 { p_datum(); } if fout() == 0x24 { p_leesfout(); } laag(l);
}
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn s72() {
    let f = fout(); if r32(d5978() + 0x5050) == 1 { onderschrift_b(0x57c, 1, 0x13); }
    else if matches!(stand(), 0 | 8 | 9) && r8(d5988() + 0x21) & 0xe0 != 0x80 && r8(d5984() + 0x108) == 0 && f != 0x24 && f != 0x5d { p_datum(); }
    if f == 0x24 { p_leesfout(); } else if f == 0x5d { balk(0x680, 0, 0); }
}
/// ingezoomd
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_zoom() {
    let l = laag_nu(); if af270() != 0 {
        let k = b3e8(); if k == 0 { p_picto(I | 0x7c1); } zoomhulp(2);
        match r32(d5978() + 0x3710) { 0 => { zoomschuif(2); if k != 0 { mapkop(0x70); } } 2 => { zoomschuif(2); kaders_aantal(2); onderschrift(0x69d); naam_bij_gezicht(2, 0x70); } 1 => zoomschuif(2), _ => {} }
    } laag(l);
}
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn s70() { zoom_teller_start(); p_zoom(); }
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn p_panorama() -> u32 {
    if fout() == 0x24 || matches!(soort(), 1 | 4) || belstand() != 0x16 { return 0; }
    let (b, h) = (breedte() as u16 as u32, hoogte() as u16 as u32); let (l, k) = (b.max(h), b.min(h)); ((0x300..=0x1e00).contains(&l) && (0x1b0..=0x870).contains(&k) && (l << 16) / k > 0x1c71c) as u32
}
/// een film afspelen (99) of stilgezet (0x66): balk, tijd en uitleg
unsafe fn film_scherm(p: u32) {
    if !matches!(stand(), 0 | 8 | 9) { return; } let bron = r32(d5978() + 0x507c); let d = d5984(); let (vol, tel, fijn) = (r32(d + 0xf0), r32(d + 0xe8), r32(d + 0xec));
    match (p, bron) { (_, 1) => p_picto(I | 0x457), (99, 0) => p_picto(I | 0x7c2), (99, 2) => p_picto(I | 0x394), (99, 3) => p_picto(I | 0x584), (_, 0 | 2 | 3) if p != 99 => zoek_teken(), _ => {} }
    let lang = if p == 99 { 0x16 * 20 + 16 } else { 0x11 * 20 + 16 }; let (vol, pos) = if p == 99 { (if vol < 2 { 0 } else { vol }, tel) } else { (vol * 10, fijn + tel * 10) };
    let klaar = if vol == 0 { lang } else { (lang * pos / (vol - 1)) & 0xffff };
    laag(0x11); stijl(0xe); geschaald(90, 24, klaar, 0x18, I | 0x6e7); laag(0x11); stijl(0x1a); geschaald(94 + klaar, 24, lang.wrapping_sub(klaar), 0x18, I | 0x6e7); laag(0xf); stijl(10); teken_punt(90 + klaar, 24, I | 0x83a);
    bg_uit(); stijl(2); min_sec(tel); bg_aan(); stijl(1); if p == 99 { if bron < 4 { onderschrift(0x69d); } } else if bron < 4 { onderschrift_kleur(if bron == 1 { 0x479 } else { 0x478 }, 0); }
}
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn s63() { film_scherm(99) }
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn s66() { if r8(0x12af77d) != 0 { melding778_start(); } film_scherm(0x66) }
