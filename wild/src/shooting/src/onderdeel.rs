//! Een onderdeel op zijn vaste plaats zetten. In de plaats van 0x1451bf4 van Fujifilm en de zes haken die wij daarrond hadden.
use crate::basis::*;
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Plaats { pub x: i16, pub y: i16, pub b: i16, pub h: i16, pub stijl: i32 }
/// [onderdeel][scherm]: 0 = STANDARD (en overgangen), 1 = optische zoeker, 2 = INFO, 3 = film
const PLAATSEN: u32 = 0x142d95c;
/// (onderdeel, x, y) van vaste beelden in CUSTOM
static CUSTOM: [[i16; 3]; 16] = [[0, 424, 432], [0x19, 480, 432], [0xf, 276, 432], [0x26, 580, 432], [0x23, 20, 0], [0x25, 352, 0], [0x24, 480, 0], [0x21, 520, 0], [0x20, 200, 0],
    [0x3a, 512, 408], [0x13, 20, 30], [0x14, 60, 30], [0x15, 100, 30], [0x1a, 140, 30], [0x3c, 140, 30], [0x2b, 20, 78]];
static KWAL: [u16; 5] = [881, 1400, 1477, 1489, 1490];
static MAAT: [u16; 11] = [1492, 1493, 1494, 1532, 1788, 1790, 1793, 1801, 2036, 2046, 2047];
static FILMS: [u16; 13] = [2048, 2049, 2050, 1627, 1629, 1630, 1632, 1633, 1648, 1037, 1038, 1039, 1040];
static WITBALANS: [u16; 11] = [1041, 1042, 1043, 1044, 1045, 1046, 1047, 1048, 1049, 1068, 960];
static TELLER: [u16; 10] = [1696, 1697, 1698, 1699, 1701, 1702, 1703, 1705, 1706, 1707];
const BEELD_S: u32 = 676; const BEELD_EEN: u32 = 677;          // sluitertijd: pictogram S en '1/'
pub static BEELD_EV: [u16; 4] = [678, 680, 773, 818];          // 'EV', punt, plus, min
const WOORD_BULB: u32 = 1191; const WOORD_STREEP: u32 = 1194;
/// breedte van cijfers 0-9, seconden, punt tijd, punt diafragma, F
static STAP: [u8; 14] = [22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 9, 9, 13, 21];
/// lopende rij cijfers: waar de camera het volgende vak zet, en waar het bij ons komt
static mut RIJ: [i32; 3] = [-1, 0, 0];
unsafe fn rij(i: usize) -> i32 { read_volatile((addr_of!(RIJ) as *const i32).add(i)) }
unsafe fn rij_zet(i: usize, v: i32) { write_volatile((addr_of_mut!(RIJ) as *mut i32).add(i), v) }
pub fn teller(n: u32) -> u32 { TELLER[n as usize % 10] as u32 }
/// bovenkant van de belichtingsschaal in CUSTOM; hoger zolang de afstandsschaal aan staat
pub unsafe fn schaal_y() -> i32 { if sch(0x12af840) == 1 { 336 } else { 382 } }

/// beeld van dit onderdeel in CUSTOM; None = daar niet tekenen
unsafe fn custom_beeld(soort: &mut u32, e: u32, b: u32, st: &mut i32) -> Option<u32> {
    if e == 0x17 && crate::keus::nieuw() { return match crate::keus::keus(crate::keus::SCHAAL) { 1 => Some(b), 2 => Some(0xff00_0000 | crate::indeling::RECHTE_SCHAAL), _ => None }; }
    let f = |n: u16| Some(0xff00_0000 | n as u32);
    match e {
        0x16 => None,                                                        // pictogram van de belichtingscorrectie: de waarde staat er al in cijfers
        5 | 6 if kaal() => None,
        0x20 => if inst(0x10c) == 2 { None } else { f(KWAL[4]) },            // bij RAW+JPEG staat RAW in het beeld van 0x22
        0x21 => { let (m, v) = (inst(0xf8), inst(0x108).wrapping_sub(1)); if m > 2 || v > 2 { return Some(b); }
            let k = if r32(ander(0)) == 0x5633_5058 && r32(ander(0) + 4) == 1 { r32(ander(0) + 8) } else { 0 };          // 4:3 en XPan staan voor de camera op 3:2
            f(MAAT[(if m == 0 && k.wrapping_sub(1) < 2 { 8 + k } else { 3 * m + v }) as usize % 11]) }
        0x22 => { let q = inst(0x100); if *soort != 1 || q > 1 { return Some(b); } *soort = 0; *st = 10; f(KWAL[(1 - q + if inst(0x10c) == 2 { 2 } else { 0 }) as usize % 5]) }
        0x23 => { let n = film_extra(); if n != 0 { return Some(n); } let c = inst(0x128) as usize; if c > 12 { Some(b) } else { f(FILMS[c]) } }
        0x25 => { let w = r32(0x128b5f8) as usize; if w > 10 { Some(b) } else { f(WITBALANS[w]) } }
        _ => Some(b),
    }
}
/// beeldnummer van een van onze extra films, 0 = geen; enkel als de camera op de film staat waarop ze steunt
pub unsafe fn film_extra() -> u32 {
    let f = ander(2); if r32(f) != 0x4633_5058 { return 0; }
    let (n, c) = (r32(f + 8), inst(0x128));
    if n != 0 && c == (if n < 6 { 0 } else { [7, 9, 8, 10][(n - 6) as usize & 3] }) { r32(f + 4) } else { 0 }
}

/// beeld dat CUSTOM voor een woord bovenaan kiest (0 = geen): om de plaatsen uit te rekenen
pub unsafe fn beeld_van(e: u32) -> u32 {
    let (mut soort, mut st) = ((e == 0x22) as u32, 0); let raw = inst(0x10c);
    let b = if e == 0x24 { let d = inst(0x12c) as usize; if d > 4 || d == 0 { return 0; } camera!(0x145a260, fn(u32) -> u32)(0xff00_0000 | [0, 0x31c, 0x31e, 0x31f, 0x320u32][d]) } else { 0 };
    custom_beeld(&mut soort, if e == 0x22 && raw == 1 { 0x20 } else { e }, b, &mut st).unwrap_or(0) & 0xff_ffff
}
/// STANDARD (en de optische zoeker in CUSTOM): geen letter P, S, A of M meer links in de balk . In CUSTOM op het lcd kiest de rij Shooting mode.
pub unsafe fn zonder_letter() -> bool {
    crate::keus::deel(8) && toestand(0x3470) == 3 && matches!(stand(), P..=M) && match weergave() { 0 => true, 6 => optisch() && (crate::keus::deel(2048) || !crate::keus::aan(crate::keus::LETTER)), _ => false }
}
/// sluitertijd, diafragma en ISO schuiven dan naar links, met gelijke tussenruimte
unsafe fn schuif(e: u32) -> i32 {
    if !zonder_letter() { return 0; }
    match (e, optisch()) { (3..=8 | 0xb..=0x10, true) if crate::keus::nieuwe_balk() => crate::indeling::ovf_dx(), (3 | 4 | 7 | 8, true) => -80, (5 | 6, true) => -40, (9 | 0xa, true) => 20, (0x3a, true) => -60, _ => 0 }
}

/// soort 0 = beeld, 1 = tekst, 2 = tekst op een vlak; dx, dy = verschuiving in cellen (bij diafragma in punten); st -1 = kleurstijl uit de tabel
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn onderdeel(soort: u32, e: u32, b: u32, t: u32, dx: u32, dy: u32, st: u32) {
    let (mut soort, mut b, mut st, dx, dy) = (soort, b, st as i16 as i32, dx as i8 as i32, dy as i8 as i32);
    let (eigen_strook, op_custom) = (strook(), custom());
    if op_custom { match custom_beeld(&mut soort, e, b, &mut st) { Some(n) => b = n, None => return } }
    if soort == 1 && e == 0x22 && t & 1 == 0 && t >= 0x13_0000 && t < 0x1000_0000 && toestand(0x3470) == 3 && optisch() && r16(t + 2) == 0 && matches!(r16(t), 0x46 | 0x4e) {
        soort = 0; b = 0xff00_0000 | if r16(t) == 0x46 { 0x2a9 } else { 0x2aa };          // F of N in de optische zoeker
    } else if eigen_strook && b >> 24 == 0xff {
        if st == 57 || st == -1 && e == 0x3a { st = 10; }                    // zelf gekozen waarde: wit in plaats van cyaan
        b = 0xff00_0000 | eigen(b & 0xff_ffff);
    }
    let p = match plaats(e) { Some(p) => p, None => return }; let (mut x, mut y) = (p.x as i32, p.y as i32);
    if matches!(e, 5 | 6 | 0x33 | 0x34) { x += dx; y += dy; }
    else if matches!(e, 3 | 4 | 0x1d | 0x20 | 0x21) || !info() && !optisch() { x += 20 * dx; y += 24 * dy; }
    if st == -1 { st = p.stijl; }
    if soort == 2 { let (r, rd) = (r32(0x1428f98 + 16 * st as u32), r32(0x1428f9c + 16 * st as u32)); vlak(x, y, x + p.b as i32, y + p.h as i32, 0x11, r, rd); }
    stijl_deel(st as u32, eigen_strook && soort != 2);
    let (w, h) = (p.b as i32, p.h as i32);
    match soort {
        0 if w | h == 0 => los_beeld(e, x, y, b, op_custom, eigen_strook),
        0 => maat_beeld(e, x, y, w, h, b, op_custom, eigen_strook),
        1 => woord(e, t, x, y, w, h, op_custom, eigen_strook),
        2 => if w | h == 0 { tekst(t, x, y, 0x14, 0x30) } else { tekst(t, x, y, w, h) },
        _ => {}
    }
}
pub unsafe fn plaats(e: u32) -> Option<Plaats> {
    let v = if toestand(0x3470).wrapping_sub(4) <= 2 { 0 } else if info() { 2 } else if stand() == FILM { 3 } else { match inst(0x1b0) { 2 => 1, 0 | 1 => 0, _ => return None } };
    let p = *((PLAATSEN + 48 * e + 12 * v) as *const Plaats); if p.x == 0 && p.y == 0 { None } else { Some(p) }
}
/// kleurstijl; rood (waarde buiten bereik) is lichter op onze strook
pub unsafe fn stijl_deel(st: u32, op_strook: bool) {
    let r = 0x1428f90 + 16 * st;
    if op_strook && st < 0x71 && r32(r) & 0xff == 6 { inkt(65, r32(r + 4), r32(r + 8), r32(r + 12)) } else { stijl(st) }
}

/// middelpunt van sluitertijd, diafragma en ISO in de optische zoeker
fn ovf_punt(e: u32) -> Option<i32> { use crate::indeling::*; match e { 3 | 4 | 7 | 8 => Some(M_TIJD), 5 | 6 => Some(M_DIAF), 0xb..=0x10 => Some(M_ISO), _ => None } }
unsafe fn los_beeld(e: u32, x: i32, y: i32, b: u32, op_custom: bool, op_strook: bool) {
    let dx = schuif(e); let n = b & 0xff_ffff; let echt = b >> 24 == 0xff; let zet = |x: i32, y: i32| camera!(0x1433110, fn(i32, i32, u32, u32))((x + dx) as i16 as i32, y as i16 as i32, b, 1);
    let teken = if echt { PAREN[..14].iter().position(|p| p[1] as u32 == n) } else { None };
    if e == 0x3a && !optisch() && crate::keus::nieuwe_balk() { return beeld(512, 384, n); }          // AE-L net boven de balk
    if e == 0x26 && !optisch() && crate::keus::nieuwe_balk() {          // batterij in het midden van de balk, rechterkant op 617
        let k = crate::indeling::klein16(); return if k == 16 { beeld(x, y - 3, n) } else { beeld_maat(617 - ((617 - x) * k + 8) / 16, 453 - ((456 - y) * k + 8) / 16, (breedte(n) * k + 8) / 16, (hoogte(n) * k + 8) / 16, b) };
    }
    if op_custom && crate::keus::nieuw() {
        if e == 0x17 { return if crate::keus::keus(crate::keus::SCHAAL) == 2 { zet(0, 240) } else { zet(180, crate::indeling::schaal_y()) }; }
        match crate::indeling::plek(e) { None => return, Some((-1, ..)) => {} Some((x, y, 0, _)) => return zet(x, y), Some((x, y, b1, h1)) => return beeld_maat(x, y, b1, h1, b) }
    }
    else if op_custom {
        if matches!(e, 3..=6) {
            let tijd = e < 5;
            if x == if tijd { 140 } else { 300 } {
                rij_zet(2, if tijd { 42 } else { 184 });
                if tijd { beeld(20, 432, BEELD_S); if breuk() { beeld(41, 432, BEELD_EEN); rij_zet(2, 42 + 39); } }
            }
            zet(rij(2) - 1, y);
            if let Some(i) = teken { rij_zet(2, rij(2) + if i == 13 { 14 } else { STAP[i] as i32 }); }
            return;
        }
        if e == 0x17 { return zet(180, schaal_y()); }
        if e == 0xf && kaal() { return zet(236, 432); }                      // ISO in het midden van de plaats die vrijkomt
        for q in &CUSTOM { if q[0] as u32 == e { return zet(q[1] as i32, q[2] as i32); } }
    }
    // optische zoeker in STANDARD: dezelfde tekening rond hetzelfde punt, iets kleiner
    let k = crate::indeling::klein16();
    if echt && k != 16 && optisch() && crate::keus::nieuwe_balk() { if let Some(m) = ovf_punt(e) { return beeld_maat(m + ((x + dx - m) * k).div_euclid(16), 468 + ((y - 468) * k).div_euclid(16), (breedte(n) * k + 15) / 16, (hoogte(n) * k + 8) / 16, b); } }          // breedte naar boven: de witte vakken achter F en cijfers sluiten aan
    let i = n.wrapping_sub(0x40d);
    if echt && i <= 12 {                                                     // grote cijfers van INFO
        let nx = if x == rij(0) && y == rij(1) { rij(2) } else { x + if x < 300 { 5 } else { 0 } };
        rij_zet(0, x + if i == 11 { 20 } else { 40 }); rij_zet(1, y); rij_zet(2, nx + STAP[i as usize] as i32); return zet(nx, y);
    }
    if op_strook && y == 0 && (x == 540 || x == 580) { return zet(x - 8, y); }          // beeldkwaliteit en beeldmaat: los van de schermrand
    if x == 460 && y == 434 { return zet(x, if op_strook { 429 } else { y }); }          // ISO op de basislijn van de cijfers
    if let Some(i) = teken {
        let nx = if x == rij(0) && y == rij(1) { rij(2) } else { x };
        rij_zet(0, x + if i == 11 { 8 } else { 20 }); rij_zet(1, y); rij_zet(2, nx + STAP[i] as i32); return zet(nx - 1, y);
    }
    zet(x, y)
}
/// is de sluitertijd een breuk (1/...)?
pub unsafe fn breuk() -> bool { inst(0x148) != 0xffff_ffff && r32(meting(0xd0)) as i32 > -100 }

unsafe fn maat_beeld(e: u32, x: i32, y: i32, w: i32, h: i32, b: u32, op_custom: bool, op_strook: bool) {
    let n = b.wrapping_sub(0xff00_06b3);          // cijfer van de beeldteller
    if op_custom && crate::keus::nieuw() {
        match crate::indeling::plek(e) { None => return, Some((-1, ..)) => {} Some((x, y, 0, _)) => return beeld(x, y, b & 0xff_ffff), Some((x, y, b1, h1)) => return beeld_maat(x, y, b1, h1, b) }
        if e == 0x1d && n < 10 { let i = (540 - x) / 20; if matches!(i, 1..=6) { let (r, y) = crate::indeling::teller(); beeld(r - 13 * i, y, teller(n)); } return; }
    }
    else if op_custom { match e {
        0x2a => return beeld_maat(486, 32, 140, 72, b),
        0x22 => return beeld_maat(200, 0, 160, 48, b),
        0x1d if n < 10 && matches!((540 - x) / 20, 1..=6) => return beeld_maat(576 - 11 * ((540 - x) / 20), 441, 20, 36, 0xff00_0000 | teller(n)),
        _ => {}
    } }
    let rechts = match (y, h) { (24, 36) => 620, (4, 41) => 540, _ => 0 }; let i = (rechts - x) / 20;
    if rechts == 0 || w != 20 || n > 9 || i < 1 || i > 6 { return beeld_maat(x, y, w, h, b); }
    beeld_maat(rechts - 1 - if rechts == 540 && op_strook { 8 } else { 0 } - 14 * i, y, w, 36, 0xff00_0000 | teller(n))
}

unsafe fn woord(e: u32, t: u32, x: i32, y: i32, w: i32, h: i32, op_custom: bool, op_strook: bool) {
    let dx = schuif(e); if w | h == 0 { return tekst(t, x + dx, y, 0x14, 0x30); }
    let w0 = match r8(t) { 0x42 => WOORD_BULB, 0x2d => WOORD_STREEP, _ => 0 };
    if op_custom && matches!(e, 7 | 8) { beeld(20, 432, BEELD_S); return if w0 != 0 { beeld(42, 432, w0) } else { tekst(t, 42, 427, 22, 53) }; }
    if (x, y, w) == (620, 4, 20) { return tekst(t, if op_strook { 612 } else { x }, y, w, h); }
    if (y, w, h) == (434, 20, 36) && matches!(x, 140 | 300) {
        if !op_strook {
            let k = crate::indeling::klein16();
            if k != 16 && optisch() && crate::keus::nieuwe_balk() { if let Some(m) = ovf_punt(e) { return tekst(t, m + ((x + dx - m) * k).div_euclid(16), 468 + ((y - 468) * k).div_euclid(16), w * k / 16, h * k / 16); } }
            return tekst(t, x + dx, y, w, h);
        }
        return if x == 140 && w0 != 0 { beeld(140 + dx, 432, w0) } else { tekst(t, x + dx, 427, 22, 53) };
    }
    if (w, h) == (40, 72) { return tekst(t, if x < 300 { x + 5 } else { x }, y + 13, 22, 53); }
    tekst(t, x + dx, y, w, h)
}

/// DRIVE-lijst (0x1471224): pictogram van een keuze midden in de zwarte kolom, in ons eigen beeld
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn drive_beeld(x: i32, y: i32, b: i32, h: i32, n: u32) {
    static D: [[u16; 2]; 8] = [[608, 1207], [611, 1193], [614, 1203], [617, 1201], [620, 1197], [625, 1199], [630, 1195], [637, 1205]];
    match D.iter().find(|d| d[0] as u32 == n) { Some(d) => beeld_maat(18, y + 4, 64, 40, 0xff00_0000 | d[1] as u32), None => beeld_maat(x, y, b, h, n) }
}
