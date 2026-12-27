use position::Line;
use serde::{Serialize, Serializer, ser::SerializeStruct as _};
use spec::{Spec, rule::Check};
use utoipa::ToSchema;

use crate::contract;

/// One thing that is wrong. Findings are in order by path, then line, then the rest: the order
/// they are told in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, ToSchema)]
pub struct Finding {
    /// Where: a file or directory, from the root.
    pub path: String,
    /// The line, when it is about one.
    #[schema(value_type = Option<u32>, required)]
    pub line: Option<Line>,
    /// The rule that says so.
    pub rule: String,
    /// What is wrong.
    pub message: String,
    /// How to fix it.
    #[schema(required)]
    pub hint: Option<String>,
    /// The line of `arch.spec` that asks for it.
    #[schema(value_type = u32, required)]
    pub spec: Option<Line>,
    /// Whether nothing lets it off: no `linter:allow` comment, no `except`, and nothing accepted.
    pub firm: bool,
}

impl Finding {
    /// That `rule` finds `message` wrong at `path`, on `line` when it is about one.
    #[must_use]
    pub fn new(rule: &str, path: &str, line: Option<Line>, message: impl Into<String>) -> Self {
        let (rule, path, message) = (rule.to_owned(), path.to_owned(), message.into());
        Self { path, line, rule, message, hint: None, spec: None, firm: false }
    }

    /// The same, saying how to fix it.
    #[must_use]
    pub fn hint(self, hint: impl Into<String>) -> Self {
        Self { hint: Some(hint.into()), ..self }
    }

    /// That `message` is wrong in arch.spec, at `line`, which asks for it.
    pub(crate) fn of_spec(line: spec::Line, message: impl Into<String>) -> Self {
        let line = line.number();
        Self { spec: Some(line), ..Self::new("spec", Spec::FILE, Some(line), message) }
    }

    /// What `check` found, as its rule says it: of no path is of the whole repository, and of
    /// arch.spec is at the check's line.
    pub(crate) fn placed(found: contract::Finding, check: &Check) -> Self {
        let line = check.line().number();
        let of_spec = found.path == Spec::FILE;
        let path = if found.path.is_empty() { ".".to_owned() } else { found.path };
        Self {
            path,
            line: if of_spec { Some(line) } else { found.line.map(Line::from) },
            rule: check.rule().to_string(),
            message: found.message,
            hint: found.hint,
            spec: Some(line),
            firm: found.firm,
        }
    }
}

/// As it is sent: the line of arch.spec is 0 where none asks for it. Written out, as a derive
/// would need a function of `&Option<Line>`, which the lints refuse.
impl Serialize for Finding {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut sent = serializer.serialize_struct("Finding", 7)?;
        sent.serialize_field("path", &self.path)?;
        sent.serialize_field("line", &self.line)?;
        sent.serialize_field("rule", &self.rule)?;
        sent.serialize_field("message", &self.message)?;
        sent.serialize_field("hint", &self.hint)?;
        sent.serialize_field("spec", &self.spec.map_or(0, u32::from))?;
        sent.serialize_field("firm", &self.firm)?;
        sent.end()
    }
}
