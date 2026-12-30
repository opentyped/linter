use crate::tracked;
use anyhow::Result;
use error::ensure;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use utoipa::{
    PartialSchema, ToSchema,
    openapi::{
        KnownFormat, ObjectBuilder, RefOr, Schema, SchemaFormat,
        schema::{AdditionalProperties, SchemaType, Type},
    },
};

pub(super) const START_LINE: &str = "start_line";
pub(super) const END_LINE: &str = "end_line";

/// What source a note covers. A function is captured as the lines of its declaration.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Default,
    Deserialize,
    Serialize,
    clap::ValueEnum,
    schemars::JsonSchema,
    ToSchema,
    strum::Display,
    strum::EnumString,
)]
#[schema(as = AnnotationScope)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum Scope {
    /// An inclusive range in a text file.
    #[default]
    Lines,
    /// Every byte, including future additions.
    File,
    /// Project files below a directory, including names and contents.
    Directory,
}

impl Scope {
    pub(super) fn validate(self, path: &str) -> Result<()> {
        match self {
            Self::Directory => crate::folders::validate(path),
            Self::File | Self::Lines => tracked::validate(path),
        }
    }
}

/// Exact location of reviewed source text.
#[derive(
    Debug, Clone, PartialEq, Eq, Deserialize, Serialize, clap::Args, schemars::JsonSchema, ToSchema,
)]
#[schema(as = AnnotationRange)]
pub struct SourceRange {
    /// Repository-relative path. Use . for the project directory.
    #[arg(long)]
    pub path: String,
    /// Defaults to lines on input. File and directory notes omit both line numbers.
    #[arg(long, value_enum, default_value_t)]
    #[serde(default)]
    #[schema(required)]
    pub scope: Scope,
    /// First selected line, starting at 1. Required for lines.
    #[arg(long)]
    #[schema(minimum = 1)]
    #[schemars(range(min = 1))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_line: Option<u32>,
    /// Inclusive last line. Defaults to the first line on input.
    #[arg(long)]
    #[schema(minimum = 1)]
    #[schemars(range(min = 1))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_line: Option<u32>,
}

/// One review of a range, file or directory.
#[derive(Debug, Deserialize, clap::Args, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    /// Supply the annotation id only when replacing an existing note.
    #[arg(long)]
    #[schemars(range(min = 1))]
    pub id: Option<i64>,
    /// Revision returned by `annotations_read`. Required when editing.
    #[arg(long, help = "Required for edits. Get it with `stopslop annotations read ID`")]
    pub revision: Option<String>,
    /// For stale or moved targets, pass the current source revision from `code_expand`
    /// for lines or `annotations_read` for files and directories.
    #[arg(
        long,
        help = "For stale or moved targets, use the source revision from \
        `stopslop search show` for lines or `stopslop annotations read` for files and directories"
    )]
    pub source_revision: Option<String>,
    /// Source covered by the review.
    #[command(flatten)]
    #[serde(flatten)]
    pub range: SourceRange,
    /// What the reviewer wrote and the workflow it belongs to.
    #[command(flatten)]
    #[serde(flatten)]
    pub feedback: Feedback,
}

/// A reviewer's message and optional workflow link.
#[derive(Debug, Deserialize, clap::Args, schemars::JsonSchema, ToSchema)]
pub struct Feedback {
    /// Subject shared by related notes, for example std/io.
    #[arg(long)]
    #[schema(min_length = 1, max_length = 80)]
    #[schemars(length(min = 1, max = 80))]
    pub group: String,
    /// What the selected code does and why it merits attention.
    #[arg(long)]
    #[schema(min_length = 1, max_length = 4000)]
    #[schemars(length(min = 1, max = 4000))]
    pub note: String,
    /// Optional project-local workflow run id. Omit for a standalone annotation.
    #[arg(long)]
    #[schema(minimum = 1)]
    #[schemars(range(min = 1))]
    pub workflow_id: Option<i64>,
}

// Deriving a flattened range produces allOf and makes scope mandatory on input.
// HTTP field diagnostics need a single closed object with only the input requirements.
impl PartialSchema for Draft {
    fn schema() -> RefOr<Schema> {
        let mut input = edit_fields().build();
        for fields in [SourceRange::schema(), Feedback::schema()] {
            if let RefOr::T(Schema::Object(fields)) = fields {
                input.required.extend(fields.required);
                input.properties.extend(fields.properties);
            }
        }
        input.required.retain(|name| name != "scope");
        input.into()
    }
}

impl ToSchema for Draft {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("AnnotationInput")
    }

    fn schemas(schemas: &mut Vec<(String, RefOr<Schema>)>) {
        SourceRange::schemas(schemas);
        Feedback::schemas(schemas);
    }
}

fn optional(kind: Type, help: &str) -> ObjectBuilder {
    ObjectBuilder::new()
        .schema_type(SchemaType::from_iter([kind, Type::Null]))
        .description(Some(help))
}

fn edit_fields() -> ObjectBuilder {
    let id =
        optional(Type::Integer, "Supply the annotation id only when replacing an existing note.")
            .format(Some(SchemaFormat::KnownFormat(KnownFormat::Int64)))
            .minimum(Some(1));
    let revision =
        optional(Type::String, "Revision returned by `annotations_read`. Required when editing.");
    let source = optional(
        Type::String,
        "For stale or moved targets, pass the current source revision from `code_expand`\nfor lines or `annotations_read` for files and directories.",
    );
    ObjectBuilder::new()
        .description(Some("One review of a range, file or directory."))
        .additional_properties(Some(AdditionalProperties::FreeForm(false)))
        .property("id", id)
        .property("revision", revision)
        .property(crate::ranking::SOURCE_REVISION, source)
}

impl Feedback {
    fn validate(&self) -> Result<()> {
        valid_group(&self.group)?;
        let note = self.note.trim();
        ensure!(
            !note.is_empty() && note.chars().count() <= 4000 && !note.contains('\0'),
            InvalidArgument,
            field = "note",
            "expected 1 to 4000 characters"
        );
        Ok(())
    }
}

impl Draft {
    /// Require explicit evidence of the source reviewed by the author.
    ///
    /// # Errors
    /// A missing revision. Saving checks the supplied revision against the current source.
    pub fn require_source_revision(&self) -> Result<()> {
        ensure!(
            self.source_revision.is_some(),
            error::Error::failed_precondition(match self.range.scope {
                Scope::Lines => "review the current selection with code_expand or stopslop --json search show and supply source_revision",
                _ => "review the current target with annotations_read and supply source_revision",
            }).with_reason("missing_source_revision")
        );
        Ok(())
    }

    pub(super) fn validate(&self) -> Result<()> {
        self.range.scope.validate(&self.range.path)?;
        self.feedback.validate()?;
        self.range.lines()?;
        self.check_revision()?;
        if let Some(run) = self.feedback.workflow_id {
            valid_run(run)?;
        }
        Ok(())
    }

    fn check_revision(&self) -> Result<()> {
        let problem = if let Some(id) = self.id {
            valid_id(id)?;
            "read the annotation before editing"
        } else {
            "omit when creating an annotation"
        };
        ensure!(
            self.id.is_some() == self.revision.is_some(),
            InvalidArgument,
            field = "revision",
            "{problem}"
        );
        Ok(())
    }
}

impl SourceRange {
    pub(super) fn same_source(&self, other: &Self) -> bool {
        self.path == other.path && self.scope == other.scope
    }

    pub(super) fn matches(&self, other: &Self) -> bool {
        self.same_source(other)
            && self.start_line == other.start_line
            && self.last() == other.last()
    }

    pub(super) fn lines(&self) -> Result<()> {
        if self.scope != Scope::Lines {
            ensure!(
                self.start_line.is_none() && self.end_line.is_none(),
                InvalidArgument,
                field = START_LINE,
                "omit line numbers for file and directory notes"
            );
            return Ok(());
        }
        ensure!(
            self.start_line.is_some_and(|first| first > 0),
            InvalidArgument,
            field = START_LINE,
            "expected a positive line number"
        );
        ensure!(
            self.last() >= self.start_line,
            InvalidArgument,
            field = END_LINE,
            "must be at or after start_line"
        );
        Ok(())
    }

    pub(super) fn last(&self) -> Option<u32> {
        self.end_line.or(self.start_line)
    }
}

fn valid_group(group: &str) -> Result<()> {
    let name = group.trim();
    ensure!(
        !name.is_empty() && name.chars().count() <= 80 && !group.chars().any(char::is_control),
        InvalidArgument,
        field = "group",
        "expected a single line of 1 to 80 characters"
    );
    Ok(())
}

pub(super) fn valid_id(id: i64) -> Result<()> {
    ensure!(id > 0, InvalidArgument, field = "id", "expected a positive annotation id");
    Ok(())
}

pub(super) fn valid_run(id: i64) -> Result<()> {
    ensure!(id > 0, InvalidArgument, field = crate::WORKFLOW_ID, "expected a positive run id");
    Ok(())
}

/// Which targets to include in a list of source reviews.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Default,
    Deserialize,
    Serialize,
    clap::ValueEnum,
    schemars::JsonSchema,
    ToSchema,
    strum::Display,
    strum::EnumString,
)]
#[schema(as = AnnotationAvailability)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum Availability {
    /// Targets in the current source tree, including changed or unreadable source.
    #[default]
    Active,
    /// Files outside the current source tree and directories with no source files.
    Unavailable,
}

/// All supplied filters must match.
#[derive(Default)]
pub struct AnnotationFilter<'a> {
    /// Exact repository-relative path.
    pub path: Option<&'a str>,
    /// Limit code exploration to these files and notes on their parent directories.
    pub sources: &'a [&'a str],
    /// Subject shared by related notes.
    pub group: Option<&'a str>,
    /// Workflow that produced these annotations.
    pub workflow_id: Option<i64>,
    /// Defaults to active notes. Select unavailable notes to recover earlier reviews.
    pub availability: Availability,
    /// Only annotations with this review status.
    pub stale: Option<bool>,
}

impl AnnotationFilter<'_> {
    pub(super) fn validate(&self) -> Result<()> {
        if let Some(path) = self.path {
            crate::folders::validate(path)?;
        }
        if let Some(group) = self.group {
            valid_group(group)?;
        }
        if let Some(id) = self.workflow_id {
            valid_run(id)?;
        }
        Ok(())
    }
}
