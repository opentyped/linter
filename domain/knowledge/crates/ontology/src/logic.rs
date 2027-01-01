//! Evaluate policies in the selected scope, including disputed claims and prerequisites.
use crate::{
    Assertion, Graph, Triple,
    rule::{Outcome, combine},
    scenario::Scenario,
};
use serde_json::{Value, json};

struct Simulation<'a> {
    graph: &'a Graph,
    scenario: Scenario<'a>,
}

impl Simulation<'_> {
    fn prerequisite(&self, id: &str) -> Option<bool> {
        let claim = self.graph.assertions.get(id).filter(|claim| claim.proposal.is_none())?;
        match claim.rule.as_ref()?.evaluate(&self.scenario) {
            Outcome::Violation => Some(false),
            Outcome::Satisfied | Outcome::NotApplicable => Some(true),
            _ => None,
        }
    }

    // Only linked requirements gate this action. Their scope can differ from the
    // permission's, so evaluate each one with the permission's action in effect.
    fn permission(&self, id: &str, triple: &Triple) -> Outcome {
        let Some(checks) = self.graph.prerequisites.get(id) else { return Outcome::Permitted };
        let Some(scenario) = self.scenario.for_action(triple) else { return Outcome::Unknown };
        let scoped = Self { graph: self.graph, scenario };
        let results = checks.iter().map(|check| scoped.prerequisite(check));
        match combine(results, true) {
            _ if checks.iter().any(|check| self.graph.disputed(check)) => Outcome::Conflict,
            Some(false) => Outcome::Blocked,
            Some(true) => Outcome::Permitted,
            None => Outcome::Unknown,
        }
    }

    fn outcome(&self, id: &str, claim: &Assertion) -> Option<Outcome> {
        let rule = claim.rule.as_ref()?;
        if !self.scenario.includes(&claim.triple) {
            return Some(Outcome::NotApplicable);
        }
        if self.graph.disputed(id) {
            return Some(Outcome::Conflict);
        }
        Some(match rule.evaluate(&self.scenario) {
            Outcome::Permitted => self.permission(id, &claim.triple),
            state => state,
        })
    }
}

/// Return a result with its assertion key, scope, rule and evidence for each active policy.
#[must_use]
pub fn simulate(graph: &Graph, scenario: &Value) -> Value {
    let simulation = Simulation { graph, scenario: Scenario::new(scenario) };
    let mut results = Vec::new();
    for (id, claim) in &graph.assertions {
        if claim.proposal.is_some() {
            continue;
        }
        let Some(state) = simulation.outcome(id, claim) else { continue };
        results.push(json!({
            "id": id, "state": state, "scope": claim.triple,
            "rule": claim.rule, "evidence": claim.evidence,
        }));
    }
    Value::Array(results)
}
