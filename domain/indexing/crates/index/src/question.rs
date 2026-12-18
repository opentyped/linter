//! What can be asked of an index, and how each is answered.

mod affected;
mod budget;
mod explore;
mod find;
mod notes;

use anyhow::{Result, ensure};
use clap::Subcommand;
use schemars::JsonSchema;
use serde::Deserialize;
use store::{Declaration, Directory};

use crate::{
    Index,
    answer::{Answer, Places},
    subject::Subject,
};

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
        #[arg(long, default_value_t = shown())]
        #[serde(default = "shown")]
        max: u32,
    },
    /// List what is about a question, the most first, each in one line.
    About {
        /// The question, in plain words.
        question: String,
        /// How many to list.
        #[arg(long, default_value_t = shown())]
        #[serde(default = "shown")]
        max: u32,
    },
    /// List what is called so.
    Find {
        /// A name or a part of one; `*` is any text.
        name: String,
        /// How many to list.
        #[arg(long, default_value_t = listed())]
        #[serde(default = "listed")]
        max: u32,
    },
    /// List what is like something: ask before writing another, and to find what could be one.
    Like {
        /// A path, a name, `Type.name`, `path:name` or `path:line`.
        name: String,
        /// How many to list.
        #[arg(long, default_value_t = shown())]
        #[serde(default = "shown")]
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
        #[arg(default_value_t = everywhere())]
        #[serde(default = "everywhere")]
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
        #[arg(long, default_value_t = deep())]
        #[serde(default = "deep")]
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
        #[arg(default_value_t = everywhere())]
        #[serde(default = "everywhere")]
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
        #[serde(default = "agent")]
        by: String,
    },
    /// List all that was noted, and what of it is of something that is there no more.
    Notes {
        /// Of which directory or file, by its path; everywhere without one.
        #[arg(default_value_t = everywhere())]
        #[serde(default = "everywhere")]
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
        let named = |name: &str| Subject::named(index, name);
        let places = |found: &[Declaration]| Answer::Places(Places::from(found));
        let directory = |path: &str| index.folder.existing(path).map(Directory::from);
        let declarations = index.store.declarations();
        Ok(match self {
            Self::Explore { question, max } => {
                Answer::Exploration(explore::answer(index, &about(index, question, *max)?)?)
            }
            Self::About { question, max } => places(&about(index, question, *max)?),
            Self::Find { name, max } => Answer::Places(find::answer(index, name, *max)?),
            Self::Like { name, max } => places(&named(name)?.like(*max as usize)?),
            Self::Show { name } => Answer::Detail(Box::new(named(name)?.detail()?)),
            Self::Outline { file } => {
                let found = declarations.find_outline(&index.folder.existing(file)?)?;
                ensure!(!found.is_empty(), "nothing is declared in {file}");
                places(&found)
            }
            Self::Files { within } => {
                let found = index.store.files().find_under(&directory(within)?)?;
                Answer::Paths(found.into_iter().map(|file| file.path).collect())
            }
            Self::Callers { name } => Answer::Users(named(name)?.callers()?),
            Self::Callees { name } => Answer::Uses { callees: named(name)?.callees()? },
            Self::Impact { name, depth } => Answer::Impact(named(name)?.impact(*depth)?),
            Self::Affected { files } => Answer::Tests(affected::answer(index, files)?),
            Self::Unused { within } => places(&declarations.find_unused(&directory(within)?)?),
            Self::Notes { within } => Answer::Notes(notes::answer(index, within)?),
            Self::Note { name, text, by } => {
                let subject = named(name)?;
                subject.note(text, by)?;
                Answer::Note { on: subject.declaration().place() }
            }
            Self::Status {} => Answer::Status(index.status()?),
        })
    }
}

/// The `max` things that `question` is most about.
fn about(index: &Index, question: &str, max: u32) -> Result<Vec<Declaration>> {
    let found = index.about(question, max as usize)?;
    ensure!(!found.is_empty(), "nothing here is about that: ask in other words");
    Ok(found)
}

const fn shown() -> u32 {
    12
}

const fn listed() -> u32 {
    30
}

const fn deep() -> u32 {
    3
}

/// Who notes by a tool.
fn agent() -> String {
    "an agent".to_owned()
}

fn everywhere() -> String {
    ".".to_owned()
}
