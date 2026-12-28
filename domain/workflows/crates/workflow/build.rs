//! Track the embedded first-run catalog.
// stopslop:allow-file unsaid -- Cargo requires this directive to track embedded definitions
fn main() {
    println!("cargo:rerun-if-changed=../../workflow");
}
