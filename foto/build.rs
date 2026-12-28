fn main() {
    let h = std::env::var("CARGO_MANIFEST_DIR").unwrap(); let b = std::env::var("FOTO_BASIS").expect("FOTO_BASIS (onze/foto.py)");
    for a in [format!("-T{h}/link.ld"), format!("--defsym=BASIS={b}"), "--no-dynamic-linker".into(), "--build-id=none".into(), "--fatal-warnings".into()] { println!("cargo:rustc-link-arg-bins={a}"); }
    for f in ["link.ld", "src/hooks.s", "../ef/src/kern.rs", "../ef/src/twee.rs", "src/peak.s", "../gedeeld/plaatsen.rs"] { println!("cargo:rerun-if-changed={f}"); }
    println!("cargo:rerun-if-env-changed=FOTO_BASIS");
}
