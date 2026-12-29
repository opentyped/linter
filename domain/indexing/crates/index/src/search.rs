//! Run a search against one index snapshot. Results support both JSON and terminal output.

mod affected;
mod calls;
mod consumers;
mod declarations;
mod defaults;
mod explore;
mod find;
mod impact;
mod output;
mod show;
mod status;
mod subject;

use std::fmt::{self, Display, Formatter};

use anyhow::{Result, ensure};
use clap::Subcommand;
use error::Kind;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use store::{Declaration as Indexed, Directory};

use crate::Index;
use affected::affected;
use explore::explore;
use find::find;
use show::show;

pub use affected::Suite;
pub use calls::{Callee, Caller};
pub use consumers::{Consumer, Consumers};
pub use declarations::{Declaration, Declarations};
pub use explore::Exploration;
pub use impact::Impact;
pub use show::Detail;
pub use status::Status;
use subject::Subject;

/// A code search. Qualify ambiguous selections with `path:name` or `path:line`.
#[derive(Clone, Debug, Subcommand, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Query {
    /// Answer a question about the code in one go: the code it is about, by file, how that hangs
    /// together, and what uses it. Query this first, instead of searching and reading files one by one.
    Explore {
        /// The question in plain words, or the names of what it is about.
        question: String,
        /// How many things to show.
        #[arg(long, default_value_t = defaults::ranking())]
        #[serde(default = "defaults::ranking")]
        #[schemars(range(min = 1))]
        max: u32,
    },
    /// List what is about a question, the most first, each in one line.
    About {
        /// The question, in plain words.
        question: String,
        /// How many to list.
        #[arg(long, default_value_t = defaults::ranking())]
        #[serde(default = "defaults::ranking")]
        #[schemars(range(min = 1))]
        max: u32,
    },
    /// List what is called so.
    Find {
        /// A name or a part of one; `*` is any text.
        name: String,
        /// How many to list.
        #[arg(long, default_value_t = defaults::matches())]
        #[serde(default = "defaults::matches")]
        #[schemars(range(min = 1))]
        max: u32,
    },
    /// List what is like something: ask before writing another, and to find what could be one.
    Like {
        /// A path, a name, `Type.name`, `path:name` or `path:line`.
        name: String,
        /// How many to list.
        #[arg(long, default_value_t = defaults::ranking())]
        #[serde(default = "defaults::ranking")]
        #[schemars(range(min = 1))]
        max: u32,
    },
    /// Show a declaration, its dependencies and callers, or an indexed text file.
    /// Includes current annotations and the source revision.
    Show {
        /// A path, a name, `Type.name`, `path:name` or `path:line`. If no declaration starts there,
        /// `path:line` shows just that line.
        name: String,
    },
    /// List what a file declares, each in one line.
    Outline {
        /// Its path.
        file: String,
    },
    /// List the files in a directory, or all.
    Files {
        /// The directory, by its path.
        #[arg(default_value_t = defaults::within())]
        #[serde(default = "defaults::within")]
        within: String,
    },
    /// Say what uses something: where that is certain, and what may, by its name alone.
    Callers {
        /// A path, a name, `Type.name`, `path:name` or `path:line`.
        name: String,
    },
    /// Say what something uses.
    Callees {
        /// A path, a name, `Type.name`, `path:name` or `path:line`.
        name: String,
    },
    /// Say how far a change of something goes: what uses it, what uses that, and so on. Query before
    /// changing what others may use.
    Impact {
        /// A path, a name, `Type.name`, `path:name` or `path:line`.
        name: String,
        /// By how many uses.
        #[arg(long, default_value_t = defaults::depth())]
        #[serde(default = "defaults::depth")]
        depth: u32,
    },
    /// List the files with tests that changes of these files may break. Of one that is gone, ask before you
    /// remove it.
    Affected {
        /// Their paths.
        #[arg(required = true)]
        files: Vec<String>,
    },
    /// List what nothing uses: what is declared, and whose name is written nowhere else. What a program starts
    /// with, what others take from here and what the language or a framework calls is listed too: look before you
    /// remove one.
    Unused {
        /// In which directory or file, by its path; everywhere without one.
        #[arg(default_value_t = defaults::within())]
        #[serde(default = "defaults::within")]
        within: String,
    },
    /// Say what is indexed.
    Status {},
}

impl Query {
    /// Resolve all selections and references against one snapshot.
    ///
    /// # Errors
    ///
    /// Returns an error for missing or ambiguous selections and unreadable index data.
    pub fn run(&self, index: &Index) -> Result<SearchResult> {
        if let Self::Explore { max, .. }
        | Self::About { max, .. }
        | Self::Find { max, .. }
        | Self::Like { max, .. } = self
        {
            ensure!(*max > 0, Kind::InvalidArgument.message("max must be at least 1"));
        }
        let _snapshot = crate::lock::Lock::read(&index.storage)?;
        let named = |name: &str| Subject::named(index, name);
        let list = |found: &[Indexed]| SearchResult::Declarations(found.into());
        let directory = |path: &str| index.root.existing(path).map(Directory::from);
        let declarations = index.store.declarations();
        Ok(match self {
            Self::Explore { question, max } => {
                SearchResult::Exploration(explore(index, &about(index, question, *max)?)?)
            }
            Self::About { question, max } => {
                let hits = about(index, question, max.saturating_add(1))?;
                SearchResult::Declarations(Declarations::first(&hits, *max as usize))
            }
            Self::Find { name, max } => SearchResult::Declarations(find(index, name, *max)?),
            Self::Like { name, max } => {
                let hits = named(name)?.like(max.saturating_add(1) as usize)?;
                SearchResult::Declarations(Declarations::first(&hits, *max as usize))
            }
            Self::Show { name } => SearchResult::Detail(Box::new(show(index, name)?)),
            Self::Outline { file } => {
                let found = declarations.find_outline(&index.root.existing(file)?)?;
                ensure!(
                    !found.is_empty(),
                    Kind::NotFound.message(format!("nothing is declared in {file}"))
                );
                list(&found)
            }
            Self::Files { within } => {
                let found = index.store.files().find_under(&directory(within)?)?;
                SearchResult::Paths(found.into_iter().map(|file| file.path).collect())
            }
            Self::Callers { name } => SearchResult::Callers(named(name)?.callers()?),
            Self::Callees { name } => SearchResult::Callees { callees: named(name)?.callees()? },
            Self::Impact { name, depth } => SearchResult::Impact(named(name)?.impact(*depth)?),
            Self::Affected { files } => SearchResult::TestFiles(affected(index, files)?),
            Self::Unused { within } => list(&declarations.find_unused(&directory(within)?)?),
            Self::Status {} => SearchResult::Summary(Status::read(index)?),
        })
    }
}

/// The `max` things that `question` is most about.
fn about(index: &Index, question: &str, max: u32) -> Result<Vec<Indexed>> {
    let found = index.about(question, max as usize)?;
    ensure!(
        !found.is_empty(),
        Kind::NotFound.message("nothing here is about that: ask in other words")
    );
    Ok(found)
}

/// Command-specific results serialized without an enum tag.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum SearchResult {
    /// Matching declarations, including a truncation notice when needed.
    Declarations(Declarations),
    /// Selected source with its callers, dependencies and notes.
    Detail(Box<Detail>),
    /// Ranked excerpts grouped by file.
    Exploration(Exploration),
    /// Confirmed and possible callers.
    Callers(Consumers<Caller>),
    /// Resolved dependencies.
    Callees {
        /// What it uses, where that is known.
        #[serde(rename = "sure")]
        callees: Vec<Callee>,
    },
    /// Transitive dependents by distance.
    Impact(Impact),
    /// Test files affected by changes to the selected files.
    TestFiles(Consumers<Suite>),
    /// Indexed file paths.
    Paths(Vec<String>),
    /// Index size, languages and model availability.
    Summary(Status),
}

impl Display for SearchResult {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Declarations(declarations) => declarations.fmt(f),
            Self::Detail(detail) => detail.fmt(f),
            Self::Exploration(exploration) => exploration.fmt(f),
            Self::Callers(callers) => callers.fmt(f),
            Self::Callees { callees } => output::lines(f, callees),
            Self::Impact(impact) => impact.fmt(f),
            Self::TestFiles(tests) => tests.fmt(f),
            Self::Paths(paths) => paths.iter().try_for_each(|path| writeln!(f, "{path}")),
            Self::Summary(status) => status.fmt(f),
        }
    }
}
