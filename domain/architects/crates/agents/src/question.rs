use std::path::Path;

use anyhow::Result;
use index::Index;
use schemars::JsonSchema;
use serde::Deserialize;
use source::Cache;
use store::note;

use crate::{Team, subject::Subject};

/// What can be asked of the architects: by an agent, as a tool of its own each.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
#[expect(
    clippy::empty_enum_variants_with_brackets,
    reason = "what a tool takes is an object, also when there is nothing in it"
)]
pub enum Question {
    /// List the architects: agents that each judge one thing of an architecture, in the order they work, and
    /// whose work holds. The linter says so, and not who did it.
    Architects {},
    /// Say how to have the architects judge this repository: which agents to start, in which order, each told
    /// by `architect`, and who writes the report. Ask this first.
    Plan {},
    /// Say all that one of them is told: what to do, with what, and when it is done. Give it to an agent of
    /// its own. Refused while one before it is not done. A new look begins: what it noted before, of its subject,
    /// is forgotten.
    Architect {
        /// What it is called.
        name: String,
        /// The directory it is to judge; all of the code without one. It may look anywhere to understand it.
        #[serde(default)]
        subject: Option<String>,
    },
}

impl Question {
    /// The answer, for the repository `directory` is in.
    ///
    /// # Errors
    ///
    /// When an architect is not ready, or the code or the spec does not read.
    pub fn answer(&self, directory: &Path, cache: &Cache) -> Result<String> {
        let team = Team::of(directory, cache)?;
        match self {
            Self::Architects {} => Ok(team.says()?.join("\n")),
            Self::Plan {} => team.plan(),
            Self::Architect { name, subject } => {
                let index = Index::open(directory, cache)?;
                // The root is all of the code.
                let subject = subject.as_deref().map(|it| it.trim_end_matches('/'));
                let subject = subject.filter(|it| !matches!(*it, "" | "."));
                let subject = subject.map(|it| Subject::of(&index, it)).transpose()?;
                let one = team.ready(name, subject.as_ref().map(|it| it.directory.as_str()))?;
                // Who looks again says it again: what it said before, there, is forgotten.
                let files = match &subject {
                    Some(subject) => subject.files.clone(),
                    None => note::db::by(&index.store, &one.definition.name)?
                        .iter()
                        .map(|it| it.path.clone())
                        .collect(),
                };
                note::db::forget(&index.store, &one.definition.name, &files)?;
                Ok(team.told(one, subject.as_ref()))
            }
        }
    }
}

/// The names of the architects of the repository `directory` is in, in the order they work: what they noted is
/// shown so.
///
/// # Errors
///
/// When one does not read.
pub fn order(directory: &Path, cache: &Cache) -> Result<Vec<String>> {
    let team = Team::of(directory, cache)?;
    Ok(team.all().iter().map(|one| one.definition.name.clone()).collect())
}
