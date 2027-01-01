//! The identity of a claim includes its conditions. Another citation only adds evidence.
use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};

use crate::{Concept, Effect, Mode, Rule, Triple, norm};
use anyhow::{Result, ensure};
use hash::Sha256;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Exact wording reviewed in a project document. Byte offsets refer to its Markdown body.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, utoipa::ToSchema,
)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    /// Stopslop document ID.
    pub document: String,
    /// SHA-256 of the reviewed Markdown.
    pub revision: String,
    /// Zero-based UTF-8 byte position of the quote.
    pub start: usize,
    /// Verbatim excerpt retained for review if the document changes.
    pub quote: String,
}

impl Evidence {
    /// Check the saved address. Only the project can check the quoted bytes.
    ///
    /// # Errors
    /// A source needs a document, its revision and a nonempty excerpt at a valid range.
    pub fn validate(&self) -> Result<()> {
        ensure!(
            !self.quote.trim().is_empty()
                && !self.document.is_empty()
                && self.revision.parse::<Sha256>().is_ok()
                && self.start.checked_add(self.quote.len()).is_some(),
            "expected an exact document quote"
        );
        Ok(())
    }
}

/// Optional `WordNet` meanings. Omit an unresolved term.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Senses {
    /// Noun sense ID of the subject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Verb sense ID of the predicate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub predicate: Option<String>,
    /// Noun sense ID of the object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
}

/// A specific relationship and its origin. Proposals and citations are mutually exclusive.
#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Assertion {
    /// Direction, participants, polarity and modality.
    pub triple: Triple,
    /// Selected meanings at this occurrence.
    #[serde(default)]
    pub senses: Senses,
    /// Applicable conditions and effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<Rule>,
    /// Design rationale, only for proposed relationships.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposal: Option<String>,
    /// All sources for the same assertion.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<Evidence>,
}

impl Assertion {
    fn words(&self) -> [(&str, &'static str, Option<&str>); 3] {
        let t = &self.triple;
        [
            (&t.subject, "n", self.senses.subject.as_deref()),
            (&t.predicate, "v", self.senses.predicate.as_deref()),
            (&t.object, "n", self.senses.object.as_deref()),
        ]
    }

    /// Short display label that preserves the force of a grouped statement.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self.triple.mode {
            Mode::Required => "required",
            Mode::Permitted => "permitted",
            Mode::Prohibited => "prohibited",
            Mode::Descriptive if self.proposal.is_some() => "proposal",
            Mode::Descriptive if self.triple.negative => "negated",
            Mode::Descriptive if self.rule.is_some() => "conditional",
            Mode::Descriptive => "descriptive",
        }
    }

    /// The subject, verb and object concept IDs, in order.
    #[must_use]
    pub fn terms(&self) -> [String; 3] {
        self.words().map(|(name, pos, sense)| Concept::id(name, pos, sense))
    }

    /// Active claims must match their saved ID before any terms are added.
    /// Pending IDs are checked with their conflicts after resolving the terms.
    pub(crate) fn resolve(
        &self,
        active_id: Option<&str>,
        concepts: &mut BTreeMap<String, Concept>,
    ) -> Result<()> {
        let terms = self.terms();
        if let Some(id) = active_id {
            ensure!(self.id_for(&terms)? == id, "assertion identity mismatch at {id}");
        }
        self.validate()?;
        self.concepts(terms, concepts)
    }

    fn concepts(&self, ids: [String; 3], concepts: &mut BTreeMap<String, Concept>) -> Result<()> {
        for ((name, pos, sense), id) in self.words().into_iter().zip(ids) {
            let term = match concepts.entry(id) {
                Entry::Vacant(slot) => slot.insert(Concept::resolve(name, pos, sense)?),
                Entry::Occupied(slot) => slot.into_mut(),
            };
            ensure!(
                term.broader.is_none() || self.proposal.is_none(),
                "omit the sense for {name:?} in a proposal. Only the broader noun matched"
            );
        }
        Ok(())
    }

    pub(crate) fn id(&self) -> Result<String> {
        self.id_for(&self.terms())
    }

    fn id_for(&self, terms: &[String; 3]) -> Result<String> {
        let t = &self.triple;
        let key = if self.proposal.is_some() {
            let names = self.words().map(|(name, _, _)| norm(name));
            serde_json::to_vec(&("proposal", names, &t.roles))?
        } else {
            serde_json::to_vec(&(terms, t.mode, t.negative, &t.roles, &self.rule))?
        };
        Ok(Sha256::of(&key).to_string())
    }

    pub(crate) fn validate(&self) -> Result<()> {
        let t = &self.triple;
        if let Some(reason) = &self.proposal {
            ensure!(
                !reason.trim().is_empty()
                    && self.evidence.is_empty()
                    && self.rule.is_none()
                    && !t.negative
                    && t.mode == Mode::Descriptive,
                "a proposal needs a rationale and a positive description without evidence or a rule"
            );
            return Ok(());
        }
        self.validate_evidence()?;
        if let Some(rule) = &self.rule {
            rule.validate()?;
            ensure!(self.compatible(rule), "the rule effect disagrees with the mode or negation");
        } else {
            ensure!(t.mode == Mode::Descriptive, "a normative claim needs a rule");
        }
        Ok(())
    }

    fn validate_evidence(&self) -> Result<()> {
        ensure!(!self.evidence.is_empty(), "expected one or more exact document quotes");
        ensure!(
            self.evidence.iter().collect::<BTreeSet<_>>().len() == self.evidence.len(),
            "two citations point at the same occurrence"
        );
        for item in &self.evidence {
            item.validate()?;
        }
        Ok(())
    }

    fn compatible(&self, rule: &Rule) -> bool {
        if self.triple.negative && rule.effect != Effect::Forbid {
            return false;
        }
        matches!(
            (self.triple.mode, rule.effect),
            (Mode::Prohibited, Effect::Forbid)
                | (Mode::Permitted, Effect::Allow)
                | (Mode::Required, Effect::Require)
                | (
                    Mode::Descriptive | Mode::Required,
                    Effect::Notify | Effect::Set | Effect::Record
                )
        )
    }

    pub(crate) fn cite(&mut self, evidence: Vec<Evidence>) {
        self.evidence.extend(evidence);
        self.evidence.sort();
        self.evidence.dedup();
    }

    pub(crate) fn conflicts(&self, other: &Self) -> bool {
        if self.proposal.is_some() || other.proposal.is_some() {
            return false;
        }
        // Describing an operation and restricting it are compatible. Two different
        // conditions on the same operation still deserve an explicit review.
        let same = self.rule.is_some() == other.rule.is_some()
            && self.triple.roles == other.triple.roles
            && self.senses == other.senses
            && self
                .words()
                .into_iter()
                .zip(other.words())
                .all(|((first, ..), (second, ..))| norm(first) == norm(second));
        let opposite = self.rule.as_ref().zip(other.rule.as_ref()).is_some_and(|(a, b)| {
            a.target == b.target
                && matches!(
                    (a.effect, b.effect),
                    (Effect::Allow, Effect::Forbid) | (Effect::Forbid, Effect::Allow)
                )
        });
        same || opposite
    }
}
