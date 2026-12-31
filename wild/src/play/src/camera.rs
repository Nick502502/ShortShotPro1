//! Wat van Fujifilm blijft: tekenhulpjes (letters, vlakken, lagen) en de gegevens van de getoonde foto.
macro_rules! camera { ($($n:ident = $a:literal ( $($p:ident : $t:ty),* ) $(-> $r:ty)?;)*) => { extern "C" { $(pub fn $n($($p: $t),*) $(-> $r)?;)* } } }
include!("lijst.rs");
macro_rules! veld { ($($n:ident $t:ty = $a:literal;)*) => { $(#[inline(always)] pub unsafe fn $n() -> $t { core::ptr::read_volatile($a as *const $t) })* } }
pub unsafe fn w8(a: u32, v: u8) { core::ptr::write_volatile(a as *mut u8, v) }
pub unsafe fn w32(a: u32, v: u32) { core::ptr::write_volatile(a as *mut u32, v) }
pub unsafe fn r8(a: u32) -> u8 { core::ptr::read_volatile(a as *const u8) }
pub unsafe fn r16(a: u32) -> u16 { core::ptr::read_volatile(a as *const u16) }
pub unsafe fn r32(a: u32) -> u32 { core::ptr::read_volatile(a as *const u32) }
// de getoonde foto: kopie 0x128b054 van de schermtaak
veld! {
    foto_nr_fout u8 = 0x128b3dd; stand s32_ = 0x128b3e0; b3e8 s32_ = 0x128b3e8; b3f0 s32_ = 0x128b3f0; b3f4 s32_ = 0x128b3f4; b3fc s32_ = 0x128b3fc; b414 s32_ = 0x128b414; b418 s32_ = 0x128b418;
    fout s32_ = 0x128b434; aantal s32_ = 0x128b450; b458 s32_ = 0x128b458; bestandsnaam_oud u32 = 0x128b748; reeks_n u16 = 0x128b50c; reeks_i u16 = 0x128b50e; b549 u8 = 0x128b549; b558 u8 = 0x128b558; b55d u8 = 0x128b55d; b572 u8 = 0x128b572;
    soort s32_ = 0x128b738; exif s32_ = 0x128b73c; b740 s32_ = 0x128b740; b744 s32_ = 0x128b744; beveiligd s32_ = 0x128b758; b75c s32_ = 0x128b75c; b760 s32_ = 0x128b760; b764 u8 = 0x128b764; b784 s32_ = 0x128b784; b78c u8 = 0x128b78c;
    breedte i16 = 0x128b790; hoogte i16 = 0x128b792; b796 i16 = 0x128b796; f10 i16 = 0x128b798; kleur s32_ = 0x128b79c; tijd_t u32 = 0x128b7a0; tijd_n u32 = 0x128b7a4; bel s32_ = 0x128b7a8; iso u16 = 0x128b7b0;
    flits u16 = 0x128b7b2; wb u32 = 0x128b7b4; scherpte s32_ = 0x128b7b8; film s32_ = 0x128b7bc; belstand u16 = 0x128b7c0; dr u16 = 0x128b7c2; kelvin s32_ = 0x128b7c4; hoog s32_ = 0x128b7d8; schaduw s32_ = 0x128b7dc; ruimte s32_ = 0x128b7e0; meting s32_ = 0x128b7e4;
    b820 s32_ = 0x128b820; b824 s32_ = 0x128b824; b828 u32 = 0x128b828; sterren_n u8 = 0x128b82c; b82d u8 = 0x128b82d; bab8 s32_ = 0x128bab8; bac2 i16 = 0x128bac2; bacc s32_ = 0x128bacc; bad8 u16 = 0x128bad8; badc u16 = 0x128badc; b41c u8 = 0x128b41c; b060 s32_ = 0x128b060; b3de u8 = 0x128b3de;
    scherm_nr u16 = 0x12af0f8; laag_nu u32 = 0x12af19c; af21c s32_ = 0x12af21c; af220 s32_ = 0x12af220; af24c s32_ = 0x12af24c; af250 s32_ = 0x12af250; af264 s32_ = 0x12af264; af268 s32_ = 0x12af268; af270 s32_ = 0x12af270; af4a1 u8 = 0x12af4a1;
    af5b0 i16 = 0x12af5b0; af64c s32_ = 0x12af64c; af654 s32_ = 0x12af654; af738 s32_ = 0x12af738; zoeker s32_ = 0x12af750; af7dc u8 = 0x12af7dc; af7e4 u8 = 0x12af7e4; af7e8 s32_ = 0x12af7e8; af7f8 s32_ = 0x12af7f8; af800 s32_ = 0x12af800; af808 s32_ = 0x12af808;
    d5978 u32 = 0x9d5978; d5984 u32 = 0x9d5984; d5988 u32 = 0x9d5988; d59ec u32 = 0x9d59ec;
}
#[allow(non_camel_case_types)] pub type s32_ = i32;
