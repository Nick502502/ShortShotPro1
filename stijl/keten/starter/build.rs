include!("../../../gedeeld/koppel.rs");
fn main() { println!("cargo:rerun-if-env-changed=GEN"); koppel("../../../gedeeld/link.ld", 0x3f000, 0x40000, &[&format!("{}/haken.s", std::env::var("GEN").unwrap())]) }
