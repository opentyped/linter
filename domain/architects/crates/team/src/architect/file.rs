use std::str::FromStr;

use serde::Deserialize;

use crate::{Condition, Defect, Name, Template, Templates};

/// An architect's file, as it is written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct File {
    /// What it is called.
    pub(super) name: Name,
    /// What it is for, in a few words.
    #[serde(rename = "about")]
    pub(super) purpose: String,
    /// Those whose work has to hold before it starts; `*` is all the others, and it sums up what they said.
    #[serde(default)]
    pub(super) after: Vec<Name>,
    /// The files it may change, as globs: one that changes none says what is wrong, as notes on the code.
    #[serde(default, rename = "writes")]
    pub(super) changes: Templates,
    /// The files it may read, and nothing else, not even with the tools: all of the code when it says none. One
    /// that is to design from what is asked, and not from what there is, reads only what is asked.
    #[serde(default)]
    pub(super) reads: Templates,
    /// What it should know, by the names of its skills.
    #[serde(default)]
    pub(super) skills: Vec<String>,
    /// When it is done, for one that changes something.
    #[serde(default, deserialize_with = "Condition::read")]
    pub(super) done: Vec<Condition>,
    /// What it is to do.
    #[serde(rename = "brief")]
    pub(super) task: Template,
}

/// When it is no architect's, the first of: it does not read, it changes files and does not say when it is done,
/// it has nothing to do, a glob of it is none.
impl FromStr for File {
    type Err = Defect;

    fn from_str(text: &str) -> Result<Self, Defect> {
        let file: Self =
            serde_saphyr::from_str(text).map_err(|error| Defect::Unreadable(error.into()))?;
        if !file.changes.is_empty() && file.done.is_empty() {
            return Err(Defect::NotDone(file.name));
        }
        if file.task.to_string().trim().is_empty() {
            return Err(Defect::Idle(file.name));
        }
        for pattern in file.changes.iter().chain(file.reads.iter()) {
            pattern.glob().map_err(Defect::BadGlob)?;
        }
        Ok(file)
    }
}
