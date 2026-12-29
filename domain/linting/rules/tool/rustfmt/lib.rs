//! `rustfmt`: find Rust files that rustfmt would change across the Cargo workspace.
//!
//! ```kdl
//! rule "rustfmt" "…/rustfmt.wasm" { run "cargo fmt" }
//! rustfmt
//! ```
//!
//! The rule runs `cargo fmt --all --check` from the repository root or each matched layer
//! directory. Run `cargo fmt --all` there to apply the formatting.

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
