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
        "when":"After settlement", "instructions":"Match each receipt to a ledger entry.",
        "done":"- **Deliverable** Unmatched receipts.\n- **Check** Every receipt is accounted for.",
        "example":"- **Input** `bank.csv` lists receipt 34.\n- **Action** Look up 34.\n- **Result** Entry 34 matches.",
        "skills":[id, fees["id"]], "outputs":{
            "missing":{"type":"data","description":"Unmatched receipt IDs.",
                       "schema":{"type":"array","items":{"type":"string"}}}
        }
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
        edit["instructions"] = json!(format!("Use `{name}` to trace the line number."));
        for key in [&new, &existing] {
            edit["id"].clone_from(&key["id"]);
            let (text, failed) = agent.call("catalog_save", &json!({"item":edit}))?;
            assert!(failed, "accepted {name} for {key}");
            let error: Value = serde_json::from_str(&text)?;
            assert_eq!(error["kind"], "invalid_argument", "{text}");
            assert_eq!(error["details"]["fields"][0]["field"], "instructions", "{text}");
            assert!(text.contains(name), "{text}");
        }
    }
    agent.refused("catalog_read", &new, "not_found")?;
    assert_eq!(agent.reply("catalog_read", &existing)?, original);
    Ok(())
}

#[test]
fn comparing_overrides_keeps_builtins_available_without_seeding() -> Result<()> {
    let place = empty_repository("catalog-alternatives")?;
    let mut agent = Agent::at(&place)?;
    let key = json!({"kind":"skill","id":"process/review"});
    let builtin = agent.reply("catalog_read", &key)?;
    let file = ".stopslop/skills/process/review.yml";
    assert!(!place.join(file).exists());
    agent.refused("catalog_delete", &key, "built-in")?;
    let outputs = json!({
        "files":{"type":"patch","description":"A revised lesson."}
    });
    let edit = super::task("change/lesson", &outputs);
    agent.reply("catalog_save", &json!({"item":edit}))?;
    let run = agent.start_flow(&json!([{"name":"choose","consolidation":"compare","groups":[
        {"name":"short","objective":"Condense the lesson.","tasks":["change/lesson"]},
        {"name":"long","objective":"Add a counterexample.","tasks":["change/lesson"]}
    ]}]))?;
    let groups = &run["stages"][0]["assignments"];
    let left = &groups[0]["id"];
    let right = &groups[1]["id"];
    let lead = &groups[2]["id"];
    let read = |id: &Value| json!({"assignment":id,"kind":"skill","id":key["id"]});
    let short = "Trace each transfer.";
    let long = "Trace each transfer. Flag a retry that changes the key.";
    for (id, name, body) in [(left, "editor", short), (right, "author", long)] {
        let brief = agent.claim(id, name)?;
        let item = json!({"id":key["id"],"body":body});
        agent.reply("catalog_save", &json!({"assignment":id,"item":item}))?;
        assert!(super::checkout(&brief)?.join(file).is_file());
    }
    assert_eq!(agent.reply("catalog_read", &read(left))?["body"], short);
    assert_eq!(agent.reply("catalog_read", &read(right))?["body"], long);
    assert_eq!(agent.reply("catalog_read", &key)?, builtin);
    for id in [left, right] {
        agent.reply("workflow_submit", &json!({"assignment":id,"position":1}))?;
    }
    let mut claim = json!({"assignment":lead,"agent":"lead"});
    agent.refused("workflow_claim", &claim, "select")?;
    claim["select"] = json!("long");
    agent.reply("workflow_claim", &claim)?;
    assert_eq!(agent.reply("catalog_read", &read(lead))?["body"], long);
    let reviews = json!({"short":"Misses retry risk.","long":"Contains the retry check."});
    let done = agent.reply("workflow_consolidate", &super::handoff(lead, &reviews))?;
    assert_eq!(done["status"], "review");
    let diff = agent.reply("workflow_diff", &json!({"run":run["id"]}))?;
    assert!(diff["text"].as_str().is_some_and(|s| s.contains(file) && s.contains(long)));
    assert_eq!(agent.reply("catalog_read", &key)?, builtin);
    assert!(!place.join(file).exists());
    Ok(())
}
