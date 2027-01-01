use crate::input::{self, PROPERTIES};
use schemars::{JsonSchema, Schema};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

/// Budget in UTF-8 bytes for a text answer or a page of results.
pub(crate) const MOST_BYTES: usize = 40_000;

/// One, as an agent is told of it.
#[derive(Clone, Debug, serde::Serialize, utoipa::ToSchema)]
pub struct Tool {
    /// What it is called by.
    pub name: String,
    /// What it is for, and when to call it.
    pub description: String,
    /// What it takes, as JSON Schema.
    #[serde(rename = "inputSchema")]
    #[schema(schema_with = input_schema)]
    pub takes: Map<String, Value>,
}

impl Tool {
    /// JSON Schema field describing a tool or argument.
    pub(super) const DESCRIPTION: &str = "description";
    pub(super) const EXTRA_FIELDS: &str = "additionalProperties";

    /// An operation with no inputs beyond the server's project selection.
    #[must_use]
    pub fn without_arguments(name: &str, description: &str) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            takes: Map::from_iter([
                ("type".into(), json!("object")),
                (PROPERTIES.into(), json!({})),
                (Self::EXTRA_FIELDS.into(), json!(false)),
            ]),
        }
    }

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
        let (name, takes) = variant[PROPERTIES].as_object()?.iter().next()?;
        let mut takes = takes.as_object()?.clone();
        // What takes nothing says so too: not every endpoint takes it as said.
        takes.entry(PROPERTIES).or_insert_with(|| json!({}));
        Some(Self {
            name: name.clone(),
            // It is written in lines, and read as a paragraph.
            description: variant[Self::DESCRIPTION].as_str()?.replace('\n', " "),
            takes,
        })
    }

    pub(crate) fn decode<T: DeserializeOwned>(
        &self,
        arguments: Map<String, Value>,
    ) -> error::Result<T> {
        let call = Value::Object(Map::from_iter([(self.name.clone(), Value::Object(arguments))]));
        T::deserialize(&call).map_err(|cause| {
            input::invalid::<T>(&call, Some(&self.name), &self.takes).caused_by(cause)
        })
    }

    /// The same, where each call has to say `name` too, which is text and `is` this.
    pub(crate) fn with(mut self, name: &str, is: &str) -> Self {
        let properties = self.takes.entry(PROPERTIES).or_insert_with(|| json!({}));
        properties[name] = json!({ "type": "string", (Self::DESCRIPTION): is });
        let required = self.takes.entry("required").or_insert_with(|| json!([]));
        if let Some(required) = required.as_array_mut() {
            required.push(json!(name));
        }
        self
    }
}

// Tool arguments vary by operation. Clients can inspect the common JSON Schema fields.
fn input_schema() -> utoipa::openapi::Object {
    use utoipa::openapi::{
        ObjectBuilder,
        schema::{AdditionalProperties, Array, Object, Type},
    };
    let open =
        || ObjectBuilder::new().additional_properties(Some(AdditionalProperties::FreeForm(true)));
    open()
        .property(PROPERTIES, open())
        .property("required", Array::new(Object::with_type(Type::String)))
        .build()
}
