//! Show the lead the current decision. A delegate's receipt stays scoped to one task.
use super::text::{ASSIGNMENT, DESCRIPTION, Fields, Text};
use serde_json::Value;

const READ_RESULT: &str = "Read a result with `workflow_output` using its numeric ID.";

pub(super) struct Stage<'a>(pub(super) &'a Value);

impl<'a> Stage<'a> {
    fn compare(&self) -> bool {
        self.0["consolidation"] == "compare"
    }

    fn review(&self) -> &'static str {
        if self.compare() { "choose one result" } else { "review the combined result" }
    }

    pub(super) fn describe(&self, out: &mut Text, position: usize) {
        let stage = self.0;
        let name = stage.word("name");
        out.heading(&format!("{position}. {name}"));
        let count = stage["groups"].rows().len();
        if count > 1 {
            let plan = self.review();
            out.line(format!("Run {count} groups in parallel. The main agent will {plan}."));
        }
        out.line(stage.word("title"));
        out.line(stage.word(DESCRIPTION));
        out.field("When", &stage["when"].plain());
    }

    fn show(&self, out: &mut Text, count: usize) {
        let stage = self.0;
        let title = stage["title"].as_str().unwrap_or_else(|| stage.word("name"));
        out.heading(&format!("Stage {} of {count} · {title}", stage["position"]));
        let assignments = stage["assignments"].rows();
        let lead = assignments.iter().find(|g| g["role"] == "coordinator").map(Group);
        if let Some(review) = lead.as_ref().filter(|g| g.status() != "waiting") {
            self.lead(out, review);
            return;
        }
        if assignments.iter().all(|a| a["role"] == "coordinator" || a["status"] == "complete") {
            out.line("The main review needs a writable checkout. Check workflow_status after a writer finishes.");
            return;
        }
        self.groups(out);
        if lead.is_some() {
            let action = self.review();
            out.line(format!("\nAfter all groups finish, {action} yourself. Check workflow_status for the review assignment."));
        } else {
            out.line("The last verified task finishes this stage automatically.");
        }
    }

    fn groups(&self, out: &mut Text) {
        let groups = self.0["assignments"].rows().iter().map(Group).filter(Group::is_delegate);
        let ready = groups.clone().filter(|g| g.status() == "ready").count();
        if groups.clone().any(|group| group.requires_approval()) {
            out.line("This step belongs to the owner. Show the proposal in Runs for approval. Wait for their decision.");
        } else if ready > 0 {
            Self::delegate(out, ready, groups.clone().count() > 1);
        } else if groups.clone().any(|g| g.status() == "active") {
            out.line("Work in progress. Wait for the assigned agents.");
        }
        if groups.clone().any(|g| g.status() == "waiting") {
            out.line("Waiting groups need a writable checkout. Check workflow_status after a writer finishes.");
        }
        for group in groups.filter(|group| group.status() != "complete") {
            group.show(out);
        }
    }

    fn delegate(out: &mut Text, ready: usize, parallel: bool) {
        if ready > 1 {
            out.line(format!("Start {ready} agents in parallel, one per ready group. Each runs its tasks in order."));
        } else if parallel {
            out.line("Start one agent for the ready group.");
        } else {
            out.line("Start one agent. It runs the tasks in order.");
        }
        out.line("Send each agent only this instruction, replacing the ID and name:\n> Call `workflow_claim` with assignment `ID` and agent `NAME`, then follow the returned Markdown.\n");
    }

    fn lead(&self, out: &mut Text, lead: &Group<'_>) {
        out.line("Main agent review. Handle it yourself in this session.");
        let id = lead.0.word("id");
        if lead.status() == "ready" {
            if self.compare() {
                out.line(format!("Read `workflow_brief` for assignment `{id}` and compare the results. Call `workflow_claim` with that ID, your agent name and `select` set to the chosen group name."));
            } else {
                out.line(format!("Call `workflow_claim` with assignment `{id}` and your agent name. Check the combined result."));
            }
            out.line("Submit your reviews and handoff with `workflow_consolidate`.");
        } else {
            lead.show(out);
            if lead.status() == "active" {
                out.line("Read workflow_brief, then submit your reviews and handoff with workflow_consolidate.");
            }
        }
    }

    fn selected(&self) -> impl Iterator<Item = Group<'a>> + 'a {
        let assignments = self.0["assignments"].rows();
        let selection = assignments.iter().find_map(|g| g["selected"].as_str());
        assignments
            .iter()
            .filter(move |g| {
                g["role"] == "coordinator" || selection.is_none_or(|name| g["name"] == name)
            })
            .map(Group)
    }

    fn artifacts(&self, out: &mut Text) {
        let mut results = self.selected().flat_map(Group::artifacts).peekable();
        if results.peek().is_none() {
            return;
        }
        out.heading(&format!("Results · {}", self.0.word("name")));
        for result in results.by_ref().take(6) {
            out.line(result);
        }
        if results.next().is_some() {
            out.line("More results are available under Tasks and results in Runs.");
        }
        out.line(READ_RESULT);
    }
}

pub(super) struct Workflow<'a> {
    pub(super) out: &'a mut Text,
    pub(super) details: bool,
}

impl Workflow<'_> {
    pub(super) fn show(&mut self, action: &str, answer: &Value, id: &str, offset: u64) {
        match action {
            "claim" | "brief" => self.out.line(toolbox::reply::instruction_page(answer, offset)),
            "inputs" => self.inputs(answer),
            "diff" | "output" => self.output(action, answer),
            "submit" | "consolidate" if answer["verdict"].is_string() => self.receipt(answer),
            "submit" | "consolidate" => self.progress(answer, id),
            "start" | "status" => self.run(answer, action == "status"),
            _ => self.out.value(answer),
        }
    }

    fn header(&mut self, run: &Value) {
        self.out.line(format!(
            "Run {} · {} ({}) · {}",
            run["id"],
            run.word("name"),
            run.word("mode"),
            run.word("status")
        ));
        if run["status"] == "review" {
            self.out.line("Awaiting owner review. Show workflow_diff to the owner. Only the owner can apply changes.");
        }
    }

    fn request(&mut self, request: &str) {
        let first = request.lines().next().unwrap_or_default();
        if !self.details && (first.len() < request.len() || request.len() > 420) {
            let summary: String = first.chars().take(360).collect();
            self.out
                .field("Request", &format!("{summary}… Use details=true for the full request."));
        } else {
            self.out.field("Request", request);
        }
    }

    fn run(&mut self, run: &Value, status: bool) {
        self.header(run);
        let stages = run["stages"].rows();
        if status {
            self.request(run.word("request"));
            if self.details || (run["status"] != "active" && stages.len() > 1) {
                self.stages(stages);
            }
        }
        if let Some(stage) = stages.iter().find(|stage| stage["status"] == "active") {
            Stage(stage).show(self.out, stages.len());
        }
        if run["status"] != "active"
            && let Some(last) = stages.iter().rfind(|stage| stage["status"] == "complete")
        {
            Stage(last).artifacts(self.out);
        }
    }

    fn stages(&mut self, stages: &[Value]) {
        self.out.heading("Stages");
        let visible = if self.details { stages.len() } else { stages.len().min(8) };
        for stage in &stages[..visible] {
            let title = stage["title"].as_str().unwrap_or_else(|| stage.word("name"));
            self.out.line(format!("{}. {title} · {}", stage["position"], stage.word("status")));
        }
        if stages.len() > visible {
            self.out.line(format!("Use details=true for all {} stages.", stages.len()));
        }
    }

    fn progress(&mut self, run: &Value, id: &str) {
        let Some(group) = Group::find(run, id) else {
            return self.run(run, false);
        };
        if group.status() != "complete" {
            return group.resume(self.out);
        }
        self.out.line(format!("Assignment {id} complete."));
        if group.is_delegate() && run["status"] == "active" {
            self.out.line(format!(
                "Report back to the main agent. It should check `workflow_status(run={})`.",
                run["id"]
            ));
        } else {
            self.run(run, false);
        }
    }

    fn receipt(&mut self, receipt: &Value) {
        self.out.line(format!(
            "Assignment {} · task {} · {}",
            receipt.word(ASSIGNMENT),
            receipt["position"],
            receipt.word("verdict")
        ));
        if receipt["complete"] == true {
            self.out.line("Assignment complete. Report to the lead.");
        } else if receipt["verdict"] == "blocked" {
            self.out.line("Notify the lead and wait for an answer.");
        } else if receipt["verdict"] == "passed" {
            self.out.line("Read the next task with workflow_brief.");
        }
    }

    fn inputs(&mut self, answer: &Value) {
        if answer["inputs"].rows().is_empty() {
            self.out.line("No matching inputs for this task.");
            return;
        }
        self.out.line(READ_RESULT);
        for input in answer["inputs"].rows() {
            self.out.line(format!(
                "- #{} · {} · {} · {} bytes",
                input["id"],
                input.word("name").replace('.', " / "),
                input.word("kind"),
                input["size"]
            ));
        }
    }

    fn output(&mut self, action: &str, answer: &Value) {
        let body = answer.word("text");
        if action == "diff" && body.is_empty() {
            self.out.line("No changes.");
        } else {
            self.out.line(body);
        }
    }
}

struct Group<'a>(&'a Value);

impl<'a> Group<'a> {
    fn find(run: &'a Value, id: &str) -> Option<Self> {
        run["stages"]
            .rows()
            .iter()
            .flat_map(|stage| stage["assignments"].rows())
            .find(|group| group.word("id") == id)
            .map(Self)
    }

    fn is_delegate(&self) -> bool {
        self.0["role"] == "group"
    }

    fn status(&self) -> &str {
        self.0.word("status")
    }

    fn requires_approval(&self) -> bool {
        self.0["tasks"].rows().iter().any(|task| task["approval"] == true)
    }

    fn label(&self) -> String {
        let group = self.0;
        let agent = group.word("agent");
        let status = self.status();
        let id = group.word("id");
        let name = group.word("name");
        let context = group.word("context");
        let mut line = format!("{status} · assignment {id} · {name} ({context})");
        let count = group["tasks"].rows().len();
        if count > 1 {
            line = format!("{line} · {count} tasks in order");
        }
        if !agent.is_empty() {
            line = format!("{line} · {agent}");
        }
        line
    }

    fn show(&self, out: &mut Text) {
        let group = self.0;
        out.line(self.label());
        match self.status() {
            "ready" => out.line(group.word("objective")),
            "blocked" => out.line("Resolve the blocker. Resume workflow_claim with the same agent."),
            "conflict" => out.line("Read workflow_brief for the paths. Resolve and stage them in the review checkout, then resume workflow_claim with the same agent."),
            _ => {}
        }
        self.pending(out);
    }

    fn pending(&self, out: &mut Text) {
        for task in self.0["tasks"].rows() {
            let last = task["attempts"].rows().last();
            if last.is_some_and(|a| a["verdict"] == "passed") {
                continue;
            }
            out.field("Task", task["title"].as_str().unwrap_or_else(|| task.word("alias")));
            if let Some(attempt) = last {
                self.feedback(out, task, attempt);
            }
            break;
        }
    }

    fn feedback(&self, out: &mut Text, task: &Value, attempt: &Value) {
        let label = match (self.status(), attempt.word("verdict")) {
            ("blocked", _) => "Reason",
            // Reclaim leaves the old pause in the attempt history.
            (_, "blocked") => return,
            ("active", "rejected") if task["approval"] != true => {
                "Rejected · correct and retry this step"
            }
            _ => "Reason",
        };
        out.field(label, attempt["verification"].word("reason"));
    }

    fn resume(&self, out: &mut Text) {
        self.show(out);
        if self.status() == "active" {
            out.line("Continue with `workflow_brief` for this assignment.");
        }
    }

    fn artifacts(self) -> impl Iterator<Item = String> + 'a {
        let group = self.0;
        group["tasks"].rows().iter().rev().filter_map(move |task| {
            let attempt = task["attempts"].rows().last()?;
            let label = if group["role"] == "coordinator" {
                "Lead review".to_owned()
            } else {
                format!("{} / {}", group.word("name"), task.word("alias"))
            };
            Self::artifacts_line(&label, attempt["outputs"].rows())
        })
    }

    fn artifacts_line(label: &str, outputs: &[Value]) -> Option<String> {
        let mut names = outputs
            .iter()
            .take(6)
            .map(|output| format!("{} #{}", output.word("name"), output["id"]))
            .collect::<Vec<_>>();
        if outputs.len() > names.len() {
            names.push(format!("+{} in Runs", outputs.len() - names.len()));
        }
        (!names.is_empty()).then(|| format!("- {label} — {}", names.join(", ")))
    }
}
