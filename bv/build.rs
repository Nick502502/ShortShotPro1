include!("../gedeeld/koppel.rs");
fn main() { koppel("../gedeeld/link.ld", 0x1b000, 0x1f000, &["src/hooks.s"]) }
