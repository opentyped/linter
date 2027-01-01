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
    /// Optional diagram built from the same entity types and relationships as the full graph.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<Display>,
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

/// Show all instances of one type as cards. The full graph stays available.
#[derive(Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as=OntologyDisplay)]
pub struct Display {
    /// Short diagram name, such as Schema or Packages.
    pub title: String,
    /// Entity type to draw once per instance.
    pub card: String,
    /// Start with every entity and relationship instead of this diagram.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub open_full_graph: bool,
    /// Text property to print at the foot of a card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,
    /// Group cards by a single parent when no graph container is assigned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_by: Option<Group>,
    /// Show the targets of one relationship inside each card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows: Option<Rows>,
    /// Relationships between cards, keyed by their declared verbs.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub links: BTreeMap<String, Link>,
}

/// The parent is the subject of an incoming relationship to the card.
#[derive(Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as=OntologyGroup)]
pub struct Group {
    /// Parent entity type.
    #[serde(rename = "type")]
    pub kind: String,
    /// Verb from the parent to the card.
    pub verb: String,
}

/// Each row represents an entity or a name in a list on its card.
#[derive(Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as=OntologyRows)]
pub struct Rows {
    /// Target entity type.
    #[serde(rename = "type")]
    pub kind: String,
    /// Verb from card to row.
    pub verb: String,
    /// Text role selecting from a list on the card. Keeps list order, including unlinked names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Primary key list on the card, selecting from the same list as `name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Text property to show beside the row name in details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Boolean property on a row excluded from the count when true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implicit: Option<String>,
}

/// Presentation of one declared card-to-card relationship.
#[derive(Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as=OntologyLink)]
pub struct Link {
    /// Meaning of this line in the legend.
    pub label: String,
    /// Short marker on rows named by the source roles of this relationship.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
    /// Text role to show on the line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Use a dashed line.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dashed: bool,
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
        self.schema().map(drop)
    }

    pub(super) fn schema(&self) -> Result<Schema<'_>> {
        ensure!(!self.description.trim().is_empty(), "describe the ontology");
        ensure!(!self.construction.trim().is_empty(), "explain how to construct this graph");
        ensure!(!self.types.is_empty(), "define at least one entity type");
        ensure!(!self.relations.is_empty(), "define the allowed relationships");
        self.check_types()?;
        let schema = Schema::new(self)?;
        if let Some(display) = &self.display {
            display.validate(&schema).context("invalid ontology display")?;
        }
        Ok(schema)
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
}

/// The signatures used to reject duplicate declarations also resolve display
/// rules and graph assertions. They live only for this check.
pub(super) struct Schema<'a> {
    pub(super) types: &'a BTreeMap<String, EntityType>,
    relations: BTreeMap<(&'a str, &'a str, &'a str), &'a Relation>,
}

impl<'a> Schema<'a> {
    fn new(ontology: &'a Ontology) -> Result<Self> {
        let types = &ontology.types;
        let mut links: Vec<_> = types.keys().map(|name| vec![name.as_str()]).collect();
        let mut relations = BTreeMap::new();
        for relation in &ontology.relations {
            relation.validate(types)?;
            let key = (relation.from.as_str(), relation.verb.as_str(), relation.to.as_str());
            ensure!(
                relations.insert(key, relation).is_none(),
                "duplicate relationship {relation:?}"
            );
            links.push(vec![&relation.from, &relation.to]);
        }
        connected(&links)?;
        Ok(Self { types, relations })
    }

    pub(super) fn relation(&self, from: &str, verb: &str, to: &str) -> Option<&'a Relation> {
        self.relations.get(&(from, verb, to)).copied()
    }

    fn signature(&self, from: &str, verb: &str, to: &str) -> Result<&Relation> {
        self.relation(from, verb, to)
            .with_context(|| format!("missing relationship {from} → {verb} → {to}"))
    }
}

fn field<'a>(
    fields: &'a BTreeMap<String, Property>,
    name: &str,
    expected: PropertyKind,
) -> Result<&'a Property> {
    let property = fields.get(name).with_context(|| format!("unknown field {name}"))?;
    ensure!(property.kind == expected, "{name} must be {expected:?}");
    Ok(property)
}

impl Display {
    fn validate(&self, schema: &Schema<'_>) -> Result<()> {
        check_name(&self.title)?;
        let card = schema
            .types
            .get(&self.card)
            .with_context(|| format!("unknown card type {}", self.card))?;
        if let Some(name) = &self.footer {
            field(&card.properties, name, PropertyKind::Text)?;
        }
        if let Some(group) = &self.group_by {
            schema.signature(&group.kind, &group.verb, &self.card)?;
        }
        if let Some(rows) = &self.rows {
            rows.validate(schema, &self.card).context("invalid card rows")?;
        }
        for (verb, link) in &self.links {
            link.validate(schema.signature(&self.card, verb, &self.card)?)?;
        }
        Ok(())
    }
}

impl Link {
    fn validate(&self, relation: &Relation) -> Result<()> {
        check_name(&self.label)?;
        if let Some(badge) = &self.badge {
            check_name(badge)?;
        }
        if let Some(name) = &self.caption {
            field(&relation.roles, name, PropertyKind::Text)?;
        }
        Ok(())
    }
}

impl Rows {
    fn validate(&self, schema: &Schema<'_>, card: &str) -> Result<()> {
        let relation = schema.signature(card, &self.verb, &self.kind)?;
        let fields = &schema.types[&self.kind].properties;
        if let Some(name) = &self.detail {
            field(fields, name, PropertyKind::Text)?;
        }
        if let Some(name) = &self.implicit {
            field(fields, name, PropertyKind::Boolean)?;
        }
        if let Some(role) = &self.name {
            let name = field(&relation.roles, role, PropertyKind::Text)?;
            self.check_key(name, &schema.types[card])?;
        } else {
            ensure!(self.key.is_none(), "choose a row name before setting a key");
        }
        Ok(())
    }

    fn check_key(&self, name: &Property, card: &EntityType) -> Result<()> {
        let list = name
            .values_from
            .as_deref()
            .and_then(|s| s.strip_prefix("from."))
            .context("row name must select from a list on the card")?;
        if let Some(key) = &self.key {
            let key = field(&card.properties, key, PropertyKind::List)?;
            ensure!(key.values_from.as_deref() == Some(list), "key must select from {list}");
        }
        Ok(())
    }
}
