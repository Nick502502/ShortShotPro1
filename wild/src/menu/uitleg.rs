//! Uitleg links van de lijst met films of witbalansen, op de hoogte van de gekozen regel. RAW CONVERSION (soort 0x1c) gebruikt ze ook.
use crate::{*, tabel::*};
extern "C" { fn film_uit(n: u32, tabel: u32) -> u32; }
core::arch::global_asm!(".section .text.in, \"ax\", %progbits", ".arm", ".balign 4", ".global film_uit", "film_uit:", "push {{r4, lr}}", "mov r4, r0", "mov r3, r1", "bl K_FILM_UIT", "mov r0, r4", "pop {{r4, pc}}");          // ook de extra films
static FILMS: [u32; 2] = [0xac40, 0xad54];          // tabellen van 4.6, als los woord zodat ze kunnen verhuizen
static WB: [u16; 10] = [0, 0x253, 0x259, 0x241, 0x244, 0x247, 0x24a, 0x24d, 0x250, 0x256];
static WB_RAW: [u16; 10] = [0, 0x4c5, 0x4d5, 0x4c7, 0x4c9, 0x4cb, 0x4cd, 0x4cf, 0x4d1, 0x4d3];
unsafe fn tekst(t: u32, y: i32, n: u32) {
    if n == 0 { return; } let _l = Laag::nu(); laag(0xf); if t == 0x1c { stijl(0x5d, 0xff, 0, 0xff) } else { stijl(7, 0xff, 0, 0xcc) } achter(false); cel(MIDDEN, y, n); achter(true);
}
#[no_mangle] #[link_section = ".text.in"]
pub unsafe extern "C" fn film_uitleg(t: u32, blad: u32, rij: u32, gekozen: u32, eerste: u32) {
    let g = gekozen & 0xff; let raw = t == 0x1c;
    let n = match r32(0x128_b5d8) {
        _ if raw => 2, 0 | 2..=4 | 0xe | 0xf | 0x19 | 0x1a | 0x1d..=0x22 | 0x29 => 2, 1 | 5 | 8 | 0xb..=0xd | 0x10..=0x18 | 0x1b | 0x1c | 0x36 => 1, _ => 0 };          // in de scènestanden enkel drie films
    let k = match n { 2 if g < 0x14 => film_uit(g, read_volatile(FILMS.as_ptr().add(raw as usize))), 1 => match g { 0 => 0x324, 1 => 0x333, 2 => 0x340, _ => 0 }, _ => 0 };
    tekst(t, keus_rij(t, blad, rij, g.wrapping_sub(eerste & 0xff) & 0xff), k);
}
#[no_mangle] #[link_section = ".text.in"]
pub unsafe extern "C" fn wb_uitleg(t: u32, blad: u32, rij: u32, gekozen: u32, eerste: u32) {
    let g = (gekozen & 0xff) as usize; let nr = rijnummer(t, blad, rij);
    // zonder eigen witbalans begint de lijst twee plaatsen verder; in het filmmenu kan ook dat ontbreken
    let k = match (t, nr) { (0 | 0x18, _) => WB.get(g), (0x1c, _) => WB_RAW.get(g), (1, 5) | (0x1a, _) => if g == 0 { None } else { WB.get(g + 1) }, (1, _) => if g == 0 { None } else if g < 8 { WB.get(g + 2) } else { None }, _ => None };
    tekst(t, keus_rij(t, blad, rij, (g as u32).wrapping_sub(eerste & 0xff) & 0xff), k.map_or(0, |k| *k as u32));
}
