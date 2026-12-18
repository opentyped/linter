//! `rustfmt`: every Rust file of the Cargo workspace here is as rustfmt writes it.
//!
//! ```kdl
//! rule "rustfmt" "…/rustfmt.wasm" { run "cargo fmt" }
//! rustfmt
//! ```

use sdk::{Config, Finding, Place, Project, Verdict};

fn check(_: &Config, place: &Place, project: &Project) -> Verdict {
    let mut found = Vec::new();
    for directory in &place.instances {
        let args = ["fmt", "--all", "--check", "--", "--files-with-diff"];
        let output = project.run("cargo", &args, directory)?;
        let files: Vec<&str> = output.stdout.lines().filter(|line| !line.is_empty()).collect();
        if output.status != 0 && files.is_empty() {
            found.push(output.failed("cargo fmt --check"));
        }
        let wrong = |path| {
            let path = output.path(path);
            Finding::unformatted(&path, "cargo fmt --all")
        };
        found.extend(files.into_iter().map(wrong));
    }
    Ok(found)
}

sdk::rule!(check);
