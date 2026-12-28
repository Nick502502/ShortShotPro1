include!("../gedeeld/koppel.rs");
fn main() { koppel("../gedeeld/link.ld", 0xd000, 0x10000, &["src/hooks.s", "src/hooks-foto.s", "src/hooks-peak.s"]) }
