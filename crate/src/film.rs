//! Extra filmsimulaties. Alles hier staat in STIJL.BIN; de ingangen (film.s) doen niets zolang dat bestand niet goedgekeurd is.
//! De camera zelf kent ze niet en krijgt ze nooit te zien: zij staat op PROVIA (kleur) of MONOCHROME, +Ye, +R, +G (ACROS). Onze keuze is een nummer 1 tot 9 ernaast, in het RAM en in
//! LAATSTE.BIN. Zonder kaart, of met een oudere, blijft dus een gewone film over. De kleur: als de camera haar 3x3, tooncurve en 2x2 voor een foto of het livebeeld ingevuld heeft,
//! rekenen wij die om (kleur()). Zo gelden Color, Highlight, Shadow, DR en Adobe RGB gewoon mee, en zijn er geen vrije presets of curveplaatsen nodig.
use crate::{fw, r32};
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
#[path = "filmdata.rs"] mod data;

pub struct Kleur { pub r: [i16; 9], pub som: [i16; 3], pub c: [i16; 4], pub h: [u16; 17] }
pub const N: u32 = 9;
/// Filmcode in de tabellen van de recepten: 0x20 + nummer. Gaat nooit naar de camera (film_echt in main.rs).
pub const CODE: u8 = 0x20;
/// Per nummer: opslagcode van de camera (ook haar rij in FILM SIMULATION), MODE_FSIM en de rij bij RAW CONVERSION.
static BAS: [u8; 10] = [0, 0, 0, 0, 0, 0, 6, 4, 3, 5];
static FSIM: [u8; 10] = [0, 0, 0, 0, 0, 0, 7, 9, 8, 10];
/// Stand voor alle delen, vast op 0x35040 (stijl/patch/dunne-ui/opname.rs leest hud en k3). nu = gekozen film, bkt = FILM 1-3 van FILM SIMULATION BKT.
#[repr(C, align(64))]
pub struct FilmStand { magic: u32, pub hud: u32, pub nu: u32, pub bkt: [u32; 3], k1: [u32; 4], k2: [u32; 4] }
#[no_mangle] #[link_section = ".mod_stand2"]
pub static mut FILMSTAND: FilmStand = FilmStand { magic: crate::plaatsen::MERK_FILMS as u32, hud: 0, nu: 0, bkt: [0; 3], k1: [0; 4], k2: [0; 4] };
const _: () = { let mut v = 1; while v < 10 { assert!(crate::film_echt(CODE + v) == BAS[v as usize]); v += 1; } };
#[repr(C)] pub struct Rij { r0: u32, r1: u32 }
macro_rules! fs { ($($v:tt)+) => { read_volatile(addr_of!(FILMSTAND.$($v)+)) }; }
unsafe fn w32(a: usize, v: u32) { write_volatile(a as *mut u32, v) }

// ---------- namen, beelden en lijsten ----------
/// Elke tekst krijgt een naam in deze module, zodat link-ver.ld ze in STIJL.BIN zet (zoals in blad.rs).
macro_rules! s { ($x:literal) => { { const L: usize = concat!($x, "\0").len(); static X: [u8; L] = rijtje(concat!($x, "\0").as_bytes()); X.as_ptr() } }; }
const fn rijtje<const L: usize>(t: &[u8]) -> [u8; L] { let mut r = [0; L]; let mut i = 0; while i < L { r[i] = t[i]; i += 1; } r }
#[repr(transparent)] pub struct P(*const u8);
unsafe impl Sync for P {}
#[no_mangle] pub static FILM_VOL: [P; 9] = [P(s!("Classic Neg.")), P(s!("Nostalgic Neg.")), P(s!("Eterna")), P(s!("Bleach Bypass")), P(s!("Reala Ace")), P(s!("Acros")), P(s!("Acros+Ye")), P(s!("Acros+R")), P(s!("Acros+G"))];
/// Rechterkant van een tekst: de lange namen staan links van de keuzelijst, zoals die van de camera; de korte aan de rand van het scherm.
#[inline(never)] pub unsafe fn rechts(p: u32) -> i32 { let mut i = 0; while i < 9 { if FILM_VOL[i].0 as u32 == p { return -480; } i += 1; } if r32(0x9d_1254) == 0x77_9294 { -580 } else { -620 } }          // 0x779294 = FILM SIMULATION BKT
static KORT: [P; 9] = [P(s!("Cl. Neg")), P(s!("Nostalgic")), P(s!("Eterna")), P(s!("Bleach")), P(s!("Reala")), P(s!("Acros")), P(s!("Acros Ye")), P(s!("Acros R")), P(s!("Acros G"))];
/// Eigen beeldnummers (stijl/py/gvffkunst.py, FILMX): de naam op het opnamescherm en in het vak van Q.
pub static HUD: [u16; 10] = [0, 0x718, 0x7a6, 0x7ab, 0x7bf, 0x7c4, 0x7c9, 0x4f5, 0x658, 0x6d7];
static QB: [u16; 9] = [0x7eb, 0x5f3, 0x7cd, 0x7d7, 0x49b, 0x49f, 0x467, 0x46b, 0x47b];
const RIJEN: usize = 20;                 // 10 van de camera, Classic Chrome, 9 van ons
const EIND: u32 = 0x7fff_fffe;
static CAM_RIJ: [u8; 11] = [0, 1, 2, 8, 7, 6, 4, 3, 5, 9, 10];
static RAW_RIJ: [u8; 11] = [0, 1, 2, 8, 7, 3, 5, 4, 6, 9, 10];
const fn lijst(t: &[u8; 11]) -> [[u32; 2]; RIJEN + 1] { let mut r = [[EIND, 0]; RIJEN + 1]; let mut i = 0; while i < RIJEN { r[i] = [if i < 11 { t[i] as u32 } else { i as u32 }, 0]; i += 1; } r }
#[no_mangle] pub static FILM_LIJST: [[u32; 2]; RIJEN + 1] = lijst(&CAM_RIJ);
#[no_mangle] pub static FILM_LIJST_RAW: [[u32; 2]; RIJEN + 1] = lijst(&RAW_RIJ);
/// Omrekentabel {opslagcode, -, MODE_FSIM} per rij van FILM SIMULATION en FILM 1-3; de onze geven de film waarop ze steunen. Terugzoeken vindt de eerste, dus die van de camera.
const fn codes() -> [[u32; 3]; RIJEN + 1] {
    let c: [[u8; 2]; 11] = [[0, 0], [2, 3], [1, 1], [3, 8], [4, 9], [5, 10], [6, 7], [11, 11], [12, 12], [7, 5], [13, 6]]; let mut r = [[0xffff; 3]; RIJEN + 1]; let mut i = 0;
    while i < RIJEN { let (a, b) = if i < 11 { (c[i][0], c[i][1]) } else { (BAS[i - 10], FSIM[i - 10]) }; r[i] = [a as u32, EIND, b as u32]; i += 1; } r
}
#[no_mangle] pub static FILM_CODES: [[u32; 3]; RIJEN + 1] = codes();
/// Filmcode per rij van RAW CONVERSION; bij MONOCHROME telt COLOR (raw_kies).
const fn rawcodes() -> [[u32; 3]; RIJEN + 1] { let c: [u8; 11] = [0, 5, 3, 6, 7, 8, 9, 6, 7, 10, 8]; let mut r = [[0xffff; 3]; RIJEN + 1]; let mut i = 0; while i < RIJEN { r[i] = [EIND, EIND, if i < 11 { c[i] as u32 } else { rawcode(i as u32 - 10) }]; i += 1; } r }
#[no_mangle] pub static FILM_CODES_RAW: [[u32; 3]; RIJEN + 1] = rawcodes();
const fn rawcode(v: u32) -> u32 { if v < 6 { 8 + v } else { 14 } }
/// Tabellen van de camera met de onze erachter: opnamemenu (keuzelijst en waarde), Q, bracketing (beeld en naam), RAW CONVERSION.
/// Plaats: leeg stuk van de lader, vlak voor dat van de recepten (onze/films.py keurt het).
const TAB: usize = crate::plaatsen::FILMTAB;
/// {verwijzing in de schermmodule, tabel}; de oude tabel staat er nog zoals de kaartmotor ze zette.
static VELD: [(u32, u8); 14] = [(0x142_99fc, 0), (0x142_bd98, 0), (0x14b_b0d0, 0), (0x142_9a00, 1), (0x142_bd9c, 1), (0x14b_b0d4, 1), (0x142_c55c, 2), (0x142_f350, 2),
    (0x142_ecac, 3), (0x142_ecc4, 3), (0x142_ecdc, 3), (0x142_ecb0, 4), (0x142_ecc8, 4), (0x142_ecb0 + 0x30, 4)];
const RAWVELD: usize = 0x142_ae18;
/// Bij het laden van de schermmodule, en zodra STIJL.BIN goedgekeurd is: lijsten en tabellen naar de onze laten wijzen.
#[inline(never)]
pub unsafe fn aan(module: bool) {
    if read_volatile(addr_of!(crate::blad::MODULE)) { scherm(); }
    if module { return; }
    let mut i = 0; while i < 2 * VOORN + 4 { w32(VOOR + 4 * i, 0); i += 1; }
    for a in [0x77_9ffcusize, 0x77_a544, 0x77_5e94, 0x77_9fe4, 0x77_8244] { w32(a + 20, addr_of!(FILM_LIJST) as u32); }
    w32(0x77_8d9c + 20, addr_of!(FILM_LIJST_RAW) as u32);
    for i in [0x3dusize, 0x3f, 0x40, 0x41] { w32(0x78_ba10 + 4 * i, addr_of!(FILM_CODES) as u32); }
    w32(0x78_bf58, addr_of!(FILM_CODES_RAW) as u32);
}
/// De tabellen in de schermmodule; enkel als die geladen is.
unsafe fn scherm() {
    let tab = |t: usize| TAB + 4 * RIJEN * t;
    let mut i = 0;
    while i < VELD.len() + 1 {
        let (a, t) = if i < VELD.len() { (VELD[i].0 as usize, VELD[i].1 as usize) } else { (RAWVELD, 5) };
        let oud = r32(a) as usize;
        if oud >= 0x9000 && oud < crate::plaatsen::EFFECTEN {          // een tabel van de kaartmotor; anders is de schermmodule nog niet geladen (dan doet blad_begin dit) of al klaar
            let mut k = 0; while k < 11 { w32(tab(t) + 4 * k, r32(oud + 4 * k)); k += 1; }
            k = 0; while k < 9 { w32(tab(t) + 4 * (11 + k), match t { 2 => 0xff00_0000 | QB[k] as u32, 4 => FILM_VOL[k].0 as u32, _ => KORT[k].0 as u32 }); k += 1; }
            w32(a, tab(t) as u32);
        }
        i += 1;
    }
    if r32(VELD[0].0 as usize) as usize == tab(0) { for a in [0x142_b834usize + 25, crate::scherm::INFO_GAP + 25] { crate::w8(a, RIJEN as u8); } }          // aantal rijen; enkel als de module er staat
}

// ---------- de keuze ----------
unsafe fn opslag(p: u32) -> u8 { let f: unsafe extern "C" fn(u32, u32) -> u32 = fw(0x79_3048); f(p, 0) as u8 }
/// Nummer uit een code van de recepten; 0 = een film van de camera.
fn nummer(c: u8) -> u32 { let v = c.wrapping_sub(CODE) as u32; if v <= N { v } else { 0 } }
/// Opslagcode van de camera -> die van ons.
#[inline(never)] pub unsafe fn code(c: u8) -> u8 { let v = fs!(nu); if v != 0 && v <= N && BAS[v as usize] == c { CODE + v as u8 } else { c } }
#[inline(never)] pub unsafe fn zet_nr(v: u32) { let v = if v > N { 0 } else { v }; write_volatile(addr_of_mut!(FILMSTAND.nu), v); write_volatile(addr_of_mut!(FILMSTAND.hud), if v == 0 { 0 } else { 0xff00_0000 | HUD[v as usize] as u32 }); }
#[inline(never)] pub unsafe fn zet(c: u8) { zet_nr(nummer(c)) }
/// De camera bewaart (0, 2) of herstelt (1, 3) haar instellingen: onze keuzes gaan mee.
#[inline(never)] pub unsafe fn kopie(wat: u32) {
    let p = if wat < 2 { addr_of_mut!(FILMSTAND.k1) } else { addr_of_mut!(FILMSTAND.k2) } as usize; let n = addr_of!(FILMSTAND.nu) as usize;
    if wat & 1 == 0 { crate::kopie(p, n, 16); } else { crate::kopie(n, p, 16); zet_nr(fs!(nu)); }
}
/// Hoofdlus, zonder open menu: ging de camera zelf naar een andere film, dan telt die. true = er is iets gewijzigd.
#[inline(never)] pub unsafe fn nazien() -> bool {
    let mut w = false;
    if fs!(nu) != 0 && opslag(0x3d) != BAS[fs!(nu) as usize] { zet_nr(0); w = true; }
    // Na het aanzetten staat het livebeeld er al voor wij onze keuze van de kaart kennen: de camera haar instellingen opnieuw laten doorgeven (zoals shift_doorgeven in main.rs), hoogstens 20 keer, om de 2 s, en nooit in de eerste 2 s: te vroeg verstoort het opstarten (gedeeld/klok.rs).
    let v = toon();
    // Zwart-wit telt niet in Movie en Panorama. Naar zo'n stand gaan is geen nieuwe keuze: de camera stelt haar livebeeld dan zelf opnieuw in. Vragen we het er midden in, dan valt ze terug op de vorige stand. Dus enkel vragen als er echt iets gekozen is, en klaar is klaar.
    #[cfg(feature = "zwartwit")] { let k = fs!(nu) | (crate::anderen::zwartwit() as u32) << 8; if k != r32(GEVRAAGD) { w32(GEVRAAGD, k); w32(KEREN, 20); } if v == r32(GETOOND) { w32(KEREN, 0); } }
    #[cfg(not(feature = "zwartwit"))] if v != r32(GEVRAAGD) { w32(GEVRAAGD, v); w32(KEREN, 20); }
    if v != r32(GETOOND) && r32(KEREN) != 0 && r32(0x9c_f4b0) == 3 {
        tikken!(t);
        if t.wrapping_sub(r32(TOEN)) >= crate::klok::ms(2000) { w32(TOEN, t); w32(KEREN, r32(KEREN) - 1); let f: unsafe extern "C" fn() -> i32 = fw(0xef_5eec); f(); }
    }
    let mut i = 0; while i < 3 { let v = fs!(bkt[i]); if v != 0 && opslag(0x3f + i as u32) != BAS[v as usize] { write_volatile(addr_of_mut!(FILMSTAND.bkt[i]), 0); w = true; } i += 1; }
    w
}
/// LAATSTE.BIN, byte 55, 58 en 59 (56 en 57 vult main.rs: de film van voor en in het recept)
#[inline(never)] pub unsafe fn bewaar(d: usize) { crate::w8(d + 55, fs!(nu) as u8); crate::w8(d + 58, (fs!(bkt[0]) | fs!(bkt[1]) << 4) as u8); crate::w8(d + 59, fs!(bkt[2]) as u8); }
#[inline(never)] pub unsafe fn terug(d: usize) {
    zet_nr(crate::b(d + 55) as u32); let (x, y) = (crate::b(d + 58) as u32, crate::b(d + 59) as u32);
    for (i, v) in [(0, x & 15), (1, x >> 4), (2, y)] { write_volatile(addr_of_mut!(FILMSTAND.bkt[i]), if v > N { 0 } else { v }); }
    kopie(0); kopie(2); nazien();
}
/// Begin van FUN_00f22e00(instelling, rij): een keuze toepassen, ook bij het bladeren. Onze rij wordt die van de film waarop ze steunt.
#[no_mangle]
pub unsafe extern "C" fn film_kies(f: *mut Rij) -> u32 {
    let r = (*f).r1; let v = if r > 10 && r < RIJEN as u32 { r - 10 } else { 0 }; let i = (*f).r0.wrapping_sub(0x3f);
    if (*f).r0 == 0x3d { zet_nr(v); } else if i < 3 { write_volatile(addr_of_mut!(FILMSTAND.bkt[i as usize]), v); } else { return 0; }
    if v != 0 { (*f).r1 = BAS[v as usize] as u32; } 0
}
/// Een instelling bewaren; code 0x1affffff = haar beginwaarde, bij Reset. PROVIA is ook de film waarop vijf van de onze steunen, dus dit moeten we weten.
#[no_mangle]
pub unsafe extern "C" fn film_reset(p: u32, code: u32) { if code != 0x1aff_ffff { return; } let i = p.wrapping_sub(0x3f); if p == 0x3d { zet_nr(0); } else if i < 3 { write_volatile(addr_of_mut!(FILMSTAND.bkt[i as usize]), 0); } }
/// Begin van FUN_00f10e58(instelling, rij): hetzelfde bij RAW CONVERSION. Het blok van dat scherm (0x9d4d28) heeft een filmcode en COLOR; onze film heeft code 9 tot 14, die de camera als PROVIA leest.
#[no_mangle]
pub unsafe extern "C" fn film_raw(f: *mut Rij) -> u32 {
    let r = (*f).r1; if (*f).r0 != 0x152 || r < 11 || r >= RIJEN as u32 { return 0; }
    let v = r - 10; w32(BLOK + 8, rawcode(v)); let k = r32(BLOK + 0x1c);
    if v > 5 { w32(BLOK + 0x1c, KLEUR_RAW[v as usize - 6] as u32); } else if k.wrapping_sub(6) < 5 { w32(BLOK + 0x1c, 0); }
    1
}
const BLOK: usize = 0x9d_4d28;
static KLEUR_RAW: [u8; 4] = [6, 8, 7, 9];          // COLOR van MONOCHROME, +Ye, +R, +G
fn acros(k: u32) -> u32 { match k { 7 => 8, 8 => 7, 9 => 9, _ => 6 } }
unsafe fn raw_nu() -> u32 { let (c, k) = (r32(BLOK + 8), r32(BLOK + 0x1c)); if c > 8 && c < 14 { c - 8 } else if c == 14 && k.wrapping_sub(6) < 4 { acros(k) } else { 0 } }
/// Rij van de cursor (haak cursor_bepalen).
#[inline(never)]
pub unsafe fn cursor(p: u32) -> Option<u32> {
    let v = if p == 0x152 { raw_nu() } else { let (v, q) = match p { 0x3d => (fs!(nu), 0x3d), 0x3f..=0x41 => (fs!(bkt[p as usize - 0x3f]), p), _ => return None }; if v != 0 && opslag(q) == BAS[v as usize] { v } else { 0 } };
    if v != 0 { Some(10 + v) } else { None }
}
/// Plaats van de filmwaarde in de teksttabellen (opnamemenu en Q); 0 = laat het aan de camera.
#[no_mangle]
pub unsafe extern "C" fn film_waarde() -> u32 { let v = fs!(nu); if v != 0 && r32(0x128_b054 + 0x5f8) == FSIM[v as usize] as u32 { 10 + v } else { 0 } }

// ---------- de foto ----------
/// Eigen woord in de gegevens van een foto (zie MERK_PLAATS in ruis.rs): bits 0-3 de film van deze foto, 4-15 FILM 1-3 van een bracketing. Gaat mee in de RAF. Zonder onze film: nul.
const PLEK: usize = crate::plaatsen::CTX_FILM;
const MERK: u32 = 0x5846_0000;
unsafe fn van_foto(c: usize) -> u32 { if c < 0x10_0000 { return 0; } let w = r32(c + PLEK);
    let v = if w & 0xffff_0000 == MERK { w & 15 } else if r32(c + 0x1478) == 0x1d { fs!(nu) } else { return 0 };          // 0x1d = Panorama: enkel het eerste beeld krijgt een begin (film_begin)
     if past(v, r32(c + 0x1570)) { v } else { 0 } }
/// Hoort MODE_FSIM bij de film waarop nummer v steunt? RAW CONVERSION gebruikt 4 voor MONOCHROME.
fn past(v: u32, fsim: u32) -> bool { v != 0 && v <= N && (FSIM[v as usize] as u32 == fsim || (v == 6 && fsim == 4)) }
/// Eerste stap van een foto: vastleggen wat er gekozen is.
#[inline(never)] #[no_mangle]
pub unsafe extern "C" fn film_begin(c: usize) {
    let w = if r32(c + 0x1470) == 6 { let (x, y, z) = (fs!(bkt[0]), fs!(bkt[1]), fs!(bkt[2])); x | x << 4 | y << 8 | z << 12 } else { fs!(nu) };
    w32(c + PLEK, if w != 0 { MERK | w } else { 0 });
}
/// 0x1062e04: volgende foto van een filmbracketing; i = plaats van haar film in de gegevens van de foto.
#[no_mangle]
pub unsafe extern "C" fn film_volg(c: usize, i: usize) {
    let i = i.wrapping_sub(0x59e); let w = r32(c + PLEK); if w & 0xffff_0000 != MERK || i > 2 { return; }
    w32(c + PLEK, w & !15 | w >> (4 + 4 * i) & 15);
}
/// 0x10a59f8: de film van een RAW CONVERSION.
#[no_mangle]
pub unsafe extern "C" fn film_conv(c: usize) { let v = raw_nu(); w32(c + PLEK, if v != 0 { MERK | v } else { 0 }); }

// ---------- de kleur ----------
/// Voor welke film vult de camera nu welk blok {adres van de context, nummer}? Er zijn er vijf: twee voor het livebeeld en de opname, twee voor het ontwikkelen, een voor het scherm.
const VOOR: usize = TAB + 6 * 4 * RIJEN; const VOORN: usize = 8;
/// Film waarmee het livebeeld het laatst ingesteld is, de laatste die we zelf vroegen, en hoe vaak nog.
const GETOOND: usize = VOOR + 64; const GEVRAAGD: usize = GETOOND + 4; const KEREN: usize = GETOOND + 8; const TOEN: usize = GETOOND + 12;
const _: () = assert!(GETOOND == VOOR + 8 * VOORN && TOEN + 4 == crate::plaatsen::FILMTAB_EINDE && crate::plaatsen::FILMTAB_EINDE <= crate::plaatsen::FILMRUIM);          // zes tabellen van RIJEN woorden, dan de contexten en vier tellers; aan() wist wat na de tabellen komt
/// FUN_00f935b8(nieuw, oud): is de film gewijzigd? De opnametaak stuurt enkel wijzigingen door naar het livebeeld, en ziet twee van onze films op PROVIA als gelijk.
#[no_mangle] pub unsafe extern "C" fn film_anders(f: *mut Rij) -> u32 { if toon() == r32(GETOOND) { return 0; } (*f).r0 = 1; 1 }
/// Laatste stap (a_fx_nieuw): moet het livebeeld opnieuw ingesteld worden? FUN_010c4fb4 vergelijkt daarna met de film die het laatst getoond werd (0x13a0988); die maken we ongeldig.
#[no_mangle] pub unsafe extern "C" fn film_nieuw() -> u32 { if toon() == r32(GETOOND) { return 0; } w32(0x13a_0988, !0); 1 }
/// FUN_00f38848(context, MODE_FSIM): de camera zegt welke film de context krijgt. foto = adres van de foto + 0x2bd4, 0 = livebeeld.
#[no_mangle]
pub unsafe extern "C" fn film_context(ctx: u32, fsim: u32, foto: usize) {
    let v = if foto != 0 { van_foto(foto.wrapping_sub(0x2bd4)) } else { let v = toon(); w32(GETOOND, v);
        #[cfg(feature = "zwartwit")] if v & ZW != 0 { zonder_tint(ctx); let w = v & !ZW; ZW | if past(w, fsim) { w } else { 0 } } else if past(v, fsim) { v } else { 0 }
        #[cfg(not(feature = "zwartwit"))] if past(v, fsim) { v } else { 0 } };
    let mut i = 0; while i < VOORN - 1 && r32(VOOR + 8 * i) != ctx && r32(VOOR + 8 * i) != 0 { i += 1; }
    let p = VOOR + 8 * i; w32(p + 4, v); w32(p, ctx);
}
/// View in black & white (crate/src/film.rs, onze/peak.py): enkel het livebeeld, dus enkel een context zonder foto. Niet in Movie (0x29) en Panorama (0x1d).
#[cfg(feature = "zwartwit")] const ZW: u32 = 0x100;
/// Wat het livebeeld moet tonen: onze film, en met ZW erbij in zwart-wit.
#[cfg(feature = "zwartwit")] unsafe fn toon() -> u32 { fs!(nu) | if crate::anderen::zwartwit() && !matches!(r32(0x9c_b300), 0x1d | 0x29) { ZW } else { 0 } }
#[cfg(not(feature = "zwartwit"))] #[inline(always)] unsafe fn toon() -> u32 { fs!(nu) }
/// Soort film op +0xc4 van een context: 2 = zonder kleur, 3 = SEPIA (zelfde 3x3, curve en 2x2, met een vaste tint erbij): die krijgt bij zwart-wit geen tint.
#[cfg(feature = "zwartwit")] unsafe fn zonder_tint(ctx: u32) { if r32(ctx as usize + 0xc4) == 3 { w32(ctx as usize + 0xc4, 2); } }
unsafe fn h(a: usize) -> *mut u16 { a as *mut u16 }
unsafe fn s13(a: usize) -> i32 { let v = read_volatile(h(a)) as i32; (v & 0xfff) - (v & 0x1000) }
unsafe fn z13(a: usize, v: i32) { let v = if v > 4095 { 4095 } else if v < -4096 { -4096 } else { v }; write_volatile(h(a), v as u16); }
/// Na FUN_00f338f8 (soort 0: 3x3 op +0x14), 00f32808 (1: curve van 28 punten op +0x5a), 00f2dcfc (2: 2x2 op +0x26) en 00f31568 (3: 2x2 op +0x14).
#[no_mangle]
pub unsafe extern "C" fn film_kleur(ctx: u32, uit: usize, soort: u32) {
    let mut v = 0; let mut i = 0; while i < VOORN { let p = VOOR + 8 * i; if r32(p) == ctx { v = r32(p + 4); break; } i += 1; }
    #[cfg(feature = "zwartwit")] if v & ZW != 0 {          // zoals 3.82 zelf bij MONOCHROME: 2x2 op nul, dus geen Cr en Cb; 3x3 en curve, en dus de helderheid, blijven die van de film
        if soort > 1 { let m = uit + if soort == 2 { 0x26 } else { 0x14 }; let mut i = 0; while i < 4 { write_volatile(h(m + 2 * i), 0); i += 1; } return; }
        v &= !ZW;
    }
    if v == 0 || v > N || r32(ctx as usize + 0xc4) != if v > 5 { 2 } else { 0 } { return; }
    let k = &data::KLEUREN[if v > 5 { 5 } else { v as usize - 1 }];
    match soort {
        0 => { if v > 5 { return; } let m = uit + 0x14; let mut o = [0i32; 9]; let mut r = 0;
            while r < 3 { let mut t = 0; let mut c = 0;
                while c < 3 { let mut q = 0; let mut j = 0; while j < 3 { q += k.r[3 * r + j] as i32 * s13(m + 2 * (3 * j + c)); j += 1; } o[3 * r + c] = (q + 2048) >> 12; t += o[3 * r + c]; c += 1; }
                o[3 * r + 1] += k.som[r] as i32 - t; r += 1; }
            r = 0; while r < 9 { z13(m + 2 * r, o[r]); r += 1; } }
        1 => { let mut i = 1; while i < 28 { let a = uit + 0x5a + 2 * i; let w = read_volatile(h(a)); let x = (w & 0x3fff) as i32; let q = (x >> 10) as usize; let (p, n) = (k.h[q] as i32, k.h[q + 1] as i32);
            let y = p + (((n - p) * (x & 1023) + 512) >> 10); write_volatile(h(a), w & 0xc000 | if y > 16383 { 16383 } else { y as u16 }); i += 1; } }
        _ => { if v > 5 { return; } let m = uit + if soort == 2 { 0x26 } else { 0x14 };          // volgorde in het blok: m00 m01 m11 m10
            let (a, b, d, c) = (s13(m), s13(m + 2), s13(m + 4), s13(m + 6)); let f = |i: usize, x: i32, y: i32| (k.c[i] as i32 * x + k.c[i + 1] as i32 * y + 2048) >> 12;
            let (p, q, r, s) = (f(0, a, c), f(0, b, d), f(2, a, c), f(2, b, d)); z13(m, p); z13(m + 2, q); z13(m + 4, s); z13(m + 6, r); }
    }
}

// ---------- EXIF en weergave ----------
/// Codes van Fujifilm zelf (exiftool, tag 0x1401 FilmMode): zo weet elk programma welke film het is.
static MODE: [u16; 6] = [0, 0x800, 0xa00, 0x700, 0x900, 0xb00];
#[no_mangle] pub unsafe extern "C" fn film_exif(f: *mut Rij) -> u32 { let v = van_foto((*f).r0 as usize); if v == 0 || v > 5 { return 0; } (*f).r0 = MODE[v as usize] as u32; 1 }
/// FUN_01092cd4(foto, blok), tag 0x1424 = oudere filmcode: bij een kleurenfilm van ons weglaten, zoals de camera bij PRO Neg. en Classic Chrome doet. Anders stond er PROVIA.
#[no_mangle] pub unsafe extern "C" fn film_exifoud(f: *mut Rij) -> u32 { let v = van_foto((*f).r0 as usize); if v == 0 || v > 5 { return 0; } write_volatile(((*f).r1 + 0x104) as *mut u16, 0xffff); 1 }
/// Tag 0x1003: ACROS, +R, +Ye en +G zijn 0x500 tot 0x503.
#[no_mangle] pub unsafe extern "C" fn film_exifkleur(f: *mut Rij) -> u32 { let v = van_foto((*f).r0 as usize); if v < 6 { return 0; } (*f).r0 = match v { 7 => 0x502, 8 => 0x501, 9 => 0x503, _ => 0x500 }; 1 }
/// De lezers in module 0x44: FilmMode -> onze filmcode, of -1 zoals de camera.
#[no_mangle] pub extern "C" fn film_lees(m: u32) -> u32 { let mut i = 1; while i < 6 { if MODE[i] as u32 == m { return 8 + i as u32; } i += 1; } !0 }
/// Naam bij weergave: c = filmcode + 1 (0x128b7bc).
#[no_mangle] pub unsafe extern "C" fn film_naam(c: u32, kort: u32) -> u32 {
    let v = match c.wrapping_sub(9) { v @ 1..=5 => v, 6 => acros(r32(0x128_b054 + 0x748)), _ => return 0 } as usize - 1;
    if kort != 0 { KORT[v].0 as u32 } else { FILM_VOL[v].0 as u32 }
}
/// Vervolg als de naam niet van ons is: de stukjes van Classic Chrome (WeergaveFilm), ingevuld door onze/films.py.
#[no_mangle] pub static mut FX_VERDER: [u32; 2] = [0; 2];
