//! `eslint`: what the one installed here says of these files or directories.
//!
//! ```kdl
//! rule "eslint" "…/eslint.wasm" { run "node_modules/.bin/eslint" }
//! layer "page" "ui" { eslint "src" }
//! ```

use sdk::{Finding, Line, Path, Place, Programs, Repository, Setting, Verdict, programs::Command};
use serde_json::Value;

/// What it ends with when all it has to say is what it found.
const FOUND: i32 = 1;

/// What npm installs it as.
const PROGRAM: &str = "node_modules/.bin/eslint";

fn check(setting: &Setting, place: &Place, _: &Repository, programs: &Programs) -> Verdict {
    let paths = setting.texts()?;
    if paths.is_empty() {
        return Err("`eslint` takes what it is to look at".into());
    }
    let paths = paths.iter().map(String::as_str);
    let args: Vec<&str> = std::iter::once("--format=json").chain(paths).collect();
    let mut found = Vec::new();
    for directory in &place.instances {
        let run = programs.run(Command::new(PROGRAM, &args, directory))?;
        if !matches!(run.status, Some(0 | FOUND)) {
            found.push(run.failure());
            continue;
        }
        let files: Vec<Value> = serde_json::from_str(&run.printed)
            .map_err(|error| format!("eslint printed something else: {error}"))?;
        found.extend(files.iter().flat_map(|file| {
            let path = file["filePath"].as_str().unwrap_or_default();
            let path = run.locate(path);
            let messages = file["messages"].as_array().into_iter().flatten();
            messages.filter_map(|message| read(&path, message)).collect::<Vec<_>>()
        }));
    }
    Ok(found)
}

fn read(path: &Path, message: &Value) -> Option<Finding> {
    let rule = message["ruleId"].as_str().map(|rule| format!(" ({rule})")).unwrap_or_default();
    let line = message["line"].as_u64().and_then(|line| u32::try_from(line).ok());
    Some(Finding::at(path, line.map(Line::from), format!("{}{rule}", message["message"].as_str()?)))
}

sdk::rule!(check);
