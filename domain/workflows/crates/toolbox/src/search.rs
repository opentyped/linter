//! Search project knowledge without building a code index or downloading a model.
use anyhow::Result;
use download::Cache;
use index::Embeddings;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use std::path::Path;
use store::{
    annotations::{self, AnnotationFilter, Availability},
    docs,
    ranking::{Query, Ranker},
};
use workflow::Project;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) enum Search {
    /// Find relevant skills, tasks or workflows by intent. Returns ranked excerpts and related skill IDs. Use `catalog_read` for the full definition.
    #[serde(rename = "catalog_search")]
    Catalog {
        /// Describe the problem, e.g. "two writes must roll back together".
        #[schemars(length(min = 1, max = 1024))]
        query: String,
        /// Restrict to skill, task or workflow. Omit to search all three.
        kind: Option<String>,
    },
    /// Find saved documents by meaning or wording. Returns passages and current review status. Use `docs_read` with an ID to open one.
    #[serde(rename = "docs_search")]
    Documents(Filter),
    /// Find source notes by meaning or wording. Returns passages, source locations and review status. Use `annotations_read` with an ID for the full note.
    #[serde(rename = "annotations_search")]
    Annotations {
        /// Words or a question. Uses local embeddings when installed, otherwise text only.
        #[schemars(length(min = 1, max = 1024))]
        query: String,
        /// Search active notes by default. Select unavailable to recover notes outside the source tree.
        #[serde(default)]
        availability: Availability,
        /// Restrict to notes that need review (true) or are current (false).
        stale: Option<bool>,
        /// Restrict to one workflow run.
        #[schemars(range(min = 1))]
        workflow_id: Option<i64>,
    },
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Filter {
    /// Words or a question. Uses local embeddings when installed, otherwise text only.
    #[schemars(length(min = 1, max = 1024))]
    query: String,
    /// Restrict to items that need review (true) or are current (false).
    stale: Option<bool>,
    /// Restrict to one workflow run.
    #[schemars(range(min = 1))]
    workflow_id: Option<i64>,
}

pub(super) struct Lookup {
    embeddings: Embeddings,
    catalog: Ranker,
    documents: Ranker,
    annotations: Ranker,
}

impl Lookup {
    pub(super) const fn new() -> Self {
        Self {
            embeddings: Embeddings::new(),
            catalog: Ranker::new(),
            documents: Ranker::new(),
            annotations: Ranker::new(),
        }
    }

    pub(super) fn answer(&self, dir: &Path, cache: &Cache, search: Search) -> Result<Value> {
        let model = self.embeddings.cached(cache)?;
        let encoder = model.as_deref().map(|m| -> &dyn store::Encoder { m });
        let text = match &search {
            Search::Catalog { query, .. } | Search::Annotations { query, .. } => query,
            Search::Documents(args) => &args.query,
        };
        let query = Query::new(text, encoder)?;
        let root = workflow::root(dir)?;
        match search {
            Search::Catalog { kind, .. } => {
                Project::open(&root)?.catalog()?.search(&self.catalog, &query, kind.as_deref())
            }
            Search::Documents(args) => {
                docs::search(&root, &self.documents, &query, args.stale, args.workflow_id)
            }
            Search::Annotations { availability, stale, workflow_id, .. } => {
                let filter =
                    AnnotationFilter { availability, stale, workflow_id, ..Default::default() };
                annotations::search(&root, &self.annotations, &query, &filter)
            }
        }
    }
}
