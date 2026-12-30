//! Fork a design or save a named, lossless revision. Only a restore replaces a working file.
use crate::{
    files::{self, MAIN},
    project::{Design, check_revision, revision},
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
    /// Fork the selected working graph or named revision, including flows, notes and links.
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
    /// Source graph, defaults to main. Omit for create.
    pub graph: Option<String>,
    /// New name for create, copy or `save_revision`.
    pub name: Option<String>,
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

fn reviewed(root: &Path, graph: &str, version: Option<&str>, expected: &str) -> Result<String> {
    let source = files::open(root, graph, version)?;
    check_revision(expected, &revision(source.current()))?;
    let body = source.current().ok_or_else(|| {
        Error::failed_precondition("Save the graph before creating a revision or a copy")
    })?;
    Design::parse(Some(body))?.validate()?;
    Ok(body.into())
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
        let graph = self.graph.as_deref().unwrap_or(MAIN);
        match (self.action, self.name, self.version, self.revision, self.head_revision) {
            (GraphAction::Create, Some(name), None, None, None) if self.graph.is_none() => {
                GraphResult::create(root, name, &Design::default().yaml()?)
            }
            (GraphAction::Copy, Some(name), version, Some(expected), None) => {
                let body = reviewed(root, graph, version.as_deref(), &expected)?;
                GraphResult::create(root, name, &body)
            }
            (GraphAction::SaveRevision, Some(name), None, Some(expected), None) => {
                let body = reviewed(root, graph, None, &expected)?;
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
                let body = reviewed(root, graph, Some(&version), &expected)?;
                file.save(&body)?;
                Ok(GraphResult::working(graph.into(), &body))
            }
            _ => Err(Error::invalid_argument(
                "Provide name for create, name and revision for copy or save_revision, or version, revision and head_revision for restore"
            ).into()),
        }
    }
}
