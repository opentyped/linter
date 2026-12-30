//! Reconcile new interpretations with active claims. Validate cross-references after a batch.
use crate::{Assertion, Concept, Effect, flow::Procedure, norm, vocabulary};
use anyhow::{Context as _, Result, ensure};
use hash::Sha256;
use pathfinding::directed::topological_sort::topological_sort;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// A competing interpretation stays out of the active graph until reviewed.
#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Pending {
    /// The proposed replacement, including its citations.
    pub assertion: Assertion,
    /// Active claims the reviewer must compare.
    pub conflicts: BTreeSet<String>,
    /// Explicit links to removed claims. Restore these if the same reading returns.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub withdrawn: BTreeSet<String>,
}

impl Pending {
    // Either reading may have been active when the explicit link was recorded.
    fn competes(&self, id: &str, key: &str, other: &Self) -> bool {
        self.withdrawn.contains(key)
            || other.withdrawn.contains(id)
            || self.assertion.conflicts(&other.assertion)
    }

    fn check_conflicts(&self, id: &str, active: &BTreeMap<String, Assertion>) -> Result<()> {
        ensure!(
            self.assertion.id()? == id && self.assertion.proposal.is_none(),
            "invalid candidate {id}"
        );
        ensure!(!active.contains_key(id), "candidate {id} is already active");
        for other in &self.conflicts {
            ensure!(
                active.get(other).is_some_and(|claim| claim.proposal.is_none()),
                "candidate {id} refers to an unknown or proposed conflict {other}"
            );
        }
        for other in &self.withdrawn {
            ensure!(
                other != id && !active.contains_key(other) && other.parse::<Sha256>().is_ok(),
                "invalid withdrawn conflict {other} for candidate {id}"
            );
        }
        for (other, claim) in active {
            ensure!(
                self.conflicts.contains(other) || !claim.conflicts(&self.assertion),
                "candidate {id} is missing conflict {other}"
            );
        }
        Ok(())
    }
}

/// Explicit decision on a competing interpretation.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    /// Discard this candidate.
    Reject,
    /// Keep both because their scopes are independent.
    KeepBoth,
    /// Remove the listed conflicts and accept this candidate.
    Replace,
}

/// The durable definition. Concepts, ancestry, views and traces are derived on demand.
#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Graph {
    /// Fingerprint of the vocabulary that gives the sense IDs their meaning.
    pub vocabulary: String,
    /// Concrete claims, including explicitly marked design proposals.
    pub assertions: BTreeMap<String, Assertion>,
    /// Claims awaiting resolution, indexed by candidate ID.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pending: BTreeMap<String, Pending>,
    /// Permission ID to required checks for that action.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub prerequisites: BTreeMap<String, BTreeSet<String>>,
    /// Named procedures and the citations establishing their order.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub flows: BTreeMap<String, Procedure>,
    /// Unsettled product questions for the next design conversation.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub questions: BTreeSet<String>,
}

impl Default for Graph {
    fn default() -> Self {
        Self {
            vocabulary: vocabulary::VERSION.to_owned(),
            assertions: BTreeMap::new(),
            pending: BTreeMap::new(),
            prerequisites: BTreeMap::new(),
            flows: BTreeMap::new(),
            questions: BTreeSet::new(),
        }
    }
}

impl Graph {
    /// An unresolved competing reading prevents relying on the referenced claim.
    #[must_use]
    pub fn disputed(&self, id: &str) -> bool {
        self.pending.values().any(|candidate| candidate.conflicts.contains(id))
    }

    /// Merge citations for an existing assertion or queue a competing interpretation.
    ///
    /// # Errors
    /// Malformed assertions or unknown conflict IDs.
    pub fn record(
        &mut self,
        mut claim: Assertion,
        mut conflicts: BTreeSet<String>,
    ) -> Result<String> {
        claim.triple.participants.sort();
        claim.validate()?;
        let id = claim.id()?;
        if claim.proposal.is_some() {
            ensure!(conflicts.is_empty(), "a proposal cannot replace a sourced assertion");
            ensure!(
                self.assertions.get(&id).is_none_or(|old| old.proposal == claim.proposal),
                "proposal {id} already has a different rationale. Combine the explanations or remove the old proposal explicitly"
            );
            self.assertions.insert(id.clone(), claim);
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
        for other in &conflicts {
            ensure!(
                self.assertions.get(other).is_some_and(|a| a.proposal.is_none()),
                "expected an active sourced assertion for conflict {other}"
            );
        }
        for (other, active) in &self.assertions {
            if active.conflicts(&claim) {
                conflicts.insert(other.clone());
            }
        }
        let candidate = Pending { assertion: claim, conflicts, withdrawn: BTreeSet::new() };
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

    // Validate the entire edit before changing any candidate's conflict list.
    fn check_revision(
        &self,
        decisions: &BTreeMap<String, Decision>,
        remove: &[String],
    ) -> Result<()> {
        let mut removed = BTreeSet::new();
        let mut kept = BTreeSet::new();
        let mut accepted: Vec<(&str, &Pending)> = Vec::new();
        for id in remove {
            ensure!(self.assertions.contains_key(id), "cannot remove inactive assertion {id}");
            ensure!(removed.insert(id), "duplicate removal of {id}");
        }
        for (id, choice) in decisions {
            let candidate =
                self.pending.get(id).with_context(|| format!("unknown candidate {id}"))?;
            match choice {
                Decision::Reject => continue,
                Decision::KeepBoth => kept.extend(&candidate.conflicts),
                Decision::Replace => {
                    for other in &candidate.conflicts {
                        ensure!(removed.insert(other), "overlapping removals of {other}");
                    }
                }
            }
            candidate.check_conflicts(id, &self.assertions)?;
            for (key, previous) in &accepted {
                ensure!(
                    !candidate.competes(id, key, previous),
                    "review competing candidates {key} and {id} in separate edits"
                );
            }
            accepted.push((id, candidate));
        }
        ensure!(kept.is_disjoint(&removed), "cannot remove a claim selected for keep_both");
        Ok(())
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
        self.check_revision(decisions, remove)?;
        for (id, choice) in decisions {
            let (key, pending) = self.pending.remove_entry(id).context("missing candidate")?;
            match choice {
                Decision::Reject => continue,
                Decision::KeepBoth => {}
                Decision::Replace => {
                    for other in &pending.conflicts {
                        self.remove(other)?;
                    }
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
        for candidate in self.pending.values_mut() {
            // Only explicit links need storage. The predicate recovers inferred conflicts.
            if candidate.conflicts.remove(id) && !claim.conflicts(&candidate.assertion) {
                candidate.withdrawn.insert(id.to_owned());
            }
        }
        Ok(())
    }

    /// Check every stored identity and return the concept inventory.
    ///
    /// # Errors
    /// Broken citations, conflicting origins, invalid senses, dangling references or invalid paths.
    pub fn validate(&self) -> Result<BTreeMap<String, Concept>> {
        ensure!(self.vocabulary == vocabulary::VERSION, "different WordNet version");
        ensure!(self.questions.iter().all(|q| !q.trim().is_empty()), "empty design question");
        let mut concepts = BTreeMap::new();
        for (id, claim) in &self.assertions {
            ensure!(claim.id()? == *id, "assertion identity mismatch at {id}");
            claim.validate()?;
            claim.concepts(&mut concepts)?;
        }
        self.validate_pending()?;
        self.validate_parts()?;
        self.validate_permissions()?;
        for (name, flow) in &self.flows {
            ensure!(!name.trim().is_empty(), "empty flow name");
            flow.source.validate().with_context(|| format!("source for flow {name}"))?;
            flow.definition.validate(&self.assertions).with_context(|| format!("flow {name}"))?;
        }
        Ok(concepts)
    }

    fn validate_pending(&self) -> Result<()> {
        let mut concepts = BTreeMap::new();
        for (id, candidate) in &self.pending {
            let claim = &candidate.assertion;
            claim.validate()?;
            claim.concepts(&mut concepts)?;
            candidate.check_conflicts(id, &self.assertions)?;
        }
        Ok(())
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
            let action = permission.triple.predicate.replace(' ', "_");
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
