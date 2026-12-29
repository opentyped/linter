//! Searching and editing the project catalog through MCP.
use super::{Agent, empty_repository};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::process::Command;

#[test]
fn catalog_search_refreshes_project_definitions_offline() -> Result<()> {
    let place = empty_repository("catalog-search")?;
    let cache = place.join(".git/cache");
    let mut agent = Agent::start(
        Command::new(env!("CARGO_BIN_EXE_mcp")).arg("-C").arg(&place).env("XDG_CACHE_HOME", &cache),
    )?;
    let id = "ledger/settlement";
    let exact = json!({"query":id});
    // Only the body changes, with the same ID, heading and byte length.
    for provider in ["silverwire", "cobaltwire"] {
        let body = format!("# Settlement receipts\n\nVerify the {provider} reference.");
        agent.reply("catalog_save", &json!({"item":{"id":id, "body":body}}))?;
        let found = agent.reply("catalog_search", &exact)?;
        assert_eq!(found["ranking"], "text");
        let hit = &found["matches"][0];
        assert_eq!(hit["kind"], "skill", "{found}");
        assert_eq!(hit["id"], id, "{found}");
        assert_eq!(hit["description"], "Settlement receipts");

        let result = agent.reply("catalog_search", &json!({"query":provider}))?;
        let hit = &result["matches"][0];
        assert_eq!(hit["id"], id, "{result}");
        assert!(hit["excerpt"].as_str().is_some_and(|s| s.contains(provider)), "{hit}");
    }
    for query in ["silverwire", "zxqvblorp"] {
        let result = agent.reply("catalog_search", &json!({"query":query}))?;
        assert_eq!(result["matches"], json!([]), "{query}: {result}");
    }

    // The same provider also matches the skill, so the task filter must exclude it.
    let fees = json!({"id":"ledger/fees", "body":"Deduct transfer fees before settlement."});
    let task = json!({
        "id":"review/receipts", "description":"Reconcile cobaltwire receipts",
        "when":"After settlement", "goal":"Match each receipt to a ledger entry.",
        "done":"- **Deliverable** Unmatched receipts.\n- **Check** Every receipt is accounted for.",
        "example":"- **Input** `bank.csv` lists receipt 34.\n- **Action** Look up 34.\n- **Result** Entry 34 matches.",
        "skills":[id, fees["id"]], "delegate":false
    });
    for item in [&fees, &task] {
        agent.reply("catalog_save", &json!({"item":item}))?;
    }
    let tasks = agent.reply("catalog_search", &json!({"query":"cobaltwire", "kind":"task"}))?;
    let hits = tasks["matches"].as_array().context("missing matches")?;
    assert_eq!(hits.len(), 1, "{tasks}");
    assert_eq!(hits[0]["kind"], "task");
    assert_eq!(hits[0]["id"], task["id"]);
    assert_eq!(hits[0]["skills"], task["skills"]);

    invalid_search(&mut agent, id)
}

fn invalid_search(agent: &mut Agent, id: &str) -> Result<()> {
    for (args, field) in [
        (json!({"query":"   "}), "query"),
        (json!({"query":"x".repeat(1025)}), "query"),
        (json!({"query":id, "kind":"unknown"}), "kind"),
    ] {
        let (text, failed) = agent.call("catalog_search", &args)?;
        assert!(failed, "{args}: {text}");
        let error: Value = serde_json::from_str(&text)?;
        assert_eq!(error["kind"], "invalid_argument", "{text}");
        assert_eq!(error["details"]["fields"][0]["field"], field, "{text}");
    }
    Ok(())
}

#[test]
fn every_advertised_tool_is_rejected_on_task_create_and_update() -> Result<()> {
    let mut agent = Agent::at(&empty_repository("task-tool-writes")?)?;
    let list = agent.ask("tools/list", &json!({}))?;
    let tools = list["tools"].as_array().context("missing tools")?;
    assert!(!tools.is_empty());
    let existing = json!({"kind":"task", "id":"design/extraction"});
    let new = json!({"kind":"task", "id":"review/offsets"});
    let original = agent.reply("catalog_read", &existing)?;
    let mut edit = original.clone();
    for tool in tools {
        let name = tool["name"].as_str().context("missing tool name")?;
        edit["goal"] = json!(format!("Use `{name}` to trace the line number."));
        for key in [&new, &existing] {
            edit["id"].clone_from(&key["id"]);
            let (text, failed) = agent.call("catalog_save", &json!({"item":edit}))?;
            assert!(failed, "accepted {name} for {key}");
            let error: Value = serde_json::from_str(&text)?;
            assert_eq!(error["kind"], "invalid_argument", "{text}");
            assert_eq!(error["details"]["fields"][0]["field"], "goal", "{text}");
            assert!(text.contains(name), "{text}");
        }
    }
    agent.refused("catalog_read", &new, "not_found")?;
    assert_eq!(agent.reply("catalog_read", &existing)?, original);
    Ok(())
}
