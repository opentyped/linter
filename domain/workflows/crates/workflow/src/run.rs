//! A run freezes its instructions. The position identifies a task occurrence, even in a repeated stage.
mod links;
use links::RunLinks;
#[cfg(test)]
mod tests;

use crate::{
    Catalog, Item, Progress, Update, Workflow,
    definition::NOT_BLANK,
    design,
    instruction::scope,
    refusals::Refusal,
    setup::{APPLY, APPROVAL, PROPOSAL, is_setup},
    stage,
};
use ::error::Error;
use anyhow::{Context as _, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// A durable checklist for one user request.
#[derive(Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = Checklist)]
pub struct Run {
    /// Repository-local run number.
    pub id: i64,
    /// Source workflow.
    pub name: String,
    /// User intent and scope.
    pub request: String,
    /// Full, review or plan.
    pub mode: String,
    /// Connections to other runs and the working document.
    #[serde(flatten, default)]
    pub links: RunLinks,
    /// Positions eligible for progress at the time of this response.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ready: Vec<usize>,
    /// Original spec before setup, to detect conflicting writes.
    #[schema(required)]
    pub(crate) baseline: Option<String>,
    /// Frozen assignments and their outcomes.
    pub items: Vec<Item>,
    /// Optional next workflow suggested by current project history.
    #[serde(skip)]
    pub next_workflow: Option<String>,
}

impl Run {
    pub(crate) fn start(
        catalog: &Catalog,
        name: &str,
        request: String,
        mode: String,
    ) -> Result<Self> {
        let flow = workflow(catalog, name, &request)?;
        let items = catalog.checklist(flow, &mode, None)?;
        ensure!(
            !items.is_empty(),
            Error::failed_precondition(format!("no assignments for {mode} mode"))
        );
        Ok(Self {
            id: 0,
            links: RunLinks::default(),
            baseline: None,
            ready: Vec::new(),
            name: name.into(),
            request,
            mode,
            items,
            next_workflow: None,
        })
    }

    /// First item without a final outcome.
    #[must_use]
    pub fn current(&self) -> Option<&Item> {
        self.links.superseded_by.is_none().then_some(())?;
        self.items.iter().find(|i| i.unfinished())
    }

    pub(crate) fn mark(
        &mut self,
        position: usize,
        update: Update<'_>,
        note: String,
        verify: impl FnOnce(&Self, &str) -> Result<()>,
    ) -> Result<()> {
        self.links.check(update)?;
        let current = self.at_position(position)?;
        let status = current.validate(update, &note)?;
        match update {
            Update::Approve => self.require_approval(position)?,
            Update::LocalMark(_) if self.awaiting_approval() && status == Progress::Done => (),
            _ => current.authorize(self.id, &self.name, status).map_err(Error::from)?,
        }
        if (is_setup(&self.name) || self.name == design::SCOPE) && status == Progress::Done {
            verify(self, &note)?;
        }
        self.items[position - 1].record(status.as_ref(), note);
        Ok(())
    }

    fn at_position(&self, position: usize) -> Result<&Item> {
        let current =
            self.current().with_context(|| Error::from(Refusal::RunComplete { run: self.id }))?;
        ensure!(
            stage::ready(&self.items, Some(current)).contains(&position),
            Error::from(Refusal::StalePosition {
                run: self.id,
                expected: current.position,
                position
            })
        );
        Ok(&self.items[position - 1])
    }

    /// Whether this position requires a user decision.
    #[must_use]
    pub fn awaiting_approval(&self) -> bool {
        self.current().is_some_and(|i| i.task.id == APPROVAL)
    }

    /// Check the position before prompting and again under the write lock.
    ///
    /// # Errors
    /// The assignment changed or does not require approval.
    pub fn require_approval(&self, position: usize) -> Result<()> {
        ensure!(
            self.current()
                .is_some_and(|item| item.task.id == APPROVAL && item.position == position),
            Error::failed_precondition("no pending approval at that position")
        );
        Ok(())
    }

    pub(crate) fn can_create_spec(&self) -> bool {
        self.links.superseded_by.is_none()
            && self.baseline.is_none()
            && self.mode == "full"
            && self.items.iter().any(|item| {
                item.operation.as_deref() == Some("apply")
                    && !matches!(item.status.as_str(), "done" | "skipped")
            })
    }

    pub(crate) fn approved(&self) -> Result<&str> {
        ensure!(
            is_setup(&self.name) && self.current().is_some_and(|i| i.task.id == APPLY),
            Error::failed_precondition("apply only at the setup change/specification task")
        );
        let done = |id: &str| self.items.iter().find(|i| i.task.id == id && i.status == "done");
        ensure!(done(APPROVAL).is_some(), Error::failed_precondition("approval required"));
        Ok(done(PROPOSAL)
            .context(Error::failed_precondition("missing spec proposal"))?
            .note
            .as_str())
    }

    /// Ordinary progress allowed at this position, before checking evidence and files.
    /// A human approval is a separate action.
    #[must_use]
    pub fn marks(&self) -> Vec<Progress> {
        let Some(item) = self.current() else { return Vec::new() };
        item.allowed(self.id, &self.name)
    }

    /// Keep evidence sealed in every read model until the primary design is fixed.
    pub(super) fn handoff(mut self) -> Self {
        self.ready = stage::ready(&self.items, self.current());
        let sealed = stage::sealed(&self.items);
        if sealed && self.links.superseded_by.is_none() {
            self.links.previous_run = None;
        }
        // Discovery uses the stored baseline for its evidence digest, never as a public spec.
        if self.name == design::DISCOVERY {
            self.baseline = None;
        }
        for &position in &self.ready {
            let item = &mut self.items[position - 1];
            if self.name == design::DISCOVERY && self.links.document_id.is_some() {
                item.task.goal.push_str(crate::discovery::instructions(&self.mode, &item.task.id));
            }
            if item.parallel {
                item.marks = item.allowed(self.id, &self.name);
            }
        }
        self.items.iter_mut().for_each(|item| item.restrict(sealed));
        self
    }

    /// Summarize progress and provide the complete instructions for every ready task.
    #[must_use]
    pub fn brief(&self) -> Value {
        let mut answer = json!(self.links);
        answer["run"] = self.id.into();
        answer["name"] = json!(self.name);
        answer["request"] = json!(self.request);
        answer["mode"] = json!(self.mode);
        answer["ready"] = json!(self.ready);
        answer["checklist"] = self.items.iter().map(Item::summary).collect();
        if let Some(item) = self.current() {
            self.pending(item, &mut answer);
        } else {
            completed(&mut answer, &self.links, self.next_workflow.as_deref());
        }
        answer
    }

    fn pending(&self, item: &Item, answer: &mut Value) {
        answer["current"] = json!(item);
        answer["action"] = item.action(&self.name).into();
        answer["scope"] = scope(&self.name, &self.mode).into();
        if self.ready.len() > 1 {
            answer["parallel"] = self
                .ready
                .iter()
                .skip(1)
                .map(|pos| {
                    let item = &self.items[*pos - 1];
                    json!({"item": item, "action":item.action(&self.name)})
                })
                .collect();
        }
        if self.awaiting_approval() {
            answer["next"] =
                format!("stopslop workflow approve {} {}", self.id, item.position).into();
            answer["marks"] = json!(self.marks());
        } else {
            answer["next"] = json!({"tool":"workflow_mark","run":self.id,"position":item.position,
            "statuses":self.marks(),"note":"record evidence, reason to skip, or missing input"});
        }
    }
}

fn completed(answer: &mut Value, links: &RunLinks, next: Option<&str>) {
    answer["current"] = Value::Null;
    let message = if links.superseded_by.is_some() {
        "Read only. Continue in the replacement run."
    } else if let Some(name) = next {
        let (action, request) = recommendation(name);
        answer["next"] = json!({"tool":"workflow_start", "name":name, "request":request});
        action
    } else {
        "Complete. Report outcomes, skipped work and remaining risks to the user."
    };
    answer["action"] = message.into();
}

fn recommendation(name: &str) -> (&'static str, &'static str) {
    match name {
        design::SCOPE => (
            "Complete. A scope review is due. Offer to compare the cost of each feature with the current business Goal.",
            "Review every package and feature against today's Goal. Ask the owner about possible cuts and update only approved guidance.",
        ),
        _ => (
            "Complete. A package review is due. Offer to inspect all domains against the Goal.",
            "Check every signature in every domain and package against the Goal. Annotate misplaced std and external operations, group by domain and concept, then recommend owners.",
        ),
    }
}

fn workflow<'a>(catalog: &'a Catalog, name: &str, request: &str) -> Result<&'a Workflow> {
    let flow = catalog
        .workflows
        .iter()
        .find(|w| w.id == name)
        .context(Error::not_found("unknown workflow, list workflows first"))?;
    ensure!(
        !request.trim().is_empty(),
        Error::invalid_argument("describe the request and scope").field("request", NOT_BLANK)
    );
    Ok(flow)
}
