//! `eslint`: report `ESLint` errors and warnings for the specified files and directories.
//!
//! ```kdl
//! rule "eslint" "…/eslint.wasm" { run "node_modules/.bin/eslint" }
//! layer "page" "ui" { eslint "src" }
//! ```
//!
//! Give at least one path relative to the repository root or each matched layer directory. The rule
//! runs the local `ESLint` installation and includes the line and rule ID when available.

use sdk::{Context, Finding, Line, Path, Verdict, programs::Command};
use serde::Deserialize;

/// What it ends with when all it has to say is what it found.
const FOUND: i32 = 1;

/// What npm installs it as.
const PROGRAM: &str = "node_modules/.bin/eslint";

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, programs, .. } = ctx;
    let paths = setting.texts()?;
    if paths.is_empty() {
        return Err("`eslint` takes what it is to look at".into());
    }
    let paths = paths.iter().map(String::as_str);
    let args: Vec<&str> = std::iter::once("--format=json").chain(paths).collect();
    let mut found = Vec::new();
    for directory in &area.instances {
        let run = programs.run(Command::new(PROGRAM, &args, directory))?;
        if !matches!(run.status, Some(0 | FOUND)) {
            found.push(run.failure());
            continue;
        }
        let diagnostics = report(&run)?;
        if run.failed() && diagnostics.is_empty() {
            found.push(run.failure());
        }
        found.extend(diagnostics);
    }
    Ok(found)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileReport {
    file_path: String,
    messages: Vec<Diagnostic>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Diagnostic {
    rule_id: Option<String>,
    line: Option<u32>,
    message: String,
}

fn report(run: &sdk::programs::Run) -> Verdict {
    let files: Vec<FileReport> = serde_json::from_str(&run.printed)
        .map_err(|error| format!("invalid eslint report: {error}"))?;
    let mut found = Vec::new();
    for file in files {
        if file.file_path.trim().is_empty() {
            return Err("eslint reported an empty file path".into());
        }
        let path = run.locate(&file.file_path);
        for message in file.messages {
            found.push(message.finding(&path)?);
        }
    }
    Ok(found)
}

impl Diagnostic {
    fn finding(self, path: &Path) -> Result<Finding, sdk::Refusal> {
        if self.message.trim().is_empty() {
            return Err("eslint reported an empty diagnostic".into());
        }
        let rule = self.rule_id.map(|rule| format!(" ({rule})")).unwrap_or_default();
        Ok(Finding::at(path, self.line.map(Line::from), format!("{}{rule}", self.message)))
    }
}

sdk::rule!(check);

#[cfg(test)]
mod tests {
    use super::FileReport;

    #[test]
    fn every_file_and_diagnostic_must_be_readable() {
        for text in ["[{}]", r#"[{"filePath":"a","messages":[{}]}]"#] {
            assert!(serde_json::from_str::<Vec<FileReport>>(text).is_err());
        }
    }
}
