//! A language's query, which says what its syntax means, and what is said beside it.

use std::fmt;

use serde::Deserialize;

use crate::unit::declaration::Kind;

/// A language's query: patterns whose captures say what each syntax is, and what is said beside
/// it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Query {
    /// Its patterns, as written.
    pub(crate) text: String,
    /// The kinds and shapes it has no syntax for. Every other has to be in the query.
    #[serde(default)]
    pub(crate) without: Vec<String>,
    /// The kinds it has, but not each of by syntax alone: a field may be whatever some
    /// method gives the object. What counts them, or asks for none, has no answer.
    #[serde(default)]
    pub(crate) partial: Vec<Kind>,
    /// Whether a function may be written in parts, one right after another: those of one name that
    /// take as many parameters are one.
    #[serde(default)]
    pub(crate) clauses: bool,
    /// What a name or an import may be written between that is no part of it: `:` of `total: 0`.
    #[serde(default)]
    pub(crate) marks: String,
    /// What ends a comment that has an end of its own.
    pub(crate) closing: Option<String>,
}

impl Query {
    /// `name` without what it is written between.
    pub(crate) fn unmarked<'a>(&self, name: &'a str) -> &'a str {
        name.trim_matches(|it: char| it.is_whitespace() || self.marks.contains(it))
    }
}

impl fmt::Display for Query {
    /// What a rule cannot ask of the language, each on a line of its own after a line break.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.without.is_empty() {
            let without = self.without.join(", ");
            write!(f, "\nIt has no {without}: a rule that asks for one is refused.")?;
        }
        if !self.partial.is_empty() {
            let partial: Vec<&str> = self.partial.iter().map(<&str>::from).collect();
            let partial = partial.join(", ");
            write!(f, "\nNot every {partial} can be seen: a rule that counts them is refused.")?;
        }
        Ok(())
    }
}
