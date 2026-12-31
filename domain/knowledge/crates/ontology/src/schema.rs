//! A domain vocabulary that multiple graphs can share.
mod fields;
mod property;

use crate::{Concept, Entity, vocabulary};
use anyhow::{Context as _, Result, ensure};
use fields::Fields;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub use fields::check_name;
pub use property::{Property, PropertyKind};

/// A domain-specific set of entity types and directed relationship signatures.
#[derive(Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Ontology {
    /// The questions this vocabulary can answer.
    pub description: String,
    /// How to construct a connected model and distinguish valid links from misleading ones.
    pub construction: String,
    /// Names such as Actor, Table or Column. Names have meaning within this ontology.
    pub types: BTreeMap<String, EntityType>,
    /// Allowed subject type, verb and object type combinations.
    pub relations: Vec<Relation>,
}

/// Shared attributes of things of the same kind.
#[derive(Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EntityType {
    /// The distinction this type preserves.
    pub description: String,
    /// Optional noun sense of the type itself. Leave technical meanings unresolved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sense: Option<String>,
    /// Allowed attributes, indexed by name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub properties: BTreeMap<String, Property>,
}

/// One valid relationship signature. A verb can have several signatures.
#[derive(Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as=OntologyRelation)]
pub struct Relation {
    /// Type of the subject.
    pub from: String,
    /// The infinitive predicate, for example "belong to".
    pub verb: String,
    /// Optional display wording for a singular subject. The verb remains the identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Type of the object.
    pub to: String,
    /// When to use this relationship and what it establishes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Additional typed fields required or permitted on this relationship.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub roles: BTreeMap<String, Property>,
}

impl EntityType {
    fn validate(&self, name: &str) -> Result<()> {
        ensure!(!self.description.trim().is_empty(), "describe type {name}");
        if let Some(id) = &self.sense {
            let term = Concept::resolve(name, "n", Some(id))?;
            ensure!(term.broader.is_none(), "choose the sense of the full type {name}");
        }
        Fields::entity(&self.properties).validate().with_context(|| format!("type {name}"))
    }

    pub(crate) fn check(&self, values: &BTreeMap<String, Value>) -> Result<()> {
        Fields::entity(&self.properties).check(&Fields::entity(values))
    }
}

// Direction constrains a claim. Either endpoint still connects it to the same subject matter.
pub(crate) fn connected(links: &[Vec<&str>]) -> Result<()> {
    let parts = pathfinding::prelude::components(links);
    if parts.len() > 1 {
        let mut examples: Vec<_> = parts.iter().filter_map(|s| s.iter().copied().min()).collect();
        examples.sort_unstable();
        examples.truncate(4);
        anyhow::bail!(
            "{} disconnected groups ({}). Connect them with a supported relationship",
            parts.len(),
            examples.join(", ")
        );
    }
    Ok(())
}

impl Relation {
    fn validate(&self, types: &BTreeMap<String, EntityType>) -> Result<()> {
        for name in [&self.from, &self.to] {
            ensure!(types.contains_key(name), "unknown type {name} in {}", self.verb);
        }
        ensure!(
            !self.verb.is_empty() && vocabulary::norm(&self.verb) == self.verb,
            "use a lowercase verb with single spaces"
        );
        if let Some(label) = &self.label {
            check_name(label)?;
        }
        if let Some(description) = &self.description {
            ensure!(
                !description.trim().is_empty(),
                "describe {} or omit its description",
                self.verb
            );
        }
        Fields::relation(&self.roles, &types[&self.from].properties, &types[&self.to].properties)
            .validate()
            .with_context(|| format!("{} → {} → {}", self.from, self.verb, self.to))
    }

    pub(crate) fn check(
        &self,
        from: &Entity,
        to: &Entity,
        values: &BTreeMap<String, Value>,
    ) -> Result<()> {
        Fields::entity(&self.roles).check(&Fields::relation(
            values,
            &from.properties,
            &to.properties,
        ))
    }
}

impl Ontology {
    /// Recover the lexical justification for each type that has a selected meaning.
    ///
    /// # Errors
    /// An invalid noun sense or a damaged vocabulary.
    pub fn meanings(&self) -> Result<BTreeMap<String, Concept>> {
        let mut meanings = BTreeMap::new();
        for (name, spec) in &self.types {
            if let Some(id) = &spec.sense {
                meanings.insert(id.clone(), Concept::resolve(name, "n", Some(id))?);
            }
        }
        Ok(meanings)
    }

    /// Check the vocabulary independently of the graphs that use it.
    ///
    /// # Errors
    /// Invalid type, property, sense or relationship signature.
    pub fn validate(&self) -> Result<()> {
        ensure!(!self.description.trim().is_empty(), "describe the ontology");
        ensure!(!self.construction.trim().is_empty(), "explain how to construct this graph");
        ensure!(!self.types.is_empty(), "define at least one entity type");
        ensure!(!self.relations.is_empty(), "define the allowed relationships");
        self.check_types()?;
        self.check_relations()
    }

    fn check_types(&self) -> Result<()> {
        let mut names = BTreeSet::new();
        for (name, spec) in &self.types {
            check_name(name)?;
            ensure!(names.insert(vocabulary::norm(name)), "duplicate type {name}");
            spec.validate(name)?;
        }
        Ok(())
    }

    fn check_relations(&self) -> Result<()> {
        let mut links: Vec<_> = self.types.keys().map(|name| vec![name.as_str()]).collect();
        let mut seen = BTreeSet::new();
        for relation in &self.relations {
            relation.validate(&self.types)?;
            ensure!(
                seen.insert((&relation.from, &relation.verb, &relation.to)),
                "duplicate relationship {relation:?}"
            );
            links.push(vec![&relation.from, &relation.to]);
        }
        connected(&links)
    }

    pub(crate) fn relation(&self, subject: &str, verb: &str, object: &str) -> Option<&Relation> {
        self.relations.iter().find(|r| r.from == subject && r.verb == verb && r.to == object)
    }
}
