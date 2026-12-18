use anyhow::Result;
use arch::{Accepted, Arch, Linter};
use host::Trust;

/// Forgets what was accepted of `arch` and is found no more, programs asked too. What it did.
///
/// # Errors
///
/// When it is not locked, a rule cannot be run, or what is accepted cannot be kept.
pub(crate) fn forget(arch: &Arch) -> Result<String> {
    // A check sets aside what was accepted and is still found: that is what stays.
    let left: Accepted = Linter::locked(arch)?.check(Trust::Programs)?.accepted.iter().collect();
    arch.save(&left)?;
    Ok(format!("{} problems are still accepted", left.len()))
}
