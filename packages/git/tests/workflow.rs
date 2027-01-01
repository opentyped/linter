//! Exercise full runs in disposable repositories, including interrupted workflows.

mod review;

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use snapshots::{Changes, Conflict, Repository};

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(["-c", "user.name=Test", "-c", "user.email=test@localhost"])
        .args(args)
        .output()?;
    ensure!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    Ok(String::from_utf8(output.stdout)?.trim_end().to_owned())
}

fn init(root: &Path) -> Result<Repository> {
    fs::create_dir(root)?;
    git(root, &["init", "-q", "-b", "main"])?;
    Repository::open(root)
}

fn check_review(changes: Changes<'_>) -> Result<()> {
    let display = changes.diff(50)?;
    assert!(display.truncated);
    assert_eq!(display.text.len(), 50);
    let status = changes.name_status(512)?;
    assert!(!status.truncated);
    if cfg!(unix) {
        assert_eq!(status.text, "A\tnew\nM\traw\nM\ttool\nM\ttracked.cache\n");
        assert_eq!(changes.changed()?, ["new", "raw", "tool", "tracked.cache"]);
    } else {
        assert_eq!(status.text, "A\tnew\nM\traw\nM\ttracked.cache\n");
        assert_eq!(changes.changed()?, ["new", "raw", "tracked.cache"]);
    }
    let patch = changes.patch()?;
    assert!(String::from_utf8_lossy(&patch).contains("GIT binary patch"));
    let mut streamed = Vec::new();
    changes.stream(false, |input| Ok(input.read_to_end(&mut streamed)?))?;
    assert_eq!(streamed, patch);
    Ok(())
}

#[test]
fn unborn_index_survives_review_and_binary_application() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().join("original");
    let worker = temp.path().join("work trees/one");
    let repo = init(&root)?;
    fs::write(root.join(".gitattributes"), "new working-tree-encoding=ISO-8859-1\n")?;
    fs::write(root.join(".gitignore"), "*.cache\n")?;
    fs::write(root.join("tracked.cache"), "staged\n")?;
    fs::write(root.join("hidden.cache"), "ignored")?;
    #[cfg(unix)]
    {
        fs::write(root.join("tool"), [0, 255, 128, 0])?;
        git(&root, &["add", "tool"])?;
    }
    git(&root, &["add", "-f", "tracked.cache"])?;
    fs::write(root.join("tracked.cache"), "unstaged\n")?;
    fs::write(root.join("raw"), [0, 1, 2])?;
    let before = fs::read(root.join(".git/index"))?;
    let base = repo.baseline("1")?;
    let other = repo.baseline("10")?;
    assert_eq!(
        git(&root, &["show", "refs/stopslop/runs/1/staged/baseline:tracked.cache"])?,
        "staged"
    );
    let other_refs = git(
        &root,
        &["for-each-ref", "--format=%(refname) %(objectname)", "refs/stopslop/runs/10/"],
    )?;
    assert!(other_refs.contains(&other));
    repo.worktree(&worker).allocate(&base)?;
    assert!(!worker.join("hidden.cache").exists());
    assert_eq!(fs::read_to_string(worker.join("tracked.cache"))?, "unstaged\n");
    fs::write(worker.join("tracked.cache"), "accepted\n")?;
    fs::write(worker.join("raw"), [0, 128, 255])?;
    fs::write(worker.join("new"), b"caf\xe9\n")?;
    #[cfg(unix)]
    {
        // Git creates executables with the same umask as a new directory.
        let mode = fs::metadata(&root)?.permissions().mode() & 0o777;
        assert_eq!(fs::metadata(worker.join("tool"))?.permissions().mode() & 0o111, 0);
        fs::set_permissions(worker.join("tool"), fs::Permissions::from_mode(mode))?;
    }
    let result = repo.worktree(&worker).capture("1", "task/1")?;
    repo.worktree(&worker).release(&result)?;
    assert_eq!(repo.file(&result, "new")?, "café\n".as_bytes());
    #[cfg(unix)]
    assert_eq!(repo.file(&base, "tool")?, repo.file(&result, "tool")?);
    let changes = repo.changes(&base, &result)?;
    check_review(changes)?;
    changes.apply()?;
    check_checkout(&root, &before)?;
    repo.cleanup("1")?;
    repo.cleanup("1")?;
    assert_eq!(git(&root, &["for-each-ref", "--format=%(refname) %(objectname)"])?, other_refs);
    Ok(())
}

fn check_checkout(root: &Path, before: &[u8]) -> Result<()> {
    assert_eq!(fs::read(root.join(".git/index"))?, before);
    assert_eq!(fs::read(root.join("raw"))?, [0, 128, 255]);
    assert_eq!(fs::read_to_string(root.join("tracked.cache"))?, "accepted\n");
    assert_eq!(fs::read(root.join("new"))?, b"caf\xe9\n");
    #[cfg(unix)]
    {
        assert_eq!(fs::read(root.join("tool"))?, [0, 255, 128, 0]);
        let executable = fs::metadata(root)?.permissions().mode() & 0o777;
        assert_eq!(fs::metadata(root.join("tool"))?.permissions().mode() & 0o777, executable);
    }
    assert_eq!(git(root, &["show", ":tracked.cache"])?, "staged");
    assert_eq!(git(root, &["branch", "--list"])?, "");
    Ok(())
}

#[test]
fn coordinator_resolves_siblings_before_atomic_application() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().join("original");
    let repo = init(&root)?;
    fs::write(root.join(".gitignore"), "*.cache\n")?;
    fs::write(root.join("document"), "original\n")?;
    fs::write(root.join("obsolete"), "old\n")?;
    git(&root, &["add", "."])?;
    git(&root, &["commit", "-qm", "initial"])?;
    let head = git(&root, &["rev-parse", "HEAD"])?;
    fs::write(root.join("document"), "staged\n")?;
    git(&root, &["add", "document"])?;
    fs::write(root.join("document"), "draft\n")?;
    let base = repo.baseline("review")?;
    let accepted = combine(&repo, temp.path(), &base)?;
    fs::write(root.join("document"), "concurrent edit\n")?;
    fs::write(root.join("unrelated"), "keep\n")?;
    git(&root, &["add", "unrelated"])?;
    let before = fs::read(root.join(".git/index"))?;
    let changes = repo.changes(&base, &accepted)?;
    assert_eq!(changes.changed()?, ["another", "document", "obsolete", "review.cache"]);
    let assert_conflict = || -> Result<()> {
        let conflict = changes.apply().unwrap_err().downcast::<Conflict>()?;
        assert_eq!(conflict.base, base);
        assert_eq!(conflict.result, accepted);
        assert_eq!(fs::read(root.join(".git/index"))?, before);
        assert!(!root.join("another").exists());
        assert!(!root.join("review.cache").exists());
        assert_eq!(fs::read(root.join("obsolete"))?, b"old\n");
        assert_eq!(fs::read(root.join("unrelated"))?, b"keep\n");
        Ok(())
    };
    assert_conflict()?;
    assert_eq!(fs::read_to_string(root.join("document"))?, "concurrent edit\n");
    fs::write(root.join("document"), "draft\n")?;
    fs::rename(root.join("document"), root.join("legacy"))?;
    assert_conflict()?;
    assert!(!root.join("document").exists());
    assert_eq!(fs::read(root.join("legacy"))?, b"draft\n");
    fs::rename(root.join("legacy"), root.join("document"))?;
    changes.apply()?;
    assert_eq!(fs::read(root.join(".git/index"))?, before);
    assert_eq!(git(&root, &["rev-parse", "HEAD"])?, head);
    assert_eq!(fs::read_to_string(root.join("document"))?, "resolved\n");
    assert_eq!(fs::read_to_string(root.join("another"))?, "first only\n");
    assert_eq!(fs::read_to_string(root.join("unrelated"))?, "keep\n");
    assert!(!root.join("obsolete").exists());
    Ok(())
}

fn combine(repo: &Repository, temp: &Path, base: &str) -> Result<String> {
    let left = temp.join("left");
    let right = temp.join("right");
    let merge = temp.join("coordinator");
    for dir in [&left, &right, &merge] {
        repo.worktree(dir).allocate(base)?;
    }
    fs::write(left.join("document"), "first\n")?;
    fs::write(left.join("another"), "first only\n")?;
    fs::write(left.join("review.cache"), "tracked")?;
    git(&left, &["add", "-f", "review.cache"])?;
    let first = repo.worktree(&left).capture("review", "first")?;
    fs::write(right.join("document"), "second\n")?;
    fs::remove_file(right.join("obsolete"))?;
    let second = repo.worktree(&right).capture("review", "second")?;
    let accepted = resolve_siblings(repo, &merge, base, &first, &second)?;
    for (dir, id) in [(&merge, &accepted), (&left, &first), (&right, &second)] {
        repo.worktree(dir).release(id)?;
    }
    Ok(accepted)
}

fn resolve_siblings(
    repo: &Repository,
    merge: &Path,
    base: &str,
    first: &str,
    second: &str,
) -> Result<String> {
    let coordinator = repo.worktree(merge);
    let output = merge.join("review.cache");
    fs::write(&output, "local")?;
    let reason = coordinator.integrate(base, first).err().context("overwrote ignored work")?;
    assert!(reason.to_string().contains("review.cache"));
    assert_eq!(fs::read(&output)?, b"local");
    coordinator.verify(base)?;
    fs::remove_file(output)?;
    assert!(coordinator.integrate(base, first)?.is_empty());
    coordinator.capture("review", "intermediate")?;
    assert_eq!(coordinator.integrate(base, second)?, ["document"]);
    assert_eq!(coordinator.conflicts()?, ["document"]);
    assert!(fs::read_to_string(merge.join("document"))?.contains("<<<<<<<"));
    let reason = coordinator.capture("review", "accepted").err().context("captured a conflict")?;
    assert!(reason.to_string().contains("stage conflict resolutions"));
    fs::write(merge.join("document"), "resolved\n")?;
    git(merge, &["add", "document"])?;
    coordinator.capture("review", "accepted")
}

fn protect_foreign(repo: &Repository, foreign: &Path, base: &str) -> Result<()> {
    git(repo.root(), &["worktree", "add", "--detach", "../foreign", base])?;
    let unowned = repo.worktree(foreign);
    unowned.allocate(base).err().context("claimed an existing checkout")?;
    unowned.check_ignored(|_| true).err().context("inspected another checkout")?;
    unowned.release(base).err().context("released another checkout")?;
    unowned.capture("run", "foreign").err().context("captured another checkout")?;
    assert_eq!(fs::read_to_string(foreign.join("file"))?, "initial");
    git(repo.root(), &["worktree", "lock", "../foreign"])?;
    let saved = foreign.with_file_name("saved");
    fs::rename(foreign, &saved)?;
    unowned.allocate(base).err().context("replaced a locked worktree")?;
    assert!(!foreign.try_exists()?);
    fs::rename(saved, foreign)?;
    Ok(())
}

#[test]
fn resumed_run_protects_foreign_checkouts_and_intermediate_edits() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().join("original");
    let worker = temp.path().join("worker");
    let foreign = temp.path().join("foreign");
    let repo = init(&root)?;
    fs::write(root.join(".gitignore"), "*.cache\n")?;
    fs::write(root.join("file"), "initial")?;
    let base = repo.baseline("run")?;
    protect_foreign(&repo, &foreign, &base)?;
    repo.worktree(&worker).allocate(&base)?;
    let resumed = Repository::open(&root)?;
    let checkout = resumed.worktree(&worker);
    checkout.check_owner()?;
    checkout.verify(&base)?;
    fs::write(worker.join("file"), "index only")?;
    git(&worker, &["add", "file"])?;
    fs::write(worker.join("file"), "working copy")?;
    checkout.release(&base).unwrap_err();
    let result = checkout.capture("run", "done")?;
    assert_eq!(git(&root, &["show", "refs/stopslop/runs/run/staged/done:file"])?, "index only");
    assert_eq!(git(&root, &["show", &format!("{result}:file")])?, "working copy");
    assert_eq!(resumed.files(&result)?, [".gitignore", "file"]);
    assert_eq!(resumed.file(&result, "file")?, b"working copy");
    checkout.release(&base).unwrap_err();
    checkout.capture("run", "done").unwrap_err();
    checkout.verify(&result)?;
    fs::write(worker.join("untracked"), "important")?;
    checkout.release(&result).unwrap_err();
    fs::rename(worker.join("untracked"), worker.join("untracked.cache"))?;
    checkout.release(&result).unwrap_err();
    assert_eq!(fs::read_to_string(worker.join("untracked.cache"))?, "important");
    fs::remove_file(worker.join("untracked.cache"))?;
    checkout.release(&result)?;
    assert!(!worker.exists());
    assert!(foreign.is_dir());
    resumed.cleanup("../run").unwrap_err();
    resumed.cleanup("run")?;
    assert_eq!(git(&foreign, &["rev-parse", "HEAD"])?, base);
    Ok(())
}

#[test]
fn application_merges_distant_edits_and_rejects_untracked_collisions() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().join("original");
    let worker = temp.path().join("worker");
    let repo = init(&root)?;
    git(&root, &["config", "diff.context", "0"])?;
    let draft = "start\n1\n2\n3\n4\n5\n6\n7\n8\nend\n";
    fs::write(root.join("draft"), draft)?;
    fs::write(root.join(".gitignore"), "*.cache\n")?;
    fs::create_dir(root.join("target"))?;
    fs::write(root.join("target/in"), "old")?;
    fs::write(root.join("target/local.cache"), "ignored")?;
    let base = repo.baseline("run")?;
    assert!(!root.join(".git/index").exists());
    repo.worktree(&worker).allocate(&base)?;
    fs::write(worker.join("draft"), draft.replace("start", "accepted"))?;
    fs::write(worker.join("new"), "accepted")?;
    fs::remove_file(worker.join("target/in"))?;
    fs::remove_dir(worker.join("target"))?;
    fs::write(worker.join("target"), "replacement")?;
    let result = repo.worktree(&worker).capture("run", "done")?;
    let changes = repo.changes(&base, &result)?;
    let live = draft.replace("end", "later");
    fs::write(root.join("draft"), &live)?;
    fs::write(root.join("new"), "untracked")?;
    changes.apply().unwrap_err();
    assert_eq!(fs::read_to_string(root.join("draft"))?, live);
    assert_eq!(fs::read_to_string(root.join("new"))?, "untracked");
    fs::remove_file(root.join("new"))?;
    changes.apply().unwrap_err();
    assert_eq!(fs::read_to_string(root.join("target/in"))?, "old");
    assert_eq!(fs::read_to_string(root.join("target/local.cache"))?, "ignored");
    assert_eq!(fs::read_to_string(root.join("draft"))?, live);
    assert!(!root.join("new").exists());
    fs::remove_file(root.join("target/local.cache"))?;
    check_empty_directory(&root, changes)?;
    changes.apply()?;
    assert_eq!(fs::read_to_string(root.join("draft"))?, live.replace("start", "accepted"));
    assert_eq!(fs::read_to_string(root.join("new"))?, "accepted");
    assert_eq!(fs::read_to_string(root.join("target"))?, "replacement");
    assert!(!root.join(".git/index").exists());
    repo.worktree(&worker).release(&result)?;
    repo.cleanup("run")?;
    Ok(())
}

fn check_empty_directory(root: &Path, changes: Changes<'_>) -> Result<()> {
    let empty = root.join("target/empty");
    fs::create_dir(&empty)?;
    let error = changes
        .apply_checked(|_| anyhow::bail!("unexpected review"))
        .err()
        .context("replaced an empty directory")?;
    assert!(error.to_string().contains("untracked directory blocks"));
    assert_eq!(fs::read(root.join("target/in"))?, b"old");
    assert!(!root.join("new").exists());
    fs::remove_dir(empty)?;
    Ok(())
}
