use std::io::{Seek, Write};
use std::path::Path;

use anyhow::{Context, Result, ensure};

use super::command::{
    AUTHOR, DIFF, EMAIL, END_OPTIONS, FOR_EACH_REF, Git, INDEX_FILE, LS_FILES, NO_EXT_DIFF, NUL,
    QUIET, check, git,
};

const WRITE_TREE: &str = "write-tree";
pub(super) const BASELINE: &str = "baseline";
const RUNS: &str = "refs/stopslop/runs/";
const UPDATE_REFS: [&str; 2] = ["update-ref", "--no-deref"];

pub(super) fn advance(dir: &Path, prior: &str, next: &str) -> Result<()> {
    git(dir).args(UPDATE_REFS).args(["HEAD", next, prior]).run()?;
    Ok(())
}

pub(super) fn ensure_retained(dir: &Path, expected: &str) -> Result<()> {
    let refs = git(dir).args([FOR_EACH_REF, "--count=1", "--contains", expected, RUNS]).run()?;
    ensure!(!refs.is_empty(), "snapshot is no longer retained");
    Ok(())
}

pub(super) fn cleanup(root: &Path, run: &str) -> Result<()> {
    let prefix = format!("{}/", namespace(run)?);
    let refs =
        git(root).args([FOR_EACH_REF, "--format=%(refname) %(objectname)", &prefix]).line()?;
    if refs.is_empty() {
        return Ok(());
    }
    let mut input = tempfile::tempfile()?;
    for entry in refs.lines() {
        ensure!(entry.starts_with(&prefix), "unexpected snapshot ref");
        writeln!(input, "delete {entry}")?;
    }
    input.rewind()?;
    git(root).args(UPDATE_REFS).arg("--stdin").stdin(input).run()?;
    Ok(())
}

fn reference_for(run: &str, label: &str) -> Result<String> {
    let reference = format!("{}/{label}", namespace(run)?);
    ensure!(
        !reference.contains('\0') && git2::Reference::is_valid_name(&reference),
        "invalid snapshot label"
    );
    Ok(reference)
}

// Publish the proposed trees together, without moving a checkout during verification.
pub(super) fn retain(
    root: &Path,
    dir: &Path,
    run: &str,
    label: &str,
    parent: Option<&str>,
) -> Result<(String, Trees)> {
    let reference = reference_for(run, label)?;
    let files = Trees::read(dir)?;
    let repo = git2::Repository::open(root)?;
    let parent = parent.map(|id| lookup(&repo, id)).transpose()?;
    let author = git2::Signature::now(AUTHOR, EMAIL)?;
    let commit = |id: &str, message: &str| {
        let oid = git2::Oid::from_str_ext(id, repo.object_format())?;
        let tree = repo.find_tree(oid)?;
        repo.commit(None, &author, &author, message, &tree, parent.as_ref().as_slice())
    };
    let id = commit(&files.visible, &reference)?.to_string();
    let mut input = tempfile::tempfile()?;
    writeln!(input, "create {reference} {id}")?;
    if files.staged != files.visible && staged_changes(dir)? {
        let backup = reference_for(run, &format!("staged/{label}"))?;
        let staged = commit(&files.staged, &backup)?;
        writeln!(input, "create {backup} {staged}")?;
    }
    if let Some(old) = parent {
        writeln!(input, "verify HEAD {}", old.id())?;
    }
    input.rewind()?;
    git(dir)
        .args(UPDATE_REFS)
        .arg("--stdin")
        .stdin(input)
        .run()
        .with_context(|| format!("creating snapshot {reference}"))?;
    Ok((id, files))
}

pub(super) fn validate(root: &Path, id: &str) -> Result<()> {
    lookup(&git2::Repository::open(root)?, id).map(drop)
}

pub(super) fn lookup<'a>(git: &'a git2::Repository, id: &str) -> Result<git2::Commit<'a>> {
    let oid = git2::Oid::from_str_ext(id, git.object_format())?;
    ensure!(oid.to_string() == id, "expected a full Git commit ID");
    Ok(git.find_commit(oid)?)
}

fn namespace(run: &str) -> Result<String> {
    ensure!(
        !run.is_empty()
            && !run.starts_with('.')
            && !run.ends_with('.')
            && !run.contains("..")
            && Path::new(run).extension().is_none_or(|ext| ext != "lock")
            && run.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)),
        "invalid snapshot run name"
    );
    Ok(format!("{RUNS}{run}"))
}

fn staged_changes(dir: &Path) -> Result<bool> {
    let output = git(dir).args([DIFF, "--cached", QUIET, NO_EXT_DIFF]).output()?;
    if output.status.code() == Some(1) {
        return Ok(true);
    }
    check(&output)?;
    Ok(false)
}

// Start with tracked paths from the actual index (including staged ignored files),
// but no cached stat data. Re-read their contents and add visible untracked paths.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Trees {
    staged: String,
    pub(super) visible: String,
}

impl Trees {
    pub(super) fn read(dir: &Path) -> Result<Self> {
        let scratch = tempfile::tempdir()?;
        Self::collect(dir, &scratch.path().join("index"))
    }
    pub(super) fn collect(dir: &Path, index: &Path) -> Result<Self> {
        ensure!(
            git(dir).args([LS_FILES, "-u", NUL]).run()?.is_empty(),
            "stage conflict resolutions before snapshotting"
        );
        let mut entries = tempfile::tempfile()?;
        git(dir).args([LS_FILES, "--stage", NUL]).stdout(entries.try_clone()?).run()?;
        entries.rewind()?;

        let temporary = || {
            let mut cmd = git(dir);
            cmd.env(INDEX_FILE, index);
            cmd
        };
        temporary().args(["update-index", NUL, "--index-info"]).stdin(entries).run()?;
        let staged = temporary().arg(WRITE_TREE).line()?;
        temporary().args(["add", "-A", END_OPTIONS, "."]).run()?;
        let visible = temporary().arg(WRITE_TREE).line()?;
        Ok(Self { staged, visible })
    }
}
