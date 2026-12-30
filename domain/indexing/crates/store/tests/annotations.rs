//! Evidence is local to the selected lines and must outlive the disposable index.
use anyhow::{Context as _, Result};
use error::{Error, Kind};
use hash::Sha256;
use serde_json::{Value, json};
use std::{fs, path::Path};
use store::{
    annotations::{self, AnnotationFilter},
    ranking::{Query, Ranker},
};
use tempfile::TempDir;

const FILE: &str = "lib.rs";
const TEXT: &str = "// lead\nfn save() {\n    write();\n}\n// tail\n";

fn project() -> Result<TempDir> {
    let root = tempfile::tempdir()?;
    let path = root.path();
    fs::create_dir_all(path.join(".git/objects"))?;
    fs::create_dir_all(path.join(".git/refs/heads"))?;
    fs::write(path.join(".git/HEAD"), "ref: refs/heads/main\n")?;
    fs::write(path.join(FILE), TEXT)?;
    Ok(root)
}

fn candidate() -> Value {
    json!({"path":FILE, "start_line":2, "end_line":4, "group":"std/io", "note":"Check the write contract."})
}

fn save(root: &Path, input: &Value) -> Result<Value> {
    Ok(serde_json::to_value(annotations::save(root, &serde_json::from_value(input.clone())?)?)?)
}

fn get(root: &Path, id: i64) -> Result<Value> {
    Ok(serde_json::to_value(annotations::Annotation::read(root, id)?)?)
}

fn identifier(value: &Value) -> Result<i64> {
    let id = value["id"].as_i64().context("missing id")?;
    assert!((1..(1 << 52)).contains(&id));
    Ok(id)
}

#[test]
fn changed_selected_lines_need_review() -> Result<()> {
    let project = project()?;
    let root = project.path();
    let original = save(root, &candidate())?;
    let id = identifier(&original)?;
    assert_eq!(original["stale"], false);
    assert!(original["workflow_id"].is_null());
    let path = root.join(FILE);
    fs::write(&path, TEXT.replace("lead", "new").replace("tail", "other"))?;
    assert_eq!(get(root, id)?, original);
    fs::write(&path, TEXT.replace("write", "fetch"))?;
    let stale = get(root, id)?;
    assert_eq!(stale["stale"], true);
    assert_ne!(original["revision"], stale["revision"]);
    let mut update = candidate();
    update["id"] = json!(id);
    update["revision"] = stale["revision"].clone();
    assert_eq!(Error::from(save(root, &update).unwrap_err()).kind, Kind::FailedPrecondition);
    update["source_revision"] = json!(Sha256::of(TEXT.as_bytes()));
    assert_eq!(Error::from(save(root, &update).unwrap_err()).kind, Kind::Aborted);
    update["source_revision"] = json!(Sha256::of(&fs::read(&path)?));
    let reviewed = save(root, &update)?;
    assert_eq!(reviewed["stale"], false);
    assert_eq!(Error::from(save(root, &update).unwrap_err()).kind, Kind::Aborted);
    fs::remove_file(path)?;
    assert_eq!(get(root, id)?["stale"], true);
    Ok(())
}

#[test]
fn workflow_links_are_optional_and_checked() -> Result<()> {
    let project = project()?;
    let root = project.path();
    let mut input = candidate();
    input["workflow_id"] = json!(7);
    let draft = serde_json::from_value(input.clone())?;
    annotations::save_checked(root, &draft, |id| {
        assert_eq!(id, 7);
        anyhow::bail!("refused link")
    })
    .unwrap_err();
    assert!(annotations::list(root, &AnnotationFilter::default())?.annotations.is_empty());
    let saved = save(root, &input)?;
    let id = identifier(&saved)?;
    assert_eq!(saved["workflow_id"], 7);
    let filter = AnnotationFilter {
        workflow_id: Some(7),
        group: Some("std/io"),
        ..AnnotationFilter::default()
    };
    let page = annotations::list(root, &filter)?;
    assert_eq!(serde_json::to_value(page)?["annotations"], json!([saved]));
    let query = Query::new("contract", None)?;
    let ranked = annotations::search(root, &Ranker::new(), &query, &filter)?;
    assert_eq!(ranked["matches"][0]["id"], id);
    fs::remove_file(root.join(FILE))?;
    let ranked = annotations::search(root, &Ranker::new(), &query, &filter)?;
    assert_eq!(ranked["matches"], json!([]));
    assert!(annotations::list(root, &filter)?.annotations.is_empty());
    let missing = get(root, id)?;
    assert_eq!(missing["stale"], true);
    for (run, reused) in [(7, std::collections::BTreeSet::new()), (8, [id].into())] {
        let evidence = annotations::for_workflow(root, run, &reused)?;
        assert_eq!(serde_json::to_value(evidence)?, json!([missing]));
    }
    fs::write(root.join(FILE), TEXT)?;
    assert_eq!(get(root, id)?, saved);
    assert_eq!(
        Error::from(annotations::delete(root, id, "outdated").unwrap_err()).kind,
        Kind::Aborted
    );
    annotations::delete(root, id, get(root, id)?["revision"].as_str().unwrap_or_default())?;
    assert_eq!(Error::from(get(root, id).unwrap_err()).kind, Kind::NotFound);
    assert_ne!(save(root, &candidate())?["id"], id);
    Ok(())
}

#[test]
fn annotations_require_safe_text_and_real_lines() -> Result<()> {
    let project = project()?;
    let root = project.path();
    fs::write(root.join(".gitignore"), "/ignore.rs\n")?;
    fs::write(root.join("ignore.rs"), TEXT)?;
    fs::write(root.join("data"), [0, 3, 4, 0])?;
    for path in
        ["../lib.rs", ".git/HEAD", ".stopslop/local/stopslop.db", "ignore.rs", "missing", "data"]
    {
        let mut input = candidate();
        input["path"] = json!(path);
        input["start_line"] = json!(1);
        input["end_line"] = Value::Null;
        assert!(save(root, &input).is_err(), "{path}");
    }
    for (key, value) in [
        ("group", json!("  ")),
        ("note", json!("")),
        ("start_line", json!(0)),
        ("end_line", json!(6)),
        ("end_line", json!(1)),
        ("source_revision", json!("0".repeat(64))),
    ] {
        let mut input = candidate();
        input[key] = value;
        assert!(save(root, &input).is_err(), "{key}");
    }
    let mut single = candidate();
    single["end_line"] = Value::Null;
    assert_eq!(save(root, &single)?["end_line"], 2);
    Ok(())
}

fn feedback(scope: &str, path: &str) -> Value {
    json!({"path":path, "scope":scope, "group":"review", "note":"Separate the adapter."})
}

// Revision of the generation-four note below, using the original line-only content format.
const LINE_REVISION: &str = "3047bf955b2dfeee41ee37fe587125cc1d5986ed3fbaab6b488d84f0d90c48a3";

fn exported_annotation(root: &Path) -> Result<()> {
    let digest = Sha256::of_parts(TEXT.lines().skip(1).take(3).map(str::as_bytes));
    fs::create_dir_all(root.join(".stopslop/annotations"))?;
    let yaml = format!(
        "id: 1
path: lib.rs
scope: lines
start_line: 2
end_line: 4
group: std/io
note: Check the write contract.
workflow_id: 7
digest: {digest}
generation: 4
"
    );
    fs::write(root.join(".stopslop/annotations/1.yml"), yaml)?;
    Ok(())
}

fn reject_revision(root: &Path, revision: &str) -> Result<()> {
    let mut edit = candidate();
    edit["id"] = json!(1);
    edit["revision"] = json!(revision);
    let update = save(root, &edit).err().context("accepted stale edit")?;
    let delete = annotations::delete(root, 1, revision).err().context("accepted stale delete")?;
    for failure in [update, delete] {
        let error = Error::from(failure);
        assert_eq!(error.kind, Kind::Aborted);
        assert_eq!(error.reason.as_deref(), Some("stale_revision"));
    }
    Ok(())
}

#[test]
fn exported_reads_and_rejected_changes_leave_storage_untouched() -> Result<()> {
    let project = project()?;
    let root = project.path();
    exported_annotation(root)?;
    let path = root.join(".stopslop/annotations/1.yml");
    let before = fs::read(&path)?;
    let note = get(root, 1)?;
    assert_eq!(
        note,
        json!({"id":1, "path":FILE, "scope":"lines", "start_line":2, "end_line":4,
               "group":"std/io", "note":"Check the write contract.", "workflow_id":7,
               "stale":false, "revision":LINE_REVISION})
    );
    let filters = AnnotationFilter { sources: &[FILE], ..AnnotationFilter::default() };
    let page = annotations::list(root, &filters)?;
    assert_eq!(serde_json::to_value(page)?["annotations"], json!([note]));
    reject_revision(root, "outdated")?;
    assert_eq!(get(root, 1)?, note);
    assert_eq!(fs::read(path)?, before);
    Ok(())
}

#[test]
fn exported_revision_follows_the_selected_lines() -> Result<()> {
    let project = project()?;
    let root = project.path();
    exported_annotation(root)?;
    fs::write(root.join(FILE), TEXT.replace("write", "fetch"))?;
    let changed = get(root, 1)?;
    assert_eq!(changed["stale"], true);
    assert_ne!(changed["revision"], LINE_REVISION);
    reject_revision(root, LINE_REVISION)?;
    fs::write(root.join(FILE), TEXT.replace("tail", "other"))?;
    annotations::delete(root, 1, LINE_REVISION)?;
    assert_eq!(Error::from(get(root, 1).unwrap_err()).kind, Kind::NotFound);
    Ok(())
}

#[test]
fn first_scoped_save_preserves_exported_revisions_and_ids() -> Result<()> {
    for (scope, path) in [("file", FILE), ("directory", ".")] {
        let project = project()?;
        let root = project.path();
        exported_annotation(root)?;
        let note = get(root, 1)?;
        let saved = save(root, &feedback(scope, path))?;
        assert_ne!(identifier(&saved)?, 1);
        assert_eq!(saved["scope"], scope);
        assert_eq!(get(root, 1)?, note);
        let filters = AnnotationFilter { sources: &[FILE], ..AnnotationFilter::default() };
        let page = annotations::list(root, &filters)?;
        assert_eq!(serde_json::to_value(page)?["annotations"], json!([saved, note]));
        let mut edit = candidate();
        edit["id"] = json!(1);
        edit["workflow_id"] = json!(7);
        edit["revision"] = json!(LINE_REVISION);
        assert_eq!(save(root, &edit)?["revision"], LINE_REVISION);
        edit["note"] = json!("Check both write and flush.");
        let edited = save(root, &edit)?;
        assert_ne!(edited["revision"], LINE_REVISION);
        reject_revision(root, LINE_REVISION)?;
    }
    Ok(())
}

#[test]
fn files_include_empty_files_and_appended_lines() -> Result<()> {
    let project = project()?;
    let root = project.path();
    let path = root.join("empty.rs");
    fs::write(&path, "")?;
    let mut draft = feedback("file", "empty.rs");
    let saved = save(root, &draft)?;
    let id = identifier(&saved)?;
    fs::write(&path, TEXT)?;
    let changed = get(root, id)?;
    assert_eq!(changed["stale"], true);
    draft["id"] = saved["id"].clone();
    draft["revision"] = changed["revision"].clone();
    draft["source_revision"] = saved["source_revision"].clone();
    assert_eq!(Error::from(save(root, &draft).unwrap_err()).kind, Kind::Aborted);
    draft["source_revision"] = changed["source_revision"].clone();
    let current = save(root, &draft)?;
    fs::write(&path, format!("{TEXT}// added\n"))?;
    assert_eq!(get(root, id)?["stale"], true);
    fs::write(path, TEXT)?;
    assert_eq!(get(root, id)?, current);
    Ok(())
}

#[test]
fn directories_cover_visible_descendants_and_track_renames() -> Result<()> {
    let project = project()?;
    let root = project.path();
    fs::write(root.join(".gitignore"), "ignored.rs\n")?;
    fs::create_dir_all(root.join("src/nested"))?;
    let file = root.join("src/nested/code.rs");
    fs::write(&file, TEXT)?;
    let mut input = feedback("directory", "src");
    let saved = save(root, &input)?;
    let id = identifier(&saved)?;
    fs::write(root.join("src/ignored.rs"), "ignored")?;
    fs::create_dir_all(root.join("src2"))?;
    fs::write(root.join("src2/code.rs"), "unrelated")?;
    assert_eq!(get(root, id)?, saved);
    fs::write(root.join("src/new.rs"), "added")?;
    assert_eq!(get(root, id)?["stale"], true);
    fs::remove_file(root.join("src/new.rs"))?;
    assert_eq!(get(root, id)?, saved);
    let renamed = root.join("src/nested/renamed.rs");
    fs::rename(&file, &renamed)?;
    let changed = get(root, id)?;
    assert_eq!(changed["stale"], true);
    input["id"] = saved["id"].clone();
    input["revision"] = changed["revision"].clone();
    assert_eq!(Error::from(save(root, &input).unwrap_err()).kind, Kind::FailedPrecondition);
    input["source_revision"] = changed["source_revision"].clone();
    fs::write(&renamed, "different")?;
    assert_eq!(Error::from(save(root, &input).unwrap_err()).kind, Kind::Aborted);
    fs::write(&renamed, TEXT)?;
    assert_eq!(save(root, &input)?["stale"], false);
    fs::remove_file(renamed)?;
    let gone = get(root, id)?;
    assert_eq!(gone["stale"], true);
    assert!(gone.get("source_revision").is_none());
    Ok(())
}

#[test]
fn scopes_reject_missing_or_ambiguous_evidence() -> Result<()> {
    let project = project()?;
    let root = project.path();
    for path in [FILE, ".stopslop/local", "missing"] {
        assert!(save(root, &feedback("directory", path)).is_err(), "{path}");
    }
    let top = save(root, &feedback("directory", "."))?;
    let id = identifier(&top)?;
    save(root, &candidate())?;
    assert_eq!(get(root, id)?, top);
    fs::write(root.join(FILE), "modified")?;
    assert_eq!(get(root, id)?["stale"], true);
    Ok(())
}
