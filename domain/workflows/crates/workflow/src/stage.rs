//! Only explicitly independent tasks may finish out of order. Every stage ends with a decision.
use crate::{
    Item, Task, Workflow,
    design::{self, CONSOLIDATE},
    instruction::operation,
};
use anyhow::{Result, ensure};
use error::Error;

pub(super) fn validate(flow: &Workflow, tasks: &[Task]) -> Result<()> {
    for step in &flow.steps {
        for id in &step.tasks {
            if step.parallel {
                require_independent(&flow.id, id, tasks)?;
            }
        }
    }
    Ok(())
}

fn require_independent(flow: &str, id: &str, tasks: &[Task]) -> Result<()> {
    let delegated = tasks.iter().any(|task| task.id == id && task.delegate);
    ensure!(
        delegated && operation(flow, id).is_none() && !design::sequential(id),
        Error::invalid_argument(format!(
            "{id} needs an ordered stage. Only independent, delegated, read-only work can run in parallel."
        )).at("steps.parallel")
    );
    Ok(())
}

pub(super) fn sealed(items: &[Item]) -> bool {
    // Older runs could skip architecture. Release their evidence only once every item is final.
    items.iter().any(|item| item.task.id == design::ARCHITECTURE && item.status != "done")
        && items.iter().any(Item::unfinished)
}

/// Use the frozen stage, even when the catalog has since changed.
pub(super) fn ready(items: &[Item], current: Option<&Item>) -> Vec<usize> {
    let Some(first) = current else { return Vec::new() };
    if !first.parallel {
        return vec![first.position];
    }
    items[first.position - 1..]
        .iter()
        .take_while(|item| item.stage == first.stage && item.parallel)
        .filter(|item| item.unfinished())
        .map(|item| item.position)
        .collect()
}

// Both the last assignment and its synthesis must use reviewed sources.
pub(super) fn finishing(current: Option<&Item>, count: usize) -> bool {
    current.is_none_or(|item| {
        item.position == count && item.task.id == CONSOLIDATE && item.status == "pending"
    })
}
