//! Project documents retain the evidence actually reviewed.
use anyhow::{Context as _, Result};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};
use store::{
    Store,
    docs::{Input, append, check_goal, for_workflow, read, stale, stale_in},
};

fn project(name: &str) -> Result<PathBuf> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if root.exists() {
        fs::remove_dir_all(&root)?;
    }
    fs::create_dir_all(&root)?;
    assert!(stale(&root)?.is_empty());
    assert!(!root.join("stopslop").exists());
    fs::create_dir(root.join("stopslop"))?;
    let mut db = Connection::open(root.join("stopslop/stopslop.db"))?;
    let tx = db.transaction()?;
    store::docs::seed_in(&tx)?;
    tx.commit()?;
    Ok(root)
}

// Compare serialized replies with the CLI and MCP wire format.
fn save(root: &Path, input: Input) -> Result<Value> {
    Ok(serde_json::to_value(store::docs::save(root, input)?)?)
}

fn note(file: &str, body: &str, review: &Value) -> Input {
    Input {
        id: "api/auth.md".into(),
        template: "note".into(),
        body: body.into(),
        files: vec![file.into()],
        location: None,
        folders: vec![],
        workflow_id: None,
        revision: review["revision"].as_str().map(str::to_owned),
    }
}

#[test]
fn review_tracks_live_content_and_deleted_files() -> Result<()> {
    let root = project("docs-review")?;
    let file = root.join("a");
    fs::write(&file, "one")?;
    let mut input = note("a", "first", &Value::Null);
    input.files.push("a".into());
    let first = save(&root, input)?;
    assert_eq!(first["files"], json!(["a"]));
    assert_eq!(first["id"], "api/auth");
    read(&root, Some("api/auth"), Some("a"), None, None).unwrap_err();
    read(&root, Some("api/auth"), None, Some(false), None).unwrap_err();
    let db = root.join("stopslop/stopslop.db");
    drop(Store::open(&db)?);
    assert_eq!(read(&root, Some("api/auth"), None, None, None)?, first);
    fs::write(root.join("other"), "one")?;
    save(&root, note("other", "first", &first)).unwrap_err();
    fs::write(&file, "two")?;
    let list = read(&root, None, Some("a"), Some(true), None)?;
    let summary = &list["documents"][0];
    assert_eq!(summary["changed"], json!(["a"]));
    assert!(summary.get("body").is_none());
    fs::write(&file, "six")?;
    for old in [&Value::Null, &first, summary] {
        let error = save(&root, note("a", "updated", old)).unwrap_err();
        assert!(error.to_string().contains("revision"));
    }
    let current = read(&root, Some("api/auth.md"), None, None, None)?;
    for body in [" first ", "f irst", "fi\u{2003}rst"] {
        save(&root, note("a", body, &current)).unwrap_err();
        assert_eq!(read(&root, Some("api/auth"), None, None, None)?, current);
    }
    save(&root, note("a", "updated", &current))?;
    fs::remove_file(file)?;
    let mut connection = Connection::open(db)?;
    let tx = connection.transaction()?;
    assert_eq!(stale_in(&tx, &root)?[0].changed, ["a"]);
    tx.commit()?;
    let missing = read(&root, Some("api/auth"), None, None, None)?;
    save(&root, note("a", "corrected", &missing)).unwrap_err();
    fs::write(root.join("b"), "six")?;
    save(&root, note("b", "updated", &missing)).unwrap_err();
    save(&root, note("b", "replacement", &missing))?;
    assert!(stale(&root)?.is_empty());
    Ok(())
}

#[test]
fn a_goal_can_start_without_files_but_a_note_needs_one() -> Result<()> {
    let root = project("docs-goal")?;
    let list = read(&root, None, None, None, None)?;
    assert!(list.get("templates").is_none());
    let mut input = note("a", "note", &Value::Null);
    input.files.clear();
    save(&root, input).unwrap_err();
    let goal = |body: &str| {
        let input = json!({"id":"goal.md","template":"goal","body":body});
        save(&root, serde_json::from_value(input)?)
    };
    let sections =
        ["Business case", "Essential now", "Exclusions", "Economics", "Growth", "Vision"];
    let template = store::docs::templates(&root, Some("goal"))?;
    assert_eq!(template["sections"], json!(sections));
    assert_eq!(template["starter"], format!("# Goal\n\n## {}\n", sections.join("\n\n## ")));
    assert_eq!(template["rules"].as_array().map(Vec::len), Some(sections.len()));
    assert_eq!(template["max_chars"], 100_000);
    check_goal(&root, template["example"].as_str().context("missing goal example")?)?;
    let reject = |body: &str| {
        check_goal(&root, body).unwrap_err();
        goal(body).unwrap_err();
    };
    reject(template["starter"].as_str().context("missing goal starter")?);
    let body = format!("# Goal\n## {}\nText", sections.join("\nText\n## "));
    reject(&body.replace("# Goal", "# Plan"));
    for name in sections {
        let part = format!("## {name}\nText");
        reject(&body.replace(&part, ""));
        reject(&body.replace(&part, &format!("## {name}\n  ")));
    }
    reject(&body.replace("## Growth\nText\n## Vision", "## Vision\nText\n## Growth"));
    goal(&body.replace("## Growth", "## More\nTwo\n## Growth"))?;
    Ok(())
}

#[test]
fn storage_names_are_reserved_only_in_the_project_directory() {
    for name in [
        "stopslop.db",
        "stopslop.db-wal",
        "stopslop.db-shm",
        "stopslop.db-journal",
        "stopslop.db.apply",
        "ui.json",
        "stopslop.db.proposal.42.tmp",
    ] {
        assert!(store::local::is_internal(&Path::new("stopslop").join(name)), "{name}");
        assert!(!store::local::is_internal(&Path::new("src/arch").join(name)), "{name}");
    }
    assert!(store::local::is_internal(Path::new("STOPSLOP/STOPSLOP.DB-WAL")));
    for name in [
        "stopslop/ui.json.bak",
        "stopslop/stopslop.db_helpers.py",
        "stopslop/stopslop.db.models.ts",
        "stopslop/stopslop.db/app.rs",
        "stopslop/stopslop.db.proposal.test.tmp",
        "stopslop/stopslop.db.proposal.053.tmp",
        "stopslop/stopslop.db.proposal.+53.tmp",
        "stopslop/stopslop.db.proposal.-0.tmp",
    ] {
        assert!(!store::local::is_internal(Path::new(name)), "{name}");
    }
}

#[test]
fn unsafe_evidence_is_rejected() -> Result<()> {
    let root = project("docs-files")?;
    fs::write(root.join("stopslop/stopslop.db.apply"), "")?;
    fs::write(root.join("stopslop/stopslop.db.proposal.23.tmp"), "draft")?;
    fs::write(root.join("stopslop/stopslop.db.bak"), b"SQLite format 3\0")?;
    fs::create_dir(root.join("dir"))?;
    fs::write(root.join("dir/file"), "x")?;
    #[cfg(unix)]
    std::os::unix::fs::symlink("dir", root.join("link"))?;
    for path in [
        "missing",
        "../file",
        "dir/../dir/file",
        "/etc/passwd",
        "stopslop/stopslop.db",
        "stopslop/stopslop.db.apply",
        "stopslop/stopslop.db.proposal.23.tmp",
        "stopslop/stopslop.db.bak",
        "dir",
        "link/file",
        ".git/config",
    ] {
        save(&root, note(path, "text", &Value::Null)).unwrap_err();
    }
    Ok(())
}

fn folder_project(name: &str) -> Result<PathBuf> {
    let root = project(name)?;
    // Empty Git repository with an unborn branch.
    fs::create_dir_all(root.join(".git/objects"))?;
    fs::create_dir_all(root.join(".git/refs/heads"))?;
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n")?;
    fs::create_dir_all(root.join("app/inner"))?;
    fs::write(root.join("app/Cargo.toml"), "")?;
    fs::write(root.join("app/inner/Cargo.toml"), "")?;
    fs::write(root.join(".gitignore"), "ignored\n")?;
    Ok(root)
}

fn process(folder: &str) -> Input {
    Input {
        id: "build".into(),
        template: "process".into(),
        body: "# Build\n## Steps\nCompile\n## Checks\nTest".into(),
        files: vec![],
        location: None,
        folders: vec![folder.into()],
        workflow_id: None,
        revision: None,
    }
}

#[test]
fn only_populated_visible_folders_can_be_linked() -> Result<()> {
    let root = folder_project("docs-folders")?;
    fs::create_dir(root.join("empty"))?;
    fs::create_dir(root.join("hidden"))?;
    fs::write(root.join("hidden/ignored"), "ignored")?;
    fs::create_dir(root.join("guides"))?;
    fs::write(root.join("guides/start.md"), "start")?;
    let list = read(&root, None, None, None, None)?;
    assert_eq!(list["folders"], json!([".", "app", "app/inner", "guides"]));
    for folder in ["empty", "hidden", "stopslop", "missing"] {
        let failure = error::Error::from(save(&root, process(folder)).unwrap_err());
        assert_eq!(failure.reason.as_deref(), Some("missing_folder"), "{folder}");
    }
    assert_eq!(store::docs::templates(&root, Some("note"))?["folder_allowed"], false);
    let mut invalid = note("app/Cargo.toml", "note", &Value::Null);
    invalid.folders.push("app".into());
    save(&root, invalid).unwrap_err();
    let input = process("guides");
    assert_eq!(save(&root, input)?["folders"], json!(["guides"]));
    Ok(())
}

#[test]
fn root_tracks_visible_files_but_excludes_internal_storage() -> Result<()> {
    let root = folder_project("docs-root")?;
    fs::write(root.join("stopslop/ui.json"), "{}")?;
    assert_eq!(save(&root, process("."))?["folders"], json!(["."]));
    fs::write(root.join("stopslop/ui.json"), "changed")?;
    fs::write(root.join("app/ignored"), "ignored")?;
    assert!(stale(&root)?.is_empty());
    fs::write(root.join("README.md"), "root")?;
    fs::write(root.join("stopslop/guide.md"), "visible")?;
    fs::write(root.join("app/inner/Cargo.toml"), "nested")?;
    let list = read(&root, None, None, Some(true), Some("."))?;
    assert_eq!(
        list["documents"][0]["changed"],
        json!(["README.md", "app/inner/Cargo.toml", "stopslop/guide.md"])
    );
    Ok(())
}

#[test]
fn folder_membership_is_reviewed_with_the_document() -> Result<()> {
    let root = folder_project("docs-folder-review")?;
    let first = save(&root, process("app"))?;
    read(&root, Some("build"), None, None, Some("app")).unwrap_err();
    read(&root, None, Some("app/Cargo.toml"), None, Some("app")).unwrap_err();
    assert_eq!(first["files"], json!([]));
    assert_eq!(first["folders"], json!(["app"]));
    fs::write(root.join("outside"), "outside")?;
    fs::write(root.join("app/ignored"), "ignored")?;
    assert!(stale(&root)?.is_empty());
    let member = "app/inner/source";
    fs::write(root.join(member), "one")?;
    let list = read(&root, None, Some(member), Some(true), None)?;
    assert_eq!(list["documents"][0]["changed"], json!([member]));
    let mut edit = process("app");
    edit.revision = serde_json::from_value(list["documents"][0]["revision"].clone())?;
    edit.body.push_str(" again");
    fs::write(root.join(member), "two")?;
    assert!(save(&root, edit).unwrap_err().to_string().contains("revision"));
    let mut edit = process("app");
    let list = read(&root, None, None, None, Some("app"))?;
    edit.revision = serde_json::from_value(list["documents"][0]["revision"].clone())?;
    edit.body.push_str(" twice");
    edit.files.push(".gitignore".into());
    save(&root, edit)?;
    fs::remove_file(root.join(member))?;
    assert_eq!(stale(&root)?[0].changed, [member]);
    Ok(())
}

#[test]
fn legacy_package_links_expand_to_the_manifest_parent_without_reviewing_new_files() -> Result<()> {
    let root = folder_project("docs-legacy-package")?;
    fs::write(root.join("app/inner/source"), "nested")?;
    // Use the real reviewed hash for the outer package's only member.
    let mut input = process("app");
    input.folders.clear();
    input.files.push("app/Cargo.toml".into());
    save(&root, input)?;
    Connection::open(root.join("stopslop/stopslop.db"))?.execute(
        "UPDATE docs_documents SET hashes = json_object(
            'files', json_array(), 'package', 'app/Cargo.toml', 'hashes', json_extract(hashes, '$.hashes')
        ) WHERE id = 'build'",
        [],
    )?;
    let doc = read(&root, Some("build"), None, None, None)?;
    assert_eq!(doc["folders"], json!(["app"]));
    assert_eq!(doc["files"], json!([]));
    assert_eq!(doc["stale"], true);
    assert_eq!(doc["changed"], json!(["app/inner/Cargo.toml", "app/inner/source"]));
    Ok(())
}

#[test]
fn project_templates_survive_reseeding_and_control_validation() -> Result<()> {
    let root = project("project-templates")?;
    fs::write(root.join("a"), "file")?;
    let original = save(&root, note("a", "original", &Value::Null))?;
    let mut project_db = Connection::open(root.join("stopslop/stopslop.db"))?;
    project_db.execute(
        "UPDATE docs_templates SET content=json_set(content,'$.max_chars',3) WHERE id='note'",
        [],
    )?;
    let tx = project_db.transaction()?;
    assert!(store::docs::seed_in(&tx)?.is_empty());
    tx.commit()?;
    assert_eq!(store::docs::templates(&root, Some("note"))?["max_chars"], 3);
    save(&root, note("a", "long", &original)).unwrap_err();
    save(&root, note("a", "ok", &original))?;
    Ok(())
}

#[test]
fn markdown_input_stops_after_one_byte_beyond_the_project_limit() -> Result<()> {
    let root = project("stream-limit")?;
    Connection::open(root.join("stopslop/stopslop.db"))?.execute(
        "UPDATE docs_templates SET content=json_set(content,'$.max_chars',4) WHERE id='note'",
        [],
    )?;
    let body = "😀".repeat(5);
    let mut source = body.as_bytes();
    store::docs::read_body(&root, "note", &mut source).unwrap_err();
    assert_eq!(source.len(), 3);
    let decoded = store::docs::read_body(&root, "note", &body.as_bytes()[..16])?;
    assert_eq!(decoded, "😀".repeat(4));
    Ok(())
}

#[test]
fn location_is_independent_of_recursive_dependencies() -> Result<()> {
    let root = folder_project("docs-location")?;
    fs::create_dir_all(root.join("guides"))?;
    fs::write(root.join("guides/home"), "home")?;
    let mut input = process("app/inner");
    input.location = Some("guides".into());
    input.folders.push("app".into());
    let saved = save(&root, input)?;
    assert_eq!(saved["location"], "guides");
    fs::write(root.join("guides/home"), "changed")?;
    assert!(stale(&root)?.is_empty());
    fs::write(root.join("app/inner/new"), "new")?;
    assert_eq!(stale(&root)?[0].changed, ["app/inner/new"]);
    let mut bad = process("app");
    bad.id = "unknown".into();
    bad.location = Some("unknown".into());
    save(&root, bad).unwrap_err();
    Ok(())
}

#[test]
fn append_preserves_reviewed_links_and_refuses_stale_sources() -> Result<()> {
    let root = folder_project("docs-append")?;
    let db = Connection::open(root.join("stopslop/stopslop.db"))?;
    db.execute("INSERT INTO workflow_run VALUES (7, '{}'), (8, '{}')", [])?;
    let linked = |run| {
        let mut input = process("app/inner");
        input.files.push(".gitignore".into());
        input.location = Some("app".into());
        input.workflow_id = Some(run);
        input
    };
    for run in [-1, 0, 9] {
        save(&root, linked(run)).unwrap_err();
    }
    append(&root, "build", "missing").unwrap_err();
    let first = save(&root, linked(7))?;
    let mut update = linked(7);
    update.workflow_id = None;
    update.revision = serde_json::from_value(first["revision"].clone())?;
    let saved = save(&root, update)?;
    let page = for_workflow(&root, 7)?;
    assert_eq!(page["documents"][0]["id"], "build");
    assert!(page["documents"][0].get("body").is_none());
    assert_eq!(for_workflow(&root, 8)?["documents"], json!([]));
    for text in ["  \n", "\0", "# Duplicate title", &"x".repeat(100_000)] {
        append(&root, "build", text).unwrap_err();
    }
    assert_eq!(read(&root, Some("build"), None, None, None)?, saved);
    let added = serde_json::to_value(append(&root, "build.md", "Test again")?)?;
    assert_ne!(added["revision"], saved["revision"]);
    assert_eq!(added["body"], format!("{}\nTest again", linked(7).body));
    for field in ["workflow_id", "files", "location", "folders", "template"] {
        assert_eq!(added[field], first[field]);
    }
    fs::write(root.join("app/inner/source"), "changed")?;
    let error = error::Error::from(append(&root, "build", "bypass").unwrap_err());
    assert_eq!(error.reason.as_deref(), Some("stale_document"));
    assert_eq!(stale(&root)?[0].changed, ["app/inner/source"]);
    let stale = read(&root, Some("build"), None, None, None)?;
    assert_eq!(stale["body"], added["body"]);
    db.pragma_update(None, "foreign_keys", true)?;
    db.execute("DELETE FROM workflow_run WHERE id=7", [])?;
    assert!(read(&root, Some("build"), None, None, None)?["workflow_id"].is_null());
    Ok(())
}
