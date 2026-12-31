//! Fork a design or save a named, lossless revision. Only a restore replaces a working file.
use crate::{
    catalog,
    files::{self, check_revision, revision, yaml},
    flows,
    project::Design,
};
use anyhow::{Result, ensure};
use error::Error;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::Path;
use store::{docs, resources};
use utoipa::ToSchema;

/// Lifecycle operations for working graphs and saved revisions.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum GraphAction {
    /// Start an independent empty working graph.
    Create,
    /// Fork the selected working graph or named revision, including its notes and links. Flows stay independent.
    Copy,
    /// Store the current YAML under a new immutable compressed revision name.
    SaveRevision,
    /// Replace the working graph with a named revision of that graph.
    Restore,
}

/// Name a new graph or snapshot, or restore a saved version to the working graph.
#[derive(Debug, Deserialize, JsonSchema, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct GraphRequest {
    /// Select one operation.
    pub action: GraphAction,
    /// Required source graph, except for create.
    pub graph: Option<String>,
    /// New name for create, copy or `save_revision`.
    pub name: Option<String>,
    /// Existing vocabulary to use for a new graph. Only for create.
    pub ontology: Option<String>,
    /// Question the new graph should answer. Only for create.
    pub purpose: Option<String>,
    /// Saved revision to copy or restore. Omit when copying the working graph.
    pub version: Option<String>,
    /// Digest of the source being copied or saved. For restore, use the saved version's digest.
    pub revision: Option<String>,
    /// Only for restore. Digest of the working copy that the user agreed to replace.
    pub head_revision: Option<String>,
}

/// The graph or snapshot written by a management operation.
#[derive(Debug, Serialize, ToSchema)]
pub struct GraphResult {
    /// Selected graph after the operation.
    pub graph: String,
    /// Newly saved version, or null for a working graph.
    pub version: Option<String>,
    /// Content digest of the resulting YAML.
    pub revision: String,
    /// Decoded length.
    pub bytes: usize,
    /// On `save_revision`, actual size of the compressed snapshot.
    pub compressed_bytes: Option<u64>,
}

impl GraphResult {
    fn working(graph: String, body: &str) -> Self {
        Self {
            graph,
            revision: revision(Some(body)),
            bytes: body.len(),
            version: None,
            compressed_bytes: None,
        }
    }

    fn create(root: &Path, name: String, body: &str) -> Result<Self> {
        files::create(root, &name, body)?;
        Ok(Self::working(name, body))
    }
}

impl GraphRequest {
    /// Apply one explicitly requested lifecycle transition under the graph writer lock.
    ///
    /// # Errors
    /// Invalid arguments, name collision, changed revision or failed read or write.
    pub fn apply(self, root: &Path, in_workflow: bool) -> Result<GraphResult> {
        ensure!(
            !in_workflow || matches!(self.action, GraphAction::Create | GraphAction::Copy),
            Error::failed_precondition(
                "Save or restore named revisions outside a workflow checkout"
            )
        );
        let _lock = resources::lock(root, docs::LOCK)?;
        if matches!(self.action, GraphAction::Create) {
            return self.create(root);
        }
        self.revise(root)
    }

    fn revise(self, root: &Path) -> Result<GraphResult> {
        ensure!(
            self.ontology.is_none() && self.purpose.is_none(),
            Error::invalid_argument("only create accepts ontology and purpose")
        );
        let graph =
            self.graph.as_deref().ok_or_else(|| Error::invalid_argument("select a graph"))?;
        match (self.action, self.name, self.version, self.revision, self.head_revision) {
            (GraphAction::Copy, Some(name), version, Some(expected), None) => {
                let mut design = Design::reviewed(root, graph, version.as_deref(), &expected)?;
                design.frozen = None;
                design.validate(root)?;
                GraphResult::create(root, name, &yaml(&design)?)
            }
            (GraphAction::SaveRevision, Some(name), None, Some(expected), None) => {
                let mut design = Design::reviewed(root, graph, None, &expected)?;
                design.frozen = Some(catalog::get(root, &design.graph.ontology)?);
                let body = yaml(&design)?;
                let bytes = files::archive(root, graph, &name, &body)?;
                Ok(GraphResult {
                    version: Some(name),
                    compressed_bytes: Some(bytes),
                    ..GraphResult::working(graph.into(), &body)
                })
            }
            (GraphAction::Restore, None, Some(version), Some(expected), Some(head)) => {
                let file = files::working(root, graph)?;
                check_revision(&head, &revision(file.current()))?;
                let mut design = Design::reviewed(root, graph, Some(&version), &expected)?;
                design.frozen = None;
                design.validate(root)?;
                flows::check_references(root, graph, &design.graph)?;
                let body = yaml(&design)?;
                file.save(&body)?;
                Ok(GraphResult::working(graph.into(), &body))
            }
            _ => Err(Error::invalid_argument(
                "Check the name, version and revision required by this graph action",
            )
            .into()),
        }
    }

    fn create(self, root: &Path) -> Result<GraphResult> {
        ensure!(
            self.graph.is_none()
                && self.version.is_none()
                && self.revision.is_none()
                && self.head_revision.is_none(),
            Error::invalid_argument("creation takes only a new name, ontology and purpose")
        );
        let (Some(name), Some(ontology), Some(purpose)) = (self.name, self.ontology, self.purpose)
        else {
            return Err(Error::invalid_argument(
                "supply the name, ontology and purpose for this graph",
            )
            .into());
        };
        let graph = ontology::Graph { ontology, purpose, ..Default::default() };
        let design = Design { graph, ..Default::default() };
        design.validate(root)?;
        GraphResult::create(root, name, &yaml(&design)?)
    }
}
