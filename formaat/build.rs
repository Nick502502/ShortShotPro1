fn main() {
    let h = std::env::var("CARGO_MANIFEST_DIR").unwrap(); let b = std::env::var("FORMAAT_BASIS").expect("FORMAAT_BASIS (onze/formaat.py)");
    for a in [format!("-T{h}/link.ld"), format!("--defsym=BASIS={b}"), "--no-dynamic-linker".into(), "--build-id=none".into(), "--fatal-warnings".into()] { println!("cargo:rustc-link-arg-bins={a}"); }
    for f in ["link.ld", "../gedeeld/bestand.rs", "../gedeeld/pad.rs"] { println!("cargo:rerun-if-changed={f}"); }
    for e in ["FORMAAT_BASIS", "FFSYS_SOM", "MAPNAAM"] { println!("cargo:rerun-if-env-changed={e}"); }
}
