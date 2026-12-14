//! `tsc`: what the TypeScript installed here says of the project whose `tsconfig.json` is here.
//!
//! ```kdl
//! rule "tsc" "…/tsc.wasm" { run "npx" }
//! layer "page" "ui" { tsc }
//! ```

use kit::{Config, Finding, Project, Result, Rule};

struct Tsc;

impl Rule for Tsc {
    fn check(_: &Config, project: &Project) -> Result {
        let mut found = Vec::new();
        for directory in &project.instances {
            let args = ["--noEmit", "--pretty", "false"];
            let output = project.npm("tsc", &args, directory)?;
            let errors: Vec<Finding> = output.stdout.lines().filter_map(read).collect();
            if output.status != 0 && errors.is_empty() {
                found.push(kit::failed(directory, "tsc", &output));
            }
            found.extend(
                errors.into_iter().map(|error| Finding {
                    path: project.from_root(directory, &error.path),
                    ..error
                }),
            );
        }
        Ok(found)
    }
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

kit::rule!(Tsc);
