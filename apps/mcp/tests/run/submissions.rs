//! Evidence and instructions survive retries, catalog changes and fresh MCP processes.
use super::{Agent, Client, checkout, made, only_group, task};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};

#[test]
fn a_long_request_leaves_room_for_the_task_and_resumes_at_exact_byte_offsets() -> Result<()> {
    let place = made("long-request")?;
    let mut owner = Agent::at(&place)?;
    let report = task(
        "audit/summary",
        &json!({"summary":{
            "type":"data","description":"Summary.","schema":{"type":"string"}
        }}),
    );
    let plan = json!({"id":"audit","description":"Review payments.","stages":[
        {"name":"audit","groups":[{"name":"calls","objective":"Trace amount.","tasks":["audit/summary"]}]}
    ]});
    save_catalog(&mut owner, &[&report, &plan])?;
    let request = format!("{}last item", "🧩 case\n".repeat(10_000));
    let run = owner.reply("workflow_start", &json!({"name":"audit","request":request}))?;
    let id = &only_group(&run["stages"][0])?["id"];
    let mut lead = Client::at(&place)?;
    let status = lead.reply("workflow_status", &json!({"run":run["id"]}))?;
    assert!(status.len() < 1500 && !status.contains("last item"));
    let mut page = lead.reply("workflow_claim", &json!({"assignment":id,"agent":"analyst"}))?;
    assert!(page.contains("Trace amount.") && page.contains("## How to submit"));
    assert!(page.contains("## Full request") && page.contains("**Continued.**"));
    let mut delegate = Client::assigned(&place, id)?;
    assert_eq!(page, delegate.reply("workflow_brief", &json!({}))?);
    let mut assembled = String::new();
    loop {
        assert!(page.lines().count() <= 144 && page.len() < 12600);
        let Some((head, footer)) = page.rsplit_once("\n\n**Continued.**") else {
            assembled.push_str(&page);
            break;
        };
        assembled.push_str(head);
        let offset = footer
            .split_once("offset=")
            .context("offset")?
            .1
            .split_once('`')
            .context("end of offset")?
            .0
            .parse::<usize>()?;
        assert_eq!(assembled.len(), offset);
        page = delegate.reply("workflow_brief", &json!({"offset":offset}))?;
    }
    assert!(assembled.ends_with(&request));
    Ok(())
}

#[test]
fn the_last_writer_can_repair_a_broken_build_before_a_read_only_task_finishes_the_stage()
-> Result<()> {
    let place = made("last-writer")?;
    let mut lead = Agent::at(&place)?;
    let build = task(
        "change/build",
        &json!({"copy":{
            "type":"patch", "description":"Copy the payment module.", "verify":["build"]
        }}),
    );
    let edit = task(
        "change/edit",
        &json!({"fix":{
            "type":"patch", "description":"Update the payment module."
        }}),
    );
    let report = task(
        "audit/summary",
        &json!({"count":{
            "type":"data", "description":"Number of files.", "schema":{"type":"integer"}
        }}),
    );
    save_catalog(&mut lead, &[&build, &edit, &report])?;
    let run = lead.start_flow(&json!([{"name":"update","groups":[
        {"name":"bank","objective":"Keep both copies identical.","tasks":["change/build","change/edit","audit/summary"]}
    ]}]))?;
    let id = &only_group(&run["stages"][0])?["id"];
    let claim = lead.claim(id, "editor")?;
    let root = checkout(&claim)?;
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_mcp"));
    command.arg("-C").arg(&place).env(
        "STOPSLOP_BUILD",
        json!(["git", "diff", "--no-index", "--exit-code", "bank.py", "copy.py"]).to_string(),
    );
    let mut editor = Client::start(&mut command)?;
    std::fs::copy(root.join("bank.py"), root.join("copy.py"))?;
    let send = |position| json!({"assignment":id, "position":position});
    editor.reply("workflow_submit", &send(1))?;
    std::fs::write(root.join("bank.py"), "def pay(): return 42\n")?;
    editor.refused("workflow_submit", &send(2), "STOPSLOP_BUILD failed")?;
    assert_eq!(lead.reply("workflow_brief", &json!({"assignment":id}))?["position"], 2);
    std::fs::copy(root.join("bank.py"), root.join("copy.py"))?;
    editor.reply("workflow_submit", &send(2))?;
    let done = lead
        .reply("workflow_submit", &json!({"assignment":id, "position":3,"outputs":{"count":2}}))?;
    assert_eq!(done["status"], "review");
    assert_eq!(done["stages"][0]["status"], "complete");
    Ok(())
}

#[test]
fn a_run_keeps_its_instructions_and_output_contract_after_catalog_edits() -> Result<()> {
    let place = made("frozen")?;
    let mut agent = Agent::at(&place)?;
    let skill = json!({"id":"bank/calls","body":"Trace each caller.","preload":true});
    let guidance = json!({"id":"bank/ledger","body":"Check both ledger entries.","preload":true});
    let outputs = json!({
        "count":{"type":"data","description":"Number of callers.","schema":{"type":"integer","minimum":1}},
        "risks":{"type":"data","description":"Risks found.","schema":{"type":"string"},"optional":true}
    });
    let mut original = task("review/bank", &outputs);
    original["skills"] = json!(["bank/calls"]);
    save_catalog(&mut agent, &[&skill, &guidance, &original])?;
    let run = agent.start_flow(&json!([{"name":"review","groups":[
        {"name":"calls","objective":"Check twice.","tasks":[
            "review/bank",{"task":"review/bank","as":"recheck"}
        ]}
    ]}]))?;
    let id = &only_group(&run["stages"][0])?["id"];
    change_catalog(&mut agent, &run, &original)?;
    drop(agent);

    let mut agent = Agent::at(&place)?;
    assert_eq!(agent.reply("workflow_status", &json!({"run":run["id"]}))?, run);
    let first = agent.claim(id, "reader")?;
    assert_eq!(first["task"], original);
    check_lessons(&first, &skill, &guidance)?;
    let mut submit = json!({"assignment":id, "position":first["position"],
                            "outputs":{"count":1}});
    agent.refused("workflow_submit", &submit, "missing output risks")?;
    submit["omitted"] = json!({"risks":"No other callers."});
    submit["outputs"]["count"] = json!(0);
    agent.refused("workflow_submit", &submit, "count")?;
    submit["outputs"]["count"] = json!(1);
    let progress = agent.reply("workflow_submit", &submit)?;
    assert_eq!(progress["stages"][0]["status"], "active");
    assert_eq!(only_group(&progress["stages"][0])?["id"], *id);
    let second = agent.reply("workflow_brief", &json!({"assignment":id}))?;
    assert_eq!(second["position"], 2);
    assert_eq!(second["task"], original);
    assert_eq!(second["skills"], first["skills"]);
    assert!(second["inputs"]["review.calls.review/bank.count"]["id"].is_number());
    agent.refused("workflow_submit", &submit, "position")?;
    assert_eq!(agent.reply("workflow_status", &json!({"run":run["id"]}))?, progress);
    submit["position"].clone_from(&second["position"]);
    let finished = agent.reply("workflow_submit", &submit)?;
    assert_eq!(finished["status"], "complete");
    check_accepted_tasks(&finished, &submit)?;
    agent.refused("workflow_submit", &submit, "no active stage")?;
    assert_eq!(agent.reply("workflow_status", &json!({"run":run["id"]}))?, finished);
    Ok(())
}

fn check_accepted_tasks(finished: &Value, submit: &Value) -> Result<()> {
    let tasks = only_group(&finished["stages"][0])?["tasks"].as_array().context("tasks")?;
    assert_eq!(tasks.len(), 2);
    for (task, alias) in tasks.iter().zip(["review/bank", "recheck"]) {
        assert_eq!(task["alias"], alias);
        let accepted = task["attempts"].as_array().and_then(|a| a.last()).context("attempt")?;
        assert_eq!(accepted["verdict"], "passed");
        assert_eq!(accepted["verification"]["omitted"], submit["omitted"]);
    }
    Ok(())
}

fn check_lessons(first: &Value, skill: &Value, guidance: &Value) -> Result<()> {
    let steps = first["instruction"].as_str().context("missing instruction")?;
    assert!(steps.contains("workflow_submit") && steps.contains("blocked"), "{steps}");
    assert!(steps.contains("preload/subagent"), "{steps}");
    let lessons = first["skills"].as_array().context("missing skills")?;
    assert_eq!(lessons.first(), Some(skill));
    assert_eq!(lessons.iter().filter(|s| *s == skill).count(), 1);
    assert!(lessons.contains(guidance));
    Ok(())
}

fn save_catalog(agent: &mut Agent, items: &[&Value]) -> Result<()> {
    for item in items {
        agent.reply("catalog_save", &json!({"item":item}))?;
    }
    Ok(())
}

fn change_catalog(agent: &mut Agent, run: &Value, original: &Value) -> Result<()> {
    let key = json!({"kind":"workflow","id":"audit"});
    let mut flow = agent.reply("catalog_read", &key)?;
    flow["stages"][0]["groups"][0]["tasks"] = json!(["review/bank"]);
    let mut revised = original.clone();
    revised["instructions"] = json!("Trace save only.");
    revised["outputs"]["count"]["schema"]["minimum"] = json!(2);
    let lesson = json!({"id":"bank/calls","body":"Check return values."});
    agent.reply("catalog_delete", &json!({"kind":"skill","id":"bank/ledger"}))?;
    save_catalog(agent, &[&lesson, &revised, &flow])?;
    let later =
        agent.reply("workflow_start", &json!({"name":"audit","request":"Review again."}))?;
    assert_ne!(later["id"], run["id"]);
    let group = &later["stages"][0]["assignments"][0];
    assert_eq!(group["tasks"].as_array().context("tasks")?.len(), 1);
    let brief = agent.reply("workflow_brief", &json!({"assignment":group["id"]}))?;
    assert_eq!(brief["task"], revised);
    let lessons = brief["skills"].as_array().context("missing skills")?;
    assert_eq!(lessons.first(), Some(&lesson));
    assert!(lessons.iter().all(|s| s["id"] != "bank/ledger"));
    agent.reply("catalog_delete", &key)?;
    agent.refused("catalog_read", &key, "not_found")?;
    Ok(())
}

#[test]
fn missing_runs_and_assignments_never_retarget_writes() -> Result<()> {
    let mut agent = Agent::at(&made("missing-run")?)?;
    agent.refused("workflow_status", &json!({}), "not_found")?;
    let first =
        agent.reply("workflow_start", &json!({"name":"design","request":"private draft"}))?;
    let missing = first["id"].as_i64().context("run")? + 1;
    for (tool, args) in [
        ("workflow_status", json!({"run":missing})),
        ("workflow_diff", json!({"run":missing})),
        ("workflow_claim", json!({"assignment":"missing","agent":"writer"})),
        ("workflow_submit", json!({"assignment":"missing","position":1,"blocked":"check"})),
        ("workflow_start", json!({"name":"design","previous_run":missing,"request":"Revised."})),
    ] {
        let (text, failed) = agent.call(tool, &args)?;
        assert!(failed && !text.contains("private draft"), "{text}");
        assert_eq!(serde_json::from_str::<Value>(&text)?["kind"], "not_found", "{text}");
    }
    for tool in ["workflow_status", "workflow_diff"] {
        agent.refused(tool, &json!({"run":0}), "invalid_argument")?;
    }
    assert_eq!(agent.reply("workflow_status", &json!({}))?, first);
    Ok(())
}

#[test]
fn restarted_reviews_give_blind_designers_only_the_new_requirements() -> Result<()> {
    let place = made("restarted-review")?;
    let mut agent = Agent::at(&place)?;
    let start = json!({"name":"refactor","mode":"review","request":"Review payment names."});
    let first = agent.reply("workflow_start", &start)?;
    let stage = &first["stages"][0];
    let old = &stage["assignments"][0]["id"];
    let request =
        json!({"name":"refactor","previous_run":first["id"],"request":"Inspect bank.py."});
    agent.refused("workflow_start", &request, "block")?;
    let brief = agent.claim(old, "reader")?;
    let blocked =
        json!({"assignment":old,"position":brief["position"],"blocked":"Names must stay."});
    let paused = agent.reply("workflow_submit", &blocked)?;
    let next = agent.reply("workflow_start", &request)?;
    assert_eq!(next["previous_run"], first["id"]);
    assert_eq!(next["mode"], "review");
    assert!(!next.to_string().contains("Names must stay."));
    let superseded = agent.reply("workflow_status", &json!({"run":first["id"]}))?;
    assert_eq!(superseded["status"], "superseded");
    assert_eq!(
        superseded["stages"][0]["assignments"][0]["tasks"],
        paused["stages"][0]["assignments"][0]["tasks"]
    );
    agent.refused("workflow_claim", &json!({"assignment":old,"agent":"reader"}), "superseded")?;
    agent.refused(
        "code_outline",
        &json!({"assignment":old,"targets":["bank.py"]}),
        "superseded",
    )?;

    let id = &only_group(&next["stages"][0])?["id"];
    let brief = agent.claim(id, "analyst")?;
    let requirements = json!({"outcomes":[{
        "person":"Sender","decision":"Retry a transfer after a lost receipt",
        "why":"Avoid paying twice","known":["Original transfer reference and amount"],
        "input":"Resend $15 with the same reference","result":"Duplicate refused",
        "effects":[],"failures":["Duplicate reference"],
        "examples":["Send $15 as T7 twice. Only the first send debits $15."]
    }],"constraints":["Reject duplicate transfers."],"exclusions":["Loans"]});
    let submit = json!({"assignment":id,"position":brief["position"],"outputs":{
        "brief":requirements,"evidence":{"obligations":[{"outcome":"Reject duplicates.",
            "sources":["bank.py:2"]}],"questions":[]}
    }});
    let progress = agent.reply("workflow_submit", &submit)?;
    assert_eq!(progress["stages"][0]["status"], "complete");
    let groups = &progress["stages"][1]["assignments"];
    assert_eq!(groups[2]["role"], "coordinator");
    assert_eq!(groups[2]["status"], "waiting");
    drop(agent);

    check_designers(&place, groups, &requirements)
}

fn check_designers(place: &std::path::Path, groups: &Value, requirements: &Value) -> Result<()> {
    let mut fresh = Agent::at(place)?;
    let design = fresh.claim(&groups[0]["id"], "independent")?;
    assert_eq!(design["task"]["id"], "design/independent");
    assert_eq!(design["request"], requirements.to_string());
    assert!(design["worktree"].is_null());
    let inputs = design["inputs"].as_object().context("inputs")?;
    assert_eq!(inputs.len(), 1);
    assert!(inputs.contains_key("requirements.brief.describe/requirements.brief"));
    let search = json!({"assignment":design["assignment"],"query":"save"});
    fresh.refused("code_search", &search, "no project checkout")?;
    let proposal = json!({"concepts":[{
        "name":"Ledger","definition":"Record of accepted transfers",
        "decision":"Accept each transfer reference once","state":["Posted transfers"],
        "questions":["Has T7 already posted?"],"parts":[],"dependencies":[]
    }],"order":["Ledger"],"flows":[{
        "case":"Send $15 as T7 twice",
        "pseudocode":"Atomically refuse an existing reference or post the transfer once",
        "exits":["First send debits $15","Retry refused without another debit"]
    }],"variants":[],"paths":["private-ledger"],"imports":[]});
    let submit = json!({"assignment":design["assignment"], "position":design["position"],
                        "outputs":{"proposal":proposal}});
    let receipt = fresh.reply("workflow_submit", &submit)?;
    assert_eq!(
        receipt,
        json!({"assignment":design["assignment"],"position":1,
                               "verdict":"passed","complete":true})
    );
    let other = fresh.claim(&groups[1]["id"], "primary")?;
    assert_eq!(other["inputs"], design["inputs"]);
    assert_eq!(other["request"], design["request"]);
    assert!(!other.to_string().contains("private-ledger"));
    let mut scoped = Agent::assigned(place, &other["assignment"])?;
    assert_eq!(scoped.reply("workflow_brief", &json!({}))?, other);
    let input = inputs.values().next().context("requirements")?;
    let page = scoped.reply("workflow_output", &json!({"output":input["id"]}))?;
    assert_eq!(page["text"], requirements.to_string());
    let latest = fresh.reply("workflow_status", &json!({"run":other["run"]}))?;
    let sibling = &latest["stages"][1]["assignments"][0]["tasks"][0]["attempts"][0]["outputs"][0];
    assert!(sibling["id"].is_number());
    scoped.refused("workflow_output", &json!({"output":sibling["id"]}), "permission_denied")?;
    let blocked = scoped.reply("workflow_submit", &json!({"position":1,"blocked":"Clarify."}))?;
    assert_eq!(
        blocked,
        json!({"assignment":other["assignment"],"position":1,
                               "verdict":"blocked","complete":false})
    );
    scoped.refused("workflow_brief", &json!({}), "unknown tool")?;
    Ok(())
}

#[test]
fn blind_design_sees_only_the_last_published_revision_in_stage_order() -> Result<()> {
    let place = made("revised-brief")?;
    let mut agent = Agent::at(&place)?;
    let brief = json!({"name":"terms","objective":"Confirm how long refunds take.",
        "tasks":["describe/requirements"],"context":"report",
        "publish":["describe/requirements.brief"]});
    let mut run = agent.start_flow(&json!([
        {"name":"initial","groups":[brief]},
        {"name":"amended","groups":[brief]},
        {"name":"plan","groups":[{"name":"design","objective":"Design refunds.",
            "tasks":["design/independent"],"context":"blind"}]}
    ]))?;
    for (index, delay) in ["Two days", "Five days"].into_iter().enumerate() {
        let id = &only_group(&run["stages"][index])?["id"];
        agent.claim(id, "analyst")?;
        let submit = json!({"assignment":id, "position":1, "outputs":{
            "brief":{"outcomes":[{"person":"Buyer","decision":"Claim refund",
                "why":"Return a purchase","known":["Payment receipt"],"input":"Order number",
                "result":delay,"effects":[],"failures":[],"examples":["Refund by transfer."]}],
                "constraints":[],"exclusions":[]},
            "evidence":{"obligations":[{"outcome":delay,"sources":["Return policy"]}],"questions":[]}
        }});
        run = agent.reply("workflow_submit", &submit)?;
        assert_eq!(run["stages"][index]["status"], "complete");
        assert_eq!(run["stages"][index + 1]["status"], "active");
    }
    let id = &only_group(&run["stages"][2])?["id"];
    let design = agent.claim(id, "designer")?;
    let inputs = design["inputs"].as_object().context("missing requirements")?;
    assert_eq!(inputs.len(), 1);
    assert!(inputs.contains_key("amended.terms.describe/requirements.brief"));
    let request: Value = serde_json::from_str(design["request"].as_str().context("request")?)?;
    assert_eq!(request["outcomes"][0]["result"], "Five days");
    let outputs = &run["stages"][0]["assignments"][0]["tasks"][0]["attempts"][0]["outputs"];
    let old = outputs
        .as_array()
        .context("old outputs")?
        .iter()
        .find(|o| o["name"] == "brief")
        .context("old brief")?;
    Agent::assigned(&place, id)?.refused(
        "workflow_output",
        &json!({"output":old["id"]}),
        "permission_denied",
    )
}
