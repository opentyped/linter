//! Run the same boundary change on every language's existing wallet program.

use std::{fs, path::Path};

use anyhow::{Context as _, Result, ensure};
use arch::{Arch, Checks, Linter};
use download::Cache;
use host::Trust;
use spec::DigestMap;

fn copy(source: &Path, target: &Path) -> Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let to = target.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &to)?;
        } else {
            fs::copy(entry.path(), to)?;
        }
    }
    Ok(())
}

#[test]
fn every_language_enforces_the_wallet_boundary() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").canonicalize()?;
    let cache = Cache::locate()?;
    let programs = root.join("domain/indexing/crates/graph/tests/programs");
    for entry in fs::read_dir(root.join("domain/parsing/languages"))? {
        let definition = entry?.path();
        let name = definition.file_stem().and_then(|s| s.to_str()).context("language name")?;
        let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join("boundaries").join(name);
        if place.exists() {
            fs::remove_dir_all(&place)?;
        }
        copy(&programs.join(name), &place)?;
        git2::Repository::init(&place)?;
        fs::create_dir(place.join(".stopslop"))?;
        let prefix = if place.join("src/models").is_dir() { "src/" } else { "" };
        let module = root.join("target/wasm32-wasip2/release/uses.wasm");
        for allowed in [true, false, true] {
            let dependency = if allowed { r#""db""# } else { "" };
            let spec = format!(
                r#"language "{}"
rule "uses" "{}"
layer "db" "{prefix}db" {{ uses }}
layer "models" "{prefix}models" {{ uses {dependency} }}
"#,
                definition.display(),
                module.display()
            );
            fs::write(place.join(".stopslop/stopslop.spec"), spec)?;
            let arch = Arch::open(&place, &cache)?;
            arch.save(&arch.pin(&DigestMap::default())?)?;
            let report = Linter::locked(&arch)?.lint(Trust::Programs)?;
            let findings = &report.findings;
            ensure!(findings.is_empty() == allowed, "{name} allowed={allowed}: {findings:?}");
            for finding in findings {
                ensure!(
                    finding.rule == "uses"
                        && finding.path.starts_with(&format!("{prefix}models/"))
                        && finding.line.is_some(),
                    "{name}: {finding:?}"
                );
            }
        }
    }
    Ok(())
}

fn checkout(repo: &git2::Repository, worker: &Path) -> Result<()> {
    let mut index = repo.index()?;
    index.add_all(["*"], git2::IndexAddOption::DEFAULT, None)?;
    index.write()?;
    let tree = repo.find_tree(index.write_tree()?)?;
    let author = git2::Signature::now("Wallet", "wallet@example.org")?;
    repo.commit(Some("HEAD"), &author, &author, "wallet", &tree, &[])?;
    repo.worktree("assignment", worker, None)?;
    Ok(())
}

#[test]
fn nested_worktree_checks_the_wallet_with_ignored_builds() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let owner = temp.path().canonicalize()?;
    let repo = git2::Repository::init(&owner)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let build = "target/wasm32-wasip2/release";
    let rule = format!("{build}/uses.wasm");
    let language = "domain/parsing/languages/rust.toml";
    let cache = Cache::locate()?;
    copy(&root.join("domain/indexing/crates/graph/tests/programs/rust"), &owner)?;
    fs::create_dir_all(owner.join("domain/parsing/languages"))?;
    fs::copy(root.join(language), owner.join(language))?;
    fs::write(owner.join(".gitignore"), "/target/\n")?;
    fs::create_dir(owner.join(".stopslop"))?;
    let spec = format!(
        r#"language "{language}"
rule "uses" "{rule}"
layer "db" "src/db" {{ uses }}
layer "models" "src/models" {{ uses }}
"#
    );
    fs::write(owner.join(".stopslop/stopslop.spec"), spec)?;
    let project = Arch::open(&owner, &cache)?;
    project.save(&project.pin(&DigestMap::default())?)?;
    let trees = owner.join(store::local::LOCAL).join("worktrees");
    fs::create_dir_all(&trees)?;
    let worker = trees.join("1");
    checkout(&repo, &worker)?;
    fs::create_dir_all(owner.join(build))?;
    for path in [&rule, &format!("{build}/cargo.wasm")] {
        fs::copy(root.join(path), owner.join(path))?;
    }

    let arch = Arch::open(&worker, &cache)?;
    let checks = Checks::default();
    let report = checks.run(&arch, true)?;
    assert!(report.findings.iter().any(|f| f.rule == "uses" && f.path.starts_with("src/models/")));
    assert!(!worker.join("target").try_exists()?);

    // The report cannot outlive permission to use the owner's rule.
    let mut index = repo.index()?;
    index.add_path(Path::new(&rule))?;
    index.write()?;
    let error = checks.run(&arch, true).err().context("reused a tracked rule")?;
    assert_eq!(error::Error::from(error).kind, error::Kind::NotFound);
    Ok(())
}
