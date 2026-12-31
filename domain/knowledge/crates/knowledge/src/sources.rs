//! Citations always come from a saved document. Re-read each document once per operation.
use anyhow::{Context as _, Result, ensure};
use error::Error;
use hash::Sha256;
use ontology::{Evidence, Graph};
use schemars::JsonSchema;
use serde::Deserialize;
use std::{
    collections::{BTreeMap, btree_map::Entry},
    path::Path,
};
use store::docs::Markdown;
use utoipa::ToSchema;

/// A proposed citation. Stopslop looks up the document and records the reviewed bytes.
#[derive(Debug, Deserialize, JsonSchema, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Citation {
    /// Document ID, defaulting to goal.
    pub document: Option<String>,
    /// Exact text including punctuation, copied from the Markdown body.
    pub quote: String,
    /// Zero-based UTF-8 byte position. Required if the text occurs more than once.
    pub start: Option<usize>,
}

/// Change a single occurrence from the last graph read. Equal text at other offsets
/// and citations in other documents keep their own review history.
#[derive(Debug, Deserialize, JsonSchema, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CitationEdit {
    /// Active assertion or pending candidate ID.
    assertion: String,
    /// Zero-based index in this assertion's evidence array at the submitted revision.
    index: usize,
    /// Replace the selected occurrence with a newly reviewed quotation.
    replace: Option<Citation>,
    /// Explicitly withdraw this citation. Sourced assertions must retain evidence.
    #[serde(default)]
    remove: bool,
}

pub(super) struct Sources<'a> {
    root: &'a Path,
    documents: BTreeMap<String, Option<Source>>,
}

struct Source {
    body: String,
    revision: String,
}

impl Source {
    fn locate(&self, quote: &str, start: Option<usize>) -> Result<usize> {
        ensure!(!quote.trim().is_empty(), Error::invalid_argument("the quote is empty"));
        if let Some(at) = start {
            ensure!(
                self.body.get(at..).is_some_and(|s| s.starts_with(quote)),
                Error::invalid_argument("quote does not match at the supplied UTF-8 byte position")
            );
            return Ok(at);
        }
        let at = self
            .body
            .find(quote)
            .context(Error::invalid_argument("copy the quote exactly from the saved document"))?;
        ensure!(
            Some(at) == self.body.rfind(quote),
            Error::invalid_argument(
                "quote appears more than once. Supply its start byte or more context"
            )
        );
        Ok(at)
    }
}

impl CitationEdit {
    fn ordered(changes: Vec<Self>) -> Result<BTreeMap<(String, usize), Option<Citation>>> {
        let mut edits = BTreeMap::new();
        for change in changes {
            let key = (change.assertion, change.index);
            ensure!(
                change.remove != change.replace.is_some(),
                Error::invalid_argument("replace or remove the selected citation")
            );
            ensure!(
                edits.insert(key, change.replace).is_none(),
                Error::invalid_argument("edit each citation only once")
            );
        }
        Ok(edits)
    }
}

impl<'a> Sources<'a> {
    pub(super) fn revise(&mut self, graph: &mut Graph, changes: Vec<CitationEdit>) -> Result<()> {
        // Work backwards so deletions never move an earlier occurrence.
        for ((id, index), replacement) in CitationEdit::ordered(changes)?.into_iter().rev() {
            let claim = graph
                .assertions
                .get_mut(&id)
                .or_else(|| graph.pending.get_mut(&id).map(|p| &mut p.assertion))
                .with_context(|| Error::not_found(format!("unknown assertion {id}")))?;
            ensure!(
                index < claim.evidence.len(),
                Error::invalid_argument(format!("no citation {index} on {id}"))
            );
            if let Some(replacement) = replacement {
                claim.evidence[index] = self.cite(replacement)?;
            } else {
                claim.evidence.remove(index);
            }
        }
        Ok(())
    }

    pub(super) const fn new(root: &'a Path) -> Self {
        Self { root, documents: BTreeMap::new() }
    }

    fn document(&mut self, id: &str) -> Result<Option<&Source>> {
        let item =
            match self.documents.entry(id.to_owned()) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(slot) => {
                    let body = Markdown::read_body(self.root, id)?;
                    slot.insert(body.map(|body| Source {
                        revision: Sha256::of(body.as_bytes()).to_string(),
                        body,
                    }))
                }
            };
        Ok(item.as_ref())
    }

    pub(super) fn cite(&mut self, citation: Citation) -> Result<Evidence> {
        let document = citation.document.unwrap_or_else(|| "goal".into());
        let source = self.document(&document)?.with_context(|| {
            Error::not_found(format!("save document {document} before citing it"))
        })?;
        let start = source.locate(&citation.quote, citation.start)?;
        Ok(Evidence { document, revision: source.revision.clone(), start, quote: citation.quote })
    }

    pub(super) fn titles(&self) -> BTreeMap<String, String> {
        self.documents
            .iter()
            .filter_map(|(id, source)| {
                let title = store::docs::title(&source.as_ref()?.body);
                Some((id.clone(), title.to_owned()))
            })
            .collect()
    }

    pub(super) fn current(&mut self, evidence: &Evidence) -> Result<bool> {
        Ok(self.document(&evidence.document)?.is_some_and(|source| {
            source.revision == evidence.revision
                && source.body.get(evidence.start..).is_some_and(|s| s.starts_with(&evidence.quote))
        }))
    }
}
