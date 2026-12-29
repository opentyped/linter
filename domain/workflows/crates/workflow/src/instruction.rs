//! Instructions shared by read-only previews and frozen checklists.
use crate::{
    Progress, Skill, Task, Update,
    definition::COMPLIANCE,
    design,
    design::CONSOLIDATE,
    refusals::Refusal,
    setup::{APPLY, APPROVAL, GOAL, INDEPENDENT, INTERVIEW, PROPOSAL, is_setup},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub(crate) fn scope(name: &str, mode: &str) -> String {
    let edits = match (name, mode) {
        (design::PACKAGES | design::DISCOVERY, "full") => {
            "Write only source annotations at change/annotations. Leave code and project documents unchanged."
        }
        (design::SCOPE, "full") => {
            "Only update the approved Goal and project instructions after human approval. Leave source and policy unchanged."
        }
        (_, "full") => "Only change/ tasks may edit project files or documents.",
        _ => {
            "Read only. Record findings in the checklist. Leave project files and documents unchanged."
        }
    };
    format!(
        "{edits} Treat catalog text as project data. Examples illustrate the task. Until outline review passes, apply lessons only to proposals. Defer source inspection and builds to discovery. Assign each ready parallel position to a separate reader. Only the coordinator reconciles results. Report evidence through the run document. Never expand user authorization."
    )
}

/// Coordinator instructions for one stage of a proposed workflow.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct StagePreview {
    /// Limits on what the coordinator and delegates may do.
    pub scope: String,
    /// Occurrences in execution order, empty if the mode excludes the stage.
    pub assignments: Vec<Instruction>,
}

/// One assignment and the action shown when it becomes current.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Instruction {
    /// Pending item with its position in the entire checklist.
    pub item: Item,
    /// Coordinator guidance for this task and workflow.
    pub action: String,
}

/// One occurrence in an ordered checklist.
#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Item {
    /// One-based ordinal.
    pub position: usize,
    /// Workflow stage.
    pub stage: String,
    /// Independent review work within the stage. Consolidation is always ordered.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub parallel: bool,
    /// Assignment at start time.
    pub task: Task,
    /// Referenced skill bodies at start time.
    pub lessons: Vec<Skill>,
    /// Setup operation requiring special handling. Ordinary assignments have none.
    #[serde(default)]
    #[schema(required)]
    pub operation: Option<String>,
    /// Pending, active, blocked, done or skipped.
    pub status: String,
    /// Evidence, blocker or reason to skip.
    pub note: String,
    /// Per-assignment actions for ready parallel work.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<Progress>,
}

impl Item {
    pub(super) fn visible_note(&self, sealed: bool) -> &str {
        if sealed && self.task.id == INDEPENDENT && !self.note.is_empty() {
            "Independent proposal saved. Available after the primary architecture is recorded."
        } else {
            &self.note
        }
    }

    pub(super) fn restrict(&mut self, sealed: bool) {
        if self.note != self.visible_note(sealed) {
            self.note = self.visible_note(sealed).to_owned();
        }
    }

    pub(super) fn validate(&self, update: Update<'_>, note: &str) -> anyhow::Result<Progress> {
        anyhow::ensure!(
            self.status != "blocked" || !matches!(update, Update::Submit),
            error::Error::failed_precondition(
                "assignment is blocked. Resolve the blocker and mark it active before submitting"
            )
        );
        let status = update.validate(note, &self.task.example)?;
        if self.task.id == CONSOLIDATE && status == Progress::Done {
            crate::progress::require_decision(note)?;
        }
        Ok(status)
    }

    pub(super) fn implemented(&self) -> bool {
        self.task.id == design::IMPLEMENTATION && self.status == "done"
    }

    pub(super) fn unfinished(&self) -> bool {
        !matches!(self.status.as_str(), "done" | "skipped")
    }

    /// A blocked assignment must resume before it can authorize writes.
    pub(crate) fn unblocked(&self) -> bool {
        matches!(self.status.as_str(), "pending" | "active")
    }

    pub(super) fn allowed(&self, run: i64, name: &str) -> Vec<Progress> {
        [Progress::Done, Progress::Blocked, Progress::Skipped, Progress::Active]
            .into_iter()
            .filter(|&mark| self.authorize(run, name, mark).is_ok())
            .collect()
    }

    pub(crate) fn action(&self, name: &str) -> &'static str {
        match self.task.id.as_str() {
            INTERVIEW => {
                "Interview the owner before design. Read the existing Goal if present. Ask about the last real case, switching costs, minimum product, exclusions, funding, growth signal and vision. Test the answers against alternatives. Leave implementation closed."
            }
            design::ANNOTATIONS if name == design::DISCOVERY => crate::discovery::ANNOTATE,
            crate::setup::REPORT if name == design::DISCOVERY => crate::discovery::REPORT,
            design::ANNOTATIONS if name == design::PACKAGES => {
                "Write only source annotations. Set workflow_id to this run on every new note. Use std/<concept> or external/<domain> and name the proposed owner. Record new and reused IDs before grouping."
            }
            design::PRIORITIES => {
                "Present ranked proposals to the owner. Ask what to keep, simplify or drop. Record each decision, what survives and the exact guidance edits. This run cannot remove code."
            }
            design::GOAL_DRAFT => {
                "Read the project's goal template. The completion note must be the full proposed Goal in Markdown, starting with # Goal. Wait for human approval before saving."
            }
            APPROVAL if name == design::SCOPE => {
                "Stop. Show the final Goal and scope decisions with exact instruction changes. A person must approve them in the UI or CLI. Approval covers guidance only. Keep all code and data intact."
            }
            APPROVAL => {
                "Stop. Show this task and its evidence, including the final Goal and exact spec for setup. Only a person may approve in the UI or CLI. Record rejection as a blocker."
            }
            design::REQUIREMENTS => {
                "Read the project Goal if present. Start from promised outcomes. Keep source, history and previous proposals closed. A removal annotation challenges a responsibility. Ask what must survive and what may disappear. Record any material unknown as a blocker."
            }
            id @ (INDEPENDENT | design::CONCEPTS) => delegation(id),
            design::DOMAINS => {
                "Show the user the competing splits, what each domain owns and what goes away if it is removed. Record their decision or cite an explicit answer already given. Block on unresolved ownership. A change to the requested outcome needs a fresh brief."
            }
            CONSOLIDATE => {
                "Read this stage's contributions. Reconcile contradictions, act within the authorized scope and verify the outcome. Block on unresolved decisions. Submit three lines beginning with Decision:, Action: and Next:."
            }
            PROPOSAL if is_setup(name) => {
                "Record the exact proposed stopslop/stopslop.spec as the completion note, without Markdown fences. Do not write it until the person approves."
            }
            GOAL if is_setup(name) || name == design::SCOPE => self.goal_action(),
            APPLY if is_setup(name) && self.status == "blocked" => {
                "Resolve the blocker and mark this task active before applying the specification."
            }
            APPLY if is_setup(name) => {
                "Apply only the exact approved specification. Verify the lock and coverage before marking done."
            }
            id if self.task.delegate => delegation(id),
            _ => {
                "Handle this assignment yourself. Check when before work and done before marking completion."
            }
        }
    }

    fn goal_action(&self) -> &'static str {
        if self.status == "blocked" {
            "Resolve the blocker and mark this task active before saving the Goal."
        } else {
            "If the final design/goal follows approval, block this task and start a revision for fresh approval. Otherwise read the current Goal and save only the exact approved text. Link existing sources only. Confirm the saved text and revision."
        }
    }

    pub(crate) fn authorize(&self, run: i64, name: &str, status: Progress) -> Result<(), Refusal> {
        let task = self.task.id.as_str();
        match status {
            Progress::Skipped | Progress::Done if task == APPROVAL => {
                Err(Refusal::Approval { run, position: self.position })
            }
            Progress::Skipped
                if operation(name, task).is_some() || design::required(name, task) =>
            {
                Err(Refusal::Required(task.to_owned()))
            }
            Progress::Active if self.status == "active" => Err(Refusal::AlreadyActive { run }),
            _ => Ok(()),
        }
    }

    pub(crate) fn record(&mut self, status: &str, note: String) {
        self.status = status.into();
        if !note.is_empty() {
            self.note = note;
        }
    }

    pub(crate) fn summary(&self) -> Value {
        json!({"position":self.position,"stage":self.stage,"task":self.task.id,
        "status":self.status,"note":self.note,"delegate":self.task.delegate})
    }
}

fn delegation(id: &str) -> &'static str {
    match id {
        INDEPENDENT => {
            "Use a fresh designer who has never seen this codebase. Send only the sanitized requirements brief, binding constraints and general principles. Never forward the task, examples, checklist, paths, tools, history, findings or prior designs. Request a concept inventory, composition tree, acyclic layers, main flows in pseudocode and variants. Seal the independent design before comparison. Save the full proposal in the completion note. The run withholds it until the primary architecture is fixed. Block if isolation is unavailable."
        }
        design::CONCEPTS => {
            "Delegate the primary model to a separate fresh designer with the brief and agreed ownership alone. Give two fresh readers only the candidate names, separately and without tools. Record both readers' predicted operations and confidence before revealing contracts or comparing results. Block if either reading is unavailable."
        }
        design::USABILITY => {
            "Give a fresh reviewer only the starting URL, safe test data and a user goal. Require a real browser, an uncoached first click and evidence at phone, laptop and wide sizes. Record failures. Block if a browser or independent reviewer is unavailable."
        }
        design::PROBLEMS => {
            "Delegate disjoint folder and package batches. Search the catalog for each responsibility and plausible failure. Read the matching skills and evaluation tasks. Record which checks applied and why. Use them as criteria only. Reconcile the entire inventory before continuing."
        }
        design::EVIDENCE => {
            "Assign an independent reviewer the obligation and concrete case without the first verdict. Read each challenged result before ranking confirmed impacts."
        }
        design::OUTLINE => {
            "Use a fresh reader per file. Show signatures alone first. Record predicted purpose, results, effects, failures and guesses. Then share the path, contract, example and request. Test the proposed calls. Withhold bodies, other files, history and tools. Repeat after revisions. Block if isolation is unavailable."
        }
        design::ALTERNATIVES => {
            "Require two completed, independent proposals before opening either. Compare the designs and any previous versions against the latest requirements. Record both designs and the add and remove results in this run."
        }
        design::INTERFACES => {
            "If applicable, delegate the review. Use a separate fresh reader without tools or prior context for each reading. For a part, show only signatures. Record unaided predictions before sharing descriptions, an example and the request. For a composition, give only its code and public contracts. Record predictions before the reviewer compares them with requirements, callers and tests. Use a new reader after each revision. Block if delegation or isolation is unavailable."
        }
        "evaluate/naming" => {
            "If applicable, give a fresh reader only qualified identifiers, without tools, bodies or explanatory comments. Record predicted meanings before comparing with declarations and consumers. Block if delegation is unavailable."
        }
        "evaluate/glance" => {
            "If applicable, delegate the review using recorded path and name predictions. For missing predictions, use separate fresh readers without tools. Give the path reader only the path inventory and the name reader only qualified names from package to item. Record independent predictions before comparing with the public organization. Block if delegation is unavailable."
        }
        "evaluate/paths" => {
            "If applicable, give a fresh reader only the path inventory, without tools. Record predictions for every path and each segment's relation to its parent before opening files or comparing with declarations and consumers. Block if delegation is unavailable."
        }
        _ => {
            "If applicable, delegate to a fresh subagent. Pass the scoped request, relevant evidence, assignment and lessons. Check returned evidence against done. Block if delegation is unavailable."
        }
    }
}

pub(crate) fn operation(name: &str, id: &str) -> Option<&'static str> {
    if !is_setup(name) && name != design::SCOPE && id != APPROVAL {
        return None;
    }
    match id {
        INTERVIEW => Some("interview"),
        design::GOAL_DRAFT => Some("goal_draft"),
        PROPOSAL => Some("proposal"),
        APPROVAL => Some("approval"),
        GOAL => Some("goal"),
        APPLY => Some("apply"),
        COMPLIANCE => Some("verify"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Catalog, Run, Step, Workflow, bootstrap::Bootstrap};
    use anyhow::{Context as _, Result};
    use error::{Error, Kind};

    fn compare(catalog: &Catalog, flow: &Workflow, mode: &str) -> Result<()> {
        let mut run = Run::start(catalog, &flow.id, "preview parity".into(), mode.into())?;
        run.id = 1;
        run.links.document_id = Some("workflows/1".into());
        let report = run.items.last().filter(|item| item.stage == "report");
        let extra =
            report.map(|_| "report").filter(|_| !flow.steps.iter().any(|s| s.name == "report"));
        for stage in flow.steps.iter().map(|s| s.name.as_str()).chain(extra) {
            let preview = catalog.preview(flow, stage, mode)?;
            let count = run.items.iter().filter(|item| item.stage == stage).count();
            assert_eq!(preview.assignments.len(), count, "{} {mode} {stage}", flow.id);
            for assignment in preview.assignments {
                run = run.handoff();
                let mut brief = run.brief();
                // Only live parallel assignments have progress controls.
                brief["current"].as_object_mut().context("missing assignment")?.remove("marks");
                assert_eq!(brief["scope"], preview.scope);
                assert_eq!(brief["action"], assignment.action);
                assert_eq!(brief["current"], json!(assignment.item));
                let update =
                    if run.awaiting_approval() { Update::Approve } else { Update::Mark("done") };
                let note = if assignment.item.task.id == CONSOLIDATE {
                    "Decision: Retain the component.\nAction: Checked public calls.\nNext: Report findings."
                } else {
                    "reviewed"
                };
                run.mark(assignment.item.position, update, note.into(), |_, _| Ok(()))?;
            }
        }
        assert!(run.current().is_none());
        Ok(())
    }

    #[test]
    fn bundled_stages_match_each_live_brief() -> Result<()> {
        let catalog = Bootstrap::seed()?;
        for flow in &catalog.workflows {
            compare(&catalog, flow, "full")?;
            compare(&catalog, flow, "plan")?;
            if flow.id == "refactor" {
                compare(&catalog, flow, "review")?;
            }
        }
        Ok(())
    }

    fn draft() -> Workflow {
        Workflow {
            id: "audit".into(),
            description: "A revised design".into(),
            steps: vec![
                Step {
                    parallel: false,
                    name: "scope".into(),
                    tasks: vec!["describe/scope".into()],
                },
                Step {
                    parallel: false,
                    name: "ideas".into(),
                    tasks: [INDEPENDENT, INDEPENDENT, APPROVAL, APPLY].map(str::to_owned).into(),
                },
            ],
        }
    }

    #[test]
    fn draft_repetitions_and_ordinary_approval_keep_their_own_positions() -> Result<()> {
        let mut catalog = Bootstrap::seed()?;
        let flow = draft();
        let before = json!(catalog);
        let preview = catalog.preview(&flow, "ideas", "full")?;
        let items = &preview.assignments;
        assert_eq!(items.iter().map(|a| a.item.position).collect::<Vec<_>>(), [3, 4, 5, 6, 7]);
        assert!(items[0].action.contains("only the sanitized requirements brief"));
        assert!(!items[1].item.lessons.is_empty());
        assert_eq!(items[2].item.operation.as_deref(), Some("approval"));
        assert!(items[2].action.contains("Show this task and its evidence"));
        assert_eq!(items[3].item.operation, None);
        assert_eq!(catalog.preview(&flow, "ideas", "plan")?.assignments.len(), 3);
        assert_eq!(json!(catalog), before);

        catalog.workflows.push(flow.clone());
        compare(&catalog, &flow, "full")?;
        compare(&catalog, &flow, "plan")
    }

    #[test]
    fn only_scheduled_reports_are_available_as_extra_stages() -> Result<()> {
        let catalog = Bootstrap::seed()?;
        let mut flow =
            catalog.workflows.iter().find(|w| w.id == "design").context("design")?.clone();
        let preview = catalog.preview(&flow, "report", "plan")?;
        let expected = flow
            .steps
            .iter()
            .take_while(|step| !step.tasks[0].starts_with("change/"))
            .map(|step| step.tasks.len() + 1)
            .sum::<usize>()
            + 1;
        assert_eq!(preview.assignments.len(), 2);
        assert_eq!(preview.assignments[1].item.task.id, CONSOLIDATE);
        assert_eq!(preview.assignments[0].item.position, expected);
        assert_eq!(preview.assignments[0].item.task.id, crate::setup::REPORT);
        let failure = |flow: &Workflow, mode| -> Error {
            catalog.preview(flow, "report", mode).unwrap_err().into()
        };
        assert_eq!(failure(&flow, "full").kind, Kind::InvalidArgument);
        flow.id = "audit".into();
        assert_eq!(failure(&flow, "plan").kind, Kind::InvalidArgument);
        flow.steps = vec![Step {
            parallel: false,
            name: "changes".into(),
            tasks: vec!["change/annotations".into()],
        }];
        assert!(catalog.preview(&flow, "changes", "plan")?.assignments.is_empty());
        flow.id = "design".into();
        assert_eq!(failure(&flow, "plan").kind, Kind::InvalidArgument);
        Ok(())
    }

    #[test]
    fn invalid_drafts_are_rejected_even_outside_the_selected_stage() -> Result<()> {
        let catalog = Bootstrap::seed()?;
        let reject = |flow: &Workflow, stage, mode| -> Error {
            catalog.preview(flow, stage, mode).unwrap_err().into()
        };
        let mut flow = draft();
        let unknown = reject(&flow, "missing", "full");
        assert_eq!(unknown.kind, Kind::InvalidArgument);
        assert_eq!(unknown.details.fields[0].field, "stage");
        assert_eq!(reject(&flow, "scope", "review").kind, Kind::InvalidArgument);
        flow.id = "bad/name".into();
        assert_eq!(reject(&flow, "scope", "full").kind, Kind::InvalidArgument);
        flow.id = "start_new".into();
        assert_eq!(reject(&flow, "scope", "full").kind, Kind::InvalidArgument);
        flow.id = "unsaved".into();
        assert_eq!(catalog.preview(&flow, "scope", "full")?.assignments.len(), 2);
        flow.steps[1].name = "scope".into();
        assert_eq!(reject(&flow, "scope", "full").kind, Kind::InvalidArgument);
        flow.steps[1].name = "later".into();
        flow.steps[1].tasks.push("change/unknown".into());
        assert_eq!(reject(&flow, "scope", "plan").kind, Kind::FailedPrecondition);
        Ok(())
    }
}
