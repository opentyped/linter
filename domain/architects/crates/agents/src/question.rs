use std::path;

use anyhow::{Result, ensure};
use schemars::JsonSchema;
use serde::Deserialize;
use source::Cache;

use crate::{Brief, Name, Plan, Refusal, Roster, Subject, Team, outside::Index};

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
    pub fn answer(&self, directory: &path::Path, cache: &Cache) -> Result<String> {
        let team = Team::of(directory, cache)?;
        match self {
            Self::Architects {} => {
                Ok(Roster::of(&team, team.repository(), team.spec())?.to_string())
            }
            Self::Plan {} => Ok(Plan::of(&team, team.repository(), team.spec()).to_string()),
            Self::Architect { name, subject } => {
                let index = Index::open(directory, cache)?;
                let subject = Subject::of(subject.as_deref());
                if let Subject::Directory(path) = &subject {
                    ensure!(index.has_code(path)?, Refusal::NoCode(path.clone()));
                }
                let one = team.ready(&Name::from(name.clone()), &subject)?;
                // Who looks again says it again: what it said before, there, is forgotten.
                index.forget(&one.name, &subject)?;
                let status = team.status(one, &subject);
                let root = team.repository().root();
                Ok(Brief { architect: one, subject: &subject, status, root }.to_string())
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
pub fn order(directory: &path::Path, cache: &Cache) -> Result<Vec<Name>> {
    let team = Team::of(directory, cache)?;
    Ok(team.all().iter().map(|one| one.name.clone()).collect())
}
