//! Source reviews over the public MCP boundary.
use super::{Agent, item, made, only_group};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::fs::{create_dir_all, remove_dir_all, write};

pub(super) const READ: &str = "annotations_read";
pub(super) const SAVE: &str = "annotations_save";
pub(super) const DELETE: &str = "annotations_delete";

fn input() -> Value {
    json!({"path":"bank.py","start_line":2,"group":"payments","note":"Check the return value."})
}

fn target(scope: &str, path: &str, note: &str) -> Value {
    json!({"scope":scope, "path":path, "group":"payments", "note":note})
}

fn copy_identity(draft: &mut Value, current: &Value) {
    for field in ["id", "revision", "workflow_id"] {
        draft[field].clone_from(&current[field]);
    }
}

fn check_schema(agent: &mut super::Client) -> Result<()> {
    let list = agent.ask("tools/list", &json!({}))?;
    let tools = list["tools"].as_array().context("no tools")?;
    for (name, required) in [(READ, ""), (SAVE, "group note path"), (DELETE, "id revision")] {
        let tool = tools.iter().find(|tool| tool["name"] == name).context("missing tool")?;
        let schema = &tool["inputSchema"];
        assert_eq!(schema["additionalProperties"], false, "{name}");
        let mut fields: Vec<String> = match schema.get("required") {
            Some(value) => serde_json::from_value(value.clone())?,
            None => Vec::new(),
        };
        fields.sort_unstable();
        assert_eq!(fields.join(" "), required, "{name}");
        if name == SAVE {
            let properties = &schema["properties"];
            let scope = &properties["scope"];
            assert_eq!(scope["default"], "lines");
            let choices = scope["oneOf"].as_array().context("missing scope choices")?;
            assert_eq!(choices.len(), 3);
            for name in ["lines", "file", "directory"] {
                assert!(choices.iter().any(|choice| choice["const"] == name), "{scope}");
            }
            for line in ["start_line", "end_line"] {
                assert!(properties[line].is_object(), "{schema}");
            }
        }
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
    assert_eq!(first["scope"], "lines");
    assert_eq!(first["start_line"], 2);
    assert_eq!(first["end_line"], 2);
    assert_eq!(first["stale"], false);
    let id = json!({"id":first["id"]});
    assert_eq!(agent.reply(READ, &id)?, first);
    note["id"].clone_from(&first["id"]);
    note["note"] = json!("Keep the original amount.");
    agent.refused(SAVE, &note, "revision")?;
    agent.refused(DELETE, &id, "revision")?;
    copy_identity(&mut note, &first);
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
    edit["scope"] = json!("lines");
    copy_identity(&mut edit, &stale);
    agent.refused(SAVE, &edit, "missing_source_revision")?;
    edit["source_revision"].clone_from(&reviewed(&mut agent)?["source_revision"]);
    let updated = agent.reply(SAVE, &edit)?;
    assert_eq!(updated["stale"], false);
    assert_eq!(agent.reply(READ, &id)?, updated);
    copy_identity(&mut edit, &updated);
    edit["start_line"] = json!(1);
    edit["source_revision"] = Value::Null;
    agent.refused(SAVE, &edit, "missing_source_revision")?;
    assert_eq!(agent.reply(READ, &id)?, updated);
    Ok(())
}

#[test]
fn only_lines_take_line_numbers() -> Result<()> {
    let mut agent = Agent::at(&made("annotation-scope-arguments")?)?;
    let missing = json!({"path":"bank.py","group":"payments","note":"Check fees."});
    agent.refused(SAVE, &missing, "invalid_argument")?;
    agent.refused(SAVE, &target("lines", "bank.py", "Missing start."), "invalid_argument")?;
    agent.refused(SAVE, &target("project", ".", "Unknown scope."), "invalid_argument")?;
    for (scope, path) in [("file", "bank.py"), ("directory", ".")] {
        for field in ["start_line", "end_line"] {
            let mut bad = target(scope, path, "Unexpected line.");
            bad[field] = json!(1);
            agent.refused(SAVE, &bad, "invalid_argument")?;
        }
    }
    assert_eq!(agent.reply(READ, &json!({}))?, json!({"annotations":[]}));
    Ok(())
}

fn check_expansion(agent: &mut Agent, request: &Value, expected: &[&str]) -> Result<()> {
    let page = agent.reply("code_expand", request)?;
    let selected = item(&page, "selected")?;
    let notes = selected["annotations"].as_array().context("missing annotations")?;
    assert_eq!(notes.len(), expected.len(), "{selected}");
    for &note in expected {
        assert!(notes.iter().any(|entry| entry == note), "{selected}");
    }
    Ok(())
}

#[test]
fn code_expand_inherits_notes_but_path_filters_are_exact() -> Result<()> {
    let place = made("annotation-inheritance")?;
    create_dir_all(place.join("ledger/src"))?;
    let path = "ledger/src/fee.py";
    write(place.join(path), "def fee():\n    return 2\n")?;
    write(place.join("ledger/other.py"), "total = 3\n")?;
    let mut agent = Agent::at(&place)?;
    let root = agent.reply(SAVE, &target("directory", ".", "Project note."))?;
    let folder = agent.reply(SAVE, &target("directory", "ledger", "Ledger note."))?;
    let file = agent.reply(SAVE, &target("file", path, "Fee note."))?;
    for saved in [&root, &folder, &file] {
        assert!(saved.get("start_line").is_none());
        assert!(saved.get("end_line").is_none());
        assert_eq!(saved["group"], "payments");
        let page = agent.reply(READ, &json!({"path":saved["path"]}))?;
        assert_eq!(page, json!({"annotations":[saved]}));
    }
    let mut line = target("lines", path, "Return note.");
    line["start_line"] = json!(2);
    let saved = agent.reply(SAVE, &line)?;
    assert_eq!(saved["scope"], "lines");
    assert_eq!(saved["end_line"], 2);
    let notes = [
        "payments at ./: Project note.",
        "payments at ledger/: Ledger note.",
        "payments at ledger/src/fee.py: Fee note.",
        "payments at 2–2: Return note.",
    ];
    check_expansion(&mut agent, &json!({"targets":["ledger/src/fee.py:1"]}), &notes)?;
    check_expansion(
        &mut agent,
        &json!({"targets":["ledger/src/fee.py:1"],"context":0}),
        &notes[..3],
    )?;
    check_expansion(
        &mut agent,
        &json!({"targets":["ledger/other.py:1"],"context":0}),
        &notes[..2],
    )?;
    check_expansion(&mut agent, &json!({"targets":["bank.py:2"],"context":0}), &notes[..1])
}

#[test]
fn file_and_directory_reviews_use_the_current_source_revision() -> Result<()> {
    let place = made("annotation-target-review")?;
    create_dir_all(place.join("ledger"))?;
    let file = place.join("ledger/fee.py");
    write(&file, "fee = 1\n")?;
    let mut agent = Agent::at(&place)?;
    let run = agent.reply("workflow_start", &json!({"name":"design","request":"Review fees."}))?;
    let mut saved = Vec::new();
    for (scope, path) in [("file", "ledger/fee.py"), ("directory", "ledger")] {
        let mut draft = target(scope, path, "Review fees.");
        draft["workflow_id"].clone_from(&run["id"]);
        let first = agent.reply(SAVE, &draft)?;
        assert_eq!(first["scope"], scope);
        assert_eq!(first["path"], path);
        assert!(first["source_revision"].is_string());
        saved.push((draft, first));
    }
    write(&file, "fee = 2\n")?;
    write(place.join("ledger/new.py"), "tax = 1\n")?;
    for (draft, first) in &mut saved {
        let stale = agent.reply(READ, &json!({"id":first["id"]}))?;
        assert_eq!(stale["stale"], true);
        assert!(stale["source_revision"].is_string());
        assert_ne!(stale["source_revision"], first["source_revision"]);
        copy_identity(draft, &stale);
        agent.refused(SAVE, draft, "missing_source_revision")?;
        draft["source_revision"].clone_from(&first["source_revision"]);
        agent.refused(SAVE, draft, "stale_source")?;
        draft["source_revision"].clone_from(&stale["source_revision"]);
        let reviewed = agent.reply(SAVE, draft)?;
        assert_eq!(reviewed["stale"], false);
        assert_eq!(reviewed["workflow_id"], run["id"]);
    }
    remove_dir_all(place.join("ledger"))?;
    for (_, first) in saved {
        let missing = agent.reply(READ, &json!({"id":first["id"]}))?;
        assert_eq!(missing["stale"], true);
        assert!(missing.get("source_revision").is_none());
    }
    Ok(())
}

#[test]
fn renamed_directory_keeps_its_note_after_review_of_the_destination() -> Result<()> {
    let place = made("annotation-move")?;
    create_dir_all(place.join("src"))?;
    write(place.join("src/fee.py"), "fee = 1\n")?;
    let mut agent = Agent::at(&place)?;
    let mut draft = target("directory", "src", "Review fees.");
    let first = agent.reply(SAVE, &draft)?;
    std::fs::rename(place.join("src"), place.join("lib"))?;
    let current = agent.reply(READ, &json!({"id":first["id"]}))?;
    assert_eq!(current["stale"], true);
    copy_identity(&mut draft, &current);
    draft["path"] = json!("lib");
    agent.refused(SAVE, &draft, "missing_source_revision")?;
    let destination = json!({"path":"lib", "scope":"directory"});
    let preview = agent.reply(READ, &destination)?;
    draft["source_revision"].clone_from(&preview["source_revision"]);
    write(place.join("lib/fee.py"), "fee = 2\n")?;
    agent.refused(SAVE, &draft, "stale_source")?;
    draft["source_revision"].clone_from(&agent.reply(READ, &destination)?["source_revision"]);
    let moved = agent.reply(SAVE, &draft)?;
    assert_eq!(moved["id"], first["id"]);
    assert_eq!(moved["path"], "lib");
    assert_eq!(moved["stale"], false);
    Ok(())
}

#[test]
fn filters_select_exact_files_groups_and_workflows() -> Result<()> {
    let mut agent = Agent::at(&made("annotation-filters")?)?;
    let run = agent.reply("workflow_start", &json!({"name":"design","request":"Check fees."}))?;
    let mut note = input();
    agent.reply(SAVE, &note)?;
    note["workflow_id"].clone_from(&run["id"]);
    let linked = agent.reply(SAVE, &note)?;
    assert_eq!(linked["workflow_id"], run["id"]);
    let mut filters = json!({
        "path":"bank.py", "group":"payments", "workflow_id":run["id"], "stale":false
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
fn read_only_runs_reject_new_and_reassigned_notes() -> Result<()> {
    let mut agent = Agent::at(&made("annotation-read-only")?)?;
    let original = agent.reply(SAVE, &input())?;
    for (name, mode) in [("packages", "plan"), ("refactor", "review")] {
        let start = json!({"name":name,"mode":mode,"request":"Inspect fees."});
        let run = agent.reply("workflow_start", &start)?;
        let id = &run["stages"][0]["assignments"][0]["id"];
        agent.claim(id, "reviewer")?;
        let mut note = input();
        note["assignment"].clone_from(id);
        agent.refused(SAVE, &note, "read-only")?;
        copy_identity(&mut note, &original);
        agent.refused(SAVE, &note, "read-only")?;
        let delete = json!({"assignment":id,"id":original["id"],"revision":original["revision"]});
        agent.refused(DELETE, &delete, "read-only")?;
        for args in [json!({}), json!({"assignment":id})] {
            assert_eq!(agent.reply(READ, &args)?, json!({"annotations":[original]}));
        }
    }
    Ok(())
}

#[test]
fn package_notes_keep_their_link_after_the_evidence_stage() -> Result<()> {
    let mut agent = Agent::at(&made("annotation-package")?)?;
    let workflow = agent.reply("catalog_read", &json!({"kind":"workflow","id":"packages"}))?;
    let stages = workflow["stages"].as_array().context("stages")?;
    let evidence = stages.iter().find(|s| s["name"] == "evidence").context("evidence stage")?;
    let run = agent.start_flow(&json!([evidence, {"name":"revise","groups":[
        {"name":"editor","objective":"Clarify the IO note.","tasks":["change/annotations"]}
    ]}]))?;
    let id = &only_group(&run["stages"][0])?["id"];
    let mut note = input();
    note["assignment"].clone_from(id);
    note["group"] = json!("std/io");
    agent.refused(SAVE, &note, "claim")?;
    let brief = agent.claim(id, "reviewer")?;
    let blocked = json!({"assignment":id,"position":brief["position"],"blocked":"Confirm IO."});
    agent.reply("workflow_submit", &blocked)?;
    agent.refused(SAVE, &note, "claim")?;
    agent.claim(id, "reviewer")?;
    let selection = json!({"assignment":id,"targets":["bank.py:2"],"context":0});
    let page = agent.reply("code_expand", &selection)?;
    note["source_revision"].clone_from(&item(&page, "selected")?["revision"]);
    let saved = agent.reply(SAVE, &note)?;
    assert_eq!(saved["workflow_id"], run["id"]);
    let mut submit = json!({"assignment":id, "position":brief["position"],"outputs":{
        "notes":[saved["id"],saved["id"]],
        "targets":{"links":[{"target":"bank.py:2","group":"std/io","id":saved["id"]}],
                   "unresolved":[], "omitted":[]}
    }});
    agent.refused("workflow_submit", &submit, "duplicate annotation")?;
    submit["outputs"]["notes"] = json!([saved["id"]]);
    let next = agent.reply("workflow_submit", &submit)?;
    assert_eq!(next["stages"][0]["status"], "complete");
    agent.refused(SAVE, &note, "current stage")?;
    let editor = &only_group(&next["stages"][1])?["id"];
    let edit = agent.claim(editor, "editor")?;
    let query = json!({"assignment":editor,"workflow_id":run["id"]});
    assert_eq!(agent.reply(READ, &query)?, json!({"annotations":[saved]}));
    copy_identity(&mut note, &saved);
    note["assignment"].clone_from(editor);
    note["note"] = json!("Keep the file operation in io.");
    let edited = agent.reply(SAVE, &note)?;
    assert_eq!(edited["id"], saved["id"]);
    assert_eq!(edited["workflow_id"], run["id"]);
    submit["assignment"].clone_from(editor);
    submit["position"].clone_from(&edit["position"]);
    let result = agent.reply("workflow_submit", &submit)?;
    assert_eq!(result["status"], "review");
    assert_eq!(agent.reply(READ, &json!({}))?, json!({"annotations":[]}));
    Ok(())
}

#[test]
fn annotation_tools_accept_only_their_advertised_arguments() -> Result<()> {
    let place = made("annotation-arguments")?;
    let mut agent = Agent::at(&place)?;
    check_schema(&mut super::Client::at(&place)?)?;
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
    expected.sort_by_key(|note| note["id"].as_i64());
    assert_eq!(received, expected);
    Ok(())
}
