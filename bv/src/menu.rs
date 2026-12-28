//! Bediening: IMAGE SIZE in het opnamemenu en het Q-menu, livevenster, annuleren en onthouden.
use crate::{maten_l, plaatsen as P, r32, st, w32};
use core::ptr::addr_of;
pub const LIVE: usize = 0x9c_b2fc;       // instellingen zoals ze net gekozen zijn
pub const VAST: usize = 0x9c_9ec4;       // vastgelegde stand: hieruit werken scherm en opname
pub const MODE: usize = 0x04; const MAAT: usize = 0xf8; const VERH: usize = 0x108;
const EERSTE: u32 = 9;               // onze regels in de lijst: 9 = L 4:3, 10 = L XPan
/// Geldt onze stand voor deze instellingen? Enkel bij maat L met de basisverhouding, niet bij film (0x29), panorama (0x1d) en alleen RAW
/// (daar zet de firmware zelf 3:2: het bestand is altijd het hele beeld).
pub unsafe fn geldt(b: usize) -> u32 {
    let s = st!(stand);
    if s != 0 && r32(b + MAAT) == 0 && r32(b + VERH) == s && r32(b + 0x10c) != 1 && !matches!(r32(b + MODE), 0x29 | 0x1d) { s } else { 0 }
}

/// Een regel van IMAGE SIZE wordt toegepast (ook al als voorvertoning, zodra de cursor erop komt).
#[no_mangle]
unsafe extern "C" fn kies(regel: u32) -> u32 {
    let s = if regel == EERSTE || regel == EERSTE + 1 { regel - EERSTE + 1 } else { 0 };
    st!(stand = s);
    if s != 0 { s - 1 } else { regel }
}
#[no_mangle]
unsafe extern "C" fn regel_nu(regel: u32) -> u32 { let s = geldt(LIVE); if s != 0 { EERSTE + s - 1 } else { regel } }
/// Kopie van de instellingen voor het scherm: 0x128b604 = maat, 0x128b610 = verhouding. 0 = niet van ons.
#[no_mangle]
unsafe extern "C" fn waarde_nu() -> u32 { let s = geldt(VAST); if s != 0 && r32(0x128_b604) == 0 && r32(0x128_b610) == s { EERSTE + s - 1 } else { 0 } }
/// Laag: breedte << 16 | hoogte, hoog: megapixels; 0 = niet van ons.
#[no_mangle]
unsafe extern "C" fn menu_maat() -> u64 {
    if waarde_nu() == 0 { return 0 }
    let (w, h) = maten_l(st!(stand));
    (((w * h + 500_000) / 1_000_000) as u64) << 32 | (w << 16 | h) as u64
}

// ---------- livebeeld ----------
/// Is de bouw met een beeldvullend 4:3-livebeeld (STAND.vol) en staat het livebeeld nu ook echt op 720x480 (0x13f4100 = hoogte, breedte)?
#[cfg(not(feature = "preview"))]
pub unsafe fn vol() -> bool { st!(vol) != 0 && r32(0x13f_4100) == 480 && r32(0x13f_4104) == 720 }
#[cfg(not(feature = "preview"))]
#[inline(always)]
pub unsafe fn groot() -> bool { geldt(LIVE) == 1 }
#[cfg(feature = "preview")]          // altijd een 4:3-preview: ook bij de andere verhoudingen
pub unsafe fn groot() -> bool { geldt(LIVE) == 1 || crate::preview::aan(LIVE) }
/// Met de preview strenger: ga je van het scherm recht naar de optische zoeker (+0x1b0 = 2), dan blijft de oude maat staan, maar er is geen livebeeld meer.
#[cfg(feature = "preview")]
pub unsafe fn vol() -> bool { st!(vol) != 0 && r32(0x13f_4100) == 480 && r32(0x13f_4104) == 720 && r32(VAST + 0x1b0) != 2 }
/// Na FUN_011d07f4(?, {hoogte, breedte}): maat waarop de sensorstraat het livebeeld schaalt. Scherm = 640x426; bij 4:3 vragen we 720x480, zodat 640x480 het
/// scherm vult. Kijkt naar de net gekozen instellingen: de vastgelegde volgen pas nadat de firmware het livebeeld al heeft omgezet. Zoeker (800x533), HDMI en film blijven zoals ze zijn. 720x480 past ruim in de buffers (960.000 bytes per beeld).
#[no_mangle]
unsafe extern "C" fn livemaat(m: usize) {
    if st!(vol) != 0 && r32(m) == 0x1aa && r32(m + 4) == 0x280 && r32(0x13f_41ac) != 1 && groot() { w32(m, 480); w32(m + 4, 720); }
}
/// Tabel met livevensters {x, y, breedte, hoogte, zwart boven, onder, links, rechts, 0}: rij 1/2 = scherm 16:9 en 3:2, 6/7 = zoeker.
#[no_mangle]
unsafe extern "C" fn venster(t: usize) {
    let s = geldt(VAST); if s == 0 { return }
    let z = |rij: usize, k: usize, v: u32| w32(t + rij * 36 + k * 4, v);
    if s == 1 { z(2, 6, 36); z(2, 7, 36); z(7, 6, 45); z(7, 7, 44); }          // 568 van 640, 711 van 800
    else { z(1, 1, 95); z(1, 3, 236); z(6, 1, 118); z(6, 3, 296); }
}
/// Vlak voor FUN_010ce860({adres, hoogte, breedte van de buffer, 4 x zwart (u16), hoogte, breedte, x, y van het venster, ..}): is deze buffer 720x480, dan
/// het midden ervan beeldvullend tonen (40 punten verder in elke regel). Kijkt naar de buffer zelf: bij het wisselen lopen er nog oude maten mee.
#[no_mangle]
unsafe extern "C" fn laag(p: usize) {
    if r32(p + 4) == 480 && r32(p + 8) == 720 {
        w32(p, r32(p).wrapping_add(80)); w32(p + 12, 0); w32(p + 16, 0); w32(p + 20, 480); w32(p + 24, 640); w32(p + 28, 0); w32(p + 32, 0);
    }
}
/// Hulplijnen (FRAMING GUIDELINE). FUN_01460984 kopieert vijf tabellen naar haar stapel (onder fp), rij = verhouding (1 = 3:2, 2 = 16:9), per lijn {x, y, breedte, hoogte} voor scherm
/// en elektronische zoeker, dan voor de optische zoeker. Stock gebruikt voor 16:9 de lijnen van 3:2; bij 4:3 en XPan zetten wij ze waar de foto ligt. Optische zoeker blijft stock.
#[cfg_attr(not(feature = "preview"), no_mangle)]          // met preview.rs is haar raster de ingang; die roept eerst deze op
pub unsafe extern "C" fn raster(fp: usize) {
    let s = geldt(VAST); if s == 0 || r32(r32(0x9d_5978) as usize + 0x3470) != 3 { return }       // 3 = opnamescherm
    let (x, y, w, h, d, e) = if s == 2 { (0, 95, 640, 236, 59, 118) } else if vol() { (0, 0, 640, 480, 121, 182) } else { (36, 0, 568, 427, 121, 160) };      // vlak van de foto, afstand bij 24 vakken en bij HD
    let zet = |t: usize, rij: usize, k: usize, a: i32, b: i32, c: i32, f: i32| { let p = fp - t + (s as usize * rij + 2 * k) * 8; w32(p, a as u32 | (b as u32) << 16); w32(p + 4, c as u32 | (f as u32) << 16); };
    let m = y + h / 2; let mut k = 0;
    while k < 5 {
        let q = k as i32;
        zet(0x260, 10, k, 77 + 121 * q, y, 77 + 121 * q, h);                                                    // 24 vakken, staand
        if k < 3 { zet(0x320, 6, k, x, m + d * (q - 1), w, m); }                                                 // 24 vakken, liggend
        if k < 2 {
            let (l, r) = (x + w * (q + 1) / 3, y + h * (q + 1) / 3);
            zet(0xa0, 4, k, l, y, l, h); zet(0x120, 4, k, x, r, w, r); zet(0x3a0, 4, k, x, m + e * (2 * q - 1), w, 0);      // 9 vakken staand en liggend, HD
        }
        k += 1;
    }
}
/// AF-kader op het scherm: linkerbovenhoek van de tekst ervoor (midden - 10) omrekenen van 640x426 naar het vergrote beeld.
#[no_mangle]
unsafe extern "C" fn af_midden(x: *mut i16, y: *mut i16) {
    if !vol() { return }
    let (cx, cy) = (*x as i32 + 10 - 320, *y as i32 + 10);
    *x = (320 + cx * 480 / 426 - 10) as i16; *y = (cy * 480 / 426 - 10) as i16;
}
#[cfg(not(feature = "preview"))]          // anders in preview.rs
#[no_mangle]
unsafe extern "C" fn af_maat() -> u32 { vol() as u32 }

/// Vlak van het terugkijkbeeld {x, y (kommagetallen), breedte | hoogte << 16}: zelfde uitsnede als het livevenster. 640 = scherm, 1280 = HDMI.
#[no_mangle]
unsafe extern "C" fn terugkijk(r: usize, inst: usize) {
    let (s, wh) = (geldt(inst), r32(r + 8));
    match (s, wh) {
        (1, 0x01aa_0280) => { w32(r, 0x4210_0000); w32(r + 8, 0x01aa_0238); }        // 36, 568 breed
        (1, 0x0354_0500) => { w32(r, 0x43c4_0000); w32(r + 8, 0x0354_0470); }        // 392, 1136 breed
        (2, 0x0168_0280) => { w32(r + 4, 0x42be_0000); w32(r + 8, 0x00ec_0280); }    // 95, 236 hoog
        (2, 0x02d0_0500) => { w32(r + 4, 0x4398_0000); w32(r + 8, 0x01d8_0500); }    // 304, 472 hoog
        _ => {}
    }
}

static mut KOPIE1: u32 = 0;
static mut KOPIE2: u32 = 0;
/// De firmware bewaart (0, 2) of herstelt (1, 3) haar instellingen; onze stand gaat mee, dus annuleren klopt vanzelf.
#[no_mangle]
unsafe extern "C" fn stand_kopie(wat: u32) {
    match wat { 0 => KOPIE1 = st!(stand), 1 => st!(stand = KOPIE1), 2 => KOPIE2 = st!(stand), _ => st!(stand = KOPIE2) }
}
#[no_mangle]
unsafe extern "C" fn kaart_gekoppeld(_: u32) { st!(kaart_nieuw = 1); }

/// Bewaarde instelling van de camera (FUN_00793048, leest alleen).
unsafe fn bewaard(p: u32) -> u32 { let f: unsafe extern "C" fn(u32, u32) -> u32 = core::mem::transmute(0x79_3048usize); f(p, 0) }
/// Staat de camera zelf op de maat waarop deze stand steunt?
pub unsafe fn past(s: u32) -> bool { bewaard(0x3a) == 0 && bewaard(0x3b) == s - 1 }
/// Is een ander deel van de kaart (recepten, menustijl, effecten) met zijn bestanden bezig?
unsafe fn anderen() -> bool {
    use crate::anderen::*; recepten_bezig() || stijl_leest() || effecten_bezig()
}
/// Elke ronde van hoofdtaak 1.
#[no_mangle]
unsafe extern "C" fn hoofdlus() {
    beeld();
    #[cfg(feature = "preview")]
    crate::preview::bijhouden();
    let l = st!(loopt);
    if l == 1 || l == 4 || r32(0x9d_16b8) != 0 { return }                        // kaart bezig, of er staat een menu open
    if l == 2 {
        st!(loopt = 3);
        let s = crate::kaart::gelezen();
        if st!(hersteld) == 0 { st!(hersteld = 2); if s != 0 && st!(stand) == 0 && past(s) { st!(stand = s); st!(hersteld = 1); } }
        return;
    }
    let s = st!(stand);
    if s != 0 && !past(s) { st!(stand = 0); }                                    // de camera kreeg intussen een andere maat (bijvoorbeeld RESET)
    if anderen() { return }
    if st!(kaart_nieuw) != 0 { if crate::kaart::vrij() { st!(kaart_nieuw = 0); crate::kaart::lezen(); } return }
    if l == 3 && crate::kaart::vrij() { crate::kaart::vastleggen(st!(stand)); }
}

// ---------- teksten, beelden en lijsten ----------
/// U+F056 = het teken L, U+F061 = 4:3 (beide van de firmware). In de dunne menustijl schrijven we gewone letters.
static TK: [[u16; 9]; 8] = [
    [0xf056, 0xf061, 0, 0, 0, 0, 0, 0, 0], [0xf056, 0x20, 0x58, 0x50, 0x41, 0x4e, 0, 0, 0],                          // kort: 4:3, XPAN
    [0xf056, 0x20, 0x20, 0xf061, 0, 0, 0, 0, 0], [0xf056, 0x20, 0x20, 0x58, 0x50, 0x41, 0x4e, 0, 0],                 // lang
    [0x4c, 0x20, 0x34, 0x3a, 0x33, 0, 0, 0, 0], [0x4c, 0x20, 0x58, 0x50, 0x61, 0x6e, 0, 0, 0],                       // dunne stijl, kort: L 4:3, L XPan
    [0x4c, 0x20, 0x20, 0x34, 0x3a, 0x33, 0, 0, 0], [0x4c, 0x20, 0x20, 0x58, 0x50, 0x61, 0x6e, 0, 0]];
/// Dunne stijl actief met het dunne hoofdfont geladen (font 5 = Latijns)?
unsafe fn dun() -> bool { r32(P::STARTER) == P::MERK_STARTER as u32 && r32(P::STARTER + P::ST_STAND) == 3 && r32(P::STIJL_FONT) == 1 && r32(0x9d_6778) == 5 }
/// Tekst-ID's die 3.82 nergens gebruikt: 0x387 kort 4:3, 0x389 kort XPan, 0x38a lang 4:3, 0x38b lang XPan. 0 = niet van ons.
#[no_mangle]
unsafe extern "C" fn tekst(id: u32) -> u32 {
    let n = match id { 0x387 => 0, 0x389 => 1, 0x38a => 2, 0x38b => 3, _ => return 0 };
    match TK.get(if dun() { n + 4 } else { n }) { Some(t) => t.as_ptr() as u32, None => 0 }
}
/// Beeld 0x690 (0x69f is in V4.2 een cijfer van STANDARD; een hele sluitertijd die 3.82 nergens meer noemt) wordt het woord "L XPan" voor de tegel in het Q-menu.
const RIJ: usize = 0x20_e190 + 12 * 0x690;
#[repr(C, align(8))]
pub struct Beeld(pub [u8; 5120]);
#[used]
#[no_mangle]
pub static XPANBEELD: Beeld = Beeld([0; 5120]);                    // vult onze/verhouding.py in (GVFF)
unsafe fn beeld() { if r32(RIJ) == 0x18_0028 && r32(RIJ + 8) == 0x1d_e1f4 { w32(RIJ + 8, addr_of!(XPANBEELD) as u32); w32(RIJ, 0x30_0050); } }
/// Optielijst {waarde, 0}, de twee tekstlijsten en de tegels van IMAGE SIZE, met onze twee regels achteraan.
#[used]
#[no_mangle]
pub static OPTIES: [[u32; 2]; 12] = [[0, 0], [1, 0], [2, 0], [3, 0], [4, 0], [5, 0], [6, 0], [7, 0], [8, 0], [9, 0], [10, 0], [0x7fff_fffe, 0]];
#[used]
#[no_mangle]
pub static KORT: [u32; 12] = [0x375, 0x377, 0x379, 0x37b, 0x37d, 0x37f, 0x381, 0x383, 0x385, 0x387, 0x389, 0xff00_0824];
#[used]
#[no_mangle]
pub static LANG: [u32; 12] = [0x374, 0x376, 0x378, 0x37a, 0x37c, 0x37e, 0x380, 0x382, 0x384, 0x38a, 0x38b, 0];
#[used]
#[no_mangle]
pub static TEGELS: [u32; 12] = [0xff00_077b, 0xff00_077a, 0xff00_0779, 0xff00_0780, 0xff00_077f, 0xff00_077e, 0xff00_0785, 0xff00_0784, 0xff00_0783, 0xff00_077c, 0xff00_0690, 0xff00_0824];

// ---------- kader in de optische zoeker ----------
/// Lichtkader {x0, y0, midden x, midden y, x1, y1}, vlak voor FUN_01461bd0 het tekent: kleiner rond het eigen midden. AF-veld en parallax rekenen met het oude kader.
#[no_mangle]
unsafe extern "C" fn kader(a: usize, b: usize) {
    let s = geldt(VAST); if s == 0 { return }
    for r in [a, b] {
        let k = if s == 1 { 0 } else { 4 };                                    // 4:3 = smaller, XPan = lager
        let (p, q) = (r32(r + k) as i32, r32(r + 16 + k) as i32); let (m, d) = (p + q, q - p);
        let d = if s == 1 { d * 8 / 9 } else { d * 1808 / 2760 };
        w32(r + k, ((m - d) / 2) as u32); w32(r + 16 + k, ((m + d) / 2) as u32);
    }
}
