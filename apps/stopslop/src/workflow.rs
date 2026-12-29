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
    /// Restart after a requirement changed. The prior run must be blocked or complete.
    #[arg(long, requires = "request")]
    previous_run: Option<i64>,
    /// Defaults to full for new work. A revision inherits its previous mode.
    #[arg(long,value_parser=["full","review","plan"])]
    mode: Option<String>,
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
    /// Confirm the displayed proposal. Only the person may approve.
    Approve(Target),
    /// Apply and lock the approved proposal at change/specification.
    Apply { run: i64 },
}

impl Workflow {
    pub(crate) fn run(
        self,
        directory: &Path,
        json: bool,
        link: &mut toolbox::activity::Target,
    ) -> Result<ExitCode> {
        let mut project = Project::open(directory)?;
        if let Action::Mark(ProgressArgs { target, .. }) | Action::Approve(target) = &self.action {
            link.run = Some(target.run);
            link.position = i64::try_from(target.position).ok();
        }
        let run = match self.action {
            Action::List => return list(&project.catalog()?, json),
            Action::Start(args) => args.start(&mut project)?,
            Action::Feature { request } => project.start("design", request, "full".into())?,
            Action::Status { run } => project.status(run)?,
            Action::Mark(args) => args.mark(&mut project)?,
            Action::Approve(target) => target.approve(&mut project, json)?,
            Action::Apply { run } => {
                link.run = Some(run);
                project.apply(run)?;
                project.status(Some(run))?
            }
        };
        link.run = Some(run.id);
        display(&run, json)
    }
}

impl StartArgs {
    fn start(self, project: &mut Project) -> Result<Run> {
        let request = self.request.unwrap_or_else(|| self.name.clone());
        project.start_after(&self.name, request, self.mode, self.previous_run)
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
    if let Some(id) = &run.links.document_id {
        writeln!(out, "Document  {id}")?;
    }
    if run.ready.len() > 1 {
        writeln!(out, "Parallel assignments  {:?}", run.ready)?;
    }
    checklist(out, &run.items)?;
    let brief = run.brief();
    writeln!(out, "\n{}", brief["action"].as_str().unwrap_or_default())?;
    if let Some(id) = run.links.superseded_by {
        writeln!(out, "Replaced by run #{id}")?;
    }
    if let Some(id) = brief["previous_run"].as_i64() {
        writeln!(out, "Compare with run #{id}")?;
    }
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
        let subject = if json {
            ensure!(
                stderr().is_terminal(),
                Kind::FailedPrecondition.message(
                    "Approval needs a visible prompt. Leave stderr on the terminal or run without --json.",
                )
            );
            prompt(&mut stderr().lock(), &pending, position)?
        } else {
            prompt(&mut stdout().lock(), &pending, position)?
        };
        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        ensure!(input.trim() == "approve", Kind::Aborted.message("approval cancelled"));
        let note = format!("User approved the {subject} via CLI");
        project.mark((run, position), Update::Approve, note)
    }
}

fn prompt(out: &mut impl Write, pending: &Run, position: usize) -> Result<&'static str> {
    let evidence = |task: &str| {
        pending
            .items
            .iter()
            .rfind(|item| item.position < position && item.task.id == task)
            .filter(|item| item.status == "done" && !item.note.trim().is_empty())
            .ok_or_else(|| {
                Kind::FailedPrecondition.message(format!("Missing evidence from {task}."))
            })
    };
    let subject = match pending.name.as_str() {
        "scope" => {
            let decisions = [evidence("design/priorities")?, evidence("design/goal")?];
            writeln!(out, "#{}  {}  {}", pending.id, pending.name, pending.request)?;
            for item in decisions {
                writeln!(out, "\n{}\n{}\n", item.task.description, item.note)?;
            }
            "guidance update only, with no code changes"
        }
        "start_new" | "start_existing" => {
            evidence("design/goal")?;
            evidence("design/specification")?;
            show(out, pending)?;
            "exact proposal"
        }
        _ => {
            show(out, pending)?;
            "task"
        }
    };
    writeln!(out, "Approve this {subject}? Type approve to confirm.")?;
    out.flush()?;
    Ok(subject)
}
