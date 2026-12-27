//! Repository seeding through the public CLI, without an architecture spec.
use anyhow::{Context as _, Result, ensure};
use git2::Repository;
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};
use workflow::Definition;

use super::repository;

fn run(directory: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new(super::LINTER).current_dir(directory).args(args).output()?;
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
        json!(["note", "goal", "objective", "requirements", "concepts", "process"])
    );
    let second: Value = serde_json::from_str(&run(root, &["--json", "seed"])?)?;
    assert_eq!(second["added_templates"], json!([]));
    let list: Value = serde_json::from_str(&run(root, &["--json", "docs", "read"])?)?;
    assert_eq!(list["documents"], json!([]));
    assert!(root.join("arch/arch.db").exists());
    assert!(!root.join("arch/arch.spec").exists());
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
    assert!(!root.join("arch/arch.spec").exists());
    Ok(())
}

fn refused(root: &Path, args: &[&str], hint: &str) -> Result<()> {
    let output = Command::new(super::LINTER).current_dir(root).args(args).output()?;
    let message = String::from_utf8(output.stderr)?;
    ensure!(!output.status.success() && message.contains(hint), "{args:?}: {message}");
    Ok(())
}

#[test]
fn setup_requires_init_then_seed_before_the_interview() -> Result<()> {
    let directory = repository("setup-phases")?;
    let root = directory.path();
    fs::write(root.join(".gitignore"), "keep-me")?;
    refused(root, &["seed"], "linter init")?;
    let start = ["workflow", "start", "start_new"];
    refused(root, &start, "linter init")?;
    assert!(!root.join("arch").exists());
    run(root, &["init"])?;
    run(root, &["init"])?;
    assert!(root.join("arch/arch.db").is_file());
    assert_eq!(fs::read_to_string(root.join(".gitignore"))?, "keep-me\n/arch/\n");
    let repo = Repository::open(root)?;
    for file in ["arch/arch.db", "arch/arch.spec", "arch/future"] {
        assert!(repo.status_should_ignore(Path::new(file))?);
    }
    refused(root, &start, "linter seed")?;
    refused(root, &["docs", "templates"], "linter seed")?;
    run(root, &["seed"])?;
    let interview = run(root, &start)?;
    assert!(interview.contains("design/interview"));
    run(root, &["init"])?;
    run(root, &["seed"])?;
    assert_eq!(run(root, &["workflow", "status"])?, interview);
    assert!(!root.join("arch/arch.spec").exists());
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
        let output = Command::new(super::LINTER)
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
    let output = Command::new(super::LINTER)
        .args(["--json", "workflow", "mark", "99", "1", "private-input"])
        .output()?;
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let error: Value = serde_json::from_slice(&output.stderr)?;
    assert_eq!(error["kind"], "invalid_argument");
    assert!(!error.to_string().contains("private-input"));
    assert!(error["message"].as_str().is_some_and(|s| s.contains("STATUS")));
    let help = Command::new(super::LINTER).args(["--json", "--help"]).output()?;
    assert!(help.status.success() && help.stderr.is_empty());
    assert!(String::from_utf8(help.stdout)?.contains("Usage:"));
    Ok(())
}
