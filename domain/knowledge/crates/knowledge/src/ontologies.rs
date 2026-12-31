//! Edit one ontology after checking every graph that depends on it.
use crate::{
    Receipt,
    catalog::{BUILTINS, Catalog, get, parse, preset},
    files::{self, ONTOLOGIES, check_revision, revision, yaml},
    flows, invalid,
    project::{self, Design},
};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use ontology::Ontology;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};
use store::{docs, resources};
use utoipa::ToSchema;
/// Validate a project ontology and every working graph that uses it.
///
/// # Errors
/// Missing vocabulary, invalid schema or incompatible graph.
pub fn verify_ontology(root: &Path, name: &str) -> Result<()> {
    check_graphs(root, name, Some(&get(root, name)?))
}

fn check_graphs(root: &Path, name: &str, schema: Option<&Ontology>) -> Result<()> {
    for entry in files::names(root)? {
        let (design, _) = Design::read(root, &entry, None)?;
        if design.graph.ontology != name {
            continue;
        }
        let current = schema.with_context(|| {
            Error::failed_precondition(format!("Graph {entry} still uses ontology {name}"))
        })?;
        design
            .validate_with(current)
            .map_err(|error| Error::from(error).context(format!("graph {entry}")))?;
    }
    Ok(())
}

#[derive(Serialize)]
struct Summary<'a> {
    description: &'a str,
    types: Vec<&'a String>,
    relations: usize,
    preset: bool,
    revision: &'a str,
}

#[derive(Serialize)]
struct Vocabulary<'a> {
    ontology: &'a str,
    definition: &'a Ontology,
    preset: bool,
    revision: &'a str,
    graphs: Vec<String>,
    flows: Vec<String>,
    type_meanings: BTreeMap<String, ontology::Concept>,
}

/// Read the catalog or inspect a specific definition and where it is used.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OntologyQuery {
    /// Name of the vocabulary. Omit for short descriptions.
    pub ontology: Option<String>,
}

impl OntologyQuery {
    /// Return the current revision for a guarded edit.
    ///
    /// # Errors
    /// The selected ontology is missing or project resources are unreadable.
    pub fn read(&self, root: &Path) -> Result<Value> {
        let catalog = Catalog::read(root)?;
        let Some(name) = &self.ontology else {
            let entries: BTreeMap<_, _> = catalog
                .ontologies
                .iter()
                .map(|(id, model)| {
                    let item = Summary {
                        description: &model.description,
                        types: model.types.keys().collect(),
                        relations: model.relations.len(),
                        preset: catalog.presets.contains(id),
                        revision: &catalog.ontology_revisions[id],
                    };
                    (id, item)
                })
                .collect();
            return Ok(json!({"ontologies":entries}));
        };
        let definition = catalog
            .ontologies
            .get(name)
            .with_context(|| Error::not_found(format!("unknown ontology {name}")))?;
        let graphs: Vec<_> = project::list(root)?
            .into_iter()
            .filter(|g| g.ontology == *name)
            .map(|g| g.name)
            .collect();
        let flows: Vec<_> = flows::list_all(root, None)?
            .0
            .into_iter()
            .filter(|f| f.graphs.iter().any(|g| graphs.contains(g)))
            .map(|f| f.name)
            .collect();
        Ok(serde_json::to_value(Vocabulary {
            ontology: name,
            definition,
            preset: catalog.presets.contains(name),
            revision: &catalog.ontology_revisions[name],
            graphs,
            flows,
            type_meanings: definition.meanings()?,
        })?)
    }
}

/// A complete definition can be designed, tried and revised before creating a graph.
#[derive(Debug, Deserialize, JsonSchema, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct OntologyEdit {
    /// Stable name used by graphs and flows.
    pub ontology: String,
    /// Revision from the last read. Use "new" to create a vocabulary or override a preset.
    pub revision: String,
    /// New or revised rules. Every working graph must still validate.
    pub definition: Option<Ontology>,
    /// Remove an unused definition or revert to a compatible built-in.
    #[serde(default)]
    pub delete: bool,
}

impl OntologyEdit {
    /// Apply a complete definition after checking existing users under the project writer lock.
    ///
    /// # Errors
    /// Stale edit, invalid vocabulary, incompatible graph or failed file operation.
    pub fn save(self, root: &Path) -> Result<Receipt> {
        let _lock = resources::lock(root, docs::LOCK)?;
        let name = &self.ontology;
        let file = files::resource(root, ONTOLOGIES, name)?;
        ensure!(
            !BUILTINS.iter().any(|(id, _)| id.eq_ignore_ascii_case(name) && id != name),
            Error::invalid_argument("use the exact spelling of the built-in ontology")
        );
        check_revision(&self.revision, &revision(file.current()))?;
        let body = match (self.definition, self.delete) {
            (Some(schema), false) => {
                schema.validate().map_err(invalid)?;
                check_graphs(root, name, Some(&schema))?;
                let text = yaml(&schema)?;
                file.save(&text)?;
                Some(text)
            }
            (None, true) => {
                ensure!(
                    file.current().is_some(),
                    Error::not_found(format!("no local definition of {name}"))
                );
                let fallback = preset(name).map(|text| parse(name, text)).transpose()?;
                check_graphs(root, name, fallback.as_ref())?;
                file.remove()?;
                None
            }
            _ => {
                return Err(Error::invalid_argument(
                    "supply one complete definition or request deletion",
                )
                .into());
            }
        };
        Ok(Receipt { revision: revision(body.as_deref()), ..Receipt::default() })
    }
}
