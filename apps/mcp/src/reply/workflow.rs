//! Show the lead the current decision. A delegate's receipt stays scoped to one task.
use super::text::{ASSIGNMENT, Fields, Text};
use serde_json::Value;

pub(super) struct Stage<'a>(pub(super) &'a Value);

impl Stage<'_> {
    fn compare(&self) -> bool {
        self.0["consolidation"] == "compare"
    }

    pub(super) fn review(&self) -> &'static str {
        if self.compare() { "choose one result" } else { "review the combined result" }
    }
}

pub(super) struct Workflow<'a> {
    pub(super) out: &'a mut Text,
}

impl Workflow<'_> {
    pub(super) fn show(&mut self, action: &str, answer: &Value, id: &str, offset: u64) {
        match action {
            "claim" | "brief" => self.out.line(toolbox::reply::instruction_page(answer, offset)),
            "inputs" => Results(self.out).inputs(answer),
            "diff" | "output" => Results(self.out).output(action, answer),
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
        if first.len() < request.len() || request.len() > 420 {
            let summary: String = first.chars().take(360).collect();
            self.out.field("Request", &format!("{summary}… Full request in Runs."));
        } else {
            self.out.field("Request", request);
        }
    }

    fn run(&mut self, run: &Value, status: bool) {
        self.header(run);
        if status {
            self.request(run.word("request"));
        }
        let stages = run["stages"].rows();
        if let Some(stage) = stages.iter().find(|stage| stage["status"] == "active") {
            self.stage(stage, stages.len());
        }
        if run["status"] != "active"
            && let Some(last) = stages.iter().rfind(|stage| stage["status"] == "complete")
        {
            Results(self.out).artifacts(last);
        }
    }

    fn stage(&mut self, stage: &Value, count: usize) {
        let title = stage["title"].as_str().unwrap_or_else(|| stage.word("name"));
        self.out.heading(&format!("Stage {} of {count} · {title}", stage["position"]));
        let assignments = stage["assignments"].rows();
        let lead = assignments.iter().find(|g| g["role"] == "coordinator");
        if let Some(review) = lead.filter(|g| g["status"] != "waiting") {
            self.review(stage, review);
            return;
        }
        self.groups(assignments);
        if lead.is_some() {
            let action = Stage(stage).review();
            self.out.line(format!("\nAfter all groups finish, {action} yourself. Check workflow_status for the review assignment."));
        } else {
            self.out.line("The last verified task finishes this stage automatically.");
        }
    }

    fn groups(&mut self, assignments: &[Value]) {
        let groups = assignments.iter().filter(|g| g["role"] == "group");
        let ready = groups.clone().filter(|g| g["status"] == "ready").count();
        if groups.clone().any(|g| g["tasks"].rows().iter().any(|t| t["approval"] == true)) {
            self.out.line("This step belongs to the owner. Show the proposal in Runs for approval. Wait for their decision.");
        } else if ready > 0 {
            self.delegate(ready, groups.clone().count() > 1);
        } else if groups.clone().any(|g| g["status"] == "blocked") {
            self.out.line("Resolve the blocker and resume the same agent with workflow_claim.");
        } else {
            self.out.line("Work in progress. Wait for the assigned agents.");
        }
        for group in groups.filter(|group| group["status"] != "complete") {
            Group(group).show(self.out);
        }
    }

    fn delegate(&mut self, ready: usize, parallel: bool) {
        if ready > 1 {
            self.out.line(format!("Start {ready} agents in parallel, one per ready group. Each runs its tasks in order."));
        } else if parallel {
            self.out.line("Start one agent for the remaining ready group. Leave the other groups with their agents.");
        } else {
            self.out.line("Start one agent. It runs the tasks in order.");
        }
        self.out.line("Send each agent only this instruction, replacing the ID and name:\n> Call `workflow_claim` with assignment `ID` and agent `NAME`, then follow the returned Markdown.\n");
    }

    fn review(&mut self, stage: &Value, lead: &Value) {
        self.out.line("Main agent review. Handle it yourself in this session.");
        let id = lead.word("id");
        if lead["status"] == "ready" {
            if Stage(stage).compare() {
                self.out.line(format!("Read `workflow_brief` for assignment `{id}` and compare the results. Call `workflow_claim` with that ID, your agent name and `select` set to the chosen group name."));
            } else {
                self.out.line(format!("Call `workflow_claim` with assignment `{id}` and your agent name. Check the combined result."));
            }
            self.out.line("Submit your reviews and handoff with `workflow_consolidate`.");
        } else {
            Group(lead).show(self.out);
            if lead["status"] == "active" {
                self.out.line("Read workflow_brief, then submit your reviews and handoff with workflow_consolidate.");
            }
        }
    }

    fn progress(&mut self, run: &Value, id: &str) {
        let stages = run["stages"].rows();
        let mut groups = stages.iter().flat_map(|stage| stage["assignments"].rows());
        if let Some(group) = groups.find(|g| g.word("id") == id) {
            if group["status"] != "complete" {
                Group(group).resume(self.out);
                return;
            }
            self.out.line(format!("Assignment {id} complete."));
            if group["role"] == "group" && run["status"] == "active" {
                self.out.line(format!(
                    "Report back to the main agent. It should check `workflow_status(run={})`.",
                    run["id"]
                ));
                return;
            }
        }
        self.run(run, false);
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
}

struct Group<'a>(&'a Value);

impl Group<'_> {
    fn label(&self) -> String {
        let group = self.0;
        let agent = group.word("agent");
        let status = group.word("status");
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
        match group.word("status") {
            "ready" => out.line(group.word("objective")),
            "blocked" => out.line("Resolve the blocker. Resume workflow_claim with the same agent."),
            "conflict" => out.line("Read workflow_brief for the conflicting paths. After resolving them, resume workflow_claim with the same agent."),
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
                out.field("Reason", attempt["verification"].word("reason"));
            }
            break;
        }
    }

    fn resume(&self, out: &mut Text) {
        self.show(out);
        if self.0["status"] == "active" {
            out.line("Continue with `workflow_brief` for this assignment.");
        }
    }
}

struct Results<'a>(&'a mut Text);

impl Results<'_> {
    fn selected(stage: &Value) -> impl Iterator<Item = &Value> {
        let assignments = stage["assignments"].rows();
        let selection = assignments.iter().find_map(|g| g["selected"].as_str());
        assignments.iter().filter(move |g| {
            g["role"] == "coordinator" || selection.is_none_or(|name| g["name"] == name)
        })
    }

    fn artifacts(&mut self, stage: &Value) {
        let mut results = Self::selected(stage).flat_map(Self::group).peekable();
        if results.peek().is_none() {
            return;
        }
        self.0.heading(&format!("Results · {}", stage.word("name")));
        for result in results.by_ref().take(6) {
            self.0.line(result);
        }
        if results.next().is_some() {
            self.0.line("More results are available under Tasks and results in Runs.");
        }
        self.0.line("Read a result with `workflow_output` using its numeric ID.");
    }

    fn group(group: &Value) -> impl Iterator<Item = String> + '_ {
        group["tasks"].rows().iter().rev().filter_map(|task| {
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

    fn inputs(&mut self, answer: &Value) {
        if answer["inputs"].rows().is_empty() {
            self.0.line("No matching inputs for this task.");
            return;
        }
        self.0.line("Read a result with `workflow_output` using its numeric ID.");
        for input in answer["inputs"].rows() {
            self.0.line(format!(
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
            self.0.line("No changes.");
        } else {
            self.0.line(body);
        }
    }
}
