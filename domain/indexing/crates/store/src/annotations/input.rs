use crate::{
    database::{START_LINE, WORKFLOW_ID},
    tracked,
};
use anyhow::Result;
use error::ensure;
use serde::Deserialize;

/// The lines reviewed with one note. Use `code_expand` to get the source revision.
#[derive(Debug, Deserialize, clap::Args, schemars::JsonSchema, utoipa::ToSchema)]
#[schema(as = AnnotationInput)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    /// Supply the annotation id only when replacing an existing note.
    #[arg(long)]
    #[schema(minimum = 1)]
    #[schemars(range(min = 1))]
    pub id: Option<i64>,
    /// Revision returned by `annotations_read`. Required when editing.
    #[arg(long)]
    pub revision: Option<String>,
    /// Whole-file revision from `code_expand`. Required to review stale or moved selections.
    #[arg(long)]
    pub source_revision: Option<String>,
    /// Repository-relative source path.
    #[arg(long)]
    pub path: String,
    /// First selected line, starting at 1.
    #[arg(long)]
    #[schema(minimum = 1)]
    #[schemars(range(min = 1))]
    pub start_line: u32,
    /// Inclusive last line. Omit for a single line.
    #[arg(long)]
    #[schema(minimum = 1)]
    #[schemars(range(min = 1))]
    pub end_line: Option<u32>,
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

impl Draft {
    pub(super) fn validate(&self) -> Result<()> {
        tracked::validate(&self.path)?;
        valid_group(&self.group)?;
        let note = self.note.trim();
        ensure!(
            !note.is_empty() && note.chars().count() <= 4000 && !note.contains('\0'),
            InvalidArgument,
            field = "note",
            "expected 1 to 4000 characters"
        );
        self.lines()?;
        self.check_revision()?;
        if let Some(run) = self.workflow_id {
            valid_run(run)?;
        }
        Ok(())
    }

    fn check_revision(&self) -> Result<()> {
        if let Some(id) = self.id {
            valid_id(id)?;
            ensure!(
                self.revision.is_some(),
                InvalidArgument,
                field = "revision",
                "read the annotation before editing"
            );
        } else {
            ensure!(
                self.revision.is_none(),
                InvalidArgument,
                field = "revision",
                "omit when creating an annotation"
            );
        }
        Ok(())
    }

    fn lines(&self) -> Result<()> {
        ensure!(
            self.start_line > 0,
            InvalidArgument,
            field = START_LINE,
            "expected a positive line number"
        );
        ensure!(
            self.last() >= self.start_line,
            InvalidArgument,
            field = "end_line",
            "must be at or after start_line"
        );
        Ok(())
    }

    pub(super) fn last(&self) -> u32 {
        self.end_line.unwrap_or(self.start_line)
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

fn valid_run(id: i64) -> Result<()> {
    ensure!(id > 0, InvalidArgument, field = WORKFLOW_ID, "expected a positive run id");
    Ok(())
}

/// All supplied filters must match.
#[derive(Default)]
pub struct AnnotationFilter<'a> {
    /// Repository-relative file path.
    pub path: Option<&'a str>,
    /// Subject shared by related notes.
    pub group: Option<&'a str>,
    /// Workflow that produced these annotations.
    pub workflow_id: Option<i64>,
    /// Only annotations with this review status.
    pub stale: Option<bool>,
}

impl AnnotationFilter<'_> {
    pub(super) fn validate(&self) -> Result<()> {
        if let Some(path) = self.path {
            tracked::validate(path)?;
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
