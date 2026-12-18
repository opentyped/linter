use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde_json::{Map, Value, json};

/// One, as an agent is told of it.
#[derive(Clone, Debug)]
pub(crate) struct Tool {
    /// What it is called by.
    pub(crate) name: String,
    /// What it is for, and when to call it.
    pub(crate) description: String,
    /// What it takes, as JSON Schema.
    pub(crate) takes: Map<String, Value>,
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
            })
        };
        variants.filter_map(one).collect()
    }

    /// What of it an agent is offered, as `decides` says of a call what is for the person to decide: nothing when a
    /// call of it is, and else none of the flags that make one so.
    pub(crate) fn offered(mut self, decides: impl Fn(Value) -> bool) -> Option<Self> {
        if decides(json!({ &self.name: {} })) {
            return None;
        }
        let name = self.name.clone();
        if let Some(Value::Object(properties)) = self.takes.get_mut("properties") {
            properties.retain(|property, _| !decides(json!({ &name: { property: true } })));
        }
        Some(self)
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
