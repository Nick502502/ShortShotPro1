//! Eigen recepten op de ketenkaart voor de X-Pro 1 (firmware 3.82).
//! Geen std, geen VFP, ARM-modus. Alles draait in de taken van de firmware zelf: menu en hoofdlus in hoofdtaak 1, tekenen in de schermtaak,
//! de kaartstappen (kaart.rs) als terugmelding in bestandstaak 0x15.
#![no_std]
#![no_main]
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
#[macro_use] #[path = "../../gedeeld/klok.rs"] mod klok;
#[cfg(feature = "bewerk")] mod blad;
#[path = "../../gedeeld/anderen.rs"] mod anderen;
#[path = "../../gedeeld/plaatsen.rs"] #[allow(dead_code)] mod plaatsen;
#[path = "../../gedeeld/pad.rs"] mod pad;
#[path = "../../gedeeld/bestand.rs"] mod bestand;
mod kaart;
#[cfg(feature = "macroknop")] mod knop;
mod recept;
#[cfg(feature = "ruisuit")] mod ruis;
#[cfg(feature = "films")] mod film;
mod scherm;
mod teksten;
use recept::{b, LAAT, MAXN, N, PAR, REC};

core::arch::global_asm!(include_str!("hooks.s"), options(raw));
#[cfg(feature = "bewerk")] core::arch::global_asm!(include_str!("blad.s"), options(raw));
#[cfg(feature = "voorc")] core::arch::global_asm!(include_str!("voorc.s"), options(raw));
#[cfg(feature = "macroknop")] core::arch::global_asm!(include_str!("knop.s"), options(raw));
#[cfg(feature = "ruisuit")] core::arch::global_asm!(include_str!("ruis.s"), options(raw));
#[cfg(feature = "films")] core::arch::global_asm!(include_str!("film.s"), options(raw));
#[cfg(all(feature = "films", not(feature = "voorc")))] core::arch::global_asm!(".section .text.hooks, \"ax\", %progbits", ".arm", ".global h_waarde2", "h_waarde2: b h_waarde");

/// Registers van de onderbroken functie; daarna volgen de argumenten op de stapel.
#[repr(C)]
pub struct Frame { pub r4: u32, pub cpsr: u32, pub r0: u32, pub r1: u32, pub r2: u32, pub r3: u32, pub r12: u32, pub lr: u32 }

/// Alles wat telt voor het actieve recept; gaat als een geheel naar de reservekopie (annuleren).
#[derive(Clone, Copy)]
#[repr(C, align(4))]
pub struct Keuze {
    pub actief: u8,          // 1 = er is een recept gekozen
    pub shift_aan: u8,       // bit 0: WB-shift R komt uit het recept, bit 1: idem B
    pub shift_r: i8,
    pub shift_b: i8,
    pub wb: u32,             // live WB-code waarvoor de shift geldt
    pub basis: [u8; N],      // eigen instellingen van voor het recept
    pub gezet: [u8; N],      // instellingen zoals ze meteen na het recept stonden
    pub recept: [u32; REC / 4],
}
const _: () = assert!(core::mem::offset_of!(Keuze, actief) == 0 && core::mem::offset_of!(Keuze, recept) == 36);          // foto/src/main.rs, keuze_voor_foto() leest hier rechtstreeks
const GEEN: Keuze = Keuze { actief: 0, shift_aan: 0, shift_r: 0, shift_b: 0, wb: 0, basis: [0; N], gezet: [0; N], recept: [0; REC / 4] };

/// Statusblok op 0x35000; van buiten af te lezen. +0x20 en +0x24 vult onze/recepten.py in.
#[repr(C, align(64))]
pub struct Stand {
    pub magic: [u8; 4],
    pub versie: u32,
    pub rijen: u32,          // +08 rijen in de lijst (eerste = OFF)
    pub rij: u32,            // +0c rij van het actieve recept (0 = geen of niet in deze lijst)
    pub geladen: u32,        // +10 aantal keer dat een recept of OFF geladen is
    pub loopt: u32,          // +14 1 = hoofdtaak 1 maakt rondes, 2 = de firmware deed haar eerste ronde: wekken mag (de starter van de menustijl kijkt hier ook naar)
    pub controleer: u32,     // +18 na het sluiten van een menu: nagaan of LAATSTE.BIN nog klopt
    pub hersteld: u32,       // +1c 0 nog niets, 1 recept terug na aanzetten, 2 geen, 3 instellingen intussen gewijzigd, 4 bestand onbruikbaar
    pub films: u32,          // +20 bit per filmcode die de kaart kent
    pub knoop: u32,          // +24 adres van onze menuknoop
    pub kaart_nieuw: u32,    // +28 er is een kaart gekoppeld die nog niet gelezen is
    pub kaart: u32,          // +2c uitkomst receptbestand, zie kaart.rs
    pub bezig: u32,          // +30 er loopt een kaartactie
    pub gelezen: u32,        // +34 kaartactie "lezen" is klaar, nog te verwerken
    pub geschreven: u32,     // +38 aantal keer dat LAATSTE.BIN goed weggeschreven is
    pub schrijffout: u32,    // +3c laatste foutcode bij schrijven
}
#[no_mangle]
#[link_section = ".mod_stand"]
pub static mut STAND: Stand = Stand { magic: *b"XP3R", versie: 4, rijen: 1, rij: 0, geladen: 0, loopt: 0, controleer: 0, hersteld: 0, films: 0, knoop: 0, kaart_nieuw: 0, kaart: 0, bezig: 0, gelezen: 0, geschreven: 0, schrijffout: 0 };
const _: () = { use core::mem::offset_of as o; use plaatsen::*; assert!(o!(Stand, loopt) == RE_LOOPT && o!(Stand, kaart_nieuw) == RE_KAART_NIEUW && o!(Stand, bezig) == RE_BEZIG && o!(Stand, gelezen) == RE_GELEZEN); };
#[macro_export]
macro_rules! st { ($v:ident) => { core::ptr::read_volatile(core::ptr::addr_of!($crate::STAND.$v)) }; ($v:ident = $x:expr) => { core::ptr::write_volatile(core::ptr::addr_of_mut!($crate::STAND.$v), $x) }; }

/// Is dit een menuknoop met onze lijst (zie is_lijst)?
#[cfg(not(feature = "voorc"))] #[macro_export] macro_rules! is_lijst { ($d:expr) => { $d == st!(knoop) }; }
#[cfg(feature = "voorc")] #[macro_export] macro_rules! is_lijst { ($d:expr) => { $crate::is_lijst($d) }; }

#[no_mangle]
pub static mut KEUZE: Keuze = GEEN;
/// Reservekopieen, een per kopie die de firmware van haar eigen instellingen bijhoudt (FUN_007838b8).
static mut KOPIE1: Keuze = GEEN;
static mut KOPIE2: Keuze = GEEN;
/// Eigen instellingen op het moment dat de lijst openging; de waarden die het schijnslot antwoordt.
#[no_mangle]
pub static mut EIGEN: [u8; N] = [0; N];
static mut DOEL: [u8; N] = [0; N];
#[repr(C, align(64))]
pub struct Blok<const L: usize>(pub [u8; L]);
#[no_mangle]
pub static mut INGEBOUWD: Blok<{ recept::BANKGROOTTE }> = Blok([0; recept::BANKGROOTTE]);     // vult onze/recepten.py in
#[no_mangle]
pub static mut KAARTBANK: Blok<{ recept::BANKGROOTTE }> = Blok([0; recept::BANKGROOTTE]);
static mut BANK: usize = 0;
/// Menulijst {waarde, 0}, afgesloten met {0x7ffffffe, 0}; rijwaarde 8 = OFF, 9.. = recepten (0-7 zijn van CUSTOM 1-7 en BASIC).
#[no_mangle]
pub static mut LIJST: [[u32; 2]; MAXN + 2] = [[8, 0], [0x7fff_fffe, 0], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2],
    [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2],
    [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2], [0; 2]];
/// Teksten van de rijen (Latin-1, met nul afgesloten); NAMEN[MAXN+1] = wat er op de pagina Extra achter Recipes staat, NAMEN[MAXN+2] = Recipes zelf, NAMEN[MAXN+3] = titel van de pagina, NAMEN[MAXN+4] = CLASSIC CHROME.
pub const NL: usize = 24;
#[no_mangle]
pub static mut NAMEN: [[u8; NL]; MAXN + 5] = [[0; NL]; MAXN + 5];
#[no_mangle]
pub static mut LABELS: [u32; MAXN + 1] = [0; MAXN + 1];
#[no_mangle]
pub static mut LABEL_PAGINA: u32 = 0;
static mut PLAATS: [u8; MAXN + 1] = [0; MAXN + 1];

pub unsafe fn fw<T: Copy>(adres: usize) -> T { core::mem::transmute_copy(&adres) }
pub unsafe fn r32(a: usize) -> u32 { read_volatile(a as *const u32) }
pub unsafe fn w8(a: usize, v: u8) { write_volatile(a as *mut u8, v) }
/// Kopie in woorden; n is een veelvoud van 4.
pub unsafe fn kopie(naar: usize, van: usize, n: usize) { let mut i = 0; while i < n { write_volatile((naar + i) as *mut u32, r32(van + i)); i += 4; } }
pub unsafe fn gelijk(x: usize, y: usize, n: usize) -> bool { let mut i = 0; while i < n { if r32(x + i) != r32(y + i) { return false; } i += 4; } true }

/// Is er een recept gekozen?
pub unsafe fn gekozen() -> bool { KEUZE.actief != 0 }

const LIVE: usize = 0x9c_b2fc;
unsafe fn live(o: usize) -> u32 { r32(LIVE + o) }
/// Huidige opslagcode van een instelling (FUN_00793048, leest alleen).
unsafe fn nu(p: u16) -> u8 {
    let f: unsafe extern "C" fn(u32, u32) -> u32 = fw(0x79_3048); let c = f(p as u32, 0) as u8;
    #[cfg(feature = "ruisuit")] if p == ruis::PARAM { return ruis::code(c); }
    #[cfg(feature = "films")] if p == PAR[FILM] && blad::ver() { return film::code(c); }
    c
}
/// Functie die de firmware na een WB-wijziging gebruikt: zet de shift opnieuw in de live instellingen.
unsafe fn shift_vernieuwen() { let f: unsafe extern "C" fn(u32) = fw(0x78_69a4); f(live(4)) }
/// De shift van een recept geldt pas op een foto als de opnametaak (3) hem kent. Bij een menu stuurt de firmware haar instellingen zelf door (FUN_00ef5eec, bericht 0x20c); na het
/// aanzetten is er geen menu, dan doen wij dat. Terwijl het opnamescherm nog start, gooit de opnametaak dat bericht weg; is ze klaar, dan meldt ze 0x839. Dus opnieuw bij die melding,
/// en anders hoogstens een keer per seconde, nooit in de eerste seconde (elk bericht wekt ons weer), tot haar eigen kopie (0x122705c + 0xdc) klopt. DOORGEVEN = pogingen die nog mogen.
#[cfg(feature = "bewerk")] static mut DOORGEVEN: u32 = 0;
#[cfg(feature = "bewerk")] static mut DOORGEVEN_T: u32 = 0;
#[cfg(feature = "bewerk")] unsafe fn shift_doorgeven() {
    if DOORGEVEN == 0 || r32(0x9c_f4b0) != 3 { return; }
    shift_vernieuwen();
    if gelijk(0x122_7138, LIVE + 0xdc, 24) { DOORGEVEN = 0; return; }
    tikken!(t);
    if r32(0x9c_c040) != 0x839 && t.wrapping_sub(DOORGEVEN_T) < klok::ms(1000) { return; }
    DOORGEVEN_T = t; DOORGEVEN -= 1;
    let f: unsafe extern "C" fn() -> i32 = fw(0xef_5eec); f();
}
/// Eigen, bewaarde WB-shift van de huidige WB (as 1 = R, 0 = B), voorbij onze eigen haak.
unsafe fn eigen_shift(as_: u32) -> i32 {
    let aan = KEUZE.shift_aan; write_volatile(addr_of_mut!(KEUZE.shift_aan), 0);
    let f: unsafe extern "C" fn(u32) -> i32 = fw(0x79_e258); let v = f(as_);
    write_volatile(addr_of_mut!(KEUZE.shift_aan), aan); v
}
unsafe fn keuze_adres() -> usize { addr_of!(KEUZE.recept) as usize }

// ---------- lijst ----------
/// Vult lijst, namen en de volgorde uit de actieve bank. Kapotte recepten slaan we over.
/// Een regel heeft een nummer (de waarde - 8: 0 = Off, 1.. = recepten, `rijen` = New recipe) en een plaats in het beeld (0x9d1258). New recipe staat meteen onder Off,
/// dus de recepten staan een plaats verder dan hun nummer; van plaats naar nummer gaat langs LIJST (blad::onder_cursor). De camera neemt de tekst op plaats (LABELS), al het andere op nummer (NAMEN, PLAATS). Is er geen New recipe, dan zijn plaats en nummer gelijk.
unsafe fn lijst_bouwen() {
    let n = match recept::aantal(BANK) { Ok(n) => n, Err(_) => 0 };
    #[cfg(feature = "bewerk")] { blad::VRIJ = blad::ver() && n < MAXN; }
    let mut k = 1usize; let mut i = 0;
    while i < n && k <= MAXN {
        let a = BANK + 64 + i * REC;
        if recept::lees(a, st!(films)).is_some() { PLAATS[k] = i as u8; naam_zetten(k, a); rij_zetten(k); k += 1; }
        i += 1;
    }
    st!(rijen = k as u32);
    #[cfg(feature = "bewerk")] if blad::plaats_vrij() { blad::nieuw_regel(k); k += 1; }
    write_volatile(addr_of_mut!(LIJST[k]), [0x7fff_fffe, 0]);
    rij_zoeken();
}
unsafe fn regel_zetten(plaats: usize, k: usize) { write_volatile(addr_of_mut!(LIJST[plaats]), [8 + k as u32, onder(k)]); LABELS[plaats] = addr_of!(NAMEN[k]) as u32; }
#[cfg(feature = "bewerk")] unsafe fn rij_zetten(k: usize) { regel_zetten(if k != 0 && blad::plaats_vrij() { k + 1 } else { k }, k) }
#[cfg(not(feature = "bewerk"))] unsafe fn rij_zetten(k: usize) { regel_zetten(k, k) }
/// Menuknoop onder een rij: het blad van dat recept.
#[cfg(feature = "bewerk")] unsafe fn onder(k: usize) -> u32 { blad::regel(k) }
#[cfg(not(feature = "bewerk"))] unsafe fn onder(_k: usize) -> u32 { 0 }
/// Rijen in de lijst, met NEW RECIPE erbij als die er is.
#[cfg(feature = "bewerk")] unsafe fn alle_rijen() -> u32 { blad::rijen() }
#[cfg(not(feature = "bewerk"))] unsafe fn alle_rijen() -> u32 { st!(rijen) }
unsafe fn naam_zetten(k: usize, recept: usize) {
    let d = addr_of_mut!(NAMEN[k]) as usize; let mut i = 0;
    while i < 20 { let c = b(recept + 4 + i); w8(d + i, c); if c == 0 { break; } i += 1; }
    w8(d + i, 0);
}
/// Welke rij is het actieve recept? Vergelijkt de volledige inhoud, zodat een andere kaart nooit een verkeerde rij geeft.
unsafe fn rij_zoeken() {
    let mut r = 0u32;
    if KEUZE.actief != 0 { let mut k = 1; while k < st!(rijen) as usize { if gelijk(keuze_adres(), BANK + 64 + PLAATS[k] as usize * REC, REC) { r = k as u32; break; } k += 1; } }
    st!(rij = r);
    pagina_naam();
}
unsafe fn pagina_naam() {
    if KEUZE.actief != 0 { naam_zetten(MAXN + 1, keuze_adres()); }
    else { let d = addr_of_mut!(NAMEN[MAXN + 1]) as usize; w8(d, b'O'); w8(d + 1, b'F'); w8(d + 2, b'F'); w8(d + 3, 0); }
}
unsafe fn beginnen() {
    if BANK != 0 { return; }
    let t = teksten::tekst(1, teksten::EIGEN, false); let d = addr_of_mut!(NAMEN[0]) as usize;
    let mut i = 0; while i < t.len() && i < NL - 1 { if let Some(c) = t.get(i) { w8(d + i, *c); } i += 1; }
    rij_zetten(0); LABEL_PAGINA = addr_of!(NAMEN[MAXN + 1]) as u32;
    write_volatile(addr_of_mut!(BANK), addr_of!(INGEBOUWD) as usize);
    lijst_bouwen();
}

/// Begin van FUN_00f1e248(actie, menu, parameter, *menustand): op welke waarde komt de cursor? Actie 7 = de lijst gaat open.
#[no_mangle]
pub unsafe extern "C" fn cursor_bepalen(f: *mut Frame) -> u32 {
    #[cfg(feature = "bewerk")] if blad::ver() { if let Some(v) = blad::cursor((*f).r0, r32((*f).r3 as usize)) { (*f).r0 = v; return 1; } }
    #[cfg(feature = "macroknop")] if (*f).r2 == 0xe && r32((*f).r3 as usize) == addr_of!(knop::KNOP_KNOOP) as u32 { (*f).r0 = knop::waarde(); return 1; }
    #[cfg(feature = "ruisuit")] if ruis::cursor(f) { return 1; }
    #[cfg(feature = "films")] if blad::ver() { if let Some(v) = film::cursor((*f).r2) { (*f).r0 = v; return 1; } }
    if (*f).r2 != 0xa3 { return 0; }
    beginnen();
    let d = r32((*f).r3 as usize); let ons = is_lijst!(d);
    if !ons { return 0; }
    if (*f).r0 == 7 { openen(); #[cfg(feature = "bewerk")] if blad::ver() { blad::lijst_open(); } scherm::vakmaat(alle_rijen()); }
    #[cfg(feature = "voorc")] if d == Q_KNOOP && blad::plaats_vrij() { write_volatile(0x9d_1408 as *mut u32, 2); }          // in Q is er geen rij New recipe (plaats 1): het wiel gaat van Off meteen naar het eerste recept
    (*f).r0 = 8 + st!(rij);
    1
}
/// Is dit een menuknoop met onze lijst? Die van de pagina Extra; en met `voorc` ook Edit recipes in het opnamemenu en het vak in Q.
#[cfg(feature = "voorc")] unsafe fn is_lijst(d: u32) -> bool { d == st!(knoop) || d == addr_of!(KNOOP2) as u32 || d == Q_KNOOP }
#[cfg(feature = "voorc")] pub const Q_KNOOP: u32 = 0x77_61cc;          // menu 0x3c, instelling 0xa3: het eerste vak van Q (lijst 0x77839c wordt LIJST)
/// Menupunt Edit recipes (op de plaats van EDIT/SAVE CUSTOM SETTING, ook met Q lang): dezelfde lijst, maar OK opent het blad.
#[cfg(feature = "voorc")] #[no_mangle] pub static mut KNOOP2: [u32; 6] = [1, 0xa3, 7, 0, 0x77_9754, 0];
/// Op de plaats van FUN_00f0f2c8(0xa3, 7, 1) in FUN_00f12184: in deze stand kan er in Q geen CUSTOM gekozen worden (Panorama, bracketing). Bij ons evenmin een recept.
#[cfg(feature = "voorc")] #[no_mangle]
pub unsafe extern "C" fn q_grijs() { if r32(0x9d_1254) == Q_KNOOP { let mut i = 0; while i < r32(0x9d_16ac) as usize { write_volatile((0x9d_1404 + 4 * i) as *mut u32, 1); i += 1; } } }
/// Begin van FUN_00f0ee38(richting): cursor een rij verder (0xf) of terug (0x10). Blijft de toets ingedrukt (herhaling: bit 0x40 bij het
/// toetsbericht), dan gaat onze lijst per blad van 7; aan het begin en einde stopt ze eerst.
#[no_mangle]
pub unsafe extern "C" fn cursor_stap(f: *mut Frame) -> u32 {
    if !is_lijst!(r32(0x9d_1254)) || r32(0x9c_c048) & 0x40 == 0 { return 0; }
    let n = alle_rijen(); let c = r32(0x9d_1258); let zet = |v: u32| write_volatile(0x9d_1258 as *mut u32, v);
    if n < 9 { return 0; }
    if (*f).r0 == 0xf { if c + 1 < n { zet(if c + 7 < n { c + 6 } else { n - 2 }); } }
    else if (*f).r0 == 0x10 && c > 0 { zet(if c > 7 { c - 6 } else { 1 }); }
    0
}
/// Onze lijst gaat open: de eigen instellingen vastleggen. OFF en alles wat een recept openlaat, komt hiervandaan.
unsafe fn openen() {
    let mut i = 0;
    while i < N {
        let c = nu(PAR[i]);
        // Staat een waarde nog zoals het recept haar zette, dan is de eigen waarde die van voor het recept; anders heeft de gebruiker haar gewijzigd.
        EIGEN[i] = if KEUZE.actief != 0 && c == KEUZE.gezet[i] { KEUZE.basis[i] } else { c };
        i += 1;
    }
}
/// Begin van FUN_007838b8(wat): de firmware bewaart (0, 2) of herstelt (1, 3) haar live instellingen en instellingenblok; 1 = annuleren van een
/// menu, 3 = BASIC in het Q-menu. De receptkeuze hoort bij die instellingen en gaat gewoon mee, dus ook een voorvertoning of een half
/// gewijzigde WB-shift komt vanzelf goed terug.
#[no_mangle]
pub unsafe extern "C" fn stand_kopie(f: *mut Frame) -> u32 {
    #[cfg(feature = "macroknop")] knop::kopie((*f).r0);
    #[cfg(feature = "ruisuit")] ruis::kopie((*f).r0);
    #[cfg(feature = "films")] if blad::ver() { film::kopie((*f).r0); }
    match (*f).r0 {
        0 => KOPIE1 = KEUZE,
        1 => KEUZE = KOPIE1,
        2 => KOPIE2 = KEUZE,
        _ => KEUZE = KOPIE2,
    }
    if (*f).r0 & 1 != 0 && BANK != 0 { rij_zoeken(); }
    st!(controleer = 1);
    0
}

/// Plaats van NOISE REDUCTION in PAR.
#[cfg(feature = "ruisuit")] const RUIS: usize = 9;
#[cfg(feature = "ruisuit")] const _: () = assert!(PAR[RUIS] == ruis::PARAM);
/// Plaats van FILM SIMULATION in PAR.
#[cfg(feature = "films")] const FILM: usize = 6;
#[cfg(feature = "films")] const _: () = assert!(PAR[FILM] == 0x3d);
/// Film na het laden van een recept of OFF; zonder STIJL.BIN bestaan de onze niet.
#[cfg(feature = "films")] unsafe fn film_zet(c: u8) { if blad::ver() { film::zet(c); } }
/// Onze filmcode (film::CODE + 1 tot 9, vast in recepten en LAATSTE.BIN) -> wat de camera krijgt; ook zonder STIJL.BIN.
#[cfg(feature = "films")] pub const fn film_echt(c: u8) -> u8 { match c { 0x21..=0x25 => 0, 0x26 => 6, 0x27 => 4, 0x28 => 3, 0x29 => 5, _ => c } }
// ---------- laden ----------
unsafe fn uitzetten() -> bool { let was = KEUZE.shift_aan != 0; KEUZE = GEEN; st!(rij = 0); pagina_naam(); was }

/// Vervangt de aanroep van FUN_00f13e68(slot) op 0xf24ee4. De firmware past een regel al toe zodra de cursor erop komt (voorvertoning).
/// Rij 0-6 = CUSTOM 1-7 van de camera, rij 8 = OFF, 9.. = recept: dan leest de camera haar eigen laadroutine uit een schijnslot
/// dat wij beantwoorden (slot_lezen). Het CUSTOM-geheugen wordt dus nooit geschreven.
#[no_mangle]
pub unsafe extern "C" fn recept_laden(slot: u32) {
    let laden: unsafe extern "C" fn(u32) = fw(0xf1_3e68);
    #[cfg(feature = "voorc")] if slot >= 8 && r32(0x9d_1254) == addr_of!(KNOOP2) as u32 && blad::ver() && !blad::DWING { return; }          // Edit recipes: bladeren wijzigt de camera niet
    #[cfg(feature = "bewerk")] if slot == 8 + st!(rijen) && blad::plaats_vrij() {          // cursor op NEW RECIPE: de camera zoals ze stond
        KEUZE = blad::huidig(addr_of_mut!(DOEL)); let vorig = b(0x9d_1b6c); laden(0x5200_0000 + slot); w8(0x9d_1b6c, vorig); #[cfg(feature = "ruisuit")] ruis::zet(DOEL[RUIS] == ruis::UIT); #[cfg(feature = "films")] film_zet(DOEL[FILM]); rij_zoeken(); shift_vernieuwen(); return;
    }
    if slot < 8 || slot >= 8 + st!(rijen) { let was = uitzetten(); laden(slot); #[cfg(feature = "ruisuit")] ruis::zet(false); #[cfg(feature = "films")] film_zet(0); if was { shift_vernieuwen(); } return; }
    let k = (slot - 8) as usize;
    uitzetten();
    DOEL = EIGEN;
    let mut r = None;
    if k != 0 {
        let a = BANK + 64 + PLAATS[k] as usize * REC;
        r = recept::lees(a, st!(films));
        if let Some(x) = &r {
            kopie(addr_of_mut!(KEUZE.recept) as usize, a, REC);
            let mut i = 0; while i < N { if let Some(c) = recept::code(x, i) { DOEL[i] = c; } i += 1; }
        }
    }
    let vorig = b(0x9d_1b6c);                 // laatst gekozen CUSTOM (ook voor BEWERKEN/BEWAREN): niet veranderen
    laden(0x5200_0000 + slot);
    w8(0x9d_1b6c, vorig);
    #[cfg(feature = "ruisuit")] ruis::zet(DOEL[RUIS] == ruis::UIT);
    #[cfg(feature = "films")] film_zet(DOEL[FILM]);
    if let Some(x) = &r {
        if x.wb != LAAT { KEUZE.shift_r = x.wbr; KEUZE.shift_b = x.wbb; KEUZE.wb = live(0xd0); write_volatile(addr_of_mut!(KEUZE.shift_aan), 3); }
        let mut i = 0; while i < N { KEUZE.gezet[i] = if recept::code(x, i).is_some() { nu(PAR[i]) } else { 0xff }; i += 1; }
        KEUZE.basis = EIGEN; KEUZE.actief = 1; st!(rij = k as u32); pagina_naam();
    }
    shift_vernieuwen();
    st!(geladen = st!(geladen).wrapping_add(1));
}
/// Het schijnslot 0x5200xxxx in de getter 0x78fb50(instelling, bank, standaard, slot). Onbekende instelling: huidige waarde (slot 7).
#[no_mangle]
pub unsafe extern "C" fn slot_lezen(instelling: u32) -> u32 {
    let mut i = 0; while i < N { if PAR[i] as u32 == instelling { #[cfg(feature = "ruisuit")] if i == RUIS { return ruis::echt(DOEL[i]) as u32; } #[cfg(feature = "films")] if i == FILM { return film_echt(DOEL[i]) as u32; } return DOEL[i] as u32; } i += 1; }
    0xffff_ffff
}
// ---------- WB-shift zonder de eigen shift te overschrijven ----------
/// Begin van FUN_0079e258(as): bewaarde WB-shift van de huidige WB, as != 0 = R. Met een recept antwoorden wij.
#[no_mangle]
pub unsafe extern "C" fn shift_lezen(f: *mut Frame) -> u32 {
    let r = (*f).r0 != 0;
    if read_volatile(addr_of!(KEUZE.shift_aan)) & (if r { 1 } else { 2 }) == 0 || live(0xd0) != KEUZE.wb { return 0; }
    (*f).r0 = if r { KEUZE.shift_r } else { KEUZE.shift_b } as i32 as u32;
    1
}
/// Begin van FUN_0079e154 / FUN_0079e050: de gebruiker verandert R / B zelf. Vanaf dan telt zijn waarde; annuleert hij, dan zet stand_kopie dit terug.
#[no_mangle]
pub unsafe extern "C" fn shift_r_bewaren(_f: *mut Frame) -> u32 { shift_eigen(1); 0 }
#[no_mangle]
pub unsafe extern "C" fn shift_b_bewaren(_f: *mut Frame) -> u32 { shift_eigen(2); 0 }
unsafe fn shift_eigen(bit: u8) { let aan = KEUZE.shift_aan; KEUZE.shift_aan = aan & !bit; }

// ---------- hoofdlus: kaart en onthouden ----------
/// Is de starter van de menustijl (0x3f000, keten/starter) nog bezig met STIJL.BIN?
unsafe fn stijl_leest() -> bool { anderen::stijl_leest() || andere_bezig() }
/// Leest of schrijft een van de latere onderdelen (verhoudingen 'XP3V', effecten 'XP3E') net een bestand? Die maken ons daarna zelf wakker.
#[cfg(feature = "samen")]
unsafe fn andere_bezig() -> bool { anderen::verhouding_bezig() || anderen::effecten_bezig() }
#[cfg(not(feature = "samen"))]
unsafe fn andere_bezig() -> bool { false }
/// Deed de firmware haar eigen eerste ronde al? FUN_00ee6a5c zet dan de vorige stand (0xee7164, bij de start 0xff) gelijk aan de stand nu (0x9c8a8c).
/// Kent de firmware de stand zelf niet (0xff), dan telt elk verwerkt bericht 0x82b (0x9cc040 = bericht dat net klaar is) en kan er niets geteld worden.
unsafe fn eerste_ronde() -> bool { b(0xee_7164) != 0xff || (b(0x9c_8a8c) == 0xff && r32(0x9c_c040) == 0x82b) }
/// Vervangt de aanroep van FUN_00f09014 aan het begin van elke ronde van hoofdtaak 1 (0xe2e830): een punt tussen twee berichten in.
#[no_mangle]
pub unsafe extern "C" fn hoofdlus() {
    let f: unsafe extern "C" fn() = fw(0xf0_9014); f();
    beginnen();
    // Eerst dit, dan pas kijken of er iets klaar ligt; de bestandstaak doet het omgekeerd. Zo ziet minstens een van de twee de ander.
    if st!(loopt) != 2 { st!(loopt = if eerste_ronde() { 2 } else { 1 }); }
    #[cfg(feature = "bewerk")] ronde_ver();
    #[cfg(feature = "bewerk")] if blad::ver() { blad::ronde(); }
    #[cfg(feature = "bewerk")] if r32(0x9d_16b8) == 0 { shift_doorgeven(); }
    if st!(bezig) != 0 || r32(0x9d_16b8) != 0 { return; }          // niets doen zolang er een menu open staat
    #[cfg(feature = "ruisuit")] if ruis::RUIS_UIT != 0 && nu(ruis::PARAM) != ruis::UIT { ruis::zet(false); st!(controleer = 1); }          // de camera zelf ging weg van -2 (Reset)
    #[cfg(feature = "films")] if blad::ver() && film::nazien() { st!(controleer = 1); }
    if st!(gelezen) != 0 {
        st!(gelezen = 0);
        #[cfg(feature = "bewerk")] if st!(kaart) == kaart::GOED { kaart::overnemen(); }
        write_volatile(addr_of_mut!(BANK), if st!(kaart) == kaart::GOED { addr_of!(KAARTBANK) as usize } else { addr_of!(INGEBOUWD) as usize });
        if st!(hersteld) == 0 { herstellen(); } else { st!(controleer = 1); }
        lijst_bouwen();
    }
    if stijl_leest() { return; }                                   // eerst STIJL.BIN, dan pas onze bestanden: nooit twee tegelijk
    if st!(kaart_nieuw) != 0 { if kaart::klaar() { st!(kaart_nieuw = 0); kaart::lezen(st!(hersteld) == 0); } return; }
    if st!(controleer) != 0 && st!(hersteld) != 0 && kaart::klaar() {
        st!(controleer = 0);
        kaart::vastleggen();
    }
    #[cfg(feature = "macroknop")] if st!(bezig) == 0 && st!(hersteld) != 0 { knop::ronde(); }
}
/// Het blad staat in STIJL.BIN: het telt mee zodra de starter (0x3f000) dat bestand gelezen en goedgekeurd heeft (stand 2 of 3). Dan staat ook New recipe in de lijst.
#[cfg(feature = "bewerk")] unsafe fn ronde_ver() {
    let v = r32(plaatsen::STARTER) == plaatsen::MERK_STARTER as u32 && matches!(r32(plaatsen::STARTER + plaatsen::ST_STAND), 2 | 3);
    if v == blad::ver() || r32(0x9d_16b8) != 0 { return; }          // niet met een open menu
    if v { blad::tabellen(); #[cfg(feature = "films")] film::aan(false); } write_volatile(addr_of_mut!(blad::VER), v); lijst_bouwen();
}
/// Wat de camera zelf bewaart voor instelling i.
#[inline(always)] unsafe fn echt_nu(i: usize) -> u8 { let c = nu(PAR[i]); #[cfg(feature = "ruisuit")] if i == RUIS { return ruis::echt(c); } #[cfg(feature = "films")] if i == FILM { return film_echt(c); } c }
unsafe fn laatste_crc(d: usize) -> u32 { !recept::crc_deel(recept::crc_deel(!0, d, 60), d + 64, REC) }
/// Bestand LAATSTE.BIN: +0 'XPRL', +4 versie 2, +5 actief, +6 shift_aan, +7 WB, +8/9 shift R/B, +10/11 eigen shift R/B van die WB,
/// +12 basis (14), +26 gezet (14), +40 de 14 instellingen nu, +54 NOISE REDUCTION Off (bit 0 nu, 1 in basis, 2 in gezet; daar staat dan -2), +55 onze film nu, +56 in basis, +57 in gezet (daar staat dan de film van de camera), +58/59 die van FILM 1-3, +60 CRC van alle andere bytes, +64 het recept zelf. Zonder recept: alles nul na de versie.
pub unsafe fn momentopname(d: usize) {
    let mut i = 0; while i < kaart::LAATSTE_N { write_volatile((d + i) as *mut u32, 0); i += 4; }
    w8(d, b'X'); w8(d + 1, b'P'); w8(d + 2, b'R'); w8(d + 3, b'L'); w8(d + 4, 2);
    if KEUZE.actief != 0 {
        w8(d + 5, 1); w8(d + 6, KEUZE.shift_aan); w8(d + 7, KEUZE.wb as u8); w8(d + 8, KEUZE.shift_r as u8); w8(d + 9, KEUZE.shift_b as u8);
        w8(d + 10, eigen_shift(1) as u8); w8(d + 11, eigen_shift(0) as u8);
        i = 0; while i < N { w8(d + 12 + i, KEUZE.basis[i]); w8(d + 26 + i, KEUZE.gezet[i]); w8(d + 40 + i, nu(PAR[i])); i += 1; }
        #[cfg(feature = "ruisuit")] { i = 12; while i < 54 { w8(d + i + RUIS, ruis::echt(b(d + i + RUIS))); i += 14; } }
        #[cfg(feature = "films")] { for (o, p) in [(12, 56), (26, 57)] { let c = b(d + o + FILM); let v = c.wrapping_sub(film::CODE); if v < 16 { w8(d + p, v); w8(d + o + FILM, film_echt(c)); } } w8(d + 40 + FILM, film_echt(b(d + 40 + FILM))); }
        kopie(d + 64, keuze_adres(), REC);
    }
    #[cfg(feature = "films")] if blad::ver() { film::bewaar(d); }
    #[cfg(feature = "ruisuit")] { let is = |v: u8, b: u8| if v == ruis::UIT { b } else { 0 }; w8(d + 54, is(nu(ruis::PARAM), 1) | if KEUZE.actief != 0 { is(KEUZE.basis[RUIS], 2) | is(KEUZE.gezet[RUIS], 4) } else { 0 }); }
    let c = laatste_crc(d).to_le_bytes(); i = 0; while i < 4 { w8(d + 60 + i, c[i & 3]); i += 1; }
}
/// Na het aanzetten: het laatst gekozen recept opnieuw laten gelden, maar alleen als de camera nog precies zo staat als toen.
/// Kwam er intussen een start zonder kaart met andere instellingen, dan hebben die voorrang.
unsafe fn herstellen() {
    let d = kaart::laatste();
    if d == 0 { st!(hersteld = 2); return; }
    if b(d) != b'X' || b(d + 1) != b'P' || b(d + 2) != b'R' || b(d + 3) != b'L' || b(d + 4) != 2 || laatste_crc(d) != r32(d + 60) { st!(hersteld = 4); return; }
    #[cfg(feature = "ruisuit")] if b(d + 54) & 1 != 0 { ruis::terug(true); }          // telt enkel als de camera nog op -2 staat (hoofdlus)
    #[cfg(feature = "films")] if blad::ver() { film::terug(d); }
    if b(d + 5) == 0 { st!(hersteld = 2); return; }
    if recept::lees(d + 64, st!(films)).is_none() { st!(hersteld = 4); return; }
    let mut zelfde = eigen_shift(1) as u8 == b(d + 10) && eigen_shift(0) as u8 == b(d + 11) && live(0xd0) as u8 == b(d + 7);
    // ISO (0x103, 0xf8, 0xfc, 0xfe, 0x100) telt niet mee: die wijzigt een gebruiker vaak en ze hangt niet aan de shift.
    let mut i = 0; while i < N { if !matches!(i, 3 | 5 | 8 | 10 | 13) && echt_nu(i) != b(d + 40 + i) { zelfde = false; } i += 1; }
    if !zelfde { st!(hersteld = 3); return; }
    KEUZE.shift_aan = b(d + 6) & 3; KEUZE.wb = b(d + 7) as u32; KEUZE.shift_r = b(d + 8) as i8; KEUZE.shift_b = b(d + 9) as i8;
    i = 0; while i < N { KEUZE.basis[i] = b(d + 12 + i); KEUZE.gezet[i] = b(d + 26 + i); i += 1; }
    #[cfg(feature = "ruisuit")] { if b(d + 54) & 2 != 0 { KEUZE.basis[RUIS] = ruis::UIT; } if b(d + 54) & 4 != 0 { KEUZE.gezet[RUIS] = ruis::UIT; } }
    #[cfg(feature = "films")] { let v = b(d + 56); if v != 0 { KEUZE.basis[FILM] = film::CODE + v; } let v = b(d + 57); if v != 0 { KEUZE.gezet[FILM] = film::CODE + v; } }
    kopie(addr_of_mut!(KEUZE.recept) as usize, d + 64, REC);
    KEUZE.actief = 1;
    st!(hersteld = 1);
    shift_vernieuwen();
    #[cfg(feature = "bewerk")] { DOORGEVEN = 100; }
}

/// Begin van FUN_00965050 (bestandstaak koppelt een kaart): alleen onthouden.
#[no_mangle]
pub unsafe extern "C" fn kaart_gekoppeld(_f: *mut Frame) -> u32 { st!(kaart_nieuw = 1); #[cfg(feature = "macroknop")] knop::kaart_nieuw(); #[cfg(feature = "bewerk")] { blad::MISLUKT = false; } 0 }

#[no_mangle]
pub unsafe extern "C" fn vak_tekst(f: *mut u32) -> u32 { scherm::vak(f) }
#[no_mangle]
pub unsafe extern "C" fn cel_tekst(f: *mut u32) -> u32 { scherm::cel(f) }
#[no_mangle]
pub unsafe extern "C" fn lijst_tekenen(f: *mut Frame) -> u32 { scherm::voetregel(f) }
extern "C" { fn cel_gewoon(); }
#[repr(transparent)]
pub struct Sprong(unsafe extern "C" fn());
unsafe impl Sync for Sprong {}
#[no_mangle]
pub static mut VERDER_VAK: u32 = 0;            // vult onze/recepten.py in: het BOX-stukje van cc_menu.py
#[no_mangle]
pub static mut VERDER_NAAM: u32 = 0x143_3604;
#[no_mangle]
pub static mut VERDER_CEL: Sprong = Sprong(cel_gewoon);

/// memset/memcpy voor de compiler (geen libc).
#[no_mangle]
pub unsafe extern "C" fn memset(d: *mut u8, v: i32, n: usize) -> *mut u8 { let mut i = 0; while i < n { write_volatile(d.add(i), v as u8); i += 1; } d }
#[no_mangle]
pub unsafe extern "C" fn memcpy(d: *mut u8, s: *const u8, n: usize) -> *mut u8 { let mut i = 0; while i < n { write_volatile(d.add(i), read_volatile(s.add(i))); i += 1; } d }
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }
