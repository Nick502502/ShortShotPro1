//! Q: vier kolommen, zestien tegels (0x1e) of het blad van film (0x1f).
use crate::{*, tabel::*};
#[repr(C)] struct Tegel { boven: u32, bx: u8, _a: u8, by: u8, _b: u8, onder: u32, ox: u8, _c: u8, oy: u8, _d: u8 }          // tabel van de firmware: teksten per waarde en hun plaats
#[no_mangle] #[link_section = ".text.in"]
pub unsafe extern "C" fn q_tegels(t: u32, stand: u32, blad: u32, gekozen: u32) {
    let _l = Laag::nu(); let gekozen = gekozen & 0xff; let film = t == 0x1f; let n = aantal_rijen(t, blad); laag(0x12);
    let breed = |x: i32, w: i32, n: u32| fw!(0x143_2ec4; i32, i32, i32, i32, u32 => ())(x, 1, w, 0x14, ICN | n);
    let (a, l, m, r, tegels, rand) = if film { (0x19e, 0x19f, 0x1a0, 0x1a1, 0x142_c53c, 0x142_a7b8) } else { (0x19b, 0x19c, 0x19d, 0x1a2, 0x142_f2e0, 0x142_a7b4) };
    breed(1, 0x20, a); laag(0x11);
    for k in 0..4 { let x = 2 + 8 * k; cel(x, 1, ICN | l); breed(x + 1, 4, m); cel(x + 5, 1, ICN | r); }
    laag(0x10); let tegel = |i: u32| &*((tegels + 16 * i) as *const Tegel);
    let g = tegel(gekozen); cel(g.bx as i32 - 2, g.by as i32 - 1, r32(rand + schermkleur() * 8));          // rand om de gekozen tegel
    for i in 0..n {
        let g = tegel(i); let nr = rijnummer(t, blad, i);
        let w = if film { fw!(0x146_fcec; u32 => u32)(nr) } else { fw!(0x146_ef68; u32 => u32)(nr) };
        let mut boven = if g.boven == 0 { 0 } else { r32(g.boven + 4 * w) }; let mut onder = if g.onder == 0 { 0 } else { r32(g.onder + 4 * w) };
        if !film { let v = fw!(0x147_453c; u32, u32, u32 => u32)(t, stand, nr); if v != 0 { boven = v; onder = 0; } }          // een stand legt de waarde op
        let rood = r8(0x128_b150) == 0 && fw!(0x147_283c; u32, u32, u32 => u32)(t, blad, i) != 0;
        bewaar(); laag(0xf); let k = if i == gekozen { 7 } else { 0x5a };
        let (bx, by) = (if g.boven == 0 { 0 } else { g.bx as i32 }, if g.boven == 0 { 0 } else { g.by as i32 });
        if boven != 0 { if rood { achter(false); stijl(0x5c, 0xff, 0, 0xcc); cel(bx, by, boven); achter(true); } else { kleur(k); cel(bx, by, boven); } }
        if onder != 0 { if rood { stijl(0x5c, 0xff, 0, 0xcc); } else { kleur(k); } waarde(g.ox as i32, g.oy as i32, onder); }
        laag(0xe); if r32(0x128_b0ac + 4 * i) == 1 { kleur(0x60); cel(bx + 4, by, ICN | 0x734); }
        terug();
    }
    fw!(0x145_977c; u32, u32, u32, u32, u32 => ())(0x206, 0xec, 0xec, 0x69, 0x69);
}
/// onze eigen waarden (recept, macro) tekent het receptenblad, de rest is een gewone tekst
unsafe fn waarde(x: i32, y: i32, n: u32) { fw!(0x3_540c; i32, i32, u32 => ())(x, y, n) }
