//! Describe a flow once and show only the steps visited by a simulation.
use super::{
    discussion::Discussion,
    text::{DEFINITION, DESCRIPTION, Fields, Text},
};
use serde_json::Value;

pub(super) struct Flow<'a> {
    pub(super) out: &'a mut Text,
}

impl Flow<'_> {
    pub(super) fn show(&mut self, action: &str, answer: &Value, name: &str, delete: bool) {
        match action {
            "read" => self.read(answer),
            "run" => self.trace(name, answer),
            "save" if delete => self.out.line(format!("Removed flow {name}")),
            "save" => {
                self.out.line(format!("Saved flow {name}"));
                self.out.revision(answer);
            }
            _ => self.out.value(answer),
        }
    }

    fn read(&mut self, answer: &Value) {
        let flow = &answer["current"];
        if flow.is_null() {
            self.list(answer);
            return;
        }
        self.definition(flow);
        Discussion { out: self.out }.links(flow);
    }

    fn list(&mut self, answer: &Value) {
        if answer["flows"].rows().is_empty() {
            self.out.line("No matching flows.");
        }
        for item in answer["flows"].rows() {
            self.out.line(format!("{} — {}", item.word("name"), item.word(DESCRIPTION)));
            self.out.field("  Graphs", &item["graphs"].plain());
        }
    }

    fn definition(&mut self, flow: &Value) {
        let definition = &flow[DEFINITION];
        self.out.line(format!("{} — {}", flow.word("name"), definition.word(DESCRIPTION)));
        self.out.revision(flow);
        if flow["source_stale"] == true {
            self.out.line("Stale source. Review the citation before relying on this flow.");
        }
        if flow["source"].present() {
            Discussion { out: self.out }.evidence(&flow["source"]);
        }
        self.out.field("Initial", &definition["initial"].plain());
        self.out.field("Start", definition.word("start"));
        self.steps(definition);
        self.out.section("Scenarios", &definition["scenarios"]);
    }

    fn steps(&mut self, definition: &Value) {
        for (name, step) in definition["steps"].entries() {
            self.out.line(format!("{name} · {}", Self::node(&step["node"])));
            self.out.field("  Set", &step["set"].plain());
            let exit = &step["exit"];
            if let Some(branch) = exit.get("branch") {
                self.out.line(format!(
                    "  If {} → {} · otherwise → {}",
                    branch.word("test"),
                    branch.word("yes"),
                    branch.word("no")
                ));
            }
            self.out.field("  Next", exit.word("next"));
            self.out.field("  End", exit.word("end"));
        }
    }

    fn node(node: &Value) -> String {
        format!("{} / {}", node.word("graph"), node.word("entity"))
    }

    fn trace(&mut self, name: &str, answer: &Value) {
        self.out.line(format!("{name} — {} · {} visits", answer.word("outcome"), answer["visits"]));
        let offset = answer["offset"].as_u64().unwrap_or_default();
        for (i, frame) in answer["frames"].rows().iter().enumerate() {
            self.frame(frame, offset + i as u64 + 1);
        }
    }

    fn frame(&mut self, frame: &Value, visit: u64) {
        let mut line = format!("{visit}. {} ({})", frame.word("step"), Self::node(&frame["node"]));
        if let Some(choice) = frame["decision"].as_bool() {
            line.push_str(if choice { " · yes" } else { " · no" });
        }
        if let Some(next) = frame["next"].as_str() {
            line.push_str(" → ");
            line.push_str(next);
        }
        self.out.line(line);
        self.out.field("  State", &frame["state"].plain());
    }
}
