// MOD_GEN_DIR bevat hooks.s en symbols.ld, gegenereerd door tools/pipeline.py.
fn main() {
    let gen = std::env::var("MOD_GEN_DIR").expect("MOD_GEN_DIR ontbreekt; bouw via tools/pipeline.py");
    let here = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rustc-link-arg-bins=-T{gen}/symbols.ld");
    println!("cargo:rustc-link-arg-bins=-T{here}/link.ld");
    println!("cargo:rustc-link-arg-bins=--no-dynamic-linker");
    println!("cargo:rustc-link-arg-bins=--build-id=none");
    println!("cargo:rustc-link-arg-bins=--fatal-warnings");
    println!("cargo:rerun-if-env-changed=MOD_GEN_DIR");
    println!("cargo:rerun-if-changed={gen}/hooks.s");
    println!("cargo:rerun-if-changed={gen}/symbols.ld");
    println!("cargo:rerun-if-changed=link.ld");
}
