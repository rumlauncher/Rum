//! The program's icon: assets/mark.res, made from mark.rc by `rc /fo mark.res mark.rc`.
fn main() {
    println!("cargo:rerun-if-changed=assets/mark.res");
    println!("cargo:rustc-link-arg-bins={}/assets/mark.res", std::env::var("CARGO_MANIFEST_DIR").expect("cargo says it"));
}
