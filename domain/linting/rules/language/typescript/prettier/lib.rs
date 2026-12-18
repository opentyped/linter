//! `prettier`: these files or directories are as the Prettier installed here writes them.
//!
//! ```kdl
//! rule "prettier" "…/prettier.wasm" { run "node_modules/.bin/prettier" }
//! layer "page" "ui" { prettier "src" }
//! ```

use sdk::{Command, Config, Finding, Place, Programs, Repository, Verdict};

/// What Prettier ends with when all it has to say is which files differ.
const DIFFER: i32 = 1;

/// What npm installs it as.
const PROGRAM: &str = "node_modules/.bin/prettier";

fn check(config: &Config, place: &Place, _: &Repository, programs: &Programs) -> Verdict {
    let paths = config.words()?;
    if paths.is_empty() {
        return Err("`prettier` takes what it is to look at".into());
    }
    let paths = paths.iter().map(String::as_str);
    let args: Vec<&str> = std::iter::once("--list-different").chain(paths).collect();
    let mut found = Vec::new();
    for directory in &place.instances {
        let exit = programs.run(Command::new(PROGRAM, &args, directory))?;
        if !matches!(exit.status, Some(0 | DIFFER)) {
            found.push(exit.failure());
        }
        let files = exit.printed.lines().filter(|line| !line.is_empty());
        let wrong = |path| {
            let command = format!("{PROGRAM} --write {path}");
            Finding::unformatted(&exit.locate(path), command)
        };
        found.extend(files.map(wrong));
    }
    Ok(found)
}

sdk::rule!(check);
