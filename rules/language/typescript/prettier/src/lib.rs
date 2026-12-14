//! `prettier`: these files or directories are as the Prettier installed here writes them.
//!
//! ```kdl
//! rule "prettier" "…/prettier.wasm" { run "npx" }
//! layer "page" "ui" { prettier "src" }
//! ```

use kit::{Config, Project, Result, Rule};

struct Prettier;

/// What Prettier ends with when all it has to say is which files differ.
const DIFFER: i32 = 1;

impl Rule for Prettier {
    fn check(config: &Config, project: &Project) -> Result {
        let paths = config.words()?;
        if paths.is_empty() {
            return Err("`prettier` takes what it is to look at".to_owned());
        }
        let paths = paths.iter().map(String::as_str);
        let args: Vec<&str> = std::iter::once("--list-different").chain(paths).collect();
        let mut found = Vec::new();
        for directory in &project.instances {
            let output = project.npm("prettier", &args, directory)?;
            if !matches!(output.status, 0 | DIFFER) {
                found.push(kit::failed(directory, "prettier", &output));
            }
            let files = output.stdout.lines().filter(|line| !line.is_empty());
            let wrong = |path| {
                let command = format!("npx prettier --write {path}");
                kit::unformatted(&project.from_root(directory, path), command)
            };
            found.extend(files.map(wrong));
        }
        Ok(found)
    }
}

kit::rule!(Prettier);
