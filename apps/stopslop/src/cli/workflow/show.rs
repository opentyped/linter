//! Compact run history and on-demand details for one assignment or page.
use anyhow::Result;
use io::terminal_text as text;
use serde::Serialize;
use std::io::{IsTerminal, Result as Written, Write, stderr, stdout};
use toolbox::activity::Target;
use workflow::{
    Assignment, Brief, Catalog, Consolidation, Page, Run, RunHeader, RunSummary, StagePreview,
    StageState, Submission, TaskBrief, TaskState, Workspace,
};

pub(super) fn display<T: Serialize + ?Sized>(
    value: &T,
    json: bool,
    render: fn(&mut dyn Write, &T) -> Written<()>,
) -> Result<()> {
    let mut out = stdout().lock();
    if json {
        io::line(&mut out, &serde_json::to_string_pretty(value)?)?;
    } else {
        io::written(render(&mut out, value))?;
    }
    Ok(())
}

pub(super) fn list(catalog: &Catalog, json: bool) -> Result<()> {
    if json {
        io::line(&mut stdout(), &catalog.inspect(Some("workflow"), None)?.to_string())?;
    } else {
        let mut out = stdout().lock();
        io::written(
            catalog
                .workflows
                .iter()
                .try_for_each(|flow| writeln!(out, "{:<18} {}", flow.id, text(&flow.description))),
        )?;
    }
    Ok(())
}

fn heading(out: &mut dyn Write, header: &RunHeader) -> Written<()> {
    write!(out, "#{}  {} ({})  {}", header.id, header.name, header.mode, header.status)
}

pub(super) fn runs(out: &mut dyn Write, history: &[RunSummary]) -> Written<()> {
    if history.is_empty() {
        writeln!(out, "No runs. Choose a workflow with stopslop workflow list.")?;
    }
    for run in history {
        heading(out, &run.header)?;
        let request = text(&run.header.request);
        writeln!(out, "  {}/{} stages  {}  {request}", run.completed, run.total, run.stage)?;
    }
    Ok(())
}

pub(super) fn run(out: &mut dyn Write, run: &Run) -> Written<()> {
    heading(out, &run.header)?;
    writeln!(out, "  {}", text(&run.header.request))?;
    if let Some(previous) = run.previous_run {
        writeln!(out, "Revised from run #{previous}")?;
    }
    let run_active = run.header.status == "active";
    for item in &run.stages {
        stage(out, item, run_active)?;
    }
    review(out, run)
}

fn stage(out: &mut dyn Write, stage: &StageState, run_active: bool) -> Written<()> {
    writeln!(out, "\n{}  {}  {}", stage.position, stage.name, stage.status)?;
    for item in &stage.assignments {
        assignment(out, item)?;
    }
    if run_active && stage.status == "active" {
        writeln!(out, "  stopslop workflow brief <ASSIGNMENT>")?;
        writeln!(out, "  stopslop workflow claim <ASSIGNMENT> <AGENT>")?;
        if stage.consolidation == Consolidation::Compare {
            writeln!(out, "  Coordinator claim requires --select <GROUP>.")?;
        }
    }
    Ok(())
}

fn review(out: &mut dyn Write, run: &Run) -> Written<()> {
    if run.header.status == "review"
        && run.header.mode == "full"
        && let Some(snapshot) = run.stages.last().and_then(|stage| stage.snapshot.as_ref())
    {
        writeln!(out, "\nReview with stopslop workflow diff {}", run.header.id)?;
        writeln!(out, "Owner only    stopslop workflow apply {} {snapshot}", run.header.id)?;
    }
    Ok(())
}

fn assignment(out: &mut dyn Write, item: &Assignment) -> Written<()> {
    let agent = text(item.agent.as_deref().unwrap_or_default());
    writeln!(out, "  {}  {}  {}  {agent}", item.id, item.name, item.status)?;
    for task in &item.tasks {
        let Some(attempt) = task.attempts.last() else {
            break;
        };
        submission(out, task, attempt)?;
    }
    Ok(())
}

fn submission(out: &mut dyn Write, task: &TaskState, attempt: &Submission) -> Written<()> {
    writeln!(out, "    {}  {}  {}", task.position, task.alias, attempt.verdict)?;
    if attempt.verdict != "passed" {
        writeln!(out, "    {}", attempt.verification)?;
    }
    for output in &attempt.outputs {
        writeln!(
            out,
            "    {} ({})  stopslop workflow output {}",
            output.name, output.kind, output.id
        )?;
    }
    Ok(())
}

pub(super) fn preview(out: &mut dyn Write, preview: &StagePreview) -> Written<()> {
    writeln!(out, "{}", text(&preview.scope))?;
    for item in &preview.assignments {
        writeln!(
            out,
            "\n{}  {}  {}  {}",
            item.group,
            item.position,
            item.task.id,
            text(&item.objective)
        )?;
        writeln!(out, "{}\n{}", text(&item.task.instructions), text(&item.task.done))?;
    }
    Ok(())
}

pub(super) fn brief(brief: &Brief, json: bool, link: &mut Target) -> Result<()> {
    link.run = Some(brief.run);
    link.position = i64::try_from(brief.current.position).ok();
    display(brief, json, instructions)
}

fn inputs(out: &mut dyn Write, brief: &Brief) -> Written<()> {
    writeln!(
        out,
        "Run #{}  {}  assignment {}  position {}",
        brief.run, brief.stage, brief.assignment, brief.current.position
    )?;
    writeln!(out, "{}\n{}", text(&brief.request), text(&brief.objective))?;
    for (name, input) in &brief.inputs {
        writeln!(out, "{name} ({} bytes)  stopslop workflow output {}", input.size, input.id)?;
    }
    Ok(())
}

pub(super) fn proposal(out: &mut dyn Write, brief: &Brief, digest: &str) -> Written<()> {
    inputs(out, brief)?;
    writeln!(out, "Approve the reviewed inputs for {} with digest {digest}?", brief.current.task.id)
}

fn instructions(out: &mut dyn Write, brief: &Brief) -> Written<()> {
    inputs(out, brief)?;
    if let Some(review) = &brief.coordination {
        coordination(out, review)?;
    }
    workspace(out, &brief.workspace)?;
    task(out, &brief.current)?;
    next_action(out, brief)
}

fn coordination(out: &mut dyn Write, review: &workflow::Coordination) -> Written<()> {
    writeln!(out, "Strategy  {:?}", review.strategy)?;
    if let Some(selected) = &review.selected {
        writeln!(out, "Selected  {}", text(selected))?;
    }
    for (name, id) in &review.groups {
        writeln!(out, "Group  {}  assignment {id}", text(name))?;
    }
    for (key, reason) in &review.omitted {
        writeln!(out, "Omitted  {key}  {}", text(reason))?;
    }
    Ok(())
}

fn workspace(out: &mut dyn Write, workspace: &Workspace) -> Written<()> {
    if let Some(path) = &workspace.worktree {
        writeln!(out, "Checkout  {}", text(path))?;
    }
    if !workspace.scope.is_empty() {
        writeln!(out, "Scope  {}", text(&workspace.scope.join(", ")))?;
    }
    for path in &workspace.conflicts {
        writeln!(out, "Conflict  {}", text(path))?;
    }
    Ok(())
}

fn task(out: &mut dyn Write, current: &TaskBrief) -> Written<()> {
    let task = &current.task;
    writeln!(
        out,
        "\n{}  {}\n{}\n{}",
        task.id,
        text(&task.description),
        text(&task.instructions),
        text(&task.done)
    )?;
    for skill in &current.skills {
        writeln!(out, "\n{}\n{}", skill.id, text(&skill.body))?;
    }
    writeln!(out, "\n{}", text(&current.instruction))
}

fn next_action(out: &mut dyn Write, brief: &Brief) -> Written<()> {
    let task = &brief.current.task;
    if let Some(digest) = &brief.current.approval {
        writeln!(out, "Owner only    stopslop workflow approve {} {digest}", brief.assignment)
    } else if task.id == "evaluate/consolidation" {
        writeln!(out, "stopslop workflow consolidate --help")
    } else {
        for (name, output) in &task.outputs {
            writeln!(out, "{name}  {}", serde_json::to_string(output)?)?;
        }
        writeln!(out, "stopslop workflow submit --help")
    }
}

pub(super) fn page(page: &Page, json: bool) -> Result<()> {
    if json {
        io::line(&mut stdout(), &serde_json::to_string_pretty(page)?)?;
        return Ok(());
    }
    let mut out = stdout().lock();
    if out.is_terminal() {
        io::line(&mut out, &text(&page.text))?;
    } else {
        io::written(out.write_all(page.text.as_bytes()))?;
    }
    drop(out);
    if let Some(offset) = page.next {
        io::line(&mut stderr(), &format!("Continue with the same options and --offset {offset}."))?;
    }
    Ok(())
}

pub(super) fn forgotten(run: i64, json: bool) -> Result<()> {
    let message = if json {
        serde_json::json!({"forgotten": run}).to_string()
    } else {
        format!("Discarded run #{run}.")
    };
    io::line(&mut stdout(), &message)?;
    Ok(())
}
