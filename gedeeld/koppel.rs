/// Gedeeld stuk van build.rs: koppelscript, plaats in het geheugen en vaste opties van de linker.
#[allow(dead_code)] mod plaatsen { include!("plaatsen.rs"); }
fn koppel(script: &str, basis: usize, grens: usize, meer: &[&str]) {
    let hier = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let g = std::path::Path::new(&hier).ancestors().map(|p| p.join("gedeeld")).find(|p| p.join("mod.ld").exists()).expect("map gedeeld/"); let g = g.display();
    for a in [format!("-L{g}"), format!("--defsym=BASIS={basis:#x}"), format!("--defsym=GRENS={grens:#x}"), format!("-T{hier}/{script}"), "--no-dynamic-linker".into(), "--build-id=none".into(), "--fatal-warnings".into()] { println!("cargo:rustc-link-arg-bins={a}"); }
    for f in [script, "build.rs"].iter().chain(meer) { println!("cargo:rerun-if-changed={f}"); }
    for f in ["koppel.rs", "mod.ld", "plaatsen.rs"] { println!("cargo:rerun-if-changed={g}/{f}"); }
}
