//! Create a flow, check its evidence and protect each graph node it visits.
mod process;
mod read;

use crate::{
    Citation, CodeReference, Receipt,
    files::{self, FLOWS, check_revision, revision},
    sources::Sources,
};
use anyhow::{Result, ensure};
use error::Error;
use ontology::{
    Graph,
    flow::{Flow, Procedure},
};
pub(super) use process::Process;
use process::all;
pub(super) use read::list_all;
pub use read::{FlowLibrary, FlowLink, FlowQuery, FlowSummary, FlowView};
use schemars::JsonSchema;
use serde::Deserialize;
use std::{collections::BTreeMap, path::Path};
use store::{docs, resources};
use utoipa::ToSchema;

pub(super) fn check_references(root: &Path, graph: &str, candidate: &Graph) -> Result<()> {
    for entry in all(root)? {
        let (name, process) = entry?;
        for (step, visit) in &process.definition.steps {
            if visit.node.graph == graph {
                process.resolve(&name, step, candidate)?;
            }
        }
    }
    Ok(())
}

pub(super) fn for_graph(root: &Path, graph: &str) -> Result<BTreeMap<String, Procedure>> {
    let mut flows = BTreeMap::new();
    for entry in all(root)? {
        let (name, process) = entry?;
        if process.visits(graph, None) {
            process.ready(root, &name)?;
            CodeReference::verify(root, process.references)?;
            flows
                .insert(name, Procedure { definition: process.definition, source: process.source });
        }
    }
    Ok(flows)
}

/// Verify a saved procedure against the cited source and live graph nodes.
///
/// # Errors
/// A missing reference, stale source or invalid flow.
pub fn verify_flow(root: &Path, name: &str) -> Result<()> {
    let (process, _) = Process::read(root, name)?;
    process.ready(root, name)?;
    CodeReference::verify(root, process.references)
}

/// Save a named procedure, or explicitly delete one.
#[derive(Debug, Deserialize, JsonSchema, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct FlowEdit {
    /// Flow name, independent of graph names.
    pub name: String,
    /// Latest flow revision, or "new" for creation.
    pub revision: String,
    /// Quote establishing the order and branches. Required when saving a definition.
    pub source: Option<Citation>,
    /// Complete procedure with named graph nodes, scenarios and integer slots.
    pub definition: Option<Flow>,
    /// Remove the named flow. Omit the definition and source when deleting.
    #[serde(default)]
    pub delete: bool,
}

impl FlowEdit {
    /// Validate the complete procedure and write it atomically under its own name.
    ///
    /// # Errors
    /// Invalid source, invalid flow, stale revision, missing node or failed write.
    pub fn save(self, root: &Path) -> Result<Receipt> {
        let _lock = resources::lock(root, docs::LOCK)?;
        let name = &self.name;
        let file = files::resource(root, FLOWS, name)?;
        check_revision(&self.revision, &revision(file.current()))?;
        match (self.definition, self.source, self.delete) {
            (Some(definition), Some(quote), false) => {
                let source = Sources::new(root).cite(quote)?;
                let (notes, references) = match file.current() {
                    Some(text) => {
                        let previous = Process::parse(name, Some(text))?;
                        (previous.notes, previous.references)
                    }
                    None => Default::default(),
                };
                let flow = Process { source, definition, notes, references };
                let receipt = Receipt { flows: vec![name.clone()], ..Default::default() };
                flow.save(root, name, file, receipt)
            }
            (None, None, true) => {
                ensure!(
                    file.current().is_some(),
                    Error::not_found(format!("no saved flow named {name} to remove"))
                );
                file.remove()?;
                Ok(Receipt { revision: revision(None), ..Default::default() })
            }
            _ => Err(Error::invalid_argument(
                "provide a definition and source quote, or request deletion",
            )
            .into()),
        }
    }
}
