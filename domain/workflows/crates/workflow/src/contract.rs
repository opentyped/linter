//! Output declarations are frozen together with their tasks.
use anyhow::{Context as _, Result, ensure};
use error::Error;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a task must produce.
#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema, utoipa::ToSchema,
)]
#[serde(rename_all = "lowercase")]
#[schema(as=OutputKind)]
pub enum Kind {
    /// One nonblank Markdown string.
    Text,
    /// JSON validated against an inline schema.
    Data,
    /// Stopslop derives the patch from the assigned Git checkout.
    Patch,
    /// A current project document of the required template, by ID.
    Document,
    /// A collection of source annotations, by ID.
    Annotations,
}

impl Kind {
    /// How an agent supplies this output. Patches are captured automatically.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Text => "short Markdown string",
            Self::Data => "data",
            Self::Patch => "patch captured from the checkout",
            Self::Document => "document ID",
            Self::Annotations => "list of annotation IDs",
        }
    }
}

/// Additional evidence enforced by the runner.
#[derive(
    Clone,
    Copy,
    Debug,
    Eq,
    PartialEq,
    Ord,
    PartialOrd,
    Serialize,
    Deserialize,
    JsonSchema,
    utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Check {
    /// Every supplied path must exist.
    Source,
    /// Changed paths must be within the assigned scope.
    Scope,
    /// Cover every file in the assignment scope exactly once.
    Coverage,
    /// Verify every listed document's revision, freshness and word counts against the stage baseline.
    Documents,
    /// Verify the checked-out graph revision, Goal citations, scenarios and implementation links.
    Knowledge,
    /// Check the same evidence without authorizing any graph edits.
    KnowledgeReview,
    /// Run the locked architecture checks.
    Architecture,
    /// Execute the project's trusted build command.
    Build,
    /// Execute the project's trusted test command.
    Tests,
    /// Include the result in the lead's review of parallel groups.
    Review,
    /// Require the owner to approve the exact proposed content.
    Approval,
}

/// A named deliverable and its acceptance criteria.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Output {
    /// Storage and validation method.
    #[serde(rename = "type")]
    pub kind: Kind,
    /// What a successful submission demonstrates.
    pub description: String,
    /// An omitted optional result requires a reason.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
    /// Required for data only. References must resolve within this schema.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<Value>,
    /// The document template ID, for document outputs only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// Additional checks. Type, freshness and scope are always enforced.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub verify: Vec<Check>,
}

impl Output {
    pub(crate) fn omit(&self, name: &str, reason: &str, supplied: bool) -> Result<()> {
        ensure!(
            self.optional && !supplied && !reason.trim().is_empty() && reason.len() <= 4096,
            Error::invalid_argument(format!(
                "only absent optional outputs can be omitted. Explain why {name} was omitted"
            ))
        );
        Ok(())
    }

    pub(crate) fn require(&self, name: &str, supplied: bool) -> Result<()> {
        let patch = self.kind == Kind::Patch;
        ensure!(
            patch != supplied,
            Error::invalid_argument(if patch {
                format!("leave changes in the checkout. Git supplies {name}")
            } else {
                format!("missing output {name}. {}", self.description)
            })
        );
        Ok(())
    }

    pub(crate) fn graph_check(&self) -> Option<Check> {
        [Check::Knowledge, Check::KnowledgeReview].into_iter().find(|c| self.verify.contains(c))
    }

    pub(crate) fn graph_evidence(&self) -> Option<&'static str> {
        let fields = self.schema.as_ref()?.pointer("/properties")?.as_object()?;
        ["overview", "outcomes"].into_iter().find(|name| fields.contains_key(*name))
    }

    pub(crate) fn writes(&self) -> bool {
        !matches!(self.kind, Kind::Text | Kind::Data)
            || self.verify.iter().any(|c| matches!(c, Check::Documents | Check::Knowledge))
    }

    pub(crate) fn validate(&self) -> Result<()> {
        ensure!(
            !self.description.trim().is_empty(),
            Error::invalid_argument("describe the expected output")
        );
        self.validate_formats()?;
        let mut unique = std::collections::BTreeSet::new();
        for check in &self.verify {
            ensure!(unique.insert(check), Error::invalid_argument("duplicate verification check"));
            check.applies_to(self)?;
        }
        Ok(())
    }

    fn validate_formats(&self) -> Result<()> {
        ensure!(
            (self.kind == Kind::Document) == self.template.is_some(),
            Error::invalid_argument("only document outputs require a template")
        );
        if let Some(template) = &self.template {
            crate::paths::identifier("template", template, 1)?;
        }
        self.validate_schema()
    }

    /// What a caller supplies for this name. The runner captures patches itself.
    pub(crate) fn argument_type(&self) -> Option<&str> {
        match self.kind {
            Kind::Data => Some(
                self.schema.as_ref().and_then(|schema| schema["type"].as_str()).unwrap_or("value"),
            ),
            Kind::Text | Kind::Document | Kind::Annotations => Some(self.kind.label()),
            Kind::Patch => None,
        }
    }

    pub(crate) fn validate_value(&self, name: &str, value: &Value) -> Result<()> {
        if self.kind == Kind::Text {
            ensure!(
                value.as_str().is_some_and(|text| !text.trim().is_empty()),
                Error::invalid_argument(format!(
                    "expected a nonblank Markdown string at outputs.{name}"
                ))
                .at(name)
            );
            return Ok(());
        }
        self.validate_record(name, value)
    }

    fn validate_record(&self, name: &str, value: &Value) -> Result<()> {
        let schema = self.schema.as_ref().context("missing frozen schema")?;
        let validator = jsonschema::validator_for(schema)?;
        if let Err(e) = validator.validate(value) {
            let path = e.schema_path().to_string();
            let kind = path
                .strip_suffix("/type")
                .and_then(|p| schema.pointer(p))
                .and_then(|rule| rule["type"].as_str());
            let reason = match kind {
                Some(kind) => format!("expected {kind} at outputs.{name}{}", e.instance_path()),
                None => format!("output {name}{} does not satisfy {path}", e.instance_path()),
            };
            return Err(Error::invalid_argument(reason).at(name).into());
        }
        Ok(())
    }

    fn validate_schema(&self) -> Result<()> {
        if let Some(schema) = &self.schema {
            ensure!(
                self.kind == Kind::Data,
                Error::invalid_argument("only data outputs accept a schema")
            );
            ensure!(
                schema.as_object().is_some_and(|object| !object.is_empty()),
                Error::invalid_argument("provide a nonempty JSON Schema")
            );
            jsonschema::validator_for(schema)
                .map_err(|e| Error::invalid_argument(format!("invalid output schema: {e}")))?;
        } else {
            ensure!(
                self.kind != Kind::Data,
                Error::invalid_argument("data outputs require their own inline JSON Schema")
            );
        }
        Ok(())
    }
}

impl Check {
    /// Path lists are verified against the stage baseline when their output arrives.
    pub(crate) fn path_field(self) -> Option<&'static str> {
        match self {
            Self::Source => Some("paths"),
            Self::Coverage => Some("files"),
            _ => None,
        }
    }

    pub(crate) fn needs_checkout(self) -> bool {
        self.path_field().is_some()
            || matches!(self, Self::Tests | Self::Build | Self::Architecture)
    }

    fn applies_to(self, output: &Output) -> Result<()> {
        match self {
            Self::Source
            | Self::Coverage
            | Self::Documents
            | Self::Knowledge
            | Self::KnowledgeReview
            | Self::Approval => ensure!(
                output.kind == Kind::Data,
                Error::invalid_argument(
                    "source, coverage, documents, knowledge, knowledge_review and approval checks require data"
                )
            ),
            Self::Scope => ensure!(
                output.writes(),
                Error::invalid_argument("scope checks require a file-writing output")
            ),
            _ => {}
        }
        Ok(())
    }
}
