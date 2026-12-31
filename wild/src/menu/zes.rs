//! Lijsten van zes regels in een submenu: Fn, omlaag en MACRO, films voor FILM SIMULATION BKT, brandpunt van een objectief.
use crate::*;
extern "C" { fn fn_einde(eerste: u32) -> u32; fn fn_rijen() -> u32; fn film_einde(eerste: u32) -> u32; fn film_tekst(n: u32, tabel: u32) -> u32; fn film_cel(x: i32, y: i32, n: u32); }
// De eigen keuzes van 4.6 (MACRO, extra films) staan bij de recepten en geven hun antwoord in r3 of r9.
core::arch::global_asm!(".section .text.in, \"ax\", %progbits", ".arm", ".balign 4",
    ".global fn_einde", "fn_einde:", "push {{r4, lr}}", "mov r4, r0", "add r3, r4, #6", "cmp r3, #15", "blgt K_FN_EINDE", "movgt r0, r3", "addle r0, r4, #5", "pop {{r4, pc}}",
    ".global fn_rijen", "fn_rijen:", "push {{r4, lr}}", "bl K_FN_RIJEN", "mov r0, r3", "pop {{r4, pc}}",
    ".global film_einde", "film_einde:", "push {{r4, lr}}", "mov r4, r0", "add r3, r4, #6", "bl K_FILM_EINDE", "movgt r0, r3", "addle r0, r4, #5", "pop {{r4, pc}}",
    ".global film_tekst", "film_tekst:", "push {{r4, r9, r10, lr}}", "mov r4, r0", "mov r2, r1", "bl K_FILM_TEKST", "mov r0, r9", "pop {{r4, r9, r10, pc}}",
    ".global film_cel", "film_cel:", "b K_FILM_CEL");
unsafe fn lijst(eerste: u32, laatste: u32, pijl: i32, gewoon: u32, rij: impl Fn(u32, i32)) {
    let _l = Laag::nu(); let (gekozen, nu) = (r8(0x128_b060), r8(0x128_b08c));
    laag(0xf); kleur(0x5f); cel(2, 10, ICN | 0x310); laag(0x11); vlak(5, 5, 0x1e, 0x10, 0x11, 0x61, 0xff); stijl(0x61, 0xff, 0x58, 0xff);
    cel(5, 4, ICN | 0x5b4); strek(6, 0x1d, 4, 1, ICN | 0x5b3); cel(0x1e, 4, ICN | 0x5b6); cel(5, 0x11, ICN | 0x5af); strek(6, 0x1d, 0x11, 1, ICN | 0x5ae); cel(0x1e, 0x11, ICN | 0x5b1);
    let pijlen = || { laag(0xd); kleur(0x63); cel(pijl, 4, ICN | 0x5c9); cel(pijl, 0x11, ICN | 0x58b); }; if pijl == 0xc { pijlen(); }
    for i in eerste..=laatste {
        let y = 5 + 2 * (i - eerste) as i32; let dit = i == gekozen; laag(0xf);
        if dit { balk(if nu == i { 6 } else { 5 }, 0x1e, y); } else { stijl(0x61, 0xff, 0x5b, 0xff); strek(5, 0x1e, y, 2, ICN | 0xd6); }
        if i == nu { merk(5, y, dit, 0xd); }
        laag(0xd); kleur(if dit { 7 } else { gewoon }); if dit { achter(false); } rij(i, y); achter(true);
    }
    if pijl != 0xc { pijlen(); }
}
pub unsafe fn knop() { let e = r8(0x128_b060) / 6 * 6; let t = fn_rijen(); lijst(e, fn_einde(e), 0xb, 0x5a, |i, y| cel(6, y, r32(t + 4 * i))) }
#[no_mangle] #[link_section = ".text.in"] pub unsafe extern "C" fn filmkeuze() { let e = r8(0x128_b060) / 6 * 6; lijst(e, film_einde(e), 0xc, 0x5a, |i, y| film_cel(6, y, film_tekst(i, read_volatile(&FILMTEKST)))) }
/// tabel van 4.6 als los woord, zodat module start ze kan verhuizen
static FILMTEKST: u32 = 0xafe0;
pub unsafe fn brandpunt() { let e = r8(0x128_b064); lijst(e, e + 5, 7, 7, |i, y| cel(6, y, r32(0x142_a1bc + 4 * i))) }
