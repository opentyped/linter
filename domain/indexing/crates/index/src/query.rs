use anyhow::{Result, ensure};
use clap::Subcommand;
use schemars::JsonSchema;
use serde::Deserialize;
use store::{Declaration, Dependent, Directory};

use crate::{
    Index,
    answer::{Answer, Detail, Impact, Place, Places, Split, Step, Test},
    explore::explore,
    reader::Reader,
};

/// What can be asked. Something is called by its name or its path, or, where several are called
/// so, as `path:name` or `path:line`.
#[derive(Clone, Debug, Subcommand, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Query {
    /// Answer a question about the code in one go: the code it is about, by file, how that hangs
    /// together, and what uses it. Query this first, instead of searching and reading files one by one.
    Explore {
        /// The question in plain words, or the names of what it is about.
        question: String,
        /// How many things to show.
        #[arg(long, default_value_t = 12)]
        #[serde(default = "shown")]
        max: u32,
    },
    /// List what is about a question, the most first, each in one line.
    About {
        /// The question, in plain words.
        question: String,
        /// How many to list.
        #[arg(long, default_value_t = 12)]
        #[serde(default = "shown")]
        max: u32,
    },
    /// List what is called so.
    Find {
        /// A name or a part of one; `*` is any text.
        name: String,
        /// How many to list.
        #[arg(long, default_value_t = 30)]
        #[serde(default = "listed")]
        max: u32,
    },
    /// List what is like something: ask before writing another, and to find what could be one.
    Like {
        /// A path, a name, `Type.name`, `path:name` or `path:line`.
        name: String,
        /// How many to list.
        #[arg(long, default_value_t = 12)]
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
        within: Option<String>,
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
        #[arg(long, default_value_t = 3)]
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
        within: Option<String>,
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
        #[serde(default = "nobody")]
        by: String,
    },
    /// List all that was noted, and what of it is of something that is there no more.
    Notes {
        /// Of which directory or file, by its path; everywhere without one.
        within: Option<String>,
    },
    /// Say what is indexed.
    Status {},
}

impl Query {
    /// What `index` has of it.
    ///
    /// # Errors
    ///
    /// When nothing is, or several things are, called as is asked; or the index cannot be read.
    pub fn answer(&self, index: &Index) -> Result<Answer> {
        let (reader, store) = (Reader(index), &index.store);
        let places = |found: &[Declaration]| Answer::Places(Places::from(found));
        Ok(match self {
            Self::Explore { question, max } => {
                Answer::Exploration(explore(reader, &reader.about(question, *max)?)?)
            }
            Self::About { question, max } => places(&reader.about(question, *max)?),
            Self::Find { name, max } => named(reader, name, *max)?,
            Self::Like { name, max } => places(&reader.like(&reader.one(name)?, *max as usize)?),
            Self::Show { name } => Answer::Detail(Box::new(detail(reader, &reader.one(name)?)?)),
            Self::Outline { file } => {
                let found = store.declarations().find_outline(&index.folder.existing(file)?)?;
                ensure!(!found.is_empty(), "nothing is declared in {file}");
                places(&found)
            }
            Self::Files { within } => {
                let within = index.folder.existing(within.as_deref().unwrap_or("."))?;
                let found = store.files().find_under(&Directory::from(within))?;
                Answer::Paths(found.iter().map(|file| file.path.clone()).collect())
            }
            Self::Callers { name } => Answer::Users(reader.users(&reader.one(name)?)?),
            Self::Callees { name } => Answer::Uses { callees: reader.uses(&reader.one(name)?)? },
            Self::Impact { name, depth } => {
                let one = reader.one(name)?;
                let found = store.reach().find_dependents(&one, *depth)?;
                let step =
                    |it: &Dependent| Step { depth: it.depth, place: (&it.declaration).into() };
                let steps = found.iter().map(step).collect();
                Answer::Impact(Impact { steps, maybe: reader.users(&one)?.into_maybe() })
            }
            Self::Affected { files } => Answer::Tests(tests(index, files)?),
            Self::Unused { within } => {
                let within = index.folder.existing(within.as_deref().unwrap_or("."))?;
                places(&store.declarations().find_unused(&Directory::from(within))?)
            }
            Self::Notes { within } => Answer::Notes(reader.every_note(&Directory::from(
                index.folder.path(within.as_deref().unwrap_or("."))?,
            ))?),
            Self::Note { name, text, by } => noted(reader, &reader.one(name)?, text, by)?,
            Self::Status {} => Answer::Status(index.status()?),
        })
    }
}

/// The first `max` that are called `name`, and whether there are more.
fn named(reader: Reader, name: &str, max: u32) -> Result<Answer> {
    // One more than is asked for says so.
    let found = reader.0.store.declarations().find_called(name, max.saturating_add(1))?;
    if found.is_empty() && name.contains(['.', ':']) {
        // It says what it is in.
        return Ok(Answer::Places(Places::from(Place::from(&reader.one(name)?))));
    }
    ensure!(!found.is_empty(), "nothing is called `{name}`: `*` is any text");
    Ok(Answer::Places(Places::first(&found, max as usize)))
}

/// Keeps what `by` has to say of `one`.
fn noted(reader: Reader, one: &Declaration, text: &str, by: &str) -> Result<Answer> {
    ensure!(!text.trim().is_empty(), "there is nothing to note");
    let (path, qualified) = (one.path.clone(), one.qualified.clone());
    let (author, text) = (by.to_owned(), text.to_owned());
    reader.0.store.notes().add(&store::Note { path, qualified, author, text })?;
    Ok(Answer::Note { on: one.place() })
}

fn detail(reader: Reader, one: &Declaration) -> Result<Detail> {
    Ok(Detail {
        place: Place::from(one),
        notes: reader.notes(one)?,
        used_by: reader.users(one)?,
        uses: reader.uses(one)?,
        code: reader.code(one)?,
    })
}

fn tests(index: &Index, files: &[String]) -> Result<Split<Test>> {
    let paths = files.iter().map(|file| index.folder.existing(file)).collect::<Result<Vec<_>>>()?;
    let certain = index.store.reach().find_tests(&paths)?;
    let maybe = index.store.reach().find_tests_calling(&paths)?;
    Ok(Split::new(
        certain.into_iter().map(Test::from).collect(),
        maybe.into_iter().map(Test::from).collect(),
    ))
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

fn nobody() -> String {
    "an agent".to_owned()
}
