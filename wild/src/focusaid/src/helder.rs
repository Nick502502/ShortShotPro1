//! Helderheid van de aanduidingen in de optische zoeker. 3.82 volgt daar de lichtmeting (stand 0 tot 10), maar zonder contacten valt ze terug op vast 5 (0xa44c74).
use crate::*;
/// in de plaats van bl 0x885a9c: "mag de automatische stand?"
#[no_mangle]
pub unsafe extern "C" fn helder_mag() -> u32 { let r = camera!(0x88_5a9c, fn() -> u32)(); if kaal() { 1 } else { r } }
/// in de plaats van bl 0x975634: de automatische stand. Een dichtgedraaide manuele lens doet het donkerder lijken dan het is; daarom nooit onder 3
#[no_mangle]
pub unsafe extern "C" fn helder_stand() -> u32 { let v = camera!(0x97_5634, fn() -> u32)(); if kaal() { v.max(3) } else { v } }
