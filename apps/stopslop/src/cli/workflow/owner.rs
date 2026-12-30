//! Only an interactive owner can approve a proposal or apply a reviewed snapshot.
use super::show;
use anyhow::{Result, ensure};
use error::Error;
use std::io::{IsTerminal, Write, stderr, stdin};
use toolbox::activity::Target;
use workflow::Project;

pub(super) fn review_proposal(
    project: &Project,
    assignment: &str,
    digest: &str,
    link: &mut Target,
) -> Result<()> {
    let brief = project.brief(assignment)?;
    link.run = Some(brief.run);
    link.position = i64::try_from(brief.current.position).ok();
    ensure!(
        brief.current.approval.as_deref() == Some(digest),
        Error::aborted("review the current assignment brief and approval digest")
    );
    confirm("approve", |out| show::proposal(out, &brief, digest))
}
pub(super) fn review_application(project: &Project, run: i64, snapshot: &str) -> Result<()> {
    // Don't prompt for an obsolete result. Apply rechecks under the project lock.
    let current = project.status(Some(run))?;
    ensure!(
        current.header.status == "review" && current.header.mode == "full",
        Error::failed_precondition("only a finished full run awaiting review can be applied")
    );
    ensure!(
        current.stages.last().and_then(|stage| stage.snapshot.as_deref()) == Some(snapshot),
        Error::aborted("review the latest integrated snapshot before applying")
    );
    confirm("apply", |out| {
        writeln!(
            out,
            "Run #{run}  {}  {}",
            current.header.name,
            io::terminal_text(&current.header.request)
        )?;
        writeln!(
            out,
            "Apply reviewed snapshot {snapshot} to {} without staging?",
            io::terminal_text(&project.directory().display().to_string())
        )
    })
}

fn confirm(action: &str, review: impl FnOnce(&mut dyn Write) -> std::io::Result<()>) -> Result<()> {
    let mut out = stderr().lock();
    ensure!(
        stdin().is_terminal() && out.is_terminal(),
        Error::failed_precondition(format!(
            "To {action}, run with stdin and stderr on a terminal."
        ))
    );
    review(&mut out)?;
    writeln!(out, "Type {action} to confirm.")?;
    out.flush()?;
    drop(out);
    let mut input = String::new();
    stdin().read_line(&mut input)?;
    ensure!(input.trim() == action, Error::aborted(format!("{action} cancelled")));
    Ok(())
}
