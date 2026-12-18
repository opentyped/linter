use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
};

use anyhow::{Context as _, Result, bail, ensure};
use command::Command;
use index::{Index, Query};
use serde_json::{Map, Value, json};
use source::Cache;
use team::Question;

use crate::tool::Tool;

/// What a tool can be told of where it is asked.
const DIRECTORY: &str = "directory";
const WHERE: &str = "The repository, or a directory in it: an absolute path";

/// How many letters an answer has at most: an agent has room for so much, and pays for it each time.
const MOST: usize = 40_000;

/// As much of `answer` as an agent has room for, in whole lines, and how much more there is: what comes first
/// matters most.
#[must_use]
pub(crate) fn fitting(answer: String) -> String {
    if answer.len() <= MOST {
        return answer;
    }
    let end = answer.floor_char_boundary(MOST);
    let end = answer[..end].rfind('\n').unwrap_or(end);
    let more = answer[end..].lines().filter(|line| !line.is_empty()).count();
    format!(
        "{}\n… and {more} lines more: ask for less, as of one directory, or a smaller `depth`",
        &answer[..end]
    )
}

/// All tools, for one repository or for any.
pub(crate) struct Toolbox {
    /// Where the repository is; without it, each call has to say.
    directory: Option<PathBuf>,
    cache: Cache,
    /// Those that were asked: what searches them is read once.
    indexes: Mutex<BTreeMap<PathBuf, Arc<Index>>>,
}

impl Toolbox {
    /// That of the repository `directory` is in, or of any. Downloads are kept in `cache`.
    #[must_use]
    pub(crate) const fn new(directory: Option<PathBuf>, cache: Cache) -> Self {
        Self { directory, cache, indexes: Mutex::new(BTreeMap::new()) }
    }

    /// Every tool.
    #[must_use]
    pub(crate) fn tools(&self) -> Vec<Tool> {
        let commands = Tool::of::<Command>().into_iter().filter_map(|tool| tool.offered(decides));
        let mut all: Vec<Tool> =
            Tool::of::<Query>().into_iter().chain(commands).chain(Tool::of::<Question>()).collect();
        if self.directory.is_none() {
            all = all.into_iter().map(|tool| tool.with(DIRECTORY, WHERE)).collect();
        }
        all
    }

    /// What the tool called `name` answers to `arguments`.
    ///
    /// # Errors
    ///
    /// When there is none, it does not take those, or it cannot do it.
    pub(crate) fn call(&self, name: &str, arguments: Map<String, Value>) -> Result<String> {
        self.answer(name, arguments).map(fitting)
    }

    fn answer(&self, name: &str, mut arguments: Map<String, Value>) -> Result<String> {
        let said = arguments.remove(DIRECTORY);
        let has = |tools: &[Tool]| tools.iter().any(|tool| tool.name == name);
        // As each of them is read: what it is by its name, and in that what it takes.
        let call = json!({ name: arguments });
        if has(&Tool::of::<Command>()) {
            // What is for the person is refused whatever repository it is asked of.
            let command: Command = serde_json::from_value(call)?;
            if let Some(decision) = command.decision() {
                bail!("`{decision}` is for the person to decide: ask them");
            }
            return Ok(command.run(&self.place(said.as_ref())?, &self.cache)?.to_string());
        }
        let directory = self.place(said.as_ref())?;
        if has(&Tool::of::<Query>()) {
            let query: Query = serde_json::from_value(call)?;
            return Ok(query.answer(&*self.index(&directory)?)?.to_string());
        }
        if has(&Tool::of::<Question>()) {
            return serde_json::from_value::<Question>(call)?.answer(&directory, &self.cache);
        }
        bail!("there is no tool `{name}`")
    }

    /// The index of the repository `directory` is in, as its code is now.
    fn index(&self, directory: &Path) -> Result<Arc<Index>> {
        let mut indexes = self.indexes.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(index) = indexes.get(directory).filter(|index| index.is_at_home()) {
            index.sync()?;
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
        let said = PathBuf::from(said.as_str().context("`directory` is a path")?);
        ensure!(said.is_absolute(), "`{}` is not an absolute path", said.display());
        Ok(said)
    }
}

/// Whether `call`, a command with its arguments as an agent writes it, is for the person to decide.
fn decides(call: Value) -> bool {
    let command = serde_json::from_value::<Command>(call);
    command.ok().and_then(|command| command.decision()).is_some()
}
