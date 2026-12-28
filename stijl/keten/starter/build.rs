include!("../../../gedeeld/koppel.rs");
fn main() { println!("cargo:rerun-if-env-changed=GEN"); koppel("../../../gedeeld/link.ld", plaatsen::STARTER, plaatsen::STARTER_EINDE, &[&format!("{}/haken.s", std::env::var("GEN").unwrap())]) }
