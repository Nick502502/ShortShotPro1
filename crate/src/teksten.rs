//! Eigen schermteksten (in de dunne stijl met zinskapitalen, zoals de rest van dat menu): Engels, enkel ASCII (zit in alle 7 taalfonts van de camera). Vertaling = extra rij met het taalnummer (0x9d6738).
pub const EIGEN: usize = 0;
pub const BRON: usize = 1;            // + uitkomst van de kaart (kaart.rs)
pub const UIT: usize = 7;             // op de menupagina: geen recept
pub const TITEL: usize = 8;           // naam van het menupunt
pub const AANTAL_: usize = 9;         // achter het aantal in de voetregel
pub const KOP: usize = 10;            // titel van de pagina
pub const FILM: usize = 11;           // filmnaam in de lijst van FILM SIMULATION BKT
pub const AANTAL: usize = 12;
#[cfg(feature = "bewerk")] pub const NIET: &[u8] = b"Not saved on card";
// de pagina heet Extra; enkel de vergelijkingskaart v42 (zonder kenmerk samen) houdt de oude titel
#[cfg(feature = "samen")] const PAGINA: &[u8] = b"EXTRA";
#[cfg(feature = "samen")] const PAGINA_DUN: &[u8] = b"Extra";
#[cfg(not(feature = "samen"))] const PAGINA: &[u8] = b"EXTRA";
#[cfg(not(feature = "samen"))] const PAGINA_DUN: &[u8] = b"EXTRA";
struct Taal { nr: u32, t: [&'static [u8]; AANTAL], dun: [&'static [u8]; AANTAL] }
static TALEN: [Taal; 1] = [
    Taal { nr: 1, t: [b"OFF (OWN SETTINGS)", b"BUILT-IN", b"SD CARD", b"NO FILE: BUILT-IN", b"BAD FILE: BUILT-IN", b"READ ERROR", b"WRONG FILE VERSION", b"OFF", b"RECIPES", b" RECIPES", PAGINA, b"CLASSIC CHROME"],
         dun: [b"Off (own settings)", b"Built-in", b"SD card", b"No file: built-in", b"Bad file: built-in", b"Read error", b"Wrong file version", b"Off", b"Recipes", b" recipes", PAGINA_DUN, b"Classic Chrome"] },
];
/// klein = zinskapitalen (dunne stijl in een taal waar dat menu ze ook heeft)
pub fn tekst(taal: u32, n: usize, klein: bool) -> &'static [u8] {
    let kies = |r: &'static Taal| if klein { r.dun.get(n) } else { r.t.get(n) };
    for r in TALEN.iter() { if r.nr == taal { if let Some(s) = kies(r) { if !s.is_empty() { return s; } } } }
    match kies(&TALEN[0]) { Some(s) => s, None => b"" }
}
/// Letters met accent zitten alleen in het Latijnse font (nummer 5). Elders de gewone letter, anders valt er een gat.
static KAAL: [u8; 64] = *b"AAAAAAACEEEEIIIIDNOOOOOxOUUUUYPsaaaaaaaceeeeiiiidnooooo/ouuuuypy";
pub fn letter(c: u8, font: u32) -> u16 {
    if c < 0x80 || font == 5 { return c as u16; }
    if c >= 0xc0 { match KAAL.get(c as usize - 0xc0) { Some(k) => *k as u16, None => 0x3f } } else if c == 0xa0 { 0x20 } else { 0x3f }
}
