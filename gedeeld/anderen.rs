//! De delen van de kaart zijn los van elkaar gebouwd en kennen enkel elkaars statusblok (STAND, vaste plaats, met een merkteken vooraan). Hier staat wat zij van elkaar lezen,
//! zodat er nooit twee tegelijk een bestand openen. Plaatsen: onze/geheugenkaart.py. Een deel dat niet op de kaart zit, is nooit bezig.
use core::ptr::read_volatile;
unsafe fn w(a: usize) -> u32 { read_volatile(a as *const u32) }
use crate::plaatsen::*;
const XP3R: u32 = MERK_RECEPTEN as u32; const XP3V: u32 = MERK_VERHOUDING as u32; const XP3E: u32 = MERK_EFFECTEN as u32; const XPST: u32 = MERK_STARTER as u32;
/// Receptencode: kaart_nieuw, bezig of gelezen, of de eerste ronde van de firmware is nog niet geweest (loopt).
#[allow(dead_code)] #[inline(always)] pub unsafe fn recepten_bezig() -> bool { w(RECEPTEN) == XP3R && (w(RECEPTEN + RE_KAART_NIEUW) != 0 || w(RECEPTEN + RE_BEZIG) != 0 || w(RECEPTEN + RE_GELEZEN) != 0 || w(RECEPTEN + RE_LOOPT) != 2) }
/// Starter van de menustijl leest STIJL.BIN.
#[allow(dead_code)] #[inline(always)] pub unsafe fn stijl_leest() -> bool { w(STARTER) == XPST && w(STARTER + ST_STAND) == 1 }
/// Verhoudingen of effecten: loopt = 1 (lezen) of 4 (schrijven).
#[allow(dead_code)] #[inline(always)] pub unsafe fn verhouding_bezig() -> bool { w(VERHOUDING) == XP3V && matches!(w(VERHOUDING + BV_LOOPT), 1 | 4) }
#[allow(dead_code)] #[inline(always)] pub unsafe fn effecten_bezig() -> bool { w(EFFECTEN) == XP3E && matches!(w(EFFECTEN + EF_LOOPT), 1 | 4) }
/// Pagina Extra, "4:3 preview" (ef/src/main.rs, Stand.preview).
#[allow(dead_code)] #[inline(always)] pub unsafe fn preview() -> bool { w(EFFECTEN) == XP3E && w(EFFECTEN + EF_PREVIEW) != 0 }
/// Pagina Extra, "View in black & white" (ef/src/main.rs, Stand.zwartwit).
#[allow(dead_code)] #[inline(always)] pub unsafe fn zwartwit() -> bool { w(EFFECTEN) == XP3E && w(EFFECTEN + EF_ZWARTWIT) != 0 }
/// Verhoudingen, ook als er een nieuwe kaart is die ze nog moeten lezen.
#[allow(dead_code)] #[inline(always)] pub unsafe fn verhouding_eerst() -> bool { w(VERHOUDING) == XP3V && (w(VERHOUDING + BV_KAART_NIEUW) != 0 || matches!(w(VERHOUDING + BV_LOOPT), 1 | 4)) }
