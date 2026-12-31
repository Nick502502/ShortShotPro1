//! Voetregels, en waarden die als getal of naam op een rij komen.
use crate::{*, tabel::beelden_over};
/// korte tekst in gewone letters
pub struct Tekst { b: [u8; 24], n: usize }
impl Tekst {
    pub fn nieuw() -> Tekst { Tekst { b: [0; 24], n: 0 } }
    pub fn t(&mut self, s: &[u8]) { for c in s { if self.n < 23 { unsafe { *self.b.get_unchecked_mut(self.n) = *c; } self.n += 1; } } }
    /// rechts aangevuld met spaties tot w tekens
    pub fn getal(&mut self, n: u32, w: usize) {
        let mut d = [b' '; 8]; let mut i = 8; let mut n = n; loop { i -= 1; unsafe { *d.get_unchecked_mut(i) = b'0' + (n % 10) as u8; } n /= 10; if n == 0 || i == 0 { break; } }
        self.t(unsafe { d.get_unchecked(8 - w.min(8)..) })
    }
    pub unsafe fn uit(&mut self, a: u32, max: usize) { for i in 0..max { let c = r8(a + i as u32); if c == 0 { break; } self.t(&[c as u8]); } }
    pub fn len(&self) -> i32 { self.n as i32 }
    pub unsafe fn cel(&self, x: i32, y: i32) { fw!(0x145_5aec; i32, i32, *const u8 => ())(x, y, self.b.as_ptr()) }
    /// eindigt op kolom 30
    unsafe fn rechts(&self, y: i32) { self.cel(0x1e - self.len(), y) }
}
/// beeldmaat in punten: (breedte, hoogte, miljoen punten) per verhouding (3:2, 16:9, 1:1) en grootte (-, L, M, S)
static MAAT: [[(u16, u16, u8); 4]; 3] = [[(0, 0, 16), (4896, 3264, 16), (4896, 2760, 14), (3264, 3264, 11)], [(0, 0, 8), (3456, 2304, 8), (3456, 1944, 7), (2304, 2304, 5)], [(0, 0, 4), (2496, 1664, 4), (2496, 1408, 4), (1664, 1664, 3)]];
pub unsafe fn beeldmaat(nr: u32, p: u32) {
    vlak(1, 0x13, 0x20, 0x14, 0xd, 17, 0xcc); kleur(94);
    let (g, v) = (r32(0x128_b604), r32(0x128_b610));
    let eigen = fw!(0x1_c2a4; => u64)(); let (wh, m) = (eigen as u32, (eigen >> 32) as u32);          // 4:3 en XPan (bv/src/menu.rs, menu_maat)
    let (w, h, m) = if wh != 0 { (wh >> 16, wh & 0xffff, m) } else if g < 3 && v < 4 { let q = MAAT.get_unchecked(g as usize).get_unchecked(v as usize); (q.0 as u32, q.1 as u32, q.2 as u32) } else { (0, 0, 0) };
    if w != 0 && h != 0 && m != 0 {
        if p < 3 && (nr == 0x3d || nr == 8) { cel(3, 0x13, 0x38e); } else {
            let mut t = Tekst::nieuw(); t.getal(w, 4); t.cel(3, 0x13); cel(7, 0x13, ICN | 0x5f2); let mut t = Tekst::nieuw(); t.getal(h, 4); t.t(b"("); t.getal(m, 2); t.t(b"M)"); t.cel(8, 0x13);
        }
    }
    if r32(0x128_b45c) != 3 { let n = beelden_over(p, nr); let mut t = Tekst::nieuw(); t.getal(n, 5); t.cel(0x15, 0x13); cel(0x1b, 0x13, if n < 2 { 0x38c } else { 0x38d }); }
}
pub unsafe fn filmmaat(p: u32) {
    let f = |i: u32| r32(0x142_b520 + p * 12 + 4 * i); let (w, h) = (f(0), f(1)); vlak(1, 0x13, 0x20, 0x14, 0x11, 7, 0xcc); kleur(thema(5)); achter(false);
    if w != 0 && h != 0 && f(2) != 0 {
        let c = |n: u32| if n < 100 { 2 } else if n < 1000 { 3 } else { 4 }; let (a, b) = (c(w), c(h));
        let mut t = Tekst::nieuw(); t.getal(w, a); t.cel(2, 0x13); cel(a as i32 + 2, 0x13, ICN | 0x5f2); let mut t = Tekst::nieuw(); t.getal(h, b); t.cel(a as i32 + 3, 0x13);
        cel_basis((a + b) as i32 + 5, 0x13, match p { 0 => 0x39e, 1 => 0x3a3, _ => 0 });
    }
    if r32(0x128_b45c) != 3 {
        let s = match p { 0 => 0xb8, 1 => 0xac, 2 => 0xb0, 3 => 0xbc, 4 => 0xc0, 5 => 0xc4, _ => 0 }; let s = if s == 0 { 0 } else { r32(r32(0x9d_597c) + s) };
        let mut t = Tekst::nieuw(); if s < 60 { t.t(b"    "); } else { t.getal(s / 60, 3); t.t(b"m"); } t.getal(s % 60, 2); t.t(b"s"); t.cel(0x19, 0x13);
    }
    achter(true);
}
/// Fn-keuze met de drie knoppen: rechts wat er nu op staat
pub unsafe fn knoppen(dit: bool, x: i32, p: u32, y: i32, w: u32) {
    let k = r8(0x128_b571); let focus = match p { 0 => k >> 4 == 3, 1 => k & 15 == 4, 2 => r32(0x3_a624) == 16, _ => false };          // FOCUS CHECK (module focus)
    let n = match p { 0 => functie(k >> 4), 1 => match k & 15 { 0 => 13, 15 => 14, k => functie(k - 1) }, 2 if !focus => fw!(0x3_8e94; => u32)(), _ => 0 };          // 2 = MACRO, van ons
    if dit { kleur(100); regel(0x20, 0x20, y, 0, ICN | 0x5a1); }
    achter(false); kleur(if dit { 7 } else { 0x68 }); regel(x + 1, 0x20, y, 0, w); if dit { kleur(0x67); }
    fw!(0x143_324c; i32, i32, i32, i32, u32, u32, u32 => ())(x + 13, x + 15, y, y + 1, 0, 2, if focus { 0x39d } else { r32(0x142_a720 + 4 * n) }); achter(true);
}
fn functie(k: u32) -> u32 { match k { 0 => 0, 1 => 1, 2 => 2, 3 => 0, 15 => 14, _ => k - 1 } }
/// Balk onder een lijst met wat een stand oplegt (ISO, beeldmaat, DR). Ook de DRIVE-strook (soort 0x26) vraagt ernaar.
#[no_mangle] #[link_section = ".text.in"]
pub unsafe extern "C" fn voet_opgelegd(t: u32, nr: u32) {
    let (iso, maat, dr) = match (t, nr) { (2, 10) | (0, 0x40) | (0x26, 0x21 | 0x22 | 0x24) => (r32(0x128_b1b0) == 1, r32(0x128_b170) == 1, r32(0x128_b220) == 1), _ => (false, false, false) };
    let af = t == 0 && (nr == 0x43 || nr == 0x11) && r32(0x128_b378) == 1; if !(iso || maat || dr || af) { return; }
    laag(0x11); vlak(1, 0x13, 0x20, 0x14, 0x11, 17, 0xe0); laag(0xf); let mut x = 3;
    let mut stuk = |ja: bool, i: u32| if ja && i != 0 {
        const WAARSCHUWING: u32 = ICN | 0x7b7; kleur(7); cel(x, 0x13, WAARSCHUWING); achter(false); stijl(0x27, 0xff, 0, 0x99); let b = breedte(WAARSCHUWING); cel(x + b, 0x13, i); achter(true); x += b + breedte(i) + 3;
    };
    let i = r32(0x128_b614).wrapping_sub(1); stuk(iso, if i < 0x1a { r32(0x148_3a68 + 4 * i) } else { 0 });
    stuk(maat, match r32(0x128_b604) { 1 => ICN | 0x70a, 0 => if r32(0x128_b5d8) == 1 || r8(0x128_b38a) == 1 { ICN | 0x702 } else { ICN | 0x706 }, 2 => ICN | 0x714, _ => 0 });
    let i = r32(0x128_b650); stuk(dr, if i < 5 { r32(0x148_378c + 4 * i) } else { 0 }); stuk(af, ICN | 0x334);
}
/// brandpunt van de adapter, kleurtemperatuur, auteur, deel van het flitsvermogen
pub unsafe fn als_getal(t: u32, stand: u32, dit: bool, nr: u32, y: i32) {
    let i = r32(0x9d_5988); let mut s = Tekst::nieuw(); let slot = || i + r32(r32(0x9d_5978) + 0x5b24) * 7;
    match (t, nr) {
        (0, 0x19) => {
            let k = r8(i + 0x1c) >> 5; let mm = match k { 0 => 21, 1 => 24, 2 => 28, 3 => 35, 4 => r16(i + 0x12), 5 => r16(i + 0x14), _ => 0 };
            let klein = stand == 2 && !dit; s.getal(mm, if klein { if mm < 100 { 2 } else { 3 } } else { 3 }); s.t(b"mm"); s.cel(if klein { 9 } else { 0x1b }, y);
        }
        (0xc, 1) => { s.t(match r32(0x128_b698) { 0 => b"3", 1 => b"4", 4 => b"8", 5 => b"12", 6 => b"16", 7 => b"32", _ => b"" }); s.rechts(0xb); }
        (0x15, 4) if r8(slot() + 0xeb) & 15 == 8 => { let k = r8(slot() + 0xe8) & 31; s.uit(r32(0x142_8ef8 + 4 * k), if k == 0 { 6 } else { 5 }); s.rechts(0xd); }
        (0x28, 0) => { s.uit(i + 0xa0, 4); s.rechts(y); } (0x28, 1) => { s.uit(i + 0xa5, 3); s.rechts(y); }
        _ => {}
    }
}
