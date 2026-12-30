/// Shipped files are compiled into the binary. Cargo does not notice new ones by itself.
fn main() {
    println!("cargo::rerun-if-changed=skills");
    println!("cargo::rerun-if-changed=harnesses");
}
