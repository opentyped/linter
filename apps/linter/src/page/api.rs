//! HTTP transport. Domain validation and execution are shared with the CLI and MCP.
mod architecture;
mod catalog;
mod run;
mod tools;

use anyhow::{Result, bail, ensure};
use download::Cache;
use serde_json::Value;
use std::{io::Read as _, path::Path};
use tiny_http::{Method, Request};
use toolbox::Toolbox;

pub(super) struct Api<'a> {
    pub directory: &'a Path,
    pub cache: &'a Cache,
    tools: Toolbox,
}

impl<'a> Api<'a> {
    pub(super) fn new(directory: &'a Path, cache: &'a Cache) -> Self {
        let tools = Toolbox::new(Some(directory.to_owned()), cache.clone());
        Self { directory, cache, tools }
    }

    pub(super) fn answer(&self, request: &mut Request) -> Result<Value> {
        let body = payload(request)?;
        let method = request.method();
        let path = request.url().trim_start_matches("/api/");
        let (resource, tail) = path.split_once('/').unwrap_or((path, ""));
        match resource {
            "tools" => tools::answer(&self.tools, method, tail, body),
            "architecture" if tail.is_empty() && *method == Method::Get => {
                architecture::read(self.directory, self.cache)
            }
            "catalog" => catalog::answer(self.directory, method, tail),
            "run" if *method == Method::Post => run::answer(self.directory, tail, body),
            _ => bail!("unknown API route"),
        }
    }
}

fn payload(request: &mut Request) -> Result<Value> {
    const MAX: u64 = 2 * 1024 * 1024;
    if *request.method() == Method::Get {
        return Ok(Value::Null);
    }
    let mut bytes = Vec::new();
    request.as_reader().take(MAX + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= MAX, "request exceeds 2 MiB");
    if bytes.is_empty() && *request.method() == Method::Delete {
        Ok(Value::Null)
    } else {
        Ok(serde_json::from_slice(&bytes)?)
    }
}
