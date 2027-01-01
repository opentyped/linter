//! Read, search and edit the current project's definitions.
use anyhow::Result;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;
use workflow::{Definition, Project};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) enum Operation {
    /// List built-ins and project definitions by kind, or read one complete definition by kind and id. For a project Goal interview use kind="skill", id="purpose/goal". For the workflow menu use kind="workflow" without id.
    #[serde(rename = "catalog_read")]
    Read {
        /// skill, task or workflow. Omit both fields to list all.
        kind: Option<String>,
        /// Exact ID. Supply kind too.
        id: Option<String>,
    },
    /// Save a complete project definition or override a built-in. Use group/name for skills and tasks, name for workflows. Give tasks tool-independent instructions and named outputs with verification criteria. Give two Done lines (`- **Deliverable**`, `- **Check**`) and three example lines (`- **Input**`, `- **Action**`, `- **Result**`). Begin Input with a relative file in backticks followed by the case. A Markdown table may follow Result. Edits apply to future runs.
    #[serde(rename = "catalog_save")]
    Save {
        /// The complete skill, task or workflow. Read the current definition first and preserve unchanged fields. Omit the kind wrapper.
        item: Definition,
    },
    /// Remove a project definition or reset an override to the built-in version. Built-ins cannot be deleted. Existing runs keep their frozen definitions.
    #[serde(rename = "catalog_delete")]
    Delete {
        /// skill, task or workflow.
        kind: String,
        /// Exact ID from `catalog_read`.
        id: String,
    },
}

impl Operation {
    pub(super) fn answer(self, dir: &Path) -> Result<Value> {
        let project = Project::open(dir)?;
        match self {
            Self::Read { kind, id } => {
                project.library().catalog()?.inspect(kind.as_deref(), id.as_deref())
            }
            Self::Save { item } => {
                project.library().save(&item)?;
                Ok(serde_json::to_value(item)?)
            }
            Self::Delete { kind, id } => {
                project.library().delete(&kind, &id)?;
                Ok(json!({}))
            }
        }
    }
}
