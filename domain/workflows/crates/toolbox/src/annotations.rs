//! Source annotations shared by the terminal and tool registry.
use crate::tool::MOST_BYTES;
use anyhow::{Result, ensure};
use error::Kind;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::Path;
use store::annotations::{self, Annotation, AnnotationFilter, Draft};

/// Read, save or delete notes on source lines.
#[derive(Deserialize, JsonSchema, clap::Subcommand)]
#[serde(deny_unknown_fields)]
pub enum Annotations {
    /// Read one annotation by id alone, or list matching annotations. Pass `next` as `offset` with the same filters to continue.
    /// After edits or deletions, restart without `offset` to avoid skipping notes.
    #[serde(rename = "annotations_read")]
    #[command(
        about = "Read one annotation by ID or list matching notes. After edits or deletions, restart without --offset."
    )]
    Read {
        /// Exact annotation id. Omit to list annotations.
        #[schemars(range(min = 1))]
        id: Option<i64>,
        // Explicit fields keep the failing argument visible to serde_path_to_error.
        /// Exact repository-relative source path.
        #[arg(long)]
        path: Option<String>,
        /// Exact annotation group.
        #[arg(long)]
        group: Option<String>,
        /// Notes linked to this workflow run.
        #[arg(long)]
        #[schemars(range(min = 1))]
        workflow_id: Option<i64>,
        /// Match changed or unchanged source lines.
        #[arg(long, num_args = 0..=1, default_missing_value = "true")]
        stale: Option<bool>,
        /// The previous page's next value. Omit after edits or deletions to restart the list.
        #[arg(long)]
        offset: Option<usize>,
    },
    /// Create or replace a note on source lines. Pass the `code_expand` revision as `source_revision` to check the file, or omit it on creation to use the current file.
    /// Replacements require the annotation revision and, for stale or moved targets, a fresh `source_revision`.
    #[serde(rename = "annotations_save")]
    #[command(
        about = "Create a note or replace one with --id and --revision. For stale or moved lines, pass source_revision from `stopslop --json search show PATH:LINE` as --source-revision."
    )]
    Save(Draft),
    /// Delete one annotation using the revision returned by `annotations_read`.
    #[serde(rename = "annotations_delete")]
    #[command(about = "Delete a note using the revision from stopslop annotations read ID.")]
    Delete {
        /// Exact annotation id.
        #[schemars(range(min = 1))]
        id: i64,
        /// Current annotation revision.
        #[arg(long)]
        revision: String,
    },
}

/// Structured replies shared by the terminal and MCP.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum AnnotationReply {
    /// A saved or requested annotation.
    Item(Annotation),
    /// The requested page, in source order.
    Page {
        /// Matching annotations.
        annotations: Vec<Annotation>,
        /// Offset for the next page.
        #[serde(skip_serializing_if = "Option::is_none")]
        next: Option<usize>,
    },
    /// Confirmation of removal.
    Deleted {
        /// Project-local identifier.
        id: i64,
    },
}

impl Annotations {
    /// Apply an annotation operation to a resolved project root.
    ///
    /// # Errors
    /// Invalid selections, unreadable files, concurrent edits or storage failures.
    pub fn answer(self, root: &Path) -> Result<AnnotationReply> {
        match self {
            Self::Read { id, path, group, workflow_id, stale, offset } => {
                let filters = AnnotationFilter {
                    path: path.as_deref(),
                    group: group.as_deref(),
                    workflow_id,
                    stale,
                };
                read(root, id, &filters, offset)
            }
            Self::Save(input) => annotations::save(root, &input).map(AnnotationReply::Item),
            Self::Delete { id, revision } => {
                annotations::delete(root, id, &revision)?;
                Ok(AnnotationReply::Deleted { id })
            }
        }
    }
}

fn read(
    root: &Path,
    id: Option<i64>,
    filters: &AnnotationFilter<'_>,
    offset: Option<usize>,
) -> Result<AnnotationReply> {
    if let Some(id) = id {
        ensure!(
            filters.path.is_none()
                && filters.group.is_none()
                && filters.workflow_id.is_none()
                && filters.stale.is_none()
                && offset.is_none(),
            Kind::InvalidArgument
                .message("annotation id cannot be combined with filters or offset")
        );
        return Annotation::read(root, id).map(AnnotationReply::Item);
    }
    let list = annotations::list(root, filters)?;
    let offset = offset.unwrap_or_default();
    let mut annotations = list.annotations;
    let count = page_size(annotations.get(offset..).unwrap_or_default())?;
    let next = (offset.saturating_add(count) < annotations.len()).then(|| offset + count);
    annotations.drain(..offset.min(annotations.len()));
    annotations.truncate(count);
    Ok(AnnotationReply::Page { annotations, next })
}

fn page_size(rest: &[impl Serialize]) -> Result<usize> {
    // Reserve the envelope and a full-width offset. Count escaped JSON, including separators.
    let mut budget = MOST_BYTES - 64;
    let mut count = 0;
    for item in rest.iter().take(50) {
        let bytes = serde_json::to_vec(item)?.len() + 1;
        if count > 0 && bytes > budget {
            break;
        }
        budget = budget.saturating_sub(bytes);
        count += 1;
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::{Result, page_size};
    use serde_json::json;

    #[test]
    fn limits_page_length() -> Result<()> {
        assert_eq!(page_size(&[0; 51])?, 50);
        assert_eq!(page_size(&[0; 1])?, 1);
        assert_eq!(page_size(&[0; 0])?, 0);
        Ok(())
    }

    #[test]
    fn budgets_escaped_notes() -> Result<()> {
        let note = json!({"note":"\u{0001}".repeat(4000)});
        assert_eq!(page_size(&[&note, &note])?, 1);
        Ok(())
    }
}
