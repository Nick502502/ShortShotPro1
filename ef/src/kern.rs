//! Rekenkern voor halation en korrel, rechtstreeks op YCbCr 4:2:2 (per woord Y0 Y1 Cb Cr, vol bereik), enkel gehele getallen, geen geheugen aanvragen.
//! Zelfde bron voor de camera (Cortex-R5, ARMv7-R met de SIMD-opdrachten op bytes) en voor de pc (dezelfde opdrachten nagedaan in gewone code).
//! Een eigen smaakkeuze: geen meting van echte film of van Fujifilms Grain Effect.
//! Volgorde: `masker` loopt VOORUIT rijen voor op `rij`, zodat het masker altijd het ongewijzigde beeld leest; het beeld wordt nergens gekopieerd.

pub const D: usize = 8;            // halation rekent op 1/8 van de maat
pub const R: usize = 9;            // straal van de vervaging in cellen
pub const TAPS: usize = 2 * R + 1;
const RING: usize = 20;            // >= 2R + 2
pub const MAXB: usize = 4992;      // grootste breedte in beeldpunten
const CW: usize = MAXB / D;
pub const VOORUIT: usize = (R + 2) * D;
const DREMPEL: u32 = 230;          // vanaf deze helderheid is een punt een lichtbron
const VOL: u32 = 32 * (255 - DREMPEL);          // som van een cel die helemaal wit is (4 rijen x 8 punten; elke tweede rij telt)
const EIGEN: u32 = 32767 / (2 * (255 - DREMPEL));     // licht van een woord (twee punten) op dezelfde schaal als de vervaagde cellen
const SCHAAL: u32 = (32767 << 8) / VOL;
/// Gauss, sigma 3,5 cellen (28 beeldpunten), som 32768
static KERN: [u32; TAPS] = [138, 276, 509, 865, 1355, 1957, 2604, 3193, 3609, 3756, 3609, 3193, 2604, 1957, 1355, 865, 509, 276, 138];

pub mod op {
    macro_rules! drie { ($n:ident, $a:ident, $b:ident, $pc:block) => {
        #[inline(always)]
        pub fn $n($a: u32, $b: u32) -> u32 {
            #[cfg(target_arch = "arm")]
            { let r: u32; unsafe { core::arch::asm!(concat!(stringify!($n), " {0}, {1}, {2}"), out(reg) r, in(reg) $a, in(reg) $b, options(pure, nomem, nostack, preserves_flags)); } r }
            #[cfg(not(target_arch = "arm"))]
            $pc
        }
    } }
    #[cfg(not(target_arch = "arm"))]
    fn per(a: u32, b: u32, f: impl Fn(u8, u8) -> u8) -> u32 { let (a, b) = (a.to_le_bytes(), b.to_le_bytes()); u32::from_le_bytes([f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2]), f(a[3], b[3])]) }
    drie!(uqadd8, a, b, { per(a, b, |x, y| x.saturating_add(y)) });
    drie!(uqsub8, a, b, { per(a, b, |x, y| x.saturating_sub(y)) });
    drie!(shadd8, a, b, { per(a, b, |x, y| ((x as i8 as i32 + y as i8 as i32) >> 1) as u8) });
    drie!(qadd8, a, b, { per(a, b, |x, y| (x as i8).saturating_add(y as i8) as u8) });
    drie!(usad8, a, b, { let (a, b) = (a.to_le_bytes(), b.to_le_bytes()); (0..4).map(|i| a[i].abs_diff(b[i]) as u32).sum() });
    drie!(smuad, a, b, { ((a as i16 as i32) * (b as i16 as i32)).wrapping_add((a >> 16) as i16 as i32 * (b >> 16) as i16 as i32) as u32 });
    #[inline(always)]
    pub fn uadd8(a: u32, b: u32) -> u32 {
        #[cfg(target_arch = "arm")]
        { let r: u32; unsafe { core::arch::asm!("uadd8 {0}, {1}, {2}", out(reg) r, in(reg) a, in(reg) b, options(pure, nomem, nostack)); } r }
        #[cfg(not(target_arch = "arm"))]
        per(a, b, |x, y| x.wrapping_add(y))
    }
    /// som van de vier bytes van a, opgeteld bij c
    #[inline(always)]
    pub fn som4(a: u32, c: u32) -> u32 {
        #[cfg(target_arch = "arm")]
        { let r: u32; unsafe { core::arch::asm!("usada8 {0}, {1}, {2}, {3}", out(reg) r, in(reg) a, in(reg) 0u32, in(reg) c, options(pure, nomem, nostack, preserves_flags)); } r }
        #[cfg(not(target_arch = "arm"))]
        { c + usad8(a, 0) }
    }
    /// uxtb16(a >> 8): byte 1 en byte 3 als twee halve woorden
    #[inline(always)]
    pub fn hoog16(a: u32) -> u32 { (a >> 8) & 0x00ff_00ff }
}
use op::*;

#[repr(C, align(64))]
pub struct Werk {
    pub w: u32,                    // breedte in beeldpunten, veelvoud van 16
    pub h: u32,
    pub halation: u32,             // 0 uit, 1 zwak, 2 sterk
    pub korrel: u32,
    pub zaad: u32,
    v_rij: i32,
    ruis_tot: i32,
    bron: u32,                     // er zit licht in de ring (rij van de laatste cel met licht + 1)
    halo: [[u32; 2]; 256],         // sterkte -> {erbij (Y Y 0 Cr), eraf (0 0 Cb 0)}
    sterkte: [u8; 256],            // helderheid -> korrel
    acc: [u32; CW],
    ring: [[u16; RB]; RING],
    vab: [u32; CW + 1],            // celrij erboven (laag) en eronder (hoog), samen in een woord
    lijn: [u32; CW + 2],
    leeg: [u8; RING],              // 1 = die ringrij is helemaal nul
    #[cfg(feature = "snelkorrel")] plat: [u16; CW + 20], // celrij met rand, voor vaag_snel
    ruis: [[u32; MAXB / 4 + 2]; 3], // rijen y-1, y, y+1, horizontaal al gefilterd
}
/// Met de hand geschreven lussen (korrel.s, SNEL_KORREL): precies dezelfde uitkomst als ruisrij en korrel_stuk hieronder. n: veelvoud van 4 en van 8.
#[cfg(feature = "snelkorrel")] extern "C" { fn ruis_snel(rij: *mut u32, n: usize, nu: u32, vorig: u32); fn korrel_snel(p: *mut u32, rijen: &[*const u32; 3], sterkte: *const u8, n: usize);
    fn masker_snel(rij: *const u32, acc: *mut u32, n: usize); fn lijn_snel(naar: *mut u32, vab: *const u32, n: usize, mf: u32); fn licht_snel(cellen: *const u32, n: usize) -> u32;
    fn vaag_snel(plat: *const u16, uit: *mut u16, n: usize, paren: *const u32); fn hoog_snel(paren: *const [u32; 3], eind: *const [u32; 3], vab: *mut u32, bytes: usize) -> u32; }
/// KERN per twee voor vaag_snel: 10 woorden een plaats opgeschoven (0, k0), (k1, k2) .. (k17, k18), dan 10 gewone (k0, k1) .. (k18, 0)
#[cfg(feature = "snelkorrel")] static KPAAR: [u32; 20] = { let mut p = [0; 20]; let mut i = 0; while i < 10 { p[i] = KERN[2 * i] << 16 | if i > 0 { KERN[2 * i - 1] } else { 0 }; p[10 + i] = KERN[2 * i] | if i < 9 { KERN[2 * i + 1] << 16 } else { 0 }; i += 1; } p };
/// Cellen per rij van de ring: met de snelle lussen even, zodat elke rij op een woord begint
pub const RB: usize = if cfg!(feature = "snelkorrel") { CW + 2 } else { CW + 1 };
pub const STUK: usize = 64;        // woorden per stuk in de werkbuffer

impl Werk {
    /// Zet alles klaar; w, h, halation, korrel en zaad zijn vooraf ingevuld. Onwaar = deze maat kunnen we niet.
    pub fn begin(&mut self) -> bool {
        if self.w as usize > MAXB || self.w < 64 || self.w % 16 != 0 || self.h < 64 || self.halation > 2 || self.korrel > 2 { return false; }
        self.v_rij = -2; self.ruis_tot = -2; self.bron = 0;
        let mut i = 0; while i < CW { self.acc[i] = 0; i += 1; }
        i = 0; while i < CW + 1 { self.vab[i] = 0; i += 1; }
        i = 0; while i < RING { self.leeg[i] = 1; i += 1; }
        // Halation: rood-oranje gloed erbij, per beeldpunt minder naarmate het al helder is. Doel in RGB op volle sterkte (x 256): zwak 100 34 4, sterk 190 62 8.
        let (r, g, b) = if self.halation == 1 { (100, 34, 4) } else { (190, 62, 8) };
        let (y, cb, cr) = ((77 * r + 150 * g + 29 * b) >> 8, (43 * r + 85 * g - 128 * b) >> 8, (128 * r - 107 * g - 21 * b) >> 8);
        let mut s = 0i32;
        while s < 256 {
            // kleine lampen geven na het vervagen weinig licht: 1 - (1 - s)^2 tilt de zwakke kant op
            let f = 65536 - (256 - s) * (256 - s); let v = |m: i32| ((m * (f >> 4) + 2048) >> 12) as u32;
            self.halo[s as usize & 255] = [v(y) * 0x101 | v(cr) << 24, v(cb) << 16];
            s += 1;
        }
        // Korrel: het sterkst in de middentonen; nooit meer dan er boven of onder over is, zodat een gewone optelling per byte volstaat.
        let top = if self.korrel == 1 { 34 } else { 72 };
        s = 0;
        while s < 256 {
            let rand = if s < 128 { s } else { 255 - s };
            let k = top * (90 + (s * (255 - s) * 166) / 16256) >> 8;
            let grens = if rand == 0 { 0 } else { 2 * rand - 1 };
            self.sterkte[s as usize & 255] = if k < grens { k } else { grens } as u8;
            s += 1;
        }
        true
    }

    /// Lichtbronnen van een stuk van een (even) rij optellen, vanaf woord q0; n = veelvoud van 4 woorden.
    #[inline(always)]
    pub fn masker(&mut self, buf: &[u32; STUK], q0: usize, n: usize) {
        let dr = DREMPEL * 0x101 | 0xffff_0000;
        unsafe {
            let mut a = self.acc.as_mut_ptr().add(q0 / 4); let mut p = buf.as_ptr(); let eind = p.add(n);
            while p < eind {
                let mut s = som4(uqsub8(*p, dr), *a);
                s = som4(uqsub8(*p.add(1), dr), s); s = som4(uqsub8(*p.add(2), dr), s); s = som4(uqsub8(*p.add(3), dr), s);
                *a = s; a = a.add(1); p = p.add(4);
            }
        }
    }
    /// Na rij y: is een celrij klaar, dan horizontaal vervagen naar de ring.
    pub fn masker_eind(&mut self, y: usize) {
        if y % D != D - 1 && y + 1 != self.h as usize { return; }
        let cw = self.w as usize / D; let n = (y / D) % RING;
        #[cfg(feature = "snelkorrel")] unsafe {
            let (a, p) = (self.acc.as_mut_ptr(), self.plat.as_mut_ptr().add(10)); let mut som = 0; let mut i = 0;
            while i < cw { let v = *a.add(i); som |= v; *a.add(i) = 0; let v = (v * SCHAAL) >> 8; *p.add(i) = if v > 32767 { 32767 } else { v as u16 }; i += 1; }
            self.leeg[n] = (som == 0) as u8;
            if som != 0 {
                i = 1; while i <= 10 { *p.sub(i) = *p; *p.add(cw - 1 + i) = *p.add(cw - 1); i += 1; }
                vaag_snel(self.plat.as_ptr(), self.ring[n].as_mut_ptr(), cw, KPAAR.as_ptr());
            }
        }
        #[cfg(not(feature = "snelkorrel"))] {
        let mut som = 0; let mut i = 0;
        // een onvolledige laatste celrij telt minder rijen (h is in de praktijk altijd een veelvoud van 8)
        while i < cw { let a = self.acc[i]; som |= a; self.acc[i] = { let v = (a * SCHAAL) >> 8; if v > 32767 { 32767 } else { v } }; i += 1; }
        self.leeg[n] = (som == 0) as u8;
        if som != 0 {
            i = 0;
            while i < cw {
                let mut s = 0u32; let mut k = 0;
                if i >= R && i + R < cw { while k < TAPS { s += unsafe { *self.acc.get_unchecked(i + k - R) * *KERN.get_unchecked(k) }; k += 1; } }
                else { while k < TAPS { let j = (i + k).saturating_sub(R); s += self.acc[if j < cw { j } else { cw - 1 }] * KERN[k]; k += 1; } }
                self.ring[n][i] = (s >> 15) as u16;
                i += 1;
            }
        }
        i = 0; while i < cw { self.acc[i] = 0; i += 1; } }
    }
    /// Celrij c vertikaal vervagen; schuift de vorige naar het lage halve woord van vab.
    fn vertikaal(&mut self, c: i32) -> u32 {
        let (cw, ch) = (self.w as usize / D, (self.h as usize).div_ceil(D) as i32);
        let mut som = 0u32; let mut rijen = [(0usize, 0u32); TAPS]; let mut n = 0; let mut k = 0;
        while k < TAPS {
            let j = c + k as i32 - R as i32; let j = if j < 0 { 0 } else if j >= ch { ch - 1 } else { j } as usize % RING;
            if self.leeg[j] == 0 { rijen[n] = (j, KERN[k]); n += 1; }
            k += 1;
        }
        #[cfg(feature = "snelkorrel")] unsafe {
            // twee rijen per keer; bij een oneven aantal telt de laatste met een lege buur (gewicht 0) mee
            let mut p = [[0u32; 3]; TAPS / 2 + 1]; let r = |j: usize| self.ring.as_ptr().add(j) as u32; k = 0;
            if n == 0 { n = 1; rijen[0] = (0, 0); }
            while k < n { let (j, q) = *rijen.get_unchecked(k); let (j2, q2) = if k + 1 < n { *rijen.get_unchecked(k + 1) } else { (j, 0) }; *p.get_unchecked_mut(k / 2) = [r(j), r(j2), q | q2 << 16]; k += 2; }
            som = hoog_snel(p.as_ptr(), p.as_ptr().add((n + 1) / 2), self.vab.as_mut_ptr(), 2 * cw);
        }
        #[cfg(not(feature = "snelkorrel"))] let mut i = 0;
        #[cfg(not(feature = "snelkorrel"))] while i < cw {
            let mut s = 0u32; k = 0;
            while k < n { let (j, q) = unsafe { *rijen.get_unchecked(k) }; s += unsafe { *self.ring.get_unchecked(j).get_unchecked(i) } as u32 * q; k += 1; }
            s >>= 15; som |= s;
            self.vab[i] = self.vab[i] >> 16 | s << 16;
            i += 1;
        }
        som
    }
    /// Halationlijn van rij y klaarzetten. Geeft waar als er iets te doen is.
    pub fn halo_rij(&mut self, y: usize) -> bool {
        if self.halation == 0 { return false; }
        // Celmidden c ligt op 8c + 3,5: tussen celrij c0 en c0 + 1 mengen.
        let (cw, ch) = (self.w as usize / D, (self.h as usize).div_ceil(D) as i32);
        let t = 2 * y as i32 - 7; let (c0, f) = (t >> 4, (t & 15) as u32);
        while self.v_rij < c0 + 1 {
            self.v_rij += 1; let c = self.v_rij;
            let som = self.vertikaal(if c < 0 { 0 } else if c >= ch { ch - 1 } else { c });
            self.bron = self.bron >> 16 | (if som > 63 { 1 } else { 0 }) << 16;
        }
        if self.bron == 0 { return false; }
        let mf = (16 - f) | f << 16;
        #[cfg(feature = "snelkorrel")] unsafe { lijn_snel(self.lijn.as_mut_ptr().add(1), self.vab.as_ptr(), cw, mf) }
        #[cfg(not(feature = "snelkorrel"))] let mut i = 0;
        #[cfg(not(feature = "snelkorrel"))] while i < cw { unsafe { *self.lijn.get_unchecked_mut(i + 1) = smuad(*self.vab.get_unchecked(i), mf) >> 4; } i += 1; }
        self.lijn[0] = self.lijn[1]; self.lijn[cw + 1] = self.lijn[cw];
        true
    }
    /// Raakt de gloed dit stuk?
    fn licht(&self, q0: usize, n: usize) -> bool {
        let mut i = (q0 + 2) / 4; let eind = (q0 + n + 1) / 4 + 1; let mut o = 0;
        #[cfg(feature = "snelkorrel")] unsafe { o = licht_snel(self.lijn.as_ptr().add(i), eind + 1 - i); i = eind + 1; }
        while i <= eind { o |= unsafe { *self.lijn.get_unchecked(i) }; i += 1; }
        o > 63
    }
    /// Halation op een stuk van n woorden vanaf woord q0 (veelvoud van STUK). 
    #[inline(always)]
    pub fn halo_stuk(&self, buf: &mut [u32; STUK], q0: usize, n: usize) {
        // interval i ligt tussen celmidden i-1 en i en beslaat de woorden 4i-2 .. 4i+1
        let mut q = 0; let dr = DREMPEL * 0x101 | 0xffff_0000;
        let mut i = (q0 + 2) / 4;
        while q < n {
            let eind = 4 * i + 2 - q0; let eind = if eind < n { eind } else { n };
            let (a, b) = unsafe { (*self.lijn.get_unchecked(i) as i32, *self.lijn.get_unchecked(i + 1) as i32) };
            if (a | b) > 63 {
                let j0 = (q0 + q + 2 - 4 * i) as i32; let stap = (b - a) >> 2; let mut h = a + ((b - a) >> 3) + j0 * stap;
                while q < eind {
                    unsafe {
                        let w = *buf.get_unchecked(q);
                        let ruimte = usad8(w & 0xffff, 0xffff);                              // (255 - Y0) + (255 - Y1)
                        // eigen licht eraf: een egaal licht vlak (lucht, papier) krijgt dus geen kleurzweem, enkel wat naast iets helderders ligt
                        let over = h - (som4(uqsub8(w, dr), 0) * EIGEN) as i32;
                        let s = (if over > 0 { over as u32 } else { 0 }).wrapping_mul(ruimte) >> 16;
                        let [p, m] = *self.halo.get_unchecked(s as usize & 255);
                        *buf.get_unchecked_mut(q) = uqsub8(uqadd8(w, p), m);
                    }
                    h += stap; q += 1;
                }
            }
            q = eind; i += 1;
        }
    }
    /// Ruisrijen y-1, y en y+1 klaarzetten. Ruisrij y hangt alleen van zaad en y af.
    pub fn korrel_rij(&mut self, y: usize) {
        while self.ruis_tot < y as i32 + 1 { self.ruis_tot += 1; let r = self.ruis_tot; self.ruisrij(r); }
    }
    fn ruisrij(&mut self, y: i32) {
        let mut s = (y as u32).wrapping_mul(0x9e37_79b1) ^ self.zaad.wrapping_mul(0x85eb_ca77);
        s ^= s >> 15; s = s.wrapping_mul(0x2c1b_3c6d); s = (s ^ s >> 13) | 1;
        let mut k = 0; while k < 4 { s ^= s << 13; s ^= s >> 17; s ^= s << 5; k += 1; }
        let n = self.w as usize / 4; let rij = &mut self.ruis[(y + 3) as usize % 3];
        #[cfg(feature = "snelkorrel")] { let voor = s; s ^= s << 13; s ^= s >> 17; s ^= s << 5; unsafe { ruis_snel(rij.as_mut_ptr(), n, s, voor) } return; }
        #[cfg(not(feature = "snelkorrel"))] {
        let mut vorig = s; s ^= s << 13; s ^= s >> 17; s ^= s << 5; let mut nu = s; let mut i = 0;
        while i < n {
            s ^= s << 13; s ^= s >> 17; s ^= s << 5; let na = s;
            // (links + 2 x midden + rechts) / 4 per byte
            unsafe { *rij.get_unchecked_mut(i) = shadd8(shadd8(nu << 8 | vorig >> 24, nu >> 8 | na << 24), nu); }
            vorig = nu; nu = na; i += 1;
        } }
    }
    /// Korrel op een stuk: enkel op de helderheid, twee woorden (vier beeldpunten) per keer.
    #[inline(always)]
    pub fn korrel_stuk(&self, y: usize, buf: &mut [u32; STUK], q0: usize, n: usize) {
        #[cfg(feature = "snelkorrel")] unsafe {
            let r = |i: usize| self.ruis.get_unchecked(i % 3).as_ptr().add(q0 / 2);
            korrel_snel(buf.as_mut_ptr(), &[r(y + 2), r(y), r(y + 1)], self.sterkte.as_ptr(), n)
        }
        #[cfg(not(feature = "snelkorrel"))] {
        let (mut o, mut m, mut u) = (self.ruis[(y + 2) % 3].as_ptr(), self.ruis[y % 3].as_ptr(), self.ruis[(y + 1) % 3].as_ptr());
        unsafe {
            o = o.add(q0 / 2); m = m.add(q0 / 2); u = u.add(q0 / 2);
            let mut p = buf.as_mut_ptr(); let eind = p.add(n);
            while p < eind {
                // + 1: heft het afronden naar beneden van de vier gemiddelden op
                let r = qadd8(shadd8(shadd8(*o, *u), *m), 0x0101_0101);
                o = o.add(1); m = m.add(1); u = u.add(1);
                let (w0, w1) = (*p, *p.add(1));
                let k = |w: u32| { let (a, b) = (*self.sterkte.get_unchecked((w & 255) as usize), *self.sterkte.get_unchecked((w >> 8 & 255) as usize)); (if a < b { a } else { b }) as u32 };
                let paar = |a: i32, b: i32| (a.wrapping_add(b << 16)) as u32;
                let d = |x: u32, k: u32| { let v = hoog16(x.wrapping_mul(k).wrapping_add(0x0080_0080)); (v | v >> 8) & 0xffff };
                let x0 = paar(r as i8 as i32, (r >> 8) as i8 as i32); let x1 = paar((r >> 16) as i8 as i32, (r as i32) >> 24);
                *p = uadd8(w0, d(x0, k(w0))); *p.add(1) = uadd8(w1, d(x1, k(w1)));
                p = p.add(2);
            }
        } }
    }
}

/// Het hele beeld, ter plaatse. `kopie(naar, van, n)` kopieert n woorden (veelvoud van 8); `stop(y)` wordt elke 8 rijen gevraagd: waar = ophouden.
/// Geeft het aantal afgewerkte rijen.
/// # Safety
/// `beeld` wijst naar h rijen van `stap` woorden, waarvan de eerste w/2 van ons zijn.
#[inline(never)]
pub unsafe fn beeld(e: &mut Werk, beeld: *mut u32, stap: usize, kopie: unsafe fn(*mut u32, *const u32, usize), mut stop: impl FnMut(usize) -> bool) -> usize {
    let (h, n) = (e.h as usize, e.w as usize / 2);
    let mut buf = [0u32; STUK]; let mut m = 0; let mut y = 0;
    while y < h {
        if y % 8 == 0 && stop(y) { return y; }
        if e.halation != 0 {
            while m < h && m < y + VOORUIT {
                if m % 2 == 0 {
                    let rij = beeld.add(m * stap) as *const u32; let mut q = 0;
                    while q < n { let l = if n - q < STUK { n - q } else { STUK }; kopie(buf.as_mut_ptr(), rij.add(q), l); e.masker(&buf, q, l); q += l; }
                }
                e.masker_eind(m); m += 1;
            }
        }
        let halo = e.halo_rij(y); let korrel = e.korrel != 0; if korrel { e.korrel_rij(y); }
        if halo || korrel {
            let rij = beeld.add(y * stap); let mut q = 0;
            while q < n {
                let l = if n - q < STUK { n - q } else { STUK };
                if korrel || e.licht(q, l) {
                    kopie(buf.as_mut_ptr(), rij.add(q), l);
                    if halo { e.halo_stuk(&mut buf, q, l); }
                    if korrel { e.korrel_stuk(y, &mut buf, q, l); }
                    kopie(rij.add(q), buf.as_ptr(), l);
                }
                q += l;
            }
        }
        y += 1;
    }
    h
}
#[cfg(feature = "twee")]
include!("twee.rs");
