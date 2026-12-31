//! Hulplijnen, waterpas, afstandsschaal en histogram. In de plaats van 0x1460984, 0x146156c, 0x14617d4, 0x1458134, 0x1457e94 en 0x143220c.
use crate::basis::*;
use crate::onderdeel::onderdeel;
/// {x, y, x1, y1} per verhouding van de foto (0 = 4:3 op volle maat, geen lijnen) en per lijn, telkens scherm en optische zoeker. Volgorde: twee liggend (raster 24), drie liggend, vijf staand, twee liggend, twee staand.
static LIJNEN: [[i16; 4]; 112] = [[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 32, 639, 32], [0, 58, 639, 58], [0, 396, 639, 396], [0, 366, 639, 366], [0, 32, 639, 32], [0, 58, 639, 58], [0, 396, 639, 396], [0, 366, 639, 366], [0, 92, 639, 92], [0, 58, 639, 58], [0, 333, 639, 333], [0, 366, 639, 366], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 93, 639, 93], [0, 111, 639, 111], [0, 214, 639, 214], [0, 214, 639, 214], [0, 335, 639, 335], [0, 315, 639, 315], [0, 93, 639, 93], [0, 111, 639, 111], [0, 214, 639, 214], [0, 214, 639, 214], [0, 335, 639, 335], [0, 315, 639, 315], [0, 93, 639, 93], [0, 111, 639, 111], [0, 214, 639, 214], [0, 214, 639, 214], [0, 335, 639, 335], [0, 315, 639, 315], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [77, 0, 77, 427], [115, 18, 115, 479], [198, 0, 198, 427], [217, 18, 217, 479], [319, 0, 319, 427], [319, 18, 319, 479], [440, 0, 440, 427], [421, 18, 421, 479], [561, 0, 561, 427], [523, 18, 523, 479], [77, 0, 77, 427], [115, 18, 115, 479], [198, 0, 198, 427], [217, 18, 217, 479], [319, 0, 319, 427], [319, 18, 319, 479], [440, 0, 440, 427], [421, 18, 421, 479], [561, 0, 561, 427], [523, 18, 523, 479], [77, 0, 77, 427], [115, 18, 115, 479], [198, 0, 198, 427], [217, 18, 217, 479], [319, 0, 319, 427], [319, 18, 319, 479], [440, 0, 440, 427], [421, 18, 421, 479], [561, 0, 561, 427], [523, 18, 523, 479], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 142, 639, 142], [0, 153, 639, 153], [0, 285, 639, 285], [0, 273, 639, 273], [0, 142, 639, 142], [0, 153, 639, 153], [0, 285, 639, 285], [0, 273, 639, 273], [0, 141, 639, 141], [0, 153, 639, 153], [0, 283, 639, 283], [0, 273, 639, 273], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [213, 0, 213, 427], [229, 18, 229, 479], [427, 0, 427, 427], [409, 18, 409, 479], [213, 0, 213, 427], [229, 18, 229, 479], [427, 0, 427, 427], [409, 18, 409, 479], [248, 0, 248, 427], [229, 18, 229, 479], [390, 0, 390, 427], [409, 18, 409, 479]];
const LIG2: usize = 0; const LIG3: usize = 16; const STA5: usize = 40; const TWEE_LIG: usize = 80; const TWEE_STA: usize = 96;
/// 4:3 preview (onze module op 0x1b380) verplaatst de lijnen voor het vergrote beeld en tekent de randen van de foto; ze verwacht de lijsten net onder r11
unsafe fn preview(t: *mut [i16; 4]) { let fp = t as u32 + 0x3a0; core::arch::asm!("push {{r11, r12}}", "mov r11, {fp}", "blx {f}", "pop {{r11, r12}}", fp = in(reg) fp, f = in(reg) ander(1), in("r0") t, in("r1") LIJNEN.as_ptr(), in("r2") 0x80, lateout("r0") _, lateout("r1") _, lateout("r2") _, out("r3") _, out("r12") _, out("lr") _); }
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn hulplijnen() {
    let soort = r8(0x128b539) >> 5 & 3; let v = r32(0x128b610) as usize; let vorige = r32(0x12af19c); let mut t = LIJNEN; let t = core::hint::black_box(&mut t); preview(t.as_mut_ptr());
    if stand() == PANORAMA || sch(0x12af838) == 0 { return; }
    let o = optisch() as usize; laag(0x12); stijl(if o == 1 { 10 } else { 0x17 });
    let p = |i: usize| core::ptr::read_volatile(&t[i % 112]);
    let staand = |i| { let l = p(i); beeld_maat(l[0] as i32 - 9, l[1] as i32, 20, l[3] as i32, 0xff00_02a1) }; let liggend = |i| { let l = p(i); beeld_maat(l[0] as i32, l[1] as i32 - 1, l[2] as i32, 24, 0xff00_02a0) };
    match soort {
        0 => { for k in 0..2 { staand(TWEE_STA + 4 * v + 2 * k + o); } for k in 0..2 { liggend(TWEE_LIG + 4 * v + 2 * k + o); } }
        3 => { for k in 0..5 { staand(STA5 + 10 * v + 2 * k + o); } for k in 0..3 { liggend(LIG3 + 6 * v + 2 * k + o); } }
        1 => for k in 0..2 { liggend(LIG2 + 4 * v + 2 * k + o); },
        _ => {}
    }
    laag(vorige);
}

/// loopt het livebeeld nu door achter de onderbalk (4:3 preview of L 4:3 op het lcd)? 3.82 kent dat niet: ze zet achter de balk een zwart vlak zodat de schuine streep er niet door loopt,
/// en dan was de balk zwart zolang het waterpas aan stond 
unsafe fn beeldvullend() -> bool { !optisch() && !info() && r32(0x13f4100) == 480 && r32(0x13f4104) == 720 }
/// lengte waarbij een streep door (320, 214) onder deze hoek net boven de onderbalk stopt; 0 = de hele streep past. sin(g) volgens Bhaskara, op 0,2 % na juist
fn korter(graden: u32) -> i32 { let g = (graden % 180) as i32; let p = g * (180 - g); let l = 420 * (40500 - p) / (4 * p).max(1); if l < 814 { l } else { 0 } }
/// waterpas: streep volgens de hoek, groen als ze recht ligt, en een vaste lijn als houvast zolang de camera scheef staat
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn waterpas(s: u32) {
    if stand() == PANORAMA || matches!(s, 0x11 | 0x14 | 0x15 | 0x19) || s == 0x17 && info() || s == 0x10 && !optisch() || sch(0x12af83c) != 1 { return; }
    let hoek = toestand(0x3220) as i32; if hoek == -1 { return; }
    let graad = (hoek / 10) as u32; let ligging = toestand(0x4f80); let vorige = laag(0x12); let vol = crate::keus::deel(16) && beeldvullend();
    let streep = |x: i32, h: u32| { camera!(0x14323cc, fn(u32, u32))(h & 0xffff, 0); camera!(0x143238c, fn())(); let k = if vol { korter(h) } else { 0 }; if k > 0 { beeld_maat(321 - k / 2, 0xd6, k, hoogte(0x7fa), 0xff00_07fa) } else { beeld(x, 0xd6, 0x7fa) } camera!(0x143236c, fn())(); camera!(0x14323ac, fn())(); };
    if ligging == 0x20 && graad != 0 || ligging == 0x22 && graad != 180 { inkt(0x54, 0xff, 0, 0); beeld(-87, 0xd6, 0x7fa); }
    else if ligging == 0x21 && graad != 90 || ligging == 0x23 && graad != 270 { inkt(0x54, 0xff, 0, 0); streep(-85, 90); }
    inkt(if matches!(graad, 0 | 90 | 180 | 270) { 0x3b } else { 7 }, 0xff, 0, 0); streep(-87, graad);
    if !optisch() && !vol { vlak(0, 0x1aa, 0x27f, 0x1df, 0x11, 0, 0xff); }
    laag(vorige);
}

/// afstandsschaal: scherptediepte als vlak en de ingestelde afstand als streep, allebei in honderdsten van de schaal
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn afstand(s: u32) {
    let (opt, af) = (optisch(), inst(0xf4));
    if stand() == PANORAMA || sch(0x12af5e0) == 1 || !opt && sch(0x12af1bc) == 1 || toestand(0x3814) == 1 && af == 0 || s == 0x17 || sch(0x12af840) != 1 { return; }
    laag(0xd); let (x, y, b, h, lang) = if opt { (25, 408, 595, 39, 575) } else { (60, 384, 560, 40, 540u32) };
    if opt { vlak(0, y - 4, 0x280, 0x1e0 - (y - 4), 0x11, 0, 0xff); }
    stijl(0x39); beeld_maat(x, y - 4, b, h + 4, 0xff00_049c); stijl(0x17); beeld_maat(x, y - 4, b, h + 4, if r8(r32(0x9d5988) + 0x37) & 0x80 == 0 { 0xff00_0634 } else { 0xff00_0632 });          // meter of voet
    let (nu, dicht, ver) = (r32(meting(0x934)), r32(meting(0x938)), r32(meting(0x93c)));
    if nu > 100 || dicht > 100 || ver > 100 || nu | dicht | ver == 0 { return; }
    if s == 0x22 { if toestand(0x37c4) != 0 && r32(0x128b6e4) == 1 { return; } } else if inst(0x18c) == 1 && opt { if af != 0 { return; } } else if matches!(af, 1 | 2 | 6) { return; }
    if toestand(0x36f4) == 2 { return; }
    stijl(0xd); let deel = |v: u32| (v.wrapping_mul(lang) / 100) as i32;
    beeld_maat((x + deel(dicht)) as i16 as i32, y + 9, deel(ver.wrapping_sub(dicht)) as i16 as i32, h - 17, 0xff00_0000 | if strook() { 1962 } else { 0x6e7 });
    let xn = x + deel(nu); lijn_vak(xn, y + 6, xn + 1, y + h - 4, 2, 6);
}
/// omlijnd vak op laag 1
unsafe fn lijn_vak(x0: i32, y0: i32, x1: i32, y1: i32, dik: u32, kleur: u32) { let k = |v: i32| v as i16 as i32; camera!(0x14339b8, fn(u32, i32, i32, i32, i32, u32, u32))(1, k(x0), k(y0), k(x1), k(y1), dik, kleur) }

// ---------- histogram ----------
const HOOGTE: u32 = 0x12b9674;          // hoogte per kolom, een byte
/// scherm 0x62 (foto-info in PLAY, 256 klassen) en 0x38 gebruiken het grote vak van 260 x 96, de andere dat van 140 x 72
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn histogram(s: u32) {
    let s = s as u16 as u32; let opt = optisch(); let play = s == 0x62; let groot = play || s == 0x38;
    if matches!(s, 0x11 | 0x14 | 0x15) || s == 0x10 && !opt || sch(0x12af750) == 1 || !play && stand() == PANORAMA || sch(0x12af800) == 1 || sch(0x12af7f8) == 1 || sch(0x12af808) == 1 { return; }
    let vorige = r32(0x12af19c);
    if !groot && inst(0x18c) == 1 && opt { lijn_vak(58, 334, 210, 396, 2, 7); return; }
    let (bron, n) = if play { (r32(r32(0x9d5984) + 0x1e4), 256u32) } else { (r32(meting(0x138)), 128) };
    hoogtes(bron, n, if play { 6 } else { 5 }, if play { 0x58 } else { 64 }, groot);
    let vak = if groot { 0xfd00_0000 } else { 0xfd00_0001 };
    if groot || !custom() { staven(groot); } else { kromme(); }
    laag(if play { 0x11 } else { 0xd }); camera!(0x143230c, fn())();
    if play { camera!(0x1433604, fn(i32, i32, u32))(0x10, 0xe, vak); } else { onderdeel(0, 0x2a, vak, 0, 0, 0, 4); if opt { lijn_vak(58, 334, 210, 396, 2, 7); vlak(54, 330, 212, 398, 0xd, 0, 0xff); } }
    camera!(0x14322ec, fn())(); laag(vorige);
}
/// pieken afkappen op een deel van het geheel, dan de hoogste op `top` zetten
unsafe fn hoogtes(bron: u32, n: u32, deel: u32, top: u32, groot: bool) {
    let (mut som, mut hoogste) = (0u32, 0u32); for i in 0..n { let v = r32(bron + 4 * i); som = som.wrapping_add(v); hoogste = hoogste.max(v); }
    let grens = som >> deel; let ruw = som < 1 << (if deel == 6 { 6 } else { 5 }); let max = if grens < hoogste { grens } else { hoogste };
    let (rand, b) = if groot { (2, 260) } else { (6, 140) };
    for i in 0..b { let k = (i as u32).wrapping_sub(rand); let v = if k < if groot { 256 } else { 128 } && k < n { let v = r32(bron + 4 * k); if ruw || max == 0 { v } else { v.min(max).wrapping_mul(top) / max } } else { 0 }; core::ptr::write_volatile((HOOGTE + i) as *mut u8, v as u8); }
}
unsafe fn kleur(n: u32, d: u32) -> u32 { let p = 0x79ff6c + 3 * n; let mut k = d << 24 | r8(p) << 16 | r8(p + 1) << 8 | r8(p + 2); camera!(0x14328d4, fn(*mut u32))(&mut k); core::ptr::read_volatile(&k) }
/// witte staven op een half doorzichtig vlak
unsafe fn staven(groot: bool) {
    let (m, b, h, rand) = if groot { (r32(0x142c9f8), 260, 96, 2) } else { (r32(0x142ca04), 140, 72, 6u32) };
    let (grond, wit) = (kleur(0x1b, 0xcc), kleur(7, 0xff)); vul(m, b * h, grond);
    if !groot { w32(core::ptr::addr_of_mut!(VORIG) as u32, !0); }
    for x in rand..b - rand { let v = r8(HOOGTE + x); let mut y = if v >= h - 4 { 4 } else { h - v }.max(4); while y < h - 4 { w32(m + 4 * (y * b + x), wit); y += 1; } }
}
unsafe fn vul(m: u32, n: u32, k: u32) { core::arch::asm!("mov r2, r1", "mov r3, r1", "mov r12, r1", "2: stm {p}!, {{r1, r2, r3, r12}}", "cmp {p}, {e}", "blo 2b", p = inout(reg) m => _, e = in(reg) m + 4 * n, in("r1") k, out("r2") _, out("r3") _, out("r12") _, options(nostack)); }
static mut VORIG: [u32; 35] = [!0; 35];
/// CUSTOM: dunne witte lijn van 48 punten hoog met een donkere rand
unsafe fn kromme() {
    let m = r32(0x142ca04); let y = |i: u32| 60 - (r8(HOOGTE + i.clamp(6, 133)) * 3 / 4).min(48); let stuk = |i| { let (a, b) = (y(i), y(i + 1)); if a < b { (a, b) } else { (b, a) } };
    // zelfde hoogtes als vorige keer en de lijn staat er nog (elk punt nagekeken): niet opnieuw tekenen
    let v = core::ptr::addr_of_mut!(VORIG) as u32;
    if (0..35).all(|i| r32(v + 4 * i) == r32(HOOGTE + 4 * i)) && (6..134).all(|i| r32(m + 4 * (stuk(i).0 * 140 + i)) == 0xffff_ffff) { return; }
    for i in 0..35 { w32(v + 4 * i, r32(HOOGTE + 4 * i)); } vul(m, 140 * 72, 0);
    for i in 6..134 { let (a, b) = stuk(i); let mut o = m + 4 * ((a - 1) * 140 + i - 1); for _ in a..=b + 3 { w32(o, 0xcc00_0000); w32(o + 4, 0xcc00_0000); w32(o + 8, 0xcc00_0000); o += 560; } }
    for i in 6..134 { let (a, b) = stuk(i); let mut o = m + 4 * (a * 140 + i); for _ in a..=b + 1 { w32(o, 0xffff_ffff); o += 560; } }
}
