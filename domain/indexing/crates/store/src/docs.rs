//! Reviewed project documents and the file contents they describe.
mod create;
mod entities;
mod evidence;
mod folders;
mod input;
mod rejection;
mod reviewed;
mod seed;
mod storage;
mod template;

use anyhow::{Context as _, Result, ensure};
use error::Kind;
use rusqlite::{Connection, TransactionBehavior};
use serde::Serialize;
use serde_json::{Value, json};
use std::path::Path;

pub use create::CreateTemplate;
use evidence::Sources;
pub use input::Input;
use reviewed::ReviewedDoc;
pub use reviewed::Summary;
pub use seed::{seed_in, seeded};
pub use template::Template;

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
    body: String,
}

impl Markdown {
    /// Read one document and check its current dependencies.
    ///
    /// # Errors
    /// Invalid or unknown ID, unreadable project or database.
    pub fn read(root: &Path, id: &str) -> Result<Self> {
        let id = input::slug(id)?;
        let doc = load(root, Some(id))?
            .pop()
            .with_context(|| Kind::NotFound.message(format!("document not found: {id}")))?;
        let mut sources = Sources::new(root, !doc.evidence.links.folders.is_empty())?;
        let live = sources.observe(&doc.evidence);
        Ok(Self { summary: doc.summary(&live)?, body: doc.body })
    }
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
    seed::list(crate::database::project(root, false)?.as_ref())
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
        Filters::default().list(root)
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
    Ok(serde_json::to_value(filters.list(root)?)?)
}

fn load(root: &Path, id: Option<&str>) -> Result<Vec<ReviewedDoc>> {
    match crate::database::project(root, false)? {
        Some(db) => storage::load(&db, id),
        None => Ok(Vec::new()),
    }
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

    fn list(&self, root: &Path) -> Result<DocumentList> {
        self.validate()?;
        let mut sources = Sources::new(root, true)?;
        let mut documents = Vec::new();
        for doc in load(root, None)? {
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
pub fn save(root: &Path, input: Input) -> Result<Markdown> {
    let mut db = crate::database::project(root, true)?.context(
        Kind::FailedPrecondition
            .message("missing database. Run `stopslop init` then `stopslop seed`"),
    )?;
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(crate::database_error)?;
    let doc = prepare_review(root, &tx, input)?;
    storage::put(&tx, &doc)?;
    let saved = Markdown { summary: doc.summary(&doc.evidence.hashes)?, body: doc.body };
    tx.commit().map_err(crate::database_error)?;
    Ok(saved)
}

fn prepare_review(root: &Path, db: &Connection, mut input: Input) -> Result<ReviewedDoc> {
    input.validate(db)?;
    let previous = storage::load(db, Some(&input.id))?.pop();
    let mut sources = Sources::new(root, true)?;
    ReviewedDoc::replace(previous.as_ref(), input, &mut sources)
}

/// Lists invalidated documents without preparing or creating a database.
///
/// # Errors
/// When an existing database or folder membership cannot be read.
pub fn stale(root: &Path) -> Result<Vec<Stale>> {
    match crate::database::project(root, false)? {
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
    let docs = storage::load(db, None)?;
    let mut sources =
        Sources::new(root, docs.iter().any(|doc| !doc.evidence.links.folders.is_empty()))?;
    for doc in docs {
        let changed = doc.evidence.changed(&sources.observe(&doc.evidence));
        if !changed.is_empty() || doc.template_violation.is_some() {
            result.push(Stale { id: doc.id, changed, template_violation: doc.template_violation });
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
    let db = crate::database::project(root, true)?;
    seed::create(db.as_ref(), &template)?;
    Ok(template)
}
