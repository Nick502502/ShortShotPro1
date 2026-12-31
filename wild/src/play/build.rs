use std::{env, fs, path::Path};
fn main() {
    let h = env::var("CARGO_MANIFEST_DIR").unwrap(); let o = env::var("OUT_DIR").unwrap(); let s = fs::read_to_string(format!("{h}/src/lijst.rs")).unwrap(); let mut r = String::new();
    let mut p = &s[..]; while let Some(i) = p.find(" = 0x") { let n = p[..i].rsplit(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap(); let a = &p[i + 3..]; let e = a.find('(').unwrap(); r += &format!("{n} = {};\n", &a[..e]); p = &a[e..]; }
    fs::write(Path::new(&o).join("camera.ld"), r).unwrap(); println!("cargo:rustc-link-search={o}"); println!("cargo:rustc-link-arg-bins=-L{o}"); println!("cargo:rustc-link-arg-bins=-T{h}/link.ld"); println!("cargo:rustc-link-arg-bins=--build-id=none"); println!("cargo:rerun-if-changed=src/lijst.rs"); println!("cargo:rerun-if-changed=link.ld");
}
