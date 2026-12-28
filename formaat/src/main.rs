//! FORMAT in de camera wist de foto's en houdt de mod op de kaart. X-Pro 1, firmware 3.82.
//! Blok achter in STIJL.BIN (onze/formaat.py). Het vaste deel springt hier enkel heen als STIJL.BIN goedgekeurd is; anders doet FORMAT precies wat 3.82 doet.
//!   vraag()  bij het tekenen van "Format OK?": alles van de kaart lezen en keuren, en op de tweede regel zeggen of de mod blijft
//!   stap()   na OK: nog eens lezen en keuren, en pas als alles klopt formatteren. Kan het niet, dan enkel als de gebruiker dat op de vraag kon lezen
//!   daarna   in de terugmelding van FORMAT: schrijven, teruglezen, vergelijken. ffboot.bin en ffsys.bin als laatste: valt de stroom weg, dan start gewoon 3.82
//! Schrijven en lezen zijn berichten aan bestandstaak 0x15 (gedeeld/bestand.rs); niemand wacht, behalve de vraag en de stap, en die met een grens.
#![no_std]
#![no_main]
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
#[macro_use] #[path = "../../gedeeld/klok.rs"] mod klok;
#[path = "../../gedeeld/bestand.rs"] #[allow(dead_code)] mod bestand;
#[path = "../../gedeeld/pad.rs"] mod pad;
#[path = "../../gedeeld/plaatsen.rs"] #[allow(dead_code)] mod plaatsen;
use bestand::{afbreken, grootte, inlezen, klaar, openen, sluiten, wegschrijven};
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }
unsafe fn fw<T: Copy>(a: usize) -> T { core::mem::transmute_copy(&a) }
unsafe fn r32(a: usize) -> u32 { read_volatile(a as *const u32) }

/// De kopie staat achter STIJL.BIN zelf, tot het werkgeheugen van de effecten (onze/geheugenkaart.py, STIJL_EINDE). Niet in het beeldgeheugen: het menu gaat al open terwijl er
/// nog foto's van een reeks op hun beurt wachten, en die staan daar (proef/formaatgeheugen.py). Achter de kopie staat het stuk dat nagelezen wordt.
extern "C" { static EINDE: u8; }
unsafe fn a0() -> usize { addr_of!(EINDE) as usize + 511 & !511 }
const STUK: u32 = 0x4000;
/// Keuring van een bestand: Kop(n) = controlegetal over de eerste n bytes staat op n.
#[derive(Clone, Copy, PartialEq)]
enum Soort { Tekst, Kop(u8), Recepten, Laatste, Stijl, Boot, Sys }
const N: usize = 11;
/// Volgorde van terugzetten: de twee startbestanden als laatste, en ffsys.bin (daar kijkt de camera bij het starten naar) helemaal op het einde.
/// Nieuw bestand in SHOTPRO? Hier bijzetten; onze/formaat.py stopt de bouw als er een ontbreekt.
static SOORT: [Soort; N] = [Soort::Stijl, Soort::Recepten, Soort::Recepten, Soort::Laatste, Soort::Kop(28), Soort::Kop(28), Soort::Kop(12), Soort::Kop(12), Soort::Tekst, Soort::Boot, Soort::Sys];
static mut PADEN: [[u8; 24]; N] = [pad::pad("STIJL.BIN"), pad::pad("RECEPTEN.BIN"), pad::pad("RECEPTEN.BAK"), pad::pad("LAATSTE.BIN"), pad::pad("EFFECT.BIN"), pad::pad("VERHOUD.BIN"),
    pad::pad("FNKNOP.BIN"), pad::pad("FNKNOP.BAK"), pad::pad("RECIPES.TXT"), *b"A:\\FFBOOT.BIN\0\0\0\0\0\0\0\0\0\0\0", *b"A:\\FFSYS.BIN\0\0\0\0\0\0\0\0\0\0\0\0"];
const STIJL_: usize = 0; const BOOT: usize = 9; const SYS: usize = 10;
static mut MAP: [u8; 24] = pad::pad("");

const GEEN_BESTAND: u32 = 6;      // foutcode van 3.82: geen bestand of geen map met die naam (gemeten)
const LEEG: u32 = 1;      // geen enkel bestand van ons: FORMAT zoals 3.82
const GOED: u32 = 2;      // alles gelezen en gekeurd
const NIET: u32 = 3;      // er staat iets van ons, maar het kan niet veilig bewaard worden
#[repr(C, align(64))]
struct Werk([u8; 128]);
#[repr(C)]
struct Stand {
    vraag: unsafe extern "C" fn(u32),            // +00 plaatsen vast: onze/formaat.py
    stap: unsafe extern "C" fn() -> u32,         // +04
    magic: [u8; 4],                              // +08
    tot: u32,                                    // +0c einde van de ruimte (STIJL_EINDE, onze/formaat.py)
    bezig: u32,                                  // +10 1 = keten loopt
    uitslag: u32,                                // +14 van de laatste keer lezen
    getoond: u32,                                // +18 wat de vraag het laatst zei (0 = niets)
    wanneer: u32,                                // +1c
    herkans: u32,                                // +20 1 = kaart is al gewist en de kopie staat nog in het geheugen
    fout: u32,                                   // +24 laatste foutcode; 0x100.. = van ons
    plek: u32,                                   // +28 bij welk bestand
    klaar: u32,                                  // +2c aantal keer alles teruggezet
    i: usize, pos: u32, poging: u32, h: u32, einde: usize, soort: u32, cid: [u32; 4],
    n: [u32; N], som: [u32; N], van: [usize; N],
}
#[no_mangle]
#[link_section = ".mod_kop"]
static mut KOP: Stand = Stand { vraag, stap, magic: *b"XPFM", tot: 0, bezig: 0, uitslag: 0, getoond: 0, wanneer: 0, herkans: 0, fout: 0, plek: 0, klaar: 0, i: 0, pos: 0, poging: 0, h: 0, einde: 0, soort: 0, cid: [0; 4],
    n: [0; N], som: [0; N], van: [0; N] };
static mut MAAT: Werk = Werk([0; 128]);
macro_rules! st { ($($v:tt).+) => { read_volatile(addr_of!(KOP.$($v).+)) }; ($($v:tt).+ => $w:expr) => { write_volatile(addr_of_mut!(KOP.$($v).+), $w) }; }
macro_rules! rij { ($v:ident, $i:expr) => { read_volatile((addr_of!(KOP.$v) as *const u32).add($i)) }; ($v:ident, $i:expr => $w:expr) => { write_volatile((addr_of_mut!(KOP.$v) as *mut u32).add($i), $w as u32) }; }

// ---------- kaart ----------
const FS: usize = 0xa6_7564;      // beheer van het bestandssysteem: +0 gekoppeld, +4 sectoren van de kaart, +0x4b soort: 0 FAT12, 1 FAT16, 2 FAT32, 3 exFAT
unsafe fn cid(i: usize) -> u32 { r32(0x18e_98a0 + 4 * i) }      // kenmerk van de kaart, door 3.82 gelezen bij het insteken
unsafe fn soort_nu() -> u32 { let f = r32(FS) as usize; if f == 0 { 9 } else { r32(f + 0x48) >> 24 } }
/// Wat maakt FORMAT van 3.82 van deze kaart? Gemeten met kaarten van 16 MB tot 128 GB. Wijkt dat af van nu, dan weten we niet of de camera er nog van start.
unsafe fn soort_straks() -> u32 { let f = r32(FS) as usize; if f == 0 { return 8 } match r32(f + 4) { 0x0400_0001.. => 3, 0x40_0001.. => 2, 0x2_0000.. => 1, _ => 0 } }
unsafe fn pad_van(i: usize) -> *mut u8 { (addr_of_mut!(PADEN) as *mut u8).add(24 * i) }
unsafe fn maat() -> usize { addr_of_mut!(MAAT) as usize }
/// Datacache: voor het lezen wegschrijven en leegmaken, erna enkel leegmaken.
unsafe fn cache(a: usize, n: u32, voor: bool) {
    let mut p = a; let e = a + n as usize;
    while p < e { if voor { core::arch::asm!("mcr p15, 0, {0}, c7, c14, 1", in(reg) p); } else { core::arch::asm!("mcr p15, 0, {0}, c7, c6, 1", in(reg) p); } p += 32; }
    core::arch::asm!("dsb");
}
static mut TAB: [u32; 256] = [0; 256];
/// CRC32 met een tabel die we zelf een keer uitrekenen; de meeste bytes per woord (elk bestand begint op 512).
unsafe fn crc_deel(mut c: u32, a: usize, n: u32) -> u32 {
    let t = addr_of_mut!(TAB) as *mut u32;
    if *t.add(255) == 0 { let mut i = 0; while i < 256 { let mut v = i; let mut k = 0; while k < 8 { v = if v & 1 != 0 { v >> 1 ^ 0xedb8_8320 } else { v >> 1 }; k += 1; } write_volatile(t.add(i as usize), v); i += 1; } }
    let mut p = a; let e = a + n as usize;
    while p + 4 <= e { c ^= r32(p); p += 4; let mut k = 0; while k < 4 { c = *t.add((c & 255) as usize) ^ (c >> 8); k += 1; } }
    while p < e { c = *t.add(((c ^ read_volatile(p as *const u8) as u32) & 255) as usize) ^ (c >> 8); p += 1; }
    c
}
unsafe fn crc(a: usize, n: u32) -> u32 { !crc_deel(!0, a, n) }
/// Het getal waarmee de starter STIJL.BIN keurt (stijl/keten/starter, crc)
#[cfg(feature = "snelsom")] core::arch::global_asm!(include_str!("../../gedeeld/meng.s"), options(raw));
#[cfg(feature = "snelsom")] extern "C" { fn meng(a: u32, n: u32, bank: u32) -> u32; }
#[cfg(feature = "snelsom")] unsafe fn stijlsom(a: usize, n: u32, _crc: u32) -> u32 { meng(a as u32, n, 0) }
#[cfg(not(feature = "snelsom"))] unsafe fn stijlsom(_a: usize, _n: u32, crc: u32) -> u32 { crc }

// ---------- lezen en keuren ----------
unsafe fn lezen() { st!(bezig => 1); st!(uitslag => 0); st!(fout => 0); st!(i => 0); st!(einde => a0()); let mut k = 0; while k < N { rij!(n, k => 0); k += 1; } lees(); }
unsafe fn mis(code: u32) { st!(fout => code); st!(plek => st!(i) as u32); st!(uitslag => NIET); }
unsafe fn lees() { let i = st!(i); if i >= N || st!(uitslag) == NIET { return gelezen(); } openen(l_open, pad_van(i), 0); }
unsafe fn volgende() { st!(i => st!(i) + 1); lees(); }
unsafe extern "C" fn l_open(fout: u32, h: u32) {
    if fout == GEEN_BESTAND { return volgende(); }
    if fout != 0 { mis(fout); return lees(); }
    st!(h => h); let n = grootte(h, maat()); let a = st!(einde);
    if n == 0 || n > 0x100_0000 || a as u32 + n + 1024 + STUK > st!(tot) { mis(0x101); return sluiten(l_dicht, h); }
    rij!(n, st!(i) => n); rij!(van, st!(i) => a); st!(einde => a + (n as usize + 511 & !511)); cache(a, n, true); inlezen(l_in, h, n, a);
}
unsafe extern "C" fn l_in(fout: u32, n: u32) { if fout != 0 || n != rij!(n, st!(i)) { mis(if fout != 0 { fout } else { 0x102 }); return afbreken(l_dicht, st!(h)); } sluiten(l_dicht, st!(h)); }
unsafe extern "C" fn l_dicht(fout: u32, _x: u32) {
    if st!(uitslag) != NIET {
        let i = st!(i); let (a, n) = (rij!(van, i) as usize, rij!(n, i)); cache(a, n, false);
        if fout != 0 { mis(fout) } else { let s = crc(a, n); rij!(som, i => s); if !keur(i, a, n, s) { mis(0x103) } else { return volgende(); } }
    }
    lees();
}
/// Klopt de inhoud? 3.82 meldt na een leesfout soms "goed" met een verkeerd stuk erin, dus de foutcode alleen is niet genoeg.
unsafe fn keur(i: usize, a: usize, n: u32, s: u32) -> bool {
    let kop = |m: u32| n >= m + 4 && crc(a, m) == r32(a + m as usize);
    match SOORT[i] {
        Soort::Tekst => true,
        Soort::Kop(m) => kop(m as u32),
        Soort::Recepten => n > 64 && kop(60) && crc(a + 64, n - 64) == r32(a + 8),
        Soort::Laatste => n == 128 && !crc_deel(crc_deel(!0, a, 60), a + 64, 64) == r32(a + 60),
        Soort::Stijl => n == r32(plaatsen::STARTER + plaatsen::ST_LENGTE) && stijlsom(a, n, s) == r32(plaatsen::STARTER + plaatsen::ST_CRC),                   // precies het bestand waar de lopende kaart mee gestart is (starter)
        Soort::Boot => n > 8 && n & 3 == 0 && r32(a + n as usize - 8) == 0x4b46_5058 && crc(a, n - 4) == r32(a + n as usize - 4),      // 'XPFK' + controlegetal, onze/formaat.py
        Soort::Sys => n == 512 && s == FFSYS_SOM,
    }
}
const FFSYS_SOM: u32 = getal(env!("FFSYS_SOM"));
const fn getal(s: &str) -> u32 { let b = s.as_bytes(); let (mut i, mut v) = (0, 0u32); while i < b.len() { v = v * 10 + (b[i] - b'0') as u32; i += 1; } v }
unsafe fn gelezen() {
    if st!(uitslag) != NIET {
        let mut k = 0; let mut iets = 0; while k < N { iets |= rij!(n, k); k += 1; }
        let (b, s) = (rij!(n, BOOT) != 0, rij!(n, SYS) != 0);
        if iets == 0 { st!(uitslag => LEEG); }
        else if b != s || (b && rij!(n, STIJL_) == 0) { mis(0x104) }
        else if soort_nu() != soort_straks() { mis(0x105) }
        else { k = 0; while k < 4 { rij!(cid, k => cid(k)); k += 1; } st!(soort => soort_nu()); st!(uitslag => GOED); }
    }
    st!(bezig => 0);
}
unsafe fn zelfde_kaart() -> bool { let mut k = 0; while k < 4 { if rij!(cid, k) != cid(k) { return false; } k += 1; } true }
/// Staat de kopie nog heel in het geheugen?
unsafe fn heel() -> bool { let mut k = 0; while k < N { if rij!(n, k) != 0 && crc(rij!(van, k) as usize, rij!(n, k)) != rij!(som, k) { return false; } k += 1; } true }
use klok::ms;
unsafe fn nu() -> u32 { tikken!(t); t }          // tikken van 10 ms
/// Lezen en erop wachten, hoogstens 15 s. Zolang een oude keten loopt: NIET.
unsafe fn uitslag() -> u32 {
    if st!(bezig) != 0 { return NIET; }
    if st!(herkans) != 0 && zelfde_kaart() && heel() { return GOED; }
    st!(herkans => 0);
    if !klaar_om_te_lezen() { return LEEG; }
    lezen(); let t = nu(); let slaap: unsafe extern "C" fn(u32) -> i32 = fw(0x96_bf50);
    while st!(bezig) != 0 { if nu().wrapping_sub(t) > ms(15_000) { return NIET; } slaap(10); }
    st!(uitslag)
}
/// Gekoppelde kaart? Zo niet (onleesbaar, niet geformatteerd), dan is er niets te bewaren en beslist 3.82.
unsafe fn klaar_om_te_lezen() -> bool { let f = r32(FS) as usize; f != 0 && r32(f) == 1 && klaar() }

// ---------- de vraag ----------
static T: [&[u8]; 2] = [b"Erases photos, keeps mod", b"Cannot keep mod: all erased"];
/// In plaats van FUN_014515ec(0x189), "ERASE ALL DATA".
unsafe extern "C" fn vraag(id: u32) {
    if st!(getoond) == 0 || nu().wrapping_sub(st!(wanneer)) > ms(10_000) { st!(getoond => uitslag()); }
    st!(wanneer => nu());
    let t = match st!(getoond) { GOED => T[0], NIET => T[1], _ => { let f: unsafe extern "C" fn(u32) = fw(0x145_15ec); return f(id); } };
    let mut w = [0u16; 32]; let mut i = 0; while i < t.len() && i < 31 { write_volatile(w.as_mut_ptr().add(i), t[i] as u16); i += 1; }
    let bewaar: unsafe extern "C" fn() = fw(0x148_72cc); let terug: unsafe extern "C" fn() = fw(0x148_72a8); let zet: unsafe extern "C" fn(usize, i32, u32) = fw(0x148_72f0);
    let plek: unsafe extern "C" fn(u32) -> i16 = fw(0x148_c0a0); let hoogte: unsafe extern "C" fn(u32) -> i16 = fw(0x148_c10c); let tekst: unsafe extern "C" fn(*const u16, u32, u32, u32) -> i32 = fw(0x148_92f4);
    bewaar(); zet(0x143_3aa8, plek(id) as i32, 0); zet(0x143_3aa4, hoogte(id) as i32, 0); write_volatile(0x12b_9846 as *mut u16, 84); tekst(w.as_ptr(), 2, 0xffff, 0xffff); terug();
}

// ---------- na OK ----------
/// In plaats van stap 4 van de kaartmenu's (FUN_010ab490): scherm "formatteren", dan bericht 0x2511 aan de bestandstaak. FUN_010accf0 meldt het einde aan taak 2.
unsafe extern "C" fn stap() -> u32 {
    let stock: unsafe extern "C" fn() -> u32 = fw(0x10a_b490);
    let g = st!(getoond); st!(getoond => 0);
    if g == NIET && st!(bezig) == 0 { st!(herkans => 0); return stock(); }          // de gebruiker las dat de mod verdwijnt en koos toch OK
    match uitslag() {
        LEEG => stock(),
        GOED => {
            let scherm: unsafe extern "C" fn(*const u32) -> u32 = fw(0x10a_d53c); let x = r32(0x128_af7c); let r = scherm(&x); st!(bezig => 1);
            let letter: unsafe extern "C" fn() -> u32 = fw(0x96_4c8c); let formatteer: unsafe extern "C" fn(bestand::Klaar, u32) = fw(0x96_18f4); formatteer(gewist, letter()); r
        }
        _ => { let scherm: unsafe extern "C" fn(*const u32) -> u32 = fw(0x10a_d53c); let x = r32(0x128_af7c); let r = scherm(&x); meld(0); r }          // ging bij de vraag nog wel: niets wissen; de volgende keer zegt de vraag het
    }
}
unsafe fn meld(fout: u32) { let f: unsafe extern "C" fn(u32) = fw(0x10a_ccf0); f(fout); }
unsafe extern "C" fn gewist(fout: u32, _x: u32) {
    st!(herkans => 1);
    if fout != 0 { return af(fout); }
    if !klaar() || !zelfde_kaart() || soort_nu() != st!(soort) { return kaartfout(0x106); }
    let mut k = 0; let mut iets = 0; while k < BOOT { iets |= rij!(n, k); k += 1; }
    if iets != 0 {
        let p = addr_of_mut!(MAP) as *mut u8; let l: unsafe extern "C" fn() -> u8 = fw(0x96_4c8c); write_volatile(p, l()); write_volatile(p.add(10), 0);
        let maak: unsafe extern "C" fn(*const u8, usize) -> u32 = fw(0x94_16d8); let r = maak(p, maat()); if r != 0 { return kaartfout(r); }
    }
    st!(i => 0); st!(poging => 0); schrijf();
}
/// Terugzetten lukt niet, ook niet na drie pogingen: de kaart geeft niet terug wat erop geschreven is. Vlag 2 van 3.82 = "CARD ERROR" op het scherm en geen foto's op deze kaart,
/// tot opnieuw formatteren (de kopie blijft klaarstaan) of tot de camera uit en aan gaat.
unsafe fn kaartfout(fout: u32) { let v = r32(0xa7_aff4) as usize + 0x1_6bd8; write_volatile(v as *mut u8, read_volatile(v as *const u8) | 2); af(fout); }
unsafe fn af(fout: u32) { st!(fout => fout); st!(plek => st!(i) as u32); st!(bezig => 0); meld(fout); }
unsafe fn opnieuw(fout: u32) { let p = st!(poging) + 1; st!(poging => p); st!(fout => fout); if p >= 3 { return kaartfout(fout); } schrijf(); }
unsafe fn schrijf() {
    let mut i = st!(i); while i < N && rij!(n, i) == 0 { i += 1; } st!(i => i);
    if i >= N { st!(herkans => 0); st!(klaar => st!(klaar) + 1); st!(bezig => 0); return meld(0); }
    if crc(rij!(van, i) as usize, rij!(n, i)) != rij!(som, i) { return kaartfout(0x107); }          // kopie beschadigd: nooit een fout bestand op de kaart
    openen(s_open, pad_van(i), 1);
}
unsafe extern "C" fn s_open(fout: u32, h: u32) { if fout != 0 { return opnieuw(fout); } st!(h => h); let i = st!(i); wegschrijven(s_weg, h, rij!(n, i), rij!(van, i) as usize); }
unsafe extern "C" fn s_weg(fout: u32, _n: u32) { if fout != 0 { st!(fout => fout); return afbreken(s_mis, st!(h)); } sluiten(s_dicht, st!(h)); }
unsafe extern "C" fn s_mis(_f: u32, _x: u32) { opnieuw(st!(fout)) }
unsafe extern "C" fn s_dicht(fout: u32, _x: u32) { if fout != 0 { return opnieuw(fout); } openen(k_open, pad_van(st!(i)), 0); }
unsafe extern "C" fn k_open(fout: u32, h: u32) {
    if fout != 0 { return opnieuw(fout); }
    st!(h => h); let n = rij!(n, st!(i)); if grootte(h, maat()) != n { st!(fout => 0x108); return sluiten(s_mis, h); }
    st!(pos => 0); stuk();
}
/// Nalezen in stukken van 16 KB
unsafe fn stuk() {
    let i = st!(i); let rest = rij!(n, i) - st!(pos); if rest == 0 { return sluiten(k_dicht, st!(h)); }
    let m = if rest > STUK { STUK } else { rest }; cache(st!(einde), m, true); inlezen(k_in, st!(h), m, st!(einde));
}
unsafe extern "C" fn k_in(fout: u32, m: u32) {
    let i = st!(i); let p = st!(pos); let rest = rij!(n, i) - p;
    if fout != 0 || m != if rest > STUK { STUK } else { rest } { st!(fout => if fout != 0 { fout } else { 0x109 }); return afbreken(s_mis, st!(h)); }
    cache(st!(einde), m, false); let (x, y) = (rij!(van, i) as usize + p as usize, st!(einde)); let mut j = 0;
    while j < m as usize { if read_volatile((x + j) as *const u8) != read_volatile((y + j) as *const u8) { st!(fout => 0x10a); return afbreken(s_mis, st!(h)); } j += 1; }
    st!(pos => p + m); stuk();
}
unsafe extern "C" fn k_dicht(fout: u32, _x: u32) {
    if fout != 0 { return opnieuw(fout); }
    let i = st!(i);
    st!(poging => 0); st!(i => i + 1); schrijf();
}
