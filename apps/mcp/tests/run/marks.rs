#[path = "links.rs"]
mod links;

use super::{Agent, CONSOLIDATE, DECISION, made};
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
    note["body"] = json!("Retry with the original payment key.");
    note["revision"].clone_from(&original["revision"]);
    reject_document_links(&mut agent, &plan, &note)?;

    let finding = "payments can lose the introduction. Keep the original key requirement.";
    let submit = json!({"workflow_id":plan["run"],"position":1,"body":finding});
    assert_eq!(agent.reply("docs_append", &submit)?["id"], plan["document_id"]);
    let record = agent.reply("docs_read", &json!({"id":plan["document_id"]}))?;
    assert!(record["body"].as_str().context("run document")?.contains(finding));
    let finish = json!({"run":plan["run"],"position":2,"status":"done","note":DECISION});
    assert!(agent.reply("workflow_mark", &finish)?["current"].is_null());
    let read = json!({"id":"payments"});
    assert_eq!(agent.reply("docs_read", &read)?, original);

    request["mode"] = json!("full");
    let full = agent.reply("workflow_start", &request)?;
    assert_ne!(full["scope"], plan["scope"]);
    let mut mark = json!({"run":full["run"],"position":1,"status":"done","note":finding});
    let edit = consolidate(&mut agent, &mark)?;
    assert_eq!(edit["current"]["task"]["id"], "change/documentation");
    note["workflow_id"].clone_from(&full["run"]);
    let saved = agent.reply("docs_save", &note)?;
    assert_eq!(saved["workflow_id"], full["run"]);
    assert_eq!(saved["words"], 6);
    assert_eq!(saved["files"], original["files"]);
    mark["position"] = json!(3);
    mark["note"] = json!("Trimmed the introduction. Six words remain.");
    let verify = consolidate(&mut agent, &mark)?;
    assert_eq!(verify["current"]["task"], plan["current"]["task"]);
    assert_eq!(verify["current"]["stage"], "verify");
    assert_eq!(agent.reply("docs_read", &read)?, saved);
    mark["position"] = json!(5);
    mark["note"] = json!("A retry still requires its original key. Source link preserved.");
    assert!(consolidate(&mut agent, &mark)?["current"].is_null());
    Ok(())
}

fn reject_document_links(agent: &mut Agent, plan: &Value, edit: &Value) -> Result<()> {
    assert_eq!(plan["checklist"].as_array().context("checklist")?.len(), 2);
    assert_eq!(plan["checklist"][1]["task"], CONSOLIDATE);
    assert_eq!(plan["current"]["task"]["id"], "evaluate/documentation");
    assert_eq!(plan["current"]["task"]["delegate"], true);
    assert!(plan["scope"].as_str().context("scope")?.contains("Read only"));
    let request = json!({"name":"refactor","mode":"review","request":"Review payment retries."});
    let review = agent.reply("workflow_start", &request)?;
    for run in [plan, &review] {
        let mut draft = edit.clone();
        draft["workflow_id"].clone_from(&run["run"]);
        agent.refused("docs_save", &draft, "read-only")?;
        draft["id"] = json!("retries");
        draft["revision"] = Value::Null;
        agent.refused("docs_save", &draft, "read-only")?;
        let page = agent.reply("docs_read", &json!({"workflow_id":run["run"]}))?;
        let linked = page["documents"].as_array().context("linked documents")?;
        assert_eq!(linked.len(), 1);
        assert_eq!(linked[0]["id"], run["document_id"]);
    }
    Ok(())
}

fn consolidate(agent: &mut Agent, mark: &Value) -> Result<Value> {
    let next = agent.reply("workflow_mark", mark)?;
    assert_eq!(next["current"]["task"]["id"], CONSOLIDATE);
    let finish = json!({"run":next["run"], "position":next["current"]["position"], "status":"done",
        "note":"Decision: Keep the retry key.\nAction: Reviewed the bank.py constraint.\nNext: Report the verified retry policy."});
    agent.reply("workflow_mark", &finish)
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
        "goal":"Trace pay", "done":"- **Deliverable** A list of payment callers.\n- **Check** Every entry links to the exact call.", "skills":["bank/calls"], "delegate":true,
        "example":"- **Input** `bank.ts` exports pay.\n- **Action** Trace pay from checkout.\n- **Result** checkout.ts:18 is the caller."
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
        "- **Input** `store.ts` exports save.\n- **Action** Trace save from pay.\n- **Result** bank.ts:9 is the caller."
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
    assert_eq!(later["checklist"].as_array().context("missing checklist")?.len(), 2);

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

fn evidence<'a>(task: &Value, finding: &'a str) -> &'a str {
    if task == CONSOLIDATE { DECISION } else { finding }
}

fn check_new_review(fresh: &Value, request: &str) -> Result<()> {
    assert_eq!(fresh["request"], request);
    assert_eq!(fresh["mode"], "review");
    assert_eq!(fresh["current"]["position"], 1);
    assert_eq!(fresh["current"]["task"]["id"], "describe/requirements");
    assert!(fresh.get("previous_run").is_none());
    for item in fresh["checklist"].as_array().context("missing checklist")? {
        assert_eq!(item["status"], "pending");
        assert!(!item["task"].as_str().context("missing task")?.starts_with("change/"));
    }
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
    assert_eq!(first["current"]["task"]["id"], "describe/requirements");
    assert_eq!(next["current"]["task"]["id"], "design/independent");
    let mut brief = next;
    loop {
        let position = &brief["current"]["position"];
        let statuses = brief["next"]["statuses"].as_array().context("missing statuses")?;
        let mut mark = json!({"run":run, "position":position, "status":"skipped", "note":" "});
        agent.refused("workflow_mark", &mark, "note")?;
        mark["note"] = json!("No supporting case.");
        if statuses.contains(&json!("skipped")) {
            let skipped = agent.reply("workflow_mark", &mark)?;
            let index = position.as_u64().context("position")? as usize - 1;
            assert_eq!(skipped["checklist"][index]["status"], "skipped");
            assert_eq!(skipped["checklist"][index]["note"], mark["note"]);
            assert_eq!(skipped["current"]["position"], index + 2);
            return Ok(());
        }
        agent.refused("workflow_mark", &mark, "required")?;
        assert_eq!(agent.reply("workflow_status", &json!({"run":run}))?, brief);
        mark["status"] = json!("done");
        mark["note"] = json!(evidence(
            &brief["current"]["task"]["id"],
            "Confirmed the bank transfer boundary and refusal for negative amounts."
        ));
        brief = agent.reply("workflow_mark", &mark)?;
    }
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
        mark["note"] = json!(evidence(&item["task"], "Reviewed naming."));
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

#[test]
fn restarted_reviews_keep_designs_private_until_comparison() -> Result<()> {
    let place = made("restarted-review")?;
    let mut agent = Agent::at(&place)?;
    let start = json!({"name":"refactor", "mode":"review", "request":"Review payment names."});
    let first = agent.reply("workflow_start", &start)?;
    let mut restart = |prior: &Value, change: &str, request: &str| -> Result<Value> {
        let run = &prior["run"];
        let position = &prior["current"]["position"];
        let block = json!({"run":run, "position":position, "status":"blocked", "note":change});
        let blocked = agent.reply("workflow_mark", &block)?;
        assert_eq!(blocked["current"]["status"], "blocked");

        let start = json!({"name":"refactor", "previous_run":run, "request":request});
        let fresh = agent.reply("workflow_start", &start)?;
        assert_ne!(fresh["run"], *run);
        check_new_review(&fresh, request)?;
        let visible = fresh.to_string();
        assert!(!visible.contains(change));
        assert!(!visible.contains(prior["request"].as_str().context("missing request")?));

        let retry = json!({"run":run, "position":position, "status":"active"});
        let (text, failed) = agent.call("workflow_mark", &retry)?;
        assert!(failed, "{text}");
        let old = agent.reply("workflow_status", &json!({"run":run}))?;
        assert_eq!(old["superseded_by"], fresh["run"]);
        assert!(old["current"].is_null());
        assert_eq!(old["checklist"], blocked["checklist"]);

        let done = json!({"run":fresh["run"], "position":1, "status":"done", "note":request});
        let next = agent.reply("workflow_mark", &done)?;
        assert_eq!(next["current"]["task"]["id"], "design/independent");
        assert!(next.get("previous_run").is_none());
        Ok(next)
    };
    let second = restart(&first, "Names must stay.", "Review storage ownership.")?;
    let third = restart(&second, "Storage stays external.", "Review payment validation.")?;
    let run = &third["run"];
    let private = "private proposal to validate amounts in a payment constructor";
    let position = &third["current"]["position"];
    let done = json!({"run":run, "position":position, "status":"done", "note":private});
    let mut brief = agent.reply("workflow_mark", &done)?;

    drop(agent);
    let mut agent = Agent::at(&place)?;
    assert_eq!(agent.reply("workflow_status", &json!({"run":run}))?, brief);
    let tasks = third["checklist"].as_array().context("missing checklist")?;
    for item in tasks.iter().skip(2) {
        assert!(brief.get("previous_run").is_none());
        assert!(!brief.to_string().contains(private));
        let doc = agent.reply("docs_read", &json!({"id":brief["document_id"]}))?;
        assert!(!doc.to_string().contains(private));
        assert_eq!(brief["current"]["task"]["id"], item["task"]);
        let mark = json!({"run":run, "position":item["position"], "status":"done",
            "note": evidence(&item["task"], "The payment service validates amounts before calling storage.")});
        brief = agent.reply("workflow_mark", &mark)?;
        if item["task"] == "design/architecture" {
            break;
        }
    }
    assert_eq!(brief["current"]["task"]["id"], "evaluate/alternatives");
    assert_eq!(brief["previous_run"], second["run"]);
    assert_eq!(brief["checklist"][1]["note"], private);

    let middle = agent.reply("workflow_status", &json!({"run":brief["previous_run"]}))?;
    assert_eq!(middle["superseded_by"], *run);
    assert_eq!(middle["previous_run"], first["run"]);
    let original = agent.reply("workflow_status", &json!({"run":middle["previous_run"]}))?;
    assert_eq!(original["superseded_by"], second["run"]);
    assert_eq!(original["checklist"][0]["note"], "Names must stay.");
    Ok(())
}
