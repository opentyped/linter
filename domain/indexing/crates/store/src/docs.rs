//! Reviewed project documents and the file contents they describe.
mod catalog;
mod create;
mod entities;
mod evidence;
mod input;
mod outline;
mod rejection;
mod reviewed;
mod storage;
mod template;

use crate::{
    embedding::DigestMap,
    folders,
    ranking::{DOCUMENT, Query, Ranker, Record, Reviewed},
    resources::Resource,
};
use anyhow::{Context as _, Result, ensure};
use error::{Error, Kind};
use serde::Serialize;
use serde_json::{Value, json};
use std::path::Path;

pub use catalog::{
    EditTemplate, TemplateComparison, TemplateOrigin, delete_template, edit_template,
};
pub use create::CreateTemplate;
use evidence::Sources;
pub use evidence::title;
pub use input::{FOLDER, Input, path};
use reviewed::{Candidate, DocumentMatch, ReviewedDoc};
pub use reviewed::{STALE_DOCUMENT, Summary};
pub use storage::LOCK;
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
    fn publish(file: Resource<'_>, doc: ReviewedDoc) -> WriteResult {
        let summary = doc.summary(&doc.evidence.hashes)?;
        let body = storage::put(file, doc)?;
        Ok(Self { summary, body })
    }

    /// Count body words in a previous Git revision, excluding the YAML header.
    ///
    /// # Errors
    /// The previous document has missing or incomplete front matter.
    pub fn words(source: &str) -> Result<usize> {
        let (_, body) = storage::split(source)?;
        Ok(body.split_whitespace().count())
    }

    /// Read the exact text that can be quoted without scanning the document's dependencies.
    ///
    /// # Errors
    /// Invalid document ID, malformed document or inaccessible project files.
    pub fn read_body(root: &Path, id: &str) -> Result<Option<String>> {
        Ok(storage::open(root, id)?.1.map(|doc| doc.body))
    }

    /// Read one document and check its current dependencies.
    ///
    /// # Errors
    /// Invalid or unknown ID, unreadable project.
    pub fn read(root: &Path, id: &str) -> Result<Self> {
        let id = input::slug(id)?;
        let mut doc = storage::open(root, id)?.1.with_context(|| missing(id))?;
        let templates = all_templates(root)?;
        doc.check_template(templates.iter().find(|t| t.id == doc.header.template));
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

/// List bundled and project document templates or return one template by id.
///
/// # Errors
/// Unknown template, invalid catalog or storage failure.
pub fn templates(root: &Path, id: Option<&str>) -> Result<Value> {
    let templates = all_templates(root)?;
    match id {
        Some(id) => Ok(json!(Template::named(templates, id)?)),
        None => Ok(json!({"templates":templates})),
    }
}

/// Return bundled and project templates in display order.
///
/// # Errors
/// Unreadable or invalid project template.
pub fn all_templates(root: &Path) -> Result<Vec<Template>> {
    catalog::list(root)
}

/// Check the proposed project goal before asking the owner to approve it.
///
/// # Errors
/// Missing goal template or invalid goal body.
pub fn check_goal(root: &Path, body: &str) -> Result<()> {
    Template::named(all_templates(root)?, "goal")?.validate("goal", 0, body)
}

/// Read Markdown within the project template's UTF-8 byte limit.
/// The save operation rechecks the current template and revision.
///
/// # Errors
/// Unknown template, unreadable input, invalid encoding or excessive size.
pub fn read_body(root: &Path, template: &str, source: impl std::io::Read) -> Result<String> {
    Template::named(all_templates(root)?, template)?.limits.decode(source)
}

impl DocumentList {
    /// List documents and available folders.
    ///
    /// # Errors
    /// When the repository cannot be read.
    pub fn load(root: &Path) -> Result<Self> {
        Filters::default().list(root, None)
    }
}

/// Reads one document or lists summaries and folders.
///
/// # Errors
/// Invalid filters, missing id or storage errors.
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

/// List authored documents linked to one workflow run.
///
/// # Errors
/// Nonpositive run id or unreadable project storage.
pub fn for_workflow(root: &Path, workflow_id: i64) -> Result<Value> {
    input::valid_run(Some(workflow_id))?;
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
    input::valid_run(workflow_id)?;
    let snapshot = || {
        let mut inputs = DigestMap::default();
        let records = index(root, &mut inputs)?;
        Ok((inputs, records))
    };
    query.reconciled(root, DOCUMENT, snapshot, |query, records| {
        let Some(mut records) = records else {
            let candidates = load(root, workflow_id)?.into_iter().map(Candidate::record).collect();
            let hits =
                ranker.reviewed(query, candidates, stale, |rows| Candidate::observe(root, rows))?;
            return Ok(serde_json::to_value(hits)?);
        };
        if workflow_id.is_some() {
            records.retain(|record| record.metadata.workflow_id == workflow_id);
        }
        Ok(serde_json::to_value(ranker.reviewed(query, records, stale, Ok)?)?)
    })
}

pub(crate) fn index(
    root: &Path,
    inputs: &mut DigestMap,
) -> Result<Vec<Record<Reviewed<DocumentMatch>>>> {
    let docs = load(root, None)?;
    let folders = docs.iter().any(|doc| !doc.evidence.links.folders.is_empty());
    let mut sources = Sources::new(root, folders)?;
    let mut records = Vec::with_capacity(docs.len());
    for doc in docs {
        let live = sources.observe(&doc.evidence);
        let stale = doc.template_violation.is_some() || live != doc.evidence.hashes;
        let source = json!({
            "kind": DOCUMENT, "id": doc.header.id, "path": path(&doc.header.id),
            "revision": doc.revision(&live)?, "stale": stale,
        });
        let record = Candidate::record(doc);
        inputs.passages(&record, source);
        records.push(record.map(|candidate| candidate.reviewed(stale)));
    }
    Ok(records)
}

fn load(root: &Path, workflow_id: Option<i64>) -> Result<Vec<ReviewedDoc>> {
    let templates = all_templates(root)?;
    let mut docs = Vec::new();
    for id in storage::ids(root)? {
        let Some(mut doc) = storage::open(root, &id)?.1 else { continue };
        if workflow_id.is_none() || doc.workflow_id == workflow_id {
            doc.check_template(templates.iter().find(|t| t.id == doc.header.template));
            docs.push(doc);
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
        for doc in load(root, workflow_id)? {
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
        if self.path.is_some_and(|path| !sources.covers(&doc.evidence.links, path)) {
            return Ok(None);
        }
        let summary = doc.summary(&sources.observe(&doc.evidence))?;
        Ok(self.stale.is_none_or(|wanted| wanted == summary.stale).then_some(summary))
    }
}

/// Saves a reviewed document and its evidence atomically.
///
/// # Errors
/// Invalid input, unsafe or missing files, revision conflicts or storage failures.
pub fn save(root: &Path, input: Input) -> WriteResult {
    save_checked(root, input, |_, _, _| Ok(()))
}

/// Check the canonical id and replacement Markdown under the document lock.
/// The last argument carries only a new or reassigned workflow. Omitting the link
/// or echoing the stored id preserves the document's history.
///
/// # Errors
/// As for [`save`]. A failed check leaves the file untouched.
pub fn save_checked(
    root: &Path,
    mut input: Input,
    check: impl FnOnce(&str, &str, Option<i64>) -> Result<()>,
) -> WriteResult {
    input.normalize()?;
    let _lock = storage::lock(root)?;
    let (file, previous) = storage::open(root, &input.id)?;
    let prior = previous.as_ref().and_then(|doc| doc.workflow_id);
    let assignment = input.workflow_id.filter(|&run| Some(run) != prior);
    input.validate(&Template::named(all_templates(root)?, &input.template)?)?;
    let doc = ReviewedDoc::replace(previous.as_ref(), input, &mut Sources::new(root, true)?)?;
    check(&doc.header.id, &doc.body, assignment)?;
    Markdown::publish(file, doc)
}

/// Append Markdown to the current reviewed text without replacing any links.
///
/// # Errors
/// Missing or stale document, invalid Markdown or storage failure.
pub fn append(root: &Path, id: &str, body: &str) -> WriteResult {
    append_checked(root, id, body, |_, _| Ok(()))
}

/// Check the canonical id and complete Markdown after appending under the document lock.
///
/// # Errors
/// As for [`append`]. A failed check leaves the file untouched.
pub fn append_checked(
    root: &Path,
    id: &str,
    body: &str,
    check: impl FnOnce(&str, &str) -> Result<()>,
) -> WriteResult {
    let id = input::slug(id)?;
    let _lock = storage::lock(root)?;
    let (file, previous) = storage::open(root, id)?;
    let mut doc = previous.with_context(|| missing(id))?;
    let template = Template::named(all_templates(root)?, &doc.header.template)?;
    let mut sources = Sources::new(root, !doc.evidence.links.folders.is_empty())?;
    doc.append(&template, body, &mut sources)?;
    check(id, &doc.body)?;
    Markdown::publish(file, doc)
}

/// Lists invalidated documents without changing project storage.
///
/// # Errors
/// When the documents or folder membership cannot be read.
pub fn stale(root: &Path) -> Result<Vec<Stale>> {
    let docs = load(root, None)?;
    let mut sources =
        Sources::new(root, docs.iter().any(|doc| !doc.evidence.links.folders.is_empty()))?;
    Ok(docs.into_iter().filter_map(|doc| Stale::observe(doc, &mut sources)).collect())
}

impl Stale {
    fn observe(doc: ReviewedDoc, sources: &mut Sources<'_>) -> Option<Self> {
        let changed = doc.evidence.changed(&sources.observe(&doc.evidence));
        let template_violation = doc.template_violation;
        (!changed.is_empty() || template_violation.is_some()).then_some(Self {
            id: doc.header.id,
            changed,
            template_violation,
        })
    }
}

/// Add an outline without replacing an existing template.
///
/// # Errors
/// Invalid outline, duplicate id, invalid catalog or storage failure.
pub fn create_template(root: &Path, input: CreateTemplate) -> Result<Template> {
    let template = Template::from_input(input);
    template.validate_definition()?;
    catalog::create(root, &template)?;
    Ok(template)
}
