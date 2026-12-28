//! De MACRO-toets (pijl omhoog) als extra Fn-knop.
//! Op het opnamescherm doet de toets hetzelfde als Fn: indrukken zet de klok, loslaten voert uit, lang indrukken opent de keuzelijst. Wij laten daarvoor de code
//! van Fn zelf lopen, met onze keuze. Kiest de gebruiker niets, dan blijft het MACRO: dan volgt bij het loslaten gewoon de MACRO-toets van de camera.
//! De lijst is die van de pijl omlaag (param 0xe) met een regel MACRO bovenaan: waarde 4, de enige van de 16 die de camera zelf nooit in haar lijst toont.
//! Bewaren: \SHOTPRO\FNKNOP.BIN en een tweede kopie FNKNOP.BAK, allebei met controlegetal. De instellingen van de camera zelf blijven zoals ze zijn.
use crate::{b, fw, r32, recept, st, w8, Blok};
use crate::plaatsen as P;
use crate::bestand::{afbreken, grootte, inlezen, openen, sluiten, wegschrijven, ONG};
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};

const MACRO: u32 = 4;
/// Onze keuze als bewaarde code van param 0xe, en of ze sinds het aanzetten zelf gekozen is (knop.s: h_kn_zet schrijft allebei).
#[no_mangle] pub static mut KNOP_KEUS: [u32; 2] = [MACRO, 0];
/// De MACRO-toets is ingedrukt en telt mee als Fn.
#[no_mangle] static mut KNOP_OMHOOG: u32 = 0;
/// [0] de code van Fn loopt nu voor ons; [1] de laatst gebruikte Fn-knop was de onze.
#[no_mangle] static mut KNOP_LOOPT: [u32; 2] = [0; 2];
/// Lijst {waarde, 0}: MACRO en dan de lijst van de camera (0x77932c); onze/macroknop.py kijkt na of die nog zo is.
#[used] #[no_mangle] pub static KNOP_LIJST: [[u32; 2]; 17] = [[4, 0], [1, 0], [2, 0], [0, 0], [12, 0], [9, 0], [10, 0], [8, 0], [5, 0], [6, 0], [11, 0], [13, 0], [3, 0], [7, 0], [14, 0], [15, 0], [0x7fff_fffe, 0]];
#[repr(transparent)] pub struct Knoop([u32; 6]);
/// Menuknoop; de lijst vult onze/macroknop.py in, net als de teksten van de rijen (de zestien van de camera, met Recipes als die er is).
#[used] #[no_mangle] #[link_section = ".data.knop"] pub static mut KNOP_KNOOP: Knoop = Knoop([1, 0xe, 7, 0, 0x77_9c94, 0]);
#[used] #[no_mangle] #[link_section = ".data.knop"] pub static mut KNOP_PAGINA: [[u32; 2]; 4] = [[0, 0], [1, 0], [2, 0], [0x7fff_fffe, 0]];
#[used] #[no_mangle] #[link_section = ".data.knop"] pub static mut KNOP_RIJEN: [u32; 16] = [T_RIJ; 16];
#[used] #[no_mangle] #[link_section = ".data.knop"] pub static mut KNOP_REGELS: [u32; 4] = [0x93, 0x94, T_REGEL, 0];

fn stand() -> *mut u16 { 0x11f_2c48 as *mut u16 }
unsafe fn zet(a: usize, v: u32) { write_volatile(a as *mut u32, v) }
unsafe fn vlag(p: *mut u32, v: u32) { write_volatile(p, v) }
/// Laat de toestandsmachine van het opnamescherm (0x4a) een gebeurtenis verwerken, zoals FUN_00e298e8 zelf.
unsafe fn gebeurtenis(e: u16) -> u32 { write_volatile(0x11f_2b14 as *mut u16, e); let f: unsafe extern "C" fn(u32) -> u32 = fw(0xe0_ed88); f(0x4a) }
const FN_IN: u16 = 4; const FN_UIT: u16 = 5; const OMHOOG_IN: u16 = 0x2c;
const D4: usize = 0x9c_f7d4; const D8: usize = 0x9c_f7d8;          // er is een Fn-knop ingedrukt; welke (0 = Fn, 1 = pijl omlaag)

/// Elk bericht op het opnamescherm, voor de camera ernaar kijkt. 1 = wij deden het, *uit = antwoord.
#[no_mangle]
unsafe extern "C" fn knop_toets(uit: *mut u32) -> u32 {
    let toets = r32(0x9c_c040); if !matches!(toets, 2 | 3 | 0xc) { return 0; }
    let (actie, st) = (r32(0x9c_c048) as u16, read_volatile(stand())); let om = read_volatile(addr_of!(KNOP_OMHOOG)) != 0;
    let film = matches!(r32(0x9c_b300), 0x1d | 0x29);                                  // Panorama, Movie
    let keus = read_volatile(addr_of!(KNOP_KEUS[0]));
    if toets != 2 {                                                                    // Fn of pijl omlaag: loslaten terwijl de onze nog ingedrukt is, telt niet
        if actie == 0 && st == 4 { vlag(addr_of_mut!(KNOP_OMHOOG), 0); vlag(addr_of_mut!(KNOP_LOOPT[1]), 0); }
        if actie == 0x80 && om && st == 5 { write_volatile(uit, 0); return 1; }
        return 0;
    }
    if actie == 0 && st == 4 {
        vlag(addr_of_mut!(KNOP_OMHOOG), 0);
        if keus == MACRO && film { return 0; }                                         // daar kent de camera geen lang indrukken: MACRO blijft er helemaal van haar
        let r = gebeurtenis(FN_IN);
        if read_volatile(stand()) == 5 { vlag(addr_of_mut!(KNOP_OMHOOG), 1); zet(D8, 1); }          // D8 = 1: lang indrukken gaat zo voorbij de regel van Fn (a_kn_regel telt er nog een bij)
        else if keus == MACRO { return 0; }
        write_volatile(uit, r); return 1;
    }
    if actie == 0x80 && om {
        vlag(addr_of_mut!(KNOP_OMHOOG), 0);
        if st != 5 { return 0; }
        zet(D8, 0);
        let r = if keus == MACRO {
            let stop: unsafe extern "C" fn() = fw(0xee_80e8); stop(); zet(D4, 0);      // klok van lang indrukken stil, en terug naar het gewone opnamescherm
            write_volatile(stand(), 4); gebeurtenis(OMHOOG_IN)
        } else { vlag(addr_of_mut!(KNOP_LOOPT[0]), 1); vlag(addr_of_mut!(KNOP_LOOPT[1]), 1); let r = gebeurtenis(FN_UIT); vlag(addr_of_mut!(KNOP_LOOPT[0]), 0); r };
        write_volatile(uit, r); return 1;
    }
    0
}

/// Onze keuze als waarde in de lijst: de cursor als de lijst opengaat (main.rs, cursor_bepalen).
pub unsafe fn waarde() -> u32 { let f: unsafe extern "C" fn(u32, u32, u32, u32) -> u32 = fw(0x78_a9ec); f(0xe, KNOP_KEUS[0], 1, 0) }
// ---------- annuleren ----------
static mut K1: [u32; 2] = [MACRO, 0];
static mut K2: [u32; 2] = [MACRO, 0];
/// De camera bewaart (0, 2) of herstelt (1, 3) haar instellingen (main.rs, stand_kopie); de onze gaat mee.
pub unsafe fn kopie(wat: u32) { match wat { 0 => K1 = KNOP_KEUS, 1 => KNOP_KEUS = K1, 2 => K2 = KNOP_KEUS, _ => KNOP_KEUS = K2 } }

// ---------- teksten ----------
/// Vier tekstnummers die 3.82 nergens gebruikt, elk met dezelfde maat als zijn voorbeeld: titel van de lijst, regel in het menu, rij MACRO, los pictogram. Er is geen teken voor een
/// pijl omhoog; de bloem (U+F2AE) staat ook op de toets zelf.
const T_TITEL: u32 = 0x95; const T_REGEL: u32 = 0x621; const T_RIJ: u32 = 0x45c; const T_TEKEN: u32 = 0x35d;
const LT: usize = 40; const BLOEM: u16 = 0xf2ae; const OMLAAG: u16 = 0xf284;
#[no_mangle] static mut KNOP_TEKST: [[u16; LT]; 4] = [[0; LT]; 4];
static mut TEKEN: u32 = T_TEKEN;
/// Adres van een van onze teksten (h_kn_tekst): de woorden van de camera in de gekozen taal, met de bloem in plaats van de pijl omlaag. De taalbank zelf blijft ongemoeid, want de
/// menustijl keurt haar. Loopt in de schermtaak, telkens de camera de tekst opzoekt; bij dezelfde taal komen er dezelfde letters.
#[no_mangle]
unsafe extern "C" fn knop_tekst(nr: u32) -> u32 {
    let (plek, bron) = match nr { T_TITEL => (0, 0x97), T_REGEL => (1, 0x94), T_RIJ => (2, 0x209), _ => (3, 0) };
    let Some(t) = (*addr_of_mut!(KNOP_TEKST)).get_mut(plek) else { return 0 };
    let dun = r32(P::STARTER) == P::MERK_STARTER as u32 && r32(P::STARTER + P::ST_STAND) == 3; let klein = dun && r32(P::STIJL_FONT) == 1 && matches!(r32(crate::scherm::TAAL), 1 | 9);          // zoals scherm.rs, klein()
    let mut n = 0; let mut eerste = true;
    if bron == 0 || (nr == T_RIJ && !dun) { t[0] = BLOEM; n = 1; }          // de dunne stijl heeft in deze lijst geen pictogrammen
    if bron != 0 {
        let mut p = r32(r32(r32(0x148_7a58) as usize + 8 * bron as usize + 4) as usize) as usize;
        while n < LT - 1 {
            let mut c = read_volatile(p as *const u16); if c == 0 { break; } p += 2;
            if c == OMLAAG { c = BLOEM; } else if klein && c >= 0x41 && c <= 0x5a { if !eerste { c += 0x20; } eerste = false; }
            if let Some(x) = t.get_mut(n) { *x = c; } n += 1;
        }
    }
    if let Some(x) = t.get_mut(n) { *x = 0; }
    t.as_ptr() as u32
}
/// Plaats van het pictogram van onze keuze in de tabel 0x142a720 (de derde regel van FUNCTION (Fn) SETTING).
#[no_mangle]
unsafe extern "C" fn knop_teken() -> u32 {
    let k = read_volatile(addr_of!(KNOP_KEUS[0]));
    if k == MACRO { (addr_of!(TEKEN) as u32).wrapping_sub(0x142_a720) / 4 } else { b(0x148_3a00 + k as usize) as u32 }
}

// ---------- bewaren ----------
/// Bestand, 16 bytes: 'XPFN', versie 1, keuze, 0, 0, telnummer, controlegetal over de eerste 12 bytes.
const NB: usize = 16;
static mut PAD1: [u8; 24] = crate::pad::pad("FNKNOP.BIN");
static mut PAD2: [u8; 24] = crate::pad::pad("FNKNOP.BAK");
static mut BUF: Blok<64> = Blok([0; 64]);
static mut MAAT: Blok<128> = Blok([0; 128]);
static mut H: u32 = 0;
/// Stand voor de proeven en voor onszelf.
#[repr(C)] pub struct Stand { te_lezen: u32, gelezen: u32, op1: u32, op2: u32, nummer: u32, mislukt: u32, stap: u32, geschreven: u32, fout: u32 }
const NIETS: u32 = 0xff;          // op1, op2: er staat geen goed bestand
#[no_mangle] pub static mut KNOP_STAND: Stand = Stand { te_lezen: 0, gelezen: 0, op1: NIETS, op2: NIETS, nummer: 0, mislukt: NIETS, stap: 0, geschreven: 0, fout: 0 };
macro_rules! kn { ($v:ident) => { read_volatile(addr_of!(KNOP_STAND.$v)) }; ($v:ident = $x:expr) => { write_volatile(addr_of_mut!(KNOP_STAND.$v), $x) }; }
unsafe fn buf() -> usize { addr_of_mut!(BUF) as usize | ONG }
unsafe fn som() -> u32 { !recept::crc_deel(!0, buf(), 12) }
unsafe fn pad(tweede: bool) -> *mut u8 { if tweede { addr_of_mut!(PAD2) as *mut u8 } else { addr_of_mut!(PAD1) as *mut u8 } }

pub unsafe fn kaart_nieuw() { kn!(te_lezen = 1); }
/// Elke ronde van hoofdtaak 1, enkel als er geen menu openstaat en geen enkel deel met een bestand bezig is (main.rs, hoofdlus).
pub unsafe fn ronde() {
    if !crate::bestand::klaar() { return; }
    if kn!(te_lezen) != 0 { kn!(te_lezen = 0); kn!(op1 = NIETS); kn!(op2 = NIETS); kn!(mislukt = NIETS); kn!(stap = 0); st!(bezig = 1); return openen(l_open, pad(false), 0); }
    let k = KNOP_KEUS[0];
    if (kn!(op1) == k && kn!(op2) == k) || kn!(mislukt) == k { return; }
    if k == MACRO && kn!(op1) == NIETS && kn!(op2) == NIETS { return; }          // nooit gekozen en geen bestand: niets schrijven
    // eerst de kopie schrijven en nalezen, dan pas het gewone bestand; is enkel de kopie goed, dan omgekeerd: op elk moment is er een goed bestand
    kn!(stap = if kn!(op1) == NIETS && kn!(op2) != NIETS { 4 } else { 0 }); kn!(nummer = kn!(nummer).wrapping_add(1)); kn!(fout = 0); kn!(mislukt = k); st!(bezig = 1);
    schrijf();
}
unsafe fn af() { st!(bezig = 0); crate::kaart::wek(); }
// ----- lezen: stap 0 = gewoon bestand, 1 = kopie
unsafe extern "C" fn l_open(fout: u32, h: u32) {
    if fout != 0 { return l_dicht(0, 0); }
    H = h; if grootte(h, addr_of_mut!(MAAT) as usize) != NB as u32 { return sluiten(l_dicht, h); }
    inlezen(l_in, h, NB as u32, addr_of!(BUF) as usize);
}
/// Keuze in de buffer, of NIETS.
unsafe fn keuring(n: u32) -> u32 { if n == NB as u32 && r32(buf()) == 0x4e46_5058 && b(buf() + 4) == 1 && b(buf() + 5) < 16 && r32(buf() + 12) == som() { b(buf() + 5) as u32 } else { NIETS } }
unsafe extern "C" fn l_in(fout: u32, n: u32) {
    if fout != 0 { return afbreken(l_dicht, H); }
    let k = keuring(n);
    if k != NIETS { if kn!(stap) == 0 { kn!(op1 = k); } else { kn!(op2 = k); } let t = r32(buf() + 8); if t > kn!(nummer) { kn!(nummer = t); } }
    sluiten(l_dicht, H);
}
unsafe extern "C" fn l_dicht(_: u32, _: u32) {
    if kn!(stap) == 0 { kn!(stap = 1); return openen(l_open, pad(true), 0); }
    let k = if kn!(op1) != NIETS { kn!(op1) } else { kn!(op2) };
    if kn!(gelezen) == 0 && KNOP_KEUS[1] == 0 && k != NIETS { KNOP_KEUS[0] = k; K1[0] = k; K2[0] = k; kn!(gelezen = 1); }          // eerste kaart met een keuze na het aanzetten; daarna telt wat de camera heeft
    af();
}
// ----- schrijven: bit 0 = nalezen, bit 1 = tweede bestand van de twee, bit 2 = begin bij het gewone
unsafe fn schrijf() {
    let s = kn!(stap); let kopie = (s & 2 == 0) != (s & 4 != 0); let d = buf(); let mut i = 0; while i < 64 { zet(d + i, 0); i += 4; }
    if s & 1 == 0 { zet(d, 0x4e46_5058); w8(d + 4, 1); w8(d + 5, kn!(mislukt) as u8); zet(d + 8, kn!(nummer)); let c = som(); zet(d + 12, c); }
    openen(s_open, pad(kopie), 1 - (s & 1));
}
unsafe fn s_einde(fout: u32) { kn!(fout = fout); if fout == 0 { kn!(mislukt = NIETS); kn!(geschreven = kn!(geschreven) + 1); } af(); }          // mislukt: niet blijven proberen tot er iets anders gekozen wordt of een nieuwe kaart komt
unsafe extern "C" fn s_open(fout: u32, h: u32) {
    if fout != 0 { return s_einde(fout); }
    H = h; if kn!(stap) & 1 == 0 { wegschrijven(s_klaar, h, NB as u32, addr_of!(BUF) as usize); } else { inlezen(s_klaar, h, NB as u32, addr_of!(BUF) as usize); }
}
unsafe extern "C" fn s_klaar(fout: u32, n: u32) {
    let goed = fout == 0 && (kn!(stap) & 1 == 0 || (keuring(n) == kn!(mislukt) && r32(buf() + 8) == kn!(nummer)));
    kn!(fout = if goed { 0 } else if fout != 0 { fout } else { 99 });
    if fout != 0 { afbreken(s_dicht, H) } else { sluiten(s_dicht, H) }
}
unsafe extern "C" fn s_dicht(fout: u32, _: u32) {
    if fout != 0 || kn!(fout) != 0 { return s_einde(if fout != 0 { fout } else { kn!(fout) }); }
    let s = kn!(stap); if s & 1 != 0 { if (s & 2 == 0) != (s & 4 != 0) { kn!(op2 = kn!(mislukt)); } else { kn!(op1 = kn!(mislukt)); } if s & 2 != 0 { return s_einde(0); } }
    kn!(stap = s + 1); schrijf();
}
