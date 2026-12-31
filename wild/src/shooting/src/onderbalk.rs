//! Onderbalk: sluitertijd, diafragma, pijltjes van het wiel, AE-L en ISO. In de plaats van 0x146491c, 0x1464578, 0x14642a4, 0x1463d6c, 0x1463e48, 0x145ea6c, 0x145e3ec, 0x145e398, 0x14603f8, 0x1461500, 0x145f698, 0x1461204 en 0x145eecc.
use crate::basis::*;
use crate::onderdeel::onderdeel;
const GEEN: u32 = 0xffff_ffff;
/// hoe een waarde getoond wordt
#[derive(Clone, Copy, PartialEq)]
pub enum Toon { Waarde, Streep, Niet }
#[derive(Clone, Copy)]
pub struct Vak { pub toon: Toon, pub kleur: u32, pub vlak: bool }          // kleur: 0 door de camera, 1 zelf gekozen, 2 buiten bereik, 3 lang, 4 programma verschoven; vlak: met het wiel te kiezen in de optische zoeker

/// schermen waar de onderbalk iets naar rechts staat
fn andere_plaats(s: u32) -> bool { matches!(s, 0x1f | 0x20 | 0x24 | 0x26) }
unsafe fn handmatig(s: u32) -> bool { matches!(s, 0x21 | 0x22) || inst(0x1ac) == 1 && matches!(inst(0x154), 0 | 2) }

#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn onderbalk(s: u32) {
    let vorige = r32(0x12af19c);
    let zichtbaar = sch(0x12af2ac) != 1 && sch(0x12af5e0) != 1 && sch(0x12af848) != 0 && !(matches!(s, 1 | 2 | 0x11) && stand() == PANORAMA);
    if !zichtbaar { w32(0x12af1c0, 0); w32(0x12af1c4, 0); return; }
    let (t, d) = kiezen(s);
    if crate::keus::nieuw() {
        w32(0x12af1c0, (d.toon != Toon::Niet) as u32); w32(0x12af1c4, (t.toon != Toon::Niet) as u32); let p = crate::indeling::waarden(s, t, d);
        if !andere_plaats(s) && s != 0x27 { pijltjes(t.toon, p); }
    } else if crate::keus::nieuwe_balk() && !optisch() {
        w32(0x12af1c0, (d.toon != Toon::Niet) as u32); w32(0x12af1c4, (t.toon != Toon::Niet) as u32); let p = crate::indeling::std_waarden(t, d);
        if !andere_plaats(s) && s != 0x27 { pijltjes(t.toon, p); }
    } else { tijd(s, t); diafragma(s, d); }
    if crate::keus::nieuw() || crate::keus::nieuwe_balk() {} else if !info() && !optisch() && s != 0x1f && s != 0x20 && s != 0x27 { pijltjes(t.toon, None); }
    if inst(0x1ac) == 1 && matches!(inst(0x154), 0 | 2) { onderdeel(0, 0x3a, 0xff00_0322, 0, 0, 0, GEEN); }          // AE-L
    laag(vorige);
}

/// Wat tonen we van sluitertijd en diafragma, en in welke kleur?
pub unsafe fn kiezen(s: u32) -> (Vak, Vak) {
    use Toon::*;
    let (st, opt, inf) = (stand(), optisch(), info()); let (soort, merk, bereik) = (r32(meting(0xf4)), r16(meting(0xfe)), r32(meting(0xfc)));
    let vast = handmatig(s); let lang = (r32(meting(0xd0)) as i32) < 0;
    let let_op = vast || inst(0x1ac) == 1 || s == 0x55 && toestand(0x4fd0) == 1;
    let bereik = if let_op { bereik & 3 } else { 0 };
    let mut t = Vak { toon: Waarde, kleur: 0, vlak: false }; let mut d = t;
    let (kies_t, kies_d) = (matches!(st, S | M), matches!(st, A | M));
    if lang { t.kleur = 3; t.vlak = kies_t && opt; } else if kies_t { if opt { t.vlak = true } else if !inf { t.kleur = 1 } }
    if kies_d { if opt { d.vlak = true } else if !inf { d.kleur = 1 } }
    if st == P && !lang && inst(0x144) & 0xff != 0 { t.kleur = 4; d.kleur = 4; }
    if vast { if opt { t.vlak = true; d.vlak = true } else if !inf { if !lang { t.kleur = 1 } d.kleur = 1 } }
    if s == 2 && matches!(r32(0x128b434), 0x1d | 0x1e) { t.toon = Streep; d.toon = Streep; }
    else {
        if merk & 1 != 0 { t.toon = Streep; } if bereik & 1 != 0 { t.kleur = 2; }
        if !matches!(st, S | M) { if soort == 4 { t.toon = Streep } else if matches!(soort, 2 | 3) { t.kleur = 2 } }
        if merk & 2 != 0 { d.toon = Streep; } if bereik & 2 != 0 { d.kleur = 2; }
        if !matches!(st, A | M) { if soort == 4 { d.toon = Streep } else if matches!(soort, 2 | 3) { d.kleur = 2 } }
    }
    // 3.82 rekent de sluitertijd ook bij AUTO ISO doorlopend uit maar verbergt ze tot je half indrukt; wij tonen ze . Niet met de zuinige stand van de optische zoeker (0x18c): dan meet de camera pas bij half indrukken
    let tonen = crate::keus::deel(64) && !(inst(0x18c) == 1 && opt) && matches!(st, A | P);
    if !vast && !tonen && (inst(0x12c) == 0 || iso_auto() || inst(0x18c) == 1 && opt) { match st { S => d.toon = Niet, A => t.toon = Niet, P => { t.toon = Niet; d.toon = Niet } _ => {} } }
    if matches!(s, 0x54 | 0x55 | 0x58 | 0x5c) { if inst(8) == 0 { d.toon = Niet } else if d.toon == Streep { d.toon = Waarde; d.kleur = 2; } }
    (t, d)
}

/// beelden 0-9, seconden, punt tijd, punt diafragma, F: STANDARD en CUSTOM, optische zoeker, INFO
static TEKENS: [[u16; 14]; 3] = [[0x547, 0x548, 0x549, 0x54a, 0x54b, 0x54c, 0x54d, 0x54e, 0x54f, 0x550, 0x553, 0x551, 0x552, 0x4be], [0x6b3, 0x6b4, 0x6b5, 0x6b6, 0x6b7, 0x6b8, 0x6b9, 0x6ba, 0x6bb, 0x6bc, 0x6bf, 0x6bd, 0x6be, 0x64c],
    [0x40d, 0x40e, 0x40f, 0x410, 0x411, 0x412, 0x413, 0x414, 0x415, 0x416, 0x419, 0x417, 0x418, 0x3c0]];
const SEC: u8 = 10; const PUNT_T: u8 = 11; const PUNT_D: u8 = 12; const F: u8 = 13;
struct Rij { c: [u8; 12], n: usize }
impl Rij {
    fn bij(&mut self, c: u8) { if self.n < 12 { self.c[self.n] = c; self.n += 1; } }
    fn getal(&mut self, v: u32) { let mut m = 1; while v / m >= 10 { m *= 10; } while m > 0 { self.bij((v / m % 10) as u8); m /= 10; } }
}

static BULB: [u8; 5] = *b"BULB\0"; static STREEP: [u8; 5] = *b"----\0";
unsafe fn tijd(s: u32, v: Vak) {
    if stand() == FILM || v.toon == Toon::Niet { w32(0x12af1c4, 0); return; }
    w32(0x12af1c4, 1); let vorige = laag(0xd);
    let (cijfer, woord) = if andere_plaats(s) { (4, 8) } else { (3, 7) };
    let kleur = match v.kleur { 1 => 57, 2 => 65, 3 | 4 => 50, _ => 10 };
    let groot = info() && !andere_plaats(s); let bulb = inst(0x148) == 0xffff_ffff; let t = r32(meting(0xd0)) as i32;
    if groot && !bulb && t > -100 { stijl(0x26); beeld_maat(0x69, 0x18b, 0x28, 0x30, 0xff00_042c); }          // '1/'
    crate::indeling::ovf_midden(80, 140, crate::indeling::M_TIJD);
    if v.toon == Toon::Streep { onderdeel(1, woord, GEEN, STREEP.as_ptr() as u32, 0, 0, 10); }
    else if bulb { onderdeel(1, woord, GEEN, BULB.as_ptr() as u32, 0, 0, kleur); }
    else {
        // t in honderdsten: boven nul 1/t, anders -t seconden
        let mut r = Rij { c: [0; 12], n: 0 }; let u = t.unsigned_abs();
        r.getal(u / 100); if u % 100 / 10 != 0 { r.bij(PUNT_T); r.bij((u % 100 / 10) as u8); } if t <= 0 { r.bij(SEC); }
        crate::indeling::ovf_midden(20 * r.n as i32, 140, crate::indeling::M_TIJD);
        let mut k = kleur;
        if !v.vlak { rand(true); } else { let wit = if v.kleur == 3 { 8 } else { 7 };
            if crate::keus::nieuwe_balk() { let m = crate::indeling::M_TIJD; let k = crate::indeling::klein16(); let h = 42 * k / 16; vlak(m - h, 468 - 12 * k / 16, m + h - 1, 467 + 12 * k / 16, 0xe, wit, 0xff); }
            else { let c = if crate::onderdeel::zonder_letter() { 4 } else { 0 }; vlak_cel(8 - c, 0x14, 0xb - c, 0x15, 0xe, wit, 0xff); } if k == 50 || k == 10 { k = 23; } }
        let soort = if optisch() { 1 } else if groot { 2 } else { 0 };
        for i in 0..r.n { onderdeel(0, cijfer, 0xff00_0000 | TEKENS[soort][r.c[i] as usize] as u32, 0, i as u32 * if soort == 2 { 2 } else { 1 }, 0, k); }
        rand(false);
    }
    laag(vorige);
}

unsafe fn diafragma(s: u32, v: Vak) {
    if v.toon == Toon::Niet { w32(0x12af1c0, 0); return; }
    w32(0x12af1c0, 1); let vorige = laag(0xd);
    let (e, rechts) = if andere_plaats(s) { (6, true) } else { (5, false) }; let groot = info() && !rechts;
    if groot { stijl(0x26); beeld(0x16a, 0x173, 0x3c0); }                    // F
    let soort = if optisch() { 1 } else if groot { 2 } else { 0 };
    crate::indeling::ovf_midden(64, 300, crate::indeling::M_DIAF);
    if v.toon == Toon::Streep { onderdeel(0, e, 0xff00_0000 | [0x4b9u32, 0x64b, 0x3bf][soort], 0, 0, 0, 10); laag(vorige); return; }
    let mut r = Rij { c: [0; 12], n: 0 }; let f = r16(meting(0xde));
    if kaal() { r.bij(F); r.bij(0); } else { r.bij(F); r.getal(f / 100); if f < 1000 { r.bij(PUNT_D); r.bij((f % 100 / 10) as u8); } }
    let k = if !v.vlak { rand(true); match v.kleur { 1 => 57, 2 => 65, 4 => 50, _ => 10 } } else if v.kleur == 2 { 0x45 } else { 0x14 };
    if soort == 1 { let mut b = 0; for i in 0..r.n { b += breedte(TEKENS[1][r.c[i] as usize] as u32); } crate::indeling::ovf_midden(b, 300, crate::indeling::M_DIAF); }
    let mut x = 0;
    for i in 0..r.n {
        let c = r.c[i]; if c == F && info() && s != 0x1f && s != 0x20 { continue; }
        let n = TEKENS[soort][c as usize] as u32; onderdeel(0, if stand() == FILM { 0x33 } else { e }, 0xff00_0000 | n, 0, x as u32, 0, k); x += breedte(n);
    }
    rand(false); laag(vorige);
}

/// pijltjes naast de sluitertijd in S en M; aan het eind van het bereik vervalt er een
unsafe fn pijltjes(toon: Toon, eigen_plek: Option<(i32, i32)>) {
    let vorige = r32(0x12af19c);
    if sch(0x12af2ac) != 1 && sch(0x12af5e0) != 1 && matches!(r32(0x128b5d8), S | M) && toon != Toon::Streep {
        static EINDE: [[u8; 15]; 2] = [[65, 64, 61, 57, 54, 51, 48, 45, 42, 39, 36, 33, 30, 25, 13], [63, 59, 56, 53, 50, 47, 44, 41, 38, 35, 32, 29, 26, 13, 13]];          // rechts, links per kortste tijd
        laag(0xf); stijl(0x33);
        let (nu, i) = (r32(0x128b61c) as i32, r32(0x128b440).wrapping_sub(0x31d) as usize); let (r, l) = if i < 15 { (EINDE[0][i] as i32, EINDE[1][i] as i32) } else { (-2, -2) };
        let (xl, xr) = if custom() { (2, 9) } else { (7, 0xc) }; let n = |n| if strook() { eigen(n) } else { n };
        if nu != -1 && (crate::keus::nieuw() || crate::keus::nieuwe_balk()) { if let Some((a, b)) = eigen_plek { if nu != l { let y = if crate::keus::nieuwe_balk() { 430 } else { 432 }; beeld(a, y, n(0x80f)); } if nu != r { let y = if crate::keus::nieuwe_balk() { 430 } else { 432 }; beeld(b, y, n(0x810)); } } }
        else if nu != -1 { if nu != l { beeld_cel(xl, 0x13, n(0x80f)); } if nu != r { beeld_cel(xr, 0x13, n(0x810)); } }
    }
    laag(vorige);
}

/// ISO: beeld per keuze van het menu (0 = geen), en de rij voor de optische zoeker
static ISO: [u16; 29] = [0, 0x4fa, 0x4fd, 0x4f6, 0x4f8, 0, 0, 0x505, 0, 0x4d7, 0x4db, 0x4e1, 0x4e5, 0x4e9, 0x4ef, 0x4f3, 0x4cc, 0x4d0, 0x4d5, 0x4d9, 0x4dd, 0x4e3, 0x4e7, 0x4eb, 0x4f1, 0, 0x501, 0x503, 0x4fc];
static ISO_OPTISCH: [u16; 29] = [0, 0x669, 0x66f, 0x662, 0x668, 0, 0, 0x673, 0, 0x663, 0x665, 0x667, 0x669, 0x66b, 0x66d, 0x66f, 0x65c, 0x65f, 0x662, 0x664, 0x666, 0x668, 0x66a, 0x66c, 0x66e, 0, 0x671, 0x672, 0x66e];
/// gemeten ISO bij AUTO -> plaats in de rijen hierboven
fn iso_plaats(v: u32) -> Option<usize> {
    static W: [u16; 21] = [100, 0, 200, 250, 320, 400, 500, 640, 800, 1000, 1250, 1600, 2000, 2500, 3200, 4000, 5000, 6400, 0, 12800, 25600];
    if v == 0 { None } else { W.iter().position(|w| *w as u32 == v).map(|i| i + 7) }
}
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn iso(s: u32) {
    if matches!(s, 0x12..=0x15) || matches!(s, 1 | 2 | 0x11) && stand() == PANORAMA || sch(0x12af848) != 1 { return; }
    let anders = andere_plaats(s); let opt = optisch(); let auto = iso_auto(); let gemeten = if auto && s == 0x22 { iso_plaats(r16(meting(0x13c))) } else { None };
    let geel = r8(0x128b190) == 1;
    if crate::keus::nieuw() { return crate::indeling::iso(s, geel); }
    if crate::keus::nieuwe_balk() && !opt { return crate::indeling::std_iso(s, geel); }
    if !opt {
        let i = gemeten.unwrap_or(r32(0x128b614) as usize); let n = if i < 29 { ISO[i] } else { 0 };
        if n != 0 { onderdeel(0, if anders { 0x10 } else { 0xf }, 0xff00_0000 | n as u32, 0, 0, 0, if geel { 0x32 } else { 10 }); }
        return;
    }
    let i = gemeten.unwrap_or(inst(0x124) as usize); let n = if i < 29 { ISO_OPTISCH[i] } else { 0 }; let k = if geel { 0x30 } else { 2 };
    crate::indeling::ovf_iso(i); rand(true);
    if n != 0 {
        let d = anders as u32; onderdeel(0, 0xb + d, 0xff00_0659, 0, 0, 0, k);
        if s != 0x22 && auto { onderdeel(0, 0xd + d, 0xff00_065a, 0, 0, 0, k); }
        onderdeel(0, 0xf + d, 0xff00_0000 | n as u32, 0, 0, 0, k);
    }
    rand(false);
}
