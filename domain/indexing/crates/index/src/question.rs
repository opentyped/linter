//! What can be asked of an index, and how each is answered.

mod affected;
mod defaults;
mod explore;
mod find;
mod notes;
mod subject;

use anyhow::{Result, ensure};
use clap::Subcommand;
use error::Kind;
use schemars::JsonSchema;
use serde::Deserialize;
use store::{Declaration, Directory};

use subject::Subject;

use crate::{Index, answer::Answer};

/// What can be asked. Something is called by its name or its path, or, where several are called
/// so, as `path:name` or `path:line`.
#[derive(Clone, Debug, Subcommand, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Question {
    /// Answer a question about the code in one go: the code it is about, by file, how that hangs
    /// together, and what uses it. Query this first, instead of searching and reading files one by one.
    Explore {
        /// The question in plain words, or the names of what it is about.
        question: String,
        /// How many things to show.
        #[arg(long, default_value_t = defaults::ranking())]
        #[serde(default = "defaults::ranking")]
        max: u32,
    },
    /// List what is about a question, the most first, each in one line.
    About {
        /// The question, in plain words.
        question: String,
        /// How many to list.
        #[arg(long, default_value_t = defaults::ranking())]
        #[serde(default = "defaults::ranking")]
        max: u32,
    },
    /// List what is called so.
    Find {
        /// A name or a part of one; `*` is any text.
        name: String,
        /// How many to list.
        #[arg(long, default_value_t = defaults::matches())]
        #[serde(default = "defaults::matches")]
        max: u32,
    },
    /// List what is like something: ask before writing another, and to find what could be one.
    Like {
        /// A path, a name, `Type.name`, `path:name` or `path:line`.
        name: String,
        /// How many to list.
        #[arg(long, default_value_t = defaults::ranking())]
        #[serde(default = "defaults::ranking")]
        max: u32,
    },
    /// Show one thing: its code, what uses it, what it uses, and what was noted on it.
    Show {
        /// A path, a name, `Type.name`, `path:name` or `path:line`.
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
    /// Note something on a file, or on what is in it: whoever asks for that is told, and it stays when
    /// the code changes. Who notes the same thing again says it anew, in place of what they said before.
    Note {
        /// A path, a name, `Type.name`, `path:name` or `path:line`.
        name: String,
        /// What there is to know.
        text: String,
        /// Who says so.
        #[arg(long, default_value = "me")]
        #[serde(default = "defaults::author")]
        by: String,
    },
    /// List all that was noted, and what of it is of something that is there no more.
    Notes {
        /// Of which directory or file, by its path; everywhere without one.
        #[arg(default_value_t = defaults::within())]
        #[serde(default = "defaults::within")]
        within: String,
    },
    /// Say what is indexed.
    Status {},
}

impl Question {
    /// What `index` has of it.
    ///
    /// # Errors
    ///
    /// When nothing is, or several things are, called as is asked; or the index cannot be read.
    pub fn answer(&self, index: &Index) -> Result<Answer> {
        let _snapshot = crate::lock::Lock::read(&index.storage)?;
        let named = |name: &str| Subject::named(index, name);
        let list = |found: &[Declaration]| Answer::Declarations(found.into());
        let directory = |path: &str| index.root.existing(path).map(Directory::from);
        let declarations = index.store.declarations();
        Ok(match self {
            Self::Explore { question, max } => {
                Answer::Exploration(explore::answer(index, &about(index, question, *max)?)?)
            }
            Self::About { question, max } => list(&about(index, question, *max)?),
            Self::Find { name, max } => Answer::Declarations(find::answer(index, name, *max)?),
            Self::Like { name, max } => list(&named(name)?.like(*max as usize)?),
            Self::Show { name } => Answer::Detail(Box::new(named(name)?.detail()?)),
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
                Answer::Paths(found.into_iter().map(|file| file.path).collect())
            }
            Self::Callers { name } => Answer::Users(named(name)?.callers()?),
            Self::Callees { name } => Answer::Uses { callees: named(name)?.callees()? },
            Self::Impact { name, depth } => Answer::Impact(named(name)?.impact(*depth)?),
            Self::Affected { files } => Answer::Tests(affected::answer(index, files)?),
            Self::Unused { within } => list(&declarations.find_unused(&directory(within)?)?),
            Self::Notes { within } => Answer::Notes(notes::answer(index, within)?),
            Self::Note { name, text, by } => {
                let subject = named(name)?;
                subject.note(text, by)?;
                Answer::Noted { on: subject.declaration().place() }
            }
            Self::Status {} => Answer::Status(index.status()?),
        })
    }
}

/// The `max` things that `question` is most about.
fn about(index: &Index, question: &str, max: u32) -> Result<Vec<Declaration>> {
    let found = index.about(question, max as usize)?;
    ensure!(
        !found.is_empty(),
        Kind::NotFound.message("nothing here is about that: ask in other words")
    );
    Ok(found)
}
