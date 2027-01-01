//! Project documents retain the evidence actually reviewed.
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::{fs, path::Path};
use store::{
    annotations::{self, Annotation, Draft, Scope},
    docs::{Input, append, check_goal, for_workflow, read, stale},
    ranking::{Query, Ranker},
    resources::{self, Resource},
};
use tempfile::TempDir;

fn project() -> Result<TempDir> {
    let dir = tempfile::tempdir()?;
    assert!(stale(dir.path())?.is_empty());
    assert!(!dir.path().join(".stopslop").exists());
    Ok(dir)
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
    let dir = project()?;
    let root = dir.path();
    let file = root.join("a");
    fs::write(&file, "one")?;
    let mut input = note("a", "first", &Value::Null);
    input.files.push("a".into());
    let first = save(root, input)?;
    assert_eq!(first["files"], json!(["a"]));
    assert_eq!(first["id"], "api/auth");
    read(root, Some("api/auth"), Some("a"), None, None).unwrap_err();
    read(root, Some("api/auth"), None, Some(false), None).unwrap_err();
    let saved = fs::read_to_string(root.join(".stopslop/documents/api/auth.md"))?;
    assert!(saved.starts_with("---\n"));
    assert!(saved.ends_with("\n---\nfirst"));
    assert!(!root.join(".stopslop/local/stopslop.db").exists());
    assert_eq!(read(root, Some("api/auth"), None, None, None)?, first);
    fs::write(root.join("other"), "one")?;
    save(root, note("other", "first", &first)).unwrap_err();
    fs::write(&file, "two")?;
    let list = read(root, None, Some("a"), Some(true), None)?;
    let summary = &list["documents"][0];
    assert_eq!(summary["changed"], json!(["a"]));
    assert!(summary.get("body").is_none());
    fs::write(&file, "six")?;
    for old in [&Value::Null, &first, summary] {
        let error = save(root, note("a", "updated", old)).unwrap_err();
        assert!(error.to_string().contains("revision"));
    }
    let current = read(root, Some("api/auth.md"), None, None, None)?;
    for body in [" first ", "f irst", "fi\u{2003}rst"] {
        save(root, note("a", body, &current)).unwrap_err();
        assert_eq!(read(root, Some("api/auth"), None, None, None)?, current);
    }
    save(root, note("a", "updated", &current))?;
    fs::remove_file(file)?;
    assert_eq!(stale(root)?[0].changed, ["a"]);
    let missing = read(root, Some("api/auth"), None, None, None)?;
    save(root, note("a", "corrected", &missing)).unwrap_err();
    fs::write(root.join("b"), "six")?;
    save(root, note("b", "updated", &missing)).unwrap_err();
    save(root, note("b", "replacement", &missing))?;
    assert!(stale(root)?.is_empty());
    Ok(())
}

#[test]
fn a_goal_can_start_without_files_but_a_note_needs_one() -> Result<()> {
    let dir = project()?;
    let root = dir.path();
    let list = read(root, None, None, None, None)?;
    assert!(list.get("templates").is_none());
    let mut input = note("a", "note", &Value::Null);
    input.files.clear();
    save(root, input).unwrap_err();
    let goal = |body: &str| {
        let input = json!({"id":"goal.md","template":"goal","body":body});
        save(root, serde_json::from_value(input)?)
    };
    let sections =
        ["Business case", "Essential now", "Exclusions", "Economics", "Growth", "Vision"];
    let template = store::docs::templates(root, Some("goal"))?;
    assert_eq!(template["sections"], json!(sections));
    assert_eq!(template["starter"], format!("# Goal\n\n## {}\n", sections.join("\n\n## ")));
    assert_eq!(template["rules"].as_array().map(Vec::len), Some(sections.len()));
    assert_eq!(template["max_chars"], 100_000);
    check_goal(root, template["example"].as_str().context("missing goal example")?)?;
    let reject = |body: &str| {
        check_goal(root, body).unwrap_err();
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
fn unsafe_evidence_is_rejected() -> Result<()> {
    let dir = project()?;
    let root = dir.path();
    fs::create_dir_all(root.join(".stopslop/local"))?;
    fs::write(root.join(".stopslop/local/ui.json"), "{}")?;
    fs::write(root.join("backup"), b"SQLite format 3\0")?;
    fs::create_dir(root.join("dir"))?;
    fs::write(root.join("dir/file"), "x")?;
    #[cfg(unix)]
    std::os::unix::fs::symlink("dir", root.join("link"))?;
    for path in [
        "missing",
        "../file",
        "dir/../dir/file",
        "/etc/passwd",
        ".stopslop/local/stopslop.db",
        ".stopslop/local/ui.json",
        "backup",
        "dir",
        "link/file",
        ".git/config",
    ] {
        save(root, note(path, "text", &Value::Null)).unwrap_err();
    }
    Ok(())
}

fn folder_project() -> Result<TempDir> {
    let dir = project()?;
    let root = dir.path();
    // Empty Git repository with an unborn branch.
    fs::create_dir_all(root.join(".git/objects"))?;
    fs::create_dir_all(root.join(".git/refs/heads"))?;
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n")?;
    fs::create_dir_all(root.join("app/inner"))?;
    fs::write(root.join("app/Cargo.toml"), "")?;
    fs::write(root.join("app/inner/Cargo.toml"), "")?;
    fs::write(root.join(".gitignore"), "ignored\n")?;
    Ok(dir)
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
    let dir = folder_project()?;
    let root = dir.path();
    fs::create_dir(root.join("empty"))?;
    fs::create_dir(root.join("hidden"))?;
    fs::write(root.join("hidden/ignored"), "ignored")?;
    fs::create_dir(root.join("guides"))?;
    fs::write(root.join("guides/start.md"), "start")?;
    let list = read(root, None, None, None, None)?;
    assert_eq!(list["folders"], json!([".", "app", "app/inner", "guides"]));
    for folder in ["empty", "hidden", "missing"] {
        let failure = error::Error::from(save(root, process(folder)).unwrap_err());
        assert_eq!(failure.reason.as_deref(), Some("missing_folder"), "{folder}");
    }
    assert_eq!(store::docs::templates(root, Some("note"))?["folder_allowed"], false);
    let mut invalid = note("app/Cargo.toml", "note", &Value::Null);
    invalid.folders.push("app".into());
    save(root, invalid).unwrap_err();
    let input = process("guides");
    assert_eq!(save(root, input)?["folders"], json!(["guides"]));
    Ok(())
}

#[test]
fn root_tracks_visible_files_but_excludes_internal_storage() -> Result<()> {
    let dir = folder_project()?;
    let root = dir.path();
    fs::create_dir_all(root.join(".stopslop/local"))?;
    fs::write(root.join(".stopslop/local/ui.json"), "{}")?;
    assert_eq!(save(root, process("."))?["folders"], json!(["."]));
    let mut draft: Draft = serde_json::from_value(json!({
        "path": ".", "scope": "directory", "group": "build", "note": "Check the project"
    }))?;
    let saved = annotations::save(root, &draft)?;
    let id = saved.content.id;
    draft.range.path = ".Stopslop/ANNOTATIONS".into();
    let error = error::Error::from(annotations::save(root, &draft).unwrap_err());
    assert_eq!(error.reason.as_deref(), Some("self_reference"));
    draft.id = Some(id);
    draft.revision = Some(saved.revision);
    draft.range.path = annotations::path(id).to_ascii_uppercase();
    draft.range.scope = Scope::File;
    let error = error::Error::from(annotations::save(root, &draft).unwrap_err());
    assert_eq!(error.reason.as_deref(), Some("self_reference"));
    assert!(!Annotation::read(root, id)?.stale);

    for folder in [".stopslop", ".Stopslop/DOCUMENTS", ".stopslop/documents/API"] {
        let mut input = process(folder);
        input.id = "api/auth.md".into();
        let error = error::Error::from(save(root, input).unwrap_err());
        assert_eq!(error.reason.as_deref(), Some("self_reference"));
    }
    let input = note(".STOPSLOP/documents/api/Auth.MD", "loop", &Value::Null);
    let error = error::Error::from(save(root, input).unwrap_err());
    assert_eq!(error.reason.as_deref(), Some("self_reference"));
    save(root, note(".stopslop/documents/build.md", "related", &Value::Null))?;
    fs::write(root.join(".stopslop/local/ui.json"), "changed")?;
    fs::write(root.join("app/ignored"), "ignored")?;
    assert!(stale(root)?.is_empty());
    fs::write(root.join("README.md"), "root")?;
    fs::write(root.join("app/guide.md"), "visible")?;
    fs::write(root.join("app/inner/Cargo.toml"), "nested")?;
    let list = read(root, None, None, Some(true), Some("."))?;
    assert_eq!(list["documents"][0]["changed"], json!(["."]));
    assert!(Annotation::read(root, id)?.stale);
    Ok(())
}

fn verify_directory_marker(root: &Path) -> Result<()> {
    let markdown = fs::read_to_string(root.join(".stopslop/documents/build.md"))?;
    let header = markdown.split("---").nth(1).context("review metadata")?;
    let metadata: Value = serde_saphyr::from_str(header)?;
    let markers = metadata["reviewed"].as_object().context("review markers")?;
    assert_eq!(markers.len(), 1);
    let digest = markers["app"].as_str().context("directory fingerprint")?;
    assert_eq!(digest.len(), 16);
    assert!(digest.bytes().all(|byte| byte.is_ascii_hexdigit()));
    Ok(())
}

#[test]
fn folder_membership_is_reviewed_with_the_document() -> Result<()> {
    let dir = folder_project()?;
    let root = dir.path();
    let first = save(root, process("app"))?;
    read(root, Some("build"), None, None, Some("app")).unwrap_err();
    read(root, None, Some("app/Cargo.toml"), None, Some("app")).unwrap_err();
    assert_eq!(first["files"], json!([]));
    assert_eq!(first["folders"], json!(["app"]));
    verify_directory_marker(root)?;
    let file = root.join("app/inner/Cargo.toml");
    let renamed = root.join("app/inner/renamed.toml");
    fs::rename(&file, &renamed)?;
    assert_eq!(stale(root)?[0].changed, ["app"]);
    fs::rename(renamed, file)?;
    fs::write(root.join("outside"), "outside")?;
    fs::write(root.join("app/ignored"), "ignored")?;
    assert!(stale(root)?.is_empty());
    let member = "app/inner/source[1]";
    fs::write(root.join(member), "one")?;
    let list = read(root, None, Some(member), Some(true), None)?;
    assert_eq!(list["documents"][0]["changed"], json!(["app"]));
    let mut edit = process("app");
    edit.revision = serde_json::from_value(list["documents"][0]["revision"].clone())?;
    edit.body.push_str(" again");
    fs::write(root.join(member), "two")?;
    assert!(save(root, edit).unwrap_err().to_string().contains("revision"));
    let mut edit = process("app");
    let list = read(root, None, None, None, Some("app"))?;
    edit.revision = serde_json::from_value(list["documents"][0]["revision"].clone())?;
    edit.body.push_str(" twice");
    edit.files.push(".gitignore".into());
    save(root, edit)?;
    // Populate only this fixture's index. Git will still list the removed member.
    let status = std::process::Command::new("git")
        .current_dir(root)
        .env("GIT_DIR", root.join(".git"))
        .env_remove("GIT_COMMON_DIR")
        .env("GIT_WORK_TREE", root)
        .env("GIT_INDEX_FILE", root.join(".git/index"))
        .args(["update-index", "--add", "--", member])
        .status()?;
    assert!(status.success());
    fs::remove_file(root.join(member))?;
    assert_eq!(stale(root)?[0].changed, ["app"]);
    let list = read(root, None, Some(member), Some(true), None)?;
    assert_eq!(list["documents"][0]["id"], "build");
    for path in ["app/ignored", "app/inner/never", "app/inner/source*", "app/inner"] {
        assert_eq!(read(root, None, Some(path), None, None)?["documents"], json!([]));
    }
    fs::write(root.join(member), "two")?;
    assert!(stale(root)?.is_empty());
    Ok(())
}

#[test]
fn direct_edits_preserve_markdown_and_invalidate_outstanding_revisions() -> Result<()> {
    let dir = project()?;
    let root = dir.path();
    fs::write(root.join("a"), "source")?;
    let saved = save(root, note("a", "initial", &Value::Null))?;
    let path = root.join(".stopslop/documents/api/auth.md");
    let text = fs::read_to_string(&path)?;
    let body = "# New title\r\n\r\n---\r\nText\r\n";
    fs::write(&path, text.replace("initial", body))?;
    let live = read(root, Some("api/auth"), None, None, None)?;
    assert_eq!(live["body"], body);
    assert_ne!(saved["revision"], live["revision"]);
    save(root, note("a", "overwrite", &saved)).unwrap_err();
    assert_eq!(save(root, note("a", body, &live))?, live);
    let edited = text.replace("initial", "external edit");
    store::docs::save_checked(root, note("a", "checked", &live), |_, _, _| {
        fs::write(&path, &edited)?;
        Ok(())
    })
    .unwrap_err();
    assert_eq!(fs::read_to_string(&path)?, edited);
    fs::write(path, "---\ntemplate: note\n---\nno directory")?;
    read(root, Some("api/auth"), None, None, None).unwrap_err();
    Ok(())
}

fn set_note_limit(root: &Path, max: usize) -> Result<()> {
    let mut template = store::docs::templates(root, Some("note"))?;
    template["max_chars"] = json!(max);
    let _lock = resources::lock(root, "documents.lock")?;
    Resource::open(root, ".stopslop/templates/note.yml")?.save(&serde_saphyr::to_string(&template)?)
}

#[test]
fn project_overrides_control_validation() -> Result<()> {
    let dir = project()?;
    let root = dir.path();
    fs::write(root.join("a"), "file")?;
    let bundled = store::docs::templates(root, None)?;
    assert!(!root.join(".stopslop").exists());
    let original = save(root, note("a", "original", &Value::Null))?;
    assert!(!root.join(".stopslop/templates").exists());
    set_note_limit(root, 3)?;
    assert!(stale(root)?[0].template_violation.is_some());
    assert_eq!(store::docs::templates(root, Some("note"))?["max_chars"], 3);
    save(root, note("a", "long", &original)).unwrap_err();
    {
        let _lock = resources::lock(root, "documents.lock")?;
        Resource::open(root, ".stopslop/templates/note.yml")?.remove()?;
    }
    assert_eq!(store::docs::templates(root, None)?, bundled);
    assert_eq!(read(root, Some("api/auth"), None, None, None)?, original);
    save(root, note("a", "long", &original))?;
    Ok(())
}

#[test]
fn markdown_input_stops_after_one_byte_beyond_the_project_limit() -> Result<()> {
    let dir = project()?;
    let root = dir.path();
    set_note_limit(root, 4)?;
    let body = "😀".repeat(5);
    let mut source = body.as_bytes();
    store::docs::read_body(root, "note", &mut source).unwrap_err();
    assert_eq!(source.len(), 3);
    let decoded = store::docs::read_body(root, "note", &body.as_bytes()[..16])?;
    assert_eq!(decoded, "😀".repeat(4));
    Ok(())
}

#[test]
fn location_is_independent_of_recursive_dependencies() -> Result<()> {
    let dir = folder_project()?;
    let root = dir.path();
    fs::create_dir_all(root.join("guides"))?;
    fs::write(root.join("guides/home"), "home")?;
    let mut input = process("app/inner");
    input.location = Some("guides".into());
    input.folders.push("app".into());
    let saved = save(root, input)?;
    assert_eq!(saved["location"], "guides");
    fs::write(root.join("guides/home"), "changed")?;
    assert!(stale(root)?.is_empty());
    fs::write(root.join("app/inner/new"), "new")?;
    // The two documents share the live folder, and keep separate reviews.
    let other = Input { id: "deploy".into(), ..process("app") };
    save(root, other)?;
    let older = stale(root)?;
    assert_eq!(older.len(), 1);
    assert_eq!(older[0].id, "build");
    assert_eq!(older[0].changed, ["app", "app/inner"]);
    fs::write(root.join("app/another"), "another")?;
    let changed = stale(root)?;
    assert_eq!(changed.len(), 2);
    assert_eq!(changed[1].id, "deploy");
    assert_eq!(changed[1].changed, ["app"]);
    let mut bad = process("app");
    bad.id = "unknown".into();
    bad.location = Some("unknown".into());
    save(root, bad).unwrap_err();
    Ok(())
}

#[test]
fn append_preserves_reviewed_links_and_refuses_stale_sources() -> Result<()> {
    let dir = folder_project()?;
    let root = dir.path();
    let linked = |run| {
        let mut input = process("app/inner");
        input.files.push(".gitignore".into());
        input.location = Some("app".into());
        input.workflow_id = Some(run);
        input
    };
    for run in [-1, 0] {
        save(root, linked(run)).unwrap_err();
    }
    append(root, "build", "missing").unwrap_err();
    let first = save(root, linked(7))?;
    let mut update = linked(7);
    update.workflow_id = None;
    update.revision = serde_json::from_value(first["revision"].clone())?;
    let saved = save(root, update)?;
    let page = for_workflow(root, 7)?;
    assert_eq!(page["documents"][0]["id"], "build");
    assert!(page["documents"][0].get("body").is_none());
    assert_eq!(for_workflow(root, 8)?["documents"], json!([]));
    for text in ["  \n", "\0", "# Duplicate title", &"x".repeat(100_000)] {
        append(root, "build", text).unwrap_err();
    }
    assert_eq!(read(root, Some("build"), None, None, None)?, saved);
    let added = serde_json::to_value(append(root, "build.md", "Test again")?)?;
    assert_ne!(added["revision"], saved["revision"]);
    assert_eq!(added["body"], format!("{}\nTest again", linked(7).body));
    for field in ["workflow_id", "files", "location", "folders", "template"] {
        assert_eq!(added[field], first[field]);
    }
    fs::write(root.join("app/inner/source"), "changed")?;
    let error = error::Error::from(append(root, "build", "bypass").unwrap_err());
    assert_eq!(error.reason.as_deref(), Some("stale_document"));
    assert_eq!(stale(root)?[0].changed, ["app/inner"]);
    let stale = read(root, Some("build"), None, None, None)?;
    assert_eq!(stale["body"], added["body"]);
    assert_eq!(stale["workflow_id"], 7);
    check_ranked_links(root)
}

fn check_ranked_links(root: &Path) -> Result<()> {
    let query = Query::new("compile", None)?;
    let search =
        |run, changed| store::docs::search(root, &Ranker::new(), &query, Some(changed), Some(run));
    assert_eq!(search(7, true)?["matches"][0]["id"], "build");
    assert_eq!(search(7, false)?["matches"], json!([]));
    assert_eq!(search(8, true)?["matches"], json!([]));
    Ok(())
}
