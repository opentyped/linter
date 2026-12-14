//! `eslint`: what the one installed here says of these files or directories.
//!
//! ```kdl
//! rule "eslint" "…/eslint.wasm" { run "npx" }
//! layer "page" "ui" { eslint "src" }
//! ```

use kit::{Config, Finding, Project, Result, Rule};
use serde_json::Value;

struct Eslint;

/// What it ends with when all it has to say is what it found.
const FOUND: i32 = 1;

impl Rule for Eslint {
    fn check(config: &Config, project: &Project) -> Result {
        let paths = config.words()?;
        if paths.is_empty() {
            return Err("`eslint` takes what it is to look at".to_owned());
        }
        let paths = paths.iter().map(String::as_str);
        let args: Vec<&str> = std::iter::once("--format=json").chain(paths).collect();
        let mut found = Vec::new();
        for directory in &project.instances {
            let output = project.npm("eslint", &args, directory)?;
            if !matches!(output.status, 0 | FOUND) {
                found.push(kit::failed(directory, "eslint", &output));
                continue;
            }
            let files: Vec<Value> = serde_json::from_str(&output.stdout)
                .map_err(|error| format!("eslint printed something else: {error}"))?;
            found.extend(files.iter().flat_map(|file| {
                let path = file["filePath"].as_str().unwrap_or_default();
                let path = project.from_root(directory, path);
                let messages = file["messages"].as_array().into_iter().flatten();
                messages.filter_map(|message| read(&path, message)).collect::<Vec<_>>()
            }));
        }
        Ok(found)
    }
}

fn read(path: &str, message: &Value) -> Option<Finding> {
    let rule = message["ruleId"].as_str().map(|rule| format!(" ({rule})")).unwrap_or_default();
    let line = message["line"].as_u64().and_then(|line| u32::try_from(line).ok());
    Some(kit::finding(path, line, format!("{}{rule}", message["message"].as_str()?)))
}

kit::rule!(Eslint);
