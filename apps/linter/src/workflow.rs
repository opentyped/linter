//! Human workflow controls. Approval deliberately has no MCP equivalent.
use anyhow::{Result, ensure};
use clap::{Args, Subcommand};
use std::{
    io::{Write, stdout},
    path::Path,
    process::ExitCode,
};
use workflow::{Catalog, Item, Project, Run};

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
    #[arg(value_parser=["active","done","skipped","blocked"])]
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
            Action::Approve(Target { run, position }) => approve(&mut project, run, position)?,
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
        project.mark((run, position), &self.status, self.note.unwrap_or_default(), false)
    }
}

fn list(catalog: &Catalog, json: bool) -> Result<ExitCode> {
    let mut out = stdout().lock();
    if json {
        writeln!(out, "{}", catalog.inspect(Some("workflow"), None)?)?;
    } else {
        for w in &catalog.workflows {
            writeln!(out, "{:<18} {}", w.id, w.description)?;
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn display(run: &Run, json: bool) -> Result<ExitCode> {
    if json {
        writeln!(stdout(), "{}", serde_json::to_string_pretty(&run.brief())?)?;
    } else {
        show(run)?;
    }
    Ok(ExitCode::SUCCESS)
}

fn show(run: &Run) -> Result<()> {
    let mut out = stdout().lock();
    writeln!(out, "#{}  {}  ({})  {}", run.id, run.name, run.mode, run.request)?;
    checklist(&mut out, &run.items)?;
    let brief = run.brief();
    writeln!(out, "\n{}", brief["action"].as_str().unwrap_or_default())?;
    if let Some(item) = run.current() {
        assignment(&mut out, item)?;
        guidance(&mut out, run, item.position, &brief)?;
    }
    Ok(())
}

fn guidance(
    out: &mut impl Write,
    run: &Run,
    position: usize,
    brief: &serde_json::Value,
) -> Result<()> {
    if run.awaiting_approval() {
        writeln!(out, "{}", brief["next"].as_str().unwrap_or_default())?;
    } else {
        writeln!(
            out,
            "linter workflow mark {} {position} <active|blocked|skipped|done> [note]",
            run.id
        )?;
    }
    Ok(())
}

fn checklist(out: &mut impl Write, items: &[Item]) -> Result<()> {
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

fn assignment(out: &mut impl Write, item: &Item) -> Result<()> {
    let task = &item.task;
    writeln!(out, "{}\nWhen: {}\n{}\nDone: {}", task.description, task.when, task.goal, task.done)?;
    for lesson in &item.lessons {
        writeln!(out, "\n{}", lesson.body)?;
    }
    Ok(())
}

fn approve(project: &mut Project, run: i64, position: usize) -> Result<Run> {
    let pending = project.status(Some(run))?;
    ensure!(
        pending.awaiting_approval() && pending.current().is_some_and(|i| i.position == position),
        "no pending approval at that position"
    );
    show(&pending)?;
    writeln!(stdout(), "Approve this exact proposal? Type approve to confirm.")?;
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    ensure!(input.trim() == "approve", "approval cancelled");
    project.mark((run, position), "done", "User approved the proposal via CLI".into(), true)
}
