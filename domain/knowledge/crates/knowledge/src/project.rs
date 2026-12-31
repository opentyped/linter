//! One graph and the notes and implementation references that belong to it.
use crate::{
    Note, Receipt, catalog,
    files::{self, check_revision, revision, yaml},
    invalid,
    link::{Link, Owner},
    notes,
    sources::Sources,
};
use anyhow::{Result, ensure};
use error::Error;
use ontology::{Concept, Graph, Ontology};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};
use store::resources;
use utoipa::ToSchema;

/// A working graph and its immutable, compressed revisions.
#[derive(Serialize, ToSchema)]
pub struct GraphEntry {
    /// Name used for graph reads and edits.
    pub name: String,
    /// The vocabulary governing this graph.
    pub ontology: String,
    /// What a reader should learn.
    pub purpose: String,
    /// Names accepted as the version for read-only access.
    pub versions: Vec<String>,
}

/// Identify the ontology used by a working graph.
///
/// # Errors
/// Missing or malformed graph.
pub fn graph_ontology(root: &Path, graph: &str) -> Result<String> {
    Ok(Design::read(root, graph, None)?.0.graph.ontology)
}

/// List named working graphs with their purpose and available revisions.
///
/// # Errors
/// Missing or malformed graph.
pub fn list(root: &Path) -> Result<Vec<GraphEntry>> {
    files::names(root)?
        .into_iter()
        .map(|name| {
            let file = resources::Resource::open(root, files::path(&name)?)?;
            let graph = Design::parse(file.current())?.graph;
            let versions = files::versions(root, &name)?;
            Ok(GraphEntry { name, versions, ontology: graph.ontology, purpose: graph.purpose })
        })
        .collect()
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Design {
    pub(super) graph: Graph,
    /// Only archived revisions include their vocabulary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) frozen: Option<Ontology>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) references: BTreeMap<String, Link>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) notes: Vec<Note>,
}

impl Design {
    pub(super) fn reviewed(
        root: &Path,
        graph: &str,
        version: Option<&str>,
        expected: &str,
    ) -> Result<Self> {
        let (design, digest) = Self::read(root, graph, version)?;
        check_revision(expected, &digest)?;
        design.validate(root)?;
        Ok(design)
    }

    pub(super) fn working<'a>(
        root: &'a Path,
        name: &str,
        expected: &str,
    ) -> Result<(resources::Resource<'a>, Self)> {
        let file = files::working(root, name)?;
        check_revision(expected, &revision(file.current()))?;
        let design = Self::parse(file.current())?;
        ensure!(
            design.frozen.is_none(),
            Error::failed_precondition("A working graph must reference its project ontology")
        );
        Ok((file, design))
    }

    pub(super) fn save(
        &self,
        file: resources::Resource<'_>,
        mut receipt: Receipt,
    ) -> Result<Receipt> {
        let content = yaml(self)?;
        receipt.revision = revision(Some(&content));
        file.save(&content)?;
        Ok(receipt)
    }

    pub(super) fn parse(text: Option<&str>) -> Result<Self> {
        let text = text.ok_or_else(|| Error::not_found("The graph was removed"))?;
        serde_saphyr::from_str(text).map_err(|error| {
            Error::failed_precondition(format!("Invalid graph YAML. {error}")).into()
        })
    }

    pub(super) fn read(root: &Path, graph: &str, version: Option<&str>) -> Result<(Self, String)> {
        let file = files::open(root, graph, version)?;
        let design = Self::parse(file.current())?;
        ensure!(
            design.frozen.is_some() == version.is_some(),
            Error::failed_precondition("Only saved graph revisions carry a frozen ontology")
        );
        Ok((design, revision(file.current())))
    }

    pub(super) fn validate(&self, root: &Path) -> Result<BTreeMap<String, Concept>> {
        match &self.frozen {
            Some(schema) => self.validate_with(schema),
            None => self.validate_with(&catalog::get(root, &self.graph.ontology)?),
        }
    }

    pub(super) fn validate_with(&self, schema: &Ontology) -> Result<BTreeMap<String, Concept>> {
        let concepts = self.graph.validate(schema).map_err(invalid)?;
        check_targets(Owner::Graph(&self.graph, &concepts), &self.notes, &self.references)?;
        Ok(concepts)
    }

    pub(super) fn stale(&self, docs: &mut Sources<'_>) -> Result<Vec<String>> {
        let mut stale = Vec::new();
        let candidates = self.graph.pending.iter().map(|(id, p)| (id, &p.assertion));
        for (id, claim) in self.graph.assertions.iter().chain(candidates) {
            for quote in &claim.evidence {
                if !docs.current(quote)? {
                    stale.push(id.clone());
                    break;
                }
            }
        }
        Ok(stale)
    }
}

pub(super) fn check_targets(
    owner: Owner<'_>,
    notes: &[Note],
    links: &BTreeMap<String, Link>,
) -> Result<()> {
    notes::validate(notes, owner)?;
    for (id, link) in links {
        let path = link.anchor.location.path.to_ascii_lowercase();
        ensure!(
            ![files::FOLDER, files::FLOWS, files::ONTOLOGIES]
                .iter()
                .any(|folder| path.starts_with(&format!("{folder}/"))),
            Error::invalid_argument("a design file cannot be used as an implementation")
        );
        link.validate(id, owner)?;
    }
    Ok(())
}
