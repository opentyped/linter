//! Install only the reviewed spec, with its module pins resolved before the first write.
use crate::Run;
use ::error::Error;
use anyhow::{Context as _, Result, ensure};
use arch::{Arch, catalog::Catalog};
use download::Cache;
use spec::Lock;
use std::{
    fs,
    io::{ErrorKind, Write as _},
    path::Path,
};

pub(crate) fn filesystem(error: std::io::Error) -> anyhow::Error {
    let failure = match error.kind() {
        ErrorKind::NotFound => Error::not_found("project path not found"),
        ErrorKind::PermissionDenied => Error::permission_denied("project path access denied"),
        ErrorKind::AlreadyExists => Error::already_exists("proposal draft already exists"),
        ErrorKind::WouldBlock | ErrorKind::TimedOut => {
            Error::unavailable("project storage temporarily unavailable")
        }
        _ => return error.into(),
    };
    anyhow::Error::new(error).context(failure)
}

pub(crate) fn existing(root: &Path) -> Result<Option<String>> {
    let path = root.join(spec::Spec::FILE);
    ensure!(
        !root.join("stopslop").is_symlink() && !path.is_symlink(),
        Error::permission_denied("refusing a symlinked spec")
    );
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) if e.kind() == ErrorKind::InvalidData => {
            Err(e).context(Error::failed_precondition("stopslop.spec must contain UTF-8 text"))
        }
        Err(e) => Err(filesystem(e)),
    }
}

pub(crate) fn verify(root: &Path, run: &Run) -> Result<()> {
    let text = existing(root)?
        .context(Error::failed_precondition("apply the approved stopslop.spec first"))?;
    let arch = Arch::proposed(root, &Cache::locate()?, text)?;
    ensure!(
        arch.text() == run.approved()?,
        Error::failed_precondition("spec differs from approved text")
    );
    arch.locked()?
        .context(Error::failed_precondition("apply the approved spec to refresh its lock"))?;
    Ok(())
}

pub(crate) fn install(root: &Path, run: &Run) -> Result<()> {
    let text = run.approved()?;
    let arch = Arch::proposed(root, &Cache::locate()?, text.into())?;
    let _guard = approval_lock(root)?;
    let current = spec_is_current(root, run, text)?;
    let lock = pin(&arch)?;
    if current {
        return arch.save(&lock);
    }
    replace(root, run.baseline.as_deref(), text, run.id)?;
    arch.save(&lock).or_else(|error| {
        restore(root, run, text)?;
        Err(error.context("could not save the approved lock"))
    })
}

fn approval_lock(root: &Path) -> Result<fs::File> {
    let path = root.join("stopslop").join(store::local::APPLY_LOCK);
    ensure!(
        !root.join("stopslop").is_symlink() && !path.is_symlink(),
        Error::permission_denied("refusing a symlinked approval lock")
    );
    let guard = fs::File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
        .map_err(filesystem)?;
    guard.lock().map_err(filesystem)?;
    Ok(guard)
}

/// A retry may already have the approved text. Otherwise only the frozen baseline is safe to replace.
fn spec_is_current(root: &Path, run: &Run, text: &str) -> Result<bool> {
    let before = existing(root)?;
    let current = before.as_deref() == Some(text);
    ensure!(
        current || before == run.baseline,
        Error::aborted("stopslop.spec changed since the interview. Review a new proposal.")
    );
    Ok(current)
}

fn restore(root: &Path, run: &Run, text: &str) -> Result<()> {
    match run.baseline.as_deref() {
        Some(previous) => replace(root, Some(text), previous, run.id)?,
        None if existing(root)?.as_deref() == Some(text) => {
            fs::remove_file(root.join(spec::Spec::FILE)).map_err(filesystem)?;
        }
        None => {}
    }
    Ok(())
}

fn pin(arch: &Arch) -> Result<Lock> {
    let mut known = arch.read::<Lock>()?.map(|l| l.digests().clone()).unwrap_or_default();
    if let Some(catalog) = Catalog::own()? {
        for (url, digest) in &catalog.digests() {
            known.keep(url, *digest);
        }
    }
    arch.pin(&known).map_err(pin_error)
}

fn pin_error(error: anyhow::Error) -> anyhow::Error {
    if error.is::<spec::Mistake>() {
        error.context(Error::failed_precondition("review the invalid approved spec"))
    } else if error.is::<Error>() {
        error
    } else {
        error.context(Error::unavailable("could not fetch or cache the approved modules"))
    }
}

fn replace(root: &Path, before: Option<&str>, text: &str, id: i64) -> Result<()> {
    let file = root.join(spec::Spec::FILE);
    let draft = file.with_file_name(store::local::proposal(id));
    let mut out = fs::File::create_new(&draft).map_err(filesystem)?;
    let result = write_draft(&mut out, text).and_then(|()| {
        ensure!(
            existing(root)?.as_deref() == before,
            Error::aborted("stopslop.spec changed during approval")
        );
        fs::rename(&draft, &file).map_err(filesystem)
    });
    result.inspect_err(|_| drop(fs::remove_file(draft)))
}

fn write_draft(out: &mut fs::File, text: &str) -> Result<()> {
    out.write_all(text.as_bytes()).map_err(filesystem)?;
    out.sync_all().map_err(filesystem)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::error::Kind;

    #[test]
    fn conflicting_edit_and_existing_draft_preserve_files() -> Result<()> {
        let root = std::env::temp_dir().join(format!("workflow-apply-{}", std::process::id()));
        fs::create_dir(&root)?;
        fs::create_dir(root.join("stopslop"))?;
        let file = root.join(spec::Spec::FILE);
        let draft = file.with_extension("db.proposal.1.tmp");
        fs::write(&file, "new edit")?;
        let conflict = replace(&root, Some("original"), "proposal", 1).unwrap_err();
        assert_eq!(Error::from(conflict).kind, Kind::Aborted);
        assert!(!draft.try_exists()?);
        fs::write(&draft, "other draft")?;
        let duplicate = replace(&root, Some("new edit"), "proposal", 1).unwrap_err();
        assert_eq!(Error::from(duplicate).kind, Kind::AlreadyExists);
        assert_eq!(fs::read_to_string(draft)?, "other draft");
        assert_eq!(fs::read_to_string(file)?, "new edit");
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
