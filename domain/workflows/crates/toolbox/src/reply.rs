//! Render one set of instructions for the MCP delegate and the local UI.
mod task;
mod text;

use self::{
    task::Task,
    text::{ASSIGNMENT, DESCRIPTION, EXAMPLE},
};
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) use text::INSTRUCTIONS;
pub use text::{Fields, Text};

/// The single document shown by the UI and sent by both MCP assignment tools.
/// The caller must pass the delegate's scoped brief.
#[must_use]
pub fn instructions(brief: &Value) -> String {
    instruction_page(brief, 0)
}

/// Bound unusually long user requests, examples or custom tasks. A normal
/// assignment fits on the first page. Byte offsets refer to the uncut Markdown.
#[must_use]
pub fn instruction_page(brief: &Value, offset: u64) -> String {
    let document = complete(brief);
    let start = usize::try_from(offset).unwrap_or(usize::MAX);
    let Some(rest) = document.get(start..).filter(|s| !s.is_empty()) else {
        return "Invalid brief offset. Read workflow_brief from the start.".into();
    };
    let end = Brief::page_end(rest);
    if end == rest.len() {
        return rest.into();
    }
    format!(
        "{}\n\n**Continued.** Read `workflow_brief` for this assignment with `offset={}` before acting. Keep any skill or example selection.",
        &rest[..end],
        start + end
    )
}

fn complete(brief: &Value) -> String {
    if let Some(skill) = brief.get("skill") {
        return skill.word("body").trim().to_owned();
    }
    if let Some(example) = brief.get("example").and_then(Value::as_str) {
        return format!("## {EXAMPLE}\n{}", example.trim());
    }
    let mut out = Text::default();
    Brief { out: &mut out }.show(brief);
    out.finish()
}

/// Render workflow data as text before splitting it into pages.
pub(crate) fn result(value: &Value) -> String {
    let mut text = Text::default();
    text.value(value);
    text.finish()
}

/// Render one catalog task with the same steps and output constraints as an assignment.
#[must_use]
pub fn task(definition: &Value) -> String {
    let mut out = Text::default();
    Task { out: &mut out }.show(definition);
    out.finish()
}

/// Show the agent's output requirements in draft and historical task previews.
///
/// # Errors
/// A task's output definition could not be serialized.
pub fn preview(mut stage: workflow::StagePreview) -> anyhow::Result<workflow::StagePreview> {
    for item in &mut stage.assignments {
        if item.markdown.is_some() || item.task.outputs.is_empty() {
            continue;
        }
        let definition = serde_json::to_value(&item.task)?;
        let mut out = Text::default();
        let mut task = Task { out: &mut out };
        task.outputs(&definition);
        task.formats(&definition);
        item.output_guide = Some(out.finish());
    }
    Ok(stage)
}

const VISIBLE: usize = 10;

struct Brief<'a> {
    out: &'a mut Text,
}

impl Brief<'_> {
    fn page_end(text: &str) -> usize {
        const BYTES: usize = 12 * 1024;
        const LINES: usize = 140;
        let end = text.floor_char_boundary(BYTES.min(text.len()));
        let chunk = &text[..end];
        if let Some((i, _)) = chunk.match_indices('\n').nth(LINES - 1) {
            return i + 1;
        }
        if end == text.len() {
            return end;
        }
        chunk.rfind('\n').filter(|i| *i > end / 2).map_or(end, |i| i + 1)
    }

    fn show(&mut self, brief: &Value) {
        let task = &brief["task"];
        self.header(brief, task);
        let instruction = brief.word("instruction");
        let (access, submit) = instruction.split_once("\n\n").unwrap_or((instruction, ""));
        self.work(brief, access);
        self.coordination(&brief["coordination"]);
        Task { out: self.out }.steps(task);
        if !submit.is_empty() {
            self.out.heading("How to submit");
            self.out.line(submit);
        }
        Task { out: self.out }.formats(task);
        if task["example"].present() {
            self.out.line(format!(
                "\nFor a worked example call `workflow_brief(assignment=\"{}\", example=true)`.",
                brief.word(ASSIGNMENT)
            ));
        }
        self.inputs(brief);
        self.skills(brief["skills"].rows());
        let request = brief.word("request");
        if Self::long(request) {
            self.out.heading("Full request");
            self.content(request);
        }
    }

    fn long(request: &str) -> bool {
        request.len() > 2_048 || request.lines().nth(12).is_some()
    }

    fn header(&mut self, brief: &Value, task: &Value) {
        let title = task["title"].as_str().unwrap_or_else(|| task.word(DESCRIPTION));
        self.out.line(format!("# {title}\n"));
        self.out.line(format!(
            "`{}` · {} · run {} · assignment {} · position {}\n",
            task.word("id"),
            brief.word("stage"),
            brief["run"],
            brief.word(ASSIGNMENT),
            brief["position"]
        ));
        if task.word(DESCRIPTION).trim_end_matches('.') != title.trim_end_matches('.') {
            self.out.line(task.word(DESCRIPTION));
        }
        let request = brief.word("request");
        if !request.is_empty() {
            self.out.heading("Run request");
            if Self::long(request) {
                self.out.line("Read the full request after the task instructions.");
            } else {
                self.content(request);
            }
        }
    }

    fn work(&mut self, brief: &Value, access: &str) {
        self.out.heading("Your scope");
        self.out.line(format!("{}\n", brief.word("objective")));
        self.out.line(access);
        self.out.field("- Owner approval required", brief.word("approval"));
        if let Some(path) = brief["worktree"].as_str() {
            self.out.line(format!("- Checkout `{path}`"));
        }
        self.out.field("- Allowed paths", &brief["scope"].plain());
        self.out.field("- Resolve conflicts", &brief["conflicts"].plain());
    }

    fn coordination(&mut self, coordination: &Value) {
        if coordination.is_null() {
            return;
        }
        self.out.heading("Coordination");
        self.out.field("- Strategy", coordination.word("strategy"));
        self.out.field("- Selected", coordination.word("selected"));
        for (group, id) in coordination["groups"].entries() {
            self.out.line(format!("- **{group}** · assignment {}", id.plain()));
        }
        for (key, reason) in coordination["omitted"].entries() {
            self.out.field(&format!("- Omitted `{key}`"), &reason.plain());
        }
    }

    fn inputs(&mut self, brief: &Value) {
        let inputs = &brief["inputs"];
        let id = brief.word(ASSIGNMENT);
        let earlier = brief["earlier_inputs"] == true;
        if !inputs.present() && !earlier {
            return;
        }
        self.out.heading("Inputs");
        let mut recent = inputs.entries().collect::<Vec<_>>();
        recent.sort_by_key(|(_, input)| std::cmp::Reverse(input["id"].as_i64()));
        self.references(&recent);
        if let Some((_, input)) = recent.first() {
            self.out.line(format!(
                "\nRead a result by number, for example `workflow_output(output={})`.",
                input["id"]
            ));
        }
        if recent.len() > VISIBLE || earlier {
            self.lookup(id, recent.len().saturating_sub(VISIBLE));
        }
    }

    fn references(&mut self, recent: &[(&str, &Value)]) {
        let mut sources = BTreeMap::<_, Vec<_>>::new();
        for &(key, input) in recent.iter().take(VISIBLE) {
            let (source, name) = key.rsplit_once('.').unwrap_or(("", key));
            let kind = match input.word("kind") {
                "data" => String::new(),
                other => format!(" ({other})"),
            };
            sources.entry(source).or_default().push(format!("`{name}` #{}{kind}", input["id"]));
        }
        for (source, names) in sources {
            self.out.line(format!(
                "- **{}** — {}",
                source
                    .replace('.', " / ")
                    .replace(" / coordinator / evaluate/consolidation", " / Lead review"),
                names.join(", ")
            ));
        }
    }

    fn lookup(&mut self, id: &str, hidden: usize) {
        let more = match hidden {
            0 => "Earlier results".to_owned(),
            1 => "One more result".to_owned(),
            n => format!("{n} more results"),
        };
        self.out.line(format!("{more} available. Search by name with `workflow_inputs(assignment=\"{id}\", query=\"…\")`."));
    }

    fn skills(&mut self, skills: &[Value]) {
        if skills.is_empty() {
            return;
        }
        self.out.heading("Skills");
        self.out.line(
            "Read an assigned skill with `workflow_brief` using the assignment and `skill` ID.\n",
        );
        for skill in skills {
            let id = skill.word("id");
            let title = skill["title"].as_str().unwrap_or_else(|| skill.word(DESCRIPTION));
            self.out.line(format!("- `{id}` — {title}"));
            if skill["preload"] == true {
                self.out.line(skill.word("body").trim());
            }
        }
    }

    /// Blind requirements and completed data outputs may be structured.
    /// Leave free text, identifiers, and verbatim source intact.
    fn content(&mut self, body: &str) {
        if body.trim_start().starts_with(['{', '['])
            && let Ok(value) = serde_json::from_str::<Value>(body)
        {
            self.out.value(&value);
        } else {
            self.out.line(body);
        }
    }
}
