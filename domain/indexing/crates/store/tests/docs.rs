//! Project documents retain the evidence actually reviewed.
use anyhow::Result;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};
use store::{
    Store,
    docs::{Input, read, stale, stale_in},
};

fn project(name: &str) -> Result<PathBuf> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if root.exists() {
        fs::remove_dir_all(&root)?;
    }
    fs::create_dir_all(&root)?;
    assert!(stale(&root)?.is_empty());
    assert!(!root.join("arch").exists());
    fs::create_dir(root.join("arch"))?;
    let mut db = Connection::open(root.join("arch/arch.db"))?;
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
        package: None,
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
    let db = root.join("arch/arch.db");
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
    save(&root, note("a", " first ", &current)).unwrap_err();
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
    let goal = |body: &str| Input {
        id: "goal.md".into(),
        template: "goal".into(),
        body: body.into(),
        files: vec![],
        package: None,
        revision: None,
    };
    save(&root, goal("# Goal\n## Principles\n## Not doing\nNone")).unwrap_err();
    save(&root, goal("# Goal\n## Principles\nOne\n## More\nTwo\n## Not doing\nThree"))?;
    Ok(())
}

#[test]
fn storage_names_are_reserved_only_in_the_project_directory() {
    for name in [
        "arch.db",
        "arch.db-wal",
        "arch.db-shm",
        "arch.db-journal",
        "arch.db.apply",
        "arch.db.proposal.42.tmp",
    ] {
        assert!(store::local::is_internal(&Path::new("arch").join(name)), "{name}");
        assert!(!store::local::is_internal(&Path::new("src/arch").join(name)), "{name}");
    }
    assert!(store::local::is_internal(Path::new("ARCH/ARCH.DB-WAL")));
    for name in [
        "arch/arch.db_helpers.py",
        "arch/arch.db.models.ts",
        "arch/arch.db/app.rs",
        "arch/arch.db.proposal.test.tmp",
        "arch/arch.db.proposal.053.tmp",
        "arch/arch.db.proposal.+53.tmp",
        "arch/arch.db.proposal.-0.tmp",
    ] {
        assert!(!store::local::is_internal(Path::new(name)), "{name}");
    }
}

#[test]
fn unsafe_evidence_is_rejected() -> Result<()> {
    let root = project("docs-files")?;
    fs::write(root.join("arch/arch.db.apply"), "")?;
    fs::write(root.join("arch/arch.db.proposal.23.tmp"), "draft")?;
    fs::write(root.join("arch/arch.db.bak"), b"SQLite format 3\0")?;
    fs::create_dir(root.join("dir"))?;
    fs::write(root.join("dir/file"), "x")?;
    #[cfg(unix)]
    std::os::unix::fs::symlink("dir", root.join("link"))?;
    for path in [
        "missing",
        "../file",
        "dir/../dir/file",
        "/etc/passwd",
        "arch/arch.db",
        "arch/arch.db.apply",
        "arch/arch.db.proposal.23.tmp",
        "arch/arch.db.bak",
        "dir",
        "link/file",
        ".git/config",
    ] {
        save(&root, note(path, "text", &Value::Null)).unwrap_err();
    }
    Ok(())
}

#[test]
fn package_membership_is_reviewed_with_the_document() -> Result<()> {
    let root = project("docs-package")?;
    // Empty Git repository with an unborn branch.
    fs::create_dir_all(root.join(".git/objects"))?;
    fs::create_dir_all(root.join(".git/refs/heads"))?;
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n")?;
    fs::create_dir_all(root.join("app/inner"))?;
    let manifest = "app/Cargo.toml";
    fs::write(root.join(manifest), "")?;
    fs::write(root.join("app/inner/Cargo.toml"), "")?;
    fs::write(root.join(".gitignore"), "ignored\n")?;
    let draft = || {
        serde_json::from_value::<Input>(json!({
            "id":"build","template":"process","package":manifest,
            "body":"# Build\n## Steps\nCompile\n## Checks\nTest"
        }))
    };
    let mut invalid = draft()?;
    invalid.package = Some("app/unknown".into());
    save(&root, invalid).unwrap_err();
    let mut invalid = note(manifest, "note", &Value::Null);
    invalid.package = Some(manifest.into());
    save(&root, invalid).unwrap_err();
    let first = save(&root, draft()?)?;
    read(&root, Some("build"), None, None, Some(manifest)).unwrap_err();
    read(&root, None, Some(manifest), None, Some(manifest)).unwrap_err();
    assert_eq!(first["files"], json!([]));
    assert_eq!(first["package"], manifest);
    fs::write(root.join("app/inner/source"), "nested")?;
    fs::write(root.join("app/ignored"), "ignored")?;
    assert!(stale(&root)?.is_empty());
    let member = "app/new";
    fs::write(root.join(member), "one")?;
    let list = read(&root, None, Some(member), Some(true), None)?;
    assert_eq!(list["packages"], json!([manifest, "app/inner/Cargo.toml"]));
    assert_eq!(list["documents"][0]["changed"], json!([member]));
    let mut edit = draft()?;
    edit.revision = serde_json::from_value(list["documents"][0]["revision"].clone())?;
    edit.body.push_str(" again");
    fs::write(root.join(member), "two")?;
    assert!(save(&root, edit).unwrap_err().to_string().contains("revision"));
    let mut edit = draft()?;
    let list = read(&root, None, None, None, Some(manifest))?;
    edit.revision = serde_json::from_value(list["documents"][0]["revision"].clone())?;
    edit.body.push_str(" twice");
    edit.files.push(".gitignore".into());
    save(&root, edit)?;
    fs::remove_file(root.join(member))?;
    assert_eq!(stale(&root)?[0].changed, [member]);
    Ok(())
}

#[test]
fn project_templates_survive_reseeding_and_control_validation() -> Result<()> {
    let root = project("project-templates")?;
    fs::write(root.join("a"), "file")?;
    let original = save(&root, note("a", "original", &Value::Null))?;
    let mut project_db = Connection::open(root.join("arch/arch.db"))?;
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
    Connection::open(root.join("arch/arch.db"))?.execute(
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
