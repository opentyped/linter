//! Install only the reviewed spec, with its module pins resolved before the first write.
use crate::{Item, Run};
use ::error::Error;
use anyhow::{Context as _, Result, ensure};
use arch::{Arch, SpecWriter};
use download::Cache;
use std::path::Path;

pub(crate) fn verify(root: &Path, run: &Run) -> Result<()> {
    let text = arch::existing(root)?
        .context(Error::failed_precondition("apply the approved stopslop.spec first"))?;
    let arch = Arch::proposed(root, &Cache::locate()?, text)?;
    ensure!(
        arch.text() == run.approved()?,
        Error::failed_precondition("spec differs from approved text")
    );
    let lock = arch
        .locked()?
        .context(Error::failed_precondition("apply the approved spec to refresh its lock"))?;
    arch::pinned(arch.text(), &lock)?;
    Ok(())
}

pub(crate) fn install(writer: &SpecWriter<'_>, run: &Run) -> Result<()> {
    let text = run.approved()?;
    ensure!(
        run.current().is_some_and(Item::unblocked),
        Error::failed_precondition("resume the blocked task before applying the specification")
    );
    writer.apply(&Cache::locate()?, run.id, run.baseline.as_deref(), text).map_err(pin_error)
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
