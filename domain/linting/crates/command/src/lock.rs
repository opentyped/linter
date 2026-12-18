//! Locking a spec: every module it names is pinned by its SHA-256.

use anyhow::Result;
use arch::{Arch, Catalog, DigestMap, Lock};

/// Locks the spec of `arch` as it is: what was locked already stays so, and what is of the release is as it was
/// released.
pub(crate) fn relock(arch: &Arch) -> Result<()> {
    let last = arch.read::<Lock>()?;
    let mut known = last.map(|lock| lock.digests().clone()).unwrap_or_default();
    // One that was built by hand knows none: what its spec names answers for itself.
    let released = Catalog::own()?.map(|catalog| catalog.digests()).unwrap_or_default();
    for (url, sha256) in &released {
        known.keep(url, sha256.clone());
    }
    arch::lock(arch, &known)
}

/// Locks the spec of `arch` anew: every module it names is fetched again, and nothing known is trusted.
pub(crate) fn update(arch: &Arch) -> Result<()> {
    arch::lock(arch, &DigestMap::default())
}
