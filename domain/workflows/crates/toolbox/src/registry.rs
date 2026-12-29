use crate::{
    Tool,
    activity::{Journal, Origin, Target},
    architecture::Inquiry,
    catalog::Operation,
    search::{Lookup, Search},
    tool::MOST_BYTES,
};
use std::{
    path::{Path, PathBuf},
    sync::LazyLock,
};

use anyhow::{Context as _, Result, ensure};
use download::Cache;
use error::Kind;
use index::{CodePage, Navigation, Navigator};
use serde_json::{Map, Value};
use workflow::{Definition, Question};

/// What a tool can be told of where it is asked.
const DIRECTORY: &str = "directory";
const WHERE: &str = "The repository, or a directory in it: an absolute path";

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
    Workflow,
    Catalog,
    Search,
}

struct Invocation<'a> {
    tool: &'a Tool,
    family: Family,
    directory: &'a Path,
    arguments: Map<String, Value>,
}

// The same allowlist drives discovery and dispatch. CLI commands are never registered implicitly.
static PUBLIC: LazyLock<Vec<(Tool, Family)>> = LazyLock::new(|| {
    let mut tools = Vec::new();
    for (family, entries) in [
        (Family::Code, Tool::of::<Navigation>()),
        (Family::Spec, Tool::of::<Inquiry>()),
        (Family::Docs, Tool::of::<crate::Docs>()),
        (Family::Annotations, Tool::of::<crate::Annotations>()),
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
        ("goal", &task.goal),
        ("done", &task.done),
        ("example", &task.example),
    ]
    .into_iter()
    .try_for_each(|(field, prose)| check_prose(field, prose))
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
    /// Where the repository is; without it, each call has to say.
    directory: Option<PathBuf>,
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
            directory,
            cache,
            navigator: Navigator::new(),
            search: Lookup::new(),
            journal: Journal::new(Origin::Mcp),
        }
    }

    /// Every tool.
    #[must_use]
    pub fn tools(&self) -> Vec<Tool> {
        PUBLIC.iter().map(|(tool, _)| self.scoped(tool.clone())).collect()
    }

    /// Apply this server's repository policy to a transport-specific tool.
    #[must_use]
    pub fn scoped(&self, tool: Tool) -> Tool {
        if self.directory.is_none() { tool.with(DIRECTORY, WHERE) } else { tool }
    }

    /// Consume the directory argument using the same policy as discovery.
    ///
    /// # Errors
    /// Reject a missing or relative path in anywhere mode and overrides in fixed mode.
    pub fn directory(&self, arguments: &mut Map<String, Value>) -> error::Result<PathBuf> {
        self.place(arguments.remove(DIRECTORY).as_ref()).map_err(error::Error::from)
    }

    /// Execute exactly one advertised tool. JSON pages must never be truncated as text.
    ///
    /// # Errors
    /// Unknown tool, invalid arguments, or a failed project operation.
    pub fn call(&self, name: &str, arguments: Map<String, Value>) -> error::Result<String> {
        let call = self
            .lookup(name)
            .ok_or_else(|| error::Error::not_found(format!("unknown tool {name}")))?;
        call(arguments)
    }

    /// Resolve an advertised tool before decoding its arguments.
    pub fn lookup(
        &self,
        name: &str,
    ) -> Option<impl FnOnce(Map<String, Value>) -> error::Result<String> + '_> {
        let (tool, family) = PUBLIC.iter().find(|(tool, _)| tool.name == name)?;
        Some(move |mut arguments: Map<String, Value>| {
            let directory = self.directory(&mut arguments)?;
            let invocation = Invocation { tool, family: *family, directory: &directory, arguments };
            self.journal.record(&directory, &tool.name, |target| {
                self.dispatch(invocation, target).map_err(error::Error::from)
            })
        })
    }

    fn dispatch(&self, invocation: Invocation<'_>, target: &mut Target) -> Result<String> {
        let Invocation { tool, family, directory, arguments } = invocation;
        match family {
            Family::Code => {
                let query: Navigation = tool.decode(arguments)?;
                Ok(serde_json::to_string(&self.navigator.answer(directory, &self.cache, query)?)?)
            }
            Family::Spec => {
                let query: Inquiry = tool.decode(arguments)?;
                query.answer(directory, &self.cache).map(fitting)
            }
            Family::Docs => {
                let query: crate::Docs = tool.decode(arguments)?;
                let answer = query.answer(&workflow::root(directory)?)?;
                target.link(&answer);
                Ok(serde_json::to_string(&answer)?)
            }
            Family::Annotations => {
                let query: crate::Annotations = tool.decode(arguments)?;
                Ok(serde_json::to_string(&query.answer(&workflow::root(directory)?)?)?)
            }
            Family::Workflow => {
                let query: Question = tool.decode(arguments)?;
                match &query {
                    Question::WorkflowMark { run, position, .. } => {
                        target.run = Some(*run);
                        target.position = i64::try_from(*position).ok();
                    }
                    Question::WorkflowApply(apply) => target.run = Some(apply.run),
                    Question::WorkflowStatus { run } => target.run = *run,
                    Question::WorkflowStart(_) => {}
                }
                let answer = query.answer(directory)?;
                target.link(&answer);
                Ok(serde_json::to_string(&answer)?)
            }
            Family::Catalog => {
                let action: Operation = tool.decode(arguments)?;
                if let Operation::Save { item } = &action {
                    validate_task_prose(item)?;
                }
                Ok(serde_json::to_string(&action.answer(directory)?)?)
            }
            Family::Search => {
                let search = tool.decode(arguments)?;
                Ok(serde_json::to_string(&self.search.answer(directory, &self.cache, search)?)?)
            }
        }
    }

    /// Navigate the server's fixed project, sharing the MCP index and refresh policy.
    ///
    /// # Errors
    /// Missing project binding, invalid selection or unavailable index.
    pub fn navigate(&self, query: Navigation) -> Result<CodePage> {
        self.navigator.answer(&self.place(None)?, &self.cache, query)
    }

    /// A fixed project cannot be overridden by tool arguments.
    fn place(&self, supplied: Option<&Value>) -> Result<PathBuf> {
        match (&self.directory, supplied) {
            (Some(directory), None) => Ok(directory.clone()),
            (None, Some(value)) => absolute(value),
            (Some(_), Some(_)) => {
                Err(Kind::PermissionDenied.message("directory is fixed by the server").into())
            }
            (None, None) => Err(Kind::InvalidArgument
                .message("which repository? `directory` is its absolute path")
                .into()),
        }
    }
}

fn absolute(value: &Value) -> Result<PathBuf> {
    let path = value
        .as_str()
        .context(Kind::InvalidArgument.message("`directory` must be a path string"))?;
    ensure!(
        Path::new(path).is_absolute(),
        Kind::InvalidArgument.message("`directory` must be an absolute path")
    );
    Ok(path.into())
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
            ("workflow_apply", json!({"run": 1, "spec": "private"}), "spec"),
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
