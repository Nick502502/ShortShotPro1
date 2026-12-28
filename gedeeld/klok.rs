//! Klok van de firmware (3.82), voor alle delen. FUN_0096a2e8 geeft TIKKEN van 10 ms sinds het aanzetten, geen ms; FUN_0096a324 geeft wel ms. Nergens anders aanroepen
//! (onze/keuring.py kijkt dat na). In V4.4 en V4.5 stonden twee wachttijden in de bron als ms, terwijl ze tikken waren: ze duren 1 s en 2 s. Dat blijft zo: korter vraagt de camera te vroeg
//! naar haar instellingen en verstoort het opstarten (gemeten, proef/klok.py).
/// tikken!(t); zet t op de tikken sinds het aanzetten
macro_rules! tikken { ($t:ident) => { let klok: unsafe extern "C" fn(*mut u32) = fw(0x96_a2e8); let mut $t = 0u32; klok(&mut $t); }; }
/// Zoveel tikken duurt het; het verschil van twee keer tikken! hiermee vergelijken.
#[allow(dead_code)] pub const fn ms(n: u32) -> u32 { n / 10 }
/// ms sinds tik t (stappen van 10 ms)
#[allow(unused_macros)] macro_rules! sinds { ($t:expr) => { { let f: unsafe extern "C" fn(u32) -> u32 = fw(0x96_a324); f($t) } }; }
