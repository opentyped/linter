//! Source annotations shared by the terminal and tool registry.
use crate::tool::MOST_BYTES;
use anyhow::Result;
use error::Kind;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::Path;
use store::annotations::{
    self, Annotation, AnnotationFilter, AnnotationTarget, Availability, Draft, Scope,
};

/// Read, save or delete notes on lines, files or directories.
#[derive(Deserialize, JsonSchema, clap::Subcommand)]
#[serde(deny_unknown_fields)]
pub enum Annotations {
    /// Read by id alone or list notes. Paths match exactly. Use `code_expand` for inherited notes.
    /// For a destination revision instead of notes, supply only `path` and `scope`.
    /// Continue with `next` as `offset` and the same filters. Restart without `offset` after edits or deletions.
    #[serde(rename = "annotations_read")]
    #[command(about = "Read one note by ID or list matching notes. Paths match exactly. \
            After edits or deletions, restart without --offset.")]
    Read {
        /// Exact annotation id. Omit to list annotations.
        #[schemars(range(min = 1))]
        id: Option<i64>,
        // Explicit fields keep the failing argument visible to serde_path_to_error.
        /// Exact project-relative path. Use `.` for the root directory.
        #[arg(long)]
        path: Option<String>,
        /// With --path only, preview the source revision even if no note exists.
        #[arg(long, value_enum)]
        scope: Option<Scope>,
        /// Exact annotation group.
        #[arg(long)]
        group: Option<String>,
        /// Notes linked to this workflow run.
        #[arg(long)]
        #[schemars(range(min = 1))]
        workflow_id: Option<i64>,
        /// List active notes by default. Select unavailable to recover notes outside the source tree.
        #[arg(long, value_enum)]
        availability: Option<Availability>,
        /// Match changed or unchanged targets.
        #[arg(long, num_args = 0..=1, default_missing_value = "true")]
        stale: Option<bool>,
        /// The previous page's next value. Omit after edits or deletions to restart the list.
        #[arg(long)]
        offset: Option<usize>,
    },
    /// Save a note at a project-relative path. The default `scope` is `lines`, with required
    /// `start_line` and optional `end_line`. For `file` or `directory`, omit both. Use `.` for the root directory.
    /// New notes in an assignment link to its run automatically. For edits, copy `id`, `revision` and `workflow_id` from `annotations_read`.
    /// After reviewing stale or moved targets, pass `source_revision` from `annotations_read(path, scope)`
    /// for files and directories or the `code_expand` revision for lines.
    #[serde(rename = "annotations_save")]
    #[command(
        about = "Save a note on lines (default), a file or a directory.",
        long_about = "For lines (default), use --start-line and optionally --end-line. \
            Omit both for --scope=file or --scope=directory. Use --path=. for the project root.\n\n\
            For edits, keep --id, --revision and any --workflow-id. After reviewing stale or moved \
            targets, pass --source-revision from `stopslop --json search show PATH:LINE` for lines \
            or `stopslop --json annotations read --path PATH --scope file|directory`."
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
    /// A preview for a new or moved note.
    Target(AnnotationTarget),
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
    /// Link a new annotation to its assignment. Preserve unchanged links when local history is gone.
    ///
    /// # Errors
    /// Invalid content, a conflicting revision or an unknown workflow run.
    pub fn write(root: &Path, run: Option<i64>, mut input: Draft) -> Result<Annotation> {
        let run = crate::scope::write_run(root, run)?;
        if input.id.is_none() {
            input.feedback.workflow_id = input.feedback.workflow_id.or(run);
        }
        annotations::save_checked(root, &input, |id| crate::scope::check_link(root, run, id))
    }

    /// Apply an annotation operation to a resolved project root.
    ///
    /// # Errors
    /// Invalid selections, unreadable files, concurrent edits or storage failures.
    pub fn answer(self, root: &Path) -> Result<AnnotationReply> {
        self.in_run(root, None)
    }

    pub(super) fn execute(
        self,
        scope: &crate::scope::Scope<'_>,
        target: &mut crate::activity::Target,
    ) -> Result<String> {
        let write = !matches!(self, Self::Read { .. });
        let (root, run) = scope.notes(write)?;
        target.run = run;
        let answer = self.in_run(&root, run)?;
        if let AnnotationReply::Item(note) = &answer {
            target.run = target.run.or(note.content.workflow_id);
        }
        Ok(serde_json::to_string(&answer)?)
    }

    fn in_run(self, root: &Path, run: Option<i64>) -> Result<AnnotationReply> {
        match self {
            Self::Read {
                id: None,
                path: Some(path),
                scope: Some(scope),
                group: None,
                workflow_id: None,
                availability: None,
                stale: None,
                offset: None,
            } => AnnotationTarget::read(root, path, scope).map(AnnotationReply::Target),
            Self::Read { scope: Some(_), .. } => Err(Kind::InvalidArgument
                .message("to preview a target supply only path and scope")
                .into()),
            Self::Read {
                id: Some(id),
                path: None,
                scope: None,
                group: None,
                workflow_id: None,
                availability: None,
                stale: None,
                offset: None,
            } => Annotation::read(root, id).map(AnnotationReply::Item),
            Self::Read { id: Some(_), .. } => Err(Kind::InvalidArgument
                .message("annotation id cannot be combined with filters or offset")
                .into()),
            Self::Read { path, group, workflow_id, availability, stale, offset, .. } => {
                let filters = AnnotationFilter {
                    path: path.as_deref(),
                    group: group.as_deref(),
                    workflow_id,
                    availability: availability.unwrap_or_default(),
                    stale,
                    ..Default::default()
                };
                page(root, &filters, offset)
            }
            Self::Save(input) => Self::write(root, run, input).map(AnnotationReply::Item),
            Self::Delete { id, revision } => {
                crate::scope::write_run(root, run)?;
                annotations::delete(root, id, &revision)?;
                Ok(AnnotationReply::Deleted { id })
            }
        }
    }
}

fn page(
    root: &Path,
    filters: &AnnotationFilter<'_>,
    offset: Option<usize>,
) -> Result<AnnotationReply> {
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
