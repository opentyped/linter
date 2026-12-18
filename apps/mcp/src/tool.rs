use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde_json::{Map, Value, json};

/// What marks, in what a tool says of itself, a tool or a flag of it that is for the person to decide.
const DECISION: &str = "decision";

/// One, as an agent is told of it.
#[derive(Clone, Debug)]
pub(crate) struct Tool {
    /// What it is called by.
    pub(crate) name: String,
    /// What it is for, and when to call it.
    pub(crate) description: String,
    /// What it takes, as JSON Schema.
    pub(crate) takes: Map<String, Value>,
    /// Whether calling it is for the person to decide, and for no agent.
    pub(crate) decision: bool,
}

impl Tool {
    /// One for each variant of `T`, which says what it is for and what it takes.
    #[must_use]
    pub(crate) fn of<T: JsonSchema>() -> Vec<Self> {
        let schema: Schema = SchemaGenerator::default().into_root_schema_for::<T>();
        let variants = schema.get("oneOf").and_then(Value::as_array).into_iter().flatten();
        let one = |variant: &Value| {
            let (name, takes) = variant["properties"].as_object()?.iter().next()?;
            let mut takes = takes.as_object()?.clone();
            // What takes nothing says so too: not every endpoint takes it as said.
            takes.entry("properties").or_insert_with(|| json!({}));
            Some(Self {
                name: name.clone(),
                // It is written in lines, and read as a paragraph.
                description: variant["description"].as_str()?.replace('\n', " "),
                takes,
                decision: variant[DECISION] == true,
            })
        };
        variants.filter_map(one).collect()
    }

    /// What of it an agent is offered: nothing when calling it is for the person to decide, and else none of the
    /// flags that are.
    pub(crate) fn offered(mut self) -> Option<Self> {
        if self.decision {
            return None;
        }
        if let Some(Value::Object(properties)) = self.takes.get_mut("properties") {
            properties.retain(|_, property| property[DECISION] != true);
        }
        Some(self)
    }

    /// What of a call of it with `arguments` is for the person to decide, as the person asks for it: `accept`, or a
    /// flag set to other than its default, `lock --update`. Nothing when none of it is.
    pub(crate) fn decision(&self, arguments: &Map<String, Value>) -> Option<String> {
        if self.decision {
            return Some(self.name.clone());
        }
        let properties = self.takes.get("properties")?;
        let set = |(flag, value): &(&String, &Value)| {
            let property = &properties[flag.as_str()];
            property[DECISION] == true && property.get("default") != Some(*value)
        };
        let (flag, _) = arguments.iter().find(set)?;
        Some(format!("{} --{}", self.name, flag.replace('_', "-")))
    }

    /// The same, where each call has to say `name` too, which is text and `is` this.
    pub(crate) fn with(mut self, name: &str, is: &str) -> Self {
        let properties = self.takes.entry("properties").or_insert_with(|| json!({}));
        properties[name] = json!({ "type": "string", "description": is });
        let required = self.takes.entry("required").or_insert_with(|| json!([]));
        if let Some(required) = required.as_array_mut() {
            required.push(json!(name));
        }
        self
    }
}
