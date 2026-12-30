use std::{collections::BTreeMap, fmt};

use crate::{Line, Path, contract};

/// One thing a rule found wrong, and how to fix it when that is known. What several rules say alike of a path
/// is one of its constructors, so that no rule spells it itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    location: Location,
    message: String,
    hint: Option<String>,
    firm: bool,
    references: Option<Vec<u32>>,
}

/// Report the first rejection in each group and preserve all implicated references.
/// Start a fresh set for each source file so the reference indices stay local.
pub struct FindingGroups<'a, K> {
    found: &'a mut Vec<Finding>,
    positions: BTreeMap<K, usize>,
}

impl<'a, K: Ord> FindingGroups<'a, K> {
    /// Append new groups in the order they are first encountered.
    pub fn new(found: &'a mut Vec<Finding>) -> Self {
        Self { found, positions: BTreeMap::new() }
    }

    /// Keep the first location and message, including for comment and spec exceptions.
    pub fn record(&mut self, group: K, index: u32, first: impl FnOnce() -> Finding) {
        let position = self.positions.entry(group).or_insert_with(|| {
            let position = self.found.len();
            self.found.push(first());
            position
        });
        self.found[*position].include_reference(index);
    }
}

/// Where a finding is.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Location {
    /// The spec itself: Stopslop gives it the line that asked.
    Spec,
    /// A file or a directory, and the line when it is about one.
    At(Path, Option<Line>),
}

impl Finding {
    /// Something wrong at `path`, a file or a directory, on `line` when it is about one.
    #[must_use]
    pub fn at(path: &Path, line: impl Into<Option<Line>>, message: impl Into<String>) -> Self {
        let location = Location::At(path.clone(), line.into());
        Self { location, message: message.into(), hint: None, firm: false, references: None }
    }

    /// Something wrong with what the spec says.
    #[must_use]
    pub fn of_spec(message: impl Into<String>) -> Self {
        Self {
            location: Location::Spec,
            message: message.into(),
            hint: None,
            firm: false,
            references: None,
        }
    }

    /// That the spec looks at the paths `glob`, and nothing is there: it would pass whatever the code is.
    #[must_use]
    pub fn unmatched(glob: &str) -> Self {
        Self::of_spec(format!("no code is in `{glob}`")).hint("fix the path, or remove it")
    }

    /// That what is at `path` is where only what is `allowed` may be.
    #[must_use]
    pub fn stray(path: &Path, allowed: impl fmt::Display) -> Self {
        Self::at(path, None, "does not belong here").hint(format!("what may be here: {allowed}"))
    }

    /// That a formatter would write the file at `path` otherwise; `command` has it do so.
    #[must_use]
    pub fn unformatted(path: &Path, command: impl Into<String>) -> Self {
        Self::at(path, None, "is not formatted").hint(command)
    }

    /// The same, and how to fix it.
    #[must_use]
    pub fn hint(self, hint: impl Into<String>) -> Self {
        self.hinted(Some(hint.into()))
    }

    /// The same, and how to fix it when there is a hint.
    #[must_use]
    pub fn hinted(self, hint: Option<String>) -> Self {
        Self { hint, ..self }
    }

    /// The same, and nothing lets it off: neither a `stopslop:allow` comment nor an `except`.
    #[must_use]
    pub fn firm(self) -> Self {
        Self { firm: true, ..self }
    }

    /// Mark a finding as confined to its location, with no incoming references.
    /// Without this or an attached reference, scoped reports warn that evidence is missing.
    #[must_use]
    pub fn local(mut self) -> Self {
        self.references.get_or_insert_default();
        self
    }

    /// Include a rejected reference from the same file. Use the index from
    /// [`crate::Code::sites`] before filtering or grouping references.
    pub fn include_reference(&mut self, index: u32) {
        self.references.get_or_insert_default().push(index);
    }

    pub(crate) fn sent(self) -> contract::Attribution {
        let (path, line) = match self.location {
            Location::Spec => (SPEC.to_owned(), None),
            Location::At(path, line) => (path.text().to_owned(), line.map(u32::from)),
        };
        let finding = contract::Finding {
            path,
            line,
            message: self.message,
            hint: self.hint,
            firm: self.firm,
        };
        contract::Attribution { finding, references: self.references }
    }
}

/// Where Stopslop has the spec, as `spec::Spec::FILE` says: a rule's module cannot take that crate.
const SPEC: &str = ".stopslop/stopslop.spec";
