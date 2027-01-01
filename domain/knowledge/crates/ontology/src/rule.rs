//! A rule tests observed inputs. It cannot run any action or change the graph.
use std::cmp::Ordering;

use anyhow::{Result, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::scenario::Scenario;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Outcome {
    Unknown,
    NotApplicable,
    Satisfied,
    Violation,
    Permitted,
    Prohibited,
    Due,
    Conflict,
    Blocked,
}

/// Supported scalar comparisons.
#[derive(
    Debug, Clone, PartialEq, Eq, Copy, Serialize, Deserialize, JsonSchema, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    /// Equal.
    Eq,
    /// Not equal.
    Ne,
    /// Strictly greater.
    Gt,
    /// Greater than or equal.
    Ge,
    /// Strictly less.
    Lt,
    /// Less than or equal.
    Le,
}

/// The outcome of an applicable rule. Effects never invoke external services.
#[derive(
    Debug, Clone, PartialEq, Eq, Copy, Serialize, Deserialize, JsonSchema, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    /// Check an observed value.
    Require,
    /// Permit the action in scope.
    Allow,
    /// Forbid the action in scope.
    Forbid,
    /// Propose a notification.
    Notify,
    /// Propose a state change.
    Set,
    /// Propose a record.
    Record,
}

/// A typed operator over a field and a literal with an optional unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Test {
    /// Dotted path into the observed inputs.
    pub field: String,
    /// Comparison to perform.
    pub op: Op,
    /// Literal as written, preserving decimal precision.
    pub value: String,
    /// Expected unit, or empty for a dimensionless value.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub unit: String,
}

/// A conditional effect. Any complete AND group can activate it. Exceptions veto it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// Required event flag, or empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub trigger: String,
    /// Disjunction of conjunctions. Empty means unconditional.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub any: Vec<Vec<Test>>,
    /// Any matching exception disables the rule.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unless: Vec<Test>,
    /// Outcome when all guards hold.
    pub effect: Effect,
    /// Field or action affected by the rule.
    pub target: String,
    /// Expected or assigned value.
    pub value: String,
    /// Action gated by the rule, or empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub before: String,
    /// Prior event that must have occurred, or empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub after: String,
}

// Keep the signed coefficient and scale. Never round a threshold through a float.
fn decimal(text: &str) -> Option<(i128, u32)> {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    // Strata accepts "+.5" as "+0.5" but treats ".5" and "-.5" as nonnumeric.
    if whole.trim_start_matches('-').is_empty()
        || fraction.len() > 18
        || !fraction.bytes().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let coefficient = format!("{whole}{fraction}").parse().ok()?;
    Some((coefficient, fraction.len() as u32))
}

impl Op {
    fn accepts_text(self) -> bool {
        matches!(self, Self::Eq | Self::Ne)
    }

    fn ordering(self, actual: &str, expected: &str) -> Option<Ordering> {
        let Some((right, q)) = decimal(expected) else {
            return self.accepts_text().then(|| actual.cmp(expected));
        };
        let (left, p) = decimal(actual)?;
        let left = left.checked_mul(10_i128.pow(q.saturating_sub(p)))?;
        let right = right.checked_mul(10_i128.pow(p.saturating_sub(q)))?;
        Some(left.cmp(&right))
    }

    fn compare(self, actual: &str, expected: &str) -> Option<bool> {
        let order = self.ordering(actual, expected)?;
        Some(match self {
            Self::Eq => order.is_eq(),
            Self::Ne => order.is_ne(),
            Self::Gt => order.is_gt(),
            Self::Ge => order.is_ge(),
            Self::Lt => order.is_lt(),
            Self::Le => order.is_le(),
        })
    }
}

impl Test {
    fn validate(&self) -> Result<()> {
        ensure!(!self.field.trim().is_empty() && !self.value.is_empty(), "empty comparison");
        ensure!(
            self.op.accepts_text() || decimal(&self.value).is_some(),
            "ordered comparisons need decimals"
        );
        Ok(())
    }

    fn matches(&self, scenario: &Scenario<'_>) -> Option<bool> {
        let actual = scenario.field(&self.field, &self.unit)?;
        self.op.compare(&actual, &self.value)
    }
}

// A known false settles AND, a known true settles OR. Otherwise a single
// unknown leaves the group undecided, regardless of iteration order.
pub(super) fn combine(values: impl IntoIterator<Item = Option<bool>>, all: bool) -> Option<bool> {
    let mut result = Some(all);
    for value in values {
        if value == Some(!all) {
            return value;
        }
        result = result.and(value);
    }
    result
}

impl Rule {
    /// Check the declared target, guard groups, exceptions and ordered literals.
    ///
    /// # Errors
    /// Rejects empty targets, groups or comparisons and nondecimal ordered thresholds.
    pub(super) fn validate(&self) -> Result<()> {
        ensure!(!self.target.trim().is_empty(), "empty target");
        ensure!(self.any.iter().all(|group| !group.is_empty()), "empty branch");
        for test in self.any.iter().flatten().chain(&self.unless) {
            test.validate()?;
        }
        Ok(())
    }

    fn guards(&self, scenario: &Scenario<'_>) -> Option<bool> {
        let passes = |test: &Test| test.matches(scenario);
        let alternatives = if self.any.is_empty() {
            Some(true)
        } else {
            combine(self.any.iter().map(|group| combine(group.iter().map(passes), true)), false)
        };
        let exception = combine(self.unless.iter().map(passes), false);
        combine([alternatives, exception.map(|v| !v)], true)
    }

    fn timing(&self, scenario: &Scenario<'_>) -> Option<bool> {
        combine(
            [
                scenario.event(&self.trigger),
                scenario.action_is(&self.before),
                scenario.event(&self.after),
            ],
            true,
        )
    }

    fn requirement(&self, scenario: &Scenario<'_>) -> Outcome {
        let observed = scenario.field(&self.target, "");
        match observed.and_then(|value| Op::Eq.compare(&value, &self.value)) {
            Some(true) => Outcome::Satisfied,
            Some(false) => Outcome::Violation,
            None => Outcome::Unknown,
        }
    }

    pub(super) fn evaluate(&self, scenario: &Scenario<'_>) -> Outcome {
        let applies = combine([self.guards(scenario), self.timing(scenario)], true);
        match (applies, self.effect) {
            (Some(false), _) => Outcome::NotApplicable,
            (None, _) => Outcome::Unknown,
            (Some(true), Effect::Allow) => Outcome::Permitted,
            (Some(true), Effect::Forbid) => Outcome::Prohibited,
            (Some(true), Effect::Set | Effect::Notify | Effect::Record) => Outcome::Due,
            (Some(true), Effect::Require) => self.requirement(scenario),
        }
    }
}
