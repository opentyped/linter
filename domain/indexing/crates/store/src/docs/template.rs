use super::{
    create::{self, CreateTemplate, MAX_CHARS},
    outline::{TemplateOutline, body_error},
};
use anyhow::{Context as _, Result, ensure};
use error::{Error, Kind};
use serde::{Deserialize, Serialize};
use std::io::Read;

const GOAL_EXAMPLE: &str = "\
# Goal

## Business case
A baker wants regulars to count on fresh bread after work. Staff take phone orders on
paper. When the counter sells a reserved loaf, someone makes a wasted trip.

## Essential now
Staff reserve each loaf once. The counter sees what remains for sale. A customer
with a confirmed order finds their loaf waiting, even at closing time.

## Exclusions
Staff must never promise the same loaf twice. Reminders can wait. The bakery
does not deliver.

## Economics
The bakery funds the pilot to keep repeat customers. Customers pay at pickup.

## Growth
At 30 pickups a day, staff expect to lose track of counter sales. If the count
starts slipping, connect the till so each sale updates it.

## Vision
Regulars can plan meals around a reliable pickup. Bakers use the pattern of
preorders to choose each batch size and throw away less bread.
";

const USE_CASE_EXAMPLE: &str = "\
# Reserve the last loaf

## What
A baker can promise the last loaf to one customer.

## How
Staff confirm a pickup. The first reservation succeeds. Later callers see that the loaf is taken.

## Why
The Goal promises reliable pickups. Double booking sends a customer home empty-handed.
";

/// The Markdown structure checked when a document is saved or reviewed.
#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema, utoipa::ToSchema,
)]
#[serde(rename_all = "lowercase")]
enum TemplateShape {
    Sections,
    Entities,
}

/// Writing rules and validation constraints from the project's template catalog.
#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema, utoipa::ToSchema,
)]
#[schema(as = DocumentTemplate)]
#[serde(deny_unknown_fields)]
pub struct Template {
    /// Stable slug, matching the project filename.
    pub id: String,
    #[serde(flatten)]
    outline: TemplateOutline,
    shape: TemplateShape,
    /// Instructions for authors and reviewers. The shape and limits are enforced on save.
    rules: Vec<String>,
    /// A complete example, separate from the empty starter.
    #[serde(skip_serializing_if = "Option::is_none")]
    example: Option<String>,
    #[serde(flatten)]
    pub(super) limits: TemplateLimits,
}

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema, utoipa::ToSchema,
)]
pub(super) struct TemplateLimits {
    max_chars: usize,
    min_files: usize,
    max_files: usize,
    pub(super) folder_allowed: bool,
}

impl Template {
    pub(super) fn from_input(input: CreateTemplate) -> Self {
        Self {
            id: input.id,
            shape: TemplateShape::Sections,
            rules: input.rules,
            example: None,
            outline: TemplateOutline {
                description: input.description,
                starter: input.starter,
                sections: input.sections,
            },
            limits: TemplateLimits::project(input.max_chars),
        }
    }

    pub(super) fn builtin(id: &str) -> Option<Self> {
        defaults().into_iter().find(|t| t.id == id)
    }

    pub(super) fn encode(&self) -> Result<String> {
        let text = serde_saphyr::to_string(self)?;
        ensure!(
            serde_saphyr::from_str::<Self>(&text)? == *self,
            Error::invalid_argument("the template cannot be represented in YAML")
        );
        Ok(text)
    }

    pub(super) fn named(items: Vec<Self>, id: &str) -> Result<Self> {
        items
            .into_iter()
            .find(|t| t.id == id)
            .context(Kind::NotFound.message("unknown document template"))
    }
}

impl Template {
    fn note() -> Self {
        Self {
            limits: TemplateLimits {
                max_chars: 2000,
                min_files: 1,
                max_files: 1,
                folder_allowed: false,
            },
            ..Self::from_input(CreateTemplate::outline(
                "note",
                "A short note about one file.",
                "",
                &[],
                &["Record one constraint or exception a reader could miss in the linked file."],
            ))
        }
    }

    fn concepts() -> Self {
        Self {
            shape: TemplateShape::Entities,
            example: Some(super::entities::EXAMPLE.into()),
            ..Self::from_input(CreateTemplate::outline(
                "concepts",
                "The code entities a package owns and how they fit together.",
                super::entities::STARTER,
                &["Entities"],
                super::entities::RULES,
            ))
        }
    }
}

pub(super) fn defaults() -> [Template; 7] {
    [
        Template::note(),
        Template {
            example: Some(GOAL_EXAMPLE.into()),
            ..Template::from_input(CreateTemplate::goal())
        },
        Template {
            example: Some(USE_CASE_EXAMPLE.into()),
            ..Template::from_input(CreateTemplate::use_case())
        },
        Template::from_input(CreateTemplate::objective()),
        Template::from_input(CreateTemplate::requirements()),
        Template::concepts(),
        Template::from_input(CreateTemplate::process()),
    ]
}

impl Template {
    pub(super) fn validate(&self, id: &str, count: usize, body: &str) -> Result<()> {
        ensure!(
            (id == "goal") == (self.id == "goal"),
            Kind::InvalidArgument.message("use id goal for the project goal only")
        );
        self.limits.validate_count(count)?;
        self.validate_markdown(body, true)
    }

    pub(super) fn validate_definition(&self) -> Result<()> {
        create::validate_id(&self.id)?;
        self.outline.validate_description()?;
        self.limits.validate_length()?;
        self.validate_rules()?;
        self.outline.validate_sections()?;
        self.limits.validate_files(&self.id)?;
        self.validate_shape()?;
        self.validate_starter()
            .map_err(|cause| Error::invalid_argument(cause.to_string()).at("starter"))?;
        if let Some(example) = &self.example {
            self.validate_markdown(example, true)
                .map_err(|cause| Error::invalid_argument(cause.to_string()).at("example"))?;
        }
        Ok(())
    }

    fn validate_rules(&self) -> Result<()> {
        ensure!(
            create::distinct_lines(&self.rules, 1000),
            Error::invalid_argument(
                "use up to 100 distinct single-line rules of 1 to 1000 characters each"
            )
            .at("rules")
        );
        Ok(())
    }

    fn validate_shape(&self) -> Result<()> {
        ensure!(
            self.shape != TemplateShape::Entities || self.outline.sections == ["Entities"],
            Error::invalid_argument("an entities table requires only the Entities section")
        );
        Ok(())
    }

    fn validate_starter(&self) -> Result<()> {
        if self.id == "note" && self.outline.sections.is_empty() && self.outline.starter.is_empty()
        {
            return Ok(());
        }
        // The built-in table has an unfinished row. Permit that placeholder with
        // a customized heading, while still checking the table and title.
        if self.shape == TemplateShape::Entities
            && let Some(prefix) = self.outline.starter.trim_end().strip_suffix("\n| `` |  | — |")
        {
            self.limits.text(&self.outline.starter)?;
            return super::entities::validate(&format!("{prefix}\n| `Name` | Definition | — |"));
        }
        self.validate_markdown(&self.outline.starter, false)
    }

    fn validate_markdown(&self, body: &str, require_content: bool) -> Result<()> {
        self.limits.text(body)?;
        match self.shape {
            TemplateShape::Entities => super::entities::validate(body),
            TemplateShape::Sections if self.outline.sections.is_empty() => Ok(()),
            TemplateShape::Sections => self.outline.headings(&self.id, body, require_content),
        }
    }
}

impl TemplateLimits {
    fn project(max_chars: Option<usize>) -> Self {
        Self {
            max_chars: max_chars.unwrap_or(MAX_CHARS),
            min_files: 0,
            max_files: 100,
            folder_allowed: true,
        }
    }

    fn validate_length(&self) -> Result<()> {
        ensure!(
            (1..=MAX_CHARS).contains(&self.max_chars),
            Kind::InvalidArgument.message("max_chars must be between 1 and 100000")
        );
        Ok(())
    }

    fn validate_files(&self, id: &str) -> Result<()> {
        ensure!(
            self.min_files <= self.max_files && self.max_files <= 100,
            Error::invalid_argument("expected 0 ≤ min_files ≤ max_files ≤ 100")
        );
        ensure!(
            id != "goal" || self.min_files == 0,
            Error::invalid_argument("the project goal must allow zero files")
        );
        Ok(())
    }

    fn validate_count(&self, count: usize) -> Result<()> {
        ensure!(
            (self.min_files..=self.max_files).contains(&count),
            Kind::InvalidArgument
                .message(format!("expected {} to {} files", self.min_files, self.max_files))
        );
        Ok(())
    }

    fn byte_limit(&self) -> usize {
        self.max_chars.saturating_mul(4)
    }

    fn too_long(&self) -> Error {
        body_error(&format!("Markdown exceeds the {} character limit", self.max_chars))
    }

    pub(super) fn decode(&self, source: impl Read) -> Result<String> {
        let limit = self.byte_limit();
        let mut bytes = Vec::new();
        source
            .take((limit as u64).saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|cause| Error::unavailable("cannot read Markdown input").caused_by(cause))?;
        // The extra byte may start a multibyte character. Check size before decoding it.
        ensure!(bytes.len() <= limit, self.too_long());
        String::from_utf8(bytes).map_err(|cause| {
            body_error("Markdown must be valid UTF-8").caused_by(cause.utf8_error()).into()
        })
    }

    pub(super) fn text(&self, body: &str) -> Result<()> {
        ensure!(
            body.len() <= self.byte_limit() && body.chars().count() <= self.max_chars,
            self.too_long()
        );
        ensure!(!body.trim().is_empty(), body_error("Markdown cannot be blank"));
        ensure!(!body.contains('\0'), body_error("Remove NUL characters from Markdown"));
        Ok(())
    }
}
