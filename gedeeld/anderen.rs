//! De delen van de kaart zijn los van elkaar gebouwd en kennen enkel elkaars statusblok (STAND, vaste plaats, met een merkteken vooraan). Hier staat wat zij van elkaar lezen,
//! zodat er nooit twee tegelijk een bestand openen. Plaatsen: onze/geheugenkaart.py. Een deel dat niet op de kaart zit, is nooit bezig.
use core::ptr::read_volatile;
unsafe fn w(a: usize) -> u32 { read_volatile(a as *const u32) }
const RECEPTEN: usize = 0x3_5000; const VERHOUDING: usize = 0x1_b000; const EFFECTEN: usize = 0xd000; const STARTER: usize = 0x3_f000;
const XP3R: u32 = 0x5233_5058; const XP3V: u32 = 0x5633_5058; const XP3E: u32 = 0x4533_5058; const XPST: u32 = 0x5453_5058;
/// Receptencode: kaart_nieuw, bezig of gelezen, of de eerste ronde van de firmware is nog niet geweest (loopt).
#[allow(dead_code)] #[inline(always)] pub unsafe fn recepten_bezig() -> bool { w(RECEPTEN) == XP3R && (w(RECEPTEN + 0x28) != 0 || w(RECEPTEN + 0x30) != 0 || w(RECEPTEN + 0x34) != 0 || w(RECEPTEN + 0x14) != 2) }
/// Starter van de menustijl leest STIJL.BIN.
#[allow(dead_code)] #[inline(always)] pub unsafe fn stijl_leest() -> bool { w(STARTER) == XPST && w(STARTER + 4) == 1 }
/// Verhoudingen of effecten: loopt = 1 (lezen) of 4 (schrijven).
#[allow(dead_code)] #[inline(always)] pub unsafe fn verhouding_bezig() -> bool { w(VERHOUDING) == XP3V && matches!(w(VERHOUDING + 0x10), 1 | 4) }
#[allow(dead_code)] #[inline(always)] pub unsafe fn effecten_bezig() -> bool { w(EFFECTEN) == XP3E && matches!(w(EFFECTEN + 0x10), 1 | 4) }
/// Pagina Extra, "4:3 preview" (ef/src/main.rs, Stand.preview).
#[allow(dead_code)] #[inline(always)] pub unsafe fn preview() -> bool { w(EFFECTEN) == XP3E && w(EFFECTEN + 0x4c) != 0 }
/// Verhoudingen, ook als er een nieuwe kaart is die ze nog moeten lezen.
#[allow(dead_code)] #[inline(always)] pub unsafe fn verhouding_eerst() -> bool { w(VERHOUDING) == XP3V && (w(VERHOUDING + 0x1c) != 0 || matches!(w(VERHOUDING + 0x10), 1 | 4)) }
