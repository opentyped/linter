//! The program, asked as an agent does, of a repository of its own.

#[path = "run/dependencies.rs"]
mod dependencies;
#[path = "run/docs.rs"]
mod docs;
#[path = "run/navigation.rs"]
mod navigation;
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
    fn at(place: &Path) -> Result<Self> {
        let mut command = Command::new(env!("CARGO_BIN_EXE_mcp"));
        command.arg("-C").arg(place).stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut program = command.spawn()?;
        let input = program.stdin.take().context("no input")?;
        let output = BufReader::new(program.stdout.take().context("no output")?).lines();
        let mut agent = Self { program, input, output, asked: 0 };
        let who = json!({ "name": "test", "version": "0" });
        let hello =
            json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": who });
        let about = agent.ask("initialize", &hello)?;
        let intro = about["instructions"].as_str().context("missing instructions")?;
        assert!(intro.contains("code_search") && intro.contains("code_expand"), "{intro}");
        let ready = json!({"jsonrpc":"2.0","method":"notifications/initialized"});
        writeln!(agent.input, "{ready}")?;
        Ok(agent)
    }

    fn ask(&mut self, method: &str, params: &Value) -> Result<Value> {
        self.asked += 1;
        let asked =
            json!({ "jsonrpc": "2.0", "id": self.asked, "method": method, "params": params });
        writeln!(self.input, "{asked}")?;
        let answer: Value = serde_json::from_str(&self.output.next().context("it ended")??)?;
        assert_eq!(answer["id"], self.asked, "{answer}");
        answer.get("result").cloned().with_context(|| format!("{method}: {answer}"))
    }

    /// What a tool says, and whether it failed.
    fn call(&mut self, name: &str, arguments: &Value) -> Result<(String, bool)> {
        let answer = self.ask("tools/call", &json!({ "name": name, "arguments": arguments }))?;
        let text = answer["content"][0]["text"].as_str().context("it says nothing")?;
        Ok((text.to_owned(), answer["isError"] == true))
    }

    fn refused(&mut self, name: &str, args: &Value, reason: &str) -> Result<()> {
        let (error, failed) = self.call(name, args)?;
        assert!(failed && error.contains(reason), "{name}: {error}");
        Ok(())
    }

    fn reply(&mut self, name: &str, arguments: &Value) -> Result<Value> {
        let (text, failed) = self.call(name, arguments)?;
        assert!(!failed, "{name}: {text}");
        serde_json::from_str(&text).with_context(|| format!("{name} returned incomplete JSON"))
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        drop(self.program.kill().and_then(|()| self.program.wait()));
    }
}

fn empty_repository(name: &str) -> Result<PathBuf> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(place.join("arch"))?;
    Repository::init(&place)?;
    workflow::Project::init(&place)?;
    workflow::Project::seed(&place)?;
    Ok(place)
}

fn made(name: &str) -> Result<PathBuf> {
    let place = empty_repository(name)?;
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
fn only_the_public_contract_is_offered() -> Result<()> {
    let mut agent = Agent::at(&made("offered")?)?;
    let list = agent.ask("tools/list", &json!({}))?;
    let tools = list["tools"].as_array().context("no tools")?;
    let contract = [
        ("code_search", "limit offset query within"),
        ("code_outline", "depth kind offset targets"),
        ("code_expand", "depth offset targets"),
        ("code_impact", "depth offset targets"),
        ("arch_overview", "path"),
        ("arch_dependencies", "path"),
        ("arch_rules", "names"),
        ("arch_check", "paths"),
        ("workflow_start", "mode name request"),
        ("workflow_status", "run"),
        ("workflow_mark", "note position run status"),
        ("workflow_apply", "run"),
        ("catalog_read", "id kind"),
        ("catalog_save", "item"),
        ("docs_templates_read", "id"),
        ("docs_read", "id package path stale"),
        ("docs_save", "body files id package revision template"),
    ];
    assert_eq!(tools.len(), contract.len(), "{list}");
    for (name, fields) in contract {
        let tool =
            tools.iter().find(|t| t["name"] == name).with_context(|| format!("no {name}"))?;
        assert!(tool["description"].as_str().is_some_and(|s| !s.is_empty()), "{tool}");
        let args = tool["inputSchema"]["properties"].as_object().context("no fields")?;
        let mut keys: Vec<_> = args.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys.join(" "), fields, "{name}");
    }
    Ok(())
}

#[test]
fn hidden_tools_and_repository_overrides_are_refused() -> Result<()> {
    let place = made("decided")?;
    let mut agent = Agent::at(&place)?;
    let retired = "search outline expand impact architecture rules check catalog save
        explore find callers files status overview place architects plan init add
        workflow_catalog workflow_save workflow_delete accept upgrade lock workflow_approve";
    for name in retired.split_whitespace() {
        agent.refused(name, &json!({}), &format!("unknown tool {name}"))?;
    }
    agent.refused("arch_check", &json!({"no_run":false}), "no_run")?;
    agent.refused("workflow_apply", &json!({"run":1,"spec":"unapproved"}), "spec")?;
    let (text, failed) = agent.call("arch_overview", &json!({"path":"low/a.py"}))?;
    assert!(!failed && text.contains("in low [std]"), "{text}");
    agent.refused("code_search", &json!({"query":"save","directory":place}), "directory")?;
    assert!(!place.join("arch/arch.lock").try_exists()?);
    Ok(())
}

fn item<'a>(page: &'a Value, role: &str) -> Result<&'a Value> {
    let files = page["files"].as_array().context("no files")?;
    files
        .iter()
        .flat_map(|f| f["items"].as_array().into_iter().flatten())
        .find(|i| i["role"] == role)
        .with_context(|| format!("no {role} in {page}"))
}

#[test]
fn one_search_then_one_expand() -> Result<()> {
    let mut agent = Agent::at(&made("navigate")?)?;
    let hits = agent.reply("code_search", &json!({"query":"save","limit":1}))?;
    let hit = item(&hits, "match")?;
    assert_eq!(hits["files"][0]["path"], "bank.py");
    assert_eq!(hit["target"], "bank.py:1");
    assert!(hit["label"].as_str().is_some_and(|s| s.contains("save(amount)")), "{hit}");
    assert!(hit.get("source").is_none());
    let page = agent.reply("code_expand", &json!({"targets":[hit["target"]]}))?;
    let selected = item(&page, "selected")?;
    assert_eq!(selected["target"], hit["target"]);
    assert_eq!(selected["line"], 1);
    assert!(item(&page, "consumer")?.get("source").is_none());
    let source = selected["source"].as_str().context("no source")?;
    assert_eq!(source.trim_end(), "def save(amount):\n    return amount");
    Ok(())
}

#[test]
fn package_outline_gives_copyable_signatures() -> Result<()> {
    let place = made("package")?;
    create_dir_all(place.join("ledger"))?;
    write(place.join("ledger/__init__.py"), "")?;
    write(place.join("ledger/fees.py"), "def fee(total):\n    return total / 10\n")?;
    let mut agent = Agent::at(&place)?;
    let args = json!({"targets":["ledger"],"depth":2,"kind":"function"});
    let outline = agent.reply("code_outline", &args)?;
    let function = item(&outline, "function")?;
    assert_eq!(function["target"], "ledger/fees.py:1");
    assert!(function["label"].as_str().is_some_and(|s| s.contains("fee(total)")));
    assert!(function.get("source").is_none());
    let page = agent.reply("code_expand", &json!({"targets":[function["target"]]}))?;
    assert_eq!(item(&page, "selected")?["target"], function["target"]);
    Ok(())
}

#[test]
fn a_run_keeps_its_assignments_after_catalog_edits() -> Result<()> {
    let mut agent = Agent::at(&made("frozen")?)?;
    let skill = json!({"id":"bank/calls", "body":"Trace each caller."});
    let task = json!({
        "id":"review/bank", "description":"Review the bank", "when":"On a payment change",
        "goal":"Trace pay", "done":"Call sites listed", "skills":["bank/calls"], "delegate":true
    });
    let flow = json!({
        "id":"audit", "description":"Check payments twice",
        "steps":[{"name":"review", "tasks":["review/bank","review/bank"]}]
    });
    for item in [&skill, &task, &flow] {
        agent.reply("catalog_save", &json!({"item":item}))?;
    }
    let start = json!({"name":"audit", "request":"Review payments without edits."});
    let original = agent.reply("workflow_start", &start)?;
    let run = &original["run"];
    let delete = json!({"kind":"workflow","id":"audit"});
    agent.refused("workflow_delete", &delete, "workflow_delete")?;
    assert_eq!(agent.reply("catalog_read", &delete)?, flow);
    assert_eq!(agent.reply("catalog_read", &json!({"kind":"skill","id":"bank/calls"}))?, skill);

    let mut revised = task.clone();
    revised["goal"] = json!("Trace save");
    let mut shorter = flow;
    shorter["steps"][0]["tasks"] = json!(["review/bank"]);
    let lesson = json!({"id":"bank/calls", "body":"Check return values."});
    for item in [&lesson, &revised, &shorter] {
        agent.reply("catalog_save", &json!({"item":item}))?;
    }
    let later = agent.reply("workflow_start", &start)?;
    assert_ne!(later["run"], *run);
    assert_eq!(later["current"]["task"], revised);
    assert_eq!(later["current"]["lessons"][0], lesson);
    assert_eq!(later["checklist"].as_array().context("missing checklist")?.len(), 1);

    assert_eq!(agent.reply("workflow_status", &json!({"run":run}))?, original);
    let mark = json!({"run":run, "position":1, "status":"done", "note":"pay calls save"});
    let second = agent.reply("workflow_mark", &mark)?;
    assert_eq!(second["current"]["position"], 2);
    assert_eq!(second["current"]["task"], task);
    assert_eq!(second["current"]["lessons"][0], skill);
    let (error, failed) = agent.call("workflow_mark", &mark)?;
    assert!(failed && error.contains("workflow_status") && error.contains("position 2"), "{error}");
    assert_eq!(agent.reply("workflow_status", &json!({"run":run}))?, second);
    Ok(())
}

#[test]
fn a_fresh_agent_resumes_after_reindexing() -> Result<()> {
    let place = made("resume")?;
    let mut agent = Agent::at(&place)?;
    let target = json!({"targets":["bank.py:1"]});
    let before = agent.reply("code_impact", &target)?;
    assert!(item(&before, "consumer")?["label"].as_str().is_some_and(|s| s.contains("pay")));
    let request = "Fix the payment bug in bank.py only.";
    let first = agent.reply("workflow_start", &json!({"name":"design", "request":request}))?;
    let mark = json!({
        "run":first["run"], "position":first["current"]["position"],
        "status":"done", "note":"Only bank.py is in scope."
    });
    let next = agent.reply("workflow_mark", &mark)?;
    assert_eq!(next["request"], request);
    assert_eq!(next["checklist"][0]["note"], mark["note"]);
    assert_eq!(next["current"]["position"], 2);
    write(
        place.join("bank.py"),
        "def save(amount):\n    return amount\n\n\ndef refund():\n    return save(2)\n",
    )?;
    let after = agent.reply("code_impact", &target)?;
    assert!(item(&after, "consumer")?["label"].as_str().is_some_and(|s| s.contains("refund")));
    assert!(!after.to_string().contains("pay"), "{after}");
    drop(agent);
    let mut fresh = Agent::at(&place)?;
    assert_eq!(fresh.reply("workflow_status", &json!({}))?, next);
    Ok(())
}

#[test]
fn an_agent_cannot_approve_or_bypass_new_project_setup() -> Result<()> {
    let place = empty_repository("approval")?;
    let mut agent = Agent::at(&place)?;
    let brief = reach_approval(&mut agent)?;
    let (run, position) = (&brief["run"], &brief["current"]["position"]);
    assert_eq!(brief["next"], format!("linter workflow approve {run} {position}"));
    for status in ["done", "skipped"] {
        let mark = json!({"run":run, "position":position, "status":status, "note":"User approved"});
        agent.refused("workflow_mark", &mark, "person")?;
    }
    let args = json!({"run":run});
    agent.refused("workflow_apply", &args, "change/specification")?;
    assert_eq!(agent.reply("workflow_status", &args)?, brief);
    assert!(!place.join("arch/arch.spec").try_exists()?);
    assert!(!place.join("arch/arch.lock").try_exists()?);
    Ok(())
}

fn reach_approval(agent: &mut Agent) -> Result<Value> {
    let start = json!({"name":"start_new", "request":"Set up a payments library."});
    let mut brief = agent.reply("workflow_start", &start)?;
    assert_eq!(brief["current"]["task"]["id"], "design/interview");
    let run = brief["run"].as_i64().context("missing run")?;
    let skip = json!({"run":run, "position":1, "status":"skipped", "note":"No source yet."});
    agent.refused("workflow_mark", &skip, "design/interview")?;
    assert_eq!(agent.reply("workflow_status", &json!({"run":run}))?, brief);
    let proposal = r#"layer "low" "low" { describe std "Payments" }"#;
    let count = brief["checklist"].as_array().context("missing checklist")?.len();
    for position in 1..=count {
        let task = &brief["current"]["task"]["id"];
        if task == "design/approval" {
            break;
        }
        assert!(!task.as_str().context("missing task")?.starts_with("change/"));
        let note = if task == "design/specification" { proposal } else { "Payments library only." };
        let mark = json!({"run":run, "position":position, "status":"done", "note":note});
        brief = agent.reply("workflow_mark", &mark)?;
    }
    assert_eq!(brief["current"]["task"]["id"], "design/approval");
    Ok(brief)
}

#[test]
fn plans_and_reviews_end_with_a_report_without_changes() -> Result<()> {
    let place = made("read-only")?;
    let mut agent = Agent::at(&place)?;
    let spec = place.join("arch/arch.spec");
    let source = place.join("bank.py");
    let before = (std::fs::read(&spec)?, std::fs::read(&source)?);
    for (name, mode, stages) in [
        ("refactor", "review", "discovery assessment"),
        ("design", "plan", "discovery solution preparation report"),
        ("refactor", "plan", "discovery assessment solution preparation report"),
        ("start_existing", "plan", "interview discovery purpose architecture report"),
        ("start_new", "plan", "interview purpose architecture report"),
    ] {
        let start = json!({"name":name, "mode":mode, "request":"Report only. No edits."});
        let brief = agent.reply("workflow_start", &start)?;
        assert_eq!(brief["mode"], mode);
        let items = brief["checklist"].as_array().context("missing checklist")?;
        let mut actual = Vec::new();
        for item in items {
            let task = item["task"].as_str().context("missing task")?;
            assert!(!task.starts_with("change/") && task != "design/approval", "{name}: {task}");
            actual.push(item["stage"].as_str().context("missing stage")?);
        }
        actual.dedup();
        assert_eq!(actual.join(" "), stages, "{name} {mode}");
        assert_eq!(items.last().context("empty checklist")?["task"], "evaluate/report");
        let args = json!({"run":brief["run"]});
        agent.refused("workflow_apply", &args, "change/specification")?;
        assert_eq!(agent.reply("workflow_status", &args)?, brief);
    }
    let invalid = json!({"name":"design", "mode":"review", "request":"Review bank.py"});
    agent.refused("workflow_start", &invalid, "refactor")?;
    assert_eq!((std::fs::read(spec)?, std::fs::read(source)?), before);
    assert!(!place.join("arch/arch.lock").try_exists()?);
    Ok(())
}

#[test]
fn an_agent_can_retry_a_blocked_task_and_skip_inapplicable_work() -> Result<()> {
    let mut agent = Agent::at(&made("retry")?)?;
    let start = json!({"name":"refactor", "mode":"review", "request":"Review naming only."});
    let first = agent.reply("workflow_start", &start)?;
    let run = &first["run"];
    let mut mark = json!({"run":run, "position":1, "status":"blocked", "note":"Which files?"});
    let blocked = agent.reply("workflow_mark", &mark)?;
    assert_eq!(blocked["current"]["position"], 1);
    assert_eq!(blocked["current"]["status"], "blocked");
    assert_eq!(blocked["current"]["note"], mark["note"]);
    assert_eq!(agent.reply("workflow_status", &json!({"run":run}))?, blocked);

    mark = json!({"run":run, "position":1, "status":"active"});
    let retry = agent.reply("workflow_mark", &mark)?;
    assert_eq!(retry["current"]["task"], first["current"]["task"]);
    assert_eq!(retry["current"]["status"], "active");
    agent.refused("workflow_mark", &mark, "already active")?;

    mark = json!({"run":run, "position":1, "status":"done", "note":"User confirmed bank.py only."});
    let next = agent.reply("workflow_mark", &mark)?;
    assert_eq!(next["checklist"][0]["note"], mark["note"]);
    assert_eq!(next["current"]["task"]["id"], "describe/requirements");
    skip_requirements(&mut agent, &next)
}

fn skip_requirements(agent: &mut Agent, next: &Value) -> Result<()> {
    let run = &next["run"];
    let statuses = next["next"]["statuses"].as_array().context("missing statuses")?;
    assert!(statuses.contains(&json!("skipped")));
    let mut mark = json!({"run":run, "position":2, "status":"skipped", "note":" "});
    agent.refused("workflow_mark", &mark, "note")?;
    assert_eq!(&agent.reply("workflow_status", &json!({"run":run}))?, next);
    mark["note"] = json!("Naming review needs no behavioral baseline.");
    let skipped = agent.reply("workflow_mark", &mark)?;
    assert_eq!(skipped["checklist"][1]["status"], "skipped");
    assert_eq!(skipped["checklist"][1]["note"], mark["note"]);
    assert_eq!(skipped["current"]["position"], 3);
    Ok(())
}
