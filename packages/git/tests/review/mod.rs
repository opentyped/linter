use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use snapshots::Repository;

use super::{git, init};

#[test]
fn checks_isolate_candidate_outputs_and_release_waits_for_ignored_files() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().join("original project");
    let worker = temp.path().join("assignment");
    let repo = init(&root)?;
    fs::write(root.join(".gitignore"), "target/\n.stopslop/local/\n")?;
    fs::write(root.join("source"), "original")?;
    let base = repo.baseline("checks")?;
    let checkout = repo.worktree(&worker);
    checkout.allocate(&base)?;
    fs::write(worker.join("source"), "staged")?;
    git(&worker, &["add", "source"])?;
    fs::write(worker.join("source"), "candidate")?;
    let lock = Path::new(".stopslop/local/global.lock");
    fs::create_dir_all(worker.join(".stopslop/local"))?;
    fs::write(worker.join(lock), "owned")?;
    let before = git(&root, &["worktree", "list", "--porcelain"])?;
    let failed = checkout.propose("checks", "attempt")?;
    run_check(&repo, failed.id(), false)?;
    drop(failed);
    let proposal = checkout.propose("checks", "retry")?;
    run_check(&repo, proposal.id(), true)?;
    assert_eq!(git(&root, &["worktree", "list", "--porcelain"])?, before);
    assert_eq!(fs::read(root.join("source"))?, b"original");
    assert_eq!(fs::read(worker.join("source"))?, b"candidate");
    assert!(!worker.join("generated").exists());
    check_outputs(&repo, &worker, lock)?;
    assert_eq!(git(&worker, &["rev-parse", "HEAD"])?, base);
    assert_eq!(git(&worker, &["show", ":source"])?, "staged");
    let accepted = proposal.accept(checkout)?;
    checkout.release(&accepted).unwrap_err();
    assert_eq!(fs::read(worker.join(lock))?, b"owned");
    fs::remove_file(worker.join(lock))?;
    protect_metadata(&repo, &worker, &accepted)?;
    checkout.release(&accepted)?;
    repo.cleanup("checks")
}

fn check_outputs(repo: &Repository, worker: &Path, lock: &Path) -> Result<()> {
    let checkout = repo.worktree(worker);
    checkout.check_ignored(|path| path == lock)?;
    fs::create_dir(worker.join("target"))?;
    let local = worker.join("target/global.lock");
    fs::write(&local, "important")?;
    checkout.check_ignored(|path| path == lock).err().context("missed ignored output")?;
    assert_eq!(fs::read(&local)?, b"important");
    fs::remove_file(local)?;
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(worker.join(lock), worker.join("target/link"))?;
        checkout.check_ignored(|_| true).err().context("accepted a symlink")?;
        fs::remove_file(worker.join("target/link"))?;
    }
    checkout.check_ignored(|path| path == lock)?;
    Ok(())
}

fn protect_metadata(repo: &Repository, worker: &Path, accepted: &str) -> Result<()> {
    let checkout = repo.worktree(worker);
    let metadata = worker.join("target/.git");
    fs::create_dir(&metadata)?;
    let saved = metadata.join("config");
    fs::write(&saved, "local")?;
    checkout.check_ignored(|_| false).err().context("missed nested metadata")?;
    checkout.release(accepted).err().context("removed nested metadata")?;
    assert_eq!(fs::read(&saved)?, b"local");
    fs::remove_file(saved)?;
    fs::remove_dir(metadata)?;
    Ok(())
}

fn run_check(repo: &Repository, candidate: &str, passes: bool) -> Result<()> {
    let scratch = repo.scratch(candidate)?;
    let mut command = scratch.command("git");
    let dir = command.get_current_dir().context("missing check directory")?.to_owned();
    let output = command.args(["rev-parse", "HEAD"]).output()?;
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout)?.trim(), candidate);
    assert!(dir.join(".git").is_dir());
    assert_eq!(git(&dir, &["status", "--porcelain"])?, "");
    assert_eq!(fs::read(dir.join("source"))?, b"candidate");
    assert!(!dir.join(".stopslop/local").exists());
    fs::create_dir(dir.join("target"))?;
    fs::write(dir.join("target/output"), "ignored")?;
    fs::write(dir.join("source"), "rewritten")?;
    fs::write(dir.join("generated"), "untracked")?;
    if !passes {
        git(&dir, &["add", "."])?;
    }
    let check = scratch.command("git").args(["diff", "--cached", "--quiet"]).status()?;
    assert_eq!(check.code(), Some(i32::from(!passes)));
    drop(scratch);
    assert!(!dir.try_exists()?);
    Ok(())
}

#[test]
fn overlapping_reviews_preserve_pending_work_and_stream_large_changes() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().join("project");
    let repo = init(&root)?;
    fs::create_dir(root.join(".stopslop"))?;
    fs::write(root.join(".stopslop/.gitignore"), "/local/\n")?;
    fs::write(root.join("draft"), "initial")?;
    let base = repo.baseline("parallel")?;
    let leases = root.join(".stopslop/local/worktrees");
    let one = leases.join("1");
    let two = leases.join("2");
    let writer = repo.worktree(&one);
    let sibling = repo.worktree(&two);
    writer.allocate(&base)?;
    sibling.allocate(&base)?;
    let wrong = writer.propose("parallel", "wrong")?;
    wrong.accept(sibling).unwrap_err();
    sibling.verify(&base)?;
    let large = "draft ✓\n".repeat(200_000);
    fs::write(one.join("draft"), &large)?;
    let pending = writer.propose("parallel", "one")?;
    fs::write(two.join("sibling"), "ready")?;
    let next = sibling.capture("parallel", "two")?;
    sibling.release(&next)?;
    let changes = repo.changes(&base, pending.id())?;
    assert!(changes.diff(256)?.truncated);
    let count = changes.stream(false, |input| Ok(std::io::copy(input, &mut std::io::sink())?))?;
    assert!(count > large.len() as u64);
    changes.stream::<()>(false, |_| anyhow::bail!("stop reading")).unwrap_err();
    fs::write(one.join("draft"), "later")?;
    pending.accept(writer).unwrap_err();
    assert_eq!(fs::read(one.join("draft"))?, b"later");
    fs::write(one.join("draft"), &large)?;
    let retry = writer.propose("parallel", "retry")?;
    let lock = std::path::PathBuf::from(git(&one, &["rev-parse", "--absolute-git-dir"])?)
        .join("index.lock");
    fs::write(&lock, "busy")?;
    retry.accept(writer).unwrap_err();
    assert_eq!(git(&one, &["rev-parse", "HEAD"])?, base);
    fs::remove_file(lock)?;
    let reviewed = writer.capture("parallel", "final")?;
    writer.release(&reviewed)?;
    repo.changes(&base, &next)?.apply()?;
    repo.changes(&base, &reviewed)?.apply()?;
    assert_eq!(fs::read_to_string(root.join("draft"))?, large);
    assert_eq!(fs::read(root.join("sibling"))?, b"ready");
    repo.cleanup("parallel")
}

#[test]
fn acceptance_rechecks_the_index_even_when_visible_bytes_match() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().join("project");
    let worker = temp.path().join("worker");
    let repo = init(&root)?;
    fs::write(root.join("file"), "initial")?;
    let base = repo.baseline("review")?;
    let checkout = repo.worktree(&worker);
    checkout.allocate(&base)?;
    let file = worker.join("file");
    fs::write(&file, "draft")?;
    let proposal = checkout.propose("review", "unstaged")?;
    git(&worker, &["add", "file"])?;
    let error = proposal.accept(checkout).unwrap_err();
    assert_eq!(error.to_string(), "checkout changed during verification");
    assert_eq!(git(&worker, &["rev-parse", "HEAD"])?, base);
    assert_eq!(git(&worker, &["show", ":file"])?, "draft");
    assert_eq!(fs::read(&file)?, b"draft");
    let retry = checkout.propose("review", "retry")?;
    let backups = git(&root, &["for-each-ref", "refs/stopslop/runs/review/staged/"])?;
    assert!(backups.is_empty());
    let accepted = retry.accept(checkout)?;
    checkout.verify(&accepted)?;
    checkout.release(&accepted)?;
    repo.cleanup("review")
}
