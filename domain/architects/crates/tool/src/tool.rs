use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde_json::{Map, Value, json};

/// One, as an agent is told of it.
#[derive(Clone, Debug)]
pub struct Tool {
    /// What it is called by.
    pub name: String,
    /// What it is for, and when to call it.
    pub description: String,
    /// What it takes, as JSON Schema.
    pub takes: Map<String, Value>,
}

impl Tool {
    /// One for each variant of `T`, which says what it is for and what it takes.
    #[must_use]
    pub fn of<T: JsonSchema>() -> Vec<Self> {
        let schema: Schema = SchemaGenerator::default().into_root_schema_for::<T>();
        let variants = schema.get("oneOf").and_then(Value::as_array).into_iter().flatten();
        let one = |variant: &Value| {
            let (name, takes) = variant["properties"].as_object()?.iter().next()?;
            Some(Self {
                name: name.clone(),
                // It is written in lines, and read as a paragraph.
                description: variant["description"].as_str()?.replace('\n', " "),
                takes: takes.as_object()?.clone(),
            })
        };
        variants.filter_map(one).collect()
    }

    /// It as an endpoint is told of a function that can be called.
    #[must_use]
    pub fn function(&self) -> Value {
        let Self { name, description, takes } = self;
        let function = json!({ "name": name, "description": description, "parameters": takes });
        json!({ "type": "function", "function": function })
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
