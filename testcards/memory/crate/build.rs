fn main() {
    let h = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    for a in [format!("-T{h}/link.ld"), "--no-dynamic-linker".into(), "--build-id=none".into(), "--fatal-warnings".into()] { println!("cargo:rustc-link-arg-bins={a}"); }
    println!("cargo:rerun-if-changed=link.ld"); println!("cargo:rerun-if-changed=src/ingang.s");
}
