//! The program, asked as an agent does, of a repository of its own.

use std::{
    fs::{create_dir_all, remove_dir_all, write},
    io::{BufRead as _, BufReader, Lines, Write as _},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

use anyhow::{Context as _, Result};
use git2::Repository;
use serde_json::{Value, json};

/// A conversation.
struct Agent {
    program: Child,
    input: ChildStdin,
    output: Lines<BufReader<ChildStdout>>,
    asked: u32,
}

impl Agent {
    fn start(arguments: &[&str]) -> Result<Self> {
        let mut program = Command::new(env!("CARGO_BIN_EXE_mcp"));
        let program = program.args(arguments).stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut program = program.spawn()?;
        let input = program.stdin.take().context("no input")?;
        let output = BufReader::new(program.stdout.take().context("no output")?).lines();
        let mut agent = Self { program, input, output, asked: 0 };
        let who = json!({ "name": "test", "version": "0" });
        let hello =
            json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": who });
        let about = agent.ask("initialize", &hello)?;
        assert!(
            about["instructions"].as_str().is_some_and(|it| it.contains("`explore`")),
            "{about}"
        );
        writeln!(
            agent.input,
            "{}",
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })
        )?;
        Ok(agent)
    }

    fn ask(&mut self, method: &str, params: &Value) -> Result<Value> {
        self.asked += 1;
        let asked =
            json!({ "jsonrpc": "2.0", "id": self.asked, "method": method, "params": params });
        writeln!(self.input, "{asked}")?;
        let answer: Value = serde_json::from_str(&self.output.next().context("it ended")??)?;
        assert_eq!(answer["id"], self.asked, "{answer}");
        Ok(answer["result"].clone())
    }

    /// What a tool says, and whether it failed.
    fn call(&mut self, name: &str, arguments: &Value) -> Result<(String, bool)> {
        let answer = self.ask("tools/call", &json!({ "name": name, "arguments": arguments }))?;
        let text = answer["content"][0]["text"].as_str().context("it says nothing")?;
        Ok((text.to_owned(), answer["isError"] == true))
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        drop(self.program.kill().and_then(|()| self.program.wait()));
    }
}

fn made(name: &str) -> Result<PathBuf> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(place.join("arch"))?;
    Repository::init(&place)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let spec = format!(
        "language \"{}/domain/parsing/languages/python.toml\"\nlayer \"low\" \"low\" {{ describe std \"it\" }}\n",
        root.display()
    );
    write(place.join("arch/arch.spec"), spec)?;
    write(
        place.join("bank.py"),
        "def save(amount):\n    return amount\n\n\ndef pay():\n    return save(1)\n",
    )?;
    Ok(place)
}

#[test]
fn an_agent_has_all_of_it() -> Result<()> {
    let place = made("asked")?;
    let mut agent = Agent::start(&["-C", place.to_str().context("no UTF-8")?])?;
    let tools = agent.ask("tools/list", &json!({}))?;
    let tools = tools["tools"].as_array().context("no tools")?;
    let find = |name: &str| tools.iter().find(|tool| tool["name"] == name);
    // Of each domain.
    for name in ["explore", "impact", "status", "check", "place", "architects", "plan"] {
        let tool = find(name).with_context(|| format!("no `{name}`"))?;
        assert_eq!(tool["inputSchema"]["type"], "object", "{tool}");
        assert!(tool["description"].as_str().is_some_and(|it| !it.is_empty()), "{tool}");
    }
    let (says, _) = agent.call("callers", &json!({ "name": "save" }))?;
    assert_eq!(says, "bank.py:6  function pay\n");
    let (says, _) = agent.call("lock", &json!({}))?;
    assert_eq!(says, "locked");
    let (says, _) = agent.call("place", &json!({ "path": "low/a.py" }))?;
    assert!(says.contains("in low [std]"), "{says}");
    let (says, _) = agent.call("architects", &json!({}))?;
    assert!(says.contains("scope (to do)"), "{says}");
    // An agent is given as much as it has room for, and told of the rest.
    for at in 0..2000 {
        write(place.join(format!("one_of_very_many_files_{at:04}.py")), "")?;
    }
    let (says, _) = agent.call("files", &json!({}))?;
    let last = says.lines().last().unwrap_or_default();
    assert!(says.len() < 41_000 && last.contains("lines more: ask for less"), "{last}");
    assert!(says.lines().rev().nth(1).is_some_and(|line| place.join(line).is_file()));
    // What is wrong with a call is said to who called.
    let (says, failed) = agent.call("callers", &json!({ "nam": "save" }))?;
    assert!(failed && says.contains("nam"), "{says}");
    Ok(())
}

/// What changes what the spec names, or what is accepted, is neither offered to an agent nor done for it.
#[test]
fn the_person_decides() -> Result<()> {
    let place = made("decided")?;
    let mut agent = Agent::start(&["-C", place.to_str().context("no UTF-8")?])?;
    let tools = agent.ask("tools/list", &json!({}))?;
    let tools = tools["tools"].as_array().context("no tools")?;
    let find = |name: &str| tools.iter().find(|tool| tool["name"] == name);
    assert!(find("accept").is_none() && find("upgrade").is_none());
    let lock = find("lock").context("no `lock`")?;
    assert!(lock["inputSchema"]["properties"].get("update").is_none(), "{lock}");
    let (says, failed) = agent.call("accept", &json!({}))?;
    assert!(failed && says.contains("for the person"), "{says}");
    let (says, failed) = agent.call("lock", &json!({ "update": true }))?;
    assert!(failed && says.starts_with("`lock --update` is for the person"), "{says}");
    Ok(())
}

#[test]
fn one_that_is_started_anywhere_is_told_where() -> Result<()> {
    let place = made("anywhere")?;
    let mut agent = Agent::start(&["--anywhere"])?;
    let (says, failed) = agent.call("find", &json!({ "name": "save" }))?;
    assert!(failed && says.contains("which repository?"), "{says}");
    let (says, failed) = agent.call("find", &json!({ "name": "save", "directory": place }))?;
    assert!(!failed && says.starts_with("bank.py:1"), "{says}");
    Ok(())
}
