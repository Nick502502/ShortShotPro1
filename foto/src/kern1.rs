//! Het rekenen zelf, op een kern of verdeeld over twee. Kern 1 doet dan het onderste deel, via de uitvoerdienst die de firmware daar zelf voor heeft (FUN_00868d18):
//! semafoor 0x82, tabel 0x409c6f8c {postvak, soort, uitkomst, bezet, taak}, bericht 0x5a00. Die dienst wacht zonder grens op een vrije plaats; wij vragen ze
//! daarom zelf, zonder te wachten. Lukt het niet, of komt kern 1 niet terug, dan doet kern 0 die rijen: het beeld is altijd volledig.
use crate::{cache_leeg, dsb, kern, kopie, nu, r32, sinds, slaap, slot, los, sm, w32, werk, Adem, Opdracht, N_STAPEL1, ONG, STAART, STAPEL1, WERK0, WERK1};
use core::ptr::addr_of;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Kern1 {
    pub o: [u32; 7],         // +00 Opdracht
    pub gestart: u32, pub aanloop: u32, pub klaar: u32,                  // klaar: 1 af, 2 opgehouden voor rij `rij`
    pub intrek: u32,         // 1 = niet meer beginnen, of ophouden
    pub rij: u32, pub m: u32, pub ms0: u32, pub ms1: u32,
    pub uitkomst: u32,       // van deze foto: 0 een kern, 1 verdeeld, 2 kern 1 bezet, 3 niet gestart en ingetrokken, 4 opgehouden en afgewerkt, 5 niet teruggekomen
    pub af: u32,             // niet meer verdelen tot het uitzetten
    pub proef: u32,          // enkel voor proeven in de emulator: 1 kern 1 start niet, 2 hangt voor ze begint te schrijven, 3 hangt halverwege en luistert, 4 hangt en luistert niet
}
const TABEL: usize = 0x409c_6f8c; const SEMAFOOR: u32 = 0x81;             // 0x81 voor kern 0, 0x82 voor kern 1
const EINDE: u32 = 0x86_8ab8;                                           // eigen afsluiter van de firmware: maakt de plaats en de semafoor vrij
const GEDULD: u32 = 10_000;

/// Vrije uitvoertaak op deze kern, of None (dan is er niets genomen).
unsafe fn plaats(kern: u32) -> Option<usize> {
    let neem: unsafe extern "C" fn(u32, u32) -> i32 = crate::fw(0x96_b024); let geef: unsafe extern "C" fn(u32) -> i32 = crate::fw(0x96_af34);
    if neem(SEMAFOOR + kern, 0) != 0 { return None }
    let s = slot(); let mut i = 0; let mut g = None;
    while i < 5 { let a = TABEL + 0x14 * i; if r32(a + 4) == kern && r32(a + 12) == 0 { w32(a + 12, 1); g = Some(i); break } i += 1; }
    los(s); if g.is_none() { geef(SEMAFOOR + kern); }
    g
}
type Werkje = unsafe extern "C" fn(u32, u32) -> u32;
/// functie laten uitvoeren door een vaste taak van de firmware op die kern, zonder te wachten; onwaar = geen plaats vrij
pub unsafe fn uitvoeren(kern: u32, prio: u32, f: Werkje) -> bool { match plaats(kern) { Some(i) => sturen(i, prio, f), None => false } }
unsafe fn sturen(i: usize, prio: u32, f: Werkje) -> bool {
    let wie: unsafe extern "C" fn() -> u32 = crate::fw(0x96_a0cc); let stuur: unsafe extern "C" fn(u32, *const u32) -> i32 = crate::fw(0x96_ad14);
    let taak = wie(); let a = TABEL + 0x14 * i; w32(a + 16, taak); let vak = r32(a);
    let inhoud = [taak, prio, f as usize as u32, 0, 0, EINDE, i as u32];
    let bericht = [0x5a00 | (taak & 0xff) << 16 | vak << 24, 0x1c, inhoud.as_ptr() as u32];      // de firmware kopieert de inhoud in haar eigen bericht
    if stuur(vak, bericht.as_ptr()) == 0 { return true }
    let einde: unsafe extern "C" fn(u32) = crate::fw(EINDE as usize); einde(i as u32); false
}
extern "C" { fn op_stapel(f: unsafe extern "C" fn(u32), g: u32, top: usize); }
/// Draait op kern 1, in een van haar vaste uitvoertaken, op prioriteit 0xe (het livebeeld gaat voor). Eigen stapel: die van de taak is maar 4 KB.
unsafe extern "C" fn onder(_: u32, _: u32) -> u32 { op_stapel(onder2, 0, STAPEL1 + N_STAPEL1); 0 }
unsafe extern "C" fn onder2(_: u32) {
    cache_leeg();
    let t0 = nu(); if sm!(k1.proef) == 1 { while sm!(k1.intrek) == 0 { slaap(10); } }
    sm!(k1.gestart => 1); dsb(); if sm!(k1.intrek) != 0 { sm!(k1.klaar => 2); return dsb() }
    let mut o = Opdracht { adres: 0, regel: 0, w: 0, h: 0, hal: 0, kor: 0, grens: 0 }; let v = addr_of!(crate::SAMEN.k1.o) as usize | ONG;
    let mut i = 0; while i < 7 { *(&mut o as *mut Opdracht as *mut u32).add(i) = r32(v + 4 * i); i += 1; }
    let (p, r, s) = (o.adres as *mut u32, o.regel as usize / 4, o.grens as usize);
    let (e, _) = werk(WERK1, &o); let m = kern::aanloop(e, p, r, s, kopie);
    if sm!(k1.proef) == 2 { while sm!(k1.intrek) == 0 { slaap(10); } }
    if sm!(k1.intrek) != 0 { sm!(k1.klaar => 2); return dsb() }
    dsb(); sm!(k1.aanloop => 1);
    let mut a = Adem::nieuw(); let half = (s + o.h as usize) / 2 & !7;
    let (y, m) = kern::stuk(e, None, p, r, s, o.h as usize, m, kopie, &mut |y| {
        a.adem(); sm!(k1.rij => y as u32);
        if y == half && sm!(k1.proef) >= 3 { while sm!(k1.intrek) == 0 || sm!(k1.proef) == 4 { slaap(10); } }
        sm!(k1.intrek) != 0
    });
    cache_leeg(); sm!(k1.ms1 => sinds(t0)); sm!(k1.rij => y as u32); sm!(k1.m => m as u32); dsb(); sm!(k1.klaar => if y == o.h as usize { 1 } else { 2 }); dsb();
}

/// Het hele beeld. Onwaar = deze maat kan de rekenkern niet (dan is er niets gewijzigd).
pub unsafe fn beeld(o: &Opdracht) -> bool {
    let (e, goed) = werk(WERK0, o); if !goed { return false }
    let (p, r, h) = (o.adres as *mut u32, o.regel as usize / 4, o.h as usize); let t0 = nu(); let mut a = Adem::nieuw();
    sm!(k1.ms0 => 0); sm!(k1.ms1 => 0); sm!(k1.uitkomst => 0);
    let s = h / 2 & !15;
    let i = if crate::KOP_KERNEN() == 2 && sm!(k1.af) == 0 && s >= 256 && h - s >= 256 { let i = plaats(1); if i.is_none() { sm!(k1.uitkomst => 2); } i } else { None };
    let mut verdeeld = false;
    if let Some(i) = i {
        let sa = &mut *(STAART as *mut kern::Staart); kern::staart(e, sa, p, r, s, kopie);       // voor kern 1 daar begint te schrijven
        let v = addr_of!(crate::SAMEN.k1.o) as usize | ONG; let oo = Opdracht { grens: s as u32, ..*o }; let mut j = 0;
        while j < 7 { w32(v + 4 * j, *(&oo as *const Opdracht as *const u32).add(j)); j += 1; }
        sm!(k1.gestart => 0); sm!(k1.aanloop => 0); sm!(k1.klaar => 0); sm!(k1.intrek => 0); sm!(k1.rij => s as u32); dsb();
        if !sturen(i, 0xe, onder) { sm!(k1.uitkomst => 2); } else { verdeeld = true; }
    }
    let (mut y, mut m) = (0, 0);
    if verdeeld {
        // De laatste rijen boven de grens pas wijzigen als kern 1 het licht daar gelezen heeft. Begint ze niet (200 ms) of hangt ze (10 s), dan trekken we het in.
        let sa = &*(STAART as *const kern::Staart); let mut mis = false;
        (y, m) = kern::stuk(e, Some(sa), p, r, 0, s, 0, kopie, &mut |y| {
            a.adem(); if y + 96 < s || sm!(k1.aanloop) != 0 { return false }
            let t = nu();
            while sm!(k1.aanloop) == 0 {
                if sm!(k1.klaar) != 0 { mis = true; return true }
                slaap(5); let d = sinds(t);
                if (d > 200 && sm!(k1.gestart) == 0) || d > GEDULD { sm!(k1.intrek => 1); dsb(); slaap(10); if sm!(k1.gestart) == 0 || d > GEDULD { mis = true; return true } sm!(k1.intrek => 0); }
            }
            false
        });
        sm!(k1.ms0 => sinds(t0));
        if mis { sm!(k1.uitkomst => if sm!(k1.gestart) == 0 || sm!(k1.klaar) != 0 { 3 } else { 5 }); sm!(k1.af => 1); }                     // kern 1 heeft nog niets gewijzigd: gewoon alleen verder
        else {
            let t = nu(); while sm!(k1.klaar) == 0 && sinds(t) < GEDULD { slaap(2); }
            if sm!(k1.klaar) == 1 { sm!(k1.uitkomst => 1); return true }
            sm!(k1.intrek => 1); sm!(k1.af => 1); let t = nu(); while sm!(k1.klaar) == 0 && sinds(t) < 1000 { slaap(5); }
            cache_leeg(); let y = sm!(k1.rij) as usize;
            if sm!(k1.klaar) == 1 { sm!(k1.uitkomst => 1); return true }
            if sm!(k1.klaar) == 2 {                                    // netjes opgehouden: met haar eigen werkblok precies verder
                sm!(k1.uitkomst => 4); kern::stuk(&mut *(WERK1 as *mut kern::Werk), None, p, r, y, h, sm!(k1.m) as usize, kopie, &mut |_| { a.adem(); false });
            } else {                                                    // geen antwoord: vanaf de laatst gemelde rij opnieuw beginnen (de gloed kan daar een rand tonen)
                sm!(k1.uitkomst => 5); let (e, _) = werk(WERK0, o); let m = kern::aanloop(e, p, r, y, kopie); kern::stuk(e, None, p, r, y, h, m, kopie, &mut |_| { a.adem(); false });
            }
            return true;
        }
    }
    kern::stuk(e, None, p, r, y, h, m, kopie, &mut |_| { a.adem(); false });
    sm!(k1.ms0 => sinds(t0)); true
}
