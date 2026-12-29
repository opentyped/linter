//! Typed JSON errors for HTTP bodies and externally tagged tool arguments.
use error::Error;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use serde_path_to_error::{Path, Segment};
use utoipa::PartialSchema;

/// JSON Schema field containing the named input definitions.
// stopslop:allow once -- JSON Schema and Maven both prescribe the key properties independently
pub(crate) const PROPERTIES: &str = "properties";

/// Decode a request using its `OpenAPI` fields for diagnostics.
///
/// # Errors
///
/// Returns the rejected field when known. The original decoder error stays private.
pub fn decode_body<T: DeserializeOwned + PartialSchema>(body: &Value) -> error::Result<T> {
    T::deserialize(body).map_err(|cause| {
        let schema = serde_json::to_value(T::schema()).unwrap_or_default();
        let failure = schema
            .as_object()
            .map_or_else(|| fallback(None), |schema| invalid::<T>(body, None, schema));
        failure.caused_by(cause)
    })
}

pub(crate) fn invalid<T: DeserializeOwned>(
    input: &Value,
    tool: Option<&str>,
    schema: &Map<String, Value>,
) -> Error {
    let Some(known) = schema.get(PROPERTIES).and_then(Value::as_object) else {
        return fallback(tool);
    };
    let Some(fields) = tool.map_or(input, |name| &input[name]).as_object() else {
        return fallback(tool);
    };
    if let Some(key) = fields.keys().find(|key| !known.contains_key(*key)) {
        return unknown_field(key, tool);
    }
    let mut required = schema
        .get("required")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str);
    if let Some(key) = required.find(|key| !fields.contains_key(*key)) {
        return field(tool, key, "missing field", "required");
    }
    // Trace only failed decodes.
    match serde_path_to_error::deserialize::<_, T>(input) {
        Err(error) => mismatch(tool, known, error.path()),
        Ok(_) => fallback(tool),
    }
}

/// Skip the tool tag and expose only documented fields and array indices.
/// Nested keys and enum variants can contain user data.
fn mismatch(tool: Option<&str>, known: &Map<String, Value>, path: &Path) -> Error {
    let mut path = path.iter();
    let Some(Segment::Map { key }) = path.nth(usize::from(tool.is_some())) else {
        return fallback(tool);
    };
    let Some(property) = known.get(key) else { return fallback(tool) };
    match path.next() {
        Some(Segment::Seq { index }) if property.get("items").is_some() => {
            field(tool, &format!("{key}[{index}]"), "invalid field", &expected(&property["items"]))
        }
        Some(_) => field(tool, key, "invalid field", "check the nested value"),
        None => field(tool, key, "invalid field", &expected(property)),
    }
}

fn expected(property: &Value) -> String {
    let types = &property["type"];
    let choices = types.as_array().map_or_else(|| std::slice::from_ref(types), Vec::as_slice);
    let names = choices.iter().filter_map(Value::as_str).collect::<Vec<_>>();
    if names.is_empty() {
        return "value does not match the documented schema".into();
    }
    format!("expected {}", names.join(" or "))
}

fn field(tool: Option<&str>, key: &str, problem: &str, hint: &str) -> Error {
    let mut message = format!("{problem} {key:?}");
    if let Some(name) = tool {
        message.push_str(" for ");
        message.push_str(name);
    }
    Error::invalid_argument(message).field(key, hint)
}

/// Identify a rejected field without echoing arbitrary request text.
#[must_use]
pub fn unknown_field(key: &str, tool: Option<&str>) -> Error {
    if key.is_empty()
        || key.len() > 64
        || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        let message = "unknown field in request body";
        return Error::invalid_argument(message).at("body");
    }
    field(tool, key, "unknown field", "unknown field")
}

fn fallback(tool: Option<&str>) -> Error {
    if let Some(name) = tool {
        return Error::invalid_argument(format!("invalid arguments for {name}"));
    }
    let message = "request body must match the documented JSON schema";
    Error::invalid_argument(message).at("body")
}
