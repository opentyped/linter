//! Render command results without exposing terminal formatting to the domain packages.
use index::search::SearchResult;
use io::terminal_text as text;
use itertools::Itertools;
use serde::Serialize;
use serde_json::Value;
use std::io::{ErrorKind, Result as Written, Write, stdout};
use store::{
    annotations::{Annotation, Scope, SourceRange},
    embedding::Cluster,
};
use toolbox::AnnotationReply;
use workflow::{
    Assignment, Brief, Consolidation, Coordination, Run, RunHeader, RunSummary, StagePreview,
    TaskBrief, Workspace,
};

/// A command result with a terminal view and a pretty-printed JSON form.
pub(super) trait Render {
    fn render(&self, out: &mut dyn Write) -> Written<()>;

    fn display(&self, json: bool) -> anyhow::Result<()>
    where
        Self: Serialize,
    {
        let mut out = stdout().lock();
        if json {
            io::line(&mut out, &serde_json::to_string_pretty(self)?)?;
        } else {
            io::written(self.render(&mut out))?;
        }
        Ok(())
    }
}

impl Render for command::Output {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        writeln!(out, "{}", self.to_string().trim_end())
    }
}

impl Render for SearchResult {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        writeln!(out, "{}", text(&self.to_string()).trim_end())
    }
}

impl Render for [Cluster] {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        if self.is_empty() {
            return writeln!(out, "No embedded texts.");
        }
        let summary = self.iter().filter_map(representative).join("\n");
        writeln!(out, "{}", text(&summary).trim_end())
    }
}

fn representative(group: &Cluster) -> Option<String> {
    let first = group.members.first()?;
    let label = first.sources.first().map_or_else(String::new, location);
    let mut text =
        Itertools::intersperse(first.content.split_whitespace(), " ").flat_map(str::chars);
    let excerpt: String = text.by_ref().take(80).collect();
    let more = if text.next().is_some() { "…" } else { "" };
    let excerpt = excerpt.trim_end();
    Some(format!("{}  size={}  {label}  {excerpt}{more}", group.id, group.size))
}

fn location(source: &Value) -> String {
    let field = |key: &str| source[key].as_str().unwrap_or_default();
    match field("kind") {
        "catalog" => format!("{} {}", field("catalog_kind"), field("id")),
        "document" => format!("document {}", field("id")),
        "annotation" => format!("annotation {} at {}", field("id"), field("path")),
        _ => format!("{}:{}", field("path"), source["start"]),
    }
}

impl Render for AnnotationReply {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        match self {
            Self::Page { annotations, next } => {
                if annotations.is_empty() {
                    writeln!(out, "No matching annotations.")?;
                }
                for item in annotations {
                    item.render(out)?;
                }
                if let Some(next) = next {
                    writeln!(out, "Continue with the same filters and --offset {next}.")?;
                    writeln!(
                        out,
                        "After edits or deletions, restart without --offset to avoid skipping notes."
                    )?;
                }
                Ok(())
            }
            Self::Item(item) => item.render(out),
            Self::Target(target) => writeln!(out, "{}", target.source_revision),
            Self::Deleted { id } => writeln!(out, "Deleted annotation #{id}."),
        }
    }
}

impl Render for Annotation {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        let content = &self.content;
        let stale = if self.stale { " (stale)" } else { "" };
        write!(out, "#{}  ", content.id)?;
        content.range.render(out)?;
        write!(out, "  [{}]{stale}", content.group)?;
        if let Some(run) = content.workflow_id {
            write!(out, "  workflow #{run}")?;
        }
        writeln!(out, "\n{}", io::terminal_text(&content.note))?;
        writeln!(out, "Revision {}", self.revision)
    }
}

impl Render for SourceRange {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        write!(out, "{}", self.path)?;
        match self.scope {
            Scope::Lines => {
                let start = self.start_line.ok_or(ErrorKind::InvalidData)?;
                write!(out, ":{start}")?;
                if let Some(end) = self.end_line
                    && end != start
                {
                    write!(out, "-{end}")?;
                }
            }
            Scope::File => {}
            Scope::Directory => write!(out, "/")?,
        }
        Ok(())
    }
}

impl Render for RunHeader {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        write!(out, "#{}  {} ({})  {}", self.id, self.name, self.mode, self.status)
    }
}

impl Render for [RunSummary] {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        if self.is_empty() {
            writeln!(out, "No runs. Choose a workflow with stopslop workflow list.")?;
        }
        for run in self {
            run.header.render(out)?;
            let request = text(&run.header.request);
            writeln!(out, "  {}/{} stages  {}  {request}", run.completed, run.total, run.stage)?;
        }
        Ok(())
    }
}

impl Render for Run {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        self.header.render(out)?;
        writeln!(out, "  {}", text(&self.header.request))?;
        if let Some(previous) = self.previous_run {
            writeln!(out, "Revised from run #{previous}")?;
        }
        let run_active = self.header.status == "active";
        for stage in &self.stages {
            writeln!(out, "\n{}  {}  {}", stage.position, stage.name, stage.status)?;
            for item in &stage.assignments {
                item.render(out)?;
            }
            if run_active && stage.status == "active" {
                writeln!(out, "  stopslop workflow brief <ASSIGNMENT>")?;
                writeln!(out, "  stopslop workflow claim <ASSIGNMENT> <AGENT>")?;
                if stage.consolidation == Consolidation::Compare {
                    writeln!(out, "  Coordinator claim requires --select <GROUP>.")?;
                }
            }
        }
        if self.header.status == "review"
            && self.header.mode == "full"
            && let Some(snapshot) = self.stages.last().and_then(|stage| stage.snapshot.as_ref())
        {
            writeln!(out, "\nReview with stopslop workflow diff {}", self.header.id)?;
            writeln!(out, "Owner only    stopslop workflow apply {} {snapshot}", self.header.id)?;
        }
        Ok(())
    }
}

impl Render for Assignment {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        let agent = text(self.agent.as_deref().unwrap_or_default());
        writeln!(out, "  {}  {}  {}  {agent}", self.id, self.name, self.status)?;
        for task in &self.tasks {
            let Some(attempt) = task.attempts.last() else {
                break;
            };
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
        }
        Ok(())
    }
}

impl Render for StagePreview {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        writeln!(out, "{}", text(&self.scope))?;
        for item in &self.assignments {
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
}

pub(super) fn inputs(out: &mut dyn Write, brief: &Brief) -> Written<()> {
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

impl Render for Brief {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        inputs(out, self)?;
        if let Some(review) = &self.coordination {
            review.render(out)?;
        }
        self.workspace.render(out)?;
        self.current.render(out)?;
        let task = &self.current.task;
        if let Some(digest) = &self.current.approval {
            writeln!(out, "Owner only    stopslop workflow approve {} {digest}", self.assignment)
        } else if task.id == "evaluate/consolidation" {
            writeln!(out, "stopslop workflow consolidate --help")
        } else {
            for (name, output) in &task.outputs {
                writeln!(out, "{name}  {}", serde_json::to_string(output)?)?;
            }
            writeln!(out, "stopslop workflow submit --help")
        }
    }
}

impl Render for Coordination {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        writeln!(out, "Strategy  {:?}", self.strategy)?;
        if let Some(selected) = &self.selected {
            writeln!(out, "Selected  {}", text(selected))?;
        }
        for (name, id) in &self.groups {
            writeln!(out, "Group  {}  assignment {id}", text(name))?;
        }
        for (key, reason) in &self.omitted {
            writeln!(out, "Omitted  {key}  {}", text(reason))?;
        }
        Ok(())
    }
}

impl Render for Workspace {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        if let Some(path) = &self.worktree {
            writeln!(out, "Checkout  {}", text(path))?;
        }
        if !self.scope.is_empty() {
            writeln!(out, "Scope  {}", text(&self.scope.join(", ")))?;
        }
        for path in &self.conflicts {
            writeln!(out, "Conflict  {}", text(path))?;
        }
        Ok(())
    }
}

impl Render for TaskBrief {
    fn render(&self, out: &mut dyn Write) -> Written<()> {
        let task = &self.task;
        writeln!(
            out,
            "\n{}  {}\n{}\n{}",
            task.id,
            text(&task.description),
            text(&task.instructions),
            text(&task.done)
        )?;
        for skill in &self.skills {
            writeln!(out, "\n{}\n{}", skill.id, text(&skill.body))?;
        }
        writeln!(out, "\n{}", text(&self.instruction))
    }
}
