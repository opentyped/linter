use anyhow::{Context as _, Result, bail};
use serde_json::Value;
use std::path::Path;
use tiny_http::Method;
use workflow::Project;

pub(super) fn answer(directory: &Path, method: &Method, path: &str) -> Result<Value> {
    let mut project = Project::open(directory)?;
    match method {
        Method::Get if path.is_empty() => project.overview(),
        Method::Delete => {
            let (kind, id) = path.split_once('/').context("expected kind/id")?;
            project.edit(kind, id, None)
        }
        _ => bail!("unknown catalog request"),
    }
}
