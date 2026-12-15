//! Every rule's `example.txt`: a small repository, and last, in `findings`, what the rule says of it.

use std::{
    fs::{self, Permissions},
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
};

use anyhow::{Context as _, Result, ensure};
use git2::Repository;
use repo::{Lock, Repo};

#[test]
fn examples_are_found_wrong() -> Result<()> {
    let cache = repo::cache()?;
    let mut wrong = Vec::new();
    for rule in rules(Path::new("modules/rules"))? {
        let (place, expected) = apart(&rule).with_context(|| rule.clone())?;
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
        let found = found.collect::<String>();
        if found != expected {
            wrong.push(format!("{rule}/example.txt\n--- expected\n{expected}--- found\n{found}"));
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

/// The example of `rule` as a Git repository of its own, in which nothing is tracked yet; and what
/// is to be found in it.
fn apart(rule: &str) -> Result<(PathBuf, String)> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join("examples").join(rule);
    if place.exists() {
        fs::remove_dir_all(&place)?;
    }
    let example = fs::read_to_string(root().join(rule).join("example.txt"))?;
    let mut files = bundle::files(&example);
    let (last, expected) = files.pop().context("it is empty")?;
    ensure!(last == "findings", "it does not end with its findings");
    for (path, text) in files {
        let full = place.join(path);
        fs::create_dir_all(full.parent().context("it has no directory")?)?;
        let text = if path == "arch.spec" { named(&text)? } else { text };
        fs::write(&full, &text)?;
        // A program of its own stands for the one that is installed.
        if text.starts_with("#!") {
            fs::set_permissions(&full, Permissions::from_mode(0o755))?;
        }
    }
    Repository::init(&place)?;
    Ok((place, expected))
}

/// `spec`, where languages and rules are called by their names alone, with where each is.
fn named(spec: &str) -> Result<String> {
    let root = root().canonicalize()?;
    let root = root.display();
    let line = |line: &str| match line.split('"').collect::<Vec<_>>().as_slice() {
        ["language ", name, _] => format!("language \"{root}/modules/languages/{name}.toml\""),
        ["rule ", name, rest @ ..] => {
            let rest = rest.join("\"");
            format!("rule \"{name}\" \"{root}/target/wasm32-wasip2/release/{name}.wasm\"{rest}")
        }
        _ => line.to_owned(),
    };
    Ok(spec.lines().map(line).collect::<Vec<_>>().join("\n") + "\n")
}
