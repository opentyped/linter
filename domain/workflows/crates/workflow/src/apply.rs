//! Install only the reviewed spec, with its module pins resolved before the first write.
use crate::Run;
use anyhow::{Result, ensure};
use arch::{Arch, catalog::Catalog};
use download::Cache;
use spec::Lock;
use std::{
    fs,
    io::{ErrorKind, Write as _},
    path::Path,
};

pub(crate) fn existing(root: &Path) -> Result<Option<String>> {
    let path = root.join(spec::Spec::FILE);
    ensure!(!path.is_symlink(), "refusing a symlinked spec");
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub(crate) fn verify(root: &Path, run: &Run) -> Result<()> {
    let arch = Arch::open(root, &Cache::locate()?)?;
    ensure!(arch.text() == run.approved()?, "spec differs from approved text");
    arch.locked()??;
    Ok(())
}

pub(crate) fn install(root: &Path, run: &Run) -> Result<()> {
    let text = run.approved()?;
    let arch = Arch::proposed(root, &Cache::locate()?, text.into())?;
    let guard = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(root.join("arch/arch.db.apply"))?;
    guard.lock()?;
    let before = existing(root)?;
    ensure!(
        before == run.baseline || before.as_deref() == Some(text),
        "arch.spec changed since the interview. Review a new proposal."
    );
    let lock = pin(&arch)?;
    if before.as_deref() == Some(text) {
        return arch.save(&lock);
    }
    replace(root, before.as_deref(), text, run.id)?;
    if let Err(error) = arch.save(&lock) {
        match before {
            Some(previous) => replace(root, Some(text), &previous, run.id)?,
            None if existing(root)?.as_deref() == Some(text) => {
                fs::remove_file(root.join(spec::Spec::FILE))?;
            }
            None => {}
        }
        return Err(error.context("could not save the approved lock"));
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
    arch.pin(&known)
}

fn replace(root: &Path, before: Option<&str>, text: &str, id: i64) -> Result<()> {
    let file = root.join(spec::Spec::FILE);
    let draft = file.with_extension(format!("db.proposal.{id}.tmp"));
    let mut out = fs::File::create_new(&draft)?;
    let result = (|| -> Result<()> {
        out.write_all(text.as_bytes())?;
        out.sync_all()?;
        ensure!(existing(root)?.as_deref() == before, "arch.spec changed during approval");
        fs::rename(&draft, &file)?;
        Ok(())
    })();
    if result.is_err() {
        drop(fs::remove_file(draft));
    }
    result
}
