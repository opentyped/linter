//! Source reviews over the public MCP boundary.
use super::{Agent, item, made};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::fs::write;

pub(super) const READ: &str = "annotations_read";
pub(super) const SAVE: &str = "annotations_save";
pub(super) const DELETE: &str = "annotations_delete";

fn input() -> Value {
    json!({"path":"bank.py","start_line":2,"group":"payments","note":"Check the return value."})
}

fn check_schema(agent: &mut Agent) -> Result<()> {
    let list = agent.ask("tools/list", &json!({}))?;
    let tools = list["tools"].as_array().context("no tools")?;
    for (name, required) in
        [(READ, ""), (SAVE, "group note path start_line"), (DELETE, "id revision")]
    {
        let tool = tools.iter().find(|tool| tool["name"] == name).context("missing tool")?;
        let schema = &tool["inputSchema"];
        assert_eq!(schema["additionalProperties"], false, "{name}");
        let mut fields: Vec<String> = match schema.get("required") {
            Some(value) => serde_json::from_value(value.clone())?,
            None => Vec::new(),
        };
        fields.sort_unstable();
        assert_eq!(fields.join(" "), required, "{name}");
    }
    Ok(())
}

fn reviewed(agent: &mut Agent) -> Result<Value> {
    let page = agent.reply("code_expand", &json!({"targets":["bank.py:2"],"context":0}))?;
    let selected = item(&page, "selected")?;
    assert_eq!(selected["line"], 2);
    assert_eq!(selected["end_line"], 2);
    assert!(selected["revision"].is_string());
    let mut note = input();
    note["start_line"].clone_from(&selected["line"]);
    note["end_line"].clone_from(&selected["end_line"]);
    note["source_revision"].clone_from(&selected["revision"]);
    Ok(note)
}

#[test]
fn annotation_edits_and_deletes_require_the_latest_revision() -> Result<()> {
    let mut agent = Agent::at(&made("annotation-edits")?)?;
    let mut note = input();
    let first = agent.reply(SAVE, &note)?;
    assert_eq!(first["end_line"], 2);
    assert_eq!(first["stale"], false);
    let id = json!({"id":first["id"]});
    assert_eq!(agent.reply(READ, &id)?, first);
    note["id"].clone_from(&first["id"]);
    note["note"] = json!("Keep the original amount.");
    agent.refused(SAVE, &note, "revision")?;
    agent.refused(DELETE, &id, "revision")?;
    note["revision"].clone_from(&first["revision"]);
    let changed = agent.reply(SAVE, &note)?;
    assert_eq!(changed["note"], note["note"]);
    assert_ne!(changed["revision"], first["revision"]);
    agent.refused(SAVE, &note, "stale_revision")?;
    let mut delete = json!({"id":first["id"],"revision":first["revision"]});
    agent.refused(DELETE, &delete, "stale_revision")?;
    assert_eq!(agent.reply(READ, &id)?, changed);
    delete["revision"].clone_from(&changed["revision"]);
    assert_eq!(agent.reply(DELETE, &delete)?, id);
    agent.refused(READ, &id, "not_found")?;
    assert_eq!(agent.reply(READ, &json!({}))?, json!({"annotations":[]}));
    Ok(())
}

#[test]
fn code_expand_guards_creation_and_review_of_changed_lines() -> Result<()> {
    let place = made("annotation-review")?;
    let mut agent = Agent::at(&place)?;
    let reviewed_note = reviewed(&mut agent)?;
    let first = agent.reply(SAVE, &reviewed_note)?;
    assert!(first.get("source").is_none() && first.get("source_revision").is_none());
    write(place.join("bank.py"), "def save(amount):\n    return amount + 2\n")?;
    agent.refused(SAVE, &reviewed_note, "stale_source")?;
    let id = json!({"id":first["id"]});
    let stale = agent.reply(READ, &id)?;
    assert_eq!(stale["stale"], true);
    assert_eq!(agent.reply(READ, &json!({"stale":true}))?, json!({"annotations":[stale]}));
    let mut edit = input();
    edit["id"].clone_from(&stale["id"]);
    edit["revision"].clone_from(&stale["revision"]);
    agent.refused(SAVE, &edit, "missing_source_revision")?;
    edit["source_revision"].clone_from(&reviewed(&mut agent)?["source_revision"]);
    let updated = agent.reply(SAVE, &edit)?;
    assert_eq!(updated["stale"], false);
    assert_eq!(agent.reply(READ, &id)?, updated);
    edit["revision"].clone_from(&updated["revision"]);
    edit["start_line"] = json!(1);
    edit["source_revision"] = Value::Null;
    agent.refused(SAVE, &edit, "missing_source_revision")?;
    assert_eq!(agent.reply(READ, &id)?, updated);
    Ok(())
}

#[test]
fn filters_select_exact_files_groups_and_workflows() -> Result<()> {
    let mut agent = Agent::at(&made("annotation-filters")?)?;
    let run = agent.reply("workflow_start", &json!({"name":"design","request":"Check fees."}))?;
    let mut note = input();
    agent.reply(SAVE, &note)?;
    note["workflow_id"].clone_from(&run["run"]);
    let linked = agent.reply(SAVE, &note)?;
    assert_eq!(linked["workflow_id"], run["run"]);
    let mut filters = json!({
        "path":"bank.py", "group":"payments", "workflow_id":run["run"], "stale":false
    });
    assert_eq!(agent.reply(READ, &filters)?, json!({"annotations":[linked]}));
    for (field, value) in
        [("path", json!("other.py")), ("group", json!("other")), ("stale", json!(true))]
    {
        let previous = filters[field].take();
        filters[field] = value;
        assert_eq!(agent.reply(READ, &filters)?, json!({"annotations":[]}));
        filters[field] = previous;
    }
    Ok(())
}

#[test]
fn annotation_tools_accept_only_their_advertised_arguments() -> Result<()> {
    let place = made("annotation-arguments")?;
    let mut agent = Agent::at(&place)?;
    check_schema(&mut agent)?;
    for mut extra in [
        json!({"path":"bank.py"}),
        json!({"group":"payments"}),
        json!({"workflow_id":1}),
        json!({"stale":false}),
        json!({"offset":0}),
    ] {
        extra["id"] = json!(1);
        agent.refused(READ, &extra, "invalid_argument")?;
    }
    agent.refused(READ, &json!({"directory":place}), "permission_denied")?;
    agent.refused("annotations_list", &json!({}), "unknown tool")?;
    for (tool, mut args) in
        [(READ, json!({})), (SAVE, input()), (DELETE, json!({"id":1,"revision":"x"}))]
    {
        args["source"] = json!("private input");
        let (text, failed) = agent.call(tool, &args)?;
        assert!(failed && !text.contains("private"), "{text}");
        let failure: Value = serde_json::from_str(&text)?;
        assert_eq!(failure["kind"], "invalid_argument");
        assert_eq!(failure["details"]["fields"][0]["field"], "source");
    }
    Ok(())
}

#[test]
fn pages_preserve_whole_notes_and_resume_at_the_next_match() -> Result<()> {
    let mut agent = Agent::at(&made("annotation-pages")?)?;
    let mut expected = Vec::new();
    for i in 0..5 {
        let mut note = input();
        note["note"] = json!(format!("{i} {}", "📎".repeat(3500)));
        expected.push(agent.reply(SAVE, &note)?);
    }
    let mut args = json!({"group":"payments"});
    let mut received = Vec::new();
    loop {
        let page = agent.reply(READ, &args)?;
        assert!(serde_json::to_vec(&page)?.len() <= 40_000);
        let items = page["annotations"].as_array().context("missing annotations")?;
        assert!(!items.is_empty());
        received.extend(items.iter().cloned());
        let Some(next) = page.get("next") else { break };
        assert_eq!(next, &json!(received.len()));
        assert!(received.len() < expected.len());
        args["offset"].clone_from(next);
    }
    assert!(args.get("offset").is_some());
    assert_eq!(received, expected);
    Ok(())
}
