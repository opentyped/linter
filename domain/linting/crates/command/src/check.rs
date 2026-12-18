use std::fmt::{self, Formatter};

use anyhow::Result;
use arch::{Arch, Linter};
use host::{Finding, Line, Report, Trust};

/// What every check of `arch` finds, as far as `trust` lets, of what is in one of `paths`, files or directories as
/// who asks writes them, or about a directory one of them is in: all of it when there is none.
///
/// # Errors
///
/// When one of `paths` is not there, or the repository cannot be checked.
pub(crate) fn check(arch: &Arch, paths: &[String], trust: Trust) -> Result<Report> {
    let within = paths.iter().map(|path| arch.root.existing(path));
    let within = within.collect::<Result<Vec<_>>>()?;
    let mut report = Linter::locked(arch)?.check(trust)?;
    report.narrow(&within);
    Ok(report)
}

/// The text of `report` for a person, into `f`: each new finding with its hint below it, then how many there are of
/// each kind, and the rules that were not asked. A function, as a type of another crate is given no `Display` here.
pub(crate) fn text(f: &mut Formatter, report: &Report) -> fmt::Result {
    for Finding { path, line, rule, message, hint, spec, .. } in &report.findings {
        let line = line.map(|line| format!(":{line}")).unwrap_or_default();
        writeln!(f, "{path}{line}: {message} [{rule}, arch.spec:{}]", Line::number(*spec))?;
        if let Some(hint) = hint {
            writeln!(f, "    {hint}")?;
        }
    }
    let (new, known, excepted) =
        (report.findings.len(), report.accepted.len(), report.excepted.len());
    writeln!(f, "{new} findings, {known} known, {excepted} excepted")?;
    if !report.unasked.is_empty() {
        writeln!(f, "not asked, as they run programs: {}", report.unasked.join(", "))?;
    }
    Ok(())
}
