fn main() {
    let h = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    for a in ["-T", "--no-dynamic-linker", "--build-id=none", "--fatal-warnings"] { println!("cargo:rustc-link-arg-bins={a}{}", if a == "-T" { format!("{h}/link.ld") } else { String::new() }); }
    println!("cargo:rerun-if-changed=link.ld");
}
