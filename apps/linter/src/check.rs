use std::process::ExitCode;

use anyhow::Result;
use arch::Arch;
use host::{Finding, Programs};

use crate::output;

pub(crate) fn run(
    arch: &Arch,
    paths: &[String],
    programs: Programs,
    json: bool,
) -> Result<ExitCode> {
    let mut found = arch.judge(programs)?.findings;
    found.narrow(&paths.iter().map(|path| arch.folder.existing(path)).collect::<Result<Vec<_>>>()?);
    if json {
        output::line(&serde_json::to_string_pretty(&found)?);
    } else {
        found.findings.iter().for_each(show);
        let (new, known, excepted) =
            (found.findings.len(), found.known.len(), found.excepted.len());
        output::line(&format!("{new} findings, {known} known, {excepted} excepted"));
        if !found.unasked.is_empty() {
            let unasked = found.unasked.join(", ");
            output::line(&format!("not asked, as they run programs: {unasked}"));
        }
    }
    Ok(ExitCode::from(u8::from(!found.findings.is_empty())))
}

fn show(found: &Finding) {
    let line = found.line.map(|line| format!(":{line}")).unwrap_or_default();
    let Finding { path, rule, message, spec, .. } = found;
    output::line(&format!("{path}{line}: {message} [{rule}, arch.spec:{spec}]"));
    if let Some(hint) = &found.hint {
        output::line(&format!("    {hint}"));
    }
}
