//! `rustfmt`: every Rust file of the Cargo workspace here is as rustfmt writes it.
//!
//! ```kdl
//! rule "rustfmt" "…/rustfmt.wasm" { run "cargo" }
//! rustfmt
//! ```

use kit::{Config, Project, Result, Rule};

struct Rustfmt;

impl Rule for Rustfmt {
    fn check(_: &Config, project: &Project) -> Result {
        let mut found = Vec::new();
        for directory in &project.instances {
            let args = ["fmt", "--all", "--check", "--", "--files-with-diff"];
            let output = project.run("cargo", &args, directory)?;
            let files: Vec<&str> = output.stdout.lines().filter(|line| !line.is_empty()).collect();
            if output.status != 0 && files.is_empty() {
                found.push(kit::failed(directory, "cargo fmt --check", &output));
            }
            let wrong = |path| {
                let path = project.from_root(directory, path);
                kit::unformatted(&path, "cargo fmt --all".to_owned())
            };
            found.extend(files.into_iter().map(wrong));
        }
        Ok(found)
    }
}

kit::rule!(Rustfmt);
