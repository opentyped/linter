//! An editor supplies interpretations and cites text. Stopslop derives the identities.
use crate::sources::{Citation, CitationEdit, Sources};
use anyhow::{Result, ensure};
use error::Error;
use ontology::{Assertion, Decision, Graph, Rule, Senses, Triple};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use utoipa::ToSchema;

pub(super) fn invalid(problem: anyhow::Error) -> Error {
    Error::invalid_argument(format!("{problem:#}")).with_reason("invalid_design").caused_by(problem)
}

/// The identities assigned to this edit. Use the revision for the next operation.
#[derive(Debug, Default, Deserialize, Serialize, ToSchema)]
#[schema(as = KnowledgeReceipt)]
pub struct Receipt {
    /// Digest of the new file.
    pub revision: String,
    /// Saved assertion IDs in input order, excluding candidates.
    #[serde(default)]
    #[schema(required)]
    pub assertions: Vec<String>,
    /// Competing interpretations that require a decision.
    #[serde(default)]
    #[schema(required)]
    pub pending: Vec<String>,
    /// New or updated flow names.
    #[serde(default)]
    #[schema(required)]
    pub flows: Vec<String>,
    /// New or refreshed implementation references.
    #[serde(default)]
    #[schema(required)]
    pub references: Vec<String>,
    /// The note added, updated or removed by a single discussion edit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_id: Option<String>,
}

/// Either a verbatim document quote or a suggestion for discussion.
#[derive(Debug, Deserialize, JsonSchema, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as=ClaimSupport)]
pub enum Support {
    /// Citation in a project document. The default source is goal.
    Source(Citation),
    /// A rationale for a suggested design. Proposals cannot impose policy.
    Proposal(String),
}

/// Provide a source quote or a design rationale, never both.
#[derive(Debug, Deserialize, JsonSchema, ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as = KnowledgeClaim)]
pub struct Claim {
    /// Keep a single directed verb, its nouns and any extra participants.
    pub triple: Triple,
    /// Exact noun and verb IDs returned by the sense lookup. Omit uncertain choices.
    #[serde(default)]
    pub senses: Senses,
    /// One source or proposal per entry.
    #[serde(flatten)]
    pub support: Support,
    /// Required for obligations, permissions and prohibitions.
    pub rule: Option<Rule>,
    /// Active assertion IDs this interpretation might supersede. Held for review.
    #[serde(default)]
    pub conflicts: BTreeSet<String>,
}

/// Incremental changes, guarded by the revision from a graph read.
#[derive(Debug, Deserialize, JsonSchema, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeEdit {
    /// Working graph name. Defaults to main.
    pub graph: Option<String>,
    /// Exact graph revision. Use the value returned even for an empty graph.
    pub revision: String,
    /// Add evidence, new relationships or proposed refinements.
    #[serde(default)]
    pub claims: Vec<Claim>,
    /// Review individual citations. Adding a claim never overwrites existing evidence.
    #[serde(default)]
    pub citations: Vec<CitationEdit>,
    /// Active assertion IDs to remove. Dependent code links and steps must be detached first.
    #[serde(default)]
    pub remove: Vec<String>,
    /// Resolve competing interpretations by candidate ID after consultation.
    #[serde(default)]
    pub decisions: BTreeMap<String, Decision>,
    /// Permission ID to required checks. An empty set detaches its checks.
    #[serde(default)]
    pub prerequisites: BTreeMap<String, BTreeSet<String>>,
    /// Replace the open questions. Omit to keep the current questions.
    pub questions: Option<BTreeSet<String>>,
}

impl Claim {
    fn record(self, graph: &mut Graph, sources: &mut Sources<'_>) -> Result<String> {
        let (evidence, proposal) = match self.support {
            Support::Source(quote) => (vec![sources.cite(quote)?], None),
            Support::Proposal(reason) => (vec![], Some(reason)),
        };
        let assertion = Assertion {
            triple: self.triple,
            senses: self.senses,
            rule: self.rule,
            proposal,
            evidence,
        };
        graph.record(assertion, self.conflicts).map_err(invalid).map_err(Into::into)
    }
}

impl KnowledgeEdit {
    fn validate(&self) -> Result<()> {
        ensure!(
            !self.claims.is_empty()
                || !self.citations.is_empty()
                || !self.remove.is_empty()
                || !self.decisions.is_empty()
                || !self.prerequisites.is_empty()
                || self.questions.is_some(),
            Error::invalid_argument("supply at least one graph change")
        );
        Ok(())
    }

    fn revise(&mut self, graph: &mut Graph) -> Result<()> {
        graph.revise(&self.decisions, &self.remove).map_err(invalid)?;
        if let Some(questions) = self.questions.take() {
            graph.questions = questions;
        }
        graph.prerequisites.append(&mut self.prerequisites);
        graph.prerequisites.retain(|_, checks| !checks.is_empty());
        Ok(())
    }

    pub(super) fn apply(mut self, root: &Path, graph: &mut Graph) -> Result<Receipt> {
        self.validate()?;
        let mut sources = Sources::new(root);
        sources.revise(graph, std::mem::take(&mut self.citations))?;
        self.revise(graph)?;
        let mut receipt = Receipt::default();
        for claim in self.claims {
            let id = claim.record(graph, &mut sources)?;
            if graph.pending.contains_key(&id) {
                receipt.pending.push(id);
            } else {
                receipt.assertions.push(id);
            }
        }
        Ok(receipt)
    }
}
