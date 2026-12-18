//! `tsc`: what the TypeScript installed here says of the project whose `tsconfig.json` is here.
//!
//! ```kdl
//! rule "tsc" "…/tsc.wasm" { run "node_modules/.bin/tsc" }
//! layer "page" "ui" { tsc }
//! ```

use std::collections::BTreeSet;

use sdk::{Config, Finding, Line, Output, Path, Project, Verdict};

/// What npm installs it as.
const PROGRAM: &str = "node_modules/.bin/tsc";

fn check(_: &Config, project: &Project) -> Verdict {
    let mut found = Vec::new();
    for directory in &project.layer.instances {
        let args = ["--noEmit", "--pretty", "false", "--listFiles"];
        let output = project.run(PROGRAM, &args, directory)?;
        let errors: Vec<Finding> =
            output.stdout.lines().filter_map(|line| read(line, &output)).collect();
        if output.status != 0 && errors.is_empty() {
            found.push(output.failed("tsc"));
        }
        let seen = output.stdout.lines().map(|line| output.path(line));
        let seen: BTreeSet<Path> = seen.collect();
        // Where it did not run at all, that is what is wrong.
        let ran = output.status == 0 || !errors.is_empty();
        let own = project.code().filter(|file| ran && is_own(directory, file.path));
        found.extend(own.filter(|file| !seen.contains(file.path)).map(|file| {
            let message = "is not read by `tsc`: it passes whatever it says".to_owned();
            Finding::at(file.path, None, message)
                .hint("have the `include` of tsconfig.json have it")
        }));
        found.extend(errors);
    }
    Ok(found)
}

/// Whether the file at `path` is in `directory`, and TypeScript.
fn is_own(directory: &Path, path: &Path) -> bool {
    path.inside(directory).is_some() && word::matches("*.ts|*.tsx|*.mts|*.cts", path.text())
}

/// `src/a.ts(3,5): error TS2322: Type …`, or without a place `error TS18003: No inputs …`.
/// What goes on over more lines is indented: the first says what is wrong.
fn read(line: &str, output: &Output) -> Option<Finding> {
    let (place, error) = line.split_once("error TS").filter(|_| !line.starts_with(' '))?;
    let (code, message) = error.split_once(": ")?;
    let message = format!("{message} (TS{code})");
    let Some((path, at)) = place.strip_suffix("): ").and_then(|place| place.rsplit_once('('))
    else {
        return Some(Finding::at(&output.path("tsconfig.json"), None, message));
    };
    let line = at.split(',').next().and_then(|line| line.parse::<u32>().ok());
    Some(Finding::at(&output.path(path), line.map(Line::from), message))
}

sdk::rule!(check);
