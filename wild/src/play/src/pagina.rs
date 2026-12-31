//! De twee bladen met alle opnamegegevens als tekst.
use crate::{camera::*, foto::*, Rij, I};
const STREEP: &[u8] = b"---\0";
unsafe fn regel(y: u32, naam: &[u8], waarde: &[u8]) { tekst(2, y, naam.as_ptr()); tekst(0x10, y, b":\0".as_ptr()); tekst(0x11, y, waarde.as_ptr()); }
fn toon(v: i32) -> &'static [u8] { match v { 0 => b"LABEL1\0", 1 => b"LABEL2\0", 2 => b"STD\0", 3 => b"LABEL3\0", 4 => b"LABEL4\0", _ => STREEP } }
unsafe fn lens(y: u32, naam: Option<&[u8]>, f: unsafe extern "C" fn(*mut u8), mm: bool) {
    let mut b = [0u8; 32]; if let Some(n) = naam { tekst(2, y, n.as_ptr()); tekst(0x10, y, b":\0".as_ptr()); } f(b.as_mut_ptr());
    if mm { let i = b.iter().position(|c| *c == 0).unwrap_or(0).min(29); b[i] = b'm'; b[i + 1] = b'm'; b[i + 2] = 0; } tekst(0x11, y, b.as_ptr());
}
#[no_mangle] #[link_section = ".ingang"] pub unsafe extern "C" fn sb7() {
    let l = laag_nu(); let blad = b41c();
    if blad != 2 { vlak(2, 2, 0x1f, 0x12, 0x11, 0, 0xcc); } laag(0xf); stijl(10);
    if blad == 0 {
        teken(0x10, 2, I | 0x7d5);
        regel(3, b"LABEL5\0", match dr() { 100 => b"100\0", 200 => b"200\0", 400 => b"400\0", _ => STREEP });
        regel(5, b"LABEL6\0", match kleur() { 0 => b"STD\0", 1 => b"LABEL7\0", 2 => b"LABEL8\0", 4 => b"LOW\0", 5 => b"LABEL9\0", _ => STREEP });
        regel(7, b"LABEL10\0", toon(hoog())); regel(9, b"LABEL11\0", toon(schaduw())); regel(0xb, b"LABEL12\0", toon(scherpte()));
        tekst(2, 0xd, b"LABEL13\0".as_ptr()); tekst(0x10, 0xd, b":\0".as_ptr());
        let f: &[u8] = match (film(), kleur()) { (0, _) => b"LABEL14\0", (3, _) => b"LABEL15\0", (5, _) => b"LABEL16\0", (6, _) => b"LABEL17\0", (7, _) => b"LABEL18\0", (8, _) => b"LABEL19\0", (-1, 6) => b"LABEL20\0", (-1, 7) => b"LABEL21\0", (-1, 8) => b"LABEL22\0", (-1, 9) => b"LABEL23\0", (-1, 10) => b"LABEL24\0", _ => STREEP };
        let eigen = if film() > 8 { film_vraag(film() + 1, 0) } else { 0 }; tekst(0x11, 0xd, if eigen != 0 { eigen as *const u8 } else { f.as_ptr() });
        let mut r = Rij::new(); if kelvin() != 0 { r.g(kelvin()).c(b'K'); } else { r.s(b"---"); }
        let w: &[u8] = match wb() { 0 => b"LABEL25\0", 1 => b"LABEL26\0", 2 => b"LABEL27\0", 3 => b"LABEL28\0", 4 => b"LABEL29\0", 5 => b"LABEL30\0", 8 => b"LABEL31\0", 9 => b"LABEL32\0", 10 => b"LABEL33\0", _ => STREEP };
        tekst(2, 0xf, b"LABEL34\0".as_ptr()); tekst(0x10, 0xf, b":\0".as_ptr()); tekst(0x11, 0xf, if wb() == 0xf { r.p() } else { w.as_ptr() });
    } else if blad == 1 {
        teken(0x10, 2, I | 0x7d5); teken(0x10, 0x11, I | 0x7d2);
        regel(3, b"LABEL35\0", match ruimte() { 0 => b"LABEL36\0", 1 => b"LABEL37\0", _ => STREEP });
        regel(5, b"LABEL38\0", match meting() { 3 => b"LABEL39\0", 4 => b"LABEL40\0", 2 => b"LABEL41\0", _ => STREEP });
        regel(7, b"LABEL42\0", match belstand() { 0x100 => b"LABEL43\0", 6 => b"LABEL44\0", 0x16 => b"LABEL45\0", 0x200 => b"LABEL46\0", 0x300 => b"LABEL47\0", _ => STREEP });
        lens(9, Some(b"LABEL48\0"), brandpunt_bereik, true); lens(0xb, None, diafragma_bereik, false); lens(0xd, Some(b"LABEL49\0"), brandpunt, true);
        let v = flits(); let snel = v == 0x49 && b824() != 4 && b820() != 0;
        tekst(2, 0xf, b"LABEL50\0".as_ptr()); tekst(0x10, 0xf, b":\0".as_ptr()); if snel { schaal(0x5b, 100); }
        let t: &[u8] = if b824() == 4 { if v & 0x40 == 0 { b"LABEL51\0" } else { b"LABEL52\0" } } else { match (v, b820() == 0) { (0x18 | 0x19, _) => b"LABEL25\0", (9, true) => b"LABEL53\0", (9, false) => b"LABEL54\0", (0x10, _) => b"OFF\0", (0x49, true) => b"LABEL55\0", (0x49, false) => b"LABEL56\0", (0x59, _) => b"LABEL57\0", _ => STREEP } };
        tekst(0x11, 0xf, t.as_ptr()); if snel { schaal_gewoon(); }
    }
    if blad == 2 { if bacc() != 0 { let (x, y) = (bad8() as u32, badc() as u32); let w = |v: u32| v & 0xffff; kruis(1, w(x.wrapping_sub(0x11)), w(y.wrapping_sub(0x11)), w(x + 0x11), w(y + 0x11), 2, 0x3b); } }
    else if soort() != 4 { p_soort_teken(); p_gegevens(0xb7); }
    laag(l);
}
