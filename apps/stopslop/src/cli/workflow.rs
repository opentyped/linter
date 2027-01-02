//! Terminal controls for versioned workflow runs and their delegates.
mod input;
mod owner;
mod show;
mod view;
use crate::cli::render::Render;
use input::Input;
use view::View;

use anyhow::Result;
use clap::{Args, Subcommand};
use std::{path::Path, process::ExitCode};
use toolbox::activity::Target;
use workflow::{Apply, Approve, Claim, Consolidate, Project, Start, Submit};

#[derive(Args)]
#[command(
    after_help = "Start with 'stopslop workflow list', then 'stopslop workflow start NAME REQUEST'.\nUse status to find ready assignments. Claim each with a separate agent.\nSee submit --help and consolidate --help for JSON examples."
)]
pub(crate) struct Workflow {
    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand)]
enum Action {
    #[command(flatten)]
    View(View),
    /// Freeze a workflow and the current Git baseline at the checkout root.
    Start {
        name: String,
        /// Original request and constraints.
        request: Option<String>,
        /// Restart with revised requirements and no inherited decisions.
        #[arg(long, requires = "request")]
        previous_run: Option<i64>,
        /// Full by default, plan for read-only work, review for refactor assessment.
        /// A restart keeps its previous mode.
        #[arg(long, value_parser = ["full", "review", "plan"])]
        mode: Option<String>,
    },
    /// Claim or resume an assignment with a unique delegate name.
    Claim {
        assignment: String,
        agent: String,
        /// Group name chosen by the coordinator of a comparison stage.
        #[arg(long)]
        select: Option<String>,
    },
    /// Submit the current task's named outputs or report a blocker.
    #[command(after_help = r#"Use the assignment ID and one-based position from the brief.
{"assignment":"123","position":1,"outputs":{"report":"The checkout refused a second reservation. The original booking is intact."}}
Use document IDs and arrays of annotation IDs. Git supplies patches automatically.
To pause instead, send {"assignment":"123","position":1,"blocked":"Need the API contract"}."#)]
    Submit(Input),
    /// Submit a claimed coordinator's review of every group and a handoff.
    #[command(
        after_help = r#"Include rejected groups too. Resolve conflicts in the assigned checkout first.
{"assignment":"456","reviews":{"api":"Verified compatibility"},"handoff":{"decision":"Keep the API","action":"Checked callers","next":"Release"}}"#
    )]
    Consolidate(Input),
    /// Approve the exact digest from a brief after reviewing its inputs (owner terminal only).
    Approve { assignment: String, digest: String },
    /// Apply the reviewed final snapshot without staging (owner terminal only).
    Apply { run: i64, snapshot: String },
    /// Cancel a run and keep its history.
    Cancel { run: i64 },
    /// Permanently discard a finished or cancelled run.
    Forget { run: i64 },
}

impl Workflow {
    pub(crate) fn run(self, directory: &Path, json: bool, link: &mut Target) -> Result<ExitCode> {
        let project = Project::open(directory)?;
        self.action.execute(&project, json, link)?;
        Ok(ExitCode::SUCCESS)
    }
}

impl Action {
    fn execute(self, project: &Project, json: bool, link: &mut Target) -> Result<()> {
        let run = match self {
            Self::View(view) => return view.display(project, json, link),
            Self::Start { name, request, mode, previous_run } => {
                Start { name, request: request.unwrap_or_default(), mode, previous_run }
                    .execute(project)?
            }
            Self::Claim { assignment, agent, select } => {
                link.assignment = assignment.parse().ok();
                let brief = Claim { assignment, agent, select }.execute(project)?;
                return show::brief(brief, json, link);
            }
            Self::Submit(input) => {
                let command = input.read::<Submit>()?;
                link.assignment = command.assignment.parse().ok();
                link.position = i64::try_from(command.position).ok();
                command.execute(project)?
            }
            Self::Consolidate(input) => {
                let command = input.read::<Consolidate>()?;
                link.assignment = command.assignment.parse().ok();
                command.execute(project)?
            }
            Self::Approve { assignment, digest } => {
                link.assignment = assignment.parse().ok();
                owner::review_proposal(project, &assignment, &digest, link)?;
                Approve { assignment, digest }.execute(project)?
            }
            Self::Apply { run, snapshot } => {
                link.run = Some(run);
                owner::review_application(project, run, &snapshot)?;
                Apply { run, snapshot }.execute(project)?
            }
            Self::Cancel { run } => {
                link.run = Some(run);
                workflow::cancel(project, run)?
            }
            Self::Forget { run } => {
                link.run = Some(run);
                workflow::forget(project, run)?;
                return show::forgotten(run, json);
            }
        };
        link.run = Some(run.header.id);
        run.display(json)
    }
}
