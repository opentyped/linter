//! `tsc`: what the TypeScript installed here says of the project whose `tsconfig.json` is here.
//!
//! ```kdl
//! rule "tsc" "…/tsc.wasm" { run "node_modules/.bin/tsc" }
//! layer "page" "ui" { tsc }
//! ```

use std::collections::BTreeSet;

use kit::{Config, Finding, Project, Result};

/// What npm installs it as.
const PROGRAM: &str = "node_modules/.bin/tsc";

fn check(_: &Config, project: &Project) -> Result {
    let mut found = Vec::new();
    for directory in &project.instances {
        let args = ["--noEmit", "--pretty", "false", "--listFiles"];
        let output = project.run(PROGRAM, &args, directory)?;
        let errors: Vec<Finding> = output.stdout.lines().filter_map(read).collect();
        if output.status != 0 && errors.is_empty() {
            found.push(kit::failed(directory, "tsc", &output));
        }
        let seen = output.stdout.lines().map(|line| project.from_root(directory, line));
        let seen: BTreeSet<String> = seen.collect();
        // Where it did not run at all, that is what is wrong.
        let ran = output.status == 0 || !errors.is_empty();
        let own = project.sources.iter().filter(|path| ran && is_own(directory, path));
        found.extend(own.filter(|path| !seen.contains(*path)).map(|path| {
            let message = "is not read by `tsc`: it passes whatever it says".to_owned();
            kit::finding(path, None, message).hint("have the `include` of tsconfig.json have it")
        }));
        found.extend(
            errors
                .into_iter()
                .map(|error| Finding { path: project.from_root(directory, &error.path), ..error }),
        );
    }
    Ok(found)
}

/// Whether the file at `path` is in `directory`, and TypeScript.
fn is_own(directory: &str, path: &str) -> bool {
    let inside = path.strip_prefix(directory).is_some_and(|rest| rest.starts_with('/'));
    (inside || directory.is_empty()) && word::matches("*.ts|*.tsx|*.mts|*.cts", path)
}

/// `src/a.ts(3,5): error TS2322: Type …`, or without a place `error TS18003: No inputs …`.
/// What goes on over more lines is indented: the first says what is wrong.
fn read(line: &str) -> Option<Finding> {
    let (place, error) = line.split_once("error TS").filter(|_| !line.starts_with(' '))?;
    let (code, message) = error.split_once(": ")?;
    let message = format!("{message} (TS{code})");
    let Some((path, at)) = place.strip_suffix("): ").and_then(|place| place.rsplit_once('('))
    else {
        return Some(kit::finding("tsconfig.json", None, message));
    };
    let line = at.split(',').next().and_then(|line| line.parse::<u32>().ok());
    Some(kit::finding(path, line, message))
}

kit::rule!(check);
