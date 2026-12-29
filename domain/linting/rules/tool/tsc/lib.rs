//! `tsc`: report TypeScript errors and source files the compiler skips.
//!
//! ```kdl
//! rule "tsc" "…/tsc.wasm" { run "node_modules/.bin/tsc" }
//! layer "page" "ui" { tsc }
//! ```
//!
//! The rule runs the local `tsc` with `--noEmit` and `--listFiles` from the repository root or each
//! matched layer directory. It checks the compiler’s file list for every non-test `.ts`, `.tsx`,
//! `.mts` and `.cts` source file there. Update `include` in `tsconfig.json` to cover missing files.

use std::collections::BTreeSet;

use sdk::{
    Context, Finding, Line, Path, Verdict,
    name::Bearer,
    programs::{Command, Run},
};

/// What npm installs it as.
const PROGRAM: &str = "node_modules/.bin/tsc";

fn check(ctx: &Context) -> Verdict {
    let Context { area, programs, .. } = ctx;
    let mut found = Vec::new();
    for directory in &area.instances {
        let args = ["--noEmit", "--pretty", "false", "--listFiles"];
        let run = programs.run(Command::new(PROGRAM, &args, directory))?;
        let errors: Vec<Finding> =
            run.printed.lines().filter_map(|line| read(line, &run)).collect();
        if !matches!(run.status, Some(0..=2)) || (run.failed() && errors.is_empty()) {
            found.extend(errors);
            found.push(run.failure());
            continue;
        }
        let seen = run
            .printed
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with(' ') && !line.contains("error TS"))
            .map(|line| run.locate(line.trim_start_matches("./")));
        let seen: BTreeSet<Path> = seen.collect();
        if run.failed() && seen.is_empty() {
            found.extend(errors);
            continue;
        }
        let own = area.sources.iter().filter(|path| is_own(directory, path));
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
    let code = code.parse::<u32>().ok()?;
    if message.trim().is_empty() {
        return None;
    }
    let message = format!("{message} (TS{code})");
    if place.is_empty() {
        return Some(Finding::at(&run.locate("tsconfig.json"), None, message));
    }
    let (path, at) = place.strip_suffix("): ")?.rsplit_once('(')?;
    let (line, column) = at.split_once(',')?;
    let line = line.parse::<u32>().ok()?;
    if path.is_empty() || line == 0 || column.parse::<u32>().ok()? == 0 {
        return None;
    }
    Some(Finding::at(&run.locate(path), Line::from(line), message))
}

sdk::rule!(check);
