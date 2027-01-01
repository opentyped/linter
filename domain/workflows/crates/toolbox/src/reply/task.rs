//! Submission requirements stay with the instructions that explain them.
use super::text::{DESCRIPTION, EXAMPLE, Fields, INSTRUCTIONS, PROPERTIES, Text};
use serde_json::Value;

pub(super) struct Task<'a> {
    pub(super) out: &'a mut Text,
}

impl Task<'_> {
    pub(super) fn show(&mut self, task: &Value) {
        self.out.title(task);
        self.out.line(task.word(DESCRIPTION));
        self.out.field("When", task.word("when"));
        self.out.field("Skills", &task["skills"].plain());
        self.steps(task);
        self.formats(task);
        self.out.section(EXAMPLE, &task["example"]);
    }

    pub(super) fn steps(&mut self, task: &Value) {
        self.out.section("Steps", &task[INSTRUCTIONS]);
        self.out.section("Done when", &task["done"]);
        self.outputs(task);
    }

    pub(super) fn outputs(&mut self, task: &Value) {
        if task["outputs"].present() {
            self.out.heading("Outputs");
            for (name, output) in task["outputs"].entries() {
                self.output(name, output);
            }
        }
    }

    fn output(&mut self, name: &str, output: &Value) {
        let kind = match serde_json::from_value::<workflow::Kind>(output["type"].clone()) {
            Ok(kind) => kind.label(),
            Err(_) => output.word("type"),
        };
        let optional = if output["optional"] == true { ", optional" } else { "" };
        self.out.line(format!("- `{name}` ({kind}{optional}) — {}", output.word(DESCRIPTION)));
        self.out.field("  - Template", output.word("template"));
        self.out.field("  - Checks", &output["verify"].plain());
    }

    pub(super) fn formats(&mut self, task: &Value) {
        let mut schemas =
            task["outputs"].entries().filter(|(_, output)| !output["schema"].is_null()).peekable();
        if schemas.peek().is_none() {
            return;
        }
        self.out.heading("Output format");
        self.out.line("```text");
        for (name, output) in schemas {
            self.schema(name, &output["schema"], 0);
        }
        self.out.line("```");
    }

    fn schema(&mut self, label: &str, schema: &Value, depth: usize) {
        let indent = "  ".repeat(depth);
        if !schema.is_object() {
            self.out.line(format!("{indent}{label}: {}", schema.plain()));
            return;
        }
        let constraints = Self::constraints(schema);
        self.out.line(format!("{indent}{label}: {constraints}"));
        for (key, child) in schema[PROPERTIES].entries() {
            self.schema(key, child, depth + 1);
        }
        if let Some(items) = schema.get("items") {
            self.schema("Item", items, depth + 1);
        }
        self.conditions(schema, depth + 1);
    }

    fn constraints(schema: &Value) -> String {
        let kind = schema["type"].plain();
        let mut parts = Vec::new();
        if !kind.is_empty() {
            parts.push(kind);
        }
        parts.extend(schema.entries().filter_map(|(key, value)| Self::constraint(key, value)));
        if parts.is_empty() {
            return "match the conditions below".into();
        }
        parts.join(" · ")
    }

    fn constraint(key: &str, value: &Value) -> Option<String> {
        match key {
            "type" | PROPERTIES | "items" => None,
            crate::Tool::EXTRA_FIELDS if value == false => Some("no extra fields".into()),
            "required" => Some(format!("required: {}", value.plain())),
            "pattern" if value == "\\S" => Some("nonblank".into()),
            "minLength" if value == 1 => Some("nonempty".into()),
            "minItems" if value == 1 => Some("at least one item".into()),
            "uniqueItems" if value == true => Some("distinct items".into()),
            "enum" => Some(format!("one of {}", value.plain())),
            "const" => Some(format!("must be {}", value.plain())),
            _ if value.is_object() || value.rows().iter().any(Value::is_object) => None,
            _ => Some(format!("{key}={}", value.plain())),
        }
    }

    fn condition_label(key: &str) -> &str {
        match key {
            "oneOf" => "exactly one",
            "anyOf" => "at least one",
            "allOf" => "all",
            "contains" => "at least one matching item",
            crate::Tool::EXTRA_FIELDS => "other values",
            _ => key,
        }
    }

    fn options(&mut self, label: &str, values: &[Value], depth: usize) {
        self.out.line(format!("{}{label} of the following", "  ".repeat(depth)));
        for (index, option) in values.iter().enumerate() {
            self.schema(&format!("Option {}", index + 1), option, depth + 1);
        }
    }

    fn conditions(&mut self, schema: &Value, depth: usize) {
        for (key, value) in schema.entries() {
            if matches!(key, PROPERTIES | "items") {
                continue;
            }
            let label = Self::condition_label(key);
            if value.is_object() {
                self.schema(label, value, depth);
            } else if value.rows().iter().any(Value::is_object) {
                self.options(label, value.rows(), depth);
            }
        }
    }
}
