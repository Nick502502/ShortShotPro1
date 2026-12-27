//! De kopie zelf: 16 stukken van 64 blokken naar C:\XP1BACK\BnnPxx.BIN, daarna alles een tweede keer lezen en de lijst BnnLIST.TXT schrijven.
//! Elke stap is een bericht aan bestandstaak 0x15; de terugmelding zet de volgende in gang. Niemand wacht op ons, en alles loopt in taak 0x15.
//! De schijfletter staat VAST op C (SD-kaart). Zonder kaart is schijf B actief en die staat in het interne geheugen: daar mag nooit iets heen.
use crate::scherm::Pen;
use crate::{crc, fw, nand, r32, reden, st, w32, ONG};
use core::ptr::{addr_of_mut, read_volatile, write_volatile};
const SEC: u32 = 512;
const DATA: u32 = nand::PPB * nand::BLAD;          // 131072
const EXTRA: u32 = nand::PPB * nand::EXTRA;        // 1024
const REC: u32 = DATA + EXTRA + SEC;               // 132608 = 259 sectoren per blok
const PER: u32 = 64;                               // blokken per stuk
pub const BUF_A: u32 = 0x36_0000;                  // vrij stuk van de geheugenkaart (V4 legt hier de menustijl)
pub const BUF_E: u32 = BUF_A + ((REC + 0x3ff) & !0x3ff);
const REGEL: u32 = 64;                             // bytes per regel van de lijst
const PER_LIJST: u32 = 8;                          // blokken per schrijfactie in de lijst

type Klaar = unsafe extern "C" fn(u32, u32);
#[repr(C, align(64))]
pub struct Blok([u8; 1024]);
#[no_mangle]
pub static mut KLEIN: Blok = Blok([0; 1024]);      // kop, slot en regels van de lijst
static mut PAD: [u8; 32] = *b"C:\\XP1BACK\\B00P00.BIN\0\0\0\0\0\0\0\0\0\0\0";
static mut HANDVAT: u32 = 0;
static mut GEVRAAGD: u32 = 0;
static mut SOM_BUF: u32 = 0;
static mut SOM_STUK: u32 = !0;
static mut SOM_LIJST: u32 = !0;
/// CRC-32 per blok (gegevens en extra bytes) van de eerste keer lezen.
#[no_mangle]
pub static mut SOMMEN: [u32; 1024] = [0; 1024];

unsafe fn klein() -> u32 { addr_of_mut!(KLEIN) as u32 | ONG }
unsafe fn pad(stuk: u32) -> *mut u8 {
    let p = addr_of_mut!(PAD) as *mut u8; let n = st!(nummer);
    let z = |i: usize, c: u8| write_volatile(p.add(i), c);
    z(12, b'0' + (n / 10) as u8); z(13, b'0' + (n % 10) as u8);
    let naam: &[u8; 8] = if stuk == LIJST { b"LIST.TXT" } else { b"P00.BIN\0" };
    let mut i = 0; while i < 8 { z(14 + i, *naam.get_unchecked(i)); i += 1; }
    if stuk != LIJST { z(15, b'0' + (stuk / 10) as u8); z(16, b'0' + (stuk % 10) as u8); }
    p
}
const LIJST: u32 = 99;
/// SD-kaart aanwezig, beschrijfbaar en schijf C: enkel dan. Kijkt ook of schijf 0 echt de SD-kaart is (soort 6; 5 = intern geheugen).
pub unsafe fn kaart_goed() -> bool {
    let kaart: unsafe extern "C" fn(u32) -> u32 = fw(0x96_2f60); let letter: unsafe extern "C" fn() -> u32 = fw(0x96_4c8c);
    r32(0xa7_aff4) != 0 && r32(0xa6_4f48) == 6 && letter() & 0xff == b'C' as u32 && kaart(0) == 0
}
/// Schakelaar op uit (P2.10, enkel lezen)? Dan stoppen we meteen: de firmware bewaart dan haar instellingen.
unsafe fn schakelaar_uit() -> bool { r32(0xfff8_9094) & 1 << 10 == 0 }

unsafe fn openen(cb: Klaar, stuk: u32, stand: u32) {
    let f: unsafe extern "C" fn(Klaar, *mut u8, u32) -> u32 = fw(0x96_29fc); f(cb, pad(stuk), stand);
}
unsafe fn sluiten(cb: Klaar, h: u32) { let f: unsafe extern "C" fn(Klaar, u32, u32, u32) = fw(0x96_23d0); f(cb, h, 0, 0); }
unsafe fn schrijf(cb: Klaar, van: u32, n: u32) { GEVRAAGD = n; let f: unsafe extern "C" fn(Klaar, u32, u32, u32) = fw(0x96_25a8); f(cb, HANDVAT, n, van); }
/// Na een schrijfactie: gelukt, helemaal, en mogen we door?
unsafe fn verder(fout: u32, n: u32) -> bool {
    st!(laatst_ms = crate::ms());
    if st!(fase) == 5 { opruimen(); return false; }                     // intussen gestopt (bv. te lang stil)
    if fout != 0 { stop(reden::SCHRIJF, fout); return false; }
    if n != GEVRAAGD { stop(reden::VOL, n); return false; }
    mag()
}
unsafe fn mag() -> bool {
    if schakelaar_uit() { stop(reden::UIT, 0); return false; }
    if !kaart_goed() { stop(reden::KAART, 1); return false; }
    true
}
/// Stoppen: reden tonen, open bestand sluiten, niets meer schrijven. Zonder BnnLIST.TXT met END-regel is de kopie onvolledig.
unsafe fn stop(waarom: u32, code: u32) {
    let waarom = match (waarom, code) { (reden::SCHRIJF, 3) => reden::VOL, (reden::SCHRIJF, 4) => reden::SLOT, _ => waarom };     // uitslagen 3 en 4 van de bestandsfuncties
    if st!(fase) != 5 { st!(reden = waarom); st!(code = code); st!(fase = 5); st!(eind_ms = crate::ms()); }
    opruimen();
}
unsafe fn opruimen() { if HANDVAT != 0 { let h = HANDVAT; HANDVAT = 0; sluiten(niets, h); } }
unsafe extern "C" fn niets(_f: u32, _n: u32) {}
/// Van buiten (schermtaak): al lang geen vooruitgang.
pub unsafe fn te_lang() { st!(reden = reden::STIL); st!(code = 0); st!(eind_ms = crate::ms()); st!(fase = 5); }

/// Begin, vanuit de schermtaak. De eerste terugmelding loopt al in taak 0x15.
pub unsafe fn begin() { st!(fase = 2); st!(nummer = 1); st!(begin_ms = crate::ms()); st!(laatst_ms = crate::ms()); openen(zoek, 0, 0); }
/// Bestaat dit nummer al? Dan het volgende: een oude kopie wordt nooit overschreven.
unsafe extern "C" fn zoek(fout: u32, h: u32) {
    st!(laatst_ms = crate::ms());
    if fout == 0 { return sluiten(volgende, h); }
    if fout != 6 { return stop(reden::KAART, fout); }
    if !mag() { return; }
    // staat het geheugen dat wij als buffer gebruiken nog zoals bij het starten? Dan gebruikt de camera het niet.
    if crate::vrij_som() != st!(ram) { return stop(reden::GEHEUGEN, 0); }
    if !crate::firmware_goed() { return stop(reden::FIRMWARE, 0); }
    crate::spoel(BUF_A, BUF_E); crate::spoel(addr_of_mut!(KLEIN) as u32, addr_of_mut!(KLEIN) as u32 + 1024);
    openen(stuk_open, 0, 1);
}
unsafe extern "C" fn volgende(_f: u32, _n: u32) { let n = st!(nummer) + 1; if n > 99 { return stop(reden::KAART, 0x99); } st!(nummer = n); openen(zoek, 0, 0); }

unsafe fn leeg_sector() { let k = klein(); let mut i = 0; while i < SEC { w32(k + i, 0); i += 4; } }
unsafe fn woorden(a: u32, w: &[u32]) { let mut i = 0; while i < w.len() { w32(a + 4 * i as u32, *w.get_unchecked(i)); i += 1; } }
unsafe fn teken8(a: u32, t: &[u8; 8]) { woorden(a, &[u32::from_le_bytes([t[0], t[1], t[2], t[3]]), u32::from_le_bytes([t[4], t[5], t[6], t[7]])]) }
unsafe fn sluit_sector(a: u32) { w32(a + 508, !crc(!0, a, 508)); }

unsafe extern "C" fn stuk_open(fout: u32, h: u32) {
    if fout != 0 { return stop(reden::SCHRIJF, fout); }
    HANDVAT = h; if st!(fase) == 5 { return opruimen(); }
    let s = st!(blok) / PER; let k = klein(); SOM_STUK = !0;
    leeg_sector(); teken8(k, b"XP1BACK1"); woorden(k + 8, &[1, st!(nummer), s, s * PER, aantal(s), st!(totaal), nand::PPB, nand::BLAD, nand::EXTRA, REC]); sluit_sector(k);
    schrijf(stap, k, SEC);
}
unsafe fn aantal(s: u32) -> u32 { let over = st!(totaal) - s * PER; if over < PER { over } else { PER } }
/// Kop of vorig blok staat op de kaart: volgend blok lezen en wegschrijven.
unsafe extern "C" fn stap(fout: u32, n: u32) {
    if !verder(fout, n) { return; }
    if n == REC {
        if crc(!0, BUF_A | ONG, REC) != SOM_BUF { return stop(reden::GEHEUGEN, 1); }   // iemand anders schreef in onze buffer
        st!(blok = st!(blok) + 1);
        if st!(blok) % PER == 0 || st!(blok) == st!(totaal) { return slot(); }
    }
    let b = st!(blok); let a = BUF_A | ONG;
    let r = lees(b); if r != 0 { return stop(reden::NAND, r); }
    let som = !crc(!0, a, DATA + EXTRA); *addr_of_mut!(SOMMEN).cast::<u32>().add(b as usize & 1023) = som;
    let i = a + DATA + EXTRA; let t = tel(i + 64);
    teken8(i, b"XP1BLOCK"); woorden(i + 8, &[b, som, t[0], t[1], t[2], t[3], t[4], st!(nummer), 0, 0, 0, 0, 0, 0]);
    let mut k = i + 320; while k < i + 508 { w32(k, 0); k += 4; }
    sluit_sector(i); SOM_STUK = crc(SOM_STUK, i, SEC); SOM_BUF = crc(!0, a, REC);
    st!(leeg = st!(leeg) + t[0]); st!(hersteld = st!(hersteld) + t[1]); st!(ruw = st!(ruw) + t[2]); st!(niet = st!(niet) + t[3]); st!(extrafout = st!(extrafout) + t[4]);
    schrijf(stap, a, REC);
}
unsafe fn lees(b: u32) -> u32 { let a = BUF_A | ONG; let t = crate::ms(); let r = nand::blok(b, a, a + DATA, a + DATA + EXTRA + 64); let d = crate::ms().wrapping_sub(t); if d > st!(langst) { st!(langst = d); } r }
/// [leeg, hersteld, ruw, niet gelezen, extra fout]
unsafe fn tel(u: u32) -> [u32; 5] {
    let mut t = [0u32; 5]; let mut p = 0;
    while p < nand::PPB { let v = read_volatile((u + p) as *const u8); let mut k = 0; while k < 5 { if v >> k & 1 != 0 { *t.get_unchecked_mut(k) += 1; } k += 1; } p += 1; }
    t
}
unsafe fn slot() {
    let s = (st!(blok) - 1) / PER; let k = klein();
    leeg_sector(); teken8(k, b"XP1PEND1"); woorden(k + 8, &[1, st!(nummer), s, s * PER, aantal(s), !SOM_STUK]); sluit_sector(k);
    schrijf(slot_weg, k, SEC);
}
unsafe extern "C" fn slot_weg(fout: u32, n: u32) { if !verder(fout, n) { return; } let h = HANDVAT; HANDVAT = 0; sluiten(stuk_dicht, h); }
unsafe extern "C" fn stuk_dicht(fout: u32, _n: u32) {
    st!(laatst_ms = crate::ms());
    if fout != 0 { return stop(reden::SCHRIJF, fout); }
    if st!(fase) == 5 || !mag() { return; }
    if st!(blok) < st!(totaal) { openen(stuk_open, st!(blok) / PER, 1); } else { st!(fase = 3); openen(lijst_zoek, LIJST, 0); }
}

// --- tweede keer lezen, en de lijst ---
unsafe extern "C" fn lijst_zoek(fout: u32, h: u32) { if fout == 0 { HANDVAT = h; return stop(reden::KAART, 0x98); } if fout != 6 { return stop(reden::KAART, fout); } openen(lijst_open, LIJST, 1); }
unsafe fn regels(n: u32, f: unsafe fn(&mut Pen, u32)) -> u32 {
    let k = klein(); let mut i = 0;
    while i < n {
        let mut p = Pen { p: (k + i * REGEL) as *mut u8, n: 0, max: REGEL as usize - 2 };
        f(&mut p, i); while p.n < p.max { p.c(b' '); } p.max = REGEL as usize; p.t(b"\r\n"); i += 1;
    }
    SOM_LIJST = crc(SOM_LIJST, k, n * REGEL); n * REGEL
}
unsafe extern "C" fn lijst_open(fout: u32, h: u32) {
    if fout != 0 { return stop(reden::SCHRIJF, fout); }
    HANDVAT = h; if st!(fase) == 5 { return opruimen(); }
    SOM_LIJST = !0; let n = regels(8, kop); schrijf(nakijk, klein(), n);
}
unsafe fn kop(p: &mut Pen, i: u32) {
    match i {
        0 => p.t(b"FUJIMOD NAND BACKUP 1, X-PRO1 3.82, READ ONLY"),
        1 => { p.t(b"NUMBER "); p.dec(st!(nummer)); }
        2 => { p.t(b"BLOCKS "); p.dec(st!(totaal)); p.t(b" PAGES 64 DATA 2048 SPARE 16"); }
        3 => p.t(b"PRIVATE: contains serial numbers of camera and lenses"),
        4 => p.t(b"FILE IS COMPLETE ONLY IF THE LAST LINE STARTS WITH END"),
        5 => p.t(b"SECOND READ OF EVERY BLOCK:"),
        6 => {}
        _ => p.t(b"BLK      CRC32    EMPTY FIXED RAW NOTREAD SPARE SECOND"),
    }
}
/// Acht blokken nog eens lezen en vergelijken met de eerste keer; hun regels gaan samen naar de kaart.
unsafe extern "C" fn nakijk(fout: u32, n: u32) {
    if !verder(fout, n) { return; }
    let b = st!(nagekeken);
    if b == st!(totaal) { let n = regels(1, einde) - REGEL; let _ = n; return schrijf(lijst_af, klein(), REGEL); }
    let n = if st!(totaal) - b < PER_LIJST { st!(totaal) - b } else { PER_LIJST };
    NAND_FOUT = 0; let m = regels(n, blokregel);
    if NAND_FOUT != 0 { return stop(reden::NAND, NAND_FOUT); }
    schrijf(nakijk, klein(), m);
}
static mut NAND_FOUT: u32 = 0;
unsafe fn blokregel(p: &mut Pen, _i: u32) {
    let b = st!(nagekeken); let a = BUF_A | ONG; if NAND_FOUT != 0 { return; }
    let r = lees(b); if r != 0 { NAND_FOUT = r; return; }
    let som = !crc(!0, a, DATA + EXTRA); let was = r32(addr_of_mut!(SOMMEN) as u32 + 4 * b); let t = tel(a + DATA + EXTRA + 64);
    p.t(b"BLK "); p.vak(b, 4); p.c(b' '); p.hex(was); p.vak(t[0], 6); p.vak(t[1], 6); p.vak(t[2], 4); p.vak(t[3], 8); p.vak(t[4], 6);
    if som == was { p.t(b" SAME"); } else { p.t(b" DIFF "); p.hex(som); st!(anders = st!(anders) + 1); }
    st!(nagekeken = b + 1); st!(laatst_ms = crate::ms());
}
unsafe fn einde(p: &mut Pen, _i: u32) {
    p.t(b"END "); p.dec(st!(nagekeken)); p.c(b' '); p.hex(!SOM_LIJST); p.t(b" RAW "); p.dec(st!(ruw)); p.t(b" NOTREAD "); p.dec(st!(niet)); p.t(b" DIFF "); p.dec(st!(anders));
}
unsafe extern "C" fn lijst_af(fout: u32, n: u32) { if !verder(fout, n) { return; } let h = HANDVAT; HANDVAT = 0; sluiten(af, h); }
unsafe extern "C" fn af(fout: u32, _n: u32) {
    if fout != 0 { return stop(reden::SCHRIJF, fout); }
    if st!(fase) == 5 { return; }
    st!(laatst_ms = crate::ms()); st!(eind_ms = crate::ms()); st!(fase = 4);
}
