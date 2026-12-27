use core::ptr::{addr_of, addr_of_mut, copy_nonoverlapping, read_volatile, write_volatile};

/// Registers van de onderbroken functie, zoals de stub ze op de stack zet. De stub zet ze ook weer terug: wijzigen mag.
#[repr(C)]
pub struct Frame { r4: u32, cpsr: u32, r0: u32, r1: u32, r2: u32, r3: u32, r12: u32, lr: u32 }

const HAKEN: usize = 19 //@k3uit
const HAKEN: usize = 21 //@k3
;                           // zelfde aantal als in patch.json
const ACTIEF: u32 = 1;
const FOUT: u32 = 2;
/// Statusblok vooraan in het blob, leesbaar voor proeven.
#[repr(C, align(64))]
pub struct Status {
    magic: [u8; 4], versie: u32,
    stand: u32,        // 0 onbekend, 1 actief, 2 afgekeurd (alles blijft stock)
    reden: u32,        // 1 kop, 2 controlegetal, 3 kleurtabel
    icoonfont: u32,    // 0 nog niet, 1 aangepast, 2 onverwachte inhoud
    hoofdfont: u32,    // 0 nog niet, 1 dun, 2 stock (taal), 3 stock (onverwacht font)
    bank: u32,         // 0 onbekend, 1 bekend (zinskapitalen aan), 2 niet
    taal: u32,
    n_icoon: u32, n_afwijk: u32, n_beeld: u32, n_tekst: u32, n_lang: u32, n_groot: u32, vrij: [u32; 2],
}
#[no_mangle]
#[link_section = ".mod_status"]
pub static mut MOD_STATUS: Status = Status { magic: *b"XPUI", versie: 1, stand: 0, reden: 0, icoonfont: 0, hoofdfont: 0, bank: 0, taal: 0,
    n_icoon: 0, n_afwijk: 0, n_beeld: 0, n_tekst: 0, n_lang: 0, n_groot: 0, vrij: [0; 2] };
macro_rules! st { ($v:ident) => { read_volatile(addr_of!(MOD_STATUS.$v)) }; ($v:ident = $w:expr) => { write_volatile(addr_of_mut!(MOD_STATUS.$v), $w) } }

extern "C" { static DATA_BASIS: u8; }
#[inline(always)] unsafe fn d() -> u32 { addr_of!(DATA_BASIS) as u32 }
#[inline(always)] unsafe fn r32(a: u32) -> u32 { read_volatile(a as *const u32) }
#[inline(always)] unsafe fn w32(a: u32, v: u32) { write_volatile(a as *mut u32, v) }
#[inline(always)] unsafe fn r16(a: u32) -> u32 { read_volatile(a as *const u16) as u32 }
#[inline(always)] unsafe fn r8(a: u32) -> u32 { read_volatile(a as *const u8) as u32 }
#[inline(always)] unsafe fn veld(o: u32) -> u32 { r32(d() + o) }

static NIB: [u32; 16] = [0, 0x1db71064, 0x3b6e20c8, 0x26d930ac, 0x76dc4190, 0x6b6b51f4, 0x4db26158, 0x5005713c,
    0xedb88320, 0xf00f9344, 0xd6d6a3e8, 0xcb61b38c, 0x9b64c2b0, 0x86d3d2d4, 0xa00ae278, 0xbdbdf21c];
#[inline(never)]
unsafe fn crc(a: u32, n: u32) -> u32 {
    if SNEL_SOM { let c = woorden(a, n >> 2, false); let mut p = a + (n & !3); let mut c = c; while p < a + n { c = stap(c ^ r8(p)); p += 1; } return !c; }
    let mut c = !0u32; let mut p = a; let t = addr_of!(NIB) as u32;
    while p < a + n { c ^= r8(p); c = r32(t + (c & 15) * 4) ^ (c >> 4); c = r32(t + (c & 15) * 4) ^ (c >> 4); p += 1; }
    !c
}

/// Controlegetal van de taalbank waarbij elke verwijzing binnen de bank als nul telt: een kaart mag een teksttitel naar een eigen tekst achteraan
/// de bank laten wijzen (CLASSIC CHROME), de teksten van Fujifilm zelf moeten precies de bekende zijn.
unsafe fn crc_bank(n: u32) -> u32 {
    if SNEL_SOM { return !woorden(BANK, n + 3 >> 2, true); }
    let mut c = !0u32; let mut p = BANK; let t = addr_of!(NIB) as u32;
    while p < BANK + n { let v = r32(p); c ^= if v >= BANK && v < BANKEIND { 0 } else { v }; for _ in 0..8 { c = r32(t + (c & 15) * 4) ^ (c >> 4); } p += 4; }
    !c
}

/// SNEL_SOM: de tabel van 256 woorden waarmee de starter dit bestand zelf keurde (STAND.tab, keten/starter); ze staat er dus altijd voor wij hier komen.
#[inline(always)] unsafe fn stap(c: u32) -> u32 { r32(r32(0x3f034) + (c & 255) * 4) ^ (c >> 8) }
#[inline(never)]
unsafe fn woorden(a: u32, n: u32, bank: bool) -> u32 {
    let t = r32(0x3f034); let mut c = !0u32;
    for i in 0..n { let v = r32(a + 4 * i); c ^= if bank && v >= BANK && v < BANKEIND { 0 } else { v }; for _ in 0..4 { c = r32(t + (c & 255) * 4) ^ (c >> 8); } }
    c
}
/// SNEL_SOM: optelsom van het gegevensblok, moet 0 zijn (K_SOM in py/bouwdata.py). De starter keurde het hele bestand net nog met het controlegetal; dit toont of er sindsdien iets overschreven is.
#[inline(never)]
unsafe fn optelsom(a: u32, n: u32) -> u32 {
    let mut s = 0u32; let mut p = a; let e = a + (n & !31);
    while p < e { core::arch::asm!("ldm {p}!, {{r0, r1, r2, r3}}", "add {s}, {s}, r0", "add {s}, {s}, r1", "add {s}, {s}, r2", "add {s}, {s}, r3", "ldm {p}!, {{r0, r1, r2, r3}}", "add {s}, {s}, r0", "add {s}, {s}, r1", "add {s}, {s}, r2", "add {s}, {s}, r3",
        p = inout(reg) p, s = inout(reg) s, out("r0") _, out("r1") _, out("r2") _, out("r3") _, options(nostack, readonly)); }
    while p < a + n { s = s.wrapping_add(r32(p)); p += 4; }
    s
}

// --- kop van het gegevensblok (zie py/bouwdata.py) ---
const K_LEN: u32 = 8; const K_CRC: u32 = 12; const K_BASIS: u32 = 16; const K_FONT: u32 = 20; const K_FONTLEN: u32 = 24;
const K_ICN: u32 = 28; const K_ICKEY: u32 = 32; const K_ICTAB: u32 = 36; const K_GLN: u32 = 40; const K_GLTAB: u32 = 44;
const K_VORM: u32 = 48; const K_WN: u32 = 52; const K_WKEY: u32 = 56; const K_WSTR: u32 = 60; const K_DUN: u32 = 64;
const K_ZIN: u32 = 72; const K_KLN: u32 = 76; const K_KLTAB: u32 = 80; const K_STCRC: u32 = 84; const K_STLEN: u32 = 88;
const K_HOUD: u32 = 92; const K_HOUDN: u32 = 96; const K_LRN: u32 = 100; const K_LRTAB: u32 = 104; const K_MAX: u32 = 108;

const KLEUR: u32 = 0x79ff6c;          // RGB-tabel van de firmware
const FD_LATIN: u32 = 0x148e920;      // fontbeschrijving FONT_LATIN: +8 adres, +12 lengte
const FD_LIJST: u32 = 0x136eefc;      // fontbeschrijvingen; +0x70 = beheerblok van de fontengine
const ST_FONT: u32 = 0x5b0000; const ST_FONTLEN: u32 = 0x30806;
const FD_SOORT: u32 = 0x136ddcc;      // fontsoort waarvoor nu een handvat bestaat
const TAAL: u32 = 0x9d6738;
const ICOON: u32 = 0x510000; const ICDATA: u32 = 0x54dced; const ICTAB: u32 = 0x510051; const ICVRIJ: u32 = 0x592000; const ICEIND: u32 = 0x5b0000;
const HUDFILM: u32 = 0x1467668 + 4 * 6;
const BANK: u32 = 0x4f0000; const BANKEIND: u32 = 0x510000;

/// Eenmalige keuring van het gegevensblok; daarna alleen nog een vlag. Bij elke fout blijft alles stock.
#[inline(never)]
unsafe fn actief() -> bool {
    let s = st!(stand);
    if s == ACTIEF { return true; }
    if s == FOUT { return false; }
    let r = keur();
    st!(reden = r);
    st!(stand = if r == 0 { ACTIEF } else { FOUT });
    r == 0
}
unsafe fn keur() -> u32 {
    let n = veld(K_LEN);
    if veld(0) != 0x3149_5558 || veld(4) != 1 || veld(K_BASIS) != d() || n < 256 || n > veld(K_MAX) || n > 0x19_0000 { return 1; }
    if SNEL_SOM { if n & 3 != 0 || optelsom(d() + 16, n - 16) != 0 { return 2; } } else if crc(d() + 16, n - 16) != veld(K_CRC) { return 2; }
    let t = d() + veld(K_KLTAB); let k = veld(K_KLN);
    for i in 0..k { let e = t + i * 8; let p = KLEUR + r8(e) * 3; for j in 0..3 { let v = r8(p + j); if v != r8(e + 1 + j) && v != r8(e + 4 + j) { return 3; } } }
    for i in 0..k { let e = t + i * 8; let p = KLEUR + r8(e) * 3; for j in 0..3 { write_volatile((p + j) as *mut u8, r8(e + 4 + j) as u8); } }
    0
}
unsafe fn dun(taal: u32) -> bool { taal < 35 && veld(K_DUN + (taal >> 5) * 4) >> (taal & 31) & 1 != 0 }

/// zoekt een 16-bits sleutel in een oplopende lijst
unsafe fn zoek(lijst: u32, n: u32, k: u32) -> Option<u32> {
    let (mut a, mut b) = (0, n);
    while a < b { let m = (a + b) / 2; let v = r16(lijst + 2 * m); if v == k { return Some(m); } if v < k { a = m + 1 } else { b = m } }
    None
}

static mut GEZOCHT: [u32; 64] = [0; 64];          // SNEL_KLEIN: nummer en soort scherm << 16 | plaats + 1 (0xffff = staat niet in de lijst, 0 = leeg)
#[inline(never)]
unsafe fn soortzoek(n: u32, soort: u32) -> Option<u32> {
    let (t, m) = (d() + veld(K_ICKEY), veld(K_ICN));
    if soort == 3 { if let Some(i) = zoek(t, m, n | 0xc000) { return Some(i); } }
    if soort & 1 != 0 { if let Some(i) = zoek(t, m, n | LIVE) { return Some(i); } }
    if soort == 2 { if let Some(i) = zoek(t, m, n | ZOEK) { return Some(i); } }
    zoek(t, m, n)
}
#[inline(always)]
unsafe fn icoon_zet(f: *mut Frame, n: u32, b: u32, i: u32) {
    let e = d() + veld(K_ICTAB) + i * 16;
    if (V43B || V43Z) && r32(e + 8) == 0 { return; }
    if r32(b + n * 12 + 8) != r32(e + 12) { st!(n_afwijk = st!(n_afwijk) + 1); return; }
    (*f).r2 = e.wrapping_sub(n.wrapping_mul(12)); st!(n_icoon = st!(n_icoon) + 1);
}
// ---------- icoontabel: de vier leesfuncties krijgen voor onze nummers een andere tabelbasis ----------
/// r2 = basis van de tabel (0x20e190), r3 = nummer. Daarna rekent de firmware basis + nummer*12.
#[no_mangle]
pub unsafe extern "C" fn hook_icoon(f: *mut Frame) {
    if !actief() { return; }
    let n = (*f).r3; let b = (*f).r2;
    if SNEL_KLEIN {          // zelfde keuze als hieronder, maar de drie zoektochten in de lijst gebeuren maar een keer per nummer en soort scherm (de lijst wijzigt nooit)
        let s = standaard(); let soort = if s && live(0x17c) == 6 && live(4) != 0x1d { 3 } else if s { 1 } else if (V43B || V43Z) && optisch() { 2 } else { 0 }; //@k3
        let s = 0; let soort = 0; //@k3uit
        if n < ZOEK {
            let p = (addr_of_mut!(GEZOCHT) as *mut u32).add(((n ^ soort << 4) & 63) as usize); let k = n | soort << 14; let mut e = read_volatile(p);
            if e >> 16 != k || e & 0xffff == 0 { e = k << 16 | match soortzoek(n, soort) { Some(i) => i + 1, None => 0xffff }; write_volatile(p, e); }
            if e & 0xffff != 0xffff { icoon_zet(f, n, b, (e & 0xffff) - 1); }
            return;
        }
    }
    let (t, m) = (d() + veld(K_ICKEY), veld(K_ICN));
    let q = if n < LIVE && standaard() { zoek(t, m, n | LIVE) } else if (V43B || V43Z) && n < ZOEK && optisch() { zoek(t, m, n | ZOEK) } else { None };          // eigen variant in STANDARD en CUSTOM
    let q = k3_icoon(t, m, n).or(q); //@k3
    if let Some(i) = if q.is_some() { q } else { zoek(t, m, n) } {
        let e = d() + veld(K_ICTAB) + i * 16;
        if (V43B || V43Z) && r32(e + 8) == 0 { return; }          // V4.3 groep 4 uit: dit nummer blijft in de optische zoeker van Fujifilm
        // onverwachte tabelinhoud: dit nummer blijft stock
        if r32(b + n * 12 + 8) != r32(e + 12) { st!(n_afwijk = st!(n_afwijk) + 1); return; }
        (*f).r2 = e.wrapping_sub(n.wrapping_mul(12)); st!(n_icoon = st!(n_icoon) + 1);
    }
}

// ---------- vectorbeelden: van beknopte beschrijving naar GVFF, vlak voordat de firmware het beeld inleest ----------
const GMAX: usize = 1536;
static mut GVFF: [u32; GMAX] = [0; GMAX];
/// geheel getal in 1/32 px -> bits van een kommagetal (exact, want minder dan 24 bits)
fn f32bits(v: i32) -> u32 {
    if v == 0 { return 0; }
    let a = v.unsigned_abs(); let z = a.leading_zeros();
    (if v < 0 { 0x8000_0000 } else { 0 }) | ((31 - z + 127 - 5) << 23) | ((a << z << 1) >> 9)
}
struct Uit { p: u32, eind: u32, vol: bool }
impl Uit { #[inline(never)] unsafe fn w(&mut self, v: u32) { if self.p + 4 > self.eind { self.vol = true; return; } w32(self.p, v); self.p += 4; } }
#[no_mangle]
pub unsafe extern "C" fn hook_beeld(f: *mut Frame) {
    let a = (*f).r1; if a == 0 || st!(stand) != ACTIEF { return; }
    let s = r32(a + 8);
    if s < d() || s >= d() + veld(K_LEN) || s & 3 != 0 || r32(s) != 0x3147_5658 { return; }
    let g = maak(s); if g != 0 { w32(a + 8, g); }
}
#[no_mangle]
unsafe fn maak(s: u32) -> u32 {
    let basis = addr_of_mut!(GVFF) as u32; let mut u = Uit { p: basis, eind: basis + 4 * GMAX as u32, vol: false };
    let (np, nq, w, h) = (r8(s + 4), r8(s + 5), r16(s + 6), r16(s + 8));
    for v in [0x4646_5647, 0, 0x10002, 0, 0x38, nq, np, 0, 0, 0, 0, f32bits((h * 32) as i32), f32bits((w * 32) as i32), 0] { u.w(v); }
    let mut p = s + 12;
    for _ in 0..np {
        u.w(0); u.w(0x1b00);
        for i in 0..4 { u.w(r32(d() + veld(K_VORM) - 1024 + r8(p + i) * 4)); }
        u.w(0); u.w(0); u.w(0); p += 4;
    }
    for _ in 0..nq {
        let verf = r8(p); let ni = r8(p + 1); p += 4; let lijst = p; let (mut ns, mut nc) = (0, 0);
        for i in 0..ni { let v = vorm(lijst + i * 6); ns += r16(v); nc += r16(v + 2); }
        for v in [2, 0, 1, 0, verf, 0x29a, 0x1901, 0x1800, 0x1700, 0x3f80_0000, 0x4080_0000, ns, nc * 4] { u.w(v); }
        // segmentsoorten, met 1 tot 4 opvulbytes
        let q = u.p; if q + ns + 4 + nc * 4 > u.eind { st!(n_groot = st!(n_groot) + 1); return 0; }
        let mut o = q; for i in 0..ni { let v = vorm(lijst + i * 6); let n = r16(v); copy_nonoverlapping((v + 4) as *const u8, o as *mut u8, n as usize); o += n; }
        let na = q + (ns & !3) + 4; while o < na { write_volatile(o as *mut u8, 0); o += 1; } u.p = na;
        for i in 0..ni {
            let e = lijst + i * 6; let v = vorm(e); let (dx, dy) = (r16(e + 2) as i16 as i32, r16(e + 4) as i16 as i32);
            let mut c = v + 4 + ((r16(v) + 1) & !1);
            for _ in 0..r16(v + 2) / 2 { u.w(f32bits(r16(c) as i16 as i32 + dx)); u.w(f32bits((h * 32) as i32 - (r16(c + 2) as i16 as i32 + dy))); c += 4; }
        }
        p += (ni * 6 + 3) & !3;
    }
    if u.vol { st!(n_groot = st!(n_groot) + 1); return 0; }
    st!(n_beeld = st!(n_beeld) + 1); basis
}
unsafe fn vorm(e: u32) -> u32 { d() + veld(K_VORM) + r16(e) * 4 }

// ---------- fonts ----------
/// Begin van FUN_0148c668(taal). Zelfde fontsoort maar ander font nodig: handvat ongeldig maken, dan maakt de firmware een nieuw.
#[no_mangle]
pub unsafe extern "C" fn hook_taal(f: *mut Frame) {
    let t = (*f).r0; st!(taal = t); st!(bank = 0);
    if !actief() { return; }
    let wil = dun(t); let nu = r32(FD_LATIN + 8) != ST_FONT;
    if r32(FD_SOORT) == 5 && wil != nu { w32(FD_SOORT, 0xffff_ffff); }
}
/// In FUN_0148cb2c, na het laden van het font op 0x5b0000 en voor het maken van het handvat. r4 = fontsoort.
#[no_mangle]
pub unsafe extern "C" fn hook_font(f: *mut Frame) {
    if (*f).r4 != 5 || !actief() { return; }
    let mut s = 2;
    if dun(r32(TAAL)) { s = if veld(K_STLEN) == ST_FONTLEN && crc(ST_FONT, ST_FONTLEN) == veld(K_STCRC) { 1 } else { 3 }; }
    let (a, n) = if s == 1 { (d() + veld(K_FONT), veld(K_FONTLEN)) } else { (ST_FONT, ST_FONTLEN) };
    lettercache_leeg(); w32(FD_LATIN + 8, a); w32(FD_LATIN + 12, n); st!(hoofdfont = s);
}
/// De fontengine bewaart getekende letters op fontnummer + letter + maat, ook als het handvat vernieuwd wordt. Zonder leegmaken kwamen er na laat aanzetten
/// stockletters terug tussen de dunne. Leeg = zoals na de start (FUN_014a5da0): aantal 0, laatste plaats 0 en eerste regel wijst naar vak 0 (de firmware vult dat vaknummer
/// alleen bij het aanmaken in; vergeten geeft twee letters in hetzelfde vak). Alleen als het blok er precies zo uitziet als verwacht.
unsafe fn lettercache_leeg() {
    let h = r32(FD_LIJST + 0x70); if h < 0x17d_0000 || h >= 0x188_0000 || h & 3 != 0 { return; }
    let c = h + 0x2c; let i = r32(c + 0x18); if i < 0x17d_0000 || i >= 0x19_00000 || i & 3 != 0 { return; }
    let (n, max, laatst) = (r32(c + 12), r32(i + 8), r32(c + 8));
    if max == 0 || max > 0x1000 || n > max || laatst > max { return; }
    let t = r32(c + 0x1c); if t < 0x17d_0000 || t >= 0x19_00000 || t & 3 != 0 { return; }
    w32(c + 12, 0); w32(c + 8, 0); write_volatile((t + 6) as *mut u16, 0);
}
unsafe fn u32los(a: u32) -> u32 { r8(a) | r8(a + 1) << 8 | r8(a + 2) << 16 | r8(a + 3) << 24 }
/// In de laadtaak, na het laden van sectie 3 (FONT_ICON op 0x510000). r0 = uitkomst van het laden.
#[no_mangle]
pub unsafe extern "C" fn hook_icoonfont(f: *mut Frame) {
    if (*f).r0 == 0 && actief() { icoonfont(); }
}
unsafe fn icoonfont() {
    let n = veld(K_GLN); let t = d() + veld(K_GLTAB); let mut o = ICVRIJ; let mut ok = u32los(ICOON) == 0x204c_4446 && u32los(ICOON + 0x22) == ICDATA - ICOON;
    for i in 0..n { let e = t + i * 12; let p = ICTAB + 4 * r16(e); let v = u32los(p); let nw = (o - ICDATA) | (r32(e + 8) >> 31) << 24; if v != r32(e + 4) && v != nw { ok = false; } o += r16(e + 2); }
    if !ok || o > ICEIND { st!(icoonfont = 2); return; }
    o = ICVRIJ;
    for i in 0..n {
        let e = t + i * 12; let p = ICTAB + 4 * r16(e); let l = r16(e + 2);
        copy_nonoverlapping((d() + (r32(e + 8) & 0x7fff_ffff)) as *const u8, o as *mut u8, l as usize);
        let v = (o - ICDATA) | (r32(e + 8) >> 31) << 24; for j in 0..4 { write_volatile((p + j) as *mut u8, (v >> 8 * j) as u8); }
        o += l;
    }
    if V43 || V43B { buren(n, t); }
    st!(icoonfont = 1);
}
/// V4.3: een stockteken van soort 0 krijgt zijn lengte uit de VOLGENDE tabelregel; wijst die naar een vervangen teken elders, dan is de lengte onzin, stopt de firmware met tekenen en blijft het scherm
/// staan (V4.1/V4.2: DISP-strook bleef weg door U+F123, buur van U+F124). Zo'n buur schuift 6 bytes op (in de vrije plaats van het vervangen teken) en krijgt er een kop van soort 1 voor: 0, 1000/1000, lengte.
unsafe fn buren(n: u32, t: u32) {
    for i in 0..n {
        let e = t + i * 12; let c = r16(e); let p = ICTAB + 4 * (c - 1); let v = u32los(p); let l = (r32(e + 4) & 0xff_ffff).wrapping_sub(v & 0xff_ffff);
        if v >> 24 != 0 || l == 0 || l > 0x2000 { continue; }                   // vervangen (soort 1), al gedaan, of een lege plaats
        let a = ICDATA + (v & 0xff_ffff); let mut j = l; while j > 0 { j -= 1; write_volatile((a + 6 + j) as *mut u8, r8(a + j) as u8); }
        for (j, b) in [0, 0, 0xe8, 3, l as u8, (l >> 8) as u8].into_iter().enumerate() { write_volatile((a + j as u32) as *mut u8, b); }
        write_volatile((p + 3) as *mut u8, 1);
    }
}

/// Ketenkaart: de starter (keten/starter) roept dit aan in de schermtaak, vlak voor een hoofdscherm getekend wordt, zodra STIJL.BIN goedgekeurd is.
/// `vec` = adressen waar de haken naartoe springen. Alles wat bij een gewone start eerder gebeurt (sectie 3, font), wordt hier ingehaald.
#[no_mangle]
#[link_section = ".text.hooks"]
pub unsafe extern "C" fn stijl_aan(vec: *mut u32) -> u32 {
    extern "C" { static stub_tab: [u32; HAKEN]; }
    if !actief() { return 0; }
    icoonfont(); lettercache_leeg();
    for i in 0..HAKEN { write_volatile(vec.add(i), read_volatile((addr_of!(stub_tab) as *const u32).add(i))); }
    if r32(HUDFILM) == 1215 { w32(HUDFILM, 0xff00_07a9); }       // Classic Chrome op het opnamescherm: van tekstteken naar ons beeld
    let taal: unsafe extern "C" fn(u32) = core::mem::transmute(0x148c668usize); taal(r32(TAAL)); 1
}

// ---------- kleuren ----------
/// V4.3: vensters met keuzes op de rijen 0x598 en 0x597: FUN_01455400 (OK, Cancel; wissen, beveiligen, ...), FUN_014464e8, FUN_0144df4c (drie keuzes), FUN_0144e33c en
/// FUN_01468a78 (uitkomst van zoeken). Hun midden was sinds V4.1 donker, tekst en randen nog die van een licht venster: zwart op donker.
fn venster(l: u32) -> bool { matches!(l, 0x1455400..=0x1455987 | 0x14464e8..=0x14467ef | 0x144df4c..=0x144e67b | 0x1468a78..=0x1468ccf) }
/// FUN_0147eb60 = balk onderaan met wat in deze stand beperkt is (ISO, beeldmaat ... bij panorama, film en bracketing)
const fn strook(l: u32) -> bool { l >= 0x147_eb60 && l < 0x147_eee8 }
/// Vragen met een rode kop op een wit blad (FUN_0145d78c): SAVE CUSTOM SETTING (en onze Save recipe), 0x69d, RESET en FORMAT. `VRAAG` = hun rand wordt nu getekend.
const fn rood(l: u32) -> bool { l >= 0x144_3eac && l < 0x144_4778 || l >= 0x144_47b0 && l < 0x144_4c8c }
static mut VRAAG: bool = false;
static mut BALK: bool = false;          // tekent FUN_0145bbd0 nu een witte kop?
/// Begin van FUN_0145b270(tekst, dekking, rand, randdekking).
/// - zwarte tekst op de lichte balk wordt wit op onze donkere balk, alleen vanaf bekende plaatsen;
/// - zwart met lichte rand (filmnaam over het beeld) wordt wit met donkere rand.
#[no_mangle]
pub unsafe extern "C" fn hook_kleur(f: *mut Frame) {
    if (*f).lr == 0x147fae0 && (*f).r0 & 0xff == 108 && actief() { (*f).r0 = 94; return; }       // tekst op die strook
    if V43 && (*f).lr == 0x145bcec && matches!((*f).r2 & 0xff, 8 | 32) && read_volatile(addr_of!(BALK)) { (*f).r0 = 7; (*f).r2 = 17; return; }          // pictogram in die kop
    if ROOD_DONKER && V43 && actief() {
        let (l, k) = ((*f).lr, (*f).r0 & 0xff); let w = r32(f as u32 + 32 + 4);
        // rand van het blad (FUN_01470ac0): zelfde kleuren als het donkere blad van de camera zelf (FUN_01470cb4)
        if l >= 0x147_0ac0 && l < 0x147_0cb4 && read_volatile(addr_of!(VRAAG)) { let (a, r) = match k { 0x39 => (0x62, 0x58), 0x1c => (0x58, 0), _ => (0, 0x58) }; (*f).r0 = a; (*f).r2 = r; return; }
        if k == 31 && l >= 0x145_b2a4 && l < 0x145_b3f4 && r32(f as u32 + 32 + 44) == 0x145_d810 { (*f).r0 = 19; return; }          // lijn onder de kop
        if l == 0x145_d288 && w == 0x145_d7ec { (*f).r2 = 17; return; }          // tekst in de kop: rode omtrek weg
        if l == 0x145_d288 && k == 0 && rood(w) { (*f).r0 = 7; return; }          // vraag zelf: zwart wordt wit
    }
    if V43 && (*f).r0 & 0xff == 42 && venster((*f).lr) && actief() { (*f).r0 = 47; (*f).r1 = 0xdb; return; }          // onder- en bovenrand: zo donker als het midden
    if V43 && (*f).r0 & 0xff == 86 && (*f).lr == 0x145d288 && r32(f as u32 + 32 + 4) == 0x14714c8 && actief() { (*f).r0 = 93; return; }          // DRIVE: pijltjes omhoog en omlaag waren cyaan, naast onze oranje pijltjes
    if V43B && (*f).r0 & 0xff == 6 && (*f).lr == 0x145d288 && matches!(r32(f as u32 + 32 + 4), 0x1451d8c | 0x1451de0) && actief() && standaard() { (*f).r0 = 65; return; }          // STANDARD en CUSTOM: rood (waarde buiten bereik) lichter, van 255,0,0 naar 231,71,71: beter leesbaar op de lichtere strook
    let k = (*f).r0 & 0xff; if k != 0 && k != 89 || !actief() { return; }       // 0 en 89 zijn allebei zwart
    let (a, r, ra) = ((*f).r1 & 0xff, (*f).r2 & 0xff, (*f).r3 & 0xff);
    if V43 && k == 0 {
        let l = (*f).lr; let w = if l == 0x145d288 { r32(f as u32 + 32 + 4) } else { 0 };
        if l == 0x145bc88 && read_volatile(addr_of!(BALK)) { (*f).r0 = 7; return; }       // vraag in de kop van een bevestigingsvenster, zie hook_vak
        if venster(w) { (*f).r0 = 94; return; }                       // keuze die niet gekozen is, in dat venster
        if strook(w) || w == 0x146c028 || matches!(l, 0x1457a04 | 0x1482e44 | 0x1483038 | 0x1441780 | 0x1441b60 | 0x1441d24 | 0x1441ee0 | 0x14420ac | 0x14475a4 | 0x144784c) { (*f).r0 = 7; return; }       // balk met beperkte instellingen; melding in het fotoboek; gekozen volume; gekozen rij in het fotoboek; gekozen vak bij datum en tijd
    }
    if k == 0 && a == 0xff && r == 7 && ra == 0xcc { (*f).r0 = 7; (*f).r2 = 0; return; }
    if a != 0xff || r != 0 || ra != 0 { return; }
    let t = d() + veld(K_LRTAB); let l = (*f).lr;
    if l == 0x147116c || l == 0x147147c { (*f).r0 = 94; return; }                // keuzestrook van DISP, AE en DRIVE: niet gekozen = grijs, zoals in onze lijsten
    if k == 0 && l == 0x145d288 && r32(f as u32 + 32 + 4) == 0x1471564 { (*f).r0 = 7; return; }      // DRIVE: icoon van de gekozen rij ligt op die strook
    if k == 0 && l == 0x145d288 && r32(f as u32 + 32 + 4) == 0x145d5ac { (*f).r0 = 7; return; }      // tekst van de meldingsbalk (FUN_0145d3e4)
    if k == 0 && l == 0x145d288 && r32(f as u32 + 32 + 4) == 0x146032c && (standaard() || V43 && !optisch()) { (*f).r0 = 7; return; }      // tekst van die strook (V4.3: ook in Movie, want de strook zelf is daar ook donker; in de optische zoeker blijven strook en tekst van Fujifilm: licht met zwart)
    if k == 89 && l == 0x145d288 { (*f).r0 = 7; return; }      // stijl 100: gekozen vak in het snelmenu
    for i in 0..veld(K_LRN) { if r32(t + 4 * i) == l { (*f).r0 = 7; return; } }
}
/// Begin van FUN_014327ec(kolom0, rij0, kolom1, rij1, laag, kleur, dekking): gevuld vlak in cellen van 20x24.
/// Het witte vakje links van de gekozen rij (1 cel breed, 2 hoog) krijgt de kleur van onze balk (index 105 = 62,62,62).
#[no_mangle]
pub unsafe extern "C" fn hook_vak(f: *mut Frame) {
    let sp = f as u32 + 32;                              // de stub zette 8 woorden op de stack; daarboven staan argument 5, 6 en 7
    let k = r32(sp + 4) & 0xff; let l = (*f).lr;
    if ROOD_DONKER && V43 {
        if l >= 0x147_0ac0 && l < 0x147_0cb4 { if k == 0 || k == 0x39 { write_volatile(addr_of_mut!(VRAAG), rood(r32(sp + 32))); } }          // sp + 32 = terugkeeradres van FUN_01470ac0
        else if k == 0x1c && rood(l) && actief() { w32(sp + 4, 0x58); return; }
        else if l == 0x145ad10 && k == 6 && r32(sp) & 0xff == 0x10 && actief() { w32(sp + 4, 17); return; }          // rode kop
    }
    // V4.3: witte kop met een vraag (FUN_0145bbd0: Erase OK? en andere) en het gele vlak achter haar pictogram worden donker
    if V43 && l == 0x145bc6c { let w = k == 7 && r32(sp + 8) & 0xff == 0xcc && actief(); write_volatile(addr_of_mut!(BALK), w); if w { w32(sp + 4, 17); w32(sp + 8, 0xe0); } return; }
    if V43 && k == 7 && r32(sp + 8) & 0xff == 0xcc && (strook(l) || l == 0x145ad10 && r32(sp) & 0xff == 15 && (*f).r0 & 0xff == 0) && actief() { w32(sp + 4, 17); w32(sp + 8, 0xe0); return; }
    if V43 && l == 0x145bcd0 && (k == 8 || k == 32) && read_volatile(addr_of!(BALK)) { w32(sp + 4, 17); return; }
    // lichte uitlegstrook onderaan (beeldmaat e.d.) wordt donker
    if k == 7 && r32(sp + 8) & 0xff == 0xcc && (l == 0x147fa98 || l >= 0x147ffe4 && l < 0x148021c) && actief() { w32(sp + 4, 17); return; }
    // meldingsbalk midden in beeld (No image, No card, Card error, ...): FUN_0145d3e4 via FUN_0145acb8, laag 12; op rij 2 tekent FUN_014464e8 iets anders
    if k == 7 && r32(sp + 8) & 0xff == 0xcc && l == 0x145ad10 && r32(sp) & 0xff == 12 && (*f).r1 & 0xff > 5 && (*f).r1 & 0xff < 0x80 && (*f).r2 & 0xff == 0x20 && actief() { w32(sp + 4, 17); return; }
    if k == 7 && r32(sp + 8) & 0xff == 0xf2 && actief() { w32(sp + 4, 17); return; }       // meldingstrook (EYE SENSOR), stijl 0x13: enige gebruiker
    if k == 3 && l == 0x14602f0 && actief() { w32(sp + 4, 17); w32(sp + 8, 0xcc); return; }       // strook 'Customize disp. info.' in CUSTOM (enige gebruiker)
    if r32(sp + 8) & 0xff != 0xff || (*f).r0 & 0xff != (*f).r2 & 0xff || ((*f).r3 & 0xff) != ((*f).r1 & 0xff) + 1 { return; }
    if k != 7 && k != 111 || !actief() { return; }
    w32(sp + 4, if k == 7 { 105 } else { 19 });     // 111 = merkje bij de huidige instelling: wordt 98,98,98
}

// ---------- cijfers van sluitertijd en diafragma ----------
/// Begin van FUN_014333f0(x, y, icoon). De twee tekenaars (FUN_01464578 sluitertijd, FUN_014642a4 diafragma) zetten elk teken in een vak van 40 px
/// (2 cellen; de punt van het diafragma 20 px). Onze cijfers zijn kleiner: hier sluit elk teken aan op het vorige.
/// Volgorde: 0-9, punt sluitertijd, punt diafragma, seconden; breedte = lettervoortgang van Lato Light op 38 px (zie cijferstap() in py/gvffkunst.py).
static STAP: [u8; 13] = CIJFERSTAP;
static mut CIJFER: [i32; 3] = [-1, 0, 0];         // verwachte x van het volgende vak, y, onze x
#[no_mangle]
pub unsafe extern "C" fn hook_cijfer(f: *mut Frame) {
    if k3_beeld(f) { return; } //@k3
    if (*f).lr == 0x1465a48 { if (*f).r2 == 0xff00_0521 && actief() && standaard() { if let Some(b) = std(0x521) { (*f).r2 = b; } } return; }      // wijzer van de schaal
    if (*f).lr != 0x1451da8 || !actief() { return; }
    let n = (*f).r2.wrapping_sub(0xff00_040d);
    let (x, y) = ((*f).r0 as i16 as i32, (*f).r1 as i16 as i32); let p = addr_of_mut!(CIJFER) as *mut i32;
    if n > 12 {
        if V43B && y == 0 && (x == 540 || x == 580) && standaard() { (*f).r0 = (x - RUIMTE) as u32; return; }          // beeldkwaliteit en beeldmaat: los van de schermrand
        if x == 460 && y == 434 { if standaard() { (*f).r1 = STDY - 39; } return; }          // ISO: zelfde basislijn als de cijfers
        // STANDARD: vakken van 20 px (de punt van het diafragma 8); hook_onderdeel zette onze nummers al klaar
        for i in 0..14 {
            if (*f).r2 != 0xff00_0000 | paar(i).1 { continue; }
            let nieuw = if x == *p && y == *p.add(1) { *p.add(2) } else { x };
            *p = x + if i == 11 { 8 } else { 20 }; *p.add(1) = y; *p.add(2) = nieuw + if i < 13 { *(addr_of!(STAP) as *const u8).add(i) as i32 } else { STDSTAP };
            (*f).r0 = (nieuw - V43B as i32) as u32; return;          // V4.3: het beeld begint een punt eerder, voor de donkere rand links van het cijfer
        }
        return;
    }
    let nieuw = if x == *p && y == *p.add(1) { *p.add(2) } else { x + if x < 300 { 5 } else { 0 } };      // sluitertijd: vlak na '1/'
    *p = x + if n == 11 { 20 } else { 40 }; *p.add(1) = y; *p.add(2) = nieuw + *(addr_of!(STAP) as *const u8).add(n as usize) as i32;
    (*f).r0 = nieuw as u32;
}

/// Begin van FUN_014328fc(tekst, x, y, celbreedte, celhoogte): woorden op de plaats van sluitertijd of diafragma (BULB, T, ---) staan in cellen van 40x72.
/// Zelfde maat en basislijn als onze cijfers: 22x53 (verhouding van gewone tekst).
#[no_mangle]
pub unsafe extern "C" fn hook_bulb(f: *mut Frame) {
    let sp = f as u32 + 32;
    if k3_tekst(f) { return; } //@k3
    if V43B && (*f).lr == 0x1451e2c && (*f).r1 & 0xffff == 620 && (*f).r2 & 0xffff == 4 && (*f).r3 & 0xffff == 20 { if actief() && standaard() { (*f).r1 = (620 - RUIMTE) as u32; } return; }          // F of N rechtsboven stond tegen de schermrand
    if (*f).lr == 0x1451e2c && (*f).r3 & 0xffff == 20 && r32(sp) & 0xffff == 36 && (*f).r2 & 0xffff == 434 && matches!((*f).r1 & 0xffff, 140 | 300) {
        if actief() && standaard() {
            // V4.3, strook van 40 %: BULB en ---- als eigen beeld met een donkere rand (de rand van een tekst is bij de firmware een vol vlak); r0 = 0: de tekst zelf vervalt
            let n = if V43B && (*f).r1 & 0xffff == 140 { match r8((*f).r0) { 0x42 => WOORDBEELD[0] as u32, 0x2d => WOORDBEELD[1] as u32, _ => 0 } } else { 0 };
            if n != 0 { let beeld: unsafe extern "C" fn(u32, u32, u32) = core::mem::transmute(0x14333f0usize); beeld(140, STDY - 36, 0xff00_0000 | n); (*f).r0 = 0; return; }
            (*f).r3 = 22; w32(sp, 53); (*f).r2 = STDY - 41;
        }
        return;
    }
    if (*f).lr != 0x1451e2c || (*f).r3 & 0xffff != 40 || r32(sp) & 0xffff != 72 || !actief() { return; }
    (*f).r3 = 22; w32(sp, 53); (*f).r2 = (*f).r2.wrapping_add(13); if ((*f).r1 & 0xffff) < 300 { (*f).r1 = (*f).r1.wrapping_add(5); }
}

// ---------- weergavestanden STANDARD en CUSTOM ----------
const RUIMTE: i32 = 8;                            // V4.3 groep 2: zoveel punten schuift de rij rechtsboven (teller, beeldmaat, kwaliteit) naar links
const LIVE: u32 = 0x8000;
const ZOEK: u32 = 0x4000;                         // V4.3 groep 4: variant voor de optische zoeker (stijl/iconen/zoeker.py)
const STDY: u32 = 468;                            // basislijn van de onderste balk
static STDP: [[u16; 2]; STDN] = STDPAREN;         // (beeld van de firmware, ons beeld); de eerste 14 zijn de cijfertekens
unsafe fn paar(i: usize) -> (u32, u32) { let p = (addr_of!(STDP) as *const u16).add(2 * i); (read_volatile(p) as u32, read_volatile(p.add(1)) as u32) }
unsafe fn std(n: u32) -> Option<u32> { for i in 0..STDN { let (a, b) = paar(i); if a == n { return Some(0xff00_0000 | b); } } None }
/// Tekent de firmware nu het opnamebeeld in DISP-stand STANDARD of CUSTOM, op het lcd of in de elektronische zoeker? (Panorama hoort bij CUSTOM, Movie niet.) Zelfde velden als FUN_01451bf4 en FUN_014654c8:
/// toestand 3 = opname, +0x17c DISP-stand (0 STANDARD, 4 INFO, 6 CUSTOM), +0x1b0 uitvoer (0 lcd, 1 elektronische, 2 optische zoeker), +4 = 0x29 Movie.
unsafe fn standaard() -> bool {
    let (t, l) = (r32(0x9d5978), r32(0x9d59e4)); let ok = |p: u32| p & 3 == 0 && p >= 0x77_0000 && p < 0x1000_0000;
    ok(t) && ok(l) && r32(t + 0x3470) == 3 && matches!(r32(l + 0x17c), 0 | 6) && r32(l + 0x1b0) < 2 && r32(l + 4) != 0x29
}
/// Opnamebeeld in de optische zoeker (zelfde velden als hierboven)?
unsafe fn optisch() -> bool {
    let (t, l) = (r32(0x9d5978), r32(0x9d59e4)); let ok = |p: u32| p & 3 == 0 && p >= 0x77_0000 && p < 0x1000_0000;
    ok(t) && ok(l) && r32(t + 0x3470) == 3 && r32(l + 0x1b0) == 2
}
/// Begin van FUN_01451bf4(soort, onderdeel, beeld, tekst, dx, dy, kleurstijl). Stijl 57 = zelf gekozen waarde (cyaan) wordt 10 (wit), zoals de firmware op het
/// infoscherm doet; 50 (geel: door de camera gekozen) en 65 (rood: buiten bereik) blijven.
#[no_mangle]
pub unsafe extern "C" fn hook_onderdeel(f: *mut Frame) {
    k3_onderdeel(f); //@k3
    let b = (*f).r2; let sp = f as u32 + 32;
    if V43Z && (*f).r0 == 1 && (*f).r1 == 0x22 && (*f).r3 & 1 == 0 && (*f).r3 >= 0x13_0000 && (*f).r3 < 0x1000_0000 && actief() && optisch() {          // F of N in de optische zoeker: beeld in plaats van letter, zie iconen/zoeker.py
        let n = match r16((*f).r3) { 0x46 => 0x2a9, 0x4e => 0x2aa, _ => return }; if r16((*f).r3 + 2) != 0 { return; }          // gewone F of N; het lettertype maakt er pas later U+E146 van
        (*f).r0 = 0; (*f).r2 = 0xff00_0000 | n; return;
    }
    let k = r32(sp + 8) & 0xffff; if b >> 24 != 0xff || !actief() || !standaard() { return; }
    if k == 57 || k == 0xffff && (*f).r1 == 0x3a { w32(sp + 8, 10); }          // 0x3a = AE-L: haar vaste stijl uit de tabel is ook 57
    if let Some(n) = std(b & 0xff_ffff) { (*f).r2 = n; }
}
/// In FUN_014603f8, vlak voor `movt r2, #0xff00`: r2 = nummer van de pijl links (0x80f) of rechts (0x810) van de sluitertijd. Enkel in S en M; een pijl vervalt aan
/// het eind van het bereik, daar verandert niets aan. (FUN_01433604 en FUN_01433480 zelf hebben al een haak van de recepten.)
#[no_mangle]
pub unsafe extern "C" fn hook_pijl(f: *mut Frame) {
    if !actief() || !standaard() { return; }
    if nieuw() { (*f).r0 = if (*f).r2 & 0xffff == 0x80f { 2 } else { 9 }; } //@k3
    if let Some(n) = std((*f).r2 & 0xffff) { (*f).r2 = n & 0xffff; }
}

/// In FUN_0145d8bc, vlak voor `movt r2, #0xff00`: r0, r1 = cel, r2 = nummer van de balk onderaan (0x4a5, x 80-620). Onze strook loopt over de volle breedte vanaf y 426.
#[no_mangle]
pub unsafe extern "C" fn hook_strook(f: *mut Frame) {
    if (*f).r2 & 0xffff != 0x4a5 || !actief() || !standaard() { return; }
    if nieuw() { k3_boven(); } //@k3
    (*f).r0 = 1; (*f).r1 = 0x12; (*f).r2 = STDBAND;
}

/// V4.3: kolom met iconen van de DRIVE-lijst (FUN_01471224: letterteken op x 20, y rij, vak 58 x 40). Wordt een eigen beeld van 64 x 40, midden in de zwarte kolom (0-100) en in de rij van 48.
/// Kleur (gekozen, gewoon, niet beschikbaar) heeft de firmware dan al gezet; zonder groep 1 ontbreken de beelden en blijft het letterteken.
static DRIVEN: [[u16; 2]; 8] = DRIVEBEELD;
#[inline(never)]
unsafe fn drive(f: *mut Frame) {
    let sp = f as u32 + 32; let t = r32(sp); if !actief() { return; }
    for i in 0..8 {
        let e = addr_of!(DRIVEN) as u32 + 4 * i; let n = r16(e + 2);
        if r16(e) == t && zoek(d() + veld(K_ICKEY), veld(K_ICN), n).is_some() { (*f).r0 = 18; (*f).r1 += 4; (*f).r2 = 64; (*f).r3 = 40; w32(sp, 0xff00_0000 | n); return; }
    }
}
/// Begin van FUN_01432cac(x, y, breedte, hoogte, icoon): de beeldteller (onderdeel 0x1d van FUN_01451bf4, getekend door FUN_0146604c). De firmware zet
/// elk cijfer in een vak van 20 px; onze cijfers zijn kleiner en sluiten aan, rechts gelijk met de iconen eronder. De cijferbeelden 0x6b3-0x6bc zelf
/// blijven stock, want de zoeker gebruikt ze ook voor sluitertijd en diafragma: hier komen eigen beelden (TELLER) in de plaats.
static TELLER: [u16; 10] = TELLERBEELD;
#[no_mangle]
pub unsafe extern "C" fn hook_teller(f: *mut Frame) {
    if V43 && (*f).lr == 0x14715d0 { drive(f); return; }
    let sp = f as u32 + 32;
    if k3_maat(f) { return; } //@k3
    if (*f).lr == 0x1461b7c && r32(sp) == 0xff00_06e7 && actief() && standaard() { w32(sp, 0xff00_0000 | STDVELD); return; }      // scherptediepte op de afstandsschaal
    let n = r32(sp).wrapping_sub(0xff00_06b3); if n > 9 || (*f).lr != 0x1451dcc || (*f).r2 & 0xffff != 20 || !actief() { return; }
    let x = (*f).r0 as i16 as i32;
    let rechts = match ((*f).r1 & 0xffff, (*f).r3 & 0xffff) { (24, 36) => 620, (4, 41) => 540, _ => return };      // INFO DISPLAY en STANDARD op het scherm
    let i = (rechts - x) / 20; if i < 1 || i > 6 { return; }
    let schuif = if V43B && rechts == 540 && standaard() { RUIMTE } else { 0 };
    (*f).r0 = (rechts - 1 - schuif - i * TELLERSTAP) as u32; (*f).r3 = 36;
    w32(sp, 0xff00_0000 | *(addr_of!(TELLER) as *const u16).add(n as usize) as u32);
}

//@k3bestand
// ---------- weergave van bankteksten (de taalbank zelf blijft ongemoeid) ----------
const TMAX: usize = 49; const VAST: u32 = 0x10000;
static mut WERK: [u32; TMAX + 1] = [0; TMAX + 1];
static mut TEKST: [u16; TMAX + 3] = [0; TMAX + 3];
fn letter(c: u32) -> bool { matches!(c, 0x41..=0x5a | 0x61..=0x7a | 0xc0..=0xd6 | 0xd8..=0xf6 | 0xf8..=0x24f | 0x370..=0x1fff | 0x3041..=0xd7ff | 0xfb1d..=0xfeff) }
fn hoofd(c: u32) -> bool { matches!(c, 0x41..=0x5a | 0xc0..=0xd6 | 0xd8..=0xde) }
fn alnum(c: u32) -> bool { letter(c) || c >= 0x30 && c <= 0x39 }
#[no_mangle]
pub unsafe extern "C" fn hook_tekst(f: *mut Frame) {
    let p = (*f).r0; if p < 0x13_0000 || p >= 0x1000_0000 || p & 1 != 0 || !actief() { return; }
    let r = regel(p, r32(TAAL)); if r != 0 { (*f).r0 = r; st!(n_tekst = st!(n_tekst) + 1); }
}
/// woord c[i..j] in een lijst van ASCII-woorden (elk met nul afgesloten, lege tekst = einde)?
unsafe fn inlijst(mut w: u32, i: usize, j: usize) -> bool {
    let c = addr_of!(WERK) as u32;
    while r8(w) != 0 {
        let mut k = i; let mut gelijk = true;
        while r8(w) != 0 { if k >= j || r32(c + 4 * k as u32) != r8(w) { gelijk = false; } k += 1; w += 1; }
        if gelijk && k == j { return true; }
        if SNEL_KLEIN { let a = r32(c + 4 * i as u32); while r8(w + 1) != 0 && r8(w + 1) != a { w += 1; while r8(w) != 0 { w += 1; } } }          // woorden met een andere eerste letter overslaan
        w += 1;
    }
    false
}
/// zinskapitalen aan voor deze taal? geeft het adres van de taalgegevens. Alleen als de taalbank precies de bekende is.
unsafe fn zin(taal: u32) -> u32 {
    let mut e = d() + veld(K_ZIN);
    while r32(e) != 0xffff_ffff { if r32(e) == taal { break; } e += 32; }
    if r32(e) == 0xffff_ffff { return 0; }
    if st!(bank) == 0 { st!(bank = if crc_bank(r32(e + 4)) == r32(e + 8) { 1 } else { 2 }); }
    if st!(bank) == 1 { e } else { 0 }
}
#[no_mangle]
unsafe fn regel(p: u32, taal: u32) -> u32 {
    let mut a = p; let c0 = r16(a); if c0 == 0 { return 0; }
    let c = addr_of_mut!(WERK) as u32; let isdun = dun(taal) && st!(hoofdfont) == 1;
    let vanbank = p >= BANK && p < BANKEIND;       // samengestelde teksten (datum, afstand, bestandsnaam) houden hun eigen hoofdletters
    if vanbank && c0 >= 0xf000 && c0 < 0xf700 && (letter(r16(a + 2)) || r16(a + 2) >> 8 == 0xf7) && zoek(d() + veld(K_HOUD), veld(K_HOUDN), c0).is_none() { a += 2; }
    let mut n = 0u32; let mut w = false; let te = TMAX as u32;
    loop {
        let x = r16(a); if x == 0 { break; } a += 2;
        let mut s = 0; let mut y = x;
        if isdun {
            if x >= 0xe120 && x < 0xe200 && x != 0xe180 { y = x - 0xe100; }
            else if x >= 0xf06a && x <= 0xf06c && r16(a) == x + 5 { continue; }
            else if x >= 0xe000 { if let Some(i) = zoek(d() + veld(K_WKEY), veld(K_WN), x) { s = d() + veld(K_WSTR) + r16(d() + veld(K_WKEY) + 2 * (veld(K_WN) + i)); y = r16(s); } }
        }
        if w && n > 0 && alnum(r32(c + 4 * (n - 1)) & 0xffff) && alnum(y) { if n >= te { st!(n_lang = st!(n_lang) + 1); return 0; } w32(c + 4 * n, 0x20); n += 1; }
        w = s != 0;
        loop {
            if n >= te { st!(n_lang = st!(n_lang) + 1); return 0; }
            w32(c + 4 * n, if s != 0 { y | VAST } else { y }); n += 1;
            if s == 0 { break; } s += 2; y = r16(s); if y == 0 { break; }
        }
    }
    w32(c + 4 * n, 0);
    let z = if vanbank { zin(taal) } else { 0 }; if z != 0 { kapitalen(c, n, z, p); }
    let u = addr_of_mut!(TEKST) as u32;
    for i in 0..=n { write_volatile((u + 2 * i) as *mut u16, r32(c + 4 * i) as u16); }
    u
}
#[inline(never)]
unsafe fn kapitalen(c: u32, n: u32, z: u32, p: u32) {
    let g = |i: u32| if i < n { r32(c + 4 * i) } else { 0 };
    let (afk, naam) = (d() + r32(z + 12), d() + r32(z + 16));
    let staart = p >= BANK + r32(z + 4);           // eigen titel van de kaart (CLASSIC CHROME): elk woord een hoofdletter
    let mut begin = staart || zoek(d() + r32(z + 20), r32(z + 24), (p - BANK) / 2).is_none(); let punt = r32(z + 28) != 0; let mut i = 0;
    while i < n {
        let x = g(i);
        if x & VAST != 0 { begin = false; i += 1; continue; }
        if !letter(x) {
            if x >= 0x30 && x <= 0x39 { begin = false; }
            else if (x == 0x29 || x >= 0xf000 && x < 0xf800) && { letter(g(i + 1)) } { begin = true; }
            else if x == 0x21 || x == 0x3f { begin = true; }
            i += 1; continue;
        }
        let mut j = i; let mut caps = true;
        while j < n && g(j) & VAST == 0 && letter(g(j)) { caps &= hoofd(g(j)); j += 1; }
        let l = j - i; let na = g(j) & 0xffff; let is = |s: &[u8]| l as usize == s.len() && (0..l).all(|k| g(i + k) == s[k as usize] as u32);
        let houd = inlijst(afk, i as usize, j as usize) || is(b"DISP") && na != 0x2e
            || is(b"IS") && g(j) == 0x20 && g(j + 1) == 0x4d && g(j + 2) == 0x4f && g(j + 3) == 0x44 && g(j + 4) == 0x45;
        if caps && !houd && (l >= 2 || !begin && (g(i) == 0x41 && (i == 0 || g(i - 1) == 0x20) && (na == 0 || na == 0x20) || i > 0 && g(i - 1) == 0x27)) {
            let mut k = i; if begin || inlijst(naam, i as usize, j as usize) { k += 1; }
            while k < j { w32(c + 4 * k, g(k) + 0x20); k += 1; }
        }
        begin = staart || punt && na == 0x2e && l >= 5 && g(j + 1) == 0x20; i = j;
    }
}
