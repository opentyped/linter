//! Locking a spec: every module it names is pinned by its SHA-256.

use anyhow::Result;
use arch::{Arch, catalog::Catalog};
use spec::{Lock, Stored as _};

/// Only an explicit export publishes the lock outside the project database.
pub(crate) fn export(arch: &Arch) -> Result<String> {
    let approved = arch.locked()?.map_err(arch::NoLock::failure)?;
    arch::export_lock(&arch.root.directory, &approved)?;
    Ok(format!("locked and exported {}", Lock::FILE))
}

/// Locks the spec of `arch` as it is: what was locked already stays so, and what is of the release is as it was
/// released.
///
/// # Errors
///
/// When the last lock cannot be read, a module cannot be had, or the lock cannot be kept.
pub(crate) fn relock(arch: &Arch) -> Result<()> {
    let last = arch.read::<Lock>()?;
    let mut known = last.map(|lock| lock.digests().clone()).unwrap_or_default();
    // One that was built by hand knows none: what its spec names answers for itself.
    let released = Catalog::own()?.map(|catalog| catalog.digests()).unwrap_or_default();
    for (url, sha256) in &released {
        known.keep(url, *sha256);
    }
    arch.save(&arch.pin(&known)?)
}
