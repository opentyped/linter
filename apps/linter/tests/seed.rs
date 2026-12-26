//! Repository seeding through the public CLI, without an architecture spec.
use anyhow::{Result, ensure};
use git2::Repository;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn repository(name: &str) -> Result<PathBuf> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if root.exists() {
        fs::remove_dir_all(&root)?;
    }
    Repository::init(&root)?;
    Ok(root)
}

fn run(directory: &Path, args: &[&str]) -> Result<String> {
    let output =
        Command::new(env!("CARGO_BIN_EXE_linter")).current_dir(directory).args(args).output()?;
    ensure!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    Ok(String::from_utf8(output.stdout)?)
}

#[test]
fn seed_installs_portable_defaults_once() -> Result<()> {
    let root = repository("portable-defaults")?;
    fs::write(root.join("goal.md"), "private project notes")?;
    let sub = root.join("src");
    fs::create_dir_all(&sub)?;
    let first: Value = serde_json::from_str(&run(&sub, &["--json", "seed"])?)?;
    assert_eq!(
        first["added_templates"],
        json!(["note", "goal", "objective", "requirements", "concepts", "process"])
    );
    let second: Value = serde_json::from_str(&run(&root, &["--json", "seed"])?)?;
    assert_eq!(second["added_templates"], json!([]));
    let list: Value = serde_json::from_str(&run(&root, &["--json", "docs", "read"])?)?;
    assert_eq!(list["documents"], json!([]));
    assert!(root.join("arch/arch.db").exists());
    assert!(!root.join("arch/arch.spec").exists());
    Ok(())
}

#[test]
fn an_empty_git_repository_can_seed_and_list_workflows() -> Result<()> {
    let root = repository("seed-empty")?;
    run(&root, &["seed"])?;
    let workflows = run(&root, &["workflow", "list"])?;
    assert!(workflows.split_whitespace().any(|word| word == "design"), "{workflows}");
    assert!(!root.join("arch/arch.spec").exists());
    Ok(())
}
