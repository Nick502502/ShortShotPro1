//! Beeldverhoudingen 4:3 en XPan (65:24) voor de X-Pro 1 (firmware 3.82).
//! De camera zelf staat op L 3:2 (bij 4:3) of L 16:9 (bij XPan) en bewaart ook niets anders. Alle stappen van de beeldchip blijven die van stock;
//! pas de uitsnede voor de JPEG (en wat daarvan afgeleid is) wordt kleiner gemaakt.
#![no_std]
#![no_main]
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};

#[path = "../../gedeeld/anderen.rs"]
mod anderen;
#[path = "../../gedeeld/plaatsen.rs"] #[allow(dead_code)] mod plaatsen;
#[path = "../../gedeeld/pad.rs"] mod pad;
#[path = "../../gedeeld/bestand.rs"]
mod bestand;
mod kaart;
mod menu;
#[cfg(feature = "preview")]
mod preview;

#[cfg(not(feature = "preview"))]
core::arch::global_asm!(concat!(".equ PREVIEW, 0\n", include_str!("../../gedeeld/roep.s"), include_str!("hooks.s")), options(raw));
#[cfg(feature = "preview")]
core::arch::global_asm!(concat!(".equ PREVIEW, 1\n", include_str!("../../gedeeld/roep.s"), include_str!("hooks.s")), options(raw));

/// Statusblok op 0x1b000; van buiten af te lezen.
#[repr(C, align(64))]
pub struct Stand {
    pub magic: [u8; 4],
    pub versie: u32,
    pub stand: u32,          // +08 0 = stock, 1 = 4:3, 2 = XPan
    pub gesneden: u32,       // +0c aantal foto's met eigen uitsnede
    pub loopt: u32,          // +10 bestand: 0 nog niet gelezen, 1 bezig met lezen, 2 gelezen, 3 verwerkt, 4 bezig met schrijven
    pub fout: u32,           // +14 laatste foutcode van de kaart
    pub geschreven: u32,     // +18 aantal keer dat het bestand goed weggeschreven is
    pub kaart_nieuw: u32,    // +1c er is een kaart gekoppeld die nog niet gelezen is
    pub hersteld: u32,       // +20 1 = stand kwam terug van de kaart
    pub vol: u32,            // +24 1 = 4:3 vult het scherm (livebeeld op 720x480), 0 = zwarte randen; vult onze/verhouding.py in
    pub fotos: [[u32; 2]; 16], // +28 {context, stand} per foto die onderweg is
}
#[no_mangle]
#[link_section = ".mod_stand"]
pub static mut STAND: Stand = Stand { magic: *b"XP3V", versie: 1, stand: 0, gesneden: 0, loopt: 0, fout: 0, geschreven: 0, kaart_nieuw: 0, hersteld: 0, vol: 0, fotos: [[0; 2]; 16] };
const _: () = { use core::mem::offset_of as o; use plaatsen::*; assert!(o!(Stand, versie) == BV_VERSIE && o!(Stand, stand) == BV_STAND && o!(Stand, loopt) == BV_LOOPT && o!(Stand, kaart_nieuw) == BV_KAART_NIEUW); };
#[macro_export]
macro_rules! st { ($v:ident) => { core::ptr::read_volatile(core::ptr::addr_of!($crate::STAND.$v)) }; ($v:ident = $x:expr) => { core::ptr::write_volatile(core::ptr::addr_of_mut!($crate::STAND.$v), $x) }; }

pub unsafe fn r32(a: usize) -> u32 { read_volatile(a as *const u32) }
pub unsafe fn w32(a: usize, v: u32) { write_volatile(a as *mut u32, v) }

/// Verhouding van de camera waarop een stand steunt: 1 = 3:2, 2 = 16:9.
pub fn basis(stand: u32) -> u32 { stand }
/// Uitsnede binnen (w, h); breedte deelbaar door 16 en hoogte door 8 (JPEG-blokken 4:2:2).
fn maten(stand: u32, w: u32, h: u32) -> (u32, u32) {
    if stand == 1 { let n = (h * 4 / 3) & !15; (n, (n * 3 / 4) & !7) } else { (w, (w * 24 / 65 + 4) & !7) }
}

/// Foto begint: onthoud bij welke context welke stand hoort. Enkel bij maat L (context + 0x1690 = 0); bij alleen RAW staat daar 0x20, het voorbeeld van
/// 1920x1280 in de RAF. Dat blijft zoals bij stock.
#[no_mangle]
unsafe extern "C" fn stempel(ctx: usize) {
    let mut s = st!(stand);
    if s != 0 && (r32(ctx + 0x1558) != basis(s) || r32(ctx + 0x1690) != 0 || r32(ctx + 0x1478) == 0x1d) { s = 0 }
    let k = ctx as u32 & 0x3fff_ffff;
    let t = addr_of_mut!(STAND.fotos) as usize;
    let (mut vrij, mut i) = (0, 0);
    while i < 16 { let c = r32(t + 8 * i); if c == k { vrij = i; break } if c == 0 && r32(t + 8 * vrij) != 0 { vrij = i } i += 1; }
    w32(t + 8 * vrij + 4, s); w32(t + 8 * vrij, k);
}
pub fn maten_l(stand: u32) -> (u32, u32) { maten(stand, 4896, 3264) }
unsafe fn van(ctx: usize) -> u32 {
    let (k, t) = (ctx as u32 & 0x3fff_ffff, addr_of!(STAND.fotos) as usize);
    let mut i = 0; while i < 16 { if r32(t + 8 * i) == k { return r32(t + 8 * i + 4) } i += 1; } 0
}

/// Uitsnede voor de JPEG: {0, adres, bytes, regel, 2 x breedte, hoogte} op context + 0x1198. Alleen kleiner, altijd midden in wat de firmware koos.
#[no_mangle]
unsafe extern "C" fn uitsnede(ctx: usize) {
    let s = van(ctx); if s == 0 { return }
    let r = ctx + 0x1198;
    let (regel, w, h) = (r32(r + 12), r32(r + 16) / 2, r32(r + 20));
    let (nw, nh) = maten(s, w, h);
    if w != 4896 || nw > w || nh > h { return }
    let (dx, dy) = ((w - nw) / 2 & !1, (h - nh) / 2 & !1);
    w32(r + 4, r32(r + 4) + dy * regel + dx * 2);
    w32(r + 16, nw * 2); w32(r + 20, nh); w32(r + 8, nw * 2 * nh);
    w32(ctx + 0x26e8, nw); w32(ctx + 0x26e4, nh);
    st!(gesneden = st!(gesneden) + 1);
}

/// Tussenbeeld van hoogstens 640x480: hoogte volgens onze verhouding, midden in dezelfde buffer.
#[no_mangle]
unsafe extern "C" fn mini(ctx: usize) {
    let s = van(ctx); if s == 0 { return }
    let d = 0x122_c37c; let (regel, w2, h) = (r32(d + 12), r32(d + 16), r32(d + 20));
    let nh = if s == 1 { 480 } else { 236 };
    if w2 != 1280 || h > 480 { return }
    let boven = r32(d + 4) - (480 - h) / 2 * regel;
    w32(d + 4, boven + (480 - nh) / 2 * regel); w32(d + 20, nh); w32(d + 8, nh * w2);
}

/// Bestaande maat waarvan de JPEG-doelgrootte geldt: 4:3 zoals 3:2, XPan zoals 1:1 van dezelfde maat (breedte << 16 | hoogte; 0 = niet van ons).
#[no_mangle]
unsafe extern "C" fn maat(w: u32, h: u32) -> u32 {
    const T: [(u16, u16); 3] = [(4896, 3264), (3456, 2304), (2496, 1664)];
    for (b, v) in T { let (b, v) = (b as u32, v as u32); if (w, h) == maten(1, b, v) { return b << 16 | v } if (w, h) == maten(2, b, v) { return v << 16 | v } }
    0
}

#[panic_handler]
fn paniek(_: &core::panic::PanicInfo) -> ! { loop {} }
