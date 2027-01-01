use crate::{
    Annotations, Docs, Tool,
    activity::{Journal, Origin, Target},
    architecture::Inquiry,
    catalog::Operation,
    design::Design,
    scope::{Projects, Scope},
    search::{Lookup, Search},
    tool::MOST_BYTES,
};
use anyhow::Result;
use download::Cache;
use index::{CodePage, Navigation, Navigator};
use serde_json::{Map, Value};
use std::{
    path::{Path, PathBuf},
    sync::LazyLock,
};
use workflow::{Definition, Project, Question};

/// MCP advertises this operation but owns its session and dispatch.
pub const UI_START: &str = "ui_start";

/// As much of `answer` as an agent has room for, in whole lines, and how much more there is: what comes first
/// matters most.
#[must_use]
pub(crate) fn fitting(answer: String) -> String {
    let (head, more) = text::shorten(&answer, MOST_BYTES);
    if head.len() == answer.len() {
        return answer;
    }
    format!(
        "{head}\n… and {more} lines more: ask for less, as of one directory, or a smaller `depth`"
    )
}

#[derive(Clone, Copy)]
enum Family {
    Code,
    Spec,
    Docs,
    Annotations,
    Design,
    Workflow,
    Catalog,
    Search,
}

impl Family {
    const fn uses_checkout(self) -> bool {
        !matches!(self, Self::Workflow)
    }
}

struct Invocation<'a> {
    tool: &'a Tool,
    family: Family,
    agent: bool,
    scope: Scope<'a>,
    arguments: Map<String, Value>,
}

// The same allowlist drives discovery and dispatch. CLI commands are never registered implicitly.
static PUBLIC: LazyLock<Vec<(Tool, Family)>> = LazyLock::new(|| {
    let mut tools = Vec::new();
    for (family, entries) in [
        (Family::Code, Tool::of::<Navigation>()),
        (Family::Spec, Tool::of::<Inquiry>()),
        (Family::Docs, Tool::of::<Docs>()),
        (Family::Annotations, Tool::of::<Annotations>()),
        (Family::Design, Tool::of::<Design>()),
        (Family::Workflow, Tool::of::<Question>()),
        (Family::Catalog, Tool::of::<Operation>()),
        (Family::Search, Tool::of::<Search>()),
    ] {
        tools.extend(entries.into_iter().map(|tool| (tool, family)));
    }
    tools
});

fn advertised_names() -> impl Iterator<Item = &'static str> {
    PUBLIC.iter().map(|(tool, _)| tool.name.as_str()).chain(std::iter::once(UI_START))
}

/// Keep editable task instructions independent of the tools available to an agent.
///
/// # Errors
/// Identifies the prose field naming a project tool. IDs and other definitions are unrestricted.
pub fn validate_task_prose(item: &Definition) -> error::Result<()> {
    let Definition::Task(task) = item else { return Ok(()) };
    [
        (Tool::DESCRIPTION, &task.description),
        ("when", &task.when),
        (crate::reply::INSTRUCTIONS, &task.instructions),
        ("done", &task.done),
        ("example", &task.example),
    ]
    .into_iter()
    .try_for_each(|(field, prose)| check_prose(field, prose))?;
    task.outputs.values().try_for_each(|output| check_prose("outputs", &output.description))
}

fn check_prose(field: &str, prose: &str) -> error::Result<()> {
    let Some(name) = named_tool(prose) else { return Ok(()) };
    Err(error::Error::invalid_argument(format!(
        "Describe the task in {field} without naming the project tool `{name}`"
    ))
    .at(field))
}

fn named_tool(prose: &str) -> Option<&'static str> {
    // Markdown editors may escape underscores in identifiers outside code spans.
    let prose = prose.replace("\\_", "_");
    text::names(&prose).find_map(|(at, word)| {
        let name = unqualified(word);
        let tool = advertised_names().find(|tool| name.eq_ignore_ascii_case(tool))?;
        let file = file_stem(&prose[..at], &prose[at + word.len()..]);
        (!file).then_some(tool)
    })
}

// Markdown emphasis and the MCP client prefix can both contain underscores.
fn unqualified(word: &str) -> &str {
    let name =
        if word.starts_with('_') && word.ends_with('_') { word.trim_matches('_') } else { word };
    name.strip_prefix("mcp__").and_then(|s| s.rsplit("__").next()).unwrap_or(name)
}

// A concrete file can have the same stem as a tool. Keep checking dotted calls.
fn file_stem(before: &str, after: &str) -> bool {
    let Some(extension) = after.strip_prefix('.') else { return false };
    if !extension.starts_with(char::is_alphanumeric) {
        return false;
    }
    let rest = extension.trim_start_matches(|c| text::is_letter(c) || matches!(c, '-' | '.'));
    before.ends_with('/') || (before.ends_with('`') && rest.starts_with('`'))
}

/// All tools, for one repository or for any.
pub struct Toolbox {
    projects: Projects,
    cache: Cache,
    navigator: Navigator,
    search: Lookup,
    /// All operations from this client share one log queue.
    pub journal: Journal,
}

impl Toolbox {
    /// That of the repository `directory` is in, or of any. Downloads are kept in `cache`.
    #[must_use]
    pub const fn new(directory: Option<PathBuf>, cache: Cache) -> Self {
        Self {
            projects: Projects::new(directory),
            cache,
            navigator: Navigator::new(),
            search: Lookup::new(),
            journal: Journal::new(Origin::Mcp),
        }
    }

    /// Bind one independent delegate to a fixed project.
    ///
    /// # Errors
    /// The project must contain the live claim made by the harness.
    pub fn assigned(directory: &Path, cache: Cache, assignment: String) -> Result<Self> {
        let root = workflow::root(directory)?;
        let mut tools = Self::new(Some(root), cache);
        tools.projects.assignment = Some(assignment);
        tools.projects.access()?;
        Ok(tools)
    }

    /// The fixed assignment, if this client is a delegate.
    #[must_use]
    pub fn assignment(&self) -> Option<&str> {
        self.projects.assignment.as_deref()
    }

    /// Every tool permitted for this client.
    #[must_use]
    pub fn tools(&self) -> Vec<Tool> {
        let Ok(access) = self.projects.access() else { return Vec::new() };
        PUBLIC
            .iter()
            .filter(|(tool, _)| access.is_none_or(|a| a.allows(&tool.name)))
            .map(|(tool, family)| self.projects.describe(tool.clone(), family.uses_checkout()))
            .collect()
    }

    /// Apply this server's repository policy to a transport-specific tool.
    #[must_use]
    pub fn scoped(&self, tool: Tool) -> Tool {
        self.projects.describe(tool, false)
    }

    /// Consume the directory argument using the same policy as discovery.
    ///
    /// # Errors
    /// Reject a missing or relative path in anywhere mode and overrides in fixed mode.
    pub fn directory(&self, arguments: &mut Map<String, Value>) -> error::Result<PathBuf> {
        if self.assignment().is_some() {
            return Err(error::Error::permission_denied("project root unavailable to delegates"));
        }
        self.projects.directory(arguments)
    }

    /// Execute an advertised tool before formatting the result for its reader.
    ///
    /// # Errors
    /// Unknown tool, invalid arguments, or a failed project operation.
    pub fn call(&self, name: &str, arguments: Map<String, Value>) -> error::Result<Value> {
        let call = self
            .resolve(name, true)
            .ok_or_else(|| error::Error::not_found(format!("unknown tool {name}")))?;
        call(arguments)
    }

    /// Resolve the HTTP tool explorer's text or serialized response before decoding arguments.
    pub fn lookup(
        &self,
        name: &str,
    ) -> Option<impl FnOnce(Map<String, Value>) -> error::Result<String> + '_> {
        let run = self.resolve(name, false)?;
        Some(move |arguments| match run(arguments)? {
            Value::String(text) => Ok(fitting(text)),
            value => Ok(value.to_string()),
        })
    }

    fn resolve(
        &self,
        name: &str,
        agent: bool,
    ) -> Option<impl FnOnce(Map<String, Value>) -> error::Result<Value> + '_> {
        let (tool, family) = PUBLIC.iter().find(|(tool, _)| tool.name == name)?;
        if self.projects.access().ok()?.is_some_and(|access| !access.allows(name)) {
            return None;
        }
        Some(move |mut arguments: Map<String, Value>| {
            if let Some(id) = self.assignment() {
                crate::delegation::bind(&tool.name, id, &mut arguments);
            }
            let (directory, assignment) =
                self.projects.select(&mut arguments, family.uses_checkout())?;
            let scope = Scope { directory: &directory, assignment: assignment.as_deref() };
            let invocation = Invocation { tool, family: *family, scope, arguments, agent };
            self.journal.record(&directory, &tool.name, |target| {
                self.dispatch(invocation, target).map_err(error::Error::from)
            })
        })
    }

    fn dispatch(&self, invocation: Invocation<'_>, target: &mut Target) -> Result<Value> {
        let Invocation { tool, family, scope, arguments, agent } = invocation;
        target.assignment = scope.assignment.and_then(|id| id.parse().ok());
        match family {
            Family::Code => {
                let query: Navigation = tool.decode(arguments)?;
                let directory = scope.resolve(false)?;
                let page = self.navigator.answer(&directory, &self.cache, query)?;
                Ok(serde_json::to_value(page)?)
            }
            Family::Spec => {
                let query: Inquiry = tool.decode(arguments)?;
                query.answer(&scope.resolve(false)?, &self.cache).map(Value::String)
            }
            Family::Docs => {
                let query: Docs = tool.decode(arguments)?;
                let write = !matches!(query, Docs::Read(_) | Docs::TemplatesRead { .. });
                let (root, run) = scope.notes(write)?;
                target.run = run;
                let answer = query.in_run(&root, run)?;
                target.link(&answer);
                Ok(answer)
            }
            Family::Annotations => {
                let query: Annotations = tool.decode(arguments)?;
                query.execute(&scope, target)
            }
            Family::Design => tool.decode::<Design>(arguments)?.answer(&scope, target),
            Family::Workflow => {
                let query = tool.decode(arguments)?;
                self.workflow(query, &scope, target, agent)
            }
            Family::Catalog => {
                let action: Operation = tool.decode(arguments)?;
                if let Operation::Save { item } = &action {
                    validate_task_prose(item)?;
                }
                let write = !matches!(action, Operation::Read { .. });
                action.answer(&scope.resolve(write)?)
            }
            Family::Search => {
                let search = tool.decode(arguments)?;
                let directory = scope.resolve(false)?;
                self.search.answer(&directory, &self.cache, search)
            }
        }
    }

    fn workflow(
        &self,
        query: Question,
        scope: &Scope<'_>,
        target: &mut Target,
        agent: bool,
    ) -> Result<Value> {
        target.question(&query);
        let claimed = matches!(query, Question::WorkflowClaim(_));
        let instructions = claimed
            || matches!(
                query,
                Question::WorkflowBrief {
                    skill: None,
                    example: None | Some(false),
                    offset: None | Some(0),
                    ..
                }
            );
        let root = workflow::root(scope.directory)?;
        let answer = if let Question::WorkflowOutput(read) = &query
            && agent
        {
            let project = Project::open(&root)?;
            if let Some(id) = scope.assignment {
                Question::delegate(&project, id)?.require_output(read.output)?;
            }
            serde_json::to_value(read.rendered(&project, crate::reply::result)?)?
        } else if let Some(id) = scope.assignment {
            let project = Project::open(&root)?;
            Question::delegate(&project, id)?.answer(query)?
        } else {
            query.answer(&root)?
        };
        if let Some(assignment) = answer[Question::ASSIGNMENT].as_str() {
            if instructions && let Some(position) = answer["position"].as_u64() {
                let markdown = crate::reply::instructions(&answer);
                workflow::InstructionHistory(&Project::open(&root)?)
                    .record(assignment, position, &markdown, claimed)?;
            }
            self.projects.remember(root, assignment);
        }
        target.run = answer["id"].as_i64().or(target.run);
        target.link(&answer);
        Ok(answer)
    }

    /// Navigate the server's fixed project, sharing the MCP index and refresh policy.
    ///
    /// # Errors
    /// Missing project binding, invalid selection or unavailable index.
    pub fn navigate(&self, query: Navigation) -> Result<CodePage> {
        self.navigator.answer(&self.directory(&mut Map::new())?, &self.cache, query)
    }
}

#[cfg(test)]
mod tests {
    use super::{MOST_BYTES, Toolbox, fitting};
    use anyhow::{Context as _, Result};
    use download::Cache;
    use error::{Error as Failure, Kind};
    use serde_json::{Value, json};

    fn rejected(tools: &Toolbox, name: &str, args: Value) -> Result<Failure> {
        let arguments = serde_json::from_value(args)?;
        let error = tools.call(name, arguments).err().context("expected rejection")?;
        Ok(error)
    }

    #[test]
    fn lookup_precedes_directory_and_argument_checks() -> Result<()> {
        let tools = Toolbox::new(None, Cache::locate()?);
        let failure = rejected(&tools, "workflow_delete", json!({}))?;
        assert_eq!(failure.kind, Kind::NotFound);
        assert_eq!(failure.message, "unknown tool workflow_delete");
        for args in [json!({}), json!({"directory": 1}), json!({"directory": "relative"})] {
            let failure = rejected(&tools, "arch_check", args)?;
            assert_eq!(failure.kind, Kind::InvalidArgument);
            assert!(failure.message.contains("directory"));
        }
        Ok(())
    }

    #[test]
    fn fixed_directory_cannot_be_overridden() -> Result<()> {
        let tools = Toolbox::new(Some(std::env::current_dir()?), Cache::locate()?);
        let failure = rejected(&tools, "arch_check", json!({"directory": null}))?;
        assert_eq!(failure.kind, Kind::PermissionDenied);
        assert!(failure.message.contains("directory"));
        Ok(())
    }

    #[test]
    fn rejected_arguments_name_missing_or_unknown_fields_without_exposing_values() -> Result<()> {
        let tools = Toolbox::new(Some(std::env::current_dir()?), Cache::locate()?);
        for (name, args, field) in [
            ("arch_check", json!({"no_run": false}), "no_run"),
            (
                "workflow_submit",
                json!({"assignment": "1", "position": 1, "note": "private"}),
                "note",
            ),
            ("docs_read", json!({"stale": "private"}), "docs_read"),
            ("code_search", json!({}), "query"),
            ("code_search", json!({"query": []}), "code_search"),
        ] {
            let failure = rejected(&tools, name, args)?;
            assert_eq!(failure.kind, Kind::InvalidArgument);
            assert!(failure.message.contains(field));
            assert!(!failure.message.contains("private"));
        }
        Ok(())
    }

    #[test]
    fn an_answer_is_cut_at_its_bytes_not_its_letters() {
        // 25,250 letters of two bytes, and the ends of lines: fewer letters than the most, more bytes.
        let answer = format!("{}\n", "é".repeat(100)).repeat(250);
        let fit = fitting(answer);
        let (head, said) = fit.rsplit_once('\n').unwrap_or_default();
        assert!(head.len() <= MOST_BYTES && head.lines().count() == 199);
        assert!(said.starts_with("… and 51 lines more"));
    }
}
