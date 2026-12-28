//! Haalt \SHOTPRO\STIJL.BIN (code + gegevens van de menustijl) van de SD-kaart en zet de stijl pas aan als het bestand helemaal klopt.
//! Niemand wacht op de kaart: lezen gebeurt met terugmeldingen in bestandstaak 0x15. Aanzetten gebeurt in de schermtaak, vlak voor het tekenen van een
//! hoofdscherm. Tot dan (of voor altijd, als het bestand ontbreekt of fout is) voert elke haak enkel de oude instructie uit: gewone stijl.
#![no_std]
#![no_main]
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
core::arch::global_asm!(include_str!(concat!(env!("GEN"), "/haken.s")), options(raw));
#[path = "../../../../gedeeld/pad.rs"] mod pad;
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }

const NIETS: u32 = 0; const BEZIG: u32 = 1; const KLAAR: u32 = 2; const ACTIEF: u32 = 3; const AF: u32 = 4;       // AF = afgekeurd
#[repr(C, align(64))]
pub struct Stand {
    magic: [u8; 4],
    stand: u32,       // +04 0 nog niets, 1 lezen, 2 goedgekeurd, 3 stijl actief, 4 afgekeurd of geen bestand (nieuwe poging bij een volgende kaart)
    uitkomst: u32,    // +08 0 nog niets, 1 goed, 2 geen bestand, 3 verkeerde lengte, 4 leesfout, 5 controlegetal fout, 6 stijl weigert (firmware onverwacht), 7 kaart niet klaar
    fout: u32,        // +0c laatste foutcode van de firmware
    pogingen: u32,    // +10
    som: u32,         // +14 berekend controlegetal
    // ingevuld door bouw.py; hoort bij precies een STIJL.BIN
    adres: u32,       // +18
    lengte: u32,      // +1c
    crc: u32,         // +20
    aan: u32,         // +24 ingang in STIJL.BIN
    handvat: u32,
    snel: u32,        // +2c (snelgeheugen) ingang snel_aan in STIJL.BIN, ingevuld door bouw.py
    snel_aan: u32,    // +30 1 = de vier sprongen staan: vanaf dan wordt STIJL.BIN niet meer opnieuw gelezen, want de firmware draait er code uit
    tab: u32,         // +34 (snelsom) adres van de tabel voor het controlegetal, ook voor de menustijl (code.rs)
    vrij2: [u32; 2],
}
#[no_mangle]
#[link_section = ".mod_stand"]
pub static mut STAND: Stand = Stand { magic: *b"XPST", stand: 0, uitkomst: 0, fout: 0, pogingen: 0, som: 0, adres: 0, lengte: 0, crc: 0, aan: 0, handvat: 0, snel: 0, snel_aan: 0, tab: 0, vrij2: [0; 2] };
macro_rules! st { ($v:ident) => { read_volatile(addr_of!(STAND.$v)) }; ($v:ident = $w:expr) => { write_volatile(addr_of_mut!(STAND.$v), $w) } }
macro_rules! fw { ($a:expr, $t:ty) => { core::mem::transmute::<usize, $t>($a) } }
const ONG: u32 = 0x4000_0000;                      // zelfde geheugen zonder cache
#[repr(C, align(64))] struct Blok([u32; 32]);
static mut MAAT: Blok = Blok([0; 32]);
static mut PAD: [u8; 24] = crate::pad::pad("STIJL.BIN");
extern "C" { static mut VEC: [u32; 0]; }

type Klaar = unsafe extern "C" fn(u32, u32);
unsafe fn sluit() { fw!(0x9623d0, unsafe extern "C" fn(Klaar, u32, u32, u32))(dicht, st!(handvat), 0, 0); }
/// Klaar met de kaart: laat hoofdtaak 1 een ronde maken, zodat de receptencode (die op ons wacht) meteen begint. Bericht 0x82b,0 stuurt de firmware
/// zelf ook vaak. Alleen als de receptencode (0x35000) meldt dat de firmware haar eigen eerste ronde deed (+0x14 = 2); vroeger verstoort het een gebruiksteller
/// en is het niet nodig: na die ronde kijkt de receptencode zelf.
unsafe fn wek() {
    if read_volatile(0x35000 as *const u32) != 0x5233_5058 || read_volatile(0x35014 as *const u32) != 2 { return; }      // 'XP3R'
    let b = [0x82bu32, 0, 0, 0]; fw!(0x96f7fc, unsafe extern "C" fn(*const u32))(b.as_ptr());
}
unsafe extern "C" fn dicht(_f: u32, _x: u32) { wek(); }
unsafe fn af(u: u32, fout: u32) { st!(uitkomst = u); st!(fout = fout); st!(stand = AF); }

/// In plaats van de aanroep van FUN_00965050 (kaart koppelen) in de bestandstaak: eerst koppelen, dan het lezen starten.
#[no_mangle]
unsafe extern "C" fn koppel(a: u32) {
    let doen = st!(stand) == NIETS || st!(stand) == AF;
    #[cfg(feature = "snelgeheugen")] let doen = doen && st!(snel_aan) == 0;
    if doen { st!(stand = BEZIG); }                                        // al voor het koppelen: de receptencode wacht dan zeker tot wij klaar zijn
    fw!(0x965050, unsafe extern "C" fn(u32))(a);
    if doen { beginnen(); }
}
/// Apart, zodat een proef het lezen ook op een ander moment kan laten beginnen (proef/volgorde.py).
#[no_mangle]
#[inline(never)]
unsafe extern "C" fn beginnen() {
    st!(pogingen = st!(pogingen) + 1);
    if fw!(0x962f60, unsafe extern "C" fn(u32) -> u32)(0) != 0 { af(7, 0); return wek(); }
    st!(stand = BEZIG);
    let p = addr_of_mut!(PAD) as *mut u8;
    write_volatile(p, fw!(0x964c8c, unsafe extern "C" fn() -> u8)());       // stationsletter van de gekoppelde kaart
    fw!(0x9629fc, unsafe extern "C" fn(Klaar, *mut u8, u32) -> u32)(open, p, 0);
}
unsafe extern "C" fn open(fout: u32, h: u32) {
    if fout != 0 { af(if fout == 6 { 2 } else { 4 }, fout); return wek(); }
    st!(handvat = h);
    let m = addr_of_mut!(MAAT) as u32; write_volatile((m + 0x34) as *mut u32, 0);
    fw!(0x96197c, unsafe extern "C" fn(u32, u32))(h, m);
    if read_volatile((m + 0x34) as *const u32) != st!(lengte) { af(3, 0); return sluit(); }
    cache(true);                                                          // geen oude regels die later over de gegevens heen geschreven worden
    fw!(0x962798, unsafe extern "C" fn(Klaar, u32, u32, u32))(gelezen, h, st!(lengte), st!(adres) | ONG);
}
unsafe extern "C" fn gelezen(fout: u32, n: u32) {
    if fout != 0 { af(4, fout); fw!(0x961ff0, unsafe extern "C" fn(Klaar, u32))(dicht, st!(handvat)); return; }
    if n != st!(lengte) { af(3, n); return sluit(); }
    cache(false);
    let c = crc(st!(adres), n); st!(som = c);
    if c != st!(crc) { af(5, 0); } else {
        #[cfg(feature = "snelgeheugen")] st!(snel_aan = fw!(st!(snel) as usize, unsafe extern "C" fn() -> u32)());          // goedgekeurd: Fujifilms vul- en kopieerroutines vervangen (enkel de sprongen; hier, lang na het starten van kern 1)
        st!(uitkomst = 1); st!(stand = KLAAR);
    }
    sluit();
}
/// Datacache van het bestemde gebied: wegschrijven en ongeldig maken (voor het lezen), of enkel ongeldig maken (erna, plus instructiecache).
unsafe fn cache(voor: bool) {
    let mut a = st!(adres); let e = a + st!(lengte);
    while a < e {
        if voor { core::arch::asm!("mcr p15, 0, {0}, c7, c14, 1", in(reg) a); } else { core::arch::asm!("mcr p15, 0, {0}, c7, c6, 1", in(reg) a); }
        a += 32;
    }
    core::arch::asm!("dsb");
    if !voor { core::arch::asm!("mcr p15, 0, {0}, c7, c5, 0", "dsb", "isb", in(reg) 0); }
}
static NIB: [u32; 16] = [0, 0x1db71064, 0x3b6e20c8, 0x26d930ac, 0x76dc4190, 0x6b6b51f4, 0x4db26158, 0x5005713c,
    0xedb88320, 0xf00f9344, 0xd6d6a3e8, 0xcb61b38c, 0x9b64c2b0, 0x86d3d2d4, 0xa00ae278, 0xbdbdf21c];
/// Met een tabel van 256 woorden, die we zelf een keer uitrekenen: vier opzoekingen per woord in plaats van acht, en bijna niets van te voren.
#[cfg(feature = "snelsom")] static mut TAB: [u32; 256] = [0; 256];
#[cfg(feature = "snelsom")] unsafe fn crc(a: u32, n: u32) -> u32 {
    let t = addr_of_mut!(TAB) as *mut u32; let nib = addr_of!(NIB) as *const u32;
    for i in 0..256u32 { let c = *nib.add((i & 15) as usize) ^ (i >> 4); write_volatile(t.add(i as usize), *nib.add((c & 15) as usize) ^ (c >> 4)); }
    st!(tab = t as u32);
    let mut c = !0u32; let mut p = a;
    while p < a + n {
        c ^= read_volatile(p as *const u32); p += 4;
        c = *t.add((c & 255) as usize) ^ (c >> 8); c = *t.add((c & 255) as usize) ^ (c >> 8); c = *t.add((c & 255) as usize) ^ (c >> 8); c = *t.add((c & 255) as usize) ^ (c >> 8);
    }
    !c
}
#[cfg(not(feature = "snelsom"))] unsafe fn crc(a: u32, n: u32) -> u32 {
    let mut c = !0u32; let mut p = a; let t = addr_of!(NIB) as *const u32;
    while p < a + n {
        c ^= read_volatile(p as *const u32); p += 4;
        for _ in 0..8 { c = *t.add((c & 15) as usize) ^ (c >> 4); }
    }
    !c
}
/// Heeft de camera haar lettertype al geladen (handvat van de fontengine, dat FUN_0148d258 ook nakijkt)? Zet je de stijl eerder aan, dan mislukt het wisselen van font en kent de camera
/// haar taal nog niet. Met een snelle kaart kan het bestand er voor het eerste scherm zijn; dan wachten we op het volgende. FONT_WACHT=0 = zoals V4.4.
#[cfg(feature = "fontwacht")] unsafe fn font_klaar() -> bool { read_volatile(0x136_dce0 as *const u32) != 0 }
#[cfg(not(feature = "fontwacht"))] #[inline(always)] unsafe fn font_klaar() -> bool { true }
/// In plaats van de aanroep van FUN_014267d8 (schermtaak verwerkt een gebeurtenis). 0x10xx = teken hoofdscherm xx.
#[no_mangle]
unsafe extern "C" fn gebeurtenis() {
    if st!(stand) == KLAAR && font_klaar() {
        let i = read_volatile(0x12af06a as *const u8) as usize & 1;
        if read_volatile((0x12aef50 + 12 * i) as *const u16) & 0x3c00 == 0x1000 {
            let ok = fw!(st!(aan) as usize, unsafe extern "C" fn(*mut u32) -> u32)(addr_of_mut!(VEC) as *mut u32);
            if ok != 0 { st!(stand = ACTIEF); } else { af(6, 0); }
        }
    }
    fw!(0x14267d8, unsafe extern "C" fn())();
}
