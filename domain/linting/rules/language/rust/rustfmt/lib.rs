//! `rustfmt`: every Rust file of the Cargo workspace here is as rustfmt writes it.
//!
//! ```kdl
//! rule "rustfmt" "…/rustfmt.wasm" { run "cargo fmt" }
//! rustfmt
//! ```

use sdk::{Command, Config, Finding, Place, Programs, Repository, Verdict};

fn check(_: &Config, place: &Place, _: &Repository, programs: &Programs) -> Verdict {
    let mut found = Vec::new();
    for directory in &place.instances {
        let args = ["fmt", "--all", "--check", "--", "--files-with-diff"];
        let exit = programs.run(Command::new("cargo", &args, directory))?;
        let files: Vec<&str> = exit.printed.lines().filter(|line| !line.is_empty()).collect();
        if exit.failed() && files.is_empty() {
            found.push(exit.failure());
        }
        let wrong = |path| {
            let path = exit.locate(path);
            Finding::unformatted(&path, "cargo fmt --all")
        };
        found.extend(files.into_iter().map(wrong));
    }
    Ok(found)
}

sdk::rule!(check);
