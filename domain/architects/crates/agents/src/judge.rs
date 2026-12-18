use std::path::Path;

use anyhow::Result;
use index::Index;
use schemars::JsonSchema;
use serde::Deserialize;
use source::Cache;

use crate::Team;

/// What can be asked of architects.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
#[expect(
    clippy::empty_enum_variants_with_brackets,
    reason = "what a tool takes is an object, also when there is nothing in it"
)]
pub enum Judge {
    /// List the architects: agents that each judge one thing of an architecture, in the order they work, and
    /// whose work holds. The linter says so, and not who did it.
    Architects {},
    /// Say how to have the architects judge this repository: which agents to start, in which order, each told
    /// by `architect`, and who writes the report. Ask this first.
    Plan {},
    /// Say all that one of them is told: what to do, with what, and when it is done. Give it to an agent of
    /// its own. Refused while one before it is not done.
    Architect {
        /// What it is called.
        name: String,
        /// The part of the code it is to look at, as the plan names it; all of it without one.
        #[serde(default)]
        part: Option<String>,
    },
}

impl Judge {
    /// The answer, for the repository `directory` is in.
    ///
    /// # Errors
    ///
    /// When an architect is not ready, or the code or the spec does not read.
    pub fn run(&self, directory: &Path, cache: &Cache) -> Result<String> {
        let team = Team::of(directory, cache)?;
        match self {
            Self::Architects {} => Ok(team.says()?.join("\n")),
            Self::Plan {} => team.plan(&Index::open(directory, cache)?),
            Self::Architect { name, part } => {
                let one = team.ready(name)?;
                let part =
                    part.as_ref().map(|part| team.part(&Index::open(directory, cache)?, part));
                Ok(team.told(one, part.transpose()?.as_deref()))
            }
        }
    }
}
