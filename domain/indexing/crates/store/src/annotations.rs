//! Grouped notes on source ranges. A stale note keeps its original location for review.
mod input;
mod source;
mod storage;

use crate::{database, database_error};
use anyhow::{Context as _, Result};
use error::Error;
pub use input::{AnnotationFilter, Draft};
use rusqlite::{Connection, TransactionBehavior};
use serde::Serialize;
use source::{Source, SourceTree};
use std::path::Path;
use storage::AnnotationRow;
pub use storage::{Annotation, Content, SourceRange};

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
    filters.validate()?;
    let Some(db) = database::project(root, false)? else {
        return Ok(List::default());
    };
    let rows = storage::load(&db, None, filters)?;
    if rows.is_empty() {
        return Ok(List::default());
    }
    let sources = SourceTree::new(root)?;
    let mut list = List::default();
    let mut pending = rows.into_iter().peekable();
    while let Some(first) = pending.next() {
        let path = first.content.range.path.clone();
        let same_file =
            std::iter::from_fn(|| pending.next_if(|row| row.content.range.path == path));
        let text = sources.load(&path).ok();
        list.append(text.as_deref(), std::iter::once(first).chain(same_file))?;
    }
    if let Some(stale) = filters.stale {
        list.annotations.retain(|item| item.stale == stale);
    }
    Ok(list)
}

impl List {
    fn append(
        &mut self,
        text: Option<&str>,
        rows: impl Iterator<Item = AnnotationRow>,
    ) -> Result<()> {
        let source = text.map(Source::new);
        for row in rows {
            self.annotations.push(row.observe(source.as_ref())?);
        }
        Ok(())
    }
}

fn write<T>(root: &Path, change: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
    let mut db = database::project(root, true)?
        .context(Error::failed_precondition("run `stopslop init` before saving annotations"))?;
    let tx =
        db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(database_error)?;
    let result = change(&tx)?;
    tx.commit().map_err(database_error)?;
    Ok(result)
}

/// Create or replace one reviewed annotation.
///
/// # Errors
/// Reject invalid lines, missing sources, unknown workflow runs and conflicting edits.
pub fn save(root: &Path, input: &Draft) -> Result<Annotation> {
    input.validate()?;
    let sources = SourceTree::new(root)?;
    write(root, |db| {
        let contents = sources.load(&input.path)?;
        let source = Source::new(&contents);
        let changed = if let Some(id) = input.id {
            AnnotationRow::lookup(db, id)?.needs_review(input, &sources, &source)?
        } else {
            false
        };
        let digest = source.review(input, changed)?;
        storage::put(db, input, &digest)?.observe(Some(&source))
    })
}

/// Delete one note using the revision that was actually reviewed.
///
/// # Errors
/// Invalid or unknown id, changed revision or storage failure.
pub fn delete(root: &Path, id: i64, revision: &str) -> Result<()> {
    input::valid_id(id)?;
    let sources = SourceTree::new(root)?;
    write(root, |db| {
        AnnotationRow::lookup(db, id)?.current(&sources)?.check(revision)?;
        db.execute("DELETE FROM annotation WHERE id = ?1", [id]).map_err(database_error)?;
        Ok(())
    })
}
