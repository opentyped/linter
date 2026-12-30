//! Project initialization and versioned overrides without an architecture spec.
use anyhow::{Context as _, Result, ensure};
use git2::Repository;
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};
use workflow::{Definition, Project};

use super::repository;

fn run(directory: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new(super::STOPSLOP).current_dir(directory).args(args).output()?;
    ensure!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    Ok(String::from_utf8(output.stdout)?)
}

#[test]
fn init_exposes_defaults_without_copying_them_into_the_project() -> Result<()> {
    let directory = repository("portable-defaults")?;
    let root = directory.path();
    fs::write(root.join("goal.md"), "private project notes")?;
    fs::write(root.join(".gitignore"), "dist/")?;
    let sub = root.join("src");
    fs::create_dir(&sub)?;
    refused(&sub, &["workflow", "start", "start_new"], "stopslop init")?;
    assert!(!root.join(".stopslop").exists());
    let init: Value = serde_json::from_str(&run(&sub, &["--json", "init"])?)?;
    assert_eq!(init["root"], json!(root.canonicalize()?));
    assert_eq!(init["next"]["new"], "stopslop workflow start start_new");
    assert_eq!(init["next"]["existing"], "stopslop workflow start start_existing");
    let templates: Value = serde_json::from_str(&run(&sub, &["--json", "docs", "templates"])?)?;
    let entries = templates["templates"].as_array().context("missing templates")?;
    for id in ["note", "goal", "use-case", "objective", "requirements", "concepts", "process"] {
        assert!(entries.iter().any(|entry| entry["id"] == id), "{id}");
    }
    let list: Value = serde_json::from_str(&run(root, &["--json", "docs", "read"])?)?;
    assert_eq!(list["documents"], json!([]));
    let workflows = run(&sub, &["workflow", "list"])?;
    assert!(workflows.split_whitespace().any(|word| word == "design"), "{workflows}");
    run(root, &["init"])?;
    check_initialized_layout(root)
}

fn check_initialized_layout(root: &Path) -> Result<()> {
    assert_eq!(fs::read_to_string(root.join(".gitignore"))?, "dist/");
    assert!(root.join(".stopslop/local/stopslop.db").is_file());
    assert_eq!(fs::read_to_string(root.join(".stopslop/.gitignore"))?, "/local/\n");
    let git = Repository::open(root)?;
    for file in ["stopslop.spec", "stopslop.lock", "skills", "tasks", "workflows", "templates"] {
        let path = Path::new(".stopslop").join(file);
        assert!(!root.join(&path).exists());
        assert!(!git.status_should_ignore(&path)?);
    }
    for file in ["stopslop.db", "ui.json", "worktrees/123/source.rs"] {
        assert!(git.status_should_ignore(&Path::new(".stopslop/local").join(file))?);
    }
    Ok(())
}

fn refused(root: &Path, args: &[&str], hint: &str) -> Result<()> {
    let output = Command::new(super::STOPSLOP).current_dir(root).args(args).output()?;
    let message = String::from_utf8(output.stderr)?;
    ensure!(!output.status.success() && message.contains(hint), "{args:?}: {message}");
    Ok(())
}

#[test]
fn resetting_overrides_changes_future_runs_and_preserves_frozen_lessons() -> Result<()> {
    let directory = repository("overrides")?;
    let root = directory.path();
    run(root, &["init"])?;
    let project = Project::open(root)?;
    let original = project.library().catalog()?;
    let mut task = original
        .tasks
        .iter()
        .find(|t| t.id == "design/interview")
        .context("missing interview")?
        .clone();
    let mut lesson =
        original.skills.iter().find(|s| s.id == task.skills[0]).context("missing lesson")?.clone();
    task.instructions = "Ask about local delivery constraints.".into();
    lesson.body = "Local lesson".into();
    project.library().save(&Definition::Task(task.clone()))?;
    project.library().save(&Definition::Skill(lesson.clone()))?;
    let start = || -> Result<Value> {
        Ok(serde_json::from_str(&run(root, &["--json", "workflow", "start", "start_new"])?)?)
    };
    let brief = |run_id: &Value| -> Result<Value> {
        let id = run_id["stages"][0]["assignments"][0]["id"].as_str().context("interview")?;
        Ok(serde_json::from_str(&run(root, &["--json", "workflow", "brief", id])?)?)
    };
    let first = start()?;
    let frozen = brief(&first)?;
    assert_eq!(frozen["task"], json!(task));
    assert_eq!(frozen["skills"][0], json!(lesson));
    run(root, &["init"])?;
    assert_eq!(project.library().compare("task", &task.id)?["origin"], "override");
    project.library().delete("task", &task.id)?;
    project.library().delete("skill", &lesson.id)?;
    assert_eq!(brief(&first)?, frozen);
    let next = brief(&start()?)?;
    assert_eq!(next["task"], original.inspect(Some("task"), Some(&task.id))?);
    assert_eq!(next["skills"][0], original.inspect(Some("skill"), Some(&lesson.id))?);
    assert_ne!(next["skills"][0], frozen["skills"][0]);
    Ok(())
}

#[test]
fn json_errors_preserve_exit_status_and_identify_recovery() -> Result<()> {
    let directory = repository("cli-failure")?;
    let root = directory.path();
    for (expected, prepare) in [("failed_precondition", false), ("not_found", true)] {
        if prepare {
            run(root, &["init"])?;
        }
        let output = Command::new(super::STOPSLOP)
            .current_dir(root)
            .args(["--json", "workflow", "status", "99"])
            .output()?;
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        let error: Value = serde_json::from_slice(&output.stderr)?;
        assert_eq!(error["kind"], expected, "{error}");
        assert!(error["message"].is_string());
    }
    Ok(())
}

#[test]
fn json_argument_errors_are_safe_and_help_is_still_text() -> Result<()> {
    let output = Command::new(super::STOPSLOP)
        .args(["--json", "workflow", "start", "design", "--mode", "private-input"])
        .output()?;
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let error: Value = serde_json::from_slice(&output.stderr)?;
    assert_eq!(error["kind"], "invalid_argument");
    assert!(!error.to_string().contains("private-input"));
    assert!(error["message"].as_str().is_some_and(|s| s.contains("MODE")));
    let help = Command::new(super::STOPSLOP).args(["--json", "--help"]).output()?;
    assert!(help.status.success() && help.stderr.is_empty());
    assert!(String::from_utf8(help.stdout)?.contains("Usage:"));
    Ok(())
}

#[cfg(unix)]
#[test]
fn commands_refuse_linked_project_storage() -> Result<()> {
    use std::os::unix::fs::symlink;
    for name in [
        ".stopslop",
        ".stopslop/local",
        ".stopslop/local/stopslop.db",
        ".stopslop/local/stopslop.db-wal",
        ".stopslop/local/stopslop.db-shm",
        ".stopslop/local/stopslop.db-journal",
    ] {
        let project = repository("linked-storage")?;
        let root = project.path();
        run(root, &["init"])?;
        fs::write(
            root.join(".stopslop/stopslop.spec"),
            r#"layer "low" "low" { describe std "it" }"#,
        )?;
        run(root, &["lock"])?;
        let path = root.join(name);
        let target = root.join(".git/private-target");
        if path.exists() {
            fs::rename(&path, &target)?;
        }
        symlink(&target, &path)?;
        // Versioned documents do not depend on the local execution database.
        if name == ".stopslop" {
            refused(root, &["docs", "read"], "project directory")?;
        }
        let database = root.join(".stopslop/local/stopslop.db");
        let before = fs::read(&database)?;
        for args in [&["init"][..], &["workflow", "list"], &["search", "outline", "."]] {
            let output = Command::new(super::STOPSLOP)
                .current_dir(root)
                .arg("--json")
                .args(args)
                .output()?;
            ensure!(!output.status.success(), "{name} {args:?}");
            let failure: Value = serde_json::from_slice(&output.stderr)?;
            assert_eq!(failure["kind"], "permission_denied", "{name} {args:?}: {failure}");
            assert!(!failure.to_string().contains("private-target"));
            assert!(path.is_symlink());
            assert!(fs::read(&database)? == before);
        }
    }
    Ok(())
}

#[test]
fn init_preserves_a_similarly_named_source_directory() -> Result<()> {
    let project = repository("shared-arch")?;
    let root = project.path();
    fs::create_dir(root.join("stopslop"))?;
    fs::write(root.join("stopslop/index.ts"), "export const value = 1")?;
    fs::write(root.join(".gitignore"), "dist/\n")?;
    run(root, &["init"])?;
    assert!(root.join(".stopslop/local/stopslop.db").exists());
    assert_eq!(fs::read_to_string(root.join(".gitignore"))?, "dist/\n");
    assert!(!Repository::open(root)?.status_should_ignore(Path::new("stopslop/index.ts"))?);
    Ok(())
}

#[test]
fn init_respects_git_pattern_order() -> Result<()> {
    let project = repository("ignore-order")?;
    let root = project.path();
    fs::create_dir(root.join(".stopslop"))?;
    let ignore = root.join(".stopslop/.gitignore");
    fs::write(&ignore, "/local/\n!/local/\n")?;
    run(root, &["init"])?;
    let first = fs::read(&ignore)?;
    let git = Repository::open(root)?;
    assert!(git.status_should_ignore(Path::new(".stopslop/local/stopslop.db"))?);
    run(root, &["init"])?;
    assert_eq!(fs::read(&ignore)?, first);
    Ok(())
}

#[test]
fn index_ignore_rules_keep_similarly_named_sources_visible() -> Result<()> {
    let project = repository("index-ignore")?;
    let root = project.path();
    run(root, &["init"])?;
    fs::write(root.join(".stopslop/stopslop.db_helpers.py"), "def calculate(): pass")?;
    let files = run(root, &["search", "files", ".stopslop"])?;
    assert!(files.contains(".stopslop/stopslop.db_helpers.py"), "{files}");
    assert!(!files.contains(".stopslop/local/"), "{files}");
    let git = Repository::open(root)?;
    for name in ["stopslop.db_helpers.py", "stopslop.spec.tmp.rs", "stopslop.lock.tmp.txt"] {
        assert!(!git.status_should_ignore(&Path::new(".stopslop").join(name))?, "{name}");
        assert!(git.status_should_ignore(&Path::new(".stopslop/local").join(name))?, "{name}");
    }
    Ok(())
}

#[test]
fn init_writes_project_rules_even_with_private_excludes() -> Result<()> {
    let project = repository("private-exclude")?;
    let root = project.path();
    fs::create_dir_all(root.join(".git/info"))?;
    let ignore = root.join(".stopslop/.gitignore");
    fs::write(root.join(".git/info/exclude"), "/.stopslop/local/\n")?;
    run(root, &["init"])?;
    assert_eq!(fs::read(&ignore)?, b"/local/\n");
    let rules = b"/local/\r\ndist/\r\n";
    fs::write(&ignore, rules)?;
    run(root, &["init"])?;
    assert_eq!(fs::read(&ignore)?, rules);
    Ok(())
}

#[test]
fn workflow_output_stops_when_the_reader_leaves() -> Result<()> {
    let directory = repository("workflow-pipe")?;
    let root = directory.path();
    run(root, &["init"])?;
    run(root, &["workflow", "start", "start_new"])?;
    for action in ["list", "status"] {
        for json in [false, true] {
            let (reader, writer) = std::io::pipe()?;
            drop(reader);
            let output = Command::new(super::STOPSLOP)
                .current_dir(root)
                .args(["workflow", action])
                .args(json.then_some("--json"))
                .stdout(writer)
                .output()?;
            ensure!(output.status.success() && output.stderr.is_empty(), "{action}: {output:?}");
        }
    }
    Ok(())
}

#[test]
fn missing_spec_guides_setup_without_changing_the_project() -> Result<()> {
    let directory = repository("setup-guidance")?;
    let root = directory.path();
    let sub = root.join("src");
    fs::create_dir(&sub)?;
    let check = ["check"];
    refused(&sub, &check, "stopslop init")?;
    assert!(!root.join(".stopslop").exists());
    run(root, &["init"])?;
    refused(&sub, &check, "stopslop workflow start start_existing")?;
    let setup: Value =
        serde_json::from_str(&run(root, &["--json", "workflow", "start", "start_new"])?)?;
    run(root, &["workflow", "start", "refactor"])?;
    let db = root.join(".stopslop/local/stopslop.db");
    let before = fs::read(&db)?;
    refused(&sub, &check, &format!("stopslop workflow status {}", setup["id"]))?;
    refused(&sub, &["--json", "overview"], "missing_spec")?;
    assert!(fs::read(&db)? == before);
    assert!(!root.join(".stopslop/stopslop.spec").exists());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        fs::write(root.join(spec::Spec::FILE), "// parent\n")?;
        let storage = sub.join(".stopslop");
        symlink("missing", &storage)?;
        refused(&sub, &["lock"], "symlink")?;
        fs::remove_file(&storage)?;
        fs::create_dir(&storage)?;
        let marker = sub.join(spec::Spec::FILE);
        symlink("missing", &marker)?;
        refused(&sub, &["lock"], "stopslop.spec")?;
        let logs = store::logs::list(root, None)?;
        assert!(
            logs.iter().all(|entry| entry.fields.get("operation").is_none_or(|op| op != "lock"))
        );
        assert!(fs::read(&db)? == before);

        fs::remove_file(marker)?;
        fs::remove_dir(storage)?;
        run(&sub, &["lock"])?;
        let updated = store::logs::list(root, None)?;
        assert_eq!(updated.len(), logs.len() + 1);
        assert_eq!(updated[0].fields["operation"], "lock");
    }
    Ok(())
}
