//! De tabellen van de firmware: bladen, rijen en keuzelijsten per menusoort.
use crate::*;
/// bladen: aantal bladen, dan per blad 15 bytes (aantal, 7 x (rijnummer, vlag)); 96 bytes per variant. rijen: 24 bytes per rij (titel, pictogram, heeft waarde, waarden, keuzes).
/// keuzes: 3 bytes per rijnummer (aantal zichtbaar, aantal, eerste schermrij). plaats: schermrij van elke menurij.
#[derive(Clone, Copy)] pub struct Soort { bladen: u32, rijen: u32, keuzes: u32, plaats: u32 }
const fn s(bladen: u32, rijen: u32, keuzes: u32, plaats: u32) -> Soort { Soort { bladen, rijen, keuzes, plaats } }
const G: Soort = s(0, 0, 0, 0);
static S: [Soort; 0x2a] = [
    s(0x1429d48, RIJ0, KEUS0, 0), s(0x142cce8, 0x142c814, 0x142a660, 0), s(0x142f454, 0x14298e8, 0x1429d14, 0x14281b8), s(0x142e704, 0x14280a4, 0x142c9ec, 0x142b568),
    s(0x142a038, 0x142a4c0, 0x142b9a0, 0), s(0x142b6ac, 0x142e9e8, 0x14300e8, 0x1428364), s(0x142ce14, 0x142fcd8, 0x142cbb4, 0), G, G,
    s(0x142d5c8, 0x142e640, 0x14280f0, 0x142d624), s(0x1430084, 0x142fbc8, 0x1429fa0, 0x142aa40), s(0x142a7e8, 0x1427cec, 0x1428eb0, 0x142a9c8), s(0x142f9d0, 0x142f940, 0x142a3f4, 0x142a340),
    s(0x1429a9c, 0x142bb5c, 0x142858c, 0x142c904), s(0x1429788, 0x142eb60, 0x1429a60, 0x142b964), s(0x14280fc, 0x142a87c, 0x142fc88, 0x142b968),
    s(0x1429fd8, 0x142d784, 0x142b578, 0x1429a48), s(0x142747c, 0x14281c0, 0, 0x142cc94), s(0x142c70c, 0x142c41c, 0, 0x14296a0), s(0x142b908, 0x1427e44, 0, 0x142b9f0),
    s(0x1428e54, 0x1427770, 0, 0x142bc8c), s(0x142ce90, RIJ15, KEUS15, 0x142aa20), s(0x142cacc, 0x142c588, 0, 0x142aa20), s(0x142cacc, 0x142bbe8, 0, 0x142aa20),
    s(0, 0x142735c, 0x142fc70, 0), s(0, 0, 0x142fc73, 0), s(0x142cce8, 0x1427374, 0x142fc76, 0x142ad8c), G, s(0x1428224, 0x142adc0, 0x14281f4, 0x142aa20), s(0x142ca5c, 0x142a294, 0x142a798, 0x142a9c8),
    s(0x142a684, 0, 0, 0), s(0x142d8f0, 0, 0, 0), s(0x142738c, 0x142cf14, 0, 0x142a45c), s(0x142e924, 0x142cf14, 0x1428ebc, 0), s(0x1429e18, 0x142baa8, 0, 0x142a45c),
    s(0x142ba24, 0x142eca0, 0x142cfa4, 0x1429a30), s(0x1427c10, 0x142769c, 0x142fab8, 0x142b5e4), G, G, s(0x1427408, 0x142acac, 0x142cfb0, 0x142973c), s(0x142f234, 0x142c234, 0x142a718, 0x1429844),
    s(0x142c2a0, 0x142d814, 0, 0x142a680)];
const RIJ0: u32 = 0x14bb004; const RIJ15: u32 = 0x3d3c4; const KEUS0: u32 = 0x14bb828; const KEUS15: u32 = 0x3d650;
unsafe fn soort(t: u32) -> &'static Soort { S.get_unchecked(if t < 0x2a { t as usize } else { 7 }) }
unsafe fn variant() -> u32 { r32(0x12a_f4f8) }
unsafe fn flits_rij() -> u32 { fw!(0x147_6aa4; => u32)() }
/// tweede vorm van een rij (0x2d wordt 0x2e, in het filmmenu 8 wordt 9)
unsafe fn tweede() -> u32 { (stand(0x3804) == 1 && stand(0x380c) == 1) as u32 }
/// plaats van een rij in de bladtabel: (rijnummer, vlag)
unsafe fn plek(t: u32, blad: u32, rij: u32) -> u32 {
    if t == 0x1e || t == 0x1f { return soort(t).bladen + 1 + variant() * 0x21 + rij * 2; }
    soort(t).bladen + 2 + blad * 15 + rij * 2 + variant() * 96
}
pub unsafe fn voetsoort(t: u32) -> u32 { if in_(t, 0x30e0_fe7f) || t == 0x28 { r32(soort(t).bladen - 4 + variant() * 96) } else { 0 } }
pub unsafe fn aantal_bladen(t: u32) -> u32 { let b = soort(t).bladen; if b == 0 || matches!(t, 0x1a | 0x1e | 0x1f | 0x21) { 0 } else { r8(b + variant() * 96) } }
#[no_mangle] pub unsafe extern "C" fn aantal_rijen(t: u32, blad: u32) -> u32 {
    let b = soort(t).bladen; if b == 0 || t == 0x21 { return 0; }
    if t == 0x1e || t == 0x1f { r8(b + variant() * 0x21) } else { r8(b + 1 + (blad & 0xff) * 15 + variant() * 96) }
}
/// nummer van een rij op een blad (FUN_01476b8c)
#[no_mangle] pub unsafe extern "C" fn rijnummer(t: u32, blad: u32, rij: u32) -> u32 {
    let (blad, rij) = (blad & 0xff, rij & 0xff);
    match t {
        0x18 | 0x1a => return r8(0x142_b58a), 0x19 => return rij, 0x21 => return 0,
        0x14 => return if r32(0x128_b054 + (rij + 0x106) * 4) == 0 { 6 } else { r8(soort(t).bladen + 2 + blad * 15 + rij * 2) },
        _ => {}
    }
    if soort(t).bladen == 0 { return 0; }
    let n = r8(plek(t, blad, rij));
    match (t, n) { (0 | 0x1e, 0x24) => flits_rij(), (0, 0x2d) | (1, 8) => n + tweede(), _ => n }
}
pub unsafe fn vlag(t: u32, blad: u32, rij: u32) -> u32 { if soort(t).bladen == 0 || matches!(t, 0x1a | 0x21 | 0x22) { 0 } else { r8(plek(t, blad & 0xff, rij & 0xff) + 1) } }
#[no_mangle] pub unsafe extern "C" fn vlag_c(t: u32, blad: u32, rij: u32) -> u32 { vlag(t, blad, rij) }
/// beschrijving van de keuzelijst van een rij; r: rijnummer dat 3.82 daarvoor gebruikt
unsafe fn keus(t: u32, blad: u32, rij: u32, veld: u32) -> u32 {
    let k = soort(t).keuzes;
    if t == 0x29 { return if veld == 1 { 0 } else { r8(KEUS0 + 3 * if r8(plek(t, blad, rij)) == 0 { flits_rij() } else { 0x12 } + veld) }; }
    if k == 0 { return 0; }
    let n = match t { 0x18..=0x1a => 0, 0x23 if veld == 1 => r8(plek(0x27, blad, rij)), 0x27 if veld == 0 => r8(plek(0x23, blad, rij)), 1 if veld == 0 => r8(plek(1, blad, rij)), 0x21 => r8(plek(t, blad, rij)), _ => rijnummer(t, blad, rij) };
    r8(k + 3 * n + veld)
}
/// aantal plaatsen dat de lijst toont, aantal keuzes, schermrij van plaats n
#[no_mangle] pub unsafe extern "C" fn keus_zicht(t: u32, blad: u32, rij: u32) -> u32 { keus(t, blad & 0xff, rij & 0xff, 0) }
#[no_mangle] pub unsafe extern "C" fn keus_aantal_c(t: u32, blad: u32, rij: u32) -> u32 { keus_aantal(t, blad, rij) }
pub unsafe fn keus_aantal(t: u32, blad: u32, rij: u32) -> u32 { keus(t, blad & 0xff, rij & 0xff, 1) }
#[no_mangle] pub unsafe extern "C" fn keus_rij(t: u32, blad: u32, rij: u32, n: u32) -> i32 {
    let (blad, rij) = (blad & 0xff, rij & 0xff); if t != 0x29 && soort(t).keuzes == 0 { return 0; }
    let mut y = keus(t, blad, rij, 2) + 2 * n;
    if t == 0 && r32(0x128_b0a8) != 0 { y += match rijnummer(t, blad, rij) { 0 | 5 | 7 | 0x11 | 0x14 | 0x1c | 0x31 => 2, 1 | 4 => 1, _ => 0 }; }          // rechtstreeks met Fn geopend
    y as i8 as i32
}
unsafe fn rij_(t: u32, blad: u32, rij: u32) -> u32 { soort(t).rijen + if t == 0x18 || t == 0x1a { 0 } else { rijnummer(t, blad, rij) * 24 } }
pub unsafe fn titel(t: u32, blad: u32, rij: u32) -> u32 { if soort(t).rijen == 0 || t == 0x21 { 0 } else { r32(rij_(t, blad, rij)) } }
pub unsafe fn icoon(t: u32, blad: u32, rij: u32) -> u32 { r32(rij_(t, blad, rij) + 4) }          // enkel gevraagd voor soort 0 en 2
pub unsafe fn heeft_waarde(t: u32, blad: u32, rij: u32) -> bool { !(soort(t).rijen == 0 || matches!(t, 0x10..=0x14 | 0x21 | 0x22)) && r8(rij_(t, blad, rij) + 8) == 1 }
/// tekst van keuze n in de lijst
pub unsafe fn keuze(t: u32, blad: u32, rij: u32, n: u32) -> u32 {
    if t == 0x29 { return r32(r32(RIJ0 + 16 + 24 * if rijnummer(t, blad, rij) == 0 { flits_rij() } else { 0x12 }) + 4 * n); }
    if soort(t).rijen == 0 || matches!(t, 0x11..=0x14) { 0 } else { r32(r32(rij_(t, blad, rij) + 16) + 4 * n) }
}
/// hoeveel foto's er nog op de kaart kunnen met beeldmaat p van de lijst (FUN_0147a440); hoogstens 99999
pub unsafe fn beelden_over(p: u32, nr: u32) -> u32 {
    let p = match nr { 4 | 7 | 8 | 0x3d => p, 9 | 0x3e => p + 2, _ => return 0 }; let p = if nr == 4 && (p == 9 || p == 10) { p - 9 } else { p };          // 4:3 en XPan tellen als L 3:2 en M 3:2
    let (maat, vorm) = (r32(0x142_aa9c + p * 8), r32(0x142_aaa0 + p * 8)); if maat > 2 || vorm == 0 || vorm > 3 { return 0; }
    let fijn = (r32(0x128_b60c) != 1) as u32; r32(r32(0x9d_597c) + (2 + 8 * maat + vorm * 2 + 1 + fijn) * 4).min(99_999)
}
/// schermrij van een menurij (FUN_01475c90)
pub unsafe fn plaats(t: u32, rij: u32) -> i32 {
    let mut p = soort(t).plaats; if t == 5 && r32(0x12a_f28c) != 0 { p = 0x142_a400; }
    if p == 0 { p = match voetsoort(t) { 0 => 0x142_fb3c, 4 => 0x142_9d3c, _ => 0x142_d72c }; }
    r8(p + rij) as i32
}
