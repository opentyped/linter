//! Public annotation commands and HTTP routes against temporary projects.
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
        "--path",
        "src/bank.py",
        "--start-line",
        "1",
        "--end-line",
        "2",
        "--group",
        "fees",
        "--note",
        "Review the fee.",
    ];
    let saved = answer(&sub, &args)?;
    let id = saved["id"].as_i64().context("missing id")?.to_string();
    let revision = saved["revision"].as_str().context("missing revision")?;
    assert_eq!(answer(&sub, &["read", &id])?, saved);
    let list = ["read", "--path", "src/bank.py", "--group", "fees", "--stale=false"];
    assert_eq!(answer(&sub, &list)?, json!({"annotations":[saved]}));
    let printed = annotations(&sub).args(["read", &id]).output()?;
    ensure!(printed.status.success(), "{}", String::from_utf8_lossy(&printed.stderr));
    let text = String::from_utf8(printed.stdout)?;
    for value in ["src/bank.py:1-2", "fees", "Review the fee.", revision] {
        assert!(text.contains(value), "{text}");
    }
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

fn shown(root: &Path, target: &str) -> Result<Value> {
    let output = Command::new(STOPSLOP)
        .current_dir(root)
        .args(["--json", "search", "show", target])
        .output()?;
    ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Ok(serde_json::from_slice(&output.stdout)?)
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
        "--path",
        "README.md",
        "--start-line",
        "2",
        "--group",
        "fees",
        "--note",
        "Check fees.",
    ];
    let saved = answer(root, &args)?;
    let id = saved["id"].to_string();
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
    let printed = annotations(root).arg("read").output()?;
    ensure!(printed.status.success(), "{}", String::from_utf8_lossy(&printed.stderr));
    let text = String::from_utf8(printed.stdout)?;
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

#[test]
fn http_links_an_expanded_method_to_a_run_visible_to_cli_and_tools() -> Result<()> {
    let project = bank("http-annotation-run")?;
    let root = project.path();
    workflow::Project::seed(root)?;
    let server = Server::start(root)?;
    let api = server.api();
    let start = json!({"name":"design","request":"Review fees."});
    let run = api.ask("POST", "run/start", &start, 200)?;
    let run_id = run["id"].as_i64().context("missing run id")?;
    let mut note = method_note(&api)?;
    note["workflow_id"] = json!(run_id);
    let saved = api.ask("POST", "annotations", &note, 200)?;
    let id = saved["id"].as_i64().context("missing annotation id")?;
    assert_eq!(saved["workflow_id"], run_id);
    assert_eq!(saved["start_line"], 2);
    assert_eq!(saved["end_line"], 3);
    assert_eq!(saved["stale"], false);
    assert_eq!(answer(root, &["read", &id.to_string()])?, saved);
    let list = api.ask("GET", "annotations", &Value::Null, 200)?;
    assert_eq!(list, json!({"annotations":[saved]}));
    assert_eq!(list, tool(&api, "read", &json!({"workflow_id":run_id}))?);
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
    note["id"].clone_from(&saved["id"]);
    note["note"] = json!("Reviewed the new fee.");
    note["revision"].clone_from(&stale["revision"]);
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
    note["id"].clone_from(id);
    note["revision"].clone_from(&saved["revision"]);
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
        ("workflow_id", json!(99), 404, "not_found"),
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
    edit["id"] = json!(id);
    edit["revision"].clone_from(&saved["revision"]);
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
    let printed = annotations(root).arg("read").output()?;
    ensure!(printed.status.success(), "{}", String::from_utf8_lossy(&printed.stderr));
    let text = String::from_utf8(printed.stdout)?;
    assert!(!text.contains('\x1b'));
    assert!(text.contains("Review\n\tΔ ") && text.contains("check"));
    Ok(())
}
