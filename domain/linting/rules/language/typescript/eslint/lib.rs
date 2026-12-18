//! `eslint`: what the one installed here says of these files or directories.
//!
//! ```kdl
//! rule "eslint" "…/eslint.wasm" { run "node_modules/.bin/eslint" }
//! layer "page" "ui" { eslint "src" }
//! ```

use sdk::{Command, Config, Finding, Line, Path, Place, Project, Verdict};
use serde_json::Value;

/// What it ends with when all it has to say is what it found.
const FOUND: i32 = 1;

/// What npm installs it as.
const PROGRAM: &str = "node_modules/.bin/eslint";

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let paths = config.words()?;
    if paths.is_empty() {
        return Err("`eslint` takes what it is to look at".into());
    }
    let paths = paths.iter().map(String::as_str);
    let args: Vec<&str> = std::iter::once("--format=json").chain(paths).collect();
    let mut found = Vec::new();
    for directory in &place.instances {
        let exit = project.run(Command::new(PROGRAM, &args, directory))?;
        if !matches!(exit.status, 0 | FOUND) {
            found.push(exit.failure("eslint"));
            continue;
        }
        let files: Vec<Value> = serde_json::from_str(&exit.printed)
            .map_err(|error| format!("eslint printed something else: {error}"))?;
        found.extend(files.iter().flat_map(|file| {
            let path = file["filePath"].as_str().unwrap_or_default();
            let path = exit.locate(path);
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
