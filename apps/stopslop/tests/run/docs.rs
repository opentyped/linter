//! The CLI reads Markdown as bytes before the shared document validation runs.
use super::{STOPSLOP, repository};
use anyhow::{Context as _, Result, ensure};
use serde_json::Value;
use std::{fs, path::Path, process::Command};

fn save(root: &Path, body: &[u8], revision: Option<&str>) -> Result<Value> {
    let path = root.join("input.md");
    fs::write(&path, body)?;
    let mut command = Command::new(STOPSLOP);
    command.current_dir(root).args([
        "--json",
        "docs",
        "save",
        "test",
        "--template",
        "note",
        "--file",
        "target.rs",
    ]);
    if let Some(id) = revision {
        command.args(["--revision", id]);
    }
    let result = command.stdin(fs::File::open(path)?).output()?;
    if revision.is_none() {
        ensure!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        return Ok(serde_json::from_slice(&result.stdout)?);
    }
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    Ok(serde_json::from_slice(&result.stderr)?)
}

#[test]
fn markdown_input_rejects_invalid_replacements_without_losing_the_revision() -> Result<()> {
    let project = repository("markdown-input")?;
    let root = project.path();
    workflow::Project::init(root)?;
    workflow::Project::seed(root)?;
    fs::write(root.join("target.rs"), "fn test() {}")?;
    let original = "😀".repeat(2000);
    let saved = save(root, original.as_bytes(), None)?;
    assert_eq!(saved["body"], original);
    let revision = saved["revision"].as_str().context("no revision")?;
    for (bytes, hint) in [
        (b"private\xff".as_slice(), "UTF-8"),
        (b"private\0", "NUL"),
        (b"  ", "blank"),
        ("a".repeat(2001).as_bytes(), "2000"),
        ("😀".repeat(2001).as_bytes(), "2000"),
        ("😀".repeat(100_001).as_bytes(), "2000"),
    ] {
        let error = save(root, bytes, Some(revision))?;
        assert_eq!(error["kind"], "invalid_argument");
        assert_eq!(error["details"]["fields"][0]["field"], "body");
        ensure!(error["message"].as_str().is_some_and(|s| s.contains(hint)), "{error}");
        assert!(!error.to_string().contains("private"));
    }
    assert_eq!(serde_json::to_value(store::docs::Markdown::read(root, "test")?)?, saved);
    Ok(())
}

#[test]
fn markdown_output_preserves_redirected_bytes() -> Result<()> {
    let project = repository("markdown-output")?;
    let root = project.path();
    workflow::Project::init(root)?;
    workflow::Project::seed(root)?;
    let path = root.join("source.md");
    for (i, text) in ["no newline", "break  \n", "tabs\t", "π\r\n", "last\n\n\n"].iter().enumerate()
    {
        fs::write(&path, text)?;
        let id = format!("example-{i}");
        let saved = Command::new(STOPSLOP)
            .current_dir(root)
            .args(["docs", "save", &id, "--template", "note", "--file", "source.md"])
            .stdin(fs::File::open(&path)?)
            .output()?;
        let read = Command::new(STOPSLOP).current_dir(root).args(["docs", "read", &id]).output()?;
        for result in [saved, read] {
            ensure!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
            assert_eq!(result.stdout, text.as_bytes());
        }
    }
    Ok(())
}

#[test]
fn folder_links_are_relative_to_the_repository_and_need_no_manifest() -> Result<()> {
    let project = repository("markdown-folder")?;
    let root = project.path();
    workflow::Project::init(root)?;
    workflow::Project::seed(root)?;
    let directory = root.join("sources/nested");
    fs::create_dir_all(&directory)?;
    let file = directory.join("ledger.txt");
    fs::write(&file, "one")?;
    let body = root.join("review.md");
    fs::write(&body, "# Review\n\n## Steps\nRead the ledger.\n\n## Checks\nVerify totals.\n")?;
    let docs = || {
        let mut command = Command::new(STOPSLOP);
        command.arg("--directory").arg(&directory).args(["--json", "docs"]);
        command
    };
    let saved = docs()
        .args(["save", "review", "--template", "process", "--folder", "sources"])
        .stdin(fs::File::open(body)?)
        .output()?;
    ensure!(saved.status.success(), "{}", String::from_utf8_lossy(&saved.stderr));
    let document: Value = serde_json::from_slice(&saved.stdout)?;
    assert_eq!(document["folders"][0], "sources");

    fs::write(file, "two")?;
    let read = docs().args(["read", "--folder", "sources", "--stale"]).output()?;
    ensure!(read.status.success(), "{}", String::from_utf8_lossy(&read.stderr));
    let page: Value = serde_json::from_slice(&read.stdout)?;
    assert_eq!(page["documents"][0]["id"], "review");
    assert_eq!(page["documents"][0]["changed"], serde_json::json!(["sources/nested/ledger.txt"]));
    Ok(())
}
