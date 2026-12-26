//! Reviewed project documents and the file contents they describe.
mod evidence;
mod files;
mod input;
mod reviewed;
mod seed;
mod storage;
mod template;

use anyhow::{Context as _, Result, ensure};
use rusqlite::{Connection, TransactionBehavior};
use serde::Serialize;
use serde_json::{Value, json};
use std::path::Path;

use evidence::Sources;
pub use input::Input;
use reviewed::ReviewedDoc;
pub use seed::{seed_in, seeded};

/// A document whose evidence changed.
#[derive(Debug, Serialize)]
pub struct Stale {
    /// Canonical slug.
    pub id: String,
    /// Changed or missing paths.
    pub changed: Vec<String>,
}

/// List built-in document templates or return one template by id.
///
/// # Errors
/// Returns an error for an unknown template.
pub fn templates(root: &Path, id: Option<&str>) -> Result<Value> {
    let db = storage::connect(root, false)?;
    match id {
        Some(id) => Ok(json!(template::Template::named(seed::list(db.as_ref())?, id)?)),
        None => Ok(json!({"templates":seed::list(db.as_ref())?})),
    }
}

/// Reads one document or lists summaries and package manifests.
///
/// # Errors
/// Invalid filters, missing id or database errors.
pub fn read(
    root: &Path,
    id: Option<&str>,
    path: Option<&str>,
    stale: Option<bool>,
    package: Option<&str>,
) -> Result<Value> {
    if let Some(id) = id {
        ensure!(
            path.is_none() && stale.is_none() && package.is_none(),
            "id cannot be combined with path, stale or package"
        );
        return full(root, input::slug(id)?);
    }
    list(root, path, stale, package)
}

fn load(root: &Path, id: Option<&str>) -> Result<Vec<ReviewedDoc>> {
    match storage::connect(root, false)? {
        Some(db) => storage::load(&db, id),
        None => Ok(Vec::new()),
    }
}

fn full(root: &Path, id: &str) -> Result<Value> {
    let doc = load(root, Some(id))?.pop().context("document not found")?;
    let mut sources = Sources::new(root, doc.evidence.package.is_some())?;
    doc.view(&sources.observe(&doc.evidence), true)
}

fn list(
    root: &Path,
    path: Option<&str>,
    stale: Option<bool>,
    package: Option<&str>,
) -> Result<Value> {
    ensure!(path.is_none() || package.is_none(), "choose either path or package");
    if let Some(filter) = path.or(package) {
        files::validate(filter)?;
    }
    let mut sources = Sources::new(root, true)?;
    let docs = load(root, None)?;
    let documents = summaries(docs, &mut sources, path, stale, package)?;
    Ok(json!({"documents":documents,"packages":sources.manifests()}))
}

fn summaries(
    docs: Vec<ReviewedDoc>,
    sources: &mut Sources<'_>,
    path: Option<&str>,
    stale: Option<bool>,
    package: Option<&str>,
) -> Result<Vec<Value>> {
    let mut documents = Vec::new();
    for doc in docs {
        if package.is_some() && doc.evidence.package.as_deref() != package {
            continue;
        }
        let live = sources.observe(&doc.evidence);
        if doc.evidence.matches(&live, path, stale) {
            documents.push(doc.view(&live, false)?);
        }
    }
    Ok(documents)
}

/// Saves a reviewed document and its evidence atomically.
///
/// # Errors
/// Invalid input, unsafe or missing files, revision conflicts or storage failures.
pub fn save(root: &Path, mut input: Input) -> Result<Value> {
    let mut db = storage::connect(root, true)?.context("missing database")?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if !seeded(&tx)? {
        seed_in(&tx)?;
    }
    input.validate(&tx)?;
    let previous = storage::load(&tx, Some(&input.id))?.pop();
    let discover =
        input.package.is_some() || previous.as_ref().is_some_and(|d| d.evidence.package.is_some());
    let mut sources = Sources::new(root, discover)?;
    let doc = ReviewedDoc::replace(previous.as_ref(), input, &mut sources)?;
    storage::put(&tx, &doc)?;
    tx.commit()?;
    doc.view(&doc.evidence.hashes, true)
}

/// Lists invalidated documents without preparing or creating a database.
///
/// # Errors
/// When an existing database cannot be read.
pub fn stale(root: &Path) -> Result<Vec<Stale>> {
    match storage::connect(root, false)? {
        Some(db) => stale_in(&db, root),
        None => Ok(Vec::new()),
    }
}

/// Checks evidence within the caller's existing transaction.
///
/// # Errors
/// When the document table cannot be read.
pub fn stale_in(db: &Connection, root: &Path) -> Result<Vec<Stale>> {
    let mut result = Vec::new();
    let docs = storage::load(db, None)?;
    let mut sources = Sources::new(root, docs.iter().any(|doc| doc.evidence.package.is_some()))?;
    for doc in docs {
        let changed = doc.evidence.changed(&sources.observe(&doc.evidence));
        if !changed.is_empty() {
            result.push(Stale { id: doc.id, changed });
        }
    }
    Ok(result)
}
