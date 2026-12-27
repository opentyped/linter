use crate::{Tool, architecture::Inquiry};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex, PoisonError},
};

use anyhow::{Context as _, Result, ensure};
use download::Cache;
use error::Kind;
use index::{CodePage, Index, Navigation};
use serde_json::{Map, Value};

/// What a tool can be told of where it is asked.
const DIRECTORY: &str = "directory";
const WHERE: &str = "The repository, or a directory in it: an absolute path";

/// How many bytes of UTF-8 an answer has at most, not letters: an agent has room for so much, and pays for it each
/// time.
const MOST_BYTES: usize = 40_000;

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
    Workflow,
}

// The same allowlist drives discovery and dispatch. CLI commands are never registered implicitly.
static PUBLIC: LazyLock<Vec<(Tool, Family)>> = LazyLock::new(|| {
    let mut tools = Vec::new();
    for (family, entries) in [
        (Family::Code, Tool::of::<Navigation>()),
        (Family::Spec, Tool::of::<Inquiry>()),
        (Family::Docs, Tool::of::<crate::Docs>()),
        (Family::Workflow, Tool::of::<workflow::Question>()),
    ] {
        tools.extend(entries.into_iter().map(|tool| (tool, family)));
    }
    tools
});

/// All tools, for one repository or for any.
pub struct Toolbox {
    /// Where the repository is; without it, each call has to say.
    directory: Option<PathBuf>,
    cache: Cache,
    /// Retain only the last project, including its compiled grammars.
    recent: Mutex<Option<(PathBuf, Arc<Index>)>>,
}

impl Toolbox {
    /// That of the repository `directory` is in, or of any. Downloads are kept in `cache`.
    #[must_use]
    pub const fn new(directory: Option<PathBuf>, cache: Cache) -> Self {
        Self { directory, cache, recent: Mutex::new(None) }
    }

    /// Every tool.
    #[must_use]
    pub fn tools(&self) -> Vec<Tool> {
        PUBLIC
            .iter()
            .map(|(tool, _)| {
                if self.directory.is_none() {
                    tool.clone().with(DIRECTORY, WHERE)
                } else {
                    tool.clone()
                }
            })
            .collect()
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
            let directory = self.place(arguments.remove(DIRECTORY).as_ref())?;
            self.dispatch(*family, &directory, tool, arguments).map_err(error::Error::from)
        })
    }

    fn dispatch(
        &self,
        family: Family,
        directory: &Path,
        tool: &Tool,
        arguments: Map<String, Value>,
    ) -> Result<String> {
        match family {
            Family::Code => {
                let query: Navigation = tool.decode(arguments)?;
                Ok(serde_json::to_string(&query.answer(&*self.index(directory)?)?)?)
            }
            Family::Spec => {
                let query: Inquiry = tool.decode(arguments)?;
                query.answer(directory, &self.cache).map(fitting)
            }
            Family::Docs => {
                let query: crate::Docs = tool.decode(arguments)?;
                Ok(serde_json::to_string(&query.answer(directory)?)?)
            }
            Family::Workflow => {
                let query: workflow::Question = tool.decode(arguments)?;
                Ok(serde_json::to_string(&query.answer(directory)?)?)
            }
        }
    }

    /// Navigate the server's fixed project, sharing the MCP index and refresh policy.
    ///
    /// # Errors
    /// Missing project binding, invalid selection or unavailable index.
    pub fn navigate(&self, query: Navigation) -> Result<CodePage> {
        query.answer(&*self.index(&self.place(None)?)?)
    }

    /// The index of the repository `directory` is in, as its code is now.
    fn index(&self, directory: &Path) -> Result<Arc<Index>> {
        let mut recent = self.recent.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((path, index)) = recent.as_ref()
            && path == directory
            && !index.has_moved()
        {
            index.refresh()?;
            return Ok(Arc::clone(index));
        }
        let index = Arc::new(Index::open(directory, &self.cache)?);
        *recent = Some((directory.to_owned(), Arc::clone(&index)));
        drop(recent);
        Ok(index)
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
