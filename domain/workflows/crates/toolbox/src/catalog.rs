//! Read, search and edit the current project's definitions.
use self::Operation::{Read, Save};
use anyhow::Result;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use std::path::Path;
use workflow::{Definition, Project};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) enum Operation {
    /// For a workflow menu use kind workflow and omit id. Returns project-specific IDs and descriptions. Read one full definition by kind and id before editing. Skill and task IDs include a group, e.g. structure/api.
    #[serde(rename = "catalog_read")]
    Read {
        /// skill, task or workflow. Omit both fields to list all.
        kind: Option<String>,
        /// Exact ID. Supply kind too.
        id: Option<String>,
    },
    /// Create or replace a complete definition. Use group/name for skills and tasks, name for workflows. Keep tasks independent of tools. Give two Done lines (`- **Deliverable**`, `- **Check**`) and three example lines (`- **Input**`, `- **Action**`, `- **Result**`). Begin Input with a relative file in backticks followed by the case. Edits apply to future runs.
    #[serde(rename = "catalog_save")]
    Save {
        /// The complete skill, task or workflow object returned by `catalog_read`, without a kind wrapper.
        item: Definition,
    },
}

impl Operation {
    pub(super) fn answer(self, dir: &Path) -> Result<Value> {
        let mut project = Project::open(dir)?;
        match self {
            Read { kind, id } => project.catalog()?.inspect(kind.as_deref(), id.as_deref()),
            Save { item } => {
                project.save(&item)?;
                Ok(serde_json::to_value(item)?)
            }
        }
    }
}
