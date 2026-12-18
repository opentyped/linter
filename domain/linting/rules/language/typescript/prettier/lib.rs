//! `prettier`: these files or directories are as the Prettier installed here writes them.
//!
//! ```kdl
//! rule "prettier" "…/prettier.wasm" { run "node_modules/.bin/prettier" }
//! layer "page" "ui" { prettier "src" }
//! ```

use sdk::{Finding, Place, Programs, Repository, Setting, Verdict, programs::Command};

/// What Prettier ends with when all it has to say is which files differ.
const DIFFER: i32 = 1;

/// What npm installs it as.
const PROGRAM: &str = "node_modules/.bin/prettier";

fn check(setting: &Setting, place: &Place, _: &Repository, programs: &Programs) -> Verdict {
    let paths = setting.texts()?;
    if paths.is_empty() {
        return Err("`prettier` takes what it is to look at".into());
    }
    let paths = paths.iter().map(String::as_str);
    let args: Vec<&str> = std::iter::once("--list-different").chain(paths).collect();
    let mut found = Vec::new();
    for directory in &place.instances {
        let run = programs.run(Command::new(PROGRAM, &args, directory))?;
        if !matches!(run.status, Some(0 | DIFFER)) {
            found.push(run.failure());
        }
        let files = run.printed.lines().filter(|line| !line.is_empty());
        let wrong = |path| {
            let command = format!("{PROGRAM} --write {path}");
            Finding::unformatted(&run.locate(path), command)
        };
        found.extend(files.map(wrong));
    }
    Ok(found)
}

sdk::rule!(check);
