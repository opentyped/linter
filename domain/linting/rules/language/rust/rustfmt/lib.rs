//! `rustfmt`: every Rust file of the Cargo workspace here is as rustfmt writes it.
//!
//! ```kdl
//! rule "rustfmt" "…/rustfmt.wasm" { run "cargo fmt" }
//! rustfmt
//! ```

use sdk::{Config, Project, Result};

fn check(_: &Config, project: &Project) -> Result {
    let mut found = Vec::new();
    for directory in &project.instances {
        let args = ["fmt", "--all", "--check", "--", "--files-with-diff"];
        let output = sdk::programs::run("cargo", &args, directory)?;
        let files: Vec<&str> = output.stdout.lines().filter(|line| !line.is_empty()).collect();
        if output.status != 0 && files.is_empty() {
            found.push(sdk::failed(directory, "cargo fmt --check", &output));
        }
        let wrong = |path| {
            let path = sdk::programs::from_root(directory, path);
            sdk::unformatted(&path, "cargo fmt --all".to_owned())
        };
        found.extend(files.into_iter().map(wrong));
    }
    Ok(found)
}

sdk::rule!(check);
