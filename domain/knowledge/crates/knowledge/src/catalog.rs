//! Load built-in vocabularies and project overrides before reading a graph.
use crate::{
    files::{self, ONTOLOGIES, revision},
    invalid,
};
use anyhow::{Context as _, Result};
use error::Error;
use ontology::Ontology;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use store::resources;
use utoipa::ToSchema;
pub(super) const BUILTINS: &[(&str, &str)] = &[
    ("database", include_str!("../../../ontologies/database.yaml")),
    ("code", include_str!("../../../ontologies/code.yaml")),
];

pub(super) fn preset(name: &str) -> Option<&'static str> {
    BUILTINS.iter().find(|(id, _)| *id == name).map(|(_, text)| *text)
}

pub(super) fn parse(name: &str, text: &str) -> Result<Ontology> {
    let schema: Ontology = serde_saphyr::from_str(text)
        .with_context(|| format!("invalid ontology {name}"))
        .map_err(invalid)?;
    schema.validate().with_context(|| format!("ontology {name}")).map_err(invalid)?;
    Ok(schema)
}

pub(super) fn get(root: &Path, name: &str) -> Result<Ontology> {
    let file = files::resource(root, ONTOLOGIES, name)?;
    let text = file
        .current()
        .or_else(|| preset(name))
        .with_context(|| Error::not_found(format!("Define ontology {name} first")))?;
    parse(name, text)
}

#[derive(Debug, Serialize, ToSchema, Default)]
#[schema(as=OntologyCatalog)]
pub(super) struct Catalog {
    /// Effective definitions including any project overrides.
    pub ontologies: BTreeMap<String, Ontology>,
    /// Names with a built-in fallback.
    pub presets: BTreeSet<String>,
    /// Revision for editing a local definition. Use "new" for a fresh name.
    pub ontology_revisions: BTreeMap<String, String>,
}

impl Catalog {
    pub(super) fn read(root: &Path) -> Result<Self> {
        let mut catalog = Self::default();
        for &(name, body) in BUILTINS {
            catalog.presets.insert(name.into());
            catalog.ontologies.insert(name.into(), parse(name, body)?);
            catalog.ontology_revisions.insert(name.into(), "new".into());
        }
        for name in resources::names(root, ONTOLOGIES, ".yaml", false)? {
            let file = files::resource(root, ONTOLOGIES, &name)?;
            let text = file.current().context("the selected ontology was removed")?;
            catalog.ontology_revisions.insert(name.clone(), revision(Some(text)));
            catalog.ontologies.insert(name.clone(), parse(&name, text)?);
        }
        Ok(catalog)
    }
}
