use anyhow::Result;
use arch::{Accepted, Arch, Linter};
use host::Trust;

/// Accepts all that every rule of `arch` finds now, programs asked too, in place of what was accepted before, but what
/// is firm, which nothing lets off. What it did.
///
/// # Errors
///
/// When it is not locked, a rule cannot be run, or what is accepted cannot be kept.
pub(crate) fn accept(arch: &Arch) -> Result<String> {
    // A lint sets nothing aside: what was accepted before is found again, as all else that is wrong.
    let report = Linter::locked(arch)?.lint(Trust::Programs)?;
    let accepted: Accepted = report.all().collect();
    arch.save(&accepted)?;
    let firm = report.all().filter(|found| found.firm).count();
    let refused = if firm == 0 {
        String::new()
    } else {
        format!(", and {firm} are not: nothing lets them off, so fix them")
    };
    Ok(format!("{} problems are accepted{refused}", accepted.len()))
}
