use anyhow::{Result, bail};
use serde::Deserialize;
use serde_json::Value;
use std::path::Path;
use workflow::Project;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Start {
    name: String,
    request: String,
    mode: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Mark {
    run: i64,
    position: usize,
    status: String,
    note: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Apply {
    run: i64,
}

pub(super) fn answer(directory: &Path, path: &str, body: Value) -> Result<Value> {
    let mut project = Project::open(directory)?;
    let result = match path {
        "start" => {
            let Start { name, request, mode } = serde_json::from_value(body)?;
            project.start(&name, request, mode.unwrap_or_else(|| "full".into()))?
        }
        "mark" => {
            let Mark { run, position, status, note } = serde_json::from_value(body)?;
            project.mark((run, position), &status, note, true)?
        }
        "apply" => {
            let Apply { run } = serde_json::from_value(body)?;
            project.apply(run)?;
            project.status(Some(run))?
        }
        _ => bail!("unknown run command"),
    };
    Ok(serde_json::to_value(result)?)
}
