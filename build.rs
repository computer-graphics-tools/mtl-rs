//! Links the Metal framework.

fn main() {
    println!("cargo:rustc-link-lib=framework=Metal");
}
