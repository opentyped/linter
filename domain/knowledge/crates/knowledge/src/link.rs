//! A program location describes implementation. It never supplies requirement evidence.
use crate::references::{self, Anchor, Location, Status};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use hash::Sha256;
use ontology::{
    Concept, Graph,
    flow::{Flow, Node},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};
use utoipa::ToSchema;

/// A concrete definition or one occurrence in a flow.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, ToSchema)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
#[schema(as = KnowledgeTarget)]
pub enum Target {
    /// One noun or verb ID from the concrete graph.
    Concept(String),
    /// A specific relationship ID, never a projected edge.
    Assertion(String),
    /// One visit to a named entity in a flow.
    Step {
        /// Flow name.
        flow: String,
        /// Step name in this flow.
        step: String,
    },
}

#[derive(Clone, Copy)]
pub(super) enum Owner<'a> {
    Graph(&'a Graph, &'a BTreeMap<String, Concept>),
    Flow(&'a str, &'a Flow),
}

impl Target {
    pub(super) fn node<'a>(&self, owner: Owner<'a>) -> Option<&'a Node> {
        let (Self::Step { flow, step }, Owner::Flow(name, definition)) = (self, owner) else {
            return None;
        };
        if flow != name {
            return None;
        }
        Some(&definition.steps.get(step)?.node)
    }

    pub(super) fn exists(&self, owner: Owner<'_>) -> bool {
        match (self, owner) {
            (Self::Concept(term), Owner::Graph(_, terms)) => terms.contains_key(term),
            (Self::Assertion(claim), Owner::Graph(graph, _)) => {
                graph.assertions.contains_key(claim)
            }
            (Self::Step { .. }, _) => self.node(owner).is_some(),
            _ => false,
        }
    }
}

/// Attach this code to an existing definition or flow step.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Attachment {
    /// Select exactly one concept, assertion or step.
    pub target: Target,
    /// File, named declaration or inclusive range, such as a SQL statement.
    pub location: Location,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Link {
    pub(super) target: Target,
    pub(super) anchor: Anchor,
}

impl Link {
    fn id(&self, owner: Owner<'_>) -> Result<String> {
        let a = &self.anchor.location;
        let position = a.line.filter(|_| self.anchor.repeated);
        let key = serde_json::to_vec(&(
            &self.target,
            self.target.node(owner),
            &a.path,
            &a.declaration,
            &self.anchor.signature,
            position,
        ))?;
        Ok(Sha256::of(&key).to_string())
    }

    pub(super) fn validate(&self, id: &str, owner: Owner<'_>) -> Result<()> {
        ensure!(
            self.target.exists(owner),
            Error::invalid_argument(format!(
                "reference {id} needs an existing concept, assertion or step. Detach it before removing its target"
            ))
        );
        ensure!(
            self.id(owner)? == id,
            Error::invalid_argument(format!(
                "reference {id} no longer matches its target. Detach it before changing the step's node, then review the code and link it again"
            ))
        );
        Ok(())
    }
}

/// A reviewed link and the current position of its source.
#[derive(Debug, Serialize, ToSchema)]
pub struct CodeReference {
    /// Stable link ID for removal.
    pub id: String,
    /// Graph item implemented here.
    pub target: Target,
    /// Saved declaration identity or file digest.
    pub anchor: Anchor,
    /// Live source status, independent of the citation.
    pub status: Status,
}

impl CodeReference {
    pub(super) fn verify(root: &Path, links: BTreeMap<String, Link>) -> Result<()> {
        for link in Self::inspect(root, links)? {
            ensure!(
                link.status.state == references::State::Current,
                Error::failed_precondition(format!(
                    "review reference {} to {}",
                    link.id, link.anchor.location.path
                ))
            );
        }
        Ok(())
    }

    pub(super) fn matches(&self, name: &str) -> bool {
        self.anchor
            .location
            .declaration
            .as_ref()
            .is_some_and(|d| d == name || d.strip_suffix(name).is_some_and(|s| s.ends_with('.')))
    }

    pub(super) fn inspect(root: &Path, links: BTreeMap<String, Link>) -> Result<Vec<Self>> {
        if links.is_empty() {
            return Ok(Vec::new());
        }
        let (items, anchors): (Vec<_>, Vec<_>) =
            links.into_iter().map(|(id, link)| ((id, link.target), link.anchor)).unzip();
        let statuses = references::inspect(root, &anchors)?;
        Ok(items
            .into_iter()
            .zip(anchors)
            .zip(statuses)
            .map(|(((id, target), anchor), status)| Self { id, target, anchor, status })
            .collect())
    }
}

/// Attach, replace or detach code links in one revision.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LinkEdit {
    /// Name of the graph for a concept or assertion. Omit for a step.
    pub graph: Option<String>,
    /// Name of the flow for a step. Omit for a graph.
    pub flow: Option<String>,
    /// Exact revision returned by the last graph or flow read.
    pub revision: String,
    /// Attach files or declarations. Repeat a reviewed location to refresh its fingerprint.
    #[serde(default)]
    pub add: Vec<Attachment>,
    /// Exact link IDs to detach first, for example when moving a declaration.
    #[serde(default)]
    pub remove: Vec<String>,
}

impl LinkEdit {
    pub(super) fn apply(
        self,
        root: &Path,
        owner: Owner<'_>,
        links: &mut BTreeMap<String, Link>,
    ) -> Result<Vec<String>> {
        ensure!(
            !self.add.is_empty() || !self.remove.is_empty(),
            Error::invalid_argument("supply links to add or remove")
        );
        for id in self.remove {
            links
                .remove(&id)
                .with_context(|| Error::not_found(format!("unknown reference {id}")))?;
        }
        let anchors = references::resolve_all(root, self.add.iter().map(|item| &item.location))?;
        self.add
            .into_iter()
            .zip(anchors)
            .map(|(addition, anchor)| {
                let link = Link { anchor, target: addition.target };
                let id = link.id(owner)?;
                links.insert(id.clone(), link);
                Ok(id)
            })
            .collect()
    }
}
