//! Complete project snapshots keep revision evidence out of the model input.
use std::path::Path;

use anyhow::Result;
use hash::Sha256;
use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    annotations, docs,
    ranking::{
        ANNOTATION, CATALOG, DOCUMENT, Query, Record, cache::project, digests::DigestMap,
        encoder::Encoder, vectors::Vectors,
    },
};

/// Refresh the entire knowledge cache in one transaction. Supply the complete
/// catalog, including items outside any current search filter.
///
/// # Errors
/// Invalid project files, failed encoding or inaccessible storage.
pub fn refresh<T>(
    root: &Path,
    catalog: &[Record<T>],
    encoder: Option<&dyn Encoder>,
) -> Result<usize> {
    Knowledge(DigestMap::records(CATALOG, catalog)).refresh(root, encoder)
}

/// All passages of the effective catalog, ready to merge with the checkout.
#[derive(Default)]
pub struct Knowledge(DigestMap);

impl Knowledge {
    /// Attach the complete definition's revision, including fields omitted from search.
    /// Built-ins have no project file. A skill and a task may share both ID and text.
    ///
    /// # Errors
    /// The definition or its origin cannot be serialized.
    pub fn definition(
        &mut self,
        record: &Record<Value>,
        origin: impl Serialize,
        path: Option<String>,
        definition: &Value,
    ) -> Result<()> {
        let mut source = json!({
            "kind": CATALOG, "catalog_kind": record.metadata["kind"], "id": record.id,
            "origin": serde_json::to_value(origin)?,
            "revision": Sha256::of(&serde_json::to_vec(definition)?),
        });
        if let Some(path) = path {
            source["path"] = json!(path);
        }
        self.0.passages(record, source);
        Ok(())
    }

    /// Refresh the effective catalog before applying any search filters.
    ///
    /// # Errors
    /// An unreadable cache, failed encoding or search error.
    pub fn search_catalog<U>(
        self,
        root: &Path,
        query: &Query<'_>,
        search: impl FnOnce(&Query<'_>) -> Result<U>,
    ) -> Result<U> {
        query.reconciled(root, CATALOG, || Ok((self.0, ())), |query, _| search(query))
    }

    /// Reconcile all three knowledge kinds together, retaining any shared code vectors.
    /// Without an encoder, only update the sources of already embedded texts.
    ///
    /// # Errors
    /// An unreadable project, invalid resource or failed encoding.
    pub fn refresh(mut self, root: &Path, encoder: Option<&dyn Encoder>) -> Result<usize> {
        let Some(db) = project(root, encoder)? else { return Ok(0) };
        docs::index(root, &mut self.0)?;
        annotations::index(root, &mut self.0, None)?;
        let mut count = 0;
        db.replace_index(|on| {
            count = Vectors::from(on).replace(&[CATALOG, DOCUMENT, ANNOTATION], encoder, self.0)?;
            Ok(())
        })?;
        Ok(count)
    }
}
