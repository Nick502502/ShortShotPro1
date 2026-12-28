// ---------- nieuw opnamescherm in CUSTOM (K3, ontwerp design/mockup-v3/scherm1-opname.png) ----------
// Alles loopt door FUN_01451bf4: k3_onderdeel onthoudt welk onderdeel er komt en kiest ons beeld, k3_beeld, k3_maat en k3_tekst geven het zijn plaats.
// Elke waarde komt uit de velden waar de firmware ze zelf uit haalt; wat de gebruiker in DISP. CUSTOM SETTING uitzet, tekent de firmware niet en dus wij ook niet.
const NIEUW: u32 = 0xc000;                        // nummer + NIEUW = beeld dat enkel op dit scherm geldt
static mut EL: u32 = 0xff;                        // onderdeel dat FUN_01451bf4 nu tekent
static mut AWB: u32 = 0;                          // hook_awb: witbalans staat op AUTO
macro_rules! g { ($v:ident) => { read_volatile(addr_of!($v)) }; ($v:ident = $w:expr) => { write_volatile(addr_of_mut!($v), $w) } }
/// Zonder objectief (manuele lens op een adapter): zelfde voorwaarde als FUN_01463d6c, die dan de vaste tekst 'F0' toont. Wij tonen dan geen diafragma.
unsafe fn kaal() -> bool { r32(r32(0x9d5978) + 0x37c4) == 0 }
const RN: i32 = V43B as i32;                       // cijfers van de strook beginnen een punt eerder: hun donkere rand
unsafe fn live(o: u32) -> u32 { r32(r32(0x9d59e4) + o) }
/// CUSTOM (0x17c = 6) op het lcd of in de elektronische zoeker. Niet in Panorama (+4 = 0x1d) en Movie (0x29): die houden de indeling van V4.2.
unsafe fn nieuw() -> bool { st!(stand) == ACTIEF && standaard() && live(0x17c) == 6 && live(4) != 0x1d }
unsafe fn k3_icoon(t: u32, m: u32, n: u32) -> Option<u32> { if n < ZOEK && nieuw() { zoek(t, m, n | NIEUW) } else { None } }
/// FUN_014333f0(x, y, beeld); komt zelf weer langs hook_cijfer, maar met een ander terugkeeradres
unsafe fn zet(x: i32, y: i32, n: u32) { let f: unsafe extern "C" fn(i32, i32, u32) = core::mem::transmute(0x14333f0usize); f(x, y, 0xff00_0000 | n); }

/// (onderdeel, x, y) van onderdelen die een vast beeld zijn
static PLEK: [[i16; 3]; 17] = [[0, 424, 432], [0x19, 480, 432], [0xf, 276, 432], [0x26, 580, 432], [0x23, 20, 0], [0x25, 352, 0], [0x24, 480, 0], [0x21, 520, 0], [0x20, 200, 0],
    [0x3a, 512, 408], [0x13, 20, 30], [0x14, 60, 30], [0x15, 100, 30], [0x1a, 140, 30], [0x3c, 140, 30], [0x2b, 20, 78], [0xff, 0, 0]];

unsafe fn k3_onderdeel(f: *mut Frame) {
    let e = (*f).r1; if !nieuw() { g!(EL = 0xff); return; }
    g!(EL = e);
    if e == 0x23 { let n = film_extra(); if n != 0 { (*f).r2 = n; return; } } //@films
    let b = match e {
        0x2a => { if (*f).r2 == 0xfd00_0001 { histogram(); } return; }
        0x16 => K3_LEEG,
        5 | 6 => { if !kaal() { return; } K3_LEEG }
        0x20 => if live(0x10c) == 2 { K3_LEEG } else { K3_KWAL + 4 },                    // bij RAW+JPEG staat RAW al in de tekst van 0x22
        0x21 => { let (m, v) = (live(0xf8), live(0x108).wrapping_sub(1)); if m > 2 || v > 2 { return; }
            // 4:3 en XPan (bv/) laat de camera op L 3:2 of L 16:9 staan en houdt zijn stand op 0x1b008 (merk 'XP3V'); zonder die module staat daar niets
            let s = if r32(P_VERHOUDING) == P_MERK_VERHOUDING && r32(P_VERHOUDING + P_BV_VERSIE) == 1 { r32(P_VERHOUDING + P_BV_STAND) } else { 0 }; if m == 0 && s.wrapping_sub(1) < 2 { K3_MAAT + 8 + s } else { K3_MAAT + 3 * m + v } }
        0x22 => { let q = live(0x100); if (*f).r0 != 1 || q > 1 { return; } (*f).r0 = 0; w32(f as u32 + 32 + 8, 10); K3_KWAL + 1 - q + if live(0x10c) == 2 { 2 } else { 0 } }
        0x23 => { let c = live(0x128); if c > 12 { return; } K3_FILM + c }
        0x25 => { let w = if g!(AWB) != 0 { 0 } else { r32(0x128b5f8) }; g!(AWB = 0); if w > 10 { return; } K3_WB + w }
        _ => return,
    };
    (*f).r2 = 0xff00_0000 | *(addr_of!(K3BEELD) as *const u16).add(b as usize) as u32;
}
unsafe fn k3n(i: u32) -> u32 { *(addr_of!(K3BEELD) as *const u16).add(i as usize) as u32 }

/// FUN_014333f0(x, y, beeld) vanuit FUN_01451bf4 (0x1451da8) of de wijzer van de EV-schaal (0x1465a48)
unsafe fn k3_beeld(f: *mut Frame) -> bool {
    if (*f).lr == 0x1465a48 && nieuw() { wijzer(f); return true; }
    if (*f).lr != 0x1451da8 || !nieuw() { return false; }
    let e = g!(EL); let p = addr_of_mut!(CIJFER) as *mut i32; let x = (*f).r0 as i16 as i32;
    if matches!(e, 3 | 4 | 5 | 6) {
        let tijd = e < 5;
        if x == if tijd { 140 } else { 300 } {
            *p.add(2) = if tijd { 42 } else { 184 };
            if tijd {
                zet(20, 432, k3n(K3_S));
                // '1/' onder dezelfde voorwaarde als het infoscherm (FUN_01464578)
                if live(0x148) != 0xffff_ffff && r32(r32(0x9d597c) + 0xd0) as i32 > -100 { zet(42 - RN, 432, k3n(K3_EEN)); *p.add(2) = 42 + K3EEN; }
            }
        }
        (*f).r0 = (*p.add(2) - RN) as u32;
        for i in 0..14 { if (*f).r2 == 0xff00_0000 | paar(i).1 { *p.add(2) += if i < 13 { *(addr_of!(STAP) as *const u8).add(i) as i32 } else { K3F }; } }
        return true;
    }
    if e == 0x17 { (*f).r0 = 180; (*f).r1 = evy(); return true; }
    if e == 0xf && kaal() { (*f).r0 = 236; (*f).r1 = 432; return true; }          // ISO in het midden van de plaats die vrijkomt
    let mut i = 0;
    loop {
        let q = (addr_of!(PLEK) as *const i16).add(3 * i); if *q == 0xff { return false; }
        if *q as u32 == e { (*f).r0 = *q.add(1) as u32; (*f).r1 = *q.add(2) as u32; return true; }
        i += 1;
    }
}
/// bovenkant van de EV-schaal; hoger zolang de afstandsschaal (y 380-424) aan staat
unsafe fn evy() -> u32 { if r32(0x12af840) == 1 { 336 } else { 382 } }
/// De firmware geeft y = 336 - 8 per derde stop vanaf -2; wij leggen de schaal plat en zetten het getal erbij. In M is dit de meting, zoals bij stock.
unsafe fn wijzer(f: *mut Frame) {
    let v = (336 - (*f).r1 as i16 as i32) / 8 - 6; let a = v.unsigned_abs(); if a > 6 { return; }
    let t = |i: u32| *(addr_of!(TELLER) as *const u16).add(i as usize) as u32;
    zet(596, 419, k3n(K3_EV)); zet(581, 419, t([0, 3, 7][a as usize % 3])); zet(576, 419, k3n(K3_EV + 1)); zet(565, 419, t(a / 3));
    if v != 0 { zet(554, 419, k3n(K3_EV + if v > 0 { 2 } else { 3 })); }
    if let Some(b) = std(0x521) { (*f).r2 = b; } (*f).r0 = (300 + 20 * v) as u32; (*f).r1 = evy();
}
/// FUN_01432cac(x, y, breedte, hoogte, beeld) vanuit FUN_01451bf4: histogram, kwaliteit en teller
unsafe fn k3_maat(f: *mut Frame) -> bool {
    if (*f).lr != 0x1451dcc || !nieuw() { return false; }
    let sp = f as u32 + 32;
    let (x, y, b, h) = match g!(EL) {
        0x2a => (486, 32, 140, 72),
        0x22 => (200, 0, 160, 48),
        0x1d => {
            let n = r32(sp).wrapping_sub(0xff00_06b3); let i = (540 - (*f).r0 as i16 as i32) / 20; if n > 9 || i < 1 || i > 6 { return false; }
            w32(sp, 0xff00_0000 | *(addr_of!(TELLER) as *const u16).add(n as usize) as u32); (576 - i * K3CIJFER, 441, 20, 36)
        }
        _ => return false,
    };
    (*f).r0 = x as u32; (*f).r1 = y; (*f).r2 = b; (*f).r3 = h; true
}
/// woorden op de plaats van de sluitertijd (BULB, ----)
unsafe fn k3_tekst(f: *mut Frame) -> bool {
    if (*f).lr != 0x1451e2c || !matches!(g!(EL), 7 | 8) || !nieuw() { return false; }
    zet(20, 432, k3n(K3_S));
    let n = if V43B { match r8((*f).r0) { 0x42 => WOORDBEELD[0] as u32, 0x2d => WOORDBEELD[1] as u32, _ => 0 } } else { 0 }; if n != 0 { zet(42, 432, n); (*f).r0 = 0; return true; }          // zie hook_bulb
    (*f).r1 = 42; (*f).r2 = STDY - 41; (*f).r3 = 22; w32(f as u32 + 32, 53); true
}
/// bovenbalk, enkel als er iets in staat: film, kwaliteit, witbalans of DR
unsafe fn k3_boven() { if r32(0x12af868) | r32(0x12af858) | r32(0x12af844) | r32(0x12af86c) != 0 { zet(0, 0, k3n(K3_BOVEN)); } }

/// Histogram: de firmware zette de hoogtes (0-64, 128 klassen, zelf geschaald) op 0x12b9674 en tekende ze als kolommen in haar bitmap van 140x72x4 (adres in 0x142ca04).
/// Wij maken daar een dunne lijn van, 48 punten hoog, met een donkere rand. Zelfde gegevens, zelfde bitmap, zelfde objecten.
unsafe fn histogram() {
    let m = r32(0x142_ca04); if m != 0x12a_f8f4 { return; }
    let h = 0x12b_9674u32; let y = |i: u32| 60 - (r8(h + if i < 6 { 6 } else if i > 133 { 133 } else { i }) * 3 / 4).min(48);
    if SNEL_KLEIN {          // zelfde beeld: eerst alles wissen, dan de donkere rand, dan de lijn zelf
        let mut p = m; let v = if V43B { 0 } else { 0x8000_0000u32 };
        core::arch::asm!("mov r2, r1", "mov r3, r1", "mov r12, r1", "2: stm {p}!, {{r1, r2, r3, r12}}", "stm {p}!, {{r1, r2, r3, r12}}", "cmp {p}, {e}", "blo 2b", p = inout(reg) p, e = in(reg) m + 4 * 72 * 140, in("r1") v, out("r2") _, out("r3") _, out("r12") _, options(nostack));
        let _ = p; let lijn = |i: u32| { let (a, b) = (y(i), y(i + 1)); if a < b { (a, b) } else { (b, a) } };
        for i in 6..134 { let (a, b) = lijn(i); let mut o = m + 4 * ((a - 1) * 140 + i - 1); for _ in a..=b + 3 { w32(o, 0xcc00_0000); w32(o + 4, 0xcc00_0000); w32(o + 8, 0xcc00_0000); o += 560; } }
        for i in 6..134 { let (a, b) = lijn(i); let mut o = m + 4 * (a * 140 + i); for _ in a..=b + 1 { w32(o, 0xffff_ffff); o += 560; } }
        return;
    }
    for j in 0..72 * 140 { w32(m + 4 * j, if V43B { 0 } else { 0x8000_0000 }); }
    for i in 6..134 {
        let (a, b) = (y(i), y(i + 1)); let (a, b) = if a < b { (a, b) } else { (b, a) };
        for r in a..=b + 1 { for q in 0..9 {            // het punt zelf wit, de acht eromheen donker (80 %, zoals de rand van de tekens)
            let o = m + 4 * ((r + q / 3 - 1) * 140 + i + q % 3 - 1); if q == 4 { w32(o, 0xffff_ffff); } else if r32(o) != 0xffff_ffff { w32(o, 0xcc00_0000); }
        } }
    }
}
/// SNEL_HIST: begin van FUN_01457e94(hoogtes, maat), die enkel die bitmap vult; niet 0 = overslaan (stub_hist.s geeft haar gewone uitkomst terug). Enkel waar histogram() ze toch helemaal
/// overschrijft: zelfde voorwaarden, en niet voor de grote bitmaps (0x62 en 0x38) van andere schermen.
#[no_mangle]
pub unsafe extern "C" fn hook_hist(maat: u32) -> u32 { (!matches!(maat & 0xffff, 0x62 | 0x38) && r32(0x142_ca04) == 0x12a_f8f4 && nieuw()) as u32 }
/// In FUN_0145f570, na het lezen van de filmtabel: Provia heeft een leeg vak (stock toont niets). r4 = film (live +0x128).
/// Beeldnummer van een extra film (crate/src/film.rs: FILMSTAND op 0x35040, woord 1), 0 = geen. Enkel als de camera op de film staat waarop ze steunt. //@films
unsafe fn film_extra() -> u32 { if r32(P_FILMSTAND) == P_MERK_FILMS { let (n, c) = (r32(P_FILMSTAND + 8), live(0x128)); if n != 0 && c == if n < 6 { 0 } else { [7, 9, 8, 10][(n - 6) as usize & 3] } { return r32(P_FILMSTAND + 4); } } 0 } //@films
#[no_mangle]
pub unsafe extern "C" fn hook_provia(f: *mut Frame) {
    let n = film_extra(); if n != 0 { (*f).r0 = n; return; } //@films
    if (*f).r0 == 0 && (*f).r4 == 0 && nieuw() { (*f).r0 = 0xff00_0367; } }
/// In FUN_0145fb68: r2 = witbalans - 1. AUTO (0) toont stock niet.
#[no_mangle]
pub unsafe extern "C" fn hook_awb(f: *mut Frame) { if (*f).r2 == 0xffff_ffff && nieuw() { (*f).r2 = 0; g!(AWB = 1); } }

