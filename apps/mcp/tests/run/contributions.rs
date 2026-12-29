use super::{Agent, CONSOLIDATE, DECISION, made};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::{sync::Barrier, thread};

const ARCHITECTURE: &str = "bank.py owns both pay and save.";
const TESTS: &str = "No test checks the amount passed to save.";
const REVIEW: &str = "Decision: Keep the existing payment boundary.\n\
                      Action: Verified the missing amount check.\n\
                      Next: Identify the affected callers.";
const SCOPE: &str = "Only pay calls save in bank.py.";

fn review(agent: &mut Agent) -> Result<Value> {
    let flow = json!({"id":"audit","description":"Review payments","steps":[
        {"name":"review","parallel":true,"tasks":["evaluate/architecture","evaluate/tests"]},
        {"name":"scope","tasks":["describe/scope"]}
    ]});
    agent.reply("catalog_save", &json!({"item":flow}))?;
    let brief = agent.reply("workflow_start", &json!({"name":"audit","request":"Review pay."}))?;
    assert_eq!(brief["ready"], json!([1, 2]));
    assert_eq!(brief["current"]["task"]["id"], "evaluate/architecture");
    assert_eq!(brief["parallel"][0]["item"]["task"]["id"], "evaluate/tests");
    Ok(brief)
}

fn submission(run: &Value, position: usize, body: &str) -> Value {
    json!({"workflow_id":run,"position":position,"body":body})
}

fn check_submissions(agent: &mut Agent, brief: &Value) -> Result<()> {
    let status = agent.reply("workflow_status", &json!({"run":brief["run"]}))?;
    assert_eq!(status["ready"], json!([3]));
    assert_eq!(status["current"]["task"]["id"], CONSOLIDATE);
    let doc = agent.reply("docs_read", &json!({"id":brief["document_id"]}))?;
    assert_eq!(doc["workflow_id"], brief["run"]);
    let body = doc["body"].as_str().context("missing run document")?;
    for (index, note) in [ARCHITECTURE, TESTS].into_iter().enumerate() {
        assert_eq!(status["checklist"][index]["status"], "done");
        assert_eq!(status["checklist"][index]["note"], note);
        assert_eq!(body.matches(note).count(), 1, "{body}");
    }
    assert!(body.find(ARCHITECTURE) < body.find(TESTS), "{body}");
    Ok(())
}

#[test]
fn out_of_order_results_are_consolidated_without_losing_evidence() -> Result<()> {
    let place = made("out-of-order")?;
    let mut coordinator = Agent::at(&place)?;
    let mut reader = Agent::at(&place)?;
    let brief = review(&mut coordinator)?;
    let run = &brief["run"];
    let status = json!({"run":run});
    let read = json!({"id":brief["document_id"]});
    let done =
        |position, note: &str| json!({"run":run,"position":position,"status":"done","note":note});

    let blocker = json!({"run":run,"position":2,"status":"blocked","note":"Missing test fixture."});
    let paused = coordinator.reply("workflow_mark", &blocker)?;
    reader.refused("docs_append", &submission(run, 2, TESTS), "blocked")?;
    assert_eq!(coordinator.reply("workflow_status", &status)?, paused);

    let claim = json!({"run":run,"position":2,"status":"active"});
    let claimed = reader.reply("workflow_mark", &claim)?;
    assert_eq!(claimed["checklist"][1]["status"], "active");
    let receipt = reader.reply("docs_append", &submission(run, 2, TESTS))?;
    assert_eq!(receipt["status"], "done");
    assert_eq!(receipt["ready"], json!([1]));
    let pending = coordinator.reply("workflow_status", &status)?;
    assert_eq!(pending["ready"], json!([1]));
    assert_eq!(pending["checklist"][1]["note"], TESTS);
    let evidence = coordinator.reply("docs_read", &read)?;
    assert_eq!(evidence["body"].as_str().context("missing evidence")?.matches(TESTS).count(), 1);
    coordinator.refused("workflow_mark", &done(3, REVIEW), "stale_position")?;
    coordinator.refused("workflow_mark", &done(2, "Replacement"), "stale_position")?;
    reader.refused("docs_append", &submission(run, 2, "Replacement"), "stale_position")?;
    assert_eq!(coordinator.reply("workflow_status", &status)?, pending);
    assert_eq!(coordinator.reply("docs_read", &read)?, evidence);

    coordinator.reply("workflow_mark", &done(1, ARCHITECTURE))?;
    check_submissions(&mut reader, &brief)?;
    let blank = "Decision: Keep pay.\nAction:   \nNext: Review callers.";
    coordinator.refused("workflow_mark", &done(3, blank), "Action:")?;
    let incomplete = "Decision: Keep pay.\nAction: Reviewed bank.py.";
    reader.refused("docs_append", &submission(run, 3, incomplete), "Next:")?;
    coordinator.refused("workflow_mark", &done(4, SCOPE), "stale_position")?;
    let next = coordinator.reply("workflow_mark", &done(3, REVIEW))?;
    assert_eq!(next["ready"], json!([4]));
    assert_eq!(next["current"]["task"]["id"], "describe/scope");
    let closing = coordinator.reply("workflow_mark", &done(4, SCOPE))?;
    assert_eq!(closing["ready"], json!([5]));
    assert_eq!(closing["current"]["task"]["id"], CONSOLIDATE);
    coordinator.reply("workflow_mark", &done(5, DECISION))?;
    check_completed_run(&mut reader, &brief)
}

fn check_completed_run(reader: &mut Agent, brief: &Value) -> Result<()> {
    let run = &brief["run"];
    let read = json!({"id":brief["document_id"]});
    let summary = reader.reply("docs_read", &read)?;
    reader.refused("docs_append", &submission(run, 1, "Late replacement"), "run_complete")?;
    assert_eq!(reader.reply("docs_read", &read)?, summary);
    let body = summary["body"].as_str().context("missing summary")?;
    for line in REVIEW.lines().chain(DECISION.lines()) {
        assert_eq!(body.matches(line).count(), 1, "{body}");
    }
    for note in [ARCHITECTURE, TESTS, SCOPE] {
        assert!(!body.contains(note), "{body}");
    }

    let finished = reader.reply("workflow_status", &json!({"run":run}))?;
    assert_eq!(finished["ready"], json!([]));
    assert!(finished["current"].is_null());
    for (index, note) in [ARCHITECTURE, TESTS, REVIEW, SCOPE, DECISION].into_iter().enumerate() {
        assert_eq!(finished["checklist"][index]["note"], note);
    }
    Ok(())
}

#[test]
fn concurrent_submissions_reload_once_in_task_order() -> Result<()> {
    let place = made("concurrent-submissions")?;
    let mut first = Agent::at(&place)?;
    let mut second = Agent::at(&place)?;
    let brief = review(&mut first)?;
    let architecture = submission(&brief["run"], 1, ARCHITECTURE);
    let tests = submission(&brief["run"], 2, TESTS);
    let start = Barrier::new(2);
    thread::scope(|scope| {
        let writer = scope.spawn(|| {
            start.wait();
            first.reply("docs_append", &architecture)
        });
        start.wait();
        second.reply("docs_append", &tests)?;
        writer.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })?;
    drop((first, second));
    check_submissions(&mut Agent::at(&place)?, &brief)
}

#[test]
fn a_submission_cannot_grant_approval() -> Result<()> {
    let mut agent = Agent::at(&made("submission-approval")?)?;
    let flow = json!({"id":"accept","description":"Approve payments",
        "steps":[{"name":"decision","tasks":["design/approval"]}]});
    agent.reply("catalog_save", &json!({"item":flow}))?;
    let brief =
        agent.reply("workflow_start", &json!({"name":"accept","request":"Approve pay."}))?;
    assert_eq!(brief["ready"], json!([1]));
    let run = &brief["run"];
    let read = json!({"id":brief["document_id"]});
    let before = agent.reply("docs_read", &read)?;
    agent.refused("docs_append", &submission(run, 1, "Approved"), "person")?;
    let direct = json!({"id":brief["document_id"], "body":"Approved"});
    agent.refused("docs_append", &direct, "managed")?;
    assert_eq!(agent.reply("workflow_status", &json!({"run":run}))?, brief);
    assert_eq!(agent.reply("docs_read", &read)?, before);
    Ok(())
}

#[test]
fn authored_documents_leave_later_runs_available() -> Result<()> {
    let place = made("occupied-run-ids")?;
    let mut author = Agent::at(&place)?;
    let mut saved = Vec::new();
    for id in ["workflows/1", "workflows/2", "workflows/4"] {
        let note = json!({"id":id,"template":"note","files":["bank.py"],"body":"Keep this note."});
        saved.push(author.reply("docs_save", &note)?);
    }
    let mut coordinator = Agent::at(&place)?;
    for expected in [3, 5] {
        let request = json!({"name":"design","request":"Review payment boundaries."});
        let run = coordinator.reply("workflow_start", &request)?;
        assert_eq!(run["run"], expected);
        let id = format!("workflows/{expected}");
        assert_eq!(run["document_id"], id);
        let doc = author.reply("docs_read", &json!({"id":id}))?;
        assert_eq!(doc["workflow_id"], expected);
    }
    for note in saved {
        let read = author.reply("docs_read", &json!({"id":note["id"]}))?;
        assert_eq!(read["body"], note["body"]);
        assert_eq!(read["revision"], note["revision"]);
    }
    Ok(())
}
