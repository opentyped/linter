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
        let mut schemas = task["outputs"]
            .entries()
            .filter(|(_, output)| output["type"] == "data" && !output["schema"].is_null())
            .peekable();
        if schemas.peek().is_none() {
            return;
        }
        self.out.heading("Output format");
        self.out.line("```text");
        for (name, output) in schemas {
            self.schema(&format!("{name}: "), &output["schema"], 0);
        }
        self.out.line("```");
    }

    fn scalar(schema: &Value) -> String {
        match schema {
            Value::Bool(false) => "forbidden".into(),
            Value::Bool(true) | Value::Object(_) => "any value".into(),
            _ => schema.plain(),
        }
    }

    fn schema(&mut self, prefix: &str, schema: &Value, depth: usize) {
        let indent = "  ".repeat(depth);
        if !schema.is_object() || !schema.present() {
            let rule = Self::scalar(schema);
            self.out.line(format!("{indent}{prefix}{rule}"));
            return;
        }
        let required = Self::field_requirements(schema);
        let mut parts = Vec::new();
        let mut children = Vec::new();
        for (key, value) in schema.entries() {
            match key {
                PROPERTIES => (),
                "type" => parts.insert(0, value.plain()),
                "required" if required.is_some() => (),
                _ => match Self::constraint(key, value) {
                    Some(rule) => parts.push(rule),
                    None => children.push((key, value)),
                },
            }
        }
        let rules = parts.join(" · ");
        if let [("items", item)] = children.as_slice()
            && schema["type"] == "array"
            && schema[PROPERTIES].is_null()
            && item["type"].is_string()
        {
            self.schema(&format!("{prefix}{rules} → "), item, depth);
            return;
        }
        self.out.line(format!("{indent}{prefix}{rules}").trim_end());
        self.fields(&schema[PROPERTIES], required, depth + 1);
        children.sort_by_key(|(key, _)| *key == "else");
        for (key, child) in children {
            self.condition(key, child, depth + 1);
        }
    }

    // A branch can require fields that are declared elsewhere.
    fn field_requirements(schema: &Value) -> Option<&[Value]> {
        let plain = schema.entries().all(|(key, _)| {
            matches!(key, "type" | PROPERTIES | "required" | crate::Tool::EXTRA_FIELDS)
        });
        if schema["type"] != "object" || !plain {
            return None;
        }
        let required = schema["required"].rows();
        let declared = |name: &str| schema[PROPERTIES].get(name).is_some();
        required.iter().all(|name| name.as_str().is_some_and(declared)).then_some(required)
    }

    fn fields(&mut self, fields: &Value, required: Option<&[Value]>, depth: usize) {
        let mut groups: Vec<((&Value, &str), Vec<&str>)> = Vec::new();
        for (name, field) in fields.entries() {
            let presence = match required {
                Some(keys) if keys.iter().any(|key| key == name) => "required: ",
                Some(_) if field != false => "optional: ",
                _ => "",
            };
            let group = (field, presence);
            if let Some((_, names)) = groups.iter_mut().find(|(key, _)| *key == group) {
                names.push(name);
            } else {
                groups.push((group, vec![name]));
            }
        }
        for ((field, presence), names) in groups {
            self.schema(&format!("{presence}{} — ", names.join(", ")), field, depth);
        }
    }

    fn constraint(key: &str, value: &Value) -> Option<String> {
        Some(match key {
            crate::Tool::EXTRA_FIELDS if value == false => "no extra fields".into(),
            "required" => format!("required: {}", value.plain()),
            "pattern" if value == "\\S" => "nonblank".into(),
            "minLength" if value == 1 => "nonempty".into(),
            "minItems" if value == 1 => "at least one item".into(),
            "uniqueItems" if value == true => "distinct items".into(),
            "const" => format!("must be {value}"),
            "enum" => format!("one of {value}"),
            _ if value.is_object() || value.rows().iter().any(Value::is_object) => return None,
            _ => format!("{key}={}", value.plain()),
        })
    }

    fn condition(&mut self, key: &str, child: &Value, depth: usize) {
        let label = Self::label(key);
        if child.is_object() {
            self.schema(&format!("{label}: "), child, depth);
        } else {
            self.out.line(format!("{}{label} of the following", "  ".repeat(depth)));
            for (index, option) in child.rows().iter().enumerate() {
                self.schema(&format!("Option {}: ", index + 1), option, depth + 1);
            }
        }
    }

    fn label(key: &str) -> &str {
        match key {
            "oneOf" => "exactly one",
            "anyOf" => "at least one",
            "allOf" => "all",
            "items" => "Item",
            "contains" => "at least one matching item",
            crate::Tool::EXTRA_FIELDS => "other values",
            _ => key,
        }
    }
}
