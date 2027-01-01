//! Searching and editing the project catalog through MCP.
use super::{Agent, Client, empty_repository};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};

fn offline(name: &str) -> Result<Agent> {
    let place = empty_repository(name)?;
    let cache = place.join(".git/cache");
    Agent::with_cache(&place, download::Cache::under(&cache)?)
}

#[test]
fn catalog_schemas_offer_optional_tags_and_either_search_term() -> Result<()> {
    let mut agent = Client::at(&empty_repository("catalog-schema")?)?;
    let list = agent.ask("tools/list", &json!({}))?;
    let tools = list["tools"].as_array().context("missing tools")?;
    let schema = |name| {
        tools.iter().find(|t| t["name"] == name).map(|t| &t["inputSchema"]).context("missing tool")
    };
    let search = schema("catalog_search")?;
    assert!(search.get("required").is_none());
    assert_eq!(search["anyOf"], json!([{"required":["query"]},{"required":["tag"]}]));
    let filter = &search["properties"]["tag"];
    assert_eq!(filter["type"], "string");
    assert!(filter["enum"].as_array().is_some_and(|tags| tags.contains(&json!("database"))));
    assert_eq!(search["properties"]["query"]["maxLength"], 1024);
    assert_eq!(search["if"]["required"], json!(["tag"]));
    assert_eq!(search["then"]["properties"]["kind"]["const"], "skill");
    let items = &schema("catalog_save")?["properties"]["item"]["anyOf"];
    let skill = items
        .as_array()
        .context("missing definitions")?
        .iter()
        .find(|item| item["properties"]["body"].is_object())
        .context("missing skill")?;
    assert_eq!(skill["required"], json!(["id", "body"]));
    let tags = &skill["properties"]["tags"];
    assert_eq!(tags["type"], "array");
    assert_eq!(tags["items"]["type"], "string");
    assert_eq!(tags["items"]["enum"], filter["enum"]);
    assert_eq!(tags["uniqueItems"], true);
    Ok(())
}

#[test]
fn catalog_search_refreshes_project_definitions_offline() -> Result<()> {
    let mut agent = offline("catalog-search")?;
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
        (json!({}), "query"),
        (json!({"kind":"skill"}), "query"),
        (json!({"query":"   "}), "query"),
        (json!({"query":"x".repeat(1025)}), "query"),
        (json!({"query":id, "kind":"unknown"}), "kind"),
        (json!({"tag":"  "}), "tag"),
        (json!({"tag":"", "query":id}), "tag"),
        (json!({"tag":"one two"}), "tag"),
        (json!({"tag":"swift2-bridge"}), "tag"),
        (json!({"tag":["one","two"]}), "tag"),
        (json!({"tag":"one", "query":"  "}), "query"),
        (json!({"tag":"one", "kind":"task"}), "kind"),
        (json!({"tag":"one", "kind":"workflow", "query":id}), "kind"),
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
fn catalog_tag_lists_every_exact_match_and_filters_before_ranking() -> Result<()> {
    let mut agent = offline("catalog-tag")?;
    let tag = "transport";
    let builtin = agent.reply("catalog_search", &json!({"tag":tag}))?;
    let base = builtin["matches"].as_array().context("missing bundled matches")?.len();
    for i in 0..8 {
        let item = json!({
            "id":format!("ledger/receipt-{i}"), "title":"Lunarwire", "tags":[tag,"api"],
            "description":"Inspect receipts.", "body":"Check each receipt."
        });
        agent.reply("catalog_save", &json!({"item":item}))?;
    }
    let other = json!({
        "id":"ledger/fees", "tags":["database"],
        "body":"# Fees\n\nCheck lunarwire transport fees."
    });
    agent.reply("catalog_save", &json!({"item":other}))?;
    let all = agent.reply("catalog_search", &json!({"tag":" Transport "}))?;
    assert_eq!(all["ranking"], "tag");
    let hits = all["matches"].as_array().context("missing matches")?;
    assert_eq!(hits.len(), base + 8);
    let custom =
        hits.iter().filter(|hit| hit["id"].as_str().is_some_and(|id| id.starts_with("ledger/")));
    assert_eq!(custom.clone().count(), 8);
    for (i, hit) in custom.enumerate() {
        assert_eq!(hit["kind"], "skill");
        assert_eq!(hit["id"], format!("ledger/receipt-{i}"));
        assert_eq!(hit["title"], "Lunarwire");
        assert_eq!(hit["description"], "Inspect receipts.");
        assert_eq!(hit["tags"], json!([tag, "api"]));
        assert!(hit["excerpt"].as_str().is_some_and(|s| s.contains(tag)));
    }
    check_tag_ranking(&mut agent, &other)
}

fn check_tag_ranking(agent: &mut Agent, other: &Value) -> Result<()> {
    // The body-only match falls below the usual six heading matches without the tag.
    let mut args = json!({"kind":"skill","query":"lunarwire"});
    let unfiltered = agent.reply("catalog_search", &args)?;
    let hits = unfiltered["matches"].as_array().context("missing ranked matches")?;
    assert_eq!(hits.len(), 6);
    assert!(hits.iter().all(|hit| hit["id"] != other["id"]));
    args["tag"] = json!("DATABASE");
    let ranked = agent.reply("catalog_search", &args)?;
    assert_eq!(ranked["ranking"], "text");
    assert_eq!(ranked["matches"].as_array().context("missing ranked matches")?.len(), 1);
    assert_eq!(ranked["matches"][0]["id"], other["id"]);
    assert_eq!(ranked["matches"][0]["tags"], other["tags"]);
    assert_eq!(ranked["matches"][0]["description"], "Fees");
    args["tag"] = json!("transport");
    let ranked = agent.reply("catalog_search", &args)?;
    assert_eq!(ranked["matches"].as_array().context("missing ranked matches")?.len(), 6);
    args["query"] = json!("zxqvblorp");
    assert_eq!(agent.reply("catalog_search", &args)?["matches"], json!([]));
    Ok(())
}

#[test]
#[ignore = "requires the optional embedding model installed with stopslop search init"]
fn catalog_tag_filters_semantic_matches_across_edits() -> Result<()> {
    let mut agent = Agent::at(&empty_repository("catalog-tag-hybrid")?)?;
    let mut item = json!({
        "id":"ledger/settlement", "title":"Post a transfer", "description":"Move funds in one unit.",
        "body":"If credit fails, roll back the debit.", "tags":["general","api"]
    });
    // The question and the relevant passage share no search terms.
    let mut args = json!({"tag":"general","query":"revert a failed bank payment"});
    agent.reply("catalog_save", &json!({"item":item}))?;
    let before = agent.reply("catalog_search", &args)?;
    assert_eq!(before["ranking"], "hybrid");
    assert_eq!(before["matches"][0]["excerpt"], item["body"]);
    item["tags"][0] = json!("workers");
    agent.reply("catalog_save", &json!({"item":item}))?;
    let old = agent.reply("catalog_search", &args)?;
    assert!(
        old["matches"].as_array().is_some_and(|hits| hits.iter().all(|h| h["id"] != item["id"]))
    );
    args["tag"] = json!("workers");
    let after = agent.reply("catalog_search", &args)?;
    assert_eq!(after["ranking"], "hybrid");
    assert_eq!(after["matches"][0]["id"], item["id"]);
    assert_eq!(after["matches"][0]["tags"], item["tags"]);
    Ok(())
}

fn has_tag(agent: &mut Agent, id: &Value, tag: &str) -> Result<bool> {
    let found = agent.reply("catalog_search", &json!({"kind":"skill","tag":tag}))?;
    let hits = found["matches"].as_array().context("missing matches")?;
    Ok(hits.iter().any(|hit| hit["id"] == *id))
}

#[test]
fn catalog_tags_follow_edits_and_reset_with_the_override() -> Result<()> {
    let mut agent = offline("catalog-tag-override")?;
    let skills = json!({"kind":"skill"});
    let summaries = agent.reply("catalog_read", &skills)?;
    let first = summaries
        .as_array()
        .context("missing skills")?
        .iter()
        .find(|s| s["id"] == "behavior/availability")
        .context("missing skill")?;
    let id = &first["id"];
    let key = json!({"kind":"skill","id":id});
    let original = agent.reply("catalog_read", &key)?;
    let original_tag = original["tags"][0].as_str().context("missing built-in tag")?;
    assert_eq!(first["tags"], original["tags"]);
    assert!(has_tag(&mut agent, id, original_tag)?);
    let mut item = original.clone();
    // Change only a tag, keeping the same byte length and all other search inputs.
    for tag in ["database", "packages"] {
        item["tags"] = json!([tag, "api"]);
        assert_eq!(agent.reply("catalog_save", &json!({"item":item}))?, item);
        assert_eq!(agent.reply("catalog_read", &key)?, item);
        let summaries = agent.reply("catalog_read", &skills)?;
        assert!(summaries.as_array().is_some_and(|rows| {
            rows.iter().any(|row| row["id"] == *id && row["tags"] == item["tags"])
        }));
        assert!(!has_tag(&mut agent, id, original_tag)?);
        assert!(has_tag(&mut agent, id, tag)?);
        let by_word = agent.reply("catalog_search", &json!({"query":id,"tag":tag}))?;
        assert_eq!(by_word["matches"][0]["id"], item["id"]);
        assert_eq!(by_word["matches"][0]["tags"], item["tags"]);
    }
    assert!(!has_tag(&mut agent, id, "database")?);
    agent.reply("catalog_delete", &key)?;
    assert!(!has_tag(&mut agent, id, "packages")?);
    assert!(has_tag(&mut agent, id, original_tag)?);
    assert_eq!(agent.reply("catalog_read", &key)?, original);
    Ok(())
}

#[test]
fn invalid_skill_tags_leave_the_previous_definition_intact() -> Result<()> {
    let mut agent = offline("catalog-invalid-tags")?;
    let key = json!({"kind":"skill","id":"ledger/fees"});
    let item = json!({"id":key["id"],"body":"Check fees.","tags":["database"]});
    agent.reply("catalog_save", &json!({"item":item}))?;
    for bad in [
        "",
        "  ",
        "API",
        "é",
        "two words",
        "a_b",
        "-a",
        "a-",
        "a--b",
        " a",
        "a ",
        "ledger-v2",
        "database",
    ] {
        let mut edit = item.clone();
        edit["tags"] = json!(["database", bad]);
        let (text, failed) = agent.call("catalog_save", &json!({"item":edit}))?;
        assert!(failed, "accepted {bad:?}");
        let error: Value = serde_json::from_str(&text)?;
        assert_eq!(error["kind"], "invalid_argument", "{text}");
        assert_eq!(error["details"]["fields"][0]["field"], "tags", "{text}");
    }
    assert_eq!(agent.reply("catalog_read", &key)?, item);
    Ok(())
}

#[test]
fn every_advertised_tool_is_rejected_on_task_create_and_update() -> Result<()> {
    let place = empty_repository("task-tool-writes")?;
    let mut agent = Agent::at(&place)?;
    let list = Client::at(&place)?.ask("tools/list", &json!({}))?;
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

/// Words such as `code_search` or `docs_` in guidance, by the categories the tools themselves have.
fn tool_words<'a>(text: &'a str, tools: &[&str]) -> Vec<&'a str> {
    let named = |c: char| !(c.is_ascii_lowercase() || c == '_');
    let category =
        |word: &str| tools.iter().any(|tool| tool.split('_').next() == word.split('_').next());
    text.split(named).filter(|word| word.contains('_') && category(word)).collect()
}

#[test]
fn guidance_names_only_tools_that_exist_and_explains_every_category() -> Result<()> {
    let place = empty_repository("guidance-tools")?;
    let mut agent = Agent::at(&place)?;
    let list = Client::at(&place)?.ask("tools/list", &json!({}))?;
    let tools = list["tools"].as_array().context("missing tools")?;
    let tools: Vec<_> = tools.iter().filter_map(|tool| tool["name"].as_str()).collect();
    let mut texts = vec![("guide", include_str!("../../src/guide.txt"))];
    let mut bodies = Vec::new();
    for id in ["preload/main", "preload/subagent"] {
        let skill = agent.reply("catalog_read", &json!({"kind":"skill","id":id}))?;
        bodies.push((id, skill["body"].as_str().context("missing body")?.to_owned()));
    }
    texts.extend(bodies.iter().map(|(id, body)| (*id, body.as_str())));
    for (place, text) in &texts {
        for word in tool_words(text, &tools) {
            let known = match word.strip_suffix('_') {
                Some(_) => tools.iter().any(|tool| tool.starts_with(word)),
                None => tools.contains(&word),
            };
            assert!(known, "{place} names {word}, which is not a tool or a tool category");
        }
    }
    for (place, text) in &texts[1..] {
        let explained = tool_words(text, &tools);
        for tool in &tools {
            let covered =
                explained.iter().any(|word| word.ends_with('_') && tool.starts_with(word));
            assert!(covered || explained.contains(tool), "{place} explains no category for {tool}");
        }
    }
    Ok(())
}
