//! Evidence is local to the selected lines and must outlive the disposable index.
use anyhow::{Context as _, Result};
use error::{Error, Kind};
use hash::Sha256;
use rusqlite::{Connection, ErrorCode, params};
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
    let mut db = Connection::open(root.join("stopslop/stopslop.db"))?;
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
    fs::remove_file(root.join(FILE))?;
    assert!(annotations::list(root, &filter)?.annotations.is_empty());
    let missing = get(root)?;
    assert_eq!(missing["stale"], true);
    let tx = db.transaction()?;
    for (run, reused) in [(7, std::collections::BTreeSet::new()), (8, [1].into())] {
        let evidence = annotations::for_workflow(&tx, root, run, &reused)?;
        assert_eq!(serde_json::to_value(evidence)?, json!([missing]));
    }
    tx.commit()?;
    fs::write(root.join(FILE), TEXT)?;
    assert_eq!(get(root)?, saved);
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

fn feedback(scope: &str, path: &str) -> Value {
    json!({"path":path, "scope":scope, "group":"review", "note":"Separate the adapter."})
}

// Revision of the generation-four note below, using the original line-only content format.
const LINE_REVISION: &str = "3047bf955b2dfeee41ee37fe587125cc1d5986ed3fbaab6b488d84f0d90c48a3";

fn legacy_annotations(root: &Path) -> Result<Connection> {
    let db = Connection::open(root.join("stopslop/stopslop.db"))?;
    db.execute_batch(Schema::Runs.sql()?)?;
    db.execute_batch(
        "INSERT INTO workflow_run VALUES (7, '{}');
         CREATE TABLE annotation (
             id INTEGER PRIMARY KEY AUTOINCREMENT,
             subject TEXT NOT NULL CHECK (length(subject) BETWEEN 1 AND 80),
             note TEXT NOT NULL CHECK (length(note) BETWEEN 1 AND 4000),
             path TEXT NOT NULL,
             start_line INTEGER NOT NULL CHECK (start_line >= 1),
             end_line INTEGER NOT NULL CHECK (end_line >= start_line),
             digest TEXT NOT NULL CHECK (length(digest) = 64),
             generation INTEGER NOT NULL CHECK (generation > 0),
             workflow_id INTEGER REFERENCES workflow_run(id) ON DELETE SET NULL
         ) STRICT;
         CREATE INDEX annotation_path ON annotation (path, start_line);
         CREATE INDEX annotation_subject ON annotation (subject);
         CREATE INDEX annotation_workflow ON annotation (workflow_id);",
    )?;
    let digest = Sha256::of_parts(TEXT.lines().skip(1).take(3).map(str::as_bytes));
    db.execute(
        "INSERT INTO annotation VALUES
         (1, 'std/io', 'Check the write contract.', 'lib.rs', 2, 4, ?1, 4, 7),
         (2, 'std/io', 'Removed', 'lib.rs', 2, 4, ?1, 1, NULL)",
        [digest.to_string()],
    )?;
    db.execute("DELETE FROM annotation WHERE id = 2", [])?;
    Ok(db)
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
fn legacy_reads_and_rejected_changes_leave_storage_untouched() -> Result<()> {
    let project = project()?;
    let root = project.path();
    let db = legacy_annotations(root)?;
    let version = || db.pragma_query_value(None, "data_version", |row| row.get::<_, i64>(0));
    let before = version()?;
    let note = get(root)?;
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
    // A failed first save must roll back the added column as well as the new row.
    let mut invalid = feedback("file", FILE);
    invalid["workflow_id"] = json!(8);
    assert_eq!(Error::from(save(root, &invalid).unwrap_err()).kind, Kind::NotFound);
    assert_eq!(get(root)?, note);
    assert_eq!(version()?, before);
    assert!(!db.prepare("SELECT * FROM annotation")?.column_names().contains(&"scope"));
    Ok(())
}

#[test]
fn legacy_revision_follows_the_selected_lines() -> Result<()> {
    let project = project()?;
    let root = project.path();
    let db = legacy_annotations(root)?;
    fs::write(root.join(FILE), TEXT.replace("write", "fetch"))?;
    let changed = get(root)?;
    assert_eq!(changed["stale"], true);
    assert_ne!(changed["revision"], LINE_REVISION);
    reject_revision(root, LINE_REVISION)?;
    fs::write(root.join(FILE), TEXT.replace("tail", "other"))?;
    annotations::delete(root, 1, LINE_REVISION)?;
    assert_eq!(Error::from(get(root).unwrap_err()).kind, Kind::NotFound);
    assert!(!db.prepare("SELECT * FROM annotation")?.column_names().contains(&"scope"));
    Ok(())
}

#[test]
fn first_scoped_save_preserves_legacy_revisions_and_ids() -> Result<()> {
    for (scope, path) in [("file", FILE), ("directory", ".")] {
        let project = project()?;
        let root = project.path();
        legacy_annotations(root)?;
        let note = get(root)?;
        let saved = save(root, &feedback(scope, path))?;
        assert_eq!(saved["id"], 3);
        assert_eq!(saved["scope"], scope);
        assert_eq!(get(root)?, note);
        let filters = AnnotationFilter { sources: &[FILE], ..AnnotationFilter::default() };
        let page = annotations::list(root, &filters)?;
        assert_eq!(serde_json::to_value(page)?["annotations"], json!([saved, note]));
        let mut edit = candidate();
        edit["id"] = json!(1);
        edit["workflow_id"] = json!(7);
        edit["revision"] = json!(LINE_REVISION);
        let edited = save(root, &edit)?;
        assert_ne!(edited["revision"], LINE_REVISION);
        reject_revision(root, LINE_REVISION)?;
    }
    Ok(())
}

// Replay the line-only writer from 595b3c36, including its omission of scope on conflict.
const LEGACY_DELETE: &str = "DELETE FROM annotation WHERE id = ?1";

fn legacy_upsert(db: &Connection, id: Option<i64>, note: &str) -> rusqlite::Result<i64> {
    let digest = Sha256::of_parts(TEXT.lines().take(1).map(str::as_bytes)).to_string();
    db.query_row(
        "INSERT INTO annotation(id, path, start_line, end_line, subject, note, workflow_id, digest, generation)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1)
         ON CONFLICT(id) DO UPDATE SET path=?2, start_line=?3, end_line=?4, subject=?5,
           note=?6, workflow_id=?7, digest=?8, generation=generation+1
         RETURNING id, path, start_line, end_line, subject, note, workflow_id, digest, generation",
        params![id, FILE, 1, 1, "review", note, None::<i64>, digest],
        |row| row.get(0),
    )
}

#[test]
fn legacy_writes_cannot_replace_or_delete_whole_targets() -> Result<()> {
    for upgrade in [false, true] {
        let project = project()?;
        let root = project.path();
        let db = if upgrade {
            legacy_annotations(root)?
        } else {
            Connection::open(root.join("stopslop/stopslop.db"))?
        };
        db.pragma_update(None, "foreign_keys", true)?;
        for (scope, path) in [("file", FILE), ("directory", ".")] {
            let mut draft = feedback(scope, path);
            let saved = save(root, &draft)?;
            let id = saved["id"].as_i64().context("missing annotation id")?;
            let read = || annotations::Annotation::read(root, id);

            let update = legacy_upsert(&db, Some(id), "Only line one.").unwrap_err();
            assert_eq!(update.sqlite_error_code(), Some(ErrorCode::ConstraintViolation));
            assert_eq!(serde_json::to_value(read()?)?, saved);
            let delete = db.execute(LEGACY_DELETE, [id]).unwrap_err();
            assert_eq!(delete.sqlite_error_code(), Some(ErrorCode::ConstraintViolation));
            assert_eq!(serde_json::to_value(read()?)?, saved);

            draft["id"] = json!(id);
            draft["revision"] = saved["revision"].clone();
            draft["note"] = json!("Reviewed the entire target.");
            let edited = save(root, &draft)?;
            assert_eq!(edited["scope"], scope);
            assert_eq!(edited["note"], draft["note"]);
            assert_ne!(edited["revision"], saved["revision"]);
            annotations::delete(
                root,
                id,
                edited["revision"].as_str().context("missing revision")?,
            )?;
            assert_eq!(Error::from(read().unwrap_err()).kind, Kind::NotFound);
        }
    }
    Ok(())
}

#[test]
fn legacy_writer_can_still_edit_and_delete_the_first_line() -> Result<()> {
    let project = project()?;
    let root = project.path();
    let whole = save(root, &feedback("file", FILE))?;
    let db = Connection::open(root.join("stopslop/stopslop.db"))?;
    let id = legacy_upsert(&db, None, "First line.")?;
    assert_eq!(legacy_upsert(&db, Some(id), "Updated line.")?, id);
    let line = serde_json::to_value(annotations::Annotation::read(root, id)?)?;
    assert_eq!(line["scope"], "lines");
    assert_eq!(line["start_line"], 1);
    assert_eq!(line["end_line"], 1);
    assert_eq!(line["note"], "Updated line.");
    assert_eq!(line["stale"], false);
    assert_eq!(db.execute(LEGACY_DELETE, [id])?, 1);
    assert_eq!(get(root)?, whole);
    Ok(())
}

#[test]
fn failed_scoped_delete_leaves_the_original_revision_usable() -> Result<()> {
    let project = project()?;
    let root = project.path();
    let saved = save(root, &feedback("directory", "."))?;
    let revision = saved["revision"].as_str().context("missing revision")?;
    let db = Connection::open(root.join("stopslop/stopslop.db"))?;
    db.execute_batch(
        "CREATE TRIGGER fail_delete AFTER DELETE ON annotation
         BEGIN SELECT RAISE(ABORT, 'test failure'); END;",
    )?;
    annotations::delete(root, 1, revision).err().context("delete unexpectedly succeeded")?;
    assert_eq!(get(root)?, saved);
    db.execute_batch("DROP TRIGGER fail_delete")?;
    annotations::delete(root, 1, revision)?;
    assert_eq!(Error::from(get(root).unwrap_err()).kind, Kind::NotFound);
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
    fs::write(&path, TEXT)?;
    let changed = get(root)?;
    assert_eq!(changed["stale"], true);
    draft["id"] = saved["id"].clone();
    draft["revision"] = changed["revision"].clone();
    draft["source_revision"] = saved["source_revision"].clone();
    assert_eq!(Error::from(save(root, &draft).unwrap_err()).kind, Kind::Aborted);
    draft["source_revision"] = changed["source_revision"].clone();
    let current = save(root, &draft)?;
    fs::write(&path, format!("{TEXT}// added\n"))?;
    assert_eq!(get(root)?["stale"], true);
    fs::write(path, TEXT)?;
    assert_eq!(get(root)?, current);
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
    fs::write(root.join("src/ignored.rs"), "ignored")?;
    fs::create_dir_all(root.join("src2"))?;
    fs::write(root.join("src2/code.rs"), "unrelated")?;
    assert_eq!(get(root)?, saved);
    fs::write(root.join("src/new.rs"), "added")?;
    assert_eq!(get(root)?["stale"], true);
    fs::remove_file(root.join("src/new.rs"))?;
    assert_eq!(get(root)?, saved);
    let renamed = root.join("src/nested/renamed.rs");
    fs::rename(&file, &renamed)?;
    let changed = get(root)?;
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
    let gone = get(root)?;
    assert_eq!(gone["stale"], true);
    assert!(gone.get("source_revision").is_none());
    Ok(())
}

#[test]
fn scopes_reject_missing_or_ambiguous_evidence() -> Result<()> {
    let project = project()?;
    let root = project.path();
    for path in [FILE, "stopslop", "missing"] {
        assert!(save(root, &feedback("directory", path)).is_err(), "{path}");
    }
    let top = save(root, &feedback("directory", "."))?;
    save(root, &candidate())?;
    assert_eq!(get(root)?, top);
    fs::write(root.join(FILE), "modified")?;
    assert_eq!(get(root)?["stale"], true);
    Ok(())
}
