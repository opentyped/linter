//! Evidence is local to the selected lines and must outlive the disposable index.
use anyhow::Result;
use error::{Error, Kind};
use hash::Sha256;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{fs, path::Path};
use store::{
    Schema,
    annotations::{self, AnnotationFilter},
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
    store::init(path, None)?;
    Ok(root)
}

fn candidate() -> Value {
    json!({"path":FILE, "start_line":2, "end_line":4, "group":"std/io", "note":"Check the write contract."})
}

fn save(root: &Path, input: &Value) -> Result<Value> {
    Ok(serde_json::to_value(annotations::save(root, &serde_json::from_value(input.clone())?)?)?)
}

fn get(root: &Path) -> Result<Value> {
    Ok(serde_json::to_value(annotations::Annotation::read(root, 1)?)?)
}

#[test]
fn changed_selected_lines_need_review() -> Result<()> {
    let project = project()?;
    let root = project.path();
    let original = save(root, &candidate())?;
    assert_eq!(original["stale"], false);
    assert!(original["workflow_id"].is_null());
    let path = root.join(FILE);
    fs::write(&path, TEXT.replace("lead", "new").replace("tail", "other"))?;
    assert_eq!(get(root)?, original);
    fs::write(&path, TEXT.replace("write", "fetch"))?;
    let stale = get(root)?;
    assert_eq!(stale["stale"], true);
    assert_ne!(original["revision"], stale["revision"]);
    let mut update = candidate();
    update["id"] = json!(1);
    update["revision"] = stale["revision"].clone();
    assert_eq!(Error::from(save(root, &update).unwrap_err()).kind, Kind::FailedPrecondition);
    update["source_revision"] = json!(Sha256::of(TEXT.as_bytes()));
    assert_eq!(Error::from(save(root, &update).unwrap_err()).kind, Kind::Aborted);
    update["source_revision"] = json!(Sha256::of(&fs::read(&path)?));
    let reviewed = save(root, &update)?;
    assert_eq!(reviewed["stale"], false);
    assert_eq!(Error::from(save(root, &update).unwrap_err()).kind, Kind::Aborted);
    fs::remove_file(path)?;
    assert_eq!(get(root)?["stale"], true);
    Ok(())
}

#[test]
fn workflow_links_are_optional_and_checked() -> Result<()> {
    let project = project()?;
    let root = project.path();
    let db = Connection::open(root.join("stopslop/stopslop.db"))?;
    let mut input = candidate();
    input["workflow_id"] = json!(7);
    assert_eq!(Error::from(save(root, &input).unwrap_err()).kind, Kind::NotFound);
    db.execute_batch(Schema::Runs.sql()?)?;
    db.execute("INSERT INTO workflow_run VALUES (7,'{}')", [])?;
    let saved = save(root, &input)?;
    assert_eq!(saved["workflow_id"], 7);
    let filter = AnnotationFilter {
        workflow_id: Some(7),
        group: Some("std/io"),
        ..AnnotationFilter::default()
    };
    let page = annotations::list(root, &filter)?;
    assert_eq!(serde_json::to_value(page)?["annotations"], json!([saved]));
    db.pragma_update(None, "foreign_keys", true)?;
    db.execute("DELETE FROM workflow_run", [])?;
    assert!(get(root)?["workflow_id"].is_null());
    assert_eq!(
        Error::from(annotations::delete(root, 1, "outdated").unwrap_err()).kind,
        Kind::Aborted
    );
    annotations::delete(root, 1, get(root)?["revision"].as_str().unwrap_or_default())?;
    assert_eq!(Error::from(get(root).unwrap_err()).kind, Kind::NotFound);
    assert_ne!(save(root, &candidate())?["id"], 1);
    Ok(())
}

#[test]
fn annotations_require_safe_text_and_real_lines() -> Result<()> {
    let project = project()?;
    let root = project.path();
    fs::write(root.join(".gitignore"), "/ignore.rs\n")?;
    fs::write(root.join("ignore.rs"), TEXT)?;
    fs::write(root.join("data"), [0, 3, 4, 0])?;
    for path in ["../lib.rs", ".git/HEAD", "stopslop/stopslop.db", "ignore.rs", "missing", "data"] {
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
