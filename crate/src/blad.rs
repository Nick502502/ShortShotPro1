//! Recepten bewerken op de camera. Kenmerk `bewerk`.
//! 3.82 heeft al een blad voor EDIT/SAVE CUSTOM SETTING: menu 0x2b, scherm 0x15, zes regels per bladzijde, keuzelijsten en de vraag "bewaren?".
//! Wij hangen er eigen menuknopen in. Elke plaats waar dat blad naar het CUSTOM-geheugen of NAND zou schrijven, vangen wij af zolang het om een
//! van onze knopen gaat (ons_blad). Een recept staat dus enkel in het RAM en op de kaart.
use crate::{b, fw, gelijk, is_lijst, kaart, kopie, nu, r32, recept, scherm, st, w8, Frame, Keuze, BANK, KAARTBANK, KEUZE, LIJST, NAMEN, PLAATS};
use crate::plaatsen as P;
use crate::recept::{LAAT, MAXN, N, PAR, REC};
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};

const DESC: usize = 0x9d_1254;       // menuknoop die nu open is
const CURSOR: usize = 0x9d_1258;
const EIND: u32 = 0x7fff_fffe;
const K: i8 = LAAT;

// ---------- velden ----------
/// Een instelling: plaats in het recept, waarden in de volgorde van de lijst, teksten in de keuzelijst en op het blad (tekstnummer van de camera, of een eigen tekst).
#[repr(C)]
struct Veld { off: u32, codes: &'static [i8], lijst: &'static [T], blad: &'static [T] }
#[derive(Clone, Copy)]
#[repr(C)]
pub union T { n: u32, s: *const u8 }
unsafe impl Sync for T {}
unsafe impl Sync for Veld {}
const fn n(x: u32) -> T { T { n: x } }
/// Elke tekst krijgt een naam in deze module, zodat link-ver.ld ze bij het blad in STIJL.BIN zet.
macro_rules! s { ($x:literal) => { { const L: usize = concat!($x, "\0").len(); static X: [u8; L] = rijtje(concat!($x, "\0").as_bytes()); T { s: X.as_ptr() } } }; }
const fn rijtje<const L: usize>(t: &[u8]) -> [u8; L] { let mut r = [0; L]; let mut i = 0; while i < L { r[i] = t[i]; i += 1; } r }

#[cfg(not(feature = "films"))] static FILM: [i8; 12] = [K, 0, 2, 1, 13, 12, 11, 6, 4, 3, 5, 7];
#[cfg(feature = "films")] static FILM: [i8; 21] = [K, 0, 2, 1, 13, 12, 11, 6, 4, 3, 5, 7, 33, 34, 35, 36, 37, 38, 39, 40, 41];          // achteraan de onze (film.rs)
#[cfg(feature = "films")] static FILM_L: [T; 21] = [s!("Keep"), n(0x322), n(0x325), n(0x328), s!("Classic Chrome"), n(0x32b), n(0x32e), n(0x331), n(0x338), n(0x335), n(0x33b), n(0x33e),
    s!("Classic Neg."), s!("Nostalgic Neg."), s!("Eterna"), s!("Bleach Bypass"), s!("Reala Ace"), s!("Acros"), s!("Acros+Ye"), s!("Acros+R"), s!("Acros+G")];
#[cfg(not(feature = "films"))] static FILM_L: [T; 12] = [s!("Keep"), n(0x322), n(0x325), n(0x328), s!("Classic Chrome"), n(0x32b), n(0x32e), n(0x331), n(0x338), n(0x335), n(0x33b), n(0x33e)];
#[cfg(feature = "films")] static FILM_B: [T; 21] = [s!("Keep"), n(0x422), n(0x423), n(0x424), s!("Chrome"), n(0x425), n(0x426), n(0x427), n(0x429), n(0x428), n(0x42a), n(0x42b),
    s!("Cl. Neg"), s!("Nostalgic"), s!("Eterna"), s!("Bleach"), s!("Reala"), s!("Acros"), s!("Acros Ye"), s!("Acros R"), s!("Acros G")];
#[cfg(not(feature = "films"))] static FILM_B: [T; 12] = [s!("Keep"), n(0x422), n(0x423), n(0x424), s!("Chrome"), n(0x425), n(0x426), n(0x427), n(0x429), n(0x428), n(0x42a), n(0x42b)];
static EFFECT: [i8; 4] = [0, 3, 1, 2];
static EFFECT_T: [T; 4] = [s!("Keep"), s!("Off"), s!("Weak"), s!("Strong")];
static DR: [i8; 5] = [K, 0, 1, 2, 3];
static DR_L: [T; 5] = [s!("Keep"), n(0x343), n(0x345), n(0x347), n(0x349)];
static DR_B: [T; 5] = [s!("Keep"), n(0x41c), n(0x41e), n(0x41f), n(0x420)];
static ISO: [i8; 17] = [K, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0];
static ISO_L: [T; 17] = [s!("Keep"), n(0x3ca), n(0x3c8), n(0x3c6), n(0x3c4), n(0x3c2), n(0x3c0), n(0x3be), n(0x3bc), n(0x3ba), n(0x3b8), n(0x3b6), n(0x3b4), n(0x3b2), n(0x3b0), n(0x3ae), n(0x3ac)];
static ISO_B: [T; 17] = [s!("Keep"), n(0x413), n(0x412), n(0x411), n(0x410), n(0x40f), n(0x40e), n(0x40d), n(0x40c), n(0x40b), n(0x40a), n(0x409), n(0x408), n(0x407), n(0x406), n(0x405), n(0x404)];
static WB: [i8; 11] = [K, 0, 9, 8, 1, 2, 3, 4, 5, 6, 7];
static WB_L: [T; 11] = [s!("Keep"), n(0x23e), n(0x252), n(0x258), n(0x240), n(0x243), n(0x246), n(0x249), n(0x24c), n(0x24f), n(0x255)];
static WB_B: [T; 11] = [s!("Keep"), n(0x42d), n(0x42e), n(0x436), n(0x42f), n(0x430), n(0x431), n(0x432), n(0x433), n(0x434), n(0x435)];
static SHIFT: [i8; 19] = [9, 8, 7, 6, 5, 4, 3, 2, 1, 0, -1, -2, -3, -4, -5, -6, -7, -8, -9];
static SHIFT_T: [T; 19] = [s!("+9"), s!("+8"), s!("+7"), s!("+6"), s!("+5"), s!("+4"), s!("+3"), s!("+2"), s!("+1"), s!("0"), s!("-1"), s!("-2"), s!("-3"), s!("-4"), s!("-5"), s!("-6"), s!("-7"), s!("-8"), s!("-9")];
static KELVIN: [i8; 31] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30];
static KELVIN_T: [T; 31] = [s!("10000K"), s!("9100K"), s!("8300K"), s!("7700K"), s!("7100K"), s!("6700K"), s!("6300K"), s!("5900K"), s!("5600K"), s!("5300K"), s!("5000K"), s!("4800K"), s!("4500K"), s!("4300K"), s!("4200K"), s!("4000K"),
    s!("3800K"), s!("3700K"), s!("3600K"), s!("3400K"), s!("3300K"), s!("3200K"), s!("3100K"), s!("3000K"), s!("2950K"), s!("2850K"), s!("2800K"), s!("2700K"), s!("2650K"), s!("2550K"), s!("2500K")];
static STAP: [i8; 6] = [K, 2, 1, 0, -1, -2];
static KLEUR_L: [T; 6] = [s!("Keep"), n(0x34c), n(0x34e), n(0x350), n(0x352), n(0x354)];
static KLEUR_B: [T; 6] = [s!("Keep"), n(0x438), n(0x439), n(0x43a), n(0x43b), n(0x43c)];
static SCHERP_L: [T; 6] = [s!("Keep"), n(0x2a4), n(0x2a6), n(0x2a8), n(0x2aa), n(0x2ac)];
static SCHERP_B: [T; 6] = [s!("Keep"), n(0x444), n(0x445), n(0x446), n(0x447), n(0x448)];
static LICHT_L: [T; 6] = [s!("Keep"), n(0x2af), n(0x2b1), n(0x2b3), n(0x2b5), n(0x2b7)];
static LICHT_B: [T; 6] = [s!("Keep"), n(0x44a), n(0x44b), n(0x44c), n(0x44d), n(0x44e)];
static SCHAD_L: [T; 6] = [s!("Keep"), n(0x2ba), n(0x2bc), n(0x2be), n(0x2c0), n(0x2c2)];
static SCHAD_B: [T; 6] = [s!("Keep"), n(0x450), n(0x451), n(0x452), n(0x453), n(0x454)];
#[cfg(not(feature = "ruisuit"))] static RUIS_L: [T; 6] = [s!("Keep"), n(0x2c5), n(0x2c7), n(0x2c9), n(0x2cb), n(0x2cd)];
#[cfg(feature = "ruisuit")] static RUIS_L: [T; 7] = [s!("Keep"), n(0x2c5), n(0x2c7), n(0x2c9), n(0x2cb), n(0x2cd), n(0x2d2)];
#[cfg(not(feature = "ruisuit"))] static RUIS_B: [T; 6] = [s!("Keep"), n(0x456), n(0x457), n(0x458), n(0x459), n(0x45a)];
#[cfg(feature = "ruisuit")] static RUIS_B: [T; 7] = [s!("Keep"), n(0x456), n(0x457), n(0x458), n(0x459), n(0x45a), s!("Off")];
#[cfg(feature = "ruisuit")] static RUIS_C: [i8; 7] = [K, 2, 1, 0, -1, -2, recept::RUIS_UIT];          // Off, zie recept.rs
static VRAAG: [i8; 2] = [0, 1];
static NAAM_C: [i8; NTEKENS] = [0; NTEKENS];
/// Letters voor een naam, in de volgorde van de lijst; LETTERS en LETTER_T vult blad_begin.
const NTEKENS: usize = 73;
static REST: [u8; 10] = *b"-.,'&+/()!";
static mut LETTERS: [[u8; 2]; NTEKENS] = [[0; 2]; NTEKENS];
static mut LETTER_T: [T; NTEKENS] = [n(0); NTEKENS];
static WIS_L: [T; 2] = [n(0x400), s!("Delete")];          // 0x400 = CANCEL van de camera
static KOPIE_L: [T; 2] = [n(0x400), s!("Copy")];

/// Regels van het blad na SAVE CURRENT SETTINGS, zes per bladzijde. Titel = tekstnummer van de camera (35 talen) of eigen tekst.
const RIJEN: usize = 17;
const R_NAAM: usize = 14;
const R_KOPIE: usize = 15;
const R_WIS: usize = 16;
#[no_mangle]
static VELDEN: [Veld; RIJEN] = [
    Veld { off: 24, codes: &FILM, lijst: &FILM_L, blad: &FILM_B },
    Veld { off: 44, codes: &EFFECT, lijst: &EFFECT_T, blad: &EFFECT_T },
    Veld { off: 42, codes: &EFFECT, lijst: &EFFECT_T, blad: &EFFECT_T },
    Veld { off: 25, codes: &DR, lijst: &DR_L, blad: &DR_B },
    Veld { off: 35, codes: &ISO, lijst: &ISO_L, blad: &ISO_B },
    Veld { off: 26, codes: &WB, lijst: &WB_L, blad: &WB_B },
    Veld { off: 28, codes: &SHIFT, lijst: &SHIFT_T, blad: &SHIFT_T },
    Veld { off: 29, codes: &SHIFT, lijst: &SHIFT_T, blad: &SHIFT_T },
    Veld { off: 27, codes: &KELVIN, lijst: &KELVIN_T, blad: &KELVIN_T },
    Veld { off: 30, codes: &STAP, lijst: &KLEUR_L, blad: &KLEUR_B },
    Veld { off: 31, codes: &STAP, lijst: &SCHERP_L, blad: &SCHERP_B },
    Veld { off: 32, codes: &STAP, lijst: &LICHT_L, blad: &LICHT_B },
    Veld { off: 33, codes: &STAP, lijst: &SCHAD_L, blad: &SCHAD_B },
    #[cfg(not(feature = "ruisuit"))] Veld { off: 34, codes: &STAP, lijst: &RUIS_L, blad: &RUIS_B },
    #[cfg(feature = "ruisuit")] Veld { off: 34, codes: &RUIS_C, lijst: &RUIS_L, blad: &RUIS_B },
    Veld { off: 0, codes: &NAAM_C, lijst: &[], blad: &[] },
    Veld { off: 0, codes: &VRAAG, lijst: &KOPIE_L, blad: &[] },
    Veld { off: 0, codes: &VRAAG, lijst: &WIS_L, blad: &[] },
];
#[no_mangle]
static TITELS: [T; RIJEN] = [n(0x421), s!("Grain"), s!("Halation"), n(0x41b), n(0x401), n(0x42c), s!("WB shift R"), s!("WB shift B"), s!("Color temp."), n(0x437), n(0x443), n(0x449), n(0x44f), n(0x455), s!("Rename"), s!("Copy recipe"), s!("Delete recipe")];
const STREEP: T = s!("-");

// ---------- tabellen voor de camera ----------
/// Menuknopen {menu 0x2b, parameter, zichtbare rijen, 0, ouder, lijst}: het blad, de vraag "bewaren?" en een keuzelijst per regel.
#[no_mangle]
pub static mut KNOPEN: [[u32; 6]; 2 + RIJEN] = [[0; 6]; 2 + RIJEN];
static mut BLADLIJST: [[u32; 2]; RIJEN + 2] = [[0; 2]; RIJEN + 2];
/// Een lijst voor alle keuzelijsten: waarden lopen af, dus een korte lijst is het einde van de lange.
const LANG: usize = NTEKENS;
static mut KIEZEN: [[u32; 2]; LANG + 1] = [[0; 2]; LANG + 1];
/// Rijtabel van scherm 0x15 (24 bytes per rij): 0-9 van de camera, daarna de onze. De zes verwijzingen in de camera wijst onze/bewerken.py hierheen.
#[no_mangle]
pub static mut RIJTABEL: [[u32; 6]; 10 + RIJEN] = [[0; 6]; 10 + RIJEN];
/// Maat van het uitklapvak per rij {zichtbaar, rijen, beginrij}.
#[no_mangle]
pub static mut VAKTABEL: [[u8; 3]; 10 + RIJEN] = [[0; 3]; 10 + RIJEN];
const RIJ_OUD: usize = 0x142_d630;
const VAK_OUD: usize = 0x142_b8dc;
const PAGINAS: usize = 0x142_ce90;       // {aantal, 6 x {rijen, 7 x {rij, vlag}}}
const PAG_N: usize = 1 + 3 * 15;
static mut PAG_CAMERA: [u8; PAG_N] = [0; PAG_N];
static mut PAG_ONS: bool = false;
/// Staat de schermmodule (0x41) in het geheugen? De camera laadt haar pas als iets haar adressen aanraakt; ook lezen telt. Te vroeg aanraken schuift heel het opstarten op.
#[cfg(feature = "films")] pub static mut MODULE: bool = false;

/// Staat het blad (STIJL.BIN) klaar in het geheugen? Wijzigt enkel in ronde_ver, dus nooit terwijl er een menu open staat.
#[export_name = "BLAD_VER"] pub static mut VER: bool = false;
pub unsafe fn ver() -> bool { read_volatile(addr_of!(VER)) }
#[inline(always)] unsafe fn knoop(i: usize) -> u32 { addr_of!(KNOPEN[i]) as u32 }
/// Staat er een van onze knopen open? Zo ja, welke (0 = blad, 1 = vraag, 2.. = keuzelijst).
#[inline(always)] pub unsafe fn ons() -> Option<usize> {
    let p = r32(DESC).wrapping_sub(knoop(0)); if p < (24 * (2 + RIJEN)) as u32 { Some(p as usize / 24) } else { None }
}
/// Onze eigen knopen, rijen en keuzelijsten; pas als STIJL.BIN er is (ronde_ver in main.rs).
#[inline(never)] pub unsafe fn tabellen() {
    let mut i = 0; while i < LANG { KIEZEN[i] = [(LANG - 1 - i) as u32, 0]; i += 1; } KIEZEN[LANG] = [EIND, 0];
    KNOPEN[0] = [0x2b, 0x93, 6, 0, st!(knoop), addr_of!(BLADLIJST) as u32];
    KNOPEN[1] = [0x2b, 0xa2, 2, 0, knoop(0), 0x77_ac44];
    BLADLIJST[0] = [0, knoop(1)];
    i = 0;
    while i < NTEKENS {
        let c = match i { 0 => b' ', 1..=26 => (64 + i) as u8, 27..=52 => (70 + i) as u8, 53..=62 => (i - 5) as u8, _ => REST[i - 63] };
        LETTERS[i][0] = c; LETTER_T[i] = T { s: addr_of!(LETTERS[i]) as *const u8 }; i += 1;
    }
    i = 0;
    while i < RIJEN {
        let v = &VELDEN[i]; let m = v.codes.len(); let teksten = if i == R_NAAM { addr_of!(LETTER_T) as u32 } else { v.lijst.as_ptr() as u32 };
        KNOPEN[2 + i] = [0x2b, 0x93, 6, 0, knoop(0), addr_of!(KIEZEN[LANG - m]) as u32];
        BLADLIJST[1 + i] = [0x20 + i as u32, knoop(2 + i)];
        RIJTABEL[10 + i] = [10 + i as u32, TITELS[i].n, 0, (i < R_NAAM) as u32, teksten, teksten];
        VAKTABEL[10 + i] = [if m > 6 { 6 } else { m as u8 }, m as u8, match m { 2 => 7, 4 | 5 => 5, _ => 4 }];
        i += 1;
    }
    BLADLIJST[1 + RIJEN] = [EIND, 0];
}
/// Bij het laden van module 0x41 (voor er iets getekend kan worden): tabellen klaarzetten. De camerarijen komen uit het geheugen, dus met de wijzigingen van andere delen.
#[no_mangle] #[link_section = ".text.vast.begin"]
pub unsafe extern "C" fn blad_begin() {
    kopie(addr_of_mut!(RIJTABEL) as usize, RIJ_OUD, 240);
    let mut i = 0; while i < 30 { w8(addr_of_mut!(VAKTABEL) as usize + i, b(VAK_OUD + i)); i += 1; }
    i = 0; while i < PAG_N { PAG_CAMERA[i] = b(PAGINAS + i); i += 1; } PAG_ONS = false;
    #[cfg(feature = "voorc")] {          // moet er ook zonder STIJL.BIN zijn: Edit recipes toont dan de lijst, en OK kiest
        crate::KNOOP2[5] = addr_of!(LIJST) as u32; static EDIT: &[u8; 13] = b"Edit recipes\0";
        let rij: [u32; 6] = [0x4f, EDIT.as_ptr() as u32, 0xff00_07c6, 0, 0, addr_of!(crate::LABELS) as u32]; kopie(P::MENUTAB + 24 * 0x4f, rij.as_ptr() as usize, 24);          // rijtabel van het opnamemenu (kopie van cc_menu.py): vrije rij
    }
    #[cfg(feature = "films")] { MODULE = true; if ver() { crate::film::aan(true); } }          // de module kan later dan STIJL.BIN geladen worden
}
/// Welke bladzijden toont scherm 0x15: die van ons of die van CUSTOM 1-7? Loopt bij elke stap in een menu, voor er getekend wordt.
unsafe fn paginas(ons: bool) {
    if ons == PAG_ONS { return; } PAG_ONS = ons;
    let mut i = 0;
    while i < PAG_N {
        w8(PAGINAS + i, if !ons { PAG_CAMERA[i] } else if i == 0 { 3 } else {
            let (p, q) = ((i - 1) / 15, (i - 1) % 15); let over = 1 + RIJEN - 6 * p; let r = 6 * p + (q.wrapping_sub(1)) / 2;
            if q == 0 { if over > 6 { 6 } else { over as u8 } } else if q > 12 || r > RIJEN { 0 } else if q & 1 == 0 { 1 } else if r == 0 { 0 } else { 9 + r as u8 }
        });
        i += 1;
    }
}

// ---------- het recept op het blad ----------
static mut WERK: [u32; REC / 4] = [0; REC / 4];
static mut OUD: [u32; REC / 4] = [0; REC / 4];
static mut RIJ: usize = 0;               // rij in de lijst; 0 = nieuw recept
static mut TERUG: usize = 0;             // terug in de lijst: op deze rij (1 = OFF)
static mut HERLAAD: u32 = 0;             // 1 = recept onder de cursor opnieuw toepassen (voorvertoning), 2 = en meteen laten gelden
static mut SLUIT: bool = false;          // het blad moet dicht
#[cfg(feature = "voorc")] pub static mut DWING: bool = false;          // ook in Edit recipes toepassen: het gekozen recept is gewijzigd of gewist
pub static mut VUIL: bool = false;       // de lijst in het RAM moet nog naar de kaart
#[no_mangle]
pub static mut MISLUKT: bool = false;    // en dat lukte niet
/// Instellingen van de camera op het moment dat de lijst openging, en de keuze van toen.
static mut HUIDIG: [u8; N] = [0; N];
static mut HUIDIG_SHIFT: [i8; 2] = [0; 2];
static mut HUIDIG_KEUZE: Keuze = crate::GEEN;

#[inline(always)] unsafe fn werk() -> usize { addr_of_mut!(WERK) as usize }
unsafe fn zet(o: usize, v: i8) {
    #[cfg(feature = "ruisuit")] if o == 34 { let uit = v == recept::RUIS_UIT; w8(werk() + 36, uit as u8); return w8(werk() + 34, if uit { -2 } else { v } as u8); }
    #[cfg(feature = "films")] if o == 24 { let x = v as u8 & 15; let onze = v > recept::FILM_C && v != K; w8(werk() + 37, if onze { x } else { 0 }); return w8(werk() + 24, if onze { crate::film_echt(v as u8) } else { v as u8 }); }
    w8(werk() + o, v as u8);
}
unsafe fn lees(o: usize) -> i8 { #[cfg(feature = "films")] if o == 24 { return recept::film(werk()); } #[cfg(feature = "ruisuit")] if o == 34 { return recept::ruis(werk()); } b(werk() + o) as i8 }
unsafe fn som(a: usize) { let c = recept::crc(a, 60); write_volatile((a + 60) as *mut u32, c); }
/// Aantal rijen met recepten, OFF inbegrepen (de rij NEW RECIPE niet).
#[inline(always)] unsafe fn vol() -> usize { st!(rijen) as usize }
pub static mut VRIJ: bool = false;      // is er plaats voor een nieuw recept (dan staat NEW RECIPE onder Off)? lijst_bouwen zet dit
#[inline(always)] pub unsafe fn plaats_vrij() -> bool { read_volatile(addr_of!(VRIJ)) }
/// Zet New recipe (nummer k, na alle recepten) meteen onder Off.
#[inline(never)] pub unsafe fn nieuw_regel(k: usize) { crate::naam_zetten(k, s!("New recipe").n as usize - 4); crate::regel_zetten(1, k); }
/// Rijen in de lijst met NEW RECIPE erbij.
#[inline(always)] pub unsafe fn rijen() -> u32 { st!(rijen) + plaats_vrij() as u32 }

/// De lijst gaat open: vastleggen hoe de camera nu staat.
#[inline(never)] pub unsafe fn lijst_open() {
    let mut i = 0; while i < N { HUIDIG[i] = nu(PAR[i]); i += 1; }
    HUIDIG_SHIFT = [r32(0x9c_b2fc + 0xdc) as i8, r32(0x9c_b2fc + 0xe0) as i8];
    HUIDIG_KEUZE = KEUZE; TERUG = 0; HERLAAD = 0;
}
/// Cursor op NEW RECIPE: de camera staat zoals toen de lijst openging.
#[inline(never)] pub unsafe fn huidig(doel: *mut [u8; N]) -> Keuze { *doel = HUIDIG; HUIDIG_KEUZE }
/// Vult het blad met de instellingen van nu; de naam blijft.
unsafe fn vul_huidig() {
    let mut i = 24; while i < 60 { w8(werk() + i, 0); i += 1; }
    i = 24; while i < 36 { if i != 28 && i != 29 { zet(i, K); } i += 1; }
    let terug = |t: &[u8; 5], c: u8| { let mut i = 0; while i < 5 { if t[i] == c { return i as i8 - 2; } i += 1; } 0 };
    let h = |i: usize| read_volatile(addr_of!(HUIDIG[i]));
    #[cfg(feature = "films")] if h(6) > crate::film::CODE { zet(24, h(6) as i8); }
    if h(6) < 16 && st!(films) >> h(6) & 1 != 0 { zet(24, h(6) as i8); }
    if h(11) < 4 { zet(25, h(11) as i8); }
    if h(7) < 10 { zet(26, h(7) as i8); zet(28, HUIDIG_SHIFT[0]); zet(29, HUIDIG_SHIFT[1]); if h(7) == 8 { zet(27, if h(1) < 31 { h(1) as i8 } else { 8 }); } }
    zet(30, terug(&recept::KLEUR, h(0))); zet(31, terug(&recept::SCHERPTE, h(2)));
    zet(32, 2 - h(12) as i8); zet(33, 2 - h(4) as i8); #[cfg(not(feature = "ruisuit"))] zet(34, h(9) as i8 - 2); #[cfg(feature = "ruisuit")] zet(34, if h(9) == crate::ruis::UIT { recept::RUIS_UIT } else { h(9) as i8 - 2 });
    if h(8) != 0 && h(5) < 16 { zet(35, h(5) as i8); }                // automatische ISO bestaat niet in een recept: blijft wat de camera heeft
    if r32(P::EFFECTEN) == P::MERK_EFFECTEN as u32 { let e = |v: u32| match v { 1 => 1, 2 => 2, _ => 3 }; zet(42, e(r32(P::EFFECTEN + P::EF_HALATION))); zet(44, e(r32(P::EFFECTEN + P::EF_KORREL))); }
    som(werk());
}
unsafe fn bestaat(naam: usize) -> bool {
    let mut k = 1;
    while k < vol() { let a = addr_of!(NAMEN[k]) as usize; let mut i = 0; while i < 20 && b(a + i) == b(naam + i) && b(a + i) != 0 { i += 1; } if i == 20 || (b(a + i) == 0 && b(naam + i) == 0) { return true; } k += 1; }
    false
}
/// Naam op het blad: `begin` met een volgnummer dat nog vrij is; hoogstens 20 tekens.
unsafe fn naam(begin: &[u8]) {
    let mut nr = 1u32;
    loop {
        let mut c = [0u8; 20]; let cijfers = if nr > 9 { 3 } else { 2 }; let mut i = 0;
        while i < begin.len() && i < 20 - cijfers { let x = begin[i]; if x == 0 { break; } c[i] = x; i += 1; }
        while i > 0 && c[i - 1] == b' ' { i -= 1; }
        c[i] = b' '; i += 1; if nr > 9 { c[i] = b'0' + (nr / 10) as u8; i += 1; } c[i] = b'0' + (nr % 10) as u8;
        i = 0; while i < 20 { w8(werk() + 4 + i, c[i]); i += 1; }
        nr += 1; if nr > 99 || !bestaat(werk() + 4) { return; }
    }
}
unsafe fn nieuw() { let mut i = 0; while i < REC { w8(werk() + i, 0); i += 1; } w8(werk(), 0x52); w8(werk() + 1, 1); w8(werk() + 2, 1); naam(b"My recipe"); vul_huidig(); RIJ = 0; }

/// OK in de lijst Recipes kiest; in Edit recipes opent ze het blad.
#[cfg(feature = "voorc")] unsafe fn alleen_kiezen() -> bool { r32(DESC) == st!(knoop) }
#[cfg(not(feature = "voorc"))] #[inline(always)] unsafe fn alleen_kiezen() -> bool { true }
/// Rechts (ok = 0) of OK (1) op een regel in een lijst: 1 = er hangt een blad onder. 3.82 zegt dat enkel voor parameter 0x92 (EDIT/SAVE CUSTOM SETTING).
/// Bij ons: rechts op een recept, en rechts of OK op NEW RECIPE. Dan staat het recept hierna klaar om te bewerken.
#[inline(never)] unsafe fn blad_maken(param: u32, ok: u32) -> u32 {
    if param != 0xa3 || !is_lijst!(r32(DESC)) { return 0; }
    let k = onder_cursor() as usize;
    if k == 0 || k as u32 >= rijen() || kaart::wacht() { return 0; }          // wacht: bij het aanzetten staat er nog even de ingebouwde lijst; bewerken zou die over de lijst op de kaart schrijven
    if k >= vol() { nieuw(); } else if ok != 0 && alleen_kiezen() { return 0; } else { kopie(werk(), BANK + 64 + PLAATS[k] as usize * REC, REC); RIJ = k; }
    kopie(addr_of_mut!(OUD) as usize, werk(), REC); SLUIT = false; TERUG = k + 1;
    #[cfg(feature = "voorc")] { KNOPEN[0][4] = r32(DESC); }          // BACK gaat terug naar de lijst waar het blad uit openging
    1
}
#[no_mangle] #[link_section = ".text.vast.open"]
pub unsafe extern "C" fn blad_open(param: u32, ok: u32) -> u32 {
    if param == 0x92 { return 1; }
    if ver() { blad_maken(param, ok) } else { 0 }
}
/// Cursorplaats bij het openen van een menu (haak cursor_bepalen). Some = antwoord aan de camera.
#[inline(never)] pub unsafe fn cursor(actie: u32, desc: u32) -> Option<u32> {
    let mijn = ons(); paginas(mijn.is_some());
    if NAAM_OPEN && mijn != Some(2 + R_NAAM) { NAAM_OPEN = false; if !NAAM_JA { naam_terug(); } }          // de letterlijst ging dicht met BACK (of het hele menu): de naam zoals ze was
    if mijn == Some(2 + R_NAAM) && actie == 7 { let mut j = 0; while j < 20 { NAAM_OUD[j] = b(werk() + 4 + j); j += 1; } NAAM_P = 0; NAAM_OPEN = true; NAAM_JA = false; let p = letter(b(werk() + 4)); NAAM_RIJ = p as u32; return Some((NTEKENS - 1 - p) as u32); }
    if is_lijst!(desc) && actie != 7 && TERUG != 0 { let k = TERUG as u32 - 1; TERUG = 0; if HERLAAD == 0 { HERLAAD = 1; } let m = rijen() - 1; return Some(8 + if k > m { m } else { k }); }
    match mijn { Some(i) if i >= 2 && actie == 7 => { let v = &VELDEN[i - 2]; Some((v.codes.len() - 1 - positie(v)) as u32) } _ => None }
}
unsafe fn positie(v: &Veld) -> usize { if v.off != 0 { let c = lees(v.off as usize); let mut i = 0; while i < v.codes.len() { if v.codes[i] == c { return i; } i += 1; } if v.off == 27 { return 8; } } 0 }

/// Begin van FUN_0079c348(parameter, waarde): in een keuzelijst van het blad is iets gekozen. De camera zou het in CUSTOM n zetten.
#[no_mangle]
pub unsafe extern "C" fn blad_zet(f: *mut Frame) -> u32 {
    let i = match ons() { Some(i) if i >= 2 => i - 2, Some(_) => return 1, None => return 0 };
    let v = &VELDEN[i]; let m = v.codes.len(); let p = (m - 1).wrapping_sub((*f).r1 as usize); if p >= m { return 1; }
    if i == R_NAAM { naam_bij(); naam_af(); return 1; }
    if i == R_WIS { if p == 1 { wissen(); } return 1; }
    if i == R_KOPIE {
        if p == 1 && plaats_vrij() { let mut t = [0u8; 20]; let mut j = 0; while j < 20 { t[j] = b(werk() + 4 + j); j += 1; } naam_kopie(&t); RIJ = 0; TERUG = rijen() as usize; }
        return 1;
    }
    let mut vorig = [0u32; REC / 4]; kopie(addr_of_mut!(vorig) as usize, werk(), REC);
    let c = v.codes[p]; zet(v.off as usize, c);
    match v.off {
        26 => { if c == K { zet(28, 0); zet(29, 0); } if c == 8 && lees(27) == K { zet(27, 8); } if c != 8 { zet(27, K); } }
        27 => { zet(26, 8); }
        28 | 29 => { if lees(26) == K && c != 0 { zet(26, if HUIDIG[7] < 10 && HUIDIG[7] != 8 { HUIDIG[7] as i8 } else { 0 }); } }      // een shift hoort bij een witbalans
        _ => {}
    }
    som(werk());
    if recept::lees(werk(), st!(films)).is_none() { kopie(werk(), addr_of!(vorig) as usize, REC); }      // alles op Keep bestaat niet als recept: de laatste keuze gaat niet door
    1
}
/// Naam van een kopie: zonder het volgnummer dat er al staat.
unsafe fn naam_kopie(t: &[u8; 20]) {
    let mut l = 0; while l < 20 && t[l] != 0 { l += 1; }
    let c = |i: usize| i < l && t[i] >= b'0' && t[i] <= b'9';
    if l > 2 && c(l - 1) && t[l - 2] == b' ' { l -= 2; } else if l > 3 && c(l - 1) && c(l - 2) && t[l - 3] == b' ' { l -= 3; }
    naam(&t[..l]); som(werk());
}
/// Begin van FUN_0079c0cc(): SAVE CURRENT SETTINGS op het blad.
#[no_mangle]
pub unsafe extern "C" fn blad_nu(_f: *mut Frame) -> u32 { if ons().is_none() { return 0; } vul_huidig(); 1 }
/// Begin van FUN_00f115a4(): is er iets gewijzigd (dan vraagt de camera bij BACK of het bewaard moet worden)?
#[no_mangle]
pub unsafe extern "C" fn blad_anders(f: *mut Frame) -> u32 {
    if ons().is_none() { return 0; }
    (*f).r0 = (!SLUIT && (RIJ == 0 || !gelijk(werk(), addr_of!(OUD) as usize, REC))) as u32; 1
}
/// Begin van FUN_0079e890(ja): antwoord op die vraag. De camera schrijft hier CUSTOM n naar NAND, ook bij "nee"; bij ons nooit.
#[no_mangle]
pub unsafe extern "C" fn blad_af(f: *mut Frame) -> u32 { if ons().is_none() { return 0; } if (*f).r0 != 0 { bewaren(); } 1 }

// ---------- naam wijzigen ----------
// 3.82 heeft geen letterinvoer. Hier is een gewone keuzelijst de invoer: omhoog en omlaag kiest de letter tussen de haken in de titel, rechts en links gaat naar de
// volgende of vorige letter, OK is klaar, BACK laat de naam zoals ze was.
static mut NAAM_OPEN: bool = false;
static mut NAAM_JA: bool = false;
static mut NAAM_BEZIG: bool = false;    // de lijst loopt naar een andere letter
static mut NAAM_P: usize = 0;
static mut NAAM_RIJ: u32 = 0;
static mut NAAM_OUD: [u8; 20] = [0; 20];
unsafe fn letter(c: u8) -> usize { let mut i = 0; while i < NTEKENS { if LETTERS[i][0] == c { return i; } i += 1; } 0 }
/// De letter onder de cursor in de naam zetten, maar pas als de cursor echt bewoog: een letter die niet in de lijst staat (é) blijft anders staan.
unsafe fn naam_bij() {
    if !NAAM_OPEN || NAAM_BEZIG || ons() != Some(2 + R_NAAM) { return; }
    let r = r32(CURSOR); if r == NAAM_RIJ || r as usize >= NTEKENS { return; } NAAM_RIJ = r; w8(werk() + 4 + NAAM_P, LETTERS[r as usize][0]);
}
/// De naam met haken om de letter die gewijzigd wordt.
static mut NAAM_T: [u8; 24] = [0; 24];
unsafe fn naam_haken() -> u32 {
    let mut j = 0; let mut k = 0;
    while j < 20 { let c = b(werk() + 4 + j); if j == NAAM_P { NAAM_T[k] = b'['; NAAM_T[k + 1] = if c == 0 { b' ' } else { c }; NAAM_T[k + 2] = b']'; k += 3; } else { NAAM_T[k] = c; k += 1; } j += 1; }
    addr_of!(NAAM_T) as u32
}
unsafe fn naam_terug() { let mut j = 0; while j < 20 { w8(werk() + 4 + j, NAAM_OUD[j]); j += 1; } }
/// Klaar: spaties achteraan weg; een lege naam kan niet.
unsafe fn naam_af() { NAAM_JA = true; let mut j = 20; while j > 0 && matches!(b(werk() + 3 + j), 0 | b' ') { w8(werk() + 3 + j, 0); j -= 1; } if j == 0 { naam_terug(); } som(werk()); }
/// Begin van de afhandeling van rechts (0xe8b9f0) en links (0xe8be60) in een keuzelijst: in de letterlijst naar de volgende of vorige letter.
unsafe fn naam_stap(f: *mut Frame, rechts: bool) -> u32 {
    if ons() != Some(2 + R_NAAM) { return 0; }
    naam_bij(); let p = NAAM_P; NAAM_BEZIG = true;
    if rechts { if p == 19 { NAAM_BEZIG = false; (*f).r0 = 0; return 1; } if b(werk() + 4 + p) == 0 { w8(werk() + 4 + p, b' '); } NAAM_P = p + 1; } else { if p == 0 { NAAM_BEZIG = false; return 0; } NAAM_P = p - 1; }          // links op de eerste letter: klaar, zoals in elke keuzelijst
    let naar = letter(b(werk() + 4 + NAAM_P)) as u32; NAAM_RIJ = naar;
    // De cursor er een rij voor (of na) zetten en de camera zelf de laatste stap laten doen: dan klopt ook het stuk van de lijst dat in beeld is.
    let (c, kant) = if naar > 0 { (naar - 1, 3) } else { (1, 4) }; let w = |a: usize, v: u32| write_volatile(a as *mut u32, v);
    w(CURSOR, c); w(CURSOR + 4, c); w(CURSOR + 8, if c > 5 { c - 5 } else { 0 });
    let stuur: unsafe extern "C" fn(u32, u32) = fw(0xf1_0dbc); let doe: unsafe extern "C" fn() -> u32 = fw(0xe2_70b8);
    stuur(kant, 1); (*f).r0 = doe(); NAAM_BEZIG = false; 1
}
#[no_mangle]
pub unsafe extern "C" fn blad_rechts(f: *mut Frame) -> u32 { naam_stap(f, true) }
#[no_mangle]
pub unsafe extern "C" fn blad_links(f: *mut Frame) -> u32 { naam_stap(f, false) }

// ---------- lijst wijzigen ----------
/// Maakt de bank in KAARTBANK klaar om te wijzigen (de ingebouwde lijst wordt nooit zelf gewijzigd) en geeft het aantal plaatsen.
unsafe fn bank_open() -> usize {
    let d = addr_of_mut!(KAARTBANK) as usize; if BANK != d { kopie(d, BANK, recept::BANKGROOTTE); BANK = d; }
    match recept::aantal(d) { Ok(n) => n, Err(_) => 0 }
}
unsafe fn bank_dicht(n: usize) {
    let d = BANK; w8(d + 6, n as u8);
    let c = recept::crc(d + 64, recept::BANKGROOTTE - 64); write_volatile((d + 8) as *mut u32, c); som(d);
    crate::lijst_bouwen(); scherm::vakmaat(rijen());
    VUIL = true; kaart_bij();
}
unsafe fn bewaren() {
    let was = was_gekozen(addr_of!(OUD) as usize);
    let n = bank_open(); let p = if RIJ == 0 { n } else { PLAATS[RIJ] as usize }; if p >= MAXN { return; }
    kopie(BANK + 64 + p * REC, werk(), REC); bank_dicht(if RIJ == 0 { n + 1 } else { n });
    if RIJ == 0 { TERUG = vol(); }                         // achteraan
    HERLAAD = if was && RIJ != 0 { 2 } else { 1 };          // was dit het gekozen recept, dan geldt de wijziging meteen
}
/// Was dit recept gekozen toen de lijst openging?
unsafe fn was_gekozen(a: usize) -> bool { HUIDIG_KEUZE.actief != 0 && gelijk(addr_of!(HUIDIG_KEUZE.recept) as usize, a, REC) }
unsafe fn wissen() {
    SLUIT = true; if RIJ == 0 { return; }
    let was = was_gekozen(addr_of!(OUD) as usize);
    let n = bank_open(); let mut p = PLAATS[RIJ] as usize; if p >= n { return; }
    while p + 1 < n { kopie(BANK + 64 + p * REC, BANK + 64 + (p + 1) * REC, REC); p += 1; }
    let mut i = 0; while i < REC { write_volatile((BANK + 64 + p * REC + i) as *mut u32, 0); i += 4; }
    bank_dicht(n - 1);
    if was { HERLAAD = 2; }                                 // het gekozen recept is weg: terug naar OFF
}
/// Lijst naar de kaart, zodra het kan. Een andere kaart erin (kaart_nieuw)? Dan nooit: de lijst van de ene kaart komt niet op de andere.
unsafe fn kaart_bij() {
    if !VUIL { return; }
    // Stond er een bestand dat niet te lezen was (kapot, leesfout, andere versie), dan blijven we er ook af: misschien is het op de computer nog goed.
    if st!(kaart_nieuw) != 0 || st!(gelezen) != 0 || st!(kaart) > 2 || !kaart::klaar() { VUIL = false; MISLUKT = true; return; }
    if st!(bezig) != 0 || crate::stijl_leest() { return; }
    VUIL = false; kaart::bank_schrijven(BANK);
}
/// Elke ronde van hoofdtaak 1, ook met een open menu.
#[inline(never)] pub unsafe fn ronde() {
    kaart_bij(); naam_bij();
    let d = r32(DESC); let open = r32(0x9d_16b8) != 0;
    if SLUIT && open && d == knoop(0) && r32(0x9c_c040) < 0x40 && r32(0x9c_c048) & 0x80 != 0 {                      // recept gewist: het blad gaat dicht zoals met BACK
        SLUIT = false; TERUG = if RIJ == 0 { rijen() as usize } else if HERLAAD == 2 { 1 } else { RIJ }; kopie(werk(), addr_of!(OUD) as usize, REC); if RIJ == 0 { RIJ = 1; }
        let post: unsafe extern "C" fn(*const u32) = fw(0x96_f7fc);
        let t = [0x1du32, 0, 0, 0x1d]; post(t.as_ptr()); let t = [0x9du32, 0, 0, 0x9d]; post(t.as_ptr());
    }
    if HERLAAD != 0 && open && is_lijst!(d) {             // terug in de lijst: de camera zette bij het verlaten van het blad de oude stand terug
        let h = HERLAAD; HERLAAD = 0;
        let kies: unsafe extern "C" fn(u32, u32) = fw(0xf2_2e00);
        #[cfg(feature = "voorc")] { DWING = h == 2; }
        kies(0xa3, LIJST[r32(CURSOR) as usize][0]);
        #[cfg(feature = "voorc")] { DWING = false; }
        if h == 2 { let vast: unsafe extern "C" fn(u32) = fw(0x78_38b8); vast(0); }
    }
}
#[inline(always)] pub unsafe fn regel(k: usize) -> u32 { if k == 0 || !ver() { 0 } else { knoop(0) } }

// ---------- tekenen ----------
/// Begin van FUN_01470038(.., bladzijde, regel): tekst van de waarde op het blad.
#[no_mangle]
pub unsafe extern "C" fn blad_waarde(f: *mut Frame) -> u32 {
    if !PAG_ONS { return 0; }
    let r = ((*f).r1 & 0xff) as usize * 6 + ((*f).r2 & 0xff) as usize; (*f).r0 = 0;
    if r == 0 || r > R_NAAM { return 1; }
    let v = &VELDEN[r - 1]; (*f).r0 = if v.off == 27 && lees(26) != 8 { STREEP.n } else { v.blad[positie(v)].n };
    1
}
/// Titel van het blad (CUSTOM n, 0x3ee-0x3f4) en van de vraag (0x3f6, CUSTOM n SET OK? 0x3f7-0x3fd): adres van onze tekst, 0 = niet van ons.
#[inline(never)] pub unsafe fn titel(p: u32) -> u32 {
    if !PAG_ONS { return 0; }
    naam_bij();
    if NAAM_OPEN && p < 0x3f6 && p >= 0x3ee { return naam_haken(); }
    match p { 0x3ee..=0x3f4 | 0x3f7..=0x3fd => werk() as u32 + 4, 0x3f6 => s!("Save recipe").n, _ => 0 }
}
#[inline(always)] pub unsafe fn is_naam(p: u32) -> bool { p == werk() as u32 + 4 || p == addr_of!(NAAM_T) as u32 || p.wrapping_sub(addr_of!(LETTERS) as u32) < 2 * NTEKENS as u32 }
/// Nummer van de regel onder de cursor (zie lijst_bouwen); alles buiten de lijst telt als New recipe of verder.
unsafe fn onder_cursor() -> u32 { r32(addr_of!(LIJST) as usize + 8 * r32(CURSOR) as usize).wrapping_sub(8) }
/// Onder de lijst: geeft het nummer van het recept onder de cursor (0 = Off of New recipe) en zet in `m` een melding, als er een is.
#[inline(never)] pub unsafe fn voet(m: &mut scherm::Regel) -> u32 {
    let mut p = if MISLUKT { s!("Not saved on card").s } else if !plaats_vrij() { s!("List full (64)").s } else { s!("").s };          // vol: dan is er geen New recipe
    while *p != 0 { m.teken(*p); p = p.add(1); }
    let k = onder_cursor(); if k >= st!(rijen) { 0 } else { k }
}
/// "> Edit" onder de lijst: rechts opent het blad van het recept.
#[inline(never)] pub unsafe fn pijl() { if r32(CURSOR) != 0 { let mut e = scherm::Regel::leeg(); let mut p = s!("> Edit").s; while *p != 0 { e.teken(*p); p = p.add(1); } scherm::schrijf(520, &e, 30); } }
