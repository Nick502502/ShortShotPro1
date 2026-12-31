//! Zoomen met het instelwiel in PLAY (module zoom15).
//! Rechts doet wat de zoomknop DRIVE doet, links wat AE doet, met de stappen van de camera zelf. Zes cellen van de toestandsmachines wijzen hierheen; er wordt niets bewaard en niets getekend.
//! Alles loopt in hoofdtaak 1, op het ogenblik dat de camera het wielbericht verwerkt.
#![no_std]
#![no_main]
#[panic_handler] fn paniek(_: &core::panic::PanicInfo) -> ! { loop {} }
macro_rules! fw { ($a:expr; $($t:ty),* => $r:ty) => { core::mem::transmute::<usize, unsafe extern "C" fn($($t),*) -> $r>($a as usize) } }
use core::ptr::{read_volatile, write_volatile};
unsafe fn r32(a: u32) -> u32 { read_volatile(a as *const u32) }
unsafe fn r16(a: u32) -> u32 { read_volatile(a as *const u16) as u32 }

const TOETS: u32 = 0x9c_c040; const DRIVE: u32 = 0x2e; const AE: u32 = 0x24; const W_LINKS: u32 = 0x2a; const W_RECHTS: u32 = 0x2b;
/// toestand van PLAY (machine 0x39: 4 volle foto, 8 miniaturen) en van het vergroten (machine 0x47: 3 vergroot, 4 schuiven)
const PLAY: u32 = 0x11f_2c26; const VERGROOT: u32 = 0x11f_2c42;

/// het wiel is zelf ingedrukt (dan hoort draaien bij het drukken), of er is een pijl ingedrukt
unsafe fn niet() -> bool { r32(0xfff8_9014) & 0x800 == 0 || fw!(0xf0_c9d4; u32 => u32)(0) != 0 }
/// draait dit bericht naar rechts? Een klik de andere kant op die nog wachtte, vervalt.
unsafe fn rechts() -> bool { let t = r32(TOETS); fw!(0xf0_8ad4; u32 => ())(W_LINKS + W_RECHTS - t); t == W_RECHTS }
macro_rules! kies { ($r:expr, $a:expr, $b:expr) => { if $r { $a } else { $b } } }

/// volle foto en miniaturen; in de andere standen waar deze cel ook staat (infoscherm, sterren ..) blijft het wat het was.
/// De stappen van de camera kijken zelf welke toets het was: ze krijgen even DRIVE of AE te zien.
#[no_mangle] unsafe extern "C" fn gewoon() -> u32 {
    let t = r32(TOETS); let r = t == W_RECHTS;
    let f = match r16(PLAY) { 4 => kies!(r, 0xea_7cfc, 0xea_5d70), 8 => kies!(r, 0xea_5e1c, 0xea_5e40), _ => return fw!(kies!(r, 0xe3_ee08, 0xe3_edc4); => u32)() };
    if niet() { return 0; }
    write_volatile(TOETS as *mut u32, kies!(r, DRIVE, AE)); let uit = fw!(f; => u32)(); write_volatile(TOETS as *mut u32, t); uit
}
/// ingezoomd: een stap groter of kleiner. Is de vorige stap nog bezig, dan onthoudt de camera er een.
#[no_mangle] unsafe extern "C" fn stap() -> u32 {
    let r = rechts(); if niet() { return 0; }
    fw!(if r16(VERGROOT) == 4 { kies!(r, 0xe5_99c4, 0xe5_938c) } else { kies!(r, 0xe5_9a4c, 0xe5_9414) }; => u32)()
}
/// de volgende foto wordt nog geladen: niet verder bladeren, wel een klik onthouden tot ze er staat
#[no_mangle] unsafe extern "C" fn laden() -> u32 { rechts(); fw!(0x78_1a5c; u32 => ())(1); 1 }
#[used] static HOUD: [unsafe extern "C" fn() -> u32; 3] = [gewoon, stap, laden];
