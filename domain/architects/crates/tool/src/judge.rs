use std::path::Path;

use anyhow::Result;
use architect::Team;
use schemars::JsonSchema;
use serde::Deserialize;
use source::Cache;

/// What can be asked of architects.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
#[expect(
    clippy::empty_enum_variants_with_brackets,
    reason = "what a tool takes is an object, also when there is nothing in it"
)]
pub(crate) enum Judge {
    /// List the architects: agents that each judge one thing of an architecture, in the order they work, and
    /// whose work holds. The linter says so, and not who did it.
    Architects {},
    /// Say all that one of them is told: what to do, with what, and when it is done. Give it to an agent of
    /// its own. Refused while one before it is not done.
    Architect {
        /// What it is called.
        name: String,
    },
}

impl Judge {
    pub(crate) fn run(&self, directory: &Path, cache: &Cache) -> Result<String> {
        let team = Team::of(directory, cache)?;
        match self {
            Self::Architects {} => Ok(team.says()?.join("\n")),
            Self::Architect { name } => Ok(team.told(team.ready(name)?)),
        }
    }
}
