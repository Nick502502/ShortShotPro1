//! Vragen in PLAY: wissen, beveiligen, draaien, uitsnijden, verkleinen, rode ogen. Fotoboek en afdrukbestelling bestaan niet meer, dus die vragen ook niet.
use crate::{camera::*, foto::*, Rij, I};
unsafe fn kop(id: u32, icoon: u32) { kop9(7, 0xcc, id, 0, I | icoon, 0, 8, 1, 0x20) }
unsafe fn titel(id: u32, icoon: u32) { let (i, k) = if icoon == 0 { (0, 0) } else { (I | icoon, 7) }; kop9(0, 0xcc, id, 7, i, k, 0, 1, 0x20) }
unsafe fn voet(id: u32) { voet_op(id, 1, 0x13, 10, 1) }
unsafe fn grijs(id: u32) { voet_grijs(id, 1, 0x13, 0x20, 1) }
unsafe fn pijlen(y: u32) { stijl(10); teken(2, y, I | 0x7d3); teken(0x1e, y, I | 0x7d4); }
/// IT MAY TAKE A WHILE
unsafe fn duurt(f: impl FnOnce()) { bg_uit(); stijl(2); f(); bg_aan(); }
macro_rules! scherm { ($($n:ident $b:block)*) => { $(#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn $n() $b)* } }
scherm! {
    s7f { if fout() == 0x33 { pijlen(0xf); balk(0x666, 0, 0); grijs(0x519); return; } kop(0x514, 0x374); voet(0x519); if reeks_n() != 0 { duurt(|| teken(2, 4, 0x517)); } if aantal() > 0 { pijlen(10); } }
    s80 { kop(0x514, 0x374); ok_cancel(7, 0x1a, 0x522, 0x524, 1); voet(0x523); }
    s81 { kop(0x514, 0x374); ok_cancel(7, 0x1a, 0x522, 0x524, 0); voet(0x523); }
    s82 { kop(0x515, 0x374); duurt(|| teken(2, 4, 0x517)); ok_cancel(7, 0x1a, 0x522, 0x524, (r32(d5978() + 0x36ec) == 1) as u32); voet(0x523); }
    s83 { raster_merken(); laag(0xf); titel(0x50c, 0); voet(0x50f); w32(0x12af7e0, 1); }
    s84 { raster_merken(); if af7dc() == 1 && af7e4() == 0 { laag(0xf); titel(0x50c, 0); voet(0x50f); w8(0x12af7dc, 0); } else { kiezen_teller(); } }
    s85 {
        kop(0x50d, 0x374); bg_uit(); stijl(2); teken(2, 4, 0x517); bericht_vast(0x50e); tekst(0x1c, 0x10, b":\0".as_ptr());
        let n = bac2() as i32; let mut r = Rij::new(); if n < 100 { r.c(b' '); } if n < 10 { r.c(b' '); } r.g(n).op(0x1d, 0x10); bg_aan(); ok_cancel(7, 0x1a, 0x522, 0x524, (r32(d5978() + 0x36ec) == 1) as u32); voet(0x525);
    }
    s86 { if reeks_n() != 0 { onderschrift(0x51a); } }
    s89 { kop(0x577, 0x459); duurt(|| bericht_vast(0x579)); voet(0x57a); }
    s8a { voet(0x57b); }
    s8b { kop(0x578, 0x459); duurt(|| bericht_vast(0x579)); voet(0x57a); }
    s8d {
        let b = beveiligd() == 1; w32(0x12af24c, 2);
        if b { kop(0x576, 0x459); stijl(2); bg_uit(); teken(2, 4, I | 0x45a); bg_aan(); } else { kop9(7, 0xcc, 0x575, 0, I | 0x459, 7, 0x20, 1, 0x20); }
        if reeks_n() != 0 { duurt(|| if b { teken(0xffff_ffec, 6, 0x579) } else { bericht_vast(0x579) }); } pijlen(10); voet(0x57a);
    }
    s7a {
        let (f, n) = (fout(), aantal()); titel(0x562, 0x5ea);
        if f != 0x33 && f != 0x3a {
            if kaders_aantal(2) == 0 || af4a1() == 0 { voet_op(0x563, 1, 0x11, 10, 1); } voet(0x564); if reeks_n() != 0 { duurt(|| bericht_vast(0x579)); } if n > 0 && f == 0 { pijlen(10); }
        } else { grijs(0x564); balk(if f != 0x3a { 0x666 } else if soort() == 4 { 0x669 } else { 0x66a }, 0, 0); if n > 0 { pijlen(0xf); } }
    }
    s7c {
        let l = laag_nu(); let w = b78c(); titel(0x584, 0x821); let k = r32(d5978() + 0x3710);
        if k < 3 { zoomschuif(3); if k != 1 && w == 0 { grijs(0x589); kaders_aantal(2); } else {
            zoomhulp(3); laag(0xf); if r8(d5978() + 0x5096) == 0 && r32(d5984() + 0x12c) == 0xd { voet_op(0x589, 1, 0x13, 0x2f, 0x2f); } else { voet(0x589); }
        } } laag(l);
    }
    s7d { if af250() == 0 { kop(match r32(d5984() + 0x12c) { 5..=7 => 0x58c, 9..=11 => 0x58b, _ => 0x58a }, 0x821); } voet(0x58d); }
    s9d { let f = fout(); if matches!(f, 0x42 | 0x43 | 0x45) { grijs(0x591); pijlen(0xe); return; } kop(0x58e, 0x7b0); voet(0x591); maat_teken(); pijlen(if f == 0 { 10 } else { 0xe }); }
    s9e { if r32(d59ec() + 0x44) != 3 { kop(0x58f, 0x7c7); } maat_teken(); }
    s99 { let f = fout(); if matches!(f, 0x28 | 0x29) { grijs(0x5a3); pijlen(0xe); return; } kop(0x59f, 0x26f); voet(0x5a3); pijlen(if f == 0 { 10 } else { 0xe }); }
    s9a { venstertitel(0x5a0, 8, I | 0x26f, 0, 1); voet(0x5a4); kaders_opbouwen(2, 0x9a); }
    s9b { venstertitel(0x5a1, 8, I | 0x26f, 0, 1); kaders_opbouwen(2, 0x9b); }
    s79 { if r32(d59ec() + 0x44) != 3 { venstertitel_breed(0x69d, 8, I | 0x7c7, 0); } }
    sb3 { let l = laag_nu(); laag(0xf); voet_op(0x501, 0xec, 0xec, 10, 1); laag(l); }
    sb4 { let l = laag_nu(); kop(0x500, 0x79c); laag(l); }
    // sterren geven
    sab {
        let l = laag_nu(); let n = (sterren_n() as u32).min(5); let vol = af250() == 1; laag(0xd); p_bestandsnaam(0x18, 2); p_sterren(0x5f); pijlen(if vol { 0xe } else { 10 });
        laag(0x11); keuzebalk(0xd, 0x14, 0x10, 0, 0, 0); laag(0xd); bg_uit(); let k = themakleur(4); stijl_zet(7, 0xff, k, 0xff); teken(0xf, 0x10, I | 0x7e9); Rij::new().g(n as i32).op(0x12, 0x10); bg_aan();
        if af250() == 0 { stijl(10); if n < 5 { teken(0x10, 0xf, I | 0x7d5); } if n != 0 { teken(0x10, 0x12, I | 0x7d2); } } p_teken_72e(); p_datum(); laag(l);
    }
}
unsafe fn maat_teken() { let l = laag_nu(); laag(0xf); stijl(2); bg_uit(); teken(2, 5, I | match b549() & 0x60 { 0 => 0x70a, 0x20 => 0x714, 0x40 => 0x700, _ => 0x6ff }); bg_aan(); laag(l); }
