//! De schermen van het menu zelf: wat staat er bij elke schermcode. Alles komt uit de momentopname die de bediening meegeeft (0x128b054).
use crate::{*, tabel::*, blad::*};
core::arch::global_asm!(".section .text.in, \"ax\", %progbits", ".arm", ".global format_zin", "format_zin:", "b FORMAT_ZIN");          // een sprong, geen los getal: module start verhuist het doel
extern "C" { fn format_zin(n: u32); fn keuzelijst(t: u32, stand: u32, blad: u32, rij: u32, gekozen: u32, eerste: u32); fn fn_lijst(t: u32, stand: u32, blad: u32, rij: u32, gekozen: u32, eerste: u32); }
struct Nu { stand: u32, blad: u32, rij: u32, gekozen: u32, eerste: u32 }
/// n = regels per blad waarmee de bediening telt
unsafe fn nu(n: u32) -> Nu { Nu { stand: r8(0x128_b054), blad: r8(0x128_b058), rij: r8(0x128_b05c) % n, gekozen: r32(0x128_b060), eerste: r32(0x128_b064) } }
unsafe fn variant(t: u32) { fw!(0x146_e1bc; u32 => ())(t) }
unsafe fn onder(n: u32) { fw!(0x145_99b4; u32 => ())(n) }
unsafe fn onder_b(n: u32, x: u32, y: u32) { fw!(0x145_9acc; u32, u32, u32 => ())(n, x, y) }
unsafe fn lijsttitel(n: u32) { fw!(0x145_da20; u32, u32, u32, u32 => ())(n, 0, 0, 0) }
unsafe fn titel(n: u32, y: u32) { fw!(0x145_d714; u32, u32 => ())(n, y) }
unsafe fn strook() { submenurand() }
unsafe fn rand(p: [u32; 5]) {
    let _l = Laag::nu(); laag(0x11); vlak(1, 1, 1, 0x14, 0x11, 0, 0xff); cel(2, 1, ICN | p[0]); stijl(0x62, 0xff, 0x58, 0xff); strek(2, 2, 2, 0x13, ICN | p[1]); cel(2, 0x14, ICN | p[2]);
    stijl(0x58, 0xff, 0, 0xff); strek(3, 0x20, 1, 1, ICN | p[3]); stijl(0, 0xff, 0x58, 0xff); strek(3, 0x20, 0x14, 1, ICN | p[4]);
}
/// rand van een submenu: links, boven en onder; ook datum, namen, volume en weergave gebruiken ze
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn submenurand() { stijl(0x5d, 0xff, 0, 0xff); rand([0x119, 0x116, 0x10e, 0x117, 0x114]) }
/// zelfde rand rond een vraag (RESET, FORMAT, SAVE CUSTOM SETTING)
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn vraagrand() { rand([0x113, 0x5ac, 0x110, 0x5ad, 0x5ab]) }
unsafe fn bericht(n: u32) { fw!(0x145_15ec; u32 => ())(n) }
/// blad met een vraag, OK en CANCEL
unsafe fn vraag(kop: u32, teksten: [u32; 2], ok: u32, niet: u32, voet: u32) {
    vlak(3, 2, 0x20, 0x13, 0x11, 0x58, 0xff); vraagrand(); laag(0xf); kleur(7); cel(2, 10, ICN | 0x310); fw!(0x145_d78c; u32 => ())(kop); laag(0xf); kleur(7);
    bericht(teksten[0]); if teksten[1] != 0 { format_zin(teksten[1]); }          // eigen zin: wat FORMAT met de mod doet
    fw!(0x145_5400; u32, u32, u32, u32, u32 => ())(8, 0x1b, ok, niet, (stand(0x36ec) == 1) as u32); fw!(0x145_94e4; u32 => ())(voet);
}
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_reset() { let _l = Laag::nu(); vraag(0x1f0, [0x1f1, 0], 0x1f2, 0x1f3, 500) }
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_format() { let _l = Laag::nu(); vraag(0x185, [if r32(r32(0x9d_59ec) + 0x44) == 3 { 0x188 } else { 0x187 }, 0x189], 0x18a, 0x18b, 0x18c) }
/// EDIT/SAVE CUSTOM SETTING, ook het blad waarop een recept bewerkt wordt
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_custom() {
    let _l = Laag::nu(); let n = nu(6); variant(0); let nr = rijnummer(0x15, n.blad, n.rij); let kelvin = r32(0x128_b068) == 0x9c; let slot = r32(0x128_b0a0); let open = n.stand == 2 && n.blad == 0;
    let lijst = |t: u32, stand: u32| keuzelijst(t, stand, n.blad, n.rij, n.gekozen, n.eerste);
    if open && (nr == 4 || kelvin) {
        variant(0x15); lijsttitel(WB); laag(0x11); if kelvin { lijst(0x19, n.stand) } else { lijst(0x15, 2); crate::uitleg::wb_uitleg(0x18, 0, 0, n.gekozen, n.eerste) }
    } else if open && nr == 3 { variant(0x15); over_beeld(0x15, &n, false); }
    else if open && nr == 0 && r32(0x128_b0a4) != 0 { vraag(0x3f6, [0x3f7 + slot, 0], 0x3fe, 0x3ff, 0x400) }
    else { variant(0x15); vlak(3, 2, 0x20, 0x13, 0x12, 0x58, 0xff); strook(); titel(0x3ee + slot, 0); blad_tekenen(0x15, n.stand, n.blad, n.rij); lijst(0x15, n.stand); if n.stand == 1 { laag(0xf); onder(0x210); } }
}
/// zes objectieven met hun brandpunt
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn adapterlijst(st: u32, blad: u32, rij: u32) {
    vlak(3, 2, 0x20, 0x13, 0x12, 0x58, 0xff); vlak(1, 1, 1, 0x14, 0x11, 0, 0xff); strook(); titel(0x2f9, 0); blad_tekenen(0x20, st, blad, rij); laag(if st & 0xff == 1 { 0xd } else { 0xf });
    for r in 0..6 {
        kleur(if r == rij & 0xff { 7 } else { 0x5a }); let mut t = crate::voet::Tekst::nieuw(); t.getal(fw!(0x145_1038; u32 => u32)(r), 3); t.t(b"mm"); let y = 5 + 2 * r as i32; t.cel(0x15, y);
        if r > 3 { cel(0x1b, y, ICN | 0x572); }          // zelf in te stellen
    }
}
const FILM: u32 = 0x321; const WB: u32 = 0x23c;
/// filmsimulatie en witbalans: lijst over het livebeeld, met uitleg links
unsafe fn over_beeld(t: u32, n: &Nu, wb: bool) {
    lijsttitel(if wb { WB } else { FILM }); keuzelijst(t, n.stand, n.blad, n.rij, n.gekozen, n.eerste);
    if wb { crate::uitleg::wb_uitleg(t, n.blad, n.rij, n.gekozen, n.eerste) } else { crate::uitleg::film_uitleg(t, n.blad, n.rij, n.gekozen, n.eerste) }
}
/// opnamemenu (0), filmmenu (1), F-menu (2), kort filmmenu (3), kort weergavemenu (5), set-up (6)
unsafe fn hoofd(t: u32) {
    let n = nu(if in_(t, 0x2c) { 6 } else { 7 }); variant(t); let nr = rijnummer(t, n.blad, n.rij);
    if n.stand == 2 {
        let wb = t == 0 && nr == 0x18 && n.blad == 1 || t == 1 && nr == 5 && n.blad == 0; let film = n.blad == 0 && match t { 0 => nr == 8 || nr == 9, 1 => nr == 0, 2 => nr == 0xb || nr == 0xc, _ => false };
        if wb || film { over_beeld(t, &n, wb); if t == 0 && wb { onder(0x358); } return; }
    }
    if t == 0 && r32(0x128_b0a8) != 0 {          // rechtstreeks met Fn geopend: enkel de lijst onder een titelbalk
        let b = match nr { 0 => 0xa2, 1 => 0x9f, 4 => 0xa6, 5 => 0xa9, 6 | 7 => 0xb0, 0x11 => 0xb5, 0x14 => 0xb8, 0x1c => 0x9a, 0x31 => 0xbd, _ => 0 }; if b != 0 { lijsttitel(b); }
        return fn_lijst(0, 2, n.blad, n.rij, n.gekozen, n.eerste);
    }
    let achteraan = t == 1; let tabs = || if !in_(t, 0x2c) { menu_tabbladen(t, n.stand, n.blad); };
    menu_achtergrond(t, n.blad); if !achteraan { tabs(); } blad_tekenen(t, n.stand, n.blad, n.rij); if achteraan { tabs(); } keuzelijst(t, n.stand, n.blad, n.rij, n.gekozen, n.eerste);
    if n.stand < 2 { if in_(t, 0x2c) { onder(0x210) } else { onder_b(0x210, 1, 0x13) } }
}
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_opname() { w32(0x12a_f7b0, 0x11b); fw!(0x145_162c; => ())(); hoofd(0) }
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_film() { hoofd(1) }
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_f() { hoofd(2) }
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_film_kort() { hoofd(3) }
// Het weergavemenu (soort 4) hoort bij module play; het tekent met dezelfde functies.
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_weergave_kort() { hoofd(5) }
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_setup() { hoofd(6) }
/// leeg blad van een submenu met zijn titel
unsafe fn leeg(kop: u32, l: u32) { vlak(3, 2, 0x20, 0x13, l, 0x58, 0xff); laag(0xf); strook(); titel(kop, 0); }
/// zelfde, maar het beeld blijft zichtbaar achter de rijen
unsafe fn leeg_open(kop: u32) { titel(kop, 0x11); for (a, b, c, d) in [(3, 2, 3, 3), (3, 4, 0x20, 4), (3, 5, 4, 0x14), (0x1f, 5, 0x20, 0x14), (5, 0x11, 0x1e, 0x14)] { vlak(a, b, c, d, 0x11, 0x58, 0xff); } strook(); }
/// submenu met rijen: soort, titel, onderregel, regels per blad
unsafe fn sub(t: u32, kop: u32, voet: u32, per: u32, open: bool) {
    let _l = Laag::nu(); let n = nu(per); variant(t); if open { leeg_open(kop) } else { leeg(kop, if t == 0x1d { 0x12 } else { 0x11 }) }
    blad_tekenen(t, n.stand, n.blad, n.rij); if t != 0x28 { keuzelijst(t, n.stand, n.blad, n.rij, n.gekozen, n.eerste); } if n.stand == 1 && voet != 0 { onder(voet); }
}
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_auteur() { sub(0x28, 0x1d, 0x55, 7, true) }
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_scherp() { sub(0x27, 0x156, 0, 6, false) }
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_zoekerkeuze() { sub(0x24, 0x48, 0x55, 6, false) }
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_flits() { sub(0x29, 9, 0, 6, false) }
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_iso_auto() { sub(0x1d, 0xc1, 0x110, 6, false) }
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_wissen() { sub(9, 0x592, 0x598, 6, true) }
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_bracket() {
    let _l = Laag::nu(); let n = nu(6); variant(0x23); leeg(0x281, 0x11);
    if n.stand == 1 { blad_tekenen(0x23, 1, n.blad, n.rij); onder(0x29c); } else if n.stand == 2 { crate::zes::filmkeuze(); }
}
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_fn() { let _l = Laag::nu(); vlak(3, 2, 0x20, 0x13, 0x11, 0x58, 0xff); laag(0xf); strook();
    if r8(0x128_b44c) == 0 { titel(0x96, 0) } else { fw!(0x3_55dc; u32, u32 => ())(0x97, 0) }          // pijl omlaag of MACRO
    crate::zes::knop(); onder_b(0xc0, 1, 0x12); }
/// waar elk vinkje van DISP. CUSTOM SETTING staat: byte 0x128b500 + (n >> 4), bit n & 15; 0 = geen regel. Opname op het lcd, opname in de zoeker (telkens drie bladen), film
static VINK: [[[u16; 6]; 3]; 3] = [
    [[0x607, 0x5f7, 0x5e5, 0x5f6, 0x606, 0x605], [0x617, 0x5e7, 0x616, 0x5d7, 0x615, 0x625], [0x5f5, 0x5e6, 0x626, 0, 0, 0]],
    [[0x4f7, 0x4c7, 0x477, 0x4b7, 0x4e7, 0x4d7], [0x527, 0x497, 0x517, 0x467, 0x507, 0x537], [0x4a7, 0x487, 0x547, 0, 0, 0]],
    [[0x5a6, 0x597, 0x5a5, 0x5b5, 0x587, 0x5a7], [0x5b6, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0]]];
unsafe fn vinkjes(film: bool, n: &Nu) {
    if n.blad > 2 { return; } let soort = if film { 2 } else if stand(0x5b1c) == 0 { 0 } else { 1 };
    for r in 0..6 {
        let v = VINK[soort][n.blad as usize][r as usize] as u32; if v == 0 { continue; }
        let vast = r == 3 && !film && n.blad == 0 && stand(0x3814) == 1 && r32(r32(0x9d_59e4) + 0xf4) == 0;          // altijd aan, niet te kiezen
        kleur(if vast { 0x5b } else if r == n.rij { 7 } else { 0x5a }); let aan = vast || r8(0x128_b500 + (v >> 4)) >> (v & 15) & 1 != 0; cel(6, plaats(0x16, r), if aan { ICN | 0x823 } else { ICN | 0x2c6 });
    }
}
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_disp() {
    let _l = Laag::nu(); let n = nu(6); let t = if r32(0x128_b5d8) == 0x29 { 0x17 } else { 0x16 }; variant(t); leeg(0x129, 0x11);
    if t == 0x17 { laag(0xf); kleur(0x5f); cel(2, 10, ICN | 0x310); }
    blad_tekenen(t, n.stand, n.blad, n.rij); vinkjes(t == 0x17, &n); onder(0x13a);
}
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_adapter() {
    let _l = Laag::nu(); let n = nu(6); variant(0x20); adapterlijst(n.stand, n.blad, n.rij);
    keuzelijst(0x21, n.stand, n.blad, n.rij, n.gekozen, n.eerste); if n.stand == 1 { onder(0x300); }
}
/// brandpunt kiezen voor een objectief op de adapter
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_brandpunt() {
    let _l = Laag::nu(); let k = r8(r32(0x9d_5988) + 0x1c) >> 5; variant(0x22); vlak(3, 2, 0x20, 0x13, 0x12, 0x58, 0xff); vlak(1, 1, 1, 0x14, 0x11, 0, 0xff); strook();
    titel(if k < 6 { r32(0x144_93fc + 4 * k) & 0xffff } else { 0 }, 0); crate::zes::brandpunt(); onder(0x312);
}
/// verschuiving van de witbalans en kleurtemperatuur
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_witbalans() {
    let _l = Laag::nu(); let n = nu(7); lijsttitel(WB); laag(0x11); let kelvin = r32(0x128_b068) == 0x131;
    if kelvin { keuzelijst(0x19, n.stand, n.blad, n.rij, n.gekozen, n.eerste); } else {
        let (t, b, r) = if r32(0x128_b5d8) == 0x29 { (0x1a, 0, 2) } else { (0x18, 1, 0) }; keuzelijst(t, 2, b, r, n.gekozen, n.eerste); crate::uitleg::wb_uitleg(t, b, r, n.gekozen, n.eerste);
    }
    laag(0xb); onder(if kelvin { 0x357 } else { 0x358 });
}
unsafe fn q(t: u32, per: u32, titels: u32, max: u32) {
    let _l = Laag::nu(); let n = nu(per); variant(t); crate::q::q_tegels(t, n.stand, n.blad, n.rij); let nr = rijnummer(t, n.blad, n.rij); laag(0xf);
    let k = if nr < max { r32(titels + 4 * nr) } else { 0 }; if k != 0 { bewaar(); kleur(0x5d); cel(MIDDEN, MIDDEN, k); terug(); }
}
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_q() { q(0x1e, 16, 0x144_9458, 0x47) }
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn s_q_film() { q(0x1f, 4, 0x144_9248, 0xc) }
// Het receptenblad herkent deze ene aanroep aan haar terugkeeradres (fn_terug) en zet er zijn eigen titelbalk boven.
core::arch::global_asm!(".section .text.in, \"ax\", %progbits", ".arm", ".balign 4", ".global fn_lijst", "fn_lijst:", "push {{r4, lr}}", "ldr r12, [sp, #8]", "ldr lr, [sp, #12]", "push {{r12, lr}}", "bl keuzelijst", ".global fn_terug", "fn_terug:", "add sp, sp, #8", "pop {{r4, pc}}");
