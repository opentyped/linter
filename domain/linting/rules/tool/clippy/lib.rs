//! `clippy`: report Clippy and Rust compiler diagnostics for all targets in a Cargo workspace.
//!
//! ```kdl
//! rule "clippy" "…/clippy.wasm" { run "cargo clippy" }
//! clippy "--all-features"
//! ```
//!
//! The rule runs `cargo clippy --workspace --all-targets` from the repository root or each matched
//! layer directory. It appends any arguments you supply. Findings include the diagnostic code and a
//! suggested fix when available.

use sdk::{
    Context, Finding, Line, Verdict,
    programs::{Command, Run},
};
use serde_json::Value;

const COMMAND: [&str; 6] =
    ["clippy", "--workspace", "--all-targets", "--keep-going", "--quiet", "--message-format=json"];

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, programs, .. } = ctx;
    let more = setting.texts()?;
    let args: Vec<&str> = COMMAND.into_iter().chain(more.iter().map(String::as_str)).collect();
    let mut found = Vec::new();
    for directory in &area.instances {
        let run = programs.run(Command::new("cargo", &args, directory))?;
        let report = Report::parse(&run.printed)?;
        if !report.explains(run.status) {
            found.push(run.failure());
        }
        found.extend(report.messages.iter().filter_map(|m| read(m, &run)));
    }
    Ok(found)
}

#[derive(Default)]
struct Report {
    messages: Vec<Value>,
    finished: Option<bool>,
}

impl Report {
    fn parse(output: &str) -> Result<Self, String> {
        let mut report = Self::default();
        for line in output.lines().map(str::trim_start).filter(|line| line.starts_with('{')) {
            let event: Value =
                serde_json::from_str(line).map_err(|error| format!("cargo: {error}"))?;
            match event["reason"].as_str() {
                Some("compiler-message") => report.diagnostic(event)?,
                Some("build-finished") => report.finished = event["success"].as_bool(),
                _ => (),
            }
        }
        Ok(report)
    }

    fn diagnostic(&mut self, mut event: Value) -> Result<(), String> {
        let message = event["message"].take();
        if !nonempty(&message["message"]) || !nonempty(&message["level"]) {
            return Err("cargo: incomplete compiler diagnostic".to_owned());
        }
        if let Some(span) = place(&message)
            && !nonempty(&span["file_name"])
        {
            return Err("cargo: missing primary file name".to_owned());
        }
        self.messages.push(message);
        Ok(())
    }

    fn explains(&self, status: Option<i32>) -> bool {
        let errors = self.messages.iter().any(|m| m["level"] == "error");
        matches!(
            (status, self.finished, errors),
            (Some(0), Some(true), false) | (Some(101), Some(false), true)
        )
    }
}

fn nonempty(value: &Value) -> bool {
    value.as_str().is_some_and(|text| !text.trim().is_empty())
}

fn read(message: &Value, run: &Run) -> Option<Finding> {
    if let Some(span) = place(message) {
        return said(message, span, run);
    }
    // Linker errors can accompany unrelated warnings on the same target.
    let text = message["message"].as_str().filter(|_| message["level"] == "error")?;
    Some(Finding::at(&run.locate(""), None, text))
}

/// Where `message` is mostly about.
fn place(message: &Value) -> Option<&Value> {
    message["spans"].as_array()?.iter().find(|span| span["is_primary"] == true)
}

fn said(message: &Value, span: &Value, run: &Run) -> Option<Finding> {
    let code = message["code"]["code"].as_str().map(|code| format!(" ({code})"));
    let text = format!("{}{}", message["message"].as_str()?, code.unwrap_or_default());
    // Help about a place is how to fix it; help about none is a link to the lint.
    let helps = message["children"].as_array().into_iter().flatten();
    let mut helps = helps.filter(|help| help["level"] == "help" && place(help).is_some());
    let hint = helps.find_map(|help| help["message"].as_str().map(str::to_owned));
    let line = span["line_start"].as_u64().and_then(|line| u32::try_from(line).ok());
    let path = run.locate(span["file_name"].as_str()?);
    Some(Finding::at(&path, line.map(Line::from), text).hinted(hint))
}

sdk::rule!(check);

#[cfg(test)]
mod tests {
    use super::Report;

    #[test]
    fn a_clean_build_requires_successful_completion() -> Result<(), String> {
        assert!(!Report::parse("")?.explains(Some(0)));
        let clean = Report::parse(r#"{"reason":"build-finished","success":true}"#)?;
        assert!(clean.explains(Some(0)));
        assert!(!clean.explains(None));
        let failed = Report::parse(r#"{"reason":"build-finished","success":false}"#)?;
        assert!(!failed.explains(Some(0)));
        assert!(!failed.explains(Some(101)));
        Ok(())
    }

    #[test]
    fn incomplete_errors_cannot_explain_failure() -> Result<(), String> {
        let broken = r#"{"reason":"compiler-message","message":{"level":"error"}}"#;
        assert!(Report::parse(broken).is_err());
        let report = Report::parse(
            r#"{"reason":"compiler-message","message":{"level":"error","message":"link failed"}}
{"reason":"build-finished","success":false}"#,
        )?;
        assert!(report.explains(Some(101)));
        assert!(!report.explains(None));
        Ok(())
    }
}
