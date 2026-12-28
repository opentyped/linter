use super::{Agent, made};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};

#[test]
fn the_worked_example_cannot_stand_in_for_evidence() -> Result<()> {
    let mut agent = Agent::at(&made("copied-example")?)?;
    let started = agent
        .reply("workflow_start", &json!({"name":"docs", "request":"Check the retry guide."}))?;
    let example = started["current"]["task"]["example"].as_str().context("example")?;
    let run = &started["run"];
    for note in [
        example.replace('\n', "  "),
        example.replace('.', " ."),
        example.replace("**Input** ", "**Input**"),
    ] {
        for status in ["done", "skipped", "blocked"] {
            let mark = json!({"run":run,"position":1,"status":status,"note":note});
            agent.refused("workflow_mark", &mark, "worked example")?;
            assert_eq!(agent.reply("workflow_status", &json!({"run":run}))?, started);
        }
    }
    Ok(())
}

#[test]
fn docs_plan_stops_before_editing_and_full_review_keeps_source_links() -> Result<()> {
    let mut agent = Agent::at(&made("docs-review")?)?;
    let mut note = json!({
        "id": "payments", "template": "note", "files": ["bank.py"],
        "body": "It is important to remember that retries must use the original payment key."
    });
    let original = agent.reply("docs_save", &note)?;
    let mut request = json!({"name":"docs", "mode":"plan", "request":"Review all documents."});
    let plan = agent.reply("workflow_start", &request)?;
    assert_eq!(plan["checklist"].as_array().context("checklist")?.len(), 1);
    assert_eq!(plan["current"]["task"]["id"], "evaluate/documentation");
    assert_eq!(plan["current"]["task"]["delegate"], true);
    assert!(plan["scope"].as_str().context("scope")?.contains("Read only"));
    let mut mark = json!({"run":plan["run"],"position":1,"status":"done",
        "note":"payments can lose the introduction. Keep the original key requirement."});
    assert!(agent.reply("workflow_mark", &mark)?["current"].is_null());
    let read = json!({"id":"payments"});
    assert_eq!(agent.reply("docs_read", &read)?, original);

    request["mode"] = json!("full");
    let full = agent.reply("workflow_start", &request)?;
    assert_ne!(full["scope"], plan["scope"]);
    mark["run"].clone_from(&full["run"]);
    let edit = agent.reply("workflow_mark", &mark)?;
    assert_eq!(edit["current"]["task"]["id"], "change/documentation");
    note["revision"].clone_from(&original["revision"]);
    note["body"] = json!("Retry with the original payment key.");
    let saved = agent.reply("docs_save", &note)?;
    assert_eq!(saved["words"], 6);
    assert_eq!(saved["files"], original["files"]);
    mark["position"] = json!(2);
    mark["note"] = json!("Trimmed the introduction. Six words remain.");
    let verify = agent.reply("workflow_mark", &mark)?;
    assert_eq!(verify["current"]["task"], plan["current"]["task"]);
    assert_eq!(verify["current"]["stage"], "verify");
    assert_eq!(agent.reply("docs_read", &read)?, saved);
    mark["position"] = json!(3);
    mark["note"] = json!("A retry still requires its original key. Source link preserved.");
    assert!(agent.reply("workflow_mark", &mark)?["current"].is_null());
    Ok(())
}

fn rejected_mark(agent: &mut Agent, mark: &Value, kind: &str, reason: &str) -> Result<Value> {
    let (text, failed) = agent.call("workflow_mark", mark)?;
    assert!(failed, "{text}");
    let error: Value = serde_json::from_str(&text)?;
    assert_eq!(error["kind"], kind);
    assert_eq!(error["reason"], reason);
    assert_eq!(error["details"]["metadata"]["run"], mark["run"].to_string());
    Ok(error)
}

#[test]
fn a_run_keeps_its_assignments_after_catalog_edits() -> Result<()> {
    let mut agent = Agent::at(&made("frozen")?)?;
    let skill = json!({"id":"bank/calls", "body":"Trace each caller."});
    let task = json!({
        "id":"review/bank", "description":"Review the bank", "when":"On a payment change",
        "goal":"Trace pay", "done":"Call sites listed", "skills":["bank/calls"], "delegate":true,
        "example":"- **Input** pay\n- **Action** Trace pay from checkout.\n- **Result** checkout.ts:18 is the caller."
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
    assert_eq!(original["current"]["task"]["example"], task["example"]);
    let run = &original["run"];
    let delete = json!({"kind":"workflow","id":"audit"});
    agent.refused("workflow_delete", &delete, "workflow_delete")?;
    assert_eq!(agent.reply("catalog_read", &delete)?, flow);
    assert_eq!(agent.reply("catalog_read", &json!({"kind":"skill","id":"bank/calls"}))?, skill);

    let mut revised = task.clone();
    revised["goal"] = json!("Trace save");
    revised["example"] = json!(
        "- **Input** save\n- **Action** Trace save from pay.\n- **Result** bank.ts:9 is the caller."
    );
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
    check_stale_mark(&mut agent, &mark, &second)
}

fn check_stale_mark(agent: &mut Agent, mark: &Value, expected: &Value) -> Result<()> {
    let error = rejected_mark(agent, mark, "aborted", "stale_position")?;
    assert_eq!(error["message"], "expected position 2, got 1. Refresh workflow_status");
    assert_eq!(error["details"]["metadata"]["expected"], "2");
    assert_eq!(&agent.reply("workflow_status", &json!({"run":mark["run"]}))?, expected);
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
    let error = rejected_mark(&mut agent, &mark, "aborted", "already_active")?;
    assert_eq!(error["message"], "already active. Read workflow_status before continuing");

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

#[test]
fn a_completed_run_rejects_further_marks() -> Result<()> {
    let mut agent = Agent::at(&made("completed")?)?;
    let start = json!({"name":"refactor", "mode":"review", "request":"Review naming."});
    let first = agent.reply("workflow_start", &start)?;
    let run = &first["run"];
    let items = first["checklist"].as_array().context("missing checklist")?;
    let mut mark = json!({"run":run, "status":"done", "note":"Reviewed naming."});
    for item in items {
        mark["position"].clone_from(&item["position"]);
        agent.reply("workflow_mark", &mark)?;
    }
    let args = json!({"run":run});
    let finished = agent.reply("workflow_status", &args)?;
    assert!(finished["current"].is_null());
    mark["note"] = json!("Replacement evidence.");
    let error = rejected_mark(&mut agent, &mark, "failed_precondition", "run_complete")?;
    assert_eq!(error["message"], "run is already complete");
    assert_eq!(agent.reply("workflow_status", &args)?, finished);
    Ok(())
}

#[test]
fn missing_runs_never_retarget_writes() -> Result<()> {
    let mut agent = Agent::at(&made("missing-run")?)?;
    let (text, failed) = agent.call("workflow_status", &json!({}))?;
    assert!(failed);
    assert_eq!(serde_json::from_str::<Value>(&text)?["reason"], "empty_history");
    let first =
        agent.reply("workflow_start", &json!({"name":"design","request":"private draft"}))?;
    for (tool, mut body) in [
        ("workflow_status", json!({})),
        ("workflow_mark", json!({"position":1,"status":"active"})),
        ("workflow_apply", json!({})),
    ] {
        body["run"] = json!(42);
        let (text, failed) = agent.call(tool, &body)?;
        assert!(failed && !text.contains("private draft"), "{text}");
        let error: Value = serde_json::from_str(&text)?;
        assert_eq!(error["reason"], "missing_run");
        assert_eq!(error["details"]["metadata"], json!({"run":"42","latest":"1"}));
        body["run"] = json!(0);
        let (text, failed) = agent.call(tool, &body)?;
        assert!(failed);
        let error: Value = serde_json::from_str(&text)?;
        assert_eq!(error["kind"], "invalid_argument");
        assert_eq!(error["details"]["fields"][0]["field"], "run");
    }
    assert_eq!(agent.reply("workflow_status", &json!({}))?, first);
    Ok(())
}
