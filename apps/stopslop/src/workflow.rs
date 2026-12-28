//! Human workflow controls. Approval deliberately has no MCP equivalent.
use anyhow::{Result, ensure};
use clap::{Args, Subcommand};
use error::Kind;
use std::{
    io::{IsTerminal, Write, stderr, stdout},
    path::Path,
    process::ExitCode,
};
use workflow::{Catalog, Item, Progress, Project, Run, Update};

#[derive(Args)]
pub(crate) struct Workflow {
    #[command(subcommand)]
    action: Action,
}

#[derive(Args)]
struct Target {
    run: i64,
    position: usize,
}

#[derive(Args)]
struct StartArgs {
    name: String,
    request: Option<String>,
    #[arg(long,default_value="full",value_parser=["full","review","plan"])]
    mode: String,
}

#[derive(Args)]
struct ProgressArgs {
    #[command(flatten)]
    target: Target,
    #[arg(value_parser=clap::builder::PossibleValuesParser::new(Progress::NAMES.iter().copied()))]
    status: String,
    note: Option<String>,
}

#[derive(Subcommand)]
enum Action {
    /// List available workflows.
    List,
    /// Start a checklist for the request. Plan and review modes exclude changes.
    Start(StartArgs),
    /// Start the design workflow for a feature.
    Feature { request: String },
    /// Resume a checklist, defaulting to the most recent.
    Status { run: Option<i64> },
    /// Record evidence, a blocker, or a reason to skip the current task.
    Mark(ProgressArgs),
    /// Approve the exact setup proposal shown by status. For the user only.
    Approve(Target),
    /// Apply and lock the approved proposal at change/specification.
    Apply { run: i64 },
}

impl Workflow {
    pub(crate) fn run(self, directory: &Path, json: bool) -> Result<ExitCode> {
        let mut project = Project::open(directory)?;
        let run = match self.action {
            Action::List => return list(&project.catalog()?, json),
            Action::Start(args) => args.start(&mut project)?,
            Action::Feature { request } => project.start("design", request, "full".into())?,
            Action::Status { run } => project.status(run)?,
            Action::Mark(args) => args.mark(&mut project)?,
            Action::Approve(target) => target.approve(&mut project, json)?,
            Action::Apply { run } => {
                project.apply(run)?;
                project.status(Some(run))?
            }
        };
        display(&run, json)
    }
}

impl StartArgs {
    fn start(self, project: &mut Project) -> Result<Run> {
        let request = self.request.unwrap_or_else(|| self.name.clone());
        project.start(&self.name, request, self.mode)
    }
}

impl ProgressArgs {
    fn mark(self, project: &mut Project) -> Result<Run> {
        let Target { run, position } = self.target;
        project.mark((run, position), Update::Mark(&self.status), self.note.unwrap_or_default())
    }
}

fn list(catalog: &Catalog, json: bool) -> Result<ExitCode> {
    let mut out = stdout().lock();
    if json {
        io::line(&mut out, &catalog.inspect(Some("workflow"), None)?.to_string())?;
    } else {
        io::written(
            catalog
                .workflows
                .iter()
                .try_for_each(|w| writeln!(out, "{:<18} {}", w.id, w.description)),
        )?;
    }
    Ok(ExitCode::SUCCESS)
}

fn display(run: &Run, json: bool) -> Result<ExitCode> {
    if json {
        io::line(&mut stdout(), &serde_json::to_string_pretty(&run.brief())?)?;
    } else {
        io::written(show(&mut stdout().lock(), run))?;
    }
    Ok(ExitCode::SUCCESS)
}

fn show(out: &mut impl Write, run: &Run) -> std::io::Result<()> {
    writeln!(out, "#{}  {}  ({})  {}", run.id, run.name, run.mode, run.request)?;
    checklist(out, &run.items)?;
    let brief = run.brief();
    writeln!(out, "\n{}", brief["action"].as_str().unwrap_or_default())?;
    if let Some(name) = &run.next_workflow {
        writeln!(out, "stopslop workflow start {name}")?;
    }
    if let Some(item) = run.current() {
        assignment(out, item)?;
        if run.awaiting_approval() {
            writeln!(out, "{}", brief["next"].as_str().unwrap_or_default())?;
        }
        let marks = run.marks();
        let choices = marks.iter().map(AsRef::as_ref).collect::<Vec<&str>>().join("|");
        writeln!(out, "stopslop workflow mark {} {} <{choices}> [note]", run.id, item.position)?;
    }
    Ok(())
}

fn checklist(out: &mut impl Write, items: &[Item]) -> std::io::Result<()> {
    let mut stage = "";
    for item in items {
        if stage != item.stage {
            stage = &item.stage;
            writeln!(out, "\n{stage}")?;
        }
        writeln!(out, "  {:>2}  {:<8} {}", item.position, item.status, item.task.id)?;
        if !item.note.is_empty() {
            writeln!(out, "      {}", item.note)?;
        }
    }
    Ok(())
}

fn assignment(out: &mut impl Write, item: &Item) -> std::io::Result<()> {
    let task = &item.task;
    writeln!(out, "{}\nWhen: {}\n{}\nDone: {}", task.description, task.when, task.goal, task.done)?;
    if !task.example.is_empty() {
        writeln!(out, "\nWorked example\n{}", task.example)?;
    }
    for lesson in &item.lessons {
        writeln!(out, "\n{}", lesson.body)?;
    }
    Ok(())
}

impl Target {
    fn approve(self, project: &mut Project, json: bool) -> Result<Run> {
        let Self { run, position } = self;
        let pending = project.status(Some(run))?;
        pending.require_approval(position)?;
        let subject =
            if pending.items.iter().any(|item| item.operation.as_deref() == Some("proposal")) {
                "exact proposal"
            } else {
                "task"
            };
        if json {
            ensure!(
            stderr().is_terminal(),
            Kind::FailedPrecondition.message(
                "Approval needs a visible prompt. Leave stderr on the terminal or run without --json.",
            )
        );
            prompt(&mut stderr().lock(), &pending, subject)?;
        } else {
            prompt(&mut stdout().lock(), &pending, subject)?;
        }
        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        ensure!(input.trim() == "approve", Kind::Aborted.message("approval cancelled"));
        project.mark(
            (run, position),
            Update::Approve,
            format!("User approved the {subject} via CLI"),
        )
    }
}

fn prompt(out: &mut impl Write, pending: &Run, subject: &str) -> Result<()> {
    show(out, pending)?;
    writeln!(out, "Approve this {subject}? Type approve to confirm.")?;
    out.flush()?;
    Ok(())
}
