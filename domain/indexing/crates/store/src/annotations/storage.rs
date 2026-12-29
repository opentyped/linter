use super::{
    input::{self, AnnotationFilter, Draft, Scope, SourceRange},
    source::{Source, SourceTree},
};
use crate::database::{
    self, ANNOTATION, BUSY_TIMEOUT, ProjectAccess::ReadOnly, open_existing_project,
};
use crate::{Schema, database_error, ranking::Record};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use hash::Sha256;
use rusqlite::{Row, Transaction, params};
use serde::Serialize;
use std::path::Path;

/// A saved review compared with the current source.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Annotation {
    #[serde(flatten)]
    /// Target, feedback and optional workflow link.
    pub content: Content,
    /// True if the lines, file or directory changed, disappeared or cannot be read.
    pub stale: bool,
    /// Identifies the note and its target at read time.
    pub revision: String,
    /// Current whole-file or directory digest for reviewing changes. Absent for lines or missing targets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_revision: Option<String>,
}

impl Annotation {
    /// Old writers cannot verify a whole target. Only release the database guard
    /// after checking its revision, in the same transaction as the edit or deletion.
    pub(super) fn authorize(&self, db: &Transaction<'_>, revision: &str) -> Result<()> {
        ensure!(
            self.revision == revision,
            Error::aborted("annotation or selected source changed, read it again")
                .with_reason("stale_revision")
                .with("id", self.content.id.to_string())
        );
        if self.content.range.scope != Scope::Lines {
            db.execute("UPDATE annotation SET scope = 'lines' WHERE id = ?1", [self.content.id])
                .map_err(database_error)?;
        }
        Ok(())
    }

    /// Read one note with the revision needed for edits.
    ///
    /// # Errors
    /// Invalid or unknown id, unavailable repository or database.
    pub fn read(root: &Path, id: i64) -> Result<Self> {
        input::valid_id(id)?;
        let row =
            snapshot(root, |db| AnnotationRow::lookup(db, id))?.with_context(|| missing(id))?;
        row.current(&mut SourceTree::new(root)?)
    }
}

fn missing(id: i64) -> Error {
    Error::not_found(format!("annotation {id} not found"))
}

/// Reviewed text and provenance, independent of the current source tree.
#[derive(Debug, Serialize, utoipa::ToSchema)]
#[schema(as = AnnotationContent)]
pub struct Content {
    /// Stable project-local identifier.
    pub id: i64,
    /// Project-relative target with line numbers only for line selections.
    #[serde(flatten)]
    pub range: SourceRange,
    /// Subject of the annotation.
    pub group: String,
    /// Review text.
    pub note: String,
    #[schema(required)]
    /// Run the note belongs to, if any.
    pub workflow_id: Option<i64>,
}

// Keep the revision format independent of the public JSON. Line notes predate
// scope, so their field order and omission of scope are part of the contract.
#[derive(Serialize)]
struct RevisionContent<'a> {
    id: i64,
    path: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    scope: Option<Scope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    start_line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    end_line: Option<u32>,
    group: &'a str,
    note: &'a str,
    workflow_id: Option<i64>,
}

impl Content {
    fn evidence(&self) -> RevisionContent<'_> {
        let range = &self.range;
        RevisionContent {
            id: self.id,
            path: &range.path,
            scope: (range.scope != Scope::Lines).then_some(range.scope),
            start_line: range.start_line,
            end_line: range.end_line,
            group: &self.group,
            note: &self.note,
            workflow_id: self.workflow_id,
        }
    }
}

pub(super) struct AnnotationRow {
    pub(super) content: Content,
    digest: String,
    generation: i64,
}

impl AnnotationRow {
    pub(super) fn record(self) -> Record<Self> {
        Record {
            id: self.content.id.to_string(),
            title: format!("{} {}", self.content.group, self.content.range.path),
            body: self.content.note.clone(),
            metadata: self,
        }
    }

    pub(super) fn lookup(db: &Transaction<'_>, id: i64) -> Result<Self> {
        load(db, Some(id), &AnnotationFilter::default())?.pop().with_context(|| missing(id))
    }

    pub(super) fn before_edit(
        self,
        target: &SourceRange,
        sources: &mut SourceTree<'_>,
        source: &Source,
    ) -> Result<Annotation> {
        if self.content.range.same_source(target) {
            self.observe(Some(source))
        } else {
            self.current(sources)
        }
    }

    pub(super) fn current(self, sources: &mut SourceTree<'_>) -> Result<Annotation> {
        let range = &self.content.range;
        let source = sources.load(&range.path, range.scope).ok();
        self.observe(source.as_ref())
    }

    fn row(row: &Row<'_>) -> rusqlite::Result<Self> {
        let scope = row.get::<_, String>(9)?.parse::<Scope>().map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(
                9,
                rusqlite::types::Type::Text,
                Box::new(error),
            )
        })?;
        let lines = scope == Scope::Lines;
        let content = Content {
            id: row.get(0)?,
            range: SourceRange {
                path: row.get(1)?,
                scope,
                start_line: lines.then(|| row.get(2)).transpose()?,
                end_line: lines.then(|| row.get(3)).transpose()?,
            },
            group: row.get(4)?,
            note: row.get(5)?,
            workflow_id: row.get(6)?,
        };
        Ok(Self { content, digest: row.get(7)?, generation: row.get(8)? })
    }

    pub(super) fn observe(self, source: Option<&Source>) -> Result<Annotation> {
        let live = source.and_then(|s| s.digest(&self.content.range));
        let stale = live.as_ref() != Some(&self.digest);
        let evidence = (self.content.evidence(), self.generation, self.digest, &live);
        let revision = Sha256::of(&serde_json::to_vec(&evidence)?).to_string();
        let source_revision = live.filter(|_| self.content.range.scope != Scope::Lines);
        Ok(Annotation { content: self.content, stale, revision, source_revision })
    }
}

// A concurrent first save can add scope and a whole-file note together. Read the
// schema and rows from one snapshot, then release it before reading source files.
pub(super) fn snapshot<T>(
    root: &Path,
    query: impl FnOnce(&Transaction<'_>) -> Result<T>,
) -> Result<Option<T>> {
    let Some(mut db) = open_existing_project(root, ReadOnly, BUSY_TIMEOUT)? else {
        return Ok(None);
    };
    let tx = db.transaction().map_err(database_error)?;
    let result = query(&tx)?;
    tx.commit().map_err(database_error)?;
    Ok(Some(result))
}

// Query inside the snapshot. Another connection may have created the table since we opened.
// MAX is NULL for an absent table and false for a legacy table without scope.
fn scope_column(db: &Transaction<'_>) -> Result<Option<bool>> {
    db.query_row("SELECT MAX(name = 'scope') FROM pragma_table_info(?1)", [ANNOTATION], |row| {
        row.get(0)
    })
    .map_err(database_error)
}

pub(super) fn load(
    db: &Transaction<'_>,
    id: Option<i64>,
    filters: &AnnotationFilter<'_>,
) -> Result<Vec<AnnotationRow>> {
    let scope = match scope_column(db)? {
        None => return Ok(Vec::new()),
        Some(false) => "'lines'",
        Some(true) => "scope",
    };
    let mut query = db
        .prepare(&format!(
            "SELECT id, path, start_line, end_line, subject, note, workflow_id, digest, generation, {scope} AS target
         FROM annotation
         WHERE (?1 IS NULL OR id = ?1) AND (?2 IS NULL OR path = ?2)
           AND (?3 IS NULL OR subject = ?3) AND (?4 IS NULL OR workflow_id = ?4)
           AND (?5 IS NULL OR EXISTS (SELECT 1 FROM json_each(?5)
               WHERE value = annotation.path OR ({scope} = 'directory'
                   AND (annotation.path = '.' OR instr(value, annotation.path || '/') = 1))))
         ORDER BY path, target, start_line, id",
        ))
        .map_err(database_error)?;
    let args = params![
        id,
        filters.path,
        filters.group.map(str::trim),
        filters.workflow_id,
        (!filters.sources.is_empty())
            .then(|| serde_json::to_string(filters.sources))
            .transpose()?
    ];
    let rows = query.query_map(args, AnnotationRow::row).map_err(database_error)?;
    rows.collect::<rusqlite::Result<_>>().map_err(database_error)
}

pub(super) fn check_link(
    db: &Transaction<'_>,
    previous: Option<i64>,
    requested: Option<i64>,
    check: impl FnOnce(i64, &str) -> Result<()>,
) -> Result<()> {
    db.execute_batch(Schema::Runs.sql()?).map_err(database_error)?;
    let Some(id) = requested else { return Ok(()) };
    database::require_run(db, id)?;
    if Some(id) != previous {
        let content: String = db
            .query_row("SELECT content FROM workflow_run WHERE id=?1", [id], |row| row.get(0))
            .map_err(database_error)?;
        check(id, &content)?;
    }
    Ok(())
}

pub(super) fn put(db: &Transaction<'_>, input: &Draft, digest: &str) -> Result<AnnotationRow> {
    if scope_column(db)? == Some(false) {
        db.execute_batch(
            "ALTER TABLE annotation ADD COLUMN scope TEXT NOT NULL DEFAULT 'lines'
            CHECK (scope IN ('lines', 'file', 'directory'))",
        )
        .map_err(database_error)?;
    }
    db.execute_batch(Schema::Annotations.sql()?).map_err(database_error)?;
    let args = params![
        input.id,
        input.range.path,
        // Earlier clients require a positive display anchor even for a whole target.
        input.range.start_line.unwrap_or(1),
        input.range.last().unwrap_or(1),
        input.feedback.group.trim(),
        input.feedback.note.trim(),
        input.feedback.workflow_id,
        digest,
        input.range.scope.to_string()
    ];
    db.query_row(
        "INSERT INTO annotation(id, path, start_line, end_line, subject, note, workflow_id, digest, generation, scope)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1, ?9)
         ON CONFLICT(id) DO UPDATE SET path=?2, start_line=?3, end_line=?4, subject=?5,
           note=?6, workflow_id=?7, digest=?8, generation=generation+1, scope=?9
         RETURNING id, path, start_line, end_line, subject, note, workflow_id, digest, generation, scope",
        args, AnnotationRow::row
    ).map_err(database_error)
}
