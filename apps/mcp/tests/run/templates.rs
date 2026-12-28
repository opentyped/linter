//! Project templates created through MCP.
use super::{Agent, empty_repository};
use anyhow::{Context as _, Result};
use serde_json::json;

#[test]
fn created_template_is_listed_and_used_for_documents() -> Result<()> {
    let place = empty_repository("templates-create")?;
    let mut agent = Agent::at(&place)?;
    let input = json!({
        "id": "decision",
        "description": "Record a decision.",
        "starter": "# Title\n\n## Outcome\n",
        "sections": ["Outcome"],
        "max_chars": 2000
    });
    let created = agent.reply("docs_templates_create", &input)?;
    for field in ["id", "description", "starter", "sections", "max_chars"] {
        assert_eq!(created[field], input[field], "{field}");
    }
    let page = agent.reply("docs_templates_read", &json!({}))?;
    assert!(page["templates"].as_array().context("missing templates")?.contains(&created));

    let mut doc = json!({"id":"storage","template":"decision","body":"# Storage\n"});
    let (error, failed) = agent.call("docs_save", &doc)?;
    assert!(failed, "{error}");
    doc["body"] = json!("# Storage\n\n## Outcome\nUse SQLite.\n");
    assert_eq!(agent.reply("docs_save", &doc)?["template"], "decision");
    Ok(())
}

#[test]
fn minimal_template_cannot_be_overwritten_by_create() -> Result<()> {
    let place = empty_repository("templates-duplicate")?;
    let mut agent = Agent::at(&place)?;
    let mut input = json!({"id":"memo","description":"Short memo.","starter":"# Memo\n"});
    let created = agent.reply("docs_templates_create", &input)?;
    assert_eq!(created["sections"], json!([]));
    assert_eq!(created["max_chars"], 100_000);
    input["description"] = json!("Replacement.");
    agent.refused("docs_templates_create", &input, "already exists")?;
    assert_eq!(agent.reply("docs_templates_read", &json!({"id":"memo"}))?, created);
    Ok(())
}
