use std::fmt::{self, Formatter};

use anyhow::Result;
use arch::{Arch, Linter};
use host::{Finding, Report, Trust};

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

/// Print each finding and hint, the totals, and any rules skipped because they run programs.
pub(crate) fn text(f: &mut Formatter, report: &Report) -> fmt::Result {
    findings(f, report)?;
    writeln!(f, "{} findings, {} excepted", report.findings.len(), report.excepted.len())?;
    if !report.unasked.is_empty() {
        writeln!(f, "not asked, as they run programs: {}", report.unasked.join(", "))?;
    }
    Ok(())
}

/// Show the same location, suppression policy and repair instructions in every CLI report.
pub(crate) fn findings(f: &mut impl fmt::Write, report: &Report) -> fmt::Result {
    for Finding { path, line, rule, message, hint, spec, firm, .. } in &report.findings {
        let line = line.map(|line| format!(":{line}")).unwrap_or_default();
        let status = if *firm { ", cannot suppress" } else { "" };
        writeln!(
            f,
            "{path}{line}: {message} [{rule}, stopslop.spec:{}{status}]",
            spec.map_or(0, u32::from)
        )?;
        if let Some(hint) = hint {
            writeln!(f, "    {hint}")?;
        }
    }
    Ok(())
}
