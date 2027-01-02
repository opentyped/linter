//! Catalog entries. Tasks own contracts, groups assign work, stages join the results.
use crate::{Task, Workflow, paths::identifier};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// One Markdown lesson. The first segment of its ID is its group.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    /// group/name
    pub id: String,
    /// Short action shown when choosing a skill.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// When to use the lesson and what it helps decide.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Choose distinct domains from the fixed skill catalog.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(extend("items" = {"type": "string", "enum": Skill::TAGS}, "uniqueItems" = true))]
    #[schema(schema_with = skill_tags)]
    pub tags: Vec<String>,
    /// Complete Markdown.
    pub body: String,
    /// Include in project sessions and project assignments without an explicit task link.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub preload: bool,
}

fn skill_tags() -> utoipa::openapi::Array {
    use utoipa::openapi::schema::{ArrayBuilder, ObjectBuilder, Type};
    let tag = ObjectBuilder::new()
        .schema_type(Type::String)
        .enum_values(Some(Skill::TAGS.iter().copied()));
    ArrayBuilder::new().items(tag).unique_items(true).build()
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
    /// Shared by project validation, search, MCP and the generated browser client.
    pub const TAGS: &'static [&'static str] = &[
        "api",
        "architecture",
        "database",
        "deployment",
        "documentation",
        "domain",
        "general",
        "knowledge-graph",
        "packages",
        "refactoring",
        "reliability",
        // stopslop:allow once -- Skill domains and document template IDs are independent.
        "requirements",
        "review",
        "testing",
        "transport",
        "ui",
        "workers",
    ];

    /// The title may be a separate field or the first line of an older skill.
    pub(crate) fn search_text(&self) -> (&str, String) {
        let (heading, rest) = self.body.split_once('\n').unwrap_or((&self.body, ""));
        let title = self.title.as_deref().unwrap_or_else(|| heading.trim_start_matches('#').trim());
        let instructions = if self.title.is_some() { &self.body } else { rest };
        let mut body = match &self.description {
            Some(description) => format!("{description}\n\n{instructions}"),
            None => instructions.to_owned(),
        };
        if !self.tags.is_empty() {
            body.push_str("\n\n");
            body.push_str(&self.tags.join(" "));
        }
        (title, body)
    }

    pub(crate) fn tag_choices() -> String {
        format!("choose from {}", Self::TAGS.join(", "))
    }

    pub(crate) fn validate(&self) -> Result<()> {
        identifier("id", &self.id, 2)?;
        let Self { title, description, .. } = self;
        for (field, value) in [(stringify!(title), title), (stringify!(description), description)] {
            ensure!(
                value.as_ref().is_none_or(|s| !s.trim().is_empty()),
                Error::invalid_argument(format!("empty skill {field}")).field(field, NOT_BLANK)
            );
        }
        self.validate_tags()?;
        ensure!(
            !self.body.trim().is_empty(),
            Error::invalid_argument(format!("empty skill {}", self.id)).field("body", NOT_BLANK)
        );
        Ok(())
    }

    fn validate_tags(&self) -> Result<()> {
        let mut seen = BTreeSet::new();
        for (index, tag) in self.tags.iter().enumerate() {
            ensure!(
                Self::TAGS.contains(&tag.as_str()),
                Error::invalid_argument(format!("unknown domain at tags[{index}] on {}", self.id))
                    .field("tags", Self::tag_choices())
            );
            ensure!(
                seen.insert(tag),
                Error::invalid_argument(format!("duplicate tag at tags[{index}] on {}", self.id))
                    .field("tags", "tags must be distinct")
            );
        }
        Ok(())
    }
}

impl Definition {
    pub(crate) fn parse(kind: &str, id: &str, yaml: &str) -> Result<Self> {
        let value: Value = serde_saphyr::from_str(yaml)
            .with_context(|| Error::invalid_argument(format!("invalid YAML for {kind} {id}")))?;
        Self::decode(kind, id, value)
    }

    pub(super) fn decode(kind: &str, id: &str, mut value: Value) -> Result<Self> {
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
