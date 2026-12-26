use crate::{Tool, architecture::Inquiry};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex, PoisonError},
};

use anyhow::{Context as _, Result, bail, ensure};
use download::Cache;
use index::Index;
use index::Navigation;
use serde_json::{Map, Value, json};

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
    /// Those that were asked: what searches them is read once.
    indexes: Mutex<BTreeMap<PathBuf, Arc<Index>>>,
}

impl Toolbox {
    /// That of the repository `directory` is in, or of any. Downloads are kept in `cache`.
    #[must_use]
    pub const fn new(directory: Option<PathBuf>, cache: Cache) -> Self {
        Self { directory, cache, indexes: Mutex::new(BTreeMap::new()) }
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
    pub fn call(&self, name: &str, mut arguments: Map<String, Value>) -> Result<String> {
        let Some((_, family)) = PUBLIC.iter().find(|(tool, _)| tool.name == name) else {
            bail!("unknown tool {name}");
        };
        let directory = self.place(arguments.remove(DIRECTORY).as_ref())?;
        let call = json!({name:arguments});
        self.dispatch(*family, &directory, call)
    }

    fn dispatch(&self, family: Family, directory: &Path, call: Value) -> Result<String> {
        match family {
            Family::Code => {
                let query: Navigation = serde_json::from_value(call)?;
                query.answer(&*self.index(directory)?)
            }
            Family::Spec => {
                let query: Inquiry = serde_json::from_value(call)?;
                query.answer(directory, &self.cache).map(fitting)
            }
            Family::Docs => {
                let query: crate::Docs = serde_json::from_value(call)?;
                Ok(serde_json::to_string(&query.answer(directory)?)?)
            }
            Family::Workflow => {
                let query: workflow::Question = serde_json::from_value(call)?;
                Ok(serde_json::to_string(&query.answer(directory)?)?)
            }
        }
    }

    /// The index of the repository `directory` is in, as its code is now.
    fn index(&self, directory: &Path) -> Result<Arc<Index>> {
        let mut indexes = self.indexes.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(index) = indexes.get(directory).filter(|index| !index.has_moved()) {
            index.refresh()?;
            return Ok(Arc::clone(index));
        }
        let index = Arc::new(Index::open(directory, &self.cache)?);
        indexes.insert(directory.to_owned(), Arc::clone(&index));
        drop(indexes);
        Ok(index)
    }

    /// The directory a call `said`, or else the one this is for.
    fn place(&self, said: Option<&Value>) -> Result<PathBuf> {
        let Some(said) = said else {
            let own = self.directory.clone();
            return own.context("which repository? `directory` is its absolute path");
        };
        ensure!(self.directory.is_none(), "directory is fixed by the server");
        let said = PathBuf::from(said.as_str().context("`directory` is a path")?);
        ensure!(said.is_absolute(), "`{}` is not an absolute path", said.display());
        Ok(said)
    }
}

#[cfg(test)]
mod tests {
    use super::{MOST_BYTES, fitting};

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
