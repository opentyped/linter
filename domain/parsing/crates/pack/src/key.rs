use crate::Line;

/// A key of an object or a table, as written, and the line it is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key<'a> {
    /// As written, escapes read.
    pub name: &'a str,
    /// Where it is written.
    pub line: Line,
}
