//! Evaluate policies in the selected scope, including disputed claims and prerequisites.
use crate::{
    Graph, Triple, norm,
    rule::{Outcome, combine, evaluate},
};
use serde_json::{Value, json};

fn in_scope(triple: &Triple, scenario: &Value) -> bool {
    let terms = [
        ("subject", &triple.subject),
        ("predicate", &triple.predicate),
        ("object", &triple.object),
    ];
    terms.into_iter().all(|(role, term)| {
        scenario
            .get("scope")
            .and_then(|scope| scope.get(role))
            .is_none_or(|value| value.as_str().is_some_and(|name| norm(name) == norm(term)))
    })
}

fn prerequisite(graph: &Graph, id: &str, scenario: &Value) -> Option<bool> {
    let claim = graph.assertions.get(id).filter(|claim| claim.proposal.is_none())?;
    match evaluate(claim.rule.as_ref()?, scenario) {
        Outcome::Violation => Some(false),
        Outcome::Satisfied | Outcome::NotApplicable => Some(true),
        _ => None,
    }
}

// Only explicitly linked requirements gate this action. Their scope can differ
// from the permission's, so use the action name while checking each rule.
fn permission(graph: &Graph, id: &str, scenario: &Value) -> Outcome {
    let Some(checks) = graph.prerequisites.get(id) else { return Outcome::Permitted };
    let mut scenario = scenario.clone();
    let Some(fields) = scenario.as_object_mut() else { return Outcome::Unknown };
    let action = graph.assertions[id].triple.predicate.replace(' ', "_");
    fields.insert("action".into(), Value::String(action));
    let results = checks.iter().map(|check| prerequisite(graph, check, &scenario));
    match combine(results, true) {
        _ if checks.iter().any(|check| graph.disputed(check)) => Outcome::Conflict,
        Some(false) => Outcome::Blocked,
        Some(true) => Outcome::Permitted,
        None => Outcome::Unknown,
    }
}

fn outcome(graph: &Graph, id: &str, scenario: &Value) -> Option<Outcome> {
    let claim = &graph.assertions[id];
    let rule = claim.rule.as_ref()?;
    Some(if !in_scope(&claim.triple, scenario) {
        Outcome::NotApplicable
    } else if graph.disputed(id) {
        Outcome::Conflict
    } else {
        match evaluate(rule, scenario) {
            Outcome::Permitted => permission(graph, id, scenario),
            state => state,
        }
    })
}

/// Return a result with its assertion key, scope, rule and evidence for each active policy.
#[must_use]
pub fn simulate(graph: &Graph, scenario: &Value) -> Value {
    let mut results = Vec::new();
    for (id, claim) in &graph.assertions {
        if claim.proposal.is_some() {
            continue;
        }
        let Some(state) = outcome(graph, id, scenario) else { continue };
        results.push(json!({
            "id": id, "state": state, "scope": claim.triple,
            "rule": claim.rule, "evidence": claim.evidence,
        }));
    }
    Value::Array(results)
}
