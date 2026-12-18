//! `tsc`: what the TypeScript installed here says of the project whose `tsconfig.json` is here.
//!
//! ```kdl
//! rule "tsc" "…/tsc.wasm" { run "node_modules/.bin/tsc" }
//! layer "page" "ui" { tsc }
//! ```

use std::collections::BTreeSet;

use sdk::{
    Finding, Line, Path, Place, Programs, Repository, Setting, Verdict,
    pattern::Subject,
    programs::{Command, Run},
};

/// What npm installs it as.
const PROGRAM: &str = "node_modules/.bin/tsc";

fn check(_: &Setting, place: &Place, _: &Repository, programs: &Programs) -> Verdict {
    let mut found = Vec::new();
    for directory in &place.instances {
        let args = ["--noEmit", "--pretty", "false", "--listFiles"];
        let run = programs.run(Command::new(PROGRAM, &args, directory))?;
        let errors: Vec<Finding> =
            run.printed.lines().filter_map(|line| read(line, &run)).collect();
        if run.failed() && errors.is_empty() {
            found.push(run.failure());
        }
        let seen = run.printed.lines().map(|line| run.locate(line));
        let seen: BTreeSet<Path> = seen.collect();
        // Where it did not run at all, that is what is wrong.
        let ran = !run.failed() || !errors.is_empty();
        let own = place.sources.iter().filter(|path| ran && is_own(directory, path));
        found.extend(own.filter(|path| !seen.contains(*path)).map(|path| {
            let message = "is not read by `tsc`: it passes whatever it says".to_owned();
            Finding::at(path, None, message).hint("have the `include` of tsconfig.json have it")
        }));
        found.extend(errors);
    }
    Ok(found)
}

/// Whether the file at `path` is in `directory`, and TypeScript.
fn is_own(directory: &Path, path: &Path) -> bool {
    path.inside(directory).is_some() && path.text().is_named("*.ts|*.tsx|*.mts|*.cts")
}

/// `src/a.ts(3,5): error TS2322: Type …`, or without a place `error TS18003: No inputs …`.
/// What goes on over more lines is indented: the first says what is wrong.
fn read(line: &str, run: &Run) -> Option<Finding> {
    let (place, error) = line.split_once("error TS").filter(|_| !line.starts_with(' '))?;
    let (code, message) = error.split_once(": ")?;
    let message = format!("{message} (TS{code})");
    let Some((path, at)) = place.strip_suffix("): ").and_then(|place| place.rsplit_once('('))
    else {
        return Some(Finding::at(&run.locate("tsconfig.json"), None, message));
    };
    let line = at.split(',').next().and_then(|line| line.parse::<u32>().ok());
    Some(Finding::at(&run.locate(path), line.map(Line::from), message))
}

sdk::rule!(check);
