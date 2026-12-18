//! `rustfmt`: every Rust file of the Cargo workspace here is as rustfmt writes it.
//!
//! ```kdl
//! rule "rustfmt" "…/rustfmt.wasm" { run "cargo fmt" }
//! rustfmt
//! ```

use sdk::{Finding, Place, Programs, Repository, Setting, Verdict, programs::Command};

fn check(_: &Setting, place: &Place, _: &Repository, programs: &Programs) -> Verdict {
    let mut found = Vec::new();
    for directory in &place.instances {
        let args = ["fmt", "--all", "--check", "--", "--files-with-diff"];
        let run = programs.run(Command::new("cargo", &args, directory))?;
        let files: Vec<&str> = run.printed.lines().filter(|line| !line.is_empty()).collect();
        if run.failed() && files.is_empty() {
            found.push(run.failure());
        }
        let wrong = |path| {
            let path = run.locate(path);
            Finding::unformatted(&path, "cargo fmt --all")
        };
        found.extend(files.into_iter().map(wrong));
    }
    Ok(found)
}

sdk::rule!(check);
