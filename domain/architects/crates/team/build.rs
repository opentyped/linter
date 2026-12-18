//! The architects and their skills are built into the program: one added, changed or taken away builds it again.

// linter:allow-file unsaid -- it speaks to the tool that builds it, by its name
fn main() {
    for directory in ["../../agents", "../../skills"] {
        println!("cargo::rerun-if-changed={directory}");
    }
}
