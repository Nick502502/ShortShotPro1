//! Halation en korrel op een GEWONE enkele foto, meteen bij de opname. X-Pro 1, firmware 3.82.
//! Dit blok staat achter de gegevens van de menustijl in STIJL.BIN (het vaste deel op de kaart zit vol) en wordt met datzelfde bestand gelezen en gekeurd.
//! Het vaste deel (ef/) roept het aan langs de tabel in KOP, en pas als STIJL.BIN goedgekeurd is. Ontbreekt het bestand, dan gebeurt er bij een foto niets.
//! Alles wat twee kernen of een interrupt aangaat, staat in SAMEN en gaat enkel langs het venster zonder cache (+0x40000000).
#![no_std]
#![no_main]
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};
#[macro_use] #[path = "../../gedeeld/klok.rs"] mod klok;
#[path = "../../ef/src/kern.rs"]
mod kern;
mod kern1;
#[path = "../../gedeeld/plaatsen.rs"] #[allow(dead_code)] mod plaatsen;
mod toets;
#[cfg(feature = "peak")] mod peak;
#[cfg(feature = "peak")] core::arch::global_asm!(include_str!("peak.s"), options(raw));
core::arch::global_asm!(include_str!("hooks.s"), options(raw));
#[cfg(feature = "snelkorrel")] core::arch::global_asm!(include_str!("../../ef/src/korrel.s"), options(raw));
extern "C" { fn kopie8(naar: *mut u32, van: *const u32, n: usize); }
pub unsafe fn kopie(naar: *mut u32, van: *const u32, n: usize) { kopie8(naar, van, n) }

pub const ONG: usize = 0x4000_0000;
pub unsafe fn r32(a: usize) -> u32 { read_volatile(a as *const u32) }
pub unsafe fn w32(a: usize, v: u32) { write_volatile(a as *mut u32, v) }
pub unsafe fn fw<T: Copy>(a: usize) -> T { core::mem::transmute_copy(&a) }
pub unsafe fn dsb() { core::arch::asm!("dsb", options(nostack)); }

/// Tabel voor het vaste deel. De plaatsen liggen vast (ef/src/main.rs en onze/foto.py gebruiken ze).
#[repr(C, align(64))]
pub struct Kop { magic: [u8; 4], versie: u32, kernen: u32, samen: *mut Samen, begin: unsafe extern "C" fn(usize, u32) -> u32, reken: unsafe extern "C" fn(usize, u32) -> u32,
    toets: unsafe extern "C" fn(u32, u32) -> u32, oog: unsafe extern "C" fn(u32, u32) -> u32, bestand: *mut Bestand, keuze: u32,
    #[cfg(feature = "peak")] pk_toon: unsafe extern "C" fn(u32, u32) -> u32, #[cfg(feature = "peak")] pk_na: unsafe extern "C" fn(u32, u32) -> u32, #[cfg(feature = "peak")] pk: *mut peak::Pk, #[cfg(feature = "peak")] pk_begin: unsafe extern "C" fn(),          // +28 +2c +30 +34:
    _vrij: [u32; VRIJ] }
#[cfg(not(feature = "peak"))] const VRIJ: usize = 6;
#[cfg(feature = "peak")] const VRIJ: usize = 2;
unsafe impl Sync for Kop {}
#[no_mangle]
#[link_section = ".mod_kop"]
pub static KOP: Kop = Kop { magic: *b"XP3F", versie: 1, kernen: 1, samen: addr_of_mut!(SAMEN), begin, reken, toets: toets::toets, oog: toets::oog, bestand: addr_of_mut!(BESTAND), keuze: 0, #[cfg(feature = "peak")] pk_toon: peak::toon, #[cfg(feature = "peak")] pk_na: peak::na, #[cfg(feature = "peak")] pk: peak::plaats(), #[cfg(feature = "peak")] pk_begin: peak::begin, _vrij: [0; VRIJ] };          // keuze (+0x24): adres van KEUZE in de receptencode, vult onze/foto.py in

#[repr(C, align(64))]
pub struct Samen {
    pub lopend: u32,         // +00 niet 0 = er is een foto met effect in behandeling; het vaste deel schrijft dan geen bestand
    pub wachtend: u32,       // +04 foto's met effect die afgedrukt zijn en nog niet uitgerekend
    pub bezig: u32,          // +08 er wordt gerekend: schermwissels worden uitgesteld
    pub laatst: u32,         // +0c tijd van de laatste afdruk of bewerking
    pub scherm_t: u32,       // +10 tijd van de laatste doorgelaten schermwissel
    pub n: u32,              // +14 uitgestelde schermwissels
    pub geven: u32,          // +18 een uitvoertaak is ze aan het teruggeven
    pub play_weg: u32,       // +1c tegengehouden PLAY
    pub uitgesteld: u32,     // +20
    pub vol: u32,            // +24 rij vol: wissel weggelaten
    pub zelf: u32,           // +28 geen uitvoertaak vrij na 0,2 s
    pub keren: u32,          // +2c uitgerekende foto's
    pub geweigerd: u32,      // +30 1 maat, adres of taak, 2 geen SIMD, 3 toch geen enkele foto
    pub gewacht: u32,        // +34 10 ms: gewacht op een schermwissel of een conversie
    pub oog: u32,            // +38 de firmware wilde het scherm gelijkzetten met de oogsensor terwijl er gerekend werd: straks
    pub vlucht: u32,         // +3c VIEW MODE of hendel is teruggegeven, nog niet gezien dat de firmware ze aannam
    pub oud: u32,            // +40 stand van ervoor
    pub keer: u32,           // +44 hoe vaak al gegeven
    pub rij: [[u32; 3]; toets::MAX], // +48 {code, waarde, 1 = losgelaten tijdens het wachten}
    pub k1: kern1::Kern1,
}
#[no_mangle]
pub static mut SAMEN: Samen = unsafe { core::mem::zeroed() };
#[macro_export]
macro_rules! sm { ($($v:tt).+) => { core::ptr::read_volatile((core::ptr::addr_of!($crate::SAMEN.$($v).+) as usize | $crate::ONG) as *const u32) };
    ($($v:tt).+ => $x:expr) => { core::ptr::write_volatile((core::ptr::addr_of!($crate::SAMEN.$($v).+) as usize | $crate::ONG) as *mut u32, $x) }; }

// ---------- diensten van de firmware ----------
pub unsafe fn nu() -> u32 { tikken!(t); t }
/// ms sinds t (stappen van 10 ms)
pub unsafe fn sinds(t: u32) -> u32 { sinds!(t) }
/// Taak laten slapen; in ms (gemeten in de emulator, b1/v2.py).
pub unsafe fn slaap(ms: u32) { let f: unsafe extern "C" fn(u32) -> i32 = fw(0x96_bf50); f(ms); }
unsafe fn prioriteit(taak: u32, p: u32) { let f: unsafe extern "C" fn(u32, u32) -> i32 = fw(0x96_c120); f(taak, p); }
/// Slot van de firmware: geldt voor beide kernen en voor interrupts.
pub unsafe fn slot() -> u32 { let f: unsafe extern "C" fn() -> u32 = fw(0x96_9c24); f() }
pub unsafe fn los(s: u32) { let f: unsafe extern "C" fn(u32) = fw(0x96_9d00); f(s); }
/// Hele datacache van DEZE kern wegschrijven en leegmaken (FUN_01098a7c van de firmware doet hetzelfde). Zo kan geen oude regel van beeld of werkblok later nog
/// over ons werk heen geschreven worden, en lezen we nergens iets ouds.
pub unsafe fn cache_leeg() { let f: unsafe extern "C" fn(u32, u32) = fw(0x4_2b04); f(0, 0); dsb(); }
unsafe fn simd() -> bool { let v: u32; core::arch::asm!("mrc p15, 0, {0}, c0, c2, 3", out(reg) v, options(nomem, nostack)); v >> 4 & 15 >= 3 }

// ---------- vast deel (ef/, 0xd000) ----------
use plaatsen::EFFECTEN as VAST;
const V_HALATION: usize = VAST + plaatsen::EF_HALATION; const V_KORREL: usize = VAST + plaatsen::EF_KORREL; const V_MS: usize = VAST + plaatsen::EF_MS; const V_RIJEN: usize = VAST + plaatsen::EF_RIJEN;
const V_KEREN: usize = VAST + plaatsen::EF_KEREN; const V_GEWEIGERD: usize = VAST + plaatsen::EF_GEWEIGERD;
const V_KLOK: usize = VAST + plaatsen::EF_KLOK; const V_BEZIG: usize = VAST + plaatsen::EF_BEZIG; const V_GESTOPT: usize = VAST + plaatsen::EF_GESTOPT; const V_FOTO: usize = VAST + plaatsen::EF_FOTO;
#[cfg(feature = "peak")] const V_WIT: usize = VAST + plaatsen::EF_WIT;

/// Welke Halation en Grain krijgt de foto die NU afgedrukt wordt? Codes van de rekenkern: 0 uit, 1 zwak, 2 sterk.
/// De keuze op de pagina Extra; vraagt het gekozen recept zelf iets, dan gaat het recept voor. In het recept:
/// 0 = keep (dus Extra), 1 = weak, 2 = strong, 3 = off. Zonder gekozen recept (Off in de lijst) geldt altijd Extra.
unsafe fn keuze_voor_foto() -> (u32, u32) {
    let extra = (r32(V_HALATION), r32(V_KORREL));
    #[cfg(feature = "recept")] {
        let k = read_volatile(addr_of!(KOP.keuze)) as usize;               // KEUZE van de receptencode: +0 gekozen, +36 het recept zelf (crate/src/main.rs)
        let u8_ = |o: usize| read_volatile((k + o) as *const u8) as u32;
        if k != 0 && u8_(0) == 1 && u8_(36) == 0x52 { let een = |w: u32, e: u32| match w { 1 | 2 => w, 3 => 0, _ => e }; return (een(u8_(36 + 42), extra.0), een(u8_(36 + 44), extra.1)) }
    }
    extra
}

// Merkteken in de context van de foto. Dat woord (+0x15d8) leest geen enkele andere code; het gaat mee in de RAF en komt bij RAW CONVERSION terug (rec3b.md par. 5).
const MERK_PLAATS: usize = plaatsen::CTX_EFFECT;
const MERK: u32 = 0x4746_0100;                                      // "FG", versie 1; bits 0-1 halation, bits 4-5 korrel
/// Enkel een gewone enkele foto die een JPEG geeft; elke andere of onbekende stand niet. c = context, een kopie per foto.
/// +0x1478 = belichting: 0x1e P, 0x1f S, 0x20 A, 0x21 M (gelijk aan de EXIF van de foto, b1/w78.py; panorama 0x1d); +0x1470 = DRIVE, 0 = enkel; +0x1474 = dubbele belichting.
unsafe fn enkele(c: usize) -> bool { matches!(r32(c + 0x1478), 0x1e..=0x21) && r32(c + 0x1470) == 0 && r32(c + 0x1474) == 0 && matches!(r32(c + 0x15dc), 0 | 2) }

/// Eerste stap van een foto (lijst 0x2a, stap 0x48): keuze vastleggen, zodat een foto in de wachtrij niets merkt van een andere keuze of schakelaar.
unsafe extern "C" fn begin(p: usize, stap: u32) -> u32 {
    if r32(p + 4) != 0x2a || stap != 0x48 || r32(V_FOTO) != 1 { return 0 }
    let c = r32(p) as usize; if !enkele(c) { return 0 }
    let (h, k) = keuze_voor_foto(); if h > 2 || k > 2 { return 0 }
    w32(c + MERK_PLAATS, MERK | h | k << 4);
    if h | k != 0 { let s = slot(); sm!(wachtend => sm!(wachtend) + 1); sm!(lopend => 1); sm!(laatst => nu()); los(s); }
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Opdracht { pub adres: u32, pub regel: u32, pub w: u32, pub h: u32, pub hal: u32, pub kor: u32, pub grens: u32 }
pub const WERK0: usize = plaatsen::WERK; pub const N_WERK: usize = core::mem::size_of::<kern::Werk>();
pub const WERK1: usize = WERK0 + N_WERK; pub const STAART: usize = WERK1 + N_WERK; pub const STAPEL1: usize = plaatsen::WERK_STAPEL1; pub const N_STAPEL1: usize = plaatsen::WERK_EINDE - STAPEL1;
const _: () = assert!(STAART + core::mem::size_of::<kern::Staart>() <= STAPEL1);
pub unsafe fn werk(a: usize, t: &Opdracht) -> (&'static mut kern::Werk, bool) { let e = &mut *(a as *mut kern::Werk); e.w = t.w; e.h = t.h; e.halation = t.hal; e.korrel = t.kor; e.zaad = 1; let g = e.begin(); (e, g) }

/// Om de 150 ms een keer 5 ms slapen. Onder prioriteit 0xe draait op 3.82 enkel de lege taak (gemeten), maar een taak die zichzelf tijdelijk even laag zet, moet ook vooruit.
pub struct Adem(u32);
impl Adem { pub unsafe fn nieuw() -> Adem { Adem(nu()) } pub unsafe fn adem(&mut self) { if sinds(self.0) >= 150 { slaap(5); self.0 = nu(); } } }

/// Vlak voor stap 0x29 van lijst 0x34 (gewone opname) of 0x3a (RAW CONVERSION). p = parameterblok: [0] context, [1] lijst, [0xb] taak, [0xd] haar gewone prioriteit.
unsafe extern "C" fn reken(p: usize, _: u32) -> u32 {
    let c = r32(p) as usize;
    match r32(p + 4) { 0x34 => {} 0x3a => { conversie(p, c); return 0 } _ => return 0 }
    let m = r32(c + MERK_PLAATS); let (hal, kor) = (m & 3, m >> 4 & 3);
    if m & 0xffff_ffcc != MERK || hal | kor == 0 { return 0 }
    let s = slot(); sm!(bezig => 1); los(s);                            // vanaf hier wacht een schermwissel
    let mut n = 0;                                                      // een wissel die net begonnen is, krijgt eerst een halve seconde; een conversie mag af
    while n < 200 && (r32(V_BEZIG) != 0 || (sm!(scherm_t) != 0 && sinds(sm!(scherm_t)) < toets::RUST)) { slaap(10); n += 1; }
    sm!(gewacht => sm!(gewacht) + n);
    foto(p, c, hal, kor);
    let s = slot(); let w = sm!(wachtend); let w = if w > 0 { w - 1 } else { 0 }; sm!(wachtend => w); sm!(laatst => nu()); if w == 0 { sm!(lopend => 0); } los(s);
    toets::vrijgeven();                                                 // bezig = 0; uitgestelde schermwissels komen daarna, de foto wacht er niet op
    0
}
/// Beeld en taak nakijken: (opdracht, gewone prioriteit), of waarom het niet kan (1 maat, adres of taak, 2 geen SIMD).
unsafe fn opdracht(p: usize, c: usize, hal: u32, kor: u32, taak: u32) -> Result<(Opdracht, u32), u32> {
    // beschrijving van het beeld zoals FUN_01076624 ze leest: {?, adres, bytes, regellengte, 2 x breedte, hoogte}
    let r = c + 0x1198; let o = Opdracht { adres: r32(r + 4), regel: r32(r + 12), w: r32(r + 16) / 2, h: r32(r + 20), hal, kor, grens: 0 };
    let gewoon = r32(p + 0x34); let laag = o.adres & 0x0fff_ffff; let eind = laag as u64 + o.regel as u64 * o.h as u64;
    if o.adres >> 28 != 4 || o.adres & 7 != 0 || o.regel & 7 != 0 || o.w * 2 > o.regel || o.h > 4096 || laag < 0x0242_0000 || eind > 0x0fff_0000 || r32(p + 0x2c) != taak || gewoon == 0 || gewoon > 14 { return Err(1) }
    if !simd() { return Err(2) }
    Ok((o, gewoon))
}
/// RAW CONVERSION: zoals het vaste deel van V4.3 het zelf deed, met de keuze op de pagina Extra (het merkteken uit de RAF wordt nog niet gebruikt), op een kern.
unsafe fn conversie(p: usize, c: usize) {
    let (hal, kor) = (r32(V_HALATION), r32(V_KORREL)); if hal | kor == 0 { return }
    w32(V_RIJEN, 0); w32(V_MS, 0); w32(V_GESTOPT, 0); w32(V_GEWEIGERD, 0);
    if r32(V_BEZIG) != 0 { return w32(V_GEWEIGERD, 3) }
    let (o, gewoon) = match opdracht(p, c, hal, kor, 0xc) { Ok(x) => x, Err(e) => return w32(V_GEWEIGERD, e) };
    let (e, goed) = werk(WERK0, &o); if !goed { return w32(V_GEWEIGERD, 1) }
    w32(V_BEZIG, 1); w32(V_KLOK, r32(0xfff8_8000)); prioriteit(0xc, 0xe); let t = nu(); cache_leeg();
    // Schakelaar uit (P2.10 = 0): ophouden. De camera wacht met uitgaan tot deze lijst klaar is en bewaart de foto toch niet.
    let (n, _) = kern::stuk(e, None, o.adres as *mut u32, o.regel as usize / 4, 0, o.h as usize, 0, kopie, &mut |_| { let uit = r32(0xfff8_9094) & 0x400 == 0; if uit { w32(V_GESTOPT, 1); } uit });
    dsb(); let d = sinds(t); prioriteit(0xc, gewoon);
    w32(V_MS, d); w32(V_RIJEN, n as u32); w32(V_KEREN, r32(V_KEREN) + 1); regel(1, &o, d, d, 0, if n == o.h as usize { 0 } else { 0x80 }); w32(V_BEZIG, 0);
}
unsafe fn foto(p: usize, c: usize, hal: u32, kor: u32) {
    if !enkele(c) { return sm!(geweigerd => 3) }
    let (o, gewoon) = match opdracht(p, c, hal, kor, 0x10) { Ok(x) if r32(V_BEZIG) == 0 => x, Ok(_) => return sm!(geweigerd => 1), Err(e) => return sm!(geweigerd => e) }; let taak = 0x10;
    w32(V_BEZIG, 1); w32(V_GESTOPT, 0); let klok = r32(0xfff8_8000);
    prioriteit(taak, 0xe);                                              // alles wat de camera zelf wil doen gaat voor
    let t = nu(); cache_leeg();
    // De schakelaar (P2.10) telt hier niet: een begonnen foto wordt altijd helemaal afgerekend. De camera wacht zelf met slapen tot de foto bewaard is.
    let goed = kern1::beeld(&o);
    dsb(); let d = sinds(t); prioriteit(taak, gewoon);
    if goed { w32(V_KLOK, klok); w32(V_MS, d); w32(V_RIJEN, o.h); sm!(keren => sm!(keren) + 1); regel(0, &o, d, sm!(k1.ms0), sm!(k1.ms1), sm!(k1.uitkomst)); } else { sm!(geweigerd => 1); }
    w32(V_BEZIG, 0);
}

// ---------- meting in EFFECT.BIN: 32 bytes van het vaste deel, dan deze lijst ----------
pub const REGELS: usize = 15;
/// aantal = alle bewerkingen ooit in dit bestand; regel (aantal - 1) % 15 is de laatste. Regel: {nr u16, stand u8 (halation | korrel << 2 | soort << 6: 0 foto, 1 conversie),
/// uitkomst u8 (zie kern1.rs)}, {breedte u16, hoogte u16}, duur in ms u32, {ms kern 0 u16, ms kern 1 u16}.
#[repr(C, align(64))]
pub struct Bestand { vast: [u32; 8], magic: u32, aantal: u32, klok: u32, kernen: u32, regels: [[u32; 4]; REGELS] }
const _: () = assert!(core::mem::size_of::<Bestand>() == 320);          // geschreven: 32 + 16 + 240 = 288 bytes
#[no_mangle]
pub static mut BESTAND: Bestand = Bestand { vast: [0; 8], magic: 0x3147_4f4c, aantal: 0, klok: 0, kernen: 0, regels: [[0; 4]; REGELS] };
unsafe fn regel(soort: u32, o: &Opdracht, ms: u32, ms0: u32, ms1: u32, uitkomst: u32) {
    let b = addr_of!(BESTAND) as usize | ONG;
    if r32(b + 32) != 0x3147_4f4c { w32(b + 32, 0x3147_4f4c); w32(b + 36, 0); }      // vreemde inhoud van de kaart
    let n = r32(b + 36).wrapping_add(1); let a = b + 48 + 16 * (n.wrapping_sub(1) as usize % REGELS); let k = |v: u32| if v > 0xffff { 0xffff } else { v };
    w32(a, n & 0xffff | (o.hal | o.kor << 2 | soort << 6) << 16 | uitkomst << 24); w32(a + 4, o.w | o.h << 16); w32(a + 8, ms); w32(a + 12, k(ms0) | k(ms1) << 16);
    w32(b + 40, r32(V_KLOK)); w32(b + 44, KOP_KERNEN()); w32(b + 36, n);
}
#[allow(non_snake_case)]
pub unsafe fn KOP_KERNEN() -> u32 { read_volatile(addr_of!(KOP.kernen)) }

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }
