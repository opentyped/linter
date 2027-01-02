//! Exercise the public MCP session and the underlying tool results separately.

#[path = "run/annotations.rs"]
mod annotations;
#[path = "run/contributions.rs"]
mod contributions;
#[path = "run/delegates.rs"]
mod delegates;
#[path = "run/dependencies.rs"]
mod dependencies;
#[path = "run/design.rs"]
mod design;
#[path = "run/docs.rs"]
mod docs;
#[path = "run/links.rs"]
mod links;
#[path = "run/navigation.rs"]
mod navigation;
#[path = "run/submissions.rs"]
mod submissions;
#[path = "run/templates.rs"]
mod templates;
#[path = "run/text.rs"]
mod text;
#[path = "run/tools.rs"]
mod tools;
#[path = "run/ui.rs"]
mod ui;
use std::{
    fs::{create_dir_all, remove_dir_all, write},
    io::{BufRead as _, BufReader, Lines, Write as _},
    path::{Path, PathBuf},
    process::{Child, ChildStdout, Command, Stdio},
};

use anyhow::{Context as _, Result};
use git2::Repository;
use serde_json::{Value, json};

/// A real stdio client. Only the protocol envelope and arguments are JSON.
struct Client {
    program: Child,
    output: Lines<BufReader<ChildStdout>>,
    asked: u32,
}

impl Client {
    fn at(place: &Path) -> Result<Self> {
        Self::start(Command::new(env!("CARGO_BIN_EXE_mcp")).arg("-C").arg(place))
    }

    fn start(command: &mut Command) -> Result<Self> {
        Self::connect(command, None)
    }

    fn assigned(place: &Path, id: &Value) -> Result<Self> {
        let id = id.as_str().context("missing assignment")?;
        let mut command = Command::new(env!("CARGO_BIN_EXE_mcp"));
        command.arg("-C").arg(place).args(["--assignment", id]);
        Self::connect(&mut command, Some(id))
    }

    fn connect(command: &mut Command, assignment: Option<&str>) -> Result<Self> {
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut program = command.spawn()?;
        let output = BufReader::new(program.stdout.take().context("no output")?).lines();
        let mut agent = Self { program, output, asked: 0 };
        let who = json!({ "name": "test", "version": "0" });
        let hello =
            json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": who });
        let about = agent.ask("initialize", &hello)?;
        let intro = about["instructions"].as_str().context("missing instructions")?;
        if let Some(id) = assignment {
            assert!(intro.contains(id) && intro.contains("workflow_brief"), "{intro}");
            assert!(!intro.contains("workflow_status") && !intro.contains("ui_start"));
        } else {
            assert!(intro.contains("workflow_claim"), "{intro}");
            assert!(intro.contains(r#"catalog_read(kind="skill", id="preload/main")"#), "{intro}");
        }
        let ready = json!({"jsonrpc":"2.0","method":"notifications/initialized"});
        writeln!(agent.program.stdin.as_mut().context("no input")?, "{ready}")?;
        Ok(agent)
    }

    fn ask(&mut self, method: &str, params: &Value) -> Result<Value> {
        self.asked += 1;
        let asked =
            json!({ "jsonrpc": "2.0", "id": self.asked, "method": method, "params": params });
        writeln!(self.program.stdin.as_mut().context("no input")?, "{asked}")?;
        let answer: Value = serde_json::from_str(&self.output.next().context("it ended")??)?;
        assert_eq!(answer["id"], self.asked, "{answer}");
        answer.get("result").cloned().with_context(|| format!("{method}: {answer}"))
    }

    /// What a tool says, and whether it failed.
    fn call(&mut self, name: &str, arguments: &Value) -> Result<(String, bool)> {
        let answer = self.ask("tools/call", &json!({ "name": name, "arguments": arguments }))?;
        let text = answer["content"][0]["text"].as_str().context("it says nothing")?;
        assert_eq!(answer["content"], json!([{"type":"text", "text":text}]));
        assert!(answer.get("structuredContent").is_none(), "{name}: {answer}");
        assert!(!text.is_empty(), "{name}: empty reply");
        assert!(
            !matches!(serde_json::from_str::<Value>(text), Ok(Value::Object(_) | Value::Array(_))),
            "{name}: {text}"
        );
        Ok((text.to_owned(), answer["isError"] == true))
    }

    fn refused(&mut self, name: &str, args: &Value, reason: &str) -> Result<()> {
        let (error, failed) = self.call(name, args)?;
        assert!(failed && error.contains(reason), "{name}: {error}");
        Ok(())
    }

    fn reply(&mut self, name: &str, arguments: &Value) -> Result<String> {
        let (text, failed) = self.call(name, arguments)?;
        assert!(!failed, "{name}: {text}");
        Ok(text)
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        drop(self.program.kill().and_then(|()| self.program.wait()));
    }
}

/// Inspect business results at the same registry used by MCP and the HTTP explorer.
/// These tests can compare whole records, including fields omitted from the agent's text.
struct Agent {
    tools: toolbox::Toolbox,
    asked: usize,
}

impl Agent {
    fn at(place: &Path) -> Result<Self> {
        Self::with_cache(place, download::Cache::locate()?)
    }

    fn with_cache(place: &Path, cache: download::Cache) -> Result<Self> {
        let tools = toolbox::Toolbox::new(Some(place.canonicalize()?), cache);
        Ok(Self { tools, asked: 0 })
    }

    fn anywhere() -> Result<Self> {
        let tools = toolbox::Toolbox::new(None, download::Cache::locate()?);
        Ok(Self { tools, asked: 0 })
    }

    fn assigned(place: &Path, id: &Value) -> Result<Self> {
        let id = id.as_str().context("missing assignment")?;
        let tools = toolbox::Toolbox::assigned(place, download::Cache::locate()?, id.to_owned())?;
        Ok(Self { tools, asked: 0 })
    }

    fn invoke(&mut self, name: &str, args: &Value) -> Result<error::Result<String>> {
        self.asked += 1;
        let Some(tool) = self.tools.lookup(name) else {
            return Ok(Err(error::Error::not_found(format!("unknown tool {name}"))));
        };
        Ok(tool(args.as_object().context("arguments")?.clone()))
    }

    fn reply(&mut self, name: &str, args: &Value) -> Result<Value> {
        let body =
            self.invoke(name, args)?.with_context(|| format!("call {} to {name}", self.asked))?;
        Ok(serde_json::from_str(&body)?)
    }

    fn call(&mut self, name: &str, args: &Value) -> Result<(String, bool)> {
        Ok(match self.invoke(name, args)? {
            Ok(body) => (body, false),
            Err(error) => (serde_json::to_string(&error)?, true),
        })
    }

    fn refused(&mut self, name: &str, args: &Value, reason: &str) -> Result<()> {
        let (error, failed) = self.call(name, args)?;
        assert!(failed && error.contains(reason), "call {} to {name}: {error}", self.asked);
        Ok(())
    }
}

fn empty_repository(name: &str) -> Result<PathBuf> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(&place)?;
    // Compare checkout paths against the same physical root even when Cargo uses a symlink.
    let place = place.canonicalize()?;
    Repository::init(&place)?;
    workflow::Project::init(&place)?;
    Ok(place)
}

fn made(name: &str) -> Result<PathBuf> {
    let place = empty_repository(name)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let spec = format!(
        "language \"{}/domain/parsing/languages/python.toml\"\nlayer \"low\" \"low\" {{ describe std \"it\" }}\n",
        root.display()
    );
    write(place.join(".stopslop/stopslop.spec"), spec)?;
    write(
        place.join("bank.py"),
        "def save(amount):\n    return amount\n\n\ndef pay():\n    return save(1)\n",
    )?;
    Ok(place)
}

#[test]
fn only_the_public_contract_is_offered() -> Result<()> {
    let mut agent = Client::at(&made("offered")?)?;
    let list = agent.ask("tools/list", &json!({}))?;
    let tools = list["tools"].as_array().context("no tools")?;
    let contract = [
        ("ui_start", ""),
        ("code_search", "limit offset query within"),
        ("code_outline", "depth kind offset targets"),
        ("code_expand", "context depth details offset targets"),
        ("code_impact", "depth offset targets"),
        ("knowledge_graphs", ""),
        ("ontology_read", "ontology"),
        ("ontology_save", "definition delete ontology revision"),
        ("knowledge_notes", "author flow graph limit offset version"),
        ("knowledge_manage", "action graph head_revision name ontology purpose revision version"),
        ("knowledge_note", "delete flow graph id revision target text"),
        (
            "knowledge_read",
            "declaration depth document focus graph limit offset origin overview path pins query summary version",
        ),
        ("knowledge_senses", "terms"),
        (
            "knowledge_save",
            "citations claims containers decisions entities graph overview prerequisites purpose questions remove revision",
        ),
        ("knowledge_link", "add flow graph remove revision"),
        ("knowledge_evaluate", "graph scenario version"),
        ("flows_read", "entity graph name"),
        ("flows_save", "definition delete name revision source"),
        ("flows_run", "inputs name offset revision scenario"),
        ("arch_overview", "details path"),
        ("arch_dependencies", "path"),
        ("arch_rules", "names"),
        ("arch_check", "exceptions paths"),
        ("workflow_start", "mode name previous_run request"),
        ("workflow_status", "details run"),
        ("workflow_brief", "assignment example offset skill"),
        ("workflow_inputs", "assignment offset query"),
        ("workflow_claim", "agent assignment select"),
        ("workflow_submit", "assignment blocked omitted outputs position"),
        ("workflow_consolidate", "assignment handoff reviews"),
        ("workflow_diff", "assignment limit offset run stage summary"),
        ("workflow_output", "limit offset output"),
        ("catalog_delete", "id kind"),
        ("catalog_search", "kind query tag"),
        ("catalog_read", "id kind"),
        ("catalog_save", "item"),
        ("docs_templates_read", "compare id"),
        ("docs_templates_edit", "revision template"),
        ("docs_templates_delete", "id revision"),
        ("docs_templates_create", "description id max_chars rules sections starter"),
        ("docs_read", "folder id path stale workflow_id"),
        ("docs_search", "query stale workflow_id"),
        ("annotations_search", "availability query stale workflow_id"),
        ("docs_append", "body id"),
        ("docs_save", "body files folders id location revision template workflow_id"),
        (annotations::READ, "availability group id offset path scope stale workflow_id"),
        (
            annotations::SAVE,
            "end_line group id note path revision scope source_revision start_line workflow_id",
        ),
        (annotations::DELETE, "id revision"),
    ];
    assert_eq!(tools.len(), contract.len(), "{list}");
    for (name, fields) in contract {
        let tool =
            tools.iter().find(|t| t["name"] == name).with_context(|| format!("no {name}"))?;
        assert!(tool["description"].as_str().is_some_and(|s| !s.is_empty()), "{tool}");
        let args = tool["inputSchema"]["properties"].as_object().context("no fields")?;
        if let Some(run) = args.get("run") {
            assert_eq!(run["minimum"].as_f64(), Some(1.0), "{name}: {run}");
        }
        let mut keys: Vec<_> = args.keys().map(String::as_str).collect();
        if name != "ui_start" && !name.starts_with("workflow_") {
            assert_eq!(args["assignment"]["type"], "string", "{name}");
            keys.retain(|key| *key != "assignment");
        }
        keys.sort_unstable();
        assert_eq!(keys.join(" "), fields, "{name}");
    }
    Ok(())
}

#[test]
fn invalid_arguments_identify_only_the_public_field() -> Result<()> {
    let place = made("arguments")?;
    let mut agent = Client::at(&place)?;
    for (tool, args, field) in [
        (annotations::READ, json!({"stale": "private-value"}), "stale"),
        (annotations::READ, json!({"scope": "private-value"}), "scope"),
        (annotations::READ, json!({"workflow_id": "private-value"}), "workflow_id"),
        (annotations::DELETE, json!({"id": 1}), "revision"),
        ("docs_read", json!({"stale": "private-value"}), "stale"),
        ("code_search", json!({"query": ["private-value"]}), "query"),
        ("code_search", json!({}), "query"),
        ("code_expand", json!({"targets":["bank.py:1"],"details":"private-value"}), "details"),
        ("knowledge_read", json!({}), "knowledge_graphs"),
        ("knowledge_save", json!({"revision":"private-value"}), "graph"),
        ("workflow_diff", json!({"run": -1.5}), "run"),
        (
            "docs_save",
            json!({"id":"sample","template":"note","body":"private","files":["ok",false]}),
            "files[1]",
        ),
        ("docs_read", json!({"private-key": "private-value"}), "body"),
    ] {
        let (text, failed) = agent.call(tool, &args)?;
        assert!(failed && !text.contains("private"), "{text}");
        assert!(text.starts_with("Invalid argument") && text.contains(field), "{text}");
        if field == "files[1]" {
            assert!(text.contains("files[1]: expected string"), "{text}");
        }
        if field == "stale" {
            assert!(text.contains("stale: expected boolean or null"), "{text}");
        }
    }
    Ok(())
}

#[test]
fn hidden_tools_and_repository_overrides_are_refused() -> Result<()> {
    let place = made("decided")?;
    let mut agent = Client::at(&place)?;
    let retired = "search outline expand impact architecture rules check catalog save
        explore find callers files status overview place architects plan init add
        workflow_catalog workflow_save workflow_delete accept forget upgrade lock seed workflow_seed workflow_approve workflow_mark workflow_apply";
    for name in retired.split_whitespace() {
        agent.refused(name, &json!({}), &format!("unknown tool {name}"))?;
    }
    agent.refused("arch_check", &json!({"no_run":false}), "no_run")?;
    let (help, failed) = agent.call("arch_rules", &json!({"names":["allow"]}))?;
    assert!(!failed && help.contains("stopslop:allow-file"), "{help}");
    agent.refused("workflow_diff", &json!({"run":1,"spec":"unapproved"}), "spec")?;
    let (text, failed) = agent.call("arch_overview", &json!({"path":"low/a.py"}))?;
    assert!(!failed && text.contains("in low [std]"), "{text}");
    agent.refused("code_search", &json!({"query":"save","directory":place}), "directory")?;
    assert!(!place.join(".stopslop/stopslop.lock").try_exists()?);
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
    let excerpt = agent.reply("code_expand", &json!({"targets":["bank.py:2"],"context":0}))?;
    let selected = item(&excerpt, "selected")?;
    assert_eq!(selected["line"], 2);
    assert_eq!(selected["target"], "bank.py:2");
    assert_eq!(selected["source"], "    return amount");
    assert_eq!(excerpt["files"].as_array().map(Vec::len), Some(1));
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
fn a_fresh_agent_resumes_after_reindexing() -> Result<()> {
    let place = made("resume")?;
    let mut agent = Agent::at(&place)?;
    let target = json!({"targets":["bank.py:1"]});
    let before = agent.reply("code_impact", &target)?;
    assert!(item(&before, "consumer")?["label"].as_str().is_some_and(|s| s.contains("pay")));
    let request = "Fix the payment bug in bank.py only.";
    let first = agent.reply("workflow_start", &json!({"name":"design", "request":request}))?;
    let id = &first["stages"][0]["assignments"][0]["id"];
    let claim = json!({"assignment":id, "agent":"analyst"});
    let brief = agent.reply("workflow_claim", &claim)?;
    let blocked =
        json!({"assignment":id, "position":brief["position"], "blocked":"Confirm scope."});
    let next = agent.reply("workflow_submit", &blocked)?;
    assert_eq!(next["request"], request);
    assert_eq!(next["stages"][0]["assignments"][0]["status"], "blocked");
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
    assert_eq!(fresh.reply("workflow_claim", &claim)?, brief);
    let baseline = json!({"targets":["bank.py:1"],"assignment":id});
    let previous = fresh.reply("code_impact", &baseline)?;
    assert_eq!(item(&previous, "consumer")?, item(&before, "consumer")?);
    Ok(())
}

fn task(id: &str, outputs: &Value) -> Value {
    json!({
        "id":id, "description":"Review payment callers.", "when":"Payments change.",
        "instructions":"Trace each call and check the amount.", "skills":[],
        "done":"- **Deliverable** A payment review.\n- **Check** Verify each call.",
        "example":"- **Input** `bank.py` saves a fee.\n- **Action** Trace pay.\n- **Result** pay saves one unit.",
        "outputs":outputs
    })
}

fn checkout(brief: &Value) -> Result<&Path> {
    Ok(Path::new(brief["worktree"].as_str().context("missing worktree")?))
}

fn only_group(stage: &Value) -> Result<&Value> {
    let assignments = stage["assignments"].as_array().context("missing assignments")?;
    assert_eq!(assignments.len(), 1, "{stage}");
    assert_eq!(assignments[0]["role"], "group");
    Ok(&assignments[0])
}

fn handoff(id: &Value, reviews: &Value) -> Value {
    json!({
        "assignment":id, "reviews":reviews,
        "handoff":{"decision":"Keep the payment boundary.", "action":"Checked the evidence.",
                   "next":"Verify the result with the owner."}
    })
}

impl Agent {
    fn claim(&mut self, id: &Value, agent: &str) -> Result<Value> {
        let brief = self.reply("workflow_claim", &json!({"assignment":id, "agent":agent}))?;
        assert_eq!(brief["assignment"], *id);
        Ok(brief)
    }

    fn start_flow(&mut self, stages: &Value) -> Result<Value> {
        let flow = json!({"id":"audit","description":"Review payments.","stages":stages});
        self.reply("catalog_save", &json!({"item":flow}))?;
        self.reply("workflow_start", &json!({"name":"audit","request":"Review payments."}))
    }
}

#[test]
fn approval_requires_the_owner_even_with_the_exact_proposal_digest() -> Result<()> {
    let place = empty_repository("approval")?;
    let mut agent = Agent::at(&place)?;
    let setup = agent.reply("catalog_read", &json!({"kind":"workflow","id":"start_new"}))?;
    let stages = setup["stages"].as_array().context("setup stages")?;
    let approval = stages.iter().find(|s| s["name"] == "approval").context("approval")?;
    assert_eq!(approval["groups"][0]["tasks"], json!(["design/approval"]));
    let run = agent.start_flow(&json!([
        {"name":"proposal","groups":[{"name":"policy","objective":"Propose a layer.",
            "context":"report","tasks":["design/specification"]}]},
        approval
    ]))?;
    let writer = &only_group(&run["stages"][0])?["id"];
    let draft = agent.claim(writer, "designer")?;
    let proposal = r#"layer "low" "low" { describe std "Payments" }"#;
    let submit = json!({"assignment":writer,"position":draft["position"],"outputs":{
        "specification":{"text":proposal},"coverage":"No source yet."
    }});
    let next = agent.reply("workflow_submit", &submit)?;
    assert_eq!(next["stages"][0]["status"], "complete");
    let id = &only_group(&next["stages"][1])?["id"];
    let brief = agent.claim(id, "presenter")?;
    let digest = brief["approval"].as_str().context("missing approval digest")?;
    assert!(!digest.is_empty());
    assert!(brief["instruction"].as_str().is_some_and(|s| s.contains("Only the user can approve")));
    let inputs = brief["inputs"].as_object().context("proposal inputs")?;
    assert!(!inputs.keys().any(|key| key.ends_with(".handoff") || key.ends_with(".reviews")));
    let output = &brief["inputs"]["proposal.policy.design/specification.specification"]["id"];
    let page = agent.reply("workflow_output", &json!({"output":output}))?;
    let body = page["text"].as_str().context("missing proposal")?;
    assert_eq!(serde_json::from_str::<Value>(body)?, json!({"text":proposal}));
    let args = json!({"run":run["id"]});
    let before = agent.reply("workflow_status", &args)?;
    let consent = json!({"assignment":id,"position":brief["position"],
                         "outputs":{"consent":{"digest":digest}}});
    agent.refused("workflow_submit", &consent, "user action")?;
    agent.refused("workflow_approve", &json!({"assignment":id,"digest":digest}), "unknown tool")?;
    let legacy = json!({"workflow_id":run["id"],"position":brief["position"],"body":"Approved"});
    agent.refused("docs_append", &legacy, "invalid_argument")?;
    agent.refused("workflow_apply", &args, "unknown tool")?;
    let cli = Path::new(env!("CARGO_BIN_EXE_mcp"))
        .with_file_name(format!("stopslop{}", std::env::consts::EXE_SUFFIX));
    let attempt = Command::new(cli)
        .current_dir(&place)
        .args(["workflow", "approve", id.as_str().context("assignment")?, digest])
        .stdin(Stdio::null())
        .output()?;
    let message = String::from_utf8(attempt.stderr)?;
    assert!(!attempt.status.success() && message.contains("terminal"), "{message}");
    assert_eq!(agent.reply("workflow_status", &args)?, before);
    let approval = workflow::Approve {
        assignment: id.as_str().context("assignment")?.to_owned(),
        digest: digest.to_owned(),
    };
    let approved = approval.execute(&workflow::Project::open(&place)?)?;
    assert_eq!(approved.header.status, "complete");
    assert_eq!(agent.reply("workflow_status", &args)?, serde_json::to_value(approved)?);
    assert!(!place.join(".stopslop/stopslop.spec").try_exists()?);
    assert!(!place.join(".stopslop/stopslop.lock").try_exists()?);
    Ok(())
}

#[test]
fn plans_and_reviews_stop_before_the_first_write_or_approval() -> Result<()> {
    let place = made("read-only")?;
    let mut agent = Agent::at(&place)?;
    let spec = place.join(".stopslop/stopslop.spec");
    let source = place.join("bank.py");
    let before = (std::fs::read(&spec)?, std::fs::read(&source)?);
    for (name, mode, stages) in [
        (
            "refactor",
            "review",
            "requirements blind structure contracts discovery ownership reuse readability maintainability correctness assessment",
        ),
        (
            "design",
            "plan",
            "requirements blind structure contracts discovery assessment solution preparation",
        ),
        (
            "refactor",
            "plan",
            "requirements blind structure contracts discovery ownership reuse readability maintainability correctness assessment solution preparation",
        ),
        (
            "start_existing",
            "plan",
            "interview requirements blind structure contracts discovery purpose assessment architecture",
        ),
        (
            "start_new",
            "plan",
            "interview requirements blind structure contracts purpose architecture",
        ),
    ] {
        let start = json!({"name":name, "mode":mode, "request":"Report only. No edits."});
        let brief = agent.reply("workflow_start", &start)?;
        assert_eq!(brief["mode"], mode);
        let scheduled = brief["stages"].as_array().context("missing stages")?;
        let actual = scheduled
            .iter()
            .map(|stage| stage["name"].as_str().context("stage name"))
            .collect::<Result<Vec<_>>>()?;
        assert_eq!(actual.join(" "), stages, "{name} {mode}");
        let args = json!({"run":brief["id"]});
        agent.refused("workflow_apply", &args, "unknown tool workflow_apply")?;
        assert_eq!(agent.reply("workflow_status", &args)?, brief);
    }
    let invalid = json!({"name":"design", "mode":"review", "request":"Review bank.py"});
    agent.refused("workflow_start", &invalid, "read-only report")?;
    assert_eq!((std::fs::read(spec)?, std::fs::read(source)?), before);
    assert!(!place.join(".stopslop/stopslop.lock").try_exists()?);
    Ok(())
}
