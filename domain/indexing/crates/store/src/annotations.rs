//! Grouped notes on source ranges, files and directories. Stale notes keep their original target.
mod input;
mod source;
mod storage;

use crate::{
    embedding::DigestMap,
    ranking::{ANNOTATION, Query, Ranker, Record, Reviewed, SOURCE_REVISION},
    resources,
};
use anyhow::Result;
pub use input::{AnnotationFilter, Availability, Draft, Feedback, Scope, SourceRange};
use serde::Serialize;
use serde_json::json;
use source::{Inventory, SourceTree};
use std::{collections::BTreeSet, path::Path};
use storage::AnnotationRow;
pub use storage::{Annotation, Content, FOLDER, path};

/// Local lock file shared by annotation writers.
pub const LOCK: &str = "annotations.lock";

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
/// Invalid filters or an unreadable repository.
pub fn list(root: &Path, filters: &AnnotationFilter<'_>) -> Result<List> {
    filters.validate()?;
    let mut rows = storage::load(root, filters)?;
    let sources = available(root, filters.availability, &mut rows, |row| &row.content.range)?;
    Ok(List { annotations: observe(sources, rows, filters.stale)? })
}

// Use the same inventory for selection and review. A hidden note stays in the
// shared cache, but cannot crowd out active hits before the result limit.
fn available<'a, T>(
    root: &'a Path,
    wanted: Availability,
    rows: &mut Vec<T>,
    target: impl Fn(&T) -> &SourceRange,
) -> Result<SourceTree<'a>> {
    if rows.is_empty() {
        return Ok(SourceTree::empty(root));
    }
    let mut inventory = Inventory::read(root)?;
    rows.retain(|row| inventory.availability(target(row)) == wanted);
    Ok(inventory.sources)
}

/// Check a run's notes and any earlier IDs it cites.
///
/// # Errors
/// Unreadable annotations or repository.
pub fn for_workflow(root: &Path, run: i64, reused: &BTreeSet<i64>) -> Result<Vec<Annotation>> {
    input::valid_run(run)?;
    let workflow_id = reused.is_empty().then_some(run);
    let mut rows = storage::load(root, &AnnotationFilter { workflow_id, ..Default::default() })?;
    rows.retain(|row| row.content.workflow_id == Some(run) || reused.contains(&row.content.id));
    // A missing target must still invalidate the workflow's evidence.
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    observe(SourceTree::new(root)?, rows, None)
}

#[derive(Serialize)]
pub(crate) struct Location {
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
    filter.validate()?;
    let snapshot = || {
        let mut inputs = DigestMap::default();
        let records = index(root, &mut inputs, Some(filter))?;
        Ok((inputs, records))
    };
    query.reconciled(root, ANNOTATION, snapshot, |query, records| {
        if let Some(records) = records {
            return Ok(serde_json::to_value(ranker.reviewed(query, records, filter.stale, Ok)?)?);
        }
        let mut rows = storage::load(root, filter)?;
        let sources = available(root, filter.availability, &mut rows, |row| &row.content.range)?;
        let records = rows.into_iter().map(|row| row.content.record().map(|()| row)).collect();
        let hits = ranker.reviewed(query, records, filter.stale, |rows| {
            let notes = observe(sources, rows, None)?;
            Ok(notes.into_iter().map(Location::reviewed).collect())
        })?;
        Ok(serde_json::to_value(hits)?)
    })
}

pub(crate) fn index(
    root: &Path,
    inputs: &mut DigestMap,
    filter: Option<&AnnotationFilter<'_>>,
) -> Result<Vec<Record<Reviewed<Location>>>> {
    let rows = storage::load(root, &AnnotationFilter::default())?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let mut inventory = Inventory::read(root)?;
    // Keep unavailable and filtered notes in the cache. Only rank the requested subset.
    let selected = rows
        .iter()
        .map(|row| {
            filter.is_some_and(|f| {
                row.content.matches(f)
                    && inventory.availability(&row.content.range) == f.availability
            })
        })
        .collect::<Vec<_>>();
    let mut records = Vec::new();
    for (note, selected) in observe(inventory.sources, rows, None)?.into_iter().zip(selected) {
        let item = &note.content;
        let record = item.record();
        let mut source = serde_json::to_value(&item.range)?;
        source["kind"] = json!(ANNOTATION);
        source["id"] = json!(record.id);
        source["resource"] = json!(path(item.id));
        source["revision"] = json!(note.revision);
        source["stale"] = json!(note.stale);
        source["group"] = json!(item.group);
        if let Some(revision) = &note.source_revision {
            source[SOURCE_REVISION] = json!(revision);
        }
        inputs.passages(&record, source);
        if selected {
            records.push(record.map(|()| Location::reviewed(note)));
        }
    }
    Ok(records)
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

/// Create or replace one reviewed annotation.
///
/// # Errors
/// Reject invalid lines, missing sources and conflicting edits.
pub fn save(root: &Path, input: &Draft) -> Result<Annotation> {
    save_checked(root, input, |_| Ok(()))
}

/// Check a new or changed link before publishing the annotation.
///
/// # Errors
/// As for [`save`]. A refused link leaves the annotation untouched.
pub fn save_checked(
    root: &Path,
    input: &Draft,
    check: impl FnOnce(i64) -> Result<()>,
) -> Result<Annotation> {
    input.validate()?;
    let _lock = resources::lock(root, LOCK)?;
    let mut sources = SourceTree::new(root)?;
    let (file, id, previous) = if let Some(id) = input.id {
        let (file, row) = storage::lookup(root, id)?;
        if input.range.scope != Scope::Lines {
            sources.reserve_lines(&row.content.range);
        }
        (file, id, Some(row))
    } else {
        let (file, id) = storage::allocate(root)?;
        (file, id, None)
    };
    crate::tracked::reject_self_link(
        &path(id),
        &input.range.path,
        input.range.scope == Scope::Directory,
    )
    .map_err(|error| error.at("path"))?;
    let source = sources.load(&input.range.path, input.range.scope)?;
    let (changed, generation, linked) = if let Some(row) = previous {
        let generation = row.generation;
        let old = row.before_edit(&input.range, &mut sources, &source)?;
        old.authorize(input.revision.as_deref().unwrap_or_default())?;
        let changed = old.stale || !old.content.range.matches(&input.range);
        (changed, generation, old.content.workflow_id)
    } else {
        (false, 1, None)
    };
    let digest = source.review(input, changed)?;
    if let Some(run) = input.feedback.workflow_id.filter(|&run| Some(run) != linked) {
        check(run)?;
    }
    storage::put(file, id, input, digest, generation)?.observe(Some(&source))
}

/// Delete one note using the revision that was actually reviewed.
///
/// # Errors
/// Invalid or unknown id, changed revision or storage failure.
pub fn delete(root: &Path, id: i64, revision: &str) -> Result<()> {
    input::valid_id(id)?;
    let _lock = resources::lock(root, LOCK)?;
    let (file, row) = storage::lookup(root, id)?;
    row.current(&mut SourceTree::new(root)?)?.authorize(revision)?;
    file.remove()
}
