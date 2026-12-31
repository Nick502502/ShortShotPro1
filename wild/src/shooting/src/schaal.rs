//! Belichtingsschaal: correctie in P, S, A, film en panorama, meting in M. In de plaats van 0x14654c8 en onze haak op 0x14654e8.
use crate::basis::*;
use crate::onderdeel::{onderdeel, schaal_y, teller, BEELD_EV};
const GEEN: u32 = 0xffff_ffff;
/// getal naast de schaal van INFO: beeld, kolom en rij per derde stop van -2 tot +2
static GETAL: [[u16; 3]; 13] = [[0x3e3, 3, 10], [0x3e2, 3, 10], [0x3e1, 3, 10], [0x3e0, 3, 8], [0x3e7, 3, 8], [0x3e6, 3, 8], [0, 0, 0], [0x3ed, 3, 6], [0x3ee, 3, 6], [0x3e8, 3, 6], [0x3e9, 3, 4], [0x3ea, 3, 4], [0x3eb, 3, 4]];

#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn schaal(s: u32) {
    if sch(0x12af784) == 1 || sch(0x12af84c) == 0 { return; }
    // M met automatische ISO: het wiel verschuift de ISO, dus de schaal toont de correctie zoals in A
    let st = if stand() == M && inst(0x148) != GEEN && matches!(inst(0x124), 1..=4 | 0x1c) { A } else { stand() };
    if s == 0x22 && st == PANORAMA { if inst(0x3a8) < 2 { return; } } else if matches!(s, 0x1f | 0x20 | 0x23..=0x27) { return; }
    let meet = st == M && inst(0x148) != GEEN && r32(meting(0xf4)) != 4;          // M: de schaal toont de meting, niet bij B
    let gemeten = r8(meting(0xe0)) as i8 as i32; let correctie = inst(0x134) as i32; let vorige = r32(0x12af19c);
    if info() {
        if s == 0x11 || sch(0x12af308) == 0xe || sch(0x12af750) == 1 { return; }
        w32(0x12af1c8, 0); rand(false);
        if matches!(st, PANORAMA..=A) {
            w32(0x12af1c8, 1); onderdeel(0, 0x16, 0xff00_07bb, 0, 0, 0, GEEN); onderdeel(0, 0x17, 0xff00_0629, 0, 0, 0, GEEN);
            let y = -16 * correctie; vlak(12, y + 0xa5, 24, y + 0xac, 0xd, 6, 0xff);
            if (-6..=6).contains(&correctie) { let g = GETAL[(correctie + 6) as usize]; if g[1] != 0 { stijl(10); beeld_cel(g[1] as i32, g[2] as i32, g[0] as u32); } }
        } else if meet { w32(0x12af1c8, 1); onderdeel(0, 0x17, 0xff00_0629, 0, 0, 0, GEEN); let y = -16 * gemeten; vlak(12, y + 0xa5, 24, y + 0xac, 0xd, 2, 0xff); }
        laag(0xf); laag(vorige); return;
    }
    if sch(0x12af800) == 1 || sch(0x12af7f8) == 1 || sch(0x12af808) == 1 { return; }
    w32(0x12af1c8, 0); rand(false); let opt = optisch();
    let toon = if meet { true } else { matches!(st, PANORAMA..=A | FILM) };
    if crate::keus::nieuwe_balk() {          // STANDARD: de belichting als getal links in de balk; de schaal enkel als Standard: scale aan staat
        let buiten = meet && r16(meting(0xfe)) & 4 != 0; let ev = if meet { gemeten } else { correctie };
        if toon { crate::indeling::std_ev(if buiten { None } else { Some(ev) }, meet && ev.abs() >= 6); }
        if !crate::keus::aan(crate::keus::S_SCHAAL) { w32(0x12af1c8, 0); laag(0xf); laag(vorige); return; }
    }
    if toon {
        w32(0x12af1c8, 1); pen_bewaar(); laag(0xe);
        let handmatig = meet || st == PANORAMA && inst(8) == 3; let ev = if handmatig { gemeten } else { correctie };
        let schaalbeeld = if opt { 0x62a } else { 0x496 };
        if !handmatig {
            let n = camera!(0x145a260, fn(u32) -> u32)(0xff00_0000 | if opt { 0x686 } else { 0x7bb }); onderdeel(0, 0x16, n, 0, 0, 0, GEEN);
            if opt { let (x, y) = plek(0x16); vlak(x, y + 4, x + breedte(0x686), y + hoogte(0x686) - 4, 0xf, 0, 0xff); }
        }
        laag(0xd); onderdeel(0, 0x17, 0xff00_0000 | schaalbeeld, 0, 0, 0, GEEN);
        if opt { let (x, y) = plek(0x17); vlak(x, y, x + breedte(schaalbeeld), y + hoogte(schaalbeeld) - 12, 0xf, 0, 0xff); }
        pen_terug();
        let weg = meet && (inst(0x18c) == 1 && s != 0x22 && opt || r16(meting(0xfe)) & 4 != 0);          // meting buiten bereik: enkel de schaal
        if !weg && (-6..=6).contains(&ev) { laag(0xd); stijl(10); wijzer(ev, opt); }
    }
    laag(0xf); laag(vorige);
}
unsafe fn plek(e: u32) -> (i32, i32) { let p = (0x142d95c + 48 * e + 12) as *const i16; (*p as i32, *p.add(1) as i32) }
/// ev in derden. STANDARD: rechtop links, 8 punten per derde. CUSTOM: plat, 20 punten per derde, met het getal in cijfers rechts.
unsafe fn wijzer(ev: i32, opt: bool) {
    if crate::keus::nieuw() {
        use crate::keus::*; if aan(EV) { crate::indeling::ev_getal(ev, teller, BEELD_EV[1] as u32, BEELD_EV[2] as u32, BEELD_EV[3] as u32); }
        match keus(SCHAAL) { 1 => beeld(300 + 20 * ev, crate::indeling::schaal_y(), eigen(0x521)), 2 => beeld(1, 288 - 8 * ev, crate::indeling::RECHTE_WIJZER), _ => {} } return;
    }
    let n = if opt { 0x687 } else if strook() { eigen(0x521) } else { 0x521 };
    if !custom() { beeld(1, 288 - 8 * ev, n); return; }
    let a = ev.unsigned_abs(); let b = |i: usize| BEELD_EV[i] as u32;
    beeld(596, 419, b(0)); beeld(581, 419, teller([0, 3, 7][a as usize % 3])); beeld(576, 419, b(1)); beeld(565, 419, teller(a / 3));
    if ev != 0 { beeld(554, 419, b(if ev > 0 { 2 } else { 3 })); }
    beeld(300 + 20 * ev, schaal_y(), n);
}
