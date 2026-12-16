//! The program, run on a repository of its own.

use std::{
    fs::{create_dir_all, remove_dir_all, write},
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context as _, Result, ensure};
use git2::Repository;
use repo::{Lock, Repo};

const BANK: &str = "def save(amount):
    \"\"\"Keeps what is left for later.\"\"\"
    return amount


class Bank:
    def pay(self):
        return save(1)
";

/// A repository with one file.
fn made(name: &str) -> Result<PathBuf> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(place.join("arch"))?;
    Repository::init(&place)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let spec = format!("language \"{}/domain/parsing/languages/python.toml\"\n", root.display());
    write(place.join("arch/arch.spec"), spec)?;
    write(place.join("bank.py"), BANK)?;
    let repo = Repo::open(&place, &repo::cache()?)?;
    repo.kept.lock(&repo.current(&Lock::default())?)?;
    Ok(place)
}

fn ask(place: &Path, words: &[&str]) -> Result<String> {
    let output =
        Command::new(env!("CARGO_BIN_EXE_search")).arg("-C").arg(place).args(words).output()?;
    ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Ok(String::from_utf8(output.stdout)?)
}

#[test]
fn answers_what_is_asked() -> Result<()> {
    let place = made("asked")?;
    let save = "bank.py:1  pub function save(amount)\n";
    assert_eq!(ask(&place, &["find", "save"])?, save);
    assert!(ask(&place, &["about", "what is kept for later"])?.starts_with(save));
    assert_eq!(ask(&place, &["outline", "bank.py"])?.lines().count(), 3);
    ask(&place, &["note", "save", "rounds", "down", "--by", "ada"])?;
    let shown = ask(&place, &["show", "save"])?;
    for line in
        ["  note ada on save: rounds down", "  used by method pay bank.py:8", "    return amount"]
    {
        assert!(shown.lines().any(|it| it == line), "no `{line}` in\n{shown}");
    }
    // What changed is seen, and what was noted stays.
    write(place.join("bank.py"), format!("import os\n\n\n{BANK}"))?;
    let shown = ask(&place, &["show", "save"])?;
    assert!(shown.starts_with("bank.py:4") && shown.contains("rounds down"), "{shown}");
    let json: serde_json::Value = serde_json::from_str(&ask(&place, &["--json", "find", "pay"])?)?;
    assert_eq!(json[0]["at"].as_str().context("no place")?, "bank.py:10");
    Ok(())
}
