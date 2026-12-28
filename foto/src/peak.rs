//! Rode peaking op het scherm en in de elektronische zoeker.
//! De beeldchip kan enkel de helderheid van randen verhogen (wit). Daarom zoeken wij de randen zelf in het livebeeld (YCbCr 4:2:2, ring vanaf 0x2420000) en zetten ze rood,
//! in een beeld dat af is en nog niet getoond wordt. Pas als het klaar is, krijgt het scherm het. Lukt dat niet op tijd, dan toont het scherm het gewone beeld: het hangt nooit van ons af.
//! Bij veel licht komen er 60 beelden per seconde. Randen zoeken in een heel beeld duurt daar te lang voor, rood zetten niet. Daarom: per beeld in enkele banden (16 celrijen) opnieuw
//! zoeken, en dan alle rode cellen die we kennen erin zetten. Elk beeld is dus helemaal rood; een rand die beweegt, volgt binnen een paar beelden.
//!   toon   elke schermpuls (onderbreking, kern 0): kiest welk beeld getoond wordt; hier wordt niet gerekend
//!   na     direct daarna, in taak 40 en enkel in de toestand livebeeld: geeft het nieuwste beeld aan kern 1
//!   werk   kern 1, vaste uitvoertaak, prioriteit 0xe: alles van de firmware gaat voor
//! De witte rand van de beeldchip blijft uit zolang `rood` 1 is (ef/src/hooks-peak.s). Half indrukken, een foto, terugkijken, een open menu, HDMI: toon laat alles door en werk stopt binnen een rij. Alles gedeeld staat in PK en gaat langs het venster zonder cache.
use crate::{dsb, r32, w32, ONG};
use crate::plaatsen::{PEAK, PEAK_EINDE};
use core::ptr::{addr_of, addr_of_mut};
macro_rules! pk { ($v:ident) => { r32(addr_of!((*PK).$v) as usize | ONG) }; ($v:ident = $x:expr) => { w32(addr_of_mut!((*PK).$v) as usize | ONG, $x) }; }
#[repr(C, align(64))]
pub struct Pk {
    pub rood: u32,           // +00 0 of 1: wij nemen het over, de witte rand van de beeldchip blijft uit
    pub laat: u32,           // +04 opdrachten ingehaald door nieuwere beelden, sinds de laatste telling (schrijft kern 1)
    pub aan: u32,            // +08 deze schermpuls mag het
    pub nieuw: u32,          // +0c nieuwste beeld volgens de firmware
    pub nr: u32,             // +10 telt nieuwe beelden
    pub af: u32,             // +14 beeld dat klaar is, 0 = geen
    pub af_nr: u32,          // +18
    pub af_oud: u32,         // +1c schermpulsen sinds het klaar is
    pub bezig: u32,          // +20
    pub job: u32,            // +24 beeld waaraan gewerkt wordt
    pub job_nr: u32,         // +28
    pub breed: u32,          // +2c bytes
    pub regel: u32,          // +30 bytes per regel
    pub rijen: u32,          // +34 celrijen
    pub laag: u32,           // +38 ondergrens van de drempel
    pub veel: u32,           // +3c zoveel rode cellen is te veel
    pub t: u32,              // +40 drempel
    pub uit: u32,            // +44 1 = te traag: voorlopig opgegeven, wit; een nieuwe kans na half indrukken, weergave of een andere zoeker
    pub mis: u32,            // +48 beelden te laat, sinds de laatste telling
    pub cellen: u32,         // +4c rode cellen in de laatste volle ronde
    pub keren: u32,          // +50 afgewerkte beelden
    pub gemist: u32,         // +54 beelden die het gewone beeld bleven
    pub vol: u32,            // +58 geen uitvoertaak vrij
    pub gestopt: u32,        // +5c onderweg opgehouden
    pub tel: u32,            // +60 begin van de lopende telling van mis
    pub puls: u32,           // +64 telt schermpulsen
    pub job_puls: u32,       // +68
    pub stuk: u32,           // +6c zoveel banden per beeld; past zich aan zodat een beeld voor de volgende schermpuls klaar is
    pub goed: u32,           // +70 beelden op tijd, sinds de laatste wijziging van stuk
    pub band: u32,           // +74 volgende band
    pub som: u32,            // +78 rode cellen in de lopende ronde
    pub vers: u32,           // +7c 1 = de kaart met bits is van een vorig livebeeld: eerst leegmaken
    pub vorm: u32,           // +80 maat waarvoor de kaart met bits geldt
    pub ronden: u32,         // +84 volle ronden over het beeld
    pub ring: u32,           // +88 plaatsen in de ring, zoals gezien in dit livebeeld
    pub slecht: u32,         // +8c tellingen na elkaar met te veel late beelden
}
/// Achter de kaart met bits, buiten STIJL.BIN: zo blijven de gegevens van dat bestand in het geheugen zoals op de kaart (proef opstart). Enkel langs het venster zonder cache.
const PK: *mut Pk = (PEAK + 0x5080) as *mut Pk;
const _: () = assert!(BITS + 64 * RIJEN as usize <= PEAK + 0x5080 && PEAK + 0x5080 + core::mem::size_of::<Pk>() <= PEAK_EINDE);
/// Een keer per start, voor het vaste deel ons kent (ef/src/menu.rs): in dit geheugen staat na het aanzetten zomaar iets.
pub unsafe extern "C" fn begin() { let mut i = 0; while i < core::mem::size_of::<Pk>() { w32(PK as usize + ONG + i, 0); i += 4; } pk!(t = 40); pk!(stuk = 4); pk!(vers = 1); dsb(); }
/// Adres voor de tabel KOP (het vaste deel schrijft er de vlag van de firmware in).
pub const fn plaats() -> *mut Pk { PK }

const RING: u32 = 0x0242_0000; const PLAATS: u32 = 0xe_a600; const N: u32 = 8;
const LAAG: usize = 0xa4_3f8c;                                          // instellingen van de videolaag (kopie van de firmware): +0 bit 0 aan, +0x18 laatste punt (x << 16 | y)
const BUF: usize = PEAK + 0x400;                                        // einde van de regelbuffer (0xdf0000-0xdf0400), enkel kern 1
const BITS: usize = PEAK + 0x400;                                       // kaart met rode cellen, 64 bytes per celrij, hoogstens 304 rijen. Enkel kern 1
const RIJEN: u32 = 304; const BAND: u32 = 16;
const TOESTAND: usize = 0x13f_22c0;                                     // taak 40: 4 = livebeeld; half indrukken 7 en 8, optische zoeker 1
const WENS: usize = 0x13a_0a18;                                        // de firmware wil peaking: scherpstellen op M en MF ASSIST op peaking; half ingedrukt zet ze dit zelf op 0
extern "C" { fn pk_rij(rij: usize, buf: usize, t: u32, bits: usize) -> u32; fn pk_vul(rij: usize, buf: usize); fn pk_stempel(beeld: usize, bits: usize, regel: u32, rijen: u32, woorden: u32); }

unsafe fn mag(scherm: u32) -> bool {
    scherm == 1 && r32(TOESTAND) == 4 && r32(LAAG) & 1 != 0 && r32(WENS) != 0 && pk!(rood) != 0 && r32(0x9d_16b8) == 0 && r32(0xfff8_9014) & 4 != 0
}
/// Ligt dit beeld in de ring? Dan ook het vrije stuk erachter: de loep kan een stuk uit een groter beeld tonen.
fn in_ring(a: u32) -> u32 { let mut b = RING; let mut i = 0; while i < N { if a >= b && a < b + PLAATS { return b + PLAATS - a } b += PLAATS; i += 1; } 0 }

/// Maat van het getoonde beeld als wij het aankunnen: (beeldpunten breed, bytes per regel, regels). Zo niet, dan blijft alles van 3.82, ook haar witte peaking.
unsafe fn maat(beeld: u32) -> Option<(u32, u32, u32)> {
    let (v, regel) = (r32(LAAG + 0x18), 2 * (r32(REGEL) & 0xffff)); let (w, h) = (((v >> 16) + 1) & !15, (v & 0xffff) + 1);
    if w < 64 || w > 1024 || 2 * w > regel || regel > 4096 || regel & 3 != 0 || h < 32 || h > 2 * RIJEN || h * regel > in_ring(beeld & 0x0fff_ffff) { return None }
    Some((w, regel, h))
}

pub unsafe extern "C" fn toon(scherm: u32, beeld: u32) -> u32 {
    if r32(WENS) == 0 && pk!(aan) == 0 && pk!(vers) != 0 && pk!(uit) == 0 { return beeld }          // geen peaking gevraagd en alles staat stil: zo weinig mogelijk tijd in de onderbreking
    let rood = (r32(crate::V_WIT) == 0 && scherm == 1 && pk!(uit) == 0 && r32(TOESTAND) < 10 && maat(beeld).is_some()) as u32;          // 10 en hoger = film: daar blijft het wit van 3.82
    if rood != pk!(rood) {                                              // van kleur gewisseld: de firmware de randversterking opnieuw laten instellen, zoals FUN_010c5b9c het doet
        pk!(rood = rood); if r32(0x139_ff78) == 1 { let v = 0x13a_0a2c as *mut u8; v.write_volatile(v.read_volatile() | 0x14); }
    }
    pk!(puls = pk!(puls).wrapping_add(1)); if r32(TOESTAND) != 4 { pk!(uit = 0); pk!(slecht = 0); }
    if !mag(scherm) { pk!(aan = 0); pk!(vers = 1); pk!(ring = 0); pk!(af = 0); pk!(nieuw = 0); return beeld }
    if beeld != pk!(nieuw) { pk!(nieuw = beeld); pk!(nr = pk!(nr).wrapping_add(1)); let mut i = 1; while (beeld & 0x0fff_ffff) >= RING + i * PLAATS { i += 1; } if i > pk!(ring) { pk!(ring = i); } }
    pk!(aan = 1);
    let af = pk!(af); if af == 0 { return beeld }
    let oud = pk!(af_oud) + 1; pk!(af_oud = oud);
    // te oud: de camera kan deze plaats van de ring weer vullen terwijl het scherm ze nog leest. Dan op tijd terug naar het gewone beeld
    if pk!(nr).wrapping_sub(pk!(af_nr)) >= achter() || oud > 15 { pk!(af = 0); pk!(gemist = pk!(gemist) + 1); pk!(mis = pk!(mis) + 1); return beeld }
    af
}

pub unsafe extern "C" fn na(_: u32, _: u32) -> u32 {
    let (b, nr) = (pk!(nieuw), pk!(nr));
    if pk!(aan) == 0 || pk!(bezig) != 0 || b == 0 || nr == pk!(job_nr) { return 0 }
    let Some((w, regel, h)) = maat(b) else { return 0 };
    // drie keer na elkaar te vaak te laat (meer dan 16 keer op 64 beelden), ook met een enkele band per beeld: voorlopig opgeven
    if nr.wrapping_sub(pk!(tel)) >= 64 { let s = if pk!(mis) + pk!(laat) > 16 && pk!(stuk) == 1 { pk!(slecht) + 1 } else { 0 }; pk!(slecht = s); if s >= 3 { pk!(uit = 1); } pk!(mis = 0); pk!(laat = 0); pk!(tel = nr); }
    let hoog = r32(0x13a_0a1c) != 0; let cellen = w * h / 4;
    pk!(laag = if hoog { 24 } else { 40 }); pk!(veel = if hoog { cellen / 20 } else { cellen / 50 });
    pk!(job = b); pk!(job_nr = nr); pk!(breed = 2 * w); pk!(regel = regel); pk!(rijen = h / 2); pk!(job_puls = pk!(puls)); pk!(bezig = 1); dsb();
    if !crate::kern1::uitvoeren(1, 0xe, werk) { pk!(vol = pk!(vol) + 1); pk!(bezig = 0); }
    0
}
/// Vanaf hoeveel nieuwere beelden een beeld te oud is. Een gekozen adres geldt pas bij de volgende schermpuls (0x88b398) en wordt dan een puls lang gelezen; bij 60 beelden per seconde
/// zijn er tegen dan twee bij. De ring heeft 4 plaatsen, bij veel licht 5: 4 plaatsen = hoogstens 1 beeld oud, 5 = hoogstens 2.
unsafe fn achter() -> u32 { if pk!(ring) >= 5 { 3 } else { 2 } }
const REGEL: usize = 0x13a_1880;                                       // beeldpunten per regel van het getoonde beeld (FUN_010ce860)

unsafe extern "C" fn werk(_: u32, _: u32) -> u32 {
    if beeld() { pk!(keren = pk!(keren) + 1); } else { pk!(gestopt = pk!(gestopt) + 1); }
    dsb(); pk!(bezig = 0); dsb(); 0
}
/// Een beeld: enkele banden opnieuw bekijken (voor er iets rood in staat), dan alles rood zetten en vrijgeven. Onwaar = opgehouden.
unsafe fn beeld() -> bool {
    let (b, nr, breed, regel, rijen, puls) = (pk!(job), pk!(job_nr), pk!(breed), pk!(regel), pk!(rijen), pk!(job_puls));
    let banden = (rijen + BAND - 1) / BAND; let buf = BUF - breed as usize / 2; let vorm = breed << 16 | rijen;
    if pk!(vers) != 0 || pk!(vorm) != vorm {
        pk!(vers = 0); pk!(vorm = vorm); pk!(band = 0); pk!(som = 0);
        let mut i = 0; while i < 64 * rijen as usize { w32(BITS + i, 0); i += 4; }
    }
    let (mut band, stuk) = (pk!(band), pk!(stuk)); let mut k = 0;
    while k < stuk && k < banden {
        let mut r = band * BAND; let eind = if r + BAND < rijen { r + BAND } else { rijen }; let t4 = pk!(t) * 0x0101_0101; let mut n = 0;
        // de rij voor de band moet in de buffer staan; sluit de band aan op de vorige, dan staat ze er al. De allereerste rij heeft geen rij erboven
        if k == 0 || r == 0 { pk_vul((b + 2 * (if r == 0 { 0 } else { r - 1 }) * regel) as usize, buf); } if r == 0 { r = 1; }
        while r < eind {
            if pk!(aan) == 0 || r32(0xfff8_9014) & 4 == 0 { return false }
            n += pk_rij((b + 2 * r * regel) as usize, buf, t4, BITS + 64 * r as usize); r += 1;
        }
        band += 1; k += 1; pk!(som = pk!(som) + n);
        if band == banden {
            band = 0; let n = pk!(som); pk!(som = 0); pk!(cellen = n); pk!(ronden = pk!(ronden) + 1); let (veel, laag, t) = (pk!(veel), pk!(laag), pk!(t));
            pk!(t = if n > veel { if t < 160 { t + 1 + t / 16 } else { t } } else if t > laag && n < veel - veel / 4 { t - 1 - (t - laag) / 8 } else if t < laag { laag } else { t });
        }
        if pk!(puls) != puls { break }
    }
    pk!(band = band);
    if pk!(nr).wrapping_sub(nr) >= achter() { pk!(laat = pk!(laat) + 1); pk!(stuk = 1); return false }
    pk_stempel(b as usize, BITS, regel, rijen, (breed / 4 + 31) / 32); dsb();
    // op tijd klaar: na 2 beelden een band meer; te laat: een kwart en een band minder
    if pk!(puls) != puls { pk!(goed = 0); pk!(stuk = if stuk > 2 { stuk - 1 - stuk / 4 } else { 1 }); }
    else if stuk < banden { let g = pk!(goed) + 1; if g >= 2 { pk!(goed = 0); pk!(stuk = stuk + 1); } else { pk!(goed = g); } }
    pk!(af = 0); pk!(af_nr = nr); pk!(af_oud = 0); dsb(); if pk!(aan) != 0 { pk!(af = b); }
    true
}
