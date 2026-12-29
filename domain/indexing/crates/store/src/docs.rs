//! Reviewed project documents and the file contents they describe.
mod create;
mod entities;
mod evidence;
use crate::database::{
    BUSY_TIMEOUT,
    ProjectAccess::{ReadOnly, ReadWrite},
    open_existing_project,
};
use crate::{
    folders,
    ranking::{Query, Ranker},
};
mod input;
mod rejection;
mod reviewed;
mod seed;
mod storage;
mod template;

use anyhow::{Context as _, Result, ensure};
use error::{Error, Kind};
use rusqlite::{Connection, Transaction, TransactionBehavior};
use serde::Serialize;
use serde_json::{Value, json};
use std::path::Path;

pub use create::CreateTemplate;
use evidence::Sources;
pub use input::Input;
use reviewed::{Candidate, ReviewedDoc};
pub use reviewed::{STALE_DOCUMENT, Summary};
pub use seed::{seed_in, seeded};
use storage::Selection;
pub use storage::{next_workflow_document, record_workflow, workflow_document};
pub use template::Template;

/// A successful document edit returns the complete Markdown and its new revision.
pub type WriteResult = Result<Markdown>;

/// Metadata for the document browser, without Markdown bodies.
#[derive(Serialize, utoipa::ToSchema)]
pub struct DocumentList {
    documents: Vec<Summary>,
    folders: Vec<String>,
}

/// A document with Markdown and its current revision.
#[derive(Debug, Serialize, utoipa::ToSchema)]
#[schema(as = Document)]
pub struct Markdown {
    /// Evidence and revision used when editing.
    #[serde(flatten)]
    pub summary: Summary,
    /// Exact saved Markdown, including the title and required sections.
    pub body: String,
}

impl Markdown {
    /// Read one document and check its current dependencies.
    ///
    /// # Errors
    /// Invalid or unknown ID, unreadable project or database.
    pub fn read(root: &Path, id: &str) -> Result<Self> {
        let id = input::slug(id)?;
        let doc = load(root, Selection::Read(id))?.pop().with_context(|| missing(id))?;
        let mut sources = Sources::new(root, !doc.evidence.links.folders.is_empty())?;
        let live = sources.observe(&doc.evidence);
        Ok(Self { summary: doc.summary(&live)?, body: doc.body })
    }
}

fn missing(id: &str) -> Error {
    Error::not_found(format!("document not found: {id}"))
}

/// A document requiring review of its sources or template.
#[derive(Debug, Serialize)]
pub struct Stale {
    /// Canonical slug.
    pub id: String,
    /// Changed or missing paths.
    pub changed: Vec<String>,
    /// The saved Markdown fails its current template.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_violation: Option<String>,
}

/// List built-in document templates or return one template by id.
///
/// # Errors
/// Unknown template, missing catalog or storage failure.
pub fn templates(root: &Path, id: Option<&str>) -> Result<Value> {
    let templates = all_templates(root)?;
    match id {
        Some(id) => Ok(json!(Template::named(templates, id)?)),
        None => Ok(json!({"templates":templates})),
    }
}

/// Return all seeded templates in display order.
///
/// # Errors
/// Missing template catalog or unreadable project database.
pub fn all_templates(root: &Path) -> Result<Vec<Template>> {
    seed::list(open_existing_project(root, ReadOnly, BUSY_TIMEOUT)?.as_ref())
}

/// Check the proposed project goal before asking the owner to approve it.
///
/// # Errors
/// Missing goal template or invalid goal body.
pub fn check_goal(root: &Path, body: &str) -> Result<()> {
    Template::named(all_templates(root)?, "goal")?.validate("goal", 0, body)
}

/// Read Markdown within the project template's UTF-8 byte limit.
/// The save transaction rechecks the current template and revision.
///
/// # Errors
/// Unknown template, unreadable input, invalid encoding or excessive size.
pub fn read_body(root: &Path, template: &str, source: impl std::io::Read) -> Result<String> {
    Template::named(all_templates(root)?, template)?.decode(source)
}

impl DocumentList {
    /// List documents and available folders.
    ///
    /// # Errors
    /// When the database or repository cannot be read.
    pub fn load(root: &Path) -> Result<Self> {
        Filters::default().list(root, None)
    }
}

/// Reads one document or lists summaries and folders.
///
/// # Errors
/// Invalid filters, missing id or database errors.
pub fn read(
    root: &Path,
    id: Option<&str>,
    path: Option<&str>,
    stale: Option<bool>,
    folder: Option<&str>,
) -> Result<Value> {
    let filters = Filters { path, stale, folder };
    if let Some(id) = id {
        filters.require_empty()?;
        return Ok(serde_json::to_value(Markdown::read(root, id)?)?);
    }
    Ok(serde_json::to_value(filters.list(root, None)?)?)
}

/// List the managed document and authored documents linked to one workflow run.
///
/// # Errors
/// Nonpositive run id or unreadable project storage.
pub fn for_workflow(root: &Path, workflow_id: i64) -> Result<Value> {
    storage::valid_run(workflow_id)?;
    Ok(serde_json::to_value(Filters::default().list(root, Some(workflow_id))?)?)
}

/// Return the best passages and their current review status without sending whole documents.
///
/// # Errors
/// Invalid workflow ID, unreadable project storage, or encoder failure.
pub fn search(
    root: &Path,
    ranker: &Ranker,
    query: &Query<'_>,
    stale: Option<bool>,
    workflow_id: Option<i64>,
) -> Result<Value> {
    if let Some(run) = workflow_id {
        storage::valid_run(run)?;
    }
    let documents = load(root, Selection::Search(workflow_id))?;
    let records = documents.into_iter().map(Candidate::record).collect();
    let result = ranker.reviewed(query, records, stale, |rows| Candidate::observe(root, rows))?;
    Ok(serde_json::to_value(result)?)
}

fn load(root: &Path, selection: Selection<'_>) -> Result<Vec<ReviewedDoc>> {
    let Some(mut db) = open_existing_project(root, ReadOnly, BUSY_TIMEOUT)? else {
        return Ok(Vec::new());
    };
    // Read the schema and rows at the same revision even during the first linked save.
    let tx = db.transaction().map_err(crate::database_error)?;
    let docs = reviewed(&tx, selection)?;
    tx.commit().map_err(crate::database_error)?;
    Ok(docs)
}

fn reviewed(db: &Connection, selection: Selection<'_>) -> Result<Vec<ReviewedDoc>> {
    let mut docs = selection.load(db)?;
    if docs.iter().any(|doc| doc.evidence.workflow.is_none()) && seeded(db)? {
        let templates = seed::list(Some(db))?;
        for doc in &mut docs {
            doc.check_template(templates.iter().find(|t| t.id == doc.header.template));
        }
    }
    Ok(docs)
}

#[derive(Default)]
struct Filters<'a> {
    path: Option<&'a str>,
    stale: Option<bool>,
    folder: Option<&'a str>,
}

impl Filters<'_> {
    fn require_empty(&self) -> Result<()> {
        ensure!(
            self.path.is_none() && self.stale.is_none() && self.folder.is_none(),
            Kind::InvalidArgument.message("id cannot be combined with path, stale or folder")
        );
        Ok(())
    }

    fn validate(&self) -> Result<()> {
        ensure!(
            self.path.is_none() || self.folder.is_none(),
            Kind::InvalidArgument.message("choose either path or folder")
        );
        if let Some(filter) = self.path {
            crate::tracked::validate(filter)?;
        }
        if let Some(folder) = self.folder {
            folders::validate(folder)?;
        }
        Ok(())
    }

    fn list(&self, root: &Path, workflow_id: Option<i64>) -> Result<DocumentList> {
        self.validate()?;
        let mut sources = Sources::new(root, true)?;
        let mut documents = Vec::new();
        for doc in load(root, Selection::List(workflow_id))? {
            if let Some(summary) = self.summary(&doc, &mut sources)? {
                documents.push(summary);
            }
        }
        Ok(DocumentList { documents, folders: sources.folders() })
    }

    fn summary(&self, doc: &ReviewedDoc, sources: &mut Sources<'_>) -> Result<Option<Summary>> {
        if self.folder.is_some_and(|folder| !doc.evidence.links.folders.iter().any(|f| f == folder))
        {
            return Ok(None);
        }
        let live = sources.observe(&doc.evidence);
        if self.path.is_some_and(|path| !doc.evidence.covers(&live, path)) {
            return Ok(None);
        }
        let summary = doc.summary(&live)?;
        Ok(self.stale.is_none_or(|wanted| wanted == summary.stale).then_some(summary))
    }
}

/// Saves a reviewed document and its evidence atomically.
///
/// # Errors
/// Invalid input, unsafe or missing files, revision conflicts or storage failures.
pub fn save(root: &Path, input: Input) -> WriteResult {
    save_checked(root, input, |_, _, _, _| Ok(()))
}

/// Check the canonical id and replacement Markdown in the write transaction.
/// The last argument carries only a new or reassigned workflow. Omitting the link
/// or echoing the stored id preserves the document's history.
///
/// # Errors
/// As for [`save`]. A failed check also rolls back the write.
pub fn save_checked(
    root: &Path,
    mut input: Input,
    check: impl FnOnce(&Transaction<'_>, &str, &str, Option<i64>) -> Result<()>,
) -> WriteResult {
    input.normalize()?;
    write(root, |tx| {
        let previous = storage::editable(tx, &input.id)?;
        let prior = previous.as_ref().and_then(|doc| doc.workflow_id);
        let assignment = input.workflow_id.filter(|&run| Some(run) != prior);
        input.validate(&Template::named(seed::list(Some(tx))?, &input.template)?)?;
        let doc = ReviewedDoc::replace(previous.as_ref(), input, &mut Sources::new(root, true)?)?;
        persist(tx, doc, |tx, id, body| check(tx, id, body, assignment))
    })
}

/// Append Markdown to the current reviewed text without replacing any links.
///
/// # Errors
/// Missing, stale or managed document, invalid Markdown or storage failure.
pub fn append(root: &Path, id: &str, body: &str) -> WriteResult {
    append_checked(root, id, body, |_, _, _| Ok(()))
}

/// Check the canonical id and complete Markdown after appending in the write transaction.
///
/// # Errors
/// As for [`append`]. A failed check also rolls back the write.
pub fn append_checked(
    root: &Path,
    id: &str,
    body: &str,
    check: impl FnOnce(&Transaction<'_>, &str, &str) -> Result<()>,
) -> WriteResult {
    let id = input::slug(id)?;
    write(root, |tx| {
        let mut doc = storage::editable(tx, id)?.with_context(|| missing(id))?;
        let template = Template::named(seed::list(Some(tx))?, &doc.header.template)?;
        let mut sources = Sources::new(root, !doc.evidence.links.folders.is_empty())?;
        doc.append(&template, body, &mut sources)?;
        persist(tx, doc, check)
    })
}

fn persist(
    tx: &Transaction<'_>,
    doc: ReviewedDoc,
    check: impl FnOnce(&Transaction<'_>, &str, &str) -> Result<()>,
) -> WriteResult {
    storage::put(tx, &doc, check)?;
    Ok(Markdown { summary: doc.summary(&doc.evidence.hashes)?, body: doc.body })
}

fn write(root: &Path, change: impl FnOnce(&Transaction<'_>) -> WriteResult) -> WriteResult {
    let mut db = open_existing_project(root, ReadWrite, BUSY_TIMEOUT)?.context(
        Kind::FailedPrecondition
            .message("missing database. Run `stopslop init` then `stopslop seed`"),
    )?;
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(crate::database_error)?;
    storage::install(&tx)?;
    let saved = change(&tx)?;
    tx.commit().map_err(crate::database_error)?;
    Ok(saved)
}

/// Lists invalidated documents without preparing or creating a database.
///
/// # Errors
/// When an existing database or folder membership cannot be read.
pub fn stale(root: &Path) -> Result<Vec<Stale>> {
    match open_existing_project(root, ReadOnly, BUSY_TIMEOUT)? {
        Some(db) => stale_in(&db, root),
        None => Ok(Vec::new()),
    }
}

/// Checks evidence within the caller's existing transaction.
///
/// # Errors
/// When the document table or folder membership cannot be read.
pub fn stale_in(db: &Connection, root: &Path) -> Result<Vec<Stale>> {
    let mut result = Vec::new();
    let docs = reviewed(db, Selection::Stale)?;
    let mut sources =
        Sources::new(root, docs.iter().any(|doc| !doc.evidence.links.folders.is_empty()))?;
    for doc in docs {
        let changed = doc.evidence.changed(&sources.observe(&doc.evidence));
        if !changed.is_empty() || doc.template_violation.is_some() {
            result.push(Stale {
                id: doc.header.id,
                changed,
                template_violation: doc.template_violation,
            });
        }
    }
    Ok(result)
}

/// Add an outline without replacing an existing template.
///
/// # Errors
/// Invalid outline, duplicate id, missing catalog or storage failure.
pub fn create_template(root: &Path, input: CreateTemplate) -> Result<Template> {
    input.validate()?;
    let template = Template::from_input(input);
    template.validate_starter()?;
    let db = open_existing_project(root, ReadWrite, BUSY_TIMEOUT)?;
    seed::create(db.as_ref(), &template)?;
    Ok(template)
}
