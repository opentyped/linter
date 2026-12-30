//! Published and project templates through MCP.
use super::{Agent, empty_repository};
use anyhow::{Context as _, Result};
use serde_json::json;

#[test]
fn published_example_saves_and_invalid_replacement_preserves_it() -> Result<()> {
    let place = empty_repository("templates-example")?;
    let mut agent = Agent::at(&place)?;
    let template = agent.reply("docs_templates_read", &json!({"id":"concepts"}))?;
    let example = template["example"].as_str().context("missing example")?;
    let mut lines: Vec<_> = example.split('\n').collect();
    let row = |cell: &str| lines.iter().position(|line| line.starts_with(cell));
    let file = row("| `File` |").context("File row")?;
    let files = row("| `Files` |").context("Files row")?;
    assert!(file < files);

    let key = json!({"id":"storage"});
    let prose = example.replace(lines[files], "Files are a collection of files.");
    let mut doc = json!({"id":"storage","template":"concepts","body":prose});
    let (error, failed) = agent.call("docs_save", &doc)?;
    assert!(failed, "{error}");

    doc["body"] = json!(example);
    agent.reply("docs_save", &doc)?;
    let saved = agent.reply("docs_read", &key)?;
    assert_eq!(saved["body"], example);

    lines.swap(file, files);
    doc["body"] = json!(lines.join("\n"));
    doc["revision"] = json!(saved["revision"].as_str().context("missing revision")?);
    agent.refused("docs_save", &doc, "earlier row")?;
    assert_eq!(agent.reply("docs_read", &key)?, saved);
    Ok(())
}

#[test]
fn project_template_accepts_starter_and_rules() -> Result<()> {
    let place = empty_repository("templates-rules")?;
    let mut agent = Agent::at(&place)?;
    let template = agent.reply("docs_templates_read", &json!({"id":"concepts"}))?;
    let starter = template["starter"].as_str().context("missing starter")?;
    assert!(starter.starts_with("# "));
    let rules = &template["rules"];
    assert!(!rules.is_null() && rules != &json!([]) && rules != &json!({}));
    let input = json!({
        "id": "storage", "description": "Describe storage.",
        "starter": starter, "sections": template["sections"], "rules": rules
    });
    let created = agent.reply("docs_templates_create", &input)?;
    assert_eq!(created["starter"], starter);
    assert_eq!(&created["rules"], rules);
    assert_eq!(agent.reply("docs_templates_read", &json!({"id":"storage"}))?, created);
    Ok(())
}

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

#[test]
fn template_override_follows_the_reviewed_revision_and_resets_to_bundled_content() -> Result<()> {
    let place = empty_repository("template-overrides")?;
    let mut agent = Agent::at(&place)?;
    let query = json!({"id":"note","compare":true});
    let base = agent.reply("docs_templates_read", &query)?;
    assert_eq!(base["origin"], "builtin");
    let mut template = base["current"].clone();
    template["description"] = json!("Record a project decision and its source.");
    let edit = json!({"template":template,"revision":base["revision"]});
    let saved = agent.reply("docs_templates_edit", &edit)?;
    assert_eq!(saved["origin"], "override");
    assert_eq!(saved["current"], template);
    assert_eq!(saved["builtin"], base["current"]);
    let (_, failed) = agent.call("docs_templates_edit", &edit)?;
    assert!(failed);
    agent.reply("docs_templates_delete", &json!({"id":"note","revision":saved["revision"]}))?;
    assert_eq!(agent.reply("docs_templates_read", &query)?, base);
    let (_, failed) =
        agent.call("docs_templates_delete", &json!({"id":"note","revision":base["revision"]}))?;
    assert!(failed);
    Ok(())
}
