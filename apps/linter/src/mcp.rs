//! The same commands for agents, over the Model Context Protocol: one JSON-RPC message on
//! each line of standard input and output.

use std::io::{BufRead as _, stdin};

use anyhow::{Context as _, Result, bail};
use repo::Repo;
use serde_json::{Value, json};

use crate::{graph::Ask, output, place};

/// The protocol's version these messages are of.
const VERSION: &str = "2025-06-18";

/// Answers until the input ends. `open` is called for each question: the code and the spec
/// change between them.
pub(crate) fn serve(open: impl Fn() -> Result<Repo>) -> Result<()> {
    for line in stdin().lock().lines() {
        let message: Value = match serde_json::from_str(&line?) {
            Ok(message) => message,
            Err(error) => {
                reply(&Value::Null, &failure(-32700, &error.to_string()));
                continue;
            }
        };
        // Without an id it is a notification: nothing is answered.
        let Some(id) = message.get("id") else { continue };
        let answer = match message["method"].as_str().unwrap_or_default() {
            "initialize" => success(&json!({
                "protocolVersion": VERSION,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "linter", "version": env!("CARGO_PKG_VERSION") },
            })),
            "ping" => success(&json!({})),
            "tools/list" => success(&json!({ "tools": tools() })),
            "tools/call" => success(&call(&open, &message["params"])),
            other => failure(-32601, &format!("no method `{other}`")),
        };
        reply(id, &answer);
    }
    Ok(())
}

fn reply(id: &Value, answer: &Value) {
    let mut reply = answer.clone();
    reply["jsonrpc"] = json!("2.0");
    reply["id"] = id.clone();
    output::line(&reply.to_string());
}

fn success(result: &Value) -> Value {
    json!({ "result": result })
}

fn failure(code: i32, message: &str) -> Value {
    json!({ "error": { "code": code, "message": message } })
}

fn tools() -> Value {
    let tool = |name: &str, description: &str, properties: Value, required: &[&str]| {
        let schema = json!({
            "type": "object", "properties": properties, "required": required,
        });
        json!({ "name": name, "description": description, "inputSchema": schema })
    };
    let text = json!({ "type": "string" });
    json!([
        tool(
            "place",
            "Before writing or moving a file: the layers it is in, what it may use there, and \
             every rule it is held to. The file need not exist",
            json!({ "path": text }),
            &["path"],
        ),
        tool(
            "check",
            "After changing files: what in them is not as arch.spec says, and how to fix it",
            json!({ "paths": {
                "type": "array", "items": text,
                "description": "Files or directories. All of it without them",
            } }),
            &[],
        ),
        tool(
            "find",
            "Declarations by name: words in any order, or a glob",
            json!({ "query": text, "max": { "type": "integer" } }),
            &["query"],
        ),
        tool(
            "show",
            "What a file or declaration names, and every place that names it, to the line",
            json!({ "name": { "type": "string", "description": "A path, a name, or path:name" } }),
            &["name"],
        ),
    ])
}

/// The result of a tool; its failure is one too, for the agent to read.
fn call(open: &impl Fn() -> Result<Repo>, params: &Value) -> Value {
    let answer = run(open, params);
    let text = match &answer {
        Ok(answer) => answer.to_string(),
        Err(error) => format!("{error:#}"),
    };
    json!({ "content": [{ "type": "text", "text": text }], "isError": answer.is_err() })
}

fn run(open: &impl Fn() -> Result<Repo>, params: &Value) -> Result<Value> {
    let name = params["name"].as_str().context("which tool?")?;
    let arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let repo = open()?;
    Ok(match name {
        "place" => {
            let path = arguments["path"].as_str().context("`place` takes a `path`")?;
            place::answer(&repo, path)?
        }
        "check" => {
            let mut found = repo.judge()?.findings;
            let paths = arguments.get("paths").cloned().unwrap_or_else(|| json!([]));
            let paths: Vec<String> = serde_json::from_value(paths)?;
            let paths = paths.iter().map(|path| repo.existing(path)).collect::<Result<Vec<_>>>()?;
            found.narrow(&paths);
            // What is known or let off is nothing to do about.
            json!({ "findings": found.findings, "known": found.known.len() })
        }
        "find" | "show" => {
            let ask: Ask = serde_json::from_value(json!({ name: arguments }))?;
            ask.answer(&repo.graph(&repo.locked()?)?)?
        }
        other => bail!("there is no tool `{other}`"),
    })
}
