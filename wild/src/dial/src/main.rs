//! Sluitertijd met het instelwiel (module wiel15).
//! Een klik laat de toestandsmachine van het opnamescherm precies de gebeurtenis van pijl links of rechts verwerken: dezelfde stap, dezelfde grenzen, dezelfde standen.
//! Alles loopt in hoofdtaak 1, op het ogenblik dat het bericht van het wiel aankomt. Er wordt niets bewaard en niets getekend.
#![no_std]
#![no_main]
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
#[panic_handler] fn paniek(_: &core::panic::PanicInfo) -> ! { loop {} }
macro_rules! fw { ($a:expr; $($t:ty),* => $r:ty) => { core::mem::transmute::<usize, unsafe extern "C" fn($($t),*) -> $r>($a as usize) } }
unsafe fn r32(a: u32) -> u32 { read_volatile(a as *const u32) }
unsafe fn r16(a: u32) -> u32 { read_volatile(a as *const u16) as u32 }
unsafe fn r8(a: u32) -> u32 { read_volatile(a as *const u8) as u32 }
unsafe fn w32(a: u32, v: u32) { write_volatile(a as *mut u32, v) }
macro_rules! g { ($v:ident) => { read_volatile(addr_of!($v)) }; ($v:ident = $x:expr) => { write_volatile(addr_of_mut!($v), $x) } }

core::arch::global_asm!(r#"
    .syntax unified
    .arm
    .section .haken, "ax", %progbits
    .balign 4
@ 0xe29900: een bericht op het opnamescherm; {{r4, fp, lr}} staat op de stapel. WIEL_OUD = waar de sprong vroeger heen ging (module.py)
    .global h_toets
h_toets:
    sub   sp, sp, #12
    mov   r4, sp
    bic   sp, sp, #7
    mov   r0, r4
    bl    wiel_toets
    mov   sp, r4
    ldr   r4, [sp], #12
    cmp   r0, #0
    ldrne pc, =0xe2ae18              @ mov r0, r4; pop {{r4, fp, pc}}
    ldr   pc, WIEL_OUD
    .global WIEL_OUD
WIEL_OUD: .word 0
    .ltorg
"#);

const TOETS: u32 = 0x9c_c040; const ACTIE: u32 = 0x9c_c048; const STAND: u32 = 0x9c_b300; const TOESTAND: u32 = 0x11f_2c48;
const LINKS: u32 = 4; const RECHTS: u32 = 5; const W_DRUK: u32 = 0x29; const W_LINKS: u32 = 0x2a; const W_RECHTS: u32 = 0x2b;
const IN: u32 = 0; const LOS: u32 = 0x80;
const RUST: u32 = 4; const HALF: u32 = 0xa;
const PANORAMA: u32 = 0x1d; const FILM: u32 = 0x29;
const NET: u32 = 25;             // een klik hoogstens 0,25 s voor het indrukken hoort bij het indrukken, en wordt teruggedraaid
const NA: u32 = 20;              // na het loslaten telt draaien 0,2 s niet
const REEKS: u32 = 40;           // klikken binnen 0,4 s na elkaar zijn een reeks: dan draait iemand met opzet
/// de laatste klik: tijd, terugweg (0 = er veranderde niets, of het was een reeks); laatste keer dat het wiel ingedrukt of losgelaten werd
static mut KLIK_T: u32 = 0; static mut KLIK_TERUG: u32 = 0; static mut DRUK_T: u32 = 0;
/// voor de optische zoeker: stand, waarden voor de losse klik en erna; UITSTEL: 1 = wacht tot de loep openstaat, 2 = terugzetten zodra ze weer dicht is
static mut WAS: [u32; 5] = [0; 5]; static mut UITSTEL: u32 = 0; static mut UIT_KANT: u32 = 0;

unsafe fn toestand() -> u32 { r16(TOESTAND) }
/// 100 per seconde
unsafe fn klok() -> u32 { r32(0x400c_2818) }
/// een stap van pijl links of rechts, door de machine van het opnamescherm (0x4a) zelf gezet; geeft haar antwoord. De richting leest de camera uit het toetsbericht.
unsafe fn stap(kant: u32) -> u32 { let t = r32(TOETS); w32(TOETS, kant); let r = gebeurtenis(if kant == LINKS { 0x31 } else { 0x33 }); w32(TOETS, t); r }
unsafe fn gebeurtenis(e: u16) -> u32 { write_volatile(0x11f_2b14 as *mut u16, e); fw!(0xe0_ed88; u32 => u32)(0x4a) }
/// wat links en rechts verzetten: de sluitertijd en de programmaverschuiving
unsafe fn waarden() -> (u32, u32) { (r32(0x9c_b444), r8(0x9c_b440)) }
/// objectief zonder diafragmaring: het wiel stelt daar het diafragma in
unsafe fn zonder_ring() -> bool { r32(0x9c_f804) == 1 && r32(0x9c_f83c) == 0 }
unsafe fn neer() -> bool { r32(0xfff8_9014) & 0x800 == 0 }

unsafe fn draai(kant: u32, uit: *mut u32) -> u32 {
    let st = toestand();
    if st != RUST && st != HALF || r32(ACTIE) & 0xffff != IN || matches!(r32(STAND), PANORAMA | FILM) || zonder_ring() || fw!(0xf0_c9d4; u32 => u32)(0) != 0 { return 0; }          // laatste: er is een pijltoets ingedrukt
    let t = klok(); if neer() || t.wrapping_sub(g!(DRUK_T)) < NA { return 0; }
    g!(UITSTEL = 0);          // opnieuw gedraaid: een wachtende klik blijft staan
    let voor = waarden(); let r = stap(kant); let reeks = t.wrapping_sub(g!(KLIK_T)) < REEKS;
    g!(KLIK_TERUG = if reeks || voor == waarden() { 0 } else { LINKS + RECHTS - kant }); g!(KLIK_T = t);
    let na = waarden(); g!(WAS = [r32(STAND), voor.0, voor.1, na.0, na.1]); write_volatile(uit, r); 1
}
/// het wiel wordt ingedrukt: kwam er net een losse klik mee, dan die terugdraaien. De camera krijgt het indrukken (gebeurtenis 0x35) eerst: na een stap is ze 5 ms bezig, en dan slikt ze het in.
unsafe fn druk(uit: *mut u32) -> u32 {
    let a = r32(ACTIE) & 0xffff; if a != IN && a != LOS { return 0; }
    let t = klok(); g!(DRUK_T = t); if a != IN { return 0; }
    let k = g!(KLIK_TERUG); g!(KLIK_TERUG = 0);
    if k == 0 || !matches!(toestand(), RUST | HALF) || t.wrapping_sub(g!(KLIK_T)) >= NET { return 0; }
    if r32(0x9c_b4ac) == 2 { g!(UIT_KANT = k); g!(UITSTEL = 1); return 0; }
    let r = gebeurtenis(0x35); stap(k); write_volatile(uit, r); 1
}
/// Optische zoeker: de loep gaat daar pas open als het gordijn omgaat, en elke stap ondertussen verstoort dat. De losse klik blijft dus staan zolang de loep open is en gaat er met een gewone stap af
/// als de loep weer dicht is en de camera rust. Enkel op de berichten die na het sluiten komen (0x2c, 0x82b), nooit vlak voor een toets: na een stap slikt de camera 5 ms lang een toets in.
/// Is er intussen iets anders veranderd, dan blijft het zo.
unsafe fn uitgesteld() {
    let w = g!(WAS); if r32(STAND) != w[0] || waarden() != (w[3], w[4]) { g!(UITSTEL = 0); return; }
    if g!(UITSTEL) == 1 {          // ging de loep niet open (S of C, WITHOUT LENS), dan blijft de klik gewoon staan: niet minuten later nog iets verzetten
        if toestand() == 0x15 { g!(UITSTEL = 2); } else if klok().wrapping_sub(g!(DRUK_T)) > 150 { g!(UITSTEL = 0); }
        return;
    }
    if !matches!(r32(TOETS), 0x2c | 0x82b) || toestand() != RUST || r32(0x9c_b4ac) != 2 || neer() || klok().wrapping_sub(g!(DRUK_T)) < 15 || r32(r32(0x77_cd54)) & 0xf_ffff != 0 { return; }
    g!(UITSTEL = 0); stap(g!(UIT_KANT));
}
/// Elk bericht op het opnamescherm, voor de camera ernaar kijkt. 1 = wij deden het, *uit = antwoord.
#[no_mangle] unsafe extern "C" fn wiel_toets(uit: *mut u32) -> u32 {
    if g!(UITSTEL) != 0 { uitgesteld(); }
    match r32(TOETS) { W_DRUK => druk(uit), W_LINKS => draai(LINKS, uit), W_RECHTS => draai(RECHTS, uit), _ => 0 }
}
