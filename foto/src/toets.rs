//! Toetsen tijdens het rekenen. Haak op de toetsenpost FUN_00859a74(code, waarde), waar elke toets en de oogsensor langs komen, soms in een interrupt.
//! - PLAY indrukken doet niets zolang er een foto met effect in behandeling is.
//! - Oogsensor (0x2c, weg = 0xac), VIEW MODE (0x25) en de hendel EVF/OVF (0x27, 0x1b) wachten tot het rekenen klaar is. De foto gaat dan eerst verder; een
//!   uitvoertaak van de firmware (geven) stuurt daarna het EINDRESULTAAT: drie keer VIEW MODE of twee keer de hendel is niets, van het oog telt enkel de laatste stand.
//! - Bewoog het oog tijdens het terugkijkbeeld, dan negeert de firmware dat eerst en zet ze het scherm daarna zelf gelijk (FUN_00f0abe0, niet langs de toetsenpost).
//!   Valt dat in het rekenen, dan houden we ook dat tegen en vragen we het haar erna opnieuw.
//! - Een toets loslaten gaat altijd meteen door.
use crate::{los, nu, sinds, slaap, slot, sm, r32, w32, ONG};
use core::ptr::addr_of;
extern "C" { fn post(code: u32, waarde: u32) -> u32; }
const PLAY: u32 = 0x1e; const OOG: u32 = 0x2c; const VIEW: u32 = 0x25; const HENDEL: u32 = 0x27; pub const MAX: usize = 32;
/// Zo lang na de laatste afdruk of bewerking geldt "in behandeling" nog: gaat een foto ooit verloren, dan komt PLAY vanzelf terug.
const HOOGSTENS: u32 = 60_000;
/// De firmware negeert een druk op VIEW MODE binnen 0,4 s na de vorige (b1/v1.py); het rekenen begint ook pas als een wissel zo oud is.
pub const RUST: u32 = 500;
unsafe fn vak(i: u32) -> usize { (addr_of!(crate::SAMEN.rij) as usize | ONG) + 12 * (i as usize % MAX) }
unsafe fn soort(i: u32) -> u32 { r32(vak(i)) & 0xff7f }
unsafe fn weg(k: u32) { let n = sm!(n); let mut i = k + 1; while i < n { let mut j = 0; while j < 12 { w32(vak(i - 1) + j, r32(vak(i) + j)); j += 4; } i += 1; } sm!(n => n - 1); }

/// Geeft 1 als de toets niet doorgestuurd mag worden.
pub unsafe extern "C" fn toets(code: u32, waarde: u32) -> u32 {
    let k = code & 0xffff;
    if k == PLAY {
        if sm!(wachtend) | sm!(bezig) == 0 && !iets() { return 0 }
        if sinds(sm!(laatst)) > HOOGSTENS && sm!(bezig) == 0 { sm!(wachtend => 0); sm!(lopend => 0); sm!(n => 0); sm!(oog => 0); sm!(vlucht => 0); return 0 }
        sm!(play_weg => sm!(play_weg) + 1); return 1;
    }
    let b = k & !0x80; if !matches!(b, 0x1b | VIEW | HENDEL | OOG) { return 0 }
    let s = slot(); let n = sm!(n); let mut dicht = 1;
    if sm!(bezig) == 0 && !iets() { sm!(scherm_t => nu()); dicht = 0; }
    else if b != OOG && k != b {                                        // loslaten: meteen door, en onthouden voor als het indrukken zelf nog wacht
        let mut i = n; while i > 0 { i -= 1; if soort(i) == b { w32(vak(i) + 8, 1); break } }
        dicht = 0;
    }
    else { sm!(uitgesteld => sm!(uitgesteld) + 1); erbij(b, code, waarde); }
    los(s); dicht
}
/// Begin van FUN_00f0abe0, in hoofdtaak 1 bij elk schermbericht: 1 = nu niet, straks opnieuw. Ligt er nog iets en is er niemand mee bezig, dan begint dat hier weer.
pub unsafe extern "C" fn oog(_: u32, _: u32) -> u32 { let s = slot(); let nee = sm!(bezig); if nee != 0 { sm!(oog => 1); } los(s); if nee == 0 && iets() && !starten() { sm!(geven => 0); } nee }
/// Achteraan in de rij, meteen ingekort. VIEW MODE gaat rond (3 standen) en het oog kiest er enkel bij: hun volgorde maakt niet uit. De hendel werkt alleen als de
/// zoeker aanstaat, dus over de hendel heen wordt niets samengenomen. Gemeten op de firmware: b1/sw.py. Slot moet genomen zijn.
unsafe fn erbij(b: u32, code: u32, waarde: u32) {
    let n = sm!(n);
    if b == HENDEL && n > 0 && soort(n - 1) == HENDEL { return weg(n - 1) }
    if b == VIEW || b == OOG {
        let (mut i, mut ander) = (n, None);
        while i > 0 && matches!(soort(i - 1), VIEW | OOG) { i -= 1;
            if soort(i) == b { if b == OOG { w32(vak(i), code); w32(vak(i) + 4, waarde); return }
                if let Some(a) = ander { weg(a); return weg(i) } ander = Some(i); } }
    }
    if n as usize == MAX { return sm!(vol => sm!(vol) + 1) }            // kan enkel na 32 keer om en om VIEW MODE en hendel; nooit wisselen tijdens het rekenen
    w32(vak(n), code); w32(vak(n) + 4, waarde); w32(vak(n) + 8, 0); sm!(n => n + 1);
}
/// Neemt de firmware een schermwissel nu aan? Gemeten (b1/wa.py): niet zolang de ontspanknop half ingedrukt is (1), en niet van het afdrukken tot het terugkijkbeeld
/// weg is (2; vlag 0x9d055c, gezet en gewist door de firmware zelf). Een wissel die daar aankomt, is voorgoed weg; dus even wachten.
unsafe fn dicht() -> u32 {
    let mut a = 0x85_b834; while a < 0x85_bec4 { if r32(a) == 7 { if r32(a + 0x14) >> 8 & 0xff == 1 { return 1 } break } a += 0x1c; }           // toetsentabel, rij van de halve druk: +0x15 = ingedrukt
    if r32(0x9d_055c) != 0 { 2 } else { 0 }
}
/// Daarna wordt er niet meer op gewacht: bij (1) blijft de rij staan tot het volgende schermbericht, zodat we geen uitvoertaak bezet houden; bij (2) proberen we het toch.
const GEDULD: u32 = 20_000;
/// Stand van VIEW MODE (bits 5 en 6: 2 oogsensor, 1 zoeker, 0 lcd) en van de hendel (bit 7: 1 elektronisch). De hendel doet enkel iets als de zoeker aanstaat (0x9cb4ac).
unsafe fn stand(b: u32) -> u32 { r32(0x9c_9718) & if b == VIEW { 0x60 } else { 0x80 } }
unsafe fn wijzigt(b: u32) -> bool { r32(0x9c_f4b0) == 3 && (b == VIEW || (b == HENDEL && r32(0x9c_b4ac) != 0)) }

/// Einde van het rekenen: bezig = 0, en iemand laten teruggeven wat wachtte. De foto wacht daar niet op.
pub unsafe fn vrijgeven() {
    let s = slot(); sm!(bezig => 0); los(s); let mut i = 0;
    while !starten() { sm!(geven => 0); i += 1; if i > 20 { return sm!(zelf => sm!(zelf) + 1) } slaap(10); }                             // de firmware heeft beide taken zelf nodig: kort proberen, anders begint het bij het volgende schermbericht (oog)
}
unsafe fn iets() -> bool { sm!(n) | sm!(oog) | sm!(vlucht) != 0 }
/// Onwaar = er is iets te doen, maar geen uitvoertaak vrij (geven = 1 blijft dan voor de aanroeper staan).
unsafe fn starten() -> bool {
    let s = slot(); let doen = iets() && sm!(geven) == 0 && sm!(bezig) == 0; if doen { sm!(geven => 1); } los(s);
    !doen || crate::kern1::uitvoeren(0, 9, geven)
}
/// In een vaste uitvoertaak van kern 0. Begint er intussen een volgende foto te rekenen, dan stopt dit; na die foto gaat het verder.
unsafe extern "C" fn geven(_: u32, _: u32) -> u32 {
    let mut t0 = nu();
    loop {
        let s = slot(); if r32(0xfff8_9094) & 0x400 == 0 { sm!(n => 0); sm!(oog => 0); sm!(vlucht => 0); }      // de camera gaat uit: niets meer omschakelen
        if !iets() || sm!(bezig) != 0 { sm!(geven => 0); los(s); return 0 }
        let t = sm!(scherm_t); let d = if t == 0 { RUST } else { sinds(t) }; if d < RUST { los(s); slaap(RUST - d); continue }
        let v = sm!(vlucht);
        if v != 0 {                                                      // de vorige druk: aangenomen? Tijdens een lopende wissel negeert de firmware er een, hoe lang die duurt hangt van de drukte af
            if !wijzigt(v) || stand(v) != sm!(oud) || sm!(keer) >= 4 { sm!(vlucht => 0); los(s); continue }
            if d < 800 { los(s); slaap(50); continue }
        }
        let w = dicht(); if w != 0 && sinds(t0) < GEDULD { los(s); slaap(50); continue }
        if w == 1 { sm!(geven => 0); los(s); return 0 }
        t0 = nu(); sm!(scherm_t => t0);
        if v != 0 { sm!(keer => sm!(keer) + 1); sm!(oud => stand(v)); los(s); post(v, 0); post(v | 0x80, 0); continue }
        if sm!(oog) != 0 { sm!(oog => 0); los(s); let f: unsafe extern "C" fn(u32) -> u32 = crate::fw(0xf0_abe0); f(1); continue }
        let (code, waarde, ook_los) = (r32(vak(0)), r32(vak(0) + 4), r32(vak(0) + 8)); weg(0);
        let b = code & 0xffff; if ook_los != 0 && wijzigt(b) { sm!(oud => stand(b)); sm!(keer => 1); sm!(vlucht => b); }
        los(s); post(code, waarde); if ook_los != 0 && b & 0xff7f != OOG { post(code | 0x80, waarde); }
    }
}
