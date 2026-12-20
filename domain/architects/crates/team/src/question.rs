use std::path;

use anyhow::Result;
use clap::Subcommand;
use download::Cache;
use index::Index;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::{Brief, Plan, Roster, Subject, Team, architect::Name, notes::Notes, spec::Spec};

/// What can be asked of the architects: by an agent, each as a tool, and by a person, each as a command.
#[derive(Clone, Debug, Deserialize, JsonSchema, Subcommand)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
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
        #[arg(long)]
        subject: Option<String>,
    },
}

impl Question {
    /// The answer, for the repository `directory` is in. Downloads are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When it is refused, the team cannot be formed, or the code or the spec does not read.
    pub fn answer(&self, directory: &path::Path, cache: &Cache) -> Result<String> {
        let spec = Spec::find(directory, cache)?;
        let spec = spec.as_ref();
        let (team, repository) = (Team::of(spec)?, source::Repository::open(directory)?);
        match self {
            Self::Architects {} => Ok(Roster::of(&team, &repository, spec)?.to_string()),
            Self::Plan {} => Ok(Plan::of(&team, &repository, spec).to_string()),
            Self::Architect { name, subject } => {
                let index = Index::open(directory, cache)?;
                let subject = Subject::of(subject.as_deref(), index.store())?;
                let name = Name::from(name.clone());
                let brief = Brief::of(&team, &name, &subject, &repository, spec)?.to_string();
                // Who looks again says it again: what it noted before, there, is forgotten.
                Notes::from(index.store()).forget(&name, &subject)?;
                Ok(brief)
            }
        }
    }
}
