//! Lines, headings and indented values for fields chosen by each tool.
use serde_json::Value;

pub(super) const ASSIGNMENT: &str = workflow::Question::ASSIGNMENT;
pub(super) const DESCRIPTION: &str = crate::Tool::DESCRIPTION;
pub(super) const PROPERTIES: &str = crate::input::PROPERTIES;
pub(crate) const INSTRUCTIONS: &str = "instructions";
pub(super) const EXAMPLE: &str = "Worked example";

/// Read optional fields from serializable tool results.
pub trait Fields {
    /// Text at this key, or an empty string when absent.
    fn word(&self, key: &str) -> &str;
    /// Rows of a result list.
    fn rows(&self) -> &[Value];
    /// Named entries of a record.
    fn entries(&self) -> impl Iterator<Item = (&str, &Value)>;
    /// Display nested or verbose list entries on individual lines.
    fn numbered(&self) -> bool {
        self.rows().iter().any(|item| match item {
            Value::String(s) => s.len() > 64 || s.contains([',', '\n']),
            Value::Object(_) | Value::Array(_) => true,
            _ => false,
        })
    }

    /// A short inline representation of an attribute or list.
    fn plain(&self) -> String;
    /// A readable subject, verb and object.
    fn arrow(&self, keys: [&str; 3]) -> String;
    /// Whether the result has content, including zero and false.
    fn present(&self) -> bool;
}

impl Fields for Value {
    fn word(&self, key: &str) -> &str {
        self.get(key).and_then(Self::as_str).unwrap_or_default()
    }

    fn rows(&self) -> &[Value] {
        self.as_array().map_or(&[], Vec::as_slice)
    }

    fn entries(&self) -> impl Iterator<Item = (&str, &Self)> {
        self.as_object().into_iter().flatten().map(|(key, value)| (key.as_str(), value))
    }

    fn arrow(&self, [left, verb, right]: [&str; 3]) -> String {
        format!("{} — {} → {}", self.word(left), self.word(verb), self.word(right))
    }

    fn plain(&self) -> String {
        match self {
            Self::Null => String::new(),
            Self::Bool(b) => b.to_string(),
            Self::Number(n) => n.to_string(),
            Self::String(s) => s.clone(),
            Self::Array(list) => list.iter().map(Self::plain).collect::<Vec<_>>().join(", "),
            Self::Object(_) => self
                .entries()
                .map(|(k, v)| format!("{k}={}", v.plain()))
                .collect::<Vec<_>>()
                .join(", "),
        }
    }

    fn present(&self) -> bool {
        match self {
            Self::Null => false,
            Self::String(s) => !s.is_empty(),
            Self::Array(a) => !a.is_empty(),
            Self::Object(o) => !o.is_empty(),
            _ => true,
        }
    }
}

#[derive(Default)]
/// One text reply, assembled from the fields relevant to the caller.
pub struct Text(Vec<String>);

impl Text {
    /// Append a nonempty line.
    pub fn line(&mut self, line: impl Into<String>) {
        let line = line.into();
        if !line.is_empty() {
            self.0.push(line);
        }
    }

    /// Begin a Markdown section.
    pub fn heading(&mut self, title: &str) {
        if !self.0.is_empty() {
            self.0.push(String::new());
        }
        self.line(format!("## {title}"));
    }

    /// Name an item once, including its identifier.
    pub fn title(&mut self, item: &Value) {
        let (title, id) = (item.word("title"), item.word("id"));
        if title.is_empty()
            || item.word("body").lines().next().and_then(|line| line.strip_prefix("# "))
                == Some(title)
        {
            self.heading(id);
        } else {
            self.heading(&format!("{title} · {id}"));
        }
    }

    /// Show a label only when the field has content.
    pub fn field(&mut self, label: &str, value: &str) {
        if !value.is_empty() {
            self.line(format!("{label}: {value}"));
        }
    }

    /// Introduce a nonempty block of values.
    pub fn section(&mut self, title: &str, value: &Value) {
        if value.present() {
            self.heading(title);
            self.value(value);
        }
    }

    /// Keep authored names and hierarchy for variable structures such as model
    /// properties, flow conditions and arbitrary task outputs.
    pub fn value(&mut self, value: &Value) {
        self.nested(value, "", "");
    }

    fn nested(&mut self, value: &Value, indent: &str, prefix: &str) {
        if value.is_object() && value.present() {
            let deeper = self.branch(indent, prefix);
            for (key, child) in value.entries() {
                self.nested(child, &deeper, &format!("{key}: "));
            }
        } else if value.numbered() {
            let deeper = self.branch(indent, prefix);
            for (i, child) in value.rows().iter().enumerate() {
                self.nested(child, &deeper, &format!("{}. ", i + 1));
            }
        } else {
            self.line(format!("{indent}{prefix}{}", Self::scalar(value)));
        }
    }

    fn scalar(value: &Value) -> String {
        match value {
            Value::Null => "null".to_owned(),
            Value::String(s) if s.is_empty() => "(empty string)".to_owned(),
            v if !v.present() => "(empty)".to_owned(),
            v => v.plain(),
        }
    }

    fn branch(&mut self, indent: &str, prefix: &str) -> String {
        if prefix.is_empty() {
            return indent.to_owned();
        }
        self.line(format!("{indent}{}", prefix.trim_end()));
        format!("{indent}  ")
    }

    /// Include the revision needed by the next edit.
    pub fn revision(&mut self, answer: &Value) {
        self.field("Revision", answer.word("revision"));
    }

    /// Tell the caller how to continue a paginated read.
    pub fn next(&mut self, reply: &Value) {
        if let Some(offset) = reply.get("next").and_then(Value::as_u64) {
            self.line(format!("More results — repeat with offset={offset}."));
        }
    }

    #[must_use]
    /// Join the parts, with an explicit message for empty results.
    pub fn finish(self) -> String {
        if self.0.is_empty() {
            return "No results.".to_owned();
        }
        self.0.join("\n")
    }
}
