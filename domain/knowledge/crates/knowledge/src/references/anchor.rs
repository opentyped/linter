//! A reviewed source location and the evidence used to find it after edits.
use crate::syntax::Symbol;
use anyhow::{Context as _, Result, ensure};
use error::{Error, Kind};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use source::Revision;

/// A file, declaration or inclusive line range for a graph item or flow step.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Location {
    /// Project-relative file path, with slash separators.
    pub path: String,
    /// Declaration name, e.g. `Shelf.reserve`. Omit for a file or range.
    pub declaration: Option<String>,
    /// First source line (one-based). Select an overload, or pair with `end_line` for a range.
    #[schemars(range(min = 1))]
    pub line: Option<usize>,
    /// Last source line (inclusive) for a range such as a SQL definition. Start on a unique line.
    #[schemars(range(min = 1))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_line: Option<usize>,
}

/// The reviewed source. Inspection never updates this record.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    /// The reviewed file, qualified declaration or inclusive range.
    #[serde(flatten)]
    pub location: Location,
    /// SHA-256 of the selected lines, file or declaration.
    pub fingerprint: String,
    /// Digest of the opening line for a range, or the declaration signature and enclosing scopes.
    pub signature: Option<String>,
    /// Whether another declaration had the same signature when reviewed.
    pub repeated: bool,
}

/// How the working tree compares with the reviewed source.
#[derive(
    Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// The reviewed bytes are still present, possibly at a different line.
    Current,
    /// The file or declaration has been edited.
    Changed,
    /// The file or the selected declaration no longer exists.
    Missing,
    /// Several declarations could be the one reviewed.
    Ambiguous,
    /// The source is excluded, unreadable or cannot be parsed.
    Unavailable,
}

/// A live observation of an anchor.
#[derive(
    Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, utoipa::ToSchema,
)]
pub struct Status {
    /// Result of comparing the current source with the anchor.
    pub state: State,
    /// Current one-based start line, for an identified declaration or range.
    pub line: Option<usize>,
}

impl Location {
    fn valid_selection(&self) -> bool {
        match (self.line, self.end_line) {
            (Some(first), Some(last)) => self.declaration.is_none() && first > 0 && first <= last,
            (None, None) => true,
            (Some(first), None) => first > 0 && self.declaration.is_some(),
            (None, Some(_)) => false,
        }
    }

    pub(super) fn validate_line(&self) -> Result<()> {
        ensure!(
            self.valid_selection(),
            Error::invalid_argument(
                "select a declaration with an optional positive line, or a range with line and end_line starting at 1"
            )
        );
        Ok(())
    }

    pub(super) fn select<'a>(&self, name: &str, symbols: &'a [Symbol]) -> Result<&'a Symbol> {
        let name = name.replace("::", ".");
        let mut candidates = symbols
            .iter()
            .filter(|item| {
                item.matches(&name) && self.line.is_none_or(|number| number == item.line)
            })
            .peekable();
        let item = candidates.next().with_context(|| {
            Error::not_found(format!("no matching declaration for {name} in {}", self.path))
        })?;
        if candidates.peek().is_some() {
            return Err(self.ambiguous(std::iter::once(item).chain(candidates)).into());
        }
        Ok(item)
    }

    fn ambiguous<'a>(&self, candidates: impl Iterator<Item = &'a Symbol>) -> Error {
        let options = candidates
            .take(6)
            .map(|symbol| format!("{} at line {}", symbol.name, symbol.line))
            .collect::<Vec<_>>()
            .join(", ");
        Error::invalid_argument(format!(
            "ambiguous declaration in {}. Supply a qualified name and start line from {options}",
            self.path
        ))
    }
}

impl Status {
    fn identify<'a>(mut matches: impl Iterator<Item = &'a Symbol>, state: State) -> Option<Self> {
        let item = matches.next()?;
        if matches.next().is_some() {
            return Some(Self { state: State::Ambiguous, line: None });
        }
        Some(Self { state, line: Some(item.line) })
    }
}

impl Anchor {
    pub(super) fn file(path: &str, bytes: &[u8]) -> Self {
        Self {
            location: Location {
                path: path.to_owned(),
                declaration: None,
                line: None,
                end_line: None,
            },
            fingerprint: Revision::of(bytes).to_string(),
            signature: None,
            repeated: false,
        }
    }

    pub(super) fn declaration(path: &str, item: &Symbol, symbols: &[Symbol]) -> Result<Self> {
        let peers = symbols.iter().filter(|other| other.signature == item.signature);
        let exact = peers.clone().filter(|other| other.fingerprint == item.fingerprint);
        ensure!(exact.count() == 1, Error::invalid_argument("ambiguous identical declarations"));
        Ok(Self {
            location: Location {
                path: path.to_owned(),
                declaration: Some(item.name.clone()),
                line: Some(item.line),
                end_line: None,
            },
            fingerprint: item.fingerprint.clone(),
            signature: Some(item.signature.clone()),
            repeated: peers.count() > 1,
        })
    }

    pub(super) fn status(
        &self,
        digest: Result<&str, &Error>,
        symbols: Option<&[Symbol]>,
    ) -> Status {
        let state = match (digest, symbols) {
            (Err(error), _) if error.kind == Kind::NotFound => State::Missing,
            (Ok(_), _) if self.location.end_line.is_some() => State::Unavailable,
            (Ok(hash), _) if self.location.declaration.is_none() => self.compare_digest(Some(hash)),
            (_, Some(items)) => return self.compare(items),
            _ => State::Unavailable,
        };
        Status { state, line: None }
    }

    pub(super) fn compare_digest(&self, digest: Option<&str>) -> State {
        if digest == Some(&self.fingerprint) { State::Current } else { State::Changed }
    }

    // A former line can now belong to any overload. Match the original bytes
    // first, then accept an edit only under a unique, stable signature.
    fn compare(&self, symbols: &[Symbol]) -> Status {
        let candidates = symbols.iter().filter(|symbol| {
            self.location.declaration.as_ref() == Some(&symbol.name)
                && self.signature.as_ref() == Some(&symbol.signature)
        });
        let exact = candidates.clone().filter(|item| item.fingerprint == self.fingerprint);
        if let Some(current) = Status::identify(exact, State::Current) {
            return current;
        }
        Status::identify(candidates, State::Changed)
            .filter(|status| !self.repeated || status.state == State::Ambiguous)
            .unwrap_or(Status { state: State::Missing, line: None })
    }
}
