//! Repository seeding through the public CLI, without an architecture spec.
use anyhow::{Context as _, Result, ensure};
use git2::Repository;
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};
use workflow::Definition;

use super::repository;

fn run(directory: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new(super::STOPSLOP).current_dir(directory).args(args).output()?;
    ensure!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    Ok(String::from_utf8(output.stdout)?)
}

#[test]
fn seed_installs_portable_defaults_once() -> Result<()> {
    let directory = repository("portable-defaults")?;
    let root = directory.path();
    fs::write(root.join("goal.md"), "private project notes")?;
    let sub = root.join("src");
    fs::create_dir_all(&sub)?;
    run(&sub, &["init"])?;
    let first: Value = serde_json::from_str(&run(&sub, &["--json", "seed"])?)?;
    assert_eq!(
        first["added_templates"],
        json!(["note", "goal", "use-case", "objective", "requirements", "concepts", "process"])
    );
    let second: Value = serde_json::from_str(&run(root, &["--json", "seed"])?)?;
    assert_eq!(second["added_templates"], json!([]));
    let list: Value = serde_json::from_str(&run(root, &["--json", "docs", "read"])?)?;
    assert_eq!(list["documents"], json!([]));
    assert!(root.join("stopslop/stopslop.db").exists());
    assert!(!root.join("stopslop/stopslop.spec").exists());
    Ok(())
}

#[test]
fn an_empty_git_repository_can_seed_and_list_workflows() -> Result<()> {
    let directory = repository("seed-empty")?;
    let root = directory.path();
    run(root, &["init"])?;
    run(root, &["seed"])?;
    let workflows = run(root, &["workflow", "list"])?;
    assert!(workflows.split_whitespace().any(|word| word == "design"), "{workflows}");
    assert!(!root.join("stopslop/stopslop.spec").exists());
    Ok(())
}

fn refused(root: &Path, args: &[&str], hint: &str) -> Result<()> {
    let output = Command::new(super::STOPSLOP).current_dir(root).args(args).output()?;
    let message = String::from_utf8(output.stderr)?;
    ensure!(!output.status.success() && message.contains(hint), "{args:?}: {message}");
    Ok(())
}

#[test]
fn setup_requires_init_then_seed_before_the_interview() -> Result<()> {
    let directory = repository("setup-phases")?;
    let root = directory.path();
    fs::write(root.join(".gitignore"), "keep-me")?;
    refused(root, &["seed"], "stopslop init")?;
    let start = ["workflow", "start", "start_new"];
    refused(root, &start, "stopslop init")?;
    assert!(!root.join("stopslop").exists());
    run(root, &["init"])?;
    run(root, &["init"])?;
    assert!(root.join("stopslop/stopslop.db").is_file());
    assert_eq!(fs::read_to_string(root.join(".gitignore"))?, "keep-me\n/stopslop/\n");
    let repo = Repository::open(root)?;
    for file in ["stopslop/stopslop.db", "stopslop/stopslop.spec", "stopslop/future"] {
        assert!(repo.status_should_ignore(Path::new(file))?);
    }
    refused(root, &start, "stopslop seed")?;
    refused(root, &["docs", "templates"], "stopslop seed")?;
    run(root, &["seed"])?;
    let interview = run(root, &start)?;
    assert!(interview.contains("design/interview"));
    assert!(interview.contains("Worked example\n- **Input**"));
    run(root, &["init"])?;
    run(root, &["seed"])?;
    assert_eq!(run(root, &["workflow", "status"])?, interview);
    assert!(!root.join("stopslop/stopslop.spec").exists());
    Ok(())
}

#[test]
fn seed_replaces_bundled_lessons_and_tasks_only_for_future_runs() -> Result<()> {
    use workflow::Project;
    let directory = repository("seed-override")?;
    let root = directory.path();
    Project::init(root)?;
    run(root, &["seed"])?;
    let mut project = Project::open(root)?;
    let original = project.catalog()?;
    let mut task = original
        .tasks
        .iter()
        .find(|t| t.id == "design/interview")
        .context("missing bundled definition")?
        .clone();
    let mut skill = original
        .skills
        .iter()
        .find(|s| s.id == task.skills[0])
        .context("missing bundled definition")?
        .clone();
    let mut flow = original
        .workflows
        .iter()
        .find(|w| w.id == "start_new")
        .context("missing bundled definition")?
        .clone();
    task.goal = "Local question".into();
    skill.body = "Local lesson".into();
    flow.description = "Local setup".into();
    project.save(&Definition::Task(task))?;
    project.save(&Definition::Skill(skill.clone()))?;
    project.save(&Definition::Workflow(flow.clone()))?;
    skill.id = "local/lesson".into();
    project.save(&Definition::Skill(skill.clone()))?;
    let frozen = project.start("start_new", "Setup".into(), "full".into())?;
    run(root, &["seed"])?;
    let updated = project.catalog()?;
    assert_eq!(json!(updated.tasks), json!(original.tasks));
    assert_eq!(json!(updated.workflows.iter().find(|w| w.id == flow.id)), json!(flow));
    assert!(updated.skills.iter().any(|s| s.id == skill.id));
    assert_eq!(json!(project.status(Some(frozen.id))?), json!(frozen));
    let next = project.start("start_new", "Setup".into(), "full".into())?;
    assert_ne!(json!(next.items[0].lessons), json!(frozen.items[0].lessons));
    assert_ne!(next.items[0].task.goal, frozen.items[0].task.goal);
    Ok(())
}

#[test]
fn json_errors_preserve_exit_status_and_identify_recovery() -> Result<()> {
    let directory = repository("cli-failure")?;
    let root = directory.path();
    for (expected, prepare) in [("failed_precondition", false), ("not_found", true)] {
        if prepare {
            run(root, &["init"])?;
            run(root, &["seed"])?;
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
        .args(["--json", "workflow", "mark", "99", "1", "private-input"])
        .output()?;
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let error: Value = serde_json::from_slice(&output.stderr)?;
    assert_eq!(error["kind"], "invalid_argument");
    assert!(!error.to_string().contains("private-input"));
    assert!(error["message"].as_str().is_some_and(|s| s.contains("STATUS")));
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
        "stopslop",
        "stopslop/stopslop.db",
        "stopslop/stopslop.db-wal",
        "stopslop/stopslop.db-shm",
        "stopslop/stopslop.db-journal",
    ] {
        let project = repository("linked-storage")?;
        let root = project.path();
        run(root, &["init"])?;
        fs::write(
            root.join("stopslop/stopslop.spec"),
            r#"layer "low" "low" { describe std "it" }"#,
        )?;
        run(root, &["lock"])?;
        let path = root.join(name);
        let target = root.join(".git/private-target");
        if path.exists() {
            fs::rename(&path, &target)?;
        }
        symlink(&target, &path)?;
        let database = root.join("stopslop/stopslop.db");
        let before = fs::read(&database)?;
        for args in [
            &["init"][..],
            &["seed"],
            &["workflow", "list"],
            &["docs", "read"],
            &["search", "outline", "."],
            &["check"],
            &["lock"],
        ] {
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
fn init_preserves_a_shared_arch_directory() -> Result<()> {
    let project = repository("shared-arch")?;
    let root = project.path();
    fs::create_dir(root.join("stopslop"))?;
    fs::write(root.join("stopslop/index.ts"), "export const value = 1")?;
    fs::write(root.join(".gitignore"), "dist/\n")?;
    refused(root, &["init"], "stopslop/")?;
    assert!(!root.join("stopslop/stopslop.db").exists());
    assert_eq!(fs::read_to_string(root.join(".gitignore"))?, "dist/\n");
    assert!(!Repository::open(root)?.status_should_ignore(Path::new("stopslop/index.ts"))?);
    Ok(())
}

#[test]
fn init_respects_git_pattern_order() -> Result<()> {
    let project = repository("ignore-order")?;
    let root = project.path();
    fs::write(root.join(".gitignore"), "/stopslop/\n!/stopslop/\n")?;
    run(root, &["init"])?;
    let first = fs::read(root.join(".gitignore"))?;
    assert!(Repository::open(root)?.status_should_ignore(Path::new("stopslop/stopslop.db"))?);
    run(root, &["init"])?;
    assert_eq!(fs::read(root.join(".gitignore"))?, first);
    Ok(())
}

#[test]
fn index_ignore_rules_keep_similarly_named_sources_visible() -> Result<()> {
    let project = repository("index-ignore")?;
    let root = project.path();
    fs::create_dir(root.join("stopslop"))?;
    fs::write(root.join("stopslop/stopslop.spec"), "")?;
    fs::write(root.join("stopslop/stopslop.db_helpers.py"), "def calculate(): pass")?;
    let files = run(root, &["search", "files", "stopslop"])?;
    assert!(files.contains("stopslop/stopslop.db_helpers.py"), "{files}");
    let git = Repository::open(root)?;
    for neighbor in
        ["stopslop.db.proposal.1notes.tmp", "stopslop.spec.tmp.rs", "stopslop.lock.tmp.txt"]
    {
        assert!(!git.status_should_ignore(&Path::new("stopslop").join(neighbor))?, "{neighbor}");
    }
    for name in [
        "stopslop.db",
        "stopslop.db-wal",
        "stopslop.db-shm",
        "stopslop.db-journal",
        "stopslop.db.apply",
        "stopslop.db.proposal.2.tmp",
        "stopslop.db.proposal.151.tmp",
        "stopslop.spec.tmp",
        "stopslop.lock.tmp",
    ] {
        assert!(git.status_should_ignore(&Path::new("stopslop").join(name))?, "{name}");
    }
    Ok(())
}

#[test]
fn init_writes_project_rules_even_with_private_excludes() -> Result<()> {
    let project = repository("private-exclude")?;
    let root = project.path();
    fs::create_dir_all(root.join(".git/info"))?;
    fs::write(root.join(".git/info/exclude"), "/stopslop/\n")?;
    run(root, &["init"])?;
    assert_eq!(fs::read(root.join(".gitignore"))?, b"/stopslop/\n");
    let rules = b"/stopslop/\r\ndist/\r\n";
    fs::write(root.join(".gitignore"), rules)?;
    run(root, &["init"])?;
    assert_eq!(fs::read(root.join(".gitignore"))?, rules);
    Ok(())
}

#[test]
fn workflow_output_stops_when_the_reader_leaves() -> Result<()> {
    let directory = repository("workflow-pipe")?;
    let root = directory.path();
    run(root, &["init"])?;
    run(root, &["seed"])?;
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
    assert!(!root.join("stopslop").exists());
    run(root, &["init"])?;
    refused(&sub, &check, "stopslop seed")?;
    run(root, &["seed"])?;
    run(root, &["workflow", "start", "start_existing", "--mode", "plan"])?;
    refused(&sub, &check, "stopslop workflow start start_existing")?;
    run(root, &["workflow", "start", "start_new"])?;
    run(root, &["workflow", "start", "refactor"])?;
    let db = root.join("stopslop/stopslop.db");
    let before = fs::read(&db)?;
    refused(&sub, &check, "stopslop workflow status 2")?;
    refused(&sub, &["--json", "overview"], "missing_spec")?;
    assert!(fs::read(&db)? == before);
    assert!(!root.join("stopslop/stopslop.spec").exists());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        fs::write(root.join(spec::Spec::FILE), "// parent\n")?;
        let storage = sub.join("stopslop");
        symlink("missing", &storage)?;
        refused(&sub, &["lock"], "symlink")?;
        fs::remove_file(&storage)?;
        fs::create_dir(&storage)?;
        let marker = sub.join(spec::Spec::FILE);
        symlink("missing", &marker)?;
        refused(&sub, &["lock"], "stopslop.spec")?;
        let logs = store::logs::list(root, None)?;
        assert!(logs.iter().all(|entry| entry.operation != "lock"));
        refused(&sub, &["seed"], "stopslop init")?;
        assert!(fs::read(&db)? == before);

        fs::remove_file(marker)?;
        run(&sub, &["lock"])?;
        let updated = store::logs::list(root, None)?;
        assert_eq!(updated.len(), logs.len() + 1);
        assert_eq!(updated[0].operation, "lock");
    }
    Ok(())
}

#[test]
fn missing_setup_definitions_do_not_hide_a_frozen_run() -> Result<()> {
    let directory = repository("setup-restore")?;
    let root = directory.path();
    run(root, &["init"])?;
    run(root, &["seed"])?;
    let mut project = workflow::Project::open(root)?;
    project.delete("workflow", "start_existing")?;
    refused(root, &["check"], "overwrites bundled skills and tasks")?;
    project.start("start_new", "Create spec".into(), "full".into())?;
    project.delete("workflow", "start_new")?;
    refused(root, &["check"], "stopslop workflow status 1")?;
    assert!(project.catalog()?.workflows.iter().all(|w| !w.id.starts_with("start_")));
    Ok(())
}
