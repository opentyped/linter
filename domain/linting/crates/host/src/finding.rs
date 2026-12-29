use graph::Revision;
use position::Line;
use relative_path::RelativePath;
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
    /// The line of `stopslop.spec` that asks for it.
    #[schema(value_type = u32, required)]
    pub spec: Option<Line>,
    /// A firm finding cannot be waived by a `stopslop:allow` comment or a spec `except`.
    pub firm: bool,
    /// SHA-256 of the complete file checked, when the reported line has a known source.
    #[schema(value_type = Option<String>, nullable = false, pattern = "^[0-9a-f]{64}$")]
    pub revision: Option<Revision>,
    /// The document that needs review for a `docs` finding.
    #[schema(value_type = Option<String>, nullable = false)]
    pub document: Option<String>,
}

impl Finding {
    /// That `rule` finds `message` wrong at `path`, on `line` when it is about one.
    #[must_use]
    pub fn new(rule: &str, path: &str, line: Option<Line>, message: impl Into<String>) -> Self {
        let (rule, path, message) = (rule.to_owned(), path.to_owned(), message.into());
        Self {
            path,
            line,
            rule,
            message,
            hint: None,
            spec: None,
            firm: false,
            revision: None,
            document: None,
        }
    }

    /// The same, saying how to fix it.
    #[must_use]
    pub fn hint(self, hint: impl Into<String>) -> Self {
        Self { hint: Some(hint.into()), ..self }
    }

    /// That `message` is wrong in stopslop.spec, at `line`, which asks for it.
    pub(crate) fn of_spec(line: spec::Line, message: impl Into<String>) -> Self {
        let line = line.number();
        Self { spec: Some(line), ..Self::new("spec", Spec::FILE, Some(line), message) }
    }

    /// A file query includes its enclosing directories and project-wide findings.
    pub(crate) fn concerns(&self, scope: &str) -> bool {
        if self.path == Spec::FILE || self.path == "." || scope == "." {
            return true;
        }
        let path = RelativePath::new(&self.path);
        path.starts_with(scope) || RelativePath::new(scope).starts_with(path)
    }

    /// What `check` found, as its rule says it: of no path is of the whole repository, and of
    /// stopslop.spec is at the check's line.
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
            revision: None,
            document: None,
        }
    }
}

/// As it is sent: the line of stopslop.spec is 0 where none asks for it. Written out, as a derive
/// would need a function of `&Option<Line>`, which the lints refuse.
impl Serialize for Finding {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let fields =
            7 + usize::from(self.revision.is_some()) + usize::from(self.document.is_some());
        let mut sent = serializer.serialize_struct("Finding", fields)?;
        sent.serialize_field("path", &self.path)?;
        sent.serialize_field("line", &self.line)?;
        sent.serialize_field("rule", &self.rule)?;
        sent.serialize_field("message", &self.message)?;
        sent.serialize_field("hint", &self.hint)?;
        sent.serialize_field("spec", &self.spec.map_or(0, u32::from))?;
        sent.serialize_field("firm", &self.firm)?;
        if let Some(revision) = &self.revision {
            sent.serialize_field("revision", revision)?;
        }
        if let Some(document) = &self.document {
            sent.serialize_field("document", document)?;
        }
        sent.end()
    }
}
