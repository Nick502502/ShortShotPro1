include!("../gedeeld/koppel.rs");
fn main() {
    let ver = std::env::var("CARGO_FEATURE_BEWERK").is_ok(); let basis = std::env::var("RECEPT_BASIS").unwrap_or("0x480000".into());          // zie link-ver.ld
    if ver { println!("cargo:rustc-link-arg-bins=--defsym=RECEPT_BASIS={basis}"); } println!("cargo:rerun-if-env-changed=RECEPT_BASIS");
    koppel(if ver { "link-ver.ld" } else { "../gedeeld/link.ld" }, plaatsen::RECEPTEN, plaatsen::RECEPTEN_EINDE, &["src/hooks.s", "src/blad.s", "src/voorc.s", "src/knop.s", "src/ruis.s", "src/film.s"]);
}
