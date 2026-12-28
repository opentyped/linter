//! A run freezes its instructions. The position identifies a task occurrence, even in a repeated stage.
use crate::{
    Catalog, Item, Progress, Update, Workflow,
    definition::NOT_BLANK,
    instruction::{operation, scope},
    refusals::Refusal,
    setup::{APPLY, APPROVAL, PROPOSAL, is_setup},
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
            baseline: None,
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
        self.items.iter().find(|i| !matches!(i.status.as_str(), "done" | "skipped"))
    }

    pub(crate) fn mark(
        &mut self,
        position: usize,
        update: Update<'_>,
        note: String,
        verify: impl FnOnce(&Self, &str) -> Result<()>,
    ) -> Result<()> {
        let current = self.at_position(position)?;
        let status = update.validate(&note, &current.task.example)?;
        match update {
            Update::Approve => self.require_approval(position)?,
            Update::LocalMark(_) if self.awaiting_approval() && status == Progress::Done => (),
            _ => current.authorize(self.id, &self.name, status).map_err(Error::from)?,
        }
        if is_setup(&self.name) && status == Progress::Done {
            verify(self, &note)?;
        }
        self.items[position - 1].record(status.as_ref(), note);
        Ok(())
    }

    fn at_position(&self, position: usize) -> Result<&Item> {
        let current =
            self.current().with_context(|| Error::from(Refusal::RunComplete { run: self.id }))?;
        ensure!(
            position == current.position,
            Error::from(Refusal::StalePosition {
                run: self.id,
                expected: current.position,
                position
            })
        );
        Ok(current)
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
        self.baseline.is_none()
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
        [Progress::Done, Progress::Blocked, Progress::Skipped, Progress::Active]
            .into_iter()
            .filter(|&mark| item.authorize(self.id, &self.name, mark).is_ok())
            .collect()
    }

    /// Restore labels absent from older snapshots using only the frozen run.
    pub(crate) fn restore_operations(&mut self) {
        for item in &mut self.items {
            item.operation = operation(&self.name, &item.task.id).map(str::to_owned);
        }
    }

    /// Compact handoff for the coordinator, including all prior evidence and only the current lessons.
    #[must_use]
    pub fn brief(&self) -> Value {
        let current = self.current();
        let action = self.action();
        let checklist = self.items.iter().map(Item::summary).collect::<Vec<_>>();
        let mut answer = json!({"run":self.id,"name":self.name,"request":self.request,"mode":self.mode,"action":action,"current":current,"checklist":checklist});
        if let Some(i) = current {
            if self.awaiting_approval() {
                answer["next"] =
                    json!(format!("stopslop workflow approve {} {}", self.id, i.position));
                answer["marks"] = json!(self.marks());
            } else {
                answer["next"] = json!({"tool":"workflow_mark","run":self.id,"position":i.position,
                    "statuses":self.marks(),"note":"record evidence, reason to skip, or missing input"});
            }
            answer["scope"] = json!(scope(&self.mode));
        } else if let Some(name) = &self.next_workflow {
            answer["next"] = json!({
                "tool": "workflow_start", "name": name,
                "request": "Review recently changed modules for reusable operations. Record package candidates as annotations."
            });
        }
        answer
    }

    fn action(&self) -> &'static str {
        match self.current() {
            None if self.next_workflow.is_some() => {
                "Complete. A package review is due. Use the suggested workflow to review recent changes within the authorized scope."
            }
            None => "Complete. Report outcomes, skipped work and remaining risks to the user.",
            Some(item) => item.action(&self.name),
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::setup::INDEPENDENT;
    use ::error::Kind;
    use anyhow::bail;

    #[test]
    fn fresh_readers_get_task_specific_inputs_before_comparison() -> Result<()> {
        let catalog = crate::bootstrap::Bootstrap::seed()?;
        for (id, inputs, result) in [
            (INDEPENDENT, "only the sanitized requirements brief", "independent design before"),
            ("design/concepts", "two fresh readers only the candidate names", "confidence before"),
            ("evaluate/naming", "only qualified identifiers", "predicted meanings before"),
            (
                "evaluate/glance",
                "only the path inventory and the name reader only qualified names",
                "independent predictions before",
            ),
            ("evaluate/paths", "only the path inventory", "before opening files"),
        ] {
            let mut run = Run::start(&catalog, "refactor", "review".into(), "full".into())?;
            run.items.retain(|item| item.task.id == id);
            let brief = run.brief();
            let action = brief["action"].as_str().context("missing action")?;
            assert!(action.contains(inputs) && action.contains(result), "{id}: {action}");
            assert!(!action.contains("relevant evidence"), "{id}: {action}");
        }
        Ok(())
    }

    #[test]
    fn interface_review_keeps_reader_inputs_separate_from_review_evidence() -> Result<()> {
        let catalog = crate::bootstrap::Bootstrap::seed()?;
        let mut run = Run::start(&catalog, "refactor", "interfaces".into(), "review".into())?;
        run.items.retain(|item| item.task.id == "evaluate/interfaces");
        let action = run.action();
        assert!(action.contains("separate fresh reader without tools or prior context"));
        assert!(
            action.contains("only the public surface, descriptions, example and realistic request")
        );
        assert!(action.contains("only its code and public contracts"));
        assert!(action.contains("Record predictions before the reviewer compares"));
        assert!(!action.contains("relevant evidence"));
        Ok(())
    }

    #[test]
    fn rejected_updates_leave_the_assignment_untouched() -> Result<()> {
        let catalog = crate::bootstrap::Bootstrap::seed()?;
        let mut run = Run::start(&catalog, "start_new", "setup".into(), "full".into())?;
        let before = json!(&run);
        for (position, status, note, kind) in [
            (2, "done", "stale", Kind::Aborted),
            (1, "done", " ", Kind::InvalidArgument),
            (1, "skipped", "skip", Kind::FailedPrecondition),
            (1, "unknown", "", Kind::InvalidArgument),
        ] {
            let error = run
                .mark(position, Update::Mark(status), note.into(), |_, _| {
                    bail!("unexpected setup verification")
                })
                .unwrap_err();
            let error = Error::from(error);
            assert_eq!(error.kind, kind);
            if position == 2 {
                assert_eq!(error.reason.as_deref(), Some("stale_position"));
                assert_eq!(error.details.metadata.get("expected").map(String::as_str), Some("1"));
            }
            if kind == Kind::InvalidArgument {
                let field = error.details.fields.first().context("missing invalid field")?;
                assert_eq!(field.field, if status == "done" { "note" } else { "status" });
            }
            assert_eq!(json!(&run), before);
        }
        Ok(())
    }

    #[test]
    fn approval_requires_a_person() -> Result<()> {
        let catalog = crate::bootstrap::Bootstrap::seed()?;
        let mut run = Run::start(&catalog, "start_new", "setup".into(), "full".into())?;
        for item in &mut run.items {
            if item.task.id == APPROVAL {
                break;
            }
            item.status = "done".into();
        }
        let position = run.current().context("expected approval")?.position;
        let error =
            run.mark(position, Update::Mark("done"), "yes".into(), |_, _| Ok(())).unwrap_err();
        let error = Error::from(error);
        assert_eq!(error.kind, Kind::PermissionDenied);
        assert!(matches!(error.find::<Refusal>(), Some(Refusal::Approval { .. })));
        assert!(run.awaiting_approval());
        Ok(())
    }
}
