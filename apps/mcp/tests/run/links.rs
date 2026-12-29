//! Project documents and annotations can keep historical links when new links are refused.
use super::{Agent, consolidate, made};
use crate::annotations::{READ, SAVE};
use crate::docs::GOAL;
use anyhow::{Context as _, Result};
use serde_json::{Value, json};

fn note() -> Value {
    json!({"id":"payments","template":"note","files":["bank.py"],"body":"Keep the retry key."})
}

fn reject_links(agent: &mut Agent, run: &Value, saved: &Value) -> Result<()> {
    let filter = json!({"workflow_id":run});
    let before = agent.reply("docs_read", &filter)?;
    let mut draft = note();
    draft["workflow_id"].clone_from(run);
    draft["revision"].clone_from(&saved["revision"]);
    draft["body"] = json!("Replace the retry key.");
    agent.refused("docs_save", &draft, "read-only")?;
    assert_eq!(agent.reply("docs_read", &json!({"id":"payments"}))?, *saved);
    draft["id"] = json!("retries");
    draft["revision"] = Value::Null;
    agent.refused("docs_save", &draft, "read-only")?;
    assert_eq!(agent.reply("docs_read", &filter)?, before);
    Ok(())
}

fn annotation() -> Value {
    json!({"path":"bank.py","start_line":2,"group":"payments","note":"Check retry handling."})
}

fn reject_annotations(agent: &mut Agent, run: &Value) -> Result<()> {
    let mut draft = annotation();
    let saved = agent.reply(SAVE, &draft)?;
    let before = agent.reply(READ, &json!({}))?;
    draft["workflow_id"].clone_from(run);
    draft["note"] = json!("Replace the retry key.");
    agent.refused(SAVE, &draft, "read-only")?;
    draft["id"].clone_from(&saved["id"]);
    draft["revision"].clone_from(&saved["revision"]);
    agent.refused(SAVE, &draft, "read-only")?;
    assert_eq!(agent.reply(READ, &json!({}))?, before);
    Ok(())
}

#[test]
fn annotation_runs() -> Result<()> {
    let mut agent = Agent::at(&made("annotation-documents")?)?;
    let saved = agent.reply("docs_save", &note())?;
    for (name, task) in [
        ("discovery", "design/interview"),
        ("packages", "describe/requirements"),
        ("refactor", "describe/requirements"),
        ("scope", "design/interview"),
    ] {
        let start = json!({"name":name,"request":"Review payment boundaries."});
        let run = agent.reply("workflow_start", &start)?;
        assert_eq!(run["mode"], "full");
        assert_eq!(run["current"]["task"]["id"], task);
        reject_links(&mut agent, &run["run"], &saved)?;
        if name == "scope" {
            reject_annotations(&mut agent, &run["run"])?;
        }
    }
    Ok(())
}

fn editing(agent: &mut Agent) -> Result<Value> {
    let start = json!({"name":"docs","request":"Review the payment guide."});
    let run = agent.reply("workflow_start", &start)?;
    assert_eq!(run["mode"], "full");
    let mark = json!({"run":run["run"],"position":1,"status":"done","note":"Keep the retry key."});
    let edit = consolidate(agent, &mark)?;
    assert_eq!(edit["current"]["task"]["id"], "change/documentation");
    Ok(edit)
}

fn supersede(agent: &mut Agent, edit: &Value) -> Result<()> {
    let run = &edit["run"];
    let mark = json!({"run":run,"position":edit["current"]["position"],"status":"blocked",
                      "note":"The owner changed the scope."});
    agent.reply("workflow_mark", &mark)?;
    let restart = json!({"name":"docs","previous_run":run,"request":"Review transfers only."});
    let fresh = agent.reply("workflow_start", &restart)?;
    let old = agent.reply("workflow_status", &json!({"run":run}))?;
    assert_eq!(old["superseded_by"], fresh["run"]);
    assert!(old["current"].is_null());
    Ok(())
}

#[test]
fn superseded_links() -> Result<()> {
    let mut agent = Agent::at(&made("superseded-documents")?)?;
    let saved = agent.reply("docs_save", &note())?;
    let edit = editing(&mut agent)?;
    let mut guide = note();
    guide["id"] = json!("guide");
    guide["workflow_id"].clone_from(&edit["run"]);
    let original = agent.reply("docs_save", &guide)?;
    let mut draft = annotation();
    draft["workflow_id"].clone_from(&edit["run"]);
    let linked = agent.reply(SAVE, &draft)?;
    supersede(&mut agent, &edit)?;
    reject_annotations(&mut agent, &edit["run"])?;
    retain_annotation(&mut agent, draft, &linked["id"])?;
    retain_link(&mut agent, guide, original)?;
    reject_links(&mut agent, &edit["run"], &saved)
}

fn retain_annotation(agent: &mut Agent, mut draft: Value, id: &Value) -> Result<()> {
    let read = json!({"id":id});
    let current = agent.reply(READ, &read)?;
    assert_eq!(current["workflow_id"], draft["workflow_id"]);
    draft["id"].clone_from(id);
    draft["revision"].clone_from(&current["revision"]);
    draft["note"] = json!("Reuse the key on retry.");
    let edited = agent.reply(SAVE, &draft)?;
    assert_eq!(edited["workflow_id"], draft["workflow_id"]);
    assert_eq!(edited["note"], draft["note"]);
    assert_eq!(agent.reply(READ, &read)?, edited);
    Ok(())
}

fn retain_link(agent: &mut Agent, mut guide: Value, mut saved: Value) -> Result<()> {
    let run = guide["workflow_id"].clone();
    for body in ["Retain the original key.", "Reuse the key on retry."] {
        guide["revision"].clone_from(&saved["revision"]);
        guide["body"] = json!(body);
        saved = agent.reply("docs_save", &guide)?;
        assert_eq!(saved["workflow_id"], run);
        guide.as_object_mut().context("document")?.remove("workflow_id");
    }
    assert_eq!(agent.reply("docs_read", &json!({"id":"guide"}))?, saved);
    Ok(())
}

#[test]
fn goal_approval() -> Result<()> {
    let mut agent = Agent::at(&made("goal-history")?)?;
    let edit = editing(&mut agent)?;
    let mut goal = json!({"id":"goal","template":"goal","body":GOAL,"workflow_id":edit["run"]});
    let saved = agent.reply("docs_save", &goal)?;
    supersede(&mut agent, &edit)?;
    agent.reply("workflow_start", &json!({"name":"scope","request":"Review transfers."}))?;
    goal["body"] = json!(GOAL.replace("No loans.", "No mortgages."));
    goal["revision"].clone_from(&saved["revision"]);
    agent.refused("docs_save", &goal, "human approval")?;
    goal.as_object_mut().context("document")?.remove("workflow_id");
    agent.refused("docs_save", &goal, "human approval")?;
    assert_eq!(agent.reply("docs_read", &json!({"id":"goal"}))?, saved);
    Ok(())
}
