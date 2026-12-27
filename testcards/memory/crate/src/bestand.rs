//! Verslag naar een nieuw bestand \FUJIMOD\MEMnnn.TXT, met de bestandsfuncties van de firmware (zelfde weg als een ander deel, crate kaart.rs): elke stap is een
//! bericht aan bestandstaak 0x15 en de terugmelding zet de volgende in gang. Niemand wacht. Enkel als de camera rustig is, zie `rustig`.
use crate::scherm::{uitslag, Pen};
use crate::{fw, gebied, r32, st, w32, ONG};
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
pub const N: usize = 4096;
#[repr(C, align(64))]
pub struct Blok(pub [u8; N]);
#[no_mangle]
pub static mut BUFFER: Blok = Blok([0; N]);
#[repr(C, align(64))]
struct Maat([u32; 32]);
static mut PAD: [u8; 24] = *b"A:\\FUJIMOD\\MEM000.TXT\0\0\0";
static mut HANDVAT: u32 = 0;
static mut VOLGENDE: u32 = 0;             // tijdstip van het volgende gewone verslag
static mut GEMELD: u32 = 0;               // aantal foute gebieden in het laatste verslag
static mut WACHT: u32 = 0;                // sinds wanneer er een verslag klaarstaat
static mut START: u32 = 0;
static mut MISLUKT: u32 = 0;
const TUSSEN: u32 = 5 * 60000;

type Klaar = unsafe extern "C" fn(u32, u32);
unsafe fn openen(cb: Klaar, stand: u32) {
    let p = addr_of_mut!(PAD) as *mut u8;
    let letter: unsafe extern "C" fn() -> u8 = fw(0x96_4c8c); write_volatile(p, letter());
    let n = st!(nummer); write_volatile(p.add(14), b'0' + (n / 100 % 10) as u8); write_volatile(p.add(15), b'0' + (n / 10 % 10) as u8); write_volatile(p.add(16), b'0' + (n % 10) as u8);
    let f: unsafe extern "C" fn(Klaar, *mut u8, u32) -> u32 = fw(0x96_29fc); f(cb, p, stand);
}
unsafe fn sluiten(cb: Klaar, h: u32) { let f: unsafe extern "C" fn(Klaar, u32, u32, u32) = fw(0x96_23d0); f(cb, h, 0, 0); }

/// Rustig = opnamestand, geen menu open, ontspanknop niet half ingedrukt, twee seconden geen toets of wiel en drie seconden geen werk voor de
/// bestandstaak (die bewaart ook foto's, series en film). Blijft de hoofdtaak bezig, dan telt haar rust na een minuut niet meer mee; de rest altijd.
unsafe fn rustig(t: u32) -> bool {
    let kaart: unsafe extern "C" fn(u32) -> u32 = fw(0x96_2f60);
    if r32(0x9c_f4b0) != 3 || r32(0x9d_16b8) != 0 || (st!(half_ms) != 0 && t.wrapping_sub(st!(half_ms)) < 2000) || r32(0xa7_b008) != 0 || t.wrapping_sub(st!(kaart_ms)) < 3000 { return false; }
    if t.wrapping_sub(st!(hoofd_ms)) < 2000 && t.wrapping_sub(WACHT) < 60000 { return false; }
    kaart(0) == 0
}
pub unsafe fn stap(t: u32) {
    if st!(bezig) != 0 { if t.wrapping_sub(START) > 120_000 { st!(bezig = 0); st!(schrijffout = 0xff); } return; }
    if st!(rondes) == 0 || st!(nummer) >= 999 { return; }
    let nieuw = st!(fouten) > GEMELD && MISLUKT < 5;
    if !nieuw && t < VOLGENDE { return; }
    if WACHT == 0 { WACHT = t; }
    if !rustig(t) { return; }
    WACHT = 0; VOLGENDE = (t / TUSSEN + 1) * TUSSEN; START = t;
    st!(bezig = 1); st!(schrijffout = 0); st!(nummer = st!(nummer) + 1);
    openen(zoek, 0);
}
/// Bestaat dit nummer al? Dan het volgende: een verslag wordt nooit overschreven.
unsafe extern "C" fn zoek(fout: u32, h: u32) {
    if fout == 0 { return sluiten(verder, h); }
    if fout != 6 { return af(fout); }
    opstellen(); openen(uit_open, 1);
}
unsafe extern "C" fn verder(_f: u32, _x: u32) { if st!(nummer) >= 999 { return af(0xfe); } st!(nummer = st!(nummer) + 1); openen(zoek, 0); }
unsafe extern "C" fn uit_open(fout: u32, h: u32) {
    if fout != 0 { return af(fout); }
    HANDVAT = h;
    let f: unsafe extern "C" fn(Klaar, u32, u32, u32) = fw(0x96_25a8); f(uit_weg, h, N as u32, addr_of!(BUFFER) as u32 | ONG);
}
unsafe extern "C" fn uit_weg(fout: u32, _n: u32) {
    if fout != 0 { st!(schrijffout = fout); let f: unsafe extern "C" fn(Klaar, u32) = fw(0x96_1ff0); f(uit_dicht, HANDVAT); } else { sluiten(uit_dicht, HANDVAT); }
}
unsafe extern "C" fn uit_dicht(fout: u32, _x: u32) { let e = st!(schrijffout); af(if e != 0 { e } else { fout }) }
unsafe fn af(fout: u32) {
    st!(schrijffout = fout);
    if fout == 0 { st!(verslagen = st!(verslagen) + 1); GEMELD = VAST_FOUTEN; MISLUKT = 0; } else { st!(nummer = st!(nummer) - 1); MISLUKT += 1; }
    st!(bezig = 0);
}
static mut VAST_FOUTEN: u32 = 0;

unsafe fn tijd(p: &mut Pen, ms: u32) { p.vak(ms / 60000, 4); p.c(b'm'); let s = ms / 1000 % 60; p.c(b'0' + (s / 10) as u8); p.c(b'0' + (s % 10) as u8); p.c(b's'); }
/// Verslag van precies N bytes, gewone tekst, rechtstreeks in het geheugen buiten de cache (daar leest de kaartlezer het ook).
unsafe fn opstellen() {
    VAST_FOUTEN = st!(fouten);
    let mut p = Pen { p: (addr_of_mut!(BUFFER) as u32 | ONG) as *mut u8, n: 0, max: N - 2 };
    let r = b"\r\n";
    p.t(b"FUJIMOD MEMORY TEST 2, X-PRO1 3.82"); p.t(r);
    p.t(b"RESULT      "); uitslag(&mut p); p.t(r);
    p.t(b"TIME       "); tijd(&mut p, crate::ms()); p.t(r);
    p.t(b"FILLED AT  "); tijd(&mut p, st!(vul_ms)); p.t(r);
    p.t(b"CHECKED TO "); tijd(&mut p, st!(goed_ms)); p.t(r);
    p.t(b"ROUNDS      "); p.dec(st!(rondes)); p.t(b"  CPU1 CACHE WRITTEN BACK "); p.dec(st!(gespoeld)); p.t(r);
    p.t(b"WORDS WRONG "); p.dec(st!(woorden)); p.t(b"  USB "); p.dec(st!(usb)); p.t(b"  OWN CODE "); p.t(if crate::eigen_som() == st!(som) { b"OK" } else { b"BAD" }); p.t(r); p.t(r);
    p.t(b"AREA     BEGIN    END      STATE FIRST    LAST     BYTES   SEEN AT  VALUE    MODE"); p.t(r);
    let mut i = 0;
    while i < st!(n) as usize {
        let g = read_volatile(gebied(i));
        for c in g.naam { p.c(if c == 0 { b' ' } else { c }); }
        p.c(b' '); p.hex(g.a); p.c(b' '); p.hex(g.e); p.c(b' ');
        if g.eerst == 0 { p.t(if g.soort == crate::NIET { b"NOT MEASURED" } else { b"OK" }); }
        else { p.t(b"BAD   "); p.hex(g.eerst); p.c(b' '); p.hex(g.laatst); p.vak(if g.nu > g.bytes { g.nu } else { g.bytes }, 7); if g.sinds == 1 { p.t(b"   START "); } else { p.c(b' '); tijd(&mut p, g.sinds); } p.c(b' '); p.hex(g.waarde); p.c(b' '); p.hex(g.modus); }
        p.t(r); i += 1;
    }
    p.t(r); p.t(b"END"); p.t(r);
    while p.n < p.max { p.c(b' '); }
    p.max = N; p.t(r);
    let _ = w32;
}
