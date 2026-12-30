use super::{
    input::{self, AnnotationFilter, Draft, Scope, SourceRange},
    source::{Source, SourceTree},
};
use crate::{
    ranking::Record,
    resources::{self, Resource},
};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use hash::Sha256;
use serde::{Deserialize, Serialize};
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
    pub(super) fn authorize(&self, revision: &str) -> Result<()> {
        ensure!(
            self.revision == revision,
            Error::aborted("annotation or selected source changed, read it again")
                .with_reason(resources::STALE_REVISION)
                .with("id", self.content.id.to_string())
        );
        Ok(())
    }

    /// Read one note with the revision needed for edits.
    ///
    /// # Errors
    /// Invalid or unknown id, unavailable repository.
    pub fn read(root: &Path, id: i64) -> Result<Self> {
        input::valid_id(id)?;
        let (_, row) = lookup(root, id)?;
        row.current(&mut SourceTree::new(root)?)
    }
}

fn missing(id: i64) -> Error {
    Error::not_found(format!("annotation {id} not found"))
}

/// Reviewed text and provenance, independent of the current source tree.
#[derive(Debug, Deserialize, Serialize, utoipa::ToSchema)]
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
    pub(super) fn record(&self) -> Record<()> {
        Record {
            id: self.id.to_string(),
            title: format!("{} {}", self.group, self.range.path),
            body: self.note.clone(),
            metadata: (),
        }
    }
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

#[derive(Deserialize, Serialize)]
pub(crate) struct AnnotationRow {
    #[serde(flatten)]
    pub(super) content: Content,
    digest: String,
    // Preserve the generation covered by exported signatures. Content and
    // observed evidence alone change the revision after publication.
    pub(super) generation: i64,
}

impl AnnotationRow {
    fn decode(text: &str, id: i64) -> Result<Self> {
        let row: Self =
            serde_saphyr::from_str(text).with_context(|| format!("invalid annotation {id}"))?;
        ensure!(row.content.id == id, "annotation id does not match {id}.yml");
        ensure!(row.generation > 0, "invalid annotation generation for {id}");
        row.content.range.lines()?;
        if let Some(run) = row.content.workflow_id {
            input::valid_run(run)?;
        }
        Ok(row)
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

    pub(super) fn observe(self, source: Option<&Source>) -> Result<Annotation> {
        let live = source.and_then(|s| s.digest(&self.content.range));
        let stale = live.as_ref() != Some(&self.digest);
        let evidence = (self.content.evidence(), self.generation, self.digest, &live);
        let revision = Sha256::of(&serde_json::to_vec(&evidence)?).to_string();
        let source_revision = live.filter(|_| self.content.range.scope != Scope::Lines);
        Ok(Annotation { content: self.content, stale, revision, source_revision })
    }
}

/// Project-relative directory of versioned source annotations.
pub const FOLDER: &str = ".stopslop/annotations";

/// Repository path of the committed note for an annotation ID.
#[must_use]
pub fn path(id: i64) -> String {
    format!("{FOLDER}/{id}.yml")
}

fn open(root: &Path, id: i64) -> Result<(Resource<'_>, Option<AnnotationRow>)> {
    let file = Resource::open(root, path(id))?;
    let row = file.current().map(|text| AnnotationRow::decode(text, id)).transpose()?;
    Ok((file, row))
}

pub(super) fn lookup(root: &Path, id: i64) -> Result<(Resource<'_>, AnnotationRow)> {
    let (file, row) = open(root, id)?;
    Ok((file, row.with_context(|| missing(id))?))
}

impl Content {
    pub(super) fn matches(&self, filter: &AnnotationFilter<'_>) -> bool {
        let path = self.range.path.as_str();
        filter.path.is_none_or(|p| p == path)
            && filter.group.is_none_or(|group| group.trim() == self.group)
            && filter.workflow_id.is_none_or(|run| Some(run) == self.workflow_id)
            && (filter.sources.is_empty() || filter.sources.iter().any(|file| self.covers(file)))
    }

    fn covers(&self, file: &str) -> bool {
        let path = self.range.path.as_str();
        file == path
            || (self.range.scope == Scope::Directory
                && (path == "." || file.strip_prefix(path).is_some_and(|s| s.starts_with('/'))))
    }

    fn order(&self) -> (&str, u8, Option<u32>, i64) {
        let scope = match self.range.scope {
            Scope::Directory => 0,
            Scope::File => 1,
            Scope::Lines => 2,
        };
        (&self.range.path, scope, self.range.start_line, self.id)
    }
}

pub(super) fn load(root: &Path, filters: &AnnotationFilter<'_>) -> Result<Vec<AnnotationRow>> {
    let mut rows = Vec::new();
    for name in resources::names(root, FOLDER, ".yml", false)? {
        let id = name.parse::<i64>().with_context(|| format!("invalid annotation id {name}"))?;
        input::valid_id(id)?;
        ensure!(name == id.to_string(), "invalid annotation name {name}");
        let (_, Some(row)) = open(root, id)? else { continue };
        if row.content.matches(filters) {
            rows.push(row);
        }
    }
    rows.sort_unstable_by(|a, b| a.content.order().cmp(&b.content.order()));
    Ok(rows)
}

pub(super) fn allocate(root: &Path) -> Result<(Resource<'_>, i64)> {
    loop {
        let id = resources::random_id()?;
        let file = Resource::open(root, path(id))?;
        if file.current().is_none() {
            return Ok((file, id));
        }
    }
}

pub(super) fn put(
    file: Resource<'_>,
    id: i64,
    input: &Draft,
    digest: String,
    generation: i64,
) -> Result<AnnotationRow> {
    let content = Content {
        id,
        range: SourceRange { end_line: input.range.last(), ..input.range.clone() },
        group: input.feedback.group.trim().into(),
        note: input.feedback.note.trim().into(),
        workflow_id: input.feedback.workflow_id,
    };
    let row = AnnotationRow { content, digest, generation };
    file.save(&serde_saphyr::to_string(&row)?)?;
    Ok(row)
}
