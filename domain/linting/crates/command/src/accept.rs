use anyhow::Result;
use arch::{Accepted, Arch, Linter};
use host::Trust;

/// Accepts all that every rule of `arch` finds now, programs asked too, in place of what was accepted before. What
/// it did.
///
/// # Errors
///
/// When it is not locked, a rule cannot be run, or what is accepted cannot be kept.
pub(crate) fn accept(arch: &Arch) -> Result<String> {
    // A lint sets nothing aside: what was accepted before is found again, as all else that is wrong.
    let accepted: Accepted = Linter::locked(arch)?.lint(Trust::Programs)?.all().collect();
    arch.save(&accepted)?;
    Ok(format!("{} problems are accepted", accepted.len()))
}
