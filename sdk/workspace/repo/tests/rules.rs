//! Every rule's `example/`: a small repository, and in `findings` what the rule says of it.

use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};

use anyhow::{Context as _, Result};
use git2::Repository;
use repo::{Lock, Repo};

#[test]
fn examples_are_found_wrong() -> Result<()> {
    let cache = repo::cache()?;
    let mut wrong = Vec::new();
    for rule in rules(Path::new("modules/rules"))? {
        let place = apart(&rule).with_context(|| rule.clone())?;
        let repo = Repo::open(&place, &cache)?;
        let found = repo
            .check(&repo.current(&Lock::default())?)
            .with_context(|| rule.clone())?
            .findings
            .findings;
        let found = found.iter().map(|one| {
            let line = one.line.map(|line| format!(":{line}")).unwrap_or_default();
            format!("{}{line}: {}\n", one.path, one.message)
        });
        let expected = fs::read_to_string(place.join("findings"))?;
        let found = found.collect::<String>();
        if found != expected {
            wrong.push(format!("{rule}/example\n--- expected\n{expected}--- found\n{found}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// Every rule in `directory` or below it, by its path from the root: what has a manifest.
fn rules(directory: &Path) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(root().join(directory))? {
        let path = directory.join(entry?.file_name());
        if root().join(&path).join("Cargo.toml").is_file() {
            found.push(path.display().to_string());
        } else {
            found.extend(rules(&path)?);
        }
    }
    Ok(found)
}

/// The example of `rule` as a Git repository of its own, in which nothing is tracked yet.
fn apart(rule: &str) -> Result<PathBuf> {
    let top = Path::new(env!("CARGO_TARGET_TMPDIR")).join("examples");
    let place = top.join(rule).join("example");
    if place.exists() {
        fs::remove_dir_all(&place)?;
    }
    copy(&root().join(rule).join("example"), &place)?;
    // What its spec names by a path from where it was.
    for name in ["modules/languages", "target"] {
        if !top.join(name).exists() {
            symlink(root().canonicalize()?.join(name), top.join(name))?;
        }
    }
    Repository::init(&place)?;
    Ok(place)
}

fn copy(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let to = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &to)?;
        } else {
            fs::copy(entry.path(), &to)?;
        }
    }
    Ok(())
}
