//! One integration executable. Each test owns its Git directory and any child processes.
#[path = "run/annotations.rs"]
mod annotations;
#[path = "run/background.rs"]
mod background;
#[path = "run/check.rs"]
mod check;
#[path = "run/docs.rs"]
mod docs;
#[path = "run/http.rs"]
mod http;
#[path = "run/previews.rs"]
mod previews;
#[path = "run/search.rs"]
mod search;
#[path = "run/seed.rs"]
mod seed;
#[path = "run/setup.rs"]
mod setup;
#[path = "run/workflow.rs"]
mod workflow;

use anyhow::Result;
use tempfile::TempDir;

const STOPSLOP: &str = env!("CARGO_BIN_EXE_stopslop");

fn repository(name: &str) -> Result<TempDir> {
    let root = TempDir::with_prefix_in(name, env!("CARGO_TARGET_TMPDIR"))?;
    git2::Repository::init(root.path())?;
    Ok(root)
}

#[test]
fn identical_fixture_names_are_isolated() -> Result<()> {
    let first = repository("same")?;
    let second = repository("same")?;
    let path = first.path().to_owned();
    assert_ne!(path, second.path());
    drop(first);
    assert!(!path.exists());
    assert!(second.path().join(".git").exists());
    Ok(())
}
