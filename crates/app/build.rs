// Recompilar cuando cambian los textos: `rust-embed` y `fl!` los leen al compilar.
fn main() {
    println!("cargo:rerun-if-changed=i18n");
    println!("cargo:rerun-if-changed=i18n.toml");
}
