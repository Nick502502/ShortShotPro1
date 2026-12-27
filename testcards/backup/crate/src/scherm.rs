//! Regel op het opnamescherm. Plaats, lettermaat en tekenroute van een eerdere proef: enkel functies van de firmware.
use crate::{fw, r32, st, w32};
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
const X: u32 = 304;
const Y: u32 = 72;
const Y_ZOEKER: u32 = 32;
const LAAG: u32 = 15;
const TOESTAND: u32 = 0x012B_9830;
const BEWAARD: u32 = 0x012B_98F8;
const LAAG_NU: u32 = 0x012A_F19C;
const TELLER: u32 = 0x012B_99BC;
const LIJST: u32 = 0x012B_B434;
/// Kleine schrijver in een vaste buffer.
pub struct Pen { pub p: *mut u8, pub n: usize, pub max: usize }
impl Pen {
    pub unsafe fn c(&mut self, c: u8) { if self.n < self.max { write_volatile(self.p.add(self.n), c); self.n += 1; } }
    pub unsafe fn t(&mut self, t: &[u8]) { for c in t { self.c(*c); } }
    pub unsafe fn hex(&mut self, v: u32) { let mut i = 8; while i > 0 { i -= 1; let d = (v >> (4 * i) & 15) as u8; self.c(if d < 10 { b'0' + d } else { b'A' - 10 + d }); } }
    pub unsafe fn dec(&mut self, v: u32) { self.vak(v, 0) }
    /// Getal rechts uitgelijnd op `b` tekens.
    pub unsafe fn vak(&mut self, v: u32, b: usize) {
        let mut c = [0u8; 10]; let mut n = 0; let mut w = v;
        loop { if let Some(x) = c.get_mut(n) { *x = b'0' + (w % 10) as u8; } n += 1; w /= 10; if w == 0 || n == 10 { break; } }
        let mut s = n; while s < b { self.c(b' '); s += 1; }
        while n > 0 { n -= 1; if let Some(x) = c.get(n) { self.c(*x); } }
    }
}
#[no_mangle]
pub static mut REGEL: [u8; 32] = [0; 32];
/// BACKUP WAIT, BACKUP 37%, CHECK 40%, BACKUP OK (met aantallen als er iets te melden is) of BACKUP STOP + reden.
pub unsafe fn uitslag(p: &mut Pen) {
    match st!(fase) {
        0 | 1 => p.t(if st!(eerst_ms) != 0 && crate::ms().wrapping_sub(st!(eerst_ms)) > 20_000 && !crate::kopie::kaart_goed() { b"BACKUP WAIT CARD" } else { b"BACKUP WAIT" }),
        2 => { p.t(b"BACKUP "); p.dec(st!(blok) * 100 / st!(totaal)); p.c(b'%'); }
        3 => { p.t(b"CHECK "); p.dec(st!(nagekeken) * 100 / st!(totaal)); p.c(b'%'); }
        4 => { p.t(b"BACKUP OK"); if st!(ruw) + st!(niet) != 0 { p.t(b" BAD "); p.dec(st!(ruw) + st!(niet)); } if st!(anders) != 0 { p.t(b" DIFF "); p.dec(st!(anders)); } }
        _ => {
            p.t(b"BACKUP STOP ");
            p.t(match st!(reden) { 1 => b"FIRMWARE", 2 => b"MEMORY", 3 => b"FLASH", 4 => b"CARD", 5 => b"CARD WRITE", 6 => b"CARD FULL", 7 => b"POWER", 9 => b"CARD LOCKED", _ => b"TIME" });
            p.c(b' '); p.dec(st!(code));
        }
    }
}
pub unsafe fn teken() {
    // waarschuwings- en meldingsscherm: daar tekent de firmware een vol venster
    if st!(fase) == 0 || r32(0x012A_F5CC) == 1 || read_volatile(0x012A_F75D as *const u8) == 1 { return; }
    let laag: extern "C" fn(u32) -> u32 = fw(0x0148_854C);
    let lijst = LIJST + (laag(LAAG) & 0xff) * 128 * 300;
    let y = if r32(r32(0x009D_59E4) + 0x1B0) == 2 { Y_ZOEKER } else { Y };
    let (mut vrij, mut n) = (0, 0);
    while n < 128 {
        let o = lijst + n * 300;
        if r32(o + 0x10) == 2 { if r32(o + 4) == 0 { vrij += 1; } }
        else if r32(o + 0x34) == X | y << 16 { return; }                       // onze regel staat al in dit beeld
        n += 1;
    }
    if vrij <= 16 || read_volatile(TELLER as *const u8) >= 84 { return; }
    let mut p = Pen { p: addr_of_mut!(REGEL) as *mut u8, n: 0, max: 31 };
    uitslag(&mut p); let e = p.n; write_volatile(p.p.add(e), 0);
    let toestand = read_volatile(TOESTAND as *const [u32; 9]); let bewaard = read_volatile(BEWAARD as *const [u32; 9]); let oud = r32(LAAG_NU);
    let zet_laag: extern "C" fn(u32) = fw(0x0143_2574); let zet_stijl: extern "C" fn(u32) = fw(0x0145_D250);
    let tekst: unsafe extern "C" fn(*const u8, u32, u32, u32, u32) = fw(0x0143_28FC);
    zet_laag(LAAG); zet_stijl(2);
    tekst(addr_of!(REGEL) as *const u8, X, y, 12, 24);
    write_volatile(TOESTAND as *mut [u32; 9], toestand); write_volatile(BEWAARD as *mut [u32; 9], bewaard); w32(LAAG_NU, oud);
}
