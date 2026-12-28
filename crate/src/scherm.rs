//! Tekenen: titels in de lijst en op de menupagina, voetregel onder de lijst. Enkel met tekstfuncties van de firmware.
use crate::{b, fw, r32, st, teksten, Frame, NAMEN, NL};
use crate::is_lijst;
use crate::plaatsen as P;
use crate::recept::MAXN;
use core::ptr::{addr_of, read_volatile, write_volatile};
pub const TAAL: usize = 0x9d_6738;    // taalnummer van de camera (1 = English)
const FONT: usize = 0x9d_6778;        // geladen font (5 = Latijns)
const STIJL: usize = 0x12b_9830;      // tekststand van de firmware; +0x16 = breedte in procent (0 = 100)
const NORMAAL: i32 = 84;               // procent van 36 punten: letterbreedte 30
const RECHTS: i32 = 620;               // rechterkant van waarden in een menu
const VRIJ_N: usize = 0x12b_99bc;
/// Begin van die tabel (INFO_GAP in cc_menu.py). Rode peaking en 4:3 preview schuiven ze op; bouw_code.sh geeft de plaats, onze/recepten.py kijkt ze na.
pub const INFO_GAP: usize = match option_env!("INFO_GAP") { Some(s) => { let b = s.as_bytes(); let (mut i, mut v) = (0, 0); while i < b.len() { v = 10 * v + (b[i] - b'0') as usize; i += 1; } v } None => 0x14b_b800 };
const INFO: usize = INFO_GAP + 3 * 0x50;   // maat van het uitklapvak van onze rij (kopie van cc_menu.py): zichtbare rijen, rijen, beginrij
static BEGIN: [u8; 8] = [0, 9, 7, 7, 5, 5, 4, 3];
pub unsafe fn vakmaat(rijen: u32) {
    let z = if rijen > 7 { 7 } else { rijen as usize };
    crate::w8(INFO, z as u8); crate::w8(INFO + 1, rijen as u8); crate::w8(INFO + 2, match BEGIN.get(z) { Some(x) => *x, None => 3 });
    #[cfg(feature = "voorc")] { let mut i = 0; while i < 3 { crate::w8(INFO - 3 + i, b(INFO + i)); i += 1; } }          // rij 0x4f (Edit recipes) toont dezelfde lijst
}
/// Is dit adres een van onze namen?
#[cfg(feature = "bewerk")] unsafe fn van_ons(p: u32) -> bool { extern "C" { static VER_BEGIN: u32; static VER_EINDE: u32; } let a = addr_of!(VER_BEGIN) as u32; p.wrapping_sub(P::RECEPTEN as u32) < (P::RECEPTEN_EINDE - P::RECEPTEN) as u32 || p.wrapping_sub(a) < addr_of!(VER_EINDE) as u32 - a }          // alles in ons gebied is tekst van ons, en alles van het blad in STIJL.BIN
#[cfg(not(feature = "bewerk"))] unsafe fn van_ons(p: u32) -> bool { let a = addr_of!(NAMEN) as u32; p.wrapping_sub(a) < (NL * (MAXN + 5)) as u32 }
/// Dunne menustijl van STIJL.BIN: (iconen en kleuren actief, dun font geladen). Zonder starter, zonder bestand of afgekeurd: allebei nee.
unsafe fn dunne_stijl() -> (bool, bool) {
    let aan = r32(P::STARTER) == P::MERK_STARTER as u32 && r32(P::STARTER + P::ST_STAND) == 3;          // 'XPST', stand 3 = actief (starter)
    (aan, aan && r32(P::STIJL_FONT) == 1)                                       // MOD_STATUS.hoofdfont van STIJL.BIN
}
/// Zinskapitalen: enkel waar de menustijl ze ook gebruikt (Engels en Nederlands).
unsafe fn klein() -> bool { dunne_stijl().1 && matches!(r32(TAAL), 1 | 9) }
/// Echte breedte van een tekst in het geladen font, op `proc` procent (meetfunctie van de firmware, tekent niets).
unsafe fn meet(t: *const u16, proc: i32) -> i32 {
    let f: unsafe extern "C" fn(*const u16, i32, i32, i32, i32, i32, u32, u32, u32, u32, *mut u16, u32) -> i32 = fw(0x148_7c1c);
    let mut b = 0u16;
    if f(t, 36 * proc / 100, 36, 0, 0, 0, 0, 0, 0, 0, &mut b, 0) == 0 { 0 } else { b as i32 }
}
/// Zoals `meet`, maar in de fonts 0, 4 en 6 (talen 12, 13, 22, 26, 30) staan onze letters in vaste vakjes van 17 punten (bij 84 procent) en meet de firmware
/// te weinig: een lange titel liep daar als waarde 11 punten van het scherm (proef/talen.py).
unsafe fn breed(t: *const u16, n: usize, font: u32, proc: i32) -> i32 {
    let m = meet(t, proc); let vast = (n as i32 * 17 * proc + NORMAAL - 1) / NORMAAL;
    if matches!(font, 0 | 4 | 6) && vast > m { vast } else { m }
}
/// Onze vaste teksten hangen van stijl en taal af; de rest (titels uit de receptbank) staat gewoon in NAMEN.
unsafe fn vaste(p: u32) -> Option<&'static [u8]> {
    let n = |i: usize| addr_of!(NAMEN[i]) as u32;
    let w = if p == n(0) { teksten::EIGEN } else if p == n(MAXN + 2) { teksten::TITEL } else if p == n(MAXN + 3) { teksten::KOP } else if p == n(MAXN + 4) { teksten::FILM } else if p == n(MAXN + 1) && !crate::gekozen() { teksten::UIT } else { return None; };
    Some(teksten::tekst(r32(TAAL), w, klein()))
}
/// Waar een tekst rechts eindigt. De lange namen van de extra films staan links van de keuzelijst, zoals die van de camera.
#[cfg(feature = "films")] unsafe fn rechts(p: u32) -> i32 { if p > P::STIJL as u32 { crate::film::rechts(p) } else { -RECHTS } }
#[cfg(not(feature = "films"))] #[inline(always)] fn rechts(_p: u32) -> i32 { -RECHTS }
/// Tekst op (x, y), hoogstens `max` punten breed; een lange titel wordt smaller gezet. x < 0: rechts uitlijnen op -x.
unsafe fn teken(p: u32, x: i32, y: i32, max: i32) {
    let mut t = [0u16; NL + 1]; let mut n = 0usize; let font = r32(FONT);
    let v = vaste(p);
    while n < NL { let c = match v { Some(s) => match s.get(n) { Some(c) => *c, None => 0 }, None => b(p as usize + n) }; if c == 0 { break; } if let Some(d) = t.get_mut(n) { *d = teksten::letter(c, font); } n += 1; }
    #[cfg(feature = "bewerk")] if p.wrapping_sub(addr_of!(NAMEN) as u32) >= (NL * (MAXN + 5)) as u32 && !crate::blad::is_naam(p) && !q_deel(p) && !klein() { for c in t.iter_mut() { if *c >= 0x61 && *c <= 0x7a { *c -= 0x20; } } }
    if n == 0 { return; }
    // zelfde maat als de menuteksten van de firmware (30x36, regel van 48); te breed = letters smaller, tot het past
    let mut proc = NORMAAL; let mut br = breed(t.as_ptr(), n, font, proc);
    while br > max && proc > 40 { proc -= 1; br = breed(t.as_ptr(), n, font, proc); }
    let x = if x < 0 { -x - br } else { x };
    #[cfg(feature = "voorc")] let x = if x == Q_MIDDEN { if br > 156 { 2 } else { 80 - br / 2 } } else { x };          // midden in het vak (0-160)
    let bewaar: unsafe extern "C" fn() = fw(0x148_72cc); let terug: unsafe extern "C" fn() = fw(0x148_72a8);
    let zet: unsafe extern "C" fn(usize, i32, u32) = fw(0x148_72f0);
    let tekst: unsafe extern "C" fn(*const u16, u32, u32, u32) -> i32 = fw(0x148_92f4);
    bewaar(); zet(0x143_3aa8, x, 0); zet(0x143_3aa4, y, 0);
    write_volatile((STIJL + 0x16) as *mut u16, proc as u16);
    tekst(t.as_ptr(), 2, 0xffff, 0xffff);
    terug();
}
/// FUN_0143324c(kolom, rechterkolom, bovenrij, onderrij, .., stand, tekst). f: r4, r5, r0-r3, r12, lr, dan de stapelargumenten.
pub unsafe fn vak(f: *mut u32) -> u32 {
    let a = |i: usize| read_volatile(f.add(i));
    let p = a(10);
    // 'Chrome' als waarde in FILM SIMULATION BKT: het teken 1215 begint daar vast op 540 en ons woord is langer; rechts gelijk met Provia en Velvia (580)
    if p == 1215 && a(2) as i8 == -20 && r32(0x9d_1254) == 0x77_9294 && dunne_stijl().1 { write_volatile(f.add(2), 26); return 0; }
    if !van_ons(p) { return 0; }
    #[cfg(feature = "bewerk")] if a(2) as i8 == -20 && crate::blad::ons().is_some() { teken(p, -580, (a(4) as i8 as i32 - 1) * 24, 260); return 1; }          // waarde op het blad
    let (k, boven, onder) = (a(2) as i8 as i32, a(4) as i8 as i32, a(5) as i8 as i32);
    let y = (boven - 1) * 24 + if a(9) == 2 { ((onder - boven + 1) * 24 - 48) / 2 } else { 0 };
    if k == -20 { teken(p, rechts(p), y, 340) } else { let x = (k - 1) * 20; teken(p, x, y, 624 - x) }
    1
}
/// FUN_01433480(kolom, rij, tekst, ..).
pub unsafe fn cel(f: *mut u32) -> u32 {
    #[cfg(feature = "bewerk")] { let p = read_volatile(f.add(4)); let t = if crate::blad::ver() { crate::blad::titel(p) } else { 0 }; if t != 0 { teken(t, 80, if p >= 0x3f7 { 96 } else { 24 }, 480); return 1; } }
    let a = |i: usize| read_volatile(f.add(i));
    #[allow(unused_mut)] let mut p = a(4);
    #[cfg(feature = "fnknop")] if p == KOP_CUSTOM && read_volatile(addr_of!(ONZE_KOP)) { p = addr_of!(NAMEN[MAXN + 2]) as u32; }
    if !van_ons(p) { return 0; }
    let (k, rij) = (a(2) as i8 as i32, a(3) as i8 as i32); let y = (rij - 1) * 24;
    #[cfg(feature = "voorc")] if rij == -20 { teken(p, 20, 0, 600); return 1; }          // titel boven Q: de camera haalt de plaats uit de tekst zelf
    if k == -20 { teken(p, rechts(p), y, 340) } else { let x = (k - 1) * 20; teken(p, x, y, 624 - x) }
    1
}

/// Rechtstreeks met Fn geopend (FUN_014486e8, aanroep op 0x1449140): de camera kiest de titelbalk op rijnummer en kent het onze niet. Zelfde balk als bij
/// SELECT CUSTOM SETTING (FUN_0145da20, bericht 0xb8), met onze naam erin; `cel` wisselt de tekst enkel tijdens deze ene aanroep.
#[cfg(feature = "fnknop")] const KOP_CUSTOM: u32 = 0xb8;
#[cfg(feature = "fnknop")] static mut ONZE_KOP: bool = false;
#[cfg(feature = "fnknop")]
unsafe fn kop() {
    let balk: unsafe extern "C" fn(u32, u32, u32, u32) = fw(0x145_da20);
    write_volatile(core::ptr::addr_of_mut!(ONZE_KOP), true); balk(KOP_CUSTOM, 0, 0, 0); write_volatile(core::ptr::addr_of_mut!(ONZE_KOP), false);
}

/// Fn past bij het openen meteen de laatst gekozen CUSTOM toe (0xf251bc: FUN_00f24ecc(*0x9d1b6c), enkel als menustand 0x9d1b60 = 1). In onze lijst moet
/// dat de rij onder de cursor zijn (OFF of het actieve recept), net als bij openen via het menu; anders blijft na OK op OFF CUSTOM 1 staan.
#[cfg(feature = "fnknop")] #[no_mangle]
pub unsafe extern "C" fn fn_open(slot: u32) {
    let toepassen: unsafe extern "C" fn(u32) = fw(0xf2_4ecc);
    toepassen(if is_lijst!(r32(0x9d_1254)) { 8 + st!(rij) } else { slot });
}
#[cfg(feature = "fnknop")]
core::arch::global_asm!(".section .text.hooks, \"ax\", %progbits", ".arm", ".balign 4", ".global a_fn_open", "a_fn_open:", "push {{r4, lr}}", "mov r4, sp", "bic sp, sp, #7",
    "bl fn_open", "mov sp, r4", "pop {{r4, pc}}", ".text");

// ---------- Q-menu ----------
/// Tekst van het eerste vak in Q (h_q, op de plaats van het nummer van CUSTOM n): de naam van het gekozen recept, een lange op twee regels, of Off.
#[cfg(feature = "voorc")] const Q_MIDDEN: i32 = 1000;
#[cfg(feature = "voorc")] static mut Q_DEEL: [u8; NL] = [0; NL];          // eerste regel van een lange naam
#[cfg(feature = "voorc")] unsafe fn q_deel(p: u32) -> bool { p == addr_of!(Q_DEEL) as u32 }
#[cfg(all(feature = "bewerk", not(feature = "voorc")))] #[inline(always)] unsafe fn q_deel(_p: u32) -> bool { false }
#[cfg(feature = "voorc")] #[no_mangle]
pub unsafe extern "C" fn q_vak(f: *mut u32) -> u32 {
    let p = read_volatile(f.add(4)); if p != addr_of!(NAMEN[MAXN + 1]) as u32 { return 0; }
    let c = |i: usize| b(p as usize + i);
    let mut n = 0; while n < NL && c(n) != 0 { n += 1; }
    let mut k = n / 2; while k < n && c(k) != b' ' { k += 1; }          // spatie bij het midden: eerst verder, dan terug
    if k == n { while k > 0 && c(k) != b' ' { k -= 1; } }
    if n < 9 { teken(p, Q_MIDDEN, 72, 148); return 1; }
    let mut v = k + 1; if k > 11 || n - k > 12 || k == 0 { k = n / 2; v = k; }          // geen spatie, of een deel dat niet past: gewoon in het midden knippen
    let d = core::ptr::addr_of_mut!(Q_DEEL) as usize; let mut i = 0; while i < NL { crate::w8(d + i, if i < k { c(i) } else { 0 }); i += 1; }          // eigen kopie: de naam zelf kan intussen door hoofdtaak 1 gewijzigd worden
    teken(d as u32, Q_MIDDEN, 52, 148); teken(p + v as u32, Q_MIDDEN, 90, 148);
    1
}
pub struct Regel { b: [u16; 32], n: usize }
impl Regel {
    #[cfg(feature = "bewerk")] pub fn leeg() -> Regel { Regel { b: [0; 32], n: 0 } }
    pub fn teken(&mut self, c: u8) { if let Some(p) = self.b.get_mut(self.n) { *p = c as u16; self.n += 1; } }
    fn getal(&mut self, v: u32) { if v >= 10 { self.teken(b'0' + (v / 10 % 10) as u8); } self.teken(b'0' + (v % 10) as u8); }
}
/// Vrije tekst in de stijl van de menutitel.
pub unsafe fn schrijf(x: i32, r: &Regel, breedte: u32) {
    let idx = b(VRIJ_N); if idx >= 98 || r.n == 0 { return; }
    let buf = 0x12b_99be + idx as usize * 0x42; let mut i = 0;
    while i < r.n { if let Some(c) = r.b.get(i) { write_volatile((buf + 2 * i) as *mut u16, *c); } i += 1; }
    write_volatile((buf + 2 * i) as *mut u16, 0);
    let mut oud = [0u32; 9]; i = 0;
    while i < 9 { oud[i] = r32(STIJL + 4 * i); write_volatile((STIJL + 4 * i) as *mut u32, 0); i += 1; }
    write_volatile((STIJL + 4) as *mut u16, 17); crate::w8(STIJL + 0x12, 0xff); crate::w8(STIJL + 0x14, if dunne_stijl().0 { 0x5e } else { 0x5d });      // kleur 93 = titel; in de dunne stijl 94 = grijs, want de titels zijn er oranje
    let zet: unsafe extern "C" fn(i32, i32, u32, u32, u32, u32, u32) -> i32 = fw(0x148_8808);
    let br = if r32(FONT) == 5 { breedte } else { breedte * 5 / 6 };
    if zet(x, 432, br, 36, 48, 0xfe00_0000, 0) != -1 { crate::w8(VRIJ_N, idx + 1); }
    i = 0; while i < 9 { write_volatile((STIJL + 4 * i) as *mut u32, oud[i]); i += 1; }
}
/// Begin van FUN_014812ac(type, stand, pagina, rij, ..): het uitklapvak wordt getekend. Onder onze lijst: plaats in de lijst en herkomst.
pub unsafe fn voetregel(f: *mut Frame) -> u32 {
    let d = r32(0x9d_1254);
    if (*f).r0 != 0 || (*f).r1 & 0xff != 2 || d == 0 || !is_lijst!(d) { return 0; }
    #[cfg(feature = "fnknop")] if (*f).lr == 0x144_9144 { kop(); }
    let mut l = Regel { b: [0; 32], n: 0 }; let mut m = Regel { b: [0; 32], n: 0 };
    #[cfg(not(feature = "bewerk"))] let c = r32(0x9d_1258);
    #[cfg(feature = "bewerk")] let c = if crate::blad::ver() { crate::blad::voet(&mut m) } else { r32(0x9d_1258) };          // zonder STIJL.BIN geen New recipe: dan is de plaats het nummer
    if c != 0 { l.getal(c); l.teken(b'/'); }
    l.getal(st!(rijen).wrapping_sub(1)); if c == 0 { for x in teksten::tekst(r32(TAAL), teksten::AANTAL_, klein()) { l.teken(*x); } }
    schrijf(40, &l, 30);
    if m.n == 0 { for x in teksten::tekst(r32(TAAL), teksten::BRON + st!(kaart) as usize, klein()) { m.teken(*x); } }
    schrijf(300, &m, 30);
    #[cfg(feature = "bewerk")] if crate::blad::ver() { crate::blad::pijl(); }
    0
}
