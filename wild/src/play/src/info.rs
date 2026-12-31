//! De losse gegevens: beeldmaat, ISO, tijd, diafragma, flits, film, witbalans, belichting, DR.
use crate::{camera::*, Rij, cijfers, I};
const DUBBEL: *const u8 = b":\0".as_ptr();

static ISO: [(u16, u16); 23] = [(100, 0x4c9), (125, 0x4ce), (160, 0x4d3), (200, 0x4d6), (250, 0x4da), (320, 0x4e0), (400, 0x4e4), (500, 0x4e8), (640, 0x4ee), (800, 0x4f2), (1000, 0x4cb), (1250, 0x4cf),
    (1600, 0x4d4), (2000, 0x4d8), (2500, 0x4dc), (3200, 0x4e2), (4000, 0x4e6), (5000, 0x4ea), (6400, 0x4f0), (8000, 0x4f4), (10000, 0x4cd), (12800, 0x4d1), (25600, 0x4de)];
/// 1 = infoscherm (links), 0 = over de foto, 2 = enkel als er een pictogram voor is
pub unsafe fn iso_(p: u32) {
    let v = iso() as i32; let (mut x, mut y) = (2, 6);
    if p != 1 {
        if b764() & 1 == 0 || zoeker() == 1 { return; }
        y = 0x13; x = 0x20;
        if exif() != 0 {
            if let Some(q) = ISO.iter().find(|q| q.0 as i32 == v) { let t = I | q.1 as u32; let b = breedte_van(t); stijl(2); teken(0x20 - b, 0x13, t); teken(0x1e - b, 0x13, I | 0x4c8); return; }
        } else if p == 0 { y = 4; } else if p == 2 { return; }
    }
    if v > 25600 { return; }
    if p == 0 { x = if v < 10 { 0x1b } else { 0x1c - cijfers(v) as u32 }; }
    tekst(x, y, b"ISO \0".as_ptr()); Rij::new().g(v).op(x + 4, y);
}

/// rij van de tabel met beeldmaten: breedte, hoogte, dan vijf woorden
unsafe fn maat() -> Option<u32> {
    let (b, h) = (breedte() as u16, hoogte() as u16); let mut a = 0x1429af8u32;
    loop {
        let w = r32(a); if w & 0x8000 != 0 { return None; } let (p, q) = (w as u16, (w >> 16) as u16);
        if (p == b && q == h) || (p == h && q == b) { return Some(a); } a += 24;
    }
}
unsafe fn kwaliteit(x: u32) { match b760() { 1 => tekst(x, 0, b"F\0".as_ptr()), 2 => tekst(x, 0, b"N\0".as_ptr()), _ => {} } }
/// breedte x hoogte in cijfers
unsafe fn maat_getal(p: u32, x: u32, y: u32) {
    let (b, h) = (breedte() as i32, hoogte() as i32); let (m, n) = (cijfers(b), cijfers(h));
    let (xb, xh) = if p == 0 { ((0x1f - n - m) as u32, (0x20 - n) as u32) } else { (x, (x as i32 + m + 1) as u32) };
    if p == 0 { if n != -1 { Rij::new().g(h).op(xh, y); } if m != -1 { Rij::new().g(b).op(xb, y); } } else { if m != -1 { Rij::new().g(b).op(xb, y); } if n != -1 { Rij::new().g(h).op(xh, y); } }
    teken(xh - 1, y, I | 0x5f2);
}
pub unsafe fn beeldmaat(p: u32) {
    if p == 0 && zoeker() == 1 { return; }
    let (mut x, y, k) = if p == 0 { (0x19u32, 6, 4) } else { (2, 4, 0) }; const RAW: u32 = I | 0x712;
    if exif() != 0 {
        if b744() == 1 { teken(x + k, y, I | if b75c() == 2 { 0x6ff } else { 0x700 }); return; }
        match soort() {
            7 | 8 => { teken(x + k, y, RAW); return; }
            0..=3 => { if let Some(t) = maat() {
                    if p == 0 { x += r32(t + 20); } teken(x, y, r32(t + 4)); teken(x + 3, y, r32(t + 12)); if r32(t + 16) != 0 { kwaliteit(x + 6); } return;
                } }
            9..=12 => { let t = maat();
                if p == 0 { teken(x + 1, y, RAW); x += 4; if let Some(t) = t { teken(x, y, r32(t + 8)); if r32(t + 16) != 0 { kwaliteit(x + 2); } return; } }
                else {
                    if let Some(t) = t { x += r32(t + 20); teken(x, y, RAW); teken(x + 3, y, r32(t + 8)); teken(x + 5, y, r32(t + 12)); if r32(t + 16) != 0 { kwaliteit(x + 8); } return; }
                    teken(x, y, RAW); x += 5;
                } }
            _ => return,
        }
    }
    if b760() == 5 { teken(x + k, y, RAW); } else { maat_getal(p, x, y); }
}
pub unsafe fn filmmaat(p: u32) {
    if zoeker() == 1 { return; }
    let (x, mut y) = if p == 0 { (0x1d, 6) } else { (2, 4) }; if b764() & 1 == 0 { y += 2; }
    if exif() != 0 {
        let t = match (b784(), b75c()) { (0, 4) => 0x711, (0, 5) => 0x710, (0, 1) => 0x824, (1, 1..=3) => 0x3a2, _ => 0 };
        if t != 0 { teken(x, y, I | t); return; }
    }
    maat_getal(p, x, y);
}

unsafe fn diafragma() -> Rij {
    let f = f10() as i32; let (q, d) = (f / 10, f % 10); let mut r = Rij::new();
    if f == -0x8000 || !((d < 1 && q <= 999) || (d > 0 && q < 10)) { r.s(b"---"); return r; }
    r.c(b'F').g(q).kort(4); if d < 1 { r.kort(3); } else { r.c(b'.').g(d).kort(5); } r
}
unsafe fn sluitertijd() -> Rij {
    let (t, n) = (tijd_t(), tijd_n()); let mut r = Rij::new(); let (sec, a, mut d);
    if t != !0 && n != !0 && n != 0 {
        if n == 10 { sec = true; a = t / 10; d = t % 10; } else if t == 10 { sec = false; a = n / 10; d = n % 10; }
        else { sec = t >= n; let (g, k) = if sec { (t, n) } else { (n, t) }; if k == 0 { a = 0; d = 0; } else { a = g / k; d = (g % k) * 10 / k; } }
        while d > 9 { d /= 10; }
    } else {
        let v = b796() as i32; if v == -0x8000 { r.s(b"----"); return r; }
        let w = if v < -50 { -100 << (-((v - 5) / 10) & 0xff) } else if v <= 160 { r32(0x146de70 + 4 * (v + 50) as u32) as i32 } else { 6500000 };
        sec = w < 0; let w = w.unsigned_abs(); a = w / 100; d = w % 100 / 10;
    }
    if !sec { r.s(b"1/"); } r.g(a as i32); if d > 0 { r.c(b'.').g(d as i32); } if sec { r.c(b'"'); } r.kort(7); r
}
pub unsafe fn tijd_diafragma(p: u32) {
    let t = sluitertijd(); let (x, y, f) = if p == 1 { (2, 8, 10) } else { (0xd - t.len(), if af654() == 1 || af738() == 1 { 0x11 } else { 0x13 }, 0xe) };
    t.op(x, y); diafragma().op(f, y);
}
unsafe fn punt(y: u32) { pen_x(5); pen_y(y); tekst_pen(DUBBEL); }
pub unsafe fn flits_() { teken(2, 0xc, I | 0x490); punt(0xc); teken(6, 0xc, if r8(d5984() + 0x14a) & 1 == 0 { 0x208 } else { 0x207 }); }
/// tekening van de filmsimulatie; de nieuwe films van 4.6 komen uit hun eigen lijst
pub unsafe fn film_() {
    teken(2, 10, I | 0x35a); punt(10);
    let t = match (film(), kleur()) { (0, _) => 0x367, (3, _) => 0x363, (5, _) => 0x368, (6, _) => 0x365, (7, _) => 0x364, (-1, 6) => 0x32e, (-1, 7) => 0x330, (-1, 8) => 0x331, (-1, 9) => 0x32f, (-1, 10) => 0x366, (8, _) => { teken(6, 10, 0x4bf); 0 }
        (f, _) => { if f > 8 { let t = film_vraag(f + 1, 1); if t != 0 { teken(6, 10, t); } } 0 } };
    if t != 0 { teken(6, 10, I | t); }
}
static WB: [u16; 16] = [0, 0x393, 0x48f, 0x47d, 0x47e, 0x47f, 0, 0, 0x391, 0x839, 0x834, 0x835, 0, 0, 0, 0x837];
/// belichtingscorrectie in honderdsten: derde stops, naar boven en naar beneden
static BEL: [(u16, u16); 9] = [(0x71e, 0x57e), (0x722, 0x582), (0x71b, 0x57b), (0x71c, 0x57c), (0x71d, 0x57d), (0x71f, 0x57f), (0x720, 0x580), (0x721, 0x581), (0x723, 0x583)];
pub unsafe fn witbalans(p: u32) {
    let (mut x, mut y) = (0x1d, 0xc);
    if p == 1 { teken(2, 0xe, I | 0x836); pen_x(5); tekst_pen(DUBBEL); x = 6; y = 0xe; } else if zoeker() == 1 { return; }
    let t = match wb() { 0 => { if p != 1 { return; } 0x23e } v => match WB.get(v as usize) { Some(&t) if t != 0 => I | t as u32, _ => return } }; teken(x, y, t);
}
pub unsafe fn belichting(p: u32) {
    let (x, mut y) = if p == 1 { (2, 0x10) } else { (0x13, 0x13) }; if af64c() == 1 || af654() == 1 || af738() == 1 { y -= 2; }
    let v = bel(); if v == 0 && p == 0 { return; }
    let a = v.unsigned_abs(); let i = (a * 3 + 50) / 100; let precies = i > 0 && i <= 9 && (a == i * 100 / 3 || a == (i * 100 + 1) / 3);
    let t = if v == 0 { I | 0x725 } else if precies { let q = BEL[i as usize - 1]; I | if v > 0 { q.0 } else { q.1 } as u32 } else { 0 };
    if p == 1 { teken(x, y, I | 0x7bb); tekst(x + 3, y, DUBBEL); teken(x + 4, y, t); } else if t != 0 { teken_groot(x, y, 2, 2, I | 0x7bb); teken(x + 2, y, t); }
}
pub unsafe fn dr_(p: u32) {
    if zoeker() == 1 { return; } let t = match dr() { 100 => 0x31c, 200 => 0x31e, 400 => 0x31f, 800 => 0x320, _ => return }; let (x, y) = if p == 1 { (2, 2) } else { (0x1c, 8) }; teken(x, y, I | t);
}
pub unsafe fn stabilisatie() { if zoeker() == 1 || b828() > 2 { return; } let t = r32(0x146dd54 + 4 * b828()); if t != 0 { teken(0x1d, 10, t); } }

/// Histogram op het infoscherm: 256 klassen, op hoogte gebracht en als kolommen in de bitmap van 260 x 96 van Fujifilm (nummer 0xfd000000).
pub unsafe fn histogram() {
    if zoeker() == 1 || af800() == 1 || af7f8() == 1 || af808() == 1 { return; }
    let l = laag_nu(); let b = r32(d5984() + 0x1e4); let (mut top, mut som) = (0u32, 0u32);
    for i in 0..256 { let v = r32(b + 4 * i); if v > top { top = v; } som = som.wrapping_add(v); }
    let deel = if som < 0x40 { 0 } else { top.min(som >> 6) };
    let m = r32(0x142c9f8); let k = |n: u32| { let a = 0x79ff6c + 3 * n; (r8(a) as u32) << 16 | (r8(a + 1) as u32) << 8 | r8(a + 2) as u32 }; let (donker, wit) = (k(0x1b) | 0xcc00_0000, k(7) | 0xff00_0000);
    let mut p = m; while p < m + 260 * 96 * 4 { w32(p, donker); w32(p + 4, donker); w32(p + 8, donker); w32(p + 12, donker); p += 16; }
    for i in 0..256 {
        let mut h = r32(b + 4 * i); if deel != 0 { h = h.min(deel) * 0x58 / deel; }
        let h = h & 0xff; let mut r = 0x5b; while r >= 4 && r + h >= 96 { w32(m + 4 * (260 * r + i + 2), wit); r -= 1; }
    }
    laag(0x11); rand_uit(); teken(0x10, 0xe, 0xfd00_0000); rand_aan(); laag(l);
}
