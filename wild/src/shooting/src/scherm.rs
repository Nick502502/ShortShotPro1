//! De verdelers: welk onderdeel op welk scherm, in welke volgorde. In de plaats van 0x1466f18, 0x1437e34, 0x1437af8, 0x1465e84, 0x146681c, 0x1465c20, 0x1465bd0, 0x1466e28, 0x1464d54, 0x14607e4, 0x14606cc, 0x14604f4, 0x1460620, 0x1462680.
use crate::basis::*;
use crate::{boven::*, klein::*, lijnen::*, onderbalk::*, onderdeel::onderdeel, schaal::*};
/// onderdelen die nog van Fujifilm komen
macro_rules! roep { ($a:expr $(, $x:expr)*) => { camera!($a, fn(u32, u32))(roep!(@a $($x),*), roep!(@b $($x),*)) }; (@a) => { 0 }; (@a $x:expr $(, $r:expr)*) => { $x }; (@b) => { 0 }; (@b $x:expr) => { 0 }; (@b $x:expr, $y:expr) => { $y } }
const GEZICHTEN: usize = 0x1462b7c;
const ZOEKERKADER: usize = 0x1461bd0; const TIP: usize = 0x14562c8; const BATTERIJ: usize = 0x14533d4; const KLOK: usize = 0x1464a4c;
/// wit (oneindig) en blauw (2 m) lichtkader van de optische zoeker, en de hoekjes als het kader buiten beeld valt; Off (7) in de rij "OVF frame distance" = niets daarvan 
unsafe fn lichtkader(s: u32) { if !(crate::keus::ovf_er() && crate::keus::keus(crate::keus::O_AFSTAND) == 7) { roep!(ZOEKERKADER, s); } }
/// eenmalige opdracht van de bediening: `vlag` staat op 1 en geen van de andere is bezet
unsafe fn eenmaal(vlag: u32, vrij: &[u32], f: usize) { if sch(vlag) == 1 && vrij.iter().all(|a| sch(*a) == 0) { core::mem::transmute::<usize, unsafe extern "C" fn()>(f)(); w32(vlag, 0); } }
unsafe fn batterij() { let v = r32(0x12af19c); if sch(0x12af264) == 1 || optisch() { return; } laag(0xf); roep!(BATTERIJ); laag(v); }

/// De batterij blijft staan bij half indrukken . 3.82 laat ze daar zelf weg: haar lijst per scherm (0x14496a4, 0x144afe4) kent ze op scherm 0x22 enkel in INFO. Zelfde drie tekenfuncties als op het gewone scherm;
/// staat Battery level uit, dan tekenen zij enkel de bijna lege batterij. Helemaal leeg (stand 3) toont 3.82 op elk scherm.
unsafe fn batterij_half() {
    if info() || toestand(0x3470) != 3 || stand() == PANORAMA || toestand(0x36d0) == 1 { return; }
    let v = laag(0xa);
    match toestand(0x36c4) { 0 => { camera!(0x144b748, fn(u32, u32) -> u32)(1, 1); } 1 => { camera!(0x144b668, fn(u32, u32) -> u32)(1, 1); } 2 => { camera!(0x144b5a8, fn(u32) -> u32)(1); } _ => {} }
    laag(v);
}
/// opnamescherm (scherm 1 en verwanten)
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn opnamescherm(s: u32) {
    let v = r32(0x12af19c); let opt = optisch(); let (vraag, geenkaart) = (0x12af5cc, 0x12af5e0);
    if sch(0x12af898) == 1 { eenmaal(0x12af23c, &[vraag, geenkaart], adres!(0x1420050)); }
    eenmaal(0x12af728, &[0x12af30c, 0x12af308, vraag, geenkaart], adres!(0x14200b0)); eenmaal(0x12af78c, &[0x12af30c, 0x12af308, vraag, geenkaart], adres!(0x14224d0)); eenmaal(0x12af774, &[vraag, geenkaart], adres!(0x1421d94));
    if opt { roep!(0x1423414); roep!(0x14234b0); roep!(0x14233ec); }
    laag(0xf);
    if sch(vraag) == 1 { roep!(0x1463950); } else if r8(0x12af75d) == 1 { roep!(0x146270c); }
    else {
        bezig(); uitleg_custom(s); info_vlakken(s); stand_beeld(s); rij_boven(s); panorama_maat(s); panorama_richting(s); teller_en_film(s); bereik(s); preview_aan(); meters(s); panorama_uitleg(s); roep!(0x14624c0, s);
        datum(s); bewogen(); batterij(); merk_824(); geen_kaart(); roep!(GEZICHTEN, s); hulplijnen(); kaders(s, sch(0x12af87c)); zelfontspanner_balk(); merk_4a1(s); scherpstelwijze(s); waarschuwingen(s);
        if sch(0x12af850) == 1 { histogram(s); }
        waterpas(s); lichtkader(s); afstand(s); hulp_melding(); merk_36a();
    }
    if optisch() { vlak(0, 0x1c2, 0x280, 0x1e, 0x11, 0, 0xff); }
    roep!(TIP); w32(0x12af790, 0x11b); laag(v);
}
/// half ingedrukt (scherm 0x22)
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn half_ingedrukt() {
    let v = r32(0x12af19c); let s = 0x22; let hist = r32(0x128b3a0); let (st, inf) = (stand(), info());
    info_vlakken(s); stand_beeld(s); rij_boven(s); onderbalk(s); teller_en_film(s); bereik(s); scherpstelwijze(s); schaal(s); beweging(); laag(0xf); merk_824(); if crate::keus::deel(512) { batterij_half(); } roep!(GEZICHTEN, s); roep!(TIP);
    if st == PANORAMA { roep!(0x14636ec, s); }
    hulplijnen(); kaders(s, 1);
    if hist == 1 && st != 1 && inst(0x1a4) == 0 { histogram(s); }
    if matches!(st, 0x19 | 0x1a) { roep!(0x1460f34, s); }
    roep!(0x1485d4c); waterpas(s); lichtkader(s); afstand(s); if inf { merk_36a(); }
    laag(v);
}
/// tijdens het zoeken van de scherpte (scherm 0x21)
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn scherpstellen() { let v = r32(0x12af19c); let s = 0x21; onderbalk(s); schaal(s); beweging(); kaders(s, 1); laag(0xf); merk_824(); roep!(GEZICHTEN, s); roep!(0x1485d4c); laag(v); }

/// sluitertijd, diafragma en schaal samen
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn meters(s: u32) { if sch(0x12af5e0) != 1 && !matches!(s, 0xb | 0x12..=0x15) { onderbalk(s); schaal(s); } }

/// film (schermen 0x54 tot 0x5c)
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn filmscherm(s: u32) {
    let (vraag, geenkaart) = (0x12af5cc, 0x12af5e0);
    eenmaal(0x12af23c, &[vraag, geenkaart], adres!(0x1420b14));
    if r8(0x12af8dd) == 1 && [vraag, geenkaart, 0x12af8c8, 0x12af818, 0x12af750].iter().all(|a| sch(*a) == 0) && toestand(0x32a0) == 0 { roep!(0x1420b40); core::ptr::write_volatile(0x12af8dd as *mut u8, 0); }
    if sch(vraag) == 1 { roep!(0x1463950); return; }
    bezig(); melding_custom(); ae_af_vast(s); uitleg_custom(s);
    if sch(geenkaart) != 1 && s != 0x59 { if sch(0x12af1bc) == 1 || r8(r32(0x9d5988) + 7) & 1 == 0 && matches!(s, 0x54 | 0x55 | 0x57 | 0x58 | 0x5a | 0x5b) { roep!(KLOK, 0x11); } }
    stand_bewaard(s); rij_opname(s); film_tijd(s); film_merk(s); kaders_film(s, sch(0x12af87c)); if sch(0x12af1ec) == 1 { roep!(0x1459148, 4); }
    batterij(); geen_kaart(); meters(s); hulplijnen(); scherpstelwijze(s); waarschuwingen(s);
    if sch(0x12af850) == 1 { histogram(s); }
    waterpas(s); afstand(s); hulp_melding();
}
/// AF-veld kiezen (0x26) en scherpstellen met de hand (0x27)
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn veldkeuze(s: u32) {
    if s == 0x26 {
        laag(0xf); rand(true);
        for rij in 0..7 { for kol in 0..7 { stijl(2); beeld_maat(128 + 64 * kol - 7, 89 + 42 * rij - 9, 15, 18, 0xff00_0808); } }
        laag(0xd); rand(false); return;
    }
    if stand() == FILM { stand_bewaard(0x55); film_tijd(s); film_merk(0x55); meters(0x55); } else { stand_beeld(s); teller_en_film(s); meters(s); }
    if s == 0x27 { scherpstelwijze(s); afstand(s); hulp_melding(); }
}
/// lange belichting en intervalteller: verstreken of resterende tijd
#[no_mangle]
#[link_section = ".ingang"]
pub unsafe extern "C" fn belichtingsteller(s: u32) {
    let t = r32(meting(0xd0)) as i32;
    if r8(0x12af8ac) == 1 {
        roep!(0x144bdd8); roep!(0x144b510); meters(s); laag(0xf); rand(true);
        let mut c = [0u8; 12]; let u = r32(0x12af8bc); let c1 = |v: u32| 0x30 + (v % 10) as u8;
        if s == 0x1f {
            let (h, m, sec) = (u / 3600, u % 3600 / 60, u % 60); c[..8].copy_from_slice(&[c1(h / 10), c1(h), 0x3a, c1(m / 10), c1(m), 0x3a, c1(sec / 10), c1(sec)]);
            onderdeel(1, 0x2d, 0xffff_ffff, c.as_ptr() as u32, 0, 0, 0xffff_ffff);
        } else {
            if t > 0 { return; }
            let mut r = (u.wrapping_mul(100).wrapping_neg()).wrapping_sub(t as u32) / 10; if r > 300 { r = 0; }
            c[0] = if r < 100 { 0x20 } else { c1(r / 100) }; c[1] = c1(r / 10);
            onderdeel(1, 0x2e, 0xffff_ffff, c.as_ptr() as u32, 0, 0, 0xffff_ffff);
        }
        if sch(0x12af8b0) == 1 { onderdeel(0, 0x2c, 0xff00_0588, 0, 0, 0, 0xffff_ffff); }
        rand(false);
    }
    if toestand(0x4fa8) == 1 { let k = camera!(0x145e2b0, fn() -> u32)(); camera!(0x145db3c, fn(u32, u32, u32, u32, u32))(0x223, 8, k, 0, 1); }
}

/// datum en tijd bij het aanzetten
unsafe fn datum(s: u32) {
    core::ptr::write_volatile(0x12af64b as *mut u8, 0); w32(0x12af1d8, 0);
    if sch(0x12af2ac) == 1 || sch(0x12af898) == 0 || matches!(s, 0xb | 0x11..=0x13 | 0x14 | 0x15 | 0x17) || s == 0x10 && !optisch() || info() || optisch() || sch(0x12af784) == 1 { return; }
    if sch(0x12af1bc) == 1 { roep!(KLOK, 0x11); } else if r8(r32(0x9d5988) + 7) & 1 == 0 { roep!(KLOK, 0x11); roep!(0x142030c); }
}
/// melding 0x228 onder de andere meldingen
unsafe fn bewogen() {
    if sch(0x12af2ac) == 1 || sch(0x12af750) == 1 || sch(0x12af784) != 1 { return; }
    let r = camera!(0x145ae20, fn(u32) -> i32)(0x228); laag(0xf); rand(true); stijl(2); camera!(0x1433604, fn(i32, i32, u32))(2, ((1 - ((r << 23) >> 24)) * 2 + 15) as i8 as i32, 0x228); rand(false);
}
/// tot drie waarschuwingen onder elkaar, van onder naar boven
unsafe fn waarschuwingen(s: u32) {
    let v = laag(0xd); let (opt, inf) = (optisch(), info()); let mut hoog = 0u32;
    let toon = |id: u32, y: Option<i32>, hoog: u32| {
        let mut p = [0u8; 4]; camera!(0x1432a8c, fn(u32, *mut u8, *mut u8))(id, p.as_mut_ptr(), p.as_mut_ptr().add(1)); let (x, y0) = (core::ptr::read_volatile(&p[0]), core::ptr::read_volatile(&p[1]));
        camera!(0x145977c, fn(u32, i32, i32, u32, u32))(id, x as i8 as i32, (y.unwrap_or(y0 as i32) - hoog as i32) as i8 as i32, 10, 1);
    };
    if !opt && !matches!(s, 0xb | 0x10 | 0x11 | 0x19) && sch(0x12af308) != 0xe && sch(0x12af750) != 1 && sch(0x12af7f8) == 1 && r8(0x128b3d4) != 0 && r32(0x128b6c0) == 1 { toon(0x463, Some(if inf { 0x13 } else { 0xf }), 0); hoog = 2; }
    if !inf && !opt && sch(0x12af800) == 1 {
        let k = camera!(0x1451230, fn(u32, u32, u32, u32) -> u32)(toestand(0x37c4), r8(0x128b3d4), toestand(0x3814), r8(0x128b3d8));
        let h = hoog; if k & 2 != 0 { toon(0x229, None, h); hoog += 2; } if k & 1 != 0 { toon(0x22a, None, if k & 2 != 0 { h } else { h.wrapping_sub(2) }); hoog += 2; }
    }
    if !opt && !inf && stand() != PANORAMA && sch(0x12af808) == 1 { toon(0x45f, Some(0xf), hoog); }
    laag(v);
}
