use schemars::{JsonSchema, Schema};
use serde_json::{Map, Value, json};

/// One, as an agent is told of it.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Tool {
    /// What it is called by.
    pub name: String,
    /// What it is for, and when to call it.
    pub description: String,
    /// What it takes, as JSON Schema.
    #[serde(rename = "inputSchema")]
    pub takes: Map<String, Value>,
}

impl Tool {
    /// One for each variant of `T`, which says what it is for and what it takes.
    #[must_use]
    pub(crate) fn of<T: JsonSchema>() -> Vec<Self> {
        let schema: Schema = schemars::generate::SchemaSettings::default()
            .with(|settings| settings.inline_subschemas = true)
            .into_generator()
            .into_root_schema_for::<T>();
        let variants = schema.get("oneOf").and_then(Value::as_array).into_iter().flatten();
        variants.filter_map(Self::variant).collect()
    }

    fn variant(variant: &Value) -> Option<Self> {
        // linter:allow once -- JSON Schema and Maven both prescribe the key properties independently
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
