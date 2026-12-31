//! Indeling van CUSTOM: waar staat elk onderdeel en hoe groot. Alle maten zijn beeldpunten op 640 x 480; het livebeeld is 427 hoog, daaronder de strook.
//! Tekst in Lato Regular: 38 punten (Large) of 28,5 (Small) voor de waarden, 20 voor de rest. Vorm wijzigen: hier voor plaatsen, py/beelden14.py voor tekeningen.
use crate::basis::*;
use crate::keus::*;
use crate::onderbalk::{kiezen, Toon, Vak};
use crate::onderdeel::stijl_deel;
const LINKS: i32 = 20; const RECHTS: i32 = 620; const STROOK: i32 = 427;
const X_DIAF: i32 = 160; const X_ISO: i32 = 262;          // Large, links: vaste plaatsen, dan springt er niets
const GAT: i32 = 26;          // tussen twee woorden bovenaan
// tekens
const EEN: u8 = 14; const F: u8 = 15; const W_ISO: u8 = 16; const SPATIE: u8 = 17; const AUTO: u8 = 18; const PLUS: u8 = 19; const MIN: u8 = 20; const GROTE_F: u8 = 13; const STREEP: u8 = 21; const BULB: u8 = 22; const PUNT: u8 = 23; const LETTER_A: u8 = 24;
/// (beeld, breedte van het beeld, stap in honderdsten van een punt) bij 38 punten; 0-13 zijn de cijfers van de strook
static TEKEN: [(u16, u8, u16); 25] = [(1684, 28, 2204), (1685, 28, 2204), (1686, 28, 2204), (1687, 28, 2204), (1688, 28, 2204), (1689, 28, 2204), (1691, 28, 2204), (1695, 28, 2204), (1712, 28, 2204), (1713, 28, 2204),
    (679, 28, 1433), (647, 28, 897), (675, 28, 897), (681, 28, 2149), (1273, 40, 3935), (676, 40, 3070), (1271, 76, 6196), (0, 0, 900), (1234, 84, 8252), (1275, 28, 2204), (1278, 28, 2204), (1226, 34, 2827), (1191, 100, 8600), (2033, 16, 1600), (1234, 30, 2590)];          // met deel 128 staat op 1234 een A in de plaats van 'Auto' (module.py)
pub const RECHTE_SCHAAL: u32 = 1228; pub const RECHTE_WIJZER: u32 = 1232;
#[derive(Clone, Copy)]
pub struct Tekst { c: [u8; 12], n: usize }
impl Tekst {
    const fn leeg() -> Tekst { Tekst { c: [0; 12], n: 0 } }
    fn bij(&mut self, c: u8) { if self.n < 12 { self.c[self.n] = c; self.n += 1; } }
    fn getal(&mut self, v: u32) { let mut m = 1; while v / m >= 10 { m *= 10; } while m > 0 { self.bij((v / m % 10) as u8); m /= 10; } }
    fn breed(&self) -> i32 { let mut b = 0; for i in 0..self.n { b += TEKEN[self.c[i] as usize % 25].2 as i32; } b }
    /// verkleind tot teller/noemer van 38 punten; y = bovenkant van het beeld
    unsafe fn op_maat(&self, mut x: i32, y: i32, teller: i32, noemer: i32) {
        for i in 0..self.n {
            let t = &TEKEN[self.c[i] as usize % 25]; if t.0 != 0 { beeld_maat(rond(x) - 1, y, (t.1 as i32 * teller + noemer / 2) / noemer, 48 * teller / noemer, 0xff00_0000 | t.0 as u32) }
            x += t.2 as i32 * teller / noemer;
        }
    }
    /// x in honderdsten; y = bovenkant van een beeld van 48 hoog
    unsafe fn teken(&self, mut x: i32, klein: bool) {
        for i in 0..self.n {
            let t = &TEKEN[self.c[i] as usize % 25];
            if t.0 != 0 { let n = t.0 as u32; if klein { beeld_maat(rond(x) - 1, 437, t.1 as i32 * 3 / 4, 36, 0xff00_0000 | n) } else { beeld(rond(x) - 1, 432, n) } }
            x += if klein { t.2 as i32 * 3 / 4 } else { t.2 as i32 };
        }
    }
}
/// hoeveel de waarden in de optische zoeker opschuiven om op hetzelfde punt gecentreerd te staan; gezet vlak voor het tekenen, gelezen door schuif() in onderdeel.rs
static mut OVF_DX: i32 = 0;
pub unsafe fn ovf_dx() -> i32 { core::ptr::read_volatile(core::ptr::addr_of!(OVF_DX)) }
unsafe fn ovf_zet(v: i32) { core::ptr::write_volatile(core::ptr::addr_of_mut!(OVF_DX), v) }
/// b = breedte in beeldpunten; van = vaste plaats van Fujifilm, midden = ons punt
pub unsafe fn ovf_midden(b: i32, van: i32, midden: i32) { ovf_zet(midden - b / 2 - van) }
/// klein ISO (inkt vanaf 9) en het getal 40 verder (inkt tot 56, 75 of 80 volgens het aantal cijfers)
pub unsafe fn ovf_iso(i: usize) { let w = if i < 29 { ISO_W[i] } else { 0 }; let r = if matches!(i, 1 | 2) || w > 100 && w < 1000 { 56 } else if w > 9999 { 80 } else { 75 }; ovf_zet(M_ISO - (49 + r) / 2 - 460) }
fn rond(x: i32) -> i32 { (x + 50).div_euclid(100) }

unsafe fn t_tijd(v: Vak) -> Tekst {
    let mut r = Tekst::leeg(); let t = r32(meting(0xd0)) as i32;
    if v.toon == Toon::Streep { r.bij(STREEP); return r; } if inst(0x148) == 0xffff_ffff { r.bij(BULB); return r; }
    let u = t.unsigned_abs(); if t > 0 { r.bij(EEN); } r.getal(u / 100); if u % 100 / 10 != 0 { r.bij(11); r.bij((u % 100 / 10) as u8); } if t <= 0 { r.bij(10); } r
}
unsafe fn t_diaf(v: Vak) -> Tekst {
    let mut r = Tekst::leeg(); if kaal() { return r; } let f = r16(meting(0xde)); r.bij(F);
    if v.toon == Toon::Streep { r.bij(STREEP); return r; } r.getal(f / 100); if f < 1000 { r.bij(12); r.bij((f % 100 / 10) as u8); } r
}
/// ISO per keuze van het menu; 1 = AUTO. De letters H en L van Fujifilm vallen weg: 100, 12800 en 25600 bestaan enkel als L en H, dus het getal zegt genoeg.
static ISO_W: [u16; 29] = [0, 1, 1, 1, 1, 0, 0, 100, 0, 200, 250, 320, 400, 500, 640, 800, 1000, 1250, 1600, 2000, 2500, 3200, 4000, 5000, 6400, 0, 12800, 25600, 1];
unsafe fn t_iso(s: u32) -> Tekst {
    let mut r = Tekst::leeg(); let gemeten = if iso_auto() && s == 0x22 { r16(meting(0x13c)) } else { 0 };
    let i = r32(0x128b614) as usize; let w = if gemeten != 0 { gemeten } else if i < 29 { ISO_W[i] as u32 } else { 0 }; if w == 0 { return r; }
    if deel(128) && gemeten == 0 && iso_auto() { let g = match inst(0x124) { 1 => 400, 2 => 800, 3 => 1600, 4 => 3200, 0x1c => 6400, _ => 0 }; if g != 0 { r.bij(W_ISO); r.bij(SPATIE); r.bij(LETTER_A); r.getal(g); return r; } }          // bovengrens van AUTO ISO, zoals op de X-E5
    r.bij(W_ISO); r.bij(SPATIE); if w == 1 { r.bij(AUTO); } else { r.getal(w); } r
}
/// begin van sluitertijd, diafragma, ISO en de punten ertussen, in honderdsten; -1 = niet
struct Plan { x: [i32; 3], punt: [i32; 2], t: [Tekst; 3], eind: i32 }
unsafe fn plan(s: u32, t: Vak, d: Vak) -> Plan {
    let k = woord(); let toon = [uit(k, TIJD) != 0 && t.toon != Toon::Niet, uit(k, DIAF) != 0 && d.toon != Toon::Niet, uit(k, ISO) != 0]; let klein = uit(k, KLEIN) != 0;
    let mut p = Plan { x: [-1; 3], punt: [-1; 2], t: [t_tijd(t), t_diaf(d), t_iso(s)], eind: 0 }; let maat = |b: i32| if klein { b * 3 / 4 } else { b };
    for i in 0..3 { if !toon[i] { p.t[i].n = 0; } }
    if uit(k, MIDDEN) != 0 {
        let gat = if klein { 4000 } else { 3000 }; let mut b = 0; for i in 0..3 { if p.t[i].n > 0 { b += maat(p.t[i].breed()) + gat; } }
        let mut x = 32000 - (b - gat) / 2; let mut np = 0;
        for i in 0..3 { if p.t[i].n > 0 { if np > 0 { p.punt[np - 1] = x - gat / 2 - maat(800); } p.x[i] = x; x += maat(p.t[i].breed()) + gat; np += 1; } }
        p.eind = x - gat;
    } else {
        let x = [LINKS * 100, maat((X_DIAF - LINKS) * 100) + LINKS * 100, maat((if p.t[1].n == 0 && kaal() { 178 } else { X_ISO - krap() } - LINKS) * 100) + LINKS * 100];
        for i in 0..3 { if p.t[i].n > 0 { p.x[i] = x[i]; } }
    }
    p
}
/// ISO A6400 is even breed als ISO 25600: met de letter van de stand aan schuiven ISO en letter elk 8 punten uit elkaar
unsafe fn krap() -> i32 { if deel(128) && aan(LETTER) && !aan(MIDDEN) && !aan(KLEIN) { 8 } else { 0 } }
fn verf(v: Vak) -> u32 { match v.kleur { 1 => 10, 2 => 65, 3 | 4 => 50, _ => 10 } }
/// sluitertijd en diafragma; geeft de plaats van de pijltjes naast de sluitertijd
pub unsafe fn waarden(s: u32, t: Vak, d: Vak) -> Option<(i32, i32)> {
    let p = plan(s, t, d); let klein = aan(KLEIN); let vorige = laag(0xd); rand(true);
    if p.x[0] >= 0 { stijl_deel(verf(t), true); p.t[0].teken(p.x[0], klein); } if p.x[1] >= 0 { stijl_deel(verf(d), true); p.t[1].teken(p.x[1], klein); }
    stijl_deel(10, true); let q = Tekst { c: [PUNT; 12], n: 1 }; for x in p.punt { if x >= 0 { q.teken(x, klein); } }
    rand(false); laag(vorige);
    if p.x[0] >= 0 && t.toon == Toon::Waarde { let b = p.t[0].breed(); Some((rond(p.x[0]) - 20, rond(p.x[0] + if klein { b * 3 / 4 } else { b }) + 1)) } else { None }
}
pub unsafe fn iso(s: u32, geel: bool) { let (t, d) = kiezen(s); let p = plan(s, t, d); if p.x[2] >= 0 { rand(true); stijl_deel(if geel { 0x32 } else { 10 }, true); p.t[2].teken(p.x[2], aan(KLEIN)); rand(false); } }

// ---------- onderaan links en rechts ----------
/// In het midden: links boven elkaar correctie en stand/lichtmeting, rechts teller en batterij. Links (Full): alles rechts.
unsafe fn dubbel() -> bool { nat(METING) || aan(LETTER) }
/// rechterkant en basislijn van de belichtingscorrectie: (x, basislijn, rechts uitgelijnd)
pub unsafe fn ev() -> (i32, i32, bool) { if aan(MIDDEN) { (LINKS, if dubbel() { 446 } else { 464 }, false) } else if aan(BOVEN) || !nat(BEELDEN) && !bat_er() { (RECHTS, 464, true) } else { (RECHTS, 446, true) } }
// ---------- STANDARD: getal van de belichting, sluitertijd, diafragma, ISO, batterij, op vaste plaatsen ----------
/// Sluitertijd, diafragma en ISO staan gecentreerd op een vast punt, het getal van de belichting begint op S_EV (14:21, schets balk.png). De balk loopt van 427 tot 480;
/// de hoofdletters staan in het midden, met een gezamenlijke basislijn op 465. Maat: 38 x 5/6 = 32 voor de waarden, 38 x 5/8 = 24 voor de belichting.
const S_EV: i32 = 20; pub const M_TIJD: i32 = 186; pub const M_DIAF: i32 = 320; pub const M_ISO: i32 = 464;
/// Maat van de onderbalk van STANDARD: [deel van 48 voor de waarden, bovenkant, deel van 48 voor de belichting, bovenkant, deel van 16 voor de batterij en de optische zoeker]. De hoofdletters blijven in het midden van de balk.
/// 0 = wild-14 (32 punten), 1 = 28 punten (wild-15), 2 = 26 punten
static MATEN: [[i32; 5]; 3] = [[40, 435, 30, 443, 16], [35, 438, 26, 445, 14], [33, 438, 24, 445, 13]];
unsafe fn maat(i: usize) -> i32 { let k = if deel(1024) { match keus(S_MAAT) { 1 => 2, 2 => 0, _ => 1 } } else { 0 }; core::ptr::read_volatile(&MATEN[k][i]) }
/// verkleining van de batterij en van de balk in de optische zoeker, in zestienden
pub unsafe fn klein16() -> i32 { maat(4) }
/// tekst van STANDARD gecentreerd op `m`; geeft begin en einde in beeldpunten
unsafe fn midden(r: &Tekst, m: i32) -> (i32, i32) { let k = maat(0); let b = r.breed() * k / 48; let x = m * 100 - b / 2; r.op_maat(x, maat(1), k, 48); (rond(x), rond(x + b)) }
pub unsafe fn std_waarden(t: Vak, d: Vak) -> Option<(i32, i32)> {
    let vorige = laag(0xd); rand(true); let mut uit = None;
    if t.toon != Toon::Niet { let r = t_tijd(t); stijl_deel(verf(t), true); let (a, b) = midden(&r, M_TIJD); if t.toon == Toon::Waarde { uit = Some((a - 20, b + 1)); } }
    if d.toon != Toon::Niet { stijl_deel(verf(d), true); let mut r = t_diaf(d); if r.n == 0 { r.bij(F); r.bij(0); } if r.c[0] == F { r.c[0] = GROTE_F; } midden(&r, M_DIAF); }
    rand(false); laag(vorige); uit
}
pub unsafe fn std_iso(s: u32, geel: bool) { let r = t_iso(s); if r.n > 0 { rand(true); stijl_deel(if geel { 0x32 } else { 10 }, true); midden(&r, M_ISO); rand(false); } }
/// Belichting in derden als getal: in P, S, A en M met AUTO ISO de correctie, in M wat de lichtmeter afwijkt. `einde` = de meter staat tegen het einde van haar bereik (2 stops of meer): rood; None = buiten het bereik van de meter
pub unsafe fn std_ev(ev: Option<i32>, einde: bool) {
    let mut r = Tekst::leeg();
    match ev { None => r.bij(STREEP), Some(0) => r.bij(0), Some(v) => { let a = v.unsigned_abs(); r.bij(if v > 0 { PLUS } else { MIN }); r.getal(a / 3); r.bij(12); r.bij([0, 3, 7][a as usize % 3]); } }
    let vorige = laag(0xd); rand(true);
    if !optisch() {
        stijl_deel(if einde { 65 } else { 10 }, true); r.op_maat(S_EV * 100, maat(3), maat(2), 48);
    } else {
        stijl(if einde { 65 } else { 2 }); let kleur = if einde { 6 } else { 7 }; let k = klein16(); let mut x = 20 * 16; let c16 = |x: i32, n: u32| if k == 16 { beeld(x / 16, 456, n) } else { beeld_maat((x + 8) / 16, 468 - (12 * k + 8) / 16, (breedte(n) * k + 8) / 16, (hoogte(n) * k + 8) / 16, 0xff00_0000 | n) };          // cijfers van de optische zoeker; + en - als vlakjes
        for i in 0..r.n { let c = r.c[i]; match c {
            0..=9 => { c16(x, 0x6b3 + c as u32); x += 20 * k; } 12 => { c16(x, 0x6be); x += 8 * k; }
            PLUS | MIN | STREEP => { let q = x / 16; let w = 10 * k / 16; vlak(q + 4, 467, q + 4 + w, 468, 0xd, kleur, 0xff); if c == PLUS { let m = q + 3 + w / 2; vlak(m, 467 - w / 2, m + 1, 468 + w / 2, 0xd, kleur, 0xff); } x += 18 * k; } _ => {} } }
    }
    rand(false); laag(vorige);
}

/// getal met teken, bv. +0.7, in cijfers van 20 punten
pub unsafe fn ev_getal(v: i32, cijfer: fn(u32) -> u32, punt: u32, plus: u32, min: u32) {
    let a = v.unsigned_abs(); let (x, y, rechts) = ev(); let b = if v == 0 { 13 } else { 44 }; let mut x = if rechts { x - b } else { x }; let y = y - 27;
    if v != 0 { beeld(x - 1, y, if v > 0 { plus } else { min }); x += 13; } beeld(x - 1, y, cijfer(a / 3)); if v == 0 { return; } x += 13; beeld(x - 1, y, punt); x += 5; beeld(x - 1, y, cijfer([0, 3, 7][a as usize % 3]));
}
/// de batterij staat er, of ze komt rood in beeld omdat ze bijna leeg is (stand 2): dan moet haar plaats vrij blijven
unsafe fn bat_er() -> bool { nat(BATTERIJ) || r32(0x9cf704) == 2 }
unsafe fn batterij() -> (i32, i32) { (580, if aan(BOVEN) { -14 } else { 432 }) }
/// rechterkant en bovenkant (beeld van 36 hoog, basislijn 27) van de beeldteller
pub unsafe fn teller() -> (i32, i32) {
    if aan(BOVEN) { return (if bat_er() { 576 } else { RECHTS }, 22 - 27); }
    if !bat_er() { (RECHTS, 441) } else if aan(MIDDEN) && !aan(KLEIN) { (RECHTS, 446 - 27) } else { (576, 441) }
}

// ---------- bovenste rij ----------
/// begin van een woord bovenaan. Links film en kwaliteit, rechts (van rechts naar links) teller met batterij, beeldmaat, DR, witbalans.
unsafe fn boven(e: u32) -> i32 {
    let b = |e: u32| { let n = crate::onderdeel::beeld_van(e); if n == 0 { 0 } else { breedte(n) } };
    let links = if nat(N_FILM) && b(0x23) != 0 { b(0x23) + GAT } else { 0 };
    let mut r = RECHTS; if aan(BOVEN) { if bat_er() { r -= 44; } if nat(BEELDEN) { r -= 13 * cijfers() + GAT - 2; } else if bat_er() { r -= 14; } }
    let w = [if nat(MAAT) { b(0x21) } else { 0 }, if nat(DR) { b(0x24) } else { 0 }, if nat(WB) { b(0x25) } else { 0 }];
    // te vol (lange namen): minder ruimte tussen de woorden rechts
    let vol = LINKS + links + if aan(KWAL) { b(0x22) + GAT } else { 0 } + w[0] + w[1] + w[2]; let g = ((r - vol) / 3).clamp(8, GAT);
    match e { 0x23 => return LINKS - 2, 0x22 | 0x20 => return LINKS - 2 + links, _ => {} }
    for (i, q) in [0x21u32, 0x24, 0x25].iter().enumerate() { if w[i] != 0 { r -= w[i]; if *q == e { return r; } r -= g; } } LINKS
}
/// aantal cijfers van de beeldteller, hoogstens 5
unsafe fn cijfers() -> i32 { let mut over = 0u32; camera!(0xf7ac10, fn(*mut u32))(&mut over); let v = core::ptr::read_volatile(&over).min(99_999); let mut n = 1; let mut m = 10; while v >= m { n += 1; m *= 10; } n }
// ---------- in het beeld ----------
unsafe fn afstand_aan() -> bool { sch(0x12af840) == 1 && !(toestand(0x3814) == 1 && inst(0xf4) == 0) }          // zelfde voorwaarde als afstand() in lijnen.rs
/// laagste punt dat vrij is boven de strook en de afstandsschaal
unsafe fn vloer() -> i32 { STROOK - if afstand_aan() { 50 } else { 4 } }
unsafe fn hist() -> (i32, i32, i32, i32) {
    let (b, h) = if aan(H_GROOT) { (210, 108) } else { (140, 72) }; let p = keus(H_PLAATS); let links = p & 1 != 0; let onderaan = p & 2 != 0;
    let mut y = if onderaan { vloer() - h + 6 } else if links { 58 } else { 30 };
    if onderaan && links && inst(0xf4) == 0 && aan(MF) { y -= 40; } if onderaan && b > 150 && keus(SCHAAL) == 1 { y -= 44; }
    (if links { if keus(SCHAAL) == 2 && (onderaan || b > 150) { 44 } else { 14 } } else { 626 - b }, y, b, h)
}
pub unsafe fn schaal_y() -> i32 { if afstand_aan() { 336 } else { 382 } }
/// plaats (x, y, breedte, hoogte; 0 = eigen maat) van een onderdeel met een vast beeld; None = niet tonen
pub unsafe fn plek(e: u32) -> Option<(i32, i32, i32, i32)> {
    let p = |x, y| Some((x, y, 0, 0));
    match e {
        0 => if !aan(LETTER) { None } else if aan(MIDDEN) { Some((if nat(METING) { 38 } else { 4 }, 443, 40, 32)) } else { p(424 + krap(), 432) },
        0x19 => if aan(MIDDEN) { Some((LINKS - 3, 445, 30, 36)) } else { p(480, 432) },
        0x26 => { let (x, y) = batterij(); p(x, y) }
        0x23 | 0x24 | 0x25 => p(boven(e), 1),
        0x21 => if nat(MAAT) { p(boven(e), 1) } else { None },
        0x20 | 0x22 => if aan(KWAL) { p(boven(e), 1) } else { None },
        0x3a => p(512, 408), 0x13 => p(20, 30), 0x14 => p(60, 30), 0x15 => p(100, 30), 0x1a | 0x3c => p(140, 30), 0x2b => p(20, 78),
        0x29 => if aan(MF) { p(0, vloer() - 39) } else { None },
        0x2a => Some(hist()),
        _ => return Some((-1, 0, 0, 0)),
    }
}
