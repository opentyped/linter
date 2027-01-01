//! Reconcile new interpretations with active claims. Validate cross-references after a batch.
use crate::{
    Assertion, Concept, Decision, Effect, Entity, Ontology, Pending, check_name, norm, review,
    schema::{Schema, connected},
    vocabulary,
};
use anyhow::{Context as _, Result, ensure};
use pathfinding::directed::topological_sort::topological_sort;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// One connected set of typed entities and their relationships.
#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Graph {
    /// Fingerprint of the vocabulary that gives the sense IDs their meaning.
    pub vocabulary: String,
    /// Name of the vocabulary that defines entity types and allowed relationships.
    pub ontology: String,
    /// What a reader will learn from this graph.
    pub purpose: String,
    /// Noun labels with their types, senses and properties.
    pub entities: BTreeMap<String, Entity>,
    /// Concrete claims, including explicitly marked design proposals.
    pub assertions: BTreeMap<String, Assertion>,
    /// How the author organizes this graph for readers.
    #[serde(flatten)]
    pub guide: ReadingGuide,
    /// Claims awaiting resolution, indexed by candidate ID.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pending: BTreeMap<String, Pending>,
    /// Permission ID to required checks for that action.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub prerequisites: BTreeMap<String, BTreeSet<String>>,
}

/// Entity groups, reading order and open questions for a graph.
#[derive(Debug, Default, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ReadingGuide {
    /// Display names of groups, each listing the exact names of its entities.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub containers: BTreeMap<String, Vec<String>>,
    /// Sourced relationships a new reader should see first, in reading order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overview: Vec<String>,
    /// Unsettled product questions for the next design conversation.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub questions: BTreeSet<String>,
}

impl Default for Graph {
    fn default() -> Self {
        Self {
            vocabulary: vocabulary::VERSION.to_owned(),
            ontology: String::new(),
            purpose: String::new(),
            entities: BTreeMap::new(),
            assertions: BTreeMap::new(),
            guide: ReadingGuide::default(),
            pending: BTreeMap::new(),
            prerequisites: BTreeMap::new(),
        }
    }
}

impl Graph {
    /// Resolve entity names to the same noun IDs as the concrete assertions.
    #[must_use]
    pub fn terms(&self) -> BTreeMap<String, String> {
        self.entities.iter().map(|(name, entity)| (name.clone(), entity.concept(name))).collect()
    }

    /// An unresolved competing reading prevents relying on the referenced claim.
    #[must_use]
    pub fn disputed(&self, id: &str) -> bool {
        self.pending.values().any(|candidate| candidate.conflicts.contains(id))
    }

    /// Merge citations for an existing assertion or queue a competing interpretation.
    ///
    /// # Errors
    /// Malformed assertions or unknown conflict IDs.
    pub fn record(&mut self, claim: Assertion, conflicts: BTreeSet<String>) -> Result<String> {
        claim.validate()?;
        let id = claim.id()?;
        if claim.proposal.is_some() {
            review::propose(&mut self.assertions, id.clone(), claim, &conflicts)?;
            return Ok(id);
        }
        let existing = self
            .assertions
            .get_mut(&id)
            .or_else(|| self.pending.get_mut(&id).map(|p| &mut p.assertion));
        if let Some(original) = existing {
            ensure!(conflicts.is_empty(), "cannot change conflicts while adding evidence");
            original.cite(claim.evidence);
            return Ok(id);
        }
        let candidate = Pending::prepare(claim, conflicts, &self.assertions)?;
        if candidate.conflicts.is_empty() {
            self.activate(id.clone(), candidate);
        } else {
            self.pending.insert(id.clone(), candidate);
        }
        Ok(id)
    }

    fn activate(&mut self, id: String, accepted: Pending) {
        for (key, candidate) in &mut self.pending {
            if accepted.competes(&id, key, candidate) {
                candidate.withdrawn.remove(&id);
                candidate.conflicts.insert(id.clone());
            }
        }
        self.assertions.insert(id, accepted.assertion);
    }

    /// Apply decisions and removals against the same set of reviewed conflicts.
    /// Independent decisions can share a batch. Review competing acceptances separately.
    ///
    /// # Errors
    /// Unknown claims, inconsistent conflicts, or changes that affect another decision.
    pub fn revise(
        &mut self,
        decisions: &BTreeMap<String, Decision>,
        remove: &[String],
    ) -> Result<()> {
        review::check_revision(&self.assertions, &self.pending, decisions, remove)?;
        for (id, choice) in decisions {
            let (key, pending) = self.pending.remove_entry(id).context("missing candidate")?;
            if matches!(choice, Decision::Reject) {
                continue;
            }
            if matches!(choice, Decision::Replace) {
                for other in &pending.conflicts {
                    self.remove(other)?;
                }
            }
            self.activate(key, pending);
        }
        for id in remove {
            self.remove(id)?;
        }
        Ok(())
    }

    /// Remove a claim without silently making other candidates active.
    ///
    /// # Errors
    /// No active assertion with this identity.
    pub fn remove(&mut self, id: &str) -> Result<()> {
        let claim = self
            .assertions
            .remove(id)
            .with_context(|| format!("cannot remove inactive assertion {id}"))?;
        self.guide.overview.retain(|entry| entry != id);
        for candidate in self.pending.values_mut() {
            // Only explicit links need storage. The predicate recovers inferred conflicts.
            if candidate.conflicts.remove(id) && !claim.conflicts(&candidate.assertion) {
                candidate.withdrawn.insert(id.to_owned());
            }
        }
        Ok(())
    }

    /// Validate the graph against its named ontology and return the active concept inventory.
    ///
    /// # Errors
    /// Invalid metadata, ontology, entities, claims, references or disconnected groups.
    pub fn validate(&self, ontology: &Ontology) -> Result<BTreeMap<String, Concept>> {
        ensure!(self.vocabulary == vocabulary::VERSION, "different WordNet version");
        check_name(&self.ontology).context("invalid graph ontology name")?;
        ensure!(!self.purpose.trim().is_empty(), "describe this graph's purpose");
        let schema = ontology.schema().with_context(|| format!("ontology {}", self.ontology))?;
        let mut concepts = BTreeMap::new();
        for (id, claim) in &self.assertions {
            claim.resolve(Some(id), &mut concepts)?;
        }
        self.guide.validate(self)?;
        self.validate_entities(&schema, &mut concepts)?;
        review::validate_pending(&self.assertions, &self.pending)?;
        self.validate_parts()?;
        self.validate_permissions()?;
        Ok(concepts)
    }

    fn validate_entities(
        &self,
        schema: &Schema<'_>,
        concepts: &mut BTreeMap<String, Concept>,
    ) -> Result<()> {
        let entities = Entities::read(&self.entities, schema, concepts)?;
        let mut links = Vec::with_capacity(self.assertions.len() + self.entities.len());
        for claim in self.assertions.values() {
            links.push(entities.check(claim)?.to_vec());
        }
        for candidate in self.pending.values() {
            entities.check(&candidate.assertion)?;
        }
        ensure!(
            self.entities.is_empty() || !links.is_empty(),
            "save entities together with their relationships"
        );
        links.extend(self.entities.keys().map(|name| vec![name.as_str()]));
        connected(&links)
    }

    fn validate_parts(&self) -> Result<()> {
        let mut parts = BTreeMap::<String, Vec<String>>::new();
        for claim in self.assertions.values() {
            if claim.proposal.is_some() && norm(&claim.triple.predicate) == "contain" {
                let [parent, _, child] = claim.terms();
                parts.entry(parent).or_default().push(child);
            }
        }
        let roots: Vec<_> = parts.keys().collect();
        let sorted = topological_sort(&roots, |id| parts.get(*id).into_iter().flatten());
        ensure!(sorted.is_ok(), "circular containment in proposed components");
        Ok(())
    }

    fn validate_permissions(&self) -> Result<()> {
        for (id, checks) in &self.prerequisites {
            let permission = self.assertions.get(id).context("unknown permission")?;
            ensure!(
                !checks.is_empty()
                    && permission.rule.as_ref().is_some_and(|rule| rule.effect == Effect::Allow),
                "only permissions can have prerequisites"
            );
            let action = permission.triple.action();
            for check in checks {
                let guard = self
                    .assertions
                    .get(check)
                    .and_then(|a| a.rule.as_ref())
                    .context("unknown prerequisite")?;
                ensure!(
                    guard.effect == Effect::Require && guard.before == action,
                    "the prerequisite must gate {action}"
                );
            }
        }
        Ok(())
    }
}

impl ReadingGuide {
    fn validate(&self, graph: &Graph) -> Result<()> {
        ensure!(self.questions.iter().all(|q| !q.trim().is_empty()), "empty design question");
        let mut seen = BTreeSet::new();
        for id in &self.overview {
            ensure!(seen.insert(id), "duplicate overview relationship {id}");
            ensure!(
                graph.assertions.get(id).is_some_and(|a| a.proposal.is_none()),
                "overview needs an active sourced relationship at {id}"
            );
        }
        self.validate_containers(&graph.entities)
    }

    fn validate_containers(&self, entities: &BTreeMap<String, Entity>) -> Result<()> {
        let mut names = BTreeSet::new();
        let mut assigned = BTreeSet::new();
        for (name, members) in &self.containers {
            check_name(name).context("invalid container name")?;
            ensure!(names.insert(norm(name)), "duplicate container {name}");
            ensure!(!members.is_empty(), "empty container {name}");
            for member in members {
                ensure!(
                    entities.contains_key(member),
                    "unknown entity {member} in container {name}"
                );
                ensure!(assigned.insert(member), "duplicate container member {member}");
            }
        }
        Ok(())
    }
}

/// Both active and competing claims must resolve to declared, typed entities.
/// Only active claims connect the graph.
struct Entities<'a> {
    schema: &'a Schema<'a>,
    by_concept: BTreeMap<String, (&'a str, &'a Entity)>,
}

impl<'a> Entities<'a> {
    fn read(
        entities: &'a BTreeMap<String, Entity>,
        schema: &'a Schema<'a>,
        concepts: &mut BTreeMap<String, Concept>,
    ) -> Result<Self> {
        let mut names = BTreeSet::new();
        let mut by_concept = BTreeMap::new();
        for (name, entity) in entities {
            check_name(name)?;
            ensure!(names.insert(norm(name)), "duplicate entity {name}");
            let key = entity.concept(name);
            let kind = &entity.kind;
            let spec = schema
                .types
                .get(kind)
                .with_context(|| format!("unknown type {kind} for {name}"))?;
            spec.check(&entity.properties).with_context(|| format!("{name} ({kind})"))?;
            if !concepts.contains_key(&key) {
                let noun = Concept::resolve(name, "n", entity.sense.as_deref())?;
                concepts.insert(key.clone(), noun);
            }
            by_concept.insert(key, (name.as_str(), entity));
        }
        Ok(Self { schema, by_concept })
    }

    fn lookup(&self, name: &str, sense: Option<&str>) -> Result<(&'a str, &'a Entity)> {
        let id = Concept::id(name, "n", sense);
        self.by_concept.get(&id).copied().with_context(|| {
            format!("declare {name:?} in this graph with the same noun sense, type and required properties")
        })
    }

    fn check(&self, claim: &Assertion) -> Result<[&'a str; 2]> {
        let t = &claim.triple;
        let (source, from) = self.lookup(&t.subject, claim.senses.subject.as_deref())?;
        let (target, to) = self.lookup(&t.object, claim.senses.object.as_deref())?;
        let verb = norm(&t.predicate);
        let relation = self.schema.relation(&from.kind, &verb, &to.kind).with_context(|| {
            format!(
                "the ontology does not allow {} → {verb} → {} ({} → {})",
                from.kind, to.kind, t.subject, t.object
            )
        })?;
        relation
            .check(from, to, &t.roles)
            .with_context(|| format!("{} → {verb} → {}", t.subject, t.object))?;
        Ok([source, target])
    }
}
