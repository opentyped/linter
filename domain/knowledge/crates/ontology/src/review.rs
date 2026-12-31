//! Compare proposed readings and validate a full review before changing any active claim.
use crate::Assertion;
use anyhow::{Context as _, Result, ensure};
use hash::Sha256;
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
    pub(crate) fn prepare(
        assertion: Assertion,
        mut conflicts: BTreeSet<String>,
        active: &BTreeMap<String, Assertion>,
    ) -> Result<Self> {
        for other in &conflicts {
            ensure!(
                active.get(other).is_some_and(|a| a.proposal.is_none()),
                "expected an active sourced assertion for conflict {other}"
            );
        }
        for (id, claim) in active {
            if claim.conflicts(&assertion) {
                conflicts.insert(id.clone());
            }
        }
        Ok(Self { assertion, conflicts, withdrawn: BTreeSet::new() })
    }

    // Either reading may have been active when the explicit link was recorded.
    pub(crate) fn competes(&self, id: &str, key: &str, other: &Self) -> bool {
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

pub(crate) fn propose(
    active: &mut BTreeMap<String, Assertion>,
    id: String,
    claim: Assertion,
    conflicts: &BTreeSet<String>,
) -> Result<()> {
    ensure!(conflicts.is_empty(), "a proposal cannot replace a sourced assertion");
    ensure!(
        active.get(&id).is_none_or(|old| old.proposal == claim.proposal),
        "proposal {id} already has a different rationale. Combine the explanations or remove the old proposal explicitly"
    );
    active.insert(id, claim);
    Ok(())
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

fn removals<'a>(
    assertions: &BTreeMap<String, Assertion>,
    remove: &'a [String],
) -> Result<BTreeSet<&'a String>> {
    let mut removed = BTreeSet::new();
    for id in remove {
        ensure!(assertions.contains_key(id), "review targets an inactive assertion {id}");
        ensure!(removed.insert(id), "duplicate removal of {id}");
    }
    Ok(removed)
}

// Validate the entire edit before changing any candidate's conflict list.
pub(crate) fn check_revision(
    assertions: &BTreeMap<String, Assertion>,
    pending: &BTreeMap<String, Pending>,
    decisions: &BTreeMap<String, Decision>,
    remove: &[String],
) -> Result<()> {
    let mut removed = removals(assertions, remove)?;
    let mut kept = BTreeSet::new();
    let mut accepted: Vec<(&str, &Pending)> = Vec::new();
    for (id, choice) in decisions {
        let candidate = pending.get(id).with_context(|| format!("unknown candidate {id}"))?;
        match choice {
            Decision::Reject => continue,
            Decision::KeepBoth => kept.extend(&candidate.conflicts),
            Decision::Replace => {
                for other in &candidate.conflicts {
                    ensure!(removed.insert(other), "overlapping removals of {other}");
                }
            }
        }
        candidate.check_conflicts(id, assertions)?;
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

pub(crate) fn validate_pending(
    assertions: &BTreeMap<String, Assertion>,
    pending: &BTreeMap<String, Pending>,
) -> Result<()> {
    let mut concepts = BTreeMap::new();
    for (id, candidate) in pending {
        let claim = &candidate.assertion;
        claim.validate()?;
        claim.concepts(&mut concepts)?;
        candidate.check_conflicts(id, assertions)?;
    }
    Ok(())
}
