// Hace que Rust vuelva a compilar cuando agregas una migración nueva
fn main() {
    println!("cargo:rerun-if-changed=migrations");
    println!("cargo:rerun-if-changed=static");
}
