//! Grouped notes on source ranges, files and directories. Stale notes keep their original target.
mod input;
mod source;
mod storage;

use crate::{
    database::{BUSY_TIMEOUT, ProjectAccess::ReadWrite, open_existing_project},
    database_error,
    ranking::{Query, Ranker, Reviewed},
};
use anyhow::{Context as _, Result};
use error::Error;
pub use input::{AnnotationFilter, Availability, Draft, Feedback, Scope, SourceRange};
use rusqlite::{Transaction, TransactionBehavior};
use serde::Serialize;
use source::{Inventory, SourceTree};
use std::{collections::BTreeSet, path::Path};
pub use storage::{Annotation, Content};
use storage::{AnnotationRow, snapshot};

/// A destination can be reviewed before it has any annotations.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AnnotationTarget {
    /// Path relative to the project root.
    pub path: String,
    /// What a note at this path would cover.
    pub scope: Scope,
    /// Supply this revision when moving a note to this destination.
    pub source_revision: String,
}

impl AnnotationTarget {
    /// Capture the current source without creating a note.
    ///
    /// # Errors
    /// Invalid, unavailable or unreadable source.
    pub fn read(root: &Path, path: String, scope: Scope) -> Result<Self> {
        scope.validate(&path)?;
        let source = SourceTree::new(root)?.load(&path, scope)?;
        Ok(Self { path, scope, source_revision: source.revision })
    }
}

/// Matching annotations in file and source order.
#[derive(Debug, Default, Serialize, utoipa::ToSchema)]
#[schema(as = AnnotationList)]
pub struct List {
    /// Notes matching all requested filters.
    pub annotations: Vec<Annotation>,
}

/// Read matching notes, evaluating each file once.
///
/// # Errors
/// Invalid filters or an unreadable repository or database.
pub fn list(root: &Path, filters: &AnnotationFilter<'_>) -> Result<List> {
    let (sources, rows) = matching(root, filters)?;
    Ok(List { annotations: observe(sources, rows, filters.stale)? })
}

// Filter before paging or ranking so unavailable notes never crowd out active hits.
// Use the same source inventory to check revisions, reading only the ranked candidates.
fn matching<'a>(
    root: &'a Path,
    filters: &AnnotationFilter<'_>,
) -> Result<(SourceTree<'a>, Vec<AnnotationRow>)> {
    filters.validate()?;
    let mut rows = snapshot(root, |db| storage::load(db, None, filters))?.unwrap_or_default();
    if rows.is_empty() {
        return Ok((SourceTree::empty(root), rows));
    }
    let mut inventory = Inventory::read(root)?;
    rows.retain(|row| inventory.availability(&row.content.range) == filters.availability);
    Ok((inventory.sources, rows))
}

/// Check a run's notes and any earlier IDs it cites under the workflow's write lock.
///
/// # Errors
/// Unreadable annotations or repository.
pub fn for_workflow(
    db: &Transaction<'_>,
    root: &Path,
    run: i64,
    reused: &BTreeSet<i64>,
) -> Result<Vec<Annotation>> {
    let workflow_id = reused.is_empty().then_some(run);
    let mut rows =
        storage::load(db, None, &AnnotationFilter { workflow_id, ..Default::default() })?;
    rows.retain(|row| row.content.workflow_id == Some(run) || reused.contains(&row.content.id));
    // A missing target must still invalidate the workflow's evidence.
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    observe(SourceTree::new(root)?, rows, None)
}

#[derive(Serialize)]
struct Location {
    id: i64,
    group: String,
    #[serde(flatten)]
    range: SourceRange,
}

/// Search note text and source paths, filtering against live source revisions.
///
/// # Errors
/// Invalid filters, unreadable project storage, or encoder failure.
pub fn search(
    root: &Path,
    ranker: &Ranker,
    query: &Query<'_>,
    filter: &AnnotationFilter<'_>,
) -> Result<serde_json::Value> {
    let (sources, rows) = matching(root, filter)?;
    let records = rows.into_iter().map(AnnotationRow::record).collect();
    let result = ranker.reviewed(query, records, filter.stale, |rows| {
        let notes = observe(sources, rows, None)?;
        Ok(notes.into_iter().map(Location::reviewed).collect())
    })?;
    Ok(serde_json::to_value(result)?)
}

impl Location {
    fn reviewed(note: Annotation) -> Reviewed<Self> {
        let item = note.content;
        let target = Self { id: item.id, range: item.range, group: item.group };
        Reviewed { target, stale: note.stale, workflow_id: item.workflow_id }
    }
}

fn observe(
    mut sources: SourceTree<'_>,
    rows: Vec<AnnotationRow>,
    stale: Option<bool>,
) -> Result<Vec<Annotation>> {
    // Keep query order while releasing each file's text before hashing directories.
    let mut slots: Vec<_> = (0..rows.len()).map(|_| None).collect();
    let (mut lines, whole): (Vec<_>, Vec<_>) = rows
        .into_iter()
        .zip(&mut slots)
        .partition(|(row, _)| row.content.range.scope == Scope::Lines);
    // Search results arrive in score order. Consume all line ranges for a file together.
    lines.sort_by(|(a, _), (b, _)| a.content.range.path.cmp(&b.content.range.path));
    let mut pending = lines.into_iter().chain(whole).peekable();
    while let Some((first, slot)) = pending.next() {
        let target = &first.content.range;
        let source = sources.load(&target.path, target.scope).ok();
        let target = &slot.insert(first.observe(source.as_ref())?).content.range;
        while let Some((row, slot)) =
            pending.next_if(|(row, _)| row.content.range.same_source(target))
        {
            *slot = Some(row.observe(source.as_ref())?);
        }
    }
    Ok(slots
        .into_iter()
        .flatten()
        .filter(|item| stale.is_none_or(|expected| item.stale == expected))
        .collect())
}

fn write<T>(
    root: &Path,
    change: impl FnOnce(&Transaction<'_>, &mut SourceTree<'_>) -> Result<T>,
) -> Result<T> {
    let mut db = open_existing_project(root, ReadWrite, BUSY_TIMEOUT)?
        .context(Error::failed_precondition("run `stopslop init` before saving annotations"))?;
    let tx =
        db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(database_error)?;
    // Both membership and file evidence must reflect any wait for the writer lock.
    let result = change(&tx, &mut SourceTree::new(root)?)?;
    tx.commit().map_err(database_error)?;
    Ok(result)
}

/// Create or replace one reviewed annotation.
///
/// # Errors
/// Reject invalid lines, missing sources, unknown workflow runs and conflicting edits.
pub fn save(root: &Path, input: &Draft) -> Result<Annotation> {
    save_checked(root, input, |_, _| Ok(()))
}

/// Check a new or changed link against the run's stored snapshot in the write transaction.
///
/// # Errors
/// As for [`save`]. A refused link rolls back the entire edit.
pub fn save_checked(
    root: &Path,
    input: &Draft,
    check: impl FnOnce(i64, &str) -> Result<()>,
) -> Result<Annotation> {
    input.validate()?;
    write(root, |db, sources| {
        let previous = input.id.map(|id| AnnotationRow::lookup(db, id)).transpose()?;
        let linked = previous.as_ref().and_then(|row| row.content.workflow_id);
        if let Some(row) = &previous
            && input.range.scope != Scope::Lines
        {
            sources.reserve_lines(&row.content.range);
        }
        let source = sources.load(&input.range.path, input.range.scope)?;
        let changed = if let Some(row) = previous {
            let old = row.before_edit(&input.range, sources, &source)?;
            old.authorize(db, input.revision.as_deref().unwrap_or_default())?;
            old.stale || !old.content.range.matches(&input.range)
        } else {
            false
        };
        let digest = source.review(input, changed)?;
        storage::check_link(db, linked, input.feedback.workflow_id, check)?;
        storage::put(db, input, &digest)?.observe(Some(&source))
    })
}

/// Delete one note using the revision that was actually reviewed.
///
/// # Errors
/// Invalid or unknown id, changed revision or storage failure.
pub fn delete(root: &Path, id: i64, revision: &str) -> Result<()> {
    input::valid_id(id)?;
    write(root, |db, sources| {
        AnnotationRow::lookup(db, id)?.current(sources)?.authorize(db, revision)?;
        db.execute("DELETE FROM annotation WHERE id = ?1", [id]).map_err(database_error)?;
        Ok(())
    })
}
