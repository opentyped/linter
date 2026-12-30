//! Public annotation commands and HTTP routes against temporary projects.
#[path = "availability.rs"]
mod availability;

use super::{
    STOPSLOP,
    http::{Api, Server},
    repository,
};
use anyhow::{Context as _, Result, ensure};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn annotations(root: &Path) -> Command {
    let mut command = Command::new(STOPSLOP);
    command.current_dir(root).arg("annotations");
    command
}

fn answer(root: &Path, args: &[&str]) -> Result<Value> {
    let output = annotations(root).args(args).arg("--json").output()?;
    ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Ok(serde_json::from_slice(&output.stdout)?)
}

fn printed(root: &Path, args: &[&str]) -> Result<String> {
    let output = annotations(root).args(args).output()?;
    ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Ok(String::from_utf8(output.stdout)?)
}

fn rejected(root: &Path, args: &[&str], kind: &str) -> Result<()> {
    let output = annotations(root).args(args).arg("--json").output()?;
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let failure: Value = serde_json::from_slice(&output.stderr)?;
    assert_eq!(failure["kind"], kind, "{failure}");
    Ok(())
}

#[test]
fn a_note_can_be_reviewed_replaced_and_deleted_from_a_subdirectory() -> Result<()> {
    let project = repository("cli-annotation")?;
    workflow::Project::init(project.path())?;
    let sub = project.path().join("src");
    fs::create_dir(&sub)?;
    fs::write(sub.join("bank.py"), "def fee():\n    return 2\n")?;
    let args = [
        "save",
        "--path=src/bank.py",
        "--start-line=1",
        "--end-line=2",
        "--group=fees",
        "--note",
        "Review the fee.",
    ];
    let saved = answer(&sub, &args)?;
    assert_eq!(saved["scope"], "lines");
    assert_eq!(saved["start_line"], 1);
    assert_eq!(saved["end_line"], 2);
    assert!(saved.get("source_revision").is_none());
    let id = saved["id"].as_i64().context("missing id")?.to_string();
    let revision = saved["revision"].as_str().context("missing revision")?;
    assert_eq!(answer(&sub, &["read", &id])?, saved);
    let list = ["read", "--path", "src/bank.py", "--group", "fees", "--stale=false"];
    assert_eq!(answer(&sub, &list)?, json!({"annotations":[saved]}));
    let text = printed(&sub, &["read", &id])?;
    assert_eq!(
        text,
        format!("#{id}  src/bank.py:1-2  [fees]\nReview the fee.\nRevision {revision}\n")
    );
    let mut edit = args.to_vec();
    *edit.last_mut().context("missing note")? = "Keep the fee.";
    edit.extend(["--id", &id, "--revision", revision]);
    let latest = answer(&sub, &edit)?;
    assert_ne!(latest["revision"], revision);
    rejected(&sub, &["delete", &id, "--revision", revision], "aborted")?;
    assert_eq!(answer(&sub, &["read", &id])?, latest);
    let current = latest["revision"].as_str().context("missing revision")?;
    assert_eq!(answer(&sub, &["delete", &id, "--revision", current])?, json!({"id":saved["id"]}));
    rejected(&sub, &["read", &id], "not_found")
}

#[test]
fn list_options_and_unreviewed_deletes_are_rejected_for_a_single_id() -> Result<()> {
    let project = repository("cli-annotation-errors")?;
    workflow::Project::init(project.path())?;
    for args in
        [&["read", "1", "--offset", "0"][..], &["read", "1", "--stale=false"], &["delete", "1"]]
    {
        rejected(project.path(), args, "invalid_argument")?;
    }
    Ok(())
}

#[test]
fn cli_rejects_missing_or_misplaced_line_numbers() -> Result<()> {
    let project = bank("cli-annotation-arguments")?;
    for selection in [
        &["--path=bank.py"][..],
        &["--scope=lines", "--path=bank.py", "--end-line=2"],
        &["--scope=file", "--path=bank.py", "--start-line=1"],
        &["--scope=directory", "--path=.", "--end-line=1"],
    ] {
        let mut args = vec!["save", "--group=fees", "--note=Check fees."];
        args.extend_from_slice(selection);
        rejected(project.path(), &args, "invalid_argument")?;
    }
    Ok(())
}

fn shown(root: &Path, target: &str) -> Result<Value> {
    let output = Command::new(STOPSLOP)
        .current_dir(root)
        .args(["--json", "search", "show", target])
        .output()?;
    ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Ok(serde_json::from_slice(&output.stdout)?)
}

#[test]
fn cli_prints_scopes_and_search_inherits_current_notes() -> Result<()> {
    let project = bank("cli-annotation-scopes")?;
    let root = project.path();
    fs::create_dir(root.join("src"))?;
    let file = root.join("src/fees.py");
    fs::write(&file, "def cost():\n    return 3\n")?;
    for (scope, path, label, note) in [
        ("file", "src/fees.py", "src/fees.py", "Check cost."),
        ("directory", "src", "src/", "Check module."),
        ("directory", ".", "./", "Check project."),
    ] {
        let scope_arg = format!("--scope={scope}");
        let path_arg = format!("--path={path}");
        let args = ["save", &scope_arg, &path_arg, "--group=fees", &format!("--note={note}")];
        let saved = answer(root, &args)?;
        assert_eq!(saved["scope"], scope);
        assert_eq!(saved["path"], path);
        assert!(saved.get("start_line").is_none() && saved.get("end_line").is_none());
        assert!(saved["source_revision"].is_string());
        let read = ["read", &path_arg];
        assert_eq!(answer(root, &read)?, json!({"annotations":[saved]}));
        let text = printed(root, &read)?;
        assert!(
            text.starts_with(&format!("#{}  {label}  [fees]\n{note}\n", saved["id"])),
            "{text}"
        );
    }
    let selected = shown(root, "src/fees.py:2")?;
    let notes = selected["annotations"].as_array().context("missing notes")?;
    assert_eq!(notes.len(), 3);
    for note in [
        "fees at ./: Check project.",
        "fees at src/: Check module.",
        "fees at src/fees.py: Check cost.",
    ] {
        assert!(notes.iter().any(|entry| entry == note), "{notes:?}");
    }
    let outside = shown(root, "bank.py:2")?;
    assert_eq!(outside["annotations"], json!(["fees at ./: Check project."]));
    fs::write(&file, "def cost():\n    return 4\n")?;
    assert_eq!(shown(root, "src/fees.py:2")?["annotations"], json!([]));
    Ok(())
}

#[test]
fn cli_reviews_changed_text_without_a_declaration() -> Result<()> {
    let project = repository("cli-text-review")?;
    let root = project.path();
    workflow::Project::init(root)?;
    let path = root.join("README.md");
    fs::write(&path, "Pricing\r\nOld fee\r\n")?;
    let args = [
        "save",
        "--scope=lines",
        "--path=README.md",
        "--start-line=2",
        "--group=fees",
        "--note=Check fees.",
    ];
    let saved = answer(root, &args)?;
    let id = saved["id"].to_string();
    let text = printed(root, &["read", &id])?;
    assert!(text.starts_with(&format!("#{id}  README.md:2  [fees]\n")), "{text}");
    let before = shown(root, "README.md:2")?;
    assert_eq!(before["annotations"], json!(["fees at 2–2: Check fees."]));
    assert_eq!(shown(root, "README.md:1")?["annotations"], json!([]));
    fs::write(&path, "Pricing\r\nNew fee\r\n")?;
    let stale = answer(root, &["read", &id])?;
    assert_eq!(stale["stale"], true);
    let current = shown(root, "README.md:2")?;
    assert_eq!(current["annotations"], json!([]));
    assert_eq!(current["code"], "2\tNew fee\n");
    let revision = stale["revision"].as_str().context("missing annotation revision")?;
    let mut edit = args.to_vec();
    edit.extend(["--id", &id, "--revision", revision]);
    rejected(root, &edit, "failed_precondition")?;
    edit.extend(["--source-revision", before["source_revision"].as_str().context("old source")?]);
    rejected(root, &edit, "aborted")?;
    *edit.last_mut().context("source revision")? =
        current["source_revision"].as_str().context("new source")?;
    assert_eq!(answer(root, &edit)?["stale"], false);
    assert_eq!(shown(root, "README.md")?["annotations"], before["annotations"]);
    Ok(())
}

#[test]
fn paging_explains_how_to_restart_after_edits() -> Result<()> {
    let project = repository("cli-page-restart")?;
    let root = project.path();
    workflow::Project::init(root)?;
    fs::write(root.join("fee.txt"), "fee\n")?;
    let note = "📝".repeat(4000);
    for _ in 0..3 {
        answer(
            root,
            &["save", "--path", "fee.txt", "--start-line", "1", "--group", "fees", "--note", &note],
        )?;
    }
    let page = answer(root, &["read"])?;
    assert_eq!(page["next"], 2);
    let text = printed(root, &["read"])?;
    assert!(text.contains("same filters and --offset 2"));
    assert!(text.contains("restart without --offset"));
    let last = answer(root, &["read", "--offset", "2"])?;
    assert!(last.get("next").is_none());
    assert_eq!(last["annotations"].as_array().context("last page")?.len(), 1);
    Ok(())
}

const BANK: &str = "class Bank:\n    def fee(self):\n        return 2\n";

fn bank(name: &str) -> Result<tempfile::TempDir> {
    let project = repository(name)?;
    workflow::Project::init(project.path())?;
    fs::write(project.path().join("bank.py"), BANK)?;
    Ok(project)
}

fn method_note(api: &Api<'_>) -> Result<Value> {
    let request = json!({"code_expand":{"targets":["bank.py:2"]}});
    let page = api.ask("POST", "selections", &request, 200)?;
    let method = &page["files"][0]["items"][0];
    assert!(method["label"].as_str().is_some_and(|s| s.contains("Bank.fee")), "{method}");
    assert_eq!(method["line"], 2);
    assert_eq!(method["end_line"], 3);
    assert!(method["revision"].is_string());
    Ok(json!({
        "path":page["files"][0]["path"], "start_line":method["line"], "end_line":method["end_line"],
        "source_revision":method["revision"], "group":"fees", "note":"Check the fee."
    }))
}

fn tool(api: &Api<'_>, name: &str, args: &Value) -> Result<Value> {
    let reply = api.ask("POST", &format!("tools/annotations_{name}"), args, 200)?;
    Ok(serde_json::from_str(reply["result"].as_str().context("annotation tool result")?)?)
}

fn copy_identity(draft: &mut Value, current: &Value) {
    for field in ["id", "revision", "workflow_id"] {
        draft[field].clone_from(&current[field]);
    }
}

fn check_schema(server: &Server) -> Result<()> {
    let document = server.get("/openapi.json", None, 200)?;
    let schemas = &document["components"]["schemas"];
    for (name, needs_scope) in [("AnnotationInput", false), ("AnnotationRange", true)] {
        let schema = &schemas[name];
        let required = schema["required"].as_array().context("missing required fields")?;
        assert!(schema["properties"]["scope"].is_object(), "{schema}");
        assert_eq!(required.iter().any(|field| field == "scope"), needs_scope, "{name}");
        for line in ["start_line", "end_line"] {
            assert!(schema["properties"][line].is_object(), "{schema}");
            assert!(!required.iter().any(|field| field == line), "{schema}");
        }
    }
    Ok(())
}

#[test]
fn target_previews_match_across_clients_before_any_notes_exist() -> Result<()> {
    let project = bank("annotation-targets")?;
    let root = project.path();
    let server = Server::start(root)?;
    let api = server.api();
    for (scope, path) in [("file", "bank.py"), ("directory", ".")] {
        let query = json!({"path":path, "scope":scope});
        let preview = api.ask("POST", "annotation-targets", &query, 200)?;
        assert_eq!(preview["scope"], scope);
        assert_eq!(preview["path"], path);
        assert!(preview["source_revision"].is_string());
        assert_eq!(tool(&api, "read", &query)?, preview);
        let args = ["read", "--path", path, "--scope", scope];
        assert_eq!(answer(root, &args)?, preview);
        assert_eq!(printed(root, &args)?.trim(), preview["source_revision"]);
    }
    let invalid = json!({"path":"../private", "scope":"file"});
    let rejected = api.ask("POST", "annotation-targets", &invalid, 400)?;
    assert_eq!(rejected, api.ask("POST", "tools/annotations_read", &invalid, 400)?);
    assert_eq!(api.ask("GET", "annotations", &Value::Null, 200)?, json!({"annotations":[]}));
    Ok(())
}

#[test]
fn http_reviews_file_and_directory_notes_without_line_numbers() -> Result<()> {
    let project = bank("http-annotation-scopes")?;
    let root = project.path();
    let server = Server::start(root)?;
    check_schema(&server)?;
    let api = server.api();
    for (scope, path) in [("file", "bank.py"), ("directory", ".")] {
        let mut note = json!({"scope":scope, "path":path, "group":"fees", "note":"Review fees."});
        let saved = api.ask("POST", "annotations", &note, 200)?;
        assert_eq!(saved["scope"], scope);
        assert_eq!(saved["path"], path);
        assert_eq!(saved["stale"], false);
        assert!(saved.get("start_line").is_none() && saved.get("end_line").is_none());
        assert!(saved["source_revision"].is_string());
        let url = format!("annotations/{}", saved["id"]);
        assert_eq!(api.ask("GET", &url, &Value::Null, 200)?, saved);
        let filtered = tool(&api, "read", &json!({"path":path}))?;
        assert_eq!(filtered, json!({"annotations":[saved]}));
        fs::write(root.join("bank.py"), format!("{BANK}# {scope}\n"))?;
        let stale = api.ask("GET", &url, &Value::Null, 200)?;
        assert_eq!(stale["stale"], true);
        assert_ne!(stale["source_revision"], saved["source_revision"]);
        copy_identity(&mut note, &stale);
        note["source_revision"].clone_from(&stale["source_revision"]);
        let reviewed = api.ask("PUT", &url, &note, 200)?;
        assert_eq!(reviewed["stale"], false);
        assert_eq!(reviewed["source_revision"], stale["source_revision"]);
        assert_eq!(answer(root, &["read", &saved["id"].to_string()])?, reviewed);
    }
    Ok(())
}

#[test]
fn http_links_an_expanded_method_to_a_run_visible_to_cli_and_tools() -> Result<()> {
    let project = bank("http-annotation-run")?;
    let root = project.path();
    let server = Server::start(root)?;
    let api = server.api();
    let start = json!({"name":"design","request":"Review fees."});
    let run = api.ask("POST", "runs", &start, 200)?;
    let run_id = run["id"].as_i64().context("missing run id")?;
    let mut note = method_note(&api)?;
    note["workflow_id"] = json!(run_id);
    let saved = api.ask("POST", "annotations", &note, 200)?;
    let id = saved["id"].as_i64().context("missing annotation id")?;
    assert_eq!(saved["workflow_id"], run_id);
    assert_eq!(saved["scope"], "lines");
    assert_eq!(saved["start_line"], 2);
    assert_eq!(saved["end_line"], 3);
    assert_eq!(saved["stale"], false);
    assert_eq!(answer(root, &["read", &id.to_string()])?, saved);
    let list = api.ask("GET", "annotations", &Value::Null, 200)?;
    assert_eq!(list, json!({"annotations":[saved]}));
    assert_eq!(list, tool(&api, "read", &json!({"workflow_id":run_id}))?);
    let mut invalid = method_note(&api)?;
    invalid["workflow_id"] = json!(99);
    let unknown = api.ask("POST", "tools/annotations_save", &invalid, 404)?;
    assert_eq!(unknown["kind"], "not_found");
    assert_eq!(api.ask("POST", "annotations", &invalid, 404)?, unknown);
    assert_eq!(api.ask("GET", "annotations", &Value::Null, 200)?, list);
    Ok(())
}

#[test]
fn http_review_of_changed_lines_requires_both_current_revisions() -> Result<()> {
    let project = bank("http-annotation-review")?;
    let server = Server::start(project.path())?;
    let api = server.api();
    let original = method_note(&api)?;
    let saved = api.ask("POST", "annotations", &original, 200)?;
    let path = format!("annotations/{}", saved["id"]);
    fs::write(project.path().join("bank.py"), BANK.replace("return 2", "return 3"))?;
    assert_eq!(api.ask("POST", "annotations", &original, 409)?["reason"], "stale_source");
    let stale = api.ask("GET", &path, &Value::Null, 200)?;
    assert_eq!(stale["stale"], true);
    assert_ne!(stale["revision"], saved["revision"]);
    let mut note = method_note(&api)?;
    note["note"] = json!("Reviewed the new fee.");
    copy_identity(&mut note, &stale);
    for (field, value, status, reason) in [
        ("revision", &saved["revision"], 409, "stale_revision"),
        ("source_revision", &original["source_revision"], 409, "stale_source"),
        ("source_revision", &Value::Null, 422, "missing_source_revision"),
    ] {
        let mut bad = note.clone();
        bad[field].clone_from(value);
        let error = api.ask("PUT", &path, &bad, status)?;
        assert_eq!(error["reason"], reason);
        assert_eq!(error, api.ask("POST", "tools/annotations_save", &bad, status)?);
    }
    assert_eq!(api.ask("GET", &path, &Value::Null, 200)?, stale);
    let reviewed = api.ask("PUT", &path, &note, 200)?;
    assert_eq!(reviewed["stale"], false);
    assert_eq!(reviewed["note"], note["note"]);
    assert_eq!(api.ask("GET", &path, &Value::Null, 200)?, reviewed);
    Ok(())
}

#[test]
fn http_delete_rejects_a_revision_superseded_by_a_tool_edit() -> Result<()> {
    let project = bank("http-annotation-delete")?;
    let server = Server::start(project.path())?;
    let api = server.api();
    let mut note = method_note(&api)?;
    let saved = api.ask("POST", "annotations", &note, 200)?;
    let id = &saved["id"];
    let path = format!("annotations/{id}");
    copy_identity(&mut note, &saved);
    note["note"] = json!("Keep this fee.");
    let edited = tool(&api, "save", &note)?;
    let old = json!({"revision":saved["revision"]});
    let conflict = api.ask("DELETE", &path, &old, 409)?;
    assert_eq!(conflict["reason"], "stale_revision");
    let delete = json!({"id":id,"revision":saved["revision"]});
    assert_eq!(conflict, api.ask("POST", "tools/annotations_delete", &delete, 409)?);
    assert_eq!(api.ask("GET", &path, &Value::Null, 200)?, edited);
    let current = json!({"revision":edited["revision"]});
    assert_eq!(api.ask("DELETE", &path, &current, 200)?, json!({"id":id}));
    assert_eq!(api.ask("GET", &path, &Value::Null, 404)?["kind"], "not_found");
    Ok(())
}

#[test]
fn http_rejects_bad_selections_and_mismatched_annotation_ids() -> Result<()> {
    let project = bank("http-annotation-errors")?;
    let root = project.path();
    fs::write(root.join("binary.py"), b"\0")?;
    let server = Server::start(root)?;
    let api = server.api();
    let note = json!({"path":"bank.py","start_line":1,"group":"fees","note":"Check fees."});
    for (field, value, status, kind) in [
        ("path", json!("../bank.py"), 400, "invalid_argument"),
        ("path", json!("missing.py"), 404, "not_found"),
        ("path", json!("binary.py"), 422, "failed_precondition"),
        ("workflow_id", json!(0), 400, "invalid_argument"),
        ("scope", json!("file"), 400, "invalid_argument"),
        ("start_line", Value::Null, 400, "invalid_argument"),
        ("end_line", json!(4), 400, "invalid_argument"),
        ("note", json!("  "), 400, "invalid_argument"),
    ] {
        let mut bad = note.clone();
        bad[field] = value;
        let error = api.ask("POST", "annotations", &bad, status)?;
        assert_eq!(error["kind"], kind, "{bad}");
        assert_eq!(error, api.ask("POST", "tools/annotations_save", &bad, status)?);
    }
    assert_eq!(api.ask("GET", "annotations", &Value::Null, 200)?, json!({"annotations":[]}));
    let saved = api.ask("POST", "annotations", &note, 200)?;
    let id = saved["id"].as_i64().context("missing annotation id")?;
    let path = format!("annotations/{id}");
    let other = format!("annotations/{}", id + 1);
    let mut edit = note.clone();
    copy_identity(&mut edit, &saved);
    for (verb, url, body, field) in [
        ("GET", "annotations/0", &Value::Null, "id"),
        ("GET", "annotations/abc", &Value::Null, "id"),
        ("POST", "annotations", &edit, "id"),
        ("PUT", &other, &edit, "id"),
        ("PUT", &path, &note, "revision"),
        ("DELETE", &path, &json!({}), "revision"),
    ] {
        let error = api.ask(verb, url, body, 400)?;
        assert_eq!(error["kind"], "invalid_argument");
        assert_eq!(error["details"]["fields"][0]["field"], field, "{error}");
    }
    assert_eq!(api.ask("GET", &path, &Value::Null, 200)?, saved);
    let mut by_path = note;
    by_path["revision"].clone_from(&saved["revision"]);
    by_path["workflow_id"].clone_from(&saved["workflow_id"]);
    by_path["note"] = json!("Reviewed with the id from the URL");
    let updated = api.ask("PUT", &path, &by_path, 200)?;
    assert_eq!(updated["id"], id);
    assert_eq!(updated["note"], by_path["note"]);
    Ok(())
}

#[test]
fn terminal_controls_are_escaped_only_in_plain_output() -> Result<()> {
    let project = repository("cli-annotation-text")?;
    let root = project.path();
    workflow::Project::init(root)?;
    fs::write(root.join("bank.py"), "fee = 2\n")?;
    let note = "Review\n\tΔ \x1b[31mcheck";
    let args =
        ["save", "--path", "bank.py", "--start-line", "1", "--group", "fees", "--note", note];
    let saved = answer(root, &args)?;
    assert_eq!(saved["note"], note);
    let text = printed(root, &["read"])?;
    assert!(!text.contains('\x1b'));
    assert!(text.contains("Review\n\tΔ ") && text.contains("check"));
    Ok(())
}

#[test]
fn search_show_escapes_source_and_annotation_controls_outside_json() -> Result<()> {
    let project = repository("cli-annotation-show")?;
    let root = project.path();
    workflow::Project::init(root)?;
    fs::write(root.join("fee.txt"), "raw\x0csource\x1b[2J\n")?;
    let note = "Review\n\tΔ \x1b[31mfee\r\x07\u{9b}done";
    let escaped = "Review\n\tΔ \\u{1b}[31mfee\\r\\u{7}\\u{9b}done";
    answer(root, &["save", "--path=fee.txt", "--start-line=1", "--group=fees", "--note", note])?;
    let json = shown(root, "fee.txt:1")?;
    assert_eq!(json["annotations"], json!([format!("fees at 1–1: {note}")]));
    assert_eq!(json["code"], "1\traw\x0csource\x1b[2J\n");
    let output =
        Command::new(STOPSLOP).current_dir(root).args(["search", "show", "fee.txt:1"]).output()?;
    ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let text = String::from_utf8(output.stdout)?;
    assert!(!text.contains(['\x1b', '\r', '\x07', '\u{9b}']), "{text:?}");
    assert!(text.contains(&format!("annotation: fees at 1–1: {escaped}\n")), "{text:?}");
    assert!(text.contains("1\traw\\u{c}source\\u{1b}[2J\n"));
    assert!(printed(root, &["read"])?.contains(escaped));
    Ok(())
}
