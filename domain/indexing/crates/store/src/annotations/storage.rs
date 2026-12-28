use super::{
    input::{self, AnnotationFilter, Draft},
    source::{Source, SourceTree},
};
use crate::database::{self, ANNOTATION, WORKFLOW_ID};
use crate::{Schema, database_error};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use hash::Sha256;
use rusqlite::{Connection, Row, params};
use serde::Serialize;
use std::path::Path;

/// An annotation evaluated against its current source lines.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Annotation {
    #[serde(flatten)]
    /// Selected lines, text and subject.
    pub content: Content,
    /// True if the exact lines changed, disappeared or cannot be read.
    pub stale: bool,
    /// Identifies the stored note and the selected text at read time.
    pub revision: String,
}

impl Annotation {
    pub(super) fn check(&self, revision: &str) -> Result<()> {
        ensure!(
            self.revision == revision,
            Error::aborted("annotation or selected source changed, read it again")
                .with_reason("stale_revision")
                .with("id", self.content.id.to_string())
        );
        Ok(())
    }

    /// Read one note with the revision needed for edits.
    ///
    /// # Errors
    /// Invalid or unknown id, unavailable repository or database.
    pub fn read(root: &Path, id: i64) -> Result<Self> {
        input::valid_id(id)?;
        let db = database::project(root, false)?.with_context(|| missing(id))?;
        AnnotationRow::lookup(&db, id)?.current(&SourceTree::new(root)?)
    }
}

fn missing(id: i64) -> Error {
    Error::not_found(format!("annotation {id} not found"))
}

/// Exact location of reviewed source text.
#[derive(Debug, Serialize, utoipa::ToSchema)]
#[schema(as = AnnotationRange)]
pub struct SourceRange {
    /// Repository-relative file.
    pub path: String,
    /// First selected line, counted from one.
    pub start_line: u32,
    /// Last selected line, inclusive.
    pub end_line: u32,
}

/// Reviewed text and provenance, independent of the current source tree.
#[derive(Debug, Serialize, utoipa::ToSchema)]
#[schema(as = AnnotationContent)]
pub struct Content {
    /// Stable project-local identifier.
    pub id: i64,
    /// Selected source lines.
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

pub(super) struct AnnotationRow {
    pub(super) content: Content,
    digest: String,
    generation: i64,
}

impl AnnotationRow {
    pub(super) fn lookup(db: &Connection, id: i64) -> Result<Self> {
        load(db, Some(id), &AnnotationFilter::default())?.pop().with_context(|| missing(id))
    }

    pub(super) fn needs_review(
        self,
        input: &Draft,
        sources: &SourceTree<'_>,
        source: &Source<'_>,
    ) -> Result<bool> {
        let old = if self.content.range.path == input.path {
            self.observe(Some(source))?
        } else {
            self.current(sources)?
        };
        old.check(input.revision.as_deref().unwrap_or_default())?;
        Ok(old.stale || old.content.range.moved(input))
    }

    pub(super) fn current(self, sources: &SourceTree<'_>) -> Result<Annotation> {
        let text = sources.load(&self.content.range.path).ok();
        self.observe(text.as_deref().map(Source::new).as_ref())
    }

    fn row(row: &Row<'_>) -> rusqlite::Result<Self> {
        let content = Content {
            id: row.get(0)?,
            range: SourceRange {
                path: row.get(1)?,
                start_line: row.get(2)?,
                end_line: row.get(3)?,
            },
            group: row.get(4)?,
            note: row.get(5)?,
            workflow_id: row.get(6)?,
        };
        Ok(Self { content, digest: row.get(7)?, generation: row.get(8)? })
    }

    pub(super) fn observe(self, source: Option<&Source<'_>>) -> Result<Annotation> {
        let live = source
            .and_then(|s| s.digest(self.content.range.start_line, self.content.range.end_line));
        let stale = live.as_ref() != Some(&self.digest);
        let evidence = (&self.content, self.generation, self.digest, live);
        let revision = Sha256::of(&serde_json::to_vec(&evidence)?).to_string();
        Ok(Annotation { content: self.content, stale, revision })
    }
}

impl SourceRange {
    pub(super) fn moved(&self, input: &Draft) -> bool {
        self.path != input.path
            || self.start_line != input.start_line
            || self.end_line != input.last()
    }
}

pub(super) fn load(
    db: &Connection,
    id: Option<i64>,
    filters: &AnnotationFilter<'_>,
) -> Result<Vec<AnnotationRow>> {
    if !db.table_exists(None, ANNOTATION).map_err(database_error)? {
        return Ok(Vec::new());
    }
    let mut query = db
        .prepare(
            "SELECT id, path, start_line, end_line, subject, note, workflow_id, digest, generation
         FROM annotation
         WHERE (?1 IS NULL OR id = ?1) AND (?2 IS NULL OR path = ?2)
           AND (?3 IS NULL OR subject = ?3) AND (?4 IS NULL OR workflow_id = ?4)
         ORDER BY path, start_line, id",
        )
        .map_err(database_error)?;
    let args = params![id, filters.path, filters.group.map(str::trim), filters.workflow_id];
    let rows = query.query_map(args, AnnotationRow::row).map_err(database_error)?;
    rows.collect::<rusqlite::Result<_>>().map_err(database_error)
}

pub(super) fn put(db: &Connection, input: &Draft, digest: &str) -> Result<AnnotationRow> {
    db.execute_batch(Schema::Runs.sql()?).map_err(database_error)?;
    db.execute_batch(Schema::Annotations.sql()?).map_err(database_error)?;
    if let Some(id) = input.workflow_id {
        let exists = db
            .query_row("SELECT EXISTS (SELECT 1 FROM workflow_run WHERE id = ?1)", [id], |row| {
                row.get::<_, bool>(0)
            })
            .map_err(database_error)?;
        ensure!(
            exists,
            Error::not_found(format!("workflow run {id} not found"))
                .field(WORKFLOW_ID, "unknown run")
        );
    }
    let args = params![
        input.id,
        input.path,
        input.start_line,
        input.last(),
        input.group.trim(),
        input.note.trim(),
        input.workflow_id,
        digest
    ];
    db.query_row(
        "INSERT INTO annotation(id, path, start_line, end_line, subject, note, workflow_id, digest, generation)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1)
         ON CONFLICT(id) DO UPDATE SET path=?2, start_line=?3, end_line=?4, subject=?5,
           note=?6, workflow_id=?7, digest=?8, generation=generation+1
         RETURNING id, path, start_line, end_line, subject, note, workflow_id, digest, generation",
        args, AnnotationRow::row
    ).map_err(database_error)
}
