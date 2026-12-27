//! Paden van onze bestanden op de kaart: A:\MAP\NAAM, altijd 24 bytes met nullen erachter (de eerste letter wordt bij het openen de stationsletter).
//! De map heet SHOTPRO. Altijd zeven letters.
const MAP: &str = match option_env!("MAPNAAM") { Some(m) => m, None => "SHOTPRO" };
pub const fn pad(naam: &str) -> [u8; 24] {
    let (m, n) = (MAP.as_bytes(), naam.as_bytes()); assert!(m.len() == 7 && n.len() <= 12);
    let mut p = [0u8; 24]; p[0] = b'A'; p[1] = b':'; p[2] = b'\\'; p[10] = b'\\';
    let mut i = 0; while i < 7 { p[3 + i] = m[i]; i += 1; }
    i = 0; while i < n.len() { p[11 + i] = n[i]; i += 1; }
    p
}
