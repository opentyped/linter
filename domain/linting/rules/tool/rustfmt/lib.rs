//! `rustfmt`: every Rust file of the Cargo workspace here is as rustfmt writes it.
//!
//! ```kdl
//! rule "rustfmt" "…/rustfmt.wasm" { run "cargo fmt" }
//! rustfmt
//! ```

use sdk::{Context, Verdict, programs::Command};

fn check(ctx: &Context) -> Verdict {
    let Context { area, programs, .. } = ctx;
    let mut found = Vec::new();
    for directory in &area.instances {
        let args = ["fmt", "--all", "--check", "--", "--files-with-diff"];
        let run = programs.run(Command::new("cargo", &args, directory))?;
        found.extend(run.unformatted(&area.files, |_| "cargo fmt --all".to_owned()));
    }
    Ok(found)
}

sdk::rule!(check);
