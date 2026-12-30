//! Catalog entries. Tasks own contracts, groups assign work, stages join the results.
use crate::{Task, Workflow, paths::identifier};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// One Markdown lesson. The first segment of its ID is its group.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    /// group/name
    pub id: String,
    /// Complete Markdown.
    pub body: String,
    /// Include in project sessions and project assignments without an explicit task link.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub preload: bool,
}

/// Definitions are distinguished by their required fields.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, utoipa::ToSchema)]
#[serde(untagged)]
pub enum Definition {
    /// Markdown lesson.
    Skill(Skill),
    /// Task assignment.
    Task(Task),
    /// Ordered stages.
    Workflow(Workflow),
}

impl Definition {
    /// The storage key is determined by the definition itself.
    #[must_use]
    pub fn key(&self) -> (&'static str, &str) {
        match self {
            Self::Skill(item) => ("skill", &item.id),
            Self::Task(item) => ("task", &item.id),
            Self::Workflow(item) => ("workflow", &item.id),
        }
    }
}

pub(crate) const NOT_BLANK: &str = "must not be blank";

impl Skill {
    pub(crate) fn validate(&self) -> Result<()> {
        identifier("id", &self.id, 2)?;
        ensure!(
            !self.body.trim().is_empty(),
            Error::invalid_argument(format!("empty skill {}", self.id)).field("body", NOT_BLANK)
        );
        Ok(())
    }
}

impl Definition {
    pub(super) fn bundled(name: &str, text: &str) -> Result<Self> {
        let (folder, id) = name.split_once('/').context("missing catalog folder")?;
        let kind = folder.strip_suffix('s').context("unknown catalog folder")?;
        Self::parse(kind, id, text).with_context(|| format!("invalid bundled entry {name}.yml"))
    }

    pub(crate) fn parse(kind: &str, id: &str, yaml: &str) -> Result<Self> {
        let mut value: Value = serde_saphyr::from_str(yaml)
            .with_context(|| Error::invalid_argument(format!("invalid YAML for {kind} {id}")))?;
        ensure!(
            value.is_object() && value.get("id").is_none(),
            Error::invalid_argument(format!("expected a mapping without an id for {kind} {id}"))
        );
        value["id"] = json!(id);
        let entry = match kind {
            "skill" => Self::Skill(serde_json::from_value(value)?),
            "task" => Self::Task(serde_json::from_value(value)?),
            "workflow" => Self::Workflow(serde_json::from_value(value)?),
            _ => {
                return Err(
                    Error::invalid_argument(format!("unexpected definition kind {kind}")).into()
                );
            }
        };
        Ok(entry)
    }
}
