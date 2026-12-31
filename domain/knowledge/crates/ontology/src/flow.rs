//! Bounded traversals over named entities. Each visit records its own state.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::ControlFlow::{self, Break, Continue};

use anyhow::{Context, Result, bail, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Evidence, check_name};

const LIMIT: i64 = (1 << 53) - 1;
const VISITS: usize = 256;

/// Integer slots in the exact range shared by JSON clients.
pub type State = BTreeMap<String, i64>;

/// A flow and the document excerpt supporting its sequence and choices.
#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Procedure {
    /// Reviewed wording establishing the transitions.
    pub source: Evidence,
    /// Named occurrences and possible paths.
    pub definition: Flow,
}

/// A named entry point and the local steps it can reach.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Flow {
    /// Scope, input units and assumptions.
    pub description: String,
    /// First step to visit.
    pub start: String,
    /// Initial values of every writable slot.
    #[schema(value_type = BTreeMap<String, i64>)]
    pub initial: State,
    /// Named examples defining the read-only input keys.
    #[schema(value_type = BTreeMap<String, BTreeMap<String, i64>>)]
    pub scenarios: BTreeMap<String, State>,
    /// Local step names and their transitions.
    pub steps: BTreeMap<String, Step>,
}

/// An entity in a named working graph.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as = FlowNodeTarget)]
pub struct Node {
    /// Name of the graph containing the entity.
    pub graph: String,
    /// Exact label in the graph's entity map.
    pub entity: String,
}

/// One visit to an entity in a flow.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// Entity visited by this step.
    pub node: Node,
    /// Simultaneous assignments reading the state on entry.
    #[serde(default)]
    pub set: BTreeMap<String, String>,
    /// Transition evaluated after assignments.
    pub exit: Exit,
}

/// The possible ways to leave a step.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Exit {
    /// Continue to the named step.
    Next(String),
    /// Choose a successor by comparing two integers.
    Branch {
        /// Comparison over the updated slots.
        test: String,
        /// Successor when the comparison holds.
        yes: String,
        /// Successor when the comparison fails.
        no: String,
    },
    /// Finish with a named outcome.
    End(String),
}

/// The result of a complete traversal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema, utoipa::ToSchema)]
#[schema(as = FlowTrace)]
pub struct Trace {
    /// Name supplied by the terminal exit.
    pub outcome: String,
    /// Visits in execution order, including the terminal step.
    pub frames: Vec<Frame>,
}

/// A single visit, including the entity and the decision made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema, utoipa::ToSchema)]
pub struct Frame {
    /// Entity visited by this step.
    pub node: Node,
    /// Local step name, which can recur in a loop.
    pub step: String,
    /// Snapshot after all assignments.
    #[schema(value_type = BTreeMap<String, i64>)]
    pub state: State,
    /// Comparison result for a branch.
    pub decision: Option<bool>,
    /// Successor, absent at the terminal step.
    pub next: Option<String>,
}

fn checked(value: i64) -> Result<i64> {
    ensure!((-LIMIT..=LIMIT).contains(&value), "integer outside exact range");
    Ok(value)
}

// Two 53-bit values always fit in a 128-bit product. Only assigned values
// need narrowing, so validation can check expressions on unvisited paths.
fn operand(text: &str, state: &State) -> Result<i128> {
    if let Some(&value) = state.get(text) {
        return Ok(i128::from(value));
    }
    let literal = text.parse().with_context(|| format!("unknown operand {text}"))?;
    Ok(i128::from(checked(literal)?))
}

fn assignment(text: &str, state: &State) -> Result<i128> {
    let mut parts = text.split_whitespace();
    let a = operand(parts.next().context("missing operand")?, state)?;
    let Some(op) = parts.next() else { return Ok(a) };
    let b = operand(parts.next().context("missing right operand")?, state)?;
    ensure!(parts.next().is_none(), "invalid assignment {text}");
    Ok(match op {
        "+" => a + b,
        "-" => a - b,
        "*" => a * b,
        "min" => a.min(b),
        "max" => a.max(b),
        _ => bail!("invalid arithmetic {text}"),
    })
}

fn comparison(text: &str, state: &State) -> Result<bool> {
    let parts: Vec<_> = text.split_whitespace().take(4).collect();
    let [left, op, right] = parts.as_slice() else { bail!("invalid comparison {text}") };
    let (a, b) = (operand(left, state)?, operand(right, state)?);
    Ok(match *op {
        "==" => a == b,
        "!=" => a != b,
        ">" => a > b,
        "<" => a < b,
        ">=" => a >= b,
        "<=" => a <= b,
        _ => bail!("invalid comparison {text}"),
    })
}

impl Step {
    fn validate(&self, slots: &State, initial: &State) -> Result<Vec<&str>> {
        check_name(&self.node.graph).context("invalid node graph name")?;
        check_name(&self.node.entity).context("invalid node entity name")?;
        self.updates(slots, initial)?;
        self.exit.targets(slots)
    }

    fn enter(&self, name: &str, state: &mut State, initial: &State) -> Result<Frame> {
        for (key, value) in self.updates(state, initial)? {
            let narrowed = i64::try_from(value).context("arithmetic overflow")?;
            state.insert(key.to_owned(), checked(narrowed)?);
        }
        Ok(Frame {
            node: self.node.clone(),
            step: name.to_owned(),
            state: state.clone(),
            decision: None,
            next: None,
        })
    }

    fn updates(&self, state: &State, initial: &State) -> Result<Vec<(&str, i128)>> {
        self.set
            .iter()
            .map(|(key, text)| {
                ensure!(initial.contains_key(key), "undeclared or read-only slot {key}");
                let value =
                    assignment(text, state).with_context(|| format!("assignment to {key}"))?;
                Ok((key.as_str(), value))
            })
            .collect()
    }
}

impl Exit {
    fn follow(&self, frame: &mut Frame) -> Result<ControlFlow<&str, &str>> {
        let next = match self {
            Self::End(outcome) => return Ok(Break(outcome)),
            Self::Next(to) => to,
            Self::Branch { test, yes, no } => {
                let pass = comparison(test, &frame.state)?;
                frame.decision = Some(pass);
                if pass { yes } else { no }
            }
        };
        frame.next = Some(next.clone());
        Ok(Continue(next))
    }

    fn targets(&self, slots: &State) -> Result<Vec<&str>> {
        match self {
            Self::Next(to) => Ok(vec![to]),
            Self::End(outcome) => {
                ensure!(!outcome.trim().is_empty(), "empty outcome");
                Ok(vec![])
            }
            Self::Branch { test, yes, no } => {
                ensure!(yes != no, "branch needs distinct exits");
                comparison(test, slots)?;
                Ok(vec![yes, no])
            }
        }
    }
}

type Links<'a> = BTreeMap<&'a str, Vec<&'a str>>;

fn reachable<'a>(links: &Links<'a>, mut todo: Vec<&'a str>) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    while let Some(id) = todo.pop() {
        if seen.insert(id)
            && let Some(next) = links.get(id)
        {
            todo.extend(next);
        }
    }
    seen
}

// A closed cycle can be reachable from the start. Walk backwards from all
// terminal steps to show that each step also has a route to an outcome.
fn routes(links: &Links<'_>, start: &str) -> Result<()> {
    let mut reverse = Links::new();
    let ends = links.iter().filter_map(|(&id, next)| next.is_empty().then_some(id)).collect();
    for (&id, targets) in links {
        for &to in targets {
            ensure!(links.contains_key(to), "missing step {to}");
            reverse.entry(to).or_default().push(id);
        }
    }
    ensure!(reachable(links, vec![start]).len() == links.len(), "unreachable step");
    ensure!(reachable(&reverse, ends).len() == links.len(), "step with no path to an end");
    Ok(())
}

impl Flow {
    fn examples(&self) -> Result<&State> {
        let expected = self.scenarios.values().next().context("missing scenario")?;
        for (name, inputs) in &self.scenarios {
            ensure!(!name.trim().is_empty(), "empty scenario name");
            ensure!(inputs.keys().eq(expected.keys()), "inconsistent inputs in scenario {name}");
            for &value in inputs.values() {
                checked(value).with_context(|| format!("scenario {name}"))?;
            }
        }
        Ok(expected)
    }

    fn slots(&self, inputs: &State) -> Result<State> {
        ensure!(inputs.len() + self.initial.len() <= 128, "too many slots");
        let mut state = State::new();
        for (name, &value) in self.initial.iter().chain(inputs) {
            ensure!(
                name.starts_with(|c: char| c.is_ascii_alphabetic())
                    && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
                "invalid slot {name}"
            );
            ensure!(state.insert(name.clone(), checked(value)?).is_none(), "duplicate slot {name}");
        }
        Ok(state)
    }

    /// Check names, examples, assignments and paths to a terminal outcome.
    /// The project resolves each node against its named graph.
    ///
    /// # Errors
    /// Returns an error for an invalid declaration, unreachable step or closed cycle.
    pub fn validate(&self) -> Result<()> {
        ensure!((1..=VISITS).contains(&self.steps.len()), "expected 1–{VISITS} steps");
        ensure!(self.steps.contains_key(&self.start), "missing entry step {}", self.start);
        let slots = self.slots(self.examples()?)?;
        let mut links = Links::new();
        for (id, step) in &self.steps {
            ensure!(!id.trim().is_empty(), "empty step name");
            let targets =
                step.validate(&slots, &self.initial).with_context(|| format!("step {id}"))?;
            links.insert(id, targets);
        }
        routes(&links, &self.start)
    }

    /// Traverse a flow after [validation](Self::validate).
    ///
    /// # Errors
    /// Rejects invalid inputs, transitions, out-of-range values and runs over 256 visits.
    pub fn run(&self, inputs: &State) -> Result<Trace> {
        ensure!(inputs.keys().eq(self.examples()?.keys()), "input keys must match the scenario");
        let mut state = self.slots(inputs)?;
        let mut id = self.start.as_str();
        let mut frames = Vec::new();
        for _ in 0..VISITS {
            let step = self.steps.get(id).with_context(|| format!("missing step {id}"))?;
            let mut frame = step.enter(id, &mut state, &self.initial)?;
            let exit = step.exit.follow(&mut frame)?;
            frames.push(frame);
            match exit {
                Continue(next) => id = next,
                Break(outcome) => return Ok(Trace { outcome: outcome.to_owned(), frames }),
            }
        }
        bail!("flow exceeded {VISITS} visits at {id}")
    }
}
