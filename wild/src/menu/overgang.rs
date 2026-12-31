//! Schermovergangen. In 3.82 schuift of knippert elke lijst 0,1 tot 0,8 s en gaan drukken intussen verloren. Hier staat het nieuwe scherm er meteen;
//! de bediening krijgt dezelfde melding (0xa30) alsof de overgang gedaan is. Enkel het zwevende USB-beeld (soort 0xf) beweegt nog.
use crate::*;
const GEVRAAGD: u32 = 0x12a_f30c; const BEZIG: u32 = 0x5c70;
pub const OVERSLAAN: u32 = 0x7f;          // zetten de meldingen 0x92d..0x937 in plaats van een soort
/// zoals 3.82 op het einde: het scherm nog eens met de laatste stand (0x9116), dan melden
unsafe fn gedaan() { fw!(0x145_7958; => ())(); w32(r32(0x9d_5978) + BEZIG, 0); let b = [0xa30u32, 0x110]; fw!(0x96_f7fc; *const u32 => ())(b.as_ptr()); }
/// Einde van elk getekend scherm (FUN_014263b0). Pas hier, want de bediening zet haar bezigvlag vlak na de aanvraag.
#[no_mangle] #[link_section = ".text.in"]
pub unsafe extern "C" fn overgang_einde() { if r32(GEVRAAGD) == OVERSLAAN { gedaan(); } w32(GEVRAAGD, 0); }
#[no_mangle] #[link_section = ".text.in"]
pub unsafe extern "C" fn overgang_starten(s: u32) {
    if s != 0xf { if stand(BEZIG) == 1 && r32(0x12a_f308) == 0 { gedaan(); } return; }
    if r32(0x12a_f308) != 0 { return; }
    w32(0x12a_f308, 0xf); w32(r32(0x9d_5978) + BEZIG, 1);
    fw!(0x143_2960; u32, u32, u32, i32, i32, u32, i32, u32, u32, u32, u32, u32, u32, u32 => ())(1, 1, 0, 0x1e0, -0x28, 5000, 0, 1, 1, 0, 0, 0, 0, 0x145_7958);
}
