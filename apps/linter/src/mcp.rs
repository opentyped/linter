//! The same commands for agents, over the Model Context Protocol: one JSON-RPC message on
//! each line of standard input and output.

use std::io::{BufRead as _, stdin};

use anyhow::{Context as _, Result};
use repo::Repo;
use serde_json::{Value, json};

use crate::{graph::Ask, output};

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
    json!([
        tool(
            "check",
            "What in the repository is not as its arch.spec says, and how to fix it",
            json!({}),
            &[]
        ),
        tool(
            "find",
            "Declarations by name: words in any order, or a glob",
            json!({ "query": { "type": "string" }, "max": { "type": "integer" } }),
            &["query"],
        ),
        tool(
            "show",
            "What a file or declaration names, and what names it",
            json!({ "name": { "type": "string", "description": "A path, a name, or path:name" } }),
            &["name"],
        ),
        tool("clusters", "Files that belong together by what they name", json!({}), &[]),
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
    let repo = open()?;
    let lock = repo.locked()?;
    if name == "check" {
        let mut found = repo.check(&lock)?.findings;
        if let Some(seen) = repo.seen()? {
            seen.know(&mut found);
        }
        return Ok(serde_json::to_value(found)?);
    }
    let arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let ask: Ask = serde_json::from_value(json!({ name: arguments }))?;
    ask.answer(&repo.graph(&lock)?)
}
