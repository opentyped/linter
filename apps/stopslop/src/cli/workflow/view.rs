//! Run history, instructions and snapshot inspection.
use super::show;
use anyhow::Result;
use clap::{Args, Subcommand};
use toolbox::activity::Target;
use workflow::{Changes, Project, ReadOutput};
#[derive(Args)]
pub(super) struct PageArgs {
    /// Byte offset from the previous page.
    #[arg(long)]
    offset: Option<u64>,
    /// Maximum bytes per page (4 to 65536, default 16384).
    #[arg(long)]
    limit: Option<usize>,
}

/// Restrict the diff to a completed stage or to a single contribution.
#[derive(Args)]
pub(super) struct Scope {
    #[arg(long, conflicts_with = "assignment")]
    stage: Option<usize>,
    #[arg(long)]
    assignment: Option<String>,
}

#[derive(Subcommand)]
pub(super) enum View {
    /// List available workflows.
    List,
    /// List runs, most recent first.
    Runs,
    /// Show stages, assignment IDs and output references. Defaults to the latest run.
    Status { run: Option<i64> },
    /// Inspect a stage by name using the run's frozen definitions.
    Preview { run: i64, stage: String },
    /// Inspect one assignment's current task and inputs without claiming it.
    Brief { assignment: String },
    /// Inspect accepted changes, a one-based stage, or one assignment.
    Diff {
        run: i64,
        #[command(flatten)]
        scope: Scope,
        /// Show changed paths and status only.
        #[arg(long)]
        summary: bool,
        #[command(flatten)]
        page: PageArgs,
    },
    /// Read one page by output ID from status or brief.
    Output {
        output: i64,
        #[command(flatten)]
        page: PageArgs,
    },
}
impl View {
    pub(super) fn display(self, project: &Project, json: bool, link: &mut Target) -> Result<()> {
        match self {
            Self::List => show::list(&project.library().catalog()?, json),
            Self::Runs => show::display(project.runs()?.as_slice(), json, show::runs),
            Self::Status { run } => {
                link.run = run;
                show::display(&project.status(run)?, json, show::run)
            }
            Self::Preview { run, stage } => {
                link.run = Some(run);
                show::display(&project.preview_run(run, &stage)?, json, show::preview)
            }
            Self::Brief { assignment } => {
                link.assignment = assignment.parse().ok();
                show::brief(&project.brief(&assignment)?, json, link)
            }
            Self::Diff { run, scope: Scope { stage, assignment }, summary, page } => {
                link.run = Some(run);
                link.assignment = assignment.as_deref().and_then(|id| id.parse().ok());
                let PageArgs { offset, limit } = page;
                let changes = Changes { run, stage, assignment, summary, offset, limit };
                show::page(&changes.execute(project)?, json)
            }
            Self::Output { output, page: PageArgs { offset, limit } } => {
                show::page(&ReadOutput { output, offset, limit }.execute(project)?, json)
            }
        }
    }
}
