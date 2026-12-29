//! `prettier`: find files that the project’s Prettier configuration would reformat.
//!
//! ```kdl
//! rule "prettier" "…/prettier.wasm" { run "node_modules/.bin/prettier" }
//! layer "page" "ui" { prettier "src" }
//! ```
//!
//! Give at least one file or directory relative to the repository root or each matched layer
//! directory. The local Prettier installation checks these paths with `--list-different`. Run
//! Prettier with `--write` on the reported files to format them.

use sdk::{Context, Verdict, programs::Command};

/// What npm installs it as.
const PROGRAM: &str = "node_modules/.bin/prettier";

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, programs, .. } = ctx;
    let paths = setting.texts()?;
    if paths.is_empty() {
        return Err("`prettier` takes what it is to look at".into());
    }
    let paths = paths.iter().map(String::as_str);
    let args: Vec<&str> = std::iter::once("--list-different").chain(paths).collect();
    let mut found = Vec::new();
    for directory in &area.instances {
        let run = programs.run(Command::new(PROGRAM, &args, directory))?;
        found.extend(run.unformatted(&area.files, fix));
    }
    Ok(found)
}

fn fix(path: &str) -> String {
    let quoted = path.replace('\'', "'\\''");
    format!("{PROGRAM} --write -- '{quoted}'")
}

sdk::rule!(check);
