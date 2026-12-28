//! Bediening: regels op de pagina Extra (Halation en Grain: Off, Weak, Strong; met foto/ ook Effects on photos: Off, On) en onthouden op de kaart.
//! Het zijn instellingen die 3.82 niet kent (IN_.. in gedeeld/plaatsen.rs): menu, voorvertoning en annuleren lopen gewoon door de firmware,
//! maar lezen en schrijven beantwoorden wij. Er komt dus niets in het geheugen van de camera.
use crate::{fw, plaatsen as PL, r32, st};
use core::ptr::{addr_of, read_volatile, write_volatile};
pub const HALATION: u32 = PL::IN_HALATION as u32;
pub const KORREL: u32 = PL::IN_KORREL as u32;
#[cfg(feature = "foto")]
pub const FOTO: u32 = PL::IN_FOTO as u32;
/// Kleur van de peaking (0 = White zoals 3.82, 1 = Red) en sterkte (0 = Low, 1 = High). De sterkte is de eigen instelling van 3.82 (0x111, menu MF ASSIST): ze staat hier enkel handiger.
#[cfg(feature = "peak")]
pub const KLEUR: u32 = PL::IN_KLEUR as u32;
#[cfg(feature = "peak")]
pub const STERKTE: u32 = PL::IN_STERKTE as u32;
/// Altijd een 4:3-preview op het scherm: 0 = Off (begin), 1 = On.
#[cfg(feature = "preview")]
pub const PREVIEW: u32 = PL::IN_PREVIEW as u32;
/// Livebeeld in zwart-wit, de foto blijft in kleur: 0 = Off (begin), 1 = On. Neemt de plaats van STERKTE: de pagina Extra heeft maar zeven rijen. Kleur en sterkte van de peaking staan dan samen in KLEUR:
/// 0 White low, 1 White high, 2 Red low, 3 Red high.
#[cfg(feature = "zwartwit")]
pub const ZWARTWIT: u32 = STERKTE;
#[cfg(not(feature = "foto"))]
const A: usize = 2;
#[cfg(all(feature = "foto", not(feature = "peak")))]
const A: usize = 3;
#[cfg(all(feature = "peak", not(feature = "preview")))]
const A: usize = 5;
#[cfg(feature = "preview")]
const A: usize = 6;

#[no_mangle]
unsafe extern "C" fn ef_lees(instelling: u32) -> u32 {
    #[cfg(feature = "foto")]
    if instelling == FOTO { return st!(foto) }
    #[cfg(feature = "zwartwit")]
    if instelling == KLEUR { return (st!(wit) ^ 1) * 2 + peak::sterkte() }
    #[cfg(feature = "zwartwit")]
    if instelling == ZWARTWIT { return st!(zwartwit) }
    #[cfg(feature = "peak")]
    if instelling == KLEUR { return st!(wit) ^ 1 }
    #[cfg(feature = "peak")]
    if instelling == STERKTE { return peak::sterkte() }
    #[cfg(feature = "preview")]
    if instelling == PREVIEW { return st!(preview) }
    if instelling == HALATION { st!(halation) } else { st!(korrel) } }
/// Een onbekende waarde (ook "standaard", 0x1affffff) wordt OFF.
#[no_mangle]
unsafe extern "C" fn ef_zet(instelling: u32, waarde: u32, bank: u32) {
    if bank != 0 { return }
    #[cfg(feature = "foto")]
    if instelling == FOTO { return st!(foto = (waarde == 1) as u32) }
    #[cfg(feature = "zwartwit")]
    if instelling == KLEUR { st!(wit = (waarde < 2) as u32); if waarde < 4 { peak::zet_sterkte(waarde & 1); } return }          // onbekend (Reset) = Red; de sterkte zet de camera dan zelf terug
    #[cfg(feature = "zwartwit")]
    if instelling == ZWARTWIT { return st!(zwartwit = (waarde == 1) as u32) }
    #[cfg(feature = "peak")]
    if instelling == KLEUR { return st!(wit = (waarde == 0) as u32) }          // onbekend = Red, de beginstand
    #[cfg(feature = "peak")]
    if instelling == STERKTE { return peak::zet_sterkte(waarde) }
    #[cfg(feature = "preview")]
    if instelling == PREVIEW { return st!(preview = (waarde == 1) as u32) }
    let v = if waarde > 2 { 0 } else { waarde };
    if instelling == HALATION { st!(halation = v) } else { st!(korrel = v) }
}
#[cfg(not(feature = "peak"))]
const K: usize = A;
#[cfg(feature = "zwartwit")]
const K: usize = 6;
#[cfg(all(feature = "preview", not(feature = "zwartwit")))]
const K: usize = 5;
#[cfg(all(feature = "peak", not(feature = "preview")))]
const K: usize = 4;          // de sterkte bewaart de firmware zelf
static mut KOPIE1: [u32; K] = [0; K];
static mut KOPIE2: [u32; K] = [0; K];
/// De firmware bewaart (0, 2) of herstelt (1, 3) haar instellingen; de onze gaan mee, dus annuleren klopt vanzelf.
#[no_mangle]
unsafe extern "C" fn ef_kopie(wat: u32) {
    let nu = [st!(halation), st!(korrel), #[cfg(feature = "foto")] st!(foto), #[cfg(feature = "peak")] st!(wit), #[cfg(feature = "preview")] st!(preview), #[cfg(feature = "zwartwit")] st!(zwartwit)];
    let terug = match wat { 0 => { KOPIE1 = nu; return } 2 => { KOPIE2 = nu; return } 1 => KOPIE1, _ => KOPIE2 };
    st!(halation = terug[0]); st!(korrel = terug[1]);
    #[cfg(feature = "foto")]
    st!(foto = terug[2]);
    #[cfg(feature = "peak")]
    st!(wit = terug[3]);
    #[cfg(feature = "preview")]
    st!(preview = terug[4]);
    #[cfg(feature = "zwartwit")]
    st!(zwartwit = terug[5]);
}
#[no_mangle]
unsafe extern "C" fn ef_kaart() { st!(kaart_nieuw = 1); }

/// Is een ander deel van de kaart (recepten, verhoudingen, menustijl) met zijn bestanden bezig?
unsafe fn anderen() -> bool {
    use crate::anderen::*; recepten_bezig() || stijl_leest() || verhouding_eerst()
}
/// Elke ronde van hoofdtaak 1.
#[no_mangle]
unsafe extern "C" fn ef_lus() {
    let l = st!(loopt);
    #[cfg(feature = "foto")]
    {   // STIJL.BIN goedgekeurd (stand 2 of 3 van de starter)? Dan mag het blok foto/ werken. Is er een foto in behandeling, dan blijft de kaart voor de foto's.
        #[cfg(feature = "peak")]          // eerst het geheugen van de peaking klaarzetten: daarna kan elke schermpuls er al in kijken
        if st!(blok) == 0 && r32(PL::STARTER) == PL::MERK_STARTER as u32 && r32(PL::STARTER + PL::ST_STAND) & !1 == 2 && read_volatile(addr_of!(crate::FOTO_BLOK)) != 0 { let f: unsafe extern "C" fn() = fw(r32(read_volatile(addr_of!(crate::FOTO_BLOK)) as usize + 0x34) as usize); f(); }
        if st!(blok) == 0 && r32(PL::STARTER) == PL::MERK_STARTER as u32 && r32(PL::STARTER + PL::ST_STAND) & !1 == 2 { st!(blok = read_volatile(addr_of!(crate::FOTO_BLOK))); }
        if st!(blok) != 0 && r32(r32(st!(blok) as usize + 0xc) as usize | 0x4000_0000) != 0 { return }
    }
    if l == 1 || l == 4 || st!(bezig) != 0 || r32(0x9d_16b8) != 0 { return }     // kaart bezig, er wordt gerekend, of er staat een menu open
    if l == 2 {
        st!(loopt = 3);
        if st!(hersteld) == 0 {
            st!(hersteld = 2);
            #[cfg(feature = "peak")]
            if st!(wit) == 0 { st!(wit = crate::kaart::wit()); }
            #[cfg(feature = "preview")]
            if st!(preview) == 0 { st!(preview = crate::kaart::preview()); }
            #[cfg(feature = "zwartwit")]
            if st!(zwartwit) == 0 { st!(zwartwit = crate::kaart::zwartwit()); }
            #[cfg(feature = "foto")]
            if let Some((h, k, f)) = crate::kaart::gelezen() { if st!(halation) | st!(korrel) | st!(foto) == 0 { st!(halation = h); st!(korrel = k); st!(foto = f); st!(hersteld = 1); } }
            #[cfg(not(feature = "foto"))]
            if let Some((h, k)) = crate::kaart::gelezen() { if st!(halation) | st!(korrel) == 0 { st!(halation = h); st!(korrel = k); st!(hersteld = 1); } }
        }
        return;
    }
    if anderen() { return }
    if st!(kaart_nieuw) != 0 { if crate::kaart::vrij() { st!(kaart_nieuw = 0); crate::kaart::lezen(); } return }
    if l == 3 && crate::kaart::vrij() { crate::kaart::vastleggen(st!(halation), st!(korrel), st!(ms), st!(rijen), st!(klok)); }
}

// ---------- tabellen voor het menu (adressen vult onze/effecten.py in de firmware in) ----------
#[repr(transparent)]
pub struct P(pub *const u8);
unsafe impl Sync for P {}
/// lengte van een tekst; langere rij met het kenmerk foto
#[cfg(not(feature = "foto"))]
const T: usize = 12;
#[cfg(all(feature = "foto", not(feature = "zwartwit")))]
const T: usize = 20;
#[cfg(feature = "zwartwit")]
const T: usize = 24;
const fn t<const N: usize>(s: &[u8; N]) -> [u8; T] { let mut u = [0u8; T]; let mut i = 0; while i < N && i < T { u[i] = s[i]; i += 1; } u }
macro_rules! tekst { ($($n:ident = $t:expr, $d:expr;)*) => { $( #[used] #[no_mangle] #[link_section = ".tekst"] pub static $n: [[u8; T]; 2] = [t($t), t($d)]; )* } }
// elke tekst staat er twee keer: gewoon en voor de dunne stijl (zinskapitalen)
tekst! {
    T_OFF = b"OFF\0\0\0\0\0\0\0\0\0", b"Off\0\0\0\0\0\0\0\0\0";
    T_WEAK = b"WEAK\0\0\0\0\0\0\0\0", b"Weak\0\0\0\0\0\0\0\0";
    T_STRONG = b"STRONG\0\0\0\0\0\0", b"Strong\0\0\0\0\0\0";
    T_HALATION = b"HALATION\0\0\0\0", b"Halation\0\0\0\0";
    T_KORREL = b"GRAIN\0\0\0\0\0\0\0", b"Grain\0\0\0\0\0\0\0";
}
#[used]
#[no_mangle]
pub static EF_LABELS: [P; 3] = [P(addr_of!(T_OFF) as *const u8), P(addr_of!(T_WEAK) as *const u8), P(addr_of!(T_STRONG) as *const u8)];
#[used]
#[no_mangle]
pub static EF_LIJST: [[u32; 2]; 4] = [[0, 0], [1, 0], [2, 0], [0x7fff_fffe, 0]];
/// omrekentabel {bewaard, -, waarde}, zoals de firmware ze voor haar eigen instellingen heeft
#[used]
#[no_mangle]
pub static EF_OMREKEN: [[u32; 3]; 4] = [[0, 0x7fff_fffe, 0], [1, 0x7fff_fffe, 1], [2, 0x7fff_fffe, 2], [0xffff, 0xffff, 0xffff]];
/// menuknopen {1, instelling, 7, 0, ouder, lijst}
#[used]
#[no_mangle]
pub static EF_KNOPEN: [[u32; 6]; A] = [[1, HALATION, 7, 0, 0x77_9754, 0], [1, KORREL, 7, 0, 0x77_9754, 0], #[cfg(feature = "foto")] [1, FOTO, 7, 0, 0x77_9754, 0], #[cfg(feature = "peak")] [1, KLEUR, 7, 0, 0x77_9754, 0], #[cfg(feature = "peak")] [1, STERKTE, 7, 0, 0x77_9754, 0], #[cfg(feature = "preview")] [1, PREVIEW, 7, 0, 0x77_9754, 0]];

#[cfg(feature = "foto")]
mod foto {
    use super::*;
    tekst! {
        T_AAN = b"ON", b"On";
        T_FOTO = b"EFFECTS ON PHOTOS", b"Effects on photos";
    }
    #[used]
    #[no_mangle]
    pub static EF_LABELS2: [P; 2] = [P(addr_of!(T_OFF) as *const u8), P(addr_of!(T_AAN) as *const u8)];
    #[used]
    #[no_mangle]
    pub static EF_LIJST2: [[u32; 2]; 3] = [[0, 0], [1, 0], [0x7fff_fffe, 0]];
}

#[cfg(feature = "peak")]
mod peak {
    use super::*;
    #[cfg(not(feature = "zwartwit"))]
    tekst! {
        T_WIT = b"WHITE", b"White";
        T_ROOD = b"RED", b"Red";
        T_LAAG = b"LOW", b"Low";
        T_HOOG = b"HIGH", b"High";
        T_KLEUR = b"PEAKING COLOR", b"Peaking color";
        T_STERKTE = b"PEAKING STRENGTH", b"Peaking strength";
    }
    #[cfg(not(feature = "zwartwit"))]
    #[used]
    #[no_mangle]
    pub static EF_LABELS3: [P; 2] = [P(addr_of!(T_WIT) as *const u8), P(addr_of!(T_ROOD) as *const u8)];
    #[cfg(not(feature = "zwartwit"))]
    #[used]
    #[no_mangle]
    pub static EF_LABELS4: [P; 2] = [P(addr_of!(T_LAAG) as *const u8), P(addr_of!(T_HOOG) as *const u8)];
    /// Instelling 0x111 van 3.82: 0 = HIGH (fabrieksstand), 1 = LOW. Lezen en bewaren zoals haar eigen menu MF ASSIST (0xf24b38), daarna haar eigen overname in de lopende stand.
    pub unsafe fn sterkte() -> u32 { let f: unsafe extern "C" fn(u32, u32) -> u32 = fw(0x79_3048); (f(0x111, 0) == HOOG) as u32 }
    pub unsafe fn zet_sterkte(v: u32) {
        let f: unsafe extern "C" fn(u32, u32, u32) = fw(0x79_ac60); f(0x111, if v == 1 { HOOG } else { LAAG }, 0);
        let g: unsafe extern "C" fn(u32) = fw(0x78_54e8); g(r32(0x9c_b300));
    }
    const LAAG: u32 = 1; const HOOG: u32 = 0;
}

#[cfg(feature = "preview")]
mod preview { use super::*; tekst! { T_PREVIEW = b"4:3 PREVIEW", b"4:3 preview"; } }

#[cfg(feature = "zwartwit")]
mod zwartwit {
    use super::*;
    tekst! {
        T_ZW = b"VIEW IN BLACK & WHITE", b"View in black & white";
        T_PEAK = b"PEAKING", b"Peaking";
        T_WL = b"WHITE LOW", b"White low";
        T_WH = b"WHITE HIGH", b"White high";
        T_RL = b"RED LOW", b"Red low";
        T_RH = b"RED HIGH", b"Red high";
    }
    #[used]
    #[no_mangle]
    pub static EF_LABELS5: [P; 4] = [P(addr_of!(T_WL) as *const u8), P(addr_of!(T_WH) as *const u8), P(addr_of!(T_RL) as *const u8), P(addr_of!(T_RH) as *const u8)];
    #[used]
    #[no_mangle]
    pub static EF_LIJST5: [[u32; 2]; 5] = [[0, 0], [1, 0], [2, 0], [3, 0], [0x7fff_fffe, 0]];
    #[used]
    #[no_mangle]
    pub static EF_OMREKEN5: [[u32; 3]; 5] = [[0, 0x7fff_fffe, 0], [1, 0x7fff_fffe, 1], [2, 0x7fff_fffe, 2], [3, 0x7fff_fffe, 3], [0xffff, 0xffff, 0xffff]];
}

// ---------- tekenen (zelfde maat en plaats als de receptenpagina, crate/src/scherm.rs) ----------
extern "C" { static TEKST_BEGIN: u8; static TEKST_EINDE: u8; }
const FONT: usize = 0x9d_6778;
const STIJL: usize = 0x12b_9830;
unsafe fn dun() -> bool { r32(PL::STARTER) == PL::MERK_STARTER as u32 && r32(PL::STARTER + PL::ST_STAND) == 3 && r32(PL::STIJL_FONT) == 1 && matches!(r32(0x9d_6738), 1 | 9) }
unsafe fn meet(t: *const u16, n: usize, proc: i32) -> i32 {
    let f: unsafe extern "C" fn(*const u16, i32, i32, i32, i32, i32, u32, u32, u32, u32, *mut u16, u32) -> i32 = fw(0x148_7c1c);
    let mut b = 0u16;
    let m = if f(t, 36 * proc / 100, 36, 0, 0, 0, 0, 0, 0, 0, &mut b, 0) == 0 { 0 } else { b as i32 };
    let vast = n as i32 * 17; if matches!(r32(FONT), 0 | 4 | 6) && vast > m { vast } else { m }
}
unsafe fn teken(p: u32, k: i32, y: i32) {
    let bron = if dun() { p + T as u32 } else { p } as usize; let mut t = [0u16; T + 1]; let mut n = 0;
    while n < T { let c = read_volatile((bron + n) as *const u8); if c == 0 { break } if let Some(d) = t.get_mut(n) { *d = c as u16; } n += 1; }
    if n == 0 { return }
    let x = if k == -20 { 620 - meet(t.as_ptr(), n, 84) } else { (k - 1) * 20 };       // -20: rechts, als waarde
    let bewaar: unsafe extern "C" fn() = fw(0x148_72cc); let terug: unsafe extern "C" fn() = fw(0x148_72a8);
    let zet: unsafe extern "C" fn(usize, i32, u32) = fw(0x148_72f0); let tekst: unsafe extern "C" fn(*const u16, u32, u32, u32) -> i32 = fw(0x148_92f4);
    bewaar(); zet(0x143_3aa8, x, 0); zet(0x143_3aa4, y, 0);
    write_volatile((STIJL + 0x16) as *mut u16, 84);
    tekst(t.as_ptr(), 2, 0xffff, 0xffff);
    terug();
}
/// FUN_0143324c: kolom, bovenrij, onderrij, stand. FUN_01433480 en FUN_01433604: kolom, rij (boven = onder = rij, stand 0).
#[no_mangle]
unsafe extern "C" fn ef_teken(tekst: u32, kolom: u32, boven: u32, onder: u32, stand: u32) {
    let (k, b, o) = (kolom as i8 as i32, boven as i8 as i32, onder as i8 as i32);
    teken(tekst, k, (b - 1) * 24 + if stand == 2 { ((o - b + 1) * 24 - 48) / 2 } else { 0 });
}
#[no_mangle]
pub unsafe extern "C" fn ef_van_ons(p: u32) -> u32 { (p >= addr_of!(TEKST_BEGIN) as u32 && p < addr_of!(TEKST_EINDE) as u32) as u32 }
