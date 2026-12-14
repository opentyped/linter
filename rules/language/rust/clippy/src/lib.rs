//! `clippy`: what clippy and the compiler say of the Cargo workspace here. Its arguments are
//! added to `cargo clippy`'s.
//!
//! ```kdl
//! rule "clippy" "…/clippy.wasm" { run "cargo" }
//! clippy "--all-features"
//! ```

use kit::{Config, Finding, Project, Result, Rule};
use serde_json::Value;

struct Clippy;

const COMMAND: [&str; 6] =
    ["clippy", "--workspace", "--all-targets", "--keep-going", "--quiet", "--message-format=json"];

impl Rule for Clippy {
    fn check(config: &Config, project: &Project) -> Result {
        let more = config.words()?;
        let args: Vec<&str> = COMMAND.into_iter().chain(more.iter().map(String::as_str)).collect();
        let mut found = Vec::new();
        for directory in &project.instances {
            let output = project.run("cargo", &args, directory)?;
            let lines = output.stdout.lines().filter(|line| line.starts_with('{'));
            let lines: Vec<Value> = lines
                .map(|line| serde_json::from_str(line).map_err(|error| format!("cargo: {error}")))
                .collect::<Result<_>>()?;
            let messages: Vec<&Value> =
                lines.iter().filter(|line| line["reason"] == "compiler-message").collect();
            let errors = messages.iter().any(|line| line["message"]["level"] == "error");
            // Cargo fails for an error it told, or for something else entirely.
            if output.status != 0 && !errors {
                found.push(kit::failed(directory, "cargo clippy", &output));
            }
            found.extend(read(&messages).map(|finding| Finding {
                path: project.from_root(directory, &finding.path),
                ..finding
            }));
        }
        Ok(found)
    }
}

fn read<'a>(messages: &'a [&Value]) -> impl Iterator<Item = Finding> + 'a {
    let placed = |line: &Value| place(&line["message"]).is_some();
    messages.iter().filter_map(move |line| {
        let message = &line["message"];
        if let Some(span) = place(message) {
            return said(message, span);
        }
        // An error in no place is what stopped the compiler: those before it, which are told
        // already, or something of its own, as the linker failing.
        let told = messages.iter().any(|other| placed(other) && other["target"] == line["target"]);
        let stopped = message["level"] == "error" && !told;
        let text = message["message"].as_str().filter(|_| stopped)?;
        Some(kit::finding("", None, text.to_owned()))
    })
}

/// Where `message` is mostly about.
fn place(message: &Value) -> Option<&Value> {
    message["spans"].as_array()?.iter().find(|span| span["is_primary"] == true)
}

fn said(message: &Value, span: &Value) -> Option<Finding> {
    let code = message["code"]["code"].as_str().map(|code| format!(" ({code})"));
    let text = format!("{}{}", message["message"].as_str()?, code.unwrap_or_default());
    // Help about a place is how to fix it; help about none is a link to the lint.
    let helps = message["children"].as_array().into_iter().flatten();
    let mut helps = helps.filter(|help| help["level"] == "help" && place(help).is_some());
    let hint = helps.find_map(|help| help["message"].as_str().map(str::to_owned));
    let line = span["line_start"].as_u64().and_then(|line| u32::try_from(line).ok());
    Some(Finding { hint, ..kit::finding(span["file_name"].as_str()?, line, text) })
}

kit::rule!(Clippy);
